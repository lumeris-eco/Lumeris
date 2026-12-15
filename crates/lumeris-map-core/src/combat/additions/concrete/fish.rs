//! The fishing addition, name `fish`: the fishing session of a PC.

use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::econ::fish::{Fish, bait_color, is_rare_bait};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, SearchType};
use lumeris_db::skill::Skill;

use super::{FlagBeh, any_impl, new_buff, remove_self};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::ids::SessionId;
use crate::timed::boost::{ADDITIONAL_NEEDLE, PIRATE_SONAR};
use crate::world::World;

/// イブルフィッシュ "Evil Fish", the monster that sometimes bites instead of a fish.
const EVIL_FISH: u32 = 10060202;
/// The fishing treasure chests (freshwater, seawater, muddy water) of FishList.xml.
const CHESTS: std::ops::RangeInclusive<u32> = 10104700..=10104702;
/// guess: no source gives the Pirate Sonar chest rate; x20 on the chest weight (5 of 645 -> 100 of 740) matches the
/// reported 20-50 chests an hour with the fast rod, worm bait and the Additional Needle.
const SONAR_CHEST_MULT: u32 = 20;

/// A fishing session in `water_group`, ticking every `period` ms.
pub fn fish(skill: Option<Skill>, lifetime: i32, period: i32, water_group: impl Into<String>) -> Buff {
    let mut b = new_buff("fish", skill, lifetime, period, Class::Fish);
    b.beh.push(Box::new(FishBeh { is_first: false, water_group: water_group.into() }));
    b
}

/// Whether the next tick is the first one (skipped), and the water group of the session.
#[derive(Debug, Clone)]
pub struct FishBeh {
    pub is_first: bool,
    pub water_group: String,
}

const FLAG: FlagBeh = FlagBeh { flag: BuffFlag::FishingState, cancel_cast: false };

fn end_handler(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    { FLAG }.end(w, a, c);
}

/// The fishing result packet (0x2167).
pub fn fishing_result(is_succeed: u8, item_id: u32) -> Vec<u8> {
    let mut p = vec![0x21, 0x67, 1, is_succeed, 1];
    p.extend_from_slice(&item_id.to_be_bytes());
    p.push(1);
    p
}

/// The draw weight of `f`: a treasure chest weighs [`SONAR_CHEST_MULT`] times more under the Pirate Sonar.
fn weight(f: &Fish, sonar: bool) -> u32 {
    if sonar && CHESTS.contains(&f.item_id) { f.rate.saturating_mul(SONAR_CHEST_MULT) } else { f.rate }
}

/// The fish whose cumulative [`weight`] first exceeds `roll`, else the pool's last fish.
pub fn pick_fish<'a>(pool: &[&'a Fish], roll: u32, sonar: bool) -> Option<&'a Fish> {
    let mut acc = 0u32;
    let hit = pool.iter().copied().find(|f| {
        acc = acc.saturating_add(weight(f, sonar));
        roll < acc
    });
    hit.or(pool.last().copied())
}

/// A random fish of `group` for the bait's colour and rarity. RNG: `rnd(0, total)` only when the group exists and
/// the pool has weight.
// intentional: the inclusive `rnd` can return `total`, which falls through to the pool's last fish.
fn random_fish(w: &mut World, group: &str, bait: u32, sonar: bool) -> Option<(u32, u16)> {
    let (pool, _) = gd().econ.fish.candidates(group, bait_color(bait), is_rare_bait(bait))?;
    let total = pool.iter().fold(0u32, |a, f| a.saturating_add(weight(f, sonar)));
    let total = i32::try_from(total).unwrap_or(i32::MAX);
    if pool.is_empty() || total <= 0 {
        return None;
    }
    let ran = w.rnd(0, total);
    let f = pick_fish(&pool, ran.cast_unsigned(), sonar)?;
    Some((f.item_id, f.count))
}

/// Marks the fish in the book and grants a completed page's reward once.
fn record_in_book(w: &mut World, sid: SessionId, a: ActorKey, fish_id: u32) {
    let Some((page, bit)) = gd().econ.fish_book.try_get_location(fish_id) else {
        return;
    };
    let key = format!("FishBook_{page}");
    let Ok(pc) = w.pc_mut(a) else { return };
    let mut mask = pc.c_int[key.as_str()];
    let flag = 1i32 << bit;
    if mask & flag != 0 {
        return;
    }
    mask |= flag;
    pc.c_int[key.as_str()] = mask;
    let Some(book) = gd().econ.fish_book.page(page) else {
        return;
    };
    let full = i32::from(book.full_mask);
    let rwd = format!("FishBookRwd_{page}");
    if mask & full != full || pc.c_int[rwd.as_str()] != 0 {
        return;
    }
    pc.c_int[rwd.as_str()] = 1;
    crate::social::chat::send_system_text(w, sid, "Fishing book page completed!");
    if book.reward_item != 0 {
        let items = &gd().items.items;
        let mut item = items.new_item(book.reward_item, true);
        if book.reward_count > 1 && item.stackable(items) {
            item.stack = book.reward_count;
        }
        crate::item::add_item(w, a, item, true, false);
    }
    if book.reward_gold > 0 {
        if let Ok(pc) = w.pc_mut(a) {
            pc.set_gold(pc.gold().saturating_add(i64::from(book.reward_gold)));
        }
        crate::pc::info::send_gold_update(w, sid);
    }
}

impl Behavior for FishBeh {
    /// Marks the next tick as the first and sets `BuffFlag::FishingState`, BUFF_CHANGE.
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        self.is_first = true;
        { FLAG }.start(w, a, c);
    }
    /// Clears `BuffFlag::FishingState`, BUFF_CHANGE.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        end_handler(w, a, c);
    }
    /// One tick (the first is skipped). RNG draw order: `rnd(0, 6000)` inside `weapon_worn` (unless the PC has
    /// `DurDownCancel`) → `rnd(0, 100)` (bait present) → lose: `rnd(0, 60)`; win: `rnd(0, total)` (pool non-empty).
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if self.is_first {
            self.is_first = false;
            return;
        }
        // A PC without a session skips the tick.
        let Some(sid) = w.session_of(a) else { return };
        let Ok(pc) = w.pc(a) else { return };
        let bait_id = pc.equiped_bait_id;
        let now = chrono::Local::now().naive_local();
        let (sonar, needle) = (PIRATE_SONAR.is_active(pc, now), ADDITIONAL_NEEDLE.is_active(pc, now));
        let bait = pc.inventory.get_item_by(bait_id, SearchType::ItemId).map(|i| i.id);
        if pc.inventory.equipment(EquipSlot::RightHand).is_none() {
            remove_self(w, a, c, end_handler);
            return;
        }
        crate::combat::damage::wear::weapon_worn(w, a);
        let Some(bait) = bait else {
            remove_self(w, a, c, end_handler);
            return;
        };
        crate::item::delete_item_id(w, a, bait, 1, false);
        let mut evil = false;
        let (succeed, item_id) = if w.rnd(0, 100) > 90 {
            // lose
            // the draw stays under the Pirate Sonar so the RNG order does not change
            if w.rnd(0, 60) == 2 && !sonar {
                let Ok(pc) = w.pc(a) else { return };
                let (map, x, y) = (pc.map_id, pc.x, pc.y);
                if w.maps.contains_key(&map) && gd().mobs.contains(EVIL_FISH) {
                    crate::world::spatial::spawn_mob(w, map, EVIL_FISH, x, y, 5000, Some(a));
                    crate::social::chat::send_system_text(w, sid, "An Evil Fish appeared!!");
                    evil = true;
                }
            }
            (0, 0)
        } else {
            match random_fish(w, &self.water_group, bait_id, sonar) {
                Some((id, count)) => {
                    let count = if needle { count.saturating_mul(2) } else { count };
                    let items = &gd().items.items;
                    let mut item = items.new_item(id, true);
                    if count > 1 && item.stackable(items) {
                        item.stack = count;
                    }
                    crate::item::add_item(w, a, item, false, false);
                    record_in_book(w, sid, a, id);
                    (2, id)
                }
                None => (0, 0),
            }
        };
        w.send(sid, fishing_result(succeed, item_id));
        if evil {
            remove_self(w, a, c, end_handler);
        }
    }
    any_impl!();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Pirate Sonar multiplies only the chest weight; without it the pick is the plain cumulative weight.
    #[test]
    fn sonar_raises_only_the_chest_weight() {
        let chest = Fish { item_id: 10104700, rate: 5, count: 1, ..Fish::default() };
        let carp = Fish { item_id: 10105800, rate: 10, count: 1, ..Fish::default() };
        let pool = [&chest, &carp];
        let pick = |roll, sonar| pick_fish(&pool, roll, sonar).map(|f| f.item_id);
        assert_eq!(pick(4, false), Some(10104700));
        assert_eq!(pick(5, false), Some(10105800));
        assert_eq!(pick(99, true), Some(10104700));
        assert_eq!(pick(100, true), Some(10105800));
        assert_eq!(pick(500, true), Some(10105800));
    }
}
