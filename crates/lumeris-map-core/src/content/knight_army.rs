//! Knight Army season standings, the army bonus and the monthly champion rollover. State lives in the server
//! vars.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use lumeris_db::actor::ActorPc;

use crate::HResult;
use crate::core::announce_all;
use crate::db_writer::DbJob;
use crate::ids::TaskId;
use crate::sched::MapTask;
use crate::world::World;

/// Knight Army faction; the values are bit flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum Faction {
    #[default]
    None = 0,
    East = 1,
    West = 2,
    South = 4,
    North = 8,
}

pub const FACTIONS: [Faction; 4] = [Faction::East, Faction::West, Faction::South, Faction::North];
/// Membership bit of each faction in the `Knights` mask.
const BITS: [(Faction, i32); 4] =
    [(Faction::East, 0x80), (Faction::West, 0x2000), (Faction::South, 0x400), (Faction::North, 0x10000)];
pub const WITHDRAW_COST: u32 = 5000;
const FMT: &str = "%Y-%m-%d %H:%M:%S";

impl Faction {
    fn tag(self) -> &'static str {
        match self {
            Faction::East => "E",
            Faction::West => "W",
            Faction::South => "S",
            Faction::North => "N",
            Faction::None => "0",
        }
    }

    fn from_tag(s: &str) -> Self {
        FACTIONS.into_iter().find(|f| f.tag() == s).unwrap_or_default()
    }

    pub fn from_bits(v: i32) -> Self {
        FACTIONS.into_iter().find(|f| *f as i32 == v).unwrap_or_default()
    }
}

/// The PC's faction: the first set bit in E, W, S, N order.
pub fn faction_of(pc: &ActorPc) -> Faction {
    BITS.into_iter().find(|&(_, b)| pc.c_mask.test("Knights", b)).map_or(Faction::None, |(f, _)| f)
}

/// Leaves the PC's faction for 5000 CP; false when the PC has no faction or too little CP.
pub fn withdraw(pc: &mut ActorPc) -> bool {
    let f = faction_of(pc);
    let Some(&(_, bit)) = BITS.iter().find(|(x, _)| *x == f) else {
        return false;
    };
    if pc.cp() < WITHDRAW_COST {
        return false;
    }
    pc.c_mask.set_value("Knights", bit, false);
    pc.set_cp(pc.cp() - WITHDRAW_COST);
    true
}

fn season_key(f: Faction, year: i32, month: u32) -> String {
    format!("KA_S_{}_{year:04}{month:02}", f.tag())
}

fn save(w: &mut World) {
    w.db.push(DbJob::SaveServerVars(Box::new(w.server_vars.clone())));
}

/// Adds positive points to the faction's score for the current month.
pub fn add_season_points(w: &mut World, f: Faction, points: i32, now: NaiveDateTime) {
    if f == Faction::None || points <= 0 {
        return;
    }
    let e = w.server_vars.ints.entry(season_key(f, now.year(), now.month())).or_insert(0);
    *e = e.wrapping_add(points);
    save(w);
}

pub fn season_points(w: &World, f: Faction, year: i32, month: u32) -> i32 {
    w.server_vars.ints.get(&season_key(f, year, month)).copied().unwrap_or(0)
}

/// The month's champion: the strictly highest positive score, E/W/S/N order on ties.
pub fn season_champion(w: &World, year: i32, month: u32) -> Faction {
    let mut best = (Faction::None, 0);
    for f in FACTIONS {
        let s = season_points(w, f, year, month);
        if s > best.1 {
            best = (f, s);
        }
    }
    best.0
}

fn str_var(w: &World, k: &str) -> String {
    w.server_vars.strs.get(k).cloned().unwrap_or_default()
}

fn within_expiry(w: &World, key: &str, now: NaiveDateTime) -> bool {
    NaiveDateTime::parse_from_str(&str_var(w, key), FMT).is_ok_and(|dt| now <= dt)
}

pub fn current_champion(w: &World) -> Faction {
    Faction::from_tag(&str_var(w, "KA_champ_tag"))
}

pub fn champion_bonus_active(w: &World, now: NaiveDateTime) -> bool {
    within_expiry(w, "KA_champ_exp", now)
}

pub fn current_world_winner(w: &World) -> Faction {
    Faction::from_tag(&str_var(w, "KA_world_tag"))
}

pub fn world_bonus_active(w: &World, now: NaiveDateTime) -> bool {
    within_expiry(w, "KA_world_exp", now)
}

/// Makes the previous month's champion current: the bonus runs to the end of the current month.
pub fn promote_monthly_champion(w: &mut World, prev_year: i32, prev_month: u32, now: NaiveDateTime) {
    let champ = season_champion(w, prev_year, prev_month);
    if champ == Faction::None {
        return;
    }
    let (y, m) = if now.month() == 12 { (now.year() + 1, 1) } else { (now.year(), now.month() + 1) };
    let end = NaiveDate::from_ymd_opt(y, m, 1)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .map(|d| d - Duration::seconds(1))
        .unwrap_or(now);
    w.server_vars.strs.insert("KA_champ_tag".into(), champ.tag().into());
    w.server_vars.strs.insert("KA_champ_exp".into(), end.format(FMT).to_string());
    save(w);
    announce_all(w, "This month's victorious Knight Order has been decided! Army bonuses are now active.");
}

/// Records the World-vs-World winner: the bonus runs through the end of the next day.
pub fn record_world_win(w: &mut World, f: Faction, now: NaiveDateTime) {
    if f == Faction::None {
        return;
    }
    let end = now.date().and_time(chrono::NaiveTime::MIN) + Duration::days(2) - Duration::seconds(1);
    w.server_vars.strs.insert("KA_world_tag".into(), f.tag().into());
    w.server_vars.strs.insert("KA_world_exp".into(), end.format(FMT).to_string());
    save(w);
    announce_all(w, "The World-vs-World victor has been crowned! A world bonus is active.");
}

/// The one bonus a winner gets; the live game picked one per period ("one of the following each month").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmyBonus {
    Exp,
    Quest,
    Trust,
}

impl ArmyBonus {
    /// The client's army bonus bit: 0 EXP, 1 NC point time, 2 trust, 3 quest reward.
    fn bit(self) -> u32 {
        match self {
            ArmyBonus::Exp => 1,
            ArmyBonus::Trust => 4,
            ArmyBonus::Quest => 8,
        }
    }
}

/// A fixed pseudo-random pick per period, so the next period's bonus is known in advance and never stored.
fn pick(n: i64, choices: &[ArmyBonus]) -> ArmyBonus {
    // splitmix64 finalizer: consecutive periods land on well-mixed values
    let mut h = (n as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    choices[(h % choices.len() as u64) as usize]
}

/// The monthly champion's bonus for a month: quest reward, EXP or trust.
pub fn month_bonus(year: i32, month: u32) -> ArmyBonus {
    pick(i64::from(year) * 12 + i64::from(month), &[ArmyBonus::Quest, ArmyBonus::Exp, ArmyBonus::Trust])
}

/// The World-vs-World winner's bonus for the week of `now`: EXP or quest reward.
pub fn week_bonus(now: NaiveDateTime) -> ArmyBonus {
    pick(i64::from(now.date().num_days_from_ce() / 7), &[ArmyBonus::Exp, ArmyBonus::Quest])
}

/// Exp, quest and trust factors of the PC's faction. The champion's one bonus: quest x1.5 (the 2012 live window),
/// EXP +5 %, trust x1.5; the world winner's: EXP +10 % or quest x1.1. Additive when both apply.
pub fn army_bonus(w: &World, pc: &ActorPc, now: NaiveDateTime) -> (f32, f32, f32) {
    let f = faction_of(pc);
    let (mut exp, mut quest, mut trust) = (1.0f32, 1.0f32, 1.0f32);
    if f == Faction::None {
        return (exp, quest, trust);
    }
    if champion_bonus_active(w, now) && current_champion(w) == f {
        match month_bonus(now.year(), now.month()) {
            ArmyBonus::Exp => exp += 0.05,
            ArmyBonus::Quest => quest += 0.5,
            ArmyBonus::Trust => trust += 0.5,
        }
    }
    if world_bonus_active(w, now) && current_world_winner(w) == f {
        match week_bonus(now) {
            ArmyBonus::Exp => exp += 0.10,
            _ => quest += 0.1,
        }
    }
    (exp, quest, trust)
}

/// `army_bonus` of a PC by key; no bonus when it is gone.
pub fn army_bonus_of(w: &World, k: lumeris_db::ids::ActorKey, now: NaiveDateTime) -> (f32, f32, f32) {
    w.pc(k).map_or((1.0, 1.0, 1.0), |p| army_bonus(w, p, now))
}

/// Drill total of the whole world that unlocks the world (drill) bonus; the live window showed "x / 1500000 P".
pub const WORLD_POINTS_GOAL: u32 = 1_500_000;

fn index(f: Faction) -> u8 {
    FACTIONS.iter().position(|&x| x == f).map_or(0, |i| i as u8 + 1)
}

/// The faction power window: this month's standings, the world's drill total against its goal, and the army
/// bonuses (next: the faction leading this month; in effect: the active champion).
pub fn faction_power(w: &World, pc: &ActorPc, now: NaiveDateTime) -> crate::packets::pc::FactionPower {
    let (y, m) = (now.year(), now.month());
    let mut power = FACTIONS.map(|f| season_points(w, f, y, m).max(0) as u32);
    let total = power.iter().fold(0u32, |a, &x| a.saturating_add(x));
    let leader = season_champion(w, y, m);
    if total == 0 {
        power = [1; 4]; // the client divides by the sum: an empty season shows four equal shares
    }
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let bonus = |on: bool, b: ArmyBonus| if on { b.bit() } else { 0 };
    crate::packets::pc::FactionPower {
        power,
        points: total,
        points_max: WORLD_POINTS_GOAL,
        faction: index(faction_of(pc)),
        army_next: bonus(leader != Faction::None, month_bonus(ny, nm)),
        drill_next: 0,
        army_now: bonus(champion_bonus_active(w, now) && current_champion(w) != Faction::None, month_bonus(y, m)),
        drill_now: 0,
        world: 0,
        best: u32::from(index(leader)),
    }
}

/// Handles the faction power request (0x1B80, no payload) with the window (0x1B81).
pub fn on_faction_power_open(w: &mut World, sid: crate::ids::SessionId, _p: &mut lumeris_lib::Packet) -> HResult {
    let now = chrono::Local::now().naive_local();
    let k = w.session_pc(sid)?;
    let pkt = crate::packets::pc::faction_power(&faction_power(w, w.pc(k)?, now));
    w.send(sid, pkt);
    Ok(())
}

/// Hourly task that runs the month rollover once per month through `KA_last_month` (period 3600000 ms, due
/// 30000 ms; the core startup registers it).
pub struct KnightArmyMonthly;

pub const MONTHLY_PERIOD_MS: u64 = 3_600_000;
pub const MONTHLY_DUE_MS: u64 = 30_000;

impl MapTask for KnightArmyMonthly {
    fn name(&self) -> &str {
        "KnightArmyMonthly"
    }

    fn call(&mut self, w: &mut World, _me: TaskId) -> HResult {
        monthly_rollover(w, chrono::Local::now().naive_local());
        Ok(())
    }
}

pub fn monthly_rollover(w: &mut World, now: NaiveDateTime) {
    let tag = format!("{:04}{:02}", now.year(), now.month());
    if str_var(w, "KA_last_month") == tag {
        return;
    }
    let (py, pm) = if now.month() == 1 { (now.year() - 1, 12) } else { (now.year(), now.month() - 1) };
    promote_monthly_champion(w, py, pm, now);
    w.server_vars.strs.insert("KA_last_month".into(), tag);
    save(w);
}

#[cfg(test)]
mod tests {

    #[test]
    fn faction_power_packet_layout() {
        let f = crate::packets::pc::FactionPower {
            power: [1, 2, 3, 4],
            points: 5,
            points_max: 6,
            faction: 2,
            army_next: 9,
            drill_next: 0,
            army_now: 9,
            drill_now: 0,
            world: 0,
            best: 4,
        };
        let p = crate::packets::pc::faction_power(&f);
        assert_eq!(p.len(), 62);
        assert_eq!(&p[..7], &[0x1B, 0x81, 4, 0, 0, 0, 1]);
        assert_eq!(p[2 + 1 + 16 + 8], 2, "faction byte after the points");
        assert_eq!(&p[52..], &[2, 0, 0, 0, 0, 2, 0, 0, 0, 0]);
    }
}
