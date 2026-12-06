//! Invisible (Sorcerer): makes the caster's party members nearby transparent for 30 s.
//! Registered ids: 3097, 9103, 9114, 9128, 9197.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::content::enshu::{are_faction_allies, is_player_in_match};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC within 100 of the caster (itself included) that is an ally (faction ally in an Enshu match, else the
/// same non-zero party), alive and not possessing gets the "Invisible" buff for 30000 ms; outside a match a
/// party-less caster buffs itself. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // only a PC caster does anything; any other caster does nothing
    let Ok(spc) = w.pc(s) else { return };
    let (sid, sparty) = (spc.actor_id, spc.party_id);
    let affected = area::area(w, s, 100, true);
    let in_match = is_player_in_match(w, s);
    for act in affected {
        let Ok(apc) = w.pc(act) else { continue };
        let (aid, aparty) = (apc.actor_id, apc.party_id);
        let ally = if in_match {
            are_faction_allies(w, s, act)
        } else {
            matches!((aparty, sparty), (Some(x), Some(y)) if x == y && x.0 != 0)
        };
        let usable = !apc.buff.test(BuffFlag::Dead) && apc.possession_target == 0;
        if (ally && usable) || (!in_match && sparty.is_none() && aid == sid) {
            let b = default_buff(arg.skill.clone(), "Invisible", 30000, 30000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
            additions::apply(w, act, b);
        }
    }
}

/// Sets `Transparent`, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Transparent, true);
    bc(w, a);
}

/// Clears `Transparent`, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Transparent, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// A party-less PC outside a match: only itself, 30000 ms, Transparent on and off again.
    #[tokio::test(start_paused = true)]
    async fn invisible_solo_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (_, other) = fx.t.add_pc(FIXTURE_MAP, 10050, 10050);
        assert_eq!(cast(&mut fx, 3097, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply("Invisible", pc, 30000)]);
        assert!(fx.rng_args().is_empty());
        assert!(flag(&fx, pc, BuffFlag::Transparent));
        assert!(!flag(&fx, other, BuffFlag::Transparent));
        fx.t.advance(30_001).await;
        assert!(!flag(&fx, pc, BuffFlag::Transparent));
        fx.check_clean("3097");
    }

    /// Party members in range are buffed (both PCs share party 7).
    #[test]
    fn invisible_party_members() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let (_, other) = fx.t.add_pc(FIXTURE_MAP, 10050, 10050);
        for k in [pc, other] {
            if let Ok(p) = fx.t.w.pc_mut(k) {
                p.party_id = Some(lumeris_db::ids::PartyId(7));
            }
        }
        cast(&mut fx, 3097, pc, pc, 1);
        let tr = fx.trace();
        assert!(tr.contains(&apply("Invisible", pc, 30000)));
        assert!(tr.contains(&apply("Invisible", other, 30000)));
    }

    /// A non-PC caster does nothing.
    #[test]
    fn invisible_non_pc_caster_does_nothing() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        proc_only(&mut fx, 3097, mob, mob, 1);
        assert!(fx.trace().is_empty());
    }
}
