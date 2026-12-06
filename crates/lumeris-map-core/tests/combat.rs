//! Combat, exp and mob tests: one test per rule, the normal attack end to end, the level-up packet order and mob
//! spawn + respawn under paused time.

use std::sync::OnceLock;

use lumeris_db::data::{DataConfig, DataRoot, GameData, LoadCx};
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::calc::{level_diff_reduction, mob_attack_delay, party_bonus, possession_exp_factor};
use lumeris_map_core::combat::exp::{self, LevelType, level_up_stat_points};
use lumeris_map_core::combat::mob::{load_spawns, place_spawn};
use lumeris_map_core::combat::{CombatSession, flag};
use lumeris_map_core::hooks::SpawnAi;
use lumeris_map_core::packets::combat::{self as pk, ListEntry, Lists};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, hex, op};
use lumeris_map_core::world::actors::current_key;

/// Prulu, as in the game data's `monster.csv`.
const PRULU: u32 = 10000000;
const PRULU_ROW: &str = "10000000,Prulu,10000000,PLANT,1,1,1,0,0,0,1,6,1,1,11,10,3,1,1,23,0,0,200,5,7,BLOW,1,1,0,0,0,0,0,0,5,95,10,0,0,200,3,1,100,1,200,200,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,3,1,0,0,3,10000104,10032800,10001805,10032803,0,10034507,10034508,10050900,0,1,475,0,";
const SPAWN_XML: &str = "<Spawns><spawn><id>10000000</id><map>10023000</map><x>10</x><y>10</y><amount>2</amount>\
                         <range>3</range><delay>8</delay></spawn></Spawns>";

/// A single-target physical attack stub (range 1, no cast time), unused by the fixture data.
const ATTACK_SKILL: u32 = 9001;
/// A single-target support stub (category heal: no ATTACK flag, range 1).
const HEAL_SKILL: u32 = 9002;

/// Swordman tree only: skill 2115 needs job level 5.
const SKILL_LIST_XML: &str = "<SkillList><Skills Job=\"SWORDMAN\"><SkillID JobLV=\"5\">2115</SkillID></Skills></SkillList>";

fn data_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("lumeris-combat-test-{}", std::process::id()))
}

/// Fixture data plus Prulu and a 1..=20 exp table (level n needs n * 100), installed before any `TestWorld`.
fn tw() -> TestWorld {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        let dir = data_dir();
        std::fs::create_dir_all(dir.join("DB")).unwrap();
        std::fs::create_dir_all(dir.join("Spawns")).unwrap();
        for f in ["monsterdrop.csv", "pet.csv", "partner_info.csv", "pet_limit.csv"] {
            std::fs::write(dir.join("DB").join(f), "").unwrap();
        }
        std::fs::write(dir.join("DB/monster.csv"), PRULU_ROW).unwrap();
        std::fs::write(dir.join("Spawns/test.xml"), SPAWN_XML).unwrap();
        let root = DataRoot::new(&dir);
        let cfg = DataConfig::from_labels("utf-8", "shift_jis").unwrap();
        let mut gd: GameData = fixture();
        gd.mobs = lumeris_db::mob::load(&mut LoadCx::new(&root, &cfg), &gd.items, &gd.treasure).unwrap();
        std::fs::write(dir.join("DB/SkillList.xml"), SKILL_LIST_XML).unwrap();
        gd.skills = lumeris_db::skill::load(&mut LoadCx::new(&root, &cfg), &gd.partners).unwrap();
        let stub = lumeris_db::skill::PartnerTiming {
            skill_id: ATTACK_SKILL,
            category: "phys".into(),
            aoe: 1,
            cast_time: 0,
            delay: 0,
            single_cd: 0,
            mp: 0,
            sp: 0,
        };
        let heal = lumeris_db::skill::PartnerTiming { skill_id: HEAL_SKILL, category: "heal".into(), ..stub.clone() };
        gd.skills.apply_partner_timing([&stub, &heal]);
        let csv: String = (1..=20).map(|n| format!("{n},{0},{0},{0},{0},{0},{0}\n", n * 100)).collect();
        gd.exp = lumeris_db::exp::ExpTable::parse(&csv, "EXP.csv").0;
        lumeris_db::data::install(gd);
    });
    TestWorld::new()
}

fn spawn_ai(x: i16, y: i16, delay_ms: i32) -> SpawnAi {
    SpawnAi {
        mode: None,
        master: None,
        x_ori: x,
        y_ori: y,
        x_spawn: x,
        y_spawn: y,
        move_range: 300,
        spawn_delay_ms: delay_ms,
        noreturn: false,
        mode_override: None,
    }
}

/// A PC as after its map loaded: visible, alive.
fn add_pc(t: &mut TestWorld, x: i16, y: i16) -> (lumeris_map_core::SessionId, ActorKey) {
    let (sid, k) = t.add_pc(FIXTURE_MAP, x, y);
    let pc = t.w.pc_mut(k).unwrap();
    pc.invisible = false;
    pc.hp = 100;
    pc.max_hp = 100;
    (sid, k)
}

fn aid(t: &TestWorld, k: ActorKey) -> u32 {
    current_key(&t.w, k).map_or(0, |k| k.id.0)
}

fn on_map(t: &TestWorld, k: ActorKey) -> bool {
    current_key(&t.w, k).is_some_and(|k| t.w.maps[&FIXTURE_MAP].get_actor(k.id) == Some(k))
}

#[test]
fn v01_fail_attack() {
    let mut want = hex("0F A1 00 00 12 34 00 00 12 34 FF");
    want.resize(47, 0);
    assert_eq!(pk::attack_result(0x1234, 0x1234, 0xFF, 0, 0, 0, 0, 0), want);
    // end to end: the target is out of reach, the attacker gets the fail packet with its own id twice
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 100, 100);
    let mob = t.step(|w| place_spawn(w, FIXTURE_MAP, PRULU, spawn_ai(5000, 5000, 0))).unwrap();
    t.sent(sid);
    let mut p = hex("0F 9F");
    p.extend(aid(&t, mob).to_be_bytes());
    t.packet(sid, &p).unwrap();
    let id = aid(&t, k).to_be_bytes();
    let fa = t.sent(sid).into_iter().find(|p| op(p) == 0x0FA1).unwrap();
    assert_eq!((&fa[2..6], &fa[6..10], fa[10], fa.len()), (&id[..], &id[..], 0xFF, 47));
}

#[test]
fn v02_battle_status() {
    assert_eq!(pk::change_status(0x1234, 1), hex("0F A6 00 00 12 34 01"));
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 100, 100);
    let (other, _) = add_pc(&mut t, 200, 100);
    t.sent(sid);
    t.sent(other);
    t.packet(sid, &hex("0F A5 01")).unwrap();
    let mut want = hex("0F A6");
    want.extend(aid(&t, k).to_be_bytes());
    want.push(1);
    assert!(t.sent(other).contains(&want));
}

#[test]
fn v03_skill_level_up() {
    assert_eq!(pk::skill_level_up(3001, 5, 0, 0, 0), hex("02 2C 0B B9 00 05 00 00 00 00"));
}

#[test]
fn v04_skill_learn() {
    assert_eq!(pk::skill_learn(3001, 2, 0, 0), hex("02 28 0B B9 00 02 00 00 00"));
}

#[test]
fn skill_learn_not_exist() {
    assert_eq!(pk::skill_learn(0, 0, 0, 0xFF), hex("02 28 00 00 00 00 00 00 FF"));
    let mut t = tw();
    let (sid, _) = add_pc(&mut t, 100, 100);
    t.sent(sid);
    t.packet(sid, &hex("02 27 0B B9")).unwrap();
    assert_eq!(t.sent(sid).first(), Some(&hex("02 28 00 00 00 00 00 00 FF")));
}

#[test]
fn skill_list_empty() {
    assert_eq!(pk::skill_list(&[], 0), hex("02 26 00 00 00 00 00 00"));
}

#[test]
fn v07_skill_list() {
    let l = [ListEntry { id: 3001, level: 1, job_lv: 1 }];
    assert_eq!(pk::skill_list(&l, 0), hex("02 26 01 0B B9 01 01 01 00 01 01 00 00"));
}

#[test]
fn ranged_charge() {
    assert_eq!(pk::range_attack(0x1234, 410), hex("0F AB 00 00 12 34 00 00 01 9A"));
}

#[test]
fn cast_refused_delay() {
    let want = hex("13 89 0B B9 E2 00 00 12 34 00 00 00 00 00 00 56 78 00 00 01 00");
    assert_eq!(pk::cast_result(3001, 0xE2, 0x1234, 0, 0x5678, 0, 0, 1), want);
}

#[test]
fn v10_skill_cancel() {
    assert_eq!(pk::skill_cancel(0x1234), hex("13 8A 00 00 12 34 00"));
}

#[test]
fn fish_bait_book_reward() {
    let mut t = tw();
    let (sid, _) = add_pc(&mut t, 100, 100);
    t.sent(sid);
    t.packet(sid, &hex("21 6C 00 00 00 00")).unwrap();
    assert_eq!(t.sent(sid), [hex("21 6D 00 00 00 00 01")]);
    // a slot the PC does not have: no reply (security: the bait must be in its own inventory)
    t.packet(sid, &hex("21 6C 00 00 00 07")).unwrap();
    assert!(t.sent(sid).is_empty());
    t.packet(sid, &hex("21 70")).unwrap();
    assert_eq!(t.sent(sid), [hex("21 70")]);
    // no fish book page in the fixture: page not complete
    t.packet(sid, &hex("21 71")).unwrap();
    assert_eq!(t.sent(sid), [hex("21 75 FF")]);
    assert_eq!(pk::fishbook_reward_result(0xFE), hex("21 75 FE"));
    // a page request with a lying count is bounded by the buffer
    t.packet(sid, &hex("21 72 FF 00 05")).unwrap();
    assert_eq!(t.sent(sid), [hex("21 73 00 00 01")]);
}

#[tokio::test(start_paused = true)]
async fn v12_timing() {
    let mut t = tw();
    let (sid, _) = add_pc(&mut t, 1000, 1000);
    let mob = t.step(|w| place_spawn(w, FIXTURE_MAP, PRULU, spawn_ai(1000, 1000, 0))).unwrap();
    t.step(|w| {
        let a = w.actor_mut(current_key(w, mob).unwrap()).unwrap();
        a.hp = 100_000;
        a.max_hp = 100_000;
    });
    t.sent(sid);
    let before = tokio::time::Instant::now();
    let mut p = hex("0F 9F");
    p.extend(aid(&t, mob).to_be_bytes());
    t.packet(sid, &p).unwrap();
    let swing = |t: &mut TestWorld| t.sent(sid).into_iter().filter(|p| op(p) == 0x0FA1).collect::<Vec<_>>();
    let first = swing(&mut t);
    assert_eq!(first.len(), 1);
    assert_eq!((&first[0][39..43], &first[0][43..47]), (&hex("00 00 0B B8")[..], &hex("00 00 0B B8")[..]));
    let stamp = t.w.session(sid).unwrap().combat.attack_stamp;
    assert_eq!(stamp - before, std::time::Duration::from_millis(2000));
    t.advance(2999).await;
    assert!(swing(&mut t).is_empty());
    t.advance(1).await;
    assert_eq!(swing(&mut t).len(), 1, "the auto swing comes 3000 ms after the first");
    assert_eq!(CombatSession::default().fish_book_page, -1);
}

#[test]
fn v13_exp() {
    assert_eq!(level_diff_reduction(27), 0.75);
    assert!((party_bonus(3) - 2.1).abs() < 1e-6);
    assert_eq!(possession_exp_factor(0), 0.1);
}

#[test]
fn level_up_stats() {
    assert_eq!(level_up_stat_points(10, 2), 12);
}

#[test]
fn v15_mob_attack_period() {
    assert_eq!(mob_attack_delay(1, false, 0.0), 2000);
    assert_eq!(mob_attack_delay(960, false, 0.0), 2000);
    assert_eq!(mob_attack_delay(0, false, 0.0), 1999);
}

#[test]
fn level_up_packet() {
    let mut want = hex("02 3F 00 00 12 34 0C");
    want.resize(43, 0);
    want[42] = 1;
    assert_eq!(pk::level_up(0x1234, 12, 1), want);
    want[42] = 2;
    assert_eq!(pk::level_up(0x1234, 12, 2), want);
}

#[test]
fn item_cast() {
    let want = hex("09 C5 00 00 C3 50 00 00 00 00 12 34 00 00 05 DC 00 00 56 78 00 00 0B B9 01");
    assert_eq!(pk::item_use(0xC350, 0x1234, 0, 0x5678, 3001, 1500, 0, 0), want);
}

#[test]
fn v18_revive() {
    let want = hex(
        "13 92 27 12 01 00 00 00 12 34 00 00 00 00 01 00 00 12 34 00 00 01 FF FF FF FF FF FF FF 9C 01 00 00 00 00 00
         00 00 00 01 00 00 00 00 00 00 00 00 01 00 00 00 11 01",
    );
    let l = Lists { ids: &[0x1234], hp: &[-100], mp: &[0], sp: &[0], flag: &[flag::HP_HEAL] };
    assert_eq!(pk::skill_active(Some((10002, 1)), 0x1234, 0, l, 0, 0), want);
}

/// The setter reactions (drained by `flush_events`) reach the client before 0x023F.
#[test]
fn level_up_packet_order() {
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 100, 100);
    t.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.set_level(10);
        w.flush_events();
    });
    t.sent(sid);
    t.step(|w| {
        w.pc_mut(k).unwrap().cexp = 1250;
        exp::check_exp(w, k, LevelType::CLevel, 1);
    });
    let pc = t.w.pc(k).unwrap();
    assert_eq!((pc.level(), pc.stats_point()), (12, 12));
    assert_eq!(pc.hp, pc.max_hp);
    let ops = t.ops(sid);
    let lv = ops.iter().position(|&o| o == 0x023F).expect("0x023F sent");
    assert!(lv > 0, "setter reactions come first: {ops:04X?}");
    assert!(ops.len() > lv + 1, "explicit packets follow: {ops:04X?}");
}

/// Spawn from XML, die, corpse removed at 5 s, respawn at the spawn delay with full HP.
#[tokio::test(start_paused = true)]
async fn mob_spawn_and_respawn() {
    let mut t = tw();
    let (sid, _) = add_pc(&mut t, 1000, 1000);
    let root = DataRoot::new(data_dir());
    let n = t.step(|w| load_spawns(w, &root, "Spawns"));
    assert_eq!(n, 2);
    let mobs = t.w.combat.spawns[&FIXTURE_MAP].clone();
    assert!(mobs.iter().all(|&m| on_map(&t, m)));
    let m = mobs[0];
    let k = current_key(&t.w, m).unwrap();
    t.step(|w| {
        w.actor_mut(k).unwrap().hp = 0;
        lumeris_map_core::events::on_die(w, k);
    });
    assert!(on_map(&t, m), "the corpse stays for 5 s");
    t.sent(sid);
    t.advance(4999).await;
    assert!(on_map(&t, m));
    t.advance(1).await;
    assert!(!on_map(&t, m), "DeleteCorpse at 5000 ms");
    t.advance(2999).await;
    assert!(!on_map(&t, m));
    t.advance(1).await;
    assert!(on_map(&t, m), "Respawn at 8000 ms");
    let a = t.w.actor(current_key(&t.w, m).unwrap()).unwrap();
    assert_eq!(a.hp, a.max_hp);
    assert!(!a.buff.test(lumeris_db::buff::BuffFlag::Dead));
    assert!(t.w.actor_rt(current_key(&t.w, m).unwrap()).unwrap().tasks.is_empty());
}

/// A mob without a respawn is dropped from the world with its corpse.
#[tokio::test(start_paused = true)]
async fn corpse_without_respawn_is_dropped() {
    let mut t = tw();
    add_pc(&mut t, 1000, 1000);
    let m = t.step(|w| place_spawn(w, FIXTURE_MAP, PRULU, spawn_ai(1000, 1000, 0))).unwrap();
    t.step(|w| lumeris_map_core::events::on_die(w, m));
    t.advance(5000).await;
    assert!(current_key(&t.w, m).is_none());
}

/// security: a normal attack only hits targets `check_valid_attack_target` accepts (or a mob).
#[test]
fn attack_target_must_be_valid() {
    use lumeris_db::actor::PlayerMode;
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let (other_sid, other) = add_pc(&mut t, 1000, 1000);
    let attack = |t: &mut TestWorld, target: ActorKey| {
        t.sent(sid);
        t.sent(other_sid);
        let mut p = hex("0F 9F");
        p.extend(aid(t, target).to_be_bytes());
        t.packet(sid, &p).unwrap();
        let seen = t.sent(sid);
        assert!(seen.iter().any(|p| op(p) == 0x0FA1), "the attacker always gets an answer");
        // a hit names the target; the fail packet (type 0xFF) names the attacker
        let id = aid(t, target).to_be_bytes();
        seen.iter().any(|p| op(p) == 0x0FA1 && p[6..10] == id && p[10] != 0xFF)
    };
    // a PC in town and the attacker itself are not hit
    assert!(!attack(&mut t, other));
    assert!(!attack(&mut t, k));
    assert_eq!(t.w.pc(other).unwrap().hp, 100);
    // both in the coliseum: a fair target
    t.w.pc_mut(k).unwrap().set_mode(PlayerMode::ColiseumMode);
    t.w.pc_mut(other).unwrap().set_mode(PlayerMode::ColiseumMode);
    assert!(attack(&mut t, other));
    // a mob is always a target
    let mob = t.step(|w| place_spawn(w, FIXTURE_MAP, PRULU, spawn_ai(1000, 1000, 0))).unwrap();
    t.w.session_mut(sid).unwrap().combat.attack_stamp = tokio::time::Instant::now();
    t.w.pc_mut(k).unwrap().auto_attack = false;
    // an invisible mob is not a target
    t.w.actor_mut(mob).unwrap().invisible = true;
    assert!(!attack(&mut t, mob));
    t.w.actor_mut(mob).unwrap().invisible = false;
    assert!(attack(&mut t, mob));
}

/// 0x0226 job level is the skill's entry in the current job's skill list, else 1: a Blademaster's swordman skill
/// shows 1.
#[test]
fn skill_list_job_level_uses_current_job() {
    use lumeris_db::global::PcJob;
    use lumeris_db::skill::{Skill, SkillData};
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let entry = |t: &mut TestWorld| {
        t.sent(sid);
        t.step(|w| lumeris_map_core::combat::skill::send_skill_list(w, sid));
        let p = t.sent(sid).into_iter().find(|p| op(p) == 0x0226).unwrap();
        (p[2], u16::from_be_bytes([p[3], p[4]]), p[6 + 4])
    };
    let pc = t.w.pc_mut(k).unwrap();
    pc.job = PcJob::SWORDMAN;
    let s = Skill { data: std::sync::Arc::new(SkillData { id: 2115, ..Default::default() }), level: 1, ..Default::default() };
    pc.skills.insert(2115, s);
    assert_eq!(entry(&mut t), (1, 2115, 5));
    t.w.pc_mut(k).unwrap().job = PcJob::BLADEMASTER;
    assert_eq!(entry(&mut t), (1, 2115, 1));
}

/// security: a cast at skill level 0 is ignored, also for a learned skill.
#[test]
fn cast_level_zero_is_ignored() {
    use lumeris_db::skill::{Skill, SkillData};
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let s = Skill { data: std::sync::Arc::new(SkillData { id: 2115, ..Default::default() }), level: 1, ..Default::default() };
    t.w.pc_mut(k).unwrap().skills.insert(2115, s);
    t.sent(sid);
    // 0x1387: skill 2115, target 0, x 0, y 0, level 0, random 1
    t.packet(sid, &hex("13 87 08 43 00 00 00 00 00 00 00 00 01")).unwrap();
    assert!(t.sent(sid).is_empty());
}

/// security: an attack skill aimed at one actor needs a live, attackable target in range, both when the cast
/// starts and when it completes; a target `check_valid_attack_target` refuses answers -14 (0xF2), a dead, missing or
/// distant one -11 (0xF5).
#[test]
fn attack_skill_target_must_be_valid() {
    use lumeris_db::actor::PlayerMode;
    use lumeris_map_core::combat::skill::on_skill_cast_complete;
    use lumeris_map_core::events::{SkillArg, SkillArgType};
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let (other_sid, other) = add_pc(&mut t, 1000, 1000);
    let skill = lumeris_db::data::gd().skills.get_skill(ATTACK_SKILL, 1).unwrap();
    t.w.pc_mut(k).unwrap().skills.insert(ATTACK_SKILL, skill.clone());
    let mut random = 0u16;
    let mut cast = |t: &mut TestWorld, target: ActorKey| {
        random += 1;
        t.sent(sid);
        let mut p = hex("13 87");
        p.extend((ATTACK_SKILL as u16).to_be_bytes());
        p.extend(aid(t, target).to_be_bytes());
        p.extend([0, 0, 1]);
        p.extend(random.to_be_bytes());
        t.packet(sid, &p).unwrap();
        t.sent(sid).into_iter().find(|p| op(p) == 0x1389).map(|p| p[4])
    };
    const REFUSED: Option<u8> = Some(0xF5);
    const INVALID: Option<u8> = Some(0xF2);
    assert_eq!(cast(&mut t, k), INVALID, "self");
    assert_eq!(cast(&mut t, other), INVALID, "a PC in town");
    let mob = t.step(|w| place_spawn(w, FIXTURE_MAP, PRULU, spawn_ai(1000, 1000, 0))).unwrap();
    // the test hooks' try_cast answers -1 for a target that passed
    assert_ne!(cast(&mut t, mob), REFUSED);
    t.w.actor_mut(mob).unwrap().invisible = true;
    assert_eq!(cast(&mut t, mob), INVALID, "invisible");
    t.w.actor_mut(mob).unwrap().invisible = false;
    t.w.actor_mut(mob).unwrap().x = 1500;
    assert_eq!(cast(&mut t, mob), REFUSED, "out of range");
    t.w.actor_mut(mob).unwrap().x = 1000;
    t.w.actor_mut(mob).unwrap().hp = 0;
    assert_eq!(cast(&mut t, mob), REFUSED, "dead");
    t.w.pc_mut(k).unwrap().set_mode(PlayerMode::ColiseumMode);
    t.w.pc_mut(other).unwrap().set_mode(PlayerMode::ColiseumMode);
    assert_eq!(cast(&mut t, other).filter(|&r| r == 0xF5 || r == 0xF2), None);
    // cast complete checks again: the target left the coliseum during the cast
    t.w.pc_mut(other).unwrap().set_mode(PlayerMode::Normal);
    t.sent(sid);
    t.sent(other_sid);
    let (s_actor, d_actor) = (aid(&t, k), aid(&t, other));
    let arg = SkillArg { arg_type: SkillArgType::Cast, s_actor, d_actor, skill: Some(skill), ..Default::default() };
    t.step(|w| on_skill_cast_complete(w, sid, arg));
    assert_eq!(t.sent(sid).into_iter().find(|p| op(p) == 0x1389).map(|p| p[4]), INVALID);
    let seen: Vec<u16> = t.sent(other_sid).iter().map(|p| op(p)).collect();
    assert!(!seen.contains(&0x1392) && !seen.contains(&0x1389), "nothing is cast on the target: {seen:x?}");
}

/// security: a support skill aimed at another actor needs a visible actor in range (otherwise Healing reaches undead
/// mobs anywhere on the map); dead targets stay valid for revives.
#[test]
fn support_skill_target_must_be_in_range() {
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let (_, other) = add_pc(&mut t, 1000, 1000);
    let skill = lumeris_db::data::gd().skills.get_skill(HEAL_SKILL, 1).unwrap();
    t.w.pc_mut(k).unwrap().skills.insert(HEAL_SKILL, skill);
    let mut random = 0u16;
    let mut cast = |t: &mut TestWorld, target: ActorKey| {
        random += 1;
        t.sent(sid);
        let mut p = hex("13 87");
        p.extend((HEAL_SKILL as u16).to_be_bytes());
        p.extend(aid(t, target).to_be_bytes());
        p.extend([0, 0, 1]);
        p.extend(random.to_be_bytes());
        t.packet(sid, &p).unwrap();
        t.sent(sid).into_iter().find(|p| op(p) == 0x1389).map(|p| p[4])
    };
    const REFUSED: Option<u8> = Some(0xF5);
    assert_ne!(cast(&mut t, k), REFUSED, "self");
    assert_ne!(cast(&mut t, other), REFUSED, "an ally in range");
    t.w.pc_mut(other).unwrap().hp = 0;
    assert_eq!(cast(&mut t, other), REFUSED, "a dead ally (not a revive skill)");
    t.w.pc_mut(other).unwrap().hp = 1000;
    let mob = t.step(|w| place_spawn(w, FIXTURE_MAP, PRULU, spawn_ai(1000, 1000, 0))).unwrap();
    assert_ne!(cast(&mut t, mob), REFUSED, "a mob in range");
    t.w.actor_mut(mob).unwrap().invisible = true;
    assert_eq!(cast(&mut t, mob), REFUSED, "invisible");
    t.w.actor_mut(mob).unwrap().invisible = false;
    t.w.actor_mut(mob).unwrap().x = 5000;
    assert_eq!(cast(&mut t, mob), REFUSED, "out of range");
}

/// security: knights of opposing orders can hit each other even when they share a party.
#[test]
fn enemy_knights_in_one_party_can_fight() {
    use lumeris_db::actor::PlayerMode;
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let (_, other) = add_pc(&mut t, 1000, 1000);
    let skill = lumeris_db::data::gd().skills.get_skill(ATTACK_SKILL, 1).unwrap();
    t.w.pc_mut(k).unwrap().skills.insert(ATTACK_SKILL, skill);
    for (p, m) in [(k, PlayerMode::KnightEast), (other, PlayerMode::KnightWest)] {
        let pc = t.w.pc_mut(p).unwrap();
        pc.set_mode(m);
        pc.party_id = Some(lumeris_db::ids::PartyId(3));
    }
    t.sent(sid);
    let mut p = hex("13 87");
    p.extend((ATTACK_SKILL as u16).to_be_bytes());
    p.extend(aid(&t, other).to_be_bytes());
    p.extend([0, 0, 1, 0, 1]);
    t.packet(sid, &p).unwrap();
    let r = t.sent(sid).into_iter().find(|p| op(p) == 0x1389).map(|p| p[4]);
    assert!(r != Some(0xF5) && r != Some(0xF2));
}

/// security: a pending cast does not land once its caster is dead or changing map.
#[test]
fn cast_complete_after_death_or_warp_does_nothing() {
    use lumeris_map_core::combat::skill::on_skill_cast_complete;
    use lumeris_map_core::events::{SkillArg, SkillArgType};
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let skill = lumeris_db::data::gd().skills.get_skill(ATTACK_SKILL, 1).unwrap();
    let arg = SkillArg { arg_type: SkillArgType::Cast, s_actor: aid(&t, k), d_actor: 0xFFFF_FFFF, skill: Some(skill), ..Default::default() };
    t.sent(sid);
    t.step(|w| on_skill_cast_complete(w, sid, arg.clone()));
    assert!(!t.sent(sid).is_empty(), "a live caster casts");
    t.w.pc_mut(k).unwrap().hp = 0;
    t.step(|w| on_skill_cast_complete(w, sid, arg.clone()));
    assert!(t.sent(sid).is_empty(), "dead");
    t.w.pc_mut(k).unwrap().hp = 100;
    t.w.sessions.get_mut(&sid).unwrap().state = lumeris_map_core::session::SessionState::Loading;
    t.step(|w| on_skill_cast_complete(w, sid, arg));
    assert!(t.sent(sid).is_empty(), "changing map");
}

/// security: a joint-job skill is entitled at level 1 only; a higher requested level is a hack.
#[test]
fn joint_skill_level_is_capped() {
    use lumeris_db::global::PcJob;
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let pc = t.w.pc_mut(k).unwrap();
    pc.job_joint = PcJob::SWORDMAN;
    pc.set_joint_job_level(10);
    // 0x1387: skill 2115, target 0, x 0, y 0, level 5, random 1
    let _ = t.packet(sid, &hex("13 87 08 43 00 00 00 00 00 00 05 00 01"));
    assert_eq!(t.w.session(sid).unwrap().player.hack_counter, 1);
}

/// A failed learn or level-up queues no character save (one per packet would flood the DB queue).
#[test]
fn failed_skill_request_queues_no_save() {
    let mut t = tw();
    let (db, mut jobs) = lumeris_map_core::db_writer::DbQueue::channel();
    t.w.db = db;
    let (sid, _) = add_pc(&mut t, 100, 100);
    t.packet(sid, &hex("02 27 00 00")).unwrap();
    t.packet(sid, &hex("02 2B 00 00")).unwrap();
    assert!(jobs.try_recv().is_err());
}

/// 0x0FA3 (return home) is the death dialog's button: a living PC is not recalled.
#[test]
fn return_home_ignored_while_alive() {
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 100, 100);
    t.w.pc_mut(k).unwrap().battle_status = 1;
    t.sent(sid);
    t.packet(sid, &hex("0F A3")).unwrap();
    let pc = t.w.pc(k).unwrap();
    assert_eq!((pc.save_map, pc.battle_status, pc.map_id, pc.x), (0, 1, FIXTURE_MAP, 100));
    assert!(t.sent(sid).is_empty());
}

/// security: a dead PC cannot cast.
#[test]
fn cast_while_dead_is_ignored() {
    use lumeris_db::skill::{Skill, SkillData};
    let mut t = tw();
    let (sid, k) = add_pc(&mut t, 1000, 1000);
    let s = Skill { data: std::sync::Arc::new(SkillData { id: 2115, ..Default::default() }), level: 1, ..Default::default() };
    let pc = t.w.pc_mut(k).unwrap();
    pc.skills.insert(2115, s);
    pc.hp = 0;
    t.sent(sid);
    t.packet(sid, &hex("13 87 08 43 00 00 00 00 00 00 01 00 01")).unwrap();
    assert!(t.sent(sid).is_empty());
    assert_eq!(t.w.session(sid).unwrap().combat.last_cast_random, 0);
}

/// security: EP spent on a Dominion map is priced and credited in Dominion CL, never in normal CL.
#[test]
fn dominion_ep_raises_dominion_cl() {
    let mut t = tw();
    let (_, k) = add_pc(&mut t, 100, 100);
    let mut info = t.w.maps[&FIXTURE_MAP].info.clone();
    info.flags = lumeris_db::map::MapFlags::DOMINION;
    t.w.maps.get_mut(&FIXTURE_MAP).unwrap().info = Box::leak(Box::new(info));
    let pc = t.w.pc_mut(k).unwrap();
    pc.race = lumeris_db::global::PcRace::Dem;
    pc.cl = 400;
    t.step(|w| lumeris_map_core::combat::exp::apply_ep(w, k, 10));
    let pc = t.w.pc(k).unwrap();
    assert_eq!((pc.cl, pc.dominion_cl), (400, 10));
}
