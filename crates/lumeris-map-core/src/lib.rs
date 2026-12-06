//! The map server: everything except the binary.
#![deny(clippy::await_holding_lock)]

pub mod ids;
pub mod session;
pub mod world;

pub mod events;
pub mod hooks;
pub mod net;
pub mod extras;
pub mod sched;
pub mod script;

// core runtime
pub mod config;
pub mod console;
pub mod core;
pub mod db_writer;
pub mod l10n;
pub mod link;
pub mod process;
pub mod server;
pub mod spawn;
pub mod stats;

pub mod packets;

// player character and status
pub mod pc;
pub mod status_calc;
pub mod testkit;

// gameplay
pub mod combat;
pub mod content;
pub mod housing;
pub mod item;
pub mod partner;
pub mod quest;
pub mod social;
pub mod timed;

pub use ids::{RunId, SessionId, TaskId};
pub use lumeris_db::ids::{ActorId, ActorKey, CharId};

/// Result of a packet handler, task callback or step function. `Err` is logged at `debug!` and the connection is
/// kept; packets queued before a handler fails midway stay queued and are sent.
pub type HResult = Result<(), HErr>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum HErr {
    /// The packet ended before a field the handler reads.
    #[error("short packet")]
    Short,
    /// The session has no character in the world.
    #[error("not in world")]
    NotInWorld,
    /// A key, session or record that the code needs does not resolve.
    #[error("gone: {0}")]
    Gone(&'static str),
    /// Any other error that aborts the handler.
    #[error("{0}")]
    Other(&'static str),
}

impl From<lumeris_lib::PacketError> for HErr {
    fn from(_: lumeris_lib::PacketError) -> Self {
        HErr::Short
    }
}
