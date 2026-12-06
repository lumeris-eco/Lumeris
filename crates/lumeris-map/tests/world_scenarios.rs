//! World scenarios with the full registry, the real mob and partner AI and the game data:
//! PC cast kill and cancel, mob aggro/chase/attack/leash, partner fight with an act-cube cast and master death,
//! additions across map change and logout, the Rebone → Zombie death order, `death_penalty` / `process_wrp`, and a
//! determinism check (same seed and inputs → byte-identical packet streams). Each test skips without the game data.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::{DataConfig, DataRoot, GameData, gd};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, ItemType};
use lumeris_db::map::MapFlags;
use lumeris_db::mob::AiMode;
use lumeris_db::partner::cube::PartnerCubeType;
use lumeris_db::persist::{PartnerRecord, PartnerRow};
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::hooks::{SpawnAi, hooks, install};
use lumeris_map_core::ids::SessionId;
use lumeris_map_core::partner::{partner as pt, partner_on_master_attack, with_partner_ai};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, op};
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::rng::RngTest;
use lumeris_map_core::world::spatial::get_length_d;

/// A copy of the fixture map flagged WRP (`process_wrp` runs only there).
const WRP_MAP: u32 = 10023998;
/// A second copy of the fixture map for the map change.
const OTHER_MAP: u32 = 10023997;
/// A copy of the fixture map flagged Dominion (the unsaved 10500 grant).
const DOMINION_MAP: u32 = 10023996;

const ATTACK: u16 = 0x0FA1;
const BUFF_CHANGE: u16 = 0x157C;
const HPMPSP: u16 = 0x021C;
const CAST_RESULT: u16 = 0x1389;
const SKILL_ACTIVE: u16 = 0x1392;
const SKILL_CANCEL: u16 = 0x138A;

/// The game data plus the fixture maps and a 1500 ms cast time for 2177, installed once for this binary. False
/// without the game data directory.
fn data() -> bool {
    static READY: OnceLock<bool> = OnceLock::new();
    *READY.get_or_init(|| {
        let Some(bin) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("run")).find(|b| b.join("DB").is_dir())
        else {
            eprintln!("run/ missing: scenarios skipped");
            return false;
        };
        let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").expect("encodings");
        let mut data = GameData::load(&DataRoot::new(bin), &cfg).expect("run loads").0;
        let info = fixture().maps.maps.remove(&FIXTURE_MAP).expect("fixture map");
        for (id, flags) in [(WRP_MAP, MapFlags::WRP), (OTHER_MAP, MapFlags::default()), (DOMINION_MAP, MapFlags::DOMINION)] {
            data.maps.maps.insert(id, lumeris_db::map::MapInfo { id, flags, ..info.clone() });
        }
        data.maps.maps.insert(FIXTURE_MAP, info);
        data.skills.apply_timing_csv("2177,1500,1000\n", "test");
        lumeris_db::data::install(data);
        true
    })
}

/// The world with the full registry and the three maps loaded; `None` without the game data.
fn world() -> Option<TestWorld> {
    if !data() {
        return None;
    }
    install(lumeris_skill::install(&[lumeris_skill_defs_1::ROWS, lumeris_skill_defs_2::ROWS, lumeris_skill_defs_3::ROWS]));
    let mut t = TestWorld::new();
    lumeris_map_core::world::instance::load_maps(&mut t.w, &[FIXTURE_MAP, WRP_MAP, OTHER_MAP, DOMINION_MAP]);
    Some(t)
}

/// An AI mob registered on `map` at (x, y), as `combat::mob` spawns it, with its AI started.
fn mob(t: &mut TestWorld, map: u32, (x, y): (i16, i16), hp: u32, atk: u16) -> ActorKey {
    let mut a = Actor::Mob(Box::default());
    (a.map_id, a.x, a.y, a.hp, a.max_hp, a.sight_range) = (map, x, y, hp, hp, 2500);
    (a.status.min_atk1, a.status.max_atk1, a.status.hit_melee) = (atk, atk, 1000);
    a.set_speed(400);
    if let Some(m) = a.as_mob_mut() {
        m.mob_range = 1.0;
    }
    let k = insert_actor(&mut t.w, a, HandlerKind::Mob);
    let spawn = SpawnAi { mode_override: Some(Arc::new(AiMode::default())), x_spawn: x, y_spawn: y, ..Default::default() };
    (hooks().ai.init_spawned)(&mut t.w, k, spawn);
    register_actor(&mut t.w, k, map);
    let k = current_key(&t.w, k).expect("mob");
    t.w.actor_mut(k).expect("mob").invisible = false;
    (hooks().ai.start)(&mut t.w, k);
    k
}

/// A visible PC with 1000 HP/MP/SP at (x, y) on `map` who learned `skills` at lv 1.
fn pc(t: &mut TestWorld, map: u32, (x, y): (i16, i16), skills: &[u32]) -> (SessionId, ActorKey) {
    let (sid, k) = t.add_pc(map, x, y);
    let p = t.w.pc_mut(k).expect("pc");
    (p.hp, p.max_hp, p.mp, p.max_mp, p.sp, p.max_sp) = (1000, 1000, 1000, 1000, 1000, 1000);
    p.invisible = false;
    for &id in skills {
        p.skills.insert(id, gd().skills.get_skill(id, 1).expect("skill lv1"));
    }
    t.sent(sid);
    (sid, k)
}

fn id(t: &TestWorld, k: ActorKey) -> u32 {
    t.w.actor(k).expect("actor").actor_id.0
}

fn cast_packet(skill: u16, target: u32, random: i16) -> Vec<u8> {
    let mut p = vec![0x13, 0x87];
    p.extend(skill.to_be_bytes());
    p.extend(target.to_be_bytes());
    p.extend([0, 0, 1]);
    p.extend(random.to_be_bytes());
    p
}

/// The draws of one PC→mob 2177 (no crit `rnd(1,100)` 100, hit 1, no avoid 100, no wear 6000, the Stiff roll at
/// rate 20: 0); later draws come from the seeded world RNG.
fn hit_script() -> RngTest {
    RngTest { script: [100, 1, 100, 6000, 0].into(), ..Default::default() }
}

fn dead_or_gone(t: &TestWorld, k: ActorKey) -> bool {
    t.w.resolve(k).is_none_or(|a| a.actor.hp == 0 || a.actor.buff.test(BuffFlag::Dead))
}

/// PC kills a mob with 2177: the cast lands after its cast time, the mob dies, the caster loses no EXP (a mob kill
/// takes no death penalty) and the SKILL broadcast still closes the cast.
#[tokio::test(start_paused = true)]
async fn pc_cast_kills_a_mob() {
    let Some(mut t) = world() else { return };
    let m = mob(&mut t, FIXTURE_MAP, (10150, 10050), 1, 0);
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (10050, 10050), &[2177]);
    t.w.pc_mut(p).expect("pc").status.min_atk1 = 50;
    t.w.pc_mut(p).expect("pc").status.max_atk1 = 50;
    let cexp = t.w.pc(p).expect("pc").cexp;
    t.w.rng_test = hit_script();
    let mid = id(&t, m);
    t.packet(sid, &cast_packet(2177, mid, 1)).expect("cast");
    assert_eq!(t.sent(sid).iter().find(|r| op(r) == CAST_RESULT).map(|r| r[4]), Some(0), "cast accepted");
    assert!(!dead_or_gone(&t, m), "nothing lands before the cast time");
    t.advance(1600).await;
    let ops = t.ops(sid);
    assert!(ops.contains(&SKILL_ACTIVE), "no 0x1392: {ops:04X?}");
    assert!(dead_or_gone(&t, m), "the mob survived 2177");
    assert_eq!(t.w.pc(p).expect("pc").cexp, cexp, "no death_penalty on a mob kill");
    assert!(!t.w.task_names().iter().any(|n| n == "SkillCast"));
}

/// A Stiff landing on the caster mid-cast (> 200 ms left) cancels it: SKILL_CANCEL goes out, the SkillCast task is
/// gone, and neither the damage nor the 0x1392 broadcast ever happens.
#[tokio::test(start_paused = true)]
async fn pc_cast_is_cancelled_by_stiff() {
    let Some(mut t) = world() else { return };
    let m = mob(&mut t, FIXTURE_MAP, (10150, 10050), 100_000, 0);
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (10050, 10050), &[2177]);
    t.w.rng_test = hit_script();
    let mid = id(&t, m);
    t.packet(sid, &cast_packet(2177, mid, 1)).expect("cast");
    t.sent(sid);
    t.advance(500).await;
    t.step(|w| {
        let b = concrete::stiff(w, None, p, 3000);
        additions::apply(w, p, b);
    });
    assert!(!t.w.task_names().iter().any(|n| n == "SkillCast"), "the cast is still running");
    t.advance(1500).await;
    let ops = t.ops(sid);
    assert!(ops.contains(&SKILL_CANCEL), "no SKILL_CANCEL: {ops:04X?}");
    assert!(!ops.contains(&SKILL_ACTIVE), "the cancelled cast landed: {ops:04X?}");
    assert_eq!(t.w.actor(m).expect("mob").hp, 100_000);
    assert!(!additions::has(&t.w, m, "Stiff"));
}

/// The other side of the 200 ms gate in `cancel_skill_cast`: a Stiff with 100 ms of cast time left keeps the cast,
/// which lands; SKILL_CANCEL still goes out (it is sent whenever a SkillCast task exists).
#[tokio::test(start_paused = true)]
async fn pc_cast_survives_stiff_in_last_200_ms() {
    let Some(mut t) = world() else { return };
    let m = mob(&mut t, FIXTURE_MAP, (10150, 10050), 100_000, 0);
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (10050, 10050), &[2177]);
    t.w.rng_test = hit_script();
    let mid = id(&t, m);
    t.packet(sid, &cast_packet(2177, mid, 1)).expect("cast");
    t.sent(sid);
    let task = *t.w.actor_rt(p).expect("rt").tasks.get("SkillCast").expect("casting");
    let left = t.w.task_next(task).expect("due").saturating_duration_since(tokio::time::Instant::now());
    t.advance(u64::try_from(left.as_millis()).unwrap_or(0) - 100).await;
    t.step(|w| {
        let b = concrete::stiff(w, None, p, 3000);
        additions::apply(w, p, b);
    });
    assert!(t.w.task_names().iter().any(|n| n == "SkillCast"), "cancelled inside the last 200 ms");
    t.advance(200).await;
    let ops = t.ops(sid);
    assert!(ops.contains(&SKILL_CANCEL), "the server broadcasts SKILL_CANCEL here too: {ops:04X?}");
    assert!(ops.contains(&SKILL_ACTIVE), "the cast never landed: {ops:04X?}");
}

/// Mob aggro → chase → MobAttack → leash with the full registry: hit once, the mob closes in and swings (ATTACK
/// packets reach the PC), and 60 s later a fled target sends it home healed with an empty hate table.
#[tokio::test(start_paused = true)]
async fn mob_aggro_chase_attack_leash() {
    let Some(mut t) = world() else { return };
    let m = mob(&mut t, FIXTURE_MAP, (1000, 1000), 1000, 1);
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (2500, 1000), &[]);
    (t.w.pc_mut(p).expect("pc").hp, t.w.pc_mut(p).expect("pc").max_hp) = (1_000_000, 1_000_000);
    t.step(|w| (hooks().ai.on_attacked)(w, m, p, 10));
    assert_eq!(lumeris_skill::mob_ai::hate(&t.w, m).expect("ai").get(&p.id), Some(&10));

    let mut swung = false;
    for _ in 0..80 {
        t.advance(250).await;
        if t.ops(sid).contains(&ATTACK) {
            swung = true;
            break;
        }
    }
    assert!(swung, "the mob never swung");
    let (a, b) = (t.w.actor(m).expect("mob"), t.w.actor(p).expect("pc"));
    assert!(get_length_d(a.x, a.y, b.x, b.y) <= 300.0, "swung out of range");

    t.advance(61_000).await;
    t.w.actor_mut(p).expect("pc").x = 9000;
    t.w.actor_mut(m).expect("mob").hp = 500;
    let mut leashed = false;
    for _ in 0..20 {
        t.advance(250).await;
        if lumeris_skill::mob_ai::hate(&t.w, m).expect("ai").is_empty() {
            leashed = true;
            break;
        }
    }
    assert!(leashed, "the mob never leashed");
    let a = t.w.actor(m).expect("mob");
    assert_eq!((a.x, a.y, a.hp), (1000, 1000, 1000));
}

/// A real PARTNER item whose pet has partner data, and an active-skill cube whose lv-1 skill the partner can cast
/// on a mob next to it (single target, physical, no MP/SP cost).
fn partner_item_and_cube() -> Option<(u32, u32, u16, u32)> {
    let item = gd().items.items.iter().find(|i| i.item_type == ItemType::PARTNER && gd().partners.get_partner_data(i.pet_id).is_some())?;
    let cube = gd().partners.cubes.by_unique().find(|c| {
        c.kind() == Some(PartnerCubeType::ActiveSkill)
            && gd().skills.get_skill(c.skill_id, 1).is_some_and(|s| {
                s.data.target == 2 && s.data.range >= 2 && s.data.mp == 0 && s.data.sp == 0 && s.data.cast_time <= 0 && s.attack() && !s.magical() && !s.support()
            })
    })?;
    Some((item.id, item.pet_id, cube.unique_id, cube.skill_id))
}

/// Partner fight: the summoned partner (real `send_partner`, AI started) engages the master's target and swings, and
/// casts its equipped act-cube skill on the mob. The master's death does not pause the AI: it keeps ticking (the
/// only owner-HP gate skips a move step); the pause comes from `delete_partner` at the master's
/// logout, which removes the partner.
#[tokio::test(start_paused = true)]
async fn partner_fights_casts_act_cube_and_master_dies() {
    let Some(mut t) = world() else { return };
    let Some((item_id, pet_id, cube, skill)) = partner_item_and_cube() else {
        eprintln!("no partner item / act cube in run: skipped");
        return;
    };
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (10050, 10050), &[]);
    t.w.pc_mut(p).expect("pc").sight_range = 3000;
    let mut it = gd().items.items.new_item(item_id, true);
    it.actor_partner_id = 4242;
    let items = &gd().items.items;
    let pcm = t.w.pc_mut(p).expect("pc");
    pcm.inventory.add_item(ContainerType::Pet, it, items).expect("pet slot");
    let slot = pcm.inventory.last_item().expect("slot");
    let mut row = PartnerRow::new_for_item(gd().partners.get_partner_data(pet_id).expect("partner data"));
    row.apid = 4242;
    t.w.partner.store.insert(4242, PartnerRecord { row, ..Default::default() });
    t.step(|w| pt::send_partner(w, p, slot));
    let k = t.w.pc(p).expect("pc").partner.expect("summoned");
    assert!(with_partner_ai(&mut t.w, k, |ai, _| ai.activated()).unwrap_or(false), "AI started at summon");

    // the act cube, then rate 100 so the 10 s skill roll always passes
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).expect("partner").equipcubes_activeskill = vec![cube];
    t.step(|w| pt::set_partner_skills(w, k));
    let list = with_partner_ai(&mut t.w, k, |ai, _| {
        ai.mode_mut().event_attacking_skill_rate = 100;
        ai.mode_mut().event_attacking.clone()
    });
    assert_eq!(list, Some(vec![(skill, 20)]), "set_partner_skills");

    let (px, py) = t.w.actor(k).map(|a| (a.x, a.y)).expect("partner");
    let m = mob(&mut t, FIXTURE_MAP, (px + 100, py), 1_000_000, 0);
    t.step(|w| partner_on_master_attack(w, k, m));
    t.sent(sid);
    let mut cast = false;
    for _ in 0..30 {
        t.advance(1000).await;
        if t.sent(sid).iter().any(|r| op(r) == SKILL_ACTIVE && u16::from_be_bytes([r[2], r[3]]) as u32 == skill) {
            cast = true;
            break;
        }
    }
    assert!(cast, "the partner never cast its act-cube skill {skill}");
    t.advance(3000).await;
    assert!(t.ops(sid).contains(&ATTACK), "PartnerAttack never swung");
    assert!(t.w.actor(m).expect("mob").hp < 1_000_000, "the mob took no damage");

    // master death: HP 0 + Dead; the partner AI keeps running
    t.step(|w| {
        let a = w.actor_mut(p).expect("pc");
        a.hp = 0;
        a.buff.set(BuffFlag::Dead, true);
    });
    t.advance(5000).await;
    assert!(t.w.resolve(k).is_some(), "the partner is still out");
    assert!(with_partner_ai(&mut t.w, k, |ai, _| ai.activated()).is_some(), "the AI is back in rt after its ticks");

    t.step(|w| lumeris_map_core::core::disconnect::logout(w, sid));
    assert!(t.w.resolve(k).is_none(), "the master's logout removes the partner");
    let tasks_before = t.w.task_names().len();
    t.advance(2000).await;
    assert!(t.w.task_names().len() <= tasks_before, "no partner task re-armed after the logout");
}

/// Additions keep running across a map change and end at logout: FireShield (3107 on self) is still on the PC
/// after the warp and runs out at its own end time there; a fresh one is ended by the logout's `clear_task_addition`
/// (its timer task is gone with the actor).
#[tokio::test(start_paused = true)]
async fn additions_across_map_change_and_logout() {
    let Some(mut t) = world() else { return };
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (10050, 10050), &[3107]);
    let pid = id(&t, p);
    t.packet(sid, &cast_packet(3107, pid, 1)).expect("cast");
    t.advance(5000).await;
    assert!(additions::has(&t.w, p, "FireShield"), "FireShield applied");
    let end = additions::get(&t.w, p, "FireShield").and_then(|b| b.core.end_time).expect("timed");

    t.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, p, OTHER_MAP, 1000, 1000, false));
    let p = current_key(&t.w, p).expect("pc after the warp");
    t.packet(sid, &[0x11, 0xFE]).expect("C_MAP_LOADED");
    assert_eq!(t.w.actor(p).expect("pc").map_id, OTHER_MAP);
    assert!(additions::has(&t.w, p, "FireShield"), "a map change keeps additions");
    let left = end.saturating_duration_since(tokio::time::Instant::now());
    t.advance(u64::try_from(left.as_millis()).unwrap_or(0) + 1000).await;
    assert!(!additions::has(&t.w, p, "FireShield"), "it ended at its end time on the new map");

    let pid = id(&t, p);
    t.packet(sid, &cast_packet(3107, pid, 2)).expect("cast again");
    t.advance(5000).await;
    assert!(additions::has(&t.w, p, "FireShield"), "second FireShield");
    let tasks = t.w.task_names().len();
    t.step(|w| lumeris_map_core::core::disconnect::logout(w, sid));
    assert!(t.w.resolve(p).is_none(), "the PC is disposed");
    assert!(t.w.task_names().len() < tasks, "the addition timer ended with the actor");
    t.advance(120_000).await;
}

/// Rebone → Zombie: the PC kills a Rebone mob with 2177, it revives as a Zombie, and
/// the Zombie self-kill reaches the viewer as BUFF_CHANGE (Dead) → BUFF_CHANGE (Zombie off) → HPMPSP; by design the
/// self-kill does not remove the mob, which stays at HP 0 / Dead on the map.
#[tokio::test(start_paused = true)]
async fn rebone_zombie_death_order() {
    let Some(mut t) = world() else { return };
    let m = mob(&mut t, FIXTURE_MAP, (10150, 10050), 1000, 0);
    t.w.actor_mut(m).expect("mob").hp = 1;
    t.step(|w| additions::apply(w, m, concrete::other_addition(None, "Rebone", 600_000)));
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (10050, 10050), &[2177]);
    t.w.pc_mut(p).expect("pc").status.min_atk1 = 50;
    t.w.pc_mut(p).expect("pc").status.max_atk1 = 50;
    t.w.rng_test = hit_script();
    let mid = id(&t, m);
    t.packet(sid, &cast_packet(2177, mid, 1)).expect("cast");
    t.advance(1600).await;
    assert!(additions::has(&t.w, m, "Zombie"), "Rebone revived the mob as a Zombie");
    assert!(!t.w.actor(m).expect("mob").buff.test(BuffFlag::Dead));

    // numbers: MaxHP 1000, HP 30 → the next tick takes 20, the one after kills. The AI is paused first: the
    // revived mob walks home and a leash would heal it
    t.step(|w| {
        (hooks().ai.pause)(w, m);
        let a = w.actor_mut(m).expect("mob");
        (a.hp, a.max_hp) = (30, 1000);
    });
    t.sent(sid);
    let mut killed = false;
    for _ in 0..4 {
        t.advance(10_000).await;
        if t.w.actor(m).is_ok_and(|a| a.hp == 0) {
            killed = true;
            break;
        }
    }
    assert!(killed, "the Zombie never killed its mob");
    let sent: Vec<Vec<u8>> = t.sent(sid).into_iter().filter(|r| [BUFF_CHANGE, HPMPSP].contains(&op(r))).collect();
    let ops: Vec<u16> = sent.iter().map(|r| op(r)).collect();
    assert!(ops.ends_with(&[BUFF_CHANGE, BUFF_CHANGE, HPMPSP]), "Zombie death order: {ops:04X?}");
    // contents: word 0 bit 9 Dead set in both, word 5 bit 0 Zombie set then cleared
    let word = |r: &Vec<u8>, i: usize| u32::from_be_bytes([r[6 + 4 * i], r[7 + 4 * i], r[8 + 4 * i], r[9 + 4 * i]]);
    let bcs = &sent[sent.len() - 3..sent.len() - 1];
    assert_eq!(bcs.iter().map(|r| (word(r, 0) & (1 << 9), word(r, 5) & 1)).collect::<Vec<_>>(), [(1 << 9, 1), (1 << 9, 0)]);
    let a = t.w.actor(m).expect("A23: the dead Zombie stays on the map");
    assert!(a.buff.test(BuffFlag::Dead) && !a.buff.test(BuffFlag::Zombie));
    assert!(!additions::has(&t.w, m, "Zombie"));
}

/// A mob's MobAttack kills a level-10 PC on a field map: `death_penalty` takes the level-10 amounts (6000/5700 →
/// 5794/5659).
#[tokio::test(start_paused = true)]
async fn pc_killed_by_a_mob_takes_death_penalty() {
    let Some(mut t) = world() else { return };
    let m = mob(&mut t, FIXTURE_MAP, (1000, 1000), 100_000, 5000);
    let (_, p) = pc(&mut t, FIXTURE_MAP, (1100, 1000), &[]);
    {
        let pcm = t.w.pc_mut(p).expect("pc");
        pcm.set_level(10);
        pcm.set_job_level1(10);
        (pcm.cexp, pcm.jexp, pcm.hp) = (6000, 5700, 1);
    }
    t.step(|w| (hooks().ai.on_attacked)(w, m, p, 10));
    for _ in 0..120 {
        t.advance(250).await;
        if t.w.actor(p).is_ok_and(|a| a.hp == 0) {
            break;
        }
    }
    let pcm = t.w.pc(p).expect("pc");
    assert_eq!(pcm.hp, 0, "the mob never killed the PC");
    assert!(pcm.buff.test(BuffFlag::Dead));
    assert_eq!((pcm.cexp, pcm.jexp), (5794, 5659), "death_penalty");
}

/// A PC kills another PC on a WRP map: `process_wrp` moves 5 WRP to the killer and takes 2 from the victim
/// (intentional: the gain is always 5).
#[tokio::test(start_paused = true)]
async fn pc_killed_on_a_wrp_map_moves_wrp() {
    let Some(mut t) = world() else { return };
    let (_, a) = pc(&mut t, WRP_MAP, (1000, 1000), &[]);
    let (_, b) = pc(&mut t, WRP_MAP, (1100, 1000), &[]);
    t.w.pc_mut(b).expect("victim").set_wrp(10);
    t.step(|w| lumeris_map_core::combat::damage::cause_damage(w, a, b, 5000, false));
    assert!(t.w.pc(b).expect("victim").buff.test(BuffFlag::Dead));
    assert_eq!((t.w.pc(a).expect("killer").wrp(), t.w.pc(b).expect("victim").wrp()), (5, 8));
}

/// One busy run (PC casts 2177 twice on an aggressive mob that chases and swings back) with the world RNG seeded
/// by `TestWorld::new`: every packet sent to the PC, in order.
async fn busy_run() -> Vec<Vec<u8>> {
    let mut t = world().expect("run");
    let m = mob(&mut t, FIXTURE_MAP, (10450, 10050), 100_000, 5);
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (10050, 10050), &[2177]);
    (t.w.pc_mut(p).expect("pc").hp, t.w.pc_mut(p).expect("pc").max_hp) = (1_000_000, 1_000_000);
    let mid = id(&t, m);
    let mut out = Vec::new();
    for random in [1, 2] {
        t.packet(sid, &cast_packet(2177, mid, random)).expect("cast");
        t.advance(6000).await;
        out.extend(t.sent(sid));
    }
    t.advance(20_000).await;
    out.extend(t.sent(sid));
    out
}

/// Determinism: the same seed and inputs give byte-identical packet streams.
#[tokio::test(start_paused = true)]
async fn same_seed_same_packet_stream() {
    if !data() {
        return;
    }
    let first = busy_run().await;
    let second = busy_run().await;
    assert!(first.iter().any(|r| op(r) == SKILL_ACTIVE) && first.iter().any(|r| op(r) == ATTACK), "the run is busy");
    assert_eq!(first.len(), second.len());
    for (i, (a, b)) in first.iter().zip(&second).enumerate() {
        assert_eq!(a, b, "packet {i} differs");
    }
}

/// map-loaded on a Dominion map with WRP rank <= 10 grants 10500 as an unsaved skill and a map without the flag
/// takes it away; a possessing PC gets PossessionRecover.
#[tokio::test(start_paused = true)]
async fn map_loaded_grants_dominion_skill_and_possession_recover() {
    use lumeris_map_core::world::map_change::send_actor_to_map;
    let Some(mut t) = world() else { return };
    let (sid, p) = pc(&mut t, FIXTURE_MAP, (10050, 10050), &[]);
    t.step(|w| send_actor_to_map(w, p, DOMINION_MAP, 1000, 1000, false));
    let p = current_key(&t.w, p).expect("pc after the warp");
    let pc = t.w.pc_mut(p).expect("pc");
    (pc.wrp_ranking, pc.possession_target) = (3, 1);
    t.packet(sid, &[0x11, 0xFE]).expect("C_MAP_LOADED");
    let sk = t.w.pc(p).expect("pc").skills.get(&10500).expect("10500 granted");
    assert!(sk.no_save && sk.level == 1);
    assert!(!t.w.pc(p).expect("pc").skills.contains_key(&2457), "no ODWar map");
    assert!(t.w.task_names().iter().any(|n| n == "PossessionRecover"));

    t.w.pc_mut(p).expect("pc").possession_target = 0;
    t.step(|w| send_actor_to_map(w, p, OTHER_MAP, 1000, 1000, false));
    let p = current_key(&t.w, p).expect("pc after the second warp");
    t.packet(sid, &[0x11, 0xFE]).expect("C_MAP_LOADED");
    assert!(!t.w.pc(p).expect("pc").skills.contains_key(&10500), "removed off the Dominion map");
}
