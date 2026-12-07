//! Script API for the flying garden and its room.

use lumeris_db::actor::{Actor, PlayerUsingShopType};
use lumeris_db::data::gd;
use lumeris_db::econ::garden::FGarden;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;

use crate::config::cfg;
use crate::housing;
use crate::packets::housing as pk;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::instance::{InstanceCreator, create_map_instance};
use crate::world::map_change::send_actor_to_map;

const GARDEN_TEMPLATE: u32 = 70_000_000;
const ROOM_TEMPLATE: u32 = 75_000_000;

/// The creator of the garden or room instance the PC stands on, if online.
fn fgarden_owner(w: &World, pc: ActorKey) -> Option<ActorKey> {
    let m = w.maps.get(&w.pc(pc).ok()?.map_id)?;
    let inst = m.inst.as_ref()?;
    if m.ori_id != GARDEN_TEMPLATE && m.ori_id != ROOM_TEMPLATE {
        return None;
    }
    w.pc_by_char.get(&inst.creator?).copied()
}

/// Creates a garden or room instance of `template` for `owner` with the given exit, and spawns the owner's `place`
/// furniture on it.
fn create_fg_instance(w: &mut World, owner: ActorKey, template: u32, exit: (u32, u8, u8), place: usize) -> u32 {
    let id = create_map_instance(w, InstanceCreator::Pc(owner), template, exit.0, exit.1, exit.2, false, 999, false);
    if id == 0 {
        return 0;
    }
    let Ok(pc) = w.pc_mut(owner) else { return id };
    let char_id = pc.char_id;
    let Some(g) = pc.fgarden.as_mut() else { return id };
    if place == 0 { g.map_id = id } else { g.room_map_id = id }
    let list = g.furnitures[place].clone();
    let keys = housing::spawn_all(w, &list, id);
    w.housing.fg.entry(char_id).or_default()[place] = keys;
    id
}

impl ScriptCtx {
    /// Warp to an instance cell: instance ids are not in the static map table, so the size comes from the map.
    fn warp_cell(&mut self, map: u32, x: u8, y: u8) -> ScriptResult {
        let Some((x, y)) = self.with(|w, _| w.maps.get(&map).map(|m| (pos_x8to16(x, m.info.width), pos_y8to16(y, m.info.height))))? else {
            return Ok(());
        };
        self.warp_pos(map, x, y)
    }

    /// Opens the garden warehouse.
    pub fn open_fgarden_warehouse(&mut self) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                housing::fgarden::send_fgarden_ware_items(w, sid);
            }
        })
    }

    /// Sends the garden creation material window.
    pub fn send_fgarden_create_material(&mut self, parts: i32) -> ScriptResult {
        self.send_raw(pk::fg_create_material(parts))
    }

    /// Plays a furniture motion.
    pub fn furniture_motion(&mut self, furniture: u32, start: u16, end: u16, z: i16, dir: u16) -> ScriptResult {
        self.send_raw(pk::fg_furniture_motion(furniture, start, end, z, dir))
    }

    /// The owner of the garden or room the PC stands on, if online.
    pub fn fgarden_owner(&mut self) -> Result<Option<ActorKey>, ScriptError> {
        self.with(|w, h| fgarden_owner(w, h.pc))
    }

    /// Enters `owner`'s garden (`owner` is the rope's caster), creating the instance on first use; warps to (6, 11).
    pub fn enter_fgarden(&mut self, owner: ActorKey) -> ScriptResult {
        let target = self.with(|w, h| {
            let map_id = w.pc(owner).ok()?.fgarden.as_ref()?.map_id;
            let pc = w.pc(h.pc).ok()?;
            let (aid, cur, x, y) = (pc.actor_id.0, pc.map_id, pc.x, pc.y);
            if let Some(sid) = h.sid {
                w.send(sid, pk::enter_fgarden(aid, cur));
            }
            let mut map_id = map_id;
            if map_id == 0 {
                let info = w.maps.get(&cur)?.info;
                let exit = (cur, pos_x16to8(x, info.width), pos_y16to8(y, info.height));
                map_id = create_fg_instance(w, owner, GARDEN_TEMPLATE, exit, 0);
            }
            let pc = w.pc_mut(h.pc).ok()?;
            pc.battle_status = 0;
            pc.set_speed(200);
            housing::send_change_status(w, h.pc);
            Some(map_id)
        })?;
        match target {
            Some(m) if m != 0 => self.warp_cell(m, 6, 11),
            _ => Ok(()),
        }
    }

    /// Leaves the garden through its instance exit and restores the configured speed.
    pub fn exit_fgarden(&mut self) -> ScriptResult {
        let exit = self.with(|w, h| {
            if let Ok(pc) = w.pc_mut(h.pc) {
                pc.set_speed(cfg().speed);
            }
            let m = w.maps.get(&w.pc(h.pc).ok()?.map_id)?;
            let i = m.inst.as_ref().filter(|_| m.ori_id == GARDEN_TEMPLATE)?;
            Some((i.exit_map, i.exit_x, i.exit_y))
        })?;
        let Some((m, x, y)) = exit else { return Ok(()) };
        self.warp(m, x, y)?;
        self.with(|w, h| housing::send_change_status(w, h.pc))
    }

    /// Enters the garden owner's room, creating the instance on first use; warps to (5, 11).
    pub fn enter_fg_room(&mut self) -> ScriptResult {
        let room = self.with(|w, h| {
            let owner = fgarden_owner(w, h.pc)?;
            let g = w.pc(owner).ok()?.fgarden.as_ref()?;
            let (garden, room) = (g.map_id, g.room_map_id);
            Some(if room == 0 { create_fg_instance(w, owner, ROOM_TEMPLATE, (garden, 6, 7), 1) } else { room })
        })?;
        match room {
            Some(m) if m != 0 => self.warp_cell(m, 5, 11),
            _ => Ok(()),
        }
    }

    /// Leaves the room back to the garden at (5, 8).
    pub fn exit_fg_room(&mut self) -> ScriptResult {
        let garden = self.with(|w, h| Some(w.pc(fgarden_owner(w, h.pc)?).ok()?.fgarden.as_ref()?.map_id))?;
        match garden {
            Some(m) => self.warp_cell(m, 5, 8),
            None => Ok(()),
        }
    }

    /// The multi-motion furniture use: the select and its debug lines. The chosen motion is reported but not applied
    /// to the furniture.
    pub async fn fgarden_furniture_select(&mut self, motions: &[u16]) -> ScriptResult {
        let names: Vec<String> = motions.iter().map(u16::to_string).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let r = self.select("要做什麼？", "", &refs).await?;
        self.with(|w, h| {
            let Some(sid) = h.sid else { return };
            // intentional (client-visible): the debug lines are part of what the client shows
            send_system_text(w, sid, &format!("Furniture Select: {r}"));
            // a cancel (0) or a reply past the list counts as cancel
            let Some(m) = usize::from(r).checked_sub(1).and_then(|i| motions.get(i)) else { return };
            send_system_text(w, sid, &format!("Furniture Set motion: {m}"));
            crate::script::event_activate(w, sid, 31_000_000);
        })
    }

    /// The rope `owner` placed, if any.
    pub fn rope_actor(&mut self, owner: ActorKey) -> Result<Option<ActorKey>, ScriptError> {
        self.with(|w, _| {
            let pc = w.pc(owner).ok().filter(|p| p.fgarden.is_some())?;
            housing::rope_of(w, pc.char_id).map(|(k, _)| k)
        })
    }

    /// Sets the sign on `owner`'s rope; without a rope nothing happens.
    pub fn set_rope_title(&mut self, owner: ActorKey, title: &str) -> ScriptResult {
        let Some(rope) = self.rope_actor(owner)? else { return Ok(()) };
        self.with(|w, _| {
            if let Ok(Actor::Event(e)) = w.actor_mut(rope) {
                e.set_title(title.to_owned());
            }
        })
    }

    /// Stows the PC's rope and disposes its garden and room instances.
    pub fn return_rope(&mut self) -> ScriptResult {
        self.with(|w, h| housing::return_rope(w, h.pc))
    }

    /// Makes garden `no` (1 or 2) the active one; the rope and the instances of the current garden go first. Needs
    /// two gardens.
    pub fn switch_active_garden(&mut self, no: u8) -> ScriptResult {
        self.with(|w, h| {
            let Ok(pc) = w.pc(h.pc) else { return };
            if pc.garden_count() < 2 || no == pc.active_garden_no {
                return;
            }
            housing::return_rope(w, h.pc);
            if let Ok(pc) = w.pc_mut(h.pc) {
                pc.switch_garden(no);
            }
        })
    }

    /// Gives the PC an empty second garden; false without a first garden or with a second one already.
    pub fn create_second_garden(&mut self) -> Result<bool, ScriptError> {
        self.pc_mut(|pc| {
            if pc.fgarden.is_none() || pc.fgarden2.is_some() {
                return false;
            }
            pc.fgarden2 = Some(FGarden { garden_no: 2, ..FGarden::default() });
            true
        })
    }

    /// Flies the garden to tile `(x, y)` of `map`: only the owner standing on their own garden or room can. Every
    /// online PC on the garden, then on the room, gets the configured speed and the take-off flag and is warped
    /// (hosted maps only); then the rope is stowed and both instances are disposed.
    pub fn fg_take_off(&mut self, map: u32, x: u8, y: u8) -> ScriptResult {
        self.with(|w, h| {
            if fgarden_owner(w, h.pc) != Some(h.pc) {
                return Ok(());
            }
            let Some((garden, room)) = w.pc(h.pc).ok().and_then(|p| p.fgarden.as_ref()).map(|g| (g.map_id, g.room_map_id)) else {
                return Ok(());
            };
            let dest = if w.hosted_maps.contains(&map) {
                let info = gd().maps.get(map).ok_or_else(|| ScriptError::Msg("a required object is missing.".into()))?;
                Some((pos_x8to16(x, info.width), pos_y8to16(y, info.height)))
            } else {
                None
            };
            for inst in [garden, room].into_iter().filter(|&m| m != 0) {
                let Some(m) = w.maps.get(&inst) else { continue };
                let mut on_map: Vec<ActorKey> = m.actors_by_id.values().copied().collect();
                on_map.sort_by_key(|k| k.id.0);
                for k in on_map {
                    let Ok(pc) = w.pc_mut(k) else { continue };
                    if !pc.online {
                        continue;
                    }
                    pc.set_speed(cfg().speed);
                    if let Some(s) = w.session_of(k).and_then(|sid| w.sessions.get_mut(&sid)) {
                        s.player.fg_take_off = true;
                    }
                    let Some((x, y)) = dest else { continue };
                    if w.pc(k).is_ok_and(|p| p.marionette.is_some()) {
                        crate::partner::marionette::marionette_deactivate(w, k);
                    }
                    send_actor_to_map(w, k, map, x, y, false);
                }
            }
            housing::return_rope(w, h.pc);
            Ok(())
        })?
    }

    /// Opens the G shop; nothing when a shop is already in use.
    pub fn g_shop_open(&mut self) -> ScriptResult {
        self.nc_shop_open(PlayerUsingShopType::GShop)
    }

    /// Opens the G-action shop; nothing when a shop is already in use.
    pub fn g_shop_action_open(&mut self) -> ScriptResult {
        self.nc_shop_open(PlayerUsingShopType::GShopAction)
    }

    /// Saves the flying castle of `ring` now (live furniture copied back, one queued save); nothing when the castle
    /// is not loaded.
    pub fn save_ff(&mut self, ring: lumeris_db::ids::RingId) -> ScriptResult {
        self.with(|w, _| housing::save_ff(w, ring))
    }
}
