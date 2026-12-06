//! Wind Explosion: wind magic on every enemy around the cast cell.
//! Registered ids: 3416.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::SkillList;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::has_skill;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A non-PC caster casts at lv 5. Factor `3 * lv` (0 outside 1..5); a PC adds 0.5 * level for each of 3261 and
/// 3264 it knows in `skills2_1` (the higher of the main and dual-job level). Wind magic on every valid attack target
/// within 350 of the cast cell.
/// Random draws: those of `magic_attack_6`, per target.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let pc = w.pc(s).ok();
    let level = if pc.is_some() { lv } else { 5 };
    let mut factor = if (1..=5).contains(&level) {
        3.0f32 * f32::from(level)
    } else {
        0.0
    };
    if let Some(pc) = pc {
        for id in [3261, 3264] {
            if let Some(l) = has_skill(pc, id, SkillList::Skills2_1) {
                factor += 0.5f32 * f32::from(l);
            }
        }
    }
    let Some((x, y)) = area::ground(w, s, arg) else {
        return;
    };
    let list = area::targets_xy(w, s, x, y, 350);
    magic_attack_6(w, s, &list, arg, Element::Wind, factor);
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 2 at the mob's cell: wind magic 6.0.
    #[test]
    fn wind_explosion_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1());
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(&fx, 3416, 2, pc, mob);
        (a.x, a.y) = MOB_CELL;
        assert_eq!(cast_arg(&mut fx, 3416, 2, pc, mob, a), 0);
        assert!(fx.trace().contains(&magic(1, Element::Wind, 6.0)));
        assert_eq!(fx.rng_args().len(), 2);
    }
}
