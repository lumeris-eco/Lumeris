//! Chat commands. Only the two open shop commands, which the client's own shop and mall buttons type, are handled.

use std::path::Path;

use lumeris_db::actor::PlayerUsingShopType;

use crate::ids::SessionId;
use crate::world::World;

/// Loads the GM level of each command; nothing to load.
pub fn gm_levels_init(path: &Path) -> anyhow::Result<()> {
    let _ = path;
    Ok(())
}

/// True if `text` was a command (then it is not sent as chat). Only the first word counts, case ignored.
pub fn process_command(w: &mut World, sid: SessionId, text: &str) -> bool {
    let cmd = text.split(' ').next().unwrap_or_default().to_lowercase();
    if cmd != "/ncshop" && cmd != "/vcashshop" {
        return false;
    }
    let Ok(k) = w.session_pc(sid) else { return true };
    if cmd == "/ncshop" {
        if let Err(e) = crate::quest::npc::nc_shop_open(w, sid, k, PlayerUsingShopType::NcShop) {
            tracing::warn!("/ncshop: {e}");
        }
    } else if crate::config::cfg().vshop_closed {
        // security: a mall closed by the operator stays closed for the client button
        crate::social::chat::send_system_text(w, sid, "The mall is closed.");
    } else {
        crate::quest::npc::v_shop_open(w, sid, k);
    }
    true
}

/// GM motion-mask command; a no-op.
pub fn send_motion_mask_raw(w: &mut World, sid: SessionId) {
    let _ = (w, sid);
}

/// GM PK mode switch; a no-op.
pub fn pk_mode(w: &mut World, on: bool) {
    let _ = (w, on);
}
