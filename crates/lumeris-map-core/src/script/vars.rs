//! Script variables: server variables live in the world's `server_vars`.

use crate::db_writer::DbJob;
use crate::world::World;

/// Queues `DbJob::SaveServerVars` (the script does not await it).
pub fn save_server_vars(w: &mut World) {
    w.db.push(DbJob::SaveServerVars(Box::new(w.server_vars.clone())));
}
