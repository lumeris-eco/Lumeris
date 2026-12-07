//! `impl ScriptCtx` blocks, one file per game area.
//!
//! World state may change across every `.await`: re-check before mutating. Only the code between two waits is
//! atomic, so whatever a mutation depends on is re-read after the last wait. A cost is paid before its reward:
//! `take_item(..)?` (fails and takes nothing when short) before any `give_*`, or `exchange(take, give)` for both in
//! one step.

pub mod actor;
pub mod boost;
pub mod combat;
pub mod content;
pub mod dialog;
pub mod garden;
pub mod hair;
pub mod host;
pub mod item;
pub mod job;
pub mod partner;
pub mod pc_props;
pub mod quest;
pub mod shop;
pub mod social;
pub mod stamp;
pub mod system;
