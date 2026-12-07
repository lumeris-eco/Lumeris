//! Script API for stamp cards: stamping a slot, checking and clearing a genre.

use lumeris_db::actor::StampGenre;

use crate::packets::pc as pk;
use crate::pc::map_loaded::send_stamp;
use crate::script::ctx::{ScriptCtx, ScriptError};
use crate::world::World;

/// Queues the save of one genre's stamp value; a later save of the same genre replaces a still-queued one.
fn save_genre(w: &World, char_id: u32, genre: StampGenre, value: i16) {
    let g = genre as u8;
    w.db.push_latest(
        "save_stamp",
        (u64::from(char_id) << 8) | u64::from(g),
        Box::new(move |db| Box::pin(async move { db.save_stamp(char_id, g, value).await })),
    );
}

impl ScriptCtx {
    /// Stamps `slot` (a `stamp_slot` flag) of `genre`, saves the genre and sends `stamp_use`. Always `true`, also
    /// when the slot was already stamped.
    pub fn use_stamp(&mut self, genre: StampGenre, slot: i32) -> Result<bool, ScriptError> {
        self.with(|w, h| {
            let pc = w.pc_mut(h.pc).map_err(|_| ScriptError::PcGone)?;
            pc.stamp[genre].set_value(slot, true);
            let (c, v) = (pc.char_id.0, pc.stamp[genre].value as i16);
            save_genre(w, c, genre, v);
            if let Some(s) = h.sid {
                w.send(s, pk::stamp_use(genre));
            }
            Ok(true)
        })?
    }

    /// Whether every slot of `genre` is stamped (ONE..TEN; `Special` needs ONE..EIGHT).
    pub fn check_stamp_genre(&mut self, genre: StampGenre) -> Result<bool, ScriptError> {
        self.pc_mut(|pc| pc.stamp.is_complete(genre))
    }

    /// Clears every slot of `genre` and resends both stamp pages.
    pub fn clear_stamp_genre(&mut self, genre: StampGenre) -> Result<(), ScriptError> {
        self.with(|w, h| {
            let pc = w.pc_mut(h.pc).map_err(|_| ScriptError::PcGone)?;
            pc.stamp[genre].value = 0;
            let c = pc.char_id.0;
            // security: the cleared card is saved at once, so a crash before the next full save cannot hand the
            // completion prize out twice
            save_genre(w, c, genre, 0);
            if let Some(s) = h.sid {
                send_stamp(w, s);
            }
            Ok(())
        })?
    }
}
