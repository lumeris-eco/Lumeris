//! What a skill file needs in scope (`use lumeris_skill::prelude::*;`). The list stays as is; import anything else
//! explicitly.

pub use lumeris_db::global::Element;
pub use lumeris_db::ids::{ActorId, ActorKey};
pub use lumeris_map_core::events::SkillArg;
pub use lumeris_map_core::testkit::trace::Tr;
pub use lumeris_map_core::world::World;
pub use lumeris_map_core::{todo_skill, trace};

pub use crate::registry::{Dict, SkillEntry};
