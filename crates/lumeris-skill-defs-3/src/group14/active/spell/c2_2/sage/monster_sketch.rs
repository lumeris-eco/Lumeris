//! Monster Sketch: turns a Sketchbook into a finished sketch of the target mob.
//! Registered ids: 2294.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::skill_util::{attract_mob, count_item, give_item, take_item};
use lumeris_skill::prelude::*;

const SKETCHBOOK: u32 = 10020757;
const SKETCHBOOK_FINISH: u32 = 10020758;

/// A non-mob target → -12; a mob target without a Sketchbook in the bag → -2; else 0.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.and_then(|d| w.resolve(d))
        .is_none_or(|a| a.actor.actor_type() != ActorType::Mob)
    {
        return -12;
    }
    if count_item(w, s, SKETCHBOOK) > 0 {
        0
    } else {
        -2
    }
}

/// Takes one Sketchbook, gives one finished Sketchbook whose `pict_id` is set to the mob id (after its item packet
/// went out), then `attract_mob(s, d, 1)`. No random draws.
// A non-PC caster or a non-mob target does nothing.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let Some(mob_id) = w
        .resolve(d)
        .and_then(|a| a.actor.as_mob().map(|m| m.mob_id()))
    else {
        return;
    };
    // security: the finished sketch is gated on actually taking a Sketchbook now, so a book used up during the cast
    // time (or never there) cannot yield one for free
    if w.pc(s).is_err() || !take_item(w, s, SKETCHBOOK, 1) {
        return;
    }
    let finished = |pc: &lumeris_db::actor::ActorPc| -> Vec<u32> {
        let ware = pc.inventory.ware_house().iter().flat_map(|(_, l)| l.iter());
        pc.inventory
            .bags_in_slot_order()
            .flat_map(|(_, b)| b.iter())
            .chain(ware)
            .filter(|it| it.id == SKETCHBOOK_FINISH)
            .map(|it| it.slot)
            .collect()
    };
    let old: Vec<u32> = w.pc(s).map_or_else(|_| Vec::new(), finished);
    give_item(w, s, SKETCHBOOK_FINISH, 1, true);
    // The new sketch is the slot that was not there before, in the bag or (bag full) in the warehouse; an older
    // sketch keeps its `pict_id`.
    let new = w.pc(s).ok().and_then(|pc| finished(pc).into_iter().find(|sl| !old.contains(sl)));
    if let (Ok(pc), Some(slot)) = (w.pc_mut(s), new) {
        let inv = &mut pc.inventory;
        let it = if inv.get_item(slot).is_some() { inv.get_item_mut(slot) } else { inv.get_ware_item_mut(slot) };
        if let Some(it) = it {
            it.pict_id = mob_id;
        }
    }
    attract_mob(w, s, d, 1);
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// A PC target → -12; a mob target without a Sketchbook → -2.
    #[test]
    fn monster_sketch_try_cast() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_cast(&mut fx, 2294, 1, pc, pc), -12);
        assert_eq!(try_cast(&mut fx, 2294, 1, pc, mob), -2);
    }

    /// The proc on a mob with a PC caster draws nothing (the fixture has no item data).
    #[test]
    fn monster_sketch_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2294, 1, pc, mob);
        assert!(fx.rng_args().is_empty());
    }

    /// A full bag: the new sketch goes to the warehouse with the mob's `pict_id` and the older sketch last in the bag
    /// keeps its own.
    #[test]
    fn monster_sketch_full_bag_keeps_old_pict() {
        use lumeris_db::item::types::ContainerType;
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let items = &lumeris_db::data::gd().items.items;
        let p = fx.t.w.pc_mut(pc).expect("pc");
        for _ in 0..100 {
            let it = items.new_item(1, true);
            p.inventory
                .add_item(ContainerType::Body, it, items)
                .expect("add");
        }
        let mut book = items.new_item(1, true);
        book.id = super::SKETCHBOOK;
        p.inventory.add_item(ContainerType::Body, book, items).expect("add");
        let mut old = items.new_item(1, true);
        old.id = super::SKETCHBOOK_FINISH;
        old.pict_id = 7;
        let slot = p
            .inventory
            .add_item(ContainerType::Body, old, items)
            .expect("add")
            .slot;
        run(&mut fx, 2294, 1, pc, mob);
        let p = fx.t.w.pc(pc).expect("pc");
        assert_eq!(p.inventory.get_item(slot).map(|i| i.pict_id), Some(7));
        assert_eq!(p.inventory.ware_total_count(), 1);
        let ware: Vec<u32> = p.inventory.ware_house().iter().flat_map(|(_, l)| l.iter()).map(|i| i.pict_id).collect();
        let mob_id = fx.t.w.resolve(mob).and_then(|a| a.actor.as_mob().map(|m| m.mob_id()));
        assert_eq!(ware.first().copied(), mob_id);
    }

    /// Security: `take_item` reports a short take (two asked, one held) and takes nothing, so the proc can gate the
    /// finished sketch on it.
    #[test]
    fn take_item_short_reports_false() {
        use lumeris_map_core::combat::skill_util::{count_item, take_item};
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let items = &lumeris_db::data::gd().items.items;
        let mut book = items.new_item(1, true);
        book.id = super::SKETCHBOOK;
        let p = fx.t.w.pc_mut(pc).expect("pc");
        p.inventory.add_item(lumeris_db::item::types::ContainerType::Body, book, items).expect("add");
        assert!(!take_item(&mut fx.t.w, pc, super::SKETCHBOOK, 2));
        assert_eq!(count_item(&fx.t.w, pc, super::SKETCHBOOK), 1);
        assert!(take_item(&mut fx.t.w, pc, super::SKETCHBOOK, 1));
        assert!(!take_item(&mut fx.t.w, pc, super::SKETCHBOOK, 1));
    }

    /// A Sketchbook gone by the time of the proc gives nothing.
    #[test]
    fn monster_sketch_no_book_no_sketch() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2294, 1, pc, mob);
        assert_eq!(fx.t.w.pc(pc).map(|p| p.inventory.ware_total_count() + p.inventory.bags_in_slot_order().map(|(_, b)| b.len()).sum::<usize>()), Ok(0));
    }
}
