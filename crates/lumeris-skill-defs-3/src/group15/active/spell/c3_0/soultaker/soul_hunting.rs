//! Soul Taker skill 2544: Soul Hunting, a single physical hit followed by skill 2545 1 s later.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::prelude::*;

const FACTOR: [f32; 6] = [0.0, 12.0, 3.0, 17.0, 3.0, 14.0];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A physical hit in the weapon element at `{0,12,3,17,3,14}[lv]`; auto-cast 2545 after 1000 ms.
/// RNG: the `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level above 5 is not in the skill data (max 5); such a level does nothing
    let Some(&factor) = FACTOR.get(usize::from(lv)) else { return };
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, factor);
    arg.auto_cast.push(create_auto_cast_info(2545, lv, 1000, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 3 PC→mob: one physical entry at 17, auto-cast (2545, 3, 1000).
    #[test]
    fn soul_hunting_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = with_level(&fx, 2544, 3, pc, mob);
        assert_eq!(cast_arg(&mut fx, 2544, 3, pc, mob, &mut arg), 0);
        assert!(matches!(fx.trace()[0], Tr::Phys { n: 1, atk_bonus: 17.0, .. }));
        assert_eq!(arg.auto_cast.iter().map(|a| (a.skill_id, a.level, a.delay)).collect::<Vec<_>>(), [(2545, 3, 1000)]);
        fx.check_clean("2544");
    }
}
