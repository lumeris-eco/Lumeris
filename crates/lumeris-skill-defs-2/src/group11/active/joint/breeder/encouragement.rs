//! Breeder skill 2447: Encouragement, an attack buff on the target.
//! Registered ids: 2447.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the default buff "Encouragement" on `d` for 60000 ms; no BUFF_CHANGE is sent.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "Encouragement", 60000, 60000, beh));
}

/// max_atk1..3 +12, min_atk1..3 +6.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::start(
        w,
        a,
        c,
        &[
            ("Encouragement_max_atk1", |s| &mut s.max_atk1_skill, 12),
            ("Encouragement_max_atk2", |s| &mut s.max_atk2_skill, 12),
            ("Encouragement_max_atk3", |s| &mut s.max_atk3_skill, 12),
            ("Encouragement_min_atk1", |s| &mut s.min_atk1_skill, 6),
            ("Encouragement_min_atk2", |s| &mut s.min_atk2_skill, 6),
            ("Encouragement_min_atk3", |s| &mut s.min_atk3_skill, 6),
        ],
    );
}

/// Reverts all six attack bonuses.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(
        w,
        a,
        c,
        &[
            ("Encouragement_max_atk1", |s| &mut s.max_atk1_skill),
            ("Encouragement_max_atk2", |s| &mut s.max_atk2_skill),
            ("Encouragement_max_atk3", |s| &mut s.max_atk3_skill),
            ("Encouragement_min_atk1", |s| &mut s.min_atk1_skill),
            ("Encouragement_min_atk2", |s| &mut s.min_atk2_skill),
            ("Encouragement_min_atk3", |s| &mut s.min_atk3_skill),
        ],
    );
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn encouragement_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2447, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Encouragement".into(), target: pc, life: 60000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.max_atk1_skill, a.status.min_atk3_skill));
        assert_eq!(st(&fx), Ok((12, 6)));
        fx.t.advance(60_001).await;
        assert_eq!(st(&fx), Ok((0, 0)));
    }
}
