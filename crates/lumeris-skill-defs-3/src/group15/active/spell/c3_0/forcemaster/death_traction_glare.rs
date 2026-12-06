//! Force Master skill 3428: Death Traction Glare, instant neutral area magic followed by skill 3429 2 s later.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{SkillList, create_auto_cast_info};
use lumeris_map_core::world::spatial::distance;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::force_master::learned;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `factor = 12.5 + 0.5 * lv` (f32; +`max_lv(3298) * 2 - 0.5` for a PC with 3298 in `skills2_1` or dual); a non-PC
/// caster retargets with 49 % to the first actor within 700 that is farther away than `d`; the valid attack targets
/// of `area(d, 200, true)` take neutral magic; auto-cast 3429 after 2000 ms.
/// RNG: a non-PC caster draws `rnd(1, 100)` → the `magic_attack_6` draws per target.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut factor = 12.5f32 + 0.5 * f32::from(lv);
    if let Some(m) = learned(w, s, 3298, SkillList::Skills2_1) {
        factor += f32::from(m) * 2.0 - 0.5;
    }
    let mut d = d;
    if w.pc(s).is_err() {
        let longth = distance(w, s, d);
        if w.rnd(1, 100) < 50 {
            // the retarget draw (only for a non-PC caster)
            if let Some(i) = area::area(w, s, 700, true).into_iter().find(|&i| distance(w, s, i) > longth) {
                d = i;
            }
        }
    }
    let list = area::targets(w, s, d, 200, true);
    arg.affected_actors.clear();
    magic_attack_6(w, s, &list, arg, Element::Neutral, factor);
    arg.auto_cast.push(create_auto_cast_info(3429, lv, 2000, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 2 PC→mob: factor 13.5, one target, auto-cast (3429, 2, 2000).
    #[test]
    fn death_traction_glare_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = with_level(&fx, 3428, 2, pc, mob);
        assert_eq!(cast_arg(&mut fx, 3428, 2, pc, mob, &mut arg), 0);
        let tr = fx.trace();
        assert_eq!(tr[1], Tr::Magic { n: 1, element: Element::Neutral as u8, k: 13.5 });
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        assert_eq!(arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect::<Vec<_>>(), [(3429, 2, 2000)]);
        fx.check_clean("3428");
    }

    /// With 3298 lv 3 in `skills2_1`: 12.5+0.5 + 3*2-0.5 = 18.5.
    #[test]
    fn death_traction_glare_iai_bonus() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills2_1.insert(3298, lumeris_db::skill::Skill { level: 3, ..Default::default() });
        }
        cast(&mut fx, 3428, 1, pc, mob);
        assert_eq!(fx.trace()[1], Tr::Magic { n: 1, element: Element::Neutral as u8, k: 18.5 });
    }

    /// A mob caster draws `rnd(1, 100)` first; 50 keeps the target (49 % branch not taken).
    #[test]
    fn death_traction_glare_mob_caster_draw() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([50]);
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 3428, 1, mob, pc);
        assert_eq!(fx.t.w.rng_test.args().first(), Some(&(1, 100)));
        assert!(matches!(fx.trace()[0], Tr::Area { center: (10050, 10050), r: 200, .. }));
    }
}
