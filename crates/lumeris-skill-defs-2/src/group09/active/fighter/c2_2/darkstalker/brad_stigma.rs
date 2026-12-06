//! Dark Stalker skill 2279: draws a mob's hate and marks it.
//! Registered ids: 2279.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::attract_mob;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::at;

const RATE: [i32; 6] = [0, 16, 20, 24, 28, 32];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `attract_mob(s, d)` with hate 1000; puts the 25 s "BradStigma" buff on `d`.
/// RNG: none.
// A re-cast is safe: `additions::apply` ends the old instance before adding the new one.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    attract_mob(w, s, d, 1000);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "BradStigma", 25000, 25000, beh));
}

/// Sets the addition variable "BradStigma" to `RATE[lv]` (`{0,16,…,32}`).
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let lv = c.skill.as_ref().map_or(0, |s| s.level);
    c.set_var("BradStigma", at(&RATE, lv).unwrap_or(0));
}

/// Removes the "BradStigma" variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "BradStigma");
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// Hate 1000 on the mob, the mark for 25 s; a re-cast replaces it without a panic.
    #[test]
    fn brad_stigma_trace_and_recast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2279, 3, pc, mob);
        arg.skill = Some(sk(2279, 3));
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 3));
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 3));
        assert!(fx.rng_args().is_empty());
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "BradStigma".into(), target: mob, life: 25000 }));
        assert!(lumeris_map_core::combat::additions::has(&fx.t.w, mob, "BradStigma"));
    }
}
