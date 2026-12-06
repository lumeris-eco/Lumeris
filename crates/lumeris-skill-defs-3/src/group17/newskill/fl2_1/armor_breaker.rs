//! Skill 25011: Armor Breaker, a blow that lowers the target's defence.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::AttackType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::addition_apply;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use super::a_storm_sword::{bc, hp_damage, set_flag, weapon_element};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW `physical_attack_1` with the weapon element and factor 1.4; on HP_DAMAGE
/// `life = addition_apply(rate, life)` (no resistance) → `default_buff(d, "ArmorBreaker", life)`.
/// RNG: [physical attack draws] → `addition_apply` `rnd(0, 99)` (only on HP_DAMAGE).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.attack_type = AttackType::Blow as u8;
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, 1.4);
    if !hp_damage(arg) {
        return;
    }
    let (rate, life) = match lv {
        1 => (100, 10000),
        2 => (150, 12000),
        3 => (200, 14000),
        4 => (250, 16000),
        5 => (300, 18000),
        _ => (100, 0),
    };
    // the only draw after the hit
    let life = addition_apply(w, s, d, rate, life, None, 0);
    if life > 0 {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "ArmorBreaker", life, life, beh));
    }
}

/// `def_add_skill += -(10 * lv)`, sets DefDown, broadcasts the buff change.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = -(10 * i32::from(lv(c)));
    c.set_var("ArmorBreaker", v);
    add_i16(w, a, &[|s| &mut s.def_add_skill], v);
    set_flag(w, a, BuffFlag::DefDown, true);
    bc(w, a);
}

/// Takes the defence change back, clears DefDown, broadcasts the buff change.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add_i16(w, a, &[|s| &mut s.def_add_skill], c.var("ArmorBreaker").wrapping_neg());
    set_flag(w, a, BuffFlag::DefDown, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use super::super::a_storm_sword::fx::*;
    use super::*;

    /// lv 1 (the only level in the client's skill data): the hit lands, the `addition_apply` draw 0 < rate → 10 s,
    /// def -10.
    #[test]
    fn armor_breaker_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain([0]));
        let (pc, mob) = (fx.pc, fx.mob);
        // the `addition_apply` rate = 100 * (hit / (hit + 0.5 * avoid + 10) * 2) needs a hit_magic
        fx.t.w.actor_mut(pc).expect("pc").status.hit_magic = 100;
        let (r, a) = cast(&mut fx, 25011, pc, mob, 1);
        assert_eq!(r, 0);
        assert!(hp_damage(&a));
        assert_eq!(fx.trace()[1..], [Tr::Apply { name: "ArmorBreaker".into(), target: mob, life: 10000 }]);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(st(&fx, mob).def_add_skill, -10);
        assert_eq!(var(&fx, mob, "ArmorBreaker", "ArmorBreaker"), Some(-10));
        fx.check_clean("25011");
    }
}
