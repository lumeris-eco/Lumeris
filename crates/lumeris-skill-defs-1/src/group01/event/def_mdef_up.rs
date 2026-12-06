//! Event skills 9143-9148: defence and magic defence up.
//! Registered ids: 9143, 9144, 9145, 9146, 9147, 9148.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "DefMdefUp" buff on `d` for `1000 * level` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 1000 * i32::from(lv);
    additions::apply(w, d, default_buff(arg.skill.clone(), "DefMdefUp", life, life, FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
}

/// def_add +10, mdef_add +10.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::start(w, a, c, &[("DefMdefUp_def_add", |s| &mut s.def_add_skill, 10), ("DefMdefUp_mdef_add", |s| &mut s.mdef_add_skill, 10)]);
}

/// Takes the bonuses back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &[("DefMdefUp_def_add", |s| &mut s.def_add_skill), ("DefMdefUp_mdef_add", |s| &mut s.mdef_add_skill)]);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[tokio::test(start_paused = true)]
    async fn def_mdef_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9143).expect("9143 registered");
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(e, pc, mob, 3), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DefMdefUp".into(), target: mob, life: 3000 }]);
        assert!(fx.rng_args().is_empty());
        let get = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.def_add_skill, a.status.mdef_add_skill));
        assert_eq!(get(&fx), Ok((10, 10)));
        fx.t.advance(3001).await;
        assert_eq!(get(&fx), Ok((0, 0)));
        fx.check_clean("DefMdefUp");
    }
}
