//! Royal Dealer skill Time Is Money: an area attack that grows stronger with the caster's gold.
//! Registered ids: 2559.

use lumeris_map_core::combat::damage::{DefType, physical_attack_6};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `{0,5,6,7,8.5,10}[lv]` plus the gold tier (the gold is not spent).
fn factor(gold: i64, lv: u8) -> Option<f32> {
    let mut f = *[0.0f32, 5.0, 6.0, 7.0, 8.5, 10.0].get(usize::from(lv))?;
    f += match gold {
        90_000_000.. => 25.0,
        50_000_000.. => 22.0,
        5_000_000.. => 19.0,
        500_000.. => 14.0,
        50_000.. => 10.0,
        _ => 0.0,
    };
    Some(f)
}

/// The valid attack targets within 250 of `d` (`d` included) take `physical_attack_6(Def, weapon element, index 0, f,
/// false, 0, false, hit bonus 20, critical bonus 0)`. RNG: [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a non-PC caster has no gold and does nothing
    let Ok(gold) = w.pc(s).map(|p| p.gold()) else { return };
    // intentional: a level past the table ends the skill here
    let Some(f) = factor(gold, lv) else { return };
    let list = area::targets(w, s, d, 250, true);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_6(w, s, &list, arg, DefType::Def, element, 0, f, false, 0.0, false, 20, 0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, phys, run};

    #[test]
    fn time_is_money_gold_tiers() {
        let got: Vec<_> = [0, 49_999, 50_000, 500_000, 5_000_000, 50_000_000, 90_000_000].map(|g| factor(g, 1).unwrap_or(-1.0)).to_vec();
        assert_eq!(got, [5.0, 5.0, 15.0, 19.0, 24.0, 27.0, 30.0]);
    }

    /// lv 1, no gold: one `physical_attack_6` of k 5 on the mob.
    #[test]
    fn time_is_money_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 2559, 1, pc, mob), 0);
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 2559, 1, pc, mob);
        assert_eq!(fx.trace().get(1), Some(&phys(1, 5.0, 6)));
    }
}
