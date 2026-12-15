//! Partner tests: summon/feed/equip, golem shop with an offline owner, possession + recover, partner rules.

use std::sync::{Arc, Mutex, Once};

use lumeris_db::actor::{Actor, ActorGolem, GolemShopItem, GolemType};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::{Dup, GameData};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, EquipSlot, Item};
use lumeris_db::partner::PartnerFood;
use lumeris_db::persist::{PartnerRecord, PartnerRow};
use lumeris_map_core::combat::MobAiState;
use lumeris_map_core::partner::{self, partner as pt};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, hex, op};
use lumeris_map_core::world::{HandlerKind, World};

const PARTNER_ITEM: u32 = 7000;
const PARTNER_ITEM2: u32 = 7001;
const FOOD: u32 = 8000;
const FOOD2: u32 = 8001;
/// a snack for ranks 81..=110 only
const FOOD_HI: u32 = 8002;
const WEAPON: u32 = 9000;
const GOLEM_ITEM: u32 = 9100;
const SWORD: u32 = 9200;
const APID: u32 = 42;
const HEAL_MAP: u32 = 10023001;

fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let row = |id: u32, ty: &str, marionette: u32, pet: u32| {
            let mut f = vec!["0".to_string(); 171];
            f[0] = id.to_string();
            f[5] = ty.into();
            f[167] = marionette.to_string();
            f[168] = pet.to_string();
            f.join(",")
        };
        let mut gd: GameData = fixture();
        let mut heal = gd.maps.maps[&FIXTURE_MAP].clone();
        (heal.id, heal.flags) = (HEAL_MAP, lumeris_db::map::MapFlags::HEALING);
        gd.maps.maps.insert(HEAL_MAP, heal);
        let csv = [
            row(PARTNER_ITEM, "PARTNER", 0, 7),
            row(PARTNER_ITEM2, "PARTNER", 0, 8),
            row(FOOD, "FOOD", 0, 0),
            row(FOOD2, "FOOD", 0, 0),
            row(FOOD_HI, "FOOD", 0, 0),
            row(WEAPON, "UNION_WEAPON", 0, 0),
            row(GOLEM_ITEM, "GOLEM", 1, 0),
            row(SWORD, "SWORD", 0, 0),
        ]
        .join("\n");
        gd.items.items.add_csv("t.csv", &csv, &Default::default());
        let (partners, _) = lumeris_db::partner::data::parse_partner_info(
            "x",
            "7,Pochi,1,1,0,0,HUMAN_5,3,0,400,BLOW,0,1.5,\n8,Kuro,1,1,0,0,HUMAN_5,3,0,400,BLOW,0,1.5,\n",
            &Default::default(),
        );
        gd.partners.partners = partners;
        let food = PartnerFood {
            item_id: FOOD,
            next_feed_time: 600,
            rank_exp: 10,
            reliability_up_rate: 150,
            rank_min: 1,
            rank_max: 110,
            system_id: 0,
        };
        let hi = PartnerFood { item_id: FOOD_HI, rank_min: 81, ..food.clone() };
        gd.partners.foods.insert(FOOD, food, Dup::FirstWins);
        gd.partners.foods.insert(FOOD_HI, hi, Dup::FirstWins);
        let m = lumeris_db::marionette::Marionette {
            id: 1,
            pict_id: 0x1234,
            ..Default::default()
        };
        gd.marionettes.items.insert(1, m, Dup::FirstWins);
        let r = lumeris_db::partner::PartnerFoodRecipe {
            input_id: FOOD,
            material_id: FOOD,
            count: 1,
            output_id: SWORD,
        };
        let r2 = lumeris_db::partner::PartnerFoodRecipe { material_id: WEAPON, count: 2, ..r.clone() };
        gd.partners.recipes.insert(FOOD, vec![r, r2], Dup::FirstWins);
        let r3 = lumeris_db::partner::PartnerFoodRecipe { input_id: FOOD2, material_id: FOOD2, count: 2, output_id: SWORD };
        gd.partners.recipes.insert(FOOD2, vec![r3], Dup::FirstWins);
        // condition cube unique id 5; 6 is a free-setting one (own enemy HP <= ○%)
        let mut cube = vec!["0"; 24];
        (cube[0], cube[1], cube[3]) = ("5", "900", "c");
        let mut free = cube.clone();
        (free[0], free[1], free[18], free[22]) = ("6", "901", "13", "1");
        let csv = format!("{}\n{}", cube.join(","), free.join(","));
        gd.partners.cubes = lumeris_db::partner::cube::parse_actcube("c.csv", &csv).0;
        lumeris_db::data::install(gd);
        let mut h = lumeris_map_core::hooks::Hooks::NOOP;
        h.ai.state = ai_state;
        assert!(lumeris_map_core::hooks::install(h));
        let c = lumeris_map_core::config::Config { quest_rate: 100, ..Default::default() };
        assert!(lumeris_map_core::config::install(c));
    });
}

/// The AI state every mob reports while a kill test runs.
static AI: Mutex<Option<&'static MobAiState>> = Mutex::new(None);

fn ai_state(_: &World, _: ActorKey) -> Option<&'static MobAiState> {
    *AI.lock().unwrap()
}

fn world() -> TestWorld {
    install();
    TestWorld::new()
}

fn new_item(id: u32) -> Item {
    lumeris_db::data::gd().items.items.new_item(id, true)
}

fn give(w: &mut World, pc: ActorKey, c: ContainerType, item: Item) -> u32 {
    let items = &lumeris_db::data::gd().items.items;
    let p = w.pc_mut(pc).unwrap();
    p.inventory.add_item(c, item, items).unwrap();
    p.inventory.last_item().unwrap()
}

/// A PC with the partner item on PET and its record in the store, summoned.
fn summoned(t: &mut TestWorld) -> (lumeris_map_core::SessionId, ActorKey, ActorKey) {
    summoned_on(t, FIXTURE_MAP)
}

fn summoned_on(t: &mut TestWorld, map: u32) -> (lumeris_map_core::SessionId, ActorKey, ActorKey) {
    let (sid, pc) = t.add_pc(map, 100, 100);
    let mut it = new_item(PARTNER_ITEM);
    it.actor_partner_id = APID;
    let slot = give(&mut t.w, pc, ContainerType::Pet, it);
    let mut row =
        PartnerRow::new_for_item(lumeris_db::data::gd().partners.get_partner_data(7).unwrap());
    row.apid = APID;
    t.w.partner.store.insert(
        APID,
        PartnerRecord {
            row,
            ..Default::default()
        },
    );
    t.step(|w| pt::send_partner(w, pc, slot));
    let k = t.w.pc(pc).unwrap().partner.expect("summoned");
    t.sent(sid);
    (sid, pc, k)
}

fn partner_of(w: &World, k: ActorKey) -> &lumeris_db::actor::ActorPartner {
    w.resolve(k).and_then(|a| a.actor.as_partner()).unwrap()
}

fn sent_contains(pkts: &[Vec<u8>], needle: &[u8]) -> bool {
    pkts.iter()
        .any(|p| p.windows(needle.len()).any(|w| w == needle))
}

#[test]
fn summon_feed_equip() {
    let mut t = world();
    let (sid, pc, k) = summoned(&mut t);
    let p = partner_of(&t.w, k);
    assert_eq!(
        (p.actor_partner_id, p.owner, p.level(), p.base.range),
        (APID, Some(pc), 1, 500)
    );
    assert!(p.base.hp > 0 && p.base.hp == p.base.max_hp);
    let rt = t.w.actor_rt(k).unwrap();
    assert!(
        ["TalkAtFreeTime", "Recover"]
            .iter()
            .all(|n| rt.tasks.contains_key(*n))
    );

    // feed: feed-result, Feed task, a second feed is refused (not hungry yet)
    let food = give(&mut t.w, pc, ContainerType::Body, new_item(FOOD));
    assert!(t.step(|w| pt::on_partner_feed(w, pc, food)));
    let ops = t.ops(sid);
    assert!(ops.contains(&0x219C), "{ops:04X?}");
    assert!(t.w.actor_rt(k).unwrap().tasks.contains_key("Feed"));
    assert_eq!(partner_of(&t.w, k).reliability_up_rate, 150);
    assert!(!t.step(|w| pt::on_partner_feed(w, pc, food)));

    // equip: partner gear has no 30 s lock, so it goes on right after the summon
    let wslot = give(&mut t.w, pc, ContainerType::Body, new_item(WEAPON));
    let mut pkt = hex("21 8A 00 00 00 00");
    pkt.extend_from_slice(&wslot.to_be_bytes());
    pkt.push(0);
    t.packet(sid, &pkt).unwrap();
    assert!(t.ops(sid).contains(&0x218B));
    assert_eq!(
        partner_of(&t.w, k)
            .equipments
            .get(&0)
            .map(|i| (i.id, i.stack)),
        Some((WEAPON, 1))
    );
    // write-through store
    assert_eq!(
        t.w.partner.store.get(&APID).map(|r| r.equips.len()),
        Some(1)
    );

    // unequip (slot 0xFFFFFFFF, union weapon = 0)
    t.packet(sid, &hex("21 8A 00 00 00 00 FF FF FF FF 00"))
        .unwrap();
    assert!(t.ops(sid).contains(&0x218B));
    assert!(partner_of(&t.w, k).equipments.is_empty());

    // logout drops the partner and its tasks
    t.step(|w| partner::on_logout(w, sid)).unwrap();
    assert!(t.w.resolve(k).is_none());
    assert!(t.w.pc(pc).unwrap().partner.is_none());
}

/// security: a summon needs the partner item worn in the PET slot; the same item in the bag (a deferred summon that
/// finds it unequipped) brings out nothing.
#[test]
fn summon_needs_the_worn_partner_item() {
    let mut t = world();
    let (_, pc) = t.add_pc(FIXTURE_MAP, 100, 100);
    let mut it = new_item(PARTNER_ITEM);
    it.actor_partner_id = APID;
    let slot = give(&mut t.w, pc, ContainerType::Body, it);
    let mut row = PartnerRow::new_for_item(lumeris_db::data::gd().partners.get_partner_data(7).unwrap());
    row.apid = APID;
    t.w.partner.store.insert(APID, PartnerRecord { row, ..Default::default() });
    t.step(|w| pt::send_partner(w, pc, slot));
    assert!(t.w.pc(pc).unwrap().partner.is_none());
}

/// A deferred summon that finds a fresh partner item unequipped still binds the new record to it (no orphan row) but
/// summons nothing; worn, it summons.
#[test]
fn loaded_partner_binds_even_when_unequipped() {
    for (c, summons) in [(ContainerType::Body, false), (ContainerType::Pet, true)] {
        let mut t = world();
        let (_, pc) = t.add_pc(FIXTURE_MAP, 100, 100);
        let it = new_item(PARTNER_ITEM);
        let slot = give(&mut t.w, pc, c, it.clone());
        let mut row = PartnerRow::new_for_item(lumeris_db::data::gd().partners.get_partner_data(7).unwrap());
        row.apid = APID;
        t.step(|w| pt::bind_loaded_partner(w, pc, slot, &it, APID, PartnerRecord { row, ..Default::default() }));
        let p = t.w.pc(pc).unwrap();
        assert_eq!(p.inventory.get_item(slot).map(|i| i.actor_partner_id), Some(APID), "{c:?}");
        assert!(t.w.partner.store.contains_key(&APID));
        assert_eq!(p.partner.is_some(), summons, "{c:?}");
    }
}

/// A partner saved hurt is summoned at full HP/MP/SP, and the owner's last hp/mp/sp packet says so.
#[test]
fn summon_sends_refilled_hpmpsp() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 100, 100);
    let mut it = new_item(PARTNER_ITEM);
    it.actor_partner_id = APID;
    let slot = give(&mut t.w, pc, ContainerType::Pet, it);
    let mut row = PartnerRow::new_for_item(lumeris_db::data::gd().partners.get_partner_data(7).unwrap());
    (row.apid, row.hp, row.maxhp) = (APID, 1, 500);
    t.w.partner.store.insert(APID, PartnerRecord { row, ..Default::default() });
    t.sent(sid);
    t.step(|w| pt::send_partner(w, pc, slot));
    let last = t.sent(sid).into_iter().rfind(|p| op(p) == 0x218E).expect("hp/mp/sp sent");
    assert_eq!(last[7..19], last[20..32], "current = max");
}

/// Feed: rank 110 -> rank exp 0, no "gained" message; the feed-result rank byte is the raw rank.
#[test]
fn feed_rank_110() {
    let mut t = world();
    let (sid, pc, k) = summoned(&mut t);
    t.w.resolve_mut(k)
        .unwrap()
        .actor
        .as_partner_mut()
        .unwrap()
        .rank = 110;
    let food = give(&mut t.w, pc, ContainerType::Body, new_item(FOOD));
    assert!(t.step(|w| pt::on_partner_feed(w, pc, food)));
    let sent = t.sent(sid);
    let fr = sent.iter().find(|p| op(p) == 0x219C).unwrap();
    assert_eq!(*fr.last().unwrap(), 110);
    assert!(!sent_contains(&sent, b"gained"));
}

/// Equip requirement order: a PC that is not alive, with a mood-0 partner -> -3 (not -32).
#[test]
fn equip_requirement_order() {
    let mut t = world();
    let (_, pc, k) = summoned(&mut t);
    let w = &mut t.w;
    w.pc_mut(pc).unwrap().c_int.remove("LastPartnerEquipTick");
    w.resolve_mut(k)
        .unwrap()
        .actor
        .as_partner_mut()
        .unwrap()
        .mood = 0;
    w.pc_mut(pc).unwrap().buff.set(BuffFlag::Dead, true);
    let item = new_item(WEAPON);
    assert_eq!(pt::check_equip_requirement(w, pc, &item), -3);
    w.pc_mut(pc).unwrap().buff.set(BuffFlag::Dead, false);
    assert_eq!(pt::check_equip_requirement(w, pc, &item), -32);
}

/// The 30 s lock is on the partner itself: right after a summon the PET-slot partner equip is refused (-33) and
/// nothing is summoned, while the lock is waived on a Healing map. Partner gear is never locked.
#[test]
fn partner_equip_lock_is_on_the_partner() {
    let mut t = world();
    let (sid, pc, k) = summoned(&mut t);
    assert!(pt::equip_locked(&t.w, pc));
    assert_eq!(pt::check_equip_requirement(&mut t.w, pc, &new_item(WEAPON)), 0);
    // unequip, then equip a partner again at once: refused, no summon
    let slot = t.w.pc(pc).unwrap().inventory.equipment(EquipSlot::Pet).unwrap().slot;
    t.step(|w| lumeris_map_core::item::equip::on_item_move(w, pc, slot, ContainerType::Body as u8, 1, false));
    assert!(t.w.resolve(k).is_none() && t.w.pc(pc).unwrap().partner.is_none());
    t.sent(sid);
    let code = |t: &mut TestWorld| {
        t.step(|w| lumeris_map_core::item::equip::equip(w, pc, slot));
        t.sent(sid).iter().find(|p| op(p) == 0x09E8).map(|p| p[7] as i8)
    };
    assert_eq!(code(&mut t), Some(-33));
    assert!(t.w.pc(pc).unwrap().partner.is_none());
    // once the lock has run out the usual requirements decide (the fixture item fits no race: -13)
    t.w.pc_mut(pc).unwrap().c_int.remove("LastPartnerEquipTick");
    assert_eq!(code(&mut t), Some(-13));
    let (_, hpc, _) = summoned_on(&mut t, HEAL_MAP);
    assert!(!pt::equip_locked(&t.w, hpc));
}

/// A sell golem placed at logout trades with a buyer from the owner's inventory snapshot; the trade is
/// all-or-nothing and gold is checked.
/// A gatherer golem (Plant..Strange) stands with a mob handler (AI mode 0) and the `GolemTask`; a shop golem keeps
/// the Null handler.
#[test]
fn golem_gatherer_gets_mob_handler() {
    let mut t = world();
    let (osid, owner) = t.add_pc(FIXTURE_MAP, 50, 50);
    let _ = owner;
    let g = ActorGolem { golem_type: GolemType::Plant, item: Some(new_item(GOLEM_ITEM)), ..Default::default() };
    let s = t.w.session_mut(osid).unwrap();
    s.partner.golem = Some(g);
    s.golem_logout = true;
    t.step(|w| partner::on_logout(w, osid)).unwrap();
    let gk = t.w.maps[&FIXTURE_MAP]
        .actors_by_id
        .values()
        .copied()
        .find(|&k| matches!(t.w.resolve(k).map(|a| &a.actor), Some(Actor::Golem(_))))
        .expect("golem placed");
    assert_eq!(t.w.actor_rt(gk).unwrap().handler, HandlerKind::Mob);
    assert!(t.w.task_names().iter().any(|n| n == "GolemTask"));
}

#[test]
fn golem_shop_offline_owner() {
    let mut t = world();
    let (osid, owner) = t.add_pc(FIXTURE_MAP, 50, 50);
    let mut stock = new_item(FOOD);
    stock.stack = 5;
    let key = give(&mut t.w, owner, ContainerType::Body, stock);
    let mut g = ActorGolem {
        golem_type: GolemType::Sell,
        title: "A".into(),
        item: Some(new_item(GOLEM_ITEM)),
        ..Default::default()
    };
    g.sell_shop.insert(
        key,
        GolemShopItem {
            inventory_id: key,
            item_id: FOOD,
            count: 5,
            price: 100,
        },
    );
    let s = t.w.session_mut(osid).unwrap();
    s.partner.golem = Some(g);
    s.golem_logout = true;
    t.step(|w| partner::on_logout(w, osid)).unwrap();
    let gk = t.w.maps[&FIXTURE_MAP]
        .actors_by_id
        .values()
        .copied()
        .find(|&k| matches!(t.w.resolve(k).map(|a| &a.actor), Some(Actor::Golem(_))))
        .expect("golem placed");
    assert!(t.w.actor_rt(gk).unwrap().partner.owner_inventory.is_some());
    assert!(t.w.session(osid).unwrap().partner.golem.is_none());

    let (bsid, buyer) = t.add_pc(FIXTURE_MAP, 52, 52);
    t.w.pc_mut(buyer).unwrap().set_gold(250);
    t.sent(bsid);
    let gid = gk.id.0.to_be_bytes();
    let mut open = hex("17 FC");
    open.extend_from_slice(&gid);
    t.packet(bsid, &open).unwrap();
    let ops = t.ops(bsid);
    assert!(ops.len() >= 4, "{ops:04X?}"); // ok, header, one item, footer

    let buy = |n: u16| {
        let mut p = hex("18 03");
        p.extend_from_slice(&gid);
        p.push(1);
        p.extend_from_slice(&key.to_be_bytes());
        p.push(1);
        p.extend_from_slice(&n.to_be_bytes());
        p
    };
    let shop = |w: &World| match &w.resolve(gk).unwrap().actor {
        Actor::Golem(g) => (
            g.sell_shop.get(&key).map(|e| e.count),
            g.sold_item.get(&key).map(|e| e.count),
        ),
        _ => unreachable!(),
    };
    // 3 x 100 > 250 -> -7, nothing changes
    t.packet(bsid, &buy(3)).unwrap();
    assert_eq!(t.sent(bsid), [hex("18 04 F9 00 00 00")]);
    assert_eq!(
        (t.w.pc(buyer).unwrap().gold(), shop(&t.w)),
        (250, (Some(5), None))
    );
    // more than stocked -> -5
    t.packet(bsid, &buy(6)).unwrap();
    assert_eq!(t.sent(bsid), [hex("18 04 FB 00 00 00")]);
    // count 0 -> -2
    t.packet(bsid, &buy(0)).unwrap();
    assert_eq!(t.sent(bsid), [hex("18 04 FE 00 00 00")]);
    // 2 x 100 -> paid, stock 3, sold 2
    t.packet(bsid, &buy(2)).unwrap();
    assert_eq!(
        (t.w.pc(buyer).unwrap().gold(), shop(&t.w)),
        (50, (Some(3), Some(2)))
    );
    // the sale moved the logged-out owner's real items and gold at once
    assert_eq!(t.w.pc(owner).unwrap().gold(), 200);
    assert_eq!(t.w.pc(owner).unwrap().inventory.get_item(key).map(|i| i.stack), Some(3));
}

/// Golem setup through packets while online: count 0 removes, a missing slot is skipped.
#[test]
fn golem_sell_setup_packets() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    let mut stock = new_item(FOOD);
    stock.stack = 5;
    let key = give(&mut t.w, pc, ContainerType::Body, stock);
    t.w.session_mut(sid).unwrap().partner.golem = Some(ActorGolem::default());
    t.sent(sid);
    t.packet(sid, &hex("17 E8")).unwrap();
    assert_eq!(t.sent(sid), [hex("17 E9 00 00 00 00 64 01 00 00 00")]);
    let setup = |count: u16| {
        let mut p = hex("17 EB 02");
        p.extend_from_slice(&key.to_be_bytes());
        p.extend_from_slice(&hex("00 00 99 99 02"));
        p.extend_from_slice(&count.to_be_bytes());
        p.extend_from_slice(&hex("00 01 02 00 00 00 64 00 00 00 64 02 41 00"));
        p
    };
    t.packet(sid, &setup(2)).unwrap();
    let g = t.w.session(sid).unwrap().partner.golem.clone().unwrap();
    assert_eq!(g.sell_shop.len(), 1, "missing slot 0x9999 skipped");
    assert_eq!(
        (
            g.sell_shop[&key].count,
            g.sell_shop[&key].price,
            g.title.as_str()
        ),
        (2, 100, "A")
    );
    t.packet(sid, &setup(0)).unwrap();
    assert!(
        t.w.session(sid)
            .unwrap()
            .partner
            .golem
            .as_ref()
            .unwrap()
            .sell_shop
            .is_empty()
    );
}

/// A gather task needs an active Golem Gathering Permission; a shop task does not; the permission adds up.
#[test]
fn golem_gather_needs_permit() {
    use lumeris_map_core::partner::golem::set_golem_type;
    use lumeris_map_core::timed::boost::{GOLEM_GATHER, give_golem_gather_permit};
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    t.w.session_mut(sid).unwrap().partner.golem = Some(ActorGolem::default());
    let now = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
    let ty = |t: &TestWorld| t.w.session(sid).unwrap().partner.golem.as_ref().unwrap().golem_type;
    t.sent(sid);
    assert!(set_golem_type(&mut t.w, sid, GolemType::Sell, now));
    assert!(!set_golem_type(&mut t.w, sid, GolemType::Plant, now), "no permit");
    assert_eq!(ty(&t), GolemType::Sell);
    assert_eq!(t.sent(sid).last(), Some(&hex("17 DF 00 00")), "the answer carries the kept type");
    give_golem_gather_permit(&mut t.w, pc, 16003101, 60, now);
    give_golem_gather_permit(&mut t.w, pc, 16003101, 60, now);
    let exp = GOLEM_GATHER.expiry_at(t.w.pc(pc).unwrap()).unwrap();
    assert_eq!(exp - now, chrono::TimeDelta::minutes(120), "a second permit extends the first");
    assert!(set_golem_type(&mut t.w, sid, GolemType::Plant, now));
    assert_eq!(ty(&t), GolemType::Plant);
    let later = now + chrono::TimeDelta::minutes(121);
    assert!(!set_golem_type(&mut t.w, sid, GolemType::Mineral, later), "expired");
}

/// Possession: request -> 10 s cast -> perform; PossessionRecover heals each 10 s; cancel ends it.
#[tokio::test(start_paused = true)]
async fn possession_and_recover() {
    let mut t = world();
    let (asid, a) = t.add_pc(FIXTURE_MAP, 100, 100);
    let (bsid, b) = t.add_pc(FIXTURE_MAP, 110, 110);
    give(&mut t.w, b, ContainerType::RightHand, new_item(SWORD));
    t.w.pc_mut(b).unwrap().can_possession = true;
    // PCs stay invisible until their map-loaded packet; make both visible
    for k in [a, b] {
        t.w.pc_mut(k).unwrap().invisible = false;
    }
    let bid = t.w.pc(b).unwrap().actor_id.0;
    t.sent(asid);
    t.sent(bsid);

    let mut req = hex("17 7A");
    req.extend_from_slice(&bid.to_be_bytes());
    req.extend_from_slice(&hex("00 02 41 00"));
    t.packet(asid, &req).unwrap();
    assert!(t.w.pc(a).unwrap().buff.test(BuffFlag::GetReadyPossession));
    // a second request keeps the first task
    t.packet(asid, &req).unwrap();
    t.advance(10_000).await;
    let p = t.w.pc(a).unwrap();
    assert_eq!((p.possession_target, p.possession_position as u8), (bid, 0));
    assert!(!p.buff.test(BuffFlag::GetReadyPossession));
    let host =
        t.w.pc(b)
            .unwrap()
            .inventory
            .equipment(EquipSlot::RightHand)
            .unwrap();
    assert_eq!(host.possessioned_actor, Some(t.w.pc(a).unwrap().char_id));
    let aid = t.w.pc(a).unwrap().actor_id.0;
    let mut want = hex("17 7B");
    want.extend_from_slice(&aid.to_be_bytes());
    want.extend_from_slice(&bid.to_be_bytes());
    let got = t.sent(bsid);
    assert!(
        got.iter().any(|p| p.starts_with(&want)),
        "{:04X?}",
        got.iter().map(|p| op(p)).collect::<Vec<_>>()
    );

    // `PossessionRecover`: max_hp 1000, vit 30 -> +110
    let p = t.w.pc_mut(a).unwrap();
    (p.hp, p.max_hp, p.vit) = (0, 1000, 30);
    t.advance(10_000).await;
    assert_eq!(t.w.pc(a).unwrap().hp, 110);

    // the target is already possessed in that slot: a third PC gets -6
    let (csid, _) = t.add_pc(FIXTURE_MAP, 105, 105);
    t.sent(csid);
    t.packet(csid, &req).unwrap();
    let r = t.sent(csid);
    assert_eq!(r.last().map(|p| *p.last().unwrap()), Some(0xFA));

    // cancel my own possession
    t.packet(asid, &hex("17 7F FF")).unwrap();
    let p = t.w.pc(a).unwrap();
    assert_eq!(p.possession_target, 0);
    assert!(
        t.w.pc(b)
            .unwrap()
            .inventory
            .equipment(EquipSlot::RightHand)
            .unwrap()
            .possessioned_actor
            .is_none()
    );
    t.advance(10_000).await;
    assert_eq!(t.w.pc(a).unwrap().hp, 110);
    assert!(
        !t.w.actor_rt(a)
            .unwrap()
            .tasks
            .contains_key("PossessionRecover")
    );
}

/// Partner possession capacity: RH + LH partner slots, request RH again -> allowed; NECK with one possessor
/// -> F8.
#[test]
fn partner_possession_capacity() {
    use lumeris_db::global::PossessionPosition as P;
    let keys = [P::RightHand, P::LeftHand];
    assert!(lumeris_map_core::partner::possession::partner_capacity_ok(
        keys.into_iter(),
        P::RightHand,
        1
    ));
    assert!(!lumeris_map_core::partner::possession::partner_capacity_ok(
        keys.into_iter(),
        P::Neck,
        1
    ));
    assert_eq!(
        lumeris_map_core::packets::partner::possession_partner_result(5, 0xF8, 0),
        hex("17 A3 00 00 00 05 F8 00 00 00 00")
    );
}

/// `TalkAtFreeTime`: after 10 counted checks without `NotAtFreeTime`, no further NORMAL talk.
#[test]
fn talk_at_free_time() {
    use lumeris_map_core::partner::tasks::TalkAtFreeTime;
    use lumeris_map_core::sched::MapTask;
    let mut t = world();
    let (_, _, k) = summoned(&mut t);
    let mut task = TalkAtFreeTime {
        partner: k,
        count: 0,
    };
    let id =
        *t.w.actor_rt(k)
            .unwrap()
            .tasks
            .get("TalkAtFreeTime")
            .unwrap();
    for _ in 0..15 {
        t.step(|w| task.call(w, id)).unwrap();
    }
    assert_eq!(task.count, 10);
}

/// A sell golem placed with a fixed owner stock and a buyer next to it.
fn sell_golem(t: &mut TestWorld, stack: u16, count: u16) -> (ActorKey, u32) {
    sell_golem_with(t, stack, count, false)
}

fn sell_golem_with(t: &mut TestWorld, stack: u16, count: u16, locked: bool) -> (ActorKey, u32) {
    let (osid, owner) = t.add_pc(FIXTURE_MAP, 50, 50);
    let mut stock = new_item(FOOD);
    stock.stack = stack;
    stock.change_mode = locked;
    let key = give(&mut t.w, owner, ContainerType::Body, stock);
    let mut g = ActorGolem {
        golem_type: GolemType::Sell,
        item: Some(new_item(GOLEM_ITEM)),
        ..Default::default()
    };
    for (k, id) in [(key, FOOD), (0x9999, FOOD), (key + 1000, SWORD)] {
        let e = GolemShopItem {
            inventory_id: k,
            item_id: id,
            count,
            price: 1,
        };
        g.sell_shop.insert(k, e);
    }
    let s = t.w.session_mut(osid).unwrap();
    s.partner.golem = Some(g);
    s.golem_logout = true;
    t.step(|w| partner::on_logout(w, osid)).unwrap();
    let gk = t.w.maps[&FIXTURE_MAP]
        .actors_by_id
        .values()
        .copied()
        .find(|&k| matches!(t.w.resolve(k).map(|a| &a.actor), Some(Actor::Golem(_))))
        .unwrap();
    (gk, key)
}

fn sell_buy_packet(gk: ActorKey, key: u32, n: u16) -> Vec<u8> {
    let mut p = hex("18 03");
    p.extend_from_slice(&gk.id.0.to_be_bytes());
    p.push(1);
    p.extend_from_slice(&key.to_be_bytes());
    p.push(1);
    p.extend_from_slice(&n.to_be_bytes());
    p
}

/// A sell count above the owner's stock (or for a missing slot) cannot be bought.
#[test]
fn golem_sell_count_clamped_to_stock() {
    let mut t = world();
    let (gk, key) = sell_golem(&mut t, 3, 50);
    let Actor::Golem(g) = &t.w.resolve(gk).unwrap().actor else {
        unreachable!()
    };
    assert_eq!(g.sell_shop.len(), 1);
    assert_eq!(g.sell_shop[&key].count, 3);
    let (bsid, buyer) = t.add_pc(FIXTURE_MAP, 52, 52);
    t.w.pc_mut(buyer).unwrap().set_gold(1000);
    t.sent(bsid);
    t.packet(bsid, &sell_buy_packet(gk, key, 4)).unwrap();
    assert!(t.sent(bsid).contains(&hex("18 04 FB 00 00 00")));
    assert_eq!(t.w.pc(buyer).unwrap().gold(), 1000);
}

/// security: a transformed original (change_mode) is dropped from the golem, at setup and at placement.
#[test]
fn golem_refuses_transformed_original() {
    let mut t = world();
    let (gk, _) = sell_golem_with(&mut t, 3, 3, true);
    let Actor::Golem(g) = &t.w.resolve(gk).unwrap().actor else { unreachable!() };
    assert!(g.sell_shop.is_empty());
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    let mut it = new_item(FOOD);
    it.change_mode = true;
    let key = give(&mut t.w, pc, ContainerType::Body, it);
    t.w.session_mut(sid).unwrap().partner.golem = Some(ActorGolem::default());
    let mut p = hex("17 EB 01");
    p.extend_from_slice(&key.to_be_bytes());
    p.extend_from_slice(&hex("01 00 02 01 00 00 00 64 02 41 00"));
    t.packet(sid, &p).unwrap();
    assert!(t.w.session(sid).unwrap().partner.golem.as_ref().unwrap().sell_shop.is_empty());
}

/// A golem out of sight does not trade.
#[test]
fn golem_out_of_sight_ignored() {
    let mut t = world();
    let (gk, key) = sell_golem(&mut t, 3, 3);
    let (bsid, buyer) = t.add_pc(FIXTURE_MAP, 52, 52);
    t.w.pc_mut(buyer).unwrap().set_gold(1000);
    if let Some(a) = t.w.resolve_mut(buyer) {
        (a.actor.x, a.actor.y) = (i16::MAX, i16::MAX);
    }
    t.sent(bsid);
    t.packet(bsid, &sell_buy_packet(gk, key, 1)).unwrap();
    assert!(!t.ops(bsid).contains(&0x1804));
    assert_eq!(t.w.pc(buyer).unwrap().gold(), 1000);
}

/// Selling to a buy golem pays exactly for what left the inventory.
#[test]
fn golem_buy_sell_pays_only_removed() {
    let mut t = world();
    let (osid, owner) = t.add_pc(FIXTURE_MAP, 50, 50);
    t.w.pc_mut(owner).unwrap().set_gold(10_000);
    let mut g = ActorGolem {
        golem_type: GolemType::Buy,
        item: Some(new_item(GOLEM_ITEM)),
        buy_limit: 10_000,
        ..Default::default()
    };
    g.buy_shop.insert(
        1,
        GolemShopItem {
            inventory_id: 1,
            item_id: FOOD,
            count: 10,
            price: 100,
        },
    );
    let s = t.w.session_mut(osid).unwrap();
    s.partner.golem = Some(g);
    s.golem_logout = true;
    t.step(|w| partner::on_logout(w, osid)).unwrap();
    let gk = t.w.maps[&FIXTURE_MAP]
        .actors_by_id
        .values()
        .copied()
        .find(|&k| matches!(t.w.resolve(k).map(|a| &a.actor), Some(Actor::Golem(_))))
        .unwrap();
    let (bsid, seller) = t.add_pc(FIXTURE_MAP, 52, 52);
    let mut it = new_item(FOOD);
    it.stack = 5;
    let slot = give(&mut t.w, seller, ContainerType::Body, it);
    let mut p = hex("18 27");
    p.extend_from_slice(&gk.id.0.to_be_bytes());
    p.push(1);
    p.extend_from_slice(&[0; 5]);
    p.extend_from_slice(&slot.to_be_bytes());
    p.push(1);
    p.extend_from_slice(&5u16.to_be_bytes());
    t.packet(bsid, &p).unwrap();
    let left =
        t.w.pc(seller)
            .unwrap()
            .inventory
            .get_item(slot)
            .map_or(0, |i| i.stack);
    let gold = t.w.pc(seller).unwrap().gold();
    assert_eq!(
        gold,
        i64::from(5 - left) * 100,
        "gold matches the removed stack"
    );
}

/// One stack cannot be both food and material for a single piece.
#[test]
fn cook_same_slot_needs_two() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    let slot = give(&mut t.w, pc, ContainerType::Body, new_item(FOOD));
    t.sent(sid);
    let mut p = hex("21 A2");
    p.extend_from_slice(&slot.to_be_bytes());
    p.extend_from_slice(&slot.to_be_bytes());
    t.packet(sid, &p).unwrap();
    assert!(!t.ops(sid).contains(&0x21A3));
}

/// One partner item cannot hold two possession positions.
#[test]
fn partner_possession_one_position_per_item() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    give(&mut t.w, pc, ContainerType::RightHand, new_item(SWORD));
    give(&mut t.w, pc, ContainerType::LeftHand, new_item(SWORD));
    let slot = give(&mut t.w, pc, ContainerType::Body, new_item(PARTNER_ITEM));
    let req = |pos: u8| {
        let mut p = hex("17 A2");
        p.extend_from_slice(&slot.to_be_bytes());
        p.push(pos);
        p
    };
    use lumeris_db::global::PossessionPosition as P;
    t.packet(sid, &req(P::RightHand as u8)).unwrap();
    assert_eq!(t.w.pc(pc).unwrap().possession_partner_item_slot.len(), 1);
    t.sent(sid);
    t.packet(sid, &req(P::LeftHand as u8)).unwrap();
    let mut want = hex("17 A3");
    want.extend_from_slice(&slot.to_be_bytes());
    want.extend_from_slice(&hex("FF 00 00 00 00"));
    assert_eq!(t.sent(sid), [want]);
    assert_eq!(t.w.pc(pc).unwrap().possession_partner_item_slot.len(), 1);
}

/// A never-summoned partner item in a possession position is loaded once: recalcs while the load runs start no
/// second load (each would create another partner record).
#[test]
fn possession_prefetch_runs_once_per_item() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    give(&mut t.w, pc, ContainerType::RightHand, new_item(SWORD));
    let slot = give(&mut t.w, pc, ContainerType::Body, new_item(PARTNER_ITEM));
    let mut p = hex("17 A2");
    p.extend_from_slice(&slot.to_be_bytes());
    p.push(lumeris_db::global::PossessionPosition::RightHand as u8);
    t.packet(sid, &p).unwrap();
    for _ in 0..5 {
        t.step(|w| partner::possession::recalc_possession_bonus(w, pc));
    }
    assert_eq!(t.w.partner.loading.len(), 1);
}

/// A partner death injures (without an active no-injury boost), costs PET durability and unequips the PET item;
/// an active no-injury boost spares the injury and the durability.
#[test]
fn partner_death_injury_and_unequip() {
    for boost in [false, true] {
        let mut t = world();
        let (_sid, pc, k) = summoned(&mut t);
        if boost {
            let until = chrono::Local::now().naive_local() + chrono::TimeDelta::hours(1);
            t.w.pc_mut(pc).unwrap().c_str["NoInjuryBoostExpiry"] = until.format("%Y-%m-%d %H:%M:%S").to_string();
        }
        let dur = t.w.pc(pc).unwrap().inventory.equipment(EquipSlot::Pet).unwrap().durability;
        t.step(|w| partner::partner_on_die(w, k));
        assert_eq!(t.w.partner.store.get(&APID).unwrap().row.injured, !boost);
        let p = t.w.pc(pc).unwrap();
        assert!(p.inventory.equipment(EquipSlot::Pet).is_none(), "PET item moved to the bag");
        let it = p.inventory.get_container(ContainerType::Body).iter().find(|i| i.id == PARTNER_ITEM).unwrap();
        assert_eq!(it.durability, if boost || dur == 0 { dur } else { dur - 1 });
        assert!(p.partner.is_none());
    }
}

/// In a Knight Drill match an unequip locks re-equip for 30 s.
#[test]
fn knight_drill_partner_reequip_lock() {
    let mut t = world();
    let (sid, pc, k) = summoned(&mut t);
    t.w.pc_mut(pc).unwrap().c_int.remove("LastPartnerEquipTick");
    t.w.pc_mut(pc).unwrap().t_int[lumeris_map_core::content::enshu::K_MATCH] = 1;
    let wslot = give(&mut t.w, pc, ContainerType::Body, new_item(WEAPON));
    let mut pkt = hex("21 8A 00 00 00 00");
    pkt.extend_from_slice(&wslot.to_be_bytes());
    pkt.push(0);
    t.packet(sid, &pkt).unwrap();
    assert!(partner_of(&t.w, k).equipments.contains_key(&0));
    t.packet(sid, &hex("21 8A 00 00 00 00 FF FF FF FF 00")).unwrap();
    assert!(partner_of(&t.w, k).equipments.is_empty());
    t.sent(sid);
    let wslot = t.w.pc(pc).unwrap().inventory.get_container(ContainerType::Body).iter().find(|i| i.id == WEAPON).unwrap().slot;
    let mut pkt = hex("21 8A 00 00 00 00");
    pkt.extend_from_slice(&wslot.to_be_bytes());
    pkt.push(0);
    t.packet(sid, &pkt).unwrap();
    assert!(partner_of(&t.w, k).equipments.is_empty(), "locked for 30 s");
    assert_eq!(t.ops(sid), [0x03E9]);
}

/// The golem standing on the fixture map.
fn the_golem(t: &TestWorld) -> ActorKey {
    t.w.maps[&FIXTURE_MAP]
        .actors_by_id
        .values()
        .copied()
        .find(|&k| matches!(t.w.resolve(k).map(|a| &a.actor), Some(Actor::Golem(_))))
        .expect("golem placed")
}

/// A golem sell setup packet (0x17EB) with one entry.
fn setup_packet(key: u32, count: u16, price: u32) -> Vec<u8> {
    let mut p = hex("17 EB 01");
    p.extend_from_slice(&key.to_be_bytes());
    p.push(1);
    p.extend_from_slice(&count.to_be_bytes());
    p.push(1);
    p.extend_from_slice(&price.to_be_bytes());
    p.extend_from_slice(&hex("02 41 00"));
    p
}

/// security: a sell setup is capped at the real stack and refuses worn and golem-warehouse items.
#[test]
fn golem_sell_setup_caps_at_stack_and_bags() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    let mut stock = new_item(FOOD);
    stock.stack = 3;
    let key = give(&mut t.w, pc, ContainerType::Body, stock);
    let worn = give(&mut t.w, pc, ContainerType::RightHand, new_item(SWORD));
    let ware = give(&mut t.w, pc, ContainerType::GolemWarehouse, new_item(SWORD));
    t.w.session_mut(sid).unwrap().partner.golem = Some(ActorGolem::default());
    for (k, n) in [(key, 50), (worn, 1), (ware, 1)] {
        t.packet(sid, &setup_packet(k, n, 100)).unwrap();
    }
    let g = t.w.session(sid).unwrap().partner.golem.clone().unwrap();
    assert_eq!(g.sell_shop.keys().copied().collect::<Vec<_>>(), [key]);
    assert_eq!(g.sell_shop[&key].count, 3, "capped at the stack");
}

/// security: two stacks of one item at two prices both sell, each at its own price, and the buyer gets the
/// owner's real item (not a fresh copy of the id).
#[test]
fn golem_two_stacks_two_prices() {
    let mut t = world();
    let (osid, owner) = t.add_pc(FIXTURE_MAP, 50, 50);
    let mut a = new_item(FOOD);
    (a.stack, a.pict_id) = (9999, 77);
    let ka = give(&mut t.w, owner, ContainerType::Body, a);
    let mut b = new_item(FOOD);
    (b.stack, b.pict_id) = (5, 77);
    let kb = give(&mut t.w, owner, ContainerType::Body, b);
    assert_ne!(ka, kb);
    let mut g = ActorGolem { golem_type: GolemType::Sell, item: Some(new_item(GOLEM_ITEM)), ..Default::default() };
    for (k, count, price) in [(ka, 1, 900), (kb, 5, 1)] {
        g.sell_shop.insert(k, GolemShopItem { inventory_id: k, item_id: FOOD, count, price });
    }
    let s = t.w.session_mut(osid).unwrap();
    s.partner.golem = Some(g);
    s.golem_logout = true;
    t.step(|w| partner::on_logout(w, osid)).unwrap();
    let gk = the_golem(&t);
    let (bsid, buyer) = t.add_pc(FIXTURE_MAP, 52, 52);
    t.w.pc_mut(buyer).unwrap().set_gold(1000);
    let mut p = hex("18 03");
    p.extend_from_slice(&gk.id.0.to_be_bytes());
    p.push(2);
    p.extend_from_slice(&ka.to_be_bytes());
    p.extend_from_slice(&kb.to_be_bytes());
    p.push(2);
    p.extend_from_slice(&1u16.to_be_bytes());
    p.extend_from_slice(&5u16.to_be_bytes());
    t.packet(bsid, &p).unwrap();
    assert_eq!((t.w.pc(buyer).unwrap().gold(), t.w.pc(owner).unwrap().gold()), (95, 905));
    let inv = &t.w.pc(owner).unwrap().inventory;
    assert_eq!((inv.get_item(ka).map(|i| i.stack), inv.get_item(kb).map(|i| i.stack)), (Some(9998), None));
    let got: Vec<_> =
        t.w.pc(buyer).unwrap().inventory.bags_in_slot_order().flat_map(|(_, b)| b).map(|i| (i.stack, i.pict_id)).collect();
    assert_eq!(got.iter().map(|g| u32::from(g.0)).sum::<u32>(), 6);
    assert!(got.iter().all(|g| g.1 == 77), "the real item moved: {got:?}");
    let Actor::Golem(g) = &t.w.resolve(gk).unwrap().actor else { unreachable!() };
    assert_eq!((g.sold_item[&ka].price, g.sold_item[&kb].price), (900, 1));
}

/// security: a buy golem pays sellers from its owner's real gold at once; an owner without gold buys nothing.
#[test]
fn golem_buy_shop_owner_without_gold() {
    let mut t = world();
    let (osid, owner) = t.add_pc(FIXTURE_MAP, 50, 50);
    t.w.pc_mut(owner).unwrap().set_gold(10_000);
    let mut g = ActorGolem {
        golem_type: GolemType::Buy,
        item: Some(new_item(GOLEM_ITEM)),
        buy_limit: 10_000,
        ..Default::default()
    };
    g.buy_shop.insert(1, GolemShopItem { inventory_id: 1, item_id: FOOD, count: 10, price: 100 });
    let s = t.w.session_mut(osid).unwrap();
    s.partner.golem = Some(g);
    s.golem_logout = true;
    t.step(|w| partner::on_logout(w, osid)).unwrap();
    let gk = the_golem(&t);
    let (bsid, seller) = t.add_pc(FIXTURE_MAP, 52, 52);
    let sell = |slot: u32, n: u16| {
        let mut p = hex("18 27");
        p.extend_from_slice(&gk.id.0.to_be_bytes());
        p.push(1);
        p.extend_from_slice(&[0; 5]);
        p.extend_from_slice(&slot.to_be_bytes());
        p.push(1);
        p.extend_from_slice(&n.to_be_bytes());
        p
    };
    let mut it = new_item(FOOD);
    (it.stack, it.pict_id) = (5, 77);
    let slot = give(&mut t.w, seller, ContainerType::Body, it);
    // the owner can pay: 2 x 100 move to the owner now, with the seller's real item
    t.packet(bsid, &sell(slot, 2)).unwrap();
    assert_eq!((t.w.pc(seller).unwrap().gold(), t.w.pc(owner).unwrap().gold()), (200, 9_800));
    let owned: Vec<_> =
        t.w.pc(owner).unwrap().inventory.bags_in_slot_order().flat_map(|(_, b)| b).map(|i| (i.id, i.stack, i.pict_id)).collect();
    assert_eq!(owned, [(FOOD, 2, 77)]);
    // the owner's gold is gone: nothing more is bought
    t.w.pc_mut(owner).unwrap().set_gold(0);
    t.sent(bsid);
    t.packet(bsid, &sell(slot, 3)).unwrap();
    assert!(t.ops(bsid).contains(&0x1828));
    assert_eq!(t.w.pc(seller).unwrap().gold(), 200);
    assert_eq!(t.w.pc(seller).unwrap().inventory.get_item(slot).map(|i| i.stack), Some(3));
    assert_eq!(t.w.pc(owner).unwrap().gold(), 0);
}

/// security: a count > 1 recipe also takes its material; one stack as food and material needs count + 1.
#[test]
fn cook_count_recipe_takes_material() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    let mut food = new_item(FOOD);
    food.stack = 2;
    let fs = give(&mut t.w, pc, ContainerType::Body, food);
    let ms = give(&mut t.w, pc, ContainerType::Body, new_item(WEAPON));
    let cook = |a: u32, b: u32| {
        let mut p = hex("21 A2");
        p.extend_from_slice(&a.to_be_bytes());
        p.extend_from_slice(&b.to_be_bytes());
        p
    };
    t.sent(sid);
    t.packet(sid, &cook(fs, ms)).unwrap();
    assert!(t.ops(sid).contains(&0x21A3));
    let inv = &t.w.pc(pc).unwrap().inventory;
    assert!(inv.get_item(fs).is_none() && inv.get_item(ms).is_none(), "food x2 and the material are used");

    let mut f2 = new_item(FOOD2);
    f2.stack = 2;
    let s2 = give(&mut t.w, pc, ContainerType::Body, f2);
    t.packet(sid, &cook(s2, s2)).unwrap();
    assert!(!t.ops(sid).contains(&0x21A3), "2 of one stack cannot be food x2 and material");
    assert_eq!(t.w.pc(pc).unwrap().inventory.get_item(s2).map(|i| i.stack), Some(2));
}

/// security: a partner equips bag items only, never worn or golem-warehouse items.
#[test]
fn partner_equip_from_bag_only() {
    let mut t = world();
    let (sid, pc, k) = summoned(&mut t);
    t.w.pc_mut(pc).unwrap().c_int.remove("LastPartnerEquipTick");
    let ware = give(&mut t.w, pc, ContainerType::GolemWarehouse, new_item(WEAPON));
    let mut pkt = hex("21 8A 00 00 00 00");
    pkt.extend_from_slice(&ware.to_be_bytes());
    pkt.push(0);
    t.packet(sid, &pkt).unwrap();
    assert!(partner_of(&t.w, k).equipments.is_empty());
    assert!(t.w.pc(pc).unwrap().inventory.get_item(ware).is_some());
}

/// An unchanged AI mode or a perk confirm that spends nothing queues no partner save.
#[test]
fn partner_noop_requests_queue_no_save() {
    let mut t = world();
    let (sid, _, k) = summoned(&mut t);
    let (db, mut jobs) = lumeris_map_core::db_writer::DbQueue::channel();
    t.w.db = db;
    let mode = partner_of(&t.w, k).ai_mode;
    let mut p = hex("21 80 00 00 00 00");
    p.push(mode);
    t.packet(sid, &p).unwrap();
    t.packet(sid, &hex("21 7E 00 00 00 00 00 00 01 01 01 01 01 01")).unwrap();
    assert_eq!(partner_of(&t.w, k).perk_point, 0);
    assert!(jobs.try_recv().is_err());
}

/// security: alternating AI modes queue one partner save at a time, not one per packet.
#[test]
fn partner_save_flood_coalesces() {
    let mut t = world();
    let (sid, _, _) = summoned(&mut t);
    let (db, mut jobs) = lumeris_map_core::db_writer::DbQueue::channel();
    t.w.db = db;
    for i in 0..50u8 {
        t.packet(sid, &[0x21, 0x80, 0, 0, 0, 0, i % 2]).unwrap();
    }
    let n = std::iter::from_fn(|| jobs.try_recv().ok())
        .filter(|j| matches!(j, lumeris_map_core::db_writer::DbJob::Write { name: "save_partner", .. }))
        .count();
    assert_eq!(n, 1);
}

/// security: the custom AI takes only cubes the partner learned.
#[test]
fn partner_ai_setup_needs_learned_cube() {
    let mut t = world();
    let (sid, _, k) = summoned(&mut t);
    let mut p = vec![0u8; 95];
    (p[0], p[1], p[9]) = (0x21, 0x84, 5); // condition row 0 = cube 5
    t.packet(sid, &p).unwrap();
    assert!(partner_of(&t.w, k).ai_conditions.values().all(|&v| v == 0));
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().equipcubes_condition.push(5);
    t.packet(sid, &p).unwrap();
    assert_eq!(partner_of(&t.w, k).ai_conditions.get(&0), Some(&5));
}

/// security: a gear packet flood saves at most five changes a second; the rest of that second is refused.
#[test]
fn partner_gear_flood_is_capped() {
    let mut t = world();
    let (sid, pc, k) = summoned(&mut t);
    t.w.pc_mut(pc).unwrap().c_int.remove("LastPartnerEquipTick");
    give(&mut t.w, pc, ContainerType::Body, new_item(WEAPON));
    let (db, mut jobs) = lumeris_map_core::db_writer::DbQueue::channel();
    t.w.db = db;
    for _ in 0..10 {
        let slot = t.w.pc(pc).unwrap().inventory.get_container(ContainerType::Body).iter().find(|i| i.id == WEAPON).map(|i| i.slot);
        let mut pkt = hex("21 8A 00 00 00 00");
        pkt.extend_from_slice(&slot.unwrap_or(0xFFFF_FFFF).to_be_bytes());
        pkt.push(0);
        t.packet(sid, &pkt).unwrap();
    }
    let owner_saves = std::iter::from_fn(|| jobs.try_recv().ok())
        .filter(|j| matches!(j, lumeris_map_core::db_writer::DbJob::SaveChar(..)))
        .count();
    assert_eq!(owner_saves, 5);
    // five changes from bare: equip, unequip, equip, unequip, equip
    assert!(partner_of(&t.w, k).equipments.contains_key(&0));
}

/// security: a cube id with no cube row is refused like an unlearned one, so it is never stored.
#[test]
fn partner_ai_setup_refuses_unknown_cube() {
    let mut t = world();
    let (sid, _, k) = summoned(&mut t);
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().equipcubes_condition.push(5);
    let mut p = vec![0u8; 95];
    (p[0], p[1], p[9], p[11]) = (0x21, 0x84, 5, 0x77); // row 0 = cube 5, row 1 = cube 0x77 (no such cube)
    t.packet(sid, &p).unwrap();
    assert!(partner_of(&t.w, k).ai_conditions.values().all(|&v| v == 0));
}

/// security: only a partner food enters the auto-feed list.
#[test]
fn partner_food_list_takes_food_only() {
    let mut t = world();
    let (sid, _, k) = summoned(&mut t);
    for id in [WEAPON, FOOD] {
        let mut p = hex("21 99 01");
        p.extend_from_slice(&id.to_be_bytes());
        t.packet(sid, &p).unwrap();
    }
    let ids: Vec<u32> = partner_of(&t.w, k).foods.iter().map(|f| f.id).collect();
    assert_eq!(ids, [FOOD]);
}

/// security: rows past the sheet's unlocked slot count are stored empty until the slot contract raises it.
#[test]
fn partner_ai_setup_keeps_rows_within_slot_count() {
    let mut t = world();
    let (sid, _, k) = summoned(&mut t);
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().equipcubes_condition.push(5);
    let mut p = vec![0u8; 95];
    (p[0], p[1], p[19]) = (0x21, 0x84, 5); // condition row 5 = cube 5
    t.packet(sid, &p).unwrap();
    assert_eq!(partner_of(&t.w, k).ai_conditions.get(&5), Some(&0));
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().ai_slot_count = 10;
    t.packet(sid, &p).unwrap();
    assert_eq!(partner_of(&t.w, k).ai_conditions.get(&5), Some(&5));
}

/// The HP % and target bytes of a free-setting row (29 + row, 40 + row) are kept and shown again; bad values and
/// rows of other cubes keep nothing.
#[test]
fn partner_ai_setup_keeps_free_row_values() {
    let mut t = world();
    let (sid, _, k) = summoned(&mut t);
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().equipcubes_condition.extend([5, 6]);
    let mut p = vec![0u8; 95];
    (p[0], p[1], p[9], p[11], p[13]) = (0x21, 0x84, 6, 5, 6); // rows 0, 1, 2 = cubes 6, 5, 6
    (p[29], p[40], p[30], p[41], p[31], p[42]) = (30, 3, 40, 1, 30, 9);
    t.packet(sid, &p).unwrap();
    let free = &partner_of(&t.w, k).ai_free;
    assert_eq!(free.iter().map(|(&i, &v)| (i, v)).collect::<Vec<_>>(), [(0, (30, 3))]);
    t.sent(sid);
    t.packet(sid, &[0x21, 0x82]).unwrap();
    let detail = t.sent(sid).into_iter().find(|d| d.starts_with(&[0x21, 0x83])).expect("detail");
    assert_eq!((detail[29], detail[40]), (30, 3));
}

/// The slot contract opens the sheet the partner runs: Custom AI 2 first while it is active.
#[test]
fn slot_contract_opens_the_active_sheet() {
    let mut t = world();
    let (_, pc, k) = summoned(&mut t);
    let p = t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap();
    (p.ai_mode, p.custom_ai2_unlocked) = (4, true);
    assert!(pt::on_ai_slot_release(&mut t.w, pc));
    assert_eq!((partner_of(&t.w, k).ai_slot_count, partner_of(&t.w, k).ai_slot_count_2), (5, 10));
    assert!(pt::on_ai_slot_release(&mut t.w, pc));
    assert_eq!(partner_of(&t.w, k).ai_slot_count, 10);
}

/// security: logging in again releases the possession host left at logout, so the old host does not keep the
/// new PC as its possessor and only one PC of the character exists.
#[test]
fn relog_releases_possession_ghost() {
    use lumeris_map_core::world::actors::possessed_actors;
    let mut t = world();
    let (sa, a) = t.add_pc(FIXTURE_MAP, 50, 50);
    let (_, b) = t.add_pc(FIXTURE_MAP, 50, 50);
    give(&mut t.w, b, ContainerType::RightHand, new_item(SWORD));
    let ca = t.w.pc(a).unwrap().char_id;
    let bid = t.w.pc(b).unwrap().actor_id.0;
    t.w.pc_mut(b).unwrap().inventory.equipment_mut(EquipSlot::RightHand).unwrap().possessioned_actor = Some(ca);
    let p = t.w.pc_mut(a).unwrap();
    (p.possession_target, p.possession_position) = (bid, lumeris_db::global::PossessionPosition::RightHand);
    assert_eq!(possessed_actors(&t.w, b), vec![a]);
    // A disconnected: its actor stays as the possessor; then A logs in again
    t.w.sessions.remove(&sa);
    let pc = t.w.pc(a).unwrap().clone();
    let sid = t.add_session();
    let s = t.w.session_mut(sid).unwrap();
    (s.state, s.account) = (lumeris_map_core::session::SessionState::Authenticated, Some(Default::default()));
    t.step(|w| lumeris_map_core::pc::char_slot::enter_world(w, sid, pc, &[]));
    assert!(t.w.session(sid).unwrap().pc.is_some(), "entered");
    assert!(possessed_actors(&t.w, b).is_empty());
    let n = t.w.actors.values().filter(|m| m.actor.as_pc().is_some_and(|p| p.char_id == ca)).count();
    assert_eq!(n, 1);
}

/// security: a saved possession target whose host or dropped item is gone (a server restart) is cleared at login;
/// one whose host still names the character is kept.
#[test]
fn login_clears_a_stale_possession_target() {
    use lumeris_db::global::PossessionPosition as Pos;
    use lumeris_db::ids::CharId;
    let mut t = world();
    let (_, b) = t.add_pc(FIXTURE_MAP, 50, 50);
    give(&mut t.w, b, ContainerType::RightHand, new_item(SWORD));
    let bid = t.w.pc(b).unwrap().actor_id.0;
    let login = |t: &mut TestWorld, char_id: u32, target: u32| {
        let mut pc = lumeris_db::actor::ActorPc::new();
        (pc.char_id, pc.map_id, pc.hp, pc.name) = (CharId(char_id), FIXTURE_MAP, 1, format!("c{char_id}"));
        (pc.possession_target, pc.possession_position) = (target, Pos::RightHand);
        let sid = t.add_session();
        let s = t.w.session_mut(sid).unwrap();
        let account = lumeris_db::model::Account { account_id: char_id, ..Default::default() };
        (s.state, s.account) = (lumeris_map_core::session::SessionState::Authenticated, Some(account));
        t.step(|w| lumeris_map_core::pc::char_slot::enter_world(w, sid, pc, &[]));
        let p = t.w.pc(t.w.session(sid).unwrap().pc.expect("entered")).unwrap();
        (p.possession_target, p.possession_position)
    };
    // a dropped-item actor id that is gone
    assert_eq!(login(&mut t, 9001, 10_123), (0, Pos::None));
    // a host that does not name this character
    assert_eq!(login(&mut t, 9002, bid), (0, Pos::None));
    // a host whose equipment still names this character
    t.w.pc_mut(b).unwrap().inventory.equipment_mut(EquipSlot::RightHand).unwrap().possessioned_actor =
        Some(CharId(9003));
    assert_eq!(login(&mut t, 9003, bid), (bid, Pos::RightHand));
}

/// Clicking a partner-possessed equipment (item move to the bag) only ends the partner possession; the item stays
/// equipped until the next click.
#[test]
fn unequip_click_cancels_partner_possession_first() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    let sword = give(&mut t.w, pc, ContainerType::RightHand, new_item(SWORD));
    let slot = give(&mut t.w, pc, ContainerType::Body, new_item(PARTNER_ITEM));
    let mut p = hex("17 A2");
    p.extend_from_slice(&slot.to_be_bytes());
    p.push(lumeris_db::global::PossessionPosition::RightHand as u8);
    t.packet(sid, &p).unwrap();
    assert_eq!(t.w.pc(pc).unwrap().possession_partner_item_slot.len(), 1);
    t.sent(sid);
    let mut mv = hex("09 E2");
    mv.extend_from_slice(&sword.to_be_bytes());
    mv.extend_from_slice(&[ContainerType::Body as u8, 0, 1]);
    t.packet(sid, &mv).unwrap();
    let p = t.w.pc(pc).unwrap();
    assert!(p.possession_partner_item_slot.is_empty());
    assert_eq!(p.possession_partner_slot_id_in_right_hand, 0);
    assert!(p.inventory.equipment(lumeris_db::item::EquipSlot::RightHand).is_some());
    assert!(sent_contains(&t.sent(sid), &hex("17 A5 00")));
    t.packet(sid, &mv).unwrap();
    assert!(t.w.pc(pc).unwrap().inventory.equipment(lumeris_db::item::EquipSlot::RightHand).is_none());
}

/// security: a possessed partner item that leaves the inventory takes its position (and bonus) with it.
#[test]
fn partner_possession_dropped_when_item_leaves() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    give(&mut t.w, pc, ContainerType::RightHand, new_item(SWORD));
    let slot = give(&mut t.w, pc, ContainerType::Body, new_item(PARTNER_ITEM));
    let mut p = hex("17 A2");
    p.extend_from_slice(&slot.to_be_bytes());
    p.push(lumeris_db::global::PossessionPosition::RightHand as u8);
    t.packet(sid, &p).unwrap();
    assert_eq!(t.w.pc(pc).unwrap().possession_partner_item_slot.len(), 1);
    t.step(|w| lumeris_map_core::item::delete_item(w, pc, slot, 1, false));
    let p = t.w.pc(pc).unwrap();
    assert!(p.possession_partner_item_slot.is_empty());
    assert_eq!(p.possession_partner_slot_id_in_right_hand, 0);
}

/// security: the shutdown save of an offline golem owner leaves the account warehouse, account vars and gardens
/// alone (its copies are stale once another char of the account played).
#[test]
fn golem_owner_shutdown_save_skips_account_parts() {
    let mut t = world();
    let (gk, _) = sell_golem(&mut t, 5, 5);
    let owner = match t.w.resolve(gk).map(|a| &a.actor) {
        Some(Actor::Golem(g)) => g.owner_pc.unwrap(),
        _ => unreachable!(),
    };
    let (db, mut jobs) = lumeris_map_core::db_writer::DbQueue::channel();
    t.w.db = db;
    t.step(lumeris_map_core::core::shutdown::shutdown_step);
    let mut saves = Vec::new();
    while let Ok(j) = jobs.try_recv() {
        if let lumeris_map_core::db_writer::DbJob::SaveChar(s, _) = j
            && s.row.char_id == owner.0
        {
            saves.push(s);
        }
    }
    let last = saves.last().expect("golem owner saved");
    assert!(last.items.as_ref().is_some_and(|i| i.1.is_none()));
    assert!(last.avar.is_none());
}

/// security: tearing down the instance a golem stands in saves its logged-out owner without the account parts;
/// the kept actor still names its closed session, which must not make it look online and write the stale
/// warehouse back.
#[test]
fn golem_owner_instance_destroy_save_skips_account_parts() {
    use lumeris_map_core::db_writer::{DbJob, DbQueue};
    use lumeris_map_core::world::instance::{InstanceCreator, create_map_instance, delete_map_instance};
    let mut t = world();
    let (_, host) = t.add_pc(FIXTURE_MAP, 60, 60);
    // another player's instance (a flying garden, a script instance): the golem owner's logout keeps it
    let map = t.step(|w| create_map_instance(w, InstanceCreator::Pc(host), FIXTURE_MAP, FIXTURE_MAP, 1, 1, false, 999, false));
    assert_ne!(map, 0);
    let (osid, owner) = t.add_pc(map, 50, 50);
    let s = t.w.session_mut(osid).unwrap();
    s.partner.golem = Some(ActorGolem { golem_type: GolemType::Sell, item: Some(new_item(GOLEM_ITEM)), ..Default::default() });
    s.golem_logout = true;
    t.step(|w| lumeris_map_core::core::disconnect::logout(w, osid));
    assert!(t.w.pc(owner).is_ok(), "the golem owner's actor stays");
    let (db, mut jobs) = DbQueue::channel();
    t.w.db = db;
    assert!(t.step(|w| delete_map_instance(w, map)));
    let char_id = t.w.pc(owner).unwrap().char_id;
    let mut saves = Vec::new();
    while let Ok(j) = jobs.try_recv() {
        if let DbJob::SaveChar(s, _) = j
            && s.row.char_id == char_id.0
        {
            saves.push(s);
        }
    }
    let last = saves.last().expect("golem owner saved");
    assert!(last.items.as_ref().is_some_and(|i| i.1.is_none()));
    assert!(last.avar.is_none());
}

// ---- script saves and the capture unit ----

const E_SAVE: u32 = 20501;
const E_UNIT: u32 = 20502;

fn s_save(ctx: &mut lumeris_map_core::script::ScriptCtx) -> futures::future::BoxFuture<'_, lumeris_map_core::script::ScriptResult> {
    Box::pin(async move { ctx.save_partner() })
}

fn s_unit(ctx: &mut lumeris_map_core::script::ScriptCtx) -> futures::future::BoxFuture<'_, lumeris_map_core::script::ScriptResult> {
    Box::pin(async move {
        let ok = ctx.send_partner_as_unit()?;
        ctx.pc_mut(|pc| pc.c_int["UnitOk"] = i32::from(ok))
    })
}

static SCRIPT_EVENTS: [lumeris_map_core::script::EventDef; 2] = [
    lumeris_map_core::script::registry::event_def(E_SAVE, "Script.SavePartner", lumeris_map_core::script::registry::EventKind::Npc, s_save),
    lumeris_map_core::script::registry::event_def(E_UNIT, "Script.Unit", lumeris_map_core::script::registry::EventKind::Npc, s_unit),
];

fn run(t: &mut TestWorld, sid: lumeris_map_core::SessionId, id: u32) {
    t.w.script.registry = lumeris_map_core::script::registry::Registry::build(&[&SCRIPT_EVENTS]);
    t.step(|w| lumeris_map_core::script::event_activate(w, sid, id));
}

/// The script partner save queues one `save_partner` and writes the renamed row to the store.
#[test]
fn script_save_partner_writes_the_row() {
    let mut t = world();
    let (sid, _, k) = summoned(&mut t);
    let (db, mut jobs) = lumeris_map_core::db_writer::DbQueue::channel();
    t.w.db = db;
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().name = "Rex".into();
    run(&mut t, sid, E_SAVE);
    assert_eq!(t.w.partner.store[&APID].row.name, "Rex");
    let n = std::iter::from_fn(|| jobs.try_recv().ok())
        .filter(|j| matches!(j, lumeris_map_core::db_writer::DbJob::Write { name: "save_partner", .. }))
        .count();
    assert_eq!(n, 1);
}

/// Deploy: the partner is dismissed, a unit actor stands at the PC with HP, the PC is in capture mode and gets the
/// deploy message; a second deploy is refused.
#[test]
fn script_unit_deploys_once() {
    let mut t = world();
    let (sid, pc, k) = summoned(&mut t);
    let name = partner_of(&t.w, k).name.clone();
    run(&mut t, sid, E_UNIT);
    let p = t.w.pc(pc).unwrap();
    assert_eq!((p.c_int["UnitOk"], p.partner, p.is_in_capture_mode), (1, None, true));
    let u = p.partner_unit.expect("unit");
    let a = t.w.resolve(u).expect("unit actor");
    assert!(matches!(a.actor, Actor::PartnerUnit(_)));
    assert_eq!((a.actor.map_id, a.actor.x, a.actor.y), (FIXTURE_MAP, 100, 100));
    assert!(a.actor.hp > 0 && a.actor.hp == a.actor.max_hp);
    assert!(t.w.resolve(k).is_none());
    let lv = a.actor.as_partner().unwrap().unit_level;
    let msg = lumeris_map_core::packets::world::actor::chat_public(0xFFFF_FFFF, &format!("Partner {name} deployed as Unit (Lv{lv})!"));
    assert!(t.sent(sid).contains(&msg));
    run(&mut t, sid, E_UNIT);
    assert_eq!(t.w.pc(pc).unwrap().c_int["UnitOk"], 0);
}

/// security: logging out removes the unit and ends capture mode.
#[test]
fn unit_leaves_with_its_owner() {
    let mut t = world();
    let (sid, pc, _) = summoned(&mut t);
    run(&mut t, sid, E_UNIT);
    let u = t.w.pc(pc).unwrap().partner_unit.expect("unit");
    t.step(|w| partner::on_logout(w, sid)).unwrap();
    assert!(t.w.resolve(u).is_none());
    let p = t.w.pc(pc).unwrap();
    assert_eq!((p.partner_unit, p.is_in_capture_mode), (None, false));
}

/// The unit bonus of a human unit (system id 3): HP/MP/SP from the unit level, the shares from the partner's
/// computed status times reliability/10 × (1 + rank/10) × unit level/10, crit 30 × reliability/10 × rank factor.
#[test]
fn unit_bonus_by_type() {
    install();
    let mut p = lumeris_db::actor::ActorPartner::default();
    p.base_data = lumeris_db::data::gd().partners.get_partner_data(7).cloned();
    (p.reliability, p.rank) = (5, 10);
    (p.status.max_atk1, p.status.max_matk, p.status.def_add, p.status.hit_melee) = (100, 50, 20, 40);
    let b = pt::unit_bonus(&p, 20);
    // mult = 0.5 × 2 × 2 = 2
    assert_eq!((b.hp, b.mp, b.sp), (600, 150, 150));
    assert_eq!((b.atk, b.matk, b.def, b.mdef, b.s_hit), (20, 10, 4, 0, 6));
    assert_eq!((b.crit_rate, b.crit_avoid), (30, 30));
    // the row follows the real system id: 9 is a Nekomata unit, 14 an Automata one, 13 (Alma) a beginner one
    let pools = |p: &mut lumeris_db::actor::ActorPartner, sys: u16| {
        std::sync::Arc::make_mut(p.base_data.as_mut().unwrap()).partner_system_id = sys;
        let b = pt::unit_bonus(p, 20);
        (b.hp, b.mp, b.sp)
    };
    assert_eq!(pools(&mut p, 9), (600, 240, 120));
    assert_eq!(pools(&mut p, 14), (600, 120, 120));
    assert_eq!(pools(&mut p, 13), (600, 240, 240));
}

fn deploy(t: &mut TestWorld) -> (lumeris_map_core::SessionId, ActorKey, ActorKey) {
    let (sid, pc, k) = summoned(t);
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().reliability = 4;
    run(t, sid, E_UNIT);
    let u = t.w.pc(pc).unwrap().partner_unit.expect("unit");
    (sid, pc, u)
}

/// The deploy adds the unit bonus to the PC as the "PartnerUnit" addition; ending capture mode takes it back, so a
/// status recalculation in between keeps it and the PC ends where it started.
#[test]
fn unit_bonus_follows_capture_mode() {
    use lumeris_map_core::combat::additions;
    let mut t2 = world();
    let (sid, pc2, k) = summoned(&mut t2);
    let before = (*t2.w.pc(pc2).unwrap().status).clone();
    t2.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().reliability = 4;
    run(&mut t2, sid, E_UNIT);
    let u = t2.w.pc(pc2).unwrap().partner_unit.expect("unit");
    let b = {
        let a = t2.w.resolve(u).unwrap().actor.as_partner().unwrap();
        pt::unit_bonus(a, a.unit_level)
    };
    assert!(b.hp > 0);
    assert!(additions::has(&t2.w, pc2, pt::UNIT_BONUS));
    let p = t2.w.pc(pc2).unwrap();
    assert_eq!((i32::from(p.status.hp_skill), i32::from(p.status.max_atk1_skill)), (b.hp, b.atk));
    assert_eq!(i32::from(p.status.cri_skill), i32::from(b.crit_rate));
    t2.step(|w| lumeris_map_core::status_calc::calc_status(w, pc2));
    assert_eq!(i32::from(t2.w.pc(pc2).unwrap().status.hp_skill), b.hp, "a recalculation keeps the bonus");
    let max_hp = t2.w.pc(pc2).unwrap().max_hp;
    t2.step(|w| pt::deactivate_unit_mode(w, pc2, false));
    assert!(!additions::has(&t2.w, pc2, pt::UNIT_BONUS));
    let p = t2.w.pc(pc2).unwrap();
    assert_eq!((p.status.hp_skill, p.status.max_atk1_skill, p.status.cri_skill), (before.hp_skill, before.max_atk1_skill, before.cri_skill));
    assert!(p.max_hp < max_hp, "the end recalculates without the bonus");
    assert!(t2.w.resolve(u).is_none());
}

/// A cleared capture grants the deployed partner its reward once: the partner is not summoned, so the stored record
/// gets the level exp (after the base cut) and the trust exp; a second end does nothing.
#[test]
fn unit_capture_reward_once() {
    let mut t = world();
    let (sid, pc, u) = deploy(&mut t);
    let lv = {
        let a = t.w.resolve_mut(u).unwrap();
        let Actor::PartnerUnit(unit) = &mut a.actor else { panic!("unit") };
        unit.capture_start_time -= chrono::Duration::minutes(20);
        unit.unit_level
    };
    let (exp0, texp0) = (t.w.partner.store[&APID].row.exp, t.w.partner.store[&APID].row.texp);
    t.step(|w| pt::deactivate_unit_mode(w, pc, true));
    let exp = 200 * u64::from(lv);
    let rel = 50 * u64::from(lv);
    let row = &t.w.partner.store[&APID].row;
    assert_eq!((row.exp - exp0, row.texp - texp0), (exp / 10, rel));
    let msg = lumeris_map_core::packets::world::actor::chat_public(
        0xFFFF_FFFF,
        &format!("Capture cleared! Unit gained {exp} EXP and {rel} reliability EXP."),
    );
    assert!(t.sent(sid).contains(&msg));
    t.step(|w| pt::deactivate_unit_mode(w, pc, true));
    assert_eq!(t.w.partner.store[&APID].row.exp - exp0, exp / 10, "no second reward");
    let p = t.w.pc(pc).unwrap();
    assert_eq!((p.partner_unit, p.is_in_capture_mode), (None, false));
    assert!(t.w.resolve(u).is_none());
}

/// A capture unit that falls ends capture mode like a failed capture: the unit and its bonus go, while the PET item
/// stays worn and the partner record gets no injury.
#[test]
fn unit_death_ends_capture_mode() {
    use lumeris_map_core::combat::additions;
    let mut t = world();
    let (_, pc, u) = deploy(&mut t);
    let row0 = t.w.partner.store[&APID].row.clone();
    t.step(|w| partner::partner_on_die(w, u));
    assert!(t.w.resolve(u).is_none());
    let p = t.w.pc(pc).unwrap();
    assert_eq!((p.partner_unit, p.is_in_capture_mode), (None, false));
    assert!(p.inventory.equipment(EquipSlot::Pet).is_some());
    assert!(!additions::has(&t.w, pc, pt::UNIT_BONUS));
    assert_eq!(t.w.partner.store[&APID].row, row0);
}

/// A failed capture removes the unit without a reward.
#[test]
fn unit_failed_capture_gives_nothing() {
    let mut t = world();
    let (_, pc, u) = deploy(&mut t);
    let row0 = t.w.partner.store[&APID].row.clone();
    t.step(|w| pt::deactivate_unit_mode(w, pc, false));
    assert_eq!(t.w.partner.store[&APID].row, row0);
    assert!(t.w.resolve(u).is_none());
}

/// A partner change keeps the record (apid, level) under the new item and partner id and renames a default name; a
/// partner below the level floor or of an unlisted item is not changed.
#[test]
fn change_partner_keeps_the_record() {
    let mut t = world();
    let (_, pc, k) = summoned(&mut t);
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().set_level(30);
    let pair = [(PARTNER_ITEM, PARTNER_ITEM2)];
    assert_eq!(t.step(|w| pt::change_partner(w, pc, &pair, 70, false)), None);
    assert_eq!(t.step(|w| pt::change_partner(w, pc, &[(SWORD, PARTNER_ITEM2)], 0, false)), None);
    assert_eq!(t.step(|w| pt::change_partner(w, pc, &pair, 0, false)), Some(PARTNER_ITEM));
    let p = t.w.pc(pc).unwrap();
    let it = p.inventory.equipment(EquipSlot::Pet).unwrap();
    assert_eq!((it.id, it.actor_partner_id), (PARTNER_ITEM2, APID));
    let a = partner_of(&t.w, p.partner.expect("summoned again"));
    assert_eq!((a.partner_id, a.actor_partner_id, a.level(), a.name.as_str()), (8, APID, 30, "Kuro"));
    assert_eq!(t.w.partner.store[&APID].row.pid, 8);
}

/// A partner look is set only for a listed item at the level floor, is kept on the PET item and the partner comes back
/// summoned in it; picture 0 puts the own look back.
#[test]
fn partner_look_on_the_pet_item() {
    let mut t = world();
    let (_, pc, k) = summoned(&mut t);
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().set_level(30);
    assert!(!t.step(|w| pt::set_partner_look(w, pc, &[PARTNER_ITEM2], 0, 777)));
    assert!(!t.step(|w| pt::set_partner_look(w, pc, &[PARTNER_ITEM], 50, 777)));
    assert_eq!(pt::partner_look(&t.w, pc), Some((PARTNER_ITEM, 0)));
    assert!(t.step(|w| pt::set_partner_look(w, pc, &[PARTNER_ITEM], 30, 777)));
    assert_eq!(pt::partner_look(&t.w, pc), Some((PARTNER_ITEM, 777)));
    let p = t.w.pc(pc).unwrap();
    assert_eq!(p.inventory.equipment(EquipSlot::Pet).unwrap().pict_id, 777);
    let a = partner_of(&t.w, p.partner.expect("summoned again"));
    assert_eq!((a.base.pict_id, a.actor_partner_id, a.level()), (777, APID, 30));
    assert!(t.step(|w| pt::set_partner_look(w, pc, &[PARTNER_ITEM], 0, 0)));
    assert_eq!(pt::partner_look(&t.w, pc), Some((PARTNER_ITEM, 0)));
}

fn partner_mut(w: &mut World, k: ActorKey) -> &mut lumeris_db::actor::ActorPartner {
    w.resolve_mut(k).unwrap().actor.as_partner_mut().unwrap()
}

/// A snack raises only the trust rate: the stats stay as they were.
#[test]
fn snack_does_not_boost_stats() {
    let mut t = world();
    let (_, _, k) = summoned(&mut t);
    partner_mut(&mut t.w, k).reliability = 9;
    t.step(|w| partner::calc(w, k));
    let stats = |w: &World| {
        let p = partner_of(w, k);
        (p.base.max_hp, p.base.status.hit_ranged, p.base.status.avoid_melee, p.base.status.def_add)
    };
    let before = stats(&t.w);
    partner_mut(&mut t.w, k).reliability_up_rate = 180;
    t.step(|w| partner::calc(w, k));
    assert_eq!(stats(&t.w), before);
}

/// A snack outside the partner's rank range is refused; inside it, it is eaten.
#[test]
fn snack_rank_range_is_checked() {
    let mut t = world();
    let (sid, pc, k) = summoned(&mut t);
    assert_eq!(partner_of(&t.w, k).rank, 1, "a new partner is H1");
    let food = give(&mut t.w, pc, ContainerType::Body, new_item(FOOD_HI));
    assert!(!t.step(|w| pt::on_partner_feed(w, pc, food)));
    assert!(sent_contains(&t.sent(sid), b"cannot eat this food"));
    partner_mut(&mut t.w, k).rank = 81;
    assert!(t.step(|w| pt::on_partner_feed(w, pc, food)));
}

/// Mood is the partner item's durability: a restore raises it up to its maximum, also for an unsummoned partner.
#[test]
fn mood_restore_heals_the_partner_item() {
    let mut t = world();
    let (_, pc, _) = summoned(&mut t);
    let dur = |w: &World, pc: ActorKey| w.pc(pc).unwrap().inventory.equipment(EquipSlot::Pet).unwrap().durability;
    let pet = t.w.pc_mut(pc).unwrap().inventory.equipment_mut(EquipSlot::Pet).unwrap();
    (pet.durability, pet.max_durability) = (0, 30);
    t.step(|w| pt::restore_mood(w, pc, 15));
    assert_eq!(dur(&t.w, pc), 15);
    t.step(|w| pt::restore_mood(w, pc, 20));
    assert_eq!(dur(&t.w, pc), 30, "capped at the maximum");

    let (_, pc2) = t.add_pc(FIXTURE_MAP, 120, 120);
    let mut it = new_item(PARTNER_ITEM);
    (it.durability, it.max_durability) = (0, 30);
    let slot = give(&mut t.w, pc2, ContainerType::Body, it);
    t.step(|w| pt::restore_mood(w, pc2, 1));
    assert_eq!(t.w.pc(pc2).unwrap().inventory.get_item(slot).unwrap().durability, 1);
}

/// A mob killed by the partner alone gives the partner trust.
#[test]
fn partner_kill_gives_trust() {
    let mut t = world();
    let (_, pc, k) = summoned(&mut t);
    let data = lumeris_db::mob::MobData { id: 10, level: 30, ..Default::default() };
    let mut m = lumeris_db::actor::ActorMob { base_data: Some(Arc::new(data)), ..Default::default() };
    m.base.map_id = FIXTURE_MAP;
    m.base.actor_id = lumeris_db::ids::ActorId(0x1000 + t.w.next_gen);
    let mob = lumeris_map_core::world::actors::insert_actor(&mut t.w, Actor::Mob(Box::new(m)), HandlerKind::Mob);
    let pid = t.w.resolve(k).unwrap().actor.actor_id;
    let st = MobAiState { damage_table: [(pid, 100)].into_iter().collect(), last_attacker: Some(k), ..Default::default() };
    *AI.lock().unwrap() = Some(Box::leak(Box::new(st)));
    t.step(|w| lumeris_map_core::combat::exp::process_mob_exp(w, mob));
    *AI.lock().unwrap() = None;
    assert_eq!(partner_of(&t.w, k).reliability_exp, 2, "Lv30 mob = 2 trust");
    assert_eq!(t.w.pc(pc).unwrap().cexp, 0, "no owner exp");
}

/// Quest exp: the partner gets a tenth of the uncapped, unboosted exp even when the owner is at the level cap.
#[test]
fn quest_exp_partner_share_at_level_cap() {
    let mut t = world();
    let (_, pc, k) = summoned(&mut t);
    t.step(|w| w.pc_mut(pc).unwrap().set_level(110));
    t.step(|w| lumeris_map_core::combat::exp::apply_exp(w, pc, 10_000, 0, 1.0));
    assert_eq!(partner_of(&t.w, k).exp, 1000);
}

/// An owner level-up recalculates the partner, so the level-gap decay lifts at once.
#[test]
fn owner_level_up_lifts_partner_decay() {
    let mut t = world();
    let (_, pc, k) = summoned(&mut t);
    partner_mut(&mut t.w, k).reliability = 9;
    t.step(|w| {
        partner_mut(w, k).set_level(60);
        w.pc_mut(pc).unwrap().set_level(29);
    });
    t.step(|w| partner::calc(w, k));
    let decayed = partner_of(&t.w, k).base.status.hit_ranged;
    t.step(|w| lumeris_map_core::combat::exp::send_level_up(w, pc, lumeris_map_core::combat::exp::LevelType::CLevel, 1));
    assert!(partner_of(&t.w, k).base.status.hit_ranged > decayed);
}

/// A host logging out releases every possessor: an online one gets the cancel and is free again; an offline one
/// leaves the world instead of staying as a ghost that names the host's freed actor id.
#[test]
fn host_logout_releases_online_and_offline_possessors() {
    use lumeris_db::global::PossessionPosition as Pos;
    let mut t = world();
    let (hsid, host) = t.add_pc(FIXTURE_MAP, 50, 50);
    let (asid, a) = t.add_pc(FIXTURE_MAP, 50, 50);
    let (csid, c) = t.add_pc(FIXTURE_MAP, 50, 50);
    for k in [host, a, c] {
        t.w.pc_mut(k).unwrap().invisible = false;
    }
    give(&mut t.w, host, ContainerType::RightHand, new_item(SWORD));
    give(&mut t.w, host, ContainerType::LeftHand, new_item(WEAPON));
    let hid = t.w.pc(host).unwrap().actor_id.0;
    for (k, s, pos) in [(a, EquipSlot::RightHand, Pos::RightHand), (c, EquipSlot::LeftHand, Pos::LeftHand)] {
        let ch = t.w.pc(k).unwrap().char_id;
        t.w.pc_mut(host).unwrap().inventory.equipment_mut(s).unwrap().possessioned_actor = Some(ch);
        let p = t.w.pc_mut(k).unwrap();
        (p.possession_target, p.possession_position) = (hid, pos);
    }
    // C disconnected earlier: its actor stays because it is possessing
    t.w.sessions.remove(&csid);
    t.w.pc_mut(c).unwrap().online = false;
    t.w.pc_mut(host).unwrap().online = false;
    t.sent(asid);
    t.step(|w| partner::on_logout(w, hsid)).unwrap();
    let p = t.w.pc(a).unwrap();
    assert_eq!((p.possession_target, p.possession_position), (0, Pos::None));
    let aid = p.actor_id.0;
    let mut cancel = hex("17 80");
    cancel.extend_from_slice(&aid.to_be_bytes());
    assert!(t.sent(asid).iter().any(|p| p.starts_with(&cancel)), "A sees its cancel");
    assert!(t.w.pc(c).is_err(), "the offline possessor left the world");
    let h = t.w.pc(host).unwrap();
    for s in [EquipSlot::RightHand, EquipSlot::LeftHand] {
        assert!(h.inventory.equipment(s).unwrap().possessioned_actor.is_none());
    }
}

/// Kicking the offline possessor of a borrowed item drops it back on the ground as an item actor of its own
/// equipment, so its possession is not lost.
#[test]
fn kicking_offline_borrowed_possessor_redrops_it() {
    use lumeris_db::global::PossessionPosition as Pos;
    let mut t = world();
    let (hsid, host) = t.add_pc(FIXTURE_MAP, 50, 50);
    let (bsid, b) = t.add_pc(FIXTURE_MAP, 60, 60);
    give(&mut t.w, b, ContainerType::RightHand, new_item(SWORD));
    give(&mut t.w, host, ContainerType::RightHand, new_item(SWORD));
    let (bc, hid) = (t.w.pc(b).unwrap().char_id, t.w.pc(host).unwrap().actor_id.0);
    let it = t.w.pc_mut(host).unwrap().inventory.equipment_mut(EquipSlot::RightHand).unwrap();
    (it.possessioned_actor, it.possession_owner) = (Some(bc), Some(bc));
    let p = t.w.pc_mut(b).unwrap();
    (p.possession_target, p.possession_position, p.online) = (hid, Pos::RightHand, false);
    t.w.sessions.remove(&bsid);
    t.packet(hsid, &[0x17, 0x7F, Pos::RightHand as u8]).unwrap();
    assert!(t.w.pc(host).unwrap().inventory.equipment(EquipSlot::RightHand).is_none(), "borrowed item gone");
    let p = t.w.pc(b).unwrap();
    assert_eq!(p.possession_position, Pos::RightHand);
    let target = lumeris_db::ids::ActorId(p.possession_target);
    let k = *t.w.maps[&FIXTURE_MAP].actors_by_id.get(&target).expect("item actor on the map");
    assert!(matches!(t.w.resolve(k).map(|a| &a.actor), Some(Actor::Item(i)) if i.item.possessioned_actor == Some(bc)));
}

/// A possessed partner item whose record was not loaded (or never created) gets its bonus once the record arrives.
#[test]
fn partner_possession_bonus_applies_when_record_arrives() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    give(&mut t.w, pc, ContainerType::RightHand, new_item(SWORD));
    let slot = give(&mut t.w, pc, ContainerType::Body, new_item(PARTNER_ITEM));
    let mut p = hex("17 A2");
    p.extend_from_slice(&slot.to_be_bytes());
    p.push(lumeris_db::global::PossessionPosition::RightHand as u8);
    t.packet(sid, &p).unwrap();
    t.sent(sid);
    let mut row = PartnerRow::new_for_item(lumeris_db::data::gd().partners.get_partner_data(7).unwrap());
    row.apid = 77;
    let rec = PartnerRecord { row, ..Default::default() };
    t.step(|w| partner::possession::partner_loaded(w, pc, slot, PARTNER_ITEM, 77, rec));
    let p = t.w.pc(pc).unwrap();
    assert_eq!(p.inventory.get_item(slot).unwrap().actor_partner_id, 77, "the new record goes to the item");
    assert!(t.w.partner.store.contains_key(&77));
    // the fixture partner is too weak for a visible bonus; the recalc shows as the re-sent player info
    assert!(!t.sent(sid).is_empty(), "bonus recalculated and player info re-sent");
}

/// The client drops the god possession panel and partner visual on a map change; map-loaded sends both again.
#[test]
fn god_possession_resent_on_map_loaded() {
    let mut t = world();
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 50, 50);
    t.step(|w| partner::managers::god_possession_start(w, pc, 0x009B_3C3C, 30));
    t.sent(sid);
    t.step(|w| partner::on_map_loaded(w, sid)).unwrap();
    let ops: Vec<u16> = t.sent(sid).iter().map(|p| op(p)).collect();
    assert!(ops.contains(&0x09EF) && ops.contains(&0x09F0), "{ops:04X?}");
}

/// A partner AI that only counts `reset_rule_timers` calls.
#[derive(Default)]
struct ResetCounter {
    mode: lumeris_map_core::hooks::PartnerAiMode,
    hate: lumeris_db::actor::SlotDict<lumeris_db::ids::ActorId, u32>,
    resets: Arc<Mutex<u32>>,
}

impl lumeris_map_core::hooks::PartnerAi for ResetCounter {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn start(&mut self, _: &mut World) {}
    fn pause(&mut self, _: &mut World) {}
    fn activated(&self) -> bool {
        true
    }
    fn set_activated(&mut self, _: bool) {}
    fn mode_mut(&mut self) -> &mut lumeris_map_core::hooks::PartnerAiMode {
        &mut self.mode
    }
    fn hate_mut(&mut self) -> &mut lumeris_db::actor::SlotDict<lumeris_db::ids::ActorId, u32> {
        &mut self.hate
    }
    fn set_activity(&mut self, _: lumeris_map_core::hooks::PartnerActivity) {}
    fn wake_now(&mut self, _: &mut World) {}
    fn stop_attacking(&mut self, _: &mut World) {}
    fn reset_rule_timers(&mut self) {
        *self.resets.lock().unwrap() += 1;
    }
    fn on_seen_skill_use(&mut self, _: &mut World, _: &lumeris_map_core::events::SkillArg) {}
    fn on_skill_cast_complete(&mut self, _: &mut World, _: lumeris_map_core::events::SkillArg) {}
    fn on_master_attack(&mut self, _: &mut World, _: ActorKey) {}
    fn on_attack(&mut self, _: &mut World, _: ActorKey, _: &lumeris_map_core::events::SkillArg) {}
    fn on_self_attacked(&mut self, _: &mut World, _: ActorKey, _: i32) {}
    fn tick(&mut self, _: &mut World, _: tokio::time::Instant) -> Option<tokio::time::Instant> {
        None
    }
    fn on_path_interrupt(&mut self, _: &World) {}
}

/// An accepted 0x2180 (also the same mode) and an accepted 0x2184 reset the row timers; a 0x2184 with an unlearned
/// cube is refused and does not.
#[test]
fn partner_ai_switch_resets_row_timers() {
    let mut t = world();
    let (sid, _, k) = summoned(&mut t);
    let resets = Arc::new(Mutex::new(0));
    let ai = ResetCounter { resets: resets.clone(), ..Default::default() };
    t.w.actor_rt_mut(k).unwrap().partner_ai = Some(Box::new(ai));
    let mode = partner_of(&t.w, k).ai_mode;
    t.packet(sid, &[0x21, 0x80, 0, 0, 0, 0, mode]).unwrap();
    assert_eq!(*resets.lock().unwrap(), 1, "same-mode 0x2180");
    let mut p = vec![0u8; 95];
    (p[0], p[1], p[9]) = (0x21, 0x84, 5); // condition row 0 = cube 5, not learned
    t.packet(sid, &p).unwrap();
    assert_eq!(*resets.lock().unwrap(), 1, "refused 0x2184");
    t.w.resolve_mut(k).and_then(|a| a.actor.as_partner_mut()).unwrap().equipcubes_condition.push(5);
    t.packet(sid, &p).unwrap();
    assert_eq!(*resets.lock().unwrap(), 2, "accepted 0x2184");
}
