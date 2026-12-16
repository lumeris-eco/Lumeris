//! Item test vectors: real-data loaders over the shipped game data (skipped when absent), pure inventory and
//! classification vectors, blob round trips and never-panic checks.

use std::path::Path;

use lumeris_db::data::{DataConfig, DataRoot, LoadCx};
use lumeris_db::global::{AttackType, Element, PcJob};
use lumeris_db::ids::CharId;
use lumeris_db::item::addition::ItemAdditionDb;
use lumeris_db::item::another::paper_lv;
use lumeris_db::item::blob::{self, BlobError};
use lumeris_db::item::kuji::kuji_rate;
use lumeris_db::item::{
    self, ContainerType as C, DecodeLookups, DemicPanel, EquipSlot, Inventory,
    InventoryAddResult as Add, InventoryDeleteResult as Del, InventoryError, Item, ItemData,
    ItemDb, ItemStatPatch, ItemTables, ItemType, PlacedChip, SearchType, WarehousePlace,
};

/// The game data directory, searched upwards so it is also found from a nested checkout.
fn root() -> Option<DataRoot> {
    let found = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("run"))
        .find(|b| b.join("DB").is_dir());
    if found.is_none() {
        eprintln!("run/ missing: skipped");
    }
    found.map(DataRoot::new)
}

fn load() -> Option<(ItemTables, lumeris_db::data::LoadReport)> {
    let root = root()?;
    let cfg = DataConfig::from_labels("utf-8", "shift_jis").unwrap();
    let mut cx = LoadCx::new(&root, &cfg);
    let t = item::load(&mut cx).unwrap();
    Some((t, cx.report))
}

fn jobs(d: &ItemData) -> Vec<u16> {
    (0..=1043).filter(|&j| d.can_equip_job(PcJob(j))).collect()
}

const ALL_JOBS: usize = 52;

#[test]
fn loader_counts() {
    let Some((t, report)) = load() else { return };
    let stat = |f: &str| {
        report
            .get(f)
            .unwrap_or_else(|| panic!("{f} not in report"))
            .clone()
    };
    assert_eq!(t.items.rows(), 28_766);
    assert_eq!(t.items.len(), 28_759);
    let per_file: Vec<u32> = [
        "item.csv",
        "item2.csv",
        "item3.csv",
        "item4.csv",
        "item5.csv",
        "item6.csv",
        "item7.csv",
    ]
    .iter()
    .map(|f| stat(&format!("DB/{f}")).rows)
    .collect();
    assert_eq!(per_file, [8668, 244, 557, 5074, 2070, 1201, 10952]);
    assert!(
        report.stats.iter().all(|s| s.errors == 0),
        "{:?}",
        report.stats
    );
    assert!(
        report
            .get("DB/item_transform.csv")
            .is_some_and(|s| s.rows == 251)
    ); // read by the kuji loader, not by the item tables
    let d = t.items.get(60088200).unwrap(); // first wins: item3.csv, not item7.csv
    assert_eq!(
        (d.name.as_str(), d.item_type),
        ("Bamboo Fishing Rod", ItemType::ETC_WEAPON)
    );
    assert_eq!(stat("DB/Addition1.csv").rows, 0);
    assert!(t.additions.is_empty());
    assert_eq!(t.releases.len(), 192);
    assert_eq!(t.furniture.len(), 2935);
    assert_eq!(t.hairs.hairs().len(), 586);
    assert_eq!(
        (
            stat("DB/face_info.csv").rows,
            t.faces.len(),
            t.faces.item_ids().len()
        ),
        (1895, 1820, 19)
    );
    assert_eq!(
        &t.faces.item_ids()[..5],
        [16017500, 16017600, 16017700, 16017800, 16017900]
    );
    assert_eq!(t.exchange_list.len(), 4694);
    assert_eq!(t.exchanges.len(), 1212);
    assert_eq!((t.kuji.len(), t.kuji.entries()), (153, 1982));
    assert_eq!((t.transforms.len(), t.transforms.stuffs()), (121, 130));
    assert_eq!((t.another.len(), t.another.entries()), (13, 65));
    let no_trade = t.items.iter().filter(|d| d.no_trade).count();
    let wrp = t.items.iter().filter(|d| d.world_recycle_point > 0).count();
    assert_eq!((no_trade, wrp), (1187, 16_908)); // counted over the 28759 kept ids
}

#[test]
fn item_rows() {
    let Some((t, _)) = load() else { return };
    let g = |id| t.items.get(id).unwrap();

    let d = g(10000000);
    assert_eq!(
        (d.name.as_str(), d.item_type, d.icon_id, d.image_id),
        ("Unknown", ItemType::NONE, 10000000, 0)
    );
    assert_eq!(
        (d.repair_item, d.durability, d.stock, d.joint_job),
        (u32::MAX, 0, false, PcJob::NONE)
    );
    assert_eq!(
        (d.race, d.gender, d.possible_job),
        ([false; 4], [false; 2], 0)
    );

    // basic type / stock / durability vectors
    let t3 = |id| {
        let d = g(id);
        (d.item_type, d.stock, d.durability)
    };
    assert_eq!(t3(10020114), (ItemType::USE, true, 0));
    assert_eq!(t3(60010082), (ItemType::SWORD, false, 10));
    assert_eq!(t3(50010456).0, ItemType::SLACKS);
    assert_eq!(t3(50111700).0, ItemType::ACCESORY_FACE);
    assert_eq!(t3(10136900).0, ItemType::PARTNER);

    let d = g(10000103);
    assert_eq!(
        (d.name.as_str(), d.item_type, d.price, d.weight, d.volume),
        ("Heal Potion", ItemType::POTION, 300, 2, 2)
    );
    assert_eq!(
        (d.stock, d.usable, d.durability, d.effect_id, d.range, d.hp),
        (true, true, 0, 4118, 3, 300)
    );
    assert_eq!(
        (
            d.race,
            d.gender,
            jobs(d).len(),
            d.no_trade,
            d.world_recycle_point
        ),
        ([false; 4], [false; 2], 0, false, 0)
    );

    let d = g(60010300);
    assert_eq!(
        (
            d.name.as_str(),
            d.item_type,
            d.price,
            d.weight,
            d.volume,
            d.equip_volume
        ),
        ("Samla", ItemType::SWORD, 60000, 200, 80, 80)
    );
    assert_eq!(
        (d.repair_item, d.durability, d.double_hand, d.range),
        (10047801, 15, false, 1)
    );
    assert_eq!((d.atk1, d.atk2, d.atk3), (27, 36, 29));
    assert_eq!(d.element.0, [0, 0, 0, 0, 10, 0, 0]);
    assert_eq!(d.element[Element::Earth], 10);
    assert_eq!(
        (d.race, d.gender, d.possible_lv, d.hand_motion),
        ([true; 4], [true; 2], 35, 2)
    );
    assert_eq!(jobs(d), [1, 3, 5, 7, 11, 13, 15, 17]);
    assert_eq!(d.equip_slots(), [EquipSlot::RightHand]);
    assert_eq!(d.item_type.attack_type(), AttackType::Slash);
    assert!(d.item_type.is_weapon());

    let d = g(60011800);
    assert_eq!(
        (
            d.item_type,
            d.icon_id,
            d.double_hand,
            d.durability,
            d.max_slot
        ),
        (ItemType::SWORD, 60011850, true, 40, 1)
    );
    assert_eq!(d.equip_slots(), [EquipSlot::RightHand, EquipSlot::LeftHand]);
    assert_eq!(
        (d.passive_skill, d.range, d.str, d.dex, d.int),
        (1500, 2, 3, 1, 2)
    );
    assert_eq!(
        (d.atk1, d.atk2, d.atk3, d.hit_melee, d.hit_critical),
        (65, 174, 69, 20, 10)
    );
    assert_eq!(
        (d.possible_lv, jobs(d), d.world_recycle_point),
        (110, vec![1, 3, 5, 7], 10)
    );

    let d = g(50057300);
    assert_eq!(
        (d.item_type, d.joint_job, d.race, d.possible_lv),
        (
            ItemType::JOINT_SYMBOL,
            PcJob::BREEDER,
            [true, true, true, false],
            30
        )
    );
    assert_eq!(
        (d.def, d.mdef, d.equip_slots()),
        (1, 1, &[EquipSlot::ChestAcce][..])
    );
    assert_eq!(jobs(d).len(), ALL_JOBS);

    let d = g(50000000);
    assert_eq!(
        (
            d.item_type,
            d.price,
            d.durability,
            d.current_slot,
            d.def,
            d.mdef
        ),
        (ItemType::ARMOR_UPPER, 150, 5, 1, 1, 1)
    );
    assert_eq!(
        (d.gender, d.possible_lv, jobs(d).len()),
        ([true, false], 1, ALL_JOBS)
    );
    assert!(d.item_type.is_armor());

    let d = g(10001403);
    assert_eq!(
        (d.item_type, d.stock, d.usable, d.effect_id, d.range),
        (ItemType::BAIT_INSECT, true, true, 5045, 2)
    );
    assert_eq!((d.duration, d.delay, d.pet_id), (10000, 500, 90010005));

    // item7.csv CONECO Bit
    let d = g(50094900);
    assert_eq!(
        (
            d.name.as_str(),
            d.item_type,
            d.price,
            d.weight,
            d.volume,
            d.durability,
            d.possible_lv,
            d.stock
        ),
        (
            "CONECO Bit",
            ItemType::ACCESORY_NECK,
            0,
            20,
            30,
            5,
            1,
            false
        )
    );

    let d = g(10022901);
    assert_eq!(
        (
            d.item_type,
            d.event_id,
            d.cast,
            d.no_trade,
            d.world_recycle_point
        ),
        (ItemType::USE, 90000161, 4000, true, 10)
    );
}

#[test]
fn get_item_lookup() {
    let Some((t, _)) = load() else { return };
    let i = t.items.new_item(10000103, true);
    assert_eq!(
        (
            i.id,
            i.stack,
            i.durability,
            i.max_durability,
            i.identified,
            i.current_slot
        ),
        (10000103, 1, 0, 0, 1, 0)
    );
    let i = t.items.new_item(60010300, false);
    assert_eq!(
        (i.stack, i.durability, i.max_durability, i.identified),
        (1, 15, 15, 0)
    );
    let i = t.items.new_item(1, true);
    assert_eq!((i.id, i.stack, i.durability), (10000000, 1, 0));
}

#[test]
fn small_tables() {
    let Some((t, _)) = load() else { return };
    let r = t.releases.get(60021701).unwrap();
    let mut want = [(0, 0); 25];
    want[..14].copy_from_slice(&[
        (-498, 45),
        (0, 0),
        (-198, 46),
        (0, 0),
        (0, 0),
        (0, 0),
        (-1, 1),
        (0, 0),
        (-1, 2),
        (-2, 1),
        (0, 0),
        (0, 31),
        (0, 22),
        (0, 14),
    ]);
    assert_eq!(r.ranges, want);
    assert_eq!(t.releases.get(60128201).unwrap().ranges[15], (114, 112)); // DEF_ADD, min > max
    // 60054600 STR (0,1), ATK1 (10,260), SHIT (-98,-464), CRIT (1,30), rest 0
    let r = t.releases.get(60054600).unwrap();
    let mut want = [(0, 0); 25];
    (want[5], want[11], want[17], want[23]) = ((0, 1), (10, 260), (-98, -464), (1, 30));
    assert_eq!(r.ranges, want);

    // the event id / capacity / motion columns of furniture.csv land in the right fields
    let f = t.furniture.get(30000000).unwrap();
    assert_eq!(
        (f.name.as_str(), f.pict_id, f.event_id, f.capacity),
        ("Acropolis House", 40000000, 30000000, 0)
    );
    assert_eq!((f.default_motion, f.motion.as_slice()), (111, &[111][..]));
    assert_eq!((f.kind, f.house_map_id), (0, 75000000));
    let f = t.furniture.get(31168300).unwrap();
    assert_eq!((f.kind, f.event_id, f.default_motion), (2, 31063200, 111));
    let f = t.furniture.get(31081200).unwrap();
    assert_eq!((f.name.as_str(), f.capacity), ("Study Desk", 10));
    let f = t.furniture.get(31084311).unwrap();
    assert_eq!(
        (f.name.as_str(), f.pict_id, f.event_id, f.motion.as_slice()),
        ("Vendor Table", 41084500, 31080000, &[615][..])
    );

    // exactly 6 min > max pairs, kept raw
    let inverted: Vec<(u32, usize, (i16, i16))> = t
        .releases
        .iter()
        .flat_map(|r| r.ranges.iter().enumerate().filter(|(_, p)| p.0 > p.1).map(move |(i, p)| (r.id, i, *p)))
        .collect();
    assert_eq!(
        inverted,
        [
            (60054600, 17, (-98, -464)),
            (60054601, 17, (-98, -464)),
            (60054602, 17, (-98, -464)),
            (60054603, 17, (-98, -464)),
            (60128201, 15, (114, 112)),
            (50099100, 6, (1, 0)),
        ]
    );

    let h = t.hairs.hairs();
    let first = &h[0];
    assert_eq!(
        (
            first.item_id,
            first.gender,
            first.hair_style,
            first.hair_wig,
            first.manage_group
        ),
        (10020750, 1, 5, 19, 0)
    );
    assert_eq!(
        (
            first.hair_name.as_str(),
            first.wig_name.as_str(),
            first.remarks.as_str()
        ),
        (
            "Hair Salon Special Hairstyle",
            "Ponytail",
            "ヘアサロンの特別紹介状"
        )
    );
    let last = &h[h.len() - 1];
    assert_eq!(
        (
            last.item_id,
            last.gender,
            last.hair_style,
            last.hair_wig,
            last.manage_group
        ),
        (10074917, 2, 443, -1, 0)
    );
    assert_eq!(
        (
            last.hair_name.as_str(),
            last.wig_name.as_str(),
            last.remarks.as_str()
        ),
        ("Office Worker Hairstyle", "None", "事務員の紹介状")
    );

    assert_eq!(
        (t.faces.item_of(1000), t.faces.item_of(1001)),
        (Some(16017500), Some(16017500))
    );
    assert_eq!(t.exchange_list.ori_item_id(50094900), Some(50094900));
    assert_eq!(t.exchange_list.ori_item_ids().last(), Some(10064301));
    assert_eq!(t.exchange_list.ori_item_id(10064301), Some(10064301));
    assert_eq!(t.exchange_list.ori_item_ids().filter(|&o| o == 20051441).count(), 10);
    assert_eq!(t.exchanges.get(20051441).unwrap().targets, (20051442..=20051450).collect::<Vec<_>>());
    assert_eq!(t.exchanges.get(10064301).unwrap().targets, [10064302, 10064303]);
    // hair and face rows
    let h1 = &t.hairs.hairs()[1];
    assert_eq!(
        (h1.item_id, h1.gender, h1.hair_style, h1.hair_wig, h1.manage_group, h1.wig_name.as_str()),
        (10020750, 1, 5, 8, 1, "Twintail")
    );
    let g0 = t.hairs.hairs().iter().find(|h| h.gender == 0).unwrap();
    assert_eq!(
        (g0.item_id, g0.hair_style, g0.hair_wig, g0.manage_group, g0.hair_name.as_str(), g0.wig_name.as_str()),
        (10020753, 11, -1, 0, "Mohican", "None")
    );
    assert_eq!(
        [100, 2879, 2880, 105].map(|f| t.faces.item_of(f)),
        [Some(16017900), Some(16017901), Some(16017901), Some(16017300)]
    );
    let mut want_faces = vec![16017500, 16017600, 16017700, 16017800, 16017900];
    want_faces.extend(16017300..=16017312);
    want_faces.push(16017901);
    assert_eq!(t.faces.item_ids(), want_faces);
    assert_eq!(t.exchange_list.ori_item_id(81302300), Some(50094900));
    assert_eq!(t.exchange_list.ori_item_id(81302101), Some(50079600));
    assert_eq!(
        t.exchanges.get(60133000).unwrap().targets,
        [60133001, 60133002, 60133003]
    );

    let k: Vec<(i32, u32, i32)> = t
        .kuji
        .get(0)
        .unwrap()
        .iter()
        .map(|k| (k.rank, k.item_id, k.rate))
        .collect();
    assert_eq!(
        k,
        [
            (1, 10049500, 3),
            (1, 50031209, 3),
            (1, 50031309, 3),
            (1, 50042010, 3),
            (1, 50005050, 3),
            (2, 50027100, 17),
            (2, 50027000, 17),
            (2, 50015200, 17)
        ]
    );
    assert_eq!(t.kuji.get(152).unwrap().len(), 12);
    // rank attributes are zero-padded ("01") in group 152
    let k152: Vec<(i32, u32)> = t.kuji.get(152).unwrap()[..3]
        .iter()
        .map(|k| (k.rank, k.item_id))
        .collect();
    assert_eq!(k152, [(1, 10158400), (2, 10158500), (3, 50086900)]);
    assert_eq!(t.exchanges.get(50094900).unwrap().targets, [81302300]);
    let mut genders = [0; 3];
    for h in t.hairs.hairs() {
        genders[usize::from(h.gender)] += 1;
    }
    assert_eq!(genders, [35, 78, 473]);

    let x = t.transforms.get(22).unwrap();
    assert_eq!(
        (x.product, x.stuffs.as_slice()),
        (81103100, &[10080100][..])
    );
    let x = t.transforms.get(51).unwrap();
    assert_eq!((x.product, x.stuffs.as_slice()), (81800100, &[10080100, 10080101, 10080102, 10080103, 10080104][..]));
    let x = t.transforms.get(55).unwrap();
    assert_eq!((x.product, x.stuffs.as_slice()), (10126300, &[10126100, 10126200][..]));
    let x = t.transforms.get(142).unwrap();
    assert_eq!((x.product, x.stuffs.as_slice()), (10178050, &[10178000][..]));
    assert!(t.transforms.get(21).is_none());
    let flag = |id| t.transforms.get(id).unwrap().cond_flag;
    assert_eq!((flag(22), flag(27), flag(55), flag(62)), (None, Some(0x5f38), None, Some(0x8b28)));
    let x = t.transforms.get(23).unwrap();
    assert_eq!(
        (x.product, x.stuffs.as_slice()),
        (81501300, &[10080101][..])
    );

    let a = t.another.get(1, 1).unwrap();
    assert_eq!(a.kind, 1);
    assert_eq!(a.paper_items1, std::array::from_fn(|i| 10161200 + i as u32));
    assert_eq!((a.request_item1, a.request_item2), (0, 0));
    assert_eq!(
        (a.str, a.mag, a.vit, a.dex, a.agi, a.ing),
        (0, 1, 0, 0, 0, 0)
    );
    assert_eq!((a.hp_add, a.mp_add, a.sp_add), (0, 50, 30));
    assert_eq!(
        (
            a.min_atk_add,
            a.max_atk_add,
            a.min_matk_add,
            a.max_matk_add,
            a.def_add,
            a.mdef_add
        ),
        (30, 30, 10, 10, 0, 15)
    );
    assert_eq!(
        (
            a.hit_melee_add,
            a.hit_ranged_add,
            a.avoid_melee_add,
            a.avoid_ranged_add
        ),
        (5, 5, 0, 5)
    );
    assert_eq!(a.awake_skill, (2571, 3));
    assert_eq!(a.skills, [(1120, 3), (2573, 3), (2574, 3), (0, 0), (0, 0)]);
    assert_eq!(a.paper_items2, [0; 8]);
    assert_eq!((a.page_slot(10161203), a.page_slot(0)), (Some(3), None));
    let a = t.another.get(1, 2).unwrap();
    assert_eq!((a.request_item1, a.request_item2), (10162600, 10162500));
    // another_page.csv (13, lv 5)
    let a = t.another.get(13, 5).unwrap();
    assert_eq!((a.awake_skill, a.skills[0]), ((2571, 15), (1123, 15)));
    // the second page list fills the same slot as the first one
    assert_eq!((a.page_slot(10162410), a.page_slot(10162402)), (Some(2), Some(2)));
    assert_eq!(
        (a.kind, a.paper_items1[7], a.request_item1, a.request_item2),
        (3, 10162407, 10163803, 10162503)
    );
    assert_eq!(
        (a.str, a.mag, a.vit, a.hp_add, a.mp_add, a.sp_add),
        (1, 1, 1, 1000, 300, 300)
    );
    assert_eq!(
        (
            a.max_matk_add,
            a.mdef_add,
            a.hit_melee_add,
            a.hit_ranged_add,
            a.avoid_melee_add,
            a.avoid_ranged_add
        ),
        (70, 0, 20, 20, 20, 20)
    );
}

#[test]
fn pure_helpers() {
    for (rank, rate) in [
        (0, 3),
        (1, 3),
        (2, 17),
        (3, 80),
        (10, 600),
        (12, 600),
        (-5, 3),
    ] {
        assert_eq!(kuji_rate(rank), rate, "rank {rank}");
    }
    for (v, lv) in [
        (0, 0),
        (0xFE, 0),
        (0xFF, 1),
        (0xFFFF, 2),
        (0xFF_FFFF, 3),
        (0xFFFF_FFFF, 4),
        (0xFF_FFFF_FFFF, 5),
        (u64::MAX, 5),
    ] {
        assert_eq!(paper_lv(v), lv, "{v:#x}");
    }
}

#[test]
fn refine_bonus_stats() {
    let sword = ItemData {
        item_type: ItemType::SWORD,
        ..ItemData::default()
    };
    let mut i = Item {
        refine: 1,
        ..Item::default()
    };
    i.refine_stats[0] = 3; // sharp
    i.refine_stats[8] = 2; // def (`refine_hit` reads it)
    i.refine_stats[5] = 1; // dexterity
    i.calc_refine_bonus(&sword);
    let b = i.refine_bonus;
    assert_eq!((b.atk, b.hit, b.defrate, b.spd), (6, 2, 2, 3));
    assert_eq!(
        (
            b.matk, b.hp, b.mhit, b.recover, b.cri, b.atkrate, b.matkrate, b.mdefrate
        ),
        (0, 0, 0, 0, 0, 0, 0, 0)
    );
    let armor = ItemData {
        item_type: ItemType::ARMOR_UPPER,
        ..ItemData::default()
    };
    let mut i = Item {
        refine: 1,
        ..Item::default()
    };
    i.refine_stats[2] = 2; // vitality
    i.calc_refine_bonus(&armor);
    assert_eq!(i.refine_bonus.hp, 40);
    let before = i.refine_bonus;
    i.refine = 0;
    i.refine_stats[2] = 9;
    i.calc_refine_bonus(&armor);
    assert_eq!(i.refine_bonus, before); // intentional: refine 0 leaves the previous bonus in place
    let potion = ItemData {
        item_type: ItemType::POTION,
        ..ItemData::default()
    };
    i.refine = 1;
    i.calc_refine_bonus(&potion); // a non-equipment type leaves the bonus unchanged
    assert_eq!(i.refine_bonus, before);
}

#[test]
fn classification() {
    let slots = |t, dh| {
        ItemData {
            item_type: t,
            double_hand: dh,
            ..ItemData::default()
        }
        .equip_slots()
    };
    use EquipSlot::*;
    assert_eq!(slots(ItemType::ACCESORY_HEAD, false), [HeadAcce, Head]);
    assert_eq!(
        slots(ItemType::COSTUME, false),
        [
            UpperBody, HeadAcce, Head, Face, FaceAcce, LowerBody, Shoes, Socks
        ]
    );
    assert_eq!(slots(ItemType::BOW, true), [RightHand]);
    assert_eq!(slots(ItemType::SWORD, true), [RightHand, LeftHand]);
    assert!(slots(ItemType::POTION, false).is_empty());
    let eq = |v: u8| ItemType::ALL[usize::from(v)].is_equipment();
    assert_eq!(
        [eq(22), eq(73), eq(74), eq(108), eq(119), eq(84)],
        [true, true, false, true, true, false]
    );
    assert_eq!(ItemType::SPEAR.attack_type(), AttackType::Stab);
    assert_eq!(ItemType::HAMMER.attack_type(), AttackType::Blow);
    assert_eq!(ItemType::CARD.attack_type(), AttackType::Slash);
    assert_eq!(ItemType::POTION.attack_type(), AttackType::Blow);
    assert!(ItemType::PARTS_LONGRANGE.is_parts() && !ItemType::DEMIC_CHIP.is_parts());
    assert_eq!(ItemType::UNION_COSTUME.partner_equip_slot(), Some(1));
}

// ---- pure inventory vectors over a synthetic ItemDb ----

const POTION: u32 = 10000103;
const SAMLA: u32 = 60010300;
const HELM: u32 = 50000001;
const ARROW: u32 = 10026000;
const SET: u32 = 50000002; // OVERALLS: UPPER_BODY + LOWER_BODY

/// A 171-field `item.csv` row.
fn row(id: u32, ty: &str, stock: bool, weight: u32, volume: u32) -> String {
    let mut f = vec!["0".to_string(); 171];
    f[0] = id.to_string();
    f[5] = ty.into();
    f[7] = weight.to_string();
    f[8] = volume.to_string();
    f[9] = (volume * 10).to_string(); // equip volume
    f[17] = if stock { "1" } else { "0" }.into();
    f.join(",")
}

fn db() -> ItemDb {
    let rows = [
        row(POTION, "POTION", true, 2, 2),
        row(SAMLA, "SWORD", false, 200, 80),
        row(HELM, "HELM", false, 10, 5),
        row(ARROW, "ARROW", true, 1, 1),
        row(SET, "OVERALLS", false, 30, 3),
    ];
    let mut db = ItemDb::default();
    db.add_csv("t.csv", &rows.join("\n"), &ItemAdditionDb::default());
    db
}

fn it(id: u32, stack: u16) -> Item {
    Item {
        id,
        stack,
        identified: 1,
        rental_time: blob::DEFAULT_RENTAL_TIME,
        ..Item::default()
    }
}

struct Chips;
impl DecodeLookups for Chips {
    fn chip_known(&self, chip_id: i16) -> bool {
        chip_id != 666
    }
}

#[test]
fn inventory_ops() {
    let db = db();
    let mut inv = Inventory::new();
    let r = inv.add_item(C::Body, it(POTION, 5), &db).unwrap();
    assert_eq!((r.result, r.slot), (Add::NewIndex, 1));
    let r = inv.add_item(C::Body, it(POTION, 3), &db).unwrap();
    assert_eq!(
        (r.result, r.stack, r.slot, inv.last_item()),
        (Add::Stacked, 8, 1, Some(1))
    );
    let r = inv.add_item(C::Body, it(POTION, 9995), &db).unwrap();
    assert_eq!((r.result, r.slot, r.stack), (Add::Mixed, 1, 9999));
    assert_eq!(inv.get_item(1).unwrap().stack, 9999);
    assert_eq!(
        (inv.get_item(2).unwrap().stack, inv.last_item()),
        (4, Some(2))
    );
    assert_eq!(inv.add_item(C::Body, it(SAMLA, 1), &db).unwrap().slot, 3);
    assert_eq!(inv.add_item(C::Body, it(SAMLA, 1), &db).unwrap().slot, 4);
    assert_eq!(
        inv.add_item(C::GolemWarehouse, it(SAMLA, 1), &db)
            .unwrap()
            .slot,
        300_000_001
    );
    assert_eq!(
        inv.add_ware_item(WarehousePlace::Acropolis, it(SAMLA, 1), &db)
            .slot,
        200_000_001
    );
    assert_eq!(inv.add_item(C::Head, it(HELM, 1), &db).unwrap().slot, 5);
    let r = inv.add_item(C::Head, it(SAMLA, 1), &db).unwrap(); // occupied, not ammo: no-op
    assert_eq!(r.result, Add::NewIndex);
    assert_eq!(inv.equipment(EquipSlot::Head).unwrap().id, HELM);
    assert_eq!(
        inv.add_item(C::Warehouse, it(SAMLA, 1), &db),
        Err(InventoryError::UnsupportedContainer(C::Warehouse))
    );
    assert_eq!(inv.get_container_type(300_000_001), C::OtherWarehouse);
    assert_eq!(inv.get_container_type(5), C::Head);
    assert_eq!(inv.delete_item(2, 10, &db), Del::AllDeleted);
    assert_eq!(inv.delete_item(1, 1, &db), Del::StackUpdated);
    assert_eq!(inv.get_item(1).unwrap().stack, 9998);
    // a missing slot and a non-positive count are errors
    assert_eq!(inv.delete_item(77, 1, &db), Del::Error);
    assert_eq!(inv.delete_item(1, 0, &db), Del::Error);
    assert!(inv.need_save());
}

#[test]
fn decode_merges_and_renumbers() {
    let db = db();
    let mut a = it(POTION, 5);
    a.slot = 77;
    let mut b = it(POTION, 7);
    b.slot = 99;
    let blob = blob::encode_inventory(&[(C::Body, a), (C::Body, b), (C::LeftHand, it(SAMLA, 0))]);
    let inv = Inventory::decode(&blob, &db, &Chips, 0).unwrap();
    assert_eq!(inv.get_container(C::Body).len(), 1);
    let p = &inv.get_container(C::Body)[0];
    assert_eq!((p.stack, p.slot), (12, 1));
    let dummy = inv.equipment(EquipSlot::LeftHand).unwrap();
    assert_eq!((dummy.stack, dummy.slot), (0, 2));
}

#[test]
fn sizes_4() {
    let inv = Inventory::new();
    let mut one = Vec::new();
    Item::default().encode(&mut one);
    assert_eq!(one.len(), 188);
    assert_eq!(inv.encode(CharId(1)), blob::encode_inventory(&[]));
    assert_eq!(inv.encode(CharId(1)).len(), 344);
    assert_eq!(inv.encode_ware(), blob::encode_new_warehouse());
    assert_eq!(inv.encode_ware().len(), 57);
}

/// An inventory using every section: bags, golem, equipment + dummy, parts, warehouse, DEMIC chips.
fn full(db: &ItemDb) -> Inventory {
    let mut inv = Inventory::new();
    let mut named = it(SAMLA, 1);
    named.name = "Excalibur".into();
    named.cards = vec![1, 2];
    named.refine_type[3] = 7;
    for (c, i) in [
        (C::Body, it(POTION, 20)),
        (C::Body, named),
        (C::LeftBag, it(ARROW, 50)),
        (C::UpperBody, it(SET, 1)),
        (C::LowerBody, it(SET, 0)),
        (C::LeftHand, it(ARROW, 300)),
        (C::GolemWarehouse, it(POTION, 2)),
        (C::Head2, it(HELM, 1)),
    ] {
        inv.add_item(c, i, db).unwrap();
    }
    inv.add_ware_item(WarehousePlace::Morg, it(POTION, 9), db);
    inv.add_ware_item(WarehousePlace::FGarden2, it(SAMLA, 1), db);
    inv.demic_mut()[0].1 = DemicPanel {
        engage_task1: 3,
        engage_task2: 255,
        chips: vec![PlacedChip {
            chip_id: 12,
            x: 4,
            y: 5,
        }],
    };
    inv.dominion_demic_mut().push((7, DemicPanel::default()));
    inv
}

#[test]
fn inventory_and_warehouse_round_trip() {
    let db = db();
    let inv = full(&db);
    let bytes = inv.encode(CharId(9));
    let back = Inventory::decode(&bytes, &db, &Chips, 0).unwrap();
    assert_eq!(back.encode(CharId(9)), bytes);
    assert_eq!(back.equipments(), inv.equipments());
    assert_eq!(back.get_container(C::Body), inv.get_container(C::Body));
    assert_eq!(back.demic(), inv.demic());
    assert_eq!(back.dominion_demic(), inv.dominion_demic());
    let ware = inv.encode_ware();
    let mut back = Inventory::new();
    back.decode_warehouse(&ware, &db).unwrap();
    assert_eq!(back.encode_ware(), ware);
    assert_eq!(back.ware_total_count(), 2);
    assert_eq!(
        back.ware_items(WarehousePlace::Morg).unwrap()[0].slot,
        200_000_001
    );
}

#[test]
fn decode_rules() {
    let db = db();
    let mut rented = it(SAMLA, 1);
    rented.rental = true;
    rented.rental_time = i64::MIN | 1000; // Local kind, 1000 UTC ticks
    let blob = blob::encode_inventory(&[(C::Body, rented)]);
    assert_eq!(
        Inventory::decode(&blob, &db, &Chips, 999)
            .unwrap()
            .get_container(C::Body)
            .len(),
        1
    );
    assert!(
        Inventory::decode(&blob, &db, &Chips, 1000)
            .unwrap()
            .is_empty()
    ); // expired: dropped
    // an unsupported container holding an item fails the whole load; no part of the inventory is kept
    let blob = blob::encode_inventory(&[(C::Warehouse, it(SAMLA, 1))]);
    assert_eq!(
        Inventory::decode(&blob, &db, &Chips, 0),
        Err(BlobError::Container(C::Warehouse))
    );
    let mut blob = blob::encode_inventory(&[]);
    blob[6..10].copy_from_slice(&1i32.to_le_bytes()); // first container value: 1 is no ContainerType
    assert_eq!(
        Inventory::decode(&blob, &db, &Chips, 0),
        Err(BlobError::UnknownContainer(1))
    );
    assert_eq!(
        Inventory::decode(b"BZh9", &db, &Chips, 0),
        Err(BlobError::OldFormat)
    );
    // caps: the 16 MiB blob limit, and the item count over all containers (each add scans its bag)
    let huge = vec![0u8; (16 << 20) + 1];
    assert_eq!(Inventory::decode(&huge, &db, &Chips, 0), Err(BlobError::Invalid("blob larger than 16 MiB")));
    assert_eq!(Inventory::new().decode_warehouse(&huge, &db), Err(BlobError::Invalid("blob larger than 16 MiB")));
    assert_eq!(blob::equip_display(&huge, 0, |_| false), Err(BlobError::Invalid("blob larger than 16 MiB")));
    let mut many: Vec<(C, Item)> = (0..65_535).map(|_| (C::Body, it(SAMLA, 1))).collect();
    assert_eq!(Inventory::decode(&blob::encode_inventory(&many), &db, &Chips, 0).unwrap().get_container(C::Body).len(), 65_535);
    many.push((C::LeftBag, it(SAMLA, 1)));
    assert_eq!(Inventory::decode(&blob::encode_inventory(&many), &db, &Chips, 0), Err(BlobError::Invalid("too many items")));

    // unknown chips are dropped, a missing page 100/101 is re-added, a duplicate page fails
    let mut inv = Inventory::new();
    inv.demic_mut().clear();
    inv.demic_mut().push((
        0,
        DemicPanel {
            chips: vec![PlacedChip {
                chip_id: 666,
                x: 0,
                y: 0,
            }],
            ..DemicPanel::default()
        },
    ));
    let back = Inventory::decode(&inv.encode(CharId(1)), &db, &Chips, 0).unwrap();
    assert_eq!(
        back.demic()
            .iter()
            .map(|(p, d)| (*p, d.chips.len()))
            .collect::<Vec<_>>(),
        [(0, 0), (100, 0), (101, 0)]
    );
    inv.demic_mut().push((0, DemicPanel::default()));
    assert_eq!(
        Inventory::decode(&inv.encode(CharId(1)), &db, &Chips, 0),
        Err(BlobError::Invalid("duplicate DEMIC page"))
    );
    // possession filter: another char's items are not written
    let mut inv = Inventory::new();
    let mut theirs = it(SAMLA, 1);
    theirs.possession_owner = Some(CharId(2));
    inv.add_item(C::Body, theirs, &db).unwrap();
    assert_eq!(inv.encode(CharId(1)), blob::encode_inventory(&[]));
    assert_ne!(inv.encode(CharId(2)), blob::encode_inventory(&[]));
}

#[test]
fn move_item_rules() {
    let db = db();
    let mut inv = Inventory::new();
    inv.add_item(C::Body, it(ARROW, 50), &db).unwrap(); // slot 1
    inv.add_item(C::Body, it(HELM, 1), &db).unwrap(); // slot 2
    // partial ammo move from a bag keeps every item: 20 equipped, 30 stay
    assert!(inv.move_item(C::Body, 1, C::LeftHand, 20, &db).is_some());
    assert_eq!(inv.get_item(1).unwrap().stack, 30);
    let eq = inv.equipment(EquipSlot::LeftHand).unwrap();
    assert_eq!((eq.stack, eq.slot), (20, 3));
    // same-id ammo merges into the occupied slot; the full stack keeps its slot handle
    assert!(inv.move_item(C::Body, 1, C::LeftHand, 0, &db).is_some());
    assert_eq!(inv.equipment(EquipSlot::LeftHand).unwrap().stack, 50);
    assert!(inv.get_item(1).is_none());
    // partial move out of equipment leaves the rest equipped, ammo or not
    assert!(inv.move_item(C::LeftHand, 3, C::Body, 10, &db).is_some());
    assert_eq!(inv.equipment(EquipSlot::LeftHand).unwrap().stack, 40);
    // rejected without changes: wrong slot, negative count, unsupported dst, occupied equipment, same container
    let before = inv.clone();
    assert!(inv.move_item(C::LeftHand, 99, C::Body, 1, &db).is_none());
    assert!(inv.move_item(C::Body, 2, C::Head, -1, &db).is_none());
    assert!(inv.move_item(C::Body, 2, C::Warehouse, 1, &db).is_none());
    assert!(inv.move_item(C::Body, 2, C::Body, 1, &db).is_none());
    inv.add_item(C::Head, it(SAMLA, 1), &db).unwrap();
    let occupied = inv.clone();
    assert!(inv.move_item(C::Body, 2, C::Head, 1, &db).is_none());
    assert_eq!(inv, occupied);
    assert_ne!(before, occupied);
    // deleting a multi-slot item clears its dummies; parts are searchable now
    let mut inv = Inventory::new();
    inv.add_item(C::UpperBody, it(SET, 1), &db).unwrap();
    inv.add_item(C::LowerBody, it(SET, 0), &db).unwrap();
    assert_eq!(inv.delete_item(1, 1, &db), Del::AllDeleted);
    assert!(inv.equipments().iter().all(Option::is_none));
    inv.add_item(C::Head2, it(HELM, 1), &db).unwrap();
    assert_eq!(inv.get_container_type(3), C::Head2);
    assert_eq!(inv.delete_item(3, 1, &db), Del::AllDeleted);
    assert!(inv.parts().iter().all(Option::is_none));
}

#[test]
fn payload_volume() {
    let db = db();
    let mut inv = Inventory::new();
    inv.add_item(C::Body, it(POTION, 10), &db).unwrap();
    inv.add_item(C::UpperBody, it(SET, 1), &db).unwrap();
    inv.add_item(C::LowerBody, it(SET, 0), &db).unwrap(); // dummy weighs 0
    inv.add_item(C::Head2, it(HELM, 1), &db).unwrap();
    inv.add_item(C::BackBag, it(SAMLA, 1), &db).unwrap();
    inv.add_item(C::GolemWarehouse, it(SAMLA, 1), &db).unwrap(); // not counted
    inv.calc_payload_volume(lumeris_db::global::DemForm::Normal, &db);
    assert_eq!(
        (inv.payload(C::Body), inv.volume(C::Body)),
        (20 + 30, 20 + 30)
    );
    assert_eq!((inv.payload(C::BackBag), inv.volume(C::BackBag)), (200, 80));
    inv.calc_payload_volume(lumeris_db::global::DemForm::Machina, &db);
    assert_eq!(
        (inv.payload(C::Body), inv.volume(C::Body)),
        (20 + 10, 20 + 50)
    );
}

#[test]
fn clone_and_clear() {
    let mut i = it(SAMLA, 3);
    i.slot = 9;
    i.refine_type[0] = 1;
    i.refine_hit = 5;
    i.name = "n".into();
    i.stats[0] = 4;
    let c = i.clone_item();
    assert_eq!((c.slot, c.refine_type[0], c.refine_hit), (0, 1, 5)); // `clone_item` keeps the refine fields
    i.clear();
    assert_eq!(
        (i.name.as_str(), i.stats[0], i.refine_type[0], i.stack),
        ("", 0, 1, 3)
    );
}

#[test]
fn stat_patches() {
    let mut t = ItemTables {
        items: db(),
        ..ItemTables::default()
    };
    let p = ItemStatPatch {
        item_id: SAMLA,
        atk: 7,
        mdef: 3,
        sp_recover: 2,
        ..ItemStatPatch::default()
    };
    t.apply_stat_patches(&[
        p,
        ItemStatPatch {
            item_id: 1,
            ..ItemStatPatch::default()
        },
    ]);
    let d = t.items.get(SAMLA).unwrap();
    assert_eq!(
        (d.atk1, d.atk2, d.atk3, d.mdef, d.sp_recover, d.weight),
        (7, 7, 7, 3, 2, 200)
    );
}

// ---- every prefix fails, bit flips never panic ----

fn flips(blob: &[u8], mut decode: impl FnMut(&[u8])) {
    let mut b = blob.to_vec();
    for i in 0..b.len() {
        for bit in 0..8 {
            b[i] ^= 1 << bit;
            decode(&b);
            b[i] ^= 1 << bit;
        }
    }
}

#[test]
fn item_decode_prefixes_and_flips() {
    let db = db();
    let inv = full(&db);
    let mut one = Vec::new();
    inv.get_container(C::Body)[1].encode(&mut one);
    for n in 0..one.len() {
        assert!(Item::decode(&one[..n]).is_err(), "prefix {n}");
    }
    flips(&one, |b| drop(Item::decode(b)));
}

#[test]
fn inventory_decode_prefixes_and_flips() {
    let db = db();
    let blob = full(&db).encode(CharId(1));
    for n in 0..blob.len() {
        assert!(
            Inventory::decode(&blob[..n], &db, &Chips, 0).is_err(),
            "prefix {n}"
        );
    }
    flips(&blob, |b| drop(Inventory::decode(b, &db, &Chips, 0)));
}

#[test]
fn warehouse_decode_prefixes_and_flips() {
    let db = db();
    let blob = full(&db).encode_ware();
    for n in 0..blob.len() {
        assert!(
            Inventory::new().decode_warehouse(&blob[..n], &db).is_err(),
            "prefix {n}"
        );
    }
    flips(&blob, |b| drop(Inventory::new().decode_warehouse(b, &db)));
}

/// `move_item` reports the destination add.
#[test]
fn move_item_returns_added() {
    let db = db();
    let mut inv = Inventory::new();
    inv.add_item(C::Body, it(POTION, 10), &db).unwrap(); // slot 1
    inv.add_item(C::LeftBag, it(POTION, 5), &db).unwrap(); // slot 2
    // full move merges into the bag stack
    let a = inv.move_item(C::Body, 1, C::LeftBag, 0, &db).unwrap();
    assert_eq!((a.result, a.slot, a.stack), (Add::Stacked, 2, 15));
    // partial move into an empty bag gets a new slot
    let a = inv.move_item(C::LeftBag, 2, C::Body, 4, &db).unwrap();
    assert_eq!((a.result, a.slot, a.stack), (Add::NewIndex, 3, 4));
    // full move keeps the slot
    let a = inv.move_item(C::Body, 3, C::RightBag, 0, &db).unwrap();
    assert_eq!((a.result, a.slot, a.stack), (Add::NewIndex, 3, 4));
}

/// Stack-0 purge and the cascade-free removals.
#[test]
fn purge_and_remove_without_cascade() {
    let db = db();
    let mut inv = Inventory::new();
    inv.add_item(C::Body, it(POTION, 0), &db).unwrap(); // slot 1
    inv.add_item(C::Body, it(HELM, 1), &db).unwrap(); // slot 2
    inv.add_item(C::LeftBag, it(SAMLA, 0), &db).unwrap(); // slot 3, not BODY: kept
    inv.purge_zero_stack_body();
    let body: Vec<u32> = inv.get_container(C::Body).iter().map(|i| i.slot).collect();
    assert_eq!(body, [2]);
    assert!(inv.get_item(3).is_some());
    // a multi-slot item: removing the dummy leaves the main entry
    inv.add_item(C::UpperBody, it(SET, 1), &db).unwrap();
    inv.add_item(C::LowerBody, it(SET, 0), &db).unwrap();
    assert_eq!(inv.remove_equipment(EquipSlot::LowerBody).map(|i| i.stack), Some(0));
    assert!(inv.equipment(EquipSlot::UpperBody).is_some());
    assert!(inv.remove_equipment(EquipSlot::LowerBody).is_none());
    inv.add_item(C::Head2, it(HELM, 1), &db).unwrap();
    assert_eq!(inv.remove_parts(EquipSlot::Head).map(|i| i.id), Some(HELM));
    assert!(inv.parts().iter().all(Option::is_none));
}

/// Bags are walked in slot order: body, left, right, back, golem warehouse.
#[test]
fn bags_in_slot_order() {
    let db = db();
    let mut inv = Inventory::new();
    for c in [C::GolemWarehouse, C::BackBag, C::RightBag, C::LeftBag, C::Body] {
        inv.add_item(c, it(HELM, 1), &db).unwrap();
    }
    let order: Vec<C> = inv
        .bags_in_slot_order()
        .map(|(c, l)| {
            assert_eq!(l.len(), 1);
            c
        })
        .collect();
    assert_eq!(order, [C::Body, C::LeftBag, C::RightBag, C::BackBag, C::GolemWarehouse]);
}

/// `ItemDb::new_item` turns an unknown id into item 10000000.
#[test]
fn unknown_item_id_becomes_10000000() {
    let rows = [row(10000000, "NONE", false, 0, 0), row(POTION, "POTION", true, 2, 2)];
    let mut db = ItemDb::default();
    db.add_csv("t.csv", &rows.join("\n"), &ItemAdditionDb::default());
    let i = db.new_item(424242, false);
    assert_eq!((i.id, i.stack, i.identified), (10000000, 1, 0));
    assert_eq!(db.new_item(POTION, true).id, POTION);
}

/// security: a transformed original (change_mode) cannot be deleted, moved or found by id until its product
/// is cancelled.
#[test]
fn transformed_original_is_locked() {
    let db = db();
    let mut inv = Inventory::new();
    inv.add_item(C::Body, it(HELM, 1), &db).unwrap(); // slot 1
    inv.get_item_mut(1).unwrap().change_mode = true;
    assert_eq!(inv.delete_item(1, 1, &db), Del::Error);
    assert!(inv.move_item(C::Body, 1, C::LeftBag, 0, &db).is_none());
    assert!(inv.move_item(C::Body, 1, C::Head, 0, &db).is_none());
    assert!(inv.get_item_by(HELM, SearchType::ItemId).is_none());
    assert!(inv.get_item(1).is_some());
    inv.get_item_mut(1).unwrap().change_mode = false;
    assert_eq!(inv.get_item_by(HELM, SearchType::ItemId).map(|i| i.slot), Some(1));
    assert_eq!(inv.delete_item(1, 1, &db), Del::AllDeleted);
}
