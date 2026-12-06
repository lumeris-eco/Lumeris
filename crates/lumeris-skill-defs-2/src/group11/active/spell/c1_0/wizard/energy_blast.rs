//! Wizard skill Energy Blast: a neutral blast split among its targets; 7759 is the mob variant.
//! Registered ids: 3127, 7759.

use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::cold_blast::blast;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// `blast` with Neutral; the mob variant forces level 5. RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    blast(w, s, d, arg, if mob_use { 5 } else { lv }, Element::Neutral, &ENERGY);
}

/// Factors by level 1..5 (any other level is 0).
const ENERGY: [f32; 5] = [1.9, 2.6, 3.4, 4.1, 4.8];

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// lv 2 with two targets: factor 2.6 / 2 each.
    #[test]
    fn energy_blast_lv2_two_targets() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        mob_at(&mut fx, 10150, 10100);
        fx.script([MAG, MAG].concat());
        assert_eq!(cast(&mut fx, 3127, pc, mob, 2).0, 0);
        assert_eq!(fx.rng_args().len(), 4);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Magic { n: 2, element: Element::Neutral as u8, k: 2.6f32 / 2.0 }), "{tr:?}");
        fx.check_clean("3127");
    }

    /// No valid target (a lone mob on itself): the empty magic attack returns at once (no draw).
    #[test]
    fn energy_blast_no_target() {
        let mut fx = SkillFixture::new();
        let far = mob_at(&mut fx, 20050, 20050);
        fx.script([]);
        proc_only(&mut fx, 3127, far, far, 1);
        assert!(fx.rng_args().is_empty());
    }

    /// 7759 (mob): level forced to 5.
    #[test]
    fn energy_blast_mob_level() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 7759, mob, pc, 1);
        let n_k = fx.trace().iter().find_map(|t| match t { Tr::Magic { n, k, .. } => Some((*n, *k)), _ => None });
        let (n, k) = n_k.expect("one MagicAttack");
        assert!((k * n as f32 - 4.8).abs() < 1e-4, "{n} x {k}");
    }
}
