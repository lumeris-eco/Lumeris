//! The silence debuff.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::flag_debuff;
use crate::combat::additions::{Buff, Class};
use crate::world::World;

/// A silence debuff: resisted by `AbnormalStatus::Silence`, boss immunity `BOSSSilenceImmune`; start sets
/// `BuffFlag::Silence`, BUFF_CHANGE, `cancel_skill_cast`; end clears it, BUFF_CHANGE.
pub fn silence(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let row = ("Silence", Class::Silence, AbnormalStatus::Silence, "BOSSSilenceImmune", BuffFlag::Silence);
    flag_debuff(w, skill, a, lifetime, row)
}
