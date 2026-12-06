//! Small timed managers: `NetCafe`, `RecycleWorldBuff`, `EngagePoint`, the H.E.ART sessions (`HeartSession`) and the
//! flying garden list.

use std::collections::HashSet;

use chrono::{NaiveDateTime, TimeDelta};
use lumeris_db::actor::ActorPc;
use lumeris_db::ids::ActorKey;
use lumeris_db::persist::{FfRow, ServerVars};

use super::boost::{FMT, parse_time};
use crate::db_writer::DbJob;
use crate::social::chat::send_system_text;
use crate::world::World;

/// Net cafe benefits. State in `a_str["NetCafeLastUse"]` (account scoped).
pub struct NetCafe;
impl NetCafe {
    pub const LAST_USE: &str = "NetCafeLastUse";
    /// Benefits stay valid for 182 days after the last use.
    pub const VALIDITY_DAYS: i64 = 182;

    /// Records `now` as the last use.
    pub fn mark_use(pc: &mut ActorPc, now: NaiveDateTime) {
        pc.a_str[Self::LAST_USE] = now.format(FMT).to_string();
    }

    /// The last use, if recorded and parseable.
    pub fn last_use(pc: &ActorPc) -> Option<NaiveDateTime> {
        parse_time(&pc.a_str[Self::LAST_USE])
    }

    fn valid_until(pc: &ActorPc) -> Option<NaiveDateTime> {
        Self::last_use(pc)?.checked_add_signed(TimeDelta::days(Self::VALIDITY_DAYS))
    }

    /// Whether the benefits are still valid at `now`.
    pub fn is_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        Self::valid_until(pc).is_some_and(|e| now <= e)
    }

    /// Expired with points left -> points 0, true.
    pub fn enforce_expiry(pc: &mut ActorPc, now: NaiveDateTime) -> bool {
        let Some(e) = Self::valid_until(pc) else {
            return false;
        };
        if now > e && pc.ncpoint() > 0 {
            pc.set_ncpoint(0);
            return true;
        }
        false
    }
}

/// Net cafe point reward, called by the ping task every 10 s: expired points are cleared; while active, every 6th
/// call grants 1 point (up to 100000).
pub fn check_nc_point_reward(w: &mut World, k: ActorKey, now: NaiveDateTime) {
    let Ok(pc) = w.pc_mut(k) else { return };
    if NetCafe::enforce_expiry(pc, now) {
        // The `NcPoint(-old)` message of the setter goes first.
        w.flush_events();
        if let Some(sid) = w.session_of(k) {
            send_system_text(w, sid, "Your Net Cafe Points have expired.");
        }
    }
    let Ok(pc) = w.pc_mut(k) else { return };
    if !NetCafe::is_active(pc, now) {
        return;
    }
    let n = pc.a_int["NCPointCounter"].saturating_add(1);
    pc.a_int["NCPointCounter"] = n;
    if n >= 6 {
        pc.a_int["NCPointCounter"] = 0;
        if pc.ncpoint() < 100_000 {
            let v = pc.ncpoint() + 1;
            pc.set_ncpoint(v);
        }
    }
}

/// The world recycle buff: server variable `RecycleWorldBuffExpiry`, +50 % base EXP while active.
pub struct RecycleWorldBuff;
impl RecycleWorldBuff {
    pub const KEY: &str = "RecycleWorldBuffExpiry";
    pub const DAYS: i64 = 14;

    pub fn is_active(vars: &ServerVars, now: NaiveDateTime) -> bool {
        vars.strs.get(Self::KEY).and_then(|s| parse_time(s)).is_some_and(|e| now <= e)
    }

    pub fn factor(vars: &ServerVars, now: NaiveDateTime) -> f32 {
        if Self::is_active(vars, now) { 1.5 } else { 1.0 }
    }
}

/// Restarts the 14 days, saves, announces to everyone. The caller resets `Recycle_Percent` before calling, so the
/// queued save holds the new gauge.
pub fn recycle_world_buff_activate(w: &mut World, now: NaiveDateTime) {
    if let Some(e) = now.checked_add_signed(TimeDelta::days(RecycleWorldBuff::DAYS)) {
        w.server_vars.strs.insert(RecycleWorldBuff::KEY.to_owned(), e.format(FMT).to_string());
    }
    w.db.push(DbJob::SaveServerVars(Box::new(w.server_vars.clone())));
    crate::core::announce_all(w, "The World Recycle Gauge is full! Base EXP +50% for everyone for the next 2 weeks!");
}

/// H.E.ART engage points in `c_int["HeartEP"]`. No events, no packets.
pub struct EngagePoint;
impl EngagePoint {
    pub const CUR: &str = "HeartEP";
    pub const LOGIN_DAY: &str = "HeartEPLoginDay";
    pub const GREET_DAY: &str = "HeartEPGreetDay";
    const BASE_MAX: i32 = 30;
    const HARD_CAP: i32 = 110;

    /// intentional, client-visible: always 0.
    pub fn ring_members(_pc: &ActorPc) -> i32 {
        0
    }

    /// intentional, client-visible: always 0.
    pub fn friend_count(_pc: &ActorPc) -> i32 {
        0
    }

    pub fn max(pc: &ActorPc) -> i32 {
        (Self::BASE_MAX + Self::ring_members(pc) * 2).min(Self::HARD_CAP)
    }

    pub fn current(pc: &ActorPc) -> i32 {
        pc.c_int[Self::CUR].min(Self::max(pc)).max(0)
    }

    pub fn is_enough(pc: &ActorPc, cost: i32) -> bool {
        Self::current(pc) >= cost
    }

    pub fn spend(pc: &mut ActorPc, cost: i32) {
        pc.c_int[Self::CUR] = Self::current(pc).saturating_sub(cost).max(0);
    }

    pub fn grant(pc: &mut ActorPc, n: i32) {
        pc.c_int[Self::CUR] = Self::current(pc).saturating_add(n).min(Self::max(pc));
    }

    /// Login grant at map load: +10 once per local day.
    pub fn login_grant(pc: &mut ActorPc, now: NaiveDateTime) {
        let today = now.format("%Y%m%d").to_string();
        if pc.c_str[Self::LOGIN_DAY] != today {
            pc.c_str[Self::LOGIN_DAY] = today;
            Self::grant(pc, 10);
        }
    }

    /// Greeting grant: `1 + friends / 10` once per day, to the greeter.
    pub fn greet_grant(pc: &mut ActorPc, now: NaiveDateTime) {
        let today = now.format("%Y%m%d").to_string();
        if pc.c_str[Self::GREET_DAY] != today {
            pc.c_str[Self::GREET_DAY] = today;
            let n = 1 + Self::friend_count(pc) / 10;
            Self::grant(pc, n);
        }
    }
}

/// `!ep`: c_int["HeartEP"] = n
pub fn engage_point_set(pc: &mut ActorPc, n: i32) {
    pc.c_int[EngagePoint::CUR] = n;
}

/// An open H.E.ART charge of one caster. `skill_id` is written, never read.
#[derive(Debug, Clone)]
pub struct HeartSession {
    pub caster: ActorKey,
    pub skill_id: u32,
    pub level: i32,
    pub level_cap: i32,
    pub expiry: NaiveDateTime,
    pub supporters: HashSet<ActorKey>,
}

impl HeartSession {
    /// Level cap by friend count: up to 20 -> 3, 40 -> 4, 60 -> 5, 80 -> 6, more -> 7.
    pub fn level_cap_for(friends: i32) -> i32 {
        [20, 40, 60, 80].iter().position(|&max| friends <= max).map_or(7, |i| i as i32 + 3)
    }

    /// Adds a supporter (once each) and raises the level by 1, up to the cap; false if nothing changed.
    pub fn add_supporter(&mut self, s: ActorKey) -> bool {
        if self.level >= self.level_cap || !self.supporters.insert(s) {
            return false;
        }
        self.level += 1;
        true
    }
}

/// H.E.ART sessions, keyed by `ActorKey`, not the reusable wire id.
impl World {
    /// Opens a session; overwrites any session of this caster.
    pub fn heart_open(&mut self, caster: ActorKey, skill_id: u32, charge_ms: i32, now: NaiveDateTime) -> &HeartSession {
        let friends = self.pc(caster).map_or(0, EngagePoint::friend_count);
        let s = HeartSession {
            caster,
            skill_id,
            level: 0,
            level_cap: HeartSession::level_cap_for(friends),
            expiry: now + TimeDelta::milliseconds(i64::from(charge_ms)),
            supporters: HashSet::new(),
        };
        self.timed.heart.entry(caster).insert_entry(s).into_mut()
    }

    /// The caster's live session; an expired session is removed.
    pub fn heart_get(&mut self, caster: ActorKey, now: NaiveDateTime) -> Option<&HeartSession> {
        if now > self.timed.heart.get(&caster)?.expiry {
            self.timed.heart.remove(&caster);
            return None;
        }
        self.timed.heart.get(&caster)
    }

    /// Closes and returns the caster's session.
    pub fn heart_close(&mut self, caster: ActorKey) -> Option<HeartSession> {
        self.timed.heart.remove(&caster)
    }

    /// A supporter accepts: the level, or -1 without a live session.
    pub fn heart_accept(&mut self, caster: ActorKey, supporter: ActorKey, now: NaiveDateTime) -> i32 {
        let Some(s) = self.timed.heart.get_mut(&caster) else {
            return -1;
        };
        if now > s.expiry {
            self.timed.heart.remove(&caster);
            return -1;
        }
        s.add_supporter(supporter);
        s.level
    }
}

/// One page of the flying garden list: 15 rows per page, and the page count. The caller fetches the list once
/// (`ff_list`).
pub fn ff_list_page(all: &[FfRow], page: usize) -> (&[FfRow], usize) {
    const PER: usize = 15;
    let max_page = all.len().div_ceil(PER);
    let start = page.saturating_mul(PER).min(all.len());
    let end = start.saturating_add(PER).min(all.len());
    (&all[start..end], max_page)
}
