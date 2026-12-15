//! Script host: runs stored in the world, polled under the lock.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, mpsc};

use lumeris_db::item::ItemType;
use tokio::sync::Notify;

pub use ctx::{Here, ScriptCtx, ScriptError, ScriptFn, ScriptResult};
pub use pending::Pending;
pub use registry::{EventDef, EventKind, QuestTexts, Registry};
pub use runner::RunningScript;

use crate::HResult;
use crate::ids::{RunId, SessionId};
use crate::packets::script as P;
use crate::world::World;

pub mod api;
pub mod ctx;
pub mod pending;
pub mod registry;
pub mod reply;
pub mod runner;
pub mod skill_event;
pub mod timers;
pub mod vars;

/// Per-session script state: the dialog run, the current event and the pending reply.
#[derive(Default)]
pub struct ScriptSession {
    /// The dialog run of this session, while it is not being polled.
    pub running: Option<RunningScript>,
    /// The dialog run, also while it is out of `running` for a poll (`Some` = the session is busy).
    pub dialog: Option<RunId>,
    pub pending: Option<Pending>,
    /// The event of the dialog run, cleared when the run ends.
    pub current_event: Option<u32>,
    /// The last activated event id, never cleared (read by `send_quest_info`).
    pub current_event_id: u32,
}

/// Where a live run is stored; absent = aborted (its future is dropped wherever it is).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunHome {
    Dialog(SessionId),
    Background,
}

/// World-wide script state.
pub struct ScriptWorld {
    pub registry: Registry,
    /// Runs without a dialog: mob callbacks, PC-less timers, detached `start_event` runs.
    pub background: BTreeMap<RunId, RunningScript>,
    pub homes: HashMap<RunId, RunHome>,
    pub next_run: u64,
    pub timers: timers::ScriptTimers,
    /// Wake queue of `ScriptWaker`, drained by `finish_step`.
    pub ready_tx: mpsc::Sender<RunId>,
    pub ready_rx: mpsc::Receiver<RunId>,
    /// Notified on every wake; the script-driver task runs an empty step for wakes outside a step.
    pub driver: Arc<Notify>,
    /// Script-owned NPC visibility for a PC: `Some(visible)` overrides the PC's `npc_states`, `None` keeps them.
    pub npc_visibility: NpcVisibility,
}

/// See [`ScriptWorld::npc_visibility`].
pub type NpcVisibility = fn(&lumeris_db::actor::ActorPc, u32) -> Option<bool>;

impl Default for ScriptWorld {
    fn default() -> Self {
        let (ready_tx, ready_rx) = mpsc::channel();
        Self {
            registry: Registry::default(),
            background: BTreeMap::new(),
            homes: HashMap::new(),
            next_run: 0,
            timers: Default::default(),
            ready_tx,
            ready_rx,
            driver: Arc::new(Notify::new()),
            npc_visibility: |_, _| None,
        }
    }
}

fn pc_online(w: &World, sid: SessionId) -> bool {
    w.session_pc(sid).and_then(|k| w.pc(k)).is_ok_and(|p| p.online)
}

/// The NPC table name of `id`, or "" (the default `say` title).
pub fn npc_name(id: u32) -> String {
    lumeris_db::data::gd().npcs.get(id).map(|n| n.name.clone()).unwrap_or_default()
}

/// Sends the event start and event start result packets while the PC is online.
pub fn send_event_start(w: &mut World, sid: SessionId, id: u32) {
    if pc_online(w, sid) {
        w.send(sid, P::event_start());
        w.send(sid, P::event_start_result(id));
    }
}

/// Sends the event end packet while the PC is online.
pub fn send_event_end(w: &mut World, sid: SessionId) {
    if pc_online(w, sid) {
        w.send(sid, P::event_end());
    }
}

/// Sends the NPC message start packet while the PC is online.
pub fn send_npc_message_start(w: &mut World, sid: SessionId) {
    if pc_online(w, sid) {
        w.send(sid, P::message_start());
    }
}

/// Sends the NPC message end packet while the PC is online.
pub fn send_npc_message_end(w: &mut World, sid: SessionId) {
    if pc_online(w, sid) {
        w.send(sid, P::message_end());
    }
}

/// Sends one NPC message while the PC is online: the '%' transform, then chunks of up to 50 UTF-16 units.
pub fn send_npc_message(w: &mut World, sid: SessionId, npc: u32, message: &str, motion: u16, title: &str) {
    send_npc_message_face(w, sid, npc, message, motion, title, 0);
}

/// [`send_npc_message`] with face picture `face` (the client's `npc_face_pict.csv` id).
// Limit: the face id as a u32 right after the title's NUL is a guess (bytes 6-7 showed nothing); confirm in client
pub fn send_npc_message_face(
    w: &mut World,
    sid: SessionId,
    npc: u32,
    message: &str,
    motion: u16,
    title: &str,
    face: u32,
) {
    if !pc_online(w, sid) {
        return;
    }
    for chunk in message_chunks(&percent_transform(message)) {
        let mut p = P::npc_message(npc, &chunk, motion, title);
        let at = p.len() - 6;
        p[at..at + 4].copy_from_slice(&face.to_be_bytes());
        w.send(sid, p);
    }
}

/// The '%' transform. intentional, and shown to the player as is: "a%b%c" becomes "a$Pab$Pabc".
pub fn percent_transform(message: &str) -> String {
    if !message.contains('%') {
        return message.to_owned();
    }
    let pieces: Vec<&str> = message.split('%').collect();
    let (mut out, mut temp) = (String::new(), String::new());
    for (i, piece) in pieces.iter().enumerate() {
        temp.push_str(piece);
        temp = temp.replace("$P", "");
        if i != pieces.len() - 1 {
            temp.push_str("$P");
        }
        out.push_str(&temp);
    }
    out
}

/// Chunks of up to 50 UTF-16 units; a non-last chunk ending in '$' gives that unit to the next chunk.
pub fn message_chunks(message: &str) -> Vec<String> {
    let units: Vec<u16> = message.encode_utf16().collect();
    if units.len() <= 50 {
        return vec![message.to_owned()];
    }
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < units.len() {
        let mut len = (units.len() - pos).min(50);
        if len > 1 && pos + len < units.len() && units[pos + len - 1] == u16::from(b'$') {
            len -= 1;
        }
        if len > 1 && pos + len < units.len() && (0xD800..0xDC00).contains(&units[pos + len - 1]) {
            tracing::warn!("NPC message chunk cut through a surrogate pair");
            len -= 1;
        }
        out.push(String::from_utf16_lossy(&units[pos..pos + len]));
        pos += len;
    }
    out
}

/// One NPC message per `;` piece between a message start and end; empty `;` pieces are skipped.
pub fn say(w: &mut World, sid: SessionId, npc: u32, motion: u16, message: &str, title: &str) {
    say_face(w, sid, npc, motion, message, title, 0);
}

/// [`say`] with face picture `face`.
pub fn say_face(w: &mut World, sid: SessionId, npc: u32, motion: u16, message: &str, title: &str, face: u32) {
    send_npc_message_start(w, sid);
    for piece in message.split(';').filter(|p| !p.is_empty()) {
        send_npc_message_face(w, sid, npc, piece, motion, title, face);
    }
    send_npc_message_end(w, sid);
}

/// The `t_int` the item use handler sets to the id of the item whose event it starts.
pub const USED_ITEM: &str = "UsedItemId";

/// Starts event `event_id` for the session: aborts the session's run, stores the new one and marks it ready; its
/// first segment runs in `finish_step`. An unknown id shows a not-implemented text (GMs see the id).
pub fn event_activate(w: &mut World, sid: SessionId, event_id: u32) {
    let Ok(pc) = w.session_pc(sid) else { return };
    let gm = w.session(sid).ok().and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level);
    if gm > 100 {
        crate::social::chat::send_system_text(w, sid, &format!("Trigger ID:{event_id}"));
    }
    let Some(def) = w.script.registry.get(event_id) else {
        send_event_start(w, sid, event_id);
        w.send(sid, P::current_event(event_id));
        send_npc_message_start(w, sid);
        if gm > 0 {
            send_npc_message(w, sid, event_id, &format!("EVENTID {event_id} not found"), 131, "System Error");
        } else {
            let msg = "This feature is not yet implemented. Please wait for the next update.";
            send_npc_message(w, sid, event_id, msg, 131, "");
        }
        send_npc_message_end(w, sid);
        send_event_end(w, sid);
        tracing::warn!("No script loaded for EventID:{event_id}");
        return;
    };
    abort_script(w, sid);
    if let Ok(s) = w.session_mut(sid) {
        s.script.current_event_id = event_id;
    }
    let run = runner::new_run(w);
    let ctx = ScriptCtx::new(event_id, pc, Some(sid), run, def.goods.to_vec());
    let rs = RunningScript { run, event_id, sid: Some(sid), framed: true, fut: runner::event_future(def, ctx) };
    runner::start(w, rs, RunHome::Dialog(sid));
}

/// Whether the session has a dialog run (used by the busy checks).
pub fn script_busy(w: &World, sid: SessionId) -> bool {
    w.sessions.get(&sid).is_some_and(|s| s.script.dialog.is_some())
}

/// Drops the session's run and clears its pending reply, current event and per-run shop state in the same step.
/// A run that is in the middle of a poll is dropped when that poll returns.
pub fn abort_script(w: &mut World, sid: SessionId) {
    let Some(s) = w.sessions.get_mut(&sid) else { return };
    let run = s.script.dialog.take();
    let fut = s.script.running.take();
    s.script.pending = None;
    s.script.current_event = None;
    if let Some(run) = run {
        w.script.homes.remove(&run);
    }
    drop(fut);
}

/// The English display name of an item type.
pub fn item_name_by_type(t: ItemType) -> &'static str {
    use ItemType::*;
    match t {
        FOOD => "Food",
        PETFOOD => "Pet Food",
        ACCESORY_HEAD => "Head Accessory",
        ACCESORY_FINGER => "Ring",
        ACCESORY_FACE => "Face Accessory 1",
        HELM => "Helmet",
        BULLET => "Bullet",
        ARROW => "Arrow",
        BOW => "Bow",
        GUN | RIFLE | DUALGUN => "Gun",
        BOOTS => "Boots",
        ROPE => "Rope",
        HAMMER => "Hammer",
        ARMOR_UPPER => "Upper Body Armor",
        OVERALLS => "Work Pants",
        BODYSUIT | WEDDING => "Body suit",
        FACEBODYSUIT => "Face Body suit",
        FULLFACE => "Full Face",
        HALFBOOTS => "Half Boots",
        LONGBOOTS => "Long Boots",
        SHOES => "Shoes",
        SHIELD => "Shield",
        LEFT_HANDBAG => "Left Handbag",
        ONEPIECE => "Dress",
        COSTUME => "Special Clothing",
        BOOK => "Book",
        STAFF | STRINGS => "Staff",
        SWORD => "Sword",
        AXE => "Axe",
        SPEAR => "Spear",
        RAPIER => "Rapier",
        CARD => "Card",
        HANDBAG => "Handbag",
        SHORT_SWORD => "Dagger",
        ETC_WEAPON => "???",
        THROW => "Throwing Weapon",
        SLACKS => "Slacks",
        ARMOR_LOWER => "Lower Body Armor",
        ACCESORY_NECK => "Necklace",
        BACKPACK => "Backpack",
        SOCKS => "Socks",
        PET_NEKOMATA => "Pet Nekomata",
        PET => "Pet",
        RIDE_PET => "Riding Pet",
        BACK_DEMON => "Kay Tsutsumi",
        CLAW => "Claw",
        POTION => "Potion",
        USE => "Props",
        NONE => "None",
        SEED => "Seed",
        SCROLL => "Scroll",
        FURNITURE => "Furniture",
        FG_GARDEN_MODELHOUSE => "Parts",
        FG_ROOM_WALL => "Wallpaper",
        FG_ROOM_FLOOR => "Flooring",
        other => other.name(),
    }
}

/// On disconnect: cancel the waits and abort the run, by drop.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    abort_script(w, sid);
    Ok(())
}

/// After a map load: the event in `t_int["NextMapEvent"]`, then the map default event unless it is an Item or
/// random-portal event. Runs start in `finish_step`, so both start in this order.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    // nothing to run for a session without a character
    let Some(pc) = w.session_pc(sid).ok().and_then(|k| w.pc_mut(k).ok()) else { return Ok(()) };
    let next = pc.base.t_int["NextMapEvent"];
    let map_id = pc.base.map_id;
    if next > 0 {
        pc.base.t_int["NextMapEvent"] = 0;
        event_activate(w, sid, next as u32);
    }
    let default = w.script.registry.get(map_id).is_some_and(|d| {
        !matches!(d.kind, EventKind::Item | EventKind::RandomPortal { .. } | EventKind::RandomPortalForInstance { .. })
    });
    if default {
        event_activate(w, sid, map_id);
    }
    Ok(())
}
