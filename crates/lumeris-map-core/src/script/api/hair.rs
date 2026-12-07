//! Script API for the hair salon: the hair tickets the PC holds and the styles one ticket offers.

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
