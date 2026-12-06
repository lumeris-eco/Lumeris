//! Script API for combat.

use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;

use crate::combat::{MobCallback, MobCallbackKind, set_mob_callback};
use crate::script::ctx::{ScriptCtx, ScriptError};
use crate::world::spatial;

impl ScriptCtx {
    /// Spawns `count` mobs at tile `(x, y)` of `map` (converted with the map's size), move range 1000, each with the
    /// optional death callback.
    pub fn spawn_mob(
        &mut self,
        map: u32,
        x: u8,
        y: u8,
        mob: u32,
        count: i32,
        cb: Option<(MobCallback, MobCallbackKind)>,
    ) -> Result<Vec<ActorKey>, ScriptError> {
        self.with(|w, _| {
            let nre = || ScriptError::Msg("a required object is missing.".into());
            let info = w.maps.get(&map).map(|m| m.info).ok_or_else(nre)?;
            let (x, y) = (pos_x8to16(x, info.width), pos_y8to16(y, info.height));
            let mut mobs = Vec::new();
            for _ in 0..count {
                let k = spatial::spawn_mob(w, map, mob, x, y, 1000, None).ok_or_else(nre)?;
                if let Some((f, kind)) = cb {
                    set_mob_callback(w, k, kind, f);
                }
                mobs.push(k);
            }
            Ok(mobs)
        })?
    }
}
