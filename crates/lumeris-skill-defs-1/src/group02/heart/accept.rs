//! H.E.ART skill 10100: accept, which joins another PC's orb session as a supporter.
//! Registered ids: 10100.

use lumeris_db::global::ActorType;
use lumeris_map_core::quest::quest::now;
use lumeris_skill::prelude::*;

fn is_pc(w: &World, d: ActorKey) -> bool {
    w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Pc)
}

/// Heart gauge packet 0x1D51: `[actor_id u32][orb_level u8]`.
fn heart_gauge(actor_id: u32, orb_level: u8) -> Vec<u8> {
    let mut p = vec![0x1D, 0x51];
    p.extend_from_slice(&actor_id.to_be_bytes());
    p.push(orb_level);
    p
}

/// -1 unless `d` is a PC with an open (unexpired) H.E.ART session.
// security: the charging PC cannot accept its own session (that would be a solo orb); the supporter must be
// someone else
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let Some(d) = d.filter(|&d| d != s && is_pc(w, d)) else { return -1 };
    if w.heart_get(d, now()).is_none() {
        return -1;
    }
    0
}

/// The supporter joins `d`'s session; the new orb level goes to the charging PC's own client (0x1D51). No EP, no
/// RNG.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    // security: no self-accept (see try_cast)
    if d == s || !is_pc(w, d) {
        return;
    }
    let level = w.heart_accept(d, s, now());
    if level < 0 {
        return;
    }
    let Ok(id) = w.actor(d).map(|a| a.actor_id.0) else { return };
    if let Some(sid) = w.session_of(d) {
        // the orb level is sent as its low byte
        w.send(sid, heart_gauge(id, level.to_le_bytes()[0]));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::op;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{run, try_};

    #[test]
    fn accept_gauge_bytes() {
        assert_eq!(heart_gauge(0x0102_0304, 2), [0x1D, 0x51, 1, 2, 3, 4, 2]);
    }

    /// `try_cast`: a mob target → -1; no target → -1; the caster itself → -1.
    #[test]
    fn accept_try_cast_rejects() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 10100, pc, Some(mob), 1), -1);
        assert_eq!(try_(&mut fx, 10100, pc, None, 1), -1);
        assert_eq!(try_(&mut fx, 10100, pc, Some(pc), 1), -1);
    }

    /// A second PC accepts the fixture PC's open session: `try_cast` 0, orb level 1, 0x1D51 to the charging PC only.
    #[test]
    fn accept_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (sid2, helper) = fx.t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, 10050, 10250);
        let now = now();
        fx.t.w.heart_open(pc, 10101, 5000, now);
        assert_eq!(try_(&mut fx, 10100, helper, Some(pc), 1), 0);
        fx.t.sent(fx.sid);
        fx.t.sent(sid2);
        run(&mut fx, 10100, helper, pc, 1);
        let id = fx.t.w.actor(pc).map(|a| a.actor_id.0).unwrap_or_default();
        assert_eq!(fx.t.sent(fx.sid).into_iter().filter(|p| op(p) == 0x1D51).collect::<Vec<_>>(), [heart_gauge(id, 1)]);
        assert!(fx.t.sent(sid2).iter().all(|p| op(p) != 0x1D51));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("10100");
    }

    /// security: the charging PC cannot accept its own session, so it never gets a solo orb.
    #[test]
    fn accept_self_rejected() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        fx.t.w.heart_open(pc, 10101, 5000, now());
        assert_eq!(try_(&mut fx, 10100, pc, Some(pc), 1), -1);
        run(&mut fx, 10100, pc, pc, 1);
        assert_eq!(fx.t.w.heart_get(pc, now()).map(|s| s.level), Some(0), "the self Proc added no orb");
    }
}
