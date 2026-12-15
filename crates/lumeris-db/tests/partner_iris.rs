//! Partner, iris and marionette test vectors over the shipped game data (skipped when absent).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use lumeris_db::data::{DataConfig, DataRoot, LoadCx, LoadReport};
use lumeris_db::global::{AttackType, Element};
use lumeris_db::iris::{self, IrisDb, ReleaseAbility::*};
use lumeris_db::item::{ItemDb, ItemStatPatch, ItemTables};
use lumeris_db::marionette::{self, GatherType, MarionetteDb};
use lumeris_db::partner::cube::parse_actcube;
use lumeris_db::actor::ActorPartner;
use lumeris_db::partner::{self, PartnerCubeType, PartnerDb, PartnerType, TalkKind};
use lumeris_db::persist::{PartnerEquipRow, PartnerRecord, PartnerRow};

/// The game data directory of this checkout or of an enclosing one.
fn bin() -> Option<PathBuf> {
    let found =
        Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("run")).find(|p| p.join("DB").is_dir());
    if found.is_none() {
        eprintln!("run/ missing: skipped");
    }
    found
}

struct Loaded {
    items: ItemTables,
    partners: PartnerDb,
    patches: Vec<ItemStatPatch>,
    iris: IrisDb,
    marionettes: MarionetteDb,
    report: LoadReport,
}

/// Loaded once for all tests of this file.
fn load() -> Option<&'static Loaded> {
    static L: OnceLock<Option<Loaded>> = OnceLock::new();
    L.get_or_init(load_uncached).as_ref()
}

fn load_uncached() -> Option<Loaded> {
    let bin = bin()?;
    let root = DataRoot::new(&bin);
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").unwrap();
    let cx = &mut LoadCx::new(&root, &cfg);
    let items = ItemTables { items: ItemDb::load(&bin.join("DB"), encoding_rs::UTF_8).unwrap(), ..Default::default() };
    let iris = iris::load(cx).unwrap();
    let (partners, patches) = partner::load(cx, &items).unwrap();
    let marionettes = marionette::load(cx).unwrap();
    Some(Loaded { items, partners, patches, iris, marionettes, report: std::mem::take(&mut cx.report) })
}

#[test]
fn row_counts() {
    let Some(l) = load() else { return };
    let want = [
        ("DB/iris_ability_vector_info.csv", 215, 215),
        ("DB/iris_card.csv", 5072, 5072),
        ("DB/iris_gacha_blank.csv", 11, 11),
        ("DB/iris_gacha_window.csv", 216, 216),
        ("DB/irisdrawrate.csv", 0, 0),
        ("DB/partner_basestat.csv", 914, 914),
        ("DB/partner_info.csv", 910, 910),
        ("DB/partner_base_rank.csv", 0, 0),
        ("DB/partner_food.csv", 85, 85),
        ("DB/partner_food_recipe.csv", 78, 45),
        ("DB/partner_Equip.csv", 169, 169),
        ("DB/partner_talks_db.csv", 0, 0),
        ("DB/partner_motion_together.csv", 80, 54),
        ("DB/partner_actcube.csv", 1797, 1797),
        ("DB/partner_skill_effect.csv", 925, 925),
        ("DB/marionette.csv", 117, 117),
    ];
    for (file, rows, keys) in want {
        let s = l.report.get(file).unwrap_or_else(|| panic!("{file} not reported"));
        assert_eq!((s.rows, s.keys, s.dups, s.errors), (rows, keys, 0, 0), "{file}");
    }
    assert_eq!(l.report.stats.len(), want.len());
    assert_eq!((l.partners.cubes.len_by_item(), l.partners.cubes.len_by_unique()), (1797, 1797));
    assert_eq!(l.patches.len(), 169);
}

#[test]
fn partner_data_kokko() {
    let Some(l) = load() else { return };
    let d = l.partners.get_partner_data(10010003).unwrap();
    assert_eq!((d.name.as_str(), d.pictid, d.partner_type), ("Kokkō", 10010000, PartnerType::BIRD));
    assert_eq!((d.partner_system_id, d.speed, d.attack_type, d.range), (4, 500, AttackType::Stab, 1.0));
    assert_eq!(d.born_skills, [6501, 6503, 6550]);
    assert!(d.born_cubes.is_empty());
    assert!(d.has_wiki_stats);
    assert_eq!(d.base_rank, 0);
    assert_eq!(d.init, d.init_re);
    assert_eq!(d.fin, d.fin_re);
    let i = &d.init;
    assert_eq!((i.hp, i.mp, i.sp, i.atk_min, i.atk_max, i.matk_min, i.matk_max), (250, 70, 70, 45, 46, 25, 25));
    assert_eq!((i.hit_melee, i.hit_ranged, i.def_add, i.def, i.mdef_add, i.mdef), (30, 10, 30, 20, 30, 20));
    assert_eq!((i.avoid_melee, i.avoid_ranged, i.aspd, i.cspd), (35, 20, 200, 200));
    assert_eq!((i.hp_rec, i.mp_rec, i.sp_rec), (0, 0, 0));
    assert_eq!((i.hit_magic, i.hit_critical, i.avoid_magic, i.avoid_critical), (1, 1, 0, 0));
    let f = &d.fin;
    assert_eq!(
        (f.hp, f.mp, f.sp, f.atk_min, f.atk_max, f.matk_min, f.matk_max),
        (27700, 970, 970, 1145, 1206, 995, 1180)
    );
    assert_eq!((f.hit_melee, f.hit_ranged, f.def_add, f.def, f.mdef_add, f.mdef), (310, 270, 320, 20, 290, 20));
    assert_eq!((f.avoid_melee, f.avoid_ranged, f.aspd, f.cspd), (80, 80, 510, 510));
    assert_eq!((f.hp_rec, f.mp_rec, f.sp_rec), (0, 0, 0));
}

#[test]
fn partner_data_pulul() {
    let Some(l) = load() else { return };
    let d = l.partners.get_partner_data(10000000).unwrap();
    assert_eq!(
        (d.partner_type, d.partner_system_id, d.speed, d.attack_type),
        (PartnerType::PLANT, 6, 430, AttackType::Blow)
    );
    assert_eq!(d.born_cubes, [30068, 30000, 30013, 30001, 30007, 30148, 30149]);
    let i = &d.init;
    assert_eq!((i.hp, i.mp, i.sp, i.atk_min, i.atk_max, i.matk_min, i.matk_max), (250, 30, 30, 20, 21, 20, 20));
    assert_eq!((i.hit_melee, i.hit_ranged, i.def_add, i.def, i.mdef_add, i.mdef), (30, 25, 15, 10, 15, 10));
    assert_eq!((i.avoid_melee, i.avoid_ranged, i.aspd, i.cspd), (20, 20, 170, 200));
    assert_eq!((i.hp_rec, i.mp_rec, i.sp_rec), (120, 100, 100));
    let f = &d.fin;
    assert_eq!(
        (f.hp, f.mp, f.sp, f.atk_min, f.atk_max, f.matk_min, f.matk_max),
        (27850, 930, 930, 1182, 1203, 1105, 1155)
    );
    assert_eq!((f.hit_melee, f.hit_ranged, f.def_add, f.def, f.mdef_add, f.mdef), (292, 242, 307, 10, 307, 10));
    assert_eq!((f.avoid_melee, f.avoid_ranged, f.aspd, f.cspd), (110, 110, 450, 420));
    assert_eq!((f.hp_rec, f.mp_rec, f.sp_rec), (0, 0, 0));
    // every born cube resolves (3220 refs)
    let refs: Vec<u32> = l.partners.partners.iter().flat_map(|p| p.born_cubes.clone()).collect();
    assert_eq!(refs.len(), 3220);
    assert!(refs.iter().all(|&u| l.partners.cubes.get_cube_unique_id(u as u16).is_some()));
}

#[test]
fn food_and_recipes() {
    let Some(l) = load() else { return };
    let f = |id| {
        let f = l.partners.get_partner_food(id).unwrap();
        (f.next_feed_time, f.rank_exp, f.reliability_up_rate)
    };
    assert_eq!(f(68500179), (300, 7, 180));
    assert_eq!(f(68500180), (300, 12, 180));
    let r = l.partners.recipes.get(&68500100).unwrap();
    let t = |i: usize| (r[i].material_id, r[i].count, r[i].output_id);
    assert_eq!([t(0), t(1), t(2)], [(158, 1, 68500112), (2087, 1, 68500112), (1763, 1, 68500112)]);
    assert_eq!(l.partners.find_partner_food_recipe(68500100, 2087).unwrap().output_id, 68500112);
    assert!(l.partners.find_partner_food_recipe(68500100, 1).is_none());
    let last = l.partners.recipes.iter().last().unwrap().last().unwrap();
    assert_eq!((last.input_id, last.material_id, last.count, last.output_id), (68500162, 68500162, 6, 68500165));
}

/// Partner equip rows map each stat to a fixed column.
#[test]
fn partner_equip_fixed_columns() {
    let Some(l) = load() else { return };
    let p = |id| l.patches.iter().find(|p| p.item_id == id).unwrap().clone();
    let e = |id| {
        let e = l.partners.get_partner_equip(id).unwrap();
        (e.partner_rank, e.system_id)
    };
    assert_eq!(p(65000000).atk, 5);
    assert_eq!(e(65000000), (1, 0));
    assert_eq!(p(65000100).atk, 10);
    assert_eq!(e(65000100), (20, 0));
    let m = p(65000700);
    assert_eq!((m.matk, m.mdef, m.hit_melee), (2, 3, 0));
    let m = p(65000900);
    assert_eq!(
        (m.hit_melee, m.hit_ranged, m.hit_magic, m.avoid_melee, m.avoid_ranged, m.hit_critical),
        (2, 2, 2, 0, 0, 1)
    );
    assert_eq!(e(65000900).0, 1);
    let m = p(65005000);
    assert_eq!((m.hp, m.atk, m.def), (10, 2, 2));
    assert_eq!(e(65005000), (1, 9));
    let m = p(66000900);
    assert_eq!((m.hp, m.def, m.mdef, m.hit_melee), (2000, 300, 300, 0));
}

#[test]
fn equip_row_rules() {
    let items = ItemDb::default();
    let row = format!("65000000,x,{}\n", ["0"; 41].join(","));
    let ((t, patches), st) = partner::equip::parse_equip("x", &row, &items);
    // an unknown item is rejected, nothing patched
    assert_eq!((t.len(), patches.len(), st.errors), (0, 0, 1));
}

/// A failing row patches nothing, and a duplicate row neither replaces the entry nor adds a patch.
#[test]
fn equip_rows_are_atomic() {
    let Some(l) = load() else { return };
    let row = |hp: &str, sys: &str| {
        let mut f = vec!["0"; 42];
        (f[0], f[2], f[38], f[40]) = ("65000000", hp, "1", sys);
        f.join(",") + "\n"
    };
    let text = [row("5", "300"), row("6", "0"), row("7", "0")].concat();
    let ((t, patches), st) = partner::equip::parse_equip("x", &text, &l.items.items);
    assert_eq!((st.rows, st.errors, st.dups, t.len()), (3, 1, 1, 1));
    assert_eq!(patches.iter().map(|p| p.hp).collect::<Vec<_>>(), [6]);
}

#[test]
fn act_cubes() {
    let Some(l) = load() else { return };
    let c = l.partners.cubes.get_cube_unique_id(1).unwrap();
    assert_eq!(
        (c.item_id, c.kind(), c.name.as_str()),
        (68000000, Some(PartnerCubeType::Condition), "My HP ≤ 10% <Master>")
    );
    assert_eq!((c.partner_rank, c.system_id, c.reliability, c.rebirth, c.skill_id), (1, 0, 0, 0, 0));
    assert_eq!((c.action_id, c.parameter1, c.parameter2), (1, 10, 1));
    let c = l.partners.cubes.get_cube_unique_id(20000).unwrap();
    assert_eq!(
        (c.item_id, c.kind(), c.name.as_str(), c.skill_id, c.action_id),
        (68300000, Some(PartnerCubeType::ActiveSkill), "▲Healing", 6821, 0)
    );
    let c = l.partners.cubes.get_cube_unique_id(25000).unwrap();
    assert_eq!((c.item_id, c.cube_type, c.skill_id, c.parameter1), (68400000, 3, 7200, 10000));
    assert_eq!(l.partners.cubes.get_cube_item_id(68400000).unwrap().unique_id, 25000);
    let mut types = BTreeMap::new();
    for c in l.partners.cubes.by_unique() {
        *types.entry(c.cube_type).or_insert(0) += 1;
    }
    assert_eq!(types, BTreeMap::from([(0, 703), (1, 4), (2, 1031), (3, 59)]));
    assert_eq!(l.partners.cubes.by_unique().filter(|c| c.rebirth != 0).count(), 29);
    assert_eq!(l.partners.cubes.by_unique().next().unwrap().unique_id, 1);
}

/// Act-cube description heuristic, cases (a)-(c).
#[test]
fn act_cube_description_heuristic() {
    let pre = "9,9,2,N,1,0,0,0,0,0,0,0,0,0,0,0,0";
    // (a) 28 fields, description split by a comma: p17=rebirth 3, p18 "abc$Rdef", p19 "ghi"
    let (db, _) = parse_actcube("x", &format!("{pre},3,abc$Rdef,ghi,0,0,7,1,2,0,0,\n"));
    let c = db.get_cube_unique_id(9).unwrap();
    assert_eq!((c.rebirth, c.skill_id, c.action_id, c.parameter1, c.parameter2), (3, 0, 7, 1, 2));
    // (b) 27 fields, no "$R", short fields -> fallback 18, skill = p19
    let (db, _) = parse_actcube("x", &format!("{pre},4,short,55,0,7,1,2,0,0,\n"));
    let c = db.get_cube_unique_id(9).unwrap();
    assert_eq!((c.rebirth, c.skill_id, c.action_id), (4, 55, 7));
    // (c) 26 fields, no rebirth column: description at 17 has "$R" -> rebirth 0, skill = p18
    let (db, _) = parse_actcube("x", &format!("{pre},a$Rb,66,0,7,1,2,0,0,\n"));
    let c = db.get_cube_unique_id(9).unwrap();
    assert_eq!((c.rebirth, c.skill_id, c.action_id), (0, 66, 7));
    // a duplicate unique id still lands in the item map
    let (db, st) = parse_actcube(
        "x",
        &format!("{pre},a$Rb,66,0,7,1,2,0,0,\n9,10,2,N,1,0,0,0,0,0,0,0,0,0,0,0,0,a$Rb,66,0,7,1,2,0,0,\n"),
    );
    assert_eq!((db.len_by_item(), db.len_by_unique(), st.dups), (2, 1, 1));
    assert_eq!(db.get_cube_item_id(10).unwrap().item_id, 10);
}

#[test]
fn skill_effects() {
    let Some(l) = load() else { return };
    let e = l.partners.get_skill_effect(6061).unwrap();
    assert_eq!(
        (e.category.as_str(), e.power, e.element, e.aoe, e.duration, e.buff_type.as_str(), e.buff_value),
        ("magic", 120, 2, 3, 0, "-", 0)
    );
    assert_eq!([e.cast_time, e.delay, e.single_cd, e.mp, e.sp], [2500, 800, 5000, 10, 0]);
    let e = l.partners.get_skill_effect(6316).unwrap();
    assert_eq!((e.category.as_str(), e.duration, e.buff_type.as_str(), e.buff_value), ("buff", 120, "mdef", 20));
    assert_eq!([e.cast_time, e.delay, e.single_cd, e.mp, e.sp], [800, 400, 1500, 12, 0]);
    let mut cats = BTreeMap::new();
    for e in l.partners.skill_effects.iter() {
        *cats.entry(e.category.as_str()).or_insert(0) += 1;
    }
    assert_eq!(cats, BTreeMap::from([("buff", 196), ("heal", 59), ("magic", 245), ("none", 136), ("phys", 289)]));
}

#[test]
fn motions_and_talks() {
    let Some(l) = load() else { return };
    let m: Vec<_> = l
        .partners
        .get_partner_motion(10158800)
        .unwrap()
        .iter()
        .map(|m| (m.id, m.master_motion, m.partner_motion))
        .collect();
    assert_eq!(m, [(0, 2048, 9000), (1, 158, 9001), (2, 9002, 9002)]);
    assert_eq!(l.partners.get_partner_talks(10010003).get(TalkKind::OnEat), ["Yum! Thank you, name!", "Delicious~"]);
    assert_eq!(l.partners.get_partner_talks(1).get(TalkKind::OnNormal).len(), 4);
}

#[test]
fn talk_rows_accumulate() {
    let row = |s: &str| format!("7,{s},,,,,,,,,,,,,,,,\n");
    let (t, st) = partner::talk::parse_talks("x", &format!("{}{}7,short\n", row("a"), row("b")));
    assert_eq!((st.rows, st.dups, st.errors), (3, 1, 1));
    assert_eq!(t.get(&7).unwrap().get(TalkKind::OnSummoned), ["a", "b"]);
    assert!(t.get(&7).unwrap().get(TalkKind::OnBattle).is_empty());
}

#[test]
fn ability_vectors() {
    let Some(l) = load() else { return };
    let v = l.iris.vectors.get(&1).unwrap();
    assert_eq!(v.name, "Basic Vitality Enhancement");
    assert_eq!(v.level(1), [(HP_MAX_UP, 50)]);
    assert_eq!(v.level(2), [(HP_MAX_UP, 50), (HP_REC_UP, 5)]);
    assert_eq!(v.level(3), [(HP_MAX_UP, 200), (HP_REC_UP, 5)]);
    assert_eq!(v.level(5), [(HP_MAX_UP, 200), (HP_REC_UP, 10), (VIT_UP, 1)]);
    assert_eq!(v.level(10), [(HP_MAX_UP, 2000), (HP_REC_UP, 20), (VIT_UP, 2)]);
    let v = l.iris.vectors.get(&216).unwrap();
    assert_eq!(v.name, "Blessing of the Wise");
    assert_eq!(
        v.level(10),
        [(JEXP_UP, 5), (DJOB_JEXP_UP, 5), (EQUIP_DEF_UP, 35), (DEF_UP, 20), (VIT_UP, 2), (PT_DAMDOWN, 5)]
    );
    assert!(l.iris.vectors.iter().all(|v| v.levels.iter().all(Option::is_some)));
}

#[test]
fn iris_cards() {
    let Some(l) = load() else { return };
    let c = l.iris.cards.get(&70000001).unwrap();
    assert_eq!(
        (c.name.as_str(), c.serial.as_str(), c.page, c.rarity, c.next_card, c.rank),
        ("Iris You and Me", "AC00-0001", 2001, 5, 0, 0)
    );
    assert_eq!((c.elements.0, c.abilities.as_slice()), ([0; 7], [(1, 1)].as_slice()));
    let c = l.iris.cards.get(&70000004).unwrap();
    assert_eq!(c.elements.0, [0, 1, 1, 1, 1, 1, 1]);
    assert!(c.abilities.is_empty());
    assert_eq!(l.iris.cards.get(&70000019).unwrap().abilities, [(1, 5), (6, 5), (71, 200)]);
    let c = l.iris.cards.get(&70010010).unwrap();
    assert_eq!(
        (c.page, c.rarity, c.next_card, c.elements[Element::Holy], c.abilities.as_slice()),
        (1, 4, 70010011, 5, [(7, 15)].as_slice())
    );
    let mut page2 = BTreeMap::new();
    for c in l.iris.cards.iter().filter(|c| c.page == 2) {
        *page2.entry(c.rarity).or_insert(0) += 1;
    }
    assert_eq!(page2, BTreeMap::from([(1, 9), (2, 4), (3, 3), (4, 2)]));
    let mut rar = BTreeMap::new();
    for c in l.iris.cards.iter() {
        *rar.entry(c.rarity).or_insert(0) += 1;
    }
    assert_eq!(rar, BTreeMap::from([(1, 2500), (2, 1235), (3, 795), (4, 510), (5, 32)]));
}

#[test]
fn gacha() {
    let Some(l) = load() else { return };
    assert_eq!(l.iris.exchange.get(&10067310).unwrap().count, 5);
    assert_eq!(l.iris.exchange.get(&16003311).unwrap().count, 10);
    let g = l.iris.gacha.get(&(0, 0, 10067300)).unwrap();
    assert_eq!((g.page_id, g.count, g.session_name.as_str()), (2, 1, "Iris Card 1st Edition"));
    let g = l.iris.gacha.get(&(1, 39, 16003310)).unwrap();
    assert_eq!((g.page_id, g.count), (56, 10));
    assert!(l.iris.draw_rates.is_empty());
}

#[test]
fn marionettes() {
    let Some(l) = load() else { return };
    let m = l.marionettes.get(10030001).unwrap();
    assert_eq!((m.pict_id, m.duration, m.delay), (10030001, 180, 300));
    assert_eq!([m.str, m.mag, m.vit, m.dex, m.agi, m.intel, m.hp, m.sp, m.mp], [11, -7, 20, 3, -13, -8, 40, 11, 0]);
    assert_eq!([m.min_atk1, m.max_atk3, m.min_matk, m.def_add, m.def, m.mdef], [0; 6]);
    assert_eq!(m.skills, [5500, 5008]);
    assert_eq!(m.gather, [false, false, false, false, true, false, false, true]);
    assert!(m.can_gather(GatherType::Treasurebox) && m.can_gather(GatherType::Strange));
    let m = l.marionettes.get(10410000).unwrap();
    assert_eq!((m.duration, m.delay, m.skills.as_slice()), (300, 0, [3279u16, 3280, 3281].as_slice()));
    assert!(l.marionettes.get(1).is_none());
}

/// Truncated or bit-flipped input never panics.
#[test]
fn never_panics_on_mangled_input() {
    let Some(bin) = bin() else { return };
    let db = bin.join("DB");
    let read = |f: &str| String::from_utf8_lossy(&std::fs::read(db.join(f)).unwrap()).into_owned();
    let items = ItemDb::default();
    let samples = [read("partner_actcube.csv"), read("iris_ability_vector_info.csv"), read("marionette.csv")];
    for text in &samples {
        let head: String = text.chars().take(4000).collect();
        let mut seed = 0x2545_f491_u32;
        for cut in (0..head.len()).step_by(97).filter(|&c| head.is_char_boundary(c)) {
            let s = &head[..cut];
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let mut b = s.as_bytes().to_vec();
            if !b.is_empty() {
                let i = seed as usize % b.len();
                b[i] ^= 1 << (seed % 7);
            }
            for t in [s.to_owned(), String::from_utf8_lossy(&b).into_owned()] {
                parse_actcube("x", &t);
                iris::ability::parse_vectors("x", &t);
                iris::card::parse_cards("x", &t, &Default::default());
                marionette::parse_marionettes("x", &t);
                partner::equip::parse_equip("x", &t, &items);
                partner::data::parse_partner_info("x", &t, &Default::default());
                partner::misc::parse_skill_effects("x", &t);
            }
        }
    }
}

/// `ActorPartner::from_data` from an item, and the capture-mode unit copy
#[test]
fn actor_partner_ctor() {
    use lumeris_db::actor::{ActorPartner, ActorPartnerUnit};
    use lumeris_db::item::Item;
    let Some(l) = load() else { return };
    let base = l.items.items.iter().find(|d| d.pet_id == 10010003).expect("an item for Kokko");
    let item = Item { id: base.id, pict_id: 77, ..Item::default() };
    let mut p = ActorPartner::from_data(&l.partners, &l.items.items, &item).unwrap();
    assert_eq!((p.partner_id, p.name.as_str(), p.speed(), p.status.attack_type), (10010003, "Kokkō", 410, AttackType::Stab));
    assert_eq!((p.ai_slot_count, p.ai_slot_count_2, p.mood, p.sight_range, p.pict_id), (5, 5, 100, 8000, 77));
    assert!(ActorPartner::from_data(&l.partners, &l.items.items, &Item { id: 1, ..Item::default() }).is_none());

    (p.rank, p.reliability, p.rebirth, p.hp, p.exp) = (8, 3, true, 55, 9);
    p.set_level(40);
    p.ai_mode = 2;
    let u = ActorPartnerUnit::from_partner(&p);
    assert_eq!((u.partner_id, u.level(), u.rank, u.exp, u.speed(), u.status.attack_type), (10010003, 40, 8, 9, 410, AttackType::Stab));
    // HP and the AI tables are not copied; unit level = min(3*10 + 1.5 + 8, 30)
    assert_eq!((u.hp, u.ai_mode, u.is_unit_mode, u.unit_level), (0, 0, true, 30));
}

/// Fixture: partner 7 (init hp/mp/sp 100/80/80), partner item 7000 (`pet_id` 7), food 8000.
fn partner_fixture() -> (PartnerDb, ItemDb, lumeris_db::item::Item) {
    let row = |id: u32, ty: &str, pet: u32| {
        let mut f = vec!["0".to_string(); 171];
        f[0] = id.to_string();
        f[5] = ty.into();
        f[168] = pet.to_string();
        f.join(",")
    };
    let mut items = ItemDb::default();
    items.add_csv("t.csv", &[row(7000, "PARTNER", 7), row(8000, "FOOD", 0)].join("\n"), &Default::default());
    let (partners, _) = partner::data::parse_partner_info("x", "7,Pochi,1,1,0,0,HUMAN_5,3,0,400,BLOW,0,1.5,\n", &Default::default());
    let mut item = items.new_item(7000, true);
    item.pict_id = 55;
    (PartnerDb { partners, ..Default::default() }, items, item)
}

/// The row inserted when a partner is created for an item.
#[test]
fn partner_row_new_for_item() {
    let (db, _, _) = partner_fixture();
    let r = PartnerRow::new_for_item(db.get_partner_data(7).unwrap());
    assert_eq!((r.apid, r.pid, r.name.as_str(), r.lv, r.tlv, r.rb, r.aimode), (0, 7, "Pochi", 0, 0, false, 1));
    assert_eq!((r.hp, r.maxhp, r.mp, r.maxmp, r.sp, r.maxsp), (100, 100, 80, 80, 80, 80));
    assert_eq!((r.mood, r.ai_slot_count, r.ai_slot_count_2, r.pictid), (100, 5, 5, 0));
    assert_eq!(r.nextfeedtime.to_string(), "2000-01-01 00:00:00");
    assert_eq!(r.rank, 1, "a new partner starts at H1");
}

/// Hydrate (skips, last-wins, slot clamp, pict from the item) and capture round trip.
#[test]
fn partner_record_hydrate_capture() {
    let (db, items, item) = partner_fixture();
    let mut row = PartnerRow::new_for_item(db.get_partner_data(7).unwrap());
    (row.apid, row.pid, row.lv, row.pictid, row.ai_slot_count, row.texp) = (42, 999, 12, 1, 3, 77);
    row.rank = 0;
    let rec = PartnerRecord {
        row,
        equips: vec![
            PartnerEquipRow { kind: 2, item_id: 8000, count: 1, item: None },
            PartnerEquipRow { kind: 3, item_id: 8000, count: 4, item: None },
            PartnerEquipRow { kind: 3, item_id: 31337, count: 1, item: None }, // unknown: skipped
            PartnerEquipRow { kind: 9, item_id: 8000, count: 1, item: None },  // unknown kind: ignored
        ],
        cubes: vec![(3, 11), (1, 12), (3, 13), (5, 99)],
        ai: vec![(1, 0, 5), (1, 0, 6), (4, 2, 1), (8, 1, 0)],
    };
    let p = ActorPartner::from_record(&db, &items, &item, rec).unwrap();
    assert_eq!((p.actor_partner_id, p.partner_id, p.level(), p.base.pict_id, p.ai_slot_count), (42, 7, 12, 55, 5));
    assert_eq!((p.reliability_exp, p.base.hp, p.base.name.as_str()), (77, 100, "Pochi"));
    assert_eq!(p.rank, 1, "a stored rank 0 loads as H1");
    assert_eq!(p.equipments.get(&0).map(|i| (i.id, i.stack)), Some((8000, 1)));
    assert_eq!(p.foods.iter().map(|i| i.stack).collect::<Vec<_>>(), [4]);
    assert_eq!((p.equipcubes_activeskill.as_slice(), p.equipcubes_condition.as_slice()), (&[11, 13][..], &[12][..]));
    assert_eq!(p.ai_conditions.get(&0), Some(&6));
    assert_eq!((p.ai_states.get(&2), p.ai_states_2.get(&1)), (Some(&true), Some(&false)));
    // unknown partner data -> None
    let mut other = item.clone();
    other.id = 8000;
    assert!(ActorPartner::from_record(&db, &items, &other, PartnerRecord::default()).is_none());

    let c = PartnerRecord::capture(&p);
    assert_eq!((c.row.apid, c.row.pid, c.row.pictid, c.row.lv, c.row.ai_slot_count), (42, 7, 55, 12, 5));
    let eq: Vec<_> = c.equips.iter().map(|e| (e.kind, e.item_id, e.count)).collect();
    assert_eq!(eq, [(2, 8000, 1), (3, 8000, 4)]);
    assert_eq!(c.cubes, [(1, 12), (3, 11), (3, 13)]);
    assert_eq!(c.ai, [(1, 0, 6), (4, 2, 1), (8, 1, 0)]);
    let again = ActorPartner::from_record(&db, &items, &item, c.clone()).unwrap();
    assert_eq!(PartnerRecord::capture(&again), c);
    // a worn piece keeps its own state (in this test: unidentified, worn down, refined) through capture and reload
    let mut worn = again;
    let w = worn.equipments.get_mut(&0).unwrap();
    (w.identified, w.durability, w.refine) = (0, 3, 5);
    let back = ActorPartner::from_record(&db, &items, &item, PartnerRecord::capture(&worn)).unwrap();
    let w = back.equipments.get(&0).unwrap();
    assert_eq!((w.id, w.stack, w.identified, w.durability, w.refine), (8000, 1, 0, 3, 5));
}
