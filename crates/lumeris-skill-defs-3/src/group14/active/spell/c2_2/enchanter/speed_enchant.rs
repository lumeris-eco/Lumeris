//! Speed Enchant: a 60 s buff on a PC that raises attack and cast speed, ranged avoid and magic damage reduction.
//! Registered ids: 3294.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use super::soul_of_fire::{at, bc, buff, flag};

const DELAY_CANCEL: [f32; 4] = [0.0, 0.18, 0.31, 0.625];
const AVO: [f32; 4] = [0.0, 0.08, 0.12, 0.16];

/// PC target → 0, else -14.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.and_then(|d| w.resolve(d))
        .is_some_and(|a| a.actor.actor_type() == ActorType::Pc)
    {
        0
    } else {
        -14
    }
}

/// Gives `d` the "SpeedEnchant" buff for 60000 ms. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        ..Default::default()
    };
    additions::apply(w, d, buff(arg, "SpeedEnchant", 60000, beh));
}

/// Applies the speed bonuses of the level (f32 arithmetic); a bow or gun in the right hand scales the attack-speed
/// part by 0.7.
// the exact f32s applied are stored and subtracted at the end (not the per-mille ints, which would give 0.437 for
// 0.4375), so `aspd_skill_perc` and `magic_reduce_rate` do not drift
// a level above 3 adds nothing; a non-PC holder skips the bow/gun check
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let level = lv_index(c);
    let Some(mut delaycancel) = at(&DELAY_CANCEL, level) else {
        return;
    };
    let avo = at(&AVO, level).unwrap_or(0.0);
    let spd = 0.08f32 + f32::from(c.skill.as_ref().map_or(0, |s| s.level)) * 0.04f32;
    let Ok(x) = w.actor(a) else { return };
    let cspd_add = cast_i32_f32(f32::from(x.status.cspd) * spd);
    let avo_add = cast_i32_f32(f32::from(x.status.avoid_ranged) * avo);
    let ranged = [
        ItemType::BOW,
        ItemType::GUN,
        ItemType::DUALGUN,
        ItemType::EXGUN,
    ];
    if w.pc(a).is_ok() && is_equipment_right(w, a, &ranged) {
        delaycancel *= 0.7f32;
    }
    c.set_var("SpeedEnchant_savo", avo_add);
    c.set_var("SpeedEnchant_aspd", cast_i32_f32(delaycancel * 1000.0f32));
    c.set_var("SpeedEnchant_cspd", cspd_add);
    c.set_var("SpeedEnchant_magre", cast_i32_f32(avo * 100.0f32));
    c.set_var("SpeedEnchant_aspd_f32", delaycancel.to_bits().cast_signed());
    c.set_var("SpeedEnchant_magre_f32", avo.to_bits().cast_signed());
    add(w, a, |s| &mut s.avoid_ranged_skill, avo_add);
    if let Ok(x) = w.actor_mut(a) {
        x.status.magic_reduce_rate += avo;
        x.status.aspd_skill_perc += delaycancel;
        x.status.speedenchantcspdbonus = cast_i16(cspd_add);
    }
    flag(w, a, BuffFlag::AttackSpeedUp, true);
    flag(w, a, BuffFlag::CastSpeedUp, true);
    bc(w, a, true);
}

/// Takes back exactly the stored values, clears the cast-speed bonus and both flags, then the buff-change broadcast.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(
        w,
        a,
        |s| &mut s.avoid_ranged_skill,
        c.var("SpeedEnchant_savo").wrapping_neg(),
    );
    let (aspd, magre) = (
        f32::from_bits(c.var("SpeedEnchant_aspd_f32").cast_unsigned()),
        f32::from_bits(c.var("SpeedEnchant_magre_f32").cast_unsigned()),
    );
    if let Ok(x) = w.actor_mut(a) {
        x.status.aspd_skill_perc -= aspd;
        x.status.speedenchantcspdbonus = 0;
        x.status.magic_reduce_rate -= magre;
    }
    flag(w, a, BuffFlag::AttackSpeedUp, false);
    flag(w, a, BuffFlag::CastSpeedUp, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use super::super::soul_of_fire::t::*;

    /// lv 3 on the PC (cspd 200, avoid_ranged 100, no bow): cspd bonus 200 * (0.08 + 0.12) truncated = 39
    /// (f32 0.19999999), avoid +16, aspd_skill_perc +0.625, magic_reduce_rate +0.16 for 60 s; all reverted; no draw.
    #[tokio::test(start_paused = true)]
    async fn speed_enchant_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.cspd, a.status.avoid_ranged) = (200, 100);
        }
        assert_eq!(cast(&mut fx, 3294, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [apply("SpeedEnchant", pc, 60_000)]);
        let s = status(&fx, pc);
        assert_eq!(
            (
                s.speedenchantcspdbonus,
                s.aspd_skill_perc,
                s.magic_reduce_rate
            ),
            (39, 0.625, 0.16)
        );
        fx.t.advance(60_001).await;
        let s = status(&fx, pc);
        assert_eq!(
            (
                s.speedenchantcspdbonus,
                s.aspd_skill_perc,
                s.magic_reduce_rate
            ),
            (0, 0.0, 0.0)
        );
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3294 lv3");
    }

    /// The bow/gun lv 3 value 0.4375 is subtracted exactly, not as the per-mille 0.437 (no drift).
    #[test]
    fn speed_enchant_float_drift_fixed() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut c = lumeris_skill::kit::default_buff(
            Some(sk(3294, 3)),
            "SpeedEnchant",
            60000,
            60000,
            Default::default(),
        )
        .core;
        if let Ok(x) = fx.t.w.actor_mut(pc) {
            x.status.aspd_skill_perc = 0.0;
        }
        fx.t.step(|w| {
            super::start(w, pc, &mut c);
            // simulate the bow factor through the stored exact value
            c.set_var("SpeedEnchant_aspd_f32", (0.4375f32).to_bits().cast_signed());
            if let Ok(x) = w.actor_mut(pc) {
                x.status.aspd_skill_perc = 0.4375;
            }
            super::end(w, pc, &mut c);
        });
        assert_eq!(status(&fx, pc).aspd_skill_perc, 0.0);
    }

    #[test]
    fn speed_enchant_try_cast_pc_only() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_cast(&mut fx, 3294, 1, pc, mob), -14);
        assert_eq!(try_cast(&mut fx, 3294, 1, pc, pc), 0);
    }
}
