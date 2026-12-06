//! Partner skill 6890: area freeze and water physical hit around the caster.
//! Registered ids: 6890.

use lumeris_map_core::combat::additions::{self, concrete::freeze};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid attack targets within 150 of the caster (self excluded) each get
/// `can_addition_apply_default(Frozen, 40)` → `freeze(3000)`; then `physical_attack_2` with Water, factor 6.0.
/// RNG: per target one `rnd(0, 99)` → [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 150, false);
    for &act in &list {
        if can_addition_apply_default(w, s, act, DefaultAdditions::Frozen, 40) {
            let b = freeze(w, arg.skill.clone(), act, 3000);
            additions::apply(w, act, b);
        }
    }
    physical_attack_2(w, s, &list, arg, Element::Water, 6.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PC_MOB, fcast};

    #[test]
    fn urayahachinototo_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0].into_iter().chain(PHYS_PC_MOB));
        fcast!(fx, 6890, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: PC_POS, r: 150, n: 2 },
                Tr::Apply { name: "Frozen".into(), target: fx.mob, life: 3000 },
                Tr::Phys { n: 1, element: Element::Water as u8, atk_bonus: 6.0, def_type: 0, overload: 2 },
            ]
        );
    }
}
