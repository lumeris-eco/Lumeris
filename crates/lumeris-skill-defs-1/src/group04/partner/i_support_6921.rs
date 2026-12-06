//! Partner skill 6921: I support, a damage-absorbing buff on a random ally.
//! Registered ids: 6921.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

/// The 40 % pick among actors within 500 of the caster that are not valid attack targets: every candidate draws
/// once, the last success wins, none keeps `d`. Shared with skill 15518. RNG: per candidate `w.rnd(0, 99)`.
// intentional: candidates include NPCs, items and skill placements
pub(crate) fn random_ally(w: &mut World, s: ActorKey, mut d: ActorKey) -> ActorKey {
    for act in area::area(w, s, 500, false) {
        // pick roll
        if !check_valid_attack_target(w, s, act) && w.rnd(0, 99) < 40 {
            d = act;
        }
    }
    d
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Picks a random ally, shows effect 5167 when it is the caster, then `default_buff("MobKyrie", 60000)` with 12
/// absorbs. RNG: per candidate `w.rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // a vanished target ends the skill
    if w.resolve(d).is_none() {
        return;
    }
    let d = random_ally(w, s, d);
    if s.id == d.id {
        let e = EffectArg { effect_id: 5167, actor_id: d.id.0, ..EffectArg::default() };
        broadcast(w, EventType::ShowEffect, Some(&MapEventArgs::Effect(e)), d, true);
    }
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "MobKyrie", 60000, 60000, beh));
}

/// Buff start: 12 absorbs.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("MobKyrie", 12);
}

/// Buff end: a PC gets the skill-status-leave system text with the skill name.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if w.pc(a).is_err() {
        return;
    }
    let Some(sid) = w.session_of(a) else { return };
    let (Some(tpl), Some(sk)) = (lumeris_map_core::l10n::strings().skill_status_leave, c.skill.as_ref()) else { return };
    if let Some(m) = lumeris_map_core::l10n::fmt_net(tpl, &[&sk.data.name]) {
        lumeris_map_core::social::chat::send_system_text(w, sid, &m);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    /// Partner → mob: around the partner the PC is not attackable (draw 39 < 40 picks it), the mob is (no draw).
    #[test]
    fn i_support_trace() {
        let mut fx = SkillFixture::new();
        fx.script([39]);
        fcast!(fx, 6921, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobKyrie".into(), target: fx.pc, life: 60000 }]);
        assert_eq!(additions::variable(&fx.t.w, fx.pc, "MobKyrie", "MobKyrie"), Some(12));
        fx.check_clean("6921");
    }

    /// No success leaves the ally buff on the clicked (enemy) target.
    #[test]
    fn i_support_enemy_target() {
        let mut fx = SkillFixture::new();
        fx.script([40]);
        fcast!(fx, 6921, partner, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobKyrie".into(), target: fx.mob, life: 60000 }]);
    }

    /// Cast on itself with no pick: show-effect 5167 reaches the PC watching.
    #[test]
    fn i_support_self_effect() {
        let mut fx = SkillFixture::new();
        fx.script([40]);
        fcast!(fx, 6921, partner, partner, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobKyrie".into(), target: fx.partner, life: 60000 }]);
        let sid = fx.sid;
        assert!(!fx.t.sent(sid).is_empty());
    }
}
