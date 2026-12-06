//! DivineProtection: a party stat buff whose stats depend on each member's job.
//! Registered ids: 3410.

use lumeris_db::global::PcJob;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use crate::group04::partner::partner_support_skills::common::party_members;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The caster's party PCs within 2000 (caster included), or the caster alone without a party, become the
/// affected list; each without "StyleChange" gets the `DivineProtection` buff for
/// {0,60000,75000,90000,105000,120000}[lv] ms with job-dependent stats. RNG: none.
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let around = area::area(w, s, 2000, true);
    let list = party_members(w, s, &around).unwrap_or_else(|| vec![s]);
    arg.affected_actors.clone_from(&list);
    arg.init();
    // intentional: a level past the table ends the skill here
    let Some(&life) = [0, 60000, 75000, 90000, 105000, 120000].get(usize::from(lv)) else { return };
    for act in list {
        if additions::has(w, act, "StyleChange") {
            continue;
        }
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, act, default_buff(arg.skill.clone(), "DivineProtection", life, life, beh));
    }
}

fn stats(w: &mut World, a: ActorKey, c: &AdditionCore, sign: i16) {
    // the bonus is indexed by the buff's own skill level; a missing skill or a level past the table adds nothing
    let Some(&add) = c.skill.as_ref().and_then(|k| [0i16, 1, 2, 3, 5, 8].get(usize::from(k.level))) else { return };
    let v = add * sign;
    if let Ok(pc) = w.pc_mut(a) {
        let (job, basic) = (pc.job, pc.job_basic());
        let st = &mut pc.status;
        let add = |f: &mut i16| *f = f.wrapping_add(v);
        if job == PcJob::JOKER {
            add(&mut st.str_skill);
            add(&mut st.vit_skill);
            add(&mut st.dex_skill);
            add(&mut st.mag_skill);
            add(&mut st.int_skill);
        } else if [PcJob::SWORDMAN, PcJob::FENCER, PcJob::SCOUT, PcJob::ARCHER].contains(&basic) {
            add(&mut st.str_skill);
            add(&mut st.vit_skill);
        } else if [PcJob::WIZARD, PcJob::SHAMAN, PcJob::VATES, PcJob::WARLOCK].contains(&basic) {
            add(&mut st.mag_skill);
            add(&mut st.int_skill);
        } else if [PcJob::TATARABE, PcJob::FARMASIST, PcJob::RANGER, PcJob::MERCHANT].contains(&basic) {
            add(&mut st.str_skill);
            add(&mut st.mag_skill);
        }
    }
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// Adds the job-dependent stat bonus.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    stats(w, a, c, 1);
}

/// Takes the bonus back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    stats(w, a, c, -1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    /// No party: the caster alone; a JOKER at lv 4 gets +5 STR/VIT/DEX/MAG/INT for 105 s, reverted after.
    #[tokio::test(start_paused = true)]
    async fn divine_protection_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.w.pc_mut(pc).unwrap().job = PcJob::JOKER;
        fx.script([]);
        let (_, arg) = fcast!(fx, 3410, pc, pc, 4);
        assert!(fx.rng_args().is_empty());
        assert_eq!(arg.affected_actors, [pc]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DivineProtection".into(), target: pc, life: 105000 }]);
        let st = &fx.t.w.actor(pc).unwrap().status;
        assert_eq!((st.str_skill, st.vit_skill, st.dex_skill, st.mag_skill, st.int_skill), (5, 5, 5, 5, 5));
        fx.t.advance(105_001).await;
        assert_eq!(fx.t.w.actor(pc).unwrap().status.str_skill, 0);
    }

    /// A non-PC caster: nothing happens.
    #[test]
    fn divine_protection_non_pc() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 3410, partner, partner, 1);
        assert!(fx.trace().is_empty());
    }
}
