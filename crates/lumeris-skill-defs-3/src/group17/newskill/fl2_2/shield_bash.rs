//! Shield Bash: a blunt hit that can stun.
//! Registered ids: 25022.

use lumeris_db::global::{AbnormalStatus, AttackType};
use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::addition_apply;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::{hp_damage, weapon_element};

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW `physical_attack_1` with the weapon element and factor 1 + 0.2 * lv; on HP_DAMAGE
/// `life = addition_apply(100, 8..12 s, Stun resistance, fixed rate = caster Str)` → `stun(d, life)`.
/// RNG: [`physical_attack_1` draws] → one `addition_apply` roll `rnd(0, 99)` (only on HP_DAMAGE).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let f = 1.0f32 + 0.2f32 * f32::from(lv);
    arg.attack_type = AttackType::Blow as u8;
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, f);
    if !hp_damage(arg) {
        return;
    }
    let life = match lv {
        1..=5 => 7000 + 1000 * i32::from(lv),
        _ => 0,
    };
    // a non-PC caster has fixed rate 0; `addition_apply` takes a target of any actor type
    let str_ = w.pc(s).map_or(0, |p| i32::from(p.str));
    let life = addition_apply(w, s, d, 100, life, Some(AbnormalStatus::Stun), str_);
    if life > 0 {
        let b = stun(w, arg.skill.clone(), d, life);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    /// lv 1, Str 50: the draw 10 < fixedrate 50 stuns for 8 s.
    #[test]
    fn shield_bash_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain([10]));
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.pc_mut(pc).expect("pc").str = 50;
        let (r, a) = cast(&mut fx, 25022, pc, mob, 1);
        assert_eq!((r, a.attack_type), (0, AttackType::Blow as u8));
        assert_eq!(fx.trace()[1..], [Tr::Apply { name: "Stun".into(), target: mob, life: 8000 }]);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        fx.check_clean("25022");
    }

    /// A mob caster makes the `addition_apply` roll with fixed rate 0 and stuns the PC target.
    #[test]
    fn shield_bash_edge_non_pc_caster() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS.into_iter().chain([0]));
        let (mob, pc) = (fx.mob, fx.pc);
        fx.t.w.actor_mut(mob).expect("mob").status.hit_magic = 100;
        let a = proc_only(&mut fx, 25022, mob, pc, 1);
        assert!(hp_damage(&a));
        assert_eq!(fx.trace()[1..], [Tr::Apply { name: "Stun".into(), target: pc, life: 8000 }]);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        fx.check_clean("25022 mob");
    }
}
