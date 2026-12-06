//! Treasure Hunter skill 2427: Pull Whip, drags the target in and hits it.
//! Registered ids: 2427.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_skill::prelude::*;

use super::catch::{drag, iai_bonus};
use super::conth_whip::rope_valid;
use crate::group06::active::backpackers::c2_2::gambler::skill_break::{dual_has, is_boss_mob, weapon_element};

/// Rope else -5; a valid attack target else -14 (no boss check).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    rope_valid(w, s, d)
}

/// `1.2 + 0.7 * lv`, adjusted by the caster's Catch (2337) level, plus the Iai bonus.
fn factor(w: &World, s: ActorKey, lv: u8) -> f32 {
    let l = f32::from(lv);
    let mut factor = 1.2f32 + 0.7f32 * l;
    if let Ok(pc) = w.pc(s)
        && (pc.skills2_2.contains_key(&2337) || dual_has(pc, 2337))
    {
        // intentional: from Catch lv 3 the bonus replaces the base factor instead of adding to it; players see
        // this damage curve
        factor = match lvmax(pc, 2337, &[SkillList::Skills2_2]) {
            0..=2 => factor + (1.15f32 + 0.75f32 * l),
            3 => 1.35f32 + 0.75f32 * l,
            _ => 1.40f32 + 0.75f32 * l,
        };
    }
    factor + iai_bonus(w, s)
}

/// Builds a 1000 ms stiff for `d`, drags `d` to the caster, applies the stiff, one `physical_attack_1` with the
/// weapon element, then a second 1000 ms stiff on a non-boss MOB. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = factor(w, s, lv);
    let b = stiff(w, arg.skill.clone(), d, 1000);
    drag(w, s, d);
    additions::apply(w, d, b);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    if w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob) && !is_boss_mob(w, d) {
        let b = stiff(w, arg.skill.clone(), d, 1000);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::skill::Skill;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::tests::hand2;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};
    use crate::group06::active::backpackers::c2_2::treasurehunter::catch::tests::{at, plain};

    /// lv 1 without Catch: factor 1.9; stiff, physical attack, stiff on the dragged mob.
    #[test]
    fn pull_whip_lv1_trace() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        plain(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS);
        assert_eq!(fx.cast(entry(2427), pc, mob, 1), 0);
        fx.rng_args();
        let st = Tr::Apply { name: "Stiff".into(), target: mob, life: 1000 };
        assert_eq!(
            fx.trace(),
            [st.clone(), Tr::Phys { n: 1, element: 0, atk_bonus: 1.2f32 + 0.7f32, def_type: 0, overload: 1 }, st]
        );
        assert_eq!(at(&fx, mob), at(&fx, pc));
        fx.check_clean("2427");
    }

    /// From Catch lv 3 the factor is replaced (lv 1: Catch 2 → 3.75, Catch 3 → 2.1, Catch 4 → 2.15).
    #[test]
    fn pull_whip_catch_level_assigns() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        for (c, want) in [(2u8, 1.2f32 + 0.7f32 + (1.15f32 + 0.75f32)), (3, 1.35f32 + 0.75f32), (4, 1.40f32 + 0.75f32)] {
            if let Ok(p) = fx.t.w.pc_mut(pc) {
                p.skills2_2.insert(2337, Skill { level: c, ..Skill::default() });
            }
            assert_eq!(factor(&fx.t.w, pc, 1), want);
        }
    }

    #[test]
    fn pull_whip_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2427), fx.pc, fx.mob, 1), -5);
        hand2(&mut fx);
        assert_eq!(fx.cast(entry(2427), fx.pc, fx.pc, 1), -14);
    }
}
