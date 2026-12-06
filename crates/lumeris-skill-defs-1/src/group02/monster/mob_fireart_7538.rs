//! Monster skill Mob Fireart: fire magic around the caster, the caster included.
//! Registered ids: 7538.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_6` with element `e`, factor 2.0, on the valid targets within 100 of the caster plus the caster
/// itself, last in the list. intentional: the caster always hits (or heals) itself, so the packet always goes out.
/// RNG: only the magic attack draws.
pub(crate) fn art(w: &mut World, s: ActorKey, arg: &mut SkillArg, e: Element) {
    let mut list = targets(w, s, s, 100, false);
    list.push(s);
    magic_attack_6(w, s, &list, arg, e, 2.0);
}

/// `art` with Fire. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    art(w, s, arg, Element::Fire);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// Mob caster: the adjacent PC and partner (valid, area order), then the caster itself; one matk draw each.
    pub(crate) fn art_case(id: u32, e: Element) {
        let mut fx = SkillFixture::new();
        fx.script([0, 0, 0]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = run(&mut fx, id, mob, pc, 1);
        let tr: Vec<_> = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. })).collect();
        assert_eq!(tr.first(), Some(&Tr::Magic { n: 3, element: e as u8, k: 2.0 }));
        assert_eq!(arg.affected_actors, [pc, fx.partner, mob]);
        fx.rng_args();
        fx.check_clean(&id.to_string());
    }

    #[test]
    fn mob_fireart_trace() {
        art_case(7538, Element::Fire);
    }
}
