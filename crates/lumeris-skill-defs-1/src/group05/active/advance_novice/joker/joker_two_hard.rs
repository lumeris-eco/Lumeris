//! Joker skill 2562: an area hit around the target.
//! Registered ids: 2562.

use lumeris_map_core::combat::damage::{AttackResult, DefType, calc_damage_1, cause_damage};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, show_vessel};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

const FACTOR: [f32; 6] = [0.0, 8.5, 10.5, 12.5, 14.5, 16.5];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each valid attack target within 200 of `d` (self included):
/// `calc_damage_1(true, s, item, Def, weapon element, ele, k)` → `cause_damage(s, item)` → `show_vessel(item)`.
/// RNG: one `calc_damage_1` (physical draws) per valid target, in region order.
// security: every valid actor around `d` takes exactly one hit; hitting `d` once per valid actor nearby would let a
// player stack full-power hits on one target by gathering mobs
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the factor table ends the skill here
    let Some(&factor) = FACTOR.get(usize::from(lv)) else { return };
    let actors = area::area(w, d, 200, true);
    let Some(x) = w.resolve(s).map(|m| &m.actor) else { return };
    let we = x.weapon_element();
    let st = &x.status;
    let elements = if we != Element::Neutral {
        st.attack_elements_item[we].wrapping_add(st.attack_elements_skill[we]).wrapping_add(st.attackelements_iris[we])
    } else {
        0
    };
    for item in actors {
        if check_valid_attack_target(w, s, item) {
            let dmg = calc_damage_1(w, true, s, item, Some(arg), DefType::Def, we, elements, factor, 0.0);
            cause_damage(w, s, item, dmg, false);
            show_vessel(w, item, dmg, 0, 0, AttackResult::Hit);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 PC→mob: the only valid target around the mob is the mob, so one `calc_damage_1` on it; no other trace.
    #[test]
    fn joker_two_head_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS);
        assert_eq!(cast(&mut fx, 2562, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args().len(), 6);
        assert!(fx.trace().is_empty());
        fx.check_clean("2562 lv1");
    }

    /// security: two valid mobs around `d` get one vessel each, not both hits on `d`.
    #[test]
    fn joker_two_head_hits_each_target_once() {
        let mut fx = SkillFixture::new();
        let (pc, mob, sid) = (fx.pc, fx.mob, fx.sid);
        let mob2 = lumeris_skill::testkit::place(
            &mut fx.t.w,
            lumeris_db::actor::Actor::Mob(Box::default()),
            lumeris_map_core::world::HandlerKind::Mob,
            (10250, 10050),
        );
        fx.script(PHYS.into_iter().chain(PHYS));
        fx.t.sent(sid);
        cast(&mut fx, 2562, pc, mob, 1);
        fx.rng_args();
        let sent = fx.t.sent(sid);
        let shown = |k| {
            let id = fx.t.w.actor(k).map(|a| a.actor_id.0.to_be_bytes()).expect("actor");
            sent.iter().filter(|p| p.windows(4).any(|x| x == id)).count()
        };
        assert!(shown(mob2) > 0, "the second mob is hit");
        assert_eq!(shown(mob), shown(mob2), "one hit each");
    }

    /// Level 6 is past the factor table: the skill ends before any draw.
    #[test]
    fn joker_two_head_level_past_table_does_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2562, pc, mob, 6);
        assert!(fx.rng_args().is_empty());
    }
}
