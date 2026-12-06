//! Shutdown: one path for `quit`, SIGINT and SIGTERM. The DB writer is drained before exit, so no queued save
//! is lost.

use std::sync::Arc;

use lumeris_db::actor::Actor;
use lumeris_db::persist::{CharSave, SaveScope};

use crate::db_writer::{DbJob, DbQueue, DbWriter};
use crate::server::{Server, StepKind};
use crate::world::World;

/// The in-world part of shutdown, in one step: flag, server vars, logouts in `SessionId` order, golem-owner
/// saves, instance teardown.
pub fn shutdown_step(w: &mut World) {
    w.shutting_down = true;
    w.db.push(DbJob::SaveServerVars(Box::new(w.server_vars.clone())));
    for sid in w.sessions.keys().copied().collect::<Vec<_>>() {
        crate::core::disconnect::logout(w, sid);
    }
    // item info of every golem's owner, on every shutdown path
    let mut owners: Vec<_> = w
        .actors
        .iter()
        .filter_map(|(&g, a)| match &a.actor {
            Actor::Golem(golem) => golem.owner_pc.map(|c| (g, c)),
            _ => None,
        })
        .collect();
    owners.sort_unstable();
    for (_, owner) in owners {
        let Some(&k) = w.pc_by_char.get(&owner) else { continue };
        // every golem sale has already moved the owner actor's items and gold; they are saved here
        let Ok(pc) = w.pc(k) else { continue };
        // gold changes too, so the full row is saved
        let mut save = CharSave::capture(pc, SaveScope { item_info: true, full_info: true }, &lumeris_db::gd().maps);
        save.drop_account_parts();
        w.db.push(DbJob::SaveChar(Box::new(save), None));
    }
    crate::world::actors::on_shutdown(w);
}

/// The whole shutdown after the accept loop stopped: `shutdown_step`, then drain the DB writer.
pub async fn shutdown(srv: Arc<Server>, writer: Option<DbWriter>) {
    srv.step(StepKind::Shutdown, |w| {
        shutdown_step(w);
        // drop the world's sender so the writer ends after the last queued job
        w.db = DbQueue::closed();
    });
    if let Some(wr) = writer {
        wr.shutdown().await;
    }
}
