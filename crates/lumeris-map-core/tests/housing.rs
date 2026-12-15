//! Housing tests: packet vectors of FF, FG, harvest box; FF/FG handlers, farm harvest, fictitious actors and the FG
//! instance entry with an offline creator.

use std::sync::Once;

use chrono::{Duration, NaiveDate, NaiveDateTime};
use lumeris_db::actor::{Actor, ActorFurniture};
use lumeris_db::data::{gd, install};
use lumeris_db::econ::farm::{CropPlot, parse_farm};
use lumeris_db::econ::garden::{FfGarden, FGarden};
use lumeris_db::ids::{ActorKey, RingId};
use lumeris_db::item::{ContainerType, WarehousePlace};
use lumeris_db::map::MapInfo;
use lumeris_map_core::db_writer::{DbJob, DbQueue};
use lumeris_map_core::housing::{self, FfState, GARDEN, ROOM};
use lumeris_map_core::packets::housing as pk;
use lumeris_map_core::packets::pc::{FfInfo, ff_enter, ring_ff};
use lumeris_map_core::packets::world::fg::{self, FurnitureView};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, hex, op};
use lumeris_map_core::world::instance::{InstanceCreator, create_map_instance, load_maps};
use lumeris_map_core::world::visibility::send_visible_actors_to_actor;
use lumeris_map_core::{HErr, SessionId};

const CHAIR: u32 = 31_000_000;
const CASTLE: u32 = 30_250_000;
const FARM_UNIT: u32 = 30_260_000;
const SEED: u32 = 40_000_000;
const PRODUCT_A: u32 = 10_000_000;
const PRODUCT_B: u32 = 10_000_001;
const RING: RingId = RingId(42);
const HOUSE: u32 = 30_000_000;
const SAIL: u32 = 30_000_001;

/// Fixture data: the fixture map, the FF/FG templates, a chair (furniture.csv), a castle item, a seed whose
/// category has products [A, B].
fn data() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut gd = lumeris_map_core::testkit::fixture();
        for id in [90_001_000, 91_000_000, 70_000_000, 75_000_000] {
            let info = MapInfo { id, width: 64, height: 64, walkable: vec![2; 64 * 64].into(), ..Default::default() };
            gd.maps.maps.insert(id, info);
        }
        let item = |id: u32, ty: &str, name: &str| {
            let mut f = vec!["0".to_string(); 180];
            f[0] = id.to_string();
            f[3] = name.into();
            f[5] = ty.into();
            f.join(",")
        };
        let csv = [
            item(CHAIR, "FURNITURE", "Chair"),
            item(CASTLE, "FF_CASTLE", "Castle"),
            item(FARM_UNIT, "FURNITURE", "Farm"),
            item(HOUSE, "FG_GARDEN_MODELHOUSE", "House"),
            item(SAIL, "FG_FLYING_SAIL", "Sail"),
        ];
        gd.items.items.add_csv("t.csv", &csv.join("\n"), &Default::default());
        gd.items.furniture.parse("furniture.csv", &format!("{CHAIR},Chair,{},0,0,0,0,0,0,0,0,0,0,0,0,0,622", CHAIR + 1));
        let book = format!("0,a,b,c,0,0,0,0,x,x,x,x,{PRODUCT_A},x,x,x,x,{PRODUCT_B}");
        let (crops, farm_book, _) = parse_farm(Some(&format!("{SEED},1,0,0,0,0,0,100")), Some(&book));
        (gd.econ.crops, gd.econ.farm_book) = (crops, farm_book);
        let mut fi = ActorFurniture { item_id: CHAIR, ..Default::default() };
        (fi.map_id, fi.x, fi.y, fi.name) = (FIXTURE_MAP, 100, 100, "Fict".into());
        gd.fictitious.by_map.insert(FIXTURE_MAP, vec![Actor::Furniture(Box::new(fi))]);
        install(gd);
    });
}

fn tw() -> (TestWorld, tokio::sync::mpsc::UnboundedReceiver<DbJob>) {
    data();
    let mut t = TestWorld::new();
    load_maps(&mut t.w, &[90_001_000, 91_000_000, 70_000_000, 75_000_000]);
    let (q, rx) = DbQueue::channel();
    t.w.db = q;
    (t, rx)
}

/// A loaded PC with the first step's login traffic drained.
fn add_pc(t: &mut TestWorld, map: u32, x: i16, y: i16) -> (SessionId, ActorKey) {
    let (sid, k) = t.add_pc(map, x, y);
    // map changes refuse dead actors
    t.w.pc_mut(k).unwrap().hp = 100;
    t.step(|_| ());
    t.sent(sid);
    (sid, k)
}

fn chair(x: i16, y: i16) -> ActorFurniture {
    let mut f = ActorFurniture { item_id: CHAIR, ..Default::default() };
    (f.x, f.y, f.pict_id, f.name) = (x, y, CHAIR + 1, "A".into());
    f
}

fn set_ring_ff(t: &mut TestWorld, k: ActorKey, garden: Vec<ActorFurniture>) {
    t.w.pc_mut(k).unwrap().ring_id = Some(RING);
    let mut ff = FfGarden::default();
    (ff.ff_id, ff.ring_id) = (1, RING.0);
    ff.furnitures[GARDEN] = garden;
    t.w.housing.ff.insert(RING, FfState { ff, ring_name: "Sky".into(), keys: Default::default() });
}

fn give(t: &mut TestWorld, k: ActorKey, id: u32, stack: u16) -> u32 {
    let items = &gd().items.items;
    let mut it = items.new_item(id, true);
    it.stack = stack;
    t.w.pc_mut(k).unwrap().inventory.add_item(ContainerType::Body, it, items).unwrap().slot
}

fn saves(rx: &mut tokio::sync::mpsc::UnboundedReceiver<DbJob>) -> usize {
    std::iter::from_fn(|| rx.try_recv().ok()).filter(|j| matches!(j, DbJob::Write { name: "save_garden", .. })).count()
}

fn packet(op: u16, body: &[u8]) -> Vec<u8> {
    let mut v = op.to_be_bytes().to_vec();
    v.extend_from_slice(body);
    v
}

fn ff_state(t: &TestWorld) -> &FfState {
    t.w.housing.ff.get(&RING).unwrap()
}

// ---- packet vectors ----

#[test]
fn server_ff_furniture_reset() {
    assert_eq!(pk::ff_furniture_reset(1, 0x1234, 0x1000_0001), hex("20 62 00 00 00 01 00 00 12 34 10 00 00 01"));
}

#[test]
fn server_ff_use() {
    assert_eq!(pk::ff_use(0x1234, 622), hex("20 5C 00 00 12 34 02 6E 02 6E"));
}

#[test]
fn server_ff_castle_appear() {
    assert_eq!(fg::ff_castle_appear(), hex("20 44 00 00 00 01 00 00 00 00 F6 EE FF 28 00 64"));
}

#[test]
fn room_appear_raw_reply() {
    assert_eq!(pk::ff_room_appear(), hex("20 44 00 00 00 01 00 00 00 00 F6 31 FF 94 00 64"));
}

#[test]
fn server_ff_enter() {
    let want = hex("20 08 05 5D 4E 81 80 82 02 00 00 00 2A 03 01 CD 94 10 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00");
    assert_eq!(ff_enter(90_001_025, 128, 130, 2, 42), want);
}

#[test]
fn server_ff_unit_appear() {
    let want = hex("20 D1 00 00 12 34 01 CD BB 20 01 CD BB 20 00 00 FE 0C 01 2C 00 5A 00 00 00 00 00 00 00");
    assert_eq!(fg::ff_unit_appear(0x1234, 30_260_000, 30_260_000, -500, 300, 90), want);
}

fn view(id: u32, name: &str) -> FurnitureView {
    FurnitureView {
        actor_id: id,
        item_id: 31_000_000,
        pict_id: 31_000_001,
        x: 10,
        y: 20,
        z: 30,
        y_axis: 45,
        motion: 111,
        name: name.into(),
        ..Default::default()
    }
}

#[test]
fn server_ff_actor_appear_3() {
    let want = hex("20 58 00 00 12 34 01 D9 05 C0 01 D9 05 C1 00 00 00 00 00 0A 00 14 00 1E 00 00 00 2D 00 00 00 00 6F 02 41 00 00 00 00 00 00");
    assert_eq!(fg::ff_actor_appear(&view(0x1234, "A")), want);
}

#[test]
fn server_fg_actor_appear_1() {
    let want = hex("1B EF 00 00 00 00 01 00 00 12 34 01 01 D9 05 C0 01 01 D9 05 C1 01 00 01 00 0A 01 00 14 01 00 1E 01 00 00 01 00 2D 01 00 00 01 00 6F 01 02 41 00 00 00 00 00 00 00 00 00 00 00 00 00");
    assert_eq!(fg::fg_actor_appear(&view(0x1234, "A")), want);
}

#[test]
fn server_ff_actors_appear_one() {
    let want = hex("1B EF 05 F5 E1 01 01 00 00 12 34 01 01 D9 05 C0 01 01 D9 05 C1 01 00 01 00 0A 01 00 14 01 00 1E 01 00 00 01 00 2D 01 00 00 01 00 6F 01 02 41 00");
    assert_eq!(fg::ff_actors_appear(100_000_001, &[view(0x1234, "A")]), want);
}

#[test]
fn server_ff_actors_appear_two() {
    let want = hex("1B EF 05 F5 E1 01 02 00 00 12 34 00 00 12 35 02 01 D9 05 C0 01 D9 05 C0 02 01 D9 05 C1 01 D9 05 C1 02 00 00 02 00 0A 00 0A 02 00 14 00 14 02 00 1E 00 1E 02 00 00 00 00 02 00 2D 00 2D 02 00 00 00 00 02 00 6F 00 6F 02 02 41 00 03 42 43 00");
    assert_eq!(fg::ff_actors_appear(100_000_001, &[view(0x1234, "A"), view(0x1235, "BC")]), want);
}

#[test]
fn server_fg_create_material() {
    assert_eq!(pk::fg_create_material(5), hex("1C 34 00 00 00 05"));
}

#[test]
fn server_fg_furniture_motion() {
    assert_eq!(pk::fg_furniture_motion(0x1234, 111, 622, 0, 0), hex("1C 08 00 00 12 34 00 6F 02 6E 00 00 00 00"));
}

fn sky() -> FfInfo {
    FfInfo { ob_mode: 3, name: "Sky".into(), expand_point: 42, levels: [(2, 150); 5], ..Default::default() }
}

#[test]
fn server_ff_modes_ringself_expand_level() {
    let v = ring_ff(&sky(), 0);
    assert_eq!(v[0], hex("20 17 03"));
    assert_eq!(v[1], hex("20 18 00"));
    assert_eq!(v[2], hex("20 1A 00"));
    assert_eq!(v[3], hex("20 1B 03 53 6B 79"));
    assert_eq!(v[5], hex("20 1E 00 00 00 00 00 00 00 2A"));
    assert_eq!(v[7], hex("20 19 00 00 00 02 00 00 00 96"));
}

#[test]
fn server_ff_nextfee_date() {
    // intentional: the local wall clock is read as an epoch; 2025-12-03 00:00:00 local
    let t = NaiveDate::from_ymd_opt(2025, 12, 3).unwrap().and_hms_opt(0, 0, 0).unwrap();
    let secs = (t - chrono::DateTime::UNIX_EPOCH.naive_utc()).num_seconds() as u32;
    assert_eq!(ring_ff(&sky(), secs).last().unwrap(), &hex("20 23 69 2F 7D 80"));
}

#[test]
fn server_fg_equip() {
    assert_eq!(pk::fg_equip(30_000_000, 3), hex("1B F9 01 C9 C3 80 00 00 00 03 00"));
    assert_eq!(pk::fg_equip(0, 3), hex("1B F9 00 00 00 00 00 00 00 03 00"));
}

#[test]
fn server_fg_furniture_reconfig() {
    let want = hex("1C 12 00 00 12 34 FF 9C 00 C8 00 00 00 00 00 5A 00 00");
    assert_eq!(fg::fg_furniture_reconfig(0x1234, -100, 200, 0, 90), want);
}

#[test]
fn server_fg_ware_sendcount_header_footer() {
    assert_eq!(pk::fg_ware_sendcount(100), hex("1C 20 00 00 00 64 00 00 00 00"));
    assert_eq!(pk::fg_ware_header(), hex("1C 25 00 00 00 00 00 00 00 00"));
    assert_eq!(pk::fg_ware_footer(), hex("1C 27 00 00 00 00 00 00 00 00"));
}

#[test]
fn server_item_ware_results() {
    assert_eq!(pk::ware_get_result(-2), hex("09 FB FF FF FF FE"));
    assert_eq!(pk::ware_put_result(-4), hex("09 FD FF FF FF FC"));
}

#[test]
fn server_npc_set_event_area() {
    let want = hex("0C 80 00 98 97 BB 00 00 00 06 00 00 00 07 00 00 00 06 00 00 00 07 00 00 00 00 00");
    assert_eq!(pk::npc_set_event_area(10_000_315, 6, 7, 6, 7, 0), want);
    let odwar = hex("0C 80 F1 00 00 00 00 00 00 06 00 00 00 7F 00 00 00 06 00 00 00 7F 00 00 23 2D 00");
    assert_eq!(pk::npc_set_event_area(0xF100_0000, 6, 127, 6, 127, 9005), odwar);
}

#[test]
fn server_npc_cancel_event_area() {
    assert_eq!(pk::npc_cancel_event_area(6, 7, 6, 7), hex("0C 80 00 00 00 06 00 00 00 07 00 00 00 06 00 00 00 07"));
}

#[test]
fn server_harvestbox() {
    assert_eq!(pk::harvestbox(7, 10_000_000, 0), hex("21 42 00 00 00 07 00 98 96 80 00"));
    assert_eq!(pk::harvestbox(0, 0, 1), hex("21 42 00 00 00 00 00 00 00 00 01"));
}

#[test]
fn fg_ware_item_length_byte() {
    let it = lumeris_db::item::Item { id: 0x0A00_0001, ..Default::default() };
    let p = pk::fg_ware_item(200_000_001, &it);
    assert_eq!((p.len(), op(&p), p[2]), (217, 0x1C26, 214));
    assert_eq!(&p[3..7], &200_000_001u32.to_be_bytes());
}

// ---- behaviour ----

/// A short packet changes nothing and sends nothing.
#[test]
fn short_packets_dropped() {
    let (mut t, mut rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, vec![]);
    assert_eq!(t.packet(sid, &packet(0x2059, &[0; 15])), Err(HErr::Short));
    assert_eq!(t.packet(sid, &packet(0x2061, &[0, 0, 0, 1])), Err(HErr::Short));
    assert_eq!(t.packet(sid, &packet(0x1C2A, &[0; 5])), Err(HErr::Short));
    assert!(t.sent(sid).is_empty());
    assert_eq!(saves(&mut rx), 0);
}

/// Get with no warehouse open -> result 1; Put at the cap -> -4.
#[test]
fn ware_get_not_open_and_put_at_cap() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(k).unwrap().fgarden = Some(FGarden { storage_cap: 1, ..Default::default() });
    t.packet(sid, &packet(0x1C2A, &[0, 0, 0, 1, 0, 1])).unwrap();
    assert_eq!(t.sent(sid), vec![hex("09 FB 00 00 00 01")]);
    t.packet(sid, &packet(0x1C2F, &[0, 0, 0, 1, 0, 1])).unwrap();
    assert_eq!(t.sent(sid), vec![hex("09 FD FF FF FF FF")]);

    let items = &gd().items.items;
    t.w.pc_mut(k).unwrap().inventory.add_ware_item(WarehousePlace::FGarden, items.new_item(CHAIR, true), items);
    let slot = give(&mut t, k, CHAIR, 1);
    t.step(|w| housing::fgarden::send_fgarden_ware_items(w, sid));
    assert_eq!(t.ops(sid), vec![0x1C20, 0x1C25, 0x1C26, 0x1C27]);
    let mut body = slot.to_be_bytes().to_vec();
    body.extend_from_slice(&[0, 1]);
    t.packet(sid, &packet(0x1C2F, &body)).unwrap();
    assert_eq!(t.sent(sid), vec![hex("09 FD FF FF FF FC")]);
}

/// Security: a FG ware Put never takes worn equipment or a zero count; Get moves the stack out of the warehouse.
#[test]
fn ware_put_rejects_count_zero_and_get_takes_from_ware() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(k).unwrap().fgarden = Some(FGarden::default());
    t.step(|w| housing::fgarden::send_fgarden_ware_items(w, sid));
    t.sent(sid);
    let slot = give(&mut t, k, CHAIR, 1);
    let mut body = slot.to_be_bytes().to_vec();
    body.extend_from_slice(&[0, 0]);
    t.packet(sid, &packet(0x1C2F, &body)).unwrap();
    assert_eq!(t.sent(sid), vec![hex("09 FD FF FF FF FD")]);
    // a rental item stays in the bag (`bag_item` skips it)
    t.w.pc_mut(k).unwrap().inventory.get_item_mut(slot).unwrap().rental = true;
    let mut body = slot.to_be_bytes().to_vec();
    body.extend_from_slice(&[0, 1]);
    t.packet(sid, &packet(0x1C2F, &body)).unwrap();
    assert_eq!(t.sent(sid), vec![hex("09 FD FF FF FF FE")]);
    assert!(t.w.pc(k).unwrap().inventory.get_item(slot).is_some());

    let items = &gd().items.items;
    let mut it = items.new_item(CHAIR, true);
    it.stack = 3;
    let ws = t.w.pc_mut(k).unwrap().inventory.add_ware_item(WarehousePlace::FGarden, it, items).slot;
    let mut body = ws.to_be_bytes().to_vec();
    body.extend_from_slice(&[0, 5]);
    t.packet(sid, &packet(0x1C2A, &body)).unwrap();
    assert_eq!(t.sent(sid), vec![hex("09 FB FF FF FF FD")]);
    let mut body = ws.to_be_bytes().to_vec();
    body.extend_from_slice(&[0, 3]);
    t.packet(sid, &packet(0x1C2A, &body)).unwrap();
    let sent = t.sent(sid);
    assert_eq!(sent.first().map(|p| op(p)), Some(0x09CE));
    assert_eq!(sent.last(), Some(&hex("09 FB 00 00 00 00")));
    assert!(t.w.pc(k).unwrap().inventory.get_ware_item(WarehousePlace::FGarden, ws).is_none());
}

fn plot(planter: u32, days_mature: i64, now: NaiveDateTime) -> CropPlot {
    // growth 100 s: mature 100 s after planting
    CropPlot {
        plot_id: 7,
        planter_char_id: planter,
        seed_item_id: SEED,
        growth_seconds: 100,
        planted_time: now - Duration::seconds(100) - Duration::days(days_mature) - Duration::seconds(1),
        ..Default::default()
    }
}

fn now() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 1, 10).unwrap().and_hms_opt(12, 0, 0).unwrap()
}

/// No plots -> only ERR1(0, 0).
#[test]
fn harvest_no_plots_err1() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, vec![]);
    t.step(|w| housing::harvest_box::harvest_crops(w, sid, now()));
    assert_eq!(t.sent(sid), vec![hex("21 42 00 00 00 00 00 00 00 00 01")]);
}

/// A full box on the first harvestable plot -> ERR2(plot, product), stop, then ERR1(0, 0).
#[test]
fn harvest_full_box_err2_then_err1() {
    let (mut t, mut rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, vec![]);
    let me = t.w.pc(k).unwrap().char_id.0;
    let ff = &mut t.w.housing.ff.get_mut(&RING).unwrap().ff;
    for i in 0..31 {
        ff.harvest_box.add(20_000_000 + i, 99);
    }
    ff.crop_plots = vec![plot(me, 7, now()), plot(me, 7, now())];
    t.step(|w| housing::harvest_box::harvest_crops(w, sid, now()));
    let want = [pk::harvestbox(7, PRODUCT_A, 2), pk::harvestbox(0, 0, 1)];
    assert_eq!(t.sent(sid), want);
    assert_eq!(ff_state(&t).ff.crop_plots.len(), 2);
    assert_eq!(saves(&mut rx), 0);
}

/// A plot in its first 3 days after maturing is the planter's only.
#[test]
fn harvest_non_planter_early_skipped() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, vec![]);
    t.w.housing.ff.get_mut(&RING).unwrap().ff.crop_plots = vec![plot(999_999, 1, now())];
    t.step(|w| housing::harvest_box::harvest_crops(w, sid, now()));
    assert_eq!(t.sent(sid), vec![hex("21 42 00 00 00 00 00 00 00 00 01")]);
    assert_eq!(ff_state(&t).ff.crop_plots.len(), 1);
}

/// Harvest OK: product into the box, plot removed, harvest count +1, castle saved.
#[test]
fn harvest_ok_saves() {
    let (mut t, mut rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, vec![]);
    t.w.housing.ff.get_mut(&RING).unwrap().ff.crop_plots = vec![plot(999_999, 7, now())];
    t.step(|w| housing::harvest_box::harvest_crops(w, sid, now()));
    assert_eq!(t.sent(sid), vec![pk::harvestbox(7, PRODUCT_A, 0)]);
    let ff = &ff_state(&t).ff;
    assert!(ff.crop_plots.is_empty());
    assert_eq!((ff.farm_harvest_count, ff.harvest_box.get(PRODUCT_A)), (1, 1));
    assert_eq!(saves(&mut rx), 1);
}

/// The timed harvest: day-7 plot, products [A, B] -> box +1 A, plot removed, count + 1, no packets.
#[test]
fn farm_harvest_auto_day7() {
    let (mut t, mut rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, vec![]);
    t.w.housing.ff.get_mut(&RING).unwrap().ff.crop_plots = vec![plot(1, 7, now()), plot(1, 5, now())];
    t.step(|w| housing::harvest_box::auto_harvest_all(w, now()));
    let ff = &ff_state(&t).ff;
    assert_eq!((ff.harvest_box.get(PRODUCT_A), ff.crop_plots.len(), ff.farm_harvest_count), (1, 1, 1));
    assert!(t.sent(sid).is_empty());
    assert_eq!(saves(&mut rx), 1);
}

/// Join: the castle instance is created from 90001000, its furniture spawned, the PC moved into it; chunking of
/// ff-actors-appear: 81 furniture in one region -> 40, 40, 1.
#[test]
fn ff_join_spawns_and_chunks_actors_appear() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, (0..81).map(|_| chair(20, 20)).collect());
    t.step(|w| housing::ff_garden::join(w, sid, RING));
    let map = ff_state(&t).ff.map_id;
    assert_eq!(map, 90_001_001);
    assert_eq!(t.w.pc(k).unwrap().map_id, map);
    assert_eq!(ff_state(&t).keys[GARDEN].iter().flatten().count(), 81);
    t.sent(sid);
    t.step(|w| send_visible_actors_to_actor(w, k));
    let counts: Vec<u8> = t.sent(sid).iter().filter(|p| op(p) == 0x1BEF).map(|p| p[6]).collect();
    assert_eq!(counts, vec![40, 40, 1]);
}

/// Join without a loaded castle changes nothing.
#[test]
fn ff_join_without_castle() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.step(|w| housing::ff_garden::join(w, sid, RING));
    assert_eq!(t.w.pc(k).unwrap().map_id, FIXTURE_MAP);
}

/// security: castle join is no way out of an instance or a drill match.
#[test]
fn ff_join_refused_from_instance_or_match() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, vec![]);
    t.w.pc_mut(k).unwrap().t_int[lumeris_map_core::content::enshu::K_MATCH] = 1;
    t.step(|w| housing::ff_garden::join(w, sid, RING));
    assert_eq!(t.w.pc(k).unwrap().map_id, FIXTURE_MAP, "in a match");
    t.w.pc_mut(k).unwrap().t_int[lumeris_map_core::content::enshu::K_MATCH] = 0;
    let inst = t.step(|w| {
        let c = lumeris_map_core::world::instance::InstanceCreator::Pc(k);
        let id = lumeris_map_core::world::instance::create_map_instance(w, c, 75_000_000, FIXTURE_MAP, 1, 1, false, 0, false);
        lumeris_map_core::world::map_change::send_actor_to_map(w, k, id, 100, 100, false);
        id
    });
    assert_eq!(t.w.pc(k).unwrap().map_id, inst);
    t.step(|w| housing::ff_garden::join(w, sid, RING));
    assert_eq!(t.w.pc(k).unwrap().map_id, inst, "in an instance");
}

fn joined() -> (TestWorld, tokio::sync::mpsc::UnboundedReceiver<DbJob>, SessionId, ActorKey) {
    let (mut t, rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    set_ring_ff(&mut t, k, vec![chair(20, 20)]);
    let leader = t.w.pc(k).unwrap().char_id;
    t.w.social.rings.insert(RING, lumeris_db::social::Ring { id: RING, leader, ..Default::default() });
    t.step(|w| housing::ff_garden::join(w, sid, RING));
    t.sent(sid);
    (t, rx, sid, k)
}

fn first_key(t: &TestWorld) -> ActorKey {
    ff_state(t).keys[GARDEN][0].unwrap()
}

/// Use toggles 111 <-> 622, and the next `save_ff` writes the live motion.
#[test]
fn ff_use_toggles_motion_and_saves_it() {
    let (mut t, mut rx, sid, _k) = joined();
    let id = first_key(&t).id.0;
    t.packet(sid, &packet(0x205B, &id.to_be_bytes())).unwrap();
    assert_eq!(ff_state(&t).ff.furnitures[GARDEN][0].motion, 622);
    t.packet(sid, &packet(0x205B, &id.to_be_bytes())).unwrap();
    assert_eq!(ff_state(&t).ff.furnitures[GARDEN][0].motion, 111);
    assert_eq!(saves(&mut rx), 0);
}

/// Reset echoes ff-furniture-reset(1, actor, own actor id).
#[test]
fn ff_reset_echo() {
    let (mut t, _rx, sid, k) = joined();
    let id = first_key(&t).id.0;
    let mut body = id.to_be_bytes().to_vec();
    body.push(0);
    t.packet(sid, &packet(0x2061, &body)).unwrap();
    assert_eq!(t.sent(sid), vec![pk::ff_furniture_reset(1, id, t.w.pc(k).unwrap().actor_id.0)]);
}

fn setup_body(slot: u32) -> Vec<u8> {
    let mut b = slot.to_be_bytes().to_vec();
    for v in [30i16, 40, 0, 0, 90, 0] {
        b.extend_from_slice(&v.to_be_bytes());
    }
    b
}

/// Setup places furniture from a bag item on the castle and saves; non-furniture items and missing slots do nothing.
#[test]
fn ff_setup_places_and_saves() {
    let (mut t, mut rx, sid, k) = joined();
    let slot = give(&mut t, k, CHAIR, 1);
    let castle = give(&mut t, k, CASTLE, 1);
    t.packet(sid, &packet(0x2059, &setup_body(castle))).unwrap();
    t.packet(sid, &packet(0x2059, &setup_body(999))).unwrap();
    assert_eq!(ff_state(&t).ff.furnitures[GARDEN].len(), 1);
    t.packet(sid, &packet(0x2059, &setup_body(slot))).unwrap();
    let st = ff_state(&t);
    assert_eq!(st.ff.furnitures[GARDEN].len(), 2);
    let f = &st.ff.furnitures[GARDEN][1];
    assert_eq!((f.item_id, f.x, f.y, f.y_axis, f.name.as_str()), (CHAIR, 30, 40, 90, format!("【{}】Chair", t.w.pc(k).unwrap().name).as_str()));
    assert_eq!(saves(&mut rx), 1);
}

/// Remove deletes the actor, gives the item back (item unit) and saves; a furniture actor that is not in the list
/// yields nothing (security).
#[test]
fn ff_remove_only_listed_furniture() {
    let (mut t, mut rx, sid, _k) = joined();
    let map = ff_state(&t).ff.map_id;
    let stray = t.step(|w| housing::spawn_furniture(w, &chair(20, 20), map)).unwrap();
    t.packet(sid, &packet(0x205D, &stray.id.0.to_be_bytes())).unwrap();
    assert!(t.w.resolve(stray).is_some());
    assert_eq!(saves(&mut rx), 0);
    let key = first_key(&t);
    t.packet(sid, &packet(0x205D, &key.id.0.to_be_bytes())).unwrap();
    assert!(t.w.resolve(key).is_none());
    assert!(ff_state(&t).ff.furnitures[GARDEN].is_empty());
    assert_eq!(saves(&mut rx), 1);
}

/// Castle and unit setup off the garden map, or a unit with another item id, consume nothing.
#[test]
fn ff_castle_and_unit_setup_checks() {
    let (mut t, mut rx, sid, k) = joined();
    let chair_slot = give(&mut t, k, CHAIR, 1);
    let unit = |slot: u32| {
        let mut b = slot.to_be_bytes().to_vec();
        b.extend_from_slice(&[0, 10, 0, 20, 0, 30]);
        b
    };
    t.packet(sid, &packet(0x20DE, &unit(chair_slot))).unwrap();
    t.packet(sid, &packet(0x203A, &unit(chair_slot))).unwrap();
    assert!(ff_state(&t).ff.furnitures[HOUSE_IDX].is_empty());
    let farm = give(&mut t, k, FARM_UNIT, 1);
    let castle = give(&mut t, k, CASTLE, 1);
    t.packet(sid, &packet(0x20DE, &unit(farm))).unwrap();
    t.packet(sid, &packet(0x203A, &unit(castle))).unwrap();
    let st = ff_state(&t);
    assert_eq!((st.ff.furnitures[2].len(), st.ff.furnitures[HOUSE_IDX].len()), (1, 1));
    assert!(st.ff.furnitures[HOUSE_IDX][0].unit);
    // both setups saved; the second save replaced the first while it waited in the queue
    assert_eq!(saves(&mut rx), 1);
    t.packet(sid, &packet(0x203A, &unit(castle))).unwrap();
    assert_eq!(ff_state(&t).ff.furnitures[HOUSE_IDX].len(), 1);
}

const HOUSE_IDX: usize = 4;

/// Room enter: only from the castle garden (security), creates the room from 91000000 once.
#[test]
fn ff_room_enter() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    let mut room = chair(5, 5);
    room.name = "R".into();
    set_ring_ff(&mut t, k, vec![]);
    t.w.housing.ff.get_mut(&RING).unwrap().ff.furnitures[ROOM] = vec![room];
    t.packet(sid, &packet(0x2046, &1i32.to_be_bytes())).unwrap();
    assert_eq!(t.w.pc(k).unwrap().map_id, FIXTURE_MAP);
    t.step(|w| housing::ff_garden::join(w, sid, RING));
    t.packet(sid, &packet(0x2046, &0i32.to_be_bytes())).unwrap();
    assert_eq!(ff_state(&t).ff.room_map_id, 0);
    t.packet(sid, &packet(0x2046, &1i32.to_be_bytes())).unwrap();
    let room_id = ff_state(&t).ff.room_map_id;
    assert_eq!(room_id, 91_000_001);
    assert_eq!(t.w.pc(k).unwrap().map_id, room_id);
    assert_eq!(ff_state(&t).keys[ROOM].len(), 1);
}

/// Room appear echoes the raw packet.
#[test]
fn ff_room_appear_reply() {
    let (mut t, _rx) = tw();
    let (sid, _) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.packet(sid, &packet(0x200D, &[])).unwrap();
    assert_eq!(t.sent(sid), vec![pk::ff_room_appear()]);
}

/// A PC standing in its own flying garden instance (70000001).
fn in_garden() -> (TestWorld, SessionId, ActorKey, u32) {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(k).unwrap().fgarden = Some(FGarden::default());
    let map = t.step(|w| create_map_instance(w, InstanceCreator::Pc(k), 70_000_000, FIXTURE_MAP, 1, 1, false, 999, false));
    t.w.pc_mut(k).unwrap().fgarden.as_mut().unwrap().map_id = map;
    t.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, k, map, 20, 20, false));
    t.sent(sid);
    (t, sid, k, map)
}

/// Equip: place > 7 is dropped; equipping the model house sends set-event-area then `fg_equip`; unequip sends
/// `fg_equip(0)` then cancel-event-area on 0x0C80.
#[test]
fn fg_equip_modelhouse() {
    let (mut t, sid, k, _) = in_garden();
    let slot = give(&mut t, k, HOUSE, 1);
    let body = |s: u32, p: u32| [s.to_be_bytes(), p.to_be_bytes()].concat();
    t.packet(sid, &packet(0x1BF8, &body(slot, 8))).unwrap();
    assert!(t.sent(sid).is_empty());
    // security: an item of another type does not fit the model-house place
    let chair = give(&mut t, k, CHAIR, 1);
    t.sent(sid);
    t.packet(sid, &packet(0x1BF8, &body(chair, 3))).unwrap();
    assert!(t.sent(sid).is_empty());
    t.packet(sid, &packet(0x1BF8, &body(slot, 3))).unwrap();
    let sent = t.sent(sid);
    assert_eq!(sent[..2], [pk::npc_set_event_area(10_000_315, 6, 7, 6, 7, 0), pk::fg_equip(HOUSE, 3)]);
    // `delete_item` after `fg_equip`: item-delete then CAPACITY.
    assert_eq!(sent[2..].iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>(), [[0x09, 0xCE], [0x02, 0x30]]);
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().equipments[3], HOUSE);
    t.packet(sid, &packet(0x1BF8, &body(0xFFFF_FFFF, 3))).unwrap();
    let sent = t.sent(sid);
    // `add_item` returns the model house first (item-add, CAP, CAP), then `fg_equip(0)` and CANCEL.
    assert_eq!(sent[..3].iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>(), [[0x09, 0xD4], [0x02, 0x30], [0x02, 0x30]]);
    assert_eq!(sent[3..], [pk::fg_equip(0, 3), pk::npc_cancel_event_area(6, 7, 6, 7)]);
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().equipments[3], 0);
}

/// FG setup / reconfig / remove keep `pc.fgarden.furnitures` in step with the live actors.
#[test]
fn fg_setup_reconfig_remove() {
    let (mut t, sid, k, _) = in_garden();
    let slot = give(&mut t, k, CHAIR, 1);
    t.packet(sid, &packet(0x1C02, &setup_body(slot))).unwrap();
    let char_id = t.w.pc(k).unwrap().char_id;
    let key = t.w.housing.fg[&char_id][0][0].unwrap();
    let fg = |t: &TestWorld| t.w.pc(k).unwrap().fgarden.as_ref().unwrap().furnitures[0].clone();
    assert_eq!((fg(&t).len(), fg(&t)[0].name.as_str()), (1, "Chair"));
    let mut body = key.id.0.to_be_bytes().to_vec();
    for v in [50i16, 60, 5] {
        body.extend_from_slice(&v.to_be_bytes());
    }
    body.extend_from_slice(&90u16.to_be_bytes());
    t.packet(sid, &packet(0x1C11, &body)).unwrap();
    // intentional: furniture has HP 0, so `move_actor` knocks it back to where it was
    assert_eq!((fg(&t)[0].x, fg(&t)[0].y), (30, 40));
    t.packet(sid, &packet(0x1C0C, &key.id.0.to_be_bytes())).unwrap();
    assert!(fg(&t).is_empty());
    assert!(t.w.resolve(key).is_none());
}

/// Use with one motion toggles default <-> motion[0]; furniture.csv has one motion column (default = motion[0] =
/// 622), so a fresh 111 piece goes to 622 and stays.
#[test]
fn fg_use_single_motion() {
    let (mut t, sid, k, _) = in_garden();
    let slot = give(&mut t, k, CHAIR, 1);
    t.packet(sid, &packet(0x1C02, &setup_body(slot))).unwrap();
    let char_id = t.w.pc(k).unwrap().char_id;
    let key = t.w.housing.fg[&char_id][0][0].unwrap();
    t.packet(sid, &packet(0x1C07, &key.id.0.to_be_bytes())).unwrap();
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().furnitures[0][0].motion, 622);
    t.packet(sid, &packet(0x1C07, &key.id.0.to_be_bytes())).unwrap();
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().furnitures[0][0].motion, 622);
}

/// security: a visitor's use does not change (and save) the owner's furniture motion.
#[test]
fn fg_use_by_visitor_keeps_motion() {
    let (mut t, sid, k, map) = in_garden();
    let (vsid, _) = add_pc(&mut t, map, 20, 20);
    let slot = give(&mut t, k, CHAIR, 1);
    t.packet(sid, &packet(0x1C02, &setup_body(slot))).unwrap();
    let char_id = t.w.pc(k).unwrap().char_id;
    let key = t.w.housing.fg[&char_id][0][0].unwrap();
    let before = t.w.pc(k).unwrap().fgarden.as_ref().unwrap().furnitures[0][0].motion;
    t.packet(vsid, &packet(0x1C07, &key.id.0.to_be_bytes())).unwrap();
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().furnitures[0][0].motion, before);
}

/// security: the garden warehouse window closes on a map change.
#[test]
fn fg_ware_closes_on_map_change() {
    let (mut t, sid, _, _) = in_garden();
    t.w.session_mut(sid).unwrap().housing.fg_ware = Some(lumeris_db::item::WarehousePlace::Northan);
    t.step(|w| housing::on_map_loaded(w, sid)).unwrap();
    assert!(t.w.session(sid).unwrap().housing.fg_ware.is_none());
}

/// Reconfig off the own garden rolls the client back with the furniture's current position.
#[test]
fn fg_reconfig_rollback_off_own_garden() {
    let (mut t, sid, k, map) = in_garden();
    let (vsid, vk) = add_pc(&mut t, map, 20, 20);
    t.w.pc_mut(vk).unwrap().fgarden = Some(FGarden::default());
    let slot = give(&mut t, k, CHAIR, 1);
    t.packet(sid, &packet(0x1C02, &setup_body(slot))).unwrap();
    let char_id = t.w.pc(k).unwrap().char_id;
    let key = t.w.housing.fg[&char_id][0][0].unwrap();
    t.sent(vsid);
    let mut body = key.id.0.to_be_bytes().to_vec();
    body.extend_from_slice(&[0, 1, 0, 2, 0, 3, 0, 4]);
    t.packet(vsid, &packet(0x1C11, &body)).unwrap();
    assert_eq!(t.sent(vsid), vec![fg::fg_furniture_reconfig(key.id.0, 30, 40, 0, 0)]);
}

/// FG instance entry with an offline creator: the garden event send reads the snapshot taken at creation.
#[test]
fn fg_event_with_offline_creator_snapshot() {
    let (mut t, _rx) = tw();
    let (osid, owner) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    let mut g = FGarden::default();
    g.equipments[3] = 30_000_000;
    t.w.pc_mut(owner).unwrap().fgarden = Some(g);
    let map = t.step(|w| create_map_instance(w, InstanceCreator::Pc(owner), 70_000_000, FIXTURE_MAP, 1, 1, false, 999, false));
    assert_eq!(map, 70_000_001);
    t.w.sessions.remove(&osid);
    t.step(|w| lumeris_map_core::world::actors::drop_actor(w, owner));
    let (vsid, _) = add_pc(&mut t, map, 20, 20);
    t.sent(vsid);
    t.step(|w| housing::on_map_loaded(w, vsid)).unwrap();
    assert_eq!(t.sent(vsid), vec![pk::npc_set_event_area(10_000_315, 6, 7, 6, 7, 0)]);
    let (psid, _) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.sent(psid);
    t.step(|w| housing::on_map_loaded(w, psid)).unwrap();
    assert!(t.sent(psid).is_empty());
}

/// Logout disposes the owner's garden instance.
#[test]
fn logout_disposes_garden() {
    let (mut t, sid, k, map) = in_garden();
    t.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, k, FIXTURE_MAP, 100, 100, false));
    t.step(|w| housing::on_logout(w, sid)).unwrap();
    assert!(!t.w.maps.contains_key(&map));
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().map_id, 0);
}

/// Fictitious furniture on a hosted map is registered and visible.
#[test]
fn fictitious_actors_registered() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(k).unwrap().invisible = false;
    t.step(housing::fictitious::region_fictitious_actors);
    let found = t.w.actors.values().any(|a| matches!(&a.actor, Actor::Furniture(f) if f.name == "Fict" && !f.invisible));
    assert!(found);
    assert_eq!(t.ops(sid), vec![0x1BEF]);
}

/// Malicious visitor on another ring's castle: Remove, Setup and room enter change nothing and save nothing.
#[test]
fn ff_visitor_cannot_remove_or_place() {
    let (mut t, mut rx, _sid, _k) = joined();
    let map = ff_state(&t).ff.map_id;
    let (vsid, vk) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, vk, map, 20, 20, false));
    assert_eq!(t.w.pc(vk).unwrap().map_id, map);
    let key = first_key(&t);
    t.packet(vsid, &packet(0x205D, &key.id.0.to_be_bytes())).unwrap();
    let slot = give(&mut t, vk, CHAIR, 1);
    t.packet(vsid, &packet(0x2059, &setup_body(slot))).unwrap();
    t.packet(vsid, &packet(0x2046, &1i32.to_be_bytes())).unwrap();
    assert!(t.w.resolve(key).is_some());
    assert_eq!(ff_state(&t).ff.furnitures[GARDEN].len(), 1);
    assert_eq!(ff_state(&t).ff.room_map_id, 0);
    assert_eq!(saves(&mut rx), 0);
}

/// Malicious visitor in another player's flying garden: Remove, Setup and Equip touch neither garden.
#[test]
fn fg_visitor_cannot_remove_place_or_equip() {
    let (mut t, sid, k, map) = in_garden();
    let slot = give(&mut t, k, CHAIR, 1);
    t.packet(sid, &packet(0x1C02, &setup_body(slot))).unwrap();
    let char_id = t.w.pc(k).unwrap().char_id;
    let key = t.w.housing.fg[&char_id][0][0].unwrap();
    let (vsid, vk) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(vk).unwrap().fgarden = Some(FGarden::default());
    t.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, vk, map, 20, 20, false));
    assert_eq!(t.w.pc(vk).unwrap().map_id, map);
    t.packet(vsid, &packet(0x1C0C, &key.id.0.to_be_bytes())).unwrap();
    let vslot = give(&mut t, vk, CHAIR, 1);
    t.packet(vsid, &packet(0x1C02, &setup_body(vslot))).unwrap();
    t.packet(vsid, &packet(0x1BF8, &[vslot.to_be_bytes(), 3u32.to_be_bytes()].concat())).unwrap();
    assert!(t.w.resolve(key).is_some());
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().furnitures[0].len(), 1);
    let v = t.w.pc(vk).unwrap().fgarden.clone().unwrap();
    assert!(v.furnitures[0].is_empty() && v.equipments == [0; 8]);
}

/// security: a transformed original (change_mode) cannot be fitted to the garden (otherwise it comes back unlocked).
#[test]
fn fg_equip_refuses_transformed_original() {
    let (mut t, _rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(k).unwrap().fgarden = Some(FGarden { map_id: FIXTURE_MAP, ..Default::default() });
    let slot = give(&mut t, k, SAIL, 1);
    let equip = |slot: u32| {
        let mut b = slot.to_be_bytes().to_vec();
        b.extend_from_slice(&[0, 0, 0, 1]);
        packet(0x1BF8, &b)
    };
    t.w.pc_mut(k).unwrap().inventory.get_item_mut(slot).unwrap().change_mode = true;
    t.packet(sid, &equip(slot)).unwrap();
    assert!(t.sent(sid).is_empty());
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().equipments[1], 0);
    assert!(t.w.pc(k).unwrap().inventory.get_item(slot).is_some());
    // security: a rental item is refused as well (otherwise its fresh copy comes back permanent)
    let it = t.w.pc_mut(k).unwrap().inventory.get_item_mut(slot).unwrap();
    (it.change_mode, it.rental) = (false, true);
    t.packet(sid, &equip(slot)).unwrap();
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().equipments[1], 0);
    t.w.pc_mut(k).unwrap().inventory.get_item_mut(slot).unwrap().rental = false;
    t.packet(sid, &equip(slot)).unwrap();
    assert_eq!(t.w.pc(k).unwrap().fgarden.as_ref().unwrap().equipments[1], SAIL);
}

/// The FF expansion window, a purchase (queued `save_ff`) and `send_ring_ff` read the ring's loaded FF.
#[test]
fn ff_expansion_and_ring_ff_use_the_loaded_ff() {
    let (mut t, mut rx) = tw();
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.packet(sid, &packet(0x20AE, &[])).unwrap();
    assert_eq!(t.sent(sid), vec![hex("20 97 FF")]);
    set_ring_ff(&mut t, k, Vec::new());
    t.w.housing.ff.get_mut(&RING).unwrap().ff.expand_point = 5000;
    t.packet(sid, &packet(0x20AE, &[])).unwrap();
    assert_eq!(t.ops(sid), vec![0x2097, 0x201E, 0x20AF, 0x20AF]);
    // security: a plain member cannot spend the ring's points
    t.w.social.rings.insert(RING, lumeris_db::social::Ring { id: RING, ..Default::default() });
    t.packet(sid, &packet(0x20A8, &[0, 0, 0, 1])).unwrap();
    assert_eq!(t.sent(sid), vec![hex("20 A9 FF FF FF FF")]);
    assert_eq!(ff_state(&t).ff.expand_point, 5000);
    let leader = t.w.pc(k).unwrap().char_id;
    t.w.social.rings.get_mut(&RING).unwrap().leader = leader;
    t.packet(sid, &packet(0x20A8, &[0, 0, 0, 1])).unwrap();
    assert_eq!(t.sent(sid).first(), Some(&hex("20 A9 00 00 00 00")));
    assert_eq!(ff_state(&t).ff.expand_point, 2500);
    assert_eq!(saves(&mut rx), 1);
    t.step(|w| lumeris_map_core::pc::info::send_ring_ff(w, sid));
    assert_eq!(t.sent(sid).len(), 13);
}

/// security: a ring member without the castle right cannot take furniture; a visitor cannot toggle its motion;
/// a locked castle refuses visitors.
#[test]
fn ff_furniture_needs_right_and_lock_holds() {
    let (mut t, mut rx, _sid, _k) = joined();
    let map = ff_state(&t).ff.map_id;
    let key = first_key(&t);
    let (msid, mk) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(mk).unwrap().ring_id = Some(RING);
    t.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, mk, map, 20, 20, false));
    t.packet(msid, &packet(0x205D, &key.id.0.to_be_bytes())).unwrap();
    assert!(t.w.resolve(key).is_some());
    assert_eq!(saves(&mut rx), 0);
    let (vsid, vk) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, vk, map, 20, 20, false));
    t.packet(vsid, &packet(0x205B, &key.id.0.to_be_bytes())).unwrap();
    assert_eq!(ff_state(&t).ff.furnitures[GARDEN][0].motion, chair(0, 0).motion);
    t.w.housing.ff.get_mut(&RING).unwrap().ff.is_lock = true;
    let (osid, ok) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.step(|w| housing::ff_garden::join(w, osid, RING));
    assert_eq!(t.w.pc(ok).unwrap().map_id, FIXTURE_MAP);
}

fn s_save_ff(ctx: &mut lumeris_map_core::script::ScriptCtx) -> futures::future::BoxFuture<'_, lumeris_map_core::script::ScriptResult> {
    Box::pin(async move { ctx.save_ff(RING) })
}

/// The script castle save queues one `save_garden` at once; a ring without a loaded castle queues nothing.
#[test]
fn script_save_ff_queues_one_save() {
    use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
    static EV: [lumeris_map_core::script::EventDef; 1] = [event_def(20401, "Script.SaveFf", EventKind::Npc, s_save_ff)];
    let (mut t, mut rx) = tw();
    t.w.script.registry = Registry::build(&[&EV]);
    let (sid, k) = add_pc(&mut t, FIXTURE_MAP, 100, 100);
    t.step(|w| lumeris_map_core::script::event_activate(w, sid, 20401));
    assert_eq!(saves(&mut rx), 0);
    set_ring_ff(&mut t, k, vec![]);
    t.w.housing.ff.get_mut(&RING).unwrap().ff.set_farm_level(1);
    t.step(|w| lumeris_map_core::script::event_activate(w, sid, 20401));
    assert_eq!(saves(&mut rx), 1);
}
