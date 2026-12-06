//! Adobanna Subiritei: raises minimum matk toward maximum matk on one target.
//! Registered ids: 3419.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use super::force_master::{bc, flag, self_effect};

const RATES: [f32; 4] = [0.0, 0.7, 0.8, 0.9];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies "AdobannaSubiritei" to `d` for `100000 * lv` ms; on a self-cast, effect 4354 shows on the caster. No
/// random draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    let life = 100_000 * i32::from(lv);
    additions::apply(w, d, default_buff(arg.skill.clone(), "AdobannaSubiritei", life, life, beh));
    self_effect(w, s, d, 4354);
}

/// `min_matk_skill += (max_matk - min_matk) * RATES[lv]` (truncated to i32, floored at 0), kept in a variable; sets
/// AdvanceAbility3RD.
// A level of 4 or more uses the lv 3 rate (the top level in the skill data), so start and end always pair up.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let rate = RATES[lv_index(c).min(RATES.len() - 1)];
    let Some((max, min)) = w.resolve(a).map(|x| (x.actor.status.max_matk, x.actor.status.min_matk)) else { return };
    let v = cast_i32_f32((i32::from(max) - i32::from(min)) as f32 * rate).max(0);
    c.set_var("AdobannaSubiritei", v);
    add(w, a, |s| &mut s.min_matk_skill, v);
    flag(w, a, BuffFlag::AdvanceAbility3RD, true);
    bc(w, a, true);
}

/// Takes the stored bonus back off `min_matk_skill` and clears AdvanceAbility3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.min_matk_skill, c.var("AdobannaSubiritei").wrapping_neg());
    flag(w, a, BuffFlag::AdvanceAbility3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::skill::Skill;
    use lumeris_map_core::combat::additions::BaseKind;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 2 self-cast: 200 s buff on the caster with the flag; no draw.
    #[test]
    fn adobanna_subiritei_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3419, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AdobannaSubiritei".into(), target: pc, life: 200_000 }]);
        assert!(fx.rng_args().is_empty());
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::AdvanceAbility3RD)));
        fx.check_clean("3419");
    }

    fn start_on_mob(fx: &mut SkillFixture, level: u8, max: u16, min: u16) -> i32 {
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.status.max_matk, a.status.min_matk) = (max, min);
        }
        let mut c =
            AdditionCore::new("AdobannaSubiritei", BaseKind::Buff, Some(Skill { level, ..Default::default() }), 1, 1);
        start(fx.w(), mob, &mut c);
        c.var("AdobannaSubiritei")
    }

    /// 100 * 0.8 truncates to 80; a negative spread floors at 0.
    #[test]
    fn adobanna_subiritei_values() {
        let mut fx = SkillFixture::new();
        assert_eq!(start_on_mob(&mut fx, 2, 300, 200), 80);
        let mut fx = SkillFixture::new();
        assert_eq!(start_on_mob(&mut fx, 1, 100, 200), 0);
    }

    /// lv 4 uses the lv 3 rate.
    #[test]
    fn adobanna_subiritei_lv4_is_clamped() {
        let mut fx = SkillFixture::new();
        assert_eq!(start_on_mob(&mut fx, 4, 300, 200), 90);
    }
}
