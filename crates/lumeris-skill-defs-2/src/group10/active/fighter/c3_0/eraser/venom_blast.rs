//! Eraser skill Venom Blast: a physical hit, stronger when the caster knows Poison Mist.
//! Registered ids: 2541.

use lumeris_db::actor::ActorPc;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;

/// `Some(max level)` when the PC knows `id` in one of `lists` or as a dual-job skill, else `None`.
pub(crate) fn known_lv(p: &ActorPc, id: u32, lists: &[SkillList]) -> Option<u8> {
    let in_list = |l: &SkillList| match l {
        SkillList::Skills => p.skills.contains_key(&id),
        SkillList::Skills2 => p.skills2.contains_key(&id),
        SkillList::Skills2_1 => p.skills2_1.contains_key(&id),
        SkillList::Skills2_2 => p.skills2_2.contains_key(&id),
        SkillList::Skills3 => p.skills3.contains_key(&id),
        SkillList::SkillsReserve => p.skills_reserve.contains_key(&id),
    };
    let known = p.dual_job_skills.iter().any(|s| s.id() == id) || lists.iter().any(in_list);
    known.then(|| lvmax(p, id, lists))
}

/// Poison Mist (2142), looked up in `Skills2_1`, `SkillsReserve` or the dual-job skills.
pub(crate) const POISON_MIST: (u32, &[SkillList]) = (2142, &[SkillList::Skills2_1, SkillList::SkillsReserve]);

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One `physical_attack_1` on `d`, k `2.6+0.2·lv`, plus `2.0+0.3·(poison mist level)` when the caster knows it; the
/// skill engine adds the 2542 auto-cast on a hit. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 2.60f32 + 0.2f32 * f32::from(lv);
    if let Some(m) = w.pc(s).ok().and_then(|p| known_lv(p, POISON_MIST.0, POISON_MIST.1)) {
        factor += 2.0f32 + 0.3f32 * f32::from(m);
    }
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_db::skill::Skill;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, run};

    #[test]
    fn venom_blast_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2541, 1, pc, mob);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 2.60f32 + 0.2f32, def_type: 0, overload: 1 }]);
        fx.rng_args();
    }

    /// Poison Mist lv 3 in `Skills2_1`: + 2.0 + 0.9.
    #[test]
    fn venom_blast_poison_mist_bonus() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_1.insert(2142, Skill { level: 3, ..Skill::default() });
        }
        run(&mut fx, 2541, 1, pc, mob);
        let k = 2.60f32 + 0.2f32 + (2.0f32 + 0.3f32 * 3.0);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: k, def_type: 0, overload: 1 }]);
        fx.rng_args();
    }
}
