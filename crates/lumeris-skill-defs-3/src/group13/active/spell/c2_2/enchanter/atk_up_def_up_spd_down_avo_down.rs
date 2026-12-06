//! A 30 s buff on a PC that raises minimum ATK/MATK and DEF/MDEF.
//! Registered ids: 3295.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const NAME: &str = "AtkUp_DefUp_SpdDown_AvoDown";
const FIELDS: [(&str, var_stat::Field); 6] = [
    ("AtkUp_DefUp_SpdDown_AvoDown_min_atk1", |s| &mut s.min_atk1_skill),
    ("AtkUp_DefUp_SpdDown_AvoDown_min_atk2", |s| &mut s.min_atk2_skill),
    ("AtkUp_DefUp_SpdDown_AvoDown_min_atk3", |s| &mut s.min_atk3_skill),
    ("AtkUp_DefUp_SpdDown_AvoDown_min_matk", |s| &mut s.min_matk_skill),
    ("AtkUp_DefUp_SpdDown_AvoDown_def", |s| &mut s.def_skill),
    ("AtkUp_DefUp_SpdDown_AvoDown_mdef", |s| &mut s.mdef_skill),
];

/// -14 unless `d` is a PC.
// a missing or gone target is also -14
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.and_then(|d| w.resolve(d)).is_some_and(|a| a.actor.actor_type() == ActorType::Pc) { 0 } else { -14 }
}

/// Gives `d` the `NAME` buff for 30000 ms. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), NAME, 30000, 30000, beh));
}

/// min_atk1-3 and min_matk `+= bs * (0.12 + 0.03 * lv)`, def/mdef `+= bs * (0.21 + 0.01 * lv)`, all in f32 and
/// truncated to i32; sets `DefUp` and `MagicDefUp`, then the buff-change broadcast.
// intentional: no SPD or AVO change despite the name
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |k| k.level));
    let Ok(x) = w.actor(a) else { return };
    let s = &x.status;
    let atk = |b: u16| cast_i32_f32(f32::from(b) * (0.12f32 + 0.03f32 * lv));
    let def = |b: u16| cast_i32_f32(f32::from(b) * (0.21f32 + 0.01f32 * lv));
    let v = [atk(s.min_atk_bs), atk(s.min_atk_bs), atk(s.min_atk_bs), atk(s.min_matk_bs), def(s.def_bs), def(s.mdef_bs)];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
    set_flag(w, a, BuffFlag::DefUp, true);
    set_flag(w, a, BuffFlag::MagicDefUp, true);
    bc(w, a);
}

/// Removes the bonuses and both flags, then the buff-change broadcast.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flag(w, a, BuffFlag::DefUp, false);
    set_flag(w, a, BuffFlag::MagicDefUp, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1 on the PC: 30000 ms; min_atk_bs 100 → +14 (100 * 0.15 is 14.999999 in f32), def_bs 100 → +22.
    #[tokio::test(start_paused = true)]
    async fn atk_up_def_up_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.min_atk_bs, a.status.def_bs) = (100, 100);
        }
        assert_eq!(cast(&mut fx, 3295, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply(NAME, pc, 30000)]);
        assert_eq!(additions::variable(&fx.t.w, pc, NAME, "AtkUp_DefUp_SpdDown_AvoDown_min_atk2"), Some(14));
        assert_eq!(additions::variable(&fx.t.w, pc, NAME, "AtkUp_DefUp_SpdDown_AvoDown_def"), Some(22));
        assert!(flag(&fx, pc, BuffFlag::MagicDefUp));
        fx.t.advance(30_001).await;
        assert!(!flag(&fx, pc, BuffFlag::MagicDefUp));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3295");
    }

    /// A non-PC target, or none, is -14.
    #[test]
    fn atk_up_def_up_try_cast() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3295, pc, mob, 1).0, -14);
        let mut a = arg(&fx, 3295, 1, pc, pc);
        assert_eq!(try_cast(&mut fx.t.w, pc, None, &mut a), -14);
    }
}
