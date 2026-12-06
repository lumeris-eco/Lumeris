//! Treasure Hunter skill 2337: Catch, drags the target onto the caster; also the rope helpers of the whip skills.
//! Registered ids: 2337.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::right_or_hand2;
use crate::group06::active::backpackers::c2_2::gambler::skill_break::is_boss_mob;


/// The Treasure Hunter rope check: a rope in the right hand, or any item in RIGHT_HAND2.
pub(crate) fn rope(w: &World, s: ActorKey) -> bool {
    right_or_hand2(w, s, ItemType::ROPE)
}

/// Rope check (-5), then a boss MOB target -14 (skills 2336 and 2337). No target passes here; the cast then fails
/// with -11 before `proc`.
pub(crate) fn rope_no_boss(w: &World, s: ActorKey, d: Option<ActorKey>) -> i32 {
    if !rope(w, s) {
        return -5;
    }
    if d.is_some_and(|d| is_boss_mob(w, d)) { -14 } else { 0 }
}

/// Drags `d` onto the caster's cell: a start move keeping `d`'s direction, speed 20000, `BATTLE_MOTION`.
pub(crate) fn drag(w: &mut World, s: ActorKey, d: ActorKey) {
    let (Some((x, y)), Some(dir)) = (w.resolve(s).map(|a| (a.actor.x, a.actor.y)), w.resolve(d).map(|a| a.actor.dir)) else { return };
    move_actor(w, MoveKind::Start, d, [x, y, 0], dir, 20000, true, MoveType::BATTLE_MOTION);
}

/// `0.1 * lvmax(992)` over the dual-job and third-job skill lists for a PC caster (the Blademaster Iai bonus of the
/// whip skills).
pub(crate) fn iai_bonus(w: &World, s: ActorKey) -> f32 {
    w.pc(s).map_or(0f32, |pc| 0.1f32 * f32::from(lvmax(pc, 992, &[SkillList::Skills3])))
}

/// Needs a rope, else -5; a boss mob target gives -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    rope_no_boss(w, s, d)
}

/// The 1000 ms stiff for `d` is built first, `d` is dragged to the caster, then the stiff is applied. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = stiff(w, arg.skill.clone(), d, 1000);
    drag(w, s, d);
    additions::apply(w, d, b);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::tests::hand2;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    pub(crate) fn at(fx: &SkillFixture, k: ActorKey) -> Option<(i16, i16)> {
        fx.t.w.actor(k).ok().map(|a| (a.x, a.y))
    }

    /// Gives the fixture mob a `MobData` of `ty` (the PC view of a moving mob needs one).
    pub(crate) fn mob_type(fx: &mut SkillFixture, ty: lumeris_db::mob::MobType) {
        let mob = fx.mob;
        if let Some(m) = fx.t.w.actor_mut(mob).ok().and_then(|a| a.as_mob_mut()) {
            m.base_data = Some(std::sync::Arc::new(lumeris_db::mob::MobData { mob_type: ty, ..lumeris_db::mob::MobData::default() }));
        }
    }

    pub(crate) fn boss(fx: &mut SkillFixture) {
        mob_type(fx, lumeris_db::mob::MobType::CC_BOSS);
    }

    /// A non-boss fixture mob with data.
    pub(crate) fn plain(fx: &mut SkillFixture) {
        mob_type(fx, lumeris_db::mob::MobType::ANIMAL);
    }

    #[test]
    fn catch_try_cast_boss() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        boss(&mut fx);
        fx.script([]);
        assert_eq!(fx.cast(entry(2337), fx.pc, fx.mob, 1), -14);
    }

    /// The mob lands on the caster's cell and is stiffened for 1000 ms.
    #[test]
    fn catch_trace() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        plain(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_ne!(at(&fx, pc), at(&fx, mob));
        fx.script([]);
        assert_eq!(fx.cast(entry(2337), pc, mob, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Stiff".into(), target: mob, life: 1000 }]);
        assert_eq!(at(&fx, mob), at(&fx, pc));
        fx.check_clean("2337");
    }

    #[test]
    fn catch_try_cast_no_rope() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2337), fx.pc, fx.mob, 1), -5);
    }
}
