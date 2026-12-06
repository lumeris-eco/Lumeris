//! Data-tree and file-reader test vectors over the shipped game data directory (skipped when absent).

use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;

use lumeris_db::data::csv::{factory_rows, s_lines};
use lumeris_db::data::text::decode_text;
use lumeris_db::data::xml::{elements, parse_document, parse_xml_bytes};
use lumeris_db::data::{DataConfig, DataRoot, Dup, GameData, Table};

fn root() -> Option<DataRoot> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../run");
    if dir.join("DB").is_dir() {
        Some(DataRoot::new(dir))
    } else {
        eprintln!("run/ missing: skipped");
        None
    }
}

fn text(r: &DataRoot, rel: &str) -> String {
    decode_text(&r.read(rel).unwrap(), encoding_rs::UTF_8).into_owned()
}

fn names(v: &[String], prefix: &str) -> Vec<String> {
    v.iter().map(|p| p.strip_prefix(prefix).unwrap().to_owned()).collect()
}

#[test]
fn item_and_addition_search() {
    let Some(r) = root() else { return };
    let v = r.search("DB/", "item*.csv", false).unwrap();
    assert_eq!(
        v,
        [
            "item.csv",
            "item2.csv",
            "item3.csv",
            "item4.csv",
            "item5.csv",
            "item6.csv",
            "item7.csv",
            "item_transform.csv"
        ]
        .map(|n| format!("DB/{n}"))
    );
    let v = r.search("DB/", "Addition*.csv", false).unwrap();
    assert_eq!(v, ["DB/Addition1.csv"]);
    assert_eq!(factory_rows(&text(&r, &v[0])).count(), 0);
}

#[test]
fn treasure_recursive() {
    let Some(r) = root() else { return };
    let v = r.search("DB/Treasure", "*.xml", true).unwrap();
    let want = "CONTAINER.xml, Coopper.xml, GOLD.xml, Golem_Gather.xml, gudai.xml, Gulid.xml, Iris.xml, Jishang.xml, \
        kuji.xml, LOTTO1.xml, LOTTO2.xml, MUGEN.xml, SILVER.xml, STAMP.xml, ticket.xml, TIMBER_BOX.xml, \
        TREASURE_BOX.xml, treasure_Weapon.xml, Monster/BOMB.xml, Monster/ELECTRIC.xml, Monster/Kizuna.xml, \
        Monster/Nut.xml, Monster/Other.xml, Monster/SAKURA.xml, Monster/Theft.xml, Monster/treasure_Gungun.xml, \
        Monster/TREASURE_MACHINE.xml, Monster/treasure_Missing.xml";
    assert_eq!(names(&v, "DB/Treasure/").join(", "), want);
}

#[test]
fn top_level_only() {
    let Some(r) = root() else { return };
    let q = names(&r.search("DB/Quests", "*.xml", false).unwrap(), "DB/Quests/");
    assert_eq!(q.len(), 88);
    assert_eq!(q[..4], ["QuestDB_1.xml", "QuestDB_10.xml", "QuestDB_11.xml", "QuestDB_12.xml"]);
    assert_eq!(q[85..], ["QuestDB_7283.xml", "QuestDB_8.xml", "QuestDB_9.xml"]);
    let s = names(&r.search("DB/Spawns", "*.xml", false).unwrap(), "DB/Spawns/");
    assert_eq!(s.len(), 381);
    assert_eq!((s[0].as_str(), s[380].as_str()), ("10001000.xml", "50303000.xml"));
}

#[test]
fn partner_ai_missing() {
    let Some(r) = root() else { return };
    assert_eq!(r.search("DB/PartnerAI", "*.xml", true).unwrap_err().kind(), ErrorKind::NotFound);
    // Also runs the whole `GameData::load` sequence: every loader must succeed on the real tree.
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").unwrap();
    let (gd, _report) = GameData::load(&r, &cfg).unwrap();
    assert!(format!("{:?}", gd.partner_ai).starts_with("AiModeDb"));
}

#[test]
fn t7_resolve() {
    let Some(r) = root() else { return };
    let file = |p: &str| r.resolve(p).unwrap().strip_prefix(r.base()).unwrap().to_string_lossy().into_owned();
    assert_eq!(file("DB/irisdrawrate.csv"), "DB/IrisDrawRate.csv");
    assert_eq!(file("DB/partner_Equip.csv"), "DB/partner_equip.csv");
    assert_eq!(file("DB/KujiList.xml"), "DB/Kujilist.xml");
    assert_eq!(file("./DB/item.csv"), "DB/item.csv");
    assert_eq!(file("DB\\item.csv"), "DB/item.csv");
    assert_eq!(r.resolve("DB/../x").unwrap_err().kind(), ErrorKind::InvalidInput);
    assert!(!r.exists("DB/no_such_file.csv"));
}

/// Rows reaching the parser / distinct field 0.
#[test]
fn format_f_counts() {
    let Some(r) = root() else { return };
    let want = [
        ("item.csv", 8668, 8668),
        ("item2.csv", 244, 244),
        ("item3.csv", 557, 557),
        ("item4.csv", 5074, 5074),
        ("item5.csv", 2070, 2070),
        ("item6.csv", 1201, 1201),
        ("item7.csv", 10952, 10952),
        ("equipment_release.csv", 192, 192),
        ("furniture.csv", 2935, 2935),
        ("iris_ability_vector_info.csv", 215, 215),
        ("iris_card.csv", 5072, 5072),
        ("demic_chip.csv", 941, 941),
        ("synthe1.csv", 1751, 1751),
        ("npc.csv", 4900, 4900),
        ("naviinfo.csv", 1708, 1704),
        ("navirequire.csv", 6, 1),
        ("title_info.csv", 776, 776),
        ("tamairereward.csv", 110, 110),
        ("soul_status_param.csv", 550, 110),
        ("EXP.csv", 111, 111),
        ("Addition1.csv", 0, 0),
    ];
    for (f, rows, distinct) in want {
        let t = text(&r, &format!("DB/{f}"));
        let v: Vec<_> = factory_rows(&t).collect::<Result<_, _>>().unwrap();
        let keys: HashSet<&str> = v.iter().map(|row| row.get(0).unwrap()).collect();
        assert_eq!((f, v.len(), keys.len()), (f, rows, distinct));
    }
}

#[test]
fn item_fields() {
    let Some(r) = root() else { return };
    let t = text(&r, "DB/item.csv");
    let rows: Vec<_> = factory_rows(&t).map(Result::unwrap).collect();
    let row = |id: &str| rows.iter().find(|r| r.get(0) == Some(id)).unwrap();
    let a = row("10004701");
    assert_eq!((a.len(), a.get(3), a.get(5), a.get(180)), (181, Some("Pufferfish Liver"), Some("FOOD"), Some("0")));
    let b = row("10034407");
    assert_eq!(b.len(), 181);
    assert_eq!(
        b.get(175),
        Some("Has the effect of increasing$RHP, MP, SP Recovery by +20$Rfor Partner for 10 minutes.")
    );
    assert_eq!(b.get(5), Some("SCROLL"));
    let all: Vec<_> = r
        .search("DB/", "item*.csv", false)
        .unwrap()
        .iter()
        .flat_map(|f| factory_rows(&text(&r, f)).map(Result::unwrap).collect::<Vec<_>>())
        .collect();
    let c = all.iter().find(|r| r.get(0) == Some("20051482")).unwrap();
    assert_eq!(c.get(175), Some("Item Skill \"Master's Art\"$RLearning Scroll."));
}

#[test]
fn npc_fields() {
    let Some(r) = root() else { return };
    let t = text(&r, "DB/npc.csv");
    let rows: Vec<_> = factory_rows(&t).map(Result::unwrap).collect();
    let row = |id: &str| rows.iter().find(|r| r.get(0) == Some(id)).unwrap();
    let a = row("11001665");
    assert_eq!((a.len(), a.get(1)), (17, Some("0")));
    let b = row("11004474");
    assert_eq!((b.len(), b.get(1), b.get(17), b.get(18)), (19, Some("0"), Some("#演出用透明NPC：１"), Some("0")));
    let mut hist = std::collections::BTreeMap::new();
    for r in &rows {
        *hist.entry(r.len()).or_insert(0) += 1;
    }
    assert_eq!(hist.into_iter().collect::<Vec<_>>(), [(3, 4), (17, 4727), (18, 3), (19, 166)]);
}

/// `item*.csv` through the readers: 28 766 rows, 28 759 ids, the 7 duplicates keep the `item3.csv` row (first wins).
#[test]
fn item_first_wins() {
    let Some(r) = root() else { return };
    let mut t: Table<String, String> = Table::default();
    let mut rows = 0;
    for f in r.search("DB/", "item*.csv", false).unwrap() {
        if f.ends_with("item_transform.csv") {
            continue; // not an item table, the item loader skips it
        }
        for row in factory_rows(&text(&r, &f)) {
            rows += 1;
            t.insert(row.unwrap().get(0).unwrap().to_owned(), f.clone(), Dup::FirstWins);
        }
    }
    assert_eq!((rows, t.len()), (28_766, 28_759));
    for id in ["60088200", "60088300", "60088400", "60088500", "60088600", "60088900", "60089000"] {
        assert_eq!(t.get(&id.to_owned()).map(String::as_str), Some("DB/item3.csv"), "{id}");
    }
}

#[test]
fn hair_naive_split() {
    let Some(r) = root() else { return };
    let t = text(&r, "DB/hair_info.csv");
    let line = t.lines().nth(183).unwrap();
    let f: Vec<&str> = line.split(',').collect();
    assert_eq!(f.len(), 11);
    assert_eq!(
        (f[0], f[5], f[6], f[9], f[10]),
        ("10075219", "Elegant Straight Long", "\"No hair attached", "ハイカラ紹介状☆", "")
    );
}

/// Lines kept by the `s_lines` skip rules.
#[test]
fn format_s_counts() {
    let Some(r) = root() else { return };
    let want = [
        ("hair_info.csv", 586),
        ("face_info.csv", 1895),
        ("exchange_list.csv", 4694),
        ("exchange.csv", 1212),
        ("enhancetable.csv", 30),
        ("MasterEnhanceMaterial.csv", 24),
        ("iris_gacha_blank.csv", 11),
        ("iris_gacha_window.csv", 216),
        ("irisdrawrate.csv", 0),
        ("demic_chip_model.csv", 1000),
        ("monsterdrop.csv", 41),
        ("monster.csv", 5680),
        ("pet.csv", 14),
        ("partner_info.csv", 910),
        ("pet_limit.csv", 104),
        ("partner_basestat.csv", 914),
        ("partner_base_rank.csv", 0),
        ("partner_food.csv", 85),
        ("partner_food_recipe.csv", 78),
        ("partner_Equip.csv", 169),
        ("partner_talks_db.csv", 0),
        ("partner_motion_together.csv", 80),
        ("partner_actcube.csv", 1797),
        ("partner_skill_effect.csv", 925),
        ("monsterpict.csv", 3082),
        ("marionette.csv", 117),
        ("skill_timing.csv", 4),
        ("item_transform.csv", 251),
        ("fcastle_seed.csv", 21),
        ("fcastle_farm_book.csv", 12),
        ("dualjob_info.csv", 12),
        ("dualjob_skill_learn.csv", 933),
        ("mapname.csv", 1428),
        ("pick_interval.csv", 101),
        ("another_page.csv", 65),
        ("Announce.csv", 0),
    ];
    for (f, n) in want {
        let t = text(&r, &format!("DB/{f}"));
        let mut lines: Vec<&str> = s_lines(&t, f == "skill_timing.csv").map(|(_, l)| l).collect();
        if f == "item_transform.csv" {
            // the kuji loader drops rows whose first field is empty
            lines.retain(|l| !l.split(',').next().unwrap_or("").is_empty());
        }
        assert_eq!((f, lines.len()), (f, n));
    }
}

#[test]
fn shift_jis_lossy() {
    let Some(r) = root() else { return };
    let t = text(&r, "DB/fcastle_farm_book.csv");
    let (_, first) = s_lines(&t, false).next().unwrap();
    let p: Vec<&str> = first.split(',').collect();
    assert_eq!(p[0], "0");
    assert!(p[1].contains('\u{FFFD}'));
}

fn top_level(r: &DataRoot, rel: &str) -> usize {
    let s = parse_xml_bytes(&r.read(rel).unwrap()).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let doc = parse_document(&s).unwrap_or_else(|e| panic!("{rel}: {e}"));
    elements(doc.root_element()).count()
}

/// Top-level element counts.
#[test]
fn xml_counts() {
    let Some(r) = root() else { return };
    let want = [
        ("FishList.xml", 3),
        ("FishBook.xml", 12),
        ("SkillList.xml", 52),
        ("RingFame.xml", 40),
        ("ShopDB.xml", 349),
        ("ECOShop.xml", 10),
        ("ChipShop.xml", 23),
        ("NCShop.xml", 4),
        ("GShop.xml", 16),
        ("GShopAction.xml", 3),
        ("KujiList.xml", 153),
        ("CanFish.xml", 0),
        ("MapFlags.xml", 1210),
        ("NoSpawnZones.xml", 9),
        ("Dungeon/DungeonMaps.xml", 34),
        ("Dungeon/Dungeons.xml", 77),
        ("MobAI.xml", 1506),
        ("TheaterSchedule.xml", 13),
        ("ODWar.xml", 1),
        ("EnshuMap.xml", 7),
    ];
    for (f, n) in want {
        assert_eq!((f, top_level(&r, &format!("DB/{f}"))), (f, n));
    }
    let sum =
        |dir: &str, rec: bool| -> usize { r.search(dir, "*.xml", rec).unwrap().iter().map(|f| top_level(&r, f)).sum() };
    assert_eq!(sum("DB/Treasure", true), 286);
    assert_eq!(sum("DB/Quests", false), 813);
    assert_eq!(sum("DB/Spawns", false), 5178);
}

#[test]
fn strict_utf8_xml() {
    let Some(r) = root() else { return };
    let b = r.read("DB/Spawns/Dungeon/Dungeon_81.xml").unwrap();
    assert_eq!(b[76], 0xCC);
    assert!(parse_xml_bytes(&b).is_err());
}
