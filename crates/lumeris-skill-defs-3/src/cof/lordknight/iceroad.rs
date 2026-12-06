//! Iceroad: the Lord Knight freezes a strip in front of it and calls up to 4 guards.
//! Registered ids: 20012.

use std::f64::consts::PI;

use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_map_core::combat::additions::{self, concrete::freeze};
use lumeris_map_core::combat::numcast::cast_i16_f64;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::world::spatial::{dir_change, get_random_pos_around_actor2, get_rect_area_actors};
use lumeris_skill::prelude::*;

use crate::cof::giantchicken::black_hole::{push_slave, set_slave, slave_count, slave_dead, spawn_at};

/// Does nothing before the cast.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8) {}

/// The 700x200 rectangle in front of the caster (corners rotated by `dir_change(dir)`, truncated to i16): every
/// valid target in it takes a water magic attack (x3.0) and `freeze` for 5000 ms; then twice: two draws from
/// `get_random_pos_around_actor2(s)` (replaced by cell (16, 79)) and a slave refill (fewer than 2 slaves: push
/// 82000003, fewer than 4: push 82000004, else the first dead of slots 0-1 → 82000003, 2-3 → 82000004).
/// RNG: the magic attack draws, then per refill `next(x-600, x+600)` and `next(y-600, y+600)`.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((sx, sy, dir, map_id)) = w.resolve(s).map(|a| (a.actor.x, a.actor.y, a.actor.dir, a.actor.map_id)) else {
        return;
    };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let angel = f64::from(dir_change(dir)) * PI / 180.0;
    let (sin, cos) = angel.sin_cos();
    let corners = [(0.0, 100.0), (0.0, -100.0), (700.0, -100.0), (700.0, 100.0)].map(|(ox, oy): (f64, f64)| {
        let (x, y) = (cast_i16_f64(ox * cos - oy * sin), cast_i16_f64(ox * sin + oy * cos));
        (x.wrapping_add(sx), y.wrapping_add(sy))
    });
    let actors = get_rect_area_actors(w, map_id, corners, false);
    let affected: Vec<_> = actors.into_iter().filter(|&i| check_valid_attack_target(w, s, i)).collect();
    magic_attack_6(w, s, &affected, arg, Element::Water, 3.0);
    for &item in &affected {
        let b = freeze(w, arg.skill.clone(), item, 5000);
        additions::apply(w, item, b);
    }
    for _ in 0..2 {
        // two draws; the position is replaced below
        get_random_pos_around_actor2(w, s);
        let (x, y) = (pos_x8to16(16, info.width), pos_y8to16(79, info.height));
        match slave_count(w, s) {
            0 | 1 => push(w, s, 82_000_003, x, y),
            2 | 3 => push(w, s, 82_000_004, x, y),
            _ => {
                if let Some(i) = (0..4).find(|&i| slave_dead(w, s, i)) {
                    let m = spawn_at(w, s, if i < 2 { 82_000_003 } else { 82_000_004 }, x, y);
                    set_slave(w, s, i, m);
                }
            }
        }
    }
}

fn push(w: &mut World, s: ActorKey, mob_id: u32, x: i16, y: i16) {
    let m = spawn_at(w, s, mob_id, x, y);
    push_slave(w, s, m);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::summon::NULL_SLAVE;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::cof::giantchicken::black_hole::tests::AROUND2;
    use crate::sunflower::passive_str::tests::{mob_at, run, tr};

    /// The mob faces the PC (1 cell west): the PC is in the rectangle, the partner (1 cell off it) is not.
    /// PC: water magic attack (x3) + freeze; two refills (empty slots, 2 draws each).
    #[test]
    fn iceroad_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let dir = (0..360u16).step_by(45).find(|&d| {
            if let Ok(a) = fx.t.w.actor_mut(mob) {
                a.dir = d;
            }
            let map_id = fx.t.w.actor(mob).map_or(0, |a| a.map_id);
            let (sx, sy) = (10150i16, 10050i16);
            let ang = f64::from(dir_change(d)) * PI / 180.0;
            let c = [(0.0, 100.0), (0.0, -100.0), (700.0, -100.0), (700.0, 100.0)].map(|(ox, oy): (f64, f64)| {
                (cast_i16_f64(ox * ang.cos() - oy * ang.sin()) + sx, cast_i16_f64(ox * ang.sin() + oy * ang.cos()) + sy)
            });
            let hit = get_rect_area_actors(&fx.t.w, map_id, c, false);
            hit.contains(&pc) && !hit.contains(&fx.partner)
        });
        assert!(dir.is_some(), "a direction that covers the PC, not the partner");
        fx.trace();
        let around = [10150, 10050];
        fx.script([0].into_iter().chain(around).chain(around));
        run(&mut fx, 20012, mob, pc, 1);
        let t = tr(&mut fx);
        assert_eq!(t[0], Tr::Magic { n: 1, element: Element::Water as u8, k: 3.0 });
        assert!(t.contains(&Tr::Apply { name: "Frozen".into(), target: pc, life: 5000 }));
        assert_eq!(fx.rng_args()[1..], AROUND2.repeat(2));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.slaves.clone()), Ok(vec![NULL_SLAVE; 2]));
    }

    /// Four slaves, slot 2 dead: it is refilled (an empty slot, fixture spawns fail); the second pass finds no dead
    /// slot (an empty slot counts as alive).
    #[test]
    fn iceroad_refill_dead_slot() {
        let mut fx = SkillFixture::new();
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        let gone = mob_at(&mut fx, 20000, 20000);
        if let Ok(a) = fx.t.w.actor_mut(gone) {
            a.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
        }
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.slaves, a.dir) = (vec![pc, partner, gone, pc], 0);
        }
        assert!(slave_dead(&fx.t.w, mob, 2));
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        run(&mut fx, 20012, mob, pc, 1);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.slaves.clone()), Ok(vec![pc, partner, NULL_SLAVE, pc]));
        let log: Vec<_> = fx.t.w.rng_test.log.iter().map(|d| (d.a, d.b)).collect();
        assert_eq!(log[log.len() - 4..], AROUND2.repeat(2));
    }
}
