//! Shaman skill 3044 (and mob skill 7729): Earth Blast, an Earth blast around the target.
//! Registered ids: 3044, 7729.

use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::cold_blast::{BLAST, blast};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Earth blast around `d`; the mob variant forces level 3. RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    blast(w, s, d, arg, if mob_use { 3 } else { lv }, Element::Earth, &BLAST);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// lv 2 with two targets: factor 1.8 / 2 each.
    #[test]
    fn earth_blast_lv2_two_targets() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        mob_at(&mut fx, 10150, 10100);
        fx.script([MAG, MAG].concat());
        assert_eq!(cast(&mut fx, 3044, pc, mob, 2).0, 0);
        assert_eq!(fx.rng_args().len(), 4);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Magic { n: 2, element: Element::Earth as u8, k: 1.8f32 / 2.0 }), "{tr:?}");
        fx.check_clean("3044");
    }

    /// No valid target (a lone mob on itself): the empty magic attack returns at once (no draw).
    #[test]
    fn earth_blast_no_target() {
        let mut fx = SkillFixture::new();
        let far = mob_at(&mut fx, 20050, 20050);
        fx.script([]);
        proc_only(&mut fx, 3044, far, far, 1);
        assert!(fx.rng_args().is_empty());
    }

    /// 7729 (mob): level forced to 3.
    #[test]
    fn earth_blast_mob_level() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 7729, mob, pc, 1);
        let n_k = fx.trace().iter().find_map(|t| match t { Tr::Magic { n, k, .. } => Some((*n, *k)), _ => None });
        let (n, k) = n_k.expect("one MagicAttack");
        assert!((k * n as f32 - 2.5).abs() < 1e-4, "{n} x {k}");
    }
}
