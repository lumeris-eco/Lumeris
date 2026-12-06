//! Command skill 2281: chains the caster's known close-combat skills.
//! Registered ids: 2281.

use lumeris_map_core::combat::skill_util::{SkillList, create_auto_cast_info, lvmax};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Sets the arg type to Attack; queues auto-casts (1000 ms each, at the higher of the main and dual-job level) of
/// 2136 (`skills2_2`), 2143 (`skills`) and the tackle 2137 (`skills2_2`). RNG: none.
// intentional: the alive check applies only to a dual-job tackle; learned in `skills2_2`, the tackle is queued even for
// a dead target.
// A non-PC caster has no skill lists and queues nothing.
// security: a level-0 entry is never queued.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.arg_type = SkillArgType::Attack;
    let d_alive = w.resolve(d).is_some_and(|a| a.actor.hp != 0);
    let Ok(pc) = w.pc(s) else { return };
    let in_main = |id, l: SkillList| match l {
        SkillList::Skills => pc.skills.get(&id).is_some(),
        _ => pc.skills2_2.get(&id).is_some(),
    };
    let dual = |id| pc.dual_job_skills.iter().any(|k| k.id() == id);
    let mut push = |id, l| {
        let lv = lvmax(pc, id, &[l]);
        if lv > 0 {
            arg.auto_cast.push(create_auto_cast_info(id, lv, 1000, 0xFF, 0xFF));
        }
    };
    if in_main(2136, SkillList::Skills2_2) || dual(2136) {
        push(2136, SkillList::Skills2_2);
    }
    if in_main(2143, SkillList::Skills) || dual(2143) {
        push(2143, SkillList::Skills);
    }
    if in_main(2137, SkillList::Skills2_2) || (dual(2137) && d_alive) {
        push(2137, SkillList::Skills2_2);
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// All three known; the mob has 0 HP: the tackle (`skills2_2`) is still queued.
    #[test]
    fn combination_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_2.insert(2136, sk(2136, 2));
            p.skills.insert(2143, sk(2143, 3));
            p.skills2_2.insert(2137, sk(2137, 1));
        }
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.hp = 0;
        }
        let mut arg = fx.arg(2281, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
        let ac: Vec<_> = arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect();
        assert_eq!(ac, [(2136, 2, 1000), (2143, 3, 1000), (2137, 1, 1000)]);
    }

    #[test]
    fn combination_hard_cast_non_pc_caster() {
        let mut fx = SkillFixture::new();
        let (p, mob) = (fx.partner, fx.mob);
        let mut arg = fx.arg(2281, 1, p, mob);
        fx.t.step(|w| super::proc(w, p, mob, &mut arg, 1));
        assert!(arg.auto_cast.is_empty());
    }
}
