//! Item core tests: packet vectors, equip/move, `item_move_sub` sequences, ground drop/pickup.

use lumeris_db::data::GameData;
use lumeris_db::global::{PcGender, PcRace};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::data::ItemData;
use lumeris_db::item::types::{ContainerType, EquipSlot};
use lumeris_db::item::{Item, ItemDb};
use lumeris_map_core::SessionId;
use lumeris_map_core::item::{equip, handlers};
use lumeris_map_core::packets::item as pk;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, hex, op};

const SWORD: u32 = 20;
const STRONG_SWORD: u32 = 21;
const POTION: u32 = 30;
const ROCKET_BOOSTER: u32 = 16002900;

fn setup() -> TestWorld {
    let row = |id: u32, ty: &str, set: &[(usize, &str)]| {
        let mut f = vec!["0".to_string(); 171];
        f[0] = id.to_string();
        f[3] = format!("i{id}");
        f[5] = ty.into();
        f[32] = "0".into();
        f[33] = "0".into();
        for (i, v) in set {
            f[*i] = (*v).into();
        }
        f.join(",")
    };
    let wear: Vec<(usize, &str)> = (86..=91).map(|i| (i, "1")).chain([(102, "1")]).collect();
    let mut strong = wear.clone();
    strong.push((94, "5"));
    let csv = [
        row(10_000_000, "NONE", &[]),
        row(SWORD, "SWORD", &wear),
        row(STRONG_SWORD, "SWORD", &strong),
        row(POTION, "POTION", &[(17, "1")]),
        row(ROCKET_BOOSTER, "BACK_DEMON", &wear),
    ]
    .join("\n");
    let mut gd: GameData = fixture();
    gd.items.items.add_csv("t.csv", &csv, &Default::default());
    // transform 1 turns a SWORD into a STRONG_SWORD; transform 2 lists no material
    gd.items.transforms.parse("t.csv", &format!("TRANSFORM,1,{STRONG_SWORD}\n{SWORD}\nTRANSFORM,2,{STRONG_SWORD}\nTRANSFORM,3,{STRONG_SWORD},8b28\n{SWORD}\n"));
    lumeris_db::data::install(gd);
    TestWorld::new()
}

fn items() -> &'static ItemDb {
    &lumeris_db::data::gd().items.items
}

fn pc(t: &mut TestWorld, x: i16) -> (SessionId, ActorKey) {
    let (sid, k) = t.add_pc(FIXTURE_MAP, x, 1000);
    let p = t.w.pc_mut(k).unwrap();
    p.race = PcRace::Emil;
    p.gender = PcGender::Male;
    p.range = 1;
    p.invisible = false;
    for c in [ContainerType::Body, ContainerType::RightBag] {
        p.inventory.set_max_payload(c, 100_000);
        p.inventory.set_max_volume(c, 100_000);
    }
    t.sent(sid);
    (sid, k)
}

fn give(t: &mut TestWorld, k: ActorKey, c: ContainerType, id: u32, stack: u16) -> u32 {
    let mut it = items().new_item(id, true);
    it.stack = stack;
    t.w.pc_mut(k).unwrap().inventory.add_item(c, it, items()).unwrap().slot
}

fn ops(out: &[Vec<u8>]) -> Vec<u16> {
    out.iter().map(|p| op(p)).collect()
}

fn u32_at(p: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(p[at..at + 4].try_into().unwrap())
}

#[test]
fn packet_vectors() {
    setup();
    assert_eq!(pk::item_identify(5, true, true), hex("09 D1 00 00 00 05 00 00 00 21"));
    assert_eq!(pk::item_equip_error(-2, 1), hex("09 E8 FF FF FF FF FF FE 00 00 00 01"));
    assert_eq!(pk::item_equip_error(1, 1), hex("09 E8 FF FF FF FF FF 01 00 00 00 01"));
    assert_eq!(pk::item_equip(5, ContainerType::RightHand, 0, 2), hex("09 E8 00 00 00 05 0E 00 00 00 00 02"));
    assert_eq!(pk::container_change(5, -3, ContainerType::None), hex("09 E3 00 00 00 05 FD FF"));
    assert_eq!(pk::container_change(5, 0, ContainerType::Body), hex("09 E3 00 00 00 05 00 02"));
    assert_eq!(pk::item_info_end(), hex("02 03 02"));
    assert_eq!(pk::equip_repair_list(&[]), hex("13 BF 00 00 00 00 00 00 00 00 00 00 00"));
    assert_eq!(pk::equip_repair_list(&[5]), hex("13 BF 01 00 00 00 05 00 00 00 00 00 00 00 00 00 00"));
    assert_eq!(pk::item_change_result(-1), hex("1E C1 FF FF FF FF"));
    assert_eq!(pk::item_change_add(), hex("02 2D 03 27 74 27 75 27 76"));
    assert_eq!(pk::item_boost_panel(16000109, 3600), hex("06 5E 00 00 00 00 00 F4 24 6D 00 00 00 00 00 00 0E 10 00 01"));
    let mut p = lumeris_db::actor::ActorPc::new();
    p.actor_id = lumeris_db::ids::ActorId(1);
    let mut want = hex("09 E9 00 00 00 01 0E");
    want.resize(90, 0);
    for at in [63, 70, 77] {
        want[at] = 3;
    }
    assert_eq!(pk::actor_equip_update(&p, None, false, items()), want);
}

#[test]
fn detail_carriers() {
    setup();
    let mut it = Item { id: 10_000_000, stack: 3, identified: 1, name: "AB".into(), ..Item::default() };
    let tail = hex("00 03 03 41 42 00 00 FF FF FF FF 00 00 00");
    let add = pk::item_add(5, ContainerType::Body, &it, items());
    assert_eq!(add.len(), 219);
    assert_eq!(add[..24], hex("09 D4 D8 00 00 00 05 00 98 96 80 00 00 00 00 02 00 00 00 00 00 00 00 01")[..]);
    assert_eq!(add[73..75], [0, 3]);
    assert_eq!(add[205..], tail[..]);
    let info = pk::item_info(5, ContainerType::Body, &it, items());
    assert_eq!(info.len(), 220);
    assert_eq!(info[..4], hex("02 03 00 D8")[..]);
    assert_eq!(info[74..76], [0, 3]);
    assert_eq!(info[206..], tail[..]);
    let ware = pk::ware_item(7, 30, &it, items());
    assert_eq!((ware.len(), &ware[..16]), (219, &hex("09 F8 D8 00 00 00 07 00 98 96 80 00 00 00 00 1E")[..]));
    // unknown id: element/abnormal skipped but the initial length stays
    it.id = 99;
    let add = pk::item_add(5, ContainerType::Body, &it, items());
    let info = pk::item_info(5, ContainerType::Body, &it, items());
    assert_eq!((add.len(), info.len(), add[2]), (217, 218, 0xD6));
    assert_eq!(add[173..187], tail[..]);
    assert_eq!(info[174..188], tail[..]);
    assert!(add[187..].iter().all(|&b| b == 0));
}

#[test]
fn kuji_and_item_change_logic() {
    setup();
    let cum = [3, 20, 100];
    for (ran, want) in [(0, 0), (3, 0), (4, 1), (20, 1), (21, 2), (99, 2)] {
        assert_eq!(handlers::kuji_pick(&cum, ran), want, "ran {ran}");
    }
    let src = ItemData { atk1: 10, atk2: 12, atk3: 14, matk: 5, str: 1, mag: 2, int: 3, def: 4, mdef: 6, ..Default::default() };
    let n = handlers::change_product(&src, 10_000_000, 7);
    let s = n.stats;
    assert_eq!([s[15], s[1], s[2], s[3], s[20], s[9], s[21]], [15, 40, 42, 44, 65, 114, 126]);
    assert_eq!([s[11], s[5], s[4], s[6], s[7], s[12], s[13], s[14]], [15, 15, 18, 16, 17, 19, 20, 21]);
    assert_eq!((n.refine, n.durability, n.change_mode2), (1, 7, true));
}

#[test]
fn item_move_sub_sequences() {
    let mut t = setup();
    let (sid, k) = pc(&mut t, 1000);
    let at = |p: &[u8]| u32_at(p, 3);
    // full move, the new container index keeping the slot
    let s = give(&mut t, k, ContainerType::Body, POTION, 3);
    let it = t.w.pc(k).unwrap().inventory.get_item(s).cloned().unwrap();
    t.step(|w| equip::item_move_sub(w, k, &it, ContainerType::RightBag, 3));
    let out = t.sent(sid);
    assert!(ops(&out).starts_with(&[0x09CE, 0x09D4, 0x09E3, 0x0230]), "{:04X?}", ops(&out));
    assert_eq!((at(&out[1]), out[1][15], &out[1][73..75]), (s, 3, &[0u8, 3][..]));
    assert_eq!(out[2], pk::container_change(s, 0, ContainerType::RightBag));
    // partial move into a bag holding the same id: Stacked
    let s2 = give(&mut t, k, ContainerType::Body, POTION, 3);
    let it = t.w.pc(k).unwrap().inventory.get_item(s2).cloned().unwrap();
    t.step(|w| equip::item_move_sub(w, k, &it, ContainerType::RightBag, 1));
    let out = t.sent(sid);
    assert!(ops(&out).starts_with(&[0x09CF, 0x09CF, 0x0230]), "{:04X?}", ops(&out));
    assert_eq!(out[0], hex(&format!("09 CF {s2:08X} 00 02")));
    assert_eq!(out[1], hex(&format!("09 CF {s:08X} 00 04")));
    // full move into the stack: DELETE, count-update, item-add of the merge target
    let it = t.w.pc(k).unwrap().inventory.get_item(s2).cloned().unwrap();
    t.step(|w| equip::item_move_sub(w, k, &it, ContainerType::RightBag, 2));
    let out = t.sent(sid);
    assert!(ops(&out).starts_with(&[0x09CE, 0x09CF, 0x09D4, 0x0230]), "{:04X?}", ops(&out));
    assert_eq!(out[1], hex(&format!("09 CF {s:08X} 00 06")));
    assert_eq!((at(&out[2]), out[2][15], &out[2][73..75]), (s, 3, &[0u8, 6][..]));
}

#[test]
fn equip_and_unequip() {
    let mut t = setup();
    let (sid, k) = pc(&mut t, 1000);
    let (vid, _) = pc(&mut t, 1010);
    // requirement failure: Str 0 < 5 -> only the -16 result
    let s = give(&mut t, k, ContainerType::Body, STRONG_SWORD, 1);
    t.packet(sid, &hex(&format!("09 E7 {s:08X} 00"))).unwrap();
    assert_eq!(t.sent(sid), [hex("09 E8 FF FF FF FF FF F0 00 00 00 01")]);
    assert_eq!(t.w.pc(k).unwrap().inventory.equipment(EquipSlot::RightHand), None);
    // equip to RIGHT_HAND, the viewer sees the new look
    let s = give(&mut t, k, ContainerType::Body, SWORD, 1);
    t.packet(sid, &hex(&format!("09 E7 {s:08X} 00"))).unwrap();
    let out = t.sent(sid);
    // `calc_range` ran first: the sword's range (0) is in the result
    assert_eq!(out[0], pk::item_equip(s, ContainerType::RightHand, 0, 0));
    assert!(out.iter().any(|p| op(p) == 0x09E9));
    assert!(t.ops(vid).contains(&0x09E9));
    assert_eq!(t.w.pc(k).unwrap().inventory.equipment(EquipSlot::RightHand).map(|i| i.slot), Some(s));
    // move back to BODY: container-change then the unequip-done result
    t.packet(sid, &hex(&format!("09 E2 {s:08X} 02 00 01"))).unwrap();
    let out = t.sent(sid);
    let cc = out.iter().position(|p| *p == pk::container_change(s, 0, ContainerType::Body)).expect("container change");
    assert!(out[cc..].iter().any(|p| p.starts_with(&hex("09 E8 FF FF FF FF FF 01"))), "{out:02X?}");
    assert!(t.ops(vid).contains(&0x09E9));
    let inv = &t.w.pc(k).unwrap().inventory;
    assert_eq!((inv.equipment(EquipSlot::RightHand), inv.get_container_type(s)), (None, ContainerType::Body));
    // a target past the bags is refused, nothing moves
    t.packet(sid, &hex(&format!("09 E2 {s:08X} 0E 00 01"))).unwrap();
    assert_eq!(t.sent(sid), [pk::container_change(s, -3, ContainerType::None)]);
}

/// The Rocket Booster's rental starts on its first equip; from then on it cannot be dropped.
#[test]
fn first_equip_starts_rental() {
    let mut t = setup();
    let (sid, k) = pc(&mut t, 1000);
    let s = give(&mut t, k, ContainerType::Body, ROCKET_BOOSTER, 1);
    assert!(!t.w.pc(k).unwrap().inventory.get_item(s).unwrap().rental);
    t.packet(sid, &hex(&format!("09 E7 {s:08X} 00"))).unwrap();
    let it = t.w.pc(k).unwrap().inventory.get_item(s).cloned().unwrap();
    assert!(it.rental);
    let left = pk::rental_seconds_left(it.rental_time);
    assert!((30 * 86_400 - 5..=30 * 86_400).contains(&left), "{left}");
    assert!(ops(&t.sent(sid)).contains(&0x0203), "the client gets the started rental");
    // a second equip keeps the first expiry
    t.packet(sid, &hex(&format!("09 E2 {s:08X} 02 00 01"))).unwrap();
    t.packet(sid, &hex(&format!("09 E7 {s:08X} 00"))).unwrap();
    assert_eq!(t.w.pc(k).unwrap().inventory.get_item(s).unwrap().rental_time, it.rental_time);
    t.packet(sid, &hex(&format!("09 E2 {s:08X} 02 00 01"))).unwrap();
    t.sent(sid);
    t.packet(sid, &hex(&format!("07 D0 {s:08X} 00 01"))).unwrap();
    assert_eq!(t.sent(sid), [lumeris_map_core::packets::world::item::item_put_error(-17)]);
    assert!(t.w.pc(k).unwrap().inventory.get_item(s).is_some());
}

#[tokio::test(start_paused = true)]
async fn drop_and_pickup_with_viewer() {
    let mut t = setup();
    let (sid, k) = pc(&mut t, 1000);
    let (vid, _) = pc(&mut t, 1010);
    let s = give(&mut t, k, ContainerType::Body, POTION, 3);
    t.packet(sid, &hex(&format!("07 D0 {s:08X} 00 01"))).unwrap();
    let out = t.sent(sid);
    // APPEAR carries its 0x157C follow-up (map-world)
    assert!(ops(&out).starts_with(&[0x09CF, 0x07D5, 0x157C, 0x0230]), "{:04X?}", ops(&out));
    assert_eq!(out[0], hex(&format!("09 CF {s:08X} 00 02")));
    let appear = t.sent(vid).into_iter().find(|p| op(p) == 0x07D5).expect("viewer APPEAR");
    assert_eq!(appear, out[1]);
    let ground = u32_at(&appear, 2);
    // a stack-0 drop and a drop of a missing slot change nothing
    t.packet(sid, &hex(&format!("07 D0 {s:08X} 00 00"))).unwrap();
    t.packet(sid, &hex("07 D0 00 00 FF FF 00 01")).unwrap();
    assert!(t.sent(sid).is_empty());
    // pickup by the owner: the ground actor goes and the stack is back to 3
    t.packet(sid, &hex(&format!("07 E4 {ground:08X}"))).unwrap();
    assert!(t.sent(vid).iter().any(|p| op(p) == 0x07DF && u32_at(p, 2) == ground));
    assert_eq!(t.w.pc(k).unwrap().inventory.get_item(s).map(|i| i.stack), Some(3));
    // picking it again does nothing (already gone)
    t.packet(sid, &hex(&format!("07 E4 {ground:08X}"))).unwrap();
    assert_eq!(t.w.pc(k).unwrap().inventory.get_item(s).map(|i| i.stack), Some(3));
    // a second drop despawns after 60 s with looter 0xFFFFFFFF
    t.packet(sid, &hex(&format!("07 D0 {s:08X} 00 01"))).unwrap();
    let ground = t.sent(vid).into_iter().find(|p| op(p) == 0x07D5).map(|p| u32_at(&p, 2)).unwrap();
    t.sent(sid);
    t.advance(60_000).await;
    let gone = hex(&format!("07 DF {ground:08X} 01 FF FF FF FF"));
    assert!(t.sent(vid).contains(&gone));
    assert!(t.sent(sid).contains(&gone));
}

#[test]
fn review_security_fixes() {
    let mut t = setup();
    let (sid, k) = pc(&mut t, 1000);
    let (vid, _) = pc(&mut t, 1010);
    let (_, far) = pc(&mut t, 30000);
    let far_id = t.w.pc(far).unwrap().actor_id.0;
    // move of a worn item to target 0: no unequip side effect, only CAP, still worn
    let s = give(&mut t, k, ContainerType::Body, SWORD, 1);
    t.packet(sid, &hex(&format!("09 E7 {s:08X} 00"))).unwrap();
    t.sent(sid);
    t.sent(vid);
    t.packet(sid, &hex(&format!("09 E2 {s:08X} 00 00 01"))).unwrap();
    assert_eq!(ops(&t.sent(sid)), [0x0230]);
    assert_eq!(t.w.pc(k).unwrap().inventory.equipment(EquipSlot::RightHand).map(|i| i.slot), Some(s));
    // a failed equip move (golem warehouse item) grants nothing and shows nothing
    t.packet(sid, &hex(&format!("09 E2 {s:08X} 02 00 01"))).unwrap();
    let g = give(&mut t, k, ContainerType::GolemWarehouse, SWORD, 1);
    t.sent(vid);
    t.packet(sid, &hex(&format!("09 E7 {g:08X} 00"))).unwrap();
    assert!(!t.ops(vid).contains(&0x09E9));
    assert_eq!(t.w.pc(k).unwrap().inventory.equipment(EquipSlot::RightHand), None);
    // a transformed original stays locked: it cannot be dropped
    let p = give(&mut t, k, ContainerType::Body, POTION, 2);
    t.w.pc_mut(k).unwrap().inventory.get_item_mut(p).unwrap().change_mode = true;
    t.sent(sid);
    t.packet(sid, &hex(&format!("07 D0 {p:08X} 00 01"))).unwrap();
    assert!(t.sent(sid).is_empty());
    assert_eq!(t.w.pc(k).unwrap().inventory.get_item(p).map(|i| i.stack), Some(2));
    // a stack-0 dummy cannot be transformed
    let d = give(&mut t, k, ContainerType::Body, SWORD, 0);
    t.packet(sid, &hex(&format!("1E BE 00 00 00 01 00 {d:08X}"))).unwrap();
    assert_eq!(t.sent(sid), [pk::item_change_result(-1)]);
    // item use on an actor out of sight does nothing
    t.w.pc_mut(k).unwrap().inventory.get_item_mut(p).unwrap().change_mode = false;
    t.packet(sid, &hex(&format!("09 C4 {p:08X} {far_id:08X} 00 00"))).unwrap();
    assert!(t.sent(sid).is_empty());
    let me = t.w.pc(k).unwrap().actor_id.0;
    t.packet(sid, &hex(&format!("09 C4 {p:08X} {me:08X} 00 00"))).unwrap();
    assert!(!t.sent(sid).is_empty());
}

/// A DEM fits a bag item into its parts container and takes it back to BODY.
#[test]
fn dem_parts_equip_and_unequip() {
    let mut t = setup();
    let (sid, k) = pc(&mut t, 0);
    t.w.pc_mut(k).unwrap().race = PcRace::Dem;
    let slot = give(&mut t, k, ContainerType::Body, SWORD, 1);
    t.step(|w| lumeris_map_core::content::dem::parts_equip(w, k, slot));
    let out = t.sent(sid);
    let p = t.w.pc(k).unwrap();
    assert_eq!(p.inventory.get_container_type(slot), ContainerType::RightHand2, "{:04X?}", ops(&out));
    assert!(p.inventory.equipment(EquipSlot::RightHand).is_none());
    assert_eq!(out[0], pk::item_equip(slot, ContainerType::RightHand, 2, 1));
    // an equipped (non-bag) item cannot be fitted again
    t.step(|w| lumeris_map_core::content::dem::parts_equip(w, k, slot));
    assert!(t.sent(sid).is_empty());
    t.step(|w| lumeris_map_core::content::dem::parts_unequip(w, k, slot));
    let out = t.sent(sid);
    assert_eq!(out[0], pk::container_change(slot, 0, ContainerType::Body));
    assert_eq!(t.w.pc(k).unwrap().inventory.get_container_type(slot), ContainerType::Body);
}

/// security: item change needs a listed material in a bag; the original is then locked against every removal
/// and move until the product is cancelled, which restores exactly that one item.
#[test]
fn transform_locks_the_original() {
    let mut t = setup();
    let (sid, k) = pc(&mut t, 1000);
    let change = |t: &mut TestWorld, id: u32, slot: u32| {
        t.packet(sid, &hex(&format!("1E BE {id:08X} 00 {slot:08X}"))).unwrap();
        t.sent(sid)
    };
    let s = give(&mut t, k, ContainerType::Body, SWORD, 1);
    // a transform without materials and a worn material are refused
    assert_eq!(change(&mut t, 2, s), [pk::item_change_result(-1)]);
    t.packet(sid, &hex(&format!("09 E7 {s:08X} 00"))).unwrap();
    t.sent(sid);
    assert_eq!(change(&mut t, 1, s), [pk::item_change_result(-1)]);
    t.packet(sid, &hex(&format!("09 E2 {s:08X} 02 00 01"))).unwrap();
    assert!(t.w.pc(k).unwrap().inventory.get_container_type(s).is_bag());
    t.sent(sid);
    // the bag material transforms and is locked
    assert_ne!(change(&mut t, 1, s), [pk::item_change_result(-1)]);
    let inv = &t.w.pc(k).unwrap().inventory;
    assert!(inv.get_item(s).unwrap().change_mode);
    let product = inv.get_item_by(STRONG_SWORD, lumeris_db::item::SearchType::ItemId).unwrap().slot;
    // security: a second transform is refused while one is active
    let s2 = give(&mut t, k, ContainerType::Body, SWORD, 1);
    assert_eq!(change(&mut t, 1, s2), [pk::item_change_result(-1)]);
    assert!(!t.w.pc(k).unwrap().inventory.get_item(s2).unwrap().change_mode);
    lumeris_map_core::item::delete_item(&mut t.w, k, s2, 1, false);
    t.sent(sid);
    assert_eq!(lumeris_map_core::item::delete_item(&mut t.w, k, s, 1, false), 0);
    assert!(lumeris_map_core::item::delete_item_id(&mut t.w, k, SWORD, 1, false).is_none());
    t.packet(sid, &hex(&format!("09 E7 {s:08X} 00"))).unwrap();
    assert_eq!(t.w.pc(k).unwrap().inventory.equipment(EquipSlot::RightHand), None);
    assert!(t.w.pc(k).unwrap().inventory.get_item(s).is_some());
    // security: the product cannot leave the character (dropped, it could be cancelled by another one against
    // a pricier original of theirs)
    t.packet(sid, &hex(&format!("07 D0 {product:08X} 00 01"))).unwrap();
    assert!(t.w.pc(k).unwrap().inventory.get_item(product).is_some());
    t.sent(sid);
    // cancelling through a non-product slot does nothing; the product restores the one original
    let other = give(&mut t, k, ContainerType::Body, POTION, 1);
    t.packet(sid, &hex(&format!("1E C0 {other:08X}"))).unwrap();
    assert!(t.w.pc(k).unwrap().inventory.get_item(s).unwrap().change_mode);
    t.packet(sid, &hex(&format!("1E C0 {product:08X}"))).unwrap();
    let inv = &t.w.pc(k).unwrap().inventory;
    assert!(!inv.get_item(s).unwrap().change_mode);
    assert!(inv.get_item(product).is_none());
    t.packet(sid, &hex(&format!("1E C0 {product:08X}"))).unwrap();
    assert_eq!(lumeris_map_core::item::delete_item(&mut t.w, k, s, 1, false), 1);
}

/// security: `delete_item` reports what really left, so callers credit no more than that.
#[test]
fn delete_reports_removed_count() {
    let mut t = setup();
    let (_, k) = pc(&mut t, 1000);
    let p = give(&mut t, k, ContainerType::Body, POTION, 3);
    assert_eq!(lumeris_map_core::item::delete_item(&mut t.w, k, p, 2, false), 2);
    assert_eq!(lumeris_map_core::item::delete_item(&mut t.w, k, p, 5, false), 1);
    assert_eq!(lumeris_map_core::item::delete_item(&mut t.w, k, p, 1, false), 0);
}

/// security: a transform with a condition flag is refused until the character has unlocked that flag.
#[test]
fn gated_transform_needs_its_flag() {
    let mut t = setup();
    let (sid, k) = pc(&mut t, 0);
    let s = give(&mut t, k, ContainerType::Body, SWORD, 1);
    t.sent(sid);
    t.packet(sid, &hex(&format!("1E BE 00 00 00 03 00 {s:08X}"))).unwrap();
    assert_eq!(t.sent(sid), [pk::item_change_result(-1)]);
    assert!(!t.w.pc(k).unwrap().inventory.get_item(s).unwrap().change_mode);
    let key = lumeris_map_core::item::handlers::transform_flag_key(0x8b28);
    t.w.pc_mut(k).unwrap().c_int.0.insert(key, 1);
    t.packet(sid, &hex(&format!("1E BE 00 00 00 03 00 {s:08X}"))).unwrap();
    assert_ne!(t.sent(sid), [pk::item_change_result(-1)]);
    assert!(t.w.pc(k).unwrap().inventory.get_item(s).unwrap().change_mode);
}
