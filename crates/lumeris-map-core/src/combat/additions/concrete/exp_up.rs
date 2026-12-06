//! The EXP-up addition.

use lumeris_db::buff::BuffFlag;
use lumeris_db::skill::Skill;

use super::{FlagBeh, new_buff};
use crate::combat::additions::{Buff, Class};

/// An EXP-up addition: `BuffFlag::EXPUp` on/off with BUFF_CHANGE.
pub fn exp_up(skill: Option<Skill>, lifetime: i32) -> Buff {
    let mut b = new_buff("ExpUp", skill, lifetime, lifetime, Class::ExpUp);
    b.beh.push(Box::new(FlagBeh { flag: BuffFlag::EXPUp, cancel_cast: false }));
    b
}
