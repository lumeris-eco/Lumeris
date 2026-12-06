//! System tasks of the core module.

use crate::db_writer::DbJob;
use crate::ids::TaskId;
use crate::sched::{Due, MapTask};
use crate::world::World;
use crate::HResult;

/// Saves the server vars every 120 000 ms (due 0).
pub struct AutoSaveServerSvar;

impl MapTask for AutoSaveServerSvar {
    fn name(&self) -> &str {
        "AutoSaveServerSvar"
    }

    fn call(&mut self, w: &mut World, _me: TaskId) -> HResult {
        tracing::info!("Autosaving Server Svar data...");
        w.db.push(DbJob::SaveServerVars(Box::new(w.server_vars.clone())));
        Ok(())
    }
}

/// One periodic announce per `Announce.csv` row. The task name only shows in logs.
pub struct TaskAnnounce {
    pub name: String,
    pub text: String,
}

impl MapTask for TaskAnnounce {
    fn name(&self) -> &str {
        &self.name
    }

    fn call(&mut self, w: &mut World, _me: TaskId) -> HResult {
        crate::core::announce_all(w, &self.text);
        Ok(())
    }
}

/// Starts the core system tasks: the server-var autosave and one `TaskAnnounce` per `Announce.csv` row.
pub fn activate_system_tasks(w: &mut World, announces: &[lumeris_db::announce::Announce]) {
    w.activate_task(Box::new(AutoSaveServerSvar), 0, Due::Periodic { period_ms: 120_000 });
    for (n, a) in announces.iter().enumerate() {
        let t = TaskAnnounce { name: format!("公告{}", n + 1), text: a.text.clone() };
        w.activate_task(Box::new(t), a.due_ms, Due::Periodic { period_ms: a.period_ms });
    }
}
