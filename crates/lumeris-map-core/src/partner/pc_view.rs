//! Player event handlers for possession.

use lumeris_db::ids::ActorKey;

use crate::events::MapEventArgs;
use crate::ids::SessionId;
use crate::packets::partner as pk;
use crate::world::World;

/// Sends the possession result, or a possession cancel for a cancel arg.
pub fn on_actor_possession(
    w: &mut World,
    sid: SessionId,
    _a: ActorKey,
    args: Option<&MapEventArgs>,
) {
    let Some(MapEventArgs::Possession(a)) = args else {
        return;
    };
    let b = if a.cancel {
        pk::possession_cancel(a.from_id, a.to_id, a.result as u8, a.x, a.y, a.dir)
    } else {
        pk::possession_result(a.from_id, a.to_id, a.result)
    };
    w.send(sid, b);
}
