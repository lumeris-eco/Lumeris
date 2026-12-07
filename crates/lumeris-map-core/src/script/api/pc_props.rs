//! Script writes to PC properties. Each sends exactly the client update its property setter posts: hair style,
//! hair colour and wig post `CharInfo`, stats points post `StatPoint`; job, job EXP, base EXP and EP send nothing.

use lumeris_db::global::PcJob;

use crate::script::ctx::{ScriptCtx, ScriptResult};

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
}
