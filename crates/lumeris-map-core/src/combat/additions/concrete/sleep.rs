//! The sleep debuff.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AbnormalStatus;
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;

use super::flag_debuff;
use crate::combat::additions::{Buff, Class};
use crate::world::World;

/// A sleep debuff: resisted by `AbnormalStatus::Sleep`, boss immunity `BOSSSleepImmune` (30 s); start sets
/// `BuffFlag::Sleep`, BUFF_CHANGE, `cancel_skill_cast`; end clears it, BUFF_CHANGE.
pub fn sleep(w: &mut World, skill: Option<Skill>, a: ActorKey, lifetime: i32) -> Buff {
    flag_debuff(
        w,
        skill,
        a,
        lifetime,
        ("Sleep", Class::Sleep, AbnormalStatus::Sleep, "BOSSSleepImmune", BuffFlag::Sleep),
    )
}
