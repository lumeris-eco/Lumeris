//! Monster skill 7747: knocks back and confuses everything around the caster.
//! Registered ids: 7748.

use lumeris_map_core::combat::additions::{self, concrete::confuse};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, push_back};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 100 of the caster is pushed back 4 steps, then a confusion roll at 30
/// applies `confuse(3000)`; then `physical_attack_2(list, Neutral, 1.0)` hits them all.
/// RNG per target: [`push_back` draws when sharing a cell], then the confusion roll; then [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 100, false);
    for &act in &list {
        push_back(w, s, act, 4);
        // confusion roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, 30) {
            let b = confuse(w, arg.skill.clone(), act, 3000);
            additions::apply(w, act, b);
        }
    }
    physical_attack_2(w, s, &list, arg, Element::Neutral, 1.0f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC: pushed 4, Confuse roll 29 applies; partner: pushed 4, roll 30 fails; then one physical attack over both.
    #[test]
    fn mob_charge_circle_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        // the confused PC changes the physical attack draw list (debuff bonus); only the skill's own draws are scripted
        fx.script([29, 30]);
        fx.t.w.rng_test.strict = false;
        cast(&mut fx, 7748, mob, pc, 1);
        assert_eq!(fx.rng_args()[..2], [(0, 99); 2]);
        assert_eq!(
            fx.trace()[..5],
            [
                Tr::Area { center: MOB_POS, r: 100, n: 2 },
                Tr::PushBack { n: 4 },
                Tr::Apply { name: "Confuse".into(), target: pc, life: 3000 },
                Tr::PushBack { n: 4 },
                Tr::Phys { n: 2, element: Element::Neutral as u8, atk_bonus: 1.0, def_type: 0, overload: 2 },
            ]
        );
        fx.check_clean("7748");
    }
}
