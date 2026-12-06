//! Slave summons (`sum_slave_mob`) and the slave-list bookkeeping of an actor shared by SumMob,
//! SumMobCastSkill, HpRecoveryMax, MMirror and the summon buffs.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::combat::additions::clear_task_addition;
use lumeris_map_core::world::World;
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_map_core::world::spatial::{get_random_pos_around_actor, spawn_mob};

/// An empty slot of an actor's slave list (a spawn that failed). Generation 0 is never issued, so it never
/// resolves.
pub const NULL_SLAVE: ActorKey = ActorKey { id: ActorId(0), generation: 0 };

/// True when the slave is in the world and not dead; a slave that left the world died and was removed.
pub fn alive(w: &World, slave: ActorKey) -> bool {
    w.resolve(slave).is_some_and(|a| !a.actor.buff.test(BuffFlag::Dead))
}

/// Spawns `mob_id` at a random cell around `s` (2500 ms, `s` as master). RNG: `rnd(x-100, x+100)`, then
/// `rnd(y-100, y+100)`, drawn even when the spawn fails.
pub fn spawn_slave(w: &mut World, s: ActorKey, mob_id: u32) -> Option<ActorKey> {
    let map_id = w.resolve(s)?.actor.map_id;
    let [x, y] = get_random_pos_around_actor(w, s);
    spawn_mob(w, map_id, mob_id, x, y, 2500, Some(s))
}

fn slaves(w: &World, s: ActorKey) -> Vec<ActorKey> {
    w.resolve(s).map(|a| a.actor.slaves.clone()).unwrap_or_default()
}

/// The SumSlaveMob body. RNG: an empty slave list spawns `count` slaves, two draws each; otherwise, when at most 3
/// slaves are alive, two draws per dead slave in list order.
// A failed spawn leaves an empty slot (`NULL_SLAVE`), which counts as neither alive nor respawnable; the draws made
// for the failed spawn stay drawn.
pub fn sum_slave_mob(w: &mut World, s: ActorKey, mob_id: u32, count: i32) {
    let list = slaves(w, s);
    if list.is_empty() {
        for _ in 0..count {
            let m = spawn_slave(w, s, mob_id).unwrap_or(NULL_SLAVE);
            if let Ok(a) = w.actor_mut(s) {
                a.slaves.push(m);
            }
        }
        return;
    }
    if list.iter().filter(|&&k| alive(w, k)).count() > 3 {
        return;
    }
    for (i, k) in list.into_iter().enumerate() {
        if k == NULL_SLAVE || alive(w, k) {
            continue;
        }
        let m = spawn_slave(w, s, mob_id).unwrap_or(NULL_SLAVE);
        if let Some(slot) = w.actor_mut(s).ok().and_then(|a| a.slaves.get_mut(i)) {
            *slot = m;
        }
    }
}

/// Clears the slave's task additions, removes it from its map and from the master's slave list (HpRecoveryMax,
/// MMirror, …).
/// The slave also leaves the world, as nothing refers to it any more.
pub fn delete_slave(w: &mut World, master: ActorKey, slave: ActorKey) {
    clear_task_addition(w, slave);
    delete_actor(w, slave);
    drop_actor(w, slave);
    if let Ok(a) = w.actor_mut(master)
        && let Some(i) = a.slaves.iter().position(|&k| k == slave)
    {
        a.slaves.remove(i);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::TestWorld;
    use lumeris_map_core::world::rng::RngTest;

    use super::*;
    use crate::kit::area::tests::mob_at;

    const BOSS: (i16, i16) = (10050, 10050);
    const AROUND: [(i32, i32); 2] = [(9950, 10150), (9950, 10150)];

    fn dead(w: &mut World, k: ActorKey) {
        if let Ok(a) = w.actor_mut(k) {
            a.buff.set(BuffFlag::Dead, true);
        }
    }

    // The fixture data has no mob rows, so every spawn fails and leaves an empty slot.
    #[test]
    fn empty_list_spawns_count_with_two_draws_each() {
        let mut t = TestWorld::new();
        let boss = mob_at(&mut t.w, BOSS.0, BOSS.1);
        t.w.rng_test = RngTest::strict([10000, 10100, 9950, 10150]);
        sum_slave_mob(&mut t.w, boss, 10010100, 2);
        assert_eq!(t.w.rng_test.args(), AROUND.repeat(2));
        assert!(t.w.rng_test.script.is_empty());
        assert_eq!(t.w.actor(boss).map(|a| a.slaves.clone()), Ok(vec![NULL_SLAVE; 2]));
        // empty slots: nothing alive, nothing respawnable, no draw
        sum_slave_mob(&mut t.w, boss, 10010100, 2);
        assert_eq!(t.w.rng_test.args().len(), 4);
    }

    #[test]
    fn respawns_dead_slaves_only_when_at_most_three_live() {
        let mut t = TestWorld::new();
        let boss = mob_at(&mut t.w, BOSS.0, BOSS.1);
        let s: Vec<_> = (0..5).map(|i| mob_at(&mut t.w, 10100, 10000 + i * 10)).collect();
        if let Ok(a) = t.w.actor_mut(boss) {
            a.slaves = s.clone();
        }
        t.w.rng_test = RngTest::strict([10000, 10000, 10000, 10000]);
        dead(&mut t.w, s[1]);
        sum_slave_mob(&mut t.w, boss, 10010100, 8);
        assert!(t.w.rng_test.args().is_empty(), "4 alive > 3: nothing");
        dead(&mut t.w, s[3]);
        sum_slave_mob(&mut t.w, boss, 10010100, 8);
        assert_eq!(t.w.rng_test.args(), AROUND.repeat(2), "slots 1 and 3, in list order");
        let now = t.w.actor(boss).map(|a| a.slaves.clone()).unwrap_or_default();
        assert_eq!(now, [s[0], NULL_SLAVE, s[2], NULL_SLAVE, s[4]]);
    }

    #[test]
    fn delete_slave_removes_the_entry() {
        let mut t = TestWorld::new();
        let boss = mob_at(&mut t.w, BOSS.0, BOSS.1);
        let m = mob_at(&mut t.w, 10100, 10050);
        if let Ok(a) = t.w.actor_mut(boss) {
            a.slaves = vec![m, NULL_SLAVE];
        }
        delete_slave(&mut t.w, boss, m);
        assert!(t.w.resolve(m).is_none());
        assert_eq!(t.w.actor(boss).map(|a| a.slaves.clone()), Ok(vec![NULL_SLAVE]));
    }
}
