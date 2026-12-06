//! Monster skill 7875: silences around the caster and may break possession.
//! Registered ids: 7875.

use lumeris_db::global::PossessionPosition;
use lumeris_map_core::combat::additions::{self, concrete::silence};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, possession_cancel};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 200 of the caster: a silence roll at 50 applies `silence(3000)`; then, for a
/// PC, `rnd(0, 99) < 50` cancels its possession (`possession_cancel(pc, None)`).
/// RNG per target: the silence roll (`rnd(0, 99)`), then one `rnd(0, 99)` for a PC only.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let rate = 50;
    for act in area::targets(w, s, s, 200, false) {
        // silence roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Silence, rate) {
            let b = silence(w, arg.skill.clone(), act, 3000);
            additions::apply(w, act, b);
        }
        // possession-cancel roll (PC only)
        if w.pc(act).is_ok() && w.rnd(0, 99) < rate {
            possession_cancel(w, act, PossessionPosition::None);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC: Silence 49 (applied), cancel roll 50 (kept); partner: Silence 50 (not), no cancel roll.
    #[test]
    fn human_seele_guerrilla_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([49, 50, 50]);
        cast(&mut fx, 7875, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99); 3]);
        assert_eq!(
            fx.trace(),
            [Tr::Area { center: MOB_POS, r: 200, n: 2 }, Tr::Apply { name: "Silence".into(), target: pc, life: 3000 }]
        );
        fx.check_clean("7875");
    }
}
