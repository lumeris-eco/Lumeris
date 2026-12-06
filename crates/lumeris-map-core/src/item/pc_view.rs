//! PC arms (see `pc_arm`) owned by the item module.

use lumeris_db::ids::ActorKey;

use crate::events::MapEventArgs;
use crate::ids::SessionId;
use crate::world::World;

/// PC arm of `ChangeEquip`: sends the equip update of `a` to the viewer `sid`.
pub fn on_actor_change_equip(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    if let Some(b) = super::equip_update_packet(w, a) {
        w.send(sid, b);
    }
}
