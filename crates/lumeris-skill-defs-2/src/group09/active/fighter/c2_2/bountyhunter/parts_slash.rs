//! Bounty Hunter skill 2275: a random chain of the part slashes the caster knows.
//! Registered ids: 2275.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

use super::slash;

const SKILLS: [u32; 4] = [2274, 2272, 2271, 2273];
const DELAY: [i32; 3] = [0, 1000, 700];

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// `times = rnd(0, 3)`; each time picks a slash id from `{2274,2272,2271,2273}[rnd(0, 3)]` and queues an auto-cast at
/// its `skills2` (else `skills_reserve`) level with delay `{0,1000,700}[i]`; an unknown id queues nothing.
/// RNG: the count roll `rnd(0, 3)`, then one `rnd(0, 3)` pick per time (both bounds inclusive, so the last id can
/// be picked).
// A non-PC caster stops after the count roll: no pick rolls, nothing queued.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let times = w.rnd(0, 3);
    if w.pc(s).is_err() {
        return;
    }
    for i in 0..times {
        let pick = w.rnd(0, 3);
        let Some(&id) = usize::try_from(pick).ok().and_then(|p| SKILLS.get(p)) else { continue };
        let Ok(pc) = w.pc(s) else { continue };
        let lv = pc.skills2.get(&id).or_else(|| pc.skills_reserve.get(&id)).map(|k| k.level);
        let delay = usize::try_from(i).ok().and_then(|i| DELAY.get(i)).copied().unwrap_or(0);
        if let Some(lv) = lv {
            arg.auto_cast.push(create_auto_cast_info(id, lv, delay, 0xFF, 0xFF));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// times 3; picks 3 (2273, learned in `skills2`), 0 (2274, reserve), 1 (2272, unknown).
    #[test]
    fn parts_slash_trace() {
        let mut fx = SkillFixture::new();
        fx.script([3, 3, 0, 1]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2.insert(2273, sk(2273, 4));
            p.skills_reserve.insert(2274, sk(2274, 2));
        }
        let mut arg = fx.arg(2275, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args(), [(0, 3), (0, 3), (0, 3), (0, 3)]);
        let ac: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect();
        assert_eq!(ac, [(2273, 4, 0), (2274, 2, 1000)]);
    }

    /// A mob caster: only the count roll, nothing queued.
    #[test]
    fn parts_slash_hard_cast_non_pc_caster() {
        let mut fx = SkillFixture::new();
        fx.script([2]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2275, 1, mob, pc);
        fx.t.step(|w| super::proc(w, mob, pc, &mut arg, 1));
        assert_eq!(fx.rng_args(), [(0, 3)]);
        assert!(arg.auto_cast.is_empty());
    }
}
