//! Partner skill 6676: dark mist, a hit-rate debuff followed by a dark magic hit.
//! Registered ids: 6676.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `default_buff("DarkMist", 30000)` on d, then `magic_attack_1(d, Dark, 1.2)`.
/// RNG: [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "DarkMist", 30000, 30000, beh));
    magic_attack_1(w, s, d, arg, Element::Dark, 1.2);
}

fn hit(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.hit_melee_skill = x.status.hit_melee_skill.wrapping_add(v);
        x.status.hit_ranged_skill = x.status.hit_ranged_skill.wrapping_add(v);
    }
    set_flag(w, a, BuffFlag::ShortHitDown, true);
    set_flag(w, a, BuffFlag::LongHitDown, true);
    bc(w, a, true);
}

/// Buff start: melee and ranged hit -50, both hit-down icons on.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    hit(w, a, -50);
}

/// Buff end: melee and ranged hit +50.
// intentional: the end handler sets both hit-down bits to true again, so the client keeps showing the icon
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    hit(w, a, 50);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, flag, relement};

    #[test]
    fn dark_mist_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 6676, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "DarkMist".into(), target: fx.mob, life: 30000 },
                Tr::Magic { n: 1, element: Element::Dark as u8, k: 1.2 },
                relement(),
            ]
        );
        assert_eq!(fx.t.w.actor(fx.mob).unwrap().status.hit_melee_skill, -50);
    }

    /// The end handler restores hit but leaves both hit-down bits set.
    #[test]
    fn dark_mist_end_leaves_bits() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        fcast!(fx, 6676, partner, mob, 1);
        let mob = fx.mob;
        fx.t.step(|w| additions::remove(w, mob, "DarkMist"));
        assert_eq!(fx.t.w.actor(mob).unwrap().status.hit_ranged_skill, 0);
        assert!(flag(&fx.t.w, mob, BuffFlag::ShortHitDown) && flag(&fx.t.w, mob, BuffFlag::LongHitDown));
    }
}
