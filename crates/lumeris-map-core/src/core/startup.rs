//! Startup steps shared by the binary and the in-process `TestServer`. The binary keeps the steps that
//! only it runs: arguments, logging, config/data/language install, the DB connection, the bind and the console.

use std::sync::Arc;

use lumeris_db::pg::Db;
use tokio::net::TcpListener;

use crate::config::cfg;
use crate::db_writer::DbQueue;
use crate::hooks::hooks;
use crate::sched::Due;
use crate::server::{Server, StepKind};
use crate::world::World;
use crate::world::instance::load_maps;

/// Builds the world: hosted maps and the skill init, on the installed game data, config and hooks.
pub fn new_world(db: DbQueue) -> anyhow::Result<World> {
    let mut w = World::new();
    w.db = db;
    load_maps(&mut w, &cfg().hosted_maps);
    (hooks().skill.init)(&mut w)?;
    Ok(w)
}

/// Loads the mob spawns, then the fictitious actors. The `TestServer` skips it
/// so scenarios start on empty maps.
pub fn load_overlays(w: &mut World, root: &lumeris_db::data::DataRoot) {
    crate::combat::mob::load_spawns(w, root, "DB/Spawns");
    crate::housing::fictitious::region_fictitious_actors(w);
}

/// Startup after the login link is identified: SQL-log clean-up, then the server vars.
pub async fn after_link(srv: &Arc<Server>, db: &Db) -> anyhow::Result<()> {
    // SQL-log clean-up, before the listener starts
    if cfg().sql_log {
        db.set_all_chars_offline().await?;
        let cutoff = chrono::Local::now().naive_local() - chrono::TimeDelta::days(15);
        db.delete_logs_before(cutoff).await?;
    }
    // server vars
    let vars = db.load_server_vars().await?;
    srv.step(StepKind::Async, |w| w.server_vars = vars);
    Ok(())
}

/// Starts the system tasks, then the scheduler and the script driver; they start after the DB is ready.
pub fn start_tasks(srv: &Arc<Server>) {
    srv.step(StepKind::Async, |w| {
        crate::core::tasks::activate_system_tasks(w, &lumeris_db::gd().announce);
        crate::timed::tasks::activate_system_tasks(w);
        use crate::content::{enshu, knight_army as ka};
        let periodic = |ms: u64| Due::Periodic { period_ms: ms as i32 };
        w.activate_task(Box::new(enshu::EnshuTask), enshu::TASK_DUE_MS as i32, periodic(enshu::TASK_PERIOD_MS));
        w.activate_task(Box::new(ka::KnightArmyMonthly), ka::MONTHLY_DUE_MS as i32, periodic(ka::MONTHLY_PERIOD_MS));
    });
    crate::server::spawn_runtime(srv);
}

/// The accept loop; a connection during shutdown is dropped.
pub async fn accept(srv: Arc<Server>, listener: TcpListener) {
    loop {
        let (sock, peer) = match listener.accept().await {
            Ok(x) => x,
            Err(e) => {
                tracing::warn!("accept: {e}");
                continue;
            }
        };
        if srv.step(StepKind::Async, |w| w.shutting_down) {
            continue;
        }
        let line = crate::l10n::fmt_net(crate::l10n::strings().new_client.unwrap_or(""), &[&peer]).unwrap_or_default();
        tracing::info!("{line}");
        tokio::spawn(crate::net::conn::run(srv.clone(), sock, peer));
    }
}
