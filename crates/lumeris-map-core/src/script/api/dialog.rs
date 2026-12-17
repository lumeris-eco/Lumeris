//! Dialog API: say, select, input, wait, sound, effect, fade, navigate. Every packet goes to the run's session; a
//! run without one sends nothing.

use std::time::Duration;

use tokio::sync::oneshot;

use crate::packets::script as P;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::script::pending::{Pending, install_pending};
use crate::script::{npc_name, say};

impl ScriptCtx {
    /// Raw packet to the run's client.
    pub fn send_raw(&mut self, p: Vec<u8>) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                w.send(sid, p);
            }
        })
    }

    /// NPC dialog line: npc = event id, title = its NPC name or "".
    pub fn say(&mut self, motion: u16, msg: &str) -> ScriptResult {
        self.say_npc(self.event_id, motion, msg)
    }

    /// NPC dialog line from the event's NPC with an explicit title.
    pub fn say_t(&mut self, motion: u16, msg: &str, title: &str) -> ScriptResult {
        self.say_npc_t(self.event_id, motion, msg, title)
    }

    /// NPC dialog line from `npc`: title = NPC name of `npc` or "".
    pub fn say_npc(&mut self, npc: u32, motion: u16, msg: &str) -> ScriptResult {
        self.say_npc_t(npc, motion, msg, &npc_name(npc))
    }

    /// NPC dialog line from `npc` with an explicit title.
    pub fn say_npc_t(&mut self, npc: u32, motion: u16, msg: &str, title: &str) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                say(w, sid, npc, motion, msg, title);
            }
        })
    }

    /// [`Self::say_npc_t`] with face picture `face` (`npc_face_pict.csv` id) for the bottom message box.
    pub fn say_npc_face(&mut self, npc: u32, motion: u16, msg: &str, title: &str, face: u32) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                crate::script::say_face(w, sid, npc, motion, msg, title, face);
            }
        })
    }

    /// Installs the reply slot `slot`, sends `prompt` and waits without the lock. A run that is not its session's
    /// dialog run gets `Msg("no dialog")` and sends nothing. `Ok(None)` = `timeout` elapsed; a dropped slot
    /// (replaced, client gone) is `PcGone`.
    pub async fn wait_reply<T: Send + 'static>(
        &mut self,
        prompt: Option<Vec<u8>>,
        slot: fn(oneshot::Sender<T>) -> Pending,
        timeout: Option<Duration>,
    ) -> Result<Option<T>, ScriptError> {
        let run = self.run();
        let rx = self.with(|w, h| {
            let sid = h.sid.filter(|s| w.sessions.get(s).is_some_and(|s| s.script.dialog == Some(run)))?;
            let (tx, rx) = oneshot::channel();
            install_pending(w, sid, slot(tx));
            if let Some(p) = prompt {
                w.send(sid, p);
            }
            Some(rx)
        })?;
        let rx = rx.ok_or_else(|| ScriptError::Msg("no dialog".into()))?;
        match timeout {
            None => rx.await.map(Some).map_err(|_| ScriptError::PcGone),
            Some(d) => match tokio::time::timeout(d, rx).await {
                Ok(r) => r.map(Some).map_err(|_| ScriptError::PcGone),
                Err(_) => Ok(None),
            },
        }
    }

    /// Selection window: the 1-based reply (255 = cancel).
    pub async fn select(&mut self, title: &str, confirm: &str, options: &[&str]) -> Result<u8, ScriptError> {
        self.select_cancel(title, confirm, false, options).await
    }

    /// Selection window with an optional cancel. intentional (client-visible): an empty option is a script error
    /// before anything is sent.
    pub async fn select_cancel(
        &mut self,
        title: &str,
        confirm: &str,
        can_cancel: bool,
        options: &[&str],
    ) -> Result<u8, ScriptError> {
        let p = P::npc_select(title, confirm, options, can_cancel).map_err(ScriptError::Msg)?;
        let r = self.wait_reply(Some(p), Pending::Select, None).await?.unwrap_or_default();
        self.send_raw(P::select_result())?;
        Ok(r)
    }

    /// Input box: the reply with NULs removed ("" on cancel).
    pub async fn input_box(&mut self, title: &str, kind: i32) -> Result<String, ScriptError> {
        Ok(self.wait_reply(Some(P::input_box(title, kind)), Pending::Input, None).await?.unwrap_or_default())
    }

    /// Sends only the wait packet 0x05EB; there is no server-side delay.
    pub fn wait(&mut self, ms: u32) -> ScriptResult {
        self.send_raw(P::wait(ms))
    }

    /// Plays a sound effect.
    pub fn play_sound(&mut self, sound: u32, looped: bool, volume: u32, balance: u8) -> ScriptResult {
        self.send_raw(P::play_sound(sound, looped.into(), volume, balance, false))
    }

    /// Changes the BGM (balance is not sent).
    pub fn change_bgm(&mut self, sound: u32, looped: bool, volume: u32, balance: u8) -> ScriptResult {
        let _ = balance;
        self.send_raw(P::change_bgm(sound, looped.into(), volume))
    }

    /// Shows an effect on the PC itself.
    pub fn show_effect(&mut self, effect: u32) -> ScriptResult {
        let target = self.with(|w, h| w.actor(h.pc).map(|a| a.actor_id.0))?.map_err(|_| ScriptError::PcGone)?;
        self.show_effect_on(target, effect)
    }

    /// Shows an effect on actor id `target`.
    pub fn show_effect_on(&mut self, target: u32, effect: u32) -> ScriptResult {
        self.send_raw(P::show_effect(target, 0xFF, 0xFF, 0xFFFF, effect, true))
    }

    /// Shows an effect on `target` with a height and a one-time flag.
    pub fn show_effect_on_ex(&mut self, target: u32, height: u16, effect: u32, one_time: bool) -> ScriptResult {
        self.send_raw(P::show_effect(target, 0xFF, 0xFF, height, effect, one_time))
    }

    /// Shows a position effect at tile `(x, y)`, actor 0xFFFFFFFF.
    pub fn show_effect_at(&mut self, x: u8, y: u8, effect: u32) -> ScriptResult {
        self.send_raw(P::show_effect(0xFFFF_FFFF, x, y, 0xFFFF, effect, true))
    }

    /// Shows a position effect with a height and a one-time flag.
    pub fn show_effect_at_ex(&mut self, x: u8, y: u8, height: u16, effect: u32, one_time: bool) -> ScriptResult {
        self.send_raw(P::show_effect(0xFFFF_FFFF, x, y, height, effect, one_time))
    }

    /// Opens the picture window with the client picture `path` (relative to `data/sprite/`) and a window title.
    pub fn show_picture(&mut self, path: &str, title: &str) -> ScriptResult {
        self.send_raw(P::show_picture(path, title))
    }

    /// Screen fade: `kind` in = 0 / out = 1, `effect` black = 0 / white = 1.
    pub fn fade(&mut self, kind: u8, effect: u8) -> ScriptResult {
        self.send_raw(P::fade(kind, effect))
    }

    /// Shows the navigation arrow to tile `(x, y)`.
    pub fn navigate(&mut self, x: u8, y: u8) -> ScriptResult {
        self.send_raw(P::navigation(x, y, 255))
    }

    /// Removes the navigation arrow.
    pub fn navigate_cancel(&mut self) -> ScriptResult {
        self.send_raw(P::navigation_cancel())
    }
}
