//! Script API for NPC motions, healing, HP and status ailments, the head mushroom, revival, jumps and equipment upkeep.

use lumeris_db::data::gd;
use lumeris_db::item::types::EquipSlot;

use crate::item;
use crate::packets::world::actor::chat_motion_speed;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};

impl ScriptCtx {
    /// Plays `motion` on NPC `npc_id` for this PC's client only.
    pub fn npc_motion(&mut self, npc_id: u32, motion: u16) -> Result<(), ScriptError> {
        self.npc_motion_ex(npc_id, motion, false, 0)
    }

    /// `npc_motion` with looping and a motion speed (0 = default, 10 = 1x, 50 = 5x, below 10 slower).
    pub fn npc_motion_ex(&mut self, npc_id: u32, motion: u16, looping: bool, speed: u32) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                w.send(sid, chat_motion_speed(npc_id, motion, u8::from(looping), speed));
            }
        })
    }

    /// Fills the PC's HP, MP and SP and sends the update to everyone who sees it, the PC included.
    pub fn heal(&mut self) -> Result<(), ScriptError> {
        self.with(|w, h| {
            let Ok(p) = w.pc_mut(h.pc) else { return Err(ScriptError::PcGone) };
            let b = &mut p.base;
            (b.hp, b.mp, b.sp) = (b.max_hp, b.max_mp, b.max_sp);
            crate::combat::skill::hpmpsp(w, h.pc);
            Ok(())
        })?
    }

    /// Sets the PC's HP to `hp` (at most its max HP) and sends the update to everyone who sees it.
    pub fn set_hp(&mut self, hp: u32) -> Result<(), ScriptError> {
        self.with(|w, h| {
            let Ok(p) = w.pc_mut(h.pc) else { return Err(ScriptError::PcGone) };
            p.base.hp = hp.min(p.base.max_hp);
            crate::combat::skill::hpmpsp(w, h.pc);
            Ok(())
        })?
    }

    /// Poisons the PC for `ms` ms (the poison status: lower attack, HP drain); status resistance shortens it.
    pub fn poison(&mut self, ms: i32) -> ScriptResult {
        self.with(|w, h| {
            let b = crate::combat::additions::concrete::poison(w, None, h.pc, ms);
            crate::combat::additions::apply(w, h.pc, b);
        })
    }

    /// Paralyses the PC for `ms` ms; status resistance shortens it.
    pub fn paralyse(&mut self, ms: i32) -> ScriptResult {
        self.with(|w, h| {
            let b = crate::combat::additions::concrete::paralyse(w, None, h.pc, ms);
            crate::combat::additions::apply(w, h.pc, b);
        })
    }

    /// Slows the PC's movement for `ms` ms (slow foot); status resistance shortens it.
    pub fn slow_foot(&mut self, ms: i32) -> ScriptResult {
        self.with(|w, h| {
            let b = crate::combat::additions::concrete::slow_foot(w, None, h.pc, ms);
            crate::combat::additions::apply(w, h.pc, b);
        })
    }

    /// Grows a mushroom on the PC's head for `ms` ms, seen by everyone around; a running one restarts.
    pub fn head_mushroom(&mut self, ms: i32) -> ScriptResult {
        self.with(|w, h| crate::combat::additions::apply(w, h.pc, crate::combat::additions::concrete::mushroom(ms)))
    }

    /// Gives the PC the hot spring status for `minutes`; a running one restarts with the new length.
    pub fn hot_spring(&mut self, minutes: u32) -> ScriptResult {
        let ms = i32::try_from(u64::from(minutes) * 60_000).unwrap_or(i32::MAX - 1);
        self.with(|w, h| crate::combat::additions::apply(w, h.pc, crate::combat::additions::concrete::hot_spring(ms)))
    }

    /// Revives the PC at revive-skill `level`; level 0 does nothing.
    pub fn revive(&mut self, level: u8) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Some(sid) = h.sid.filter(|_| level > 0) {
                crate::combat::skill::send_revive(w, sid, level);
            }
        })
    }

    /// Moves the PC to the position of the online character `char_id`; nothing happens when it is offline.
    pub fn jump(&mut self, char_id: u32) -> Result<(), ScriptError> {
        self.with(|w, h| {
            let target = w.online_players().find_map(|s| {
                let s = &w.sessions[&s];
                s.pc.filter(|_| s.char_id.is_some_and(|c| c.0 == char_id))
            });
            let Some((map, x, y)) = target.and_then(|t| w.pc(t).ok()).map(|t| (t.base.map_id, t.base.x, t.base.y))
            else {
                return;
            };
            crate::world::map_change::send_actor_to_map(w, h.pc, map, x, y, false);
        })
    }

    /// Sets the picture of the worn pet item to `pict_id`, then unequips it to the body bag; no worn pet, no change.
    pub fn pet_show_replace(&mut self, pict_id: u32) -> Result<(), ScriptError> {
        let worn = self.pc_mut(|p| p.inventory.equipment_mut(EquipSlot::Pet).map(|i| i.pict_id = pict_id).is_some())?;
        if worn {
            self.remove_equipment(EquipSlot::Pet)?;
        }
        Ok(())
    }

    /// Restores every worn item (stack-0 dummies of multi-slot items included) with a durability in its item data
    /// to full current and max durability, sending each changed item. Returns the number of entries repaired.
    pub fn restore_all_durability(&mut self) -> Result<i32, ScriptError> {
        self.with(|w, h| {
            let items = &gd().items.items;
            let Ok(p) = w.pc_mut(h.pc) else { return Err(ScriptError::PcGone) };
            let mut slots = Vec::new();
            for s in EquipSlot::ALL {
                let Some(it) = p.inventory.equipment_mut(s) else { continue };
                let full = it.base_data(items).durability;
                if full == 0 || (it.durability >= full && it.max_durability >= full) {
                    continue;
                }
                (it.durability, it.max_durability) = (full, full);
                slots.push(it.slot);
            }
            for &slot in &slots {
                item::send_item_info(w, h.pc, slot, true);
            }
            Ok(slots.len() as i32)
        })?
    }
}
