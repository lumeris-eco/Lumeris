//! Soul Taker skill 2526: Fuenriru, a three-stage combo built around the "Pressure" marker.

use lumeris_db::data::gd;
use lumeris_map_core::combat::additions::{self, Buff, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::{AttackResult, magic_attack_1, physical_attack_2};
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::{show_effect_by_actor, show_vessel};
use lumeris_map_core::events::{EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// lv 1: 31 % → "Pressure" (no expiry) on the caster + dark magic 11; lv 2: the caster heals 5 % HP / 2 % MP / 2 % SP
/// (with Pressure `* mul`, capped at 50 %/25 %/25 %, Pressure consumed) shown as skill 2066 lv 5; lv 3: the valid
/// attack targets within 200 of the ground cell take earth physical damage `11` (+`mul` with Pressure, consumed).
/// RNG: lv 1 `rnd(0, 99)` → the `magic_attack_1` draws when ≤ 30; lv 2 with Pressure `rnd(1, 9)`; lv 3 with Pressure
/// `rnd(0, 9)` → the `physical_attack_2` draws.
// every draw comes from the world RNG, so draws in the same tick are independent
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    match lv {
        // lv 1 draw
        1 if w.rnd(0, 99) <= 30 => {
            additions::apply(w, s, pressure(arg));
            magic_attack_1(w, s, d, arg, Element::Dark, 11.0);
        }
        2 => heal(w, s),
        3 => {
            let Some((x, y)) = area::ground(w, s, arg) else { return };
            let list = area::targets_xy(w, s, x, y, 200);
            let mut factor = 11.0f32;
            if additions::has(w, s, "Pressure") {
                factor += w.rnd(0, 9) as f32; // lv 3 draw
                additions::remove(w, s, "Pressure");
            }
            physical_attack_2(w, s, &list, arg, Element::Earth, factor);
        }
        _ => {}
    }
}

/// The "Pressure" marker for the caster.
// intentional: the caster's marker never expires (`i32::MAX` life), so the lv 2/3 bonus stays available until used;
// the target gets nothing
fn pressure(arg: &SkillArg) -> Buff {
    default_buff(arg.skill.clone(), "Pressure", i32::MAX, i32::MAX, FnBehavior::default())
}

/// The lv 2 self heal, reported under a fresh arg of skill 2066 lv 5.
fn heal(w: &mut World, s: ActorKey) {
    let Some((mh, mm, ms)) =
        w.resolve(s).map(|a| (a.actor.max_hp as f32, a.actor.max_mp as f32, a.actor.max_sp as f32))
    else {
        return;
    };
    let (mut hp, mut mp, mut sp) = (cast_i32_f32(mh * 0.05), cast_i32_f32(mm * 0.02), cast_i32_f32(ms * 0.02));
    if additions::has(w, s, "Pressure") {
        let mul = w.rnd(1, 9) as f32; // lv 2 draw
        hp = cast_i32_f32((mh * 0.05 * mul).min(mh * 0.5));
        mp = cast_i32_f32((mm * 0.02 * mul).min(mm * 0.25));
        sp = cast_i32_f32((ms * 0.02 * mul).min(ms * 0.25));
        additions::remove(w, s, "Pressure");
    }
    let mut arg = SkillArg::default();
    arg.init();
    arg.skill = gd().skills.get_skill(2066, 5);
    arg.hp.push(hp);
    arg.mp.push(mp);
    arg.sp.push(sp);
    arg.flag.push(flag::HP_HEAL | flag::SP_HEAL | flag::MP_HEAL | flag::NO_DAMAGE);
    if let Ok(a) = w.actor_mut(s) {
        a.hp = a.hp.saturating_add(hp.cast_unsigned()).min(a.max_hp);
        a.mp = a.mp.saturating_add(mp.cast_unsigned()).min(a.max_mp);
        a.sp = a.sp.saturating_add(sp.cast_unsigned()).min(a.max_sp);
    }
    show_effect_by_actor(w, s, 4178);
    show_vessel(w, s, -hp, -mp, -sp, AttackResult::Hit);
    broadcast(w, EventType::HpmpspUpdate, Some(&MapEventArgs::Skill(Box::new(arg))), s, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn pools(fx: &mut SkillFixture) {
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.hp, a.max_hp, a.mp, a.max_mp, a.sp, a.max_sp) = (100, 1000, 0, 500, 0, 500);
        }
    }

    /// lv 1 draws `rnd(0, 99)` from the world RNG; 30 lands: Pressure on the caster, then Dark 11.
    #[test]
    fn fuenriru_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([30, 1, 0]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2526, 1, pc, mob), 0);
        let tr = fx.trace();
        assert_eq!(tr[0], Tr::Apply { name: "Pressure".into(), target: pc, life: i32::MAX });
        assert_eq!(tr[1], Tr::Magic { n: 1, element: Element::Dark as u8, k: 11.0 });
        assert_eq!(fx.rng_args(), [(0, 99), (1, 4), (0, 6000)]);
        fx.check_clean("2526 lv1");
    }

    /// The caster's Pressure is still there after 600 s; the target has none.
    #[tokio::test(start_paused = true)]
    async fn fuenriru_pressure_never_expires_on_caster() {
        let mut fx = SkillFixture::new();
        fx.script([0, 1, 0]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2526, 1, pc, mob);
        fx.t.advance(600_000).await;
        assert!(additions::has(&fx.t.w, pc, "Pressure"));
        assert!(!additions::has(&fx.t.w, mob, "Pressure"));
    }

    /// 31 misses: nothing but the draw.
    #[test]
    fn fuenriru_lv1_miss() {
        let mut fx = SkillFixture::new();
        fx.script([31]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2526, 1, pc, mob);
        assert!(fx.trace().is_empty());
        assert!(!additions::has(&fx.t.w, pc, "Pressure"));
    }

    /// lv 2 without Pressure: +50 HP, +10 MP, +10 SP; no draw.
    #[test]
    fn fuenriru_lv2_heal() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        pools(&mut fx);
        let pc = fx.pc;
        run(&mut fx, 2526, 2, pc, pc);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.hp, a.mp, a.sp)).ok(), Some((150, 10, 10)));
        assert!(fx.rng_args().is_empty());
    }

    /// lv 2 with Pressure, mul 9: heals 450 HP / 90 MP / 90 SP (@1000/500 max) and consumes Pressure.
    #[test]
    fn fuenriru_lv2_pressure_heal() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let arg = SkillArg::default();
        additions::apply(fx.w(), pc, pressure(&arg));
        pools(&mut fx);
        fx.script([9]);
        run(&mut fx, 2526, 2, pc, pc);
        // removing Pressure recomputes the fixture maxima (below the heal), so the pools end clamped at them
        assert!(fx.t.w.actor(pc).is_ok_and(|a| (a.hp, a.mp, a.sp) == (a.max_hp, a.max_mp, a.max_sp)));
        assert_eq!(fx.rng_args(), [(1, 9)]);
        assert!(!additions::has(&fx.t.w, pc, "Pressure"));
    }

    /// lv 3 with Pressure, mul 4: Earth 15 on the ground cell; Pressure consumed.
    #[test]
    fn fuenriru_lv3_pressure_hit() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let arg = SkillArg::default();
        additions::apply(fx.w(), pc, pressure(&arg));
        fx.trace();
        fx.script([4]);
        fx.t.w.rng_test.strict = false;
        run(&mut fx, 2526, 3, pc, pc);
        let tr = fx.trace();
        assert!(
            tr.iter()
                .any(|t| matches!(t, Tr::Phys { element, atk_bonus: 15.0, .. } if *element == Element::Earth as u8))
        );
        assert_eq!(fx.t.w.rng_test.args().first(), Some(&(0, 9)));
        assert!(!additions::has(&fx.t.w, pc, "Pressure"));
    }
}
