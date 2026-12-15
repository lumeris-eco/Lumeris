//! The partner's periodic attack task.


use lumeris_db::global::ActorType;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::numcast::{cast_i32_u32, cast_u32_f32};
use lumeris_map_core::events::{EventType, MapEventArgs, SkillArg};
use lumeris_map_core::hooks::hooks;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::sched::{Due, MapTask};
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;
use tokio::time::Instant;

use super::state::PartnerAiState;
use super::with_ai;

/// The swing period: `2000 - (2000 * aspd * 0.001) as u32` (f32), as i32.
pub(crate) fn calc_delay(w: &World, partner: ActorKey) -> i32 {
    let aspd = w.resolve(partner).map_or(0, |a| a.actor.status.aspd);
    let t = cast_u32_f32((2000 * i32::from(aspd)) as f32 * 0.001f32);
    // intentional: aspd >= 1000 gives a period <= 0 (a swing every scheduler pass)
    cast_i32_u32(2000u32.wrapping_sub(t))
}

/// The partner's attack task (periodic, due 0, period `calc_delay`).
struct PartnerAttackTask {
    partner: ActorKey,
}

impl MapTask for PartnerAttackTask {
    fn name(&self) -> &str {
        "PartnerAttack"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let swung = with_ai(w, self.partner, |ai, w| {
            ai.as_any_mut().downcast_mut::<PartnerAiState>().map(|s| s.swing(w))
        });
        if swung.flatten().is_none() {
            w.deactivate_task(me);
        }
        Ok(())
    }
}

impl PartnerAiState {
    /// Starts the attack task with the period of the current attack object.
    pub(crate) fn start_attack_task(&mut self, w: &mut World) {
        let partner = self.partner;
        let Some(a) = self.attack.as_mut() else { return };
        a.task = Some(w.activate_task(Box::new(PartnerAttackTask { partner }), 0, Due::Periodic { period_ms: a.period }));
    }

    /// One swing of the attack task: checks the target, attacks with the killer bonus and re-times the period. Runs
    /// under the world lock.
    pub(crate) fn swing(&mut self, w: &mut World) {
        let Some(me) = self.attack.as_ref().and_then(|a| a.task) else { return };
        if !self.can_attack(w) {
            return;
        }
        let Some(d) = self.attack.as_ref().and_then(|a| a.d_actor).filter(|&d| w.resolve(d).is_some()) else {
            w.deactivate_task(me);
            return;
        };
        let (Some(p), Some(da)) = (w.resolve(self.partner), w.resolve(d)) else { return };
        let (p_hp, d_hp, d_id, d_ty) = (p.actor.hp, da.actor.hp, da.actor.actor_id, da.actor.actor_type());
        if p_hp == 0 || d_hp == 0 || self.has_task(w, "AutoCast") {
            self.hate.remove(&d_id);
            w.deactivate_task(me);
            return;
        }
        let now = Instant::now();
        if self.attack_stun.is_some_and(|t| now < t) {
            return;
        }
        if self.owner(w).is_some_and(|o| o.id == d.id) {
            w.deactivate_task(me);
            return;
        }
        if let Some(m) = self.master {
            if m.id == d.id {
                return;
            }
            if d_ty == ActorType::Mob && (hooks().ai.state)(w, d).and_then(|s| s.master) == Some(m) {
                return;
            }
        }
        if matches!(d_ty, ActorType::Pc | ActorType::Partner | ActorType::Pet) {
            w.deactivate_task(me);
            return;
        }
        if lumeris_map_core::combat::skill_util::is_symbol_mob(w, d) {
            self.hate.remove(&d_id);
            w.deactivate_task(me);
            return;
        }
        let kb = self.killer_bonus(w, d);
        let mut arg = SkillArg::default();
        // the killer bonus is added and reverted around the swing
        self.with_killer_bonus(w, kb, |w| lumeris_map_core::combat::skill::attack(w, self.partner, d, &mut arg, 1.0));
        broadcast(w, EventType::Attack, Some(&MapEventArgs::Skill(Box::new(arg))), self.partner, true);
        let period = calc_delay(w, self.partner);
        if let Some(a) = self.attack.as_mut() {
            a.period = period;
        }
        w.set_task_period(me, period);
        self.attack_stun = Some(super::after(now, f64::from(period) - 500.0));
    }

    /// Sum of the partner's killer cubes matching the mob's race bits; 0 for non-mobs.
    fn killer_bonus(&self, w: &World, d: ActorKey) -> u16 {
        let Some(race) = w.resolve(d).and_then(|a| a.actor.as_mob()).map(|m| m.race.0) else { return 0 };
        let Some(p) = self.p(w) else { return 0 };
        let kb: i32 = p.killer_bonus.iter().filter(|(r, _)| race & **r != 0).fold(0i32, |s, (_, v)| s.wrapping_add(*v));
        // the sum as u16, only when > 0
        if kb > 0 { lumeris_map_core::combat::numcast::cast_u16(kb) } else { 0 }
    }

    /// Runs `f` with `kb` added to the six ATK values. security: the add saturates instead of wrapping, and each
    /// value is restored only if the swing left it untouched, so a status recalculation inside the swing (e.g. a level
    /// up on the kill) never has the bonus subtracted from fresh values.
    pub(crate) fn with_killer_bonus<R>(&self, w: &mut World, kb: u16, f: impl FnOnce(&mut World) -> R) -> R {
        let mut saved = None;
        if kb > 0
            && let Some(a) = w.resolve_mut(self.partner)
        {
            let v = atk_mut(&mut a.actor.status);
            saved = Some(v.map(|x| {
                let o = *x;
                *x = o.saturating_add(kb);
                o
            }));
        }
        let r = f(w);
        if let Some(orig) = saved
            && let Some(a) = w.resolve_mut(self.partner)
        {
            for (x, o) in atk_mut(&mut a.actor.status).into_iter().zip(orig) {
                if *x == o.saturating_add(kb) {
                    *x = o;
                }
            }
        }
        r
    }
}

fn atk_mut(s: &mut lumeris_db::status::Status) -> [&mut u16; 6] {
    [&mut s.min_atk1, &mut s.min_atk2, &mut s.min_atk3, &mut s.max_atk1, &mut s.max_atk2, &mut s.max_atk3]
}
