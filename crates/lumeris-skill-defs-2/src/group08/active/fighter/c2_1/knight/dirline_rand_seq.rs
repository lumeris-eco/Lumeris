//! Knight thrust combo: queues three follow-up hits of skill 2382.
//! Registered ids: 2381.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::skill_util::{create_auto_cast_info, is_equipment_right};
use lumeris_skill::kit::common::rh2;
use lumeris_skill::prelude::*;

/// SPEAR / RAPIER or a RIGHT_HAND2 part, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if is_equipment_right(w, s, &[ItemType::SPEAR, ItemType::RAPIER]) || rh2(w, s) { 0 } else { -5 }
}

/// Auto-casts 2382 at delay 0, 560 and 1120 ms. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    for delay in [0, 560, 1120] {
        arg.auto_cast.push(create_auto_cast_info(2382, lv, delay, 0, 0));
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    #[test]
    fn dirline_rand_seq_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2381, pc, mob, 2);
        let ac: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect();
        assert_eq!(ac, [(2382, 2, 0), (2382, 2, 560), (2382, 2, 1120)]);
        assert!(fx.trace().is_empty());
    }

    #[test]
    fn dirline_rand_seq_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2381, pc, mob, 1).0, -5);
    }
}
