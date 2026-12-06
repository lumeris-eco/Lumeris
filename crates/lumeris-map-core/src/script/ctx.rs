//! The script API handle. A run's future is polled only inside a step, with the world lent to the poll by move
//! (`runner.rs`); `with` borrows it for one synchronous closure, so no world borrow survives an `.await`.
//! The script API methods live in `script/api/*.rs`, one file per area.

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::ids::ActorKey;

use crate::ids::{RunId, SessionId};
use crate::world::World;

pub type ScriptResult = Result<(), ScriptError>;

/// A script body: one per event.
pub type ScriptFn = for<'a> fn(&'a mut ScriptCtx) -> BoxFuture<'a, ScriptResult>;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScriptError {
    /// Script error text (shown to GMs above level 2).
    #[error("{0}")]
    Msg(String),
    /// The PC or its client vanished between steps; ends the run quietly.
    #[error("pc gone")]
    PcGone,
}

/// What a `with` closure may need besides the world.
#[derive(Debug, Clone, Copy)]
pub struct Here {
    pub pc: ActorKey,
    pub sid: Option<SessionId>,
    pub event_id: u32,
}

// one `ScriptCtx` per run: the PC, session and goods of a run are never shared with another player's run
pub struct ScriptCtx {
    pub event_id: u32,
    pc: ActorKey,
    sid: Option<SessionId>,
    run: RunId,
    /// Per run: the event's `goods` + the items added by `open_shop_by_list`.
    pub goods: Vec<u32>,
}

impl ScriptCtx {
    pub fn new(event_id: u32, pc: ActorKey, sid: Option<SessionId>, run: RunId, goods: Vec<u32>) -> Self {
        Self { event_id, pc, sid, run, goods }
    }

    pub fn pc(&self) -> ActorKey {
        self.pc
    }

    /// `None` for background runs (no dialog).
    pub fn sid(&self) -> Option<SessionId> {
        self.sid
    }

    pub fn run(&self) -> RunId {
        self.run
    }

    pub fn here(&self) -> Here {
        Here { pc: self.pc, sid: self.sid, event_id: self.event_id }
    }

    /// One synchronous step on the lent world. Outside a poll, or nested in another `with`, returns
    /// `ScriptError::Msg` (never panics).
    pub fn with<R>(&mut self, f: impl FnOnce(&mut World, &Here) -> R) -> Result<R, ScriptError> {
        let here = self.here();
        super::runner::with_lent_world(|w| f(w, &here))
    }

    /// The run's PC; `PcGone` if its key does not resolve.
    pub fn pc_mut<R>(&mut self, f: impl FnOnce(&mut ActorPc) -> R) -> Result<R, ScriptError> {
        self.with(|w, h| w.pc_mut(h.pc).map(f).map_err(|_| ScriptError::PcGone))?
    }
}
