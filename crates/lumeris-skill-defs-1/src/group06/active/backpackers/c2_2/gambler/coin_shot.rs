//! Gambler skill: coin shot (pays gold for a physical hit).
//! Registered ids: 2375.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

use super::skill_break::weapon_element;

const FACTOR: [f32; 6] = [0.0, 2.5, 3.5, 4.5, 5.5, 7.5];
const GOLD: [u32; 6] = [0, 500, 700, 900, 1100, 1500];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// With more than `GOLD[lv]` gold the PC pays `GOLD[lv]` and hits `d` with `physical_attack_1` (weapon element,
/// factor `FACTOR[lv]`); otherwise nothing. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&factor) = FACTOR.get(usize::from(lv)) else { return };
    // a non-PC caster does nothing
    let Ok(pc) = w.pc_mut(s) else { return };
    let Some(&gold) = GOLD.get(usize::from(lv)) else { return };
    if pc.gold() > i64::from(gold) {
        pc.set_gold(pc.gold() - i64::from(gold));
        let element = weapon_element(w, s);
        physical_attack_1(w, s, d, arg, element, factor);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    fn gold(fx: &mut SkillFixture, g: Option<i64>) -> i64 {
        let pc = fx.pc;
        let p = fx.t.w.pc_mut(pc).expect("pc");
        if let Some(g) = g {
            p.set_gold(g);
        }
        p.gold()
    }

    /// lv 1: 501 gold > 500 pays 500 and hits with 2.5.
    #[test]
    fn coin_shot_lv1_trace() {
        let mut fx = SkillFixture::new();
        gold(&mut fx, Some(501));
        fx.script(PHYS);
        assert_eq!(fx.cast(entry(2375), fx.pc, fx.mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 2.5, def_type: 0, overload: 1 }]);
        assert_eq!(gold(&mut fx, None), 1);
        fx.check_clean("2375");
    }

    /// Exactly 500 gold is not more than 500: nothing (strict compare).
    #[test]
    fn coin_shot_not_enough_gold() {
        let mut fx = SkillFixture::new();
        gold(&mut fx, Some(500));
        fx.script([]);
        fx.cast(entry(2375), fx.pc, fx.mob, 1);
        assert!(fx.trace().is_empty());
        assert_eq!(gold(&mut fx, None), 500);
    }

    /// A partner caster does nothing.
    #[test]
    fn coin_shot_non_pc_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (p, m) = (fx.partner, fx.mob);
        let mut arg = fx.arg(2375, 1, p, m);
        fx.t.step(|w| proc(w, p, m, &mut arg, 1));
        assert!(fx.trace().is_empty());
    }
}
