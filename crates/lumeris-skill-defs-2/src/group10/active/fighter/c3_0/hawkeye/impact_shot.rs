//! Hawkeye skill 2538: Impact Shot, a ranged blast that stuns around the target and knocks the caster back.
//! Registered ids: 2538.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{
    DefaultAdditions, can_addition_apply_default, check_pc_long_attack, pc_arrow_and_bullet_down, push_back_speed,
};
use lumeris_map_core::events::MoveType;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;

const FACTOR: [f32; 6] = [0.0, 9.0, 9.5, 10.0, 10.5, 11.0];
const MOVENUM: [i32; 6] = [0, 0, 2, 3, 4, 5];
const STUN_TIME: [i32; 6] = [0, 2500, 3500, 3500, 4500, 5000];

/// Needs a ranged weapon with ammunition; see `check_pc_long_attack`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_long_attack(w, s, 1)
}

/// Uses one arrow or bullet; every valid target of `area::targets(d, 100)` gets a stun check at `50 + 5 * lv` →
/// stun `STUN_TIME[lv]` ms; then STAB and one physical attack on the list with `FACTOR[lv]`; at lv > 1 the caster is
/// pushed `MOVENUM[lv]` cells away from `d` (`MoveType::VANISH`, speed 20000), skipping the "FortressCircleSEQ" /
/// "SolidBody" immunity that `push_back` checks.
/// RNG: per target the stun check's `rnd(0, 99)` → [`physical_attack_2` draws] → [`push_back_speed` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_arrow_and_bullet_down(w, s, 1);
    let l = usize::from(lv);
    // a level above 5 is past the tables and does nothing more
    let (Some(&factor), Some(&movenum), Some(&stun_time)) = (FACTOR.get(l), MOVENUM.get(l), STUN_TIME.get(l)) else {
        return;
    };
    let affected = area::targets(w, s, d, 100, true);
    for &item in &affected {
        // stun check: one draw per target
        if can_addition_apply_default(w, s, item, DefaultAdditions::Stun, 5 * i32::from(lv) + 50) {
            let b = stun(w, arg.skill.clone(), item, stun_time);
            additions::apply(w, item, b);
        }
    }
    arg.attack_type = AttackType::Stab as u8;
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &affected, arg, e, factor);
    if lv > 1 {
        push_back_speed(w, d, s, movenum, 20000, MoveType::VANISH);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn impact_shot_try_cast_needs_a_long_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2538, 1, pc, mob), -5);
    }

    /// lv 2: stun roll 59 (< 60) stuns the mob 3500 ms; STAB physical attack k 9.5; the caster is pushed 2 cells west.
    #[test]
    fn impact_shot_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let x0 = fx.t.w.actor(pc).map(|a| a.x).expect("pc");
        fx.script([59, 6, 10, 40, 17, 0, 6000]);
        let arg = run(&mut fx, 2538, 2, pc, mob);
        assert_eq!(arg.attack_type, AttackType::Stab as u8);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Stun".into(), target: mob, life: 3500 }));
        assert!(tr.iter().any(|t| matches!(t, Tr::Phys { n: 1, atk_bonus, .. } if *atk_bonus == 9.5)));
        assert!(fx.t.w.actor(pc).map(|a| a.x).expect("pc") < x0);
        fx.rng_args();
    }
}
