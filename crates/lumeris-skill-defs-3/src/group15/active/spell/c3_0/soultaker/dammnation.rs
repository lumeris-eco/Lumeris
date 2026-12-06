//! Soul Taker skill 3431: Dammnation, instant dark area magic.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::SkillList;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::learned;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `factor = 9 + 4.5 * lv` (+`0.5 * max_lv` of 3392 and of 3420, `skills3` or dual); a non-PC caster picks a random
/// actor within 700; the valid attack targets of `area(d, 300, true)` take dark magic.
/// RNG: a non-PC caster draws `rnd(1, count)` per actor within 700, in order, until one is 1 → the `magic_attack_6`
/// draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 9.0f32 + 4.5 * f32::from(lv);
    for id in [3392, 3420] {
        if let Some(m) = learned(w, s, id, SkillList::Skills3) {
            factor += 0.5 * f32::from(m);
        }
    }
    let mut d = d;
    if w.pc(s).is_err() {
        let zero = area::area(w, s, 700, true);
        let count = i32::try_from(zero.len()).unwrap_or(i32::MAX);
        for i in zero {
            if w.rnd(1, count) == 1 {
                // the retarget draw (only for a non-PC caster)
                d = i;
                break;
            }
        }
    }
    let list = area::targets(w, s, d, 300, true);
    magic_attack_6(w, s, &list, arg, Element::Dark, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 1 PC→mob with 3392 lv 2 and dual 3420 lv 4: 13.5 + 1 + 2 = 16.5, Dark.
    #[test]
    fn dammnation_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills3.insert(3392, lumeris_db::skill::Skill { level: 2, ..Default::default() });
            let mut ds = lumeris_db::skill::Skill { level: 4, ..Default::default() };
            std::sync::Arc::make_mut(&mut ds.data).id = 3420;
            p.dual_job_skills.push(ds);
        }
        assert_eq!(cast(&mut fx, 3431, 1, pc, mob), 0);
        let tr = fx.trace();
        assert!(matches!(tr[0], Tr::Area { r: 300, .. }));
        assert_eq!(tr[1], Tr::Magic { n: 1, element: Element::Dark as u8, k: 16.5 });
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        fx.check_clean("3431");
    }

    /// A mob caster draws `rnd(1, count)` per actor within 700 until one is 1: with [2, 1] the second actor is
    /// the new center.
    #[test]
    fn dammnation_mob_retarget_draws() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let n = i32::try_from(area::area(&fx.t.w, mob, 700, true).len()).unwrap_or(0);
        assert_eq!(n, 3);
        fx.script([2, 1]);
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 3431, 1, mob, pc);
        assert_eq!(fx.t.w.rng_test.args()[..2], [(1, 3), (1, 3)]);
    }
}
