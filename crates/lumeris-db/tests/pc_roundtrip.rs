//! Character hydration, the PostgreSQL round trip through `ActorPc`, and the fictitious actor vectors. Real-data
//! tests use the shipped game data directory and print "skipped" when absent;
//! PostgreSQL tests use `LUMERIS_TEST_PG` with one throwaway database per test.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use chrono::NaiveDate;
use lumeris_db::actor::fictitious::{self, FictitiousActors};
use lumeris_db::actor::{Actor, ActorPc, SlotDict, PlayerDualJobInfo, PlayerShopItem};
use lumeris_db::data::{DataConfig, DataRoot, GameData, LoadCx, LoadStat};
use lumeris_db::econ::garden::FGarden;
use lumeris_db::global::{PcGender, PcJob, PcRace};
use lumeris_db::ids::CharId;
use lumeris_db::item::{ContainerType, Inventory, Item};
use lumeris_db::map::MapDb;
use lumeris_db::map::info::MapInfo;
use lumeris_db::model::NewChar;
use lumeris_db::persist::hydrate::{HydrateError, classify_skills, skills_to_save};
use lumeris_db::persist::{CharRecord, CharSave, SaveScope};
use lumeris_db::pg::Db;
use lumeris_db::quest::Quest;
use lumeris_db::skill::SkillDb;
use sqlx::PgPool;

fn bin() -> Option<PathBuf> {
    let b = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("run")).find(|b| b.join("DB").is_dir());
    if b.is_none() {
        eprintln!("run/ missing: skipped");
    }
    b
}

fn with_cx<T>(f: impl FnOnce(&mut LoadCx) -> T) -> Option<T> {
    let root = DataRoot::new(bin()?);
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").unwrap();
    Some(f(&mut LoadCx::new(&root, &cfg)))
}

const MAP: u32 = 10023000;

fn maps() -> MapDb {
    let mut m = MapDb::default();
    m.maps.insert(MAP, MapInfo { id: MAP, width: 256, height: 256, ..MapInfo::default() });
    m
}

/// Skills, quests and navi from the shipped data, plus one 256×256 map.
fn game_data() -> Option<GameData> {
    with_cx(|cx| GameData {
        skills: lumeris_db::skill::load(cx, &Default::default()).unwrap(),
        quests: lumeris_db::quest::load(cx).unwrap(),
        navi: lumeris_db::navi::load(cx).unwrap(),
        maps: maps(),
        ..GameData::default()
    })
}

// ---- hydration without a database ----------------------------------------------------------------

#[test]
fn unknown_save_map_is_refused() {
    let mut rec = CharRecord::default();
    (rec.row.char_id, rec.row.mapid, rec.row.save_map) = (7, 1, 2);
    let gd = GameData { maps: maps(), ..GameData::default() };
    match ActorPc::from_record(rec.clone(), &gd) {
        Err(HydrateError::UnknownMap { char_id: 7, map_id: 1, save_map: 2 }) => {}
        r => panic!("{r:?}"),
    }
    // an unknown map falls back to the save point
    (rec.row.save_map, rec.row.save_x, rec.row.save_y, rec.row.x) = (MAP, 128, 0, 9);
    let pc = ActorPc::from_record(rec.clone(), &gd).unwrap();
    assert_eq!((pc.map_id, pc.x, pc.y), (MAP, 50, 12750));
    // an instance map resolves through its template; dir is stored / 45
    (rec.row.mapid, rec.row.x, rec.row.y, rec.row.dir) = (MAP + 1, 128, 128, 7);
    let pc = ActorPc::from_record(rec.clone(), &gd).unwrap();
    assert_eq!((pc.map_id, pc.x, pc.y, pc.dir), (MAP + 1, 50, -50, 315));
    rec.row.race = 9;
    assert!(matches!(ActorPc::from_record(rec, &gd), Err(HydrateError::BadRow { what: "race", .. })));
}

#[test]
fn bad_inventory_blob_is_refused() {
    let mut rec = CharRecord::default();
    rec.row.mapid = MAP;
    rec.inventory = Some(b"BZh".to_vec());
    let gd = GameData { maps: maps(), ..GameData::default() };
    assert!(matches!(ActorPc::from_record(rec, &gd), Err(HydrateError::Blob { what: "inventory", .. })));
}

/// Skill classification by job tier with the real `SkillList.xml` / `effect.ssp`.
#[test]
fn skill_classification() {
    let Some(skills) = with_cx(|cx| lumeris_db::skill::load(cx, &Default::default()).unwrap()) else { return };
    let run = |job: u16, blob: &[(u32, u8)]| {
        let mut pc = ActorPc::new();
        pc.job = PcJob(job);
        classify_skills(&mut pc, blob, &skills);
        pc
    };
    let ids = |m: &SlotDict<u32, lumeris_db::skill::Skill>| m.keys().copied().collect::<Vec<_>>();
    let lv = |ids: &[u32]| ids.iter().map(|&i| (i, 1)).collect::<Vec<_>>();

    let pc = run(3, &lv(&[2115, 904, 956]));
    assert_eq!((ids(&pc.skills), ids(&pc.skills2), ids(&pc.skills_reserve)), (vec![2115], vec![904], vec![956]));
    let pc = run(5, &lv(&[904, 956]));
    assert_eq!((ids(&pc.skills_reserve), ids(&pc.skills2)), (vec![904], vec![956]));
    let pc = run(7, &lv(&[2115, 904, 956, 982]));
    assert_eq!(ids(&pc.skills), [2115]);
    assert_eq!((ids(&pc.skills2_1), ids(&pc.skills2_2), ids(&pc.skills2), ids(&pc.skills3)), (vec![904], vec![956], vec![904, 956], vec![982]));
    assert!(pc.skills_reserve.is_empty());
    assert_eq!(skills_to_save(&pc), lv(&[2115, 904, 956, 982]));
    let pc = run(1, &lv(&[982]));
    assert_eq!(ids(&pc.skills3), [982]);
    assert_eq!(skills_to_save(&pc), []);
    let pc = run(0, &lv(&[2115, 999_999]));
    assert_eq!(ids(&pc.skills), [2115]);
    // `no_save` skills are not written
    let mut pc = run(1, &lv(&[2115]));
    pc.skills.get_mut(&2115).unwrap().no_save = true;
    assert_eq!(skills_to_save(&pc), []);
    // blob order, not id order
    let pc = run(0, &lv(&[2115, 956, 904, 982]));
    assert_eq!(ids(&pc.skills), [2115, 956, 904, 982]);
    assert_eq!(skills_to_save(&pc), lv(&[2115, 956, 904, 982]));
}

/// The player shop list keeps insertion order, and a new entry takes the most recently freed slot.
#[test]
fn player_shop_list_keeps_dictionary_order() {
    let mut pc = ActorPc::new();
    for slot in [30, 10, 20] {
        pc.player_shop_list.insert(slot, PlayerShopItem { inventory_id: slot, ..Default::default() });
    }
    pc.player_shop_list.remove(&10);
    pc.player_shop_list.insert(5, PlayerShopItem::default());
    assert_eq!(pc.player_shop_list.keys().copied().collect::<Vec<_>>(), [30, 5, 20]);
}

// ---- PostgreSQL round trip ------------------------------------------------------------------------

async fn test_db() -> (Db, PgPool, String) {
    static N: AtomicU32 = AtomicU32::new(0);
    let base = std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG");
    let name = format!("lumeris_pcrt_{}_{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
    let admin = PgPool::connect(&base).await.expect("PostgreSQL at LUMERIS_TEST_PG reachable");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE \"{name}\""))).execute(&admin).await.unwrap();
    let db = Db::connect(&format!("{base}/{name}")).await.unwrap();
    db.migrate().await.unwrap();
    (db, admin, name)
}

/// create → load → hydrate → mutate every saved part → capture → save → reload → capture: equal snapshots.
#[tokio::test]
async fn pc_roundtrip() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(gd) = game_data() else { return };
    let (db, admin, name) = test_db().await;
    let acc = db.create_account("rt", "pw").await.unwrap();
    let nc = NewChar { account_id: acc, name: "Rt".into(), map_id: MAP, x: 128, y: 129, ..Default::default() };
    let inv = Inventory::new();
    let cid = db.create_char(&nc, &inv.encode(CharId(0)), &inv.encode_ware()).await.unwrap();

    let rec = db.load_char(cid).await.unwrap().unwrap();
    let mut pc = ActorPc::from_record(rec, &gd).unwrap();
    assert_eq!((pc.map_id, pc.x, pc.y), (MAP, 50, -150));

    // char row
    pc.job = PcJob::SWORDMAN;
    pc.set_gold(123_456_789);
    pc.set_level(42);
    pc.dir = 270;
    pc.x += 100;
    pc.cexp = u64::MAX;
    pc.party_id = Some(lumeris_db::ids::PartyId(5));
    let qid = gd.quests.0.iter().next().unwrap().id;
    let mut q = Quest::new(qid, &gd.quests).unwrap();
    q.end_time = NaiveDate::from_ymd_opt(2030, 1, 2).unwrap().and_hms_opt(3, 4, 5).unwrap();
    q.current_count = [1, 2, 3];
    pc.quest = Some(q);
    // vars
    pc.c_int["a"] = 5;
    pc.c_mask.set_value("m", 0x101, true);
    pc.c_str["s"] = "v".into();
    pc.a_int["acc"] = -1;
    // garden
    let mut chair = lumeris_db::actor::ActorFurniture { item_id: 30_000_000, z: -3, motion: 7, ..Default::default() };
    (chair.name, chair.pict_id, chair.x, chair.y) = ("chair".into(), 5, 10, -20);
    let furnitures = [vec![chair.clone()], vec![chair.clone(), chair]];
    pc.fgarden = Some(FGarden { fuel: 9, equipments: [1, 2, 3, 4, 5, 6, 7, 8], furnitures, ..FGarden::default() });
    // navi
    let (cat, ev) = gd.navi.template.categories.iter().next().map(|(c, x)| (*c, *x.events.keys().next().unwrap())).unwrap();
    let e = pc.navi.event_mut(cat, ev).unwrap();
    e.set_state(3);
    e.set_step_finished(1, true);
    // items
    pc.inventory.add_item(ContainerType::Body, Item { id: 10_000_000, stack: 3, ..Item::default() }, &gd.items.items).unwrap();
    // skills: the SWORDMAN row
    pc.skills.insert(2115, gd.skills.get_skill(2115, 1).unwrap());
    for id in [956, 904] {
        pc.skills_reserve.insert(id, gd.skills.get_skill(id, 1).unwrap());
    }
    pc.set_job_level3(4);
    pc.jexp = 77;
    pc.set_skill_point(6);
    // dual job
    pc.dual_job_id = 2;
    pc.player_dual_job_list.insert(2, PlayerDualJobInfo { dual_job_id: 2, dual_job_level: 3, dual_job_exp: 4 });
    pc.dual_job_skills.push(gd.skills.get_skill(2115, 1).unwrap());
    // stamps
    pc.stamp.0[1].value = 5;
    // another papers
    pc.another_papers.insert(7, lumeris_db::actor::AnotherDetail { lv: 2, value: u64::MAX });

    let scope = SaveScope { item_info: true, full_info: true };
    let mut s1 = CharSave::capture(&pc, scope, &gd.maps);
    let ids = db.save_char(&s1, None).await.unwrap();
    for (g, (no, id)) in s1.fgardens.iter_mut().zip(&ids.fgardens) {
        assert_eq!(g.garden_no, *no);
        g.id = *id;
    }

    let rec = db.load_char(cid).await.unwrap().unwrap();
    let pc2 = ActorPc::from_record(rec, &gd).unwrap();
    assert_eq!((pc2.skills.len(), pc2.inventory.get_container(ContainerType::Body).len()), (1, 1));
    assert_eq!(pc2.skills_reserve.keys().copied().collect::<Vec<_>>(), [956, 904]);
    let s2 = CharSave::capture(&pc2, scope, &gd.maps);
    assert_eq!(s1, s2);
    assert_eq!(s2.papers.len(), 1);
    assert_eq!(s2.fgardens[0].furniture.iter().map(|f| f.place).collect::<Vec<_>>(), [0, 1, 1]);
    assert_eq!((s2.row.dir, s2.row.gold, s2.row.lv, s2.stamps[1]), (6, 123_456_789, 42, 5));

    db.pool().close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE \"{name}\" WITH (FORCE)"))).execute(&admin).await.unwrap();
}

// ---- fictitious actors ---------------------------------------------------------------------------

#[test]
fn fictitious_actors() {
    let Some(f) = with_cx(|cx| fictitious::load(cx).unwrap()) else { return };
    assert_eq!(f.by_map.keys().copied().collect::<Vec<_>>(), [30210000]);
    let list = &f.by_map[&30210000];
    assert_eq!(list.len(), 7);
    let fi: Vec<_> = list[..5]
        .iter()
        .map(|a| match a {
            Actor::Furniture(f) => (f.name.as_str(), f.item_id, f.x, f.y, f.z, f.x_axis, f.y_axis, f.z_axis, f.dir, f.motion, f.pict_id),
            _ => panic!("not furniture"),
        })
        .collect();
    assert_eq!(
        fi,
        [
            ("Hina Doll", 31168600, -4768, 200, 4599, 0, 270, 0, 135, 111, 0),
            ("BABY Torso (Dress, White)", 31064700, -4141, 0, 4750, 0, 0, 0, 135, 111, 0),
            ("BABY Torso (Dress, Pink)", 31064701, -4216, 0, 4750, 0, 0, 0, 135, 111, 0),
            ("Souvenir Teddy Bear (Light Brown)", 31169100, -4049, 70, 4770, 0, 0, 0, 135, 111, 0),
            ("Cherry Blossom Tree", 31101000, -3428, 0, 1993, 0, 309, 0, 135, 111, 0),
        ]
    );
    for a in &list[5..] {
        let Actor::Pc(pc) = a else { panic!("not a pc") };
        assert_eq!((pc.name.as_str(), pc.x, pc.y, pc.x2, pc.y2, pc.dir), ("Yoshida Yoshimi", -1, -1, 50, 50, 135));
        assert_eq!((pc.race, pc.gender, pc.hair_style(), pc.hair_color(), pc.wig(), pc.face()), (PcRace::Emil, PcGender::Female, 1, 10, 1, 131));
        assert_eq!((pc.tail_style(), pc.wing_style(), pc.wing_color(), pc.equips, pc.max_hp, pc.hp), (0, 0, 0, Some([0; 12]), 100, 100));
        assert_eq!((pc.trance_id, pc.motion_loop, pc.fictitious, pc.speed(), pc.form as u8), (0, false, false, 410, 0));
    }
}

fn parse(xml: &str) -> (FictitiousActors, LoadStat) {
    let (mut f, mut st) = (FictitiousActors::default(), LoadStat::default());
    fictitious::parse_actors(xml, &mut f, &mut st).unwrap();
    (f, st)
}

fn one_pc(body: &str) -> ActorPc {
    let (f, _) = parse(&format!("<Actors><Actor Type=\"PC\"><MapID>1</MapID>{body}</Actor></Actors>"));
    match f.by_map[&1].as_slice() {
        [Actor::Pc(pc)] => (**pc).clone(),
        _ => panic!("expected one pc"),
    }
}

#[test]
fn fictitious_edge_cases() {
    // an overflowing value skips only that actor, not the rest of the file
    let (f, st) = parse("<Actors><Actor Type=\"PC\"><x>300</x></Actor><!--c--><Actor Type=\"FI\"><MapID>2</MapID></Actor></Actors>");
    assert_eq!((st.rows, st.keys, st.errors, f.by_map.len()), (2, 1, 1, 1));
    // unknown or missing Type: skipped, nothing re-added
    let (f, st) = parse("<Actors><Actor Type=\"MOB\"><MapID>1</MapID></Actor><Actor><MapID>1</MapID></Actor></Actors>");
    assert_eq!((st.errors, f.by_map.len()), (2, 0));
    // dir wraps as u16
    assert_eq!(one_pc("<dir>1457</dir>").dir, 29);
    let pc = one_pc("<Race>DEM</Race><Gender>NONE</Gender>");
    assert_eq!((pc.race, pc.gender), (PcRace::Dem, PcGender::None));
    let pc = one_pc("<ShopTitle>Bargains</ShopTitle><HEAD_ACCE>5</HEAD_ACCE><EFFECT>6</EFFECT><Motion>111</Motion>");
    assert_eq!((pc.t_int["VirtualPlayer"], pc.t_str["VirtualPlayerShopName"].as_str()), (1, "Bargains"));
    assert_eq!((pc.equips.unwrap()[0], pc.equips.unwrap()[11], pc.motion.0, pc.motion_loop), (5, 6, 111, true));
    let pc = one_pc("<ShopTitle/>");
    assert!(!pc.t_int.contains_key("VirtualPlayer") && !pc.t_str.contains_key("VirtualPlayerShopName"));
    // golem
    let (f, _) = parse("<Actors><Actor Type=\"GOLEM\"><MapID>3</MapID><ShopType>SELL</ShopType><AIType>1</AIType></Actor></Actors>");
    let Actor::Golem(g) = &f.by_map[&3][0] else { panic!() };
    assert_eq!((g.golem_type, g.ai_mode), (lumeris_db::actor::GolemType::Sell, 1));
    // a wrong root skips the file
    let mut st = LoadStat::default();
    assert!(fictitious::parse_actors("<actors/>", &mut FictitiousActors::default(), &mut st).is_err());
}

#[test]
fn skill_db_default_drops_everything() {
    let mut pc = ActorPc::new();
    classify_skills(&mut pc, &[(2115, 1)], &SkillDb::default());
    assert!(pc.skills.is_empty());
}
