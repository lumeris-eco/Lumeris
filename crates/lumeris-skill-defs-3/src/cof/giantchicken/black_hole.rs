//! Giant Chicken's black hole: pulls everyone in, slows them, blasts the area and calls up to 3 chicks.
//! Registered ids: 20000.
//!
//! Also the slave helpers of the `cof` bosses (this skill, Bear Dad's attack, Iceroad).

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_map_core::world::spatial::{get_random_pos_around_actor2, spawn_mob};
use lumeris_skill::kit::area::targets;
use lumeris_skill::kit::summon::{NULL_SLAVE, alive};
use lumeris_skill::prelude::*;

/// Spawns `mob_id` at `(x, y)` with spread 2500 and `s` as master; a failed spawn gives the empty slot `NULL_SLAVE`.
pub(crate) fn spawn_at(w: &mut World, s: ActorKey, mob_id: u32, x: i16, y: i16) -> ActorKey {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return NULL_SLAVE };
    spawn_mob(w, map_id, mob_id, x, y, 2500, Some(s)).unwrap_or(NULL_SLAVE)
}

/// Number of slave slots of `s`.
pub(crate) fn slave_count(w: &World, s: ActorKey) -> usize {
    w.resolve(s).map_or(0, |a| a.actor.slaves.len())
}

/// Whether the slave in slot `i` of `s` has died; a slave that left the world has died too.
// an empty slot (failed spawn) counts as not dead, so the next slot is tried; it never panics
pub(crate) fn slave_dead(w: &World, s: ActorKey, i: usize) -> bool {
    w.resolve(s).and_then(|a| a.actor.slaves.get(i).copied()).is_some_and(|k| k != NULL_SLAVE && !alive(w, k))
}

/// Appends `m` to the slave slots of `s`.
pub(crate) fn push_slave(w: &mut World, s: ActorKey, m: ActorKey) {
    if let Ok(a) = w.actor_mut(s) {
        a.slaves.push(m);
    }
}

/// Puts `m` into slave slot `i` of `s`.
pub(crate) fn set_slave(w: &mut World, s: ActorKey, i: usize, m: ActorKey) {
    if let Some(x) = w.actor_mut(s).ok().and_then(|a| a.slaves.get_mut(i)) {
        *x = m;
    }
}

/// Every valid target within 900 of the caster is pulled onto it (`move_actor(Start, a, [s.x, s.y], 1000, 1000,
/// true, QUICKEN)`) and gets `MoveSpeedDown` for 4000 ms. RNG: none.
pub fn before_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg, _lv: u8) {
    for a in targets(w, s, s, 900, false) {
        let Some((x, y)) = w.resolve(s).map(|m| (m.actor.x, m.actor.y)) else { return };
        move_actor(w, MoveKind::Start, a, [x, y, 0], 1000, 1000, true, MoveType::QUICKEN);
        let b = move_speed_down(w, arg.skill.clone(), a, 4000);
        additions::apply(w, a, b);
    }
}

/// A neutral magic attack (x3.0) on the valid targets within 600 of the caster; then, up to 3 times while it has
/// fewer than 8 slaves, a mob 82000000 is spawned at `get_random_pos_around_actor2(s)` and appended. RNG: the magic
/// attack draws, then per spawn `next(x-600, x+600)` and `next(y-600, y+600)`.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let affected = targets(w, s, s, 600, false);
    magic_attack_6(w, s, &affected, arg, Element::Neutral, 3.0);
    if slave_count(w, s) < 8 {
        for _ in 0..3 {
            if slave_count(w, s) >= 8 {
                break;
            }
            // two draws
            let [x, y] = get_random_pos_around_actor2(w, s);
            let m = spawn_at(w, s, 82_000_000, x, y);
            push_slave(w, s, m);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::sunflower::passive_str::tests::{before, run, tr};

    /// Draws of one `get_random_pos_around_actor2` around the fixture mob.
    pub(crate) const AROUND2: [(i32, i32); 2] =
        [(MOB_POS.0 as i32 - 600, MOB_POS.0 as i32 + 600), (MOB_POS.1 as i32 - 600, MOB_POS.1 as i32 + 600)];

    /// The PC 1 cell east of the mob is pulled onto it and slowed.
    #[test]
    fn black_hole_before_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        before(&mut fx, 20000, mob, Some(pc), 1);
        assert!(tr(&mut fx).contains(&Tr::Apply { name: "MoveSpeedDown".into(), target: pc, life: 4000 }));
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)), Ok(MOB_POS));
        assert!(fx.rng_args().is_empty());
    }

    /// Neutral magic attack (x3) on the PC, then 3 spawns (fixture data: each fails into an empty slot, 2 draws each).
    #[test]
    fn black_hole_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let n = targets(&mut fx.t.w, mob, mob, 600, false).len();
        fx.trace();
        let around: Vec<i32> = [MOB_POS.0, MOB_POS.1].map(i32::from).to_vec();
        fx.script(crate::cof::discard::cloud_palm::tests::mag_mob_pc(n).into_iter().chain(around.repeat(3)));
        run(&mut fx, 20000, mob, pc, 1);
        assert_eq!(tr(&mut fx)[0], Tr::Magic { n, element: Element::Neutral as u8, k: 3.0 });
        let draws = fx.rng_args();
        assert_eq!(draws[draws.len() - 6..], AROUND2.repeat(3));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.slaves.clone()), Ok(vec![NULL_SLAVE; 3]));
    }

    /// 7 slaves: only one spawn (the loop stops at 8).
    #[test]
    fn black_hole_slave_cap() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.slaves = vec![pc; 7];
        }
        let n = targets(&mut fx.t.w, mob, mob, 600, false).len();
        let around: Vec<i32> = [MOB_POS.0, MOB_POS.1].map(i32::from).to_vec();
        fx.script(crate::cof::discard::cloud_palm::tests::mag_mob_pc(n).into_iter().chain(around));
        run(&mut fx, 20000, mob, pc, 1);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.slaves.len()), Ok(8));
    }
}
