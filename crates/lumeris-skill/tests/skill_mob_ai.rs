//! Mob AI scenario: aggro → chase → `MobAttack` → leash, with the real AI hooks and no skills.

use std::sync::Arc;

use lumeris_db::actor::Actor;
use lumeris_db::ids::ActorKey;
use lumeris_db::mob::AiMode;
use lumeris_map_core::hooks::{SpawnAi, hooks, install};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::spatial::get_length_d;
use lumeris_map_core::world::{HandlerKind, World};
use lumeris_skill::mob_ai::{hate, obj};

fn pos(w: &World, k: ActorKey) -> (i16, i16) {
    let a = &w.resolve(k).unwrap().actor;
    (a.x, a.y)
}

fn dist(w: &World, a: ActorKey, b: ActorKey) -> f64 {
    let (p, q) = (pos(w, a), pos(w, b));
    get_length_d(p.0, p.1, q.0, q.1)
}

#[tokio::test(start_paused = true)]
async fn aggro_chase_attack_leash() {
    install(lumeris_skill::hooks_impl::HOOKS);
    let mut t = TestWorld::new();
    lumeris_map_core::world::instance::load_maps(&mut t.w, &[FIXTURE_MAP]);
    let w = &mut t.w;
    let mut a = Actor::Mob(Box::default());
    (a.map_id, a.x, a.y, a.hp, a.max_hp, a.sight_range) = (FIXTURE_MAP, 1000, 1000, 1000, 1000, 2500);
    a.set_speed(400);
    if let Some(m) = a.as_mob_mut() {
        m.mob_range = 1.0;
    }
    let mob = insert_actor(w, a, HandlerKind::Mob);
    let spawn = SpawnAi { mode_override: Some(Arc::new(AiMode::default())), x_spawn: 1000, y_spawn: 1000, ..Default::default() };
    (hooks().ai.init_spawned)(w, mob, spawn);
    register_actor(w, mob, FIXTURE_MAP);
    let mob = current_key(w, mob).unwrap();
    (hooks().ai.start)(w, mob);

    let (_, pc) = t.add_pc(FIXTURE_MAP, 2500, 1000);
    if let Ok(p) = t.w.actor_mut(pc) {
        (p.hp, p.max_hp) = (1_000_000, 1_000_000);
    }
    // aggro: a passive mob is hit once
    (hooks().ai.on_attacked)(&mut t.w, mob, pc, 10);
    assert_eq!(hate(&t.w, mob).unwrap().get(&pc.id), Some(&10));

    // chase, then the `MobAttack` swing task starts in melee range
    let mut engaged = false;
    for _ in 0..60 {
        t.advance(250).await;
        let o = obj(&t.w, mob).unwrap();
        if o.commands.attack.as_ref().is_some_and(|a| a.task_active(&t.w)) {
            engaged = true;
            break;
        }
    }
    assert!(engaged, "mob never engaged; at {:?}, pc at {:?}", pos(&t.w, mob), pos(&t.w, pc));
    assert!(dist(&t.w, mob, pc) <= 300.0, "engaged out of range: {}", dist(&t.w, mob, pc));
    assert_eq!(obj(&t.w, mob).unwrap().st.attack_target, Some(pc));

    // leash: 60 s after the hit the target runs; the next chase step warps the mob home, healed and calm
    t.advance(61_000).await;
    if let Ok(p) = t.w.actor_mut(pc) {
        p.x = 9000;
    }
    t.w.actor_mut(mob).unwrap().hp = 500;
    let mut leashed = false;
    for _ in 0..20 {
        t.advance(250).await;
        if hate(&t.w, mob).unwrap().is_empty() {
            leashed = true;
            break;
        }
    }
    assert!(leashed, "mob never leashed");
    assert_eq!(pos(&t.w, mob), (1000, 1000));
    assert_eq!(t.w.resolve(mob).unwrap().actor.hp, 1000);
}
