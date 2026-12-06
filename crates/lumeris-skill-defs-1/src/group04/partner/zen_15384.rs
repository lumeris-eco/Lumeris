//! Partner skill 15384 (also 6432, 15006, 7089): a 15 s magic attack rate buff.
//! Registered ids: 15384, 6432, 15006, 7089.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, calc_partner, dead, is_partner};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A dead caster does nothing; otherwise puts a 15000 ms "PartnerZen" buff on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if dead(w, s) {
        return;
    }
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "PartnerZen", 15000, 15000, beh));
}

/// Adds `v` to the min and max magic attack rate, recalculates a partner and sends BUFF_CHANGE.
fn rate(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.min_matk_rate_skill = x.status.min_matk_rate_skill.wrapping_add(v);
        x.status.max_matk_rate_skill = x.status.max_matk_rate_skill.wrapping_add(v);
    }
    if is_partner(w, a) {
        calc_partner(w, a);
    }
    bc(w, a, true);
}

fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    rate(w, a, 20);
}

fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    rate(w, a, -20);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    #[test]
    fn zen_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 15384, partner, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PartnerZen".into(), target: fx.partner, life: 15000 }]);
        assert_eq!(fx.t.w.actor(fx.partner).unwrap().status.max_matk_rate_skill, 120);
    }
}
