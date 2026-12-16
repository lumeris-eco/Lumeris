//! Chat and social handler vectors and scenarios (party across two maps, trade, shop, bond, abyss, pprotect, ring)
//! plus the 0xFFF3 whisper through a fake login link.

mod common;

use std::sync::Once;

use lumeris_db::ids::{ActorKey, CharId, PartyId, RingId};
use lumeris_db::item::ContainerType;
use lumeris_db::social::{Party, Ring};
use lumeris_lib::Packet;
use lumeris_map_core::SessionId;
use lumeris_map_core::social::{self, party, ring};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, hex};

const SECOND_MAP: u32 = 10023100;
const APPLE: u32 = 9_100_001;

fn tw() -> TestWorld {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let mut gd = fixture();
        let mut info = gd.maps.get(FIXTURE_MAP).cloned().unwrap();
        info.id = SECOND_MAP;
        gd.maps.maps.insert(SECOND_MAP, info);
        let mut f = vec!["0".to_string(); 180];
        f[0] = APPLE.to_string();
        f[5] = "USE".into();
        gd.items.items.add_csv("t.csv", &f.join(","), &Default::default());
        lumeris_db::data::install(gd);
    });
    TestWorld::new()
}

/// A PC with its enter-map packets drained.
fn add(t: &mut TestWorld, map: u32, x: i16, y: i16) -> (SessionId, ActorKey) {
    let r = t.add_pc(map, x, y);
    t.w.actor_mut(r.1).unwrap().invisible = false;
    t.sent(r.0);
    r
}

/// Sets the gold and drains the gold-update it posts.
fn set_gold(t: &mut TestWorld, (s, k): (SessionId, ActorKey), g: i64) {
    t.w.pc_mut(k).unwrap().set_gold(g);
    t.step(|w| w.flush_events());
    t.sent(s);
}

fn char_of(t: &TestWorld, k: ActorKey) -> CharId {
    t.w.pc(k).unwrap().char_id
}

fn with_id(op: &str, id: u32) -> Vec<u8> {
    let mut v = hex(op);
    v.extend_from_slice(&id.to_be_bytes());
    v
}

fn ops_of(p: &[Vec<u8>]) -> Vec<u16> {
    p.iter().map(|b| u16::from_be_bytes([b[0], b[1]])).collect()
}

/// A, B form a party through invite + answer; the DB insert is simulated with id 7.
fn make_party(t: &mut TestWorld, a: (SessionId, ActorKey), b: (SessionId, ActorKey)) {
    let (ca, cb) = (char_of(t, a.1), char_of(t, b.1));
    t.packet(a.0, &with_id("19 C9", cb.0)).unwrap();
    assert_eq!(t.sent(b.0), vec![hex(&format!("19 CA {:08X} 04 70 63 {:02X} 00 01 00", ca.0, 0x30 + ca.0))]);
    assert_eq!(t.sent(a.0), vec![hex("19 CC 00 00 00 00")]);
    t.step(|w| party::invite_answer(w, b.0, &mut Packet::from_data(with_id("19 CB", ca.0)))).unwrap();
    let p = Party { id: PartyId(7), name: "New Party".into(), leader: ca, ..Party::default() };
    t.step(|w| party::party_created(w, p, Some(cb)));
}

#[test]
fn party_across_two_maps() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, SECOND_MAP, 200, 200);
    let (ca, cb) = (char_of(&t, a.1), char_of(&t, b.1));
    make_party(&mut t, a, b);
    assert_eq!(t.w.pc(a.1).unwrap().party_id, Some(PartyId(7)));
    assert_eq!(t.w.pc(b.1).unwrap().party_id, Some(PartyId(7)));
    // B (other map) got A's member info with A's map id
    let got = t.sent(b.0);
    let pos = got.iter().find(|p| p[..2] == [0x19, 0xF0] && p[6..10] == ca.0.to_be_bytes()).unwrap();
    assert_eq!(pos[10..14], FIXTURE_MAP.to_be_bytes());
    assert!(ops_of(&got).contains(&0x19DC));
    t.sent(a.0);
    // party chat crosses maps
    t.packet(a.0, &hex("04 06 02 41 00 03 68 69 00")).unwrap();
    assert_eq!(t.sent(b.0), vec![hex("04 07 04 70 63 31 00 03 68 69 00")]);
    assert_eq!(t.ops(a.0), [0x0407]);
    // position push to the member on the other map
    t.step(|w| party::update_member_position(w, ca));
    assert_eq!(t.ops(b.0), [0x19F0]);
    // B quits -> DELETE(2) to B, MEMBER(-1) to A, then the 1-member party is dismissed
    t.packet(b.0, &hex("19 CD 00 00 00 00")).unwrap();
    let gb = t.sent(b.0);
    assert_eq!(gb.first().unwrap(), &hex("19 DD 00 00 00 07 0A 4E 65 77 20 50 61 72 74 79 00 00 00 00 02"));
    assert_eq!(gb.last().unwrap(), &hex("19 CE 00 00 00 00"));
    let ga = t.sent(a.0);
    assert!(ga.contains(&hex(&format!("19 E1 FF FF FF FF {:08X} 01 00 00", cb.0))));
    assert!(ga.iter().any(|p| p[..2] == [0x19, 0xDD] && p[p.len() - 1] == 1));
    assert!(t.w.social.parties.is_empty());
    assert_eq!((t.w.pc(a.1).unwrap().party_id, t.w.pc(b.1).unwrap().party_id), (None, None));
}

/// pc-info: the party name and leader flag come from the live party.
#[test]
fn pc_info_shows_party() {
    use lumeris_map_core::packets::pc::info::{PcInfoCtx, actor_pc_info};
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    make_party(&mut t, a, b);
    let items = &lumeris_db::data::gd().items.items;
    for (k, lead) in [(a.1, true), (b.1, false)] {
        let cx = PcInfoCtx {
            party: Some(("New Party".into(), lead)),
            ring_leader: false,
            shop_title: None,
            ride_pet: false,
            marionette_pict: None,
        };
        let want = actor_pc_info(t.w.pc(k).unwrap(), &cx, items);
        assert_eq!(lumeris_map_core::pc::view::pc_info_packet(&t.w, k), Some(want));
    }
}

/// A buff change of a party member also sends party-member-buff to the other members.
#[test]
fn buff_change_sends_party_member_buff() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let c = add(&mut t, FIXTURE_MAP, 100, 100);
    make_party(&mut t, a, b);
    t.sent(b.0);
    t.sent(c.0);
    t.step(|w| lumeris_map_core::world::pc_view::on_actor_change_buff(w, b.0, a.1, None));
    let got = t.sent(b.0);
    assert_eq!(ops_of(&got), [0x157C, 0x19FA]);
    let mut want = hex("19 FA 00 00 00 00");
    want.extend_from_slice(&char_of(&t, a.1).0.to_be_bytes());
    want.resize(58, 0);
    assert_eq!(got[1], want);
    t.step(|w| lumeris_map_core::world::pc_view::on_actor_change_buff(w, c.0, a.1, None));
    assert_eq!(ops_of(&t.sent(c.0)), [0x157C], "not a member");
}

#[test]
fn party_invite_target_in_party() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let c = add(&mut t, FIXTURE_MAP, 100, 100);
    make_party(&mut t, a, b);
    t.sent(b.0);
    t.sent(c.0);
    let cb = char_of(&t, b.1);
    t.packet(c.0, &with_id("19 C9", cb.0)).unwrap();
    assert_eq!(t.sent(c.0), vec![hex("19 CC FF FF FF F6")]);
    assert!(t.sent(b.0).is_empty());
}

#[test]
fn party_answer_needs_invitation() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let ca = char_of(&t, a.1);
    t.step(|w| party::invite_answer(w, b.0, &mut Packet::from_data(with_id("19 CB", ca.0)))).unwrap();
    assert!(t.w.social.parties.is_empty());
    assert!(t.sent(a.0).is_empty());
}

fn give(t: &mut TestWorld, k: ActorKey, id: u32, stack: u16) -> u32 {
    let items = &lumeris_db::gd().items.items;
    let mut it = items.new_item(id, true);
    it.stack = stack;
    t.w.pc_mut(k).unwrap().inventory.add_item(ContainerType::Body, it, items).unwrap().slot
}

fn trade_items(slot: u32, count: u16, gold: u32) -> Vec<u8> {
    let mut v = hex("0A 1B 01");
    v.extend_from_slice(&slot.to_be_bytes());
    v.push(0);
    v.extend_from_slice(&count.to_be_bytes());
    v.extend_from_slice(&[0, 0, 0, 0]);
    v.extend_from_slice(&gold.to_be_bytes());
    v
}

/// A and B open a trade; returns (A, B).
fn open_trade(t: &mut TestWorld) -> ((SessionId, ActorKey), (SessionId, ActorKey)) {
    let a = add(t, FIXTURE_MAP, 100, 100);
    let b = add(t, FIXTURE_MAP, 120, 100);
    t.w.pc_mut(a.1).unwrap().can_trade = true;
    t.w.pc_mut(b.1).unwrap().can_trade = true;
    set_gold(t, a, 1000);
    set_gold(t, b, 50);
    let bid = t.w.pc(b.1).unwrap().actor_id.0;
    t.packet(a.0, &with_id("0A 0A", bid)).unwrap();
    assert_eq!(t.sent(a.0).last().unwrap(), &hex("0A 0B 00"));
    assert_eq!(t.ops(b.0), [0x0A0C]);
    t.packet(b.0, &hex("0A 0D 01")).unwrap();
    assert_eq!(t.ops(b.0), [0x0A0F, 0x0A19]);
    assert_eq!(t.ops(a.0), [0x0A0F, 0x0A19]);
    (a, b)
}

fn confirm_perform(t: &mut TestWorld, a: SessionId, b: SessionId) {
    for s in [a, b] {
        t.packet(s, &hex("0A 14 01")).unwrap();
    }
    for s in [a, b] {
        t.packet(s, &hex("0A 15 01")).unwrap();
    }
}

#[test]
fn trade_end_to_end() {
    let mut t = tw();
    let (a, b) = open_trade(&mut t);
    let slot = give(&mut t, a.1, APPLE, 3);
    t.packet(a.0, &trade_items(slot, 2, 100)).unwrap();
    let got = t.sent(b.0);
    assert_eq!(ops_of(&got), [0x0A20, 0x0A1E, 0x0A1F, 0x0A21]);
    assert_eq!(got[2], hex("0A 1F 00 00 00 00 00 00 00 64"));
    assert_eq!(got[1][7..11], APPLE.to_be_bytes());
    t.packet(b.0, &hex("0A 1B 00 00 00 00 00 00 00 00 00 00")).unwrap();
    t.sent(a.0);
    confirm_perform(&mut t, a.0, b.0);
    assert!(t.ops(a.0).contains(&0x0A1C));
    assert!(t.ops(b.0).contains(&0x0A1C));
    assert_eq!((t.w.pc(a.1).unwrap().gold(), t.w.pc(b.1).unwrap().gold()), (900, 150));
    assert!(t.w.session(a.0).unwrap().social.trade.target.is_none());
}

#[test]
fn trade_revalidates_at_perform() {
    let mut t = tw();
    let (a, b) = open_trade(&mut t);
    let slot = give(&mut t, a.1, APPLE, 3);
    t.packet(a.0, &trade_items(slot, 2, 0)).unwrap();
    // the item is consumed between trade-item and PERFORM
    let items = &lumeris_db::gd().items.items;
    t.w.pc_mut(a.1).unwrap().inventory.delete_item(slot, 3, items);
    t.sent(a.0);
    t.sent(b.0);
    confirm_perform(&mut t, a.0, b.0);
    assert!(!t.ops(a.0).contains(&0x0A1C));
    assert!(!t.ops(b.0).contains(&0x0A1C));
    assert!(t.w.session(b.0).unwrap().social.trade.target.is_none());
}

#[test]
fn trade_duplicate_slot_capped_and_gold_checked() {
    let mut t = tw();
    let (a, b) = open_trade(&mut t);
    let slot = give(&mut t, a.1, APPLE, 3);
    // the same slot twice, 3 + 3 of a stack of 3: the second entry is refused
    let mut p = hex("0A 1B 02");
    p.extend_from_slice(&slot.to_be_bytes());
    p.extend_from_slice(&slot.to_be_bytes());
    p.extend_from_slice(&[0, 0, 3, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0]);
    t.packet(a.0, &p).unwrap();
    assert_eq!(ops_of(&t.sent(b.0)), [0x0A20, 0x0A1E, 0x0A1F, 0x0A21]);
    // gold above the balance: perform does nothing
    t.packet(a.0, &trade_items(slot, 1, 5000)).unwrap();
    t.sent(a.0);
    t.sent(b.0);
    confirm_perform(&mut t, a.0, b.0);
    assert!(!t.ops(a.0).contains(&0x0A1C));
    assert_eq!(t.w.pc(a.1).unwrap().gold(), 1000);
}

#[test]
fn trade_cancel_and_disconnect() {
    let mut t = tw();
    let (a, b) = open_trade(&mut t);
    t.packet(a.0, &hex("0A 16")).unwrap();
    assert_eq!(t.ops(a.0), [0x0A1C]);
    assert_eq!(t.ops(b.0), [0x0A1C]);
    let bid = t.w.pc(b.1).unwrap().actor_id.0;
    t.packet(a.0, &with_id("0A 0A", bid)).unwrap();
    t.packet(b.0, &hex("0A 0D 01")).unwrap();
    t.sent(b.0);
    t.step(|w| social::on_logout(w, a.0)).unwrap();
    assert_eq!(t.ops(b.0), [0x0A1C]);
}

#[test]
fn trade_self_request_dropped() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(a.1).unwrap().can_trade = true;
    let id = t.w.pc(a.1).unwrap().actor_id.0;
    t.packet(a.0, &with_id("0A 0A", id)).unwrap();
    assert!(t.sent(a.0).is_empty());
}

#[test]
fn shop_buy_second_entry_over_stock_moves_nothing() {
    let mut t = tw();
    let s = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let s1 = give(&mut t, s.1, APPLE, 5);
    let s2 = give(&mut t, s.1, APPLE, 1);
    for (slot, n) in [(s1, 5), (s2, 1)] {
        let e = lumeris_db::actor::PlayerShopItem { inventory_id: slot, item_id: APPLE, count: n, price: 10 };
        t.w.pc_mut(s.1).unwrap().player_shop_list.insert(slot, e);
    }
    set_gold(&mut t, b, 1000);
    let sid_actor = t.w.pc(s.1).unwrap().actor_id.0;
    let mut p = with_id("19 1A", sid_actor);
    p.push(2);
    p.extend_from_slice(&s1.to_be_bytes());
    p.extend_from_slice(&s2.to_be_bytes());
    p.extend_from_slice(&[0, 0, 2, 0, 2, 2]);
    t.packet(b.0, &with_id("19 00", sid_actor)).unwrap();
    t.sent(b.0);
    t.packet(b.0, &p).unwrap();
    assert_eq!(t.sent(b.0), vec![hex("19 1B FF FF FF FB")]);
    let items = &t.w.pc(s.1).unwrap().inventory;
    assert_eq!(items.get_item(s1).unwrap().stack, 5);
    assert_eq!(t.w.pc(b.1).unwrap().gold(), 1000);
}

#[test]
fn shop_buy_one_entry() {
    let mut t = tw();
    let s = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let slot = give(&mut t, s.1, APPLE, 5);
    let e = lumeris_db::actor::PlayerShopItem { inventory_id: slot, item_id: APPLE, count: 5, price: 10 };
    t.w.pc_mut(s.1).unwrap().player_shop_list.insert(slot, e);
    set_gold(&mut t, b, 1000);
    let sa = t.w.pc(s.1).unwrap().actor_id.0;
    let mut p = with_id("19 1A", sa);
    p.push(1);
    p.extend_from_slice(&slot.to_be_bytes());
    p.extend_from_slice(&[0, 0, 2, 2]);
    t.packet(b.0, &with_id("19 00", sa)).unwrap();
    t.sent(s.0);
    t.sent(b.0);
    t.packet(b.0, &p).unwrap();
    let got = t.sent(b.0);
    assert!(got.contains(&hex(&format!("19 0F {slot:08X} 00 03 00 00 00 00 00 00 00 0A"))));
    assert_eq!(t.w.pc(s.1).unwrap().inventory.get_item(slot).unwrap().stack, 3);
    assert_eq!((t.w.pc(b.1).unwrap().gold(), t.w.pc(s.1).unwrap().gold()), (980, 20));
    assert_eq!(t.w.pc(s.1).unwrap().player_shop_list.get(&slot).unwrap().count, 3);
}

#[test]
fn chat_motion_and_expression_vectors() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let id = t.w.pc(a.1).unwrap().actor_id.0;
    t.sent(a.0);
    t.packet(a.0, &hex("12 1B 00 87 01")).unwrap();
    assert_eq!(t.sent(a.0), vec![hex(&format!("12 1C {id:08X} 00 87 01 00 00 00 00 00"))]);
    assert!(t.w.pc(a.1).unwrap().motion_loop);
    t.packet(a.0, &hex("1D 0B 03 01")).unwrap();
    assert_eq!(t.sent(a.0), vec![hex(&format!("1D 0C {id:08X} 03 00 00"))]);
    t.packet(a.0, &hex("03 E8 03 68 69 00")).unwrap();
    assert_eq!(t.sent(a.0), vec![hex(&format!("03 E9 {id:08X} 03 68 69 00"))]);
    t.packet(a.0, &hex("04 1A 03 61 62 00")).unwrap();
    assert_eq!(t.sent(a.0), vec![hex(&format!("04 1B {id:08X} 03 61 62 00"))]);
}

#[test]
fn bond_master_invites_pupil() {
    let mut t = tw();
    let m = add(&mut t, FIXTURE_MAP, 100, 100);
    let p = add(&mut t, FIXTURE_MAP, 100, 100);
    for k in [m.1, p.1] {
        let pc = t.w.pc_mut(k).unwrap();
        pc.can_mentor = true;
        pc.pupilin_limit = 1;
    }
    t.w.pc_mut(m.1).unwrap().set_level(60);
    t.w.pc_mut(p.1).unwrap().set_level(10);
    t.step(|w| w.flush_events());
    t.sent(m.0);
    t.sent(p.0);
    let (cm, cp) = (char_of(&t, m.1), char_of(&t, p.1));
    // a crafted answer without invitation is ignored
    let mut ans = hex("1F E3 00");
    ans.extend_from_slice(&cm.0.to_be_bytes());
    t.packet(p.0, &ans).unwrap();
    assert_eq!(t.w.pc(p.1).unwrap().master, 0);
    t.packet(m.0, &with_id("1F E0", cp.0)).unwrap();
    assert_eq!(t.sent(m.0), vec![hex("1F E1 FF FF FF F5")]);
    assert_eq!(t.sent(p.0), vec![hex(&format!("1F E2 {:08X}", cm.0))]);
    t.packet(p.0, &ans).unwrap();
    let gm = t.sent(m.0);
    assert_eq!(gm.last().unwrap(), &hex("1F E1 00 00 00 00"));
    assert!(ops_of(&gm).contains(&0x1FEC));
    assert!(ops_of(&t.sent(p.0)).contains(&0x1FEA));
    assert_eq!(t.w.pc(p.1).unwrap().master, cm.0);
    assert_eq!(t.w.pc(m.1).unwrap().pupilins, vec![cp.0]);
}

#[test]
fn bond_answer_parse_vector() {
    let r = social::bond::parse_answer(&mut Packet::from_data(hex("1F E3 01 00 00 00 07"))).unwrap();
    assert_eq!(r, (true, 7));
}

#[test]
fn abyss_join_always_minus_4() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(a.1).unwrap().abyss_floor = 1;
    t.packet(a.0, &hex("22 E9 01 54 00 00 00 01 05 0A")).unwrap();
    assert_eq!(t.sent(a.0), vec![hex("22 EA 00")]);
    let ca = char_of(&t, a.1);
    let mut p = with_id("22 EC 00", ca.0);
    p.push(0);
    t.packet(b.0, &p).unwrap();
    assert_eq!(t.sent(b.0), vec![hex("22 ED FC 00 00 00 00 00 00 00")]);
    t.packet(a.0, &hex("22 F4")).unwrap();
    assert_eq!(t.sent(a.0), vec![hex("22 F5 00 02 54 00")]);
    assert!(t.w.social.teams.is_empty());
}

#[test]
fn pprotect_join_wrong_then_right_password() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let (ca, cb) = (char_of(&t, a.1), char_of(&t, b.1));
    t.packet(a.0, &hex("23 61 02 52 00 02 4D 00 03 70 77 00 00 00 2E E0 04")).unwrap();
    assert_eq!(ops_of(&t.sent(a.0)), [0x2362, 0x236D]);
    t.packet(b.0, &hex("23 67 00 00 00 01 03 78 78 00")).unwrap();
    assert_eq!(t.sent(b.0), vec![hex("23 68 FB 00 00 00 FF")]);
    t.packet(b.0, &hex("23 67 00 00 00 01 03 70 77 00")).unwrap();
    assert_eq!(t.sent(a.0), vec![hex(&format!("23 6D {:08X} 01 04 70 63 {:02X} 00 00 00 00 00 00 00 00 00 00", cb.0, 0x30 + cb.0))]);
    let gb = t.sent(b.0);
    assert_eq!(ops_of(&gb), [0x236D, 0x236D, 0x2368]);
    assert_eq!(gb[0][2..7], [ca.0.to_be_bytes().as_slice(), &[0]].concat()[..]);
    assert_eq!(gb[2], hex("23 68 00 02 52 00 03 70 77 00 01 00"));
    // the leader leaves: the room goes and B does not point at it
    t.packet(a.0, &hex("23 69")).unwrap();
    assert_eq!(t.sent(b.0), vec![hex("23 6C 00 02 52 00")]);
    assert!(t.w.session(b.0).unwrap().social.pprotect.is_none());
}

#[test]
fn ring_invite_fixed_path() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(b.1).unwrap().can_ring = true;
    let (ca, cb) = (char_of(&t, a.1), char_of(&t, b.1));
    let mut r = Ring { id: RingId(5), name: "R".into(), fame: 0, ..Ring::default() };
    r.leader = ca;
    t.step(|w| ring::ring_created(w, a.0, r)).unwrap();
    assert_eq!(t.w.pc(a.1).unwrap().ring_id, Some(RingId(5)));
    t.sent(a.0);
    t.sent(b.0);
    t.packet(a.0, &with_id("1A AE", cb.0)).unwrap();
    let got = t.sent(a.0);
    // the fixture has no RingFame rows: max members 0 -> full (-10); B is in no ring, so it is not -4
    assert_eq!(got, vec![hex("1A B3 FF FF FF F6")]);
}

/// Security: accepting X's invitation does not join the ring of Y, whose later invite overwrites ring_partner.
#[test]
fn ring_answer_is_tied_to_the_answered_inviter() {
    let mut t = tw();
    let [x, y, v] = [0; 3].map(|_| add(&mut t, FIXTURE_MAP, 100, 100));
    let [cx, cy] = [x, y].map(|p| char_of(&t, p.1));
    for (p, ch, id) in [(x, cx, 7), (y, cy, 8)] {
        let r = Ring { id: RingId(id), name: "R".into(), leader: ch, ..Ring::default() };
        t.step(|w| ring::ring_created(w, p.0, r)).unwrap();
    }
    t.sent(v.0);
    // Y's invite replaced X's pending one; V accepts X's popup
    t.w.session_mut(v.0).unwrap().social.ring_partner = Some(cy);
    t.packet(v.0, &with_id("1A B8", cx.0)).unwrap();
    // -2 (no matching invitation); resolving Y's ring instead would answer -12 here (the fixture ring is full)
    assert_eq!(t.sent(v.0), vec![hex("1A B3 FF FF FF FE")]);
    // the answered inviter still resolves
    t.w.session_mut(v.0).unwrap().social.ring_partner = Some(cx);
    t.packet(v.0, &with_id("1A B8", cx.0)).unwrap();
    assert_eq!(t.sent(v.0), vec![hex("1A B3 FF FF FF F4")]);
}

/// Security: a kicker cannot remove the leader; a 2nd master cannot touch the leader, itself or master bits.
#[test]
fn ring_rights_cannot_take_over() {
    use lumeris_db::bitmask::BitMask;
    use lumeris_db::social::MemberRef;
    let mut t = tw();
    let [a, b, c] = [0; 3].map(|_| add(&mut t, FIXTURE_MAP, 100, 100));
    let [ca, cb, cc] = [a, b, c].map(|p| char_of(&t, p.1));
    let mut r = Ring { id: RingId(6), name: "R".into(), leader: ca, ..Ring::default() };
    for (i, (ch, right)) in [(ca, 0x1F), (cb, 0x02 | 0x08), (cc, 0)].into_iter().enumerate() {
        let key = 8 + i as i32;
        r.members.insert(key, MemberRef { char_id: ch, ..Default::default() });
        r.rights.insert(key, BitMask { value: right });
    }
    t.w.social.rings.insert(RingId(6), r);
    for p in [a, b, c] {
        t.w.pc_mut(p.1).unwrap().ring_id = Some(RingId(6));
    }
    let right = |t: &TestWorld, k: i32| t.w.social.rings[&RingId(6)].rights[&k].value;
    let set = |t: &mut TestWorld, s: SessionId, target: CharId, v: i32| {
        let mut d = with_id("1A D6", target.0);
        d.extend_from_slice(&v.to_be_bytes());
        t.packet(s, &d).unwrap();
    };
    // B (2nd master + kick) kicks the leader: refused
    t.packet(b.0, &with_id("1A C2", ca.0)).unwrap();
    assert!(t.w.social.rings[&RingId(6)].is_member(ca));
    // B strips the leader, raises itself, grants master to C: all refused
    set(&mut t, b.0, ca, 0);
    set(&mut t, b.0, cb, 0x1F);
    set(&mut t, b.0, cc, 0x01);
    assert_eq!((right(&t, 8), right(&t, 9), right(&t, 10)), (0x1F, 0x0A, 0));
    // B may still give C ordinary rights; the leader may grant 2nd master
    set(&mut t, b.0, cc, 0x04);
    assert_eq!(right(&t, 10), 0x04);
    set(&mut t, a.0, cc, 0x06);
    assert_eq!(right(&t, 10), 0x06);
    // B cannot kick the other 2nd master, only the leader could
    t.packet(b.0, &with_id("1A C2", cc.0)).unwrap();
    assert!(t.w.social.rings[&RingId(6)].is_member(cc));
    // B can kick an ordinary member
    set(&mut t, a.0, cc, 0x04);
    t.packet(b.0, &with_id("1A C2", cc.0)).unwrap();
    assert!(!t.w.social.rings[&RingId(6)].is_member(cc));
}

/// Security: only the named member near the master can accept the master role, once; an election blocks
/// handover and dissolution, and a candidate wins only with more than half of the members when the vote ends.
#[test]
fn ring_master_handover_and_election() {
    use lumeris_db::bitmask::BitMask;
    use lumeris_db::social::{MASTER_RIGHTS, MemberRef};
    use ring::RingRefusal;
    let mut t = tw();
    let [a, b, c] = [0; 3].map(|_| add(&mut t, FIXTURE_MAP, 100, 100));
    let far = add(&mut t, FIXTURE_MAP, 12000, 12000);
    let [ca, cb, cc, cf] = [a, b, c, far].map(|p| char_of(&t, p.1));
    let id = RingId(7);
    let mut r = Ring { id, name: "R".into(), leader: ca, ..Ring::default() };
    for (i, ch) in [ca, cb, cc, cf].into_iter().enumerate() {
        r.members.insert(8 + i as i32, MemberRef { char_id: ch, name: format!("m{i}"), ..Default::default() });
        r.rights.insert(8 + i as i32, BitMask { value: if i == 0 { MASTER_RIGHTS } else { 0 } });
    }
    t.w.social.rings.insert(id, r);
    for p in [a, b, c, far] {
        t.w.pc_mut(p.1).unwrap().ring_id = Some(id);
    }
    let now = chrono::NaiveDateTime::parse_from_str("2026-12-14 12:00:00", "%Y-%m-%d %H:%M:%S").unwrap();

    // the far member is not offered; a non-master cannot offer
    let near: Vec<CharId> = ring::nearby_members(&t.w, a.0).into_iter().map(|(c, _)| c).collect();
    assert!(near.contains(&cb) && near.contains(&cc) && !near.contains(&cf) && !near.contains(&ca));
    assert_eq!(ring::offer_leader(&mut t.w, a.0, cf, now), Err(RingRefusal::NoOffer));
    assert_eq!(ring::offer_leader(&mut t.w, b.0, cc, now), Err(RingRefusal::NotMaster));
    // the offer to B is accepted only by B, only before it lapses, and only once
    assert_eq!(ring::offer_leader(&mut t.w, a.0, cb, now), Ok(()));
    assert_eq!(ring::accept_leader(&mut t.w, c.0, now), Err(RingRefusal::NoOffer));
    let late = now + chrono::TimeDelta::minutes(ring::OFFER_MINUTES);
    assert_eq!(ring::accept_leader(&mut t.w, b.0, late), Err(RingRefusal::NoOffer));
    assert_eq!(ring::accept_leader(&mut t.w, b.0, now), Ok(()));
    assert_eq!(ring::accept_leader(&mut t.w, b.0, now), Err(RingRefusal::NoOffer));
    let rg = &t.w.social.rings[&id];
    assert_eq!((rg.leader, rg.rights[&8].value, rg.rights[&9].value), (cb, 0, MASTER_RIGHTS));

    // C stands; nothing else changes while the vote runs
    assert_eq!(ring::stand(&mut t.w, b.0, now), Err(RingRefusal::Done), "the master does not stand");
    assert_eq!(ring::stand(&mut t.w, c.0, now), Ok(()));
    assert_eq!(ring::stand(&mut t.w, a.0, now), Err(RingRefusal::Election));
    assert_eq!(ring::disband(&mut t.w, b.0, now), Err(RingRefusal::Election));
    assert_eq!(ring::offer_leader(&mut t.w, b.0, ca, now), Err(RingRefusal::Election));
    assert_eq!(ring::vote(&mut t.w, c.0, now), Err(RingRefusal::Done), "the candidate does not vote");
    assert_eq!(ring::vote(&mut t.w, a.0, now), Ok(()));
    assert_eq!(ring::vote(&mut t.w, a.0, now), Err(RingRefusal::Done), "one vote per member");
    // 2 of 4 agree: not a majority, so the election closes without a change
    let end = now + chrono::TimeDelta::days(ring::ELECTION_DAYS);
    ring::resolve_election(&mut t.w, id, end);
    assert_eq!((t.w.social.rings[&id].leader, t.w.social.rings[&id].election.is_none()), (cb, true));

    // a second election with 3 of 4 makes C master, but only once the time is up
    assert_eq!(ring::stand(&mut t.w, c.0, now), Ok(()));
    for p in [a, far] {
        assert_eq!(ring::vote(&mut t.w, p.0, now), Ok(()));
    }
    ring::resolve_election(&mut t.w, id, end - chrono::TimeDelta::seconds(1));
    assert_eq!(t.w.social.rings[&id].leader, cb);
    ring::resolve_election(&mut t.w, id, end);
    assert_eq!(t.w.social.rings[&id].leader, cc);

    // only the master dissolves
    assert_eq!(ring::disband(&mut t.w, a.0, end), Err(RingRefusal::NotMaster));
    assert_eq!(ring::disband(&mut t.w, c.0, end), Ok(()));
    assert!(!t.w.social.rings.contains_key(&id));
    assert_eq!(t.w.pc(a.1).unwrap().ring_id, None);
}

#[test]
fn whisper_to_non_partner_fails_through_link() {
    let (c, reply) = whisper_pochi(false);
    assert_eq!((reply.char_id, reply.ok, reply.sender.as_str(), reply.content.as_str()), (c, false, "Pochi", ""));
}

/// Whispering one's own summoned partner gets a short answer from the partner, not a "not online" error.
#[test]
fn whisper_to_own_partner_gets_a_line() {
    let (c, reply) = whisper_pochi(true);
    assert_eq!((reply.char_id, reply.ok, reply.sender.as_str()), (c, true, "Pochi"));
    assert!(!reply.content.is_empty());
}

/// Sends a 0xFFF3 whisper to "Pochi" for a PC (with a partner of that name when `partner`) and returns the reply.
fn whisper_pochi(partner: bool) -> (u32, lumeris_lib::intern::PartnerWhisperReply) {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        use lumeris_lib::frame::Prefix;
        use lumeris_lib::intern;
        use lumeris_lib::net::{PacketReader, PacketWriter};
        use lumeris_map_core::link::{self, LinkConfig};
        use lumeris_map_core::server::Server;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut t = tw();
        let (_, k) = add(&mut t, FIXTURE_MAP, 100, 100);
        let c = char_of(&t, k);
        if partner {
            let mut a = lumeris_db::actor::ActorPartner::default();
            a.base.name = "Pochi".into();
            let pk = lumeris_map_core::world::actors::insert_actor(
                &mut t.w,
                lumeris_db::actor::Actor::Partner(Box::new(a)),
                lumeris_map_core::world::HandlerKind::Partner,
            );
            t.w.pc_mut(k).unwrap().partner = Some(pk);
        }
        let mut w = std::mem::replace(&mut t.w, lumeris_map_core::world::World::new());
        w.hosted_maps = vec![FIXTURE_MAP];
        let srv = Server::new(w, None);
        let cfg = LinkConfig { login_host: "127.0.0.1".into(), login_port: port, password: "lumeris".into(), host: "h".into(), port: 12002 };
        tokio::spawn(link::run(srv.clone(), cfg, None));
        let (mut sock, _) = listener.accept().await.unwrap();
        let cipher = lumeris_lib::net::accept(&mut sock).await.unwrap();
        let (r, wr) = sock.into_split();
        let mut rd = PacketReader::new(r, cipher.clone(), Prefix::U16);
        let mut wt = PacketWriter::new(wr, cipher, Prefix::U16);
        intern::parse_register(&rd.next().await.unwrap().unwrap()).unwrap();
        intern::parse_request_config(&rd.next().await.unwrap().unwrap()).unwrap();
        wt.send(&intern::build_config_answer(true, &Default::default())).await.unwrap();
        let m = intern::WhisperToPartner { char_id: c.0, target: "Pochi".into(), message: "hi".into() };
        wt.send(&intern::build_whisper_to_partner(&m).unwrap()).await.unwrap();
        (c.0, intern::parse_partner_whisper_reply(&rd.next().await.unwrap().unwrap()).unwrap())
    })
}

fn gold_only(gold: u32) -> Vec<u8> {
    let mut v = hex("0A 1B 00 00 00 00 00 00");
    v.extend_from_slice(&gold.to_be_bytes());
    v
}

#[test]
fn trade_requester_cannot_answer_own_request() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 120, 100);
    t.w.pc_mut(b.1).unwrap().can_trade = true;
    let bid = t.w.pc(b.1).unwrap().actor_id.0;
    t.packet(a.0, &with_id("0A 0A", bid)).unwrap();
    t.sent(a.0);
    t.sent(b.0);
    t.packet(a.0, &hex("0A 0D 01")).unwrap();
    assert!(t.sent(a.0).is_empty());
    assert!(t.sent(b.0).is_empty());
    assert!(!t.w.session(b.0).unwrap().social.trade.trading);
}

#[test]
fn trade_gold_only_offer_cannot_be_swapped_after_perform() {
    let mut t = tw();
    let (a, b) = open_trade(&mut t);
    let slot = give(&mut t, b.1, APPLE, 1);
    t.packet(a.0, &gold_only(500)).unwrap();
    t.packet(b.0, &trade_items(slot, 1, 0)).unwrap();
    for s in [a.0, b.0] {
        t.packet(s, &hex("0A 14 01")).unwrap();
    }
    t.packet(b.0, &hex("0A 15 01")).unwrap();
    t.sent(a.0);
    t.sent(b.0);
    // A withdraws the gold after B performed: B's flags reset, A's perform moves nothing
    t.packet(a.0, &gold_only(0)).unwrap();
    assert!(t.sent(b.0).contains(&hex("0A 19 01 00 01 FF")));
    t.packet(a.0, &hex("0A 15 01")).unwrap();
    assert!(!t.ops(b.0).contains(&0x0A1C));
    assert!(!t.w.session(b.0).unwrap().social.trade.performed);
    assert_eq!(
        (t.w.pc(a.1).unwrap().gold(), t.w.pc(b.1).unwrap().gold()),
        (1000, 50)
    );
}

#[test]
fn trade_stale_invitee_cannot_cancel_or_join_other_trade() {
    let mut t = tw();
    let (a, b) = open_trade(&mut t);
    // C got a request from A earlier; A then traded with B
    let c = add(&mut t, FIXTURE_MAP, 110, 100);
    let ca = char_of(&t, a.1);
    t.w.session_mut(c.0).unwrap().social.trade.target = Some(ca);
    t.w.session_mut(c.0).unwrap().social.trade.invited = true;
    t.packet(c.0, &hex("0A 0D 01")).unwrap();
    t.packet(c.0, &hex("0A 16")).unwrap();
    assert!(t.sent(a.0).is_empty());
    assert!(t.sent(b.0).is_empty());
    assert!(t.w.session(a.0).unwrap().social.trade.trading);
    assert_eq!(t.ops(c.0), [0x0A1C]);
}

#[test]
fn bond_inviter_cannot_answer_own_invite() {
    let mut t = tw();
    let m = add(&mut t, FIXTURE_MAP, 100, 100);
    let p = add(&mut t, FIXTURE_MAP, 100, 100);
    for k in [m.1, p.1] {
        let pc = t.w.pc_mut(k).unwrap();
        pc.can_mentor = true;
        pc.pupilin_limit = 1;
    }
    t.w.pc_mut(m.1).unwrap().set_level(60);
    t.w.pc_mut(p.1).unwrap().set_level(10);
    let cp = char_of(&t, p.1);
    t.packet(m.0, &with_id("1F E0", cp.0)).unwrap();
    let mut ans = hex("1F E7 00");
    ans.extend_from_slice(&cp.0.to_be_bytes());
    t.packet(m.0, &ans).unwrap();
    assert_eq!(t.w.pc(p.1).unwrap().master, 0);
    assert!(t.w.pc(m.1).unwrap().pupilins.is_empty());
}

#[test]
fn shop_buy_from_self_dropped() {
    let mut t = tw();
    let s = add(&mut t, FIXTURE_MAP, 100, 100);
    let slot = give(&mut t, s.1, APPLE, 5);
    let e = lumeris_db::actor::PlayerShopItem {
        inventory_id: slot,
        item_id: APPLE,
        count: 5,
        price: 10,
    };
    t.w.pc_mut(s.1).unwrap().player_shop_list.insert(slot, e);
    let sa = t.w.pc(s.1).unwrap().actor_id.0;
    let mut p = with_id("19 1A", sa);
    p.push(1);
    p.extend_from_slice(&slot.to_be_bytes());
    p.extend_from_slice(&[0, 0, 2, 2]);
    t.sent(s.0);
    t.packet(s.0, &p).unwrap();
    assert!(t.sent(s.0).is_empty());
    assert_eq!(
        t.w.pc(s.1).unwrap().inventory.get_item(slot).unwrap().stack,
        5
    );
}

#[test]
fn team_approval_by_other_player_ignored() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let x = add(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(a.1).unwrap().abyss_floor = 1;
    t.packet(a.0, &hex("22 E9 01 54 00 00 00 01 05 0A"))
        .unwrap();
    let (ca, cb) = (char_of(&t, a.1), char_of(&t, b.1));
    // B's pending application to A (the join itself always fails)
    t.w.session_mut(b.0).unwrap().social.team_partner = Some(ca);
    t.sent(b.0);
    t.packet(x.0, &with_id("22 EF 00", cb.0)).unwrap();
    assert!(t.sent(b.0).is_empty());
    assert_eq!(t.w.session(b.0).unwrap().social.team_partner, Some(ca));
}

/// Board post (without the page re-send, which needs the database): gold == cost answers
/// 1A FF 00 00 00 00 and keeps the gold; a failed insert refunds the reserved cost.
#[test]
fn bbs_post_gold_equal_cost_and_refund() {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        use lumeris_map_core::server::{Server, StepKind};
        let mut t = tw();
        let (sid, k) = add(&mut t, FIXTURE_MAP, 100, 100);
        t.w.session_mut(sid).unwrap().social.bbs.cost = 100;
        t.w.session_mut(sid).unwrap().social.bbs.open = true;
        let w = std::mem::replace(&mut t.w, lumeris_map_core::world::World::new());
        let srv = Server::new(w, None);
        let post = hex("1A FE 02 41 00 02 42 00");
        for gold in [100, 500] {
            srv.step(StepKind::Console, |w| w.pc_mut(k).unwrap().set_gold(gold));
            srv.step(StepKind::Console, |w| w.flush_events());
            t.sent(sid);
            social::community::on_bbs_post(&srv, sid, post.clone()).await;
            let got = t.sent(sid);
            assert!(got.contains(&hex("1A FF 00 00 00 00")), "{got:02X?}");
            if gold == 100 {
                assert_eq!(got, [hex("1A FF 00 00 00 00")]);
            }
            assert_eq!(srv.step(StepKind::Console, |w| w.pc(k).unwrap().gold()), gold);
        }
    });
}

/// Security: a post needs the board opened by the script; closing it takes the right away again.
#[test]
fn bbs_post_needs_open_board() {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        use lumeris_map_core::server::{Server, StepKind};
        let mut t = tw();
        let (sid, k) = add(&mut t, FIXTURE_MAP, 100, 100);
        t.w.pc_mut(k).unwrap().set_gold(500);
        t.step(|w| social::community::open_bbs(w, sid, 1, 100));
        t.packet(sid, &hex("1A F5")).unwrap();
        t.step(|w| w.flush_events());
        t.sent(sid);
        let w = std::mem::replace(&mut t.w, lumeris_map_core::world::World::new());
        let srv = Server::new(w, None);
        social::community::on_bbs_post(&srv, sid, hex("1A FE 02 41 00 02 42 00")).await;
        assert!(t.sent(sid).is_empty());
        assert_eq!(srv.step(StepKind::Console, |w| w.pc(k).unwrap().gold()), 500);
    });
}

/// Security: B, invited by A, then requests C; B's stale invite must not let it answer its own request to C.
/// A rejected request clears the invite.
#[test]
fn trade_requester_with_stale_invite_cannot_answer_for_target() {
    let mut t = tw();
    let [a, b, c] = [100, 110, 120].map(|x| add(&mut t, FIXTURE_MAP, x, 100));
    for p in [a, b, c] {
        t.w.pc_mut(p.1).unwrap().can_trade = true;
    }
    let id = |t: &TestWorld, k: ActorKey| t.w.pc(k).unwrap().actor_id.0;
    t.packet(a.0, &with_id("0A 0A", id(&t, b.1))).unwrap();
    t.packet(b.0, &with_id("0A 0A", id(&t, c.1))).unwrap();
    t.packet(b.0, &hex("0A 0D 01")).unwrap();
    assert!(!t.w.session(c.0).unwrap().social.trade.trading);
    assert!(!t.w.session(b.0).unwrap().social.trade.trading);
    // C, the real requestee, rejects: its invite is gone
    t.packet(c.0, &hex("0A 0D 00")).unwrap();
    assert!(!t.w.session(c.0).unwrap().social.trade.invited);
}

/// Security: PERFORM without both CONFIRMs moves nothing.
#[test]
fn trade_perform_needs_both_confirmed() {
    let mut t = tw();
    let (a, b) = open_trade(&mut t);
    t.packet(a.0, &gold_only(100)).unwrap();
    for s in [a.0, b.0] {
        t.packet(s, &hex("0A 15 01")).unwrap();
    }
    assert_eq!((t.w.pc(a.1).unwrap().gold(), t.w.pc(b.1).unwrap().gold()), (1000, 50));
    assert!(t.w.session(a.0).unwrap().social.trade.trading);
}

/// Security: an item that is another character's possession by the time of PERFORM is not handed over.
#[test]
fn trade_rechecks_ownership_at_perform() {
    let mut t = tw();
    let (a, b) = open_trade(&mut t);
    let slot = give(&mut t, a.1, APPLE, 1);
    t.packet(a.0, &trade_items(slot, 1, 0)).unwrap();
    let cb = char_of(&t, b.1);
    t.w.pc_mut(a.1).unwrap().inventory.get_item_mut(slot).unwrap().possession_owner = Some(CharId(cb.0 + 1000));
    confirm_perform(&mut t, a.0, b.0);
    assert_eq!(t.w.pc(a.1).unwrap().inventory.get_item(slot).unwrap().stack, 1);
    assert!(t.w.session(b.0).unwrap().social.trade.target.is_none());
}

/// Security: P asks M to be its master, then (master-eligible) receives a request from Q. The invite from Q must
/// not let P answer its own request to M as if M had invited it.
#[test]
fn bond_invite_flags_are_per_direction() {
    let mut t = tw();
    let [m, p, q] = [0; 3].map(|_| add(&mut t, FIXTURE_MAP, 100, 100));
    for k in [m.1, p.1, q.1] {
        let pc = t.w.pc_mut(k).unwrap();
        pc.can_mentor = true;
        pc.pupilin_limit = 1;
    }
    t.w.pc_mut(m.1).unwrap().set_level(60);
    t.w.pc_mut(q.1).unwrap().set_level(10);
    t.w.pc_mut(p.1).unwrap().set_level(10);
    let (cm, cp) = (char_of(&t, m.1), char_of(&t, p.1));
    t.packet(p.0, &with_id("1F E4", cm.0)).unwrap();
    t.w.pc_mut(p.1).unwrap().set_level(60);
    t.packet(q.0, &with_id("1F E4", cp.0)).unwrap();
    assert_eq!(t.w.session(p.0).unwrap().social.bond_pending_pupil, char_of(&t, q.1).0);
    t.w.pc_mut(p.1).unwrap().set_level(10);
    let mut ans = hex("1F E3 00");
    ans.extend_from_slice(&cm.0.to_be_bytes());
    t.packet(p.0, &ans).unwrap();
    assert_eq!(t.w.pc(p.1).unwrap().master, 0);
    assert!(t.w.pc(m.1).unwrap().pupilins.is_empty());
}

/// Security: only the recruiter holds the pending application; the applicant cannot accept it for them.
#[test]
fn recruit_applicant_cannot_answer_own_application() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let (ca, cb) = (char_of(&t, a.1), char_of(&t, b.1));
    t.packet(a.0, &hex("1B 8A 01 02 41 00 02 42 00")).unwrap();
    t.packet(b.0, &with_id("1B A8", ca.0)).unwrap();
    assert_eq!(t.w.session(a.0).unwrap().social.party_partner, Some(cb));
    t.sent(a.0);
    let mut ans = hex("1B AE 00 00 00 01");
    ans.extend_from_slice(&ca.0.to_be_bytes());
    t.packet(b.0, &ans).unwrap();
    t.step(|w| party::invite_answer(w, b.0, &mut Packet::from_data(with_id("19 CB", ca.0)))).unwrap();
    assert!(t.sent(a.0).is_empty());
    assert_eq!(t.w.session(a.0).unwrap().social.party_partner, Some(cb));
}

/// Only the party leader kicks, renames, or sets the roll.
#[test]
fn party_member_cannot_kick_or_change_settings() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    make_party(&mut t, a, b);
    let ca = char_of(&t, a.1);
    t.packet(b.0, &with_id("19 D2", ca.0)).unwrap();
    t.packet(b.0, &hex("19 D7 02 58 00")).unwrap();
    t.packet(b.0, &hex("19 FF 00")).unwrap();
    let p = &t.w.social.parties[&PartyId(7)];
    assert!(p.is_member(ca));
    assert_eq!((p.name.as_str(), p.roll), ("New Party", 0));
}

/// Security: an applicant who joined another party meanwhile is not added to the recruiter's party.
#[test]
fn recruit_accept_skips_applicant_in_other_party() {
    let mut t = tw();
    let l = add(&mut t, FIXTURE_MAP, 100, 100);
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let m = add(&mut t, FIXTURE_MAP, 100, 100);
    let (cl, ca) = (char_of(&t, l.1), char_of(&t, a.1));
    t.w.social.parties.insert(PartyId(8), Party { id: PartyId(8), leader: cl, ..Party::default() });
    t.step(|w| party::add_member(w, PartyId(8), cl));
    t.packet(l.0, &hex("1B 8A 01 02 41 00 02 42 00")).unwrap();
    t.packet(a.0, &with_id("1B A8", cl.0)).unwrap();
    for s in [l.0, a.0, m.0] {
        t.sent(s);
    }
    make_party(&mut t, m, a);
    let mut ans = hex("1B AE 00 00 00 01");
    ans.extend_from_slice(&ca.0.to_be_bytes());
    t.packet(l.0, &ans).unwrap();
    assert_eq!(t.w.pc(a.1).unwrap().party_id, Some(PartyId(7)));
    assert!(!t.w.social.parties[&PartyId(8)].is_member(ca));
}

/// Security: a price raised after the buyer opened the shop is refused (-4) until the shop is opened again.
#[test]
fn shop_buy_refuses_price_changed_after_open() {
    let mut t = tw();
    let s = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let slot = give(&mut t, s.1, APPLE, 5);
    let e = lumeris_db::actor::PlayerShopItem { inventory_id: slot, item_id: APPLE, count: 5, price: 1 };
    t.w.pc_mut(s.1).unwrap().player_shop_list.insert(slot, e);
    set_gold(&mut t, b, 1000);
    let sa = t.w.pc(s.1).unwrap().actor_id.0;
    t.packet(b.0, &with_id("19 00", sa)).unwrap();
    t.w.pc_mut(s.1).unwrap().player_shop_list.get_mut(&slot).unwrap().price = 500;
    let mut p = with_id("19 1A", sa);
    p.push(1);
    p.extend_from_slice(&slot.to_be_bytes());
    p.extend_from_slice(&[0, 0, 2, 2]);
    t.sent(b.0);
    t.packet(b.0, &p).unwrap();
    assert_eq!(t.sent(b.0), vec![hex("19 1B FF FF FF FC")]);
    assert_eq!(t.w.pc(b.1).unwrap().gold(), 1000);
}

/// Security: an item changed in place after the buyer opened the shop (cards taken out) is refused (-4).
#[test]
fn shop_buy_refuses_item_changed_after_open() {
    let mut t = tw();
    let s = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    let slot = give(&mut t, s.1, APPLE, 5);
    t.w.pc_mut(s.1).unwrap().inventory.get_item_mut(slot).unwrap().cards = vec![7, 8];
    let e = lumeris_db::actor::PlayerShopItem { inventory_id: slot, item_id: APPLE, count: 5, price: 1 };
    t.w.pc_mut(s.1).unwrap().player_shop_list.insert(slot, e);
    set_gold(&mut t, b, 1000);
    let sa = t.w.pc(s.1).unwrap().actor_id.0;
    t.packet(b.0, &with_id("19 00", sa)).unwrap();
    t.w.pc_mut(s.1).unwrap().inventory.get_item_mut(slot).unwrap().cards.clear();
    let mut p = with_id("19 1A", sa);
    p.push(1);
    p.extend_from_slice(&slot.to_be_bytes());
    p.extend_from_slice(&[0, 0, 2, 2]);
    t.sent(b.0);
    t.packet(b.0, &p).unwrap();
    assert_eq!(t.sent(b.0), vec![hex("19 1B FF FF FF FC")]);
    assert_eq!(t.w.pc(b.1).unwrap().gold(), 1000);
}

/// A team with leader A and member B (the join itself always fails, so B is put in directly).
fn team_of_two(t: &mut TestWorld) -> ((SessionId, ActorKey), (SessionId, ActorKey)) {
    let a = add(t, FIXTURE_MAP, 100, 100);
    let b = add(t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(a.1).unwrap().abyss_floor = 1;
    t.packet(a.0, &hex("22 E9 01 54 00 00 00 01 05 0A")).unwrap();
    let ca = char_of(t, a.1);
    let m = social::member_ref(t.w.pc(b.1).unwrap());
    t.w.social.teams.get_mut(&ca).unwrap().new_member(m);
    t.w.pc_mut(b.1).unwrap().team_id = Some(ca);
    t.sent(a.0);
    (a, b)
}

/// Security: a team member cannot break the leader's team.
#[test]
fn team_break_needs_leader() {
    let mut t = tw();
    let (a, b) = team_of_two(&mut t);
    let ca = char_of(&t, a.1);
    t.packet(b.0, &hex("22 F4")).unwrap();
    assert!(t.w.social.teams.contains_key(&ca));
    assert_eq!(t.w.pc(b.1).unwrap().team_id, Some(ca));
    t.packet(a.0, &hex("22 F4")).unwrap();
    assert!(!t.w.social.teams.contains_key(&ca));
}

/// Security: creating a team needs an abyss floor, as 0x22E6 does.
#[test]
fn team_create_needs_abyss_floor() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    t.packet(a.0, &hex("22 E9 01 54 00 00 00 01 05 0A")).unwrap();
    assert_eq!(t.sent(a.0), vec![hex("22 EA FF")]);
    assert!(t.w.social.teams.is_empty());
}

/// Security: a team member cannot create a second team while still listed in the first.
#[test]
fn team_member_cannot_create_team() {
    let mut t = tw();
    let (a, b) = team_of_two(&mut t);
    let (ca, cb) = (char_of(&t, a.1), char_of(&t, b.1));
    t.packet(b.0, &hex("22 E9 01 54 00 00 00 01 05 0A")).unwrap();
    assert!(!t.w.social.teams.contains_key(&cb));
    assert_eq!(t.w.pc(b.1).unwrap().team_id, Some(ca));
}

/// Security: no renting oneself, an expired post or a full lender, and no renewal while a rental runs.
#[test]
fn tamaire_rental_checks_lender() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        use lumeris_db::persist::TamaireLendingRow;
        use lumeris_map_core::server::{Server, StepKind};
        let pg = common::PgFixture::new("tamaire").await;
        let mut t = tw();
        let (sid, k) = add(&mut t, FIXTURE_MAP, 100, 100);
        t.w.pc_mut(k).unwrap().set_gold(150);
        let me = char_of(&t, k).0;
        let future = chrono::Local::now().naive_local() + chrono::Duration::days(5);
        let past = chrono::Local::now().naive_local() - chrono::Duration::days(1);
        for (id, postdue) in [(me, future), (9001, past), (9002, future), (9003, future), (9004, future)] {
            let l = TamaireLendingRow { char_id: id, postdue, ..Default::default() };
            pg.db.create_tamaire_lending(&l).await.unwrap();
        }
        let full = TamaireLendingRow { char_id: 9002, postdue: future, renters: vec![9101, 9102, 9103, 9104], ..Default::default() };
        pg.db.save_tamaire_lending(&full).await.unwrap();
        let w = std::mem::replace(&mut t.w, lumeris_map_core::world::World::new());
        let srv = Server::new(w, Some(pg.db.clone()));
        let lender = |srv: &std::sync::Arc<Server>| {
            srv.step(StepKind::Console, |w| w.pc(k).unwrap().tamaire_rental.as_ref().map_or(0, |r| r.current_lender))
        };
        for id in [me, 9001, 9002] {
            social::tamaire::on_tamaire_rental_request(&srv, sid, with_id("22 B2", id)).await;
            assert_eq!(lender(&srv), 0, "lender {id}");
        }
        social::tamaire::on_tamaire_rental_request(&srv, sid, with_id("22 B2", 9003)).await;
        assert_eq!(lender(&srv), 9003);
        // borrowing costs 100 gold
        assert_eq!(srv.step(StepKind::Console, |w| w.pc(k).unwrap().gold()), 50);
        social::tamaire::on_tamaire_rental_request(&srv, sid, with_id("22 B2", 9004)).await;
        assert_eq!(lender(&srv), 9003);
        pg.drop_db().await;
    });
}

/// Security: the lender's daily EXP counts only renters whose own rental still runs on it, and only while the post runs.
#[test]
fn tamaire_reward_counts_live_renters_only() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        use lumeris_db::persist::{TamaireLendingRow, TamaireRentalRow};
        let pg = common::PgFixture::new("tamaire_reward").await;
        let now = chrono::Local::now().naive_local();
        let (future, past) = (now + chrono::Duration::days(1), now - chrono::Duration::days(1));
        let l = TamaireLendingRow { char_id: 9010, postdue: future, ..Default::default() };
        pg.db.create_tamaire_lending(&l).await.unwrap();
        // 9201 renting now, 9202 expired, 9203 moved to another lender, 9204 without a rental row
        let rentals = [(9201, future, 9010), (9202, past, 9010), (9203, future, 9011)];
        for (char_id, rentdue, currentlender) in rentals {
            let r = TamaireRentalRow { char_id, rentdue, currentlender, lastlender: 0 };
            pg.db.create_tamaire_rental(&r).await.unwrap();
        }
        let l = TamaireLendingRow { renters: vec![9201, 9202, 9203, 9204], ..l };
        pg.db.save_tamaire_lending(&l).await.unwrap();
        assert_eq!(social::tamaire::live_renters(&pg.db, 9010, now).await.unwrap(), 1);
        // a post that has run out pays nothing
        let gone = TamaireLendingRow { postdue: past, ..l };
        pg.db.save_tamaire_lending(&gone).await.unwrap();
        assert_eq!(social::tamaire::live_renters(&pg.db, 9010, now).await.unwrap(), 0);
        pg.drop_db().await;
    });
}

/// Security: two renters asking one lender with 3 renters at once do not both get the last slot.
#[test]
fn tamaire_concurrent_rentals_respect_cap() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        use lumeris_db::persist::TamaireLendingRow;
        use lumeris_map_core::server::{Server, StepKind};
        let pg = common::PgFixture::new("tamaire_race").await;
        let mut t = tw();
        let (s1, k1) = add(&mut t, FIXTURE_MAP, 100, 100);
        let (s2, k2) = add(&mut t, FIXTURE_MAP, 100, 100);
        for k in [k1, k2] {
            t.w.pc_mut(k).unwrap().set_gold(100);
        }
        let future = chrono::Local::now().naive_local() + chrono::Duration::days(5);
        let l = TamaireLendingRow { char_id: 9005, postdue: future, ..Default::default() };
        pg.db.create_tamaire_lending(&l).await.unwrap();
        let three = TamaireLendingRow { renters: vec![9101, 9102, 9103], ..l };
        pg.db.save_tamaire_lending(&three).await.unwrap();
        let w = std::mem::replace(&mut t.w, lumeris_map_core::world::World::new());
        let srv = Server::new(w, Some(pg.db.clone()));
        futures::join!(
            social::tamaire::on_tamaire_rental_request(&srv, s1, with_id("22 B2", 9005)),
            social::tamaire::on_tamaire_rental_request(&srv, s2, with_id("22 B2", 9005)),
        );
        let lenders = srv.step(StepKind::Console, |w| {
            [k1, k2].map(|k| w.pc(k).unwrap().tamaire_rental.as_ref().map_or(0, |r| r.current_lender))
        });
        assert_eq!(lenders.iter().filter(|&&l| l == 9005).count(), 1, "{lenders:?}");
        pg.drop_db().await;
    });
}

/// Security: the leader cannot kick itself, which would leave the party with a leader who is not in it.
#[test]
fn party_leader_cannot_kick_itself() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    make_party(&mut t, a, b);
    let ca = char_of(&t, a.1);
    t.packet(a.0, &with_id("19 D2", ca.0)).unwrap();
    assert!(t.w.social.parties[&PartyId(7)].is_member(ca));
    assert_eq!(t.w.pc(a.1).unwrap().party_id, Some(PartyId(7)));
}

/// Security: a full room takes nobody else.
#[test]
fn pprotect_join_respects_max_member() {
    let mut t = tw();
    let [a, b, c] = [0; 3].map(|_| add(&mut t, FIXTURE_MAP, 100, 100));
    // max 2 members
    t.packet(a.0, &hex("23 61 02 52 00 02 4D 00 03 70 77 00 00 00 2E E0 02")).unwrap();
    for p in [b, c] {
        t.packet(p.0, &hex("23 67 00 00 00 01 03 70 77 00")).unwrap();
    }
    assert_eq!(t.w.social.pprotects[&1].members.len(), 2);
    assert!(t.w.session(c.0).unwrap().social.pprotect.is_none());
}

/// Security: repeated equipment view opens and stray closes do not flood the target's chat.
#[test]
fn equip_view_notices_once_per_view() {
    let mut t = tw();
    let a = add(&mut t, FIXTURE_MAP, 100, 100);
    let b = add(&mut t, FIXTURE_MAP, 100, 100);
    t.w.pc_mut(b.1).unwrap().show_equipment = true;
    let cb = char_of(&t, b.1);
    t.packet(a.0, &with_id("02 68", cb.0)).unwrap();
    assert!(t.sent(b.0).is_empty(), "close without open");
    for _ in 0..3 {
        t.packet(a.0, &with_id("02 62", cb.0)).unwrap();
    }
    assert_eq!(t.sent(b.0).len(), 1);
    for _ in 0..2 {
        t.packet(a.0, &with_id("02 68", cb.0)).unwrap();
    }
    assert_eq!(t.sent(b.0).len(), 1);
}
