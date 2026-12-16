//! Item window tests: shops, warehouse, synthesis, enhance and the other item windows.

use std::sync::{Arc, Once};

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use lumeris_db::actor::{Actor, ActorPc, EventSink};
use lumeris_db::data::{Dup, GameData, gd, install};
use lumeris_db::econ::enhance::{EnhanceRow, MasterEnhanceMaterial, MasterEnhanceType};
use lumeris_db::econ::shop::{NpcShop, ShopType};
use lumeris_db::ids::{ActorId, ActorKey, CharId};
use lumeris_db::item::{ContainerType, Item, WarehousePlace};
use lumeris_lib::Packet;
use lumeris_lib::outbound::Outbound;
use lumeris_map_core::SessionId;
use lumeris_map_core::ids::RunId;
use lumeris_map_core::item::window::{ShopWindow, enhance, shop, ware};
use lumeris_map_core::packets::item_window::{self as P, FusionResult};
use lumeris_map_core::packets::pc as pk;
use lumeris_map_core::session::Session;
use lumeris_map_core::world::{ActorRuntime, HandlerKind, MapActor, World};
use tokio::sync::{Notify, mpsc};

fn hex(s: &str) -> Vec<u8> {
    s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
}

const SWORD: u32 = 60000001;
const ARMOR: u32 = 60000002;
const POTION: u32 = 60000010;
const CHEAP: u32 = 60000011;
const POWER: u32 = 90000044;
const SHOP: u32 = 7;
const HIGH_SWORD: u32 = 60000003;
const ARM_PART: u32 = 60000004;
const BODY_PART: u32 = 60000005;
const HEAD_PART: u32 = 60000006;

fn data() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let row = |id: u32, ty: &str, price: u32, stock: bool| {
            let mut f = vec!["0".to_string(); 180];
            f[0] = id.to_string();
            f[3] = format!("I{id}");
            f[5] = ty.into();
            f[6] = price.to_string();
            f[10] = "-1".into();
            f[17] = if stock { "1" } else { "0" }.into();
            f.join(",")
        };
        let mut g = GameData::default();
        let csv = [
            row(SWORD, "SWORD", 100, false),
            row(ARMOR, "ARMOR_UPPER", 100, false),
            row(POTION, "POTION", 1000, true),
            row(CHEAP, "POTION", 1, true),
            row(POWER, "USE", 10, true),
            row(ARM_PART, "PARTS_SLASH", 100, false),
            row(BODY_PART, "PARTS_BODY", 100, false),
            row(HEAD_PART, "PARTS_HEAD", 100, false),
            {
                let mut f: Vec<String> = row(HIGH_SWORD, "SWORD", 100, false).split(',').map(String::from).collect();
                f[92] = "50".into();
                f.join(",")
            },
        ]
        .join("\n");
        g.items.items.add_csv("t.csv", &csv, &Default::default());
        let s = NpcShop { id: SHOP, sell_rate: 100, buy_rate: 10, buy_limit: 50, goods: vec![POTION, CHEAP], shop_type: ShopType::None };
        g.econ.npc_shops.shops.insert(SHOP, s, Dup::FirstWins);
        let r = EnhanceRow { count: 1, base_rate: 5000, crystal: 1000, ..EnhanceRow::default() };
        g.econ.enhance.rows.insert(1, r, Dup::FirstWins);
        use lumeris_db::econ::synthese::{ItemElement, SyntheseInfo};
        g.econ.synthese.recipes.insert(5, SyntheseInfo { id: 5, ..Default::default() }, Dup::FirstWins);
        let m = ItemElement { item_id: POTION, count: u16::MAX, rate: 0 };
        let big = SyntheseInfo { id: 8, gold: 1, materials: [m, m, m, m], ..Default::default() };
        g.econ.synthese.recipes.insert(8, big, Dup::FirstWins);
        let high = SyntheseInfo { id: 9, skill_id: 1500, skill_lv: 3, ..Default::default() };
        g.econ.synthese.recipes.insert(9, high, Dup::FirstWins);
        let mut paid = SyntheseInfo { id: 10, gold: 100, ..Default::default() };
        paid.materials[0] = ItemElement { item_id: CHEAP, count: 1, rate: 0 };
        // a single product with rate 1: every draw lands on it
        paid.products[0] = ItemElement { item_id: POWER, count: 1, rate: 1 };
        g.econ.synthese.recipes.insert(10, paid, Dup::FirstWins);
        let mm = MasterEnhanceMaterial { item_id: CHEAP, ability: MasterEnhanceType::Str, min: 1, max: 1 };
        g.econ.master_enhance.items.insert(CHEAP, mm, Dup::FirstWins);
        install(g);
        let c = lumeris_map_core::config::Config { warehouse_limit: 2, ..Default::default() };
        lumeris_map_core::config::install(c);
    });
}

const RUN: RunId = RunId(9);

struct T {
    w: World,
    sid: SessionId,
    k: ActorKey,
    rx: mpsc::Receiver<Vec<u8>>,
}

impl T {
    fn new() -> T {
        data();
        let mut w = World::new();
        let sid = SessionId(1);
        let k = ActorKey { id: ActorId(0x10), generation: 1 };
        let kick = Arc::new(Notify::new());
        let (out, rx) = Outbound::channel(4096, kick.clone());
        let mut s = Session::new(out, kick, None);
        s.pc = Some(k);
        s.account = Some(Default::default());
        s.script.dialog = Some(RUN);
        w.sessions.insert(sid, s);
        let mut pc = ActorPc::new();
        pc.base.actor_id = k.id;
        pc.char_id = CharId(1);
        pc.online = true;
        pc.hp = 100;
        let mut actor = Actor::Pc(Box::new(pc));
        if let Some(p) = actor.as_pc_mut() {
            p.e = Some(EventSink::new(w.events_tx.clone(), k));
        }
        w.actors.insert(1, MapActor { actor, rt: ActorRuntime::new(k, HandlerKind::Pc(Some(sid))) });
        T { w, sid, k, rx }
    }

    fn sent(&mut self) -> Vec<Vec<u8>> {
        self.w.flush_events();
        std::iter::from_fn(|| self.rx.try_recv().ok()).collect()
    }

    fn pc(&mut self) -> &mut ActorPc {
        self.w.pc_mut(self.k).unwrap()
    }

    fn give(&mut self, id: u32, stack: u16) -> u32 {
        let mut it: Item = gd().items.items.new_item(id, true);
        it.stack = stack;
        self.pc().inventory.add_item(ContainerType::Body, it, &gd().items.items).unwrap().slot
    }

    fn win(&mut self) -> &mut lumeris_map_core::item::window::ItemWindowSession {
        &mut self.w.sessions.get_mut(&self.sid).unwrap().item_window
    }
}

fn shop_pkt(op: u16, goods: &[(u32, u32)]) -> Packet {
    let n = goods.len();
    let mut d = op.to_be_bytes().to_vec();
    d.push(n as u8);
    goods.iter().for_each(|g| d.extend(g.0.to_be_bytes()));
    d.push(n as u8);
    goods.iter().for_each(|g| d.extend(g.1.to_be_bytes()));
    Packet::from_data(d)
}

// --- packet vectors ---

#[test]
fn packet_vectors() {
    assert_eq!(P::item_delete(5), hex("09 CE 00 00 00 05"));
    assert_eq!(P::item_count_update(5, 3), hex("09 CF 00 00 00 05 00 03"));
    assert_eq!(P::enhance_detail(&[]), hex("13 C6 00 00 00 00"));
    assert_eq!(P::enhance_detail(&[(90000044, 3, 10)]), hex("13 C6 01 05 5D 4A AC 01 00 03 01 00 0A 01 00 01 00 00"));
    assert_eq!(
        P::enhance_detail(&[(90000044, 3, 10), (90000045, 4, 10)]),
        hex("13 C6 02 05 5D 4A AC 05 5D 4A AD 02 00 03 00 04 02 00 0A 00 0A 02 00 00 01 01 00 00 00 00")
    );
    assert_eq!(P::enhance_list(&[]), hex("13 C4 00 00 00 00 00 01 00 64 00"));
    assert_eq!(P::enhance_list(&[5, 9]), hex("13 C4 02 00 00 00 05 00 00 00 09 00 00 00 00 01 00 64 00"));
    assert_eq!(P::master_enhance_list(&[]), hex("1F 54 00 00 00"));
    assert_eq!(P::master_enhance_list(&[5]), hex("1F 54 01 00 00 00 05 00 00"));
    assert_eq!(P::master_enhance_list(&[5, 9]), hex("1F 54 02 00 00 00 05 00 00 00 09 00 00"));
    let m1 = MasterEnhanceMaterial { item_id: 10000001, ability: MasterEnhanceType::Str, min: 1, max: 5 };
    let m2 = MasterEnhanceMaterial { item_id: 10000002, ability: MasterEnhanceType::Vit, min: 2, max: 6 };
    assert_eq!(P::master_enhance_detail(&[]), hex("1F 56 00 00 00 00 00 64 00"));
    assert_eq!(P::master_enhance_detail(&[&m1]), hex("1F 56 01 00 98 96 81 01 00 01 01 01 05 01 00 64"));
    assert_eq!(
        P::master_enhance_detail(&[&m1, &m2]),
        hex("1F 56 02 00 98 96 81 00 98 96 82 02 00 03 02 01 02 02 05 06 01 00 00 64")
    );
    assert_eq!(P::master_enhance_result(-1), hex("1F 58 FF 00 64"));
    assert_eq!(P::master_enhance_close(), hex("1F 59 00 00 00 00 00 00 00 00"));
    assert_eq!(
        P::ware_header(100, 2, 300, 7),
        hex("09 F6 00 00 00 64 00 00 00 02 00 00 01 2C 00 00 01 2C 00 00 00 07 00 00 00 00 00 00 00 00")
    );
    assert_eq!(P::ware_get_result(-3), hex("09 FB FF FF FF FD"));
    assert_eq!(P::ware_put_result(0), hex("09 FD 00 00 00 00"));
    assert_eq!(P::ware_footer(), hex("09 F9"));
    assert_eq!(P::fusion_result(FusionResult::Canceled), hex("13 DA FE"));
    assert_eq!(P::exchange_window_open(1), hex("06 0E 00 00 00 01 00 00"));
    assert_eq!(P::exchange_window_reset(), hex("06 10 00 00 00 00 00 00 00 00"));
    assert_eq!(
        P::npc_shop_buy(500, &[10000000], 1000, 0, 0),
        hex("06 01 00 00 01 F4 01 00 98 96 80 00 00 00 00 00 00 03 E8 00 00 00 00 00 00 00 00 00")
    );
    let mut sell = hex("06 03 00 00 03 E8 00 00 00 32 00 00 00 00");
    sell.resize(27, 0);
    assert_eq!(P::npc_shop_sell(1000, 50), sell);
    assert_eq!(P::synthese_new_info(1500, 3), hex("13 B5 05 DC 03 01 00"));
    assert_eq!(P::synthese_result(1), hex("13 B8 01"));
}

/// ware-item, known id: 219 bytes, size byte 0xD8, place byte 0x1E.
#[test]
fn ware_item_vector() {
    data();
    let mut it = gd().items.items.new_item(POTION, true);
    it.stack = 3;
    it.name = "AB".into();
    let b = P::ware_item(7, WarehousePlace::Current as u8, &it);
    assert_eq!(b.len(), 219);
    assert_eq!(&b[..16], &hex("09 F8 D8 00 00 00 07 03 93 87 0A 00 00 00 00 1E")[..]);
    assert_eq!(&b[73..75], &[0, 3]);
    assert_eq!(&b[205..], &hex("00 03 03 41 42 00 00 FF FF FF FF 00 00 00")[..]);
}

// --- logic ---

#[test]
fn find_enhancement_value_vectors() {
    data();
    let f = |id: u32, set: fn(&mut Item, u8), lvl: u8, m: u32| {
        let mut it = gd().items.items.new_item(id, true);
        set(&mut it, lvl);
        enhance::find_enhancement_value(&it, m)
    };
    let life = |i: &mut Item, v| i.life_enhance = v;
    let power = |i: &mut Item, v| i.power_enhance = v;
    let mag = |i: &mut Item, v| i.mag_enhance = v;
    let crit = |i: &mut Item, v| i.crit_enhance = v;
    assert_eq!([0, 1, 5, 29].map(|l| f(ARMOR, life, l, 90000043)), [100, 120, 340, 4000]);
    assert_eq!([0, 2, 29].map(|l| f(SWORD, power, l, 90000044)), [10, 18, 300]);
    assert_eq!([0, 3, 29].map(|l| f(ARMOR, mag, l, 90000045)), [10, 19, 250]);
    assert_eq!([0, 29].map(|l| f(ARMOR, crit, l, 90000046)), [5, 100]);
    assert_eq!(f(SWORD, life, 0, 90000043), 0);
    assert_eq!(f(SWORD, power, 0, 90000054), 0);
    assert_eq!(f(ARMOR, life, 30, 90000043), 0);
}

#[test]
fn shop_buy_charges_gold_then_capacity() {
    let mut t = T::new();
    t.pc().set_gold(5000);
    t.sent();
    // no window: nothing
    t.w.sessions.get_mut(&t.sid).unwrap().script.dialog = None;
    shop::on_npc_shop_buy(&mut t.w, t.sid, &mut shop_pkt(0x0602, &[(POTION, 2)])).unwrap();
    assert!(t.sent().is_empty());
    assert_eq!(t.pc().gold(), 5000);
    t.w.sessions.get_mut(&t.sid).unwrap().script.dialog = Some(RUN);
    t.win().shop = Some(ShopWindow { run: RUN, shop: Some(SHOP), ..Default::default() });
    // 2 x `(1000 * 0.5) as u32` = 1000, 1 x max(1, `0.5 as u32`) = 1, SWORD is not sold here, count 0 skipped.
    let goods = [(POTION, 2), (CHEAP, 1), (SWORD, 1), (POTION, 0)];
    shop::on_npc_shop_buy(&mut t.w, t.sid, &mut shop_pkt(0x0602, &goods)).unwrap();
    assert_eq!(t.pc().gold(), 3999);
    let mut p = t.sent();
    // each `add_item` (item-add, CAP, message, CAP) for the 2 bought entries, then gold, then CAP.
    assert_eq!(p.len(), 10);
    assert_eq!(p.iter().filter(|p| p[..2] == [0x09, 0xD4]).count(), 2);
    let tail = p.split_off(8);
    assert_eq!(tail[0], pk::gold_update(3999));
    assert_eq!(&tail[1][..2], &pk::capacity(0, 0, 0, 0)[..2]);
}

#[test]
fn shop_buy_stops_at_wallet() {
    let mut t = T::new();
    t.pc().set_gold(999);
    t.win().shop = Some(ShopWindow { run: RUN, shop: Some(SHOP), ..Default::default() });
    shop::on_npc_shop_buy(&mut t.w, t.sid, &mut shop_pkt(0x0602, &[(POTION, 2), (CHEAP, 3)])).unwrap();
    assert_eq!(t.pc().gold(), 996);
}

/// security: an event buy window charges its own rate (not `buy_rate`, which is 0 by default and would charge 1 gold
/// per item), and a sell window buys nothing.
#[test]
fn shop_event_buy_rate_and_sell_window() {
    let mut t = T::new();
    t.pc().set_gold(5000);
    t.w.sessions.get_mut(&t.sid).unwrap().script.current_event = Some(1);
    t.win().shop = Some(ShopWindow { run: RUN, shop: None, goods: vec![POTION], rate: 1000, sell: false });
    shop::on_npc_shop_buy(&mut t.w, t.sid, &mut shop_pkt(0x0602, &[(POTION, 2)])).unwrap();
    assert_eq!(t.pc().gold(), 3000);
    t.win().shop = Some(ShopWindow { run: RUN, shop: None, goods: vec![POTION], rate: 1000, sell: true });
    shop::on_npc_shop_buy(&mut t.w, t.sid, &mut shop_pkt(0x0602, &[(POTION, 1)])).unwrap();
    assert_eq!(t.pc().gold(), 3000);
}

#[test]
fn shop_sell_pays_clamped_count() {
    let mut t = T::new();
    let slot = t.give(POTION, 2);
    t.win().shop = Some(ShopWindow { run: RUN, shop: Some(SHOP), ..Default::default() });
    t.sent();
    // count 5 is clamped to the stack of 2: `(2000 * 0.1) as u32` = 200; the missing slot 999 is skipped.
    shop::on_npc_shop_sell(&mut t.w, t.sid, &mut shop_pkt(0x0604, &[(999, 1), (slot, 5)])).unwrap();
    assert_eq!(t.pc().gold(), 200);
    let p = t.sent();
    assert_eq!(p.last().map(|p| &p[..2]), Some(&pk::capacity(0, 0, 0, 0)[..2]));
    assert!(p.contains(&pk::gold_update(200)));
}

/// security: a slot repeated in one sell packet is sold once.
#[test]
fn shop_sell_repeated_slot_sold_once() {
    let mut t = T::new();
    let slot = t.give(POTION, 2);
    t.win().shop = Some(ShopWindow { run: RUN, shop: Some(SHOP), ..Default::default() });
    shop::on_npc_shop_sell(&mut t.w, t.sid, &mut shop_pkt(0x0604, &[(slot, 1), (slot, 1)])).unwrap();
    assert_eq!(t.pc().gold(), 100);
    assert_eq!(t.pc().inventory.get_item(slot).map(|i| i.stack), Some(1));
}

#[test]
fn warehouse_put_limit_and_window() {
    let mut t = T::new();
    let slot = t.give(POTION, 2);
    let put = |t: &mut T| {
        let mut d = hex("09 FC");
        d.extend(slot.to_be_bytes());
        d.extend(1u16.to_be_bytes());
        ware::on_item_ware_put(&mut t.w, t.sid, &mut Packet::from_data(d)).unwrap();
        t.sent().pop()
    };
    assert_eq!(put(&mut t), Some(P::ware_put_result(-1)));
    t.win().warehouse = Some((RUN, WarehousePlace::FarEast));
    for id in [SWORD, ARMOR] {
        let it = gd().items.items.new_item(id, true);
        t.pc().inventory.add_ware_item(WarehousePlace::FarEast, it, &gd().items.items);
    }
    assert_eq!(put(&mut t), Some(P::ware_put_result(-4)));
    // each Storage Extension adds 20 slots; only 10 count
    t.pc().a_int[lumeris_map_core::item::WARE_EXTENSION_KEY] = 99;
    assert_eq!(lumeris_map_core::item::ware_limit(t.pc()), 2 + 200);
    t.pc().a_int[lumeris_map_core::item::WARE_EXTENSION_KEY] = 1;
    assert_eq!(lumeris_map_core::item::ware_limit(t.pc()), 22);
    assert_eq!(put(&mut t), Some(P::ware_put_result(0)));
}

/// security: with a full bag and a full warehouse a shop buy charges nothing and adds no warehouse entry.
#[test]
fn shop_buy_refused_with_bag_and_warehouse_full() {
    let mut t = T::new();
    for _ in 0..101 {
        t.give(SWORD, 1);
    }
    for id in [SWORD, ARMOR] {
        let it = gd().items.items.new_item(id, true);
        t.pc().inventory.add_ware_item(WarehousePlace::FarEast, it, &gd().items.items);
    }
    t.pc().set_gold(5000);
    t.win().shop = Some(ShopWindow { run: RUN, shop: Some(SHOP), ..Default::default() });
    shop::on_npc_shop_buy(&mut t.w, t.sid, &mut shop_pkt(0x0602, &[(POTION, 1)])).unwrap();
    assert_eq!(t.pc().gold(), 5000);
    assert_eq!(t.pc().inventory.ware_total_count(), 2);
}

/// A rental item cannot be stored.
#[test]
fn warehouse_put_refuses_rental() {
    let mut t = T::new();
    let slot = t.give(POTION, 1);
    t.pc().inventory.get_item_mut(slot).unwrap().rental = true;
    t.win().warehouse = Some((RUN, WarehousePlace::FarEast));
    let mut d = hex("09 FC");
    d.extend(slot.to_be_bytes());
    d.extend(1u16.to_be_bytes());
    ware::on_item_ware_put(&mut t.w, t.sid, &mut Packet::from_data(d)).unwrap();
    assert_eq!(t.sent().pop(), Some(P::ware_put_result(-99)));
    assert!(t.pc().inventory.get_item(slot).is_some());
}

#[test]
fn warehouse_put_count_checks() {
    let mut t = T::new();
    let slot = t.give(POTION, 2);
    t.win().warehouse = Some((RUN, WarehousePlace::FarEast));
    for (count, r) in [(3u16, -3), (0, -3), (2, 0)] {
        let mut d = hex("09 FC");
        d.extend(slot.to_be_bytes());
        d.extend(count.to_be_bytes());
        ware::on_item_ware_put(&mut t.w, t.sid, &mut Packet::from_data(d)).unwrap();
        assert_eq!(t.sent().pop(), Some(P::ware_put_result(r)), "count {count}");
    }
}

fn enhance_pkt(slot: u32, material: u32) -> Packet {
    let mut d = hex("13 C5");
    for v in [slot, material, 0, 0, 0] {
        d.extend(v.to_be_bytes());
    }
    d.extend([0, 0]);
    Packet::from_data(d)
}

/// The success roll is `w.rnd(0, 9999) <= 6000` (inclusive); find a seed for each outcome.
fn seed_for(success: bool) -> u64 {
    (0..).find(|s| (StdRng::seed_from_u64(*s).random_range(0..=9999) <= 6000) == success).unwrap()
}

fn enhance_once(success: bool) -> (T, u32) {
    let mut t = T::new();
    let slot = t.give(SWORD, 1);
    t.give(POWER, 3);
    t.pc().set_gold(10000);
    t.win().enhance = Some(RUN);
    t.w.rng = StdRng::seed_from_u64(seed_for(success));
    t.sent();
    enhance::on_item_enhance_confirm(&mut t.w, t.sid, &mut enhance_pkt(slot, POWER)).unwrap();
    (t, slot)
}

/// The customization room lists only the DEM arm and body parts; the smithy leaves every DEM part out. An arm part
/// enhances like a weapon.
#[test]
fn enhance_parts_window_and_arm_part_values() {
    let mut t = T::new();
    let sword = t.give(SWORD, 1);
    let arm = t.give(ARM_PART, 1);
    let body = t.give(BODY_PART, 1);
    t.give(HEAD_PART, 1);
    let power = t.give(POWER, 1);
    assert_eq!(enhance::opener_list(&t.w, t.k, true), vec![arm, body, power]);
    assert_eq!(enhance::opener_list(&t.w, t.k, false), vec![sword, power]);
    let it = gd().items.items.new_item(ARM_PART, true);
    assert_eq!(enhance::find_enhancement_value(&it, POWER), 10);
    let it = gd().items.items.new_item(BODY_PART, true);
    assert_eq!(enhance::find_enhancement_value(&it, 90000043), 100);
}

#[test]
fn enhance_success_with_seeded_rng() {
    let (mut t, slot) = enhance_once(true);
    assert_eq!(t.pc().gold(), 5000);
    let it = t.pc().inventory.get_item(slot).unwrap().clone();
    assert_eq!((it.refine, it.power_enhance), (1, 1));
    assert_eq!(&it.stats[1..4], &[10, 10, 10]);
}

/// A BoostPower passive adds its own variable to the rate for a power crystal.
#[test]
fn enhance_boost_power_passive_bonus() {
    use lumeris_map_core::combat::additions::{AdditionCore, BaseKind, Buff, Class};
    let mut t = T::new();
    let slot = t.give(SWORD, 1);
    t.give(POWER, 3);
    t.pc().set_gold(10000);
    let mut core = AdditionCore::new("BoostPower", BaseKind::Passive, None, 0, i32::MAX);
    core.set_var("BoostPower", 1500);
    t.pc().status.additions.insert("BoostPower".into(), Box::new(Buff::new(core, Class::Passive)));
    t.win().enhance = Some(RUN);
    t.sent();
    enhance::on_item_enhance_confirm(&mut t.w, t.sid, &mut enhance_pkt(slot, POWER)).unwrap();
    let sent = t.sent();
    use lumeris_map_core::packets::social::chat::chat_public;
    assert!(sent.contains(&chat_public(0xFFFF_FFFF, "Passive skill bonus: 強化技能-力 -15%")));
    assert!(sent.contains(&chat_public(0xFFFF_FFFF, "Your final enhance success rate: 75%")));
}

#[test]
fn enhance_failure_with_seeded_rng() {
    let (mut t, slot) = enhance_once(false);
    assert_eq!(t.pc().gold(), 5000);
    // `delete_item` on failure: the item is gone.
    assert!(t.pc().inventory.get_item(slot).is_none());
    let p = t.sent();
    assert!(p.contains(&hex("13 C6 00 00 64 00 01 00 00")), "R(0, refine+1, refine)");
}

#[test]
fn enhance_gates() {
    // no window: nothing at all
    let mut t = T::new();
    let slot = t.give(SWORD, 1);
    t.give(POWER, 1);
    t.pc().set_gold(10000);
    t.sent();
    enhance::on_item_enhance_confirm(&mut t.w, t.sid, &mut enhance_pkt(slot, POWER)).unwrap();
    assert!(t.sent().is_empty());
    // not enough gold: 0xFF, nothing charged
    t.win().enhance = Some(RUN);
    t.pc().set_gold(4999);
    t.sent();
    enhance::on_item_enhance_confirm(&mut t.w, t.sid, &mut enhance_pkt(slot, POWER)).unwrap();
    assert_eq!(t.pc().gold(), 4999);
    // security: an item that is no crystal for this weapon takes the no-material path, free
    t.pc().set_gold(10000);
    let potion = t.give(POTION, 1);
    let _ = potion;
    enhance::on_item_enhance_confirm(&mut t.w, t.sid, &mut enhance_pkt(slot, POTION)).unwrap();
    assert_eq!(t.pc().gold(), 10000);
    assert_eq!(t.pc().inventory.get_item(slot).unwrap().refine, 0);
}

#[test]
fn synthese_first_id_wins() {
    let mut t = T::new();
    t.win().synthese = Some(Vec::new());
    // n=2: ids 5, 5; counts 1, 2
    let d = hex("13 B6 02 00 00 00 05 00 00 00 05 00 00 00 00 00 00 00 00 00 00 00 01 00 02");
    shop::on_npc_synthese(&mut t.w, t.sid, &mut Packet::from_data(d)).unwrap();
    assert_eq!(t.win().synthese, Some(vec![(5, 1)]));
    // ids without a recipe are dropped, so the list stays bounded by the recipe table
    let d = hex("13 B6 01 00 00 00 06 00 00 00 00 00 00 00 03");
    shop::on_npc_synthese(&mut t.w, t.sid, &mut Packet::from_data(d)).unwrap();
    assert_eq!(t.win().synthese, Some(vec![(5, 1)]));
}

#[test]
fn synthese_recipe_needs_its_skill_and_level() {
    T::new();
    assert!(shop::synthese_allowed(9, 1500, 3));
    assert!(shop::synthese_allowed(9, 1500, 5));
    assert!(!shop::synthese_allowed(9, 1500, 2));
    assert!(!shop::synthese_allowed(9, 1501, 10));
    assert!(!shop::synthese_allowed(77, 1500, 10));
}

#[test]
fn mannequin_answers() {
    let mut t = T::new();
    let mut p = Packet::from_data(hex("1C 4C 00"));
    lumeris_map_core::item::window::mannequin::on_mannequin_ex_save(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.sent(), vec![P::mannequin_result2(0x1C4D, 0, 0)]);
}

#[test]
fn synthese_huge_need_does_not_wrap() {
    let mut t = T::new();
    t.pc().set_gold(10);
    t.give(POTION, 5);
    let k = t.k;
    shop::craft(&mut t.w, k, &[(8, u16::MAX)], false);
    assert_eq!(t.pc().gold(), 10);
}

#[test]
fn synthese_gold_is_charged_once_per_order() {
    let mut t = T::new();
    let k = t.k;
    t.pc().set_gold(99);
    t.give(CHEAP, 3);
    shop::craft(&mut t.w, k, &[(10, 3)], false);
    assert_eq!(t.pc().gold(), 99);
    t.pc().set_gold(100);
    shop::craft(&mut t.w, k, &[(10, 3)], false);
    assert_eq!(t.pc().gold(), 0);
    let power = t.pc().inventory.get_container(ContainerType::Body).iter().filter(|i| i.id == POWER);
    assert_eq!(power.map(|i| u32::from(i.stack)).sum::<u32>(), 3);
}

#[test]
fn synthese_single_product_always_made() {
    let mut t = T::new();
    let k = t.k;
    t.give(CHEAP, 200);
    for _ in 0..200 {
        shop::craft(&mut t.w, k, &[(10, 1)], true);
    }
    let power = t.pc().inventory.get_container(ContainerType::Body).iter().filter(|i| i.id == POWER);
    assert_eq!(power.map(|i| u32::from(i.stack)).sum::<u32>(), 200);
}

#[test]
fn synthese_records_the_made_recipe() {
    let mut t = T::new();
    let k = t.k;
    t.give(CHEAP, 2);
    shop::craft(&mut t.w, k, &[(10, 1)], true);
    let words = shop::recipe_words(t.pc());
    assert_eq!(words[0], 1 << 9);
    assert!(t.sent().contains(&P::recipe_record(&words)));
    // a recipe already made is not sent again
    shop::craft(&mut t.w, k, &[(10, 1)], true);
    assert!(!t.sent().contains(&P::recipe_record(&words)));
}

#[test]
fn synthese_locked_original_is_not_a_material() {
    let mut t = T::new();
    let k = t.k;
    let slot = t.give(CHEAP, 1);
    t.pc().inventory.get_item_mut(slot).unwrap().change_mode = true;
    shop::craft(&mut t.w, k, &[(10, 1)], true);
    assert!(t.pc().inventory.get_container(ContainerType::Body).iter().all(|i| i.id != POWER));
    assert!(t.pc().inventory.get_item(slot).is_some());
}

#[test]
fn master_enhance_confirm_charges_gold() {
    let mut t = T::new();
    let slot = t.give(SWORD, 1);
    t.give(CHEAP, 1);
    t.pc().set_gold(6000);
    t.win().master_enhance = true;
    let mut d = hex("1F 57");
    d.extend(slot.to_be_bytes());
    d.extend(CHEAP.to_be_bytes());
    enhance::on_item_master_enhance_confirm(&mut t.w, t.sid, &mut Packet::from_data(d)).unwrap();
    assert!(t.pc().inventory.get_item(slot).unwrap().potential);
    assert_eq!(t.pc().gold(), 1000);
}

#[test]
fn fusion_check_result_is_enforced() {
    let mut t = T::new();
    let k = t.k;
    let effect = t.give(SWORD, 1);
    let view = t.give(HIGH_SWORD, 1);
    t.pc().set_gold(10000);
    let r = lumeris_map_core::script::api::shop::fuse(&mut t.w, k, view, effect, 1000, 100);
    assert_eq!(r, (FusionResult::LvTooLow, false));
    assert_eq!(t.pc().gold(), 10000);
    assert!(t.pc().inventory.get_item(view).is_some());
    // one item as view and effect
    let r = lumeris_map_core::script::api::shop::fuse(&mut t.w, k, effect, effect, 0, 100);
    assert_eq!(r, (FusionResult::Failed, false));
    assert!(t.pc().inventory.get_item(effect).is_some());
}
