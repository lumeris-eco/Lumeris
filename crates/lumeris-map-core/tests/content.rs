//! Housing and content tests: packet vectors and behavioural tests for DEM, Iris, dual job, Enshu, ODWar, DefWar,
//! and the daily dungeon cases. The chip cell table and the gacha are tested inside `content::dem` /
//! `content::iris`.

use chrono::NaiveDateTime;
use lumeris_db::event::DefWar;
use lumeris_db::global::PcRace;
use lumeris_db::item::ContainerType;
use lumeris_map_core::content::enshu::{self, Match, Mode};
use lumeris_map_core::content::knight_army::{self, Faction};
use lumeris_map_core::content::{daily_dungeon, defwar, odwar};
use lumeris_map_core::packets::content as pk;
use lumeris_map_core::SessionId;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, hex, op};

const CHIP_SKILL: u32 = 9901;

/// The fixture plus one skill chip (chip id 1, kind 20, skill `CHIP_SKILL`), installed before any `TestWorld`.
fn tw() -> TestWorld {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let mut gd = lumeris_map_core::testkit::fixture();
        let (models, _) = lumeris_db::econ::demic::parse_models("model,7\n101\n");
        let row = format!("1,100,n,20,0,0,0,7,1,0,-1,0,0,0,0,0,0,0,0,0,{CHIP_SKILL},0,0,x,\n");
        gd.econ.chips = lumeris_db::econ::demic::parse_chips(&row, &models).0;
        gd.econ.chip_models = models;
        lumeris_db::data::install(gd);
    });
    TestWorld::new()
}

/// A PC on the fixture map with the login burst of `add_pc` drained.
fn add(t: &mut TestWorld) -> (SessionId, ActorKey) {
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    (sid, k)
}

fn at(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").expect("date")
}

// ---- packet vectors ----

#[test]
fn dem_vectors() {
    assert_eq!(pk::dem_cost_limit(5, 10), hex("1E 5A 00 05 00 0A"));
    assert_eq!(pk::dem_cost_limit_update(pk::CL_NOT_ENOUGH_EP, 5, 10, 3), hex("1E 5D FE 00 05 00 0A 00 03"));
    assert_eq!(pk::dem_demic_header(20, false, false), hex("1E 46 00 14 00 00 01 C0 00 D0 00 00"));
    assert_eq!(pk::dem_demic_header(20, true, true), hex("1E 46 00 14 01 01 01 C0 00 D0 00 00"));
    assert_eq!(pk::dem_demic_initialized(0, pk::DEMIC_OK, 255, 12), hex("1E 4D 00 00 00 0D"));
    assert_eq!(pk::dem_demic_confirm_result(1, pk::DEMIC_OK), hex("1E 4F 01 00"));
    assert_eq!(pk::dem_form_change(1), hex("1E 7E 01"));
    assert_eq!(pk::dem_chip_shop_category(&[(1, "Ab"), (2, "C")]), hex("06 36 02 00 00 00 01 00 00 00 02 02 02 41 62 01 43"));
    assert_eq!(pk::dem_chip_shop_header(3), hex("06 39 00 00 00 03"));
    assert_eq!(
        pk::dem_chip_shop_data(100, 50, 20000001, "AB"),
        hex("06 3A 00 00 00 64 00 00 00 32 01 31 2D 01 03 41 42 00")
    );
    assert_eq!(pk::dem_chip_shop_data(1, 2, 3, ""), hex("06 3A 00 00 00 01 00 00 00 02 00 00 00 03 01 00"));
}

#[test]
fn iris_vectors() {
    assert_eq!(pk::iris_add_slot_item_list(&[1, 5]), hex("13 E2 02 00 00 00 01 00 00 00 05 00 00 00 00 01 00 64 00"));
    assert_eq!(pk::iris_add_slot_result(pk::ADD_SLOT_OK), hex("13 E4 01 00 64"));
    assert_eq!(pk::iris_add_slot_result(pk::ADD_SLOT_NOT_ENOUGH_GOLD), hex("13 E4 FF 00 64"));
    assert_eq!(pk::iris_card_assemble_list(&[]), hex("14 0A 00 00 00 00 00 01 00 64 00"));
    assert_eq!(pk::iris_card_assemble_result(0xFD), hex("14 0C FD 00 64"));
    assert_eq!(pk::iris_card_open_result(0), hex("1D B1 00 00 00 00"));
    assert_eq!(pk::iris_card_insert_result(-3), hex("1D B7 FF FF FF FD"));
    assert_eq!(pk::iris_card_remove_result(-2), hex("1D BC FF FF FF FE"));
    assert_eq!(pk::iris_card_lock_result(), hex("1D CA 00 00 00 00"));
    assert_eq!(pk::iris_card_unlock_result(1), hex("1D CC 00 01 00 00"));
    assert_eq!(pk::iris_gacha_ui_open(), hex("1D D8 00 00 00 00 00 00 00 00 00 00 00 00 00 00"));
    assert_eq!(
        pk::iris_gacha_result(&[0x999999, 0x99999A]),
        hex("1D DA 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 99 99 99 00 99 99 9A")
    );
    assert_eq!(pk::item_iris_card_info(16, 2, &[0xA00001]), hex("09 D5 00 00 00 10 02 00 A0 00 01 00 00 00 00 00 02"));
    let empty = pk::Ability::default();
    let mut deck = hex("1D C5 00 00 00 00 00 00 00 07");
    deck.extend([0; 14]);
    deck.push(7);
    deck.resize(68, 0);
    assert_eq!(pk::iris_card_item_ability(pk::ABILITY_DECK, &empty), deck);
    let max = pk::Ability {
        vectors: vec![5],
        vector_values: vec![10],
        vector_levels: vec![2],
        release_abilities: vec![3],
        ability_values: vec![7],
        elements_attack: [0, 5, 0, 0, 0, 0, 0],
        elements_defence: [0; 7],
    };
    let mut want = hex(
        "1D C5 02 01 00 00 00 05 01 00 0A 01 02 01 00 00 00 03 01 00 00 00 07 00 07 00 00 00 05 00 00 00 00 00 00 00 00 \
         00 00 07",
    );
    want.resize(83, 0);
    assert_eq!(pk::iris_card_item_ability(pk::ABILITY_MAX, &max), want);
}

#[test]
fn dual_job_vectors() {
    let mut lv = [0u8; 12];
    lv[2] = 5;
    let serial = "0C 00 01 00 02 00 03 00 04 00 05 00 06 00 07 00 08 00 09 00 0A 00 0B 00 0C 0C 00 00 05 00 00 00 00 00 00 00 00 00";
    assert_eq!(pk::dualjob_info_send(&lv), hex(&format!("22 D4 {serial} 00")));
    assert_eq!(pk::dualjob_set_dualjob_info(true, 0), hex("22 D1 00 00"));
    let mut skill = hex("22 D2 02 0C 80 0C 81 02 01 03");
    skill.resize(36, 0);
    assert_eq!(pk::dualjob_skill_send(&[(3200, 1), (3201, 3)]), skill);
    let mut open = hex(&format!("22 CE 01 {serial} 00 03 01 0C 80"));
    open.resize(87, 0);
    assert_eq!(pk::dualjob_window_open(true, &lv, 3, &[3200]), open);
}

#[test]
fn enshu_odwar_defwar_vectors() {
    let mut idle = hex("22 F6");
    idle.resize(36, 0);
    assert_eq!(pk::enshu_status(0, 0, 0, None), idle);
    let b = |faction, score, members| pk::EnshuBlock { faction, score, members };
    assert_eq!(
        pk::enshu_status(3, 1, 1700, Some(&[b(1, 250, 2), b(2, 100, 1), b(4, 0, 0), b(8, 0, 0)])),
        hex("22 F6 03 01 00 00 06 A4 01 00 00 00 FA 00 02 02 00 00 00 64 00 01 04 00 00 00 00 00 00 08 00 00 00 00 00 00")
    );
    assert_eq!(pk::odwar_result(true, 120, 120, 200), hex("1B 85 01 01 00 00 00 78 00 00 00 78 00 00 00 C8"));
    let d = DefWar { id: 0x1234, number: 2, result1: 1, result2: 3, ..Default::default() };
    assert_eq!(
        pk::defwar_info(std::slice::from_ref(&d)),
        hex("1B D0 01 02 01 00 00 12 34 01 01 01 03 01 00 01 00 00 00 00 01 00 00 00 00 01 00 00 00 00 00")
    );
    assert_eq!(pk::defwar_info(&[]), hex("1B D0 00 00 00 00 00 00 00 00 00 00 00 00 00 00"));
    assert_eq!(pk::defwar_set(12000000, &d), hex("1B D1 02 00 00 12 34 01 03 00 00 B7 1B 00"));
    assert_eq!(pk::defwar_state(12000000, 50), hex("1B CA 00 B7 1B 00 00 00 00 32"));
    assert_eq!(pk::defwar_states(&[(12000000, 50)]), hex("1B CB 01 01 00 B7 1B 00 01 32 01 01"));
    assert_eq!(pk::defwar_result(3, 1, 1000, 500, 20, 0), hex("1B C6 03 01 00 00 03 E8 00 00 01 F4 00 00 00 14 00"));
    assert_eq!(
        pk::npc_set_event_area(10000315, 6, 7, 6, 7, 0),
        hex("0C 80 00 98 97 BB 00 00 00 06 00 00 00 07 00 00 00 06 00 00 00 07 00 00 00 00 00")
    );
    assert_eq!(
        pk::npc_set_event_area(0xF100_0000, 6, 127, 6, 127, 9005),
        hex("0C 80 F1 00 00 00 00 00 00 06 00 00 00 7F 00 00 00 06 00 00 00 7F 00 00 23 2D 00")
    );
}

// ---- behavioural tests ----

/// Short packets are dropped without a reply or state change.
#[test]
fn short_packets_dropped() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    t.w.pc_mut(k).expect("pc").race = PcRace::Dem;
    t.w.pc_mut(k).expect("pc").ep = 7;
    t.w.sessions.get_mut(&sid).expect("s").content.dem_cl_buy = true;
    let _ = t.packet(sid, &hex("1E 5C 00"));
    assert!(t.sent(sid).is_empty());
    assert_eq!(t.w.pc(k).expect("pc").ep, 7);
    t.w.sessions.get_mut(&sid).expect("s").content.change_dual_job = true;
    t.packet(sid, &hex("22 D0 01 2C 00")).expect("ok");
    assert!(t.sent(sid).is_empty());
    assert_eq!(t.w.pc(k).expect("pc").dual_job_id, 0);
}

/// The cost-limit buy with a negative EP fails; too little EP answers not-enough-ep.
#[test]
fn cost_limit_buy() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    t.w.pc_mut(k).expect("pc").race = PcRace::Dem;
    t.w.pc_mut(k).expect("pc").ep = 3;
    t.w.sessions.get_mut(&sid).expect("s").content.dem_cl_buy = true;
    t.packet(sid, &hex("1E 5C FF FB")).expect("ok");
    let s = t.sent(sid);
    assert_eq!(s.len(), 1);
    assert_eq!(&s[0][..3], &[0x1E, 0x5D, 0xFF]);
    assert_eq!(t.w.pc(k).expect("pc").ep, 3);
    t.packet(sid, &hex("1E 5C 00 05")).expect("ok");
    let s = t.sent(sid);
    assert_eq!(&s[0][..3], &[0x1E, 0x5D, 0xFE]);
    assert_eq!(t.w.pc(k).expect("pc").ep, 3);
}

/// The chip buy sends the EXP packet once per entry, even for an item not in the chip shop.
#[test]
fn chip_buy_unknown_item_sends_exp() {
    let mut t = tw();
    let (sid, _) = add(&mut t);
    t.w.sessions.get_mut(&sid).expect("s").content.chip_shop = true;
    t.packet(sid, &hex("06 3C 02 00 00 00 01 00 00 00 02 02 00 00 00 01 00 00 00 01")).expect("ok");
    let ops = t.ops(sid);
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0], ops[1]);
}

/// Strict `>` on both EXP pools (intentional: owning exactly the cost is not enough); the full cost is deducted and
/// the chip is added.
#[test]
fn chip_buy_strict_cexp() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    t.w.sessions.get_mut(&sid).expect("s").content.chip_shop = true;
    let buy = |n: u32| {
        let mut p = hex("06 3C 01");
        p.extend(lumeris_map_core::testkit::FIXTURE_CHIP.to_be_bytes());
        p.push(1); // the count array's own u8 length (the counts are read from offset 4 + 4n)
        p.extend(n.to_be_bytes());
        p
    };
    // the fixture has no item table, so the chip arrives as the dummy item: count every bag stack
    let chips = |t: &TestWorld| {
        let inv = &t.w.pc(k).expect("pc").inventory;
        inv.bags_in_slot_order().flat_map(|(_, b)| b).map(|i| u32::from(i.stack)).sum::<u32>()
    };
    {
        let pc = t.w.pc_mut(k).expect("pc");
        (pc.cexp, pc.jexp) = (200, 100);
    }
    // 2 chips cost exactly 200/100: refused, EXP kept
    t.packet(sid, &buy(2)).expect("ok");
    assert_eq!(t.w.pc(k).map(|p| (p.cexp, p.jexp)).expect("pc"), (200, 100));
    assert_eq!(chips(&t), 0);
    t.packet(sid, &buy(1)).expect("ok");
    assert_eq!(t.w.pc(k).map(|p| (p.cexp, p.jexp)).expect("pc"), (100, 50));
    assert_eq!(chips(&t), 1);
    // security: an absurd count is skipped and its cost never wraps
    t.packet(sid, &buy(u32::MAX)).expect("ok");
    assert_eq!(t.w.pc(k).map(|p| (p.cexp, p.jexp)).expect("pc"), (100, 50));
    assert_eq!(chips(&t), 1);
}

/// security: the chip shop lists and sells only categories with `possible_lv` up to the PC level.
#[test]
fn chip_shop_respects_category_level() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    t.w.sessions.get_mut(&sid).expect("s").content.chip_shop = true;
    {
        let pc = t.w.pc_mut(k).expect("pc");
        (pc.cexp, pc.jexp) = (1000, 1000);
    }
    t.packet(sid, &hex("06 38 00 00 00 02")).expect("ok");
    assert!(t.sent(sid).is_empty());
    t.packet(sid, &hex("06 38 00 00 00 01")).expect("ok");
    assert_eq!(t.sent(sid).first(), Some(&pk::dem_chip_shop_header(1)));
    let mut p = hex("06 3C 01");
    p.extend(lumeris_map_core::testkit::FIXTURE_CHIP_HIGH.to_be_bytes());
    p.push(1);
    p.extend(1u32.to_be_bytes());
    t.packet(sid, &p).expect("ok");
    assert_eq!(t.w.pc(k).map(|p| (p.cexp, p.jexp)).expect("pc"), (1000, 1000));
}

/// security: the add-slot confirm drills only an item the add-slot list offers; a material crystal (or any
/// non-equipment) is refused before gold or material is taken.
#[test]
fn iris_add_slot_needs_listed_equipment() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let crystal = {
        let pc = t.w.pc_mut(k).expect("pc");
        pc.set_gold(10_000);
        let mut it = lumeris_db::data::gd().items.items.new_item(10073000, true);
        it.id = 10073000;
        it.stack = 2;
        pc.inventory.add_item(ContainerType::Body, it, &lumeris_db::data::gd().items.items).expect("add").slot
    };
    t.w.sessions.get_mut(&sid).expect("s").content.iris_add_slot = true;
    t.sent(sid);
    let mut p = hex("13 E3");
    for v in [crystal, 10073000, 0, 0] {
        p.extend(v.to_be_bytes());
    }
    t.packet(sid, &p).expect("ok");
    assert!(t.sent(sid).contains(&pk::iris_add_slot_result(pk::ADD_SLOT_NO_ITEM)));
    let pc = t.w.pc(k).expect("pc");
    assert_eq!((pc.gold(), pc.inventory.get_item(crystal).map(|i| (i.stack, i.current_slot))), (10_000, Some((2, 0))));
}

/// The Iris card remove with card slot -1 answers FAILED and changes nothing; slot 0 sends OK first.
#[test]
fn iris_remove() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let slot = {
        let pc = t.w.pc_mut(k).expect("pc");
        let mut it = lumeris_db::data::gd().items.items.new_item(50000001, true);
        it.current_slot = 2;
        it.cards = vec![0xA00001];
        pc.inventory.add_item(ContainerType::Body, it, &lumeris_db::data::gd().items.items).expect("add").slot
    };
    t.w.sessions.get_mut(&sid).expect("s").content.iris_card_item = slot;
    t.packet(sid, &hex("1D BB FF FF 00")).expect("ok");
    assert_eq!(t.sent(sid), vec![hex("1D BC FF FF FF FE")]);
    assert_eq!(t.w.pc(k).expect("pc").inventory.get_item(slot).expect("item").cards, vec![0xA00001]);
    t.packet(sid, &hex("1D BB 00 00 00")).expect("ok");
    // The removed card comes back through item::add_item (item-add, CAP, message, CAP).
    t.expect_ops(sid, &[0x1DBC, 0x09D4, 0x0230, 0x03E9, 0x0230, 0x09D5, 0x1DC5, 0x1DC5, 0x1DC5]);
    assert!(t.w.pc(k).expect("pc").inventory.get_item(slot).expect("item").cards.is_empty());
}

/// Without item 16003400 the unlock answers 1 and the item stays locked.
#[test]
fn iris_unlock_needs_item() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let slot = {
        let pc = t.w.pc_mut(k).expect("pc");
        let mut it = lumeris_db::data::gd().items.items.new_item(50000002, true);
        it.locked = true;
        pc.inventory.add_item(ContainerType::Body, it, &lumeris_db::data::gd().items.items).expect("add").slot
    };
    t.w.sessions.get_mut(&sid).expect("s").content.iris_card_item = slot;
    t.packet(sid, &hex("1D CB")).expect("ok");
    assert_eq!(t.sent(sid), vec![hex("1D CC 00 01 00 00")]);
    assert!(t.w.pc(k).expect("pc").inventory.get_item(slot).expect("item").locked);
}

/// The dual-job confirm is ignored without the window flag.
#[test]
fn dual_job_confirm_needs_window() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    t.packet(sid, &hex("22 D0 00 03 00")).expect("ok");
    assert!(t.sent(sid).is_empty());
    assert_eq!(t.w.pc(k).expect("pc").dual_job_id, 0);
}

/// Enshu join without an order answers the idle status.
#[test]
fn enshu_join_without_faction() {
    let mut t = tw();
    let (sid, _) = add(&mut t);
    t.packet(sid, &hex("22 F5 01")).expect("ok");
    let s: Vec<_> = t.sent(sid).into_iter().filter(|p| op(p) == 0x22F6).collect();
    let mut idle = hex("22 F6");
    idle.resize(36, 0);
    assert_eq!(s, vec![idle]);
}

/// security: at the drill start a dead PC is not taken (otherwise it stays marked in the match after its warp
/// fails).
#[test]
fn enshu_start_skips_dead_pc() {
    let mut t = tw();
    let (_, a) = add(&mut t);
    let (_, b) = add(&mut t);
    let (_, c) = add(&mut t);
    for (k, bit) in [(a, 0x80), (b, 0x2000), (c, 0x2000)] {
        let pc = t.w.pc_mut(k).expect("pc");
        pc.c_mask.set_value("Knights", bit, true);
        pc.hp = 100;
    }
    t.w.pc_mut(c).expect("pc").hp = 0;
    let s = enshu::Schedule { day: 5, hour: 12, minute: 0, template_map: FIXTURE_MAP, mode: "General".into(), world: false };
    t.w.content.enshu.config.schedules = vec![s];
    t.w.content.enshu.queues.insert(FIXTURE_MAP, vec![a, b, c]);
    // 2026-12-04 is a Friday (day 5)
    t.step(|w| enshu::poll_schedules(w, at("2026-12-04 12:00:00")));
    let m = |t: &TestWorld, k| t.w.pc(k).expect("pc").t_int[enshu::K_MATCH];
    assert!(m(&t, a) != 0 && m(&t, b) != 0, "the drill started");
    assert_eq!(m(&t, c), 0);
}

/// Enshu match end: EXP, the min score and the rank-1 CP.
#[test]
fn enshu_end_match() {
    assert_eq!(enshu::end_exp(Mode::General, 250, 10), 135);
    assert_eq!(enshu::end_exp(Mode::General, 99, 0), 0);
    let mut t = tw();
    let (_, k) = add(&mut t);
    let mut m = Match { instance_map: FIXTURE_MAP, running: true, ..Default::default() };
    m.faction.push((k.id, Faction::East));
    m.score.push((k.id, 250));
    t.w.content.enshu.matches.insert(FIXTURE_MAP, m);
    t.w.pc_mut(k).expect("pc").t_int[enshu::K_MATCH] = FIXTURE_MAP as i32;
    t.step(|w| enshu::end_match(w, FIXTURE_MAP, at("2026-12-04 12:00:00")));
    let pc = t.w.pc(k).expect("pc");
    assert_eq!(pc.cp(), 100);
    assert_eq!(pc.t_int[enshu::K_MATCH], 0);
    assert!(t.w.content.enshu.matches.is_empty());
    assert_eq!(knight_army::season_points(&t.w, Faction::East, 2026, 12), 250);
}

/// Same-faction damage is 0 in a running match; other factions score.
#[test]
fn enshu_damage_policy() {
    let mut t = tw();
    let (_, a) = add(&mut t);
    let (_, b) = add(&mut t);
    let (_, c) = add(&mut t);
    let mut m = Match { instance_map: FIXTURE_MAP, running: true, mode: Mode::Leader, ..Default::default() };
    m.faction.extend([(a.id, Faction::East), (b.id, Faction::East), (c.id, Faction::West)]);
    t.w.content.enshu.matches.insert(FIXTURE_MAP, m);
    for k in [a, b, c] {
        t.w.pc_mut(k).expect("pc").t_int[enshu::K_MATCH] = FIXTURE_MAP as i32;
    }
    assert_eq!(enshu::adjust_damage(&mut t.w, a.id, b.id, 900), 0);
    assert_eq!(enshu::adjust_damage(&mut t.w, a.id, c.id, 900), 500);
    assert!(!enshu::is_valid_target(&t.w, a.id, b.id) && enshu::is_valid_target(&t.w, a.id, c.id));
    assert_eq!(t.w.content.enshu.matches[&FIXTURE_MAP].score, vec![(a.id, 5)]);
}

/// ODWar result arithmetic.
#[test]
fn odwar_result_points() {
    assert_eq!(odwar::result_points(5000, 5, true), (4500, 2700));
    assert_eq!(odwar::result_points(5000, 50, false), (2250, 1350));
    assert_eq!(odwar::result_points(10, 50, true), (200, 120));
}

/// The ODWar end sends both event areas to every online PC of the map.
#[test]
fn odwar_end_event_areas() {
    let mut t = tw();
    let (sid, _) = add(&mut t);
    t.step(|w| odwar::end(w, FIXTURE_MAP, true));
    let areas: Vec<_> = t.sent(sid).into_iter().filter(|p| op(p) == 0x0C80).collect();
    assert_eq!(areas.len(), 2);
    assert_eq!(areas[1], pk::npc_set_event_area(0xF100_0001, 245, 127, 245, 127, 9005));
}

/// DefWar: SET only to PCs with the DefWar display on, a missing war is a no-op, the list round-trips through its var.
#[test]
fn defwar_set_and_persist() {
    let mut t = tw();
    let (show, k) = add(&mut t);
    let (hide, _) = add(&mut t);
    t.w.pc_mut(k).expect("pc").t_int["DefWarShow"] = 1;
    t.step(|w| {
        defwar::add(w, FIXTURE_MAP, DefWar { id: 7, ..Default::default() });
        defwar::set(w, FIXTURE_MAP, 99, 1, 1, 1);
        defwar::set(w, FIXTURE_MAP, 7, 2, 1, 3);
    });
    assert_eq!(t.ops(show), vec![0x1BD1]);
    assert!(t.sent(hide).is_empty());
    let s = t.w.server_vars.strs["defwarlist"].clone();
    let back = defwar::decode(&s);
    assert_eq!(back[&FIXTURE_MAP][0].number, 2);
    assert_eq!(defwar::encode(&back), s);
}

/// Knight Army: the monthly champion gets that month's one bonus.
#[test]
fn knight_army_bonus() {
    let mut t = tw();
    let (_, k) = add(&mut t);
    let now = at("2026-12-01 01:00:00");
    knight_army::add_season_points(&mut t.w, Faction::East, 100, at("2026-11-20 00:00:00"));
    knight_army::add_season_points(&mut t.w, Faction::West, 50, at("2026-11-20 00:00:00"));
    knight_army::monthly_rollover(&mut t.w, now);
    assert_eq!(knight_army::current_champion(&t.w), Faction::East);
    t.w.pc_mut(k).expect("pc").c_mask.set_value("Knights", 0x80, true);
    let pc = t.w.pc(k).expect("pc").clone();
    let want = match knight_army::month_bonus(2026, 12) {
        knight_army::ArmyBonus::Exp => (1.05, 1.0, 1.0),
        knight_army::ArmyBonus::Quest => (1.0, 1.5, 1.0),
        knight_army::ArmyBonus::Trust => (1.0, 1.0, 1.5),
    };
    assert_eq!(knight_army::army_bonus(&t.w, &pc, now), want);
    assert_eq!(knight_army::army_bonus(&t.w, &pc, at("2027-01-01 00:00:00")), (1.0, 1.0, 1.0));
    // every kind comes up over a year of months
    let kinds: std::collections::HashSet<_> =
        (1..=12).map(|m| format!("{:?}", knight_army::month_bonus(2027, m))).collect();
    assert_eq!(kinds.len(), 3);
}

// ---- daily dungeon ----

#[test]
fn daily_dungeon_info_golden() {
    assert_eq!(pk::daily_dungeon_info(3600, &[0, 1, 2]), hex("1F 77 00 00 0E 10 03 00 01 02"));
    assert_eq!(daily_dungeon::seconds_until_reset(at("2026-12-04 04:00:00")), 3600);
}

#[test]
fn daily_dungeon_open() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    if daily_dungeon::is_lockout_window(chrono::Local::now().naive_local()) {
        return;
    }
    t.packet(sid, &hex("1F 76")).expect("ok");
    let s = t.sent(sid);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].len(), 10);
    assert_eq!(&s[0][..2], &[0x1F, 0x77]);
    assert_eq!(&s[0][6..], &[3, 0, 1, 2]);
    // in a party: no 0x1F77 (the chat code sends the message)
    t.w.pc_mut(k).expect("pc").party_id = Some(lumeris_db::ids::PartyId(1));
    t.packet(sid, &hex("1F 76")).expect("ok");
    assert!(t.ops(sid).iter().all(|&o| o != 0x1F77));
}

#[test]
fn daily_dungeon_join() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    t.packet(sid, &hex("1F 78 03")).expect("ok");
    assert!(t.sent(sid).is_empty());
    let pc = t.w.pc_mut(k).expect("pc");
    pc.race = PcRace::Dem;
    pc.set_quest_remaining(4);
    t.packet(sid, &hex("1F 78 00")).expect("ok");
    assert_eq!(t.w.pc(k).expect("pc").quest_remaining(), 4);
    assert_eq!(t.w.pc(k).expect("pc").dungeon_id, 0);
}

#[test]
#[ignore = "daily dungeon creation (`create_daily`) is not implemented yet; every join ends at check i until then"]
fn daily_dungeon_messages() {}

/// Security: client stat values at the u16 limits must not panic the trial calculation, and the PC is restored.
#[test]
fn dem_stats_pre_calc_extremes() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let before = t.w.pc(k).map(|p| (p.str, p.max_hp)).expect("pc");
    t.packet(sid, &hex("1E 50 00 00 00 FF FF FF FF FF FF FF FF FF FF FF FF")).expect("ok");
    let sent = t.sent(sid);
    assert!(sent.iter().any(|p| op(p) == 0x1E51) && sent.iter().any(|p| op(p) == 0x0259));
    assert_eq!(t.w.pc(k).map(|p| (p.str, p.max_hp)).expect("pc"), before);
}

/// security: a confirm from a view-only dual-job window (opened without change rights) changes nothing; only a change
/// window arms the confirm.
#[test]
fn dual_job_confirm_needs_change_window() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let can = |t: &TestWorld| t.w.sessions.get(&sid).map(|s| (s.content.change_dual_job, s.content.dual_job_can_change));
    t.step(|w| lumeris_map_core::content::dual_job::open_window(w, sid, false));
    assert_eq!(can(&t), Some((true, false)));
    t.sent(sid);
    t.packet(sid, &hex("22 D0 00 01 00")).expect("ok");
    assert!(t.sent(sid).is_empty());
    assert_eq!(t.w.pc(k).expect("pc").dual_job_id, 0);
    t.step(|w| lumeris_map_core::content::dual_job::open_window(w, sid, true));
    assert_eq!(can(&t), Some((true, true)));
}

/// `grant_rewards` writes the day record even when the PC has no client, so the day is used up.
#[test]
fn daily_dungeon_reward_records_without_client() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    t.w.sessions.remove(&sid);
    t.w.actor_rt_mut(k).expect("rt").handler = lumeris_map_core::world::HandlerKind::Pc(None);
    let g = t.w.pc(k).expect("pc").gold();
    t.step(|w| daily_dungeon::grant_rewards(w, k, daily_dungeon::DailyDungeonType::Gold, false));
    let p = t.w.pc(k).expect("pc");
    assert_eq!(p.gold(), g + daily_dungeon::GOLD_REWARD);
    assert!(daily_dungeon::has_cleared_today(p, chrono::Local::now().naive_local()));
}

/// security: no card leaves an item while a player trade is open (otherwise the offered item goes over bare).
#[test]
fn iris_remove_refused_while_trading() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let slot = {
        let pc = t.w.pc_mut(k).expect("pc");
        let mut it = lumeris_db::data::gd().items.items.new_item(50000001, true);
        it.current_slot = 2;
        it.cards = vec![0xA00001];
        pc.inventory.add_item(ContainerType::Body, it, &lumeris_db::data::gd().items.items).expect("add").slot
    };
    let s = t.w.sessions.get_mut(&sid).expect("s");
    s.content.iris_card_item = slot;
    s.social.trade.trading = true;
    t.packet(sid, &hex("1D BB 00 00 00")).expect("ok");
    assert_eq!(t.sent(sid), vec![hex("1D BC FF FF FF FE")]);
    assert_eq!(t.w.pc(k).expect("pc").inventory.get_item(slot).expect("item").cards, vec![0xA00001]);
}

/// security: a stack-0 equipment dummy (a copy of the worn item, cards included) cannot hand out cards.
#[test]
fn iris_remove_refused_on_dummy() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let slot = {
        let pc = t.w.pc_mut(k).expect("pc");
        let mut it = lumeris_db::data::gd().items.items.new_item(50000001, true);
        it.current_slot = 2;
        it.cards = vec![0xA00001];
        it.stack = 0;
        pc.inventory.add_item(ContainerType::LeftHand, it, &lumeris_db::data::gd().items.items).expect("add").slot
    };
    t.packet(sid, &hex(&format!("1D B0 {slot:08X}"))).expect("ok");
    t.w.sessions.get_mut(&sid).expect("s").content.iris_card_item = slot;
    t.packet(sid, &hex("1D BB 00 00 00")).expect("ok");
    assert_eq!(t.w.pc(k).expect("pc").inventory.get_item(slot).expect("item").cards, vec![0xA00001]);
}

/// security: in a Dominion map the chip cells are checked against the Dominion CL, not the normal one.
#[test]
fn demic_dominion_panel_uses_dominion_cl() {
    use lumeris_map_core::content::dem;
    tw();
    let mut pc = lumeris_db::actor::ActorPc::new();
    (pc.cl, pc.dominion_cl) = (81, 0);
    dem::ensure_pages(&mut pc, true);
    dem::ensure_pages(&mut pc, false);
    let data = lumeris_db::data::gd().econ.chips.by_chip_id(1).expect("chip");
    let chip = lumeris_db::item::PlacedChip { chip_id: 1, x: 7, y: 7 };
    assert!(dem::insert_chip(&mut pc, 0, chip, data, false), "normal CL 81 opens the cell");
    assert!(!dem::insert_chip(&mut pc, 0, chip, data, true));
}

/// security: initializing a page takes the chip-only skills of its chips away, including the level of a chip placed
/// next to an engage task, while returning the chip.
#[test]
fn demic_initialize_removes_chip_skill() {
    use lumeris_db::skill::{Skill, SkillData};
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let pc = t.w.pc_mut(k).expect("pc");
    pc.ep = 5;
    lumeris_map_core::content::dem::ensure_pages(pc, false);
    pc.inventory.demic_mut()[0].1.chips.push(lumeris_db::item::PlacedChip { chip_id: 1, x: 4, y: 4 });
    let data = std::sync::Arc::new(SkillData { id: CHIP_SKILL, ..Default::default() });
    pc.skills.insert(CHIP_SKILL, Skill { data, level: 2, no_save: true, ..Default::default() });
    t.w.sessions.get_mut(&sid).expect("s").content.demic = true;
    t.packet(sid, &hex("1E 4C 00")).expect("ok");
    let pc = t.w.pc(k).expect("pc");
    assert!(pc.inventory.demic()[0].1.chips.is_empty());
    assert!(!pc.skills.contains_key(&CHIP_SKILL));
}

/// `add_cl` refuses a non-DEM, levels a DEM up by the EP rule and clamps the CL at the max.
#[test]
fn add_cl_clamp_and_level_up() {
    use lumeris_map_core::content::dem::{MAX_CL, add_cl};
    let mut t = tw();
    let (_, k) = add(&mut t);
    assert_eq!(add_cl(&mut t.w, k, 4), 0);
    let p = t.w.pc_mut(k).expect("pc");
    p.race = PcRace::Dem;
    p.cl = 125;
    p.set_level(30);
    assert_eq!(add_cl(&mut t.w, k, 4), 4);
    assert_eq!(t.w.pc(k).expect("pc").cl, 129);
    assert_eq!(t.w.pc(k).expect("pc").level(), 31);
    t.w.pc_mut(k).expect("pc").cl = MAX_CL - 1;
    assert_eq!(add_cl(&mut t.w, k, 5), 1);
    assert_eq!(t.w.pc(k).expect("pc").cl, MAX_CL);
    assert_eq!(t.w.pc(k).expect("pc").level(), 110);
    assert_eq!(add_cl(&mut t.w, k, 1), 0);
}

/// A running DEMIC customise window makes a page reset free, even with 0 EP; without it the reset is refused.
#[test]
fn demic_initialize_free_while_customise_runs() {
    use lumeris_map_core::timed::boost;
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let pc = t.w.pc_mut(k).expect("pc");
    pc.ep = 0;
    lumeris_map_core::content::dem::ensure_pages(pc, false);
    pc.inventory.demic_mut()[0].1.chips.push(lumeris_db::item::PlacedChip { chip_id: 1, x: 4, y: 4 });
    t.w.sessions.get_mut(&sid).expect("s").content.demic = true;
    t.packet(sid, &hex("1E 4C 00")).expect("ok");
    assert_eq!(t.w.pc(k).expect("pc").inventory.demic()[0].1.chips.len(), 1, "0 EP: refused");
    boost::give_demic_free(&mut t.w, k, 16006431, 60, chrono::Local::now().naive_local());
    t.packet(sid, &hex("1E 4C 00")).expect("ok");
    let pc = t.w.pc(k).expect("pc");
    assert!(pc.inventory.demic()[0].1.chips.is_empty());
    assert_eq!(pc.ep, 0);
}

/// Cost Limit Addition alpha: page 6 is a full grid at CL 0 while open, and its chips (with their chip skill) come
/// off once the window has ended.
#[test]
fn demic_alpha_page_opens_and_returns_chips() {
    use lumeris_map_core::content::dem;
    use lumeris_map_core::timed::boost;
    let mut t = tw();
    let (_, k) = add(&mut t);
    let now = chrono::Local::now().naive_local();
    let pc = t.w.pc_mut(k).expect("pc");
    (pc.race, pc.cl) = (PcRace::Dem, 0);
    let data = lumeris_db::data::gd().econ.chips.by_chip_id(1).expect("chip");
    let chip = lumeris_db::item::PlacedChip { chip_id: 1, x: 7, y: 7 };
    dem::ensure_pages(pc, false);
    assert!(!dem::insert_chip(pc, dem::ALPHA_PAGE, chip, data, false), "closed: no page");
    boost::give_cost_limit(&mut t.w, k, 16006100, false, 60, now);
    let pc = t.w.pc_mut(k).expect("pc");
    dem::ensure_pages(pc, false);
    assert!(dem::insert_chip(pc, dem::ALPHA_PAGE, chip, data, false), "open: every cell");
    assert!(!dem::insert_chip(pc, dem::BETA_PAGE, chip, data, false), "beta stays closed");
    let skill = std::sync::Arc::new(lumeris_db::skill::SkillData { id: CHIP_SKILL, ..Default::default() });
    let s = lumeris_db::skill::Skill { data: skill, level: 1, no_save: true, ..Default::default() };
    t.w.pc_mut(k).expect("pc").skills.insert(CHIP_SKILL, s);
    dem::return_expired_pages(&mut t.w, k, now + chrono::TimeDelta::minutes(59));
    assert!(t.w.pc(k).expect("pc").skills.contains_key(&CHIP_SKILL), "still open: nothing returned");
    dem::return_expired_pages(&mut t.w, k, now + chrono::TimeDelta::minutes(61));
    let page = t.w.pc(k).expect("pc").inventory.demic().iter().find(|(p, _)| *p == dem::ALPHA_PAGE).expect("page").1.chips.len();
    assert_eq!(page, 0);
    assert!(!t.w.pc(k).expect("pc").skills.contains_key(&CHIP_SKILL), "the chip skill went with the chip");
}
