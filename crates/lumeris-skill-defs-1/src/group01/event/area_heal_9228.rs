//! Event skill 9228: area heal.
//! Registered ids: 9228.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::{DefType, magic_attack_8};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Level is forced to 5, factor `-(1 + 0.4*5) + cardinal_rank`; every PC within 100 of the caster (self included) is
/// healed by `magic_attack_8(IgnoreAll, Holy)`. RNG: [`magic_attack_8` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(rank) = w.resolve(s).map(|a| a.actor.status.cardinal_rank) else { return };
    let factor = -(1f32 + 0.4f32 * 5f32) + rank;
    let list: Vec<_> = area::area(w, s, 100, true)
        .into_iter()
        .filter(|&a| w.resolve(a).is_some_and(|a| a.actor.actor_type() == ActorType::Pc))
        .collect();
    magic_attack_8(w, s, &list, arg, DefType::IgnoreAll, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[test]
    fn area_heal_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 6000]);
        let e = ROWS.iter().find(|e| e.id == 9228).expect("9228 registered");
        let pc = fx.pc;
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        assert_eq!(fx.trace().first(), Some(&Tr::Magic { n: 1, element: Element::Holy as u8, k: -3.0 }));
    }
}
