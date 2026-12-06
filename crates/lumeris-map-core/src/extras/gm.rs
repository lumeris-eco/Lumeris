//! GM commands. No command is handled: every entry point keeps its default.

use std::path::Path;

use crate::ids::SessionId;
use crate::world::World;

/// Loads the GM level of each command; nothing to load.
pub fn gm_levels_init(path: &Path) -> anyhow::Result<()> {
    let _ = path;
    Ok(())
}

/// True if `text` was a GM command (then it is not sent as chat).
pub fn process_command(w: &mut World, sid: SessionId, text: &str) -> bool {
    let _ = (w, sid, text);
    false
}

/// GM motion-mask command; a no-op.
pub fn send_motion_mask_raw(w: &mut World, sid: SessionId) {
    let _ = (w, sid);
}

/// GM PK mode switch; a no-op.
pub fn pk_mode(w: &mut World, on: bool) {
    let _ = (w, on);
}
