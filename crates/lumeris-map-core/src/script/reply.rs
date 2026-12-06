//! Reply handlers that resolve a pending slot. A reply with no matching slot is ignored.

use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::script as P;
use crate::script::pending::{Pending, resolve_pending};
use crate::world::World;

/// Handles the NPC input box reply (0x05F5).
pub fn on_npc_input_box(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let text = P::parse_input_box(&p.data)?;
    resolve_pending(w, sid, |s| match s {
        Pending::Input(tx) => {
            let _ = tx.send(text);
            Ok(())
        }
        other => Err(other),
    });
    Ok(())
}

/// Handles the NPC select reply (0x05F7).
pub fn on_npc_select(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let r = P::parse_select(&p.data)?;
    resolve_pending(w, sid, |s| match s {
        Pending::Select(tx) => {
            let _ = tx.send(r);
            Ok(())
        }
        other => Err(other),
    });
    Ok(())
}

/// Handles the NPC pet select reply (0x12CB).
pub fn on_npc_pet_select(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let r = P::parse_pet_select(&p.data)?;
    resolve_pending(w, sid, |s| match s {
        Pending::PetSelect(tx) => {
            let _ = tx.send(r);
            Ok(())
        }
        other => Err(other),
    });
    Ok(())
}
