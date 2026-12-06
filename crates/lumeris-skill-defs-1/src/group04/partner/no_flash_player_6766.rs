//! Partner skill 6766: no flash player, MP/SP recovery and a regeneration buff for the owner's party.
//! Registered ids: 6766.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::concrete::{mp_recovery, sp_recovery};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, is_partner, owner, party_members, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The owner's party PCs within 200 of the caster (or the partner and its owner without a party) become the
/// affected list; each gets `mp_recovery`/`sp_recovery(60000, 5000)` and `default_buff("NoFlashPlayer", 60000)`
/// (+15 HP/MP/SP regen). RNG: none.
// a caster that is not a partner, or a partner without an owner, does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(o) = owner(w, s).filter(|_| is_partner(w, s)) else { return };
    let around = area::area(w, s, 200, true);
    let list = party_members(w, o, &around).unwrap_or_else(|| vec![s, o]);
    arg.affected_actors.clone_from(&list);
    arg.init();
    for act in list {
        additions::apply(w, act, mp_recovery(arg.skill.clone(), 60000, 5000, false));
        additions::apply(w, act, sp_recovery(arg.skill.clone(), 60000, 5000, false));
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, act, default_buff(arg.skill.clone(), "NoFlashPlayer", 60000, 60000, beh));
    }
}

fn regen(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        st.mp_recover_skill = st.mp_recover_skill.wrapping_add(v);
        st.hp_recover_skill = st.hp_recover_skill.wrapping_add(v);
        st.sp_recover_skill = st.sp_recover_skill.wrapping_add(v);
    }
    for f in [BuffFlag::HPRegenUp, BuffFlag::SPRegenUp, BuffFlag::MPRegenUp] {
        set_flag(w, a, f, v > 0);
    }
    bc(w, a, true);
}

/// Buff start: HP/MP/SP regeneration +15, regen icons on.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    regen(w, a, 15);
}

/// Buff end: HP/MP/SP regeneration -15, regen icons off.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    regen(w, a, -15);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, flag, set_owner};

    /// No party: partner and owner, three additions each.
    #[tokio::test(start_paused = true)]
    async fn no_flash_player_trace() {
        let mut fx = SkillFixture::new();
        set_owner(&mut fx);
        fx.script([]);
        let (_, arg) = fcast!(fx, 6766, partner, mob, 1);
        assert!(fx.rng_args().is_empty());
        let (pa, pc) = (fx.partner, fx.pc);
        assert_eq!(arg.affected_actors, [pa, pc]);
        assert_eq!(arg.hp, [0, 0]);
        let mut want = Vec::new();
        for t in [pa, pc] {
            want.push(Tr::Apply { name: "MPRecovery".into(), target: t, life: 60000 });
            want.push(Tr::Apply { name: "SPRecovery".into(), target: t, life: 60000 });
            want.push(Tr::Apply { name: "NoFlashPlayer".into(), target: t, life: 60000 });
        }
        assert_eq!(fx.trace(), want);
        assert_eq!(fx.t.w.actor(pc).unwrap().status.hp_recover_skill, 15);
        assert!(flag(&fx.t.w, pc, BuffFlag::MPRegenUp));
        fx.t.advance(60_001).await;
        assert_eq!(fx.t.w.actor(pc).unwrap().status.hp_recover_skill, 0);
        assert!(!flag(&fx.t.w, pc, BuffFlag::MPRegenUp));
    }

    /// A PC caster does nothing.
    #[test]
    fn no_flash_player_non_partner() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 6766, pc, mob, 1);
        assert!(fx.trace().is_empty());
    }
}
