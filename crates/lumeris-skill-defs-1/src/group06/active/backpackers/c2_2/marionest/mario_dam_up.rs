//! Marionest skill 133: Mario Dam Up, a passive stat bonus while a marionette is active.
//! Registered ids: 133.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::default_passive_skill};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 11] = [
    ("MarioDamUp_max_atk1", |s| &mut s.max_atk1_skill),
    ("MarioDamUp_max_atk2", |s| &mut s.max_atk2_skill),
    ("MarioDamUp_max_atk3", |s| &mut s.max_atk3_skill),
    ("MarioDamUp_min_atk1", |s| &mut s.min_atk1_skill),
    ("MarioDamUp_min_atk2", |s| &mut s.min_atk2_skill),
    ("MarioDamUp_min_atk3", |s| &mut s.min_atk3_skill),
    ("MarioDamUp_min_matk", |s| &mut s.min_matk_skill),
    ("MarioDamUp_def", |s| &mut s.def_skill),
    ("MarioDamUp_def_add", |s| &mut s.def_add_skill),
    ("MarioDamUp_mdef", |s| &mut s.mdef_skill),
    ("MarioDamUp_mdef_add", |s| &mut s.mdef_add_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the passive "MarioDamUp" on the caster, active only for a PC with a marionette. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let active = w.pc(s).is_ok_and(|p| p.marionette.is_some());
    let mut b = default_passive_skill(arg.skill.clone(), "MarioDamUp", active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, s, b);
}

/// Adds `x * (0.07 + 0.03 * level)`, truncated to i32, of the base ATK (max ×3, min ×3), `min_matk`, `def`, `def_add`,
/// `mdef`, `mdef_add`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let p = 0.07f32 + 0.03f32 * f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(st) = w.resolve(a).map(|m| m.actor.status.clone()) else { return };
    let f = |v: f32| cast_i32_f32(v * p);
    let (max, min) = (f(f32::from(st.max_atk_bs)), f(f32::from(st.min_atk_bs)));
    let v = [
        max,
        max,
        max,
        min,
        min,
        min,
        f(f32::from(st.min_matk)),
        f(f32::from(st.def)),
        f(f32::from(st.def_add)),
        f(f32::from(st.mdef)),
        f(f32::from(st.mdef_add)),
    ];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the added values back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_db::marionette::Marionette;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::cast_lv;

    fn get(fx: &SkillFixture) -> (i16, i16, i16, i16) {
        fx.t.w.actor(fx.pc).map(|a| (a.status.max_atk1_skill, a.status.min_atk3_skill, a.status.def_skill, a.status.mdef_add_skill)).unwrap_or_default()
    }

    /// lv 1 with a marionette: p 0.1 on atk_bs 100/50, def 30, mdef_add 20.
    #[test]
    fn mario_dam_up_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.marionette = Some(Marionette::default());
            (p.status.max_atk_bs, p.status.min_atk_bs, p.status.def, p.status.mdef_add) = (100, 50, 30, 20);
        }
        fx.script([]);
        assert_eq!(cast_lv(&mut fx, 133, pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MarioDamUp".into(), target: pc, life: 0 }]);
        assert_eq!(get(&fx), (10, 5, 3, 2));
        additions::remove(&mut fx.t.w, pc, "MarioDamUp");
        assert_eq!(get(&fx), (0, 0, 0, 0));
        fx.check_clean("133");
    }

    /// No marionette: the passive is held inactive, nothing changes.
    #[test]
    fn mario_dam_up_inactive() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.status.max_atk_bs = 100;
        }
        fx.script([]);
        cast_lv(&mut fx, 133, pc, pc, 1);
        assert!(additions::has(&fx.t.w, pc, "MarioDamUp"));
        assert_eq!(get(&fx), (0, 0, 0, 0));
    }
}
