//! Integration: `GameData::load` over the shipped game data directory (skipped when absent), with the whole
//! `LoadReport` pinned, plus the cross-table hooks wired in `data/mod.rs`.

use std::path::Path;
use std::time::Instant;

use lumeris_db::data::{DataConfig, DataRoot, GameData, LoadStat};
use lumeris_db::global::PcJob;
use lumeris_db::item::DecodeLookups;

/// `(file, rows, keys, dups, errors)` in load order, counted over the shipped files. Notable key counts: face 1820,
/// partner food recipes 45, partner motions 54, DEMIC chip models 100, dual jobs 12; the map name, flag,
/// pick-interval, map-object and navigation tables and `effect.ssp` are keyed per their own files.
const EXPECTED: &[(&str, u32, u32, u32, u32)] = &[
    ("DB/Addition1.csv", 0, 0, 0, 0),
    ("DB/item.csv", 8668, 8668, 0, 0),
    ("DB/item2.csv", 244, 244, 0, 0),
    ("DB/item3.csv", 557, 557, 0, 0),
    ("DB/item4.csv", 5074, 5074, 0, 0),
    ("DB/item5.csv", 2070, 2070, 0, 0),
    ("DB/item6.csv", 1201, 1201, 0, 0),
    ("DB/item7.csv", 10952, 10945, 7, 0),
    ("DB/equipment_release.csv", 192, 192, 0, 0),
    ("DB/furniture.csv", 2935, 2935, 0, 0),
    ("DB/hair_info.csv", 586, 586, 0, 0),
    ("DB/face_info.csv", 1895, 1820, 75, 0),
    ("DB/exchange_list.csv", 4694, 4694, 0, 0),
    ("DB/exchange.csv", 1212, 1212, 0, 0),
    ("DB/KujiList.xml", 153, 153, 0, 0),
    ("DB/item_transform.csv", 251, 251, 0, 0),
    ("DB/another_page.csv", 65, 65, 0, 0),
    ("DB/enhancetable.csv", 30, 30, 0, 0),
    ("DB/MasterEnhanceMaterial.csv", 24, 24, 0, 0),
    ("DB/iris_ability_vector_info.csv", 215, 215, 0, 0),
    ("DB/iris_card.csv", 5072, 5072, 0, 0),
    ("DB/iris_gacha_blank.csv", 11, 11, 0, 0),
    ("DB/iris_gacha_window.csv", 216, 216, 0, 0),
    ("DB/irisdrawrate.csv", 0, 0, 0, 0),
    ("DB/demic_chip_model.csv", 1000, 100, 0, 0),
    ("DB/demic_chip.csv", 941, 941, 0, 0),
    ("DB/synthe1.csv", 1751, 1751, 0, 0),
    ("DB/Treasure", 286, 286, 0, 0),
    ("DB/FishList.xml", 3, 3, 0, 0),
    ("DB/FishBook.xml", 12, 12, 0, 0),
    ("DB/monsterdrop.csv", 41, 41, 0, 0),
    ("DB/monster.csv", 5680, 5680, 0, 0),
    ("DB/pet.csv", 14, 14, 0, 0),
    ("DB/partner_info.csv", 910, 910, 0, 0),
    ("DB/pet_limit.csv", 104, 104, 0, 0),
    ("DB/partner_basestat.csv", 914, 914, 0, 0),
    ("DB/partner_info.csv", 910, 910, 0, 0),
    ("DB/partner_base_rank.csv", 0, 0, 0, 0),
    ("DB/partner_food.csv", 85, 85, 0, 0),
    ("DB/partner_food_recipe.csv", 78, 45, 0, 0),
    ("DB/partner_Equip.csv", 169, 169, 0, 0),
    ("DB/partner_talks_db.csv", 0, 0, 0, 0),
    ("DB/partner_motion_together.csv", 80, 54, 0, 0),
    ("DB/partner_actcube.csv", 1797, 1797, 0, 0),
    ("DB/partner_skill_effect.csv", 925, 925, 0, 0),
    ("DB/marionette.csv", 117, 117, 0, 0),
    ("DB/effect.ssp", 10172, 10172, 0, 0),
    ("DB/SkillList.xml", 52, 52, 0, 0),
    ("DB/skill_timing.csv", 4, 4, 0, 0),
    ("partner skill timing", 925, 925, 0, 0),
    ("DB/RingFame.xml", 40, 40, 0, 0),
    ("DB/Quests", 813, 759, 54, 0),
    ("DB/npc.csv", 4900, 4900, 0, 0),
    ("DB/npc2.csv", 1551, 1551, 1, 0),
    ("DB/naviinfo.csv", 1708, 1574, 89, 0),
    ("DB/navirequire.csv", 6, 6, 0, 0),
    ("DB/ShopDB.xml", 349, 349, 0, 0),
    ("DB/ECOShop.xml", 10, 10, 0, 0),
    ("DB/ChipShop.xml", 23, 23, 0, 0),
    ("DB/NCShop.xml", 4, 4, 0, 0),
    ("DB/GShop.xml", 16, 16, 0, 0),
    ("DB/GShopAction.xml", 3, 3, 0, 0),
    ("DB/fcastle_seed.csv", 21, 21, 0, 0),
    ("DB/fcastle_farm_book.csv", 12, 12, 0, 0),
    ("DB/dualjob_info.csv", 12, 12, 0, 0),
    ("DB/dualjob_skill_learn.csv", 933, 12, 0, 0),
    ("DB/MapInfo.zip", 1454, 1454, 0, 0),
    ("DB/mapname.csv", 1428, 1397, 1, 0),
    ("DB/CanFish.xml", 0, 0, 0, 0),
    ("DB/MapFlags.xml", 1210, 1193, 0, 0),
    ("DB/NoSpawnZones.xml", 9, 9, 0, 0),
    ("DB/pick_interval.csv", 101, 97, 0, 0),
    ("DB/MapObjects.dat", 63769, 278, 0, 0),
    ("DB/MobAI.xml", 1506, 1489, 17, 0),
    ("DB/TTMobAI", 2, 1, 1, 0),
    ("DB/AnMobAI", 2, 2, 0, 0),
    ("DB/Actors", 7, 7, 0, 0),
    ("DB/TheaterSchedule.xml", 13, 1, 0, 0),
    ("DB/ODWar.xml", 1, 1, 0, 0),
    ("DB/EnshuMap.xml", 7, 7, 0, 0),
    ("DB/title_info.csv", 776, 776, 0, 0),
    ("DB/tamairereward.csv", 110, 110, 0, 0),
    ("DB/soul_status_param.csv", 550, 550, 0, 0),
    ("DB/Announce.csv", 0, 0, 0, 0),
    ("DB/EXP.csv", 111, 111, 0, 0),
    ("DB/Dungeon/DungeonMaps.xml", 34, 34, 0, 0),
    ("DB/Dungeon/Dungeons.xml", 77, 77, 0, 0),
];

fn root() -> Option<DataRoot> {
    // the checkout may be nested inside another one, so look upwards for the game data directory
    let bin = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("run"))
        .find(|b| b.join("DB").is_dir());
    if bin.is_none() {
        eprintln!("run/ missing: skipped");
    }
    bin.map(DataRoot::new)
}

#[test]
fn game_data_load_report() {
    let Some(root) = root() else { return };
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").unwrap();
    let t = Instant::now();
    let (gd, report) = GameData::load(&root, &cfg).unwrap();
    eprintln!(
        "GameData::load: {:?} (target < 2 s, not asserted)",
        t.elapsed()
    );
    let want: Vec<LoadStat> = EXPECTED
        .iter()
        .map(|&(file, rows, keys, dups, errors)| LoadStat {
            file: file.into(),
            rows,
            keys,
            dups,
            errors,
        })
        .collect();
    assert_eq!(report.stats, want);

    // inventory decoding sees the DEMIC chip table through `GameData`.
    let chip = gd.econ.chips.items.iter().next().unwrap().chip_id;
    assert!(gd.chip_known(chip));
    assert!(!gd.chip_known(i16::MIN));
    // the partner AI directory is missing -> empty, not fatal.
    assert!(gd.partner_ai.is_empty());
}

#[test]
fn pc_job_parse() {
    assert_eq!(PcJob::parse("NOVICE"), Some(PcJob::NOVICE));
    assert_eq!(PcJob::parse(" gardner "), Some(PcJob::GARDNER));
    assert_eq!(PcJob::parse("None"), Some(PcJob::NONE));
    assert_eq!(PcJob::parse("1041"), Some(PcJob::BREEDER));
    assert_eq!(PcJob::parse("2"), Some(PcJob(2)));
    assert_eq!(PcJob::parse("swordman, KNIGHT"), Some(PcJob(1 | 13)));
    assert_eq!(PcJob::parse("NOVICE,"), None);
    assert_eq!(PcJob::parse("PRIEST"), None);
    assert_eq!(PcJob::parse(""), None);
}
