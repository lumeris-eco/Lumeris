//! Blast Arrow: an arrow that bursts on the target and hits around it.
//! Registered ids: 2266.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::pc_arrow_down;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

/// `check_pc_bow_and_arrow` for one arrow (shared with `wind_arrow`).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    super::wind_arrow::try_cast(w, s, d, arg)
}

/// One arrow down; `f = 2.3 + 0.5 * lv`, plus `0.15 + 0.15 * level` (summed in f64, then narrowed to f32) for a PC
/// knowing skill 2130, using the higher of its main and dual job levels; the valid targets within 100 of d, then d;
/// Attack, STAB, `delay_rate = 4.5`; `physical_attack_2(list, weapon element, f)`.
/// RNG: [`physical_attack_2` draws per entry].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_arrow_down(w, s, 1);
    let mut f = 2.3f32 + 0.5f32 * f32::from(lv);
    if let Ok(p) = w.pc(s) {
        let dual = p.dual_job_skills.iter().find(|k| k.id() == 2130).map(|k| k.level);
        let main = p.skills.get(&2130).map(|k| k.level);
        if main.is_some() || dual.is_some() {
            let m = main.unwrap_or(0).max(dual.unwrap_or(0));
            #[allow(clippy::cast_possible_truncation)] // the f64 sum narrows to f32
            let add = (f64::from(0.15f32) + 0.15 * f64::from(m)) as f32;
            f += add;
        }
    }
    let mut list = area::targets(w, s, d, 100, false);
    list.push(d);
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Stab as u8;
    arg.delay_rate = 4.5;
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, e, f);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn blast_arrow_try_cast_needs_a_bow() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2266, pc, mob, 1), -5);
    }

    /// A mob caster on the PC: the area around the PC holds the partner (`check_valid_attack_target` lists it) and
    /// the PC itself is appended.
    #[test]
    fn blast_arrow_mob_lv1_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        let a = proc_only(&mut fx, 2266, mob, pc, 1);
        assert_eq!((a.attack_type, a.delay_rate), (AttackType::Stab as u8, 4.5));
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Area { r: 100, .. }), "{t:?}");
        assert!(matches!(t[1], Tr::Phys { atk_bonus, .. } if atk_bonus == 2.8), "{t:?}");
        assert_eq!(a.affected_actors.last(), Some(&pc));
    }
}
