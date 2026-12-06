//! Elemental Wrath: fire, water, wind and earth magic summed into one hit on every target around the cast cell.
//! Registered ids: 3319.

use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, cause_damage};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, show_vessel};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

const FACTOR: [f32; 6] = [0.0, 1.4, 1.85, 2.325, 2.775, 3.25];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The valid attack targets within 300 of the cast cell (invisible included) each take the sum of four
/// `calc_damage_1` results (MDef; Fire, Water, Wind, Earth; 100; `FACTOR[lv]`) through `cause_damage` and
/// `show_vessel`; `affected_actors` stays empty. Random draws: those of `calc_damage_1`, four times per target.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&factor) = FACTOR.get(usize::from(lv)) else { return };
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let list: Vec<_> = area::area_xy(w, map_id, x, y, 300, true).into_iter().filter(|&a| check_valid_attack_target(w, s, a)).collect();
    for i in list {
        if !check_valid_attack_target(w, s, i) {
            continue;
        }
        let mut dmg = 0i32;
        for e in [Element::Fire, Element::Water, Element::Wind, Element::Earth] {
            dmg = dmg.wrapping_add(calc_damage_1(w, false, s, i, Some(arg), DefType::MDef, e, 100, factor, 0.0));
        }
        cause_damage(w, s, i, dmg, false);
        show_vessel(w, i, dmg, 0, 0, AttackResult::Hit);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1 at the mob's cell: four damage calculations, one `cause_damage`; the arg keeps no affected actor.
    #[test]
    fn elemental_wrath_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (1_000_000, 1_000_000);
        }
        // per damage calculation: four (1, 100) hit/crit rolls and the matk roll; the weapon-wear roll once in
        // `cause_damage`
        fx.script([[50, 50, 50, 50, 0]; 4].concat().into_iter().chain([6000]));
        let (r, a) = cast_with(&mut fx, 3319, pc, mob, 1, |a| (a.x, a.y) = (229, 27));
        assert_eq!(r, 0);
        let one = [(1, 100), (1, 100), (1, 100), (1, 100), (0, 0)];
        assert_eq!(fx.rng_args(), [one; 4].concat().into_iter().chain([(0, 6000)]).collect::<Vec<_>>());
        assert!(a.affected_actors.is_empty());
        fx.check_clean("3319");
    }
}
