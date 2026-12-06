//! Partner skill 7118: care to sit down, a magic hit that drains HP and MP for the caster.
//! Registered ids: 7118.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{flag, live, welem};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Live, valid target only; `dmg = magic_attack_1(d, weapon element, 3.0)`; dmg > 0 → caster HP + `dmg * 0.5`
/// (as u32) unless NoRegen, MP + `dmg * 0.2` (as u32), both clamped, then hpmpsp-update.
/// RNG: [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if !live(w, d) || !check_valid_attack_target(w, s, d) {
        return;
    }
    let e = welem(w, s);
    let dmg = magic_attack_1(w, s, d, arg, e, 3.0);
    if dmg <= 0 {
        return;
    }
    let hp = cast_u32_f32(dmg as f32 * 0.5);
    let mp = cast_u32_f32(dmg as f32 * 0.2);
    let no_regen = flag(w, s, BuffFlag::NoRegen);
    if let Ok(a) = w.actor_mut(s) {
        if !no_regen && hp > 0 {
            a.hp = a.hp.wrapping_add(hp).min(a.max_hp);
        }
        if mp > 0 {
            a.mp = a.mp.wrapping_add(mp).min(a.max_mp);
        }
    }
    broadcast(w, EventType::HpmpspUpdate, None, s, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, relement};

    /// A zero-damage hit (fixture MATK 0) leaves the caster untouched.
    #[test]
    fn care_to_sit_down_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 7118, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Neutral as u8, k: 3.0 }, relement()]);
    }

    /// An ally target is not a valid attack target: no draw, no hit.
    #[test]
    fn care_to_sit_down_invalid_target() {
        let mut fx = SkillFixture::new();
        fcast!(fx, 7118, partner, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
    }
}
