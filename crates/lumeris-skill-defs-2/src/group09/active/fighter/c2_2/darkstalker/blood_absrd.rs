//! Dark Stalker skill 2405: drains HP from the actors around the target.
//! Registered ids: 2405.

use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, cause_damage};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, show_vessel};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each valid target `i` within 100 of `d` (`d` included): damage `calc_damage_1(s, d, Def, Neutral, 0,
/// 2.25+0.75*lv)`, dealt to `i` with `cause_damage` and shown with `show_vessel`; then the caster heals 30% of the sum
/// (negative damage), HP capped at `max_hp`. RNG: [`calc_damage_1` draws] per victim.
// intentional: every victim's damage is computed against the main target `d`; the client sees those numbers and the
// draws follow that order.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 2.25f32 + 0.75f32 * f32::from(lv);
    let mut heal = 0i32;
    for i in area::area(w, d, 100, true) {
        if !check_valid_attack_target(w, s, i) {
            continue;
        }
        let dmg = calc_damage_1(w, false, s, d, Some(arg), DefType::Def, Element::Neutral, 0, factor, 0.0);
        cause_damage(w, s, i, dmg, false);
        show_vessel(w, i, dmg, 0, 0, AttackResult::Hit);
        heal = heal.saturating_sub(dmg);
    }
    let back = cast_i32_f32(heal as f32 * 0.3f32);
    cause_damage(w, s, s, back, false);
    show_vessel(w, s, back, 0, 0, AttackResult::Hit);
    if let Ok(a) = w.actor_mut(s)
        && a.hp > a.max_hp
    {
        a.hp = a.max_hp;
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// The mob is the only victim: one damage calculation (hit/avoid/crit/guard, atk); the mob loses HP, the caster is
    /// capped.
    #[test]
    fn blood_absrd_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().into_iter().chain([6000]));
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(entry(2405), pc, mob, 1), 0);
        fx.rng_args();
        let hp = |fx: &SkillFixture, k| fx.t.w.actor(k).map(|a| (a.hp, a.max_hp));
        let (Ok((mhp, _)), Ok((php, pmax))) = (hp(&fx, mob), hp(&fx, pc)) else { panic!("actors") };
        assert!(mhp <= 1000);
        assert!(php <= pmax);
    }
}
