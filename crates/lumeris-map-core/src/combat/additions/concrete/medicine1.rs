//! The HP potion over time. The MP (`medicine2`) and SP (`medicine3`) potions share this body with another
//! resource; their files call [`medicine`] here.

use lumeris_db::actor::Actor;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{alive, any_impl, bc, hpu, new_buff};
use crate::combat::additions::{AdditionCore, BaseKind, Behavior, Buff, Class};
use crate::combat::numcast::{cast_i16, cast_i32_f32, cast_i32_u32, cast_u32, cast_u32_f32};
use crate::combat::damage::AttackResult;
use crate::combat::skill_util::show_vessel;
use crate::world::World;

/// An HP potion over time.
pub fn medicine1(w: &World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    medicine(w, skill, a, lifetime, Res::Hp)
}

/// The resource a potion heals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Res {
    Hp,
    Mp,
    Sp,
}

impl Res {
    fn var(self) -> &'static str {
        match self {
            Res::Hp => "MedicineHealing1",
            Res::Mp => "MedicineHealing2",
            Res::Sp => "MedicineHealing3",
        }
    }

    /// `(current, max)` of the resource.
    fn cur_max(self, x: &mut Actor) -> (&mut u32, u32) {
        let (h, m, s) = (x.max_hp, x.max_mp, x.max_sp);
        match self {
            Res::Hp => (&mut x.hp, h),
            Res::Mp => (&mut x.mp, m),
            Res::Sp => (&mut x.sp, s),
        }
    }

    /// Shows the vessel effect with `-recover` (as i32) in this resource's slot.
    fn vessel(self, w: &mut World, a: ActorKey, recover: u32) {
        let v = cast_i32_u32(recover).wrapping_neg();
        let (hp, mp, sp) = match self {
            Res::Hp => (v, 0, 0),
            Res::Mp => (0, v, 0),
            Res::Sp => (0, 0, v),
        };
        show_vessel(w, a, hp, mp, sp, AttackResult::Hit);
    }
}

/// `2000 * (1 - max(cspd, aspd) / 1000)` ms truncated to i32, taken once when the potion is created.
// intentional: max(cspd, aspd) ≥ 1000 gives a period ≤ 0, so it heals once per scheduler pass (bounded by the
// scheduler's 1 ms floor).
pub(super) fn period(w: &World, a: ActorKey) -> i32 {
    let m = w.resolve(a).map_or(0, |x| x.actor.status.cspd.max(x.actor.status.aspd));
    cast_i32_f32(2000f32 * (1f32 - f32::from(m) / 1000f32))
}

pub(super) fn medicine(w: &World, skill: Option<Skill>, a: ActorKey, lifetime: i32, res: Res) -> Buff {
    let (name, class) = match res {
        Res::Hp => ("Medicine1", Class::Medicine1),
        Res::Mp => ("Medicine2", Class::Medicine2),
        Res::Sp => ("Medicine3", Class::Medicine3),
    };
    let mut b = new_buff(name, skill, lifetime, period(w, a), class);
    b.beh.push(Box::new(MedicineBeh { res }));
    b
}

#[derive(Debug, Clone, Copy)]
pub(super) struct MedicineBeh {
    res: Res,
}

/// The heal, boosted by a `FoodFighter` passive: `None` when that addition is not a passive or has no `FoodFighter`
/// var, which ends the handler at that statement.
fn recover(w: &World, a: ActorKey, var: i32) -> Option<u32> {
    let mut r = cast_u32(var);
    let Some(x) = w.resolve(a) else {
        return Some(r);
    };
    if let Some(obj) = x.actor.status.additions.get("FoodFighter") {
        let dps = obj.as_any().downcast_ref::<Buff>().filter(|b| b.core.kind == BaseKind::Passive)?;
        let rate = dps.core.var_opt("FoodFighter")? as f32 / 100f32 + 1f32;
        r = cast_u32_f32(r as f32 * rate);
    }
    Some(r)
}

/// Heals by `recover` while `cur < max - threshold` (u32), otherwise sets `cur = max`.
// intentional: the `max - threshold` compare wraps, so a negative var still lowers the resource.
// security: `cur + recover` never wraps: a negative var is applied as the signed delta its bits encode and the
// result is clamped to [0, max], so the resource can never reach ~4.29e9 or exceed max.
fn heal(w: &mut World, a: ActorKey, res: Res, threshold: u32, recover: u32) {
    if let Ok(x) = w.actor_mut(a) {
        let (cur, max) = res.cur_max(x);
        *cur = if *cur < max.wrapping_sub(threshold) {
            let v = (i64::from(*cur) + i64::from(cast_i32_u32(recover))).clamp(0, i64::from(max));
            u32::try_from(v).unwrap_or(max)
        } else {
            max
        };
    }
}

impl Behavior for MedicineBeh {
    /// BUFF_CHANGE, then stores this resource's `*_medicine` value in the var.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        bc(w, a);
        let Some(x) = w.resolve(a) else { return };
        let s = &x.actor.status;
        // intentional: the item code sets `*_medicine = item value` before the new potion is applied, and applying it
        // ends a running one of the same kind (`-= old var`), so a re-use stores `new - old`.
        // Each potion reads its own resource's value, so an MP potion never heals by the HP potion's amount.
        let v = match self.res {
            Res::Hp => s.hp_medicine,
            Res::Mp => s.mp_medicine,
            Res::Sp => s.sp_medicine,
        };
        c.set_var(self.res.var(), i32::from(v));
    }

    /// BUFF_CHANGE and a last heal when alive; the vessel effect and hpmpsp-update are sent even when dead.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        bc(w, a);
        let var = c.var(self.res.var());
        let Some(r) = recover(w, a, var) else { return };
        if alive(w, a) {
            // intentional: the HP potion compares against `max - var` (as u32), MP/SP against `max - recover`.
            let threshold = if self.res == Res::Hp { cast_u32(var) } else { r };
            heal(w, a, self.res, threshold, r);
        }
        self.res.vessel(w, a, r);
        hpu(w, a);
        if let Ok(x) = w.actor_mut(a) {
            let s = &mut x.status;
            let m = match self.res {
                Res::Hp => &mut s.hp_medicine,
                Res::Mp => &mut s.mp_medicine,
                Res::Sp => &mut s.sp_medicine,
            };
            *m = m.saturating_sub(cast_i16(var));
        }
    }

    /// One tick while alive: heal, vessel effect, hpmpsp-update.
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if !alive(w, a) {
            return;
        }
        let Some(r) = recover(w, a, c.var(self.res.var())) else {
            return;
        };
        heal(w, a, self.res, r, r);
        self.res.vessel(w, a, r);
        hpu(w, a);
    }
    any_impl!();
}
