//! Energy One (weapon skill): a neutral magic shot at one target.
//! Registered ids: 20002.

use lumeris_db::item::EquipSlot;
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::{EventType, MapEventArgs};
use lumeris_map_core::pc::info::send_actor_hpmpsp;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

/// 0 for a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// ATTACK `{s_actor = s, type 0xFF, affected [s]}` to everyone who sees the caster; MP clamped to max MP;
/// `send_actor_hpmpsp(s)` to the caster; a neutral magic attack (x0.8) on `d`. The skill adds no MP and ignores
/// the right-hand weapon's matk. RNG: the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // only a PC caster does anything; any other caster does nothing at all
    let Ok(pc) = w.pc(s) else { return };
    let mut arg2 = SkillArg { s_actor: pc.actor_id.0, attack_type: 0xFF, affected_actors: vec![s], ..SkillArg::default() };
    arg2.init();
    broadcast(w, EventType::Attack, Some(&MapEventArgs::Skill(Box::new(arg2))), s, true);
    // without a right-hand item the skill stops here, after the ATTACK broadcast
    if w.pc(s).ok().and_then(|p| p.inventory.equipment(EquipSlot::RightHand)).is_none() {
        return;
    }
    if let Ok(p) = w.pc_mut(s)
        && p.mp > p.max_mp
    {
        p.mp = p.max_mp;
    }
    if let Some(sid) = w.session_of(s) {
        send_actor_hpmpsp(w, sid, s);
    }
    magic_attack_1(w, s, d, arg, Element::Neutral, 0.8);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::holy_light::tests::MAG;
    use crate::sunflower::passive_str::tests::{run, tr, try_};

    #[test]
    fn energy_one_try_cast_needs_valid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 20002, pc, Some(mob)), 0);
        assert_eq!(try_(&mut fx, 20002, pc, Some(pc)), -14);
        assert_eq!(try_(&mut fx, 20002, pc, None), -14);
    }

    /// The fixture PC has empty hands: ATTACK (0xFF) is broadcast, then the missing right-hand item ends the skill.
    #[test]
    fn energy_one_edge_no_right_hand() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let sid = fx.sid;
        fx.t.ops(sid);
        run(&mut fx, 20002, pc, mob, 1);
        assert!(tr(&mut fx).is_empty());
        assert!(!fx.t.ops(sid).is_empty(), "the ATTACK broadcast precedes the failure point");
        assert!(fx.rng_args().is_empty());
    }

    /// With a right-hand item: MP clamped, neutral magic attack (x0.8) on `d`.
    #[test]
    fn energy_one_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        let it = lumeris_db::item::Item { id: 1, stack: 1, ..Default::default() };
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.inventory.add_item(lumeris_db::item::ContainerType::RightHand, it, &lumeris_db::data::gd().items.items).expect("equip");
            (p.mp, p.max_mp) = (50, 40);
        }
        run(&mut fx, 20002, pc, mob, 1);
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 1, element: Element::Neutral as u8, k: 0.8 }]);
        assert_eq!(fx.t.w.pc(pc).map(|p| p.mp), Ok(40));
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean("20002");
    }

    /// A non-PC caster does nothing.
    #[test]
    fn energy_one_partner_caster_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (p, mob) = (fx.partner, fx.mob);
        run(&mut fx, 20002, p, mob, 1);
        assert!(tr(&mut fx).is_empty());
    }
}
