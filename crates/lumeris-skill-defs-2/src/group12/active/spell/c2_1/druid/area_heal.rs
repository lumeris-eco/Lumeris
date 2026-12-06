//! Druid skill 3308 (player) and 9004 (mob): Area Heal around the caster.
//! Registered ids: 3308, 9004.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::{DefType, magic_attack_8};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::cardinal;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Level forced to 5 for mob use; `f = -(1 + 0.4 * lv) + cardinal rank`; within 100 of the caster: a PC caster heals
/// every PC/pet/shadow unless it is possessing; another caster heals every actor it may not attack (itself
/// included); `magic_attack_8(IgnoreAll, Holy, f)`. RNG: [magic attack draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 5 } else { lv };
    let factor = -(1f32 + 0.4f32 * f32::from(lv)) + cardinal(w, s);
    let list = area::area(w, s, 100, true);
    let list: Vec<_> = match w.pc(s).map(|p| p.possession_target) {
        Ok(possessing) => list
            .into_iter()
            .filter(|&a| possessing == 0 && w.resolve(a).is_some_and(|x| matches!(x.actor.actor_type(), ActorType::Pc | ActorType::Pet | ActorType::Shadow)))
            .collect(),
        Err(_) => list.into_iter().filter(|&a| !check_valid_attack_target(w, s, a)).collect(),
    };
    magic_attack_8(w, s, &list, arg, DefType::IgnoreAll, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// 3308 lv 1 from the PC: only the PC (no pet/shadow around) is healed, k -1.4.
    #[test]
    fn area_heal_player_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3308, 1, pc, Some(pc)), 0);
        fx.script(MAG);
        let a = run(&mut fx, 3308, 1, pc, pc);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Holy, -(1f32 + 0.4f32))]);
        assert_eq!(a.affected_actors, [pc]);
    }

    /// A possessing PC heals nobody.
    #[test]
    fn area_heal_possessing_caster_heals_nobody() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.w.pc_mut(pc).expect("pc").possession_target = 99;
        fx.script([]);
        run(&mut fx, 3308, 1, pc, pc);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(0, Element::Holy, -(1f32 + 0.4f32))]);
    }

    /// 9004 (mob use, level 5): the mob heals what it may not attack (itself), k -3.0.
    #[test]
    fn area_heal_mob_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([0]);
        let a = run(&mut fx, 9004, 1, mob, pc);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Holy, -3.0)]);
        assert_eq!(a.affected_actors, [mob]);
    }
}
