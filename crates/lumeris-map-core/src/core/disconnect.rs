//! The disconnect / logout sequence: one fixed list of calls to each module's logout step. A module step that
//! covers several actions runs at the position of the last one that must happen before the save.

use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;
use lumeris_db::persist::{CharSave, SaveScope};

use crate::config::cfg;
use crate::db_writer::DbJob;
use crate::ids::SessionId;
use crate::session::SessionState;
use crate::world::World;
use crate::{HResult, l10n};

type Step = fn(&mut World, SessionId) -> HResult;

/// Runs one logout step: a failing step is logged and the sequence goes on, so the save always
/// runs.
fn run(w: &mut World, sid: SessionId, name: &str, f: Step) {
    if let Err(e) = f(w, sid) {
        tracing::debug!("logout {sid:?}: {name}: {e}");
    }
}

/// Logs a session out. Runs once per connection, in one step; removes the session
/// and wakes its connection task, which closes the socket.
pub fn logout(w: &mut World, sid: SessionId) {
    let Some(s) = w.sessions.get_mut(&sid) else { return };
    s.state = SessionState::Disconnected; // first, before any logout step
    let kick = s.kick.clone();
    run(w, sid, "script", crate::script::on_logout); // script logout hooks
    if let Some(pc) = w.sessions.get(&sid).and_then(|s| s.pc) {
        logout_pc(w, sid, pc); // no character, no save
    }
    w.sessions.remove(&sid);
    kick.notify_one();
}

fn logout_pc(w: &mut World, sid: SessionId, pc: ActorKey) {
    // log the logout and mark the online statistics for refresh
    if let Ok(p) = w.pc(pc) {
        let line = l10n::fmt_net(l10n::strings().player_log_out.unwrap_or(""), &[&p.name]).unwrap_or_default();
        tracing::info!("{line}");
    }
    tracing::info!("online players: {}", w.online_players().count().saturating_sub(1));
    w.core.stats_dirty = true;
    // mark the character offline in the SQL log
    let char_id = w.sessions.get(&sid).and_then(|s| s.char_id).or_else(|| w.pc(pc).ok().map(|p| p.char_id));
    if let Some(c) = char_id.filter(|_| cfg().sql_log) {
        w.db.push(DbJob::SetOnline(c, false));
    }
    run(w, sid, "tent", crate::world::actors::logout_tent);
    run(w, sid, "housing", crate::housing::on_logout);
    // the character is offline before the module steps run
    if let Ok(p) = w.pc_mut(pc) {
        p.online = false;
    }
    run(w, sid, "partner", crate::partner::on_logout);
    run(w, sid, "social", crate::social::on_logout);
    run(w, sid, "content", crate::content::on_logout);
    run(w, sid, "quest", crate::quest::on_logout);
    run(w, sid, "item", crate::item::on_logout);
    run(w, sid, "item window", crate::item::window::on_logout);
    run(w, sid, "timed", crate::timed::on_logout);
    run(w, sid, "combat", crate::combat::on_logout);
    run(w, sid, "map", crate::world::actors::on_logout);
    // save the character (items + full info) and the account
    match w.pc(pc) {
        Ok(p) => {
            let save = CharSave::capture(p, SaveScope { item_info: true, full_info: true }, &lumeris_db::gd().maps);
            let account = w.sessions.get(&sid).and_then(|s| s.account.clone()).map(Box::new);
            w.db.push(DbJob::SaveChar(Box::new(save), account));
        }
        Err(_) => tracing::error!("logout {sid:?}: character gone before the save"),
    }
    run(w, sid, "pc", crate::pc::on_logout); // visible actors and the status part
    // the actor stays as golem owner or possession host, else it is disposed
    let (golem, possessing) = (
        w.sessions.get(&sid).is_some_and(|s| s.golem_logout),
        w.pc(pc).is_ok_and(|p| p.possession_target != 0),
    );
    crate::script::timers::on_logout(w, pc);
    let tasks: Vec<_> = w.actor_rt_mut(pc).map(|rt| rt.tasks.drain().map(|(_, id)| id).collect()).unwrap_or_default();
    for id in tasks {
        w.deactivate_task(id);
    }
    if !golem && !possessing {
        crate::world::actors::drop_actor(w, pc);
    }
}

/// Instance exit position: an exit `(x, y)` in tiles of an exit map `width` tiles wide.
/// intentional (client-visible): Y is converted with the exit map's **width**; the saved
/// position is visible at the next login.
pub fn instance_exit_pos(x: u8, y: u8, exit_width: u16) -> (i16, i16) {
    (pos_x8to16(x, exit_width), pos_y8to16(y, exit_width))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_exit_y_uses_width() {
        assert_eq!(instance_exit_pos(10, 20, 256), (pos_x8to16(10, 256), pos_y8to16(20, 256)));
        assert_ne!(instance_exit_pos(10, 20, 256).1, pos_y8to16(20, 128));
    }
}
