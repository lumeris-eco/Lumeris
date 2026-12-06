//! Shaman skill 3020: Lightning Blast, a Wind blast around the target.
//! Registered ids: 3020.

use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::cold_blast::{BLAST, blast};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Wind blast around `d`. RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    blast(w, s, d, arg, lv, Element::Wind, &BLAST);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;
    use super::*;

    /// lv 2 with two targets: factor 1.8 / 2 each.
    #[test]
    fn lightning_blast_lv2_two_targets() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        mob_at(&mut fx, 10150, 10100);
        fx.script([MAG, MAG].concat());
        assert_eq!(cast(&mut fx, 3020, pc, mob, 2).0, 0);
        assert_eq!(fx.rng_args().len(), 4);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Magic { n: 2, element: Element::Wind as u8, k: 1.8f32 / 2.0 }), "{tr:?}");
        fx.check_clean("3020");
    }

    /// No valid target (a lone mob on itself): the empty magic attack returns at once (no draw).
    #[test]
    fn lightning_blast_no_target() {
        let mut fx = SkillFixture::new();
        let far = mob_at(&mut fx, 20050, 20050);
        fx.script([]);
        proc_only(&mut fx, 3020, far, far, 1);
        assert!(fx.rng_args().is_empty());
    }
}
