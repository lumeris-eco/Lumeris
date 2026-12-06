//! The stiff debuff.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::{FlagBeh, boss_immunity, new_buff};
use crate::combat::additions::{Buff, Class};
use crate::world::World;

/// A stiff debuff: **no** resist; boss immunity `BOSSImmunityStiff` (30 s); start sets `BuffFlag::Stiff`,
/// BUFF_CHANGE, `cancel_skill_cast`; end clears it, BUFF_CHANGE.
pub fn stiff(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    let enabled = boss_immunity(w, &skill, a, "BOSSImmunityStiff", 30000);
    let mut b = new_buff("Stiff", skill, lifetime, lifetime, Class::Stiff);
    b.core.enabled = enabled;
    b.beh.push(Box::new(FlagBeh { flag: BuffFlag::Stiff, cancel_cast: true }));
    b
}
