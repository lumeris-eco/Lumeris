//! Solid Aura (Sorcerer): a barrier that blocks a number of hits.
//! Registered ids: 3254, 7707, 7753.

use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_map_core::l10n::{fmt_net, strings};
use lumeris_map_core::social::chat::send_system_text;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Who casts the barrier: decides target, duration and blocked hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KyrieUser {
    Player,
    Mob,
    Boss,
}

const TIMES: [i32; 6] = [0, 5, 5, 6, 6, 7];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _user: KyrieUser) -> i32 {
    0
}

/// `Player`: `life = 7000 + 1000 * lv` on `d`; `Mob` 16000 and `Boss` 60000 on the caster; show-effect 5167 on a
/// self-cast, then the "MobKyrie" buff for `life` ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, user: KyrieUser) {
    let (life, d, on): (i32, ActorKey, BehFn) = match user {
        KyrieUser::Player => (7000 + 1000 * i32::from(lv), d, start_player),
        KyrieUser::Mob => (16000, s, start_mob),
        KyrieUser::Boss => (60000, s, start_boss),
    };
    if s == d {
        send_effect(w, d, 5167);
    }
    // intentional: in `Player` mode a level past the table ends the skill here, after the effect and before the buff
    if user == KyrieUser::Player && TIMES.get(usize::from(arg.skill.as_ref().map_or(0, |k| k.level))).is_none() {
        return;
    }
    let b = default_buff(arg.skill.clone(), "MobKyrie", life, life, FnBehavior { start: Some(on), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// `Player` mode: blocked hits by the skill level, a PC is told skill-status-enter.
fn start_player(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(c.skill.as_ref().map_or(0, |k| k.level));
    c.set_var("MobKyrie", TIMES.get(lv).copied().unwrap_or(0));
    status_text(w, a, c, strings().skill_status_enter);
}

/// `Mob` mode: 7 blocked hits.
fn start_mob(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("MobKyrie", 7);
}

/// `Boss` mode: 25 blocked hits.
fn start_boss(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("MobKyrie", 25);
}

/// A PC is told skill-status-leave (in every mode).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    status_text(w, a, c, strings().skill_status_leave);
}

fn status_text(w: &mut World, a: ActorKey, c: &AdditionCore, tpl: Option<&str>) {
    if w.pc(a).is_err() {
        return;
    }
    let name = c.skill.as_ref().map(|s| s.data.name.clone()).unwrap_or_default();
    let (Some(sid), Some(text)) = (w.session_of(a), tpl.and_then(|t| fmt_net(t, &[&name]))) else { return };
    send_system_text(w, sid, &text);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// Player lv 3 on the partner: 10000 ms, 6 blocked hits; no effect (not a self-cast).
    #[tokio::test(start_paused = true)]
    async fn solid_aura_player_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, partner) = (fx.pc, fx.partner);
        assert_eq!(cast(&mut fx, 3254, pc, partner, 3).0, 0);
        assert_eq!(fx.trace(), [apply("MobKyrie", partner, 10000)]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, partner, "MobKyrie", "MobKyrie"), Some(6));
        fx.t.advance(10_001).await;
        assert!(!additions::has(&fx.t.w, partner, "MobKyrie"));
        fx.check_clean("3254");
    }

    /// Mob mode (7753): always on the caster, 16000 ms, 7 hits, whatever the target.
    #[test]
    fn solid_aura_mob_mode_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 7753, mob, pc, 1);
        assert_eq!(fx.trace(), [apply("MobKyrie", mob, 16000)]);
        assert_eq!(additions::variable(&fx.t.w, mob, "MobKyrie", "MobKyrie"), Some(7));
    }

    /// 7707 is registered in `Player` mode.
    #[test]
    fn solid_aura_7707_is_player_mode() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 7707, mob, pc, 2);
        assert_eq!(fx.trace(), [apply("MobKyrie", pc, 9000)]);
        assert_eq!(additions::variable(&fx.t.w, pc, "MobKyrie", "MobKyrie"), Some(5));
    }
}
