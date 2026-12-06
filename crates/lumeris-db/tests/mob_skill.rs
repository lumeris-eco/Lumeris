//! Mob, pet, skill, mob AI and EXP table test vectors over the shipped game data (skipped when absent).

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use lumeris_db::data::{DataConfig, DataRoot, LoadCx, LoadReport, LoadStat};
use lumeris_db::exp::{self, ExpTable};
use lumeris_db::global::{AttackType, Element, PcJob, Race};
use lumeris_db::item::ItemTables;
use lumeris_db::mob::ai::ai_flag;
use lumeris_db::mob::drop::{DEFAULT_DROP_RATE, drop_rate, parse_drop_groups};
use lumeris_db::mob::{self, AiModeDb, DropData, MobDb, MobType};
use lumeris_db::partner::PartnerDb;
use lumeris_db::skill::{self, SkillDb};
use lumeris_db::treasure;

fn root() -> Option<DataRoot> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../run");
    if dir.join("DB").is_dir() {
        Some(DataRoot::new(dir))
    } else {
        eprintln!("run/ missing: skipped");
        None
    }
}

fn with_cx<T>(f: impl FnOnce(&mut LoadCx) -> T) -> Option<(T, LoadReport)> {
    let r = root()?;
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").unwrap();
    let mut cx = LoadCx::new(&r, &cfg);
    let v = f(&mut cx);
    Some((v, cx.report))
}

fn mobs() -> Option<(MobDb, LoadReport)> {
    with_cx(|cx| {
        let treasure = treasure::load(cx).unwrap();
        mob::load(cx, &ItemTables::default(), &treasure).unwrap()
    })
}

fn skills() -> Option<(SkillDb, LoadReport)> {
    with_cx(|cx| skill::load(cx, &PartnerDb::default()).unwrap())
}

fn ai() -> Option<(AiModeDb, LoadReport)> {
    with_cx(|cx| mob::load_mob_ai(cx).unwrap())
}

fn stat(r: &LoadReport, f: &str) -> (u32, u32, u32, u32) {
    let LoadStat {
        rows,
        keys,
        dups,
        errors,
        ..
    } = r.get(f).unwrap().clone();
    (rows, keys, dups, errors)
}

/// Row, key, duplicate and error counts per file.
#[test]
fn counts() {
    let Some((db, r)) = mobs() else { return };
    assert_eq!(stat(&r, "DB/monsterdrop.csv"), (41, 41, 0, 0));
    assert_eq!(stat(&r, "DB/monster.csv"), (5680, 5680, 0, 0));
    assert_eq!(stat(&r, "DB/pet.csv"), (14, 14, 0, 0));
    assert_eq!(stat(&r, "DB/partner_info.csv"), (910, 910, 0, 0));
    assert_eq!(stat(&r, "DB/pet_limit.csv"), (104, 104, 0, 0));
    let all: Vec<_> = db.mobs().collect();
    assert_eq!(all.iter().filter(|m| m.name == "0").count(), 326);
    assert_eq!(all.iter().filter(|m| m.boss).count(), 1270);
    let stamps: Vec<_> = all.iter().filter_map(|m| m.stamp_drop.as_ref()).collect();
    assert_eq!(stamps.len(), 261);
    assert!(stamps.iter().all(|s| s.rate == 0));
    assert_eq!(all.iter().map(|m| m.mob_type).collect::<HashSet<_>>().len(), 581);
    let drops = || {
        all.iter()
            .flat_map(|m| m.drop_items.iter().chain(&m.drop_items_special))
    };
    let placeholder = drops()
        .filter(|d| d.item_id == 10000000 && d.party && d.treasure_group.is_none())
        .count();
    assert_eq!(placeholder, 25604);
    assert_eq!(drops().filter(|d| d.treasure_group.is_some()).count(), 827);
    assert_eq!(drops().count(), 25604 + 13329 + 827);
    let mut hist = BTreeMap::new();
    for m in &all {
        *hist.entry(m.drop_items.len()).or_insert(0) += 1;
    }
    assert_eq!(hist, BTreeMap::from([(5, 3232), (6, 706), (7, 1742)]));
    let race = |r: Race| all.iter().filter(|m| m.race == r).count();
    assert_eq!(
        [
            Race::MAGIC_CREATURE,
            Race::NONE,
            Race::MACHINE,
            Race::ANIMAL,
            Race::PLANT,
            Race::HUMAN
        ]
        .map(race),
        [1718, 571, 570, 505, 470, 438]
    );
    assert_eq!(
        [
            Race::ROCK,
            Race::UNDEAD,
            Race::INSECT,
            Race::ELEMENT,
            Race::BIRD,
            Race::WATER_ANIMAL
        ]
        .map(race),
        [289, 267, 251, 210, 201, 190]
    );
    let items = drops()
        .filter(|d| d.treasure_group.is_none() && !(d.item_id == 10000000 && d.party))
        .count();
    assert_eq!(items, 13329);
    assert_eq!(db.mobs().next().unwrap().id, 10000000);
}

/// `monsterdrop.csv` rows.
#[test]
fn monsterdrop() {
    let Some(r) = root() else { return };
    let text =
        lumeris_db::data::text::decode_text(&r.read("DB/monsterdrop.csv").unwrap(), encoding_rs::UTF_8).into_owned();
    let (g, _) = parse_drop_groups(&text, "x");
    assert_eq!(
        drop_rate(&g, 3),
        [
            "5000",
            "4000",
            "1000",
            "100",
            "2000",
            "10",
            "1",
            "0",
            "10111",
            "標準（４割の敵が落とす）"
        ]
    );
    assert_eq!(
        drop_rate(&g, 17)[..8],
        ["5000", "3000", "1500", "13", "100", "380", "7", "0"]
    );
    assert_eq!(drop_rate(&g, 999), DEFAULT_DROP_RATE);
}

fn d(item: u32, tg: Option<&str>, party: bool, rate: i32) -> DropData {
    DropData {
        item_id: item,
        treasure_group: tg.map(str::to_owned),
        rate,
        party,
        public: false,
    }
}

fn ph(rate: i32) -> DropData {
    d(10000000, None, true, rate)
}

/// `monster.csv` rows.
#[test]
fn monster_rows() {
    let Some((db, _)) = mobs() else { return };
    let m = db.mob(10000000).unwrap();
    assert_eq!(
        (m.name.as_str(), m.pictid, m.mob_type, m.mob_type as u16, m.race),
        ("Prulu", 10000000, MobType::PLANT, 14, Race::PLANT)
    );
    assert_eq!(
        (m.boss, m.fly, m.undead, m.level, m.hp, m.mp, m.sp, m.speed),
        (false, false, false, 1, 23, 0, 0, 200)
    );
    assert_eq!(
        (m.atk_min, m.atk_max, m.attack_type, m.matk_min, m.matk_max),
        (5, 7, AttackType::Blow, 1, 1)
    );
    assert_eq!((m.def_add, m.def, m.mdef_add, m.mdef), (0, 0, 0, 0));
    assert_eq!(
        (
            m.hit_melee,
            m.hit_ranged,
            m.hit_magic,
            m.avoid_melee,
            m.avoid_ranged,
            m.avoid_magic
        ),
        (5, 95, 10, 0, 0, 200)
    );
    assert_eq!(
        (m.cri, m.criavd, m.resilience, m.aspd, m.cspd, m.range),
        (3, 1, 100, 200, 200, 1.0)
    );
    assert_eq!(
        (m.elements.0, m.base_exp, m.job_exp, m.guide_flag, m.guide_id),
        ([0; 7], 3, 1, 1, 475)
    );
    assert_eq!(m.stamp_drop, Some(d(10050900, None, false, 0)));
    assert_eq!(
        m.drop_items,
        [
            d(10000104, None, false, 5000),
            d(10032800, None, false, 4000),
            d(10001805, None, false, 1000),
            d(10032803, None, false, 100),
            ph(2000),
            d(10034507, None, false, 10),
            d(10034508, None, false, 1)
        ]
    );
    assert!(m.drop_items_special.is_empty());

    let m = db.mob(10020000).unwrap();
    assert_eq!(
        (
            m.name.as_str(),
            m.mob_type as u16,
            m.race,
            m.fly,
            m.level,
            m.hp,
            m.mp,
            m.sp
        ),
        ("Dracky", 51, Race::BIRD, true, 19, 230, 62, 112)
    );
    assert_eq!(
        (m.speed, m.atk_min, m.atk_max, m.attack_type, m.matk_min, m.matk_max),
        (230, 30, 47, AttackType::Slash, 38, 55)
    );
    assert_eq!(
        (
            m.def_add,
            m.def,
            m.mdef_add,
            m.mdef,
            m.hit_melee,
            m.hit_ranged,
            m.hit_magic
        ),
        (9, 9, 30, 10, 51, 101, 24)
    );
    assert_eq!(
        (
            m.avoid_melee,
            m.avoid_ranged,
            m.avoid_magic,
            m.cri,
            m.criavd,
            m.aspd,
            m.cspd
        ),
        (30, 0, 200, 3, 2, 300, 200)
    );
    assert_eq!(
        (
            m.elements[Element::Dark],
            m.base_exp,
            m.job_exp,
            m.guide_flag,
            m.guide_id
        ),
        (80, 136, 68, 1, 385)
    );
    assert_eq!(m.stamp_drop.as_ref().map(|s| (s.item_id, s.rate)), Some((10050941, 0)));
    assert_eq!(
        m.drop_items,
        [
            ph(5000),
            d(10006300, None, false, 3000),
            ph(1500),
            d(90000044, None, false, 13),
            ph(100),
            d(10019900, None, false, 380),
            d(10045100, None, false, 7)
        ]
    );

    let m = db.mob(11004411).unwrap();
    assert_eq!(
        (
            m.mob_type as u16,
            m.race,
            m.boss,
            m.level,
            m.hp,
            m.speed,
            m.atk_min,
            m.atk_max
        ),
        (3, Race::HUMAN, true, 110, 1000, 169, 276, 415)
    );
    assert_eq!(
        (m.matk_min, m.matk_max, m.def_add, m.def, m.mdef_add, m.mdef),
        (348, 122, 279, 42, 170, 57)
    );
    assert_eq!(
        (
            m.cri,
            m.criavd,
            m.resilience,
            m.aspd,
            m.cspd,
            m.range,
            m.stamp_drop.is_none()
        ),
        (351, 319, 235, 107, 242, 298.0, true)
    );
    assert_eq!((m.name.as_str(), m.pictid, m.mp, m.sp), ("Orthos", 11004410, 201, 201));
    assert_eq!(
        (
            m.hit_melee,
            m.hit_ranged,
            m.hit_magic,
            m.avoid_melee,
            m.avoid_ranged,
            m.avoid_magic
        ),
        (186, 141, 182, 367, 354, 212)
    );
    assert_eq!(
        (m.elements.0, m.base_exp, m.job_exp, m.guide_flag, m.guide_id),
        ([0; 7], 0, 0, 0, 0)
    );
    assert_eq!(m.drop_items, [ph(5000), ph(1000), ph(1000), ph(1000), ph(0)]);
    assert_eq!(m.drop_items_special, [ph(1000), ph(1000)]);

    let m = db.mob(10180105).unwrap();
    assert_eq!(
        (
            m.mob_type as u16,
            m.race,
            m.undead,
            m.level,
            m.speed,
            m.atk_min,
            m.atk_max
        ),
        (94, Race::UNDEAD, true, 83, 283, 393, 336)
    );
    assert_eq!(
        (
            m.elements[Element::Dark],
            m.base_exp,
            m.job_exp,
            m.guide_flag,
            m.guide_id
        ),
        (30, 23300, 21030, 1, 843)
    );
    assert_eq!(
        (m.name.as_str(), m.pictid, m.hp, m.mp, m.sp, m.matk_min, m.matk_max),
        ("Old Zombie", 10180100, 1000, 201, 201, 367, 499)
    );
    assert_eq!((m.def_add, m.def, m.mdef_add, m.mdef), (489, 98, 337, 47));
    assert_eq!(
        (
            m.hit_melee,
            m.hit_ranged,
            m.hit_magic,
            m.avoid_melee,
            m.avoid_ranged,
            m.avoid_magic
        ),
        (455, 214, 379, 187, 392, 409)
    );
    assert_eq!(
        (m.cri, m.criavd, m.resilience, m.aspd, m.cspd, m.range),
        (423, 418, 440, 170, 294, 251.0)
    );
    // group 8; real drops in slots 5 and 6 stay in the normal list; cell 120 is "0", so no stamp
    assert_eq!(
        m.drop_items,
        [
            ph(7000),
            d(10024900, None, false, 2000),
            d(10056700, None, false, 1000),
            ph(100),
            d(90000043, None, false, 0),
            d(10056700, None, false, 10),
            d(10009600, None, false, 1)
        ]
    );
    assert!(m.drop_items_special.is_empty() && m.stamp_drop.is_none());

    let m = db.mob(17150003).unwrap();
    assert_eq!(
        (m.mob_type as u16, m.race, m.boss, m.fly, m.level, m.hp, m.attack_type),
        (515, Race::HUMAN, true, true, 120, 0, AttackType::Blow)
    );
    assert_eq!(
        (
            m.elements[Element::Earth],
            m.elements[Element::Holy],
            m.elements[Element::Dark]
        ),
        (30, 10, 20)
    );
    assert_eq!(
        (m.drop_items.clone(), m.drop_items_special.clone()),
        (vec![ph(0); 5], vec![ph(0); 2])
    );

    let k = |r| d(0, Some("Kizuna"), false, r);
    let m = db.mob(10000701).unwrap();
    assert_eq!(
        m.drop_items,
        [k(5000), k(1000), k(1000), k(1000), ph(0), k(1000), k(1000)]
    );
    assert_eq!((m.guide_flag, m.guide_id), (2, 338));

    let m = db.mob(10000006).unwrap();
    assert_eq!((m.mob_type as u16, m.boss), (159, true));
    let p = |i, r| d(i, None, true, r);
    assert_eq!(
        m.drop_items,
        [
            p(10001805, 10000),
            p(10001805, 2500),
            p(10032803, 900),
            p(10032803, 98),
            p(10032803, 5),
            p(10034507, 2496),
            d(10005200, None, false, 1)
        ]
    );
    assert!(db.mob(1).is_none());
}

/// Pets and pet limits (Dark Drago / Bipedal Robot: level, base stats, cri/criavd and aspd/cspd come from the
/// columns under their own headers).
#[test]
fn pets_and_limits() {
    let Some((db, _)) = mobs() else { return };
    let p = db.pet(10260001).unwrap();
    assert_eq!(
        (p.mob_type as u16, p.pictid, p.hp, p.speed, p.level, p.attack_type),
        (84, 10260001, 0, 0, 0, AttackType::Blow)
    );

    let p = db.pet(10760901).unwrap();
    assert_eq!(
        (
            p.name.as_str(),
            p.mob_type as u16,
            p.level,
            p.str,
            p.intel,
            p.hp,
            p.mp,
            p.sp,
            p.speed
        ),
        ("Dark Drago", 139, 1, 1, 1, 320, 0, 0, 450)
    );
    assert_eq!(
        (p.atk_min, p.atk_max, p.attack_type, p.matk_min, p.matk_max),
        (49, 49, AttackType::Slash, 43, 43)
    );
    assert_eq!(
        (
            p.def_add,
            p.def,
            p.mdef_add,
            p.mdef,
            p.hit_melee,
            p.hit_ranged,
            p.hit_magic
        ),
        (37, 26, 18, 10, 43, 24, 13)
    );
    assert_eq!((p.avoid_melee, p.avoid_ranged, p.avoid_magic), (28, 15, 14));
    assert_eq!((p.cri, p.criavd, p.aspd, p.cspd), (21, 4, 150, 130));

    let p = db.pet(10840000).unwrap();
    assert_eq!(
        (
            p.mob_type as u16,
            p.hp,
            p.mp,
            p.sp,
            p.atk_min,
            p.attack_type,
            p.matk_max
        ),
        (140, 2000, 250, 250, 150, AttackType::Blow, 300)
    );
    assert_eq!(
        (
            p.def_add,
            p.def,
            p.mdef_add,
            p.mdef,
            p.hit_magic,
            p.avoid_melee,
            p.avoid_ranged,
            p.avoid_magic
        ),
        (50, 15, 30, 20, 100, 70, 60, 50)
    );
    assert_eq!((p.cri, p.criavd, p.aspd, p.cspd), (10, 10, 250, 250));
    assert_eq!(
        (p.atk_max, p.matk_min, p.hit_melee, p.hit_ranged, p.speed, p.level),
        (150, 300, 100, 100, 450, 1)
    );

    let p = db.pet(10000000).unwrap();
    assert_eq!(
        (
            p.name.as_str(),
            p.mob_type,
            p.speed,
            p.attack_type,
            p.level,
            p.hp,
            p.atk_min,
            p.atk_max
        ),
        ("Pulul", MobType::PLANT, 430, AttackType::Blow, 41, 2000, 200, 250)
    );
    assert_eq!((p.def_add, p.def, p.aspd, p.cspd), (100, 20, 500, 0));
    let p = db.pet(10010003).unwrap();
    assert_eq!(
        (p.mob_type as u16, p.speed, p.attack_type, p.level),
        (51, 500, AttackType::Stab, 41)
    );

    let l = db.pet_limit(10010003).unwrap();
    assert_eq!(
        (
            l.name.as_str(),
            l.str,
            l.intel,
            l.hp,
            l.mp,
            l.sp,
            l.speed,
            l.atk_min,
            l.atk_max,
            l.attack_type
        ),
        ("Cuckoo", 1, 1, 300, 0, 0, 500, 50, 50, AttackType::Stab)
    );
    assert_eq!(
        (l.matk_min, l.matk_max, l.def_add, l.def, l.mdef_add, l.mdef),
        (25, 25, 30, 20, 30, 20)
    );
    assert_eq!(
        (
            l.hit_melee,
            l.hit_ranged,
            l.hit_magic,
            l.avoid_melee,
            l.avoid_ranged,
            l.avoid_magic
        ),
        (30, 10, 45, 35, 20, 25)
    );
    assert_eq!(
        (
            l.cri,
            l.criavd,
            l.aspd,
            l.cspd,
            l.base_exp,
            l.job_exp,
            l.drop_items.len()
        ),
        (20, 6, 200, 200, 0, 0, 0)
    );
    assert_eq!(db.pet_limit(99999999).unwrap().id, 10010003);
}

/// `effect.ssp` rows.
#[test]
fn effect_ssp() {
    let Some(r) = root() else { return };
    let b = r.read("DB/effect.ssp").unwrap();
    assert_eq!(&b[..4], &0x0003_0000u32.to_le_bytes());
    assert_eq!(
        &b[0x30000..0x30012],
        [
            0x64, 0, 0, 0, 0, 0x67, 0x27, 0x59, 0x48, 0, 0x50, 0, 0x0a, 0x4e, 0x47, 0x53, 0, 0
        ]
    );
    let Some((db, rep)) = skills() else { return };
    assert_eq!(stat(&rep, "DB/effect.ssp"), (10172, 10172, 0, 0));
    // 5490 distinct ids, 50 of them without level 1
    let ids: Vec<u32> = (0..=u32::from(u16::MAX))
        .filter(|&id| db.levels(id).is_some())
        .collect();
    assert_eq!(ids.len(), 5490);
    assert_eq!(ids.iter().filter(|&&id| db.get_skill(id, 0).is_none()).count(), 50);
    let s = |id, lv| db.get_skill(id, lv).unwrap().data;

    let x = s(100, 1);
    assert_eq!(
        (x.name.as_str(), x.active, x.max_lv, x.cast_time, x.delay, x.single_cd),
        ("最大HP上升", false, 5, 0, 0, 0)
    );
    assert_eq!(
        (
            x.mp,
            x.sp,
            x.ep,
            x.range,
            x.target,
            x.target2,
            x.effect_range,
            x.equip_flag,
            x.flag
        ),
        (0, 0, 0, -1, 1, 0, 0, 0, 0)
    );
    assert_eq!(
        db.levels(100).unwrap().keys().copied().collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );

    let x = s(3001, 1);
    assert_eq!(
        (
            x.name.as_str(),
            x.active,
            x.max_lv,
            x.cast_time,
            x.delay,
            x.single_cd,
            x.mp,
            x.sp
        ),
        ("魔法箭", true, 5, 800, 0, 1200, 10, 0)
    );
    assert_eq!(
        (
            x.range,
            x.target,
            x.target2,
            x.effect_range,
            x.equip_flag,
            x.flag,
            x.cast_range
        ),
        (6, 2, 1, 0, 0, 50, 0)
    );
    assert_eq!(s(3001, 5).mp, 26);

    let x = s(3054, 1);
    assert_eq!(
        (
            x.name.as_str(),
            x.cast_time,
            x.single_cd,
            x.mp,
            x.range,
            x.target,
            x.target2,
            x.flag
        ),
        ("治愈术", 1000, 1000, 7, 5, 2, 1, 226)
    );
    let x = s(2005, 1);
    assert_eq!(
        (
            x.name.as_str(),
            x.active,
            x.max_lv,
            x.sp,
            x.range,
            x.target,
            x.target2,
            x.equip_flag,
            x.flag
        ),
        ("迅捷之剑", true, 3, 18, -1, 1, 1, 4098, 68)
    );
    let x = s(6501, 1);
    assert_eq!(
        (
            x.name.as_str(),
            x.mp,
            x.sp,
            x.range,
            x.target,
            x.target2,
            x.effect_range,
            x.flag
        ),
        ("猛鸟尖啸", 6, 6, -1, 1, 2, 2, 20)
    );
    assert_eq!((x.cast_time, x.delay, x.single_cd), (0, 0, 0));

    assert!(db.get_skill(3326, 0).is_none());
    assert!(db.get_skill(3326, 2).is_some());
    let k = db.get_skill(3001, 0).unwrap();
    assert_eq!((k.level, k.data.lv), (0, 1));
    assert!(db.get_skill(3001, 6).is_none());
    assert!(db.get_skill(1, 1).is_none());
    let k = db.get_skill(3001, 1).unwrap();
    assert!(k.magical() && k.attack() && k.can_has_target() && !k.physical());
}

/// `SkillList.xml` rows.
#[test]
fn skill_list() {
    let Some((db, rep)) = skills() else { return };
    assert_eq!(stat(&rep, "DB/SkillList.xml"), (52, 52, 0, 0));
    let sw = db.skill_list(PcJob::SWORDMAN);
    assert_eq!(sw[..6], [(2115, 1), (100, 2), (103, 3), (102, 4), (105, 5), (108, 6)]);
    assert_eq!(sw.len(), 27);
    assert!(db.skill_list(PcJob::NOVICE).is_empty() && db.skill_list(PcJob::JOKER).is_empty());
    assert_eq!(
        [PcJob::BREEDER, PcJob::GARDNER, PcJob::STRIKER].map(|j| db.skill_list(j).len()),
        [12, 13, 28]
    );
    let jobs = (0..=1042).map(PcJob).filter(|&j| !db.skill_list(j).is_empty());
    let all: Vec<_> = jobs.flat_map(|j| db.skill_list(j).iter().copied()).collect();
    assert_eq!(all.len(), 1017);
    assert!(all.iter().all(|&(id, _)| db.levels(id).is_some()));
    assert_eq!(
        (all.iter().map(|e| e.1).min(), all.iter().map(|e| e.1).max()),
        (Some(1), Some(50))
    );
}

/// Skill timing from `skill_timing.csv` alone, before the partner pass.
#[test]
fn skill_timing() {
    let Some((db, rep)) = skills() else { return };
    assert_eq!(stat(&rep, "DB/skill_timing.csv"), (4, 4, 0, 0));
    let x = db.get_skill(7083, 1).unwrap().data;
    // single cooldown -1 in the file: the effect.ssp value (0) stays
    assert_eq!(
        (x.cast_time, x.delay, x.single_cd, x.mp, x.sp, x.flag),
        (1000, 500, 0, 12, 0, 50)
    );
    let x = db.get_skill(15265, 1).unwrap().data;
    assert_eq!((x.cast_time, x.delay, x.mp, x.sp), (1500, 800, 20, 0));
}

/// Skill timing after the partner pass.
#[test]
fn partner_timing() {
    let Some((db, rep)) = with_cx(|cx| {
        let items = lumeris_db::item::load(cx).unwrap();
        let (partners, _) = lumeris_db::partner::load(cx, &items).unwrap();
        skill::load(cx, &partners).unwrap()
    }) else {
        return;
    };
    // 925 effects applied, 5 stubbed (15519..15523)
    assert_eq!(stat(&rep, "partner skill timing").0, 925);
    assert!((15519..=15523).all(|id| db.get_skill(id, 1).unwrap().data.name == format!("PartnerSkill{id}")));
    let x = db.get_skill(7083, 1).unwrap().data;
    assert_eq!(
        (x.cast_time, x.delay, x.single_cd, x.mp, x.sp, x.flag),
        (2500, 800, 5000, 33, 0, 50)
    );
    let x = db.get_skill(15260, 1).unwrap().data;
    assert_eq!(
        (x.cast_time, x.delay, x.single_cd, x.mp, x.sp, x.flag),
        (800, 400, 1500, 0, 250, 52)
    );
    let x = db.get_skill(15265, 1).unwrap().data;
    assert_eq!(
        (x.cast_time, x.delay, x.single_cd, x.mp, x.sp, x.flag),
        (800, 400, 1500, 20, 0, 98)
    );
    let x = db.get_skill(15519, 1).unwrap().data;
    assert_eq!(
        (
            x.name.as_str(),
            x.active,
            x.max_lv,
            x.lv,
            x.range,
            x.cast_range,
            x.effect_range
        ),
        ("PartnerSkill15519", true, 1, 1, 6, 6, 5)
    );
    assert_eq!(
        (x.target, x.target2, x.flag, x.cast_time, x.delay, x.single_cd),
        (2, 0, 0x12, 1500, 600, 2000)
    );
}

/// Mob AI rows.
#[test]
fn mob_ai() {
    let Some((db, rep)) = ai() else { return };
    assert_eq!(stat(&rep, "DB/MobAI.xml"), (1506, 1489, 17, 0));
    assert_eq!(db.len(), 1492);
    let (_, k1, d1, _) = stat(&rep, "DB/TTMobAI");
    let (_, k2, d2, _) = stat(&rep, "DB/AnMobAI");
    assert_eq!((k1 + k2, d1 + d2), (3, 1));
    for id in [82000002, 10530000, 49510055, 49510039] {
        assert!(db.get(id).is_some(), "{id}");
    }

    let m = db.get(10000000).unwrap();
    assert_eq!(
        (m.ai, m.event_attacking_skill_rate, m.event_attacking.len(), m.distance),
        (0, 20, 0, 20)
    );
    let m = db.get(10020000).unwrap();
    assert_eq!(
        (m.ai, m.event_attacking_skill_rate, m.event_attacking.as_slice()),
        (1, 20, &[(7528, 100)][..])
    );
    assert!(m.has(ai_flag::ACTIVE));

    let m = db.get(10530000).unwrap();
    assert_eq!(
        (
            m.ai,
            m.is_new_ai,
            m.distance,
            m.short_cd,
            m.long_cd,
            m.skill_of_long.len()
        ),
        (3, true, 3, 3, 5, 0)
    );
    let s = m.skill_of_short[0].1;
    assert_eq!(
        (
            m.skill_of_short.len(),
            m.skill_of_short[0].0,
            s.cd,
            s.rate,
            s.max_hp,
            s.min_hp
        ),
        (1, 20009, 1, 60, 100, 0)
    );

    let m = db.get(49510039).unwrap();
    assert!(m.is_an_ai);
    assert_eq!(m.ai, 3);
    let l: Vec<_> = m
        .an_ai_skill_assemblage
        .iter()
        .map(|(id, l)| {
            (
                *id,
                l.max_hp,
                l.min_hp,
                l.rate,
                l.skills.iter().map(|(q, s)| (*q, s.skill_id)).collect::<Vec<_>>(),
            )
        })
        .collect();
    assert_eq!(
        l,
        [
            (1, 100, 0, 500, vec![(1, 2115), (2, 2201), (3, 20017)]),
            (2, 100, 0, 500, vec![(1, 3044), (2, 3032), (3, 3020), (4, 20017)]),
            (3, 30, 0, 20, vec![])
        ]
    );
    assert_eq!(m.an_ai_skill_assemblage[0].1.skills[2].1.delay, 2000);

    let mut hist = BTreeMap::new();
    for m in db.iter() {
        *hist.entry(m.ai).or_insert(0) += 1;
    }
    assert_eq!(
        hist,
        BTreeMap::from([
            (0, 393),
            (1, 512),
            (2, 9),
            (3, 49),
            (5, 17),
            (6, 440),
            (9, 17),
            (16, 20),
            (32, 1),
            (64, 34)
        ])
    );
    assert_eq!(db.iter().filter(|m| !m.event_attacking.is_empty()).count(), 774);
}

/// `EXP.csv` rows.
#[test]
fn exp_csv() {
    let Some((t, rep)) = with_cx(|cx| exp::load(cx).unwrap()) else {
        return;
    };
    let t: ExpTable = t;
    assert_eq!(stat(&rep, "DB/EXP.csv"), (111, 111, 0, 0));
    let row = |l| {
        let x = t.get(l).unwrap();
        [x.cexp, x.cexp2, x.jexp, x.jexp2, x.jexp3, x.dualjexp]
    };
    assert_eq!(row(1), [0; 6]);
    assert_eq!(row(2), [55, 165, 55, 318, 951, 125000000]);
    assert_eq!(row(50), [4375772, 13127317, 4375772, 181128184, 712266344, 18789024211]);
    assert_eq!(row(99), [196980262, 762032330, 0, 0, 0, 205035690150]);
    assert_eq!(row(110), [2704303332, 5268766044, 0, 0, 0, 300721678506]);
    assert_eq!(row(111), [3077932048, 5792347444, 0, 0, 0, 311628147481]);
    assert!(t.get(112).is_none());
}

/// `ActorMob::from_data` by mob id.
#[test]
fn actor_mob_from_data() {
    use lumeris_db::actor::{ActorMob, MobInfo};
    let Some((db, _)) = mobs() else { return };
    let m = ActorMob::from_data(&db, 10010000).unwrap();
    let s = &m.status;
    assert_eq!((m.mob_id(), m.level, m.max_hp, m.hp, m.max_mp, m.mp, m.max_sp, m.sp), (10010000, 8, 50, 50, 33, 33, 19, 19));
    assert_eq!((m.name.as_str(), m.speed(), m.race, m.boss()), ("Coccor", 245, Race::BIRD, false));
    assert_eq!((m.str(), m.mag(), m.vit(), m.dex(), m.agi(), m.int()), (15, 5, 6, 2, 13, 5));
    assert_eq!((s.attack_type, s.aspd, s.cspd, s.def, s.def_add, s.mdef, s.mdef_add), (AttackType::Stab, 216, 200, 6, 3, 10, 13));
    assert_eq!((s.min_atk1, s.min_atk2, s.min_atk3, s.max_atk1, s.max_atk2, s.max_atk3), (10, 10, 10, 14, 14, 14));
    assert_eq!((s.min_matk, s.max_matk, s.hit_critical, s.avoid_critical, s.hit_magic, s.avoid_magic), (7, 10, 4, 4, 15, 200));
    assert_eq!((s.hit_melee, s.hit_ranged, s.avoid_melee, s.avoid_ranged, s.undead), (16, 97, 1, 0, false));
    assert_eq!((m.mob_range, m.base_exp, m.job_exp), (0.0, 0, 0));
    assert!(m.drop_items.is_empty() && m.drop_items_special.is_empty());
    assert_eq!(m.abnormal.0, [0; 10]);

    let m = ActorMob::from_data(&db, 10000000).unwrap();
    let s = &m.status;
    assert_eq!((m.name.as_str(), m.level, m.hp, m.mp, m.sp, m.speed(), m.race), ("Prulu", 1, 23, 0, 0, 200, Race::PLANT));
    assert_eq!((s.attack_type, s.min_atk1, s.max_atk1, s.min_matk, s.max_matk), (AttackType::Blow, 5, 7, 1, 1));
    assert_eq!((s.def, s.def_add, s.mdef, s.mdef_add, s.hit_melee, s.hit_ranged, s.hit_magic), (0, 0, 0, 0, 5, 95, 10));
    assert_eq!((s.avoid_melee, s.avoid_ranged, s.avoid_magic, s.hit_critical, s.avoid_critical), (0, 0, 200, 3, 1));
    assert_eq!((s.aspd, s.cspd, m.elements.0), (200, 200, [0; 7]));

    assert!(ActorMob::from_data(&db, 1).is_none());

    // `ActorMob::from_info`: level stays 0 when info.level is 0; drops and exp come from info; def_add wraps as i16
    let info = MobInfo {
        max_hp: 7,
        name: "x".into(),
        def_add: 40000,
        base_exp: 9,
        range: 2.5,
        drop_items: vec![DropData { item_id: 5, ..DropData::default() }],
        ..MobInfo::default()
    };
    let m = ActorMob::from_info(&db, 10010000, &info).unwrap();
    assert_eq!((m.level, m.hp, m.name.as_str(), m.status.def_add, m.base_exp, m.mob_range), (0, 7, "x", -25536, 9, 2.5));
    assert_eq!((m.mob_id(), m.drop_items.len(), m.race), (10010000, 1, Race::NONE));
    let m = ActorMob::from_info(&db, 10010000, &MobInfo { level: 4, ..MobInfo::default() }).unwrap();
    assert_eq!(m.level, 4);
    assert!(ActorMob::from_info(&db, 1, &info).is_none());
}

/// `ActorPet::new(10260001, item)`, plus the ride pet and the shadow copy
#[test]
fn actor_pet_and_shadow() {
    use lumeris_db::actor::{ActorPc, ActorPet, ActorShadow};
    use lumeris_db::item::Item;
    let Some((db, _)) = mobs() else { return };
    // stats order: atk1 = 1, atk2 = 2, hp = 15, matk = 20
    let mut item = Item::default();
    (item.stats[15], item.stats[1], item.stats[2], item.stats[20]) = (500, 100, 7, 3);
    let p = ActorPet::new(&db, 10260001, &mut item).unwrap();
    let s = &p.status;
    assert_eq!((item.stats[15], item.stats[1], item.stats[2], item.stats[20]), (300, 50, 7, 3));
    assert_eq!((p.max_hp, p.hp, p.max_mp, p.max_sp), (300, 300, 0, 0));
    assert_eq!((p.name.as_str(), p.speed(), p.level, p.sight_range), ("Emil's Nekomata", 0, 0, 1500));
    assert_eq!((s.attack_type, s.aspd, s.cspd, s.def, s.def_add, s.mdef, s.mdef_add), (AttackType::Blow, 0, 0, 0, 0, 0, 0));
    assert_eq!((s.min_atk1, s.max_atk1, s.min_atk2, s.max_atk2, s.min_atk3, s.max_atk3), (50, 50, 7, 7, 0, 0));
    assert_eq!((s.min_matk, s.max_matk, s.hit_melee, s.hit_ranged, s.avoid_melee, s.avoid_ranged), (3, 3, 0, 0, 0, 0));
    assert_eq!((p.mob_id(), p.limits.as_ref().unwrap().id), (10260001, 10010003));

    // ride pet: the base stats apply, the item adds within its own limit row
    let lim = db.pet_limit(10760901).unwrap().clone();
    assert_eq!(lim.id, 10760901);
    let mut item = Item::default();
    item.stats[1] = i16::MAX;
    let p = ActorPet::new(&db, 10760901, &mut item).unwrap();
    assert_eq!(item.stats[1], lim.atk_max as i16);
    assert_eq!((p.name.as_str(), p.max_hp, p.speed(), p.status.attack_type), ("Dark Drago", 320, 450, AttackType::Slash));
    assert_eq!((p.status.min_atk1, p.status.min_atk2, p.status.min_matk), (49 + lim.atk_max, 49, 43));
    assert!(ActorPet::new(&db, 1, &mut item).is_none());

    // shadow: its own MobData with the creator's level, level 0, HP 1, speed 100
    let mut pc = ActorPc::new();
    pc.status.min_atk2 = 12;
    pc.status.cspd = 99;
    let mut sh = ActorShadow::new(&pc);
    assert_eq!((sh.level, sh.max_hp, sh.hp, sh.speed(), sh.sight_range), (0, 1, 1, 100, 1500));
    assert_eq!((sh.status.min_atk2, sh.status.cspd, sh.mob_id()), (12, 0, 0));
    sh.data_mut().range = 3.0;
    assert_eq!(sh.base_data.as_ref().unwrap().range, 3.0);
}
