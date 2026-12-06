//! Hawkeye skill 2514: Time Bomb, a shot that plants a bomb going off one second later (2515).
//! Registered ids: 2514.

use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_pc_long_attack, create_auto_cast_info, pc_arrow_and_bullet_down};
use lumeris_map_core::events::SkillArgType;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::broadcast::broadcast_order;
use lumeris_map_core::world::visibility::can_see;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::mob_ai::{self, events};
use lumeris_skill::prelude::*;

/// The `check_pc_long_attack` result for 1 ammunition.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_long_attack(w, s, 1)
}

/// Spends 1 ammunition, one physical attack on `d` with the weapon element and `2.0 + 0.3 * lv`, the ATTACK
/// callbacks, then auto-cast 2515 after 1000 ms. RNG: [`physical_attack_1` draws].
// no ATTACK packet is sent to PCs; intentional: mobs without a master or HELP_SAME_TYPE still run their `Attacking`
// script callback
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_arrow_and_bullet_down(w, s, 1);
    arg.arg_type = SkillArgType::Attack;
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, 2.0f32 + 0.3f32 * f32::from(lv));
    attacking_callbacks(w, s);
    arg.auto_cast.push(create_auto_cast_info(2515, lv, 1000, 0, 0));
}

/// Runs the `Attacking` callback of the mobs that see the caster, in the broadcast's region order. Only mobs
/// subscribe to this callback, so partner receivers run nothing.
fn attacking_callbacks(w: &mut World, s: ActorKey) {
    for m in broadcast_order(w, s) {
        if m == s || !w.resolve(m).is_some_and(|a| a.rt.handler == HandlerKind::Mob) || !can_see(w, m, s) {
            continue;
        }
        // a mob with a master or HELP_SAME_TYPE skips the callback
        if mob_ai::obj(w, m).is_some_and(|o| o.st.master.is_none() && !o.has(ai_flag::HELP_SAME_TYPE)) {
            events::fire_callback(w, m, MobCallbackKind::Attacking, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn time_bomb_try_cast_needs_a_long_weapon() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_only(&mut fx, 2514, pc, Some(mob), 1), -5);
    }

    /// lv 2: one hit with k 2.6, no ATTACK packet, auto-cast 2515 lv 2 after 1000 ms.
    #[test]
    fn time_bomb_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2514, pc, mob, 2);
        fx.rng_args();
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { n: 1, atk_bonus, .. } if (*atk_bonus - 2.6).abs() < 1e-5)));
        assert_eq!(arg.arg_type, SkillArgType::Attack);
        assert_eq!((arg.auto_cast[0].skill_id, arg.auto_cast[0].level, arg.auto_cast[0].delay), (2515, 2, 1000));
    }

    /// No ATTACK packet is sent to PCs.
    #[test]
    fn time_bomb_null_attack_broadcast() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2514, pc, mob, 1);
        fx.rng_args();
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Send { .. })));
    }
}
