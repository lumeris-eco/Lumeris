//! `w.spawn`: the only way code holding `&mut World` starts async work. Its `Weak<Server>` is upgraded only
//! inside the spawned future, so synchronous code can never lock twice. A world without a server (unit tests)
//! starts nothing.

use std::sync::Weak;
use std::time::Duration;

use futures::future::BoxFuture;
use lumeris_db::ids::CharId;
use lumeris_db::pg::Db;

use crate::ids::SessionId;
use crate::server::{Server, StepKind};
use crate::world::World;

/// Fixed async jobs that are not a DB read followed by a step.
#[derive(Debug, Clone)]
pub enum AsyncJob {
    /// Claims the items granted through the web API, at map load.
    ApiItemClaim { sid: SessionId, char_id: CharId },
}

#[derive(Default)]
pub struct Spawner {
    srv: Weak<Server>,
}

impl Spawner {
    pub fn new(srv: Weak<Server>) -> Self {
        Self { srv }
    }

    fn spawn(&self, f: impl FnOnce(Weak<Server>) -> BoxFuture<'static, ()>) {
        if self.srv.strong_count() == 0 {
            return;
        }
        match tokio::runtime::Handle::try_current() {
            Ok(h) => {
                h.spawn(f(self.srv.clone()));
            }
            Err(_) => tracing::warn!("w.spawn outside a tokio runtime: dropped"),
        }
    }

    /// After `d`, run `f` in its own step (e.g. the SSO 250 ms disconnect).
    pub fn after(&self, d: Duration, f: impl FnOnce(&mut World) + Send + 'static) {
        self.spawn(|weak| {
            Box::pin(async move {
                tokio::time::sleep(d).await;
                if let Some(srv) = weak.upgrade() {
                    srv.step(StepKind::Async, f);
                }
            })
        });
    }

    /// Run `io` without the lock, then `then(w, result)` in a step. Nothing runs without a database.
    pub fn db_then<T: Send + 'static>(
        &self,
        io: impl FnOnce(Db) -> BoxFuture<'static, T> + Send + 'static,
        then: impl FnOnce(&mut World, T) + Send + 'static,
    ) {
        self.spawn(|weak| {
            Box::pin(async move {
                let Some(db) = weak.upgrade().and_then(|s| s.db.clone()) else { return };
                let r = io(db).await;
                if let Some(srv) = weak.upgrade() {
                    srv.step(StepKind::Async, |w| then(w, r));
                }
            })
        });
    }

    pub fn job(&self, job: AsyncJob) {
        match job {
            AsyncJob::ApiItemClaim { sid, char_id } => {
                self.spawn(|weak| Box::pin(crate::process::claim_and_grant(weak, sid, char_id)))
            }
        }
    }
}
