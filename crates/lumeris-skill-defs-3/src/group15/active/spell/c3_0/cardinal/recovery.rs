//! Recovery: a single-target heal by a share of max HP.
//! Registered ids: 3415.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::flag;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Unless NoRegen is set, heals `max_hp * (0.3 + 0.1 * lv)` (truncated to u32), capped at `max_hp`; the arg gets
/// HP_HEAL | NO_DAMAGE with `hp[0] = heal`, then the HP/MP/SP update goes out. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(a) = w.actor_mut(d) else { return };
    let heal = cast_u32_f32(a.max_hp as f32 * (0.3f32 + 0.1 * f32::from(lv)));
    if a.buff.test(BuffFlag::NoRegen) {
        return;
    }
    a.hp = a.hp.saturating_add(heal).min(a.max_hp);
    arg.affected_actors.push(d);
    arg.init();
    if let (Some(f), Some(h)) = (arg.flag.first_mut(), arg.hp.first_mut()) {
        *f |= flag::HP_HEAL | flag::NO_DAMAGE;
        *h = heal.cast_signed();
    }
    broadcast(w, EventType::HpmpspUpdate, None, d, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn hp(fx: &mut SkillFixture, hp: u32) {
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.hp, a.max_hp) = (100, 1000);
            a.hp = hp;
        }
    }

    /// lv 2 at 100/1000: +500 (0.3 + 0.2 = 0.5), hp[0] = 500; no draw.
    #[test]
    fn recovery_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        hp(&mut fx, 100);
        let pc = fx.pc;
        let arg = run(&mut fx, 3415, 2, pc, pc);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(600));
        assert_eq!(arg.flag, [flag::HP_HEAL | flag::NO_DAMAGE]);
        assert_eq!(arg.hp, [500]);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3415");
    }

    /// Capped at max HP; NoRegen blocks it entirely (no affected actor).
    #[test]
    fn recovery_clamp_and_no_regen() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        hp(&mut fx, 900);
        run(&mut fx, 3415, 5, pc, pc);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(1000));
        hp(&mut fx, 100);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.buff.set(BuffFlag::NoRegen, true);
        }
        let arg = run(&mut fx, 3415, 5, pc, pc);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(100));
        assert!(arg.affected_actors.is_empty());
    }
}
