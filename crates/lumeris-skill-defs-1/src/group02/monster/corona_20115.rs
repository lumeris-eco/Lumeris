//! Monster skill corona: an area fire magic attack around the target. The module name carries 20115, but the
//! skill is registered under 20155.
//! Registered ids: 20155.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_6` over the valid targets in `area(d, 200, true)`, Fire, k 20.0. RNG: `magic_attack_6` draws only.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = targets(w, s, d, 200, true);
    magic_attack_6(w, s, &list, arg, Element::Fire, 20.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// Mob → PC: the area around the PC includes the PC itself and the partner (the caster is not a valid target):
    /// one magic attack, Fire, k 20 over both, one matk draw each.
    #[test]
    fn corona_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 0]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = run(&mut fx, 20155, mob, pc, 1);
        let tr: Vec<_> = fx.trace().into_iter().filter(|t| !matches!(t, Tr::Area { .. } | Tr::Remove { .. })).collect();
        assert_eq!(tr, [Tr::Magic { n: 2, element: Element::Fire as u8, k: 20.0 }]);
        assert!(arg.affected_actors.contains(&pc) && arg.affected_actors.contains(&fx.partner));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 0)]);
        fx.check_clean("20155");
    }
}
