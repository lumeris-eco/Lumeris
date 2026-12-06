//! Random and daily dungeons. Defaults for now: no map is a dungeon and no template exists, so every query
//! answers "no dungeon" and every event is a no-op.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_db::ids::{ActorKey, CharId};

use crate::content::daily_dungeon::DailyDungeonType;
use crate::server::Server;
use crate::world::World;

/// Why a dungeon is destroyed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestroyType {
    BossDown,
    QuestCancel,
    PartyDismiss,
    PartyMemberChange,
    TimeOver,
}

/// Request to create a daily dungeon.
#[derive(Debug, Clone)]
pub struct DailyDungeonReq {
    pub creator: CharId,
    pub template: u32,
    pub exit_map: u32,
    pub exit_x: u8,
    pub exit_y: u8,
    pub kind: DailyDungeonType,
    pub first_clear: bool,
}

/// Where a created dungeon starts.
#[derive(Debug, Clone, Copy)]
pub struct DungeonStart {
    pub id: u32,
    pub map_id: u32,
    pub entrance_x: u8,
    pub entrance_y: u8,
}

/// True when the map belongs to a dungeon.
pub fn is_dungeon(w: &World, map_id: u32) -> bool {
    let _ = (w, map_id);
    false
}

/// Direction and entrance cell sent in the map change packet when the map is a dungeon.
pub fn change_map_fields(w: &World, map_id: u32) -> Option<(u8, u8, u8)> {
    let _ = (w, map_id);
    None
}

/// Actor delete check: the last mob is gone on the end map of a dungeon.
pub fn on_end_map_cleared(w: &mut World, map_id: u32) {
    let _ = (w, map_id);
}

/// Return-home target inside a dungeon.
pub fn on_return_home(w: &mut World, pc: ActorKey) -> Option<(u32, u8, u8)> {
    let _ = (w, pc);
    None
}

/// Enter-map dungeon packets.
pub fn send_dungeon_event(w: &mut World, pc: ActorKey) {
    let _ = (w, pc);
}

/// x, y, dir for 0x1C84.
pub fn dungeon_map_pos(w: &World, map_id: u32) -> Option<(u8, u8, u8)> {
    let _ = (w, map_id);
    None
}

/// A party member change or party dismiss on a dungeon.
pub fn on_party_change(w: &mut World, dungeon_id: u32, kind: DestroyType) {
    let _ = (w, dungeon_id, kind);
}

/// A member left the party that owns the dungeon.
pub fn on_member_left(w: &mut World, dungeon_id: u32, left: CharId) {
    let _ = (w, dungeon_id, left);
}

/// True when a dungeon template with this id exists.
pub fn has_template(template: u32) -> bool {
    let _ = template;
    false
}

/// Creates a daily dungeon; called without the world lock.
pub fn create_daily(
    srv: Arc<Server>,
    req: DailyDungeonReq,
) -> BoxFuture<'static, Option<DungeonStart>> {
    let _ = (srv, req);
    Box::pin(async { None })
}

/// Destroys a dungeon (boss down, quest cancel, party change or time over).
pub fn destroy(w: &mut World, dungeon_id: u32, why: DestroyType) {
    let _ = (w, dungeon_id, why);
}

/// The maps of a dungeon.
pub fn dungeon_maps(w: &World, dungeon_id: u32) -> Vec<u32> {
    let _ = (w, dungeon_id);
    Vec::new()
}
