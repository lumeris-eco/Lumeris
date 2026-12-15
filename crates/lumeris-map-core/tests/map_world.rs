//! Map world tests: packet vectors, id allocation, `SlotDict` order, visibility, broadcast and map change.

use std::sync::Arc;

use lumeris_db::actor::{Actor, ActorGolem, ActorItem, ActorMob, ActorPc};
use lumeris_db::buff::BuffSet;
use lumeris_db::data::{GameData, gd, install};
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::{ActorId, ActorKey, CharId};
use lumeris_db::map::MapInfo;
use lumeris_db::mob::MobData;
use lumeris_lib::Packet;
use lumeris_lib::outbound::Outbound;
use lumeris_map_core::SessionId;
use lumeris_map_core::events::{EffectArg, MoveType};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::packets::world::{actor as pa, fg, item as pi, map as pm};
use lumeris_map_core::sched::MapTask;
use lumeris_map_core::session::{Session, SessionState};
use lumeris_map_core::world::actors::{
    current_key, delete_actor, insert_actor, on_map_loaded, register_actor,
};
use lumeris_map_core::world::ground_item::{drop_on_map, pickup_error};
use lumeris_map_core::world::instance::{
    InstanceCreator, add_map, create_map_instance, delete_map_instance,
};
use lumeris_map_core::world::map::{SlotDict, Map};
use lumeris_map_core::world::map_change::{send_actor_to_map, send_actor_to_map_ref};
use lumeris_map_core::world::movement::{MoveKind, move_actor, on_move, teleport_actor};
use lumeris_map_core::world::region::get_region;
use lumeris_map_core::world::spatial::{calc_dir, dir_change, distance};
use lumeris_map_core::world::tasks::DeleteItem;
use lumeris_map_core::world::visibility::on_actor_visibility_change;
use lumeris_map_core::world::{HandlerKind, World};
use tokio::sync::{Notify, mpsc::Receiver};

const MAP: u32 = 10023000;
const MAP2: u32 = 10024000;

fn h(s: &str) -> Vec<u8> {
    s.split_whitespace()
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect()
}

fn info(id: u32) -> &'static MapInfo {
    Box::leak(Box::new(MapInfo {
        id,
        width: 100,
        height: 100,
        walkable: vec![2; 10000].into(),
        ..Default::default()
    }))
}

fn world() -> World {
    install(GameData::default());
    let mut w = World::new();
    add_map(&mut w, Map::new(info(MAP)));
    add_map(&mut w, Map::new(info(MAP2)));
    w
}

struct Pc {
    sid: SessionId,
    k: ActorKey,
    rx: Receiver<Vec<u8>>,
}

/// A PC that went through register + map loaded, state LOADED.
fn add_pc(w: &mut World, n: u64, map: u32, x: i16, y: i16) -> Pc {
    let sid = SessionId(n);
    let (out, rx) = Outbound::channel(8192, Arc::new(Notify::new()));
    w.sessions
        .insert(sid, Session::new(out, Arc::new(Notify::new()), None));
    let mut pc = ActorPc::default();
    pc.char_id = CharId(1000 + n as u32);
    pc.name = format!("pc{n}");
    pc.x = x;
    pc.y = y;
    pc.online = true;
    pc.hp = 500;
    pc.max_hp = 600;
    let char_id = pc.char_id;
    let k = insert_actor(w, Actor::Pc(Box::new(pc)), HandlerKind::Pc(Some(sid)));
    w.sessions.get_mut(&sid).unwrap().pc = Some(k);
    w.pc_by_char.insert(char_id, k);
    assert!(register_actor(w, k, map));
    let k = current_key(w, k).unwrap();
    on_map_loaded(w, sid).unwrap();
    w.sessions.get_mut(&sid).unwrap().state = SessionState::Loaded;
    Pc { sid, k, rx }
}

fn drain(rx: &mut Receiver<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut v = Vec::new();
    while let Ok(p) = rx.try_recv() {
        v.push(p);
    }
    v
}

fn ops(v: &[Vec<u8>]) -> Vec<u16> {
    v.iter().map(|p| u16::from_be_bytes([p[0], p[1]])).collect()
}

/// Two loaded PCs A (id 0x10) and B (id 0x11) on MAP, queues drained.
fn two(ax: i16, bx: i16) -> (World, Pc, Pc) {
    let mut w = world();
    let mut a = add_pc(&mut w, 1, MAP, ax, 0);
    let mut b = add_pc(&mut w, 2, MAP, bx, 0);
    drain(&mut a.rx);
    drain(&mut b.rx);
    (w, a, b)
}

fn move_pkt(x: i16, y: i16, dir: u16, mt: u16) -> Packet {
    let mut d = vec![0x11, 0xF8];
    for v in [x as u16, y as u16, dir, mt] {
        d.extend_from_slice(&v.to_be_bytes());
    }
    Packet::from_data(d)
}

fn mob_actor(w: &mut World, x: i16, y: i16) -> ActorKey {
    let mut m = ActorMob {
        base_data: Some(Arc::new(MobData {
            id: 10010100,
            speed: 300,
            ..Default::default()
        })),
        ..Default::default()
    };
    m.x = x;
    m.y = y;
    m.hp = 80;
    m.max_hp = 100;
    let k = insert_actor(w, Actor::Mob(Box::new(m)), HandlerKind::Mob);
    assert!(register_actor(w, k, MAP));
    current_key(w, k).unwrap()
}

fn show(w: &mut World, k: ActorKey) {
    w.actor_mut(k).unwrap().invisible = false;
    on_actor_visibility_change(w, k);
}

// ---- packet bytes ----

#[test]
fn actor_move_run() {
    assert_eq!(
        pa::actor_move(10001, -1250, 350, 90, 7),
        h("11 F9 00 00 27 11 FB 1E 01 5E 00 5A 00 07")
    );
}

#[test]
fn actor_move_on_teleport() {
    assert_eq!(
        pa::actor_move(0x10, 0, 0, 180, 23),
        h("11 F9 00 00 00 10 00 00 00 00 00 B4 00 17")
    );
}

#[test]
fn p3_pc_appear() {
    let (x, y) = (pos_x16to8(-50, 100), pos_y16to8(-50, 100));
    assert_eq!((x, y), (49, 50));
    assert_eq!(
        pa::pc_appear(0x10, x, y, 410, 2, 0xFFFF_FFFF, 0xFF, 500, 600),
        h("12 0C 00 00 00 10 31 32 01 9A 02 FF FF FF FF FF 00 00 01 F4 00 00 02 58")
    );
}

#[test]
fn p4_mob_appear() {
    let (x, y) = (pos_x16to8(1250, 100), pos_y16to8(-1250, 100));
    assert_eq!(
        pa::mob_appear(10001, 10010100, x, y, 300, (315 / 45) as u8, 80, 100),
        h(
            "12 20 00 00 27 11 00 98 BD F4 3E 3E 01 2C 07 00 00 00 50 00 00 00 64 00 00 00 50 00 00 00 64"
        )
    );
}

#[test]
fn p5_another_mob_appear() {
    assert_eq!(
        pa::another_mob_appear(110001, 20000001, 1, 50, 50, 300, 0, 80, 100),
        h(
            "23 28 00 01 AD B1 01 31 2D 01 00 00 00 01 32 32 01 2C 00 00 00 00 00 00 00 00 50 00 00 00 00 00 00 00 64"
        )
    );
}

#[test]
fn another_mob_delete() {
    assert_eq!(
        pa::actor_delete(pa::ANOTHER_MOB_DELETE, 110001),
        h("09 19 00 01 AD B1")
    );
}

#[test]
fn p7_actor_delete() {
    assert_eq!(
        pa::actor_delete(pa::ACTOR_DELETE, 0x10),
        h("12 11 00 00 00 10")
    );
}

#[test]
fn mob_delete() {
    assert_eq!(
        pa::actor_delete(pa::MOB_DELETE, 10001),
        h("12 25 00 00 27 11")
    );
}

#[test]
fn p9_pet_delete() {
    assert_eq!(pa::pet_delete(20001), h("12 34 00 00 4E 21 00"));
}

#[test]
fn p10_pet_appear() {
    let p = pa::PetAppear {
        id: 20001,
        union: 0x17,
        owner_actor: 0x10,
        owner_char: 1234,
        owner_level: 50,
        owner_wrp: 7,
        x8: 50,
        y8: 49,
        speed: 410,
        dir8: 4,
        hp: 300,
        max_hp: 350,
    };
    assert_eq!(
        pa::pet_appear(&p),
        h(
            "12 2F 00 00 4E 21 17 00 00 00 10 00 00 04 D2 32 00 00 00 07 00 32 31 01 9A 04 00 00 01 2C 00 00 01 5E 00 00 01 5E 00 00 01 5E"
        )
    );
}

#[test]
fn p11_skill_appear() {
    assert_eq!(
        pa::skill_appear(120001, 2310, 50, 50, 0, 5, 0),
        h("13 A1 00 01 D4 C1 09 06 32 32 00 00 05 00")
    );
}

#[test]
fn p12_item_actor_appear() {
    assert_eq!(
        pi::item_actor_appear(50001, 10000000, 50, 49, 3, false, "", 1, false),
        h(
            "07 D5 00 00 C3 51 00 98 96 80 32 31 00 03 00 00 00 0A 00 00 00 00 00 01 00 00 00 00 01 00"
        )
    );
}

#[test]
fn p13_item_actor_disappear() {
    assert_eq!(
        pi::item_actor_disappear(50001, 3, 0x10),
        h("07 DF 00 00 C3 51 03 00 00 00 10")
    );
}

#[test]
fn item_actor_disappear_expired() {
    assert_eq!(
        pi::item_actor_disappear(50001, 3, 0xFFFF_FFFF),
        h("07 DF 00 00 C3 51 03 FF FF FF FF")
    );
}

#[test]
fn player_change_map() {
    assert_eq!(
        pm::change_map(10023000, 128, 127, 4, (4, 0xFF, 0xFF), false),
        h("11 FD 00 98 F0 58 80 7F 04 04 FF FF 00 00 00 00 00")
    );
}

#[test]
fn raw_122a() {
    assert_eq!(pm::map_change_trailer(), h("12 2A 00"));
}

#[test]
fn raw_11fa() {
    assert_eq!(
        pa::move_stop_raw(10023000, -50, -50),
        h("11 FA FF 00 98 F0 58 FF CE FF CE")
    );
}

#[test]
fn p18_npc_show_effect() {
    let e = EffectArg {
        actor_id: 10001,
        effect_id: 4539,
        ..Default::default()
    };
    assert_eq!(
        pa::npc_show_effect(&e),
        h("06 00 00 00 27 11 00 00 11 BB FF FF FF FF FF FF FF FF FF FF FF FF FF FF 01")
    );
}

#[test]
fn npc_show_effect_ground() {
    let e = EffectArg {
        actor_id: 0xFFFF_FFFF,
        effect_id: 7116,
        x: 50,
        y: 49,
        one_time: false,
        height: 0xFFFF,
    };
    assert_eq!(
        pa::npc_show_effect(&e),
        h("06 00 FF FF FF FF 00 00 1B CC FF FF FF FF 32 31 FF FF FF FF FF FF FF FF 00")
    );
}

#[test]
fn p20_event_appear() {
    assert_eq!(
        pa::event_appear(60001, true, 50, 49, 12345, "Hi", 1234),
        h(
            "0B B8 00 00 EA 61 0B 66 67 5F 72 6F 70 65 5F 30 31 00 32 31 06 00 00 30 39 03 48 69 00 00 00 04 D2"
        )
    );
}

#[test]
fn event_disappear() {
    assert_eq!(
        pa::actor_delete(pa::EVENT_DISAPPEAR, 60001),
        h("0B B9 00 00 EA 61")
    );
}

#[test]
fn p22_actor_buff() {
    let mut want = h("15 7C 00 00 C3 51");
    want.extend([0; 48]);
    assert_eq!(pa::actor_buff(50001, &BuffSet::default()), want);
}

#[test]
fn p23_furniture_sit_up() {
    assert_eq!(
        pa::furniture_sit_up(1234, 0, 0),
        h("20 66 00 00 04 D2 00 00 00 00 00 00 00 00")
    );
}

fn chair(name: &str) -> fg::FurnitureView {
    fg::FurnitureView {
        actor_id: 60001,
        item_id: 30000001,
        x: 100,
        y: -200,
        y_axis: 90,
        motion: 111,
        name: name.into(),
        ..Default::default()
    }
}

#[test]
fn p24_fg_actor_appear() {
    let mut want = h(
        "1B EF 00 00 00 00 01 00 00 EA 61 01 01 C9 C3 81 01 00 00 00 00 01 00 01 00 64 01 FF 38 01 00 00 01 00 00 01 00 5A 01 00 00 01 00 6F 01 06 43 68 61 69 72 00",
    );
    want.extend([0; 12]);
    assert_eq!(fg::fg_actor_appear(&chair("Chair")), want);
}

#[test]
fn ff_actors_appear_one() {
    assert_eq!(
        fg::ff_actors_appear(90001001, &[chair("A")]),
        h(
            "1B EF 05 5D 4E 69 01 00 00 EA 61 01 01 C9 C3 81 01 00 00 00 00 01 00 01 00 64 01 FF 38 01 00 00 01 00 00 01 00 5A 01 00 00 01 00 6F 01 02 41 00"
        )
    );
}

#[test]
fn ff_actors_appear_two() {
    let f = |id, item, v: [i16; 6], motion, name: &str| fg::FurnitureView {
        actor_id: id,
        item_id: item,
        pict_id: 0,
        x: v[0],
        y: v[1],
        z: v[2],
        x_axis: v[3],
        y_axis: v[4],
        z_axis: v[5],
        motion,
        name: name.into(),
    };
    let list = [
        f(60001, 1, [1, 2, 3, 4, 5, 6], 7, "A"),
        f(60002, 2, [8, 9, 10, 11, 12, 13], 14, ""),
    ];
    assert_eq!(
        fg::ff_actors_appear(90001001, &list),
        h(
            "1B EF 05 5D 4E 69 02 00 00 EA 61 00 00 EA 62 02 00 00 00 01 00 00 00 02 02 00 00 00 00 00 00 00 00 02 00 00 02 00 01 00 08 02 00 02 00 09 02 00 03 00 0A 02 00 04 00 0B 02 00 05 00 0C 02 00 06 00 0D 02 00 07 00 0E 02 02 41 00 01 00"
        )
    );
}

#[test]
fn p27_chat_public_announce() {
    assert_eq!(pa::chat_public(0, "Hi"), h("03 E9 00 00 00 00 03 48 69 00"));
}

#[test]
fn p28_fg_furniture_reconfig() {
    assert_eq!(
        fg::fg_furniture_reconfig(60001, 100, -200, 5, 90),
        h("1C 12 00 00 EA 61 00 64 FF 38 00 05 00 00 00 5A 00 00")
    );
}

#[test]
fn p29_skill_move() {
    assert_eq!(
        pa::skill_move(120001, -1250, 350),
        h("13 AB 00 01 D4 C1 FB 1E 01 5E")
    );
}

#[test]
fn golem_actor_appear() {
    assert_eq!(
        pa::golem_appear(10000, 40001, 50, 49, 410, 2, 0, "Bob", ""),
        h(
            "17 D4 00 00 27 10 00 00 9C 41 32 31 01 9A 02 00 00 9C 41 00 04 42 6F 62 00 01 00 00 00 00 01 00 00 00 01"
        )
    );
}

#[test]
fn p31_ff_castle_appear() {
    assert_eq!(
        fg::ff_castle_appear(),
        h("20 44 00 00 00 01 00 00 00 00 F6 EE FF 28 00 64")
    );
}

#[test]
fn p32_item_get_error() {
    assert_eq!(pi::item_get_error(50001, -10), h("07 E6 00 00 C3 51 F6"));
}

#[test]
fn p33_item_put_error() {
    assert_eq!(pi::item_put_error(-8), h("07 D1 00 00 00 00 F8"));
}

#[test]
fn client_player_move_parse() {
    let p = pm::ClientPlayerMove::parse(&h("11 F8 FB 1E 01 5E 00 5A 00 07")).unwrap();
    assert_eq!(
        p,
        pm::ClientPlayerMove {
            x: -1250,
            y: 350,
            dir: 90,
            move_type: 7
        }
    );
}

#[test]
fn client_player_move_prefixes_err() {
    let full = h("11 F8 FB 1E 01 5E 00 5A 00 07");
    for n in 0..full.len() {
        assert!(pm::ClientPlayerMove::parse(&full[..n]).is_err(), "prefix {n}");
    }
}

#[test]
fn actor_move_force_movement() {
    let (mut w, a, mut b) = two(0, 500);
    lumeris_map_core::world::pc_view::on_actor_starts_moving(
        &mut w,
        b.sid,
        a.k,
        [100, 0, 0],
        600,
        410,
        MoveType::RUN,
    );
    assert_eq!(
        drain(&mut b.rx),
        vec![h("11 F9 00 00 00 10 00 64 00 00 00 00 00 08")]
    );
}

// ---- pure functions ----

#[test]
fn v_get_region() {
    for (x, y) in [
        (0.0, 0.0),
        (-50.0, -50.0),
        (12850.0, -12850.0),
        (15999.0, -15999.0),
    ] {
        assert_eq!(get_region(x, y), 50005000);
    }
    assert_eq!(get_region(16000.0, 0.0), 50015000);
    assert_eq!(get_region(-16000.0, 0.0), 49995000);
    assert_eq!(get_region(-32768.0, 32767.0), 49985002);
    assert_eq!(get_region(20000.0, -20000.0), 50014999);
}

#[test]
fn v_pos_conversions() {
    let xs: Vec<u8> = [-50, 0, 49, -1250, 1250, -12850, 12750]
        .iter()
        .map(|&v| pos_x16to8(v, 100))
        .collect();
    assert_eq!(xs, [49, 49, 49, 37, 62, 0, 177]);
    let ys: Vec<u8> = [-50, 0, -1250, 1250, -12850, 12750]
        .iter()
        .map(|&v| pos_y16to8(v, 100))
        .collect();
    assert_eq!(ys, [50, 49, 62, 37, 178, 0]);
    let back: Vec<(i16, i16)> = [0, 49, 50, 99]
        .iter()
        .map(|&v| (pos_x8to16(v, 100), pos_y8to16(v, 100)))
        .collect();
    assert_eq!(back, [(-4950, 4950), (-50, 50), (50, -50), (4950, -4950)]);
}

#[test]
fn v_dir_change() {
    assert_eq!([0, 90, 270, 300].map(dir_change), [270, 180, 0, 330]);
}

#[test]
fn v_calc_dir() {
    assert_eq!(calc_dir(0, 0, 0, -100), 360);
    assert_eq!(calc_dir(0, 0, 100, 0), 270);
    assert_eq!(calc_dir(0, 0, -100, 0), 90);
    assert_eq!(calc_dir(0, 0, 0, 100), 180);
    assert_eq!(calc_dir(0, 0, 0, 0), 0);
}

#[test]
fn v_distance() {
    let (w, a, b) = two(0, 0);
    let mut w = w;
    w.actor_mut(b.k).unwrap().x = 300;
    w.actor_mut(b.k).unwrap().y = 400;
    assert_eq!(distance(&w, a.k, b.k), 500);
}

// ---- SlotDict order ----

#[test]
fn slot_dict_reuses_last_freed_slot() {
    let mut d = SlotDict::default();
    for k in [1u32, 2, 3, 4] {
        d.insert(k, k * 10);
    }
    d.remove(&2);
    d.remove(&4);
    d.insert(5, 50);
    d.insert(6, 60);
    assert_eq!(d.iter().map(|(k, _)| *k).collect::<Vec<_>>(), [1, 6, 3, 5]);
    assert_eq!(d.get(&6), Some(&60));
    assert!(!d.contains_key(&2));
}

// ---- id allocation ----

fn reg(w: &mut World, a: Actor, h: HandlerKind) -> ActorKey {
    let k = insert_actor(w, a, h);
    assert!(register_actor(w, k, MAP));
    current_key(w, k).unwrap()
}

#[test]
fn three_mobs() {
    let mut w = world();
    let ids: Vec<u32> = (0..3)
        .map(|_| {
            reg(&mut w, Actor::Mob(Box::default()), HandlerKind::Mob)
                .id
                .0
        })
        .collect();
    assert_eq!(ids, [10001, 10002, 10003]);
    assert_eq!(w.maps[&MAP].next.mob, 10004);
}

#[test]
fn mob_counter_wraps() {
    let mut w = world();
    w.maps.get_mut(&MAP).unwrap().next.mob = 19999;
    assert_eq!(
        reg(&mut w, Actor::Mob(Box::default()), HandlerKind::Mob)
            .id
            .0,
        19999
    );
    assert_eq!(
        reg(&mut w, Actor::Mob(Box::default()), HandlerKind::Mob)
            .id
            .0,
        10001
    );
}

#[test]
fn shadow_advances_item_counter() {
    let mut w = world();
    assert_eq!(
        reg(&mut w, Actor::Shadow(Box::default()), HandlerKind::Pet)
            .id
            .0,
        20001
    );
    assert_eq!(w.maps[&MAP].next.item, 20002);
    let item = ActorItem::new(gd().items.items.new_item(10000000, true), &gd().items.items);
    assert_eq!(
        reg(&mut w, Actor::Item(Box::new(item)), HandlerKind::Item)
            .id
            .0,
        20002
    );
}

#[test]
fn possession_item_id() {
    let mut w = world();
    let mut item = ActorItem::new(gd().items.items.new_item(10000000, true), &gd().items.items);
    item.item.possessioned_actor = Some(CharId(1));
    assert_eq!(
        reg(&mut w, Actor::Item(Box::new(item)), HandlerKind::Item)
            .id
            .0,
        1000050001
    );
}

#[test]
fn another_mob_counter() {
    let mut w = world();
    let m = ActorMob {
        another_id: 7,
        ..Default::default()
    };
    assert_eq!(
        reg(&mut w, Actor::Mob(Box::new(m)), HandlerKind::Mob).id.0,
        110001
    );
}

#[test]
fn pc_counter_wraps_and_skips_ids_on_any_map() {
    let mut w = world();
    let other = add_pc(&mut w, 1, MAP2, 0, 0);
    assert_eq!(other.k.id.0, 16);
    w.next_pc_id = 9999;
    assert_eq!(add_pc(&mut w, 2, MAP, 0, 0).k.id.0, 9999);
    // 16 is live on MAP2, so the wrap skips it and lands on 17
    assert_eq!(add_pc(&mut w, 3, MAP, 0, 0).k.id.0, 17);
}

#[test]
fn instances_of_one_template() {
    let mut w = world();
    let c = InstanceCreator::Ring(Default::default());
    assert_eq!(
        create_map_instance(&mut w, c, MAP, MAP2, 0, 0, false, 999, false),
        10023001
    );
    assert_eq!(
        create_map_instance(&mut w, c, MAP, MAP2, 0, 0, false, 999, false),
        10023002
    );
    assert_eq!(
        w.hosted_maps[w.hosted_maps.len() - 2..],
        [10023001, 10023002]
    );
}

#[test]
fn i8_instance_of_offset_template() {
    let mut w = world();
    add_map(&mut w, Map::new(info(10023005)));
    let c = InstanceCreator::Ring(Default::default());
    assert_eq!(
        create_map_instance(&mut w, c, 10023005, MAP2, 0, 0, false, 999, false),
        10023011
    );
}

#[test]
fn instance_ids_exhausted() {
    let mut w = world();
    for i in 1..999 {
        let mut m = Map::new(info(MAP));
        m.id = MAP + i;
        w.maps.insert(m.id, m);
    }
    let (maps, hosted) = (w.maps.len(), w.hosted_maps.clone());
    let c = InstanceCreator::Ring(Default::default());
    assert_eq!(
        create_map_instance(&mut w, c, MAP, MAP2, 0, 0, false, 999, false),
        0
    );
    assert_eq!((w.maps.len(), &w.hosted_maps), (maps, &hosted));
}

// ---- handler scenarios ----

#[test]
fn run_move() {
    let (mut w, mut a, mut b) = two(0, 500);
    on_move(&mut w, a.sid, &mut move_pkt(100, 0, 90, 7)).unwrap();
    assert_eq!(
        drain(&mut b.rx),
        vec![h("11 F9 00 00 00 10 00 64 00 00 00 5A 00 07")]
    );
    assert!(drain(&mut a.rx).is_empty());
    let pc = w.pc(a.k).unwrap();
    assert_eq!((pc.x, pc.dir), (100, 90));
}

#[test]
fn walk_move() {
    let (mut w, a, mut b) = two(0, 500);
    on_move(&mut w, a.sid, &mut move_pkt(100, 0, 90, 6)).unwrap();
    assert_eq!(
        drain(&mut b.rx),
        vec![h("11 F9 00 00 00 10 00 64 00 00 00 5A 00 06")]
    );
}

#[test]
fn change_dir() {
    let (mut w, a, mut b) = two(0, 500);
    on_move(&mut w, a.sid, &mut move_pkt(100, 0, 90, 1)).unwrap();
    assert_eq!(
        drain(&mut b.rx),
        vec![h("11 F9 00 00 00 10 00 64 00 00 00 5A 00 01")]
    );
}

#[test]
fn move_into_sight() {
    let (mut w, mut a, mut b) = two(0, 9000);
    on_move(&mut w, a.sid, &mut move_pkt(1500, 0, 90, 7)).unwrap();
    assert_eq!(ops(&drain(&mut b.rx)), [0x120C, 0x2066, 0x157C, 0x11F9]);
    assert_eq!(ops(&drain(&mut a.rx)), [0x120C, 0x2066, 0x157C]);
}

#[test]
fn move_out_of_sight() {
    // the 100-tile map spans -5000..5000: both ends stay on it
    let (mut w, mut a, mut b) = two(4000, 4500);
    // fast enough that the 8000-unit step is inside the server move bound
    let k = w.session_pc(a.sid).unwrap();
    w.actor_mut(k).unwrap().set_speed(2000);
    w.flush_events();
    drain(&mut a.rx);
    drain(&mut b.rx);
    on_move(&mut w, a.sid, &mut move_pkt(-4000, 0, 90, 7)).unwrap();
    assert_eq!(drain(&mut b.rx), vec![h("12 11 00 00 00 10")]);
    assert_eq!(drain(&mut a.rx), vec![h("12 11 00 00 00 11")]);
}

/// security: a step into a wall, off the map or while stunned is not applied; the server position comes back.
#[test]
fn move_into_wall_or_while_stunned_is_refused() {
    let (mut w, mut a, mut b) = two(0, 500);
    let k = w.session_pc(a.sid).unwrap();
    let mut walls = info(MAP).clone();
    // walls all round the PC's own cell (50, 50): x 0 is where cell 50 starts (cell 49's centre is -50)
    let mut cells = vec![0; 10000];
    cells[50 * 100 + 50] = 2;
    walls.walkable = cells.into();
    w.maps.get_mut(&MAP).unwrap().info = Box::leak(Box::new(walls));
    // x 150 is half a tile into cell 51 (x 100 is its edge, within the quarter tile a corner cut may take)
    on_move(&mut w, a.sid, &mut move_pkt(150, 0, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 0);
    assert!(!drain(&mut a.rx).is_empty(), "position correction");
    w.maps.get_mut(&MAP).unwrap().info = info(MAP);
    on_move(&mut w, a.sid, &mut move_pkt(-5100, 0, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 0, "off the map");
    #[derive(Debug)]
    struct Stun;
    impl lumeris_db::status::AdditionObj for Stun {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    }
    w.actor_mut(k).unwrap().status.additions.insert("Stun".into(), Box::new(Stun));
    on_move(&mut w, a.sid, &mut move_pkt(100, 0, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 0, "stunned");
    drain(&mut a.rx);
    drain(&mut b.rx);
}

/// A step that cuts a wall corner by less than a quarter tile is applied (the client walks that way).
#[test]
fn move_cutting_a_wall_corner_is_applied() {
    let (mut w, a, _b) = two(0, 500);
    let k = w.session_pc(a.sid).unwrap();
    let mut walls = info(MAP).clone();
    let mut cells = vec![2; 10000];
    cells[50 * 100 + 51] = 0;
    walls.walkable = cells.into();
    w.maps.get_mut(&MAP).unwrap().info = Box::leak(Box::new(walls));
    // (50.0, 50.0) to (52.0, 51.2): the samples (51.0, 50.6) and (51.5, 50.9) sit inside the blocked cell (51, 50),
    // within a quarter tile of the walkable cells beside it
    on_move(&mut w, a.sid, &mut move_pkt(200, -120, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 200);
}

/// security: a step through a wall column is refused (every cell on the way is checked, not only the target); a PC
/// standing on a blocked cell may move within that blocked run or off it, never from a walkable cell onto one; a rooted
/// (CannotMove) PC does not move.
#[test]
fn move_through_wall_from_blocked_or_rooted_is_refused() {
    let (mut w, mut a, mut b) = two(0, 500);
    let k = w.session_pc(a.sid).unwrap();
    let mut walls = info(MAP).clone();
    // the PC stands at tile x 50; tile column 53 (x 300..400) is a wall
    let mut cells = vec![2; 10000];
    for y in 0..100 {
        cells[y * 100 + 53] = 0;
    }
    walls.walkable = cells.into();
    w.maps.get_mut(&MAP).unwrap().info = Box::leak(Box::new(walls.clone()));
    on_move(&mut w, a.sid, &mut move_pkt(500, 0, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 0, "through the wall");
    on_move(&mut w, a.sid, &mut move_pkt(200, 0, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 200, "up to the wall");
    // standing inside the wall column (a spawn on a MapObjects cell): it may move within it and step off it, but
    // never back onto it from a walkable cell
    w.actor_mut(k).unwrap().x = 300;
    on_move(&mut w, a.sid, &mut move_pkt(300, -300, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().y, -300, "within the blocked run");
    on_move(&mut w, a.sid, &mut move_pkt(500, -300, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 500, "off the blocked cell");
    on_move(&mut w, a.sid, &mut move_pkt(300, -300, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 500, "walkable to blocked");
    #[derive(Debug)]
    struct Root;
    impl lumeris_db::status::AdditionObj for Root {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    }
    w.actor_mut(k).unwrap().status.additions.insert("CannotMove".into(), Box::new(Root));
    on_move(&mut w, a.sid, &mut move_pkt(600, 0, 90, 7)).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 500, "rooted");
    drain(&mut a.rx);
    drain(&mut b.rx);
}

/// security: a step past the move bound is not applied; the mover gets its server position back.
#[test]
fn move_past_the_bound_is_refused() {
    let (mut w, mut a, mut b) = two(0, 500);
    on_move(&mut w, a.sid, &mut move_pkt(20000, 0, 90, 7)).unwrap();
    let k = w.session_pc(a.sid).unwrap();
    assert_eq!(w.actor(k).unwrap().x, 0);
    assert!(!drain(&mut a.rx).is_empty(), "position correction");
    drain(&mut b.rx);
}

/// security: RUN/WALK/CHANGE_DIR packets 10 ms apart cannot add up past the move budget (no packet brings its own
/// 1 s of slack, and CHANGE_DIR movement counts too).
#[tokio::test(start_paused = true)]
async fn move_flood_stays_in_budget() {
    let (mut w, mut a, mut b) = two(0, 500);
    let k = w.session_pc(a.sid).unwrap();
    let speed = i32::from(w.actor(k).unwrap().speed());
    for i in 0..300 {
        let x = w.actor(k).unwrap().x;
        on_move(&mut w, a.sid, &mut move_pkt(x + 100, 0, 90, [7, 6, 1][i % 3])).unwrap();
        tokio::time::advance(std::time::Duration::from_millis(10)).await;
    }
    // 3 s at twice the speed, plus the 3 s cap and two tiles
    let x = i32::from(w.actor(k).unwrap().x);
    assert!(x <= speed * 2 * 6 + 200, "moved {x} at speed {speed}");
    drain(&mut a.rx);
    drain(&mut b.rx);
}

#[test]
fn move_while_loading() {
    let (mut w, mut a, mut b) = two(0, 500);
    w.sessions.get_mut(&a.sid).unwrap().state = SessionState::Loading;
    on_move(&mut w, a.sid, &mut move_pkt(100, 0, 90, 7)).unwrap();
    assert!(drain(&mut a.rx).is_empty() && drain(&mut b.rx).is_empty());
    assert_eq!(w.pc(a.k).unwrap().x, 0);
}

#[test]
fn next_move_event() {
    let (mut w, a, mut b) = two(0, 500);
    w.pc_mut(a.k).unwrap().c_int["NextMoveEventID"] = 80000103;
    on_move(&mut w, a.sid, &mut move_pkt(100, 0, 90, 7)).unwrap();
    assert_eq!(ops(&drain(&mut b.rx)), [0x11F9]);
    assert!(!w.pc(a.k).unwrap().c_int.contains_key("NextMoveEventID"));
}

#[test]
fn dead_knock_back() {
    let (mut w, mut a, mut b) = two(-50, 500);
    w.actor_mut(a.k).unwrap().y = -50;
    w.actor_mut(a.k).unwrap().hp = 0;
    move_actor(
        &mut w,
        MoveKind::Start,
        a.k,
        [100, 0, 0],
        90,
        410,
        false,
        MoveType::RUN,
    );
    assert_eq!(
        drain(&mut a.rx),
        vec![h("11 FA FF 00 98 F0 58 FF CE FF CE")]
    );
    assert!(drain(&mut b.rx).is_empty());
    assert_eq!(
        (w.actor(a.k).unwrap().x, w.actor(a.k).unwrap().y),
        (-50, -50)
    );
}

fn ground_item(w: &mut World, owner: &Pc) -> ActorKey {
    let mut item = ActorItem::new(gd().items.items.new_item(10000000, true), &gd().items.items);
    item.item.stack = 3;
    item.owner = Some(owner.k);
    item.owner_char = Some(w.pc(owner.k).unwrap().char_id);
    let k = insert_actor(w, Actor::Item(Box::new(item)), HandlerKind::Item);
    drop_on_map(w, k, MAP).unwrap()
}

#[test]
fn ground_item_appear_and_expire() {
    let (mut w, mut a, mut b) = two(0, 500);
    let it = ground_item(&mut w, &a);
    assert_eq!(it.id.0, 50001);
    for rx in [&mut a.rx, &mut b.rx] {
        let got = drain(rx);
        assert_eq!(ops(&got), [0x07D5, 0x157C]);
        assert_eq!(got[0][2..6], 50001u32.to_be_bytes());
        assert_eq!(got[0][12..14], [0, 3]);
    }
    DeleteItem { item: it }
        .call(&mut w, TaskId::default())
        .unwrap();
    for rx in [&mut a.rx, &mut b.rx] {
        assert_eq!(drain(rx), vec![h("07 DF 00 00 C3 51 03 FF FF FF FF")]);
    }
    assert!(w.resolve(it).is_none());
}

fn age_item(w: &mut World, it: ActorKey, secs: i64) {
    if let Actor::Item(i) = &mut w.resolve_mut(it).unwrap().actor {
        i.create_time = chrono::Local::now().naive_local() - chrono::TimeDelta::seconds(secs);
    }
}

#[test]
fn pickup_too_early() {
    let (mut w, a, b) = two(0, 500);
    let it = ground_item(&mut w, &a);
    age_item(&mut w, it, 10);
    assert_eq!(pickup_error(&w, it, b.k), Some(-10));
    assert_eq!(pickup_error(&w, it, a.k), None);
}

#[test]
fn pickup_after_30s() {
    let (mut w, mut a, mut b) = two(0, 500);
    let it = ground_item(&mut w, &a);
    drain(&mut a.rx);
    drain(&mut b.rx);
    age_item(&mut w, it, 31);
    assert_eq!(pickup_error(&w, it, b.k), None);
    if let Actor::Item(i) = &mut w.resolve_mut(it).unwrap().actor {
        i.looted_by = b.k.id.0;
    }
    delete_actor(&mut w, it);
    for rx in [&mut a.rx, &mut b.rx] {
        assert_eq!(drain(rx), vec![h("07 DF 00 00 C3 51 03 00 00 00 11")]);
    }
}

#[test]
fn map_change_old_viewers_get_delete() {
    let mut w = world();
    let a = add_pc(&mut w, 1, MAP2, 0, 0);
    let mut c = add_pc(&mut w, 2, MAP2, 300, 0);
    let mut b = add_pc(&mut w, 3, MAP, 100, 0);
    drain(&mut c.rx);
    drain(&mut b.rx);
    send_actor_to_map(&mut w, a.k, MAP, 50, 0, false);
    assert_eq!(drain(&mut c.rx), vec![h("12 11 00 00 00 10")]);
    assert!(drain(&mut b.rx).is_empty());
    let pc = w.pc(a.k).unwrap();
    assert!(pc.invisible && pc.map_id == MAP);
    assert_eq!(w.sessions[&a.sid].state, SessionState::Loading);
    assert_eq!(w.maps[&MAP].get_actor(ActorId(0x10)), Some(a.k));
}

#[test]
fn map_change_bytes_to_self() {
    let mut w = world();
    let mut a = add_pc(&mut w, 1, MAP2, 0, 0);
    drain(&mut a.rx);
    send_actor_to_map(&mut w, a.k, MAP, 50, 0, false);
    assert_eq!(ops(&drain(&mut a.rx)), [0x11FD, 0x122A]);
}

#[test]
fn map_loaded_after_change() {
    let mut w = world();
    let mut a = add_pc(&mut w, 1, MAP2, 0, 0);
    let mut b = add_pc(&mut w, 2, MAP, 100, 0);
    send_actor_to_map(&mut w, a.k, MAP, 50, 0, false);
    drain(&mut a.rx);
    drain(&mut b.rx);
    on_map_loaded(&mut w, a.sid).unwrap();
    assert_eq!(ops(&drain(&mut b.rx)), [0x120C, 0x2066, 0x157C]);
    assert_eq!(ops(&drain(&mut a.rx)), [0x120C, 0x2066, 0x157C]);
}

#[test]
fn same_map_is_teleport() {
    let (mut w, mut a, mut b) = two(0, 500);
    send_actor_to_map(&mut w, a.k, MAP, 200, 0, false);
    assert_eq!(
        drain(&mut b.rx),
        vec![h("11 F9 00 00 00 10 00 C8 00 00 00 00 00 17")]
    );
    let got = drain(&mut a.rx);
    assert_eq!(got[0], h("11 F9 00 00 00 10 00 C8 00 00 00 00 00 17"));
    assert_eq!(ops(&got[1..]), [0x120C, 0x2066, 0x157C]);
}

#[test]
fn ref_overload_reloads_same_map() {
    let (mut w, a, mut b) = two(0, 500);
    send_actor_to_map_ref(&mut w, a.k, MAP, 200, 0, false);
    assert_eq!(drain(&mut b.rx), vec![h("12 11 00 00 00 10")]);
    assert_eq!(w.sessions[&a.sid].state, SessionState::Loading);
}

#[test]
fn teleport_mob() {
    let (mut w, mut a, _b) = two(0, 500);
    let m = mob_actor(&mut w, 100, 0);
    show(&mut w, m);
    assert_eq!(ops(&drain(&mut a.rx)), [0x1220, 0x157C]);
    teleport_actor(&mut w, m, 300, 0);
    assert_eq!(drain(&mut a.rx), vec![h("12 25 00 00 27 11")]);
}

#[test]
fn golem_motion_loop() {
    let (mut w, mut a, _b) = two(0, 500);
    let mut g = ActorGolem {
        motion_loop: true,
        motion: 111,
        ..Default::default()
    };
    g.x = 100;
    let k = insert_actor(&mut w, Actor::Golem(Box::new(g)), HandlerKind::Null);
    assert!(register_actor(&mut w, k, MAP));
    let k = current_key(&w, k).unwrap();
    show(&mut w, k);
    let got = ops(&drain(&mut a.rx));
    // chat-motion (0x121C) comes from the chat code; each viewer's appear re-broadcasts it to all who see the
    // golem, so A also gets B's.
    assert_eq!(got.first(), Some(&0x17D4));
    assert!(got.contains(&0x157C), "{got:04X?}");
}

#[test]
fn instance_destroy_evacuates_dead_pcs() {
    let mut w = world();
    let c = InstanceCreator::Ring(Default::default());
    let inst = create_map_instance(&mut w, c, MAP, MAP2, 50, 50, false, 999, false);
    let a = add_pc(&mut w, 1, inst, 0, 0);
    let b = add_pc(&mut w, 2, inst, 100, 0);
    w.actor_mut(b.k).unwrap().hp = 0;
    assert!(delete_map_instance(&mut w, inst));
    assert!(!w.maps.contains_key(&inst) && !w.hosted_maps.contains(&inst));
    for p in [&a, &b] {
        assert_eq!(w.actor(p.k).unwrap().map_id, MAP2);
        assert_eq!(w.maps[&MAP2].get_actor(p.k.id), Some(p.k));
    }
}

#[test]
fn instance_destroy_refused_without_exit_map() {
    let mut w = world();
    let c = InstanceCreator::Ring(Default::default());
    let inst = create_map_instance(&mut w, c, MAP, 99_999_999, 50, 50, false, 999, false);
    let a = add_pc(&mut w, 1, inst, 0, 0);
    assert!(!delete_map_instance(&mut w, inst));
    assert_eq!(w.actor(a.k).unwrap().map_id, inst);
}

#[test]
fn invisible_actor_is_seen_by_nobody() {
    let (mut w, mut a, mut b) = two(0, 500);
    w.actor_mut(a.k).unwrap().invisible = true;
    on_actor_visibility_change(&mut w, a.k);
    assert_eq!(drain(&mut b.rx), vec![h("12 11 00 00 00 10")]);
    assert!(w.actor(a.k).unwrap().invisible);
    on_move(&mut w, a.sid, &mut move_pkt(100, 0, 90, 7)).unwrap();
    assert!(drain(&mut b.rx).is_empty());
    assert!(drain(&mut a.rx).is_empty());
}

#[test]
fn logout_in_instance_deletes_and_saves_exit_position() {
    let mut w = world();
    let c = InstanceCreator::Ring(Default::default());
    let inst = create_map_instance(&mut w, c, MAP, MAP2, 10, 20, false, 999, false);
    let a = add_pc(&mut w, 1, inst, 0, 0);
    let mut b = add_pc(&mut w, 2, inst, 100, 0);
    drain(&mut b.rx);
    lumeris_map_core::world::actors::on_logout(&mut w, a.sid).unwrap();
    assert_eq!(drain(&mut b.rx), vec![h("12 11 00 00 00 10")]);
    let pc = w.pc(a.k).unwrap();
    // intentional: Y is converted with the width; both are 100 here
    assert_eq!(
        (pc.map_id, pc.x, pc.y),
        (MAP2, pos_x8to16(10, 100), pos_y8to16(20, 100))
    );
    assert!(w.maps[&inst].get_actor(a.k.id).is_none());
}

// ---- edge cases ----

#[test]
fn calc_dir_and_round_area_wrap_at_i16_extremes() {
    // `i32` arithmetic wraps; the zero/NaN angle casts to 0
    assert_eq!(calc_dir(0, 0, -32768, -32768), 0);
    // an actor one region up: dy = 47998, dy * dy exceeds i32
    let mut w = world();
    let b = add_pc(&mut w, 2, MAP, 0, 31999);
    assert_eq!(w.actor(b.k).unwrap().region, 50005001);
    let got = lumeris_map_core::world::spatial::get_round_area_actors(&w, MAP, 0, -15999, 100, true);
    // intentional: the wrapped square is negative, so the far actor counts as inside
    assert_eq!(got, [b.k]);
}

#[test]
fn furniture_knock_back_keeps_z() {
    let mut w = world();
    let f = lumeris_db::actor::ActorFurniture {
        z: 7,
        ..Default::default()
    };
    let k = reg(&mut w, Actor::Furniture(Box::new(f)), HandlerKind::Null);
    move_actor(&mut w, MoveKind::Start, k, [100, 50, 9], 90, 200, false, MoveType::RUN);
    let a = w.actor(k).unwrap();
    assert_eq!((a.x, a.y, a.dir), (0, 0, 0));
    let Actor::Furniture(f) = &w.resolve(k).unwrap().actor else {
        panic!()
    };
    assert_eq!(f.z, 7);
}

/// `move_actor` informing viewers: a viewer deleted from the map but still alive (respawn-pending mob, unequipped
/// partner) keeps its stale map/region fields; a region-list entry left over from the loop's snapshot must not get
/// the move.
#[test]
fn inform_skips_viewer_deleted_from_map() {
    let (mut w, a, mut b) = two(0, 500);
    delete_actor(&mut w, b.k);
    drain(&mut b.rx);
    let region = w.actor(b.k).unwrap().region;
    w.maps.get_mut(&MAP).unwrap().actors_by_region.entry(region).or_default().push(b.k);
    move_actor(&mut w, MoveKind::Start, a.k, [100, 0, 0], 90, 410, false, MoveType::RUN);
    assert!(drain(&mut b.rx).is_empty());
}
