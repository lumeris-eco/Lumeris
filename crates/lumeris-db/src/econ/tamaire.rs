//! Tamaire (soul lending) tables and models. Matching and stat scaling live in the map server.

use chrono::NaiveDateTime;

use super::{num, parse_f};
use crate::data::{LoadStat, Table};
use crate::global::DATETIME_MIN;

pub use crate::model::TamaireLending;

pub const REWARD_FILE: &str = "DB/tamairereward.csv";
pub const STATUS_FILE: &str = "DB/soul_status_param.csv";

/// Experience reward for lending a soul, keyed by the lender's level.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TamaireReward {
    pub level: u8,
    pub cexp: u64,
    pub jexp: u64,
    pub cexp2: u64,
    pub jexp3: u64,
    pub dem_cexp: u64,
    pub dem_jexp: u64,
}

#[derive(Debug, Default, Clone)]
pub struct TamaireRewardDb {
    pub rows: Table<u8, TamaireReward>,
}

impl TamaireRewardDb {
    pub fn get(&self, level: u8) -> Option<&TamaireReward> {
        self.rows.get(&level)
    }
}

/// Stat parameters of a lent soul per `(level, job_type)`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TamaireStatus {
    pub level: u8,
    pub job_type: u8,
    pub hp: i32,
    pub mp: i32,
    pub sp: i32,
    pub atk_min: i32,
    pub atk_max: i32,
    pub matk_min: i32,
    pub matk_max: i32,
    pub hit_melee: i32,
    pub hit_range: i32,
    pub def: i32,
    pub mdef: i32,
    pub avoid_melee: i32,
    pub avoid_range: i32,
    pub aspd: i32,
    pub cspd: i32,
}

/// Keyed by `(level, job_type)`, first row wins; an absent pair is `None`.
#[derive(Debug, Default, Clone)]
pub struct TamaireStatusDb {
    pub rows: Table<(u8, u8), TamaireStatus>,
}

impl TamaireStatusDb {
    pub fn get(&self, level: u8, job_type: u8) -> Option<&TamaireStatus> {
        self.rows.get(&(level, job_type))
    }
}

/// A soul rental. `bonus` is runtime only and recomputed by the map server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TamaireRental {
    pub renter: u32,
    pub current_lender: u32,
    pub last_lender: u32,
    pub rent_due: NaiveDateTime,
    pub bonus: TamaireBonus,
}

impl Default for TamaireRental {
    fn default() -> Self {
        Self { renter: 0, current_lender: 0, last_lender: 0, rent_due: DATETIME_MIN, bonus: TamaireBonus::default() }
    }
}

/// The rental's stat bonuses: each is `(status.x * factor) as i16`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TamaireBonus {
    pub hp: i16,
    pub sp: i16,
    pub mp: i16,
    pub atk_min: i16,
    pub atk_max: i16,
    pub matk_min: i16,
    pub matk_max: i16,
    pub def: i16,
    pub mdef: i16,
    pub hit_melee: i16,
    pub hit_range: i16,
    pub avoid_melee: i16,
    pub avoid_range: i16,
    pub aspd: i16,
    pub cspd: i16,
}

pub fn parse_reward(text: &str) -> (TamaireRewardDb, LoadStat) {
    let (rows, st) = parse_f(text, REWARD_FILE, |r| {
        let c = |i| num::<u64>(r.get(i), i);
        let v = TamaireReward {
            level: num(r.get(0), 0)?,
            cexp: c(1)?,
            jexp: c(2)?,
            cexp2: c(3)?,
            jexp3: c(4)?,
            dem_cexp: c(5)?,
            dem_jexp: c(6)?,
        };
        Ok((v.level, v))
    });
    (TamaireRewardDb { rows }, st)
}

pub fn parse_status(text: &str) -> (TamaireStatusDb, LoadStat) {
    let (rows, st) = parse_f(text, STATUS_FILE, |r| {
        let c = |i| num::<i32>(r.get(i), i);
        for dead in [12, 14, 19, 20] {
            c(dead)?; // unused columns are parsed too; a bad value in one drops the row
        }
        let v = TamaireStatus {
            level: num(r.get(0), 0)?,
            job_type: num(r.get(1), 1)?,
            hp: c(2)?,
            mp: c(3)?,
            sp: c(4)?,
            atk_min: c(5)?,
            atk_max: c(6)?,
            matk_min: c(7)?,
            matk_max: c(8)?,
            hit_melee: c(9)?,
            hit_range: c(10)?,
            def: c(11)?,
            mdef: c(13)?,
            avoid_melee: c(15)?,
            avoid_range: c(16)?,
            aspd: c(17)?,
            cspd: c(18)?,
        };
        Ok(((v.level, v.job_type), v))
    });
    (TamaireStatusDb { rows }, st)
}
