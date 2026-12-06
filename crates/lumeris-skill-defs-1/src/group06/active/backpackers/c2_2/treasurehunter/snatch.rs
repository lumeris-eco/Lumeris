//! Treasure Hunter skill 2372: Snatch, a hit that can mark a mob.
//! Registered ids: 2372.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::catch::iai_bonus;
use crate::group06::active::backpackers::c2_2::gambler::skill_break::{is_boss_mob, weapon_element};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One `physical_attack_1` on `d` with the weapon element and factor `0.8 + 0.2 * lv + 0.1 * lv(992)`; then
/// `rnd(0, 99) < 3 * lv` and no "Snatch" on `d` → a non-boss MOB gets the inert "Snatch" marker for `i32::MAX` ms
/// (nothing reads it). RNG: [`physical_attack_1` draws] → `rnd(0, 99)` (always).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 0.8f32 + 0.2f32 * f32::from(lv) + iai_bonus(w, s);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    if w.rnd(0, 99) < 3 * i32::from(lv)
        && !additions::has(w, d, "Snatch")
        && w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob)
        && !is_boss_mob(w, d)
    {
        let b = default_buff(arg.skill.clone(), "Snatch", i32::MAX, i32::MAX, FnBehavior::default());
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};
    use crate::group06::active::backpackers::c2_2::treasurehunter::catch::tests::plain;

    /// lv 5: rate 15; 14 marks the mob, 15 does not.
    #[test]
    fn snatch_lv5_trace() {
        for (roll, hit) in [(14, true), (15, false)] {
            let mut fx = SkillFixture::new();
            plain(&mut fx);
            let mut s = PHYS.to_vec();
            s.push(roll);
            fx.script(s);
            let mob = fx.mob;
            assert_eq!(fx.cast(entry(2372), fx.pc, mob, 5), 0);
            assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
            let mut want = vec![Tr::Phys { n: 1, element: 0, atk_bonus: 0.8f32 + 0.2f32 * 5.0, def_type: 0, overload: 1 }];
            if hit {
                want.push(Tr::Apply { name: "Snatch".into(), target: mob, life: i32::MAX });
            }
            assert_eq!(fx.trace(), want);
            fx.check_clean("2372");
        }
    }
}
