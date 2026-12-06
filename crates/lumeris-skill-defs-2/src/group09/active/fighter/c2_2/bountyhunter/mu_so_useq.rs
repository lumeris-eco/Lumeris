//! Bounty Hunter skill 2402: one hit of the 2401 slash chain; the tenth hit pushes the target back.
//! Registered ids: 2402.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::combat::skill_util::{SkillList, lvmax, push_back};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::slash::{at, weapon_element};

const FACTORS: [f32; 6] = [0.0, 0.2, 0.45, 0.7, 0.95, 1.2];

/// Always castable; `proc` checks the target.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `k = FACTORS[lv]`, plus `0.1+0.1*level` and next combo 2527 when the PC knows 1117 (`skills3` or dual job). Sets the
/// arg type to Attack and the attack type to SLASH; one physical attack with the weapon element at `k`; 1 s stiff;
/// `musou_count += 1`, and at 10 `push_back(d, 2)`. RNG: [`physical_attack_1` draws].
// At count 10 the shared skill data (its animation ids) is never written; only the push-back happens.
// security: `try_cast` does not check the target, so a hostile target is required here; otherwise the skill would hit
// or debuff the caster or a friendly PC.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    let mut factor = at(&FACTORS, lv).unwrap_or(0.0);
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Slash as u8;
    let bonus = w.pc(s).map_or(0, |p| lvmax(p, 1117, &[SkillList::Skills3]));
    if bonus > 0 {
        factor += 0.1f32 + 0.1f32 * f32::from(bonus);
        set_next_combo_skill(w, s, 2527);
    }
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    let b = stiff(w, arg.skill.clone(), d, 1000);
    additions::apply(w, d, b);
    let Ok(a) = w.actor_mut(s) else { return };
    a.musou_count = a.musou_count.wrapping_add(1);
    if a.musou_count == 10 {
        push_back(w, s, d, 2);
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 2, count 9 → 10: physical attack at factor 0.45, 1 s stiff, then a push-back of 2.
    #[test]
    fn mu_so_useq_tenth_hit_pushes_back() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.musou_count = 9;
        }
        let mut arg = fx.arg(2402, 2, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 2));
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr[..2], [phys_tr(1, 0.45, 1), Tr::Apply { name: "Stiff".into(), target: mob, life: 1000 }]);
        assert!(tr.contains(&Tr::PushBack { n: 2 }));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.musou_count), Ok(10));
    }

    /// 1117 lv 2 in `skills3` adds 0.3 to the factor.
    #[test]
    fn mu_so_useq_1117_bonus() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.skills3.insert(1117, sk(1117, 2));
        }
        let mut arg = fx.arg(2402, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        assert_eq!(fx.trace().first(), Some(&phys_tr(1, 0.2f32 + (0.1f32 + 0.1f32 * 2.0), 1)));
    }
}
