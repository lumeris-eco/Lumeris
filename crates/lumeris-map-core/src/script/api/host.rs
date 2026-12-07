//! Script API provided by the script host itself: warps, random, event start, delays and database jobs.

use std::time::Duration;

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::pg::Db;
use tokio::sync::oneshot;

use crate::packets::script as P;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::script::{RunHome, event_activate};

/// The script error text for a missing object.
const MISSING_REF: &str = "a required object is missing.";

impl ScriptCtx {
    /// Warps to tile `(x, y)` of a hosted map only; the tiles convert with the new map's size.
    pub fn warp(&mut self, map: u32, x: u8, y: u8) -> ScriptResult {
        // the live map first: an instance id has no map data entry of its own
        let live = self.with(|w, _| w.maps.get(&map).map(|m| (m.info.width, m.info.height)))?;
        let Some((width, height)) = live.or_else(|| gd().maps.get(map).map(|i| (i.width, i.height))) else {
            return if self.with(|w, _| w.hosted_maps.contains(&map))? { Err(ScriptError::Msg(MISSING_REF.into())) } else { Ok(()) };
        };
        self.warp_pos(map, pos_x8to16(x, width), pos_y8to16(y, height))
    }

    /// Warps to position `(x, y)` (map units) of a hosted map only; an active marionette ends first.
    pub fn warp_pos(&mut self, map: u32, x: i16, y: i16) -> ScriptResult {
        self.with(|w, h| {
            if !w.hosted_maps.contains(&map) {
                return Ok(());
            }
            if w.pc(h.pc).map_err(|_| ScriptError::PcGone)?.marionette.is_some() {
                crate::partner::marionette::marionette_deactivate(w, h.pc);
            }
            crate::world::map_change::send_actor_to_map(w, h.pc, map, x, y, false);
            Ok(())
        })?
    }

    /// A random value in `min..=max` (see `World::rnd`); only min > max + 1 is a script error.
    pub fn random(&mut self, min: i32, max: i32) -> Result<i32, ScriptError> {
        if i64::from(min) > i64::from(max) + 1 {
            return Err(ScriptError::Msg("random: min > max + 1".into()));
        }
        self.with(|w, _| w.rnd(min, max))
    }

    /// Starts event `id`: the running dialog run is detached to the background (it keeps running and sending), then
    /// current-event is sent and the event activates. The detached run cannot clear the new run's state, because its
    /// home is checked by `RunId`.
    pub fn start_event(&mut self, id: u32) -> ScriptResult {
        self.with(|w, h| {
            let Some(sid) = h.sid else { return };
            if let Some(s) = w.sessions.get_mut(&sid)
                && let Some(run) = s.script.dialog.take()
            {
                s.script.current_event = None;
                if let Some(rs) = s.script.running.take() {
                    w.script.background.insert(run, rs);
                }
                w.script.homes.insert(run, RunHome::Background);
            }
            w.send(sid, P::current_event(id));
            event_activate(w, sid, id);
        })
    }

    /// Server-side delay; resumes through the script driver.
    pub async fn sleep(&mut self, d: Duration) -> ScriptResult {
        tokio::time::sleep(d).await;
        Ok(())
    }

    /// Runs `io` without the lock as a spawned job and resumes with its result. `PcGone` if the job is dropped
    /// (server shutting down).
    pub async fn db<T: Send + 'static>(
        &mut self,
        io: impl FnOnce(Db) -> BoxFuture<'static, T> + Send + 'static,
    ) -> Result<T, ScriptError> {
        let (tx, rx) = oneshot::channel();
        self.with(|w, _| {
            w.spawn.db_then(io, move |_, r| {
                let _ = tx.send(r);
            })
        })?;
        rx.await.map_err(|_| ScriptError::PcGone)
    }
}
