//! The confuse debuff.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::flag_debuff;
use crate::combat::additions::{Buff, Class};
use crate::world::World;

/// A confuse debuff: resisted by `AbnormalStatus::Confused`, boss immunity `BOSSConfuseImmune`; start sets
/// `BuffFlag::Confused`, BUFF_CHANGE, `cancel_skill_cast`; end clears it, BUFF_CHANGE.
pub fn confuse(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let row = ("Confuse", Class::Confuse, AbnormalStatus::Confused, "BOSSConfuseImmune", BuffFlag::Confused);
    flag_debuff(w, skill, a, lifetime, row)
}
