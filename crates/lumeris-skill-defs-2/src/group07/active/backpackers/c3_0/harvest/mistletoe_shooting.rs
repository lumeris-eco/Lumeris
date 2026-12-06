//! Harvest skill Mistletoe Shooting: hits the target and heals the players, partners and pets around it.
//! Registered ids: 2547.

use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, fix_attack_1, fix_attack_2};
use lumeris_map_core::combat::skill_util::{show_effect_by_actor, show_vessel};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::mistletoe_shooting_seq::pc_partner_pet;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Heal list = the PCs, partners and pets within 300 of `d` (invisible included); effect 3096 on `s`;
/// `dmg = calc_damage_1(physical, Def, weapon element, fd[lv])`, `h = dmg * cut[lv]` truncated;
/// `fix_attack_2(heal list, Holy, -h)`, then `hp += h` and a vessel display per member; effect 4392 on `d`;
/// `fix_attack_1(d, weapon element, dmg)`.
/// RNG: [damage calculation draws (physical, on `d`)] → [fix attack draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let (Some(&fd), Some(&cut)) = ([0f32, 6.0, 7.4, 13.2, 15.3, 23.2].get(usize::from(lv)), [0f32, 0.1, 0.2, 0.3, 0.35, 0.4].get(usize::from(lv)))
    else {
        return;
    };
    let (Some(sa), Some(da)) = (w.resolve(s), w.resolve(d)) else { return };
    let (map_id, x, y, element) = (sa.actor.map_id, da.actor.x, da.actor.y, sa.actor.weapon_element());
    let heal = pc_partner_pet(w, area::area_xy(w, map_id, x, y, 300, true));
    show_effect_by_actor(w, s, 3096);
    let dmg = calc_damage_1(w, true, s, d, Some(arg), DefType::Def, element, 0, fd, 0.0);
    #[allow(clippy::cast_precision_loss)]
    let h = cast_i32_f32(dmg as f32 * cut);
    // intentional (client-visible): the list is healed twice (`fix_attack_2` plus the manual add, two displays), and
    // `h == 0` (avoid/guard) makes both fix attacks deal 1
    #[allow(clippy::cast_precision_loss)]
    fix_attack_2(w, s, &heal, arg, Element::Holy, -h as f32);
    for &i in &heal {
        if let Ok(x) = w.actor_mut(i) {
            x.hp = x.hp.saturating_add(u32::try_from(h).unwrap_or(0)).min(x.max_hp);
        }
        show_vessel(w, i, -h, 0, 0, AttackResult::Hit);
    }
    show_effect_by_actor(w, d, 4392);
    #[allow(clippy::cast_precision_loss)]
    fix_attack_1(w, s, d, arg, element, dmg as f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;

    const DRAWS: [i32; 8] = [6, 10, 40, 17, 0, 6000, 6000, 6000];

    /// lv 1 on the mob: the heal list is the PC and the partner (the mob is no PC/partner/pet); the heal fix attack
    /// then the damage fix attack. RNG: damage calculation (1,100)x4 + (0,0), then one weapon-wear draw per fix
    /// attack target.
    #[test]
    fn mistletoe_shooting_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(DRAWS);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2547, 1, pc, mob);
        assert_eq!(fx.rng_args(), [(1, 100), (1, 100), (1, 100), (1, 100), (0, 0), (0, 6000), (0, 6000), (0, 6000)]);
        let fix = |n, element: Element| [Tr::Fix { dmg: 0 }, Tr::Magic { n, element: element as u8, k: 0.0 }, Tr::Remove { name: "Relement".into() }];
        assert_eq!(fx.trace(), [fix(2, Element::Holy), fix(1, Element::Neutral)].concat());
        fx.check_clean("2547 lv1");
    }

    /// A damage roll of 0 (the fixture caster has no ATK, as on avoid/guard) makes `h = 0`, and
    /// `fix_attack_2(heal list, -0)` deals 1 to every member, the caster included; intentional.
    #[test]
    fn mistletoe_shooting_zero_damage_hurts_the_heal_list() {
        let mut fx = SkillFixture::new();
        fx.script(DRAWS);
        let (pc, mob, p) = (fx.pc, fx.mob, fx.partner);
        let hp = |fx: &SkillFixture, k| fx.t.w.actor(k).map(|a| a.hp).unwrap_or_default();
        let (pc0, p0, m0) = (hp(&fx, pc), hp(&fx, p), hp(&fx, mob));
        run(&mut fx, 2547, 1, pc, mob);
        assert_eq!((hp(&fx, pc), hp(&fx, p), hp(&fx, mob)), (pc0 - 1, p0 - 1, m0 - 1));
    }
}
