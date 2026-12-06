//! Marionette skill 5504: flame whip, an area fire magic attack around the caster.
//! Registered ids: 5504.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_6` over the valid targets in `area(s, 300, false)`, Fire, k 2.0.
/// RNG: `magic_attack_6` draws only.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = targets(w, s, s, 300, false);
    magic_attack_6(w, s, &list, arg, Element::Fire, 2.0);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// The PC's area magic attack over its valid targets: returns the Magic trace entry.
    pub(crate) fn area_magic(id: u32, script: &[i32]) -> Vec<Tr> {
        let mut fx = SkillFixture::new();
        fx.script(script.to_vec());
        let pc = fx.pc;
        run(&mut fx, id, pc, pc, 1);
        let tr: Vec<_> = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. })).collect();
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean(&id.to_string());
        tr
    }

    /// The fixture mob is the one valid target: magic attack, Fire, k 2.0.
    #[test]
    fn m_flame_whip_trace() {
        let tr = area_magic(5504, &[0, 6000]);
        assert_eq!(tr.first(), Some(&Tr::Magic { n: 1, element: Element::Fire as u8, k: 2.0 }));
    }
}
