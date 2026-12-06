//! Blademaster double cut: queues two follow-up hits of skill 2380.
//! Registered ids: 2379.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::skill_util::{create_auto_cast_info, is_equipment_right};
use lumeris_skill::kit::common::rh2;
use lumeris_skill::prelude::*;

/// SWORD / SHORT_SWORD / AXE or a RIGHT_HAND2 part, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let ok = is_equipment_right(w, s, &[ItemType::SWORD, ItemType::SHORT_SWORD, ItemType::AXE]) || rh2(w, s);
    if ok { 0 } else { -5 }
}

/// Auto-casts 2380 at delay 0 and 500 ms. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.auto_cast.push(create_auto_cast_info(2380, lv, 0, 0, 0));
    arg.auto_cast.push(create_auto_cast_info(2380, lv, 500, 0, 0));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    #[test]
    fn double_cut_down_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2379, pc, mob, 3);
        let ac: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect();
        assert_eq!(ac, [(2380, 3, 0), (2380, 3, 500)]);
        assert!(fx.trace().is_empty());
    }

    #[test]
    fn double_cut_down_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2379, pc, mob, 1).0, -5);
    }
}
