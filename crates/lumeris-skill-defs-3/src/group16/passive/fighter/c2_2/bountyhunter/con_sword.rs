//! Bounty Hunter skill 956: Con Sword, a combo passive for swords and rapiers.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::apply_passive;
use crate::group16::passive::fighter::c2_1::knight::con_spear::{end, start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PCs only: applies the passive "ConSword", active with a SWORD, SHORT_SWORD or RAPIER in the right hand. Start and
/// end are `con_spear`'s (combo rate `±2 * lv`, combo count 2/1). The defensive block of the physical attack (a
/// `20 * lv` per-mille roll that cancels the hit) only checks that the addition exists. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = is_equipment_right(w, s, &[ItemType::SWORD, ItemType::SHORT_SWORD, ItemType::RAPIER]);
    apply_passive(w, s, arg, "ConSword", on, start, end);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{run, traced};

    /// Empty hands: stored inactive (the defensive block still finds the addition); a mob gets nothing.
    #[test]
    fn con_sword_trace() {
        let mut fx = SkillFixture::new();
        traced(&mut fx, 956, 10, "ConSword", false);
        let mob = fx.mob;
        run(&mut fx, 956, mob, mob, 1);
        assert!(fx.trace().is_empty());
    }

    /// intentional: `combo_skill` is assigned, not stacked, so with ConClaw active (3, rate 30) a ConSword start and
    /// end leaves combo 1 while ConClaw's rate is still there.
    #[test]
    fn con_sword_end_resets_combo() {
        use lumeris_db::skill::Skill;
        use lumeris_map_core::combat::additions::{AdditionCore, BaseKind};

        use crate::group16::passive::fighter::c2_1::assassin::con_claw::combo;
        use crate::group16::passive::fighter::c2_1::knight::con_spear::{end, start};

        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        combo(fx.w(), pc, 30, 3);
        let mut c = AdditionCore::new("ConSword", BaseKind::Passive, Some(Skill { level: 1, ..Default::default() }), 0, 0);
        start(fx.w(), pc, &mut c);
        end(fx.w(), pc, &mut c);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.status.combo_skill, a.status.combo_rate_skill)).ok(), Some((1, 30)));
    }
}
