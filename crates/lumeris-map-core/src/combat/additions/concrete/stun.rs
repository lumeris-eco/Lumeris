//! The stun debuff.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::flag_debuff;
use crate::combat::additions::{Buff, Class};
use crate::world::World;

/// A stun debuff: resisted by `AbnormalStatus::Stun`, boss immunity `BOSSStunImmune` (30 s); start sets
/// `BuffFlag::Stun`, BUFF_CHANGE, `cancel_skill_cast`; end clears it, BUFF_CHANGE.
pub fn stun(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    flag_debuff(w, skill, a, lifetime, ("Stun", Class::Stun, AbnormalStatus::Stun, "BOSSStunImmune", BuffFlag::Stun))
}

/// A paralysis debuff ("Paralyse", the name the skill and attack checks already block on): resisted by
/// `AbnormalStatus::Paralyse`, boss immunity `BOSSParalyseImmune` (30 s); start sets `BuffFlag::Paralysis`,
/// BUFF_CHANGE, `cancel_skill_cast`; end clears it, BUFF_CHANGE.
pub fn paralyse(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let what = ("Paralyse", Class::Custom("Paralyse"), AbnormalStatus::Paralyse, "BOSSParalyseImmune", BuffFlag::Paralysis);
    flag_debuff(w, skill, a, lifetime, what)
}
