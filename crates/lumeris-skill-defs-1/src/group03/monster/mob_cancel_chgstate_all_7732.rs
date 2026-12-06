//! Monster skill 7732: strips the additions of everything around the caster.
//! Registered ids: 7732.

use lumeris_map_core::combat::additions::{self, BaseKind};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every actor within 100 of the caster that is a valid attack target rolls `rnd(0, 99) < 30`; on success every
/// addition that is not a passive is removed if it is activated, in the order of the addition map.
/// RNG: one `rnd(0, 99)` per valid target, in area order.
// intentional: buffs and debuffs alike are removed
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    for act in area::area(w, s, 100, false) {
        // removal roll, drawn only after the target check passes
        if !check_valid_attack_target(w, s, act) || w.rnd(0, 99) >= 30 {
            continue;
        }
        let names: Vec<String> = w
            .resolve(act)
            .map(|a| a.actor.status.additions.keys().map(str::to_owned).collect())
            .unwrap_or_default();
        let will_be_removed: Vec<String> =
            names.into_iter().filter(|n| additions::get(w, act, n).is_some_and(|b| b.core.kind != BaseKind::Passive)).collect();
        for n in will_be_removed {
            if additions::get(w, act, &n).is_some_and(|b| b.core.activated) {
                additions::remove(w, act, &n);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::{default_passive_skill, poison};
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC roll 29: its Poison goes, its passive stays; partner roll 30 keeps everything.
    #[test]
    fn mob_cancel_chgstate_all_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.t.step(|w| {
            for k in [pc, partner] {
                let b = poison(w, None, k, 60000);
                additions::apply(w, k, b);
            }
            additions::apply(w, pc, default_passive_skill(None, "SomePassive", true));
        });
        fx.trace();
        fx.script([29, 30]);
        cast(&mut fx, 7732, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99); 2]);
        assert_eq!(fx.trace(), [Tr::Remove { name: "Poison".into() }]);
        assert_eq!(adds(&fx, pc), ["SomePassive"]);
        assert_eq!(adds(&fx, partner), ["Poison"]);
        fx.check_clean("7732");
    }
}
