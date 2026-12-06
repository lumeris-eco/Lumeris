//! STR_VIT_AGI_UP: 30 s of STR +8, VIT +10, AGI +15.
//! Holds the body shared with MAG_INT_DEX_UP (9227).
//! Registered ids: 9226.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const KEYS: [(&str, var_stat::Field); 3] =
    [("STR_VIT_AGI_UP_STR", |s| &mut s.str_skill), ("STR_VIT_AGI_UP_VIT", |s| &mut s.vit_skill), ("STR_VIT_AGI_UP_AGI", |s| &mut s.agi_skill)];
const FLAGS: [BuffFlag; 3] = [BuffFlag::STRUp, BuffFlag::AGIUp, BuffFlag::VITUp];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `STR_VIT_AGI_UP` to `d` for 30000 ms, always at level 5. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    stat_buff(w, d, arg, "STR_VIT_AGI_UP", start, end);
}

/// STR +8, VIT +10, AGI +15 (the level 5 values), plus the three up flags.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let [s, v, g] = KEYS;
    var_stat::start(w, a, c, &[(s.0, s.1, 8), (v.0, v.1, 10), (g.0, g.1, 15)]);
    flags(w, a, &FLAGS, true);
}

/// Removes the three stat bonuses and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &KEYS);
    flags(w, a, &FLAGS, false);
}

/// The shared `proc`: applies buff `name` to `d` for 30000 ms (the level 5 lifetime).
pub(crate) fn stat_buff(w: &mut World, d: ActorKey, arg: &SkillArg, name: &str, start: BehFn, end: BehFn) {
    additions::apply(w, d, default_buff(arg.skill.clone(), name, 30000, 30000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
}

/// Sets or clears the given `BuffFlag`s, then broadcasts BUFF_CHANGE.
pub(crate) fn flags(w: &mut World, a: ActorKey, list: &[BuffFlag], on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        for &f in list {
            x.buff.set(f, on);
        }
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[tokio::test(start_paused = true)]
    async fn str_vit_agi_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9226).expect("9226 registered");
        let mob = fx.mob;
        assert_eq!(fx.cast(e, fx.pc, mob, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "STR_VIT_AGI_UP".into(), target: mob, life: 30000 }]);
        assert!(fx.rng_args().is_empty());
        let get = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.str_skill, a.status.vit_skill, a.status.agi_skill, a.buff.test(BuffFlag::VITUp)));
        assert_eq!(get(&fx), Ok((8, 10, 15, true)));
        fx.t.advance(30_001).await;
        assert_eq!(get(&fx), Ok((0, 0, 0, false)));
        fx.check_clean("9226");
    }
}
