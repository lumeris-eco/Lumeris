//! Daily dungeon handlers 0x1F76 / 0x1F78 and the daily dungeon helpers: reset day, eligibility checks and
//! rewards.

use chrono::{Duration, NaiveDateTime, Timelike};
use lumeris_db::actor::ActorPc;
use lumeris_db::global::{PcRace, pos_x16to8, pos_y16to8};
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::EquipSlot;
use lumeris_db::map::MapFlags;
use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::content as pk;
use crate::content::dungeon;
use crate::social::chat::send_system_text;
use crate::world::World;

/// Daily dungeon kind; the value is the client's index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DailyDungeonType {
    Exp = 0,
    Trust = 1,
    Gold = 2,
}

pub const RECORD_KEY: &str = "DailyDungeonRecord";
pub const RESET_HOUR: u32 = 5;
pub const ADVANCED_LEVEL: u8 = 100;
pub const REPEAT_QUEST_POINT_COST: u16 = 1;
pub const BOX_ITEMS: [u32; 3] = [20050656, 20050657, 20050658];
pub const MAX_TRUST_TIER: u8 = 9;
pub const GOLD_REWARD: i64 = 250_000;
const TRIAL_ITEMS: [u32; 7] = [16000116, 16001015, 16000206, 16015004, 16019603, 16021503, 20050655];
const EXP_BEGINNER: [u64; 20] = [
    1161, 4955, 17271, 52419, 115350, 222450, 395975, 521204, 866074, 1336144, 1934759, 1939384, 2583354, 3347289,
    4265574, 3555929, 4708819, 6453785, 10934020, 13491559,
];
const EXP_ADVANCED: [u64; 3] = [35908552, 78151097, 112196000];
const EXP_REPEAT_BEGINNER: [u64; 20] = [
    300, 820, 1820, 6075, 8988, 13389, 17628, 22785, 28404, 33933, 41046, 49503, 53151, 60486, 69162, 89911, 101649,
    139519, 175406, 210000,
];
const EXP_REPEAT_ADVANCED: [u64; 3] = [700000, 1000000, 1100000];

const MSG_FORBIDDEN: &str = "You cannot enter a daily dungeon from here.";
const MSG_POSSESSING: &str = "You cannot enter while possessing.";
const MSG_IN_DUNGEON: &str = "You are already inside a dungeon.";
const MSG_LOCKOUT: &str = "Daily dungeons are being reset. Please try again after 05:00.";
const MSG_CLEARED: &str = "You have already entered today, please come back tomorrow.";
const MSG_PARTY: &str = "Please leave your party first.";
const MSG_PARTNER: &str = "You need a partner equipped to enter.";
const MSG_MAX_TRUST: &str =
    "Your partner's trust is at maximum. Trust rewards would be wasted. Change your partner first.";
const MSG_QUEST_POINTS: &str = "You need quest points to enter again today.";
const MSG_UNAVAILABLE: &str = "This daily dungeon is not available.";
const MSG_CREATE_FAILED: &str = "Failed to create the daily dungeon.";

/// The reset day start: before 05:00 the day is still yesterday.
fn day_of(now: NaiveDateTime) -> NaiveDateTime {
    let reset = now.date().and_hms_opt(RESET_HOUR, 0, 0).unwrap_or(now);
    if now < reset { reset - Duration::days(1) } else { reset }
}

/// The current reset day as `YYYY-MM-DD`.
pub fn today_key(now: chrono::NaiveDateTime) -> String {
    day_of(now).format("%Y-%m-%d").to_string()
}

/// Whole seconds until the next 05:00 reset (truncated).
pub fn seconds_until_reset(now: chrono::NaiveDateTime) -> i64 {
    (day_of(now) + Duration::days(1) - now).num_seconds()
}

/// hour == 4
pub fn is_lockout_window(now: chrono::NaiveDateTime) -> bool {
    now.hour() == RESET_HOUR - 1
}

/// True when the character's daily record holds the current reset day.
pub fn has_cleared_today(pc: &lumeris_db::actor::ActorPc, now: chrono::NaiveDateTime) -> bool {
    pc.a_str[RECORD_KEY] == today_key(now)
}

/// Characters at level 100 or above get the advanced dungeons.
pub fn is_advanced(pc: &lumeris_db::actor::ActorPc) -> bool {
    pc.level() >= ADVANCED_LEVEL
}

/// 100..=105
pub fn resolve_template(kind: DailyDungeonType, advanced: bool) -> u32 {
    100 + 2 * kind as u32 + u32::from(advanced)
}

/// True when an item sits in the pet slot.
pub fn is_partner_equipped(pc: &lumeris_db::actor::ActorPc) -> bool {
    pc.inventory.equipment(EquipSlot::Pet).is_some()
}

/// non-DEM
pub fn requires_partner(pc: &lumeris_db::actor::ActorPc) -> bool {
    pc.race != PcRace::Dem
}

/// dungeon, instance, FGarden flag; a map this server does not host counts as forbidden.
pub fn is_forbidden_source_map(w: &World, map_id: u32) -> bool {
    let Some(m) = w.maps.get(&map_id) else { return true };
    dungeon::is_dungeon(w, map_id)
        || crate::world::instance::is_map_instance(w, map_id)
        || m.info.flags.test(MapFlags::FGARDEN)
}

/// True while the character is possessing another actor.
pub fn is_possessing(pc: &lumeris_db::actor::ActorPc) -> bool {
    pc.possession_target != 0
}

/// True when the map is a piece of a daily dungeon run.
pub fn is_daily_dungeon_map(w: &World, map_id: u32) -> bool {
    dungeon::is_daily_map(w, map_id)
}

/// partner.reliability >= 9
pub fn is_partner_at_max_trust(w: &World, pc: &ActorPc) -> bool {
    pc.partner.and_then(|p| w.actor(p).ok()).and_then(|a| a.as_partner()).is_some_and(|p| p.reliability >= MAX_TRUST_TIER)
}

fn level_bracket(level: u8, advanced: bool) -> usize {
    match (advanced, level) {
        (true, 110..) => 2,
        (true, 106..) => 1,
        (true, _) => 0,
        (false, l) => (usize::from(l.max(1)) - 1).min(95) / 5,
    }
}

/// Grants the rewards for one clear. The caller owns the once-per-run rewarded flag.
pub fn grant_rewards(w: &mut World, pc: ActorKey, kind: DailyDungeonType, first: bool) {
    let Ok(p) = w.pc(pc) else { return };
    let advanced = is_advanced(p);
    let i = level_bracket(p.level(), advanced);
    let sid = w.session_of(pc);
    match kind {
        DailyDungeonType::Exp => {
            let t: &[u64] = match (advanced, first) {
                (true, true) => &EXP_ADVANCED,
                (true, false) => &EXP_REPEAT_ADVANCED,
                (false, true) => &EXP_BEGINNER,
                (false, false) => &EXP_REPEAT_BEGINNER,
            };
            if let Some(&n) = t.get(i) {
                crate::combat::exp::apply_exp(w, pc, n, n, 1.0);
            }
        }
        // trust is not granted: there is no hook for partner reliability exp.
        DailyDungeonType::Trust => {}
        DailyDungeonType::Gold => {
            if let Ok(p) = w.pc_mut(pc) {
                let g = p.gold().saturating_add(if first { GOLD_REWARD * 2 } else { GOLD_REWARD });
                p.set_gold(g);
            }
            if let Some(s) = sid {
                crate::pc::info::send_gold_update(w, s);
            }
        }
    }
    // the record is written even without a client, so a reward granted while offline still uses up the day.
    if let Ok(p) = w.pc_mut(pc) {
        p.a_str[RECORD_KEY] = today_key(chrono::Local::now().naive_local());
    }
    let Some(sid) = sid else { return };
    let items = &gd().items.items;
    crate::item::add_item(w, pc, items.new_item(BOX_ITEMS[kind as usize], true), true, false);
    if first {
        // `rnd(0, n - 1)` is inclusive: every trial item can be picked
        let r = usize::try_from(w.rnd(0, TRIAL_ITEMS.len() as i32 - 1)).unwrap_or(0);
        if let Some(&id) = TRIAL_ITEMS.get(r) {
            crate::item::add_item(w, pc, items.new_item(id, true), true, false);
        }
    }
    send_system_text(w, sid, "Daily dungeon cleared.");
}

/// Shared checks 1-3 of both handlers.
fn common_block(w: &World, pc: &ActorPc) -> Option<&'static str> {
    if is_forbidden_source_map(w, pc.map_id) {
        Some(MSG_FORBIDDEN)
    } else if is_possessing(pc) {
        Some(MSG_POSSESSING)
    } else if pc.dungeon_id != 0 {
        Some(MSG_IN_DUNGEON)
    } else {
        None
    }
}

/// Handles the daily dungeon open request (0x1F76): replies with the dungeon list or a refusal text.
pub fn on_daily_dungeon_open(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let now = chrono::Local::now().naive_local();
    let k = w.session_pc(sid)?;
    let pc = w.pc(k)?;
    let block = common_block(w, pc).or_else(|| {
        if is_lockout_window(now) {
            Some(MSG_LOCKOUT)
        } else if has_cleared_today(pc, now) {
            Some(MSG_CLEARED)
        } else if pc.party_id.is_some() {
            Some(MSG_PARTY)
        } else {
            None
        }
    });
    match block {
        Some(m) => send_system_text(w, sid, m),
        None => w.send(sid, pk::daily_dungeon_info(seconds_until_reset(now) as u32, &[0, 1, 2])),
    }
    Ok(())
}

/// Handles the daily dungeon join request (0x1F78).
pub fn on_daily_dungeon_join(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let kind = match p.get_u8_at(2)? {
        0 => DailyDungeonType::Exp,
        1 => DailyDungeonType::Trust,
        2 => DailyDungeonType::Gold,
        _ => return Ok(()),
    };
    let now = chrono::Local::now().naive_local();
    let k = w.session_pc(sid)?;
    let pc = w.pc(k)?;
    let cleared = has_cleared_today(pc, now);
    let template = resolve_template(kind, is_advanced(pc));
    let block = common_block(w, pc).or_else(|| {
        if pc.party_id.is_some() {
            Some(MSG_PARTY)
        } else if is_lockout_window(now) {
            Some(MSG_LOCKOUT)
        } else if requires_partner(pc) && !is_partner_equipped(pc) {
            Some(MSG_PARTNER)
        } else if kind == DailyDungeonType::Trust && is_partner_at_max_trust(w, pc) {
            Some(MSG_MAX_TRUST)
        } else if cleared && pc.quest_remaining() < REPEAT_QUEST_POINT_COST {
            Some(MSG_QUEST_POINTS)
        } else if !dungeon::has_template(template) {
            Some(MSG_UNAVAILABLE)
        } else {
            None
        }
    });
    if let Some(m) = block {
        send_system_text(w, sid, m);
        return Ok(());
    }
    if cleared {
        let p = w.pc_mut(k)?;
        p.set_quest_remaining(p.quest_remaining() - REPEAT_QUEST_POINT_COST);
    }
    let p = w.pc(k)?;
    let Some(info) = w.maps.get(&p.map_id).map(|m| m.info) else { return Ok(()) };
    let exit = (p.map_id, pos_x16to8(p.x, info.width), pos_y16to8(p.y, info.height));
    if !dungeon::create_daily(w, k, template, exit, kind, !cleared) {
        send_system_text(w, sid, MSG_CREATE_FAILED);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap_or_default()
    }

    #[test]
    fn reset_day() {
        assert_eq!(today_key(at("2026-12-04 04:59:59")), "2026-12-03");
        assert_eq!(today_key(at("2026-12-04 05:00:00")), "2026-12-04");
        assert_eq!(seconds_until_reset(at("2026-12-04 04:00:00")), 3600);
        assert_eq!(seconds_until_reset(at("2026-12-04 05:00:00")), 86400);
        assert!(is_lockout_window(at("2026-12-04 04:30:00")) && !is_lockout_window(at("2026-12-04 05:00:00")));
        assert_eq!(resolve_template(DailyDungeonType::Gold, true), 105);
        assert_eq!([1, 5, 6, 99, 255].map(|l| level_bracket(l, false)), [0, 0, 1, 19, 19]);
    }
}
