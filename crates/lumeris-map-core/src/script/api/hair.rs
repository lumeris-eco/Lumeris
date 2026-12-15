//! Script API for the hair salon: the hair tickets the PC holds and the styles one ticket offers. Also the appearance
//! stock of the Magic Mirror: slots in persisted `c_int` that each keep a hair style, wig, hair colour and face.

use lumeris_db::actor::ActorPc;
use lumeris_db::data::gd;
use lumeris_db::item::SearchType;

use crate::script::ctx::{ScriptCtx, ScriptError};

/// One style a hair ticket offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HairStyle {
    /// `"<hair name>(<wig name>)"`.
    pub name: String,
    pub hair_style: u16,
    pub wig: u16,
    pub say_before: String,
    pub say_after: String,
}

/// The PC holds `id`: the first matching stack is not empty.
fn holds(pc: &ActorPc, id: u32) -> bool {
    pc.inventory.get_item_by(id, SearchType::ItemId).is_some_and(|i| i.stack > 0)
}

impl ScriptCtx {
    /// The hair ticket item ids the PC holds, each once, in hair table order.
    pub fn get_hair_list(&mut self) -> Result<Vec<u32>, ScriptError> {
        self.pc_mut(|pc| {
            let mut out = Vec::new();
            for h in gd().items.hairs.hairs() {
                if !out.contains(&h.item_id) && holds(pc, h.item_id) {
                    out.push(h.item_id);
                }
            }
            out
        })
    }

    /// The styles of ticket `id` for the PC's gender (gender 2 rows fit both), in hair table order; empty when the
    /// PC does not hold the ticket.
    pub fn get_hair_styles(&mut self, id: u32) -> Result<Vec<HairStyle>, ScriptError> {
        self.pc_mut(|pc| {
            if !holds(pc, id) {
                return Vec::new();
            }
            gd().items
                .hairs
                .hairs()
                .iter()
                .filter(|h| h.item_id == id && (h.gender == 2 || h.gender == pc.gender as u8))
                .map(|h| HairStyle {
                    name: format!("{}({})", h.hair_name, h.wig_name),
                    hair_style: h.hair_style as u16,
                    wig: h.hair_wig as u16,
                    say_before: h.npc_before_say.clone(),
                    say_after: h.npc_after_say.clone(),
                })
                .collect()
        })
    }
}

/// Persisted `c_int`: the extra appearance stock slots a Magic Mirror Contract added (the first slot is free).
pub const APPEARANCE_EXTRA_SLOTS: &str = "Appearance_Extra_Slots";
/// Most appearance stock slots per character (the later official stock window also stops at 20).
pub const APPEARANCE_MAX_SLOTS: usize = 20;
/// Bit 24 of the `_Look` var marks a used slot, so a stored all-zero look is not read as empty.
const SLOT_USED: u32 = 1 << 24;

/// One stored look: hair style, wig, hair colour, face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredLook {
    pub hair_style: u16,
    pub wig: u16,
    pub hair_color: u8,
    pub face: u16,
}

fn look_of(pc: &ActorPc) -> StoredLook {
    StoredLook { hair_style: pc.hair_style(), wig: pc.wig(), hair_color: pc.hair_color(), face: pc.face() }
}

/// The PC's appearance stock slot count: one plus the contract slots, at most [`APPEARANCE_MAX_SLOTS`].
pub fn appearance_slots(pc: &ActorPc) -> usize {
    (1 + pc.c_int[APPEARANCE_EXTRA_SLOTS].max(0) as usize).min(APPEARANCE_MAX_SLOTS)
}

/// The look kept in stock slot `i`, `None` when the slot is empty.
pub fn stored_look(pc: &ActorPc, i: usize) -> Option<StoredLook> {
    let hair = pc.c_int[format!("Appearance_{i}_Hair").as_str()] as u32;
    let look = pc.c_int[format!("Appearance_{i}_Look").as_str()] as u32;
    (look & SLOT_USED != 0).then_some(StoredLook {
        hair_style: (hair >> 16) as u16,
        wig: hair as u16,
        hair_color: look as u8,
        face: (look >> 8) as u16,
    })
}

/// Stock slot `i` (below [`appearance_slots`]): an empty slot stores the current look and the PC keeps it; a used slot
/// swaps the stored look with the current one (each setter posts `CharInfo`). Returns false for a slot out of range.
pub fn swap_appearance(pc: &mut ActorPc, i: usize) -> bool {
    if i >= appearance_slots(pc) {
        return false;
    }
    let cur = look_of(pc);
    if let Some(s) = stored_look(pc, i) {
        pc.set_hair_style(s.hair_style);
        pc.set_wig(s.wig);
        pc.set_hair_color(s.hair_color);
        pc.set_face(s.face);
    }
    pc.c_int[format!("Appearance_{i}_Hair").as_str()] = ((u32::from(cur.hair_style) << 16) | u32::from(cur.wig)) as i32;
    pc.c_int[format!("Appearance_{i}_Look").as_str()] =
        (SLOT_USED | (u32::from(cur.face) << 8) | u32::from(cur.hair_color)) as i32;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_stock_stores_then_swaps() {
        let mut pc = ActorPc::default();
        pc.set_hair_style(7);
        pc.set_wig(0xFFFF);
        pc.set_hair_color(3);
        pc.set_face(12);
        let a = look_of(&pc);
        assert_eq!(appearance_slots(&pc), 1);
        assert!(!swap_appearance(&mut pc, 1), "only one slot without a contract");
        assert!(swap_appearance(&mut pc, 0));
        assert_eq!((stored_look(&pc, 0), look_of(&pc)), (Some(a), a), "empty slot: stored, look kept");
        pc.set_hair_style(40);
        pc.set_face(2);
        let b = look_of(&pc);
        assert!(swap_appearance(&mut pc, 0));
        assert_eq!((stored_look(&pc, 0), look_of(&pc)), (Some(b), a), "used slot: swapped");
    }
}
