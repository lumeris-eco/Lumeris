//! Possession skill: lends a share of the caster's attack and magic attack to the possessed host.
//! Registered ids: 4026.

use lumeris_map_core::combat::additions::{self, AdditionCore, Class, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::bc;

const FIELDS: [(&str, var_stat::Field); 8] = [
    ("ATPJoint_max_atk1", |s| &mut s.max_atk1_skill),
    ("ATPJoint_max_atk2", |s| &mut s.max_atk2_skill),
    ("ATPJoint_max_atk3", |s| &mut s.max_atk3_skill),
    ("ATPJoint_min_atk1", |s| &mut s.min_atk1_skill),
    ("ATPJoint_min_atk2", |s| &mut s.min_atk2_skill),
    ("ATPJoint_min_atk3", |s| &mut s.min_atk3_skill),
    ("ATPJoint_min_matk", |s| &mut s.min_matk_skill),
    ("ATPJoint_max_matk", |s| &mut s.max_matk_skill),
];

/// Not possessing → -23; the host already has `"ATPJoint"` → -24.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.pc(s).map_or(0, |p| p.possession_target) == 0 {
        return -23;
    }
    let h = get_possessed_actor(w, s);
    if additions::has(w, h, "ATPJoint") { -24 } else { 0 }
}

/// Puts the `15000+5000*lv` ms "ATPJoint" buff (class `PJointBuff`) on the host. RNG: none.
// a non-PC caster has no possession host and buffs itself
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 15000 + 5000 * i32::from(lv);
    let h = get_possessed_actor(w, s);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    let mut b = default_buff(arg.skill.clone(), "ATPJoint", life, life, beh);
    b.class = Class::Custom("PJointBuff");
    b.core.s_actor = Some(s);
    additions::apply(w, h, b);
}

/// Adds `k = 0.15+0.05*lv` of the **caster's** `max_atk_bs`,
/// `min_atk_bs`, `min_matk`, `max_matk` (totals for matk) onto the host's `_skill` fields.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let k = 0.15f32 + f32::from(lv(c)) * 0.05f32;
    let src = c.s_actor.and_then(|s| w.resolve(s)).map(|x| {
        let st = &x.actor.status;
        let f = |v: u16| cast_i32_f32(f32::from(v) * k);
        (f(st.max_atk_bs), f(st.min_atk_bs), f(st.min_matk), f(st.max_matk))
    });
    let (mx, mn, mmin, mmax) = src.unwrap_or_default();
    let vals = [mx, mx, mx, mn, mn, mn, mmin, mmax];
    let list: Vec<_> = FIELDS.iter().zip(vals).map(|(&(n, f), v)| (n, f, v)).collect();
    var_stat::start(w, a, c, &list);
    bc(w, a);
}

/// Removes the added values.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// A non-possessing caster buffs itself (lv 1: k 0.2 of max_atk_bs 100 → +20, of max_matk 50 → +10).
    #[tokio::test(start_paused = true)]
    async fn atp_joint_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        {
            let st = &mut fx.t.w.actor_mut(pc).expect("pc").status;
            (st.max_atk_bs, st.max_matk) = (100, 50);
        }
        proc_only(&mut fx, 4026, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ATPJoint".into(), target: pc, life: 20000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!((st(&fx, pc).max_atk3_skill, st(&fx, pc).max_matk_skill), (20, 10));
        fx.t.advance(20_001).await;
        assert_eq!((st(&fx, pc).max_atk3_skill, st(&fx, pc).max_matk_skill), (0, 0));
    }

    #[test]
    fn atp_joint_try_cast_not_possessing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 4026, pc, pc, 1).0, -23);
    }
}
