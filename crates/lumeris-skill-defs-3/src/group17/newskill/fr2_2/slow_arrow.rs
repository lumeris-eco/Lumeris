//! Slow Arrow: a blunt arrow hit that slows the target.
//! Registered ids: 26020.

use lumeris_db::global::{AbnormalStatus, AttackType};
use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::addition_apply;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::{hp_damage, weapon_element};

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW `physical_attack_1` with the weapon element and factor 1.4; on HP_DAMAGE `life = addition_apply(100,
/// 6..10 s, MoveSpeedDown resistance)` → MoveSpeedDown. RNG: [`physical_attack_1` draws] → one `addition_apply`
/// roll `rnd(0, 99)` (only on HP_DAMAGE).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.attack_type = AttackType::Blow as u8;
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, 1.4);
    if !hp_damage(arg) {
        return;
    }
    let life = match lv {
        1..=5 => 5000 + 1000 * i32::from(lv),
        _ => 0,
    };
    let life = addition_apply(w, s, d, 100, life, Some(AbnormalStatus::MoveSpeedDown), 0);
    if life > 0 {
        let b = move_speed_down(w, arg.skill.clone(), d, life);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    /// lv 1, apply roll 0: MoveSpeedDown 6 s.
    #[test]
    fn slow_arrow_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain([0]));
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").status.hit_magic = 100;
        let (r, a) = cast(&mut fx, 26020, pc, mob, 1);
        assert_eq!((r, a.attack_type), (0, AttackType::Blow as u8));
        assert_eq!(fx.trace()[1..], [Tr::Apply { name: "MoveSpeedDown".into(), target: mob, life: 6000 }]);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        fx.check_clean("26020");
    }

    /// A PC target of a mob caster gets MoveSpeedDown.
    #[test]
    fn slow_arrow_edge_pc_target() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS.into_iter().chain([0]));
        let (mob, pc) = (fx.mob, fx.pc);
        fx.t.w.actor_mut(mob).expect("mob").status.hit_magic = 100;
        let a = proc_only(&mut fx, 26020, mob, pc, 1);
        assert!(hp_damage(&a));
        assert_eq!(fx.trace()[1..], [Tr::Apply { name: "MoveSpeedDown".into(), target: pc, life: 6000 }]);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        fx.check_clean("26020 mob");
    }
}
