//! Gambler skill: arcana card (casts one of the arcana card skills at random).
//! Registered ids: 2433.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

const NEXT: [u32; 4] = [2432, 2431, 2434, 2435];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Queues a random `NEXT` entry as an auto-cast at `lv`, delay 0.
/// RNG: one `rnd(0, 3)` draw.
// intentional (the client sees it): 2432 and 2431 are the treasure hunter's whip skills, as there is no arcana
// 2 or 3 skill, so those picks fail the skill-use check; `rnd` includes both bounds, so 2435 can come up too.
pub fn proc(w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let i = w.rnd(0, 3); // the pick
    let Some(&id) = usize::try_from(i).ok().and_then(|i| NEXT.get(i)) else { return };
    arg.auto_cast.push(create_auto_cast_info(id, lv, 0, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    fn pick(v: i32) -> Vec<(u32, u8, i32)> {
        let mut fx = SkillFixture::new();
        fx.script([v]);
        let (pc, e) = (fx.pc, entry(2433));
        let mut arg = fx.arg(2433, 4, pc, pc);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 4));
        assert_eq!(fx.rng_args(), [(0, 3)]);
        assert!(fx.trace().is_empty());
        arg.auto_cast.iter().map(|i| (i.skill_id, i.level, i.delay)).collect()
    }

    /// intentional: 0 → 2432, 1 → 2431 (whip ids), 2 → 2434, 3 → 2435.
    #[test]
    fn sum_arcana_card_picks_whip_ids() {
        assert_eq!(pick(0), [(2432, 4, 0)]);
        assert_eq!(pick(1), [(2431, 4, 0)]);
        assert_eq!(pick(2), [(2434, 4, 0)]);
        assert_eq!(pick(3), [(2435, 4, 0)]);
    }
}
