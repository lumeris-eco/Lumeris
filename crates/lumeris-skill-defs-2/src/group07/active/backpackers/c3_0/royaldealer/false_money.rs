//! Royal Dealer skill False Money: scatters fake coins that hit and disturb the enemies around the caster.
//! Registered ids: 2558.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, concrete};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, buff_change};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Per valid attack target `act` within 300 of the caster: slow, confuse and silence rolls (rate 50, 7000 ms each),
/// then `rnd(0,99) > 50` → buff "FalseMoney" 180000 ms on **`d`**; then
/// `magic_attack_6(list, weapon element, 1+0.1*lv)`.
/// RNG: per valid target in region order: slow roll, confuse roll, silence roll, `rnd(0, 99)` → [magic attack
/// draws].
// intentional: the AGI/DEX debuff goes on the clicked target `d`, rolled again for each valid actor
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.1f32 * f32::from(lv);
    let lifetime = 7000;
    let skill = arg.skill.clone();
    let mut real = Vec::new();
    for act in area::area(w, s, 300, false) {
        if !check_valid_attack_target(w, s, act) {
            continue;
        }
        // slow roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::SlowFoot, 50) {
            let b = concrete::move_speed_down(w, skill.clone(), act, lifetime);
            additions::apply(w, act, b);
        }
        // confuse roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, 50) {
            let b = concrete::confuse(w, skill.clone(), act, lifetime);
            additions::apply(w, act, b);
        }
        // silence roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Silence, 50) {
            let b = concrete::silence(w, skill.clone(), act, lifetime);
            additions::apply(w, act, b);
        }
        // debuff roll
        if w.rnd(0, 99) > 50 {
            additions::apply(w, d, buff(arg, "FalseMoney", 180000, start, end));
        }
        real.push(act);
    }
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    magic_attack_6(w, s, &real, arg, element, factor);
}

/// `agi_skill -= 25`, `dex_skill -= 25`, then sets AGIDown and DEXDown.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Agi_down", 25);
    add16(w, a, |s| &mut s.agi_skill, -25);
    c.set_var("Dex_down", 25);
    add16(w, a, |s| &mut s.dex_skill, -25);
    flags(w, a, true);
}

/// Gives AGI and DEX back and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add16(w, a, |s| &mut s.agi_skill, c.var("Agi_down"));
    add16(w, a, |s| &mut s.dex_skill, c.var("Dex_down"));
    flags(w, a, false);
}

fn flags(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::AGIDown, on);
        x.buff.set(BuffFlag::DEXDown, on);
    }
    buff_change(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, run};

    /// lv 1 on the adjacent mob: three failed status rolls, then `rnd(0, 99)` = 51 puts FalseMoney on `d`; one magic
    /// attack.
    #[tokio::test(start_paused = true)]
    async fn false_money_lv1_reroll_on_target() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 2558, 1, pc, mob), 0);
        fx.script([99, 99, 99, 51]);
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 2558, 1, pc, mob);
        assert_eq!(fx.t.w.rng_test.args()[..4], [(0, 99); 4]);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Apply { name: "FalseMoney".into(), target: mob, life: 180000 });
        assert_eq!(tr[1], Tr::Magic { n: 1, element: Element::Neutral as u8, k: 1.1 });
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.status.agi_skill == -25 && a.buff.test(BuffFlag::DEXDown)));
        fx.t.advance(180_001).await;
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.status.agi_skill == 0 && !a.buff.test(BuffFlag::DEXDown)));
    }

    /// `rnd(0, 99) > 50` fails at 50: no debuff.
    #[test]
    fn false_money_roll_50_no_debuff() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([99, 99, 99, 50]);
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 2558, 1, pc, mob);
        assert!(!additions::has(&fx.t.w, mob, "FalseMoney"));
    }
}
