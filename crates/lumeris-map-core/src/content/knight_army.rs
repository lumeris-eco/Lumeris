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

/// Exp and quest factors of the PC's faction (the army factors of `calc_exp_rate` / `calc_quest_rate`): additive,
/// champion +0.05 EXP / +0.5 quest, world winner +0.10 EXP / +0.1 quest.
pub fn army_bonus(w: &World, pc: &ActorPc, now: NaiveDateTime) -> (f32, f32) {
    let f = faction_of(pc);
    let (mut exp, mut quest) = (1.0f32, 1.0f32);
    if f == Faction::None {
        return (exp, quest);
    }
    if champion_bonus_active(w, now) && current_champion(w) == f {
        exp += 0.05;
        quest += 0.5;
    }
    if world_bonus_active(w, now) && current_world_winner(w) == f {
        exp += 0.10;
        quest += 0.1;
    }
    (exp, quest)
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
