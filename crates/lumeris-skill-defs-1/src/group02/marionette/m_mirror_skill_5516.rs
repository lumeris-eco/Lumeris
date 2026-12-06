//! Marionette skill 5516: mirror skill, an area physical attack around the caster.
//! Registered ids: 5516.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_2` over the valid targets in `area(s, 200, false)`, with the caster's weapon element, k 20; the
/// caster survives despite the name. RNG: `physical_attack_2` draws only.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(e) = w.actor(s).map(|a| a.weapon_element()) else { return };
    let list = targets(w, s, s, 200, false);
    physical_attack_2(w, s, &list, arg, e, 20.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// Mob caster (mob AI casts 5516): physical attack, Neutral, k 20 on the PC and partner around it; the caster
    /// keeps its HP.
    #[test]
    fn m_mirror_skill_trace() {
        let mut fx = SkillFixture::new();
        fx.script([50, 50, 50, 0, 50, 50, 50, 0]);
        let mob = fx.mob;
        let hp = fx.t.w.actor(mob).map(|a| a.hp);
        run(&mut fx, 5516, mob, mob, 1);
        let tr = fx.trace();
        assert!(tr.iter().any(|t| matches!(t, Tr::Phys { element: 0, atk_bonus: 20.0, .. })), "{tr:?}");
        assert_eq!(fx.t.w.actor(mob).map(|a| a.hp), hp);
        fx.check_clean("5516");
    }
}
