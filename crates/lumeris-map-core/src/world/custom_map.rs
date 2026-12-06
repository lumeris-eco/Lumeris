//! The server-owned flying garden on maps 90001999 / 91000999 / 70000999 and its server castle.

use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::world::World;

/// Map-loaded step: sends the server flying garden's sky and weather (server vars `ServerFFBackground`,
/// `ServerFFWeather`).
pub fn enter_ff_on_map_loaded(w: &mut World, sid: SessionId) {
    let var = |w: &World, k: &str| w.server_vars.ints.get(k).copied().unwrap_or(0) as u8;
    let (sky, weather) = (var(w, "ServerFFBackground"), var(w, "ServerFFWeather"));
    w.send(sid, crate::packets::world::fg::fg_change_sky(sky));
    w.send(sid, crate::packets::world::fg::fg_change_weather(weather));
}

/// Sends the player to the server flying garden map; does nothing yet.
pub fn send_goto_ser_ff_map(w: &mut World, sid: SessionId) {
    let _ = (w, sid);
}

/// Furniture setup on the server castle (0x2059 on maps 90001999/91000999); accepted and ignored.
pub fn furniture_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let _ = (w, sid, p);
    Ok(())
}

/// Furniture remove on the server castle (0x205D); does nothing yet.
pub fn furniture_remove(w: &mut World, sid: SessionId, actor_id: u32) {
    let _ = (w, sid, actor_id);
}

/// Castle remove (0x203C); does nothing yet.
pub fn remove_castle(w: &mut World, sid: SessionId, item_id: u32) {
    let _ = (w, sid, item_id);
}

/// Castle setup (0x203A); accepted and ignored.
pub fn castle_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let _ = (w, sid, p);
    Ok(())
}

/// Room enter (0x2046); does nothing yet.
pub fn room_enter(w: &mut World, sid: SessionId) {
    let _ = (w, sid);
}
