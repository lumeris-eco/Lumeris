//! Bear Dad attack: a wide physical sweep that slows, punishes parrying and shatters frozen targets.
//! Registered ids: 20009.

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::damage::{DefType, magic_attack_6, magic_attack_8, physical_attack_2};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::world::spatial::get_random_pos_around_actor2;
use lumeris_skill::kit::area::{area, targets};
use lumeris_skill::kit::ground::send_skill;
use lumeris_skill::prelude::*;

use crate::cof::giantchicken::black_hole::{push_slave, set_slave, slave_count, slave_dead, spawn_at};
use crate::cof::weaponskills::snipe::with_id;

fn pos(w: &World, a: ActorKey) -> (i16, i16) {
    w.resolve(a).map_or((0, 0), |x| (x.actor.x, x.actor.y))
}

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// Valid targets within 800 of the caster: all take a neutral physical attack (x1.0); parrying ones within 3 cells
/// (Chebyshev, integer division) also take a neutral magic attack (x2.0); otherwise frozen ones lose `Frozen`;
/// otherwise `MoveSpeedDown` for `5000 + d.speed_cut * 300` ms. Two SKILL events (both id 100). Per frozen actor:
/// two draws from `get_random_pos_around_actor2(s)` (unused), a slave 82000001 at its position (pushed while fewer
/// than 3, else it replaces the first dead of slots 0-2), and it joins `real2` once if any valid target stands within
/// 300 of it; then an earth magic attack (x10.0, ignores all defence) on `real2`. RNG: physical draws, magic draws,
/// then per frozen actor `next(x-600, x+600)` then `next(y-600, y+600)`; last the final magic draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let (sx, sy) = pos(w, s);
    let (mut real, mut parry, mut frozen) = (Vec::new(), Vec::new(), Vec::new());
    for act in targets(w, s, s, 800, false) {
        real.push(act);
        let (ax, ay) = pos(w, act);
        let cells = ((i32::from(ax) - i32::from(sx)).abs() / 100).max((i32::from(ay) - i32::from(sy)).abs() / 100);
        if additions::has(w, act, "Parry") && 3 > cells {
            parry.push(act);
        } else if additions::has(w, act, "Frozen") {
            frozen.push(act);
            additions::end_and_remove(w, act, "Frozen");
        } else {
            let cut = w.resolve(d).map_or(0, |a| i32::from(a.actor.speed_cut));
            let b = move_speed_down(w, arg.skill.clone(), act, 5000 + cut * 300);
            additions::apply(w, act, b);
        }
    }
    let (mut arg2, mut arg3) = (arg.partial_clone(), arg.partial_clone());
    physical_attack_2(w, s, &real, &mut arg2, Element::Neutral, 1.0);
    magic_attack_6(w, s, &parry, &mut arg3, Element::Neutral, 2.0);
    // intentional: both clones carry the skill data with id 100, as the client expects
    arg2.skill = with_id(&arg2.skill, 100);
    arg3.skill = with_id(&arg3.skill, 100);
    send_skill(w, s, &arg2, true);
    send_skill(w, s, &arg3, true);
    if frozen.is_empty() {
        return;
    }
    let mut real2 = Vec::new();
    for act in frozen {
        let actors = area(w, act, 300, true);
        // two draws; the position is never used
        get_random_pos_around_actor2(w, s);
        let (ax, ay) = pos(w, act);
        if slave_count(w, s) < 3 {
            let m = spawn_at(w, s, 82_000_001, ax, ay);
            push_slave(w, s, m);
        } else if let Some(i) = (0..3).find(|&i| slave_dead(w, s, i)) {
            let m = spawn_at(w, s, 82_000_001, ax, ay);
            set_slave(w, s, i, m);
        }
        for act2 in actors {
            // intentional: the frozen actor is added, not `act2`
            if check_valid_attack_target(w, s, act2) && !real2.contains(&act) {
                real2.push(act);
            }
        }
    }
    magic_attack_8(w, s, &real2, arg, DefType::IgnoreAll, Element::Earth, 10.0);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::{default_buff, freeze};
    use lumeris_skill::kit::summon::NULL_SLAVE;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::cof::discard::cloud_palm::tests::PA;
    use crate::cof::giantchicken::black_hole::tests::AROUND2;
    use crate::sunflower::passive_str::tests::{run, tr};

    /// Frozen PC and a plain partner: both take the physical attack (avoided), the partner is slowed, the PC loses
    /// `Frozen`, a slave spawn is tried at the PC (empty slot entry), and the PC alone takes the earth magic attack
    /// (x10, ignores all defence).
    #[test]
    fn bear_dad_attack_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        fx.t.step(|w| {
            let b = freeze(w, None, pc, 60_000);
            additions::apply(w, pc, b)
        });
        fx.trace();
        let around = [10150, 10050];
        fx.script(PA.into_iter().chain(PA).chain(around).chain([0, 3500]));
        let sid = fx.sid;
        fx.t.ops(sid);
        run(&mut fx, 20009, mob, pc, 1);
        let t = tr(&mut fx);
        let ne = Element::Neutral as u8;
        assert!(t.contains(&Tr::Apply { name: "MoveSpeedDown".into(), target: partner, life: 5000 }));
        assert!(!additions::has(&fx.t.w, pc, "Frozen"));
        let attacks: Vec<_> = t.into_iter().filter(|x| matches!(x, Tr::Phys { .. } | Tr::Magic { .. })).collect();
        assert_eq!(
            attacks,
            [
                Tr::Phys { n: 2, element: ne, atk_bonus: 1.0, def_type: 0, overload: 2 },
                Tr::Magic { n: 0, element: ne, k: 2.0 },
                Tr::Magic { n: 1, element: Element::Earth as u8, k: 10.0 },
            ]
        );
        let draws = fx.rng_args();
        assert_eq!(draws[6..8], AROUND2);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.slaves.clone()), Ok(vec![NULL_SLAVE]));
        assert_eq!(fx.t.ops(sid).iter().filter(|&&o| o == 0x1392).count(), 2, "two SKILL events");
    }

    /// A parrying PC next to the caster takes the neutral magic attack (x2) as well and is not slowed.
    #[test]
    fn bear_dad_attack_parry() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| additions::apply(w, pc, default_buff(None, "Parry", 60_000)));
        fx.trace();
        fx.script(PA.into_iter().chain(PA).chain([0, 3500]));
        run(&mut fx, 20009, mob, pc, 1);
        let t = tr(&mut fx);
        assert!(!t.contains(&Tr::Apply { name: "MoveSpeedDown".into(), target: pc, life: 5000 }));
        assert!(t.contains(&Tr::Magic { n: 1, element: Element::Neutral as u8, k: 2.0 }));
    }
}
