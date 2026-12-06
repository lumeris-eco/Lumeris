//! Marionette skill 5513: lowers the target's attack and magic attack by 10 %.
//! Registered ids: 5513.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

type Read = fn(&lumeris_db::status::Status) -> u16;

const FIELDS: [(&str, Field, Read); 8] = [
    ("MBokeboke_max_atk1", |s| &mut s.max_atk1_skill, |s| s.max_atk1),
    ("MBokeboke_max_atk2", |s| &mut s.max_atk2_skill, |s| s.max_atk2),
    ("MBokeboke_max_atk3", |s| &mut s.max_atk3_skill, |s| s.max_atk3),
    ("MBokeboke_min_atk1", |s| &mut s.min_atk1_skill, |s| s.min_atk1),
    ("MBokeboke_min_atk2", |s| &mut s.min_atk2_skill, |s| s.min_atk2),
    ("MBokeboke_min_atk3", |s| &mut s.min_atk3_skill, |s| s.min_atk3),
    ("MBokeboke_max_matk", |s| &mut s.max_matk_skill, |s| s.max_matk),
    ("MBokeboke_min_matk", |s| &mut s.min_matk_skill, |s| s.min_matk),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the buff "MBokeboke" on `d` for `1000 * level` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 1000 * i32::from(lv);
    let b = default_buff(arg.skill.clone(), "MBokeboke", life, life, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Each of the 8 stats gets a skill bonus of minus a tenth of the stat, truncated to i32.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(st) = w.actor(a).map(|x| x.status.clone()) else { return };
    let list: Vec<_> = FIELDS.iter().map(|&(k, f, r)| (k, f, -cast_i32_f32(f32::from(r(&st)) * 0.1f32))).collect();
    var_stat::start(w, a, c, &list);
}

/// Reverts the 8 deltas. Nothing else is read here, so the status packet after the end goes out and a reapply
/// works.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let list: Vec<(&str, Field)> = FIELDS.iter().map(|&(k, f, _)| (k, f)).collect();
    var_stat::end(w, a, c, &list);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{run, st};

    /// Lv 2 on the mob with max_atk1 155, min_matk 9: `-(15.5 as i32)` = -15, `-(0.9 as i32)` = 0; 2000 ms; the end
    /// restores.
    #[tokio::test(start_paused = true)]
    async fn m_bokeboke_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk1 = 155;
            a.status.min_matk = 9;
            a.status.max_matk = 100;
        }
        run(&mut fx, 5513, pc, mob, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MBokeboke".into(), target: mob, life: 2000 }]);
        let s = st(&fx, mob);
        assert_eq!((s.max_atk1_skill, s.min_matk_skill, s.max_matk_skill), (-15, 0, -10));
        fx.t.advance(2001).await;
        let s = st(&fx, mob);
        assert_eq!((s.max_atk1_skill, s.max_matk_skill), (0, 0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("5513");
    }

    /// A reapply ends the old buff and starts the new one.
    #[test]
    fn m_bokeboke_reapply_works() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk1 = 100;
        }
        run(&mut fx, 5513, pc, mob, 1);
        run(&mut fx, 5513, pc, mob, 1);
        assert!(additions::has(&fx.t.w, mob, "MBokeboke"));
        assert_eq!(st(&fx, mob).max_atk1_skill, -10);
    }
}
