//! Explorer skill 3347: SP-leech weapon buff for allies around the caster.
//! Registered ids: 3347.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::concrete::{BloodLeechBeh, sp_leech};
use lumeris_map_core::combat::additions::{self, Buff};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every living actor within 200 of the caster that is not a valid attack target (allies and the caster): a held
/// "BloodLeech" gets rate 0, then `sp_leech(30000+30000*lv, 0.05*lv)` and effect 5238. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let time = 30000 + 30000 * i32::from(lv);
    for act in area::area(w, s, 200, true) {
        if check_valid_attack_target(w, s, act) || w.resolve(act).is_none_or(|m| m.actor.buff.test(BuffFlag::Dead)) {
            continue;
        }
        if let Some(b) = w
            .actor_mut(act)
            .ok()
            .and_then(|x| x.status.additions.get_mut("BloodLeech"))
            .and_then(|o| o.as_any_mut().downcast_mut::<Buff>())
            .and_then(|b| b.behavior_mut::<BloodLeechBeh>())
        {
            b.rate = 0.0;
        }
        additions::apply(w, act, sp_leech(arg.skill.clone(), time, 0.05f32 * f32::from(lv)));
        send_effect(w, act, 5238);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::Tr;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: the caster gets the 60000 ms SP leech; the attackable mob does not.
    #[test]
    fn absorb_sp_weapon_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3347, pc, mob, 1).0, 0);
        let tr = fx.trace();
        assert!(tr.contains(&apply("SpLeech", pc, 60000)), "{tr:?}");
        assert!(!tr.iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == mob)));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3347 lv1");
    }
}
