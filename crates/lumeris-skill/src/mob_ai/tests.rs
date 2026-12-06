//! Mob AI test vectors (the facing in `geom`, pathing in `path`, the weighted pick in `skill_use`) and the runner
//! order test.

use std::sync::Arc;
use std::time::Duration;

use lumeris_db::actor::{Actor, ActorMob, ActorPartner};
use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::mob::AiMode;
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::additions::{self, AdditionCore, BaseKind, Buff, Class};
use lumeris_map_core::combat::calc::mob_attack_delay;
use lumeris_map_core::hooks::SpawnAi;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};
use lumeris_map_core::world::rng::RngTest;
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::{HandlerKind, World};
use tokio::time::Instant;

use super::cast::cast_delay;
use super::chase::ChaseCmd;
use super::move_cmd::{move_period, walk_speed};
use super::skill_use::{an_eligible, hp_limit, used_time};
use super::*;

fn world() -> TestWorld {
    let mut t = TestWorld::new();
    lumeris_map_core::world::instance::load_maps(&mut t.w, &[FIXTURE_MAP]);
    t.w.rng_test = RngTest::strict([]);
    t
}

fn place(w: &mut World, a: Actor, kind: HandlerKind, x: i16, y: i16, hp: u32) -> ActorKey {
    let mut a = a;
    a.map_id = FIXTURE_MAP;
    a.x = x;
    a.y = y;
    a.hp = hp;
    a.max_hp = hp;
    let k = insert_actor(w, a, kind);
    register_actor(w, k, FIXTURE_MAP);
    current_key(w, k).unwrap_or(k)
}

/// A mob with an AI (not started) at (x, y): `mode.ai = ai`, `speed`, max HP 1000.
fn mob(w: &mut World, x: i16, y: i16, speed: u16, ai: i32) -> ActorKey {
    let k = place(w, Actor::Mob(Box::default()), HandlerKind::Mob, x, y, 1000);
    if let Ok(a) = w.actor_mut(k) {
        a.set_speed(speed);
    }
    let mode = Arc::new(AiMode { ai, ..Default::default() });
    events::init_spawned(w, k, SpawnAi { mode_override: Some(mode), x_spawn: x, y_spawn: y, ..Default::default() });
    if let Some(o) = obj_mut(w, k) {
        o.rng.seed(1);
    }
    k
}

fn script(w: &mut World, k: ActorKey, v: &[i32]) {
    obj_mut(w, k).unwrap().rng.script.extend(v);
}

/// Per-AI draws `(a, b)` so far; asserts the script is used up.
#[track_caller]
fn ai_log(w: &World, k: ActorKey) -> Vec<(i32, i32)> {
    let o = obj(w, k).unwrap();
    assert!(o.rng.script.is_empty(), "unused per-AI draws {:?}", o.rng.script);
    o.rng.log.clone()
}

#[track_caller]
fn world_log(w: &World) -> Vec<(i32, i32)> {
    assert!(w.rng_test.script.is_empty(), "unused World draws {:?}", w.rng_test.script);
    w.rng_test.args()
}

fn move_target(w: &World, k: ActorKey) -> Option<(i16, i16)> {
    match &obj(w, k)?.commands.mover {
        Some((_, Mover::Move(m))) => Some((m.x, m.y)),
        _ => None,
    }
}

/// One idle tick, per-AI draws only.
#[tokio::test(start_paused = true)]
async fn idle_wander_tick() {
    for (draws, target, cell) in [([300, 30, -40], (1230, -1290), (61, 62)), ([150, -100, 99], (943, -944), (58, 58))] {
        let mut t = world();
        let m = mob(&mut t.w, 1050, -1050, 300, 0);
        script(&mut t.w, m, &draws);
        script(&mut t.w, m, &[3000]);
        tick::callback(&mut t.w, m);
        assert_eq!(move_target(&t.w, m), Some(target));
        assert_eq!((pos_x16to8(target.0, 100), pos_y16to8(target.1, 100)), cell);
        assert_eq!(ai_log(&t.w, m), [(150, 450), (-100, 100), (-100, 100), (2000, 5000)]);
        assert_eq!(world_log(&t.w), []);
        let o = obj(&t.w, m).unwrap();
        assert_eq!(o.st.period_ms, 666);
        assert!(o.is_moving());
        assert_eq!(o.activity, Activity::Lazy);
    }
}

/// The return-to-spawn step.
#[tokio::test(start_paused = true)]
async fn return_to_spawn() {
    for ((x, y), (sx, sy), speed, want) in
        [((5000, 0), (0, 0), 300, (4700, 0)), ((4100, -4100), (50, 50), 417, (3808, -3801))]
    {
        let mut t = world();
        let m = mob(&mut t.w, x, y, speed, 0);
        let o = obj_mut(&mut t.w, m).unwrap();
        (o.st.x_spawn, o.st.y_spawn, o.st.move_range) = (sx, sy, 300);
        script(&mut t.w, m, &[3000]);
        tick::callback(&mut t.w, m);
        assert_eq!(move_target(&t.w, m), Some(want));
        assert_eq!(ai_log(&t.w, m), [(2000, 5000)]);
    }
    // neither axis beyond 4000: the wander draws instead
    let mut t = world();
    let m = mob(&mut t.w, 3999, 3999, 300, 0);
    let o = obj_mut(&mut t.w, m).unwrap();
    o.st.move_range = 300;
    script(&mut t.w, m, &[300, 30, -40, 3000]);
    tick::callback(&mut t.w, m);
    assert_eq!(ai_log(&t.w, m)[0], (150, 450));
}

/// Cast delays (the last row is the wrapped value of a fast caster).
#[test]
fn tv4_cast_delay() {
    for (ct, cspd, d) in [(2000, 100, 1800), (1500, 0, 1500), (3000, 370, 1890), (2500, 333, 1667), (1000, 1100, 4294967196)] {
        assert_eq!(cast_delay(ct, cspd), d, "cast_time {ct}, cspd {cspd}");
    }
    assert_eq!(4294967196u32 as i32, -100, "the SkillCast task's due is negative: fires on the next pass");
}

#[test]
fn new_ai_hp_limits() {
    for (max, p, want) in [(1000, 50, 501), (1000, 0, 1), (1000, 100, 1001), (1000, 30, 300), (12345, 33, 4074), (12345, 10, 1235), (16777217, 100, 16777217), (16777217, 0, 1)] {
        assert_eq!(hp_limit(max, p), want, "max_hp {max}, pct {p}");
    }
}

#[test]
fn an_list_eligibility() {
    for (hp, max, min, ok) in [(500, 100, 0, true), (500, 99, 0, false), (500, 50, 0, false), (50, 101, 101, true), (100, 101, 101, false), (0, 10, 0, true), (37, 100, 100, true)] {
        assert_eq!(an_eligible(hp, max, min), ok, "hp {hp}, band {min}..{max}");
    }
}

/// Hate from a hit, then the scenario with a partner and the damage cap.
#[tokio::test(start_paused = true)]
async fn hate_from_hit() {
    for (damage, pc, rate, want) in [(123, true, 1.5, 184), (10, true, 0.33, 3), (0, true, 2.0, 1), (-40, false, 1.0, 40), (7, true, 0.1, 1)] {
        let mut t = world();
        let m = mob(&mut t.w, 1000, 1000, 400, 0);
        let s = if pc {
            let (_, p) = t.add_pc(FIXTURE_MAP, 1100, 1000);
            t.w.actor_mut(p).unwrap().status.hate_rate = rate;
            p
        } else {
            mob(&mut t.w, 1100, 1000, 400, 0)
        };
        events::on_attacked(&mut t.w, m, s, damage);
        assert_eq!(hate(&t.w, m).unwrap().get(&s.id), Some(&want), "damage {damage}, rate {rate}");
    }
    let mut t = world();
    let m = mob(&mut t.w, 1000, 1000, 400, 0);
    let (_, a) = t.add_pc(FIXTURE_MAP, 1100, 1000);
    let mut partner = ActorPartner::default();
    partner.owner = Some(a);
    let p = place(&mut t.w, Actor::Partner(Box::new(partner)), HandlerKind::Partner, 1100, 1100, 100);
    events::on_attacked(&mut t.w, m, a, 120);
    let o = obj(&t.w, m).unwrap();
    assert_eq!(o.st.hate.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>(), [(a.id, 120)]);
    assert_eq!((o.st.x_pb, o.st.y_pb, o.st.period_ms, o.st.first_attacker), (1000, 1000, 250, Some(a)));
    events::on_attacked(&mut t.w, m, p, 50);
    events::on_attacked(&mut t.w, m, a, 2000);
    let o = obj(&t.w, m).unwrap();
    assert_eq!(o.st.hate.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>(), [(a.id, 2120), (p.id, 50)]);
    assert_eq!(o.st.damage_table.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>(), [(a.id, 1000), (p.id, 50)]);
    assert_eq!(o.st.first_attacker, Some(a));
}

#[test]
fn move_cadence() {
    for (speed, v, hated, want) in [(300, 1.0, false, 666), (300, 0.8, false, 532), (417, 1.13, true, 270), (0, 1.0, false, 1333), (2000, 0.9, true, 200)] {
        assert_eq!(move_period(speed, v, hated), want, "speed {speed}, variance {v}");
    }
    assert_eq!([walk_speed(300, false), walk_speed(300, true), walk_speed(0, false), walk_speed(0, true)], [30, 33, 20, 22]);
}

/// The RUN_AWAY flee point (y normalised with the absolute x) and the failed gate.
#[tokio::test(start_paused = true)]
async fn run_away_point() {
    let mut t = world();
    let m = mob(&mut t.w, 1000, 1000, 400, ai_flag::RUN_AWAY);
    let d = mob(&mut t.w, 1300, 1400, 400, 0);
    t.w.rng_test = RngTest::strict([5, 500]);
    let c = ChaseCmd::new(&mut t.w, m, d);
    assert_eq!((c.x, c.y, c.status), (700, 751, CmdStatus::Init));
    assert_eq!(world_log(&t.w), [(0, 99), (100, 1000)]);
    t.w.rng_test = RngTest::strict([20]);
    let c = ChaseCmd::new(&mut t.w, m, d);
    assert_eq!(c.status, CmdStatus::Finished);
    assert_eq!(world_log(&t.w), [(0, 99)]);
}

/// The mob attack delay.
#[test]
fn tv10_mob_attack_delay() {
    for (aspd, perc, two, want) in [(0, 0.0, false, 1999), (1, 0.0, false, 2000), (500, 0.0, false, 2000), (1060, 0.0, false, 2000), (-1000, 0.0, false, 1998), (300, 1.25, false, 1600), (0, 0.0, true, 2855)] {
        assert_eq!(mob_attack_delay(aspd, two, perc), want, "aspd {aspd}");
    }
}

/// The `current_target` scan (restart after removal, Through kept as best) through one attack update.
#[tokio::test(start_paused = true)]
async fn tv12_current_target() {
    const GONE: ActorId = ActorId(0x7FFF_0000);
    // (hate values, index of the missing actor, Through on index, expected index, hate indexes after)
    type Row = (&'static [u32], Option<usize>, Option<usize>, usize, &'static [usize]);
    let rows: [Row; 5] = [
        (&[50, 80, 80, 200], None, None, 3, &[0, 1, 2, 3]),
        (&[50, 80, 90, 70], Some(2), None, 1, &[0, 1, 3]),
        (&[50, 60, 90, 100], Some(2), None, 1, &[0, 1, 3]),
        (&[500, 80, 90], Some(0), None, 1, &[1, 2]),
        (&[5, 80, 90], None, Some(2), 2, &[0, 1]),
    ];
    for (vals, missing, through, want, after) in rows {
        let mut t = world();
        let m = mob(&mut t.w, 1000, 1000, 0, 0);
        let ids: Vec<ActorKey> = (0..vals.len())
            .map(|i| {
                if Some(i) == missing {
                    ActorKey { id: GONE, generation: 0 }
                } else {
                    place(&mut t.w, Actor::Mob(Box::<ActorMob>::default()), HandlerKind::Null, 1100, 1000, 100)
                }
            })
            .collect();
        if let Some(i) = through {
            additions::apply(&mut t.w, ids[i], Buff::new(AdditionCore::new("Through", BaseKind::Other, None, 60_000, 60_000), Class::Other));
        }
        for (k, v) in ids.iter().zip(vals) {
            hate_mut(&mut t.w, m).unwrap().insert(k.id, *v);
        }
        let mut a = obj_mut(&mut t.w, m).unwrap().commands.attack.take().unwrap();
        let got = a.current_target(&mut t.w, m);
        assert_eq!(got.map(|k| k.id), Some(ids[want].id), "{vals:?}");
        let keys: Vec<_> = hate(&t.w, m).unwrap().keys().copied().collect();
        assert_eq!(keys, after.iter().map(|&i| ids[i].id).collect::<Vec<_>>(), "{vals:?}");
    }
    let mut d = lumeris_db::actor::SlotDict::new();
    for k in [10, 11] {
        d.insert(k, ());
    }
    d.remove(&10);
    for k in [14, 15] {
        d.insert(k, ());
    }
    assert_eq!(d.keys().copied().collect::<Vec<_>>(), [14, 11, 15]);
}

/// The engaged tick: in range the MobAttack starts, at 301 a chase is added.
#[tokio::test(start_paused = true)]
async fn engaged_tick() {
    for (dist, attack) in [(250, true), (301, false)] {
        let mut t = world();
        let m = mob(&mut t.w, 1000, 1000, 400, ai_flag::ACTIVE);
        t.w.resolve_mut(m).unwrap().actor.as_mob_mut().unwrap().mob_range = 1.0;
        let (_, a) = t.add_pc(FIXTURE_MAP, 1000 + dist, 1000);
        t.w.actor_mut(a).unwrap().hp = 100;
        let o = obj_mut(&mut t.w, m).unwrap();
        o.st.hate.insert(a.id, 20);
        o.last_skill_cast = Instant::now() - Duration::from_secs(3);
        t.w.rng_test = RngTest::strict([50]);
        tick::callback(&mut t.w, m);
        assert_eq!(world_log(&t.w), [(0, 99)]);
        let o = obj(&t.w, m).unwrap();
        assert_eq!((o.st.period_ms, o.activity, o.st.attack_target), (250, Activity::Busy, Some(a)));
        assert_eq!(o.commands.attack.as_ref().unwrap().task_active(&t.w), attack);
        assert_eq!(o.commands.has_chase(), !attack);
        assert_eq!(o.is_moving(), !attack, "jitter only when not moving");
    }
}

#[tokio::test(start_paused = true)]
async fn activity_periods() {
    let mut t = world();
    let m = mob(&mut t.w, 1000, 1000, 400, 0);
    script(&mut t.w, m, &[2500]);
    let mut got = vec![];
    for a in [Activity::Busy, Activity::Lazy, Activity::Idle] {
        set_activity(&mut t.w, m, a);
        got.push(obj(&t.w, m).unwrap().st.period_ms);
    }
    assert_eq!(got, [250, 2500, 1000]);
    t.w.actor_mut(m).unwrap().set_speed(0);
    for a in [Activity::Busy, Activity::Lazy, Activity::Idle] {
        set_activity(&mut t.w, m, a);
        assert_eq!(obj(&t.w, m).unwrap().st.period_ms, 1000);
    }
    let n = place(&mut t.w, Actor::Mob(Box::default()), HandlerKind::Mob, 1000, 1000, 10);
    t.w.actor_mut(n).unwrap().set_speed(400);
    events::init_spawned(&mut t.w, n, SpawnAi::default());
    t.w.rng_test = RngTest::strict([7000]);
    set_activity(&mut t.w, n, Activity::Lazy);
    assert_eq!(obj(&t.w, n).unwrap().st.period_ms, 7000);
    assert_eq!(world_log(&t.w), [(3000, 8000)]);
}

#[tokio::test(start_paused = true)]
async fn tv17_used_time() {
    let now = Instant::now();
    let at = |ms: u64| Some((now - Duration::from_millis(ms)).into_std());
    assert_eq!(used_time(None, now), i32::MIN);
    assert_eq!(used_time(at(900), now), 0);
    assert_eq!(used_time(at(1000), now), 1);
}

/// The runner keeps list order (registration order, not key order), mirrors every due and never wakes
/// sooner than 10 ms after a pass.
#[tokio::test(start_paused = true)]
async fn runner_order_due_mirror_quantum() {
    let mut t = world();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 1000, 1000);
    t.w.actor_mut(pc).unwrap().hp = 100;
    let mobs: Vec<_> = (0..3)
        .map(|i| {
            let m = mob(&mut t.w, 1100 + i * 20, 1000, 400, 0);
            t.w.resolve_mut(m).unwrap().actor.as_mob_mut().unwrap().mob_range = 1.0;
            m
        })
        .collect();
    let order = [mobs[2], mobs[0], mobs[1]];
    for &m in &order {
        events::start(&mut t.w, m);
        let o = obj_mut(&mut t.w, m).unwrap();
        o.st.hate.insert(pc.id, 20);
        o.rng.script.extend([40]);
    }
    let now = Instant::now() + Duration::from_secs(7);
    let next = runner::tick_map(&mut t.w, FIXTURE_MAP, now);
    let r = &runner::ext(&t.w).unwrap().runners[&FIXTURE_MAP];
    assert_eq!(r.ais, order);
    let ids: Vec<_> = order
        .iter()
        .map(|&m| obj(&t.w, m).unwrap().commands.attack.as_ref().unwrap().task.as_ref().unwrap().id.unwrap().idx)
        .collect();
    assert!(ids.is_sorted(), "MobAttack tasks created in list order: {ids:?}");
    let dues: Vec<_> = order.iter().map(|&m| Some(obj(&t.w, m).unwrap().next_update)).collect();
    assert_eq!(r.due, dues);
    let soonest = dues.iter().flatten().min().copied().unwrap();
    assert_eq!(next, Some(soonest.max(now + Duration::from_millis(runner::AI_WAKE_QUANTUM_MS))));
    // a pulled-forward AI (a hit sets next_update = now) waits for the 10 ms quantum
    set_next_update(&mut t.w, order[1], now);
    let next = runner::tick_map(&mut t.w, FIXTURE_MAP, now + Duration::from_millis(1));
    assert_eq!(next, Some(now + Duration::from_millis(11)));
    // re-registering does not duplicate; a paused AI leaves the list on the next pass
    events::pause(&mut t.w, order[0]);
    runner::register(&mut t.w, FIXTURE_MAP, order[1], now);
    runner::tick_map(&mut t.w, FIXTURE_MAP, now + Duration::from_millis(20));
    assert_eq!(runner::ext(&t.w).unwrap().runners[&FIXTURE_MAP].ais, [order[1], order[2]]);
}

/// An AI re-registered on another map is not ticked from its old runner's stale mirror (which no
/// `set_next_update` reaches any more and would fire on every wake).
#[tokio::test(start_paused = true)]
async fn runner_stale_entry_not_ticked() {
    let mut t = world();
    // a PC keeps the map awake (a dormant runner skips the pass)
    t.add_pc(FIXTURE_MAP, 5000, 5000);
    let m = mob(&mut t.w, 1100, 1000, 400, 0);
    events::start(&mut t.w, m);
    let now = Instant::now() + Duration::from_secs(7);
    runner::tick_map(&mut t.w, FIXTURE_MAP, now);
    let other = FIXTURE_MAP + 1;
    runner::register(&mut t.w, other, m, now);
    runner::tick_map(&mut t.w, other, now);
    assert_eq!(obj(&t.w, m).unwrap().slot, Some((other, 0)));
    let later = now + Duration::from_secs(60);
    runner::tick_map(&mut t.w, FIXTURE_MAP, later);
    assert_eq!(runner::ext(&t.w).unwrap().runners[&FIXTURE_MAP].due, [None]);
}

/// Skill 3055: the target is looked up only for a PC caster, so a non-PC caster with no `d_actor` on the map does
/// not fail (the HATE_MAGIC block still runs); a PC caster with no `d_actor` does.
#[tokio::test(start_paused = true)]
async fn seen_3055_dactor_deref_only_for_pc_caster() {
    use lumeris_db::skill::data::{Skill, SkillData, skill_flags};
    use lumeris_map_core::events::SkillArg;
    let mut t = world();
    let m = mob(&mut t.w, 1000, 1000, 400, 0);
    let caster = mob(&mut t.w, 1100, 1000, 400, 0);
    let (_, pc) = t.add_pc(FIXTURE_MAP, 1200, 1000);
    let skill = Skill { data: Arc::new(SkillData { id: 3055, flag: skill_flags::MAGIC, ..Default::default() }), ..Default::default() };
    let arg = |s: ActorKey| SkillArg { s_actor: s.id.0, d_actor: 0x0DEA_D000, skill: Some(skill.clone()), ..Default::default() };
    assert!(events::on_seen_skill_use(&mut t.w, m, &arg(caster)).is_ok());
    assert!(events::on_seen_skill_use(&mut t.w, m, &arg(pc)).is_err());
}

/// The wander cell clamp keeps the low byte of `width - 1`.
#[test]
fn wander_cell_clamp() {
    use super::tick::clamp_cell;
    assert_eq!((clamp_cell(99, 100), clamp_cell(100, 100), clamp_cell(200, 100)), (99, 99, 99));
    assert_eq!((clamp_cell(0, 0), clamp_cell(255, 256)), (255, 255));
}

/// A runner proxy lost to a panic is rebuilt on the next wake instead of stopping the map's AI for good.
#[tokio::test(start_paused = true)]
async fn runner_rebuilds_lost_proxy() {
    let mut t = world();
    let m = mob(&mut t.w, 1100, 1000, 400, 0);
    events::start(&mut t.w, m);
    t.w.ai_runners.remove(&FIXTURE_MAP);
    t.advance(2_000).await;
    assert!(t.w.ai_runners.contains_key(&FIXTURE_MAP));
    assert_eq!(runner::ext(&t.w).unwrap().runners[&FIXTURE_MAP].ais, [m]);
}

/// Dormant maps: a map with no PC, partner, pet or golem runs no AI callback (43k idle mobs wandering for
/// nobody burned a core); the first PC on the map wakes the runner and the AIs tick again.
#[tokio::test(start_paused = true)]
async fn runner_dormant_without_players() {
    let mut t = world();
    let m = mob(&mut t.w, 1100, 1000, 400, ai_flag::NO_MOVE);
    events::start(&mut t.w, m);
    let due = obj(&t.w, m).unwrap().next_update;
    t.advance(60_000).await;
    assert_eq!(obj(&t.w, m).unwrap().next_update, due, "no AI callback on a map without players");
    t.add_pc(FIXTURE_MAP, 1000, 1000);
    t.advance(15_000).await;
    assert!(obj(&t.w, m).unwrap().next_update > Instant::now() - Duration::from_secs(10), "the first PC wakes the AIs");
}

/// Waking a dormant map re-seeds only the dues that went stale: a hit landed before the runner's poll keeps its
/// immediate due (it is answered at once) and is not pushed out by the 1-6 s wake spread.
#[tokio::test(start_paused = true)]
async fn runner_dormant_wake_keeps_event_due() {
    let mut t = world();
    let m = mob(&mut t.w, 1100, 1000, 400, ai_flag::NO_MOVE);
    t.w.resolve_mut(m).unwrap().actor.as_mob_mut().unwrap().mob_range = 1.0;
    events::start(&mut t.w, m);
    t.advance(60_000).await;
    let (_, pc) = t.add_pc(FIXTURE_MAP, 1000, 1000);
    t.w.actor_mut(pc).unwrap().hp = 100;
    events::on_attacked(&mut t.w, m, pc, 100);
    t.w.rng_test = RngTest::strict([50]);
    runner::tick_map(&mut t.w, FIXTURE_MAP, Instant::now() + Duration::from_millis(1));
    assert_eq!(world_log(&t.w), [(0, 99)], "the hit's callback ran on wake (its attack roll)");
}
