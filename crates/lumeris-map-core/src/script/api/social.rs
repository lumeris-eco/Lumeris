//! Script API for social features: motions, NPC trade, boards, rings, tamaire, pprotect, bonds and broadcasts.

use lumeris_db::global::MotionType;
use lumeris_db::ids::{CharId, RingId};
use lumeris_db::item::Item;
use lumeris_db::social::Ring;
use tokio::sync::oneshot;

use crate::packets::social::{chat as cpk, pprotect as ppk, tamaire as tpk};
use crate::script::ctx::{ScriptCtx, ScriptError};
use crate::script::pending::{Pending, install_pending};
use crate::social;
use crate::social::ring::RingRefusal;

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

    /// True when the PC is master of its ring.
    pub fn ring_is_master(&mut self) -> Result<bool, ScriptError> {
        self.with(|w, h| h.sid.is_some_and(|s| social::ring::is_master(w, s)))
    }

    /// The running master election of the PC's ring, if any.
    pub fn ring_election(&mut self) -> Result<Option<social::ring::ElectionView>, ScriptError> {
        self.with(|w, h| h.sid.and_then(|s| social::ring::election_view(w, s, crate::partner::now())))
    }

    /// Dissolves the PC's ring (master only, not during an election).
    pub fn ring_disband(&mut self) -> Result<Result<(), RingRefusal>, ScriptError> {
        self.ring_call(social::ring::disband)
    }

    /// Members standing near the master who may be offered the master role.
    pub fn ring_nearby_members(&mut self) -> Result<Vec<(CharId, String)>, ScriptError> {
        self.with(|w, h| h.sid.map(|s| social::ring::nearby_members(w, s)).unwrap_or_default())
    }

    /// The master offers its role to `target`.
    pub fn ring_offer_master(&mut self, target: CharId) -> Result<Result<(), RingRefusal>, ScriptError> {
        self.with(|w, h| match h.sid {
            Some(s) => social::ring::offer_leader(w, s, target, crate::partner::now()),
            None => Err(RingRefusal::NoRing),
        })
    }

    /// True when a master handover offer waits for the PC.
    pub fn ring_has_offer(&mut self) -> Result<bool, ScriptError> {
        self.with(|w, h| h.sid.is_some_and(|s| social::ring::has_offer(w, s, crate::partner::now())))
    }

    /// The offered member accepts the master role.
    pub fn ring_accept_master(&mut self) -> Result<Result<(), RingRefusal>, ScriptError> {
        self.ring_call(social::ring::accept_leader)
    }

    /// The PC stands for ring master.
    pub fn ring_stand(&mut self) -> Result<Result<(), RingRefusal>, ScriptError> {
        self.ring_call(social::ring::stand)
    }

    /// The PC agrees with the running election's candidate.
    pub fn ring_vote(&mut self) -> Result<Result<(), RingRefusal>, ScriptError> {
        self.ring_call(social::ring::vote)
    }

    fn ring_call(
        &mut self,
        f: fn(&mut crate::world::World, crate::ids::SessionId, chrono::NaiveDateTime) -> Result<(), RingRefusal>,
    ) -> Result<Result<(), RingRefusal>, ScriptError> {
        self.with(|w, h| match h.sid {
            Some(s) => f(w, s, crate::partner::now()),
            None => Err(RingRefusal::NoRing),
        })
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
