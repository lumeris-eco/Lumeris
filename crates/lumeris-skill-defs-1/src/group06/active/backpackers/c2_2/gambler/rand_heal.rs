//! Gambler skill: random heal (heals the caster, or the caster hurts itself).
//! Registered ids: 3286.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_map_core::combat::flag;
use lumeris_skill::prelude::*;

/// -1 when the target has `BuffFlag::NoRegen`; -14 without a target.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    // a missing target returns -14
    let Some(d) = d.and_then(|d| w.resolve(d)) else { return -14 };
    if d.actor.buff.test(BuffFlag::NoRegen) { -1 } else { 0 }
}

/// A 40/99 heal branch (caster HP, maybe MP/SP, the packet names the target, maybe a cleanse of the target), else
/// the caster hits itself with `fix_attack_1`.
/// RNG: `rnd(0, 99)` < 40 → `rnd(min, max)` → `rnd(0, 99)` < 40 → `rnd(0, 99)` < 30; else
/// [`fix_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(sa) = w.resolve(s).map(|a| a.actor.clone()) else { return };
    if w.rnd(0, 99) < 40 {
        // heal branch
        let m = f32::from(sa.status.max_matk);
        let (min, max) = match lv {
            1 => (cast_i32_f32(m * 0.36f32 + 18.0), cast_i32_f32(m * 0.65f32 + 32.0)),
            2 => (cast_i32_f32(m * 0.45f32 + 25.0), cast_i32_f32(m * 1.16f32 + 52.0)),
            3 => (cast_i32_f32(m * 0.6f32 + 30.0), cast_i32_f32(m * 1.60f32 + 80.0)),
            _ => (0, 0),
        };
        let calc = w.rnd(min, max).cast_unsigned(); // heal amount
        // intentional (the client sees it): the caster is healed while the packet shows the target
        if let Ok(a) = w.actor_mut(s) {
            a.hp = a.hp.saturating_add(calc).min(a.max_hp);
        }
        let all = w.rnd(0, 99) < 40; // MP and SP too
        if all && let Ok(a) = w.actor_mut(s) {
            a.mp = a.mp.saturating_add(calc);
            a.sp = a.sp.saturating_add(calc);
            a.sp = a.sp.min(a.max_sp);
            a.mp = a.mp.min(a.max_mp);
        }
        arg.affected_actors.clear();
        arg.affected_actors.push(d);
        arg.init();
        let v = calc.cast_signed();
        arg.hp[0] = v;
        if all {
            arg.mp[0] = v;
            arg.sp[0] = v;
            arg.flag[0] |= flag::MP_HEAL | flag::HP_HEAL | flag::SP_HEAL | flag::NO_DAMAGE;
        } else {
            arg.flag[0] |= flag::HP_HEAL | flag::NO_DAMAGE;
        }
        if w.rnd(0, 99) < 30 {
            // cleanse roll passed
            for n in ["Poison", "SlowFoot", "Stone", "Silence", "Stun", "Frozen", "Confuse"] {
                additions::remove(w, d, n);
            }
        }
    } else {
        let (hp, min_matk) = (sa.hp, u32::from(sa.status.min_matk));
        // intentional (the client sees it): at HP 1 the amount is 0 and the magic-attack floor deals 1, which kills
        // the caster
        let v = if hp > min_matk {
            f32::from(sa.status.min_matk)
        } else if hp == min_matk {
            f32::from(sa.status.min_matk) - 1.0
        } else {
            hp.wrapping_sub(1) as f32
        };
        fix_attack_1(w, s, s, arg, Element::Neutral, v);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    fn setup(fx: &mut SkillFixture, max_matk: u16) {
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.max_matk = max_matk;
            a.hp = 100;
            a.max_hp = 1000;
            (a.mp, a.max_mp, a.sp, a.max_sp) = (0, 1000, 0, 1000);
        }
    }

    /// lv 1, max_matk 100: draw 39 heals; min 54, max 97; amount 60; draw 39 → HP+MP+SP 60 on the caster; packet on
    /// the mob; draw 29 cleanses the mob's Stun.
    #[test]
    fn rand_heal_lv1_heals_caster() {
        let mut fx = SkillFixture::new();
        setup(&mut fx, 100);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(3286));
        let b = lumeris_map_core::combat::additions::concrete::default_buff(None, "Stun", 10000);
        additions::apply(&mut fx.t.w, mob, b);
        fx.trace();
        fx.script([39, 60, 39, 29]);
        let mut arg = fx.arg(3286, 1, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args(), [(0, 99), (54, 97), (0, 99), (0, 99)]);
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.hp, a.mp, a.sp), (160, 60, 60));
        assert_eq!((arg.affected_actors.clone(), arg.hp.clone(), arg.mp.clone(), arg.sp.clone()), (vec![mob], vec![60], vec![60], vec![60]));
        assert_eq!(arg.flag, [flag::MP_HEAL | flag::HP_HEAL | flag::SP_HEAL | flag::NO_DAMAGE]);
        let removes: Vec<_> = fx.trace().into_iter().filter_map(|t| if let Tr::Remove { name } = t { Some(name) } else { None }).collect();
        assert_eq!(removes, ["Poison", "SlowFoot", "Stone", "Silence", "Stun", "Frozen", "Confuse"]);
        assert!(!additions::has(&fx.t.w, mob, "Stun"));
        fx.check_clean("3286");
    }

    /// The MP/SP draw 40 and the cleanse draw 30 fail: HP only, no cleanse.
    #[test]
    fn rand_heal_lv3_hp_only() {
        let mut fx = SkillFixture::new();
        setup(&mut fx, 0);
        fx.script([0, 30, 40, 30]);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(3286));
        let mut arg = fx.arg(3286, 3, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 3));
        assert_eq!(fx.rng_args(), [(0, 99), (30, 80), (0, 99), (0, 99)]);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.hp, a.mp)), Ok((130, 0)));
        assert_eq!(arg.flag, [flag::HP_HEAL | flag::NO_DAMAGE]);
        assert!(fx.trace().is_empty());
    }

    /// intentional: draw 40 takes the self branch; at HP 1 the amount is 0 and the floored `fix_attack_1` hit kills.
    #[test]
    fn rand_heal_self_damage_at_hp1() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 1;
            a.status.min_matk = 10;
        }
        // the floored 1 damage kills the caster: the death path rolls auto-revive `rnd(0, 99)`
        fx.script([40, 6000, 99]);
        let (mob, e) = (fx.mob, entry(3286));
        let mut arg = fx.arg(3286, 1, pc, mob);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args()[0], (0, 99));
        assert_eq!(fx.trace()[..2], [Tr::Fix { dmg: 0 }, Tr::Magic { n: 1, element: 0, k: 0.0 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp), Ok(0));
    }

    #[test]
    fn rand_heal_try_cast() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(3286, 1, pc, mob);
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut arg), -14);
        assert_eq!(try_cast(&mut fx.t.w, pc, Some(mob), &mut arg), 0);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.buff.set(BuffFlag::NoRegen, true);
        }
        assert_eq!(try_cast(&mut fx.t.w, pc, Some(mob), &mut arg), -1);
    }
}
