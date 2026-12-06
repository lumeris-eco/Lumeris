//! Economy and gathering test vectors over the shipped game data `DB` directory (skipped when absent). The furniture,
//! exchange, transform and equipment_release vectors live in `item.rs`; the fishing-spot check is tested with the map.

use std::path::Path;

use chrono::{Duration, NaiveDate, NaiveDateTime};
use lumeris_db::data::{DataConfig, DataRoot, LoadCx};
use lumeris_db::econ::EconDb;
use lumeris_db::econ::demic::ChipData;
use lumeris_db::econ::enhance::MasterEnhanceType;
use lumeris_db::econ::farm::{CropCategory, CropPlot, HarvestBox};
use lumeris_db::econ::fish::{self, FishColor};
use lumeris_db::econ::garden::FfGarden;
use lumeris_db::econ::shop::ShopType;
use lumeris_db::econ::synthese::ItemElement;
use lumeris_db::item::ItemTables;

/// The game data directory of this checkout or of an enclosing one.
fn root() -> Option<DataRoot> {
    let found =
        Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("run")).find(|b| b.join("DB").is_dir());
    if found.is_none() {
        eprintln!("run/ missing: skipped");
    }
    found.map(DataRoot::new)
}

fn load(step: impl FnOnce(&mut EconDb, &mut LoadCx)) -> Option<(EconDb, lumeris_db::data::LoadReport)> {
    let r = root()?;
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").unwrap();
    let mut cx = LoadCx::new(&r, &cfg);
    let mut db = EconDb::default();
    step(&mut db, &mut cx);
    Some((db, cx.report))
}

fn counts(rep: &lumeris_db::data::LoadReport, file: &str) -> (u32, u32, u32, u32) {
    let s = rep.get(file).unwrap();
    (s.rows, s.keys, s.dups, s.errors)
}

fn el(item_id: u32, count: u16, rate: u32) -> ItemElement {
    ItemElement { item_id, count, rate }
}

#[test]
fn fishing() {
    let Some((db, rep)) = load(|d, cx| d.load_fish(cx).unwrap()) else { return };
    assert_eq!(counts(&rep, "DB/FishList.xml"), (3, 3, 0, 0));
    assert_eq!(counts(&rep, "DB/FishBook.xml"), (12, 12, 0, 0));
    let f = &db.fish;
    for g in ["Freshwater", "Saltwater", "Muddy"] {
        let v = &f.groups[g];
        assert_eq!(v.len(), 65);
        assert_eq!(v.iter().filter(|x| x.rare).count(), 14);
        assert_eq!(v.iter().map(|x| x.rate).sum::<u32>(), 645);
        assert_eq!(v.iter().filter(|x| !x.rare).map(|x| x.rate).sum::<u32>(), 505);
    }
    let fw = &f.groups["Freshwater"];
    let t = |x: &fish::Fish| (x.item_id, x.rate, x.count, x.color_mask, x.rare);
    assert_eq!(t(&fw[0]), (10104700, 5, 1, 63, false));
    assert_eq!(t(&fw[1]), (10105800, 10, 1, 45, false));
    assert_eq!(t(fw.last().unwrap()), (10108401, 10, 1, 31, true));
    assert_eq!(f.groups["Saltwater"][0].item_id, 10104701);
    assert_eq!(f.groups["Muddy"][0].item_id, 10104702);
    let ml = f.groups["Muddy"].last().unwrap();
    assert_eq!((ml.item_id, ml.rate, ml.color_mask, ml.rare), (10116500, 10, 38, true));

    let (pool, total) = f.candidates("Freshwater", FishColor::Red, false).unwrap();
    assert_eq!((pool.len(), total), (32, 315));
    for g in ["Saltwater", "Muddy"] {
        let (pool, total) = f.candidates(g, FishColor::Red, false).unwrap();
        assert_eq!((pool.len(), total), (29, 285));
    }
    assert!(f.candidates("Lava", FishColor::None, true).is_none());
    let (pool, _) = f.candidates("Freshwater", FishColor::None, false).unwrap();
    let pick = |roll| fish::pick_weighted(&pool, roll).map(|x| x.item_id);
    assert_eq!((pick(0), pick(4), pick(5)), (Some(10104700), Some(10104700), Some(10105800)));

    let m45 = &fw[1];
    use FishColor::*;
    let likes: Vec<bool> = [Red, Blue, Yellow, Green, White, Black, None].map(|c| m45.likes_color(c)).into();
    assert_eq!(likes, [true, false, true, true, false, true, true]);

    assert!(fish::is_bait(10104900));
    assert_eq!(fish::bait_color(10104900), None);
    assert_eq!(fish::bait_color(10103406), Black);
    assert!(!fish::is_bait(10103407));
    assert!(fish::is_rare_bait(10120501));
    assert!(!fish::is_rare_bait(10120301));
    assert_eq!(fish::cast_reduction(10120300), 20);
    assert_eq!(fish::cast_reduction(10120406), 5);
    assert_eq!(fish::cast_reduction(10120502), 5);
    assert_eq!(fish::cast_reduction(10104900), 0);
    assert!(fish::is_rod(90000092));
    assert!(!fish::is_rod(60088700));

    let b = &db.fish_book;
    assert_eq!(b.pages.len(), 12);
    let p0 = b.page(0).unwrap();
    assert_eq!((p0.reward_item, p0.reward_count, p0.reward_gold), (50048900, 1, 1500));
    assert_eq!((p0.fish[0], p0.fish[15], p0.full_mask), (10105800, 10107301, 0xFFFF));
    let p7 = b.page(7).unwrap();
    assert_eq!((p7.reward_gold, p7.reward_item), (0, 60062600));
    assert_eq!(b.page(11).unwrap().reward_item, 10074760);
    assert_eq!(b.try_get_location(10107301), Some((0, 15)));
    assert_eq!(b.try_get_location(10104700), Option::None);
}

#[test]
fn farm_tables() {
    let Some((db, rep)) = load(|d, cx| d.load_farm(cx).unwrap()) else { return };
    assert_eq!(counts(&rep, "DB/fcastle_seed.csv"), (21, 21, 0, 0));
    assert_eq!(counts(&rep, "DB/fcastle_farm_book.csv"), (12, 12, 0, 0));
    let c = &db.crops;
    assert_eq!(c.crops.len(), 21);
    let g = |id| c.get(id).map(|x| (x.category, x.growth_seconds));
    assert_eq!(g(10104400), Some((CropCategory::Vegetable, 172800)));
    assert_eq!(g(10104403).unwrap().0, CropCategory::Fruit);
    assert_eq!(g(10104406).unwrap().0, CropCategory::Grain);
    assert_eq!(g(16015708).unwrap().0, CropCategory::Grain);
    assert_eq!(g(10104412), None);
    let (veg, fru, gra) =
        (c.products(CropCategory::Vegetable), c.products(CropCategory::Fruit), c.products(CropCategory::Grain));
    assert_eq!((veg.len(), fru.len(), gra.len()), (32, 32, 32));
    assert_eq!((&veg[..3], veg[31]), (&[10095200, 10096300, 10096200][..], 10121100));
    assert_eq!((fru[0], fru[31], gra[0], gra[31]), (10096600, 10100700, 10101900, 10121800));

    let b = &db.farm_book;
    assert_eq!(b.pages.len(), 12);
    let p0 = b.page(0).unwrap();
    assert_eq!(p0.category, CropCategory::Vegetable);
    assert_eq!(p0.products, [10095200, 10096300, 10096200, 10096000, 10104300, 10095800, 10095400, 10100100]);
    assert_eq!(p0.rewards, [0; 4]);
    let p11 = b.page(11).unwrap();
    assert_eq!((p11.category, &p11.products[..2]), (CropCategory::Grain, &[10099900, 10121200][..]));
    let p = b.page_for_product(10121100).unwrap();
    assert_eq!((p.page_id, p.category), (9, CropCategory::Vegetable));
    assert_eq!(b.page_for_product(10094852).unwrap().page_id, 8);
}

fn t0() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 3).unwrap().and_hms_opt(0, 0, 0).unwrap()
}

#[test]
fn crop_plot_time() {
    let s = |n: i64| t0() + Duration::seconds(n);
    let mut p = CropPlot { growth_seconds: 172800, stages: 4, planted_time: t0(), ..CropPlot::default() };
    assert!(!p.is_mature(s(172799)));
    assert!(p.is_mature(s(172800)));
    assert_eq!(p.days_since_mature(s(172800)), 1);
    assert_eq!(p.days_since_mature(s(172800 + 86399)), 1);
    assert_eq!(p.days_since_mature(s(172800 + 86400)), 2);
    assert_eq!(p.stage(s(43200)), 1);
    assert_eq!(p.stage(s(43199)), 0);
    assert_eq!(p.stage(s(10 * 86400)), 4);
    assert_eq!(p.stage(t0()), 0);
    let wait = |p: &CropPlot, n: i64| (p.is_mature(s(n - 1)), p.is_mature(s(n)));
    p.growth_rate = 100;
    assert_eq!(wait(&p, 86400), (false, true));
    p.growth_rate = 190;
    assert_eq!(wait(&p, 17280), (false, true));
    p.growth_rate = -30;
    assert_eq!(wait(&p, 198720), (false, true));
    p.growth_seconds = 0;
    assert!(p.is_mature(t0()));
    assert_eq!(p.stage(t0()), 4);

    let d = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    assert_eq!(CropPlot::care_day(d.and_hms_opt(8, 59, 59).unwrap()), d.pred_opt().unwrap());
    assert_eq!(CropPlot::care_day(d.and_hms_opt(9, 0, 0).unwrap()), d);
    p.care = [1, 2, 3];
    p.rollover_care(d.and_hms_opt(9, 0, 0).unwrap());
    assert_eq!(p.care, [0; 3]);
    p.care = [1, 0, 0];
    p.rollover_care(d.and_hms_opt(23, 0, 0).unwrap());
    assert_eq!(p.care, [1, 0, 0]);
}

#[test]
fn harvest_box_and_ff_garden() {
    let mut b = HarvestBox::default();
    assert_eq!(b.add(1, 150), 99);
    assert_eq!(b.add(1, 1), 0);
    assert_eq!(b.add(2, 0), 0);
    for i in 2..=30 {
        b.add(i, 1);
    }
    b.add(31, 1);
    assert_eq!(b.contents.len(), 31);
    assert_eq!(b.add(99, 5), 0);
    assert_eq!(b.add(2, 5), 5);
    assert_eq!(b.remove(1, 200), 99);
    assert_eq!(b.get(1), 0);
    assert_eq!(b.contents.len(), 30);

    let lv = |count, stored| {
        let mut f = FfGarden::default();
        f.farm_harvest_count = count;
        f.set_farm_level(stored);
        f.recalc_farm_level();
        f.farm_level()
    };
    assert_eq!((lv(7, 1), lv(8, 1), lv(50, 1), lv(100, 1), lv(10, 3)), (1, 2, 3, 4, 3));
    let mut f = FfGarden::default();
    f.set_farm_level(0);
    assert_eq!(f.usable_furrows(), 1);
    f.attraction_expand_steps = 3;
    f.furniture_expand_steps = 3;
    assert_eq!((f.max_attraction_count(), f.max_furniture_count()), (5, 3));
}

#[test]
fn synthesis() {
    let Some((db, rep)) = load(|d, cx| d.load_synthese(cx).unwrap()) else { return };
    assert_eq!(counts(&rep, "DB/synthe1.csv"), (1751, 1751, 0, 0));
    let s = &db.synthese;
    let z = el(0, 0, 0);
    let r1 = s.get(1).unwrap();
    assert_eq!((r1.gold, r1.skill_id, r1.skill_lv), (0, 2009, 1));
    assert_eq!(r1.materials, [el(10009000, 1, 0), z, z, z]);
    assert_eq!(r1.products, [el(10045300, 2, 90), el(10001250, 1, 10), z, z, z, z, z, z]);
    let r = s.get(100).unwrap();
    assert_eq!(r.gold, 1000);
    assert_eq!(r.materials, [el(10120300, 100, 0), el(10101500, 1, 0), z, z]);
    assert_eq!(r.products[0], el(10120304, 100, 100));
    let r = s.get(1401).unwrap();
    assert_eq!(r.products[..4], [el(10020701, 1, 80), el(10020701, 1, 5), el(10020701, 1, 5), el(10001250, 1, 10)]);
    let r = s.get(2657).unwrap();
    assert_eq!((r.materials[1], r.materials[2]), (el(10118700, 1, 0), z));
    assert_eq!((r.products[0], r.products[1]), (el(60008209, 1, 20), el(10001250, 1, 80)));
    let r = s.get(2781).unwrap();
    assert_eq!(r.materials, [el(61022901, 1, 0), el(61022902, 1, 0), el(61022904, 1, 0), z]);
    assert_eq!(r.products[0], el(61022909, 1, 60));
    assert_eq!(s.get(2).unwrap().products[0], el(10045400, 2, 90));
    assert!(s.get(2782).is_none());
}

#[test]
fn shops() {
    let items = ItemTables::default();
    let Some((db, rep)) = load(|d, cx| d.load_shops(cx, &items).unwrap()) else { return };
    for (f, n) in [
        ("DB/ShopDB.xml", 349),
        ("DB/ECOShop.xml", 10),
        ("DB/ChipShop.xml", 23),
        ("DB/NCShop.xml", 4),
        ("DB/GShop.xml", 16),
        ("DB/GShopAction.xml", 3),
    ] {
        assert_eq!(counts(&rep, f), (n, n, 0, 0), "{f}");
    }
    let ids = |v: &lumeris_db::econ::shop::VShopDb| v.categories.iter().map(|c| c.id).collect::<Vec<_>>();

    let e = &db.eco_shop;
    assert_eq!(ids(e), (1..=10).collect::<Vec<_>>());
    assert_eq!(e.categories.iter().map(|c| c.items.len()).sum::<usize>(), 168);
    let c1 = e.get(1).unwrap();
    assert_eq!((c1.name.as_str(), c1.items.len()), ("Free Support Items (LV30 and Below)", 16));
    let i = &c1.items.rows()[0];
    assert_eq!((i.item_id, i.points, i.rental_minutes), (16000105, 0, 0));
    assert_eq!(i.comment.as_deref(), Some("EXP gain increased by 50%$R(LV30 and below only)"));
    let c10 = e.get(10).unwrap();
    let last = c10.items.rows().last().unwrap();
    assert_eq!((c10.items.len(), last.item_id, last.points), (16, 30010900, 5000));
    assert_eq!(e.find_item(16000105).map(|(c, _)| c.id), Some(1));

    let n = &db.nc_shop;
    assert_eq!(ids(n), [1, 2, 3, 4]);
    assert_eq!(n.categories.iter().map(|c| c.items.len()).sum::<usize>(), 31);
    let f = &n.get(1).unwrap().items.rows()[0];
    assert_eq!((f.item_id, f.points, f.comment.as_deref()), (31176800, 150, Some("Desktop PC (Black)")));
    let l = n.get(4).unwrap().items.rows().last().unwrap();
    assert_eq!((l.item_id, l.points), (10059450, 1500));

    let g = &db.g_shop;
    assert_eq!(ids(g), (100..=115).collect::<Vec<_>>());
    assert_eq!(g.categories.iter().map(|c| c.items.len()).sum::<usize>(), 687);
    let f = &g.get(100).unwrap().items.rows()[0];
    assert_eq!((f.item_id, f.points, f.comment.as_deref()), (68000020, 5000, Some("Own HP ≦ 10% <Self>")));
    let c115 = g.get(115).unwrap();
    assert_eq!((c115.items.len(), c115.items.rows().last().unwrap().item_id), (44, 68001270));

    let a = &db.g_shop_action;
    assert_eq!(ids(a), [202, 200, 201]);
    assert_eq!(a.categories.iter().map(|c| c.items.len()).sum::<usize>(), 181);
    let c202 = a.by_position(0).unwrap();
    let f = &c202.items.rows()[0];
    assert_eq!(
        (c202.id, c202.name.as_str(), f.item_id, f.comment.as_deref()),
        (202, "Behavior", 68200000, Some("Standby"))
    );
    let c201 = a.get(201).unwrap();
    let l = c201.items.rows().last().unwrap();
    assert_eq!((c201.items.len(), l.item_id, l.comment.as_deref()), (63, 68301101, Some("▲Rouse Body (Spec)")));

    let c = &db.chip_shop;
    assert_eq!(c.categories.iter().map(|x| x.id).collect::<Vec<_>>(), (0..=22).collect::<Vec<_>>());
    assert_eq!(c.categories.iter().map(|x| x.items.len()).sum::<usize>(), 592);
    let c0 = c.get(0).unwrap();
    assert_eq!((c0.name.as_str(), c0.possible_lv, c0.items.len()), ("Attribute Chip:STR-Rank1", 1, 33));
    let f = &c0.items.rows()[0];
    assert_eq!((f.item_id, f.exp, f.jexp, f.description.as_deref()), (85100400, 150, 0, Some("STR+1")));
    let x = c.get(18).unwrap().items.get(&85300600).unwrap();
    assert_eq!((x.exp, x.jexp, x.description.as_deref()), (0, 275, None));
    let c22 = c.get(22).unwrap();
    let l = c22.items.rows().last().unwrap();
    assert_eq!((c22.name.as_str(), c22.items.len()), ("Limit Chip", 48));
    assert_eq!((l.item_id, l.exp, l.jexp, l.description.as_deref()), (85970400, 10000000, 10000000, Some("BP")));
    let lv = |l| c.categories_for_level(l).map(|x| x.id).collect::<Vec<_>>();
    assert_eq!(lv(1), [0, 3, 6, 9, 12, 15, 18, 19, 20, 21, 22]);
    assert_eq!(lv(31).len(), 17);
    assert!([1, 4, 7, 10, 13, 16].iter().all(|i| lv(31).contains(i)));
    assert_eq!(lv(51).len(), 23);

    let s = &db.npc_shops;
    assert_eq!(s.shops.len(), 349);
    assert_eq!(s.shops.iter().map(|x| x.goods.len()).sum::<usize>(), 2983);
    let s1 = s.get(1).unwrap();
    assert_eq!((s1.sell_rate, s1.buy_rate, s1.buy_limit, s1.goods.len()), (100, 10, 4000, 12));
    assert_eq!((s1.goods[0], s1.goods[11], s1.shop_type), (10026400, 50070100, ShopType::None));
    let s3 = s.get(3).unwrap();
    assert_eq!((s3.buy_limit, s3.goods[0]), (2000, 10052700));
    let s350 = s.get(350).unwrap();
    assert_eq!((s350.shop_type, s350.goods.len(), s350.goods[0]), (ShopType::Cp, 2, 20050066));
    let s400 = s.get(400).unwrap();
    assert_eq!((s400.shop_type, s400.goods.len(), s400.goods[0]), (ShopType::ECoin, 11, 50107014));
    let last = s.shops.rows().last().unwrap();
    assert_eq!((last.id, last.goods.len()), (656, 9));
}

#[test]
fn enhance() {
    let Some((db, rep)) = load(|d, cx| d.load_enhance(cx).unwrap()) else { return };
    assert_eq!(counts(&rep, "DB/enhancetable.csv"), (30, 30, 0, 0));
    assert_eq!(counts(&rep, "DB/MasterEnhanceMaterial.csv"), (24, 24, 0, 0));
    let e = &db.enhance;
    let r = e.get(1).unwrap();
    assert_eq!(
        [
            r.base_rate,
            r.crystal,
            r.enhance_crystal,
            r.sp_crystal,
            r.king_crystal,
            r.explode_protect,
            r.reset_protect,
            r.okugi,
            r.shinzui,
            r.matsuri,
            r.recycle
        ],
        [8000, 0, 10000, 500, 1000, 2000, 0, 10000, 10000, 500, 500]
    );
    assert_eq!((e.get(5).unwrap().enhance_crystal, e.get(5).unwrap().base_rate), (0, 6000));
    assert_eq!((e.get(11).unwrap().okugi, e.get(11).unwrap().base_rate), (0, 7500));
    assert_eq!((e.get(16).unwrap().shinzui, e.get(16).unwrap().base_rate), (0, 6000));
    assert_eq!(e.get(30).unwrap().base_rate, 5000);

    let m = &db.master_enhance;
    let t = |id| m.get(id).map(|x| (x.ability, x.min, x.max));
    assert_eq!(m.items.rows()[0].item_id, 10088100);
    assert_eq!(t(10088100), Some((MasterEnhanceType::Str, -1, 1)));
    assert_eq!(t(10088151), Some((MasterEnhanceType::Str, 3, 3)));
    assert_eq!(t(10088300), Some((MasterEnhanceType::Vit, -1, 1)));
    assert_eq!(t(10088600), Some((MasterEnhanceType::Int, -1, 1)));
    let last = m.items.rows().last().unwrap();
    assert_eq!((last.item_id, last.ability, last.min, last.max), (10088651, MasterEnhanceType::Int, 3, 3));
}

#[test]
fn demic() {
    let Some((db, rep)) = load(|d, cx| d.load_demic(cx).unwrap()) else { return };
    assert_eq!(counts(&rep, "DB/demic_chip_model.csv"), (1000, 100, 0, 0));
    assert_eq!(counts(&rep, "DB/demic_chip.csv"), (941, 941, 0, 0));
    let m = &db.chip_models;
    let g = |id| m.get(id).unwrap();
    assert_eq!((g(10010001).center, &g(10010001).cells[..]), ((0, 0), &[(0, 0)][..]));
    assert_eq!(g(10020001).cells, [(0, 0), (0, 1)]);
    assert_eq!((g(10030002).center, &g(10030002).cells[..]), ((0, 1), &[(0, 0), (0, 1), (0, 2)][..]));
    assert_eq!(g(10040003).cells, [(0, 0), (1, 0), (0, 1), (1, 1)]);
    assert_eq!((g(10420006).center, g(10420006).cells.len()), ((3, 2), 42));
    assert_eq!((g(10720002).center, g(10720002).cells.len()), ((3, 4), 72));
    assert!(m.models.iter().all(|x| x.cells.iter().all(|c| c.1 < 9)));

    let sq = g(10040003);
    assert!(sq.is_near(4, 4, 6, 4));
    assert!(sq.is_near(4, 4, 3, 5));
    assert!(!sq.is_near(4, 4, 6, 6));
    assert!(sq.is_near(4, 4, 4, 4));
    let one = g(10010001);
    assert!(!one.is_near(4, 4, 4, 4));
    assert!(one.is_near(4, 4, 4, 3));

    let c = &db.chips;
    assert_eq!(c.items.len(), 941);
    let base =
        ChipData { chip_id: 1000, item_id: 85100000, kind: 10, model_id: 10010001, str: 1, ..ChipData::default() };
    assert_eq!(c.get(85100000), Some(&base));
    let x = c.get(86000400).unwrap();
    assert_eq!((x.chip_id, x.kind, x.model_id, x.engage_task_chip), (10004, 30, 10420006, 10004));
    assert_eq!(
        [x.hp_pct, x.mp_pct, x.sp_pct, x.str, x.mag, x.vit, x.dex, x.agi, x.int],
        [600, 300, 320, 21, 21, 22, 22, 22, 22]
    );
    let x = c.get(85300000).unwrap();
    assert_eq!((x.chip_id, x.kind, x.skills), (5000, 20, [100, 0, 0]));
    let x = c.get(0).unwrap();
    assert_eq!((x.chip_id, x.kind), (10000, 0));
    let x = c.by_chip_id(9001).unwrap();
    assert_eq!((x.item_id, x.engage_task_chip), (85900100, 9002));
}

#[test]
fn dual_job() {
    let Some((db, rep)) = load(|d, cx| d.load_dual_job(cx).unwrap()) else { return };
    assert_eq!(counts(&rep, "DB/dualjob_info.csv"), (12, 12, 0, 0));
    assert_eq!(counts(&rep, "DB/dualjob_skill_learn.csv"), (933, 12, 0, 0));
    let d = &db.dual_job;
    let i = |id| d.info(id).map(|x| (x.base_job, x.expert_job, x.technical_job, x.chronicle_job));
    assert_eq!(i(1), Some((1, 3, 5, 7)));
    assert_eq!(i(12), Some((111, 113, 115, 117)));
    let per: Vec<usize> = (1..=12).map(|j| d.skills(j).len()).collect();
    assert_eq!(per, [80, 79, 80, 83, 65, 81, 77, 77, 82, 80, 78, 71]);
    let j1 = d.skills(1);
    assert_eq!((j1[0].skill_id, j1[0].learn_level), (2115, [1, 5, 10, 15, 20, 0, 0, 0, 0, 0]));
    let s956 = j1.iter().find(|s| s.skill_id == 956).unwrap();
    assert_eq!(s956.learn_level, [1, 9, 20, 26, 28, 30, 33, 42, 48, 51]);
    assert_eq!(s956.skill_level(30), 6);
    let l = d.skills(12).last().unwrap();
    assert_eq!((l.skill_id, l.learn_level), (2351, [101, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
    assert_eq!(l.skill_level(100), 0);
}

#[test]
fn tamaire() {
    let Some((db, rep)) = load(|d, cx| d.load_tamaire(cx).unwrap()) else { return };
    assert_eq!(counts(&rep, "DB/tamairereward.csv"), (110, 110, 0, 0));
    assert_eq!(counts(&rep, "DB/soul_status_param.csv"), (550, 550, 0, 0));
    let r = |l| db.tamaire_reward.get(l).map(|x| [x.cexp, x.jexp, x.cexp2, x.jexp3, x.dem_cexp, x.dem_jexp]);
    assert_eq!(r(1), Some([11, 13, 22, 38, 0, 0]));
    assert_eq!(r(50), Some([43600, 240000, 87200, 720000, 65400, 480000]));
    assert_eq!(r(110), Some([3600000, 300000, 3960000, 800000, 3600000, 600000]));
    let s = |l, j| {
        db.tamaire_status.get(l, j).map(|x| {
            [
                x.hp,
                x.mp,
                x.sp,
                x.atk_min,
                x.atk_max,
                x.matk_min,
                x.matk_max,
                x.hit_melee,
                x.hit_range,
                x.def,
                x.mdef,
                x.avoid_melee,
                x.avoid_range,
                x.aspd,
                x.cspd,
            ]
        })
    };
    assert_eq!(s(1, 0), Some([20, 0, 0, 6, 5, 0, 0, 4, 0, 6, 0, 0, 0, 0, 0]));
    assert_eq!(s(50, 2), Some([0, 0, 335, 0, 0, 0, 0, 0, 0, 0, 0, 16, 16, 0, 0]));
    assert_eq!(s(110, 4), Some([330, 234, 252, 30, 24, 28, 20, 16, 14, 28, 22, 0, 0, 29, 13]));
    assert_eq!(s(111, 0), None);
}

/// Flying-castle garden: furniture lists plus hydrate/capture of the castle, furniture and crops.
#[test]
fn ff_garden_rows_round_trip() {
    use lumeris_db::econ::garden::FfFurniturePlace;
    use lumeris_db::persist::{CropPlotRow, FfCrops, FfRow, FurnitureRow};
    let ff = FfRow { ff_id: 5, ring_id: 9, name: "castle".into(), content: "hi".into(), level: 2, expand_point: 3, attraction_expand: 1, furniture_expand: 4, farm_level: 2, farm_harvest_count: 10 };
    let fur = |place: u8, item_id: u32| FurnitureRow { place, item_id, pict_id: 1, x: -2, y: 3, z: 4, xaxis: 5, yaxis: 6, zaxis: 7, motion: 111, name: "f".into() };
    let plot = CropPlotRow { plot_id: 40, ff_id: 77, furrow: 1, slot: 2, seed_item_id: 100, product_count: 3, planted_time: t0(), stages: 4, ..Default::default() };
    let crops = FfCrops { plots: vec![plot], harvest: vec![(500, 7), (501, 150)], book: vec![(0, 900), (1, 3), (1, 300)] };
    let f = FfGarden::from_rows(ff.clone(), vec![fur(4, 1), fur(0, 2), fur(9, 3), fur(4, 4)], crops);
    assert_eq!((f.ob_mode, f.farm_level(), f.expand_point, f.furniture_expand_steps), (3, 2, 3, 4));
    let ids = |p: FfFurniturePlace| f.furnitures[p as usize].iter().map(|a| a.item_id).collect::<Vec<_>>();
    assert_eq!((ids(FfFurniturePlace::Garden), ids(FfFurniturePlace::House)), (vec![2], vec![1, 4])); // place 9 skipped
    assert_eq!((f.crop_plots[0].ff_id, f.crop_plots[0].plot_id), (5, 40));
    assert_eq!(f.harvest_box.contents, [(500, 7), (501, 99)]);
    assert!(f.book_registered.contains(&900) && f.book_pages_rewarded.contains(&3) && f.book_pages_rewarded.len() == 1);

    let s = f.capture("ring name");
    assert_eq!(s.ff, FfRow { name: "ring name".into(), ..ff });
    assert_eq!(s.furniture, [fur(0, 2), fur(4, 1), fur(4, 4)]);
    assert_eq!((s.crops.plots[0].ff_id, s.crops.plots[0].seed_item_id), (5, 100));
    assert_eq!(s.crops.harvest, [(500, 7), (501, 99)]);
    assert_eq!(s.crops.book, [(0, 900), (1, 3)]);
}

/// Castle-local plot ids, above every loaded plot and never reused.
#[test]
fn ff_garden_plot_ids() {
    let mut f = FfGarden::default();
    assert_eq!(f.alloc_plot_id(), 1);
    f.crop_plots.push(CropPlot { plot_id: 40, ..Default::default() });
    assert_eq!(f.alloc_plot_id(), 41);
    f.crop_plots.clear(); // harvested
    assert_eq!(f.alloc_plot_id(), 42);
}
