//! Summon Lemures: a lemure at the cast cell that stays while the caster's holder buff lasts.
//! Registered ids: 2320.

use std::any::Any;

use lumeris_map_core::combat::additions::{
    self, AdditionCore, BaseKind, Behavior, Buff, Class, clear_task_addition,
};
use lumeris_map_core::combat::numcast::cast_i16_f32;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::kit::area;
use lumeris_skill::kit::common::hpmpsp;
use lumeris_skill::kit::common::{lv_index, pos};
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::at;

const MOB_ID: [u32; 6] = [0, 10200400, 10690002, 10180101, 10350101, 10420901];
const MOB_HP: [u32; 6] = [0, 450, 500, 600, 700, 1000];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the permanent holder buff "SummonLemures" (life `i32::MAX`) on the caster, holding the cast cell. No
/// random draws.
// A caster that is on no map gets nothing.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else {
        return;
    };
    let mut b = Buff::new(
        AdditionCore::new(
            "SummonLemures",
            BaseKind::Buff,
            arg.skill.clone(),
            i32::MAX,
            i32::MAX,
        ),
        Class::DefaultBuff,
    );
    b.beh.push(Box::new(Lemures { mob: None, x, y }));
    additions::apply(w, s, b);
}

/// Holder state: the spawned lemure (read by `heal_lemures`) and the cast cell.
pub(crate) struct Lemures {
    pub(crate) mob: Option<ActorKey>,
    pub(crate) x: i16,
    pub(crate) y: i16,
}

/// Adds `f`, truncated to i16, to a matk/atk bonus of the lemure (wrapping).
fn add16(v: &mut i16, f: f32) {
    *v = v.wrapping_add(cast_i16_f32(f));
}

impl Behavior for Lemures {
    /// Spawns `MOB_ID[lv]` at the held cell (move range 2500, master = holder) with HP `MOB_HP[lv]` plus
    /// 50 per level of passive 961; passives 963 (matk) and 962 (atk) add 0.3 * their own level of the holder's
    /// min/max matk and base atk. Passive levels come from `skills2`, else `skills_reserve`. Max HP = HP = that total, then the HP/MP/SP
    /// update and change-status.
    // A level above 5 or a failed spawn leaves nothing spawned or set.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let (Some(id), Some(mut hp)) = (at(&MOB_ID, lv_index(c)), at(&MOB_HP, lv_index(c))) else {
            return;
        };
        let Some((map, ..)) = pos(w, a) else { return };
        let Some(mob) = spawn_mob(w, map, id, self.x, self.y, 2500, Some(a)) else {
            return;
        };
        self.mob = Some(mob);
        if let Ok(pc) = w.pc(a) {
            let pick = |id: u32| {
                pc.skills2
                    .get(&id)
                    .or_else(|| pc.skills_reserve.get(&id))
                    .map(|s| s.level)
            };
            let (l961, l963, l962) = (pick(961), pick(963), pick(962));
            let st = &pc.status;
            let (max_matk, min_matk, max_bs, min_bs) =
                (st.max_matk, st.min_matk, st.max_atk_bs, st.min_atk_bs);
            if let Some(l) = l961 {
                hp = hp.wrapping_add(u32::from(l) * 50);
            }
            if let Ok(m) = w.actor_mut(mob) {
                let ms = &mut m.status;
                if let Some(l) = l963 {
                    let k = f32::from(l) * 0.3f32;
                    add16(&mut ms.max_matk_skill, k * f32::from(max_matk));
                    add16(&mut ms.min_matk_skill, k * f32::from(min_matk));
                }
                if let Some(l) = l962 {
                    let (mx, mn) = (
                        (i32::from(max_bs) * i32::from(l)) as f32 * 0.3f32,
                        (i32::from(min_bs) * i32::from(l)) as f32 * 0.3f32,
                    );
                    for f in [
                        &mut ms.max_atk1_skill,
                        &mut ms.max_atk2_skill,
                        &mut ms.max_atk3_skill,
                    ] {
                        add16(f, mx);
                    }
                    for f in [
                        &mut ms.min_atk1_skill,
                        &mut ms.min_atk2_skill,
                        &mut ms.min_atk3_skill,
                    ] {
                        add16(f, mn);
                    }
                }
            }
        }
        if let Ok(m) = w.actor_mut(mob) {
            m.max_hp = hp;
            m.hp = hp;
        }
        hpmpsp(w, mob);
        broadcast(w, EventType::ChangeStatus, None, mob, true);
    }

    /// Clears the lemure's task additions and removes it from the map.
    fn end(&mut self, w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {
        if let Some(mob) = self.mob {
            clear_task_addition(w, mob);
            delete_actor(w, mob);
            drop_actor(w, mob);
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;
    use super::Lemures;

    /// lv 1 at the PC's cell: the permanent holder is applied with the cell; the fixture has no mob data, so the
    /// spawn fails and nothing else happens. No draw.
    #[test]
    fn summon_lemures_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut a = arg(&fx, 2320, 1, pc, pc);
        (a.x, a.y) = PC_CELL;
        assert_eq!(cast_arg(&mut fx, 2320, 1, pc, pc, a), 0);
        assert_eq!(fx.trace(), [apply("SummonLemures", pc, i32::MAX)]);
        let held = lumeris_map_core::combat::additions::get(&fx.t.w, pc, "SummonLemures")
            .and_then(|b| b.behavior::<Lemures>())
            .map(|l| (l.mob, l.x, l.y));
        assert_eq!(held, Some((None, PC_POS.0, PC_POS.1)));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2320 lv1");
    }
}
