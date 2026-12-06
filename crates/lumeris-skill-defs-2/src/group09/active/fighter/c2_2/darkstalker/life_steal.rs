//! Dark Stalker skill Life Steal: a physical hit that heals the caster for 80 % of the damage.
//! Registered ids: 2356 (player), 7747 (mob form, `mob_use` set).

use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, cause_damage};
use lumeris_map_core::combat::skill_util::show_vessel;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::{self, weapon_element};

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg, _mob_use: bool) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// The mob form always uses lv 5. `k = 1+0.2·lv`; physical `calc_damage_1(s, d, Def, weapon element, ev, k)` with `ev`
/// the summed attack-element bonus of the weapon element (0 for neutral); `cause_damage(s, d)` and `show_vessel`; the
/// caster then heals `-(dmg·0.8)` (truncated to i32) the same way. RNG: [`calc_damage_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 5 } else { lv };
    let factor = 1.0f32 + 0.2f32 * f32::from(lv);
    let element = weapon_element(w, s);
    let ev = match (element, w.resolve(s)) {
        (Element::Neutral, _) | (_, None) => 0,
        (e, Some(a)) => {
            let st = &a.actor.status;
            st.attack_elements_item[e].wrapping_add(st.attack_elements_skill[e]).wrapping_add(st.attackelements_iris[e])
        }
    };
    let dmg = calc_damage_1(w, true, s, d, Some(arg), DefType::Def, element, ev, factor, 0.0);
    cause_damage(w, s, d, dmg, false);
    show_vessel(w, d, dmg, 0, 0, AttackResult::Hit);
    let heal = cast_i32_f32(-(dmg as f32 * 0.8f32));
    cause_damage(w, s, s, heal, false);
    show_vessel(w, s, heal, 0, 0, AttackResult::Hit);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// Player 2356 on the mob: one physical damage roll; the mob loses what the caster regains ×0.8 (capped).
    #[test]
    fn life_steal_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().into_iter().chain([6000]));
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 1;
        }
        assert_eq!(fx.cast(entry(2356), pc, mob, 1), 0);
        fx.rng_args();
        let lost = 1000 - fx.t.w.actor(mob).map_or(1000, |a| a.hp);
        let healed = fx.t.w.actor(pc).map_or(0, |a| a.hp) - 1;
        assert!(healed <= lost);
    }

    /// Mob 7747: no panic for a mob caster on the PC.
    #[test]
    fn life_steal_mob_variant() {
        let mut fx = SkillFixture::new();
        fx.script([6, 10, 40, 0]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(7747, 1, mob, pc);
        fx.t.step(|w| super::proc(w, mob, pc, &mut arg, 1, true));
        fx.rng_args();
    }
}
