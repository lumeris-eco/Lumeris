//! Script API for partners, golems and marionettes.

use lumeris_db::actor::GolemType;
use lumeris_db::ids::ActorKey;

use crate::partner::{golem, managers, marionette, partner as pt};
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};

impl ScriptCtx {
    /// Rebirths the summoned partner.
    pub fn partner_rebirth(&mut self) -> Result<bool, ScriptError> {
        self.with(|w, h| pt::rebirth(w, h.pc))
    }

    /// Teaches the partner an action cube without consuming the cube item.
    pub fn learn_partner_act_cube(&mut self, cube_item_id: u32) -> Result<bool, ScriptError> {
        self.with(|w, h| pt::learn_partner_cube(w, h.pc, cube_item_id, false))
    }

    /// Teaches the partner a cube and consumes the cube item.
    pub fn on_partner_cube_learn(&mut self, cube_item_id: u32) -> Result<bool, ScriptError> {
        self.with(|w, h| pt::learn_partner_cube(w, h.pc, cube_item_id, true))
    }

    /// Restores the partner's mood once per NPC per 24 h. The cooldown is keyed by NPC id and char id and stores a
    /// unix time, so it survives relogs and restarts.
    pub fn restore_partner_mood_via_script(
        &mut self,
        npc_id: u32,
        amount: u8,
    ) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if crate::partner::summoned(w, h.pc).is_none() {
                crate::partner::sys_pc(w, h.pc, "You do not have a partner equipped.");
                return;
            }
            let Ok(p) = w.pc_mut(h.pc) else { return };
            let key = format!("LastPartnerNPCHeal_{npc_id}_{}", p.char_id.0);
            let now = chrono::Utc::now().timestamp();
            let elapsed_ms = (now - i64::from(p.c_int[key.as_str()])).saturating_mul(1000);
            if p.c_int.contains_key(&key) && elapsed_ms < 86_400_000 {
                let m = format!(
                    "This NPC can heal your partner again in {} hours.",
                    (86_400_000 - elapsed_ms) / 3_600_000
                );
                crate::partner::sys_pc(w, h.pc, &m);
                return;
            }
            p.c_int.0.insert(key, now as i32);
            pt::restore_mood(w, h.pc, amount);
        })
    }

    pub fn open_golem_buy(&mut self, golem: ActorKey) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Some(s) = h.sid {
                golem::open_golem_buy(w, s, golem);
            }
        })
    }

    pub fn open_golem_sell(&mut self, golem: ActorKey) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Some(s) = h.sid {
                golem::open_golem_sell(w, s, golem);
            }
        })
    }

    pub fn set_golem_type(&mut self, t: GolemType) -> Result<(), ScriptError> {
        self.with(|w, h| {
            if let Some(s) = h.sid {
                golem::set_golem_type(w, s, t);
            }
        })
    }

    /// Gives a partner trail item for `minutes`.
    pub fn give_partner_trail(&mut self, item_id: u32, minutes: u32) -> Result<(), ScriptError> {
        self.with(|w, h| managers::partner_trail_give(w, h.pc, item_id, minutes))
    }

    pub fn marionette_activate(
        &mut self,
        id: u32,
        delay: bool,
        duration: bool,
    ) -> Result<(), ScriptError> {
        self.with(|w, h| marionette::marionette_activate(w, h.pc, id, delay, duration))
    }

    pub fn marionette_deactivate(&mut self) -> Result<(), ScriptError> {
        self.with(|w, h| marionette::marionette_deactivate(w, h.pc))
    }

    pub fn partner_ai_slot_release(&mut self) -> Result<bool, ScriptError> {
        self.with(|w, h| pt::on_ai_slot_release(w, h.pc))
    }

    pub fn partner_custom_ai2_release(&mut self) -> Result<bool, ScriptError> {
        self.with(|w, h| pt::on_custom_ai2_release(w, h.pc))
    }

    pub fn set_partner_auto_feed(&mut self, on: bool) -> Result<(), ScriptError> {
        self.with(|w, h| pt::set_auto_feed(w, h.pc, on))
    }

    /// Saves the summoned partner's record now; nothing without one.
    pub fn save_partner(&mut self) -> ScriptResult {
        self.with(|w, h| {
            if let Some(k) = crate::partner::summoned(w, h.pc) {
                crate::partner::save(w, k);
            }
        })
    }

    /// Deploys the summoned partner as a capture unit; false without a partner or when one is already deployed.
    pub fn send_partner_as_unit(&mut self) -> Result<bool, ScriptError> {
        self.with(|w, h| pt::send_partner_as_unit(w, h.pc))
    }
}

impl ScriptCtx {
    /// The number of actors the PC currently possesses.
    pub fn possessioned_count(&mut self) -> Result<usize, ScriptError> {
        self.with(|w, h| crate::world::actors::possessed_actors(w, h.pc).len())
    }
}
