//! Monster skill 7686: a knockback arrow that stiffens the target.
//! Registered ids: 7686.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(s, d, Neutral, 1.0)`, `push_back(s, d, 3)`, then `stiff(1500)` on `d` unconditionally.
/// RNG: [`physical_attack_1` draws], then [`push_back` draws when sharing a cell].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Neutral, 1.0f32);
    push_back(w, s, d, 3);
    let b = stiff(w, arg.skill.clone(), d, 1500);
    additions::apply(w, d, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn mob_charge_arrow_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script(PHYS);
        cast(&mut fx, 7686, mob, pc, 1);
        assert_eq!(fx.rng_args().len(), 4);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 1.0, def_type: 0, overload: 1 });
        let tail: Vec<_> = tr.into_iter().filter(|t| matches!(t, Tr::PushBack { .. } | Tr::Apply { .. })).collect();
        assert_eq!(tail, [Tr::PushBack { n: 3 }, Tr::Apply { name: "Stiff".into(), target: pc, life: 1500 }]);
        fx.check_clean("7686");
    }
}
