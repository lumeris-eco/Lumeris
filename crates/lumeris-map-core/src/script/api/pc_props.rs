//! Script writes to PC properties. Each sends exactly the client update its property setter posts: hair style,
//! hair colour and wig post `CharInfo`, stats points post `StatPoint`; job, job EXP, base EXP and EP send nothing.
//! Also the Elekitel Lab Points and the Lab Card window, and reads of the PC's cell and its distance to an NPC.

use lumeris_db::actor::pc::LAB_CLASSES;
use lumeris_db::global::{PcJob, pos_x16to8, pos_y16to8};

use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};

impl ScriptCtx {
    /// Posts `CharInfo` (the look is re-broadcast).
    pub fn set_hair_style(&mut self, v: u16) -> ScriptResult {
        self.pc_mut(|pc| pc.set_hair_style(v))
    }

    /// Posts `CharInfo`.
    pub fn set_hair_color(&mut self, v: u8) -> ScriptResult {
        self.pc_mut(|pc| pc.set_hair_color(v))
    }

    /// Posts `CharInfo`.
    pub fn set_wig(&mut self, v: u16) -> ScriptResult {
        self.pc_mut(|pc| pc.set_wig(v))
    }

    /// Posts `StatPoint` (the player level packet).
    pub fn set_stats_point(&mut self, v: u16) -> ScriptResult {
        self.pc_mut(|pc| pc.set_stats_point(v))
    }

    /// Unlocks title `id` and sends the title list when it was not owned yet.
    pub fn unlock_title(&mut self, id: u32) -> ScriptResult {
        self.with(|w, h| {
            let pc = w.pc_mut(h.pc).map_err(|_| ScriptError::PcGone)?;
            if crate::pc::actor::unlock_title(pc, i32::try_from(id).unwrap_or(0))
                && let Some(sid) = h.sid
            {
                crate::pc::map_loaded::send_title_list(w, sid);
            }
            Ok(())
        })?
    }

    /// Sends nothing.
    pub fn set_job(&mut self, v: PcJob) -> ScriptResult {
        self.pc_mut(|pc| pc.job = v)
    }

    /// Sends nothing.
    pub fn set_jexp(&mut self, v: u64) -> ScriptResult {
        self.pc_mut(|pc| pc.jexp = v)
    }

    /// Sends nothing.
    pub fn set_cexp(&mut self, v: u64) -> ScriptResult {
        self.pc_mut(|pc| pc.cexp = v)
    }

    /// Sends nothing; no clamp to `max_ep`, the script checks it.
    pub fn set_ep(&mut self, v: u32) -> ScriptResult {
        self.pc_mut(|pc| pc.ep = v)
    }

    /// Adds `n` Abyss Matter points (capped) and returns the new total. Sends nothing: no client packet for AM is known.
    pub fn add_am(&mut self, n: u32) -> Result<u32, ScriptError> {
        self.pc_mut(|pc| pc.add_am(n))
    }

    /// Elekitel Lab Points of the PC.
    pub fn lab_points(&mut self) -> Result<u32, ScriptError> {
        self.pc_mut(|pc| pc.lab_points())
    }

    /// The Lab Point cap of the PC's lab class.
    pub fn lab_cap(&mut self) -> Result<u32, ScriptError> {
        self.pc_mut(|pc| LAB_CLASSES[pc.lab_class()].1)
    }

    /// Adds `n` Lab Points up to the lab class cap and returns the new total. Sends nothing.
    pub fn add_lab_points(&mut self, n: u32) -> Result<u32, ScriptError> {
        self.pc_mut(|pc| pc.add_lab_points(n))
    }

    /// Opens the Lab Card window (0x060A) with the PC's class, points and class cap.
    pub fn show_lab_card(&mut self) -> ScriptResult {
        self.with(|w, h| {
            let pc = w.pc(h.pc).map_err(|_| ScriptError::PcGone)?;
            let (class, cap) = LAB_CLASSES[pc.lab_class()];
            let p = crate::packets::pc::lab_card(pc.lab_points(), cap, class);
            if let Some(s) = h.sid {
                w.send(s, p);
            }
            Ok(())
        })?
    }

    /// The PC's map id and cell (x, y). A map that is not loaded gives the cell 0, 0.
    pub fn pc_cell(&mut self) -> Result<(u32, u8, u8), ScriptError> {
        self.with(|w, h| {
            let pc = w.pc(h.pc).map_err(|_| ScriptError::PcGone)?;
            let (map, x, y) = (pc.map_id, pc.x, pc.y);
            Ok(w.maps.get(&map).map_or((map, 0, 0), |m| {
                (map, pos_x16to8(x, m.info.width), pos_y16to8(y, m.info.height))
            }))
        })?
    }

    /// Cells between the PC and NPC `npc` (its npc.csv position), counted as the larger of the x and y gaps;
    /// `None` when the NPC is unknown or on another map.
    pub fn npc_cell_distance(&mut self, npc: u32) -> Result<Option<u8>, ScriptError> {
        let (map, x, y) = self.pc_cell()?;
        Ok(lumeris_db::data::gd()
            .npcs
            .get(npc)
            .filter(|n| n.map_id == map)
            .map(|n| n.x.abs_diff(x).max(n.y.abs_diff(y))))
    }
}
