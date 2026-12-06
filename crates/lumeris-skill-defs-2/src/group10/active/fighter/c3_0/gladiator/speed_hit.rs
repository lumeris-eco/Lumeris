//! Gladiator skill Speed Hit: a dash strike that may stun, behind a recast lock.
//! Registered ids: 2527.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::{self, FnBehavior, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, SkillList, can_addition_apply_default};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;
use crate::group10::active::fighter::c3_0::eraser::venom_blast::known_lv;

const LIFETIME: [i32; 6] = [0, 1000, 1250, 1500, 1750, 2000];
/// Ken Sei (1117) in `Skills3` or the dual-job skills.
pub(crate) const KENSEI: (u32, &[SkillList]) = (1117, &[SkillList::Skills3]);

/// -30 while the caster has `"SpeedHit"`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "SpeedHit") { -30 } else { 0 }
}

/// Applies the lock; SLASH; `factor = 5+3·lv`, plus `0.5·(KENSEI level)` and 5 next combos when the caster knows it;
/// one `physical_attack_1` on `d`; a `Stun` addition roll at `10·lv` → stun for `750+250·lv` ms; the caster dashes
/// onto `d` (BATTLE_MOTION, speed 20000). RNG: [`physical_attack_1` draws] → one `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level outside the table does nothing
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    additions::apply(w, s, default_buff(arg.skill.clone(), "SpeedHit", life, life, FnBehavior::default()));
    arg.attack_type = AttackType::Slash as u8;
    // security: a self-targeted cast only takes the lock; it never hits, stuns or dashes onto the caster
    if d == s {
        return;
    }
    let mut factor = 5f32 + 3f32 * f32::from(lv);
    if let Some(m) = w.pc(s).ok().and_then(|p| known_lv(p, KENSEI.0, KENSEI.1)) {
        factor += 0.5f32 * f32::from(m);
        for id in [2534, 2400, 2115, 2201, 2202] {
            set_next_combo_skill(w, s, id);
        }
    }
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, factor);
    let pos = w.resolve(d).map(|a| [a.actor.x, a.actor.y, 0]);
    // the stun roll comes after the physical draws
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stun, 10 * i32::from(lv)) {
        let b = stun(w, arg.skill.clone(), d, 750 + 250 * i32::from(lv));
        additions::apply(w, d, b);
    }
    if let (Some(pos), Some(dir)) = (pos, w.resolve(s).map(|a| a.actor.dir)) {
        move_actor(w, MoveKind::Start, s, pos, dir, 20000, true, MoveType::BATTLE_MOTION);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, cast, run};

    /// lv 1: the lock (1000), SLASH, physical k 8, roll 9 (< 10) stuns 1000 ms, the PC lands on the mob.
    #[test]
    fn speed_hit_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS.into_iter().chain([9]));
        let arg = run(&mut fx, 2527, 1, pc, mob);
        assert_eq!(arg.attack_type, AttackType::Slash as u8);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Apply { name: "SpeedHit".into(), target: pc, life: 1000 });
        assert!(tr.iter().any(|t| matches!(t, Tr::Phys { atk_bonus, .. } if *atk_bonus == 8.0)));
        assert!(tr.contains(&Tr::Apply { name: "Stun".into(), target: mob, life: 1000 }));
        let mpos = fx.t.w.actor(mob).map(|a| (a.x, a.y));
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)), mpos);
        fx.rng_args();
    }

    #[test]
    fn speed_hit_locked_while_active() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS.into_iter().chain([99]));
        run(&mut fx, 2527, 1, pc, mob);
        assert_eq!(cast(&mut fx, 2527, 1, pc, mob), -30);
    }

    /// A self-targeted cast applies the lock but no hit.
    #[test]
    fn speed_hit_self_target_is_not_hit() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 2527, 1, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SpeedHit".into(), target: pc, life: LIFETIME[1] }]);
    }
}
