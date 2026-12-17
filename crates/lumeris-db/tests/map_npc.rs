//! Map, NPC, quest, title, theater and treasure test vectors over the shipped game data (skipped when absent).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use lumeris_db::data::{DataConfig, DataRoot, LoadCx};
use lumeris_db::global::Element;
use lumeris_db::map::objects::{apply, parse_map_objects, position_matrix};
use lumeris_db::map::zip::parse_zip;
use lumeris_db::map::{self, MapDb, MapFlags, MapInfo};
use lumeris_db::navi::{self, StepRef, step_bit};
use lumeris_db::quest::{self, QuestDifficulty};
use lumeris_db::{npc, theater, title, treasure};

fn root() -> Option<DataRoot> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../run");
    if dir.join("DB").is_dir() {
        Some(DataRoot::new(dir))
    } else {
        eprintln!("run/ missing: skipped");
        None
    }
}

fn cfg() -> DataConfig {
    DataConfig::from_labels("utf-8", "Shift_JIS").unwrap()
}

/// Loaded once: the full map step inflates ~600 MB.
fn maps() -> Option<&'static MapDb> {
    static M: OnceLock<Option<MapDb>> = OnceLock::new();
    M.get_or_init(|| {
        let r = root()?;
        let c = cfg();
        Some(map::load(&mut LoadCx::new(&r, &c)).unwrap())
    })
    .as_ref()
}

fn walk_hist(m: &MapInfo) -> BTreeMap<u8, u32> {
    let mut h = BTreeMap::new();
    for &w in m.walkable.iter() {
        *h.entry(w).or_default() += 1;
    }
    h
}

#[test]
fn maps_zip_before_objects() {
    let Some(r) = root() else { return };
    let bytes = r.read("DB/MapInfo.zip").unwrap();
    let z = parse_zip(&bytes, cfg().client_encoding).unwrap();
    assert_eq!(z.len(), 1454);
    let m = &z[&10023000];
    assert_eq!((m.name.as_str(), m.width, m.height), ("10023000", 256, 256));
    assert_eq!(walk_hist(m), BTreeMap::from([(0, 44322), (2, 21214)]));
    let m = &z[&20070035];
    assert_eq!((m.name.as_str(), m.width, m.height), ("20070025", 48, 96));
    assert_eq!(walk_hist(m), BTreeMap::from([(0, 284), (2, 4324)]));
}

#[test]
fn map_rows() {
    let Some(db) = maps() else { return };
    assert_eq!(db.maps.len(), 1454);
    let m = db.get(10023000).unwrap();
    assert_eq!((m.name.as_str(), m.width, m.height), ("Uptown", 256, 256));
    assert_eq!(m.walkable_at(100, 150), Some(2));
    assert_eq!(m.walkable_at(0, 0), Some(0));
    for e in Element::ALL {
        assert_eq!(m.element_at(*e, 100, 150), Some(0));
    }
    assert_eq!(m.canfish(100, 150), 0);
    assert_eq!(m.events.len(), 36);
    assert_eq!(m.events[&10000000], [(254, 127), (255, 127), (254, 128), (255, 128)]);
    assert_eq!(m.events[&10000001], [(231, 138), (232, 138), (231, 139), (232, 139)]);
    assert_eq!(m.canfish(254, 127), 10000000);

    let m = db.get(20070035).unwrap();
    assert_eq!((m.name.as_str(), m.width, m.height), ("Endless Corridor B36F", 48, 96));
    assert_eq!(m.events[&10000570], [(23, 89), (24, 89), (23, 90), (24, 90)]);

    let m = db.get(10018000).unwrap();
    assert_eq!(m.name, "East Cape");
    assert_eq!(m.element_at(Element::Earth, 0, 0), Some(30));
    for e in [Element::Holy, Element::Dark, Element::Neutral, Element::Fire, Element::Wind, Element::Water] {
        assert_eq!(m.element_at(e, 0, 0), Some(0));
    }
    assert_eq!(db.get(10002001).unwrap().name, "10002001");
    assert_eq!(db.get(50234000).unwrap().name, "Tonka Residence");
    assert!(db.get(10023999).is_none());
    assert_eq!(db.get_or_template(10023999).map(|m| m.id), Some(10023000));

    let flag = |id| db.get(id).unwrap().flags;
    assert_eq!(flag(10001000), MapFlags(64));
    assert_eq!(flag(10023000), MapFlags(65));
    assert!(flag(10023000).test(MapFlags::HEALING) && flag(10023000).test(MapFlags::FGARDEN));
    assert_eq!((flag(10024000), flag(30191000), flag(10054000)), (MapFlags(1), MapFlags(1), MapFlags(0)));

    let ns = |id, x, y| db.get(id).unwrap().is_in_no_spawn_zone(x, y);
    assert!(ns(10014000, 128, 15) && !ns(10014000, 128, 16));
    assert!(ns(10014000, 136, 11) && !ns(10014000, 137, 11));
    assert!(ns(10025000, 52, 127) && !ns(10025000, 31, 127));
    assert!(ns(10025000, 73, 128) && !ns(10025000, 74, 128));
    assert!(!ns(10023000, 128, 128));

    // 97 rows applied (report test); 20004001 is all zeros.
    assert_eq!(db.maps.values().filter(|m| m.gather_interval != [0; 8]).count(), 96);
    assert_eq!(db.get(10001000).unwrap().gather_interval, [120, 120, 120, 60, 160, 320, 80, 80]);
    assert_eq!(db.get(10003000).unwrap().gather_interval, [100, 120, 100, 80, 480, 320, 80, 80]);
    assert_eq!(db.get(20163000).unwrap().gather_interval, [0, 40, 0, 40, 90, 100, 80, 80]); // Plant/Food absent
    assert!(db.get(20001002).is_none()); // not in MapInfo: its pick_interval row is ignored
}

#[test]
fn map_report_rows() {
    let Some(r) = root() else { return };
    let c = cfg();
    let mut cx = LoadCx::new(&r, &c);
    map::load(&mut cx).unwrap();
    let st = |f: &str| {
        let s = cx.report.get(f).unwrap();
        (s.rows, s.keys, s.dups, s.errors)
    };
    assert_eq!(st("DB/MapInfo.zip"), (1454, 1454, 0, 0));
    assert_eq!(st("DB/mapname.csv"), (1428, 1397, 1, 0));
    assert_eq!(st("DB/CanFish.xml"), (0, 0, 0, 0));
    assert_eq!(st("DB/MapFlags.xml"), (1210, 1193, 0, 0));
    assert_eq!(st("DB/NoSpawnZones.xml"), (9, 9, 0, 0));
    assert_eq!(st("DB/pick_interval.csv"), (101, 97, 0, 0));
    assert_eq!(st("DB/MapObjects.dat"), (63769, 278, 0, 0));
}

#[test]
fn map_object_rows() {
    let Some(r) = root() else { return };
    let b = r.read("DB/MapObjects.dat").unwrap();
    assert_eq!(b[..17], [0, 1, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 1, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(b.last(), Some(&0x0B));
    let objs = parse_map_objects(&b).unwrap();
    assert_eq!(objs.len(), 278);
    assert_eq!(objs.iter().map(|(_, v)| v.len()).sum::<usize>(), 63769);
    let keys: Vec<u32> = objs.iter().take(5).map(|(k, _)| *k).collect();
    assert_eq!(keys, [10001000, 10002000, 10003000, 10004000, 10014000]);
    assert_eq!(objs[0].1.len(), 297);
    let o = &objs[0].1[0];
    assert_eq!(
        (o.name.as_str(), o.width, o.height, o.center_x, o.center_y, o.x, o.y, o.dir),
        ("08_iwa_snow01", 2, 2, 1, 1, 159, 201, 4)
    );
    // position_matrix vectors: a real object with the stated name, footprint and direction exists.
    let find = |map: u32, name: &str, dir: u8| {
        let mut v = objs.iter().filter(|(k, _)| *k == map).flat_map(|(_, v)| v);
        v.find(|o| o.name == name && o.dir == dir).cloned().unwrap()
    };
    let shape = |o: &lumeris_db::map::objects::MapObjectRaw| (o.width, o.height, o.center_x, o.center_y, o.dir);
    let o = find(10018000, "20_sotoko_18", 1);
    assert_eq!(shape(&o), (3, 3, 1, 1, 1));
    assert_eq!(position_matrix(&o), [(-2, 0), (-1, 1), (0, 2), (-1, -1), (0, 0), (1, 1), (0, -2), (1, -1), (2, 0)]);
    let o = find(10020000, "07_iwa_0602", 3);
    assert_eq!(shape(&o), (3, 3, 1, 1, 3));
    assert_eq!(position_matrix(&o), [(0, 2), (1, 1), (2, 0), (-1, 1), (0, 0), (1, -1), (-2, 0), (-1, -1), (0, -2)]);
    let o = find(10004000, "20_souko03", 2);
    assert_eq!(shape(&o), (3, 2, 1, 1, 2));
    assert_eq!(position_matrix(&o), [(-1, 1), (0, 1), (-1, 0), (0, 0), (-1, -1), (0, -1)]);
    let o = find(10001000, "29_kita_saku01", 6);
    assert_eq!(shape(&o), (1, 3, 0, 1, 6));
    assert_eq!(position_matrix(&o), [(1, 0), (0, 0), (-1, 0)]);
    let all = objs.iter().flat_map(|(_, v)| v);
    assert_eq!(all.clone().filter(|o| o.name.contains("kadoukyo")).count(), 19);
    assert_eq!(all.filter(|o| o.name.contains("hasi")).count(), 95);

    let mut z = parse_zip(&r.read("DB/MapInfo.zip").unwrap(), cfg().client_encoding).unwrap();
    let before = z[&10023000].walkable.clone();
    apply(&objs, &mut z);
    let m = &z[&10023000];
    assert_eq!(m.walkable.iter().filter(|&&w| w == 0).count(), 46871);
    for (x, y) in [(1u8, 120u8), (1, 135), (4, 120), (4, 135)] {
        let i = usize::from(y) * 256 + usize::from(x);
        assert_ne!(before[i], 0, "({x},{y})");
        assert_eq!(m.walkable_at(x, y), Some(0), "({x},{y})");
    }
}

/// NPC rows.
#[test]
fn npc_rows() {
    let Some(r) = root() else { return };
    let c = cfg();
    let mut cx = LoadCx::new(&r, &c);
    let db = npc::load(&mut cx).unwrap();
    // npc.csv (4900) and npc2.csv (1551, one id also in npc.csv)
    assert_eq!(db.0.len(), 6450);
    let n = |id| {
        let n = db.get(id).unwrap();
        (n.name.as_str(), n.map_id, n.x, n.y)
    };
    assert_eq!(n(11000000), ("Guild Motoyu Guide", 30110000, 10, 16));
    assert_eq!(n(11000723), ("Tiny", 10071000, 243, 84));
    assert_eq!(n(11001665), ("_", 50061000, 33, 57));
    assert_eq!(n(12000170), ("Portable Trash Can", 0, 0, 0));
    assert!(db.get(10000003).is_none());
    assert_eq!(db.0.iter().filter(|n| n.name == "_").count(), 975);
    let ids: Vec<u32> = db.0.iter().map(|n| n.id).collect();
    assert_eq!(ids[..2], [11000000, 11000001]);
    // npc2.csv rows come after npc.csv rows
    assert_eq!(n(13000432), ("Tonka Researcher", 10062000, 86, 37));
    assert_eq!(n(*ids.last().unwrap()), ("_", 50303000, 42, 64));
    assert_eq!(ids.last(), Some(&18002871));
    let pos = |id| ids.iter().position(|&x| x == id).unwrap();
    assert!(pos(11000876) < pos(11000809));
}

/// Navigation rows.
#[test]
fn navi_rows() {
    let Some(r) = root() else { return };
    let c = cfg();
    let mut cx = LoadCx::new(&r, &c);
    let db = navi::load(&mut cx).unwrap();
    let t = db.new_player_navi();
    assert_eq!(t.categories.len(), 24);
    assert_eq!(t.categories.values().map(|c| c.events.len()).sum::<usize>(), 297);
    let steps: usize = t.categories.values().flat_map(|c| c.events.values()).map(|e| e.steps.len()).sum();
    assert_eq!(steps, 1574);
    assert_eq!(t.unique_steps.len(), 1573);
    let at = |u| t.unique_steps.get(&u).map(|s| (s.category, s.event, s.step));
    assert_eq!(at(10000140), Some((1, 1, 1)));
    assert_eq!(at(10000470), Some((1, 3, 5)));
    assert_eq!(at(10000450), Some((1, 3, 3)));
    assert_eq!(at(10201210), None);
    let e11 = &t.categories[&1].events[&1];
    let mut want = vec![10000140, 10000141];
    want.extend(10000150..=10000160);
    want.extend([10000170, 10000180, 10000181, 10000182, 10000183, 10000190, 10000200]);
    assert_eq!(e11.steps.keys().copied().collect::<Vec<_>>(), (1..=20).collect::<Vec<_>>());
    assert_eq!(e11.steps.values().copied().collect::<Vec<_>>(), want);
    let e57 = &t.categories[&5].events[&7];
    assert_eq!((e57.steps.len(), e57.steps.last_key_value()), (46, Some((&46, &10010840))));
    assert_eq!((step_bit(33), step_bit(46), step_bit(0), step_bit(1)), (1, 1 << 13, 1 << 31, 1));
    assert_eq!((e11.state, e11.display_steps, e11.finished_steps), (1, 1, 0));
    assert_eq!(t.rows_to_save().count(), 0);
    assert_eq!(t.event_of(10000450).map(|(r, _)| r), Some(StepRef { category: 1, event: 3, step: 3 }));

    assert_eq!(db.requirements.len(), 6);
    let mut keys: Vec<_> = db.requirements.keys().copied().collect();
    keys.sort();
    assert_eq!(keys, [(1, 1), (1, 2), (1, 3), (1, 4), (1, 5), (1, 11)]);
    let rule = &db.requirements[&(1, 1)];
    assert_eq!((rule.races.as_slice(), rule.min_level, rule.prereq_event), (&[3][..], 0, 0));
    let s = |race| navi::NaviSubject { race, ..Default::default() };
    assert!(db.is_visible(1, 1, &s(3), &t) && !db.is_visible(1, 1, &s(0), &t) && db.is_visible(2, 1, &s(0), &t));
    assert_eq!(cx.report.get("DB/naviinfo.csv").map(|s| (s.rows, s.keys, s.dups)), Some((1708, 1574, 89)));
}

/// Quest rows.
#[test]
fn quest_rows() {
    let Some(r) = root() else { return };
    let c = cfg();
    let mut cx = LoadCx::new(&r, &c);
    let db = quest::load(&mut cx).unwrap();
    let st = cx.report.get("DB/Quests").unwrap();
    assert_eq!((st.rows, st.keys, st.errors), (813, 759, 0));
    let mut groups: Vec<u32> = db.0.iter().map(|q| q.group_id).collect();
    groups.sort();
    groups.dedup();
    assert_eq!(groups.len(), 78);
    let q = db.get(10000001).unwrap();
    assert_eq!(
        (q.group_id, q.name.as_str(), q.quest_type, q.time_limit, q.reward_item, q.reward_count),
        (1, "Defeat the East City Pururu (Lv 1)", 1, 60, 60060000, 1)
    );
    assert_eq!((q.required_quest_point, q.dungeon_id, q.min_level, q.max_level), (1, 0, 255, 255));
    assert_eq!((q.job, q.job_type, q.race, q.gender), (1043, 0, 4, 2));
    assert_eq!((q.exp, q.jexp, q.gold, q.fame, q.cp), (55, 55, 80, 1, 0));
    assert_eq!((q.map_id, q.object_id, q.count), ([10025000, 0, 0], [10000000, 0, 0], [5, 0, 0]));
    assert_eq!((q.party, q.npc_source, q.npc_destination, q.quest_counter_name.as_deref()), (false, 0, 0, None));
    let q = db.get(50000001).unwrap();
    assert_eq!(
        (q.group_id, q.name.as_str(), q.min_level, q.map_id[0], q.party),
        (510, " Beta Test Tower Floor 1 Strategy!", 30, 60911000, true)
    );
    assert_eq!(db.group(510).map(|q| q.id).collect::<Vec<_>>(), (50000001..=50000009).collect::<Vec<_>>());
    for g in 500..510 {
        assert_eq!(db.group(g).count(), 0, "group {g}");
    }
    assert_eq!(db.group(1).map(|q| q.id).collect::<Vec<_>>(), [10000001, 10000002, 10000003, 10000004]);
    let d = |lv| q.difficulty(lv);
    assert_eq!(
        [d(27), d(26), d(20), d(39), d(40)],
        [
            QuestDifficulty::BestFit,
            QuestDifficulty::Normal,
            QuestDifficulty::TooHard,
            QuestDifficulty::Normal,
            QuestDifficulty::TooEasy
        ]
    );
    assert_eq!(db.get(10000001).unwrap().difficulty(1), QuestDifficulty::TooHard);
}

/// Title rows.
#[test]
fn title_rows() {
    let Some(r) = root() else { return };
    let c = cfg();
    let mut cx = LoadCx::new(&r, &c);
    let db = title::load(&mut cx).unwrap();
    assert_eq!(db.0.len(), 776);
    assert_eq!(cx.report.get("DB/title_info.csv").map(|s| s.errors), Some(0));
    let t = db.get(1).unwrap();
    assert_eq!(
        (t.name.as_str(), t.hp, t.mp, t.sp, t.matk_min, t.matk_max, t.def, t.mdef),
        ("Young Lady", 0, 120, 0, 9, 12, 3, 6)
    );
    assert_eq!((t.hit_range, t.avoid_melee, t.avoid_range, t.prerequisite_count), (5, 5, 5, 1));
    assert_eq!(t.prerequisites, [(300000000, 1)]);
    let t = db.get(2).unwrap();
    assert_eq!(
        (t.name.as_str(), t.sp, t.atk_min, t.atk_max, t.hit_melee, t.avoid_melee),
        ("Dreamer", 120, 15, 20, 5, 5)
    );
    assert_eq!(t.prerequisites, [(300000000, 2)]);
    let t = db.get(100).unwrap();
    assert_eq!(
        (t.name.as_str(), t.matk_min, t.matk_max, t.prerequisites.as_slice()),
        ("Fluffy", 6, 8, &[(100000061, 50)][..])
    );
    let t = db.get(214).unwrap();
    assert_eq!(t.name, "Associate Professor");
    assert_eq!(t.prerequisites, (300000105..=300000121).map(|k| (k, 1)).collect::<Vec<_>>());
}

/// Theater rows.
#[test]
fn theater_rows() {
    let Some(r) = root() else { return };
    let c = cfg();
    let mut cx = LoadCx::new(&r, &c);
    let db = theater::load(&mut cx).unwrap();
    let s = |h: u32, m: u32, sec: u32| h * 3600 + m * 60 + sec;
    let hm = |m: &theater::Movie| format!("{:02}:{:02}", m.start / 3600, m.start / 60 % 60);
    let sched = db.schedule(30191000);
    assert_eq!(sched.len(), 13);
    assert!(
        sched
            .iter()
            .all(|m| m.name == "Clannad OP" && m.ticket == 10047700 && (m.url.starts_with("mms://") && m.url.ends_with("/clannad")))
    );
    let times: Vec<String> = sched.iter().map(|m| hm(m)).collect();
    let want = "14:00 14:30 15:00 15:30 17:00 17:15 17:30 17:30 18:45 19:00 19:10 19:25 19:35";
    assert_eq!(times.join(" "), want);
    let next = |t| db.next_movie(30191000, t).map(hm);
    assert_eq!(next(s(16, 0, 0)).as_deref(), Some("17:00"));
    assert_eq!(next(s(19, 35, 0)).as_deref(), Some("14:00"));
    let n = db.next_movie(30191000, s(17, 20, 0)).unwrap();
    assert!(std::ptr::eq(n, sched[6]));
    let cur = |t| db.current_movie(30191000, t).map(hm);
    assert_eq!(cur(s(14, 2, 0)).as_deref(), Some("14:00"));
    assert_eq!((cur(s(14, 0, 0)), cur(s(14, 5, 0))), (None, None));
    assert_eq!(cur(s(14, 59, 59)).as_deref(), Some("14:30"));
    assert!(db.next_movie(1, 0).is_none() && db.current_movie(1, 0).is_none());
}

/// Treasure rows.
#[test]
fn treasure_rows() {
    let Some(r) = root() else { return };
    let c = cfg();
    let mut cx = LoadCx::new(&r, &c);
    let db = treasure::load(&mut cx).unwrap();
    assert_eq!(db.0.len(), 286);
    let st = cx.report.get("DB/Treasure").unwrap();
    assert_eq!((st.rows, st.keys, st.dups, st.errors), (286, 286, 0, 0));
    assert_eq!(db.0.iter().map(|g| g.items.len()).sum::<usize>(), 6205);
    let g = db.get("GOLD_A1").unwrap();
    let items: Vec<_> = g.items.iter().map(|i| (i.id, i.rate, i.count)).collect();
    assert_eq!(
        items,
        [
            (61020400, 1, 1),
            (50071551, 5, 1),
            (50070851, 9, 1),
            (50061601, 20, 1),
            (50061601, 25, 1),
            (50010454, 30, 1),
            (50041705, 10, 1)
        ]
    );
    assert_eq!(g.total_rate, 100);
    let p = |r| db.pick("GOLD_A1", r).map(|i| i.id);
    assert_eq!([p(0), p(1), p(5), p(6), p(99)], [61020400, 50071551, 50071551, 50070851, 50041705].map(Some));
    let tot = |n: &str| db.get(n).map(|g| (g.items.len(), g.total_rate));
    assert_eq!(tot("BOMB"), Some((9, 700)));
    assert_eq!(tot("Gather_Plant"), Some((30, 10000)));
    assert_eq!(tot("Gather_Any"), Some((95, 10000)));
    for empty in ["0", "STAMP_G", "TREASURE_BOX50"] {
        assert_eq!(tot(empty), Some((0, 0)), "{empty}");
    }
    assert_eq!((db.pick("STAMP_G", 0), db.pick("NOPE", 0)), (None, None));
}

/// A new DEM enters the Acropolis City Core (50080000) on a walkable cell in front of DEM-NS4410 (26,20).
#[test]
fn dem_tutorial_entry_cell() {
    let Some(db) = maps() else { return };
    let m = db.get(50080000).unwrap();
    let around: Vec<_> = (16..=24u8).map(|y| (y, m.walkable_at(26, y))).collect();
    assert!(m.walkable_at(26, 24).is_some_and(|c| c != 0), "26,y walkable: {around:?}");
}
