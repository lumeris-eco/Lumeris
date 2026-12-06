//! Shared skill base bodies and pattern helpers skill files call: `var_stat`, `area`, `trap`, `ground`, `summon`,
//! `skill_event`, `stand_still`, `heart`, `Ticker<S>`. A skill whose body differs from a helper in any statement,
//! RNG draw or cast writes its body out instead.

pub mod area;
pub mod common;
pub mod ground;
pub mod groove;
pub mod heart;
pub mod skill_event;
pub mod stand_still;
pub mod summon;
pub mod ticker;
pub mod trap;
pub mod var_stat;

use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::{AdditionCore, BaseKind, Buff, Class, FnBehavior};

pub use ticker::Ticker;

/// A `DefaultBuff` addition built from `(skill, name, lifetime, period)` with the skill file's handlers attached; a
/// buff without its own period uses `period = lifetime`.
pub fn default_buff(skill: Option<Skill>, name: &str, lifetime_ms: i32, period_ms: i32, beh: FnBehavior) -> Buff {
    Buff {
        core: AdditionCore::new(name, BaseKind::Buff, skill, lifetime_ms, period_ms),
        class: Class::DefaultBuff,
        beh: vec![Box::new(beh)],
    }
}
