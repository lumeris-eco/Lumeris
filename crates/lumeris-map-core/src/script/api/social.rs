//! Script API for social features: motions, NPC trade, boards, rings, tamaire, pprotect, bonds and broadcasts.

use lumeris_db::global::MotionType;
use lumeris_db::ids::RingId;
use lumeris_db::item::Item;
use lumeris_db::social::Ring;
use tokio::sync::oneshot;

use crate::packets::social::{chat as cpk, pprotect as ppk, tamaire as tpk};
use crate::script::ctx::{ScriptCtx, ScriptError};
use crate::script::pending::{Pending, install_pending};
use crate::social;

impl ScriptCtx {
    /// Plays `motion` on the PC (`looped` = 1 repeats it).
    pub fn motion_pc(&mut self, motion: MotionType, looped: u8) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Some(s) = h.sid {
                social::chat::send_motion(w, s, motion, looped);
            }
        })
    }

    /// Opens an NPC trade and returns the items the player handed over (`[]` = cancelled). The trade handlers
    /// resolve the pending slot; nothing polls.
    pub async fn npc_trade(&mut self, npc_name: &str) -> Result<Vec<Item>, ScriptError> {
        let rx = self.with(|w, h| {
            let sid = h.sid?;
            let (tx, rx) = oneshot::channel();
            social::trade::start_npc(w, sid, npc_name);
            install_pending(w, sid, Pending::Trade(tx));
            Some(rx)
        })?;
        let rx = rx.ok_or(ScriptError::PcGone)?;
        rx.await.map_err(|_| ScriptError::PcGone)
    }

    /// Opens board `bbs_id`; resolves when the board is closed.
    pub async fn open_bbs(&mut self, bbs_id: u32, cost: u32) -> Result<(), ScriptError> {
        let rx = self.with(|w, h| {
            let sid = h.sid?;
            let (tx, rx) = oneshot::channel();
            social::community::open_bbs(w, sid, bbs_id, cost);
            install_pending(w, sid, Pending::Bbs(tx));
            Some(rx)
        })?;
        let rx = rx.ok_or(ScriptError::PcGone)?;
        rx.await.map_err(|_| ScriptError::PcGone)
    }

    /// Creates a ring named `name` with the PC as master (`None` = name taken or no database).
    pub async fn create_ring(&mut self, name: &str) -> Result<Option<RingId>, ScriptError> {
        let name = name.to_owned();
        let rx = self.with(|w, h| {
            let sid = h.sid?;
            let (tx, rx) = oneshot::channel();
            w.spawn.db_then(
                move |db| {
                    Box::pin(async move {
                        let mut ring = Ring { name, ..Ring::default() };
                        matches!(db.new_ring(&mut ring).await, Ok(true)).then_some(ring)
                    })
                },
                move |w, ring| {
                    let _ = tx.send(ring.and_then(|r| social::ring::ring_created(w, sid, r)));
                },
            );
            Some(rx)
        })?;
        let Some(rx) = rx else { return Ok(None) };
        Ok(rx.await.ok().flatten())
    }

    /// Sends the ring info of `ring` with reason `Updated` (used by quest scripts).
    pub fn update_ring_info(&mut self, ring: RingId) -> Result<(), ScriptError> {
        self.with(|w, _| social::ring::update_ring_info(w, ring, social::ring::RingInfoReason::Updated))
    }

    /// Opens the tamaire list window.
    pub fn open_tamaire_list_ui(&mut self) -> Result<(), ScriptError> {
        self.send_self(tpk::list_ui())
    }

    /// Posts the PC's heart on the tamaire list for 7 days with `comment`.
    pub fn post_tamaire_lending(&mut self, comment: &str) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Some(s) = h.sid {
                social::tamaire::post_lending(w, s, comment);
            }
        })
    }

    /// Opens the pprotect list window.
    pub fn open_pprotect_list(&mut self) -> Result<(), ScriptError> {
        self.send_self(ppk::initi())
    }

    /// Tenkai NPC: `recalc_pupilin_limit` + `send_bond_points`.
    pub fn send_bond_points(&mut self) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Ok(pc) = w.pc_mut(h.pc) {
                social::bond::recalc_pupilin_limit(pc);
            }
            if let Some(s) = h.sid {
                social::bond::send_bond_points(w, s);
            }
        })
    }

    /// Mall Megaphone: a whole-server chat line (`chat_whole`) to every online session.
    pub fn broadcast_whole_chat(&mut self, sender: &str, content: &str) -> Result<(), ScriptError> {
        let b = cpk::chat_whole(sender, content);
        self.with(|w, _| {
            let all: Vec<_> = w.online_players().collect();
            for s in all {
                w.send(s, b.clone());
            }
        })
    }

    fn send_self(&mut self, b: Vec<u8>) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Some(s) = h.sid {
                w.send(s, b);
            }
        })
    }
}

impl ScriptCtx {
    /// Announces `text` on map `map` (`broadcast::announce`).
    pub fn announce(&mut self, map: u32, text: &str) -> Result<(), ScriptError> {
        self.with(|w, _| crate::world::broadcast::announce(w, map, text))
    }
}
