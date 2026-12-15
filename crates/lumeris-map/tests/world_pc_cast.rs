//! World test: a PC casts StoneThrow (2177) on a mob with the full registry and the real mob AI:
//! 0x1387 → 0x1389 cast result → cast time → skill body (Stiff BUFF_CHANGE 0x157C, hate on the mob) → 0x1392
//! skill active.

use std::path::Path;
use std::sync::Arc;

use lumeris_db::actor::Actor;
use lumeris_db::data::{DataConfig, DataRoot, GameData, gd};
use lumeris_db::ids::ActorKey;
use lumeris_db::map::MapInfo;
use lumeris_db::mob::AiMode;
use lumeris_map_core::hooks::{SpawnAi, hooks, install};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture};
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_skill::mob_ai::hate;

/// A second map with the fixture layout.
const OTHER_MAP: u32 = 10023997;

fn cast_packet(skill: u16, target: u32, lv: u8) -> Vec<u8> {
    let mut p = vec![0x13, 0x87];
    p.extend(skill.to_be_bytes());
    p.extend(target.to_be_bytes());
    p.extend([0, 0, lv]);
    p.extend(7i16.to_be_bytes());
    p
}

/// The game data with the fixture map (also as `OTHER_MAP`), and a 1500 ms cast time for 2177 and 3054 through `skill_timing.csv` (the effect.ssp
/// value is 0, an instant cast), so the scenario walks the SkillCast task. False without the game data directory.
fn install_data() -> bool {
    let Some(bin) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("run")).find(|b| b.join("DB").is_dir())
    else {
        return false;
    };
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").expect("encodings");
    let mut data = GameData::load(&DataRoot::new(bin), &cfg).expect("run loads").0;
    if let Some(info) = fixture().maps.maps.remove(&FIXTURE_MAP) {
        data.maps.maps.insert(OTHER_MAP, MapInfo { id: OTHER_MAP, ..info.clone() });
        data.maps.maps.insert(FIXTURE_MAP, info);
    }
    data.skills.apply_timing_csv("2177,1500,1000\n3311,1500,1000\n3054,1500,1000\n", "test");
    lumeris_db::data::install(data);
    true
}

/// The world with the full registry, an AI mob at (10150, 10050) and a PC at (10050, 10050) who learned `skills`.
fn setup(skills: &[u32]) -> Option<(TestWorld, lumeris_map_core::ids::SessionId, ActorKey, ActorKey)> {
    if !install_data() {
        eprintln!("run/ missing: skipped");
        return None;
    }
    install(lumeris_skill::install(&[lumeris_skill_defs_1::ROWS, lumeris_skill_defs_2::ROWS, lumeris_skill_defs_3::ROWS]));
    let mut t = TestWorld::new();
    lumeris_map_core::world::instance::load_maps(&mut t.w, &[FIXTURE_MAP]);

    let mut a = Actor::Mob(Box::default());
    (a.map_id, a.x, a.y, a.hp, a.max_hp, a.sight_range) = (FIXTURE_MAP, 10150, 10050, 100_000, 100_000, 1500);
    let mob = insert_actor(&mut t.w, a, HandlerKind::Mob);
    let spawn = SpawnAi { mode_override: Some(Arc::new(AiMode::default())), x_spawn: 10150, y_spawn: 10050, ..Default::default() };
    (hooks().ai.init_spawned)(&mut t.w, mob, spawn);
    register_actor(&mut t.w, mob, FIXTURE_MAP);
    let mob: ActorKey = current_key(&t.w, mob).expect("mob");
    // as `combat::mob` spawns: visible after registration, then the AI starts
    t.w.actor_mut(mob).expect("mob").invisible = false;
    (hooks().ai.start)(&mut t.w, mob);

    let (sid, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.hp, p.max_hp, p.mp, p.max_mp, p.sp, p.max_sp) = (1000, 1000, 1000, 1000, 1000, 1000);
        p.invisible = false;
        for &id in skills {
            p.skills.insert(id, gd().skills.get_skill(id, 1).expect("skill lv1"));
        }
    }
    t.sent(sid);
    Some((t, sid, pc, mob))
}

#[tokio::test(start_paused = true)]
async fn pc_casts_2177_on_a_mob() {
    let Some((mut t, sid, pc, mob)) = setup(&[2177]) else { return };
    let mob_id = t.w.actor(mob).expect("mob").actor_id.0;

    // the Stiff roll (rate 20) always succeeds when every draw is 0; physical draws 0 too (hit, atk 0, no wear)
    t.w.rng_test = lumeris_map_core::world::rng::RngTest { script: std::iter::repeat_n(0, 64).collect(), ..Default::default() };
    t.packet(sid, &cast_packet(2177, mob_id, 1)).expect("cast");
    let sent = t.sent(sid);
    assert_eq!(sent.len(), 1, "only the cast result before the cast time: {sent:02X?}");
    let r = &sent[0];
    assert_eq!((lumeris_map_core::testkit::op(r), r[4]), (0x1389, 0), "cast accepted");
    let ct = u32::from_be_bytes([r[9], r[10], r[11], r[12]]);
    assert!(ct > 0 && ct <= 1500, "cast time {ct}");
    assert!(t.w.task_names().iter().any(|n| n == "SkillCast"));

    t.advance(1600).await;
    let ops = t.ops(sid);
    // order: the skill body (damage, Stiff's BUFF_CHANGE) runs inside the SkillCast task, then the SKILL broadcast
    let active = ops.iter().position(|&o| o == 0x1392).unwrap_or_else(|| panic!("no 0x1392: {ops:04X?}"));
    let buff = ops.iter().rposition(|&o| o == 0x157C).unwrap_or_else(|| panic!("no Stiff BUFF_CHANGE: {ops:04X?}"));
    assert!(buff < active && active == ops.len() - 1, "order: {ops:04X?}");
    assert!(lumeris_map_core::combat::additions::has(&t.w, mob, "Stiff"), "Stiff not on the mob");
    assert!(t.w.actor(mob).expect("mob").buff.test(lumeris_db::buff::BuffFlag::Stiff));
    assert!(hate(&t.w, mob).expect("mob AI").get(&pc.id).is_some_and(|&h| h > 0), "no hate for the caster");
}

/// 3311 passes the skill-use check during a cast; with a cast time of its own it does not replace the running cast's
/// arg: the 2177 cast still lands when its timer fires.
#[tokio::test(start_paused = true)]
async fn second_cast_keeps_the_running_cast() {
    let Some((mut t, sid, pc, mob)) = setup(&[2177, 3311]) else { return };
    let (mob_id, pc_id) = (t.w.actor(mob).expect("mob").actor_id.0, t.w.actor(pc).expect("pc").actor_id.0);
    t.w.rng_test = lumeris_map_core::world::rng::RngTest { script: std::iter::repeat_n(0, 64).collect(), ..Default::default() };
    t.packet(sid, &cast_packet(2177, mob_id, 1)).expect("cast");
    let mut second = cast_packet(3311, pc_id, 1);
    let n = second.len();
    second[n - 1] = 8; // a fresh `random`, not a replay
    t.packet(sid, &second).expect("second cast");
    t.advance(1600).await;
    assert!(lumeris_map_core::combat::additions::has(&t.w, mob, "Stiff"), "the 2177 cast was replaced");
}

/// `cast_packet` aimed at a cell, with its own `random`.
fn ground_packet(skill: u16, x: u8, y: u8, lv: u8, random: i16) -> Vec<u8> {
    let mut p = vec![0x13, 0x87];
    p.extend(skill.to_be_bytes());
    p.extend(0xFFFF_FFFFu32.to_be_bytes());
    p.extend([x, y, lv]);
    p.extend(random.to_be_bytes());
    p
}

/// The PC's cell on the fixture map.
fn pc_cell(t: &TestWorld, pc: ActorKey) -> (u8, u8) {
    let a = t.w.actor(pc).expect("pc");
    let info = t.w.maps[&FIXTURE_MAP].info;
    (lumeris_db::global::pos_x16to8(a.x, info.width), lumeris_db::global::pos_y16to8(a.y, info.height))
}

/// security: a self skill (data target 1, CriUp 2001) aimed at the mob is cast on the caster.
#[tokio::test(start_paused = true)]
async fn self_skill_aimed_at_another_actor_targets_the_caster() {
    let Some((mut t, sid, pc, mob)) = setup(&[2001]) else { return };
    assert_eq!(gd().skills.get_skill(2001, 1).expect("2001").data.target, 1);
    let (mob_id, pc_id) = (t.w.actor(mob).expect("mob").actor_id.0, t.w.actor(pc).expect("pc").actor_id.0);
    t.packet(sid, &cast_packet(2001, mob_id, 1)).expect("cast");
    let sent = t.sent(sid);
    let r = sent.iter().find(|p| lumeris_map_core::testkit::op(p) == 0x1389).expect("cast result");
    assert_eq!(r[4], 0, "accepted");
    assert_eq!(u32::from_be_bytes([r[13], r[14], r[15], r[16]]), pc_id, "the target is the caster");
}

/// security: a ground skill (Transporter 2239, range 6) cast far outside its range is refused and the caster stays;
/// within range it is accepted.
#[tokio::test(start_paused = true)]
async fn ground_skill_cell_needs_to_be_in_range() {
    let Some((mut t, sid, pc, _)) = setup(&[2239]) else { return };
    let (x, y) = pc_cell(&t, pc);
    let before = t.w.actor(pc).map(|a| (a.x, a.y)).expect("pc");
    t.packet(sid, &ground_packet(2239, x.saturating_add(40), y, 1, 11)).expect("cast");
    let sent = t.sent(sid);
    let r = sent.iter().find(|p| lumeris_map_core::testkit::op(p) == 0x1389).expect("cast result");
    assert_eq!(r[4] as i8, -6, "out of range");
    assert_eq!(t.w.actor(pc).map(|a| (a.x, a.y)).expect("pc"), before, "no teleport");
    t.packet(sid, &ground_packet(2239, x.saturating_add(3), y, 1, 12)).expect("cast");
    let sent = t.sent(sid);
    let r = sent.iter().find(|p| lumeris_map_core::testkit::op(p) == 0x1389).expect("cast result");
    assert_eq!(r[4], 0, "in range");
}

/// security: LoboCall keeps at most three live Lobos per caster.
#[tokio::test(start_paused = true)]
async fn lobo_call_is_capped() {
    let Some((mut t, sid, pc, _)) = setup(&[2531]) else { return };
    let (x, y) = pc_cell(&t, pc);
    let lobos = |t: &TestWorld| {
        t.w.maps[&FIXTURE_MAP]
            .actors_by_id
            .values()
            .filter(|&&k| t.w.resolve(k).and_then(|a| a.actor.as_mob()).and_then(|m| m.base_data.as_ref()).is_some_and(|d| d.id == 10130000))
            .count()
    };
    for i in 0..5 {
        t.packet(sid, &ground_packet(2531, x.saturating_add(2), y, 1, 20 + i)).expect("cast");
        t.advance(10_000).await;
    }
    assert_eq!(lobos(&t), 3);
}

/// DeathFiger (9125) lv 1 carries effect 5368, effect range 0, target 2 and target2 1 from load time.
#[test]
fn death_figer_data_override() {
    if !install_data() {
        return;
    }
    let d = &gd().skills.get_skill(9125, 1).expect("9125").data;
    assert_eq!((d.effect, d.effect_range, d.target, d.target2), (5368, 0, 2, 1));
}

/// The 0x1389 result byte of the last cast.
fn cast_result(t: &mut TestWorld, sid: lumeris_map_core::ids::SessionId) -> i8 {
    let sent = t.sent(sid);
    sent.iter().find(|p| lumeris_map_core::testkit::op(p) == 0x1389).expect("cast result")[4] as i8
}

/// `cast_packet` with its own `random`.
fn cast_packet_r(skill: u16, target: u32, random: i16) -> Vec<u8> {
    let mut p = cast_packet(skill, target, 1);
    let n = p.len();
    p[n - 2..].copy_from_slice(&random.to_be_bytes());
    p
}

/// security: the central target check makes single-target debuffs with no cast check of their own (AtkDownOne 2348,
/// MarioCancel 3333) aimed at a PC outside PvP answer -14, and nothing reaches the target; a mob is accepted.
#[tokio::test(start_paused = true)]
async fn single_target_debuff_on_a_town_pc_is_refused() {
    let Some((mut t, sid, _, mob)) = setup(&[2348, 3333]) else { return };
    let (_, other) = t.add_pc(FIXTURE_MAP, 10150, 10150);
    let o = t.w.pc_mut(other).expect("other");
    (o.invisible, o.hp, o.max_hp) = (false, 1000, 1000);
    let (other_id, mob_id) = (t.w.actor(other).expect("other").actor_id.0, t.w.actor(mob).expect("mob").actor_id.0);
    for (id, random) in [(2348u16, 30i16), (3333, 31)] {
        t.packet(sid, &cast_packet_r(id, other_id, random)).expect("cast");
        assert_eq!(cast_result(&mut t, sid), -14, "skill {id} on a town PC");
    }
    t.advance(5000).await;
    assert!(!lumeris_map_core::combat::additions::has(&t.w, other, "AtkDownOne"));
    t.packet(sid, &cast_packet_r(2348, mob_id, 32)).expect("cast");
    assert_eq!(cast_result(&mut t, sid), 0, "a mob is a valid target");
}

/// security: a ground skill cell off the map is refused even within the cast range.
#[tokio::test(start_paused = true)]
async fn ground_skill_cell_must_be_on_the_map() {
    let Some((mut t, sid, pc, _)) = setup(&[2239]) else { return };
    // a 100x100 map: the u8 cell 100 is off it
    let map = t.w.maps.get_mut(&FIXTURE_MAP).expect("map");
    map.info = Box::leak(Box::new(lumeris_db::map::MapInfo { width: 100, height: 100, ..map.info.clone() }));
    t.w.actor_mut(pc).expect("pc").x = lumeris_db::global::pos_x8to16(99, 100);
    let (x, y) = pc_cell(&t, pc);
    assert_eq!(x, 99);
    let before = t.w.actor(pc).map(|a| (a.x, a.y)).expect("pc");
    t.packet(sid, &ground_packet(2239, x + 1, y, 1, 40)).expect("cast");
    assert_eq!(cast_result(&mut t, sid), -6);
    assert_eq!(t.w.actor(pc).map(|a| (a.x, a.y)).expect("pc"), before, "no move");
}

/// A cast packet aimed at `target` and the cell (x, y).
fn aimed_packet(skill: u16, target: u32, x: u8, y: u8, random: i16) -> Vec<u8> {
    let mut p = ground_packet(skill, x, y, 1, random);
    p[4..8].copy_from_slice(&target.to_be_bytes());
    p
}

/// A town PC far from the caster at (10050, 10050).
fn town_pc(t: &mut TestWorld) -> (ActorKey, u32) {
    let (_, other) = t.add_pc(FIXTURE_MAP, 12050, 12050);
    let o = t.w.pc_mut(other).expect("other");
    (o.invisible, o.hp, o.max_hp) = (false, 1000, 1000);
    (other, t.w.actor(other).expect("other").actor_id.0)
}

/// security: a ground skill (Caution 2426, data target 4) whose body hits `d`, aimed at a far town PC with the
/// caster's own cell, is refused with -14 and the PC keeps its HP; aimed at the caster it is a plain cast.
#[tokio::test(start_paused = true)]
async fn ground_attack_skill_aimed_at_a_town_pc_is_refused() {
    let Some((mut t, sid, pc, _)) = setup(&[2426]) else { return };
    assert_eq!(gd().skills.get_skill(2426, 1).expect("2426").data.target, 4);
    let (other, other_id) = town_pc(&mut t);
    let (x, y) = pc_cell(&t, pc);
    t.packet(sid, &aimed_packet(2426, other_id, x, y, 50)).expect("cast");
    assert_eq!(cast_result(&mut t, sid), -14);
    t.advance(5000).await;
    assert_eq!(t.w.actor(other).expect("other").hp, 1000);
    assert!(!lumeris_map_core::combat::additions::has(&t.w, other, "Caution"));
    let pc_id = t.w.actor(pc).expect("pc").actor_id.0;
    t.packet(sid, &aimed_packet(2426, pc_id, x, y, 51)).expect("cast");
    assert_eq!(cast_result(&mut t, sid), 0, "aimed at the caster");
}

/// security: TurnUndead 3078 has no ATTACK flag but damages `d`; a town PC is refused with -14.
#[tokio::test(start_paused = true)]
async fn turn_undead_on_a_town_pc_is_refused() {
    let Some((mut t, sid, _, _)) = setup(&[3078]) else { return };
    assert!(!gd().skills.get_skill(3078, 1).expect("3078").attack());
    let (_, other_id) = town_pc(&mut t);
    t.packet(sid, &cast_packet_r(3078, other_id, 52)).expect("cast");
    assert_eq!(cast_result(&mut t, sid), -14);
}

/// Element Bless (3107, an ATTACK-flagged support buff that applies "FireShield") is accepted on the caster and on
/// another PC.
#[tokio::test(start_paused = true)]
async fn element_bless_on_self_and_ally_is_accepted() {
    let Some((mut t, sid, pc, _)) = setup(&[3107]) else { return };
    assert!(gd().skills.get_skill(3107, 1).expect("3107").attack());
    let (_, ally) = t.add_pc(FIXTURE_MAP, 10150, 10150);
    let a = t.w.pc_mut(ally).expect("ally");
    (a.invisible, a.hp, a.max_hp) = (false, 1000, 1000);
    let ally_id = t.w.actor(ally).expect("ally").actor_id.0;
    let pc_id = t.w.actor(pc).expect("pc").actor_id.0;
    for (target, k, random) in [(pc_id, pc, 53i16), (ally_id, ally, 54)] {
        t.packet(sid, &cast_packet_r(3107, target, random)).expect("cast");
        assert_eq!(cast_result(&mut t, sid), 0);
        t.advance(10_000).await;
        assert!(lumeris_map_core::combat::additions::has(&t.w, k, "FireShield"));
    }
}

/// security: Necromancy (3121) and Energy Freak (2330) run their bodies on `d` without a target check of their own;
/// both carry ATTACK and data target 2, so the central check refuses them on the caster, a town PC and a party member
/// in the coliseum (-14), with no target (0xFFFFFFFF, which would land on the caster) and on a dead or distant mob
/// (-11), and nothing reaches those targets; a live mob in range is accepted.
#[tokio::test(start_paused = true)]
async fn necromancy_and_energy_freak_need_a_valid_target() {
    use lumeris_db::actor::PlayerMode;
    use lumeris_map_core::combat::additions::has;
    let Some((mut t, sid, pc, mob)) = setup(&[3121, 2330]) else { return };
    for id in [3121, 2330] {
        let s = gd().skills.get_skill(id, 1).expect("skill");
        assert!(s.attack() && s.data.target == 2, "skill {id}");
    }
    t.w.rng_test = lumeris_map_core::world::rng::RngTest { script: std::iter::repeat_n(0, 256).collect(), ..Default::default() };
    let (town, town_id) = town_pc(&mut t);
    let (_, mate) = t.add_pc(FIXTURE_MAP, 10150, 10150);
    let m = t.w.pc_mut(mate).expect("mate");
    (m.invisible, m.hp, m.max_hp, m.party_id) = (false, 1000, 1000, Some(lumeris_db::ids::PartyId(1)));
    m.set_mode(PlayerMode::ColiseumMode);
    let me = t.w.pc_mut(pc).expect("pc");
    me.party_id = Some(lumeris_db::ids::PartyId(1));
    me.set_mode(PlayerMode::ColiseumMode);
    let id_of = |t: &TestWorld, k: ActorKey| t.w.actor(k).expect("actor").actor_id.0;
    let (pc_id, mate_id, mob_id) = (id_of(&t, pc), id_of(&t, mate), id_of(&t, mob));
    let mut random = 60i16;
    let mut cast = |t: &mut TestWorld, skill: u16, target: u32| {
        random += 1;
        t.packet(sid, &cast_packet_r(skill, target, random)).expect("cast");
        cast_result(t, sid)
    };
    let gone = ["NeKuRoMaNShi", "Silence", "Poison", "Stone"];
    for skill in [3121u16, 2330] {
        assert_eq!(cast(&mut t, skill, 0xFFFF_FFFF), -11, "{skill} with no target");
        assert_eq!(cast(&mut t, skill, pc_id), -14, "{skill} on the caster");
        assert_eq!(cast(&mut t, skill, town_id), -14, "{skill} on a town PC");
        assert_eq!(cast(&mut t, skill, mate_id), -14, "{skill} on a party member");
        t.w.actor_mut(mob).expect("mob").x = 13050;
        assert_eq!(cast(&mut t, skill, mob_id), -11, "{skill} on a distant mob");
        t.w.actor_mut(mob).expect("mob").x = 10150;
        t.w.actor_mut(mob).expect("mob").hp = 0;
        assert_eq!(cast(&mut t, skill, mob_id), -11, "{skill} on a dead mob");
        t.w.actor_mut(mob).expect("mob").hp = 100_000;
        t.advance(5000).await;
    }
    for k in [pc, town, mate, mob] {
        assert!(gone.iter().all(|n| !has(&t.w, k, n)), "a refused cast reached {k:?}");
    }
    for k in [pc, town, mate] {
        assert_eq!(t.w.actor(k).expect("pc").hp, 1000);
    }
    assert_eq!(t.w.actor(mob).expect("mob").hp, 100_000);
    assert_eq!(cast(&mut t, 3121, mob_id), 0, "a live mob in range");
    t.advance(5000).await;
    assert!(has(&t.w, mob, "NeKuRoMaNShi"), "the legitimate cast lands");
}

/// security: a support skill aimed at another actor needs a live, visible actor on the caster's map within reach.
/// Healing (3054) is refused on a far ally, on a PC on another map and on a dead ally (-11), also when the ally dies
/// during the cast time; it is accepted on the caster and on a live ally in range. Resurrection (3055) still reaches a
/// dead ally.
#[tokio::test(start_paused = true)]
async fn support_skill_needs_a_live_target_in_reach() {
    use lumeris_db::buff::BuffFlag;
    let Some((mut t, sid, pc, _)) = setup(&[3054, 3055]) else { return };
    for id in [3054, 3055] {
        let s = gd().skills.get_skill(id, 1).expect("skill");
        assert!(!s.attack() && s.data.target == 2, "skill {id}");
    }
    let ally_at = |t: &mut TestWorld, map: u32, x: i16| {
        let (_, k) = t.add_pc(map, x, 10050);
        let a = t.w.pc_mut(k).expect("ally");
        (a.invisible, a.hp, a.max_hp) = (false, 500, 1000);
        (k, t.w.actor(k).expect("ally").actor_id.0)
    };
    let (near, near_id) = ally_at(&mut t, FIXTURE_MAP, 10150);
    let (far, far_id) = ally_at(&mut t, FIXTURE_MAP, 13050);
    let (away, away_id) = ally_at(&mut t, OTHER_MAP, 10050);
    let (dead, dead_id) = ally_at(&mut t, FIXTURE_MAP, 10150);
    let d = t.w.pc_mut(dead).expect("dead");
    d.hp = 0;
    d.buff.set(BuffFlag::Dead, true);
    let pc_id = t.w.actor(pc).expect("pc").actor_id.0;
    let mut random = 70i16;
    let mut cast = |t: &mut TestWorld, skill: u16, target: u32| {
        random += 1;
        t.packet(sid, &cast_packet_r(skill, target, random)).expect("cast");
        cast_result(t, sid)
    };
    assert_eq!(cast(&mut t, 3054, far_id), -11, "a far ally");
    assert_eq!(cast(&mut t, 3054, away_id), -11, "a PC on another map");
    assert_eq!(cast(&mut t, 3054, dead_id), -11, "a dead ally");
    t.advance(5000).await;
    for k in [far, away] {
        assert_eq!(t.w.actor(k).expect("pc").hp, 500, "a refused heal reached {k:?}");
    }
    assert_eq!(t.w.actor(dead).expect("dead").hp, 0, "a refused heal reached the dead ally");

    // the ally dies during the cast time: the heal does not land
    assert_eq!(cast(&mut t, 3054, near_id), 0, "a live ally in range");
    let n = t.w.pc_mut(near).expect("near");
    n.hp = 0;
    n.buff.set(BuffFlag::Dead, true);
    t.advance(5000).await;
    let refused = t.sent(sid).iter().any(|p| lumeris_map_core::testkit::op(p) == 0x1389 && p[4] as i8 == -11);
    assert!(refused, "the cast completes with -11");
    assert_eq!(t.w.actor(near).expect("near").hp, 0, "the heal reached an ally who died during the cast");
    let n = t.w.pc_mut(near).expect("near");
    n.hp = 500;
    n.buff.set(BuffFlag::Dead, false);

    t.w.actor_mut(pc).expect("pc").hp = 500;
    assert_eq!(cast(&mut t, 3054, pc_id), 0, "the caster");
    t.advance(5000).await;
    assert!(t.w.actor(pc).expect("pc").hp > 500, "the self heal lands");
    assert_eq!(cast(&mut t, 3054, near_id), 0, "a live ally in range");
    t.advance(5000).await;
    assert!(t.w.actor(near).expect("near").hp > 500, "the heal lands");

    assert_eq!(cast(&mut t, 3055, dead_id), 0, "Resurrection on a dead ally");
    t.advance(5000).await;
    assert!(t.w.actor(dead).expect("dead").buff.test(BuffFlag::TurningPurple), "the revive offer lands");
}

/// An offensive skill of the master on a mob engages its partner like a normal attack: the mob becomes the
/// partner's target.
#[tokio::test(start_paused = true)]
async fn offensive_skill_engages_the_partner() {
    let Some((mut t, sid, pc, mob)) = setup(&[2177]) else { return };
    let mut ap = lumeris_db::actor::ActorPartner::default();
    (ap.owner, ap.ai_mode) = (Some(pc), 1);
    let mut a = Actor::Partner(Box::new(ap));
    (a.map_id, a.x, a.y, a.hp, a.max_hp) = (FIXTURE_MAP, 10050, 10150, 1000, 1000);
    let partner = insert_actor(&mut t.w, a, HandlerKind::Partner);
    register_actor(&mut t.w, partner, FIXTURE_MAP);
    let partner = current_key(&t.w, partner).expect("partner");
    t.w.pc_mut(pc).expect("pc").partner = Some(partner);
    let mob_id = t.w.actor(mob).expect("mob").actor_id.0;
    t.w.rng_test = lumeris_map_core::world::rng::RngTest { script: std::iter::repeat_n(0, 64).collect(), ..Default::default() };
    t.packet(sid, &cast_packet(2177, mob_id, 1)).expect("cast");
    assert_eq!(t.w.pc(pc).expect("pc").partner_target, None);
    t.advance(1600).await;
    assert_eq!(t.w.pc(pc).expect("pc").partner_target, Some(mob));
}
