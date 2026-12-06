//! JokerDelay: a party attack-speed buff.
//! Registered ids: 2494.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::{bc, party_members, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `arg.d_actor = 0`; the party PCs within 300 (caster included), or the caster alone, get the `JokerDelay`
/// buff for 180000 ms (+0.2 * lv attack-speed rate); the caster's own buff goes on its possession host.
/// RNG: none.
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    if w.pc(s).is_err() {
        return;
    }
    let around = area::area(w, s, 300, true);
    let list = party_members(w, s, &around).unwrap_or_else(|| vec![s]);
    for act in list {
        let t = if act.id == s.id { get_possessed_actor(w, s) } else { act };
        let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(valid), ..Default::default() };
        additions::apply(w, t, default_buff(arg.skill.clone(), "JokerDelay", 180000, 180000, beh));
    }
}

/// Validity check: always 0 (valid).
fn valid(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) -> i32 {
    0
}

fn rate(c: &AdditionCore) -> f32 {
    0.2f32 * f32::from(c.skill.as_ref().map_or(0, |k| k.level))
}

/// Adds the attack-speed rate, sets `JSpeed3RD` and broadcasts.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let r = rate(c);
    if let Ok(x) = w.actor_mut(a) {
        x.status.aspd_skill_perc += r;
    }
    set_flag(w, a, BuffFlag::JSpeed3RD, true);
    bc(w, a, true);
}

/// Takes the rate back off, or resets it to 1.0 when it is not above `1.0 + rate`; clears `JSpeed3RD` and
/// broadcasts.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let r = rate(c);
    if let Ok(x) = w.actor_mut(a) {
        let p = &mut x.status.aspd_skill_perc;
        if *p > r + 1.0 {
            *p -= r;
        } else {
            *p = 1.0;
        }
    }
    set_flag(w, a, BuffFlag::JSpeed3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{cast, flag};

    /// No party: the caster gets +0.2*3 aspd rate; the end resets it to 1 (0.6 is not above 1.6).
    #[tokio::test(start_paused = true)]
    async fn joker_delay_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        let (_, arg) = cast(&mut fx, 2494, pc, mob, 3);
        assert!(fx.rng_args().is_empty());
        assert_eq!(arg.d_actor, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "JokerDelay".into(), target: pc, life: 180000 }]);
        assert!((fx.t.w.actor(pc).unwrap().status.aspd_skill_perc - 0.6).abs() < 1e-6);
        assert!(flag(&fx.t.w, pc, BuffFlag::JSpeed3RD));
        fx.t.advance(180_001).await;
        assert_eq!(fx.t.w.actor(pc).unwrap().status.aspd_skill_perc, 1.0);
    }

    /// A non-PC caster: nothing happens.
    #[test]
    fn joker_delay_non_pc() {
        let mut fx = SkillFixture::new();
        let (pa, mob) = (fx.partner, fx.mob);
        fx.script([]);
        cast(&mut fx, 2494, pa, mob, 1);
        assert!(fx.trace().is_empty());
    }
}
