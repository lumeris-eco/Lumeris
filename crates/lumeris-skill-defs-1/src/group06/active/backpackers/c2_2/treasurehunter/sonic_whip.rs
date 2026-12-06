//! Treasure Hunter skill 2430: Sonic Whip, drags and hits, then chains into 2431.
//! Registered ids: 2430.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::{ContainerType, ItemType};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, create_auto_cast_info, is_equipment_right};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::catch::{drag, iai_bonus};
use super::conth_whip::SLASH;
use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

/// Cast check of skills 2430 and 2431: no rope in the right hand, or anything in RIGHT_HAND2 → -5; else a valid
/// attack target or -14.
pub(crate) fn sonic_try_cast(w: &World, s: ActorKey, d: Option<ActorKey>) -> i32 {
    let hand2 = w.pc(s).is_ok_and(|p| !p.inventory.get_container(ContainerType::RightHand2).is_empty());
    // intentional: unlike the other whip skills, anything in RIGHT_HAND2 fails the check; the client gets -5
    if !is_equipment_right(w, s, &[ItemType::ROPE]) || hand2 {
        return -5;
    }
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// `0.3 + 0.25 * lv + 0.1 * lv(992)`.
pub(crate) fn sonic_factor(w: &World, s: ActorKey, lv: u8) -> f32 {
    0.3f32 + 0.25f32 * f32::from(lv) + iai_bonus(w, s)
}

/// See `sonic_try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    sonic_try_cast(w, s, d)
}

/// SLASH, `delay_rate` 4.5; drags `d` to the caster; one `physical_attack_1` with the weapon element; `d` not dead
/// → auto-cast 2431 at `lv` after 2000 ms. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = sonic_factor(w, s, lv);
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = SLASH;
    arg.delay_rate = 4.5;
    drag(w, s, d);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    if !w.actor(d).is_ok_and(|a| a.buff.test(BuffFlag::Dead)) {
        arg.auto_cast.push(create_auto_cast_info(2431, lv, 2000, 0xFF, 0xFF));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::tests::hand2;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};
    use crate::group06::active::backpackers::c2_2::treasurehunter::catch::tests::{at, plain};

    /// lv 3: drag, physical attack 1.05, auto-cast 2431 after 2000 ms.
    #[test]
    fn sonic_whip_lv3_trace() {
        let mut fx = SkillFixture::new();
        plain(&mut fx);
        fx.script(PHYS);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2430));
        let mut arg = fx.arg(2430, 3, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 3));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 0.3f32 + 0.25f32 * 3.0, def_type: 0, overload: 1 }]);
        assert_eq!(at(&fx, mob), at(&fx, pc));
        let ac: Vec<_> = arg.auto_cast.iter().map(|i| (i.skill_id, i.level, i.delay)).collect();
        assert_eq!(ac, [(2431, 3, 2000)]);
        assert_eq!((arg.attack_type, arg.delay_rate), (SLASH, 4.5));
        fx.check_clean("2430");
    }

    /// Anything in RIGHT_HAND2 fails the check (-5); the fixture PC has no right-hand weapon either, which also
    /// fails.
    #[test]
    fn sonic_whip_inverted_rope_check() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2430), fx.pc, fx.mob, 1), -5);
        hand2(&mut fx);
        assert_eq!(fx.cast(entry(2430), fx.pc, fx.mob, 1), -5);
    }

    /// A non-PC caster passes `is_equipment_right`, leaving the attack-target check.
    #[test]
    fn sonic_whip_try_cast_valid() {
        let fx = SkillFixture::new();
        assert_eq!(sonic_try_cast(&fx.t.w, fx.mob, Some(fx.pc)), 0);
        assert_eq!(sonic_try_cast(&fx.t.w, fx.mob, Some(fx.mob)), -14);
        assert_eq!(sonic_try_cast(&fx.t.w, fx.mob, None), -14);
    }
}
