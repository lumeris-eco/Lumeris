//! The cannot-move addition.

use lumeris_db::buff::BuffFlag;
use lumeris_db::skill::Skill;

use super::{FlagBeh, new_buff};
use crate::combat::additions::{Buff, Class};

/// A cannot-move addition: `BuffFlag::CannotMove` on/off with BUFF_CHANGE.
pub fn cannot_move(skill: Option<Skill>, lifetime: i32) -> Buff {
    let mut b = new_buff("CannotMove", skill, lifetime, lifetime, Class::CannotMove);
    b.beh.push(Box::new(FlagBeh { flag: BuffFlag::CannotMove, cancel_cast: false }));
    b
}
