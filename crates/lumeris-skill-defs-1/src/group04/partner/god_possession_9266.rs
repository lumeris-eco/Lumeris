//! Partner skill 9266: god possession, starts the timed boost of the equipped item that grants this skill.
//! Registered ids: 9266.

use lumeris_db::data::gd;
use lumeris_map_core::partner::managers::god_possession_start;
use lumeris_skill::prelude::*;

/// Length of the god possession boost, in minutes.
const DURATION_MIN: u32 = 30;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC with an equipped item whose `possible_skill` is this skill starts the 30-minute boost of that item.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // an arg without a skill does nothing
    let Some(id) = arg.skill.as_ref().map(|k| k.id()) else { return };
    let Ok(pc) = w.pc(s) else { return };
    let items = &gd().items.items;
    // the first match in equipment slot order wins; this only matters with two equipped items granting the
    // same skill
    let item_id = pc
        .inventory
        .equipments()
        .iter()
        .flatten()
        .map(|i| i.base_data(items))
        .find(|b| u32::from(b.possible_skill) == id)
        .map_or(0, |b| b.id);
    if item_id == 0 {
        return;
    }
    god_possession_start(w, s, item_id, DURATION_MIN);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group04::partner::partner_support_skills::common::fcast;

    /// No equipped item grants 9266: nothing happens. A partner caster is ignored.
    #[test]
    fn god_possession_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 9266, pc, pc, 1);
        fcast!(fx, 9266, partner, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
        assert!(!lumeris_map_core::combat::additions::has(&fx.t.w, fx.pc, "GodPossession"));
    }
}
