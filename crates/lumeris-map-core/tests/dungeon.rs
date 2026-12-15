//! Random dungeons: layout, instances, gate events, the script commands and the collapse.

use std::cell::Cell;
use std::sync::Once;

use futures::future::BoxFuture;
use lumeris_db::data::install;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::{ActorKey, CharId, PartyId};
use lumeris_db::map::MapInfo;
use lumeris_db::map::dungeon::{DungeonDb, DungeonMapType, parse_dungeons};
use lumeris_db::social::{MemberRef, Party};
use lumeris_lib::Packet;
use lumeris_map_core::SessionId;
use lumeris_map_core::content::dungeon::{self as dg, GateDir, GateType, Piece};
use lumeris_map_core::packets::content as pk;
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult, reply};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, hex, op};
use rand::{RngExt, SeedableRng};

const START: u32 = 60000000;
const END: u32 = 61000000;
const ROOM: u32 = 63000000;
const CROSS: u32 = 62001000;
const FLOOR: u32 = 64000000;
const LOST: u32 = 65000000;

const MAPS: &str = r#"<DungeonMaps>
<Map><ID>60000000</ID><Type>Start</Type><Theme>Normal</Theme>
  <Gate type="Entrance" x="25" y="24">0</Gate><Gate type="East" x="41" y="24">12001569</Gate>
  <Gate type="West" x="9" y="24">12001570</Gate><Gate type="South" x="25" y="40">12001571</Gate>
  <Gate type="North" x="25" y="8">12001572</Gate><Gate type="Central" x="25" y="24">0</Gate>
  <Gate type="Exit" x="25" y="24">0</Gate></Map>
<Map><ID>61000000</ID><Type>End</Type><Theme>Normal</Theme>
  <Gate type="East" x="165" y="88">12001565</Gate><Gate type="West" x="13" y="89">12001566</Gate>
  <Gate type="South" x="89" y="165">12001567</Gate><Gate type="North" x="89" y="13">12001568</Gate>
  <Gate type="Central" x="89" y="89">0</Gate><Gate type="Exit" x="89" y="89">0</Gate></Map>
<Map><ID>63000000</ID><Type>Room</Type><Theme>Normal</Theme>
  <Gate type="East" x="75" y="31">12001511</Gate><Gate type="West" x="11" y="31">12001512</Gate>
  <Gate type="South" x="43" y="55">12001513</Gate><Gate type="North" x="43" y="7">12001514</Gate>
  <Gate type="Central" x="43" y="31">0</Gate></Map>
<Map><ID>62001000</ID><Type>Cross</Type><Theme>Normal</Theme>
  <Gate type="East" x="89" y="47">12001539</Gate><Gate type="West" x="7" y="47">12001540</Gate>
  <Gate type="South" x="48" y="88">12001541</Gate><Gate type="North" x="48" y="6">12001542</Gate>
  <Gate type="Central" x="55" y="55">0</Gate></Map>
<Map><ID>64000000</ID><Type>Floor</Type><Theme>Normal</Theme>
  <Gate type="South" x="12" y="76">12001543</Gate><Gate type="North" x="12" y="2">12001544</Gate>
  <Gate type="Central" x="12" y="37">0</Gate></Map>
<Map><ID>65000000</ID><Type>Room</Type><Theme>Maimai</Theme>
  <Gate type="North" x="5" y="5">0</Gate></Map>
</DungeonMaps>"#;

/// 1: the normal template; 2: no time limit; 3: a theme whose room piece is not hosted; 4: an unknown end piece;
/// 104: the beginner daily gold dungeon.
const TEMPLATES: &str = "<Dungeons>\
<Dungeon><ID>1</ID><TimeLimit>100</TimeLimit><Theme>Normal</Theme><StartMap>60000000</StartMap>\
<EndMap>61000000</EndMap><MaxRoomCount>3</MaxRoomCount><MaxCrossCount>2</MaxCrossCount><MaxFloorCount>2</MaxFloorCount>\
<SpawnFile>x.xml</SpawnFile></Dungeon>\
<Dungeon><ID>2</ID><TimeLimit>0</TimeLimit><Theme>Normal</Theme><StartMap>60000000</StartMap>\
<EndMap>61000000</EndMap><MaxRoomCount>1</MaxRoomCount><MaxCrossCount>0</MaxCrossCount><MaxFloorCount>0</MaxFloorCount>\
<SpawnFile>x.xml</SpawnFile></Dungeon>\
<Dungeon><ID>3</ID><TimeLimit>100</TimeLimit><Theme>Maimai</Theme><StartMap>60000000</StartMap>\
<EndMap>0</EndMap><MaxRoomCount>1</MaxRoomCount><MaxCrossCount>0</MaxCrossCount><MaxFloorCount>0</MaxFloorCount>\
<SpawnFile>x.xml</SpawnFile></Dungeon>\
<Dungeon><ID>4</ID><TimeLimit>100</TimeLimit><Theme>Normal</Theme><StartMap>60000000</StartMap>\
<EndMap>69000000</EndMap><MaxRoomCount>1</MaxRoomCount><MaxCrossCount>0</MaxCrossCount><MaxFloorCount>0</MaxFloorCount>\
<SpawnFile>x.xml</SpawnFile></Dungeon>\
<Dungeon><ID>104</ID><TimeLimit>3600</TimeLimit><Theme>Normal</Theme><StartMap>60000000</StartMap>\
<EndMap>61000000</EndMap><MaxRoomCount>0</MaxRoomCount><MaxCrossCount>0</MaxCrossCount><MaxFloorCount>1</MaxFloorCount>\
<SpawnFile>x.xml</SpawnFile></Dungeon>\
</Dungeons>";

fn db() -> DungeonDb {
    parse_dungeons(MAPS, TEMPLATES)
}

fn data() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut gd = lumeris_map_core::testkit::fixture();
        for (id, size) in [
            (START, 50u16),
            (END, 180),
            (ROOM, 90),
            (CROSS, 100),
            (FLOOR, 80),
            (LOST, 20),
        ] {
            let info = MapInfo {
                id,
                name: format!("m{id}"),
                width: size,
                height: size,
                walkable: vec![2; usize::from(size) * usize::from(size)].into(),
                ..Default::default()
            };
            gd.maps.maps.insert(id, info);
        }
        gd.dungeons = db();
        install(gd);
    });
}

thread_local! {
    static CREATED: Cell<u32> = const { Cell::new(u32::MAX) };
}
const E_CREATE: u32 = 30001;
const E_WARP: u32 = 30002;
const E_CREATE_2: u32 = 30003;
const E_CREATE_3: u32 = 30004;
const EXIT: (u32, u8, u8) = (FIXTURE_MAP, 10, 20);

fn s_create(ctx: &mut ScriptCtx, template: u32) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let id = ctx.create_dungeon(template, EXIT.0, EXIT.1, EXIT.2)?;
        CREATED.set(id);
        Ok(())
    })
}

fn s_create_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    s_create(ctx, 1)
}

fn s_create_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    s_create(ctx, 2)
}

fn s_create_3(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    s_create(ctx, 3)
}

fn s_warp(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp_to_dungeon().await })
}

static EVENTS: [EventDef; 4] = [
    event_def(E_CREATE, "create", EventKind::Npc, s_create_1),
    event_def(E_WARP, "warp", EventKind::Npc, s_warp),
    event_def(E_CREATE_2, "create2", EventKind::Npc, s_create_2),
    event_def(E_CREATE_3, "create3", EventKind::Npc, s_create_3),
];

fn tw() -> TestWorld {
    data();
    let mut t = TestWorld::new();
    t.w.script.registry = Registry::build(&[&EVENTS]);
    lumeris_map_core::world::instance::load_maps(&mut t.w, &[START, END, ROOM, CROSS, FLOOR]);
    t
}

fn add(t: &mut TestWorld) -> (SessionId, ActorKey) {
    let (sid, k) = t.add_pc(FIXTURE_MAP, 100, 100);
    t.w.pc_mut(k).expect("pc").hp = 100;
    t.sent(sid);
    (sid, k)
}

fn run(t: &mut TestWorld, sid: SessionId, ev: u32) -> Vec<Vec<u8>> {
    t.step(|w| script::event_activate(w, sid, ev));
    t.sent(sid)
}

fn create(t: &mut TestWorld, sid: SessionId, ev: u32) -> u32 {
    CREATED.set(u32::MAX);
    run(t, sid, ev);
    CREATED.get()
}

fn cell(t: &TestWorld, k: ActorKey) -> (u32, u8, u8) {
    let p = t.w.pc(k).expect("pc");
    let info = t.w.maps[&p.map_id].info;
    (
        p.map_id,
        pos_x16to8(p.x, info.width),
        pos_y16to8(p.y, info.height),
    )
}

fn dungeon(t: &TestWorld, id: u32) -> &dg::Dungeon {
    &t.w.content.dungeon.dungeons[&id]
}

/// Every link is two-way through facing gates, pieces sit on distinct grid cells next to the piece they link to, the
/// counts are used up and the start piece links one piece only.
fn check_layout(pieces: &[Piece], end: Option<usize>, total: usize) {
    assert_eq!(pieces.len(), total);
    assert_eq!(pieces[0].def, START);
    assert_eq!(end.map(|e| pieces[e].kind), Some(DungeonMapType::End));
    let mut cells = std::collections::HashSet::new();
    for (i, p) in pieces.iter().enumerate() {
        assert!(p.x < 20 && p.y < 20 && [0, 2, 4, 6].contains(&p.dir));
        assert!(cells.insert((p.x, p.y)), "two pieces on one cell");
        for g in p.gates.iter().filter(|g| g.link.is_some()) {
            let j = g.link.expect("link");
            assert_eq!(pieces[i].cell(g.kind), Some((pieces[j].x, pieces[j].y)));
            let back = pieces[j].gate(g.kind.opposite()).expect("facing gate");
            assert_eq!(back.link, Some(i));
            assert_ne!(back.dir, g.dir);
        }
    }
    assert_eq!(
        pieces[0].gates.iter().filter(|g| g.link.is_some()).count(),
        1
    );
    assert!(pieces.iter().skip(1).all(|p| {
        p.gates
            .iter()
            .any(|g| g.link.is_some() && g.dir == GateDir::Out)
    }));
}

#[test]
fn layout_is_connected() {
    let db = db();
    let def = db.templates.get(&1).expect("template");
    for seed in 0..200u64 {
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        let l = dg::layout(def, &db, &mut |a, b| rng.random_range(a..=b.max(a))).expect("layout");
        check_layout(&l.pieces, l.end, 1 + 3 + 2 + 2 + 1);
    }
    // an unknown end piece fails without a layout
    let mut rng = rand::rngs::StdRng::seed_from_u64(1);
    assert!(
        dg::layout(db.templates.get(&4).expect("t4"), &db, &mut |a, b| rng
            .random_range(a..=b.max(a)))
        .is_none()
    );
}

#[test]
fn rotate_turns_gates_and_keeps_only_directions() {
    let db = db();
    let mut rng = rand::rngs::StdRng::seed_from_u64(3);
    let def = db.templates.get(&2).expect("template");
    let l = dg::layout(def, &db, &mut |a, b| rng.random_range(a..=b.max(a))).expect("layout");
    // the end piece is turned at least once: its exit and central gates are gone, the four directions stay
    let end = &l.pieces[l.end.expect("end")];
    assert!(end.gate(GateType::Exit).is_none() && end.gate(GateType::Central).is_none());
    assert_eq!(end.gates.len(), 4);
    let mut p = l.pieces[0].clone();
    let before: Vec<_> = p.gates.iter().map(|g| (g.kind, g.x, g.y)).collect();
    assert_eq!(p.dir, 4);
    p.rotate();
    assert_eq!(p.dir, 6);
    let after: Vec<_> = p.gates.iter().map(|g| (g.kind, g.x, g.y)).collect();
    assert_eq!(
        after,
        [
            (GateType::West, 25, 8),
            (GateType::North, 41, 24),
            (GateType::East, 25, 40),
            (GateType::South, 9, 24)
        ]
    );
    assert_eq!(before.len(), 7);
}

#[test]
fn gate_builtins_registered() {
    let r = Registry::build(&[]);
    for id in 12001501..=12001505 {
        assert!(r.get(id).is_some_and(|d| d.kind == EventKind::Builtin));
    }
    assert_eq!(pk::npc_show(12001569), hex("05 DF 00 B7 21 21"));
}

#[test]
fn create_warp_walk_and_exit() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let id = create(&mut t, sid, E_CREATE);
    assert!(id != 0 && id != u32::MAX, "id {id}");
    assert_eq!(t.w.pc(k).expect("pc").dungeon_id, id);
    let d = dungeon(&t, id).clone();
    check_layout(&d.pieces, d.end, 9);
    for p in &d.pieces {
        assert!(dg::is_dungeon(&t.w, p.map_id) && t.w.maps.contains_key(&p.map_id));
        assert_eq!(p.map_id / 1000 * 1000, p.def);
    }
    assert!(d.timer.is_some_and(|x| t.w.task_active(x)));
    assert_eq!(t.step(|w| dg::possible_dungeons(w, k)), [id]);

    // the creator hears about it in a system message
    let sent = run(&mut t, sid, E_CREATE_2);
    assert!(
        sent.iter()
            .any(|p| op(p) == 0x03E9 && p.windows(21).any(|w| w == b"'s dungeon is created"))
    );
    let second = CREATED.get();
    assert_eq!(t.w.pc(k).expect("pc").dungeon_id, second);

    // warp: the PC stands on the newest dungeon's entrance; the change-map packet carries the piece's turn and cell
    let start = dungeon(&t, second).pieces[0].clone();
    run(&mut t, sid, E_WARP);
    assert_eq!(cell(&t, k), (start.map_id, 25, 24));
    let cm = lumeris_map_core::pc::info::change_map_packet(&t.w, sid).expect("packet");
    assert_eq!(cm[9..12], [start.dir, start.x, start.y]);

    // enter-map packets of the start piece, byte for byte
    t.step(|w| dg::send_dungeon_event(w, k));
    let sent = t.sent(sid);
    let mut want = Vec::new();
    for g in &start.gates {
        let (x, y) = (u32::from(g.x), u32::from(g.y));
        if g.npc_id != 0 {
            want.push(pk::npc_show(g.npc_id));
        }
        match (g.kind, g.link) {
            (GateType::Entrance, None) => {
                want.push(pk::npc_set_event_area(12001505, x, y, x, y, 9003))
            }
            (kind, Some(_)) => {
                let ev = match kind {
                    GateType::North => 12001501,
                    GateType::East => 12001502,
                    GateType::South => 12001503,
                    _ => 12001504,
                };
                want.push(pk::npc_set_event_area(ev, x, y, x, y, 9002));
                if g.npc_id != 0 {
                    want.push(lumeris_map_core::packets::world::actor::chat_motion(
                        g.npc_id, 621, 0,
                    ));
                }
            }
            _ => {}
        }
    }
    assert_eq!(sent, want);
    // the entrance area: event 12001505, (25, 24) - (25, 24), effect 9003
    assert!(sent.contains(&hex(
        "0C 80 00 B7 20 E1 00 00 00 19 00 00 00 18 00 00 00 19 00 00 00 18 00 00 23 2B 00"
    )));

    // the start piece's one linked gate leads to the facing gate of the next piece
    let g = start
        .gates
        .iter()
        .find(|g| g.link.is_some())
        .copied()
        .expect("linked gate");
    let next = dungeon(&t, second).pieces[g.link.expect("link")].clone();
    let ev = match g.kind {
        GateType::North => 12001501,
        GateType::East => 12001502,
        GateType::South => 12001503,
        _ => 12001504,
    };
    run(&mut t, sid, ev);
    let back = next.gate(g.kind.opposite()).expect("facing gate");
    assert_eq!(cell(&t, k), (next.map_id, back.x, back.y));
    // a gate with no link does nothing
    let none = next
        .gates
        .iter()
        .find(|x| x.link.is_none() && x.kind.is_direction())
        .map(|x| x.kind);
    if let Some(kind) = none {
        let ev = 12001501
            + [
                GateType::North,
                GateType::East,
                GateType::South,
                GateType::West,
            ]
            .iter()
            .position(|&x| x == kind)
            .expect("dir") as u32;
        run(&mut t, sid, ev);
        assert_eq!(t.w.pc(k).expect("pc").map_id, next.map_id);
    }

    // the exit leaves for the exit cell of the instance
    run(&mut t, sid, 12001505);
    assert_eq!(cell(&t, k), EXIT);
    // outside a dungeon the gate events do nothing
    run(&mut t, sid, 12001501);
    run(&mut t, sid, 12001505);
    assert_eq!(cell(&t, k), EXIT);
}

#[test]
fn party_choice_and_member_dungeons() {
    let mut t = tw();
    let (sa, a) = add(&mut t);
    let (sb, b) = add(&mut t);
    let ida = create(&mut t, sa, E_CREATE_2);
    let idb = create(&mut t, sb, E_CREATE_2);
    let mut party = Party {
        id: PartyId(7),
        leader: CharId(0),
        ..Party::default()
    };
    for k in [a, b] {
        let p = t.w.pc_mut(k).expect("pc");
        p.party_id = Some(PartyId(7));
        party.new_member(MemberRef {
            char_id: p.char_id,
            ..MemberRef::default()
        });
    }
    t.w.social.parties.insert(PartyId(7), party);
    assert_eq!(t.step(|w| dg::possible_dungeons(w, a)), [ida, idb]);
    // two dungeons: the player picks one by creator name
    let sent = run(&mut t, sa, E_WARP);
    assert_eq!(op(sent.last().expect("select")), 0x05F6);
    let name_b = t.w.pc(b).expect("pc").name.clone();
    assert!(
        sent.last()
            .expect("select")
            .windows(name_b.len() + 8)
            .any(|w| w == format!("{name_b} Dungeon").as_bytes())
    );
    t.step(|w| {
        reply::on_npc_select(w, sa, &mut Packet::from_data(vec![0x05, 0xF7, 2])).expect("reply")
    });
    assert_eq!(
        t.w.pc(a).expect("pc").map_id,
        dungeon(&t, idb).pieces[0].map_id
    );
}

#[tokio::test(start_paused = true)]
async fn boss_down_then_collapse() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    let id = create(&mut t, sid, E_CREATE);
    let d = dungeon(&t, id).clone();
    let end = d.pieces[d.end.expect("end")].clone();
    // stand on the end piece, then the last mob goes
    let (w8, h8) = (
        t.w.maps[&end.map_id].info.width,
        t.w.maps[&end.map_id].info.height,
    );
    t.step(|w| {
        lumeris_map_core::world::map_change::send_actor_to_map(
            w,
            k,
            end.map_id,
            pos_x8to16(10, w8),
            pos_y8to16(10, h8),
            false,
        )
    });
    t.sent(sid);
    t.step(|w| dg::on_end_map_cleared(w, end.map_id));
    // the end piece has turned, so its exit gate is gone: the exit opens in the middle of the map (90, 90)
    assert_eq!(
        t.sent(sid),
        [hex(
            "0C 80 00 B7 20 E1 00 00 00 5A 00 00 00 5A 00 00 00 5A 00 00 00 5A 00 00 23 2D 00"
        )]
    );
    assert!(dungeon(&t, id).boss_defeated);
    let timer = dungeon(&t, id).timer.expect("timer");
    // once only
    t.step(|w| dg::on_end_map_cleared(w, end.map_id));
    assert!(t.sent(sid).is_empty());
    assert_eq!(dungeon(&t, id).timer, Some(timer));
    // 30 seconds announce at 30, 20 and 15..=1 left, then the collapse moves the PC to the exit and forgets the dungeon
    t.advance(30_000).await;
    assert_eq!(t.ops(sid).iter().filter(|&&o| o == 0x03E9).count(), 17);
    assert!(t.w.content.dungeon.dungeons.contains_key(&id));
    t.advance(1_000).await;
    assert!(!t.w.content.dungeon.dungeons.contains_key(&id));
    assert!(
        d.pieces
            .iter()
            .all(|p| !t.w.maps.contains_key(&p.map_id) && !dg::is_dungeon(&t.w, p.map_id))
    );
    assert_eq!(t.w.pc(k).expect("pc").dungeon_id, 0);
    assert_eq!(cell(&t, k), EXIT);
}

#[test]
fn no_time_limit_and_failures() {
    let mut t = tw();
    let (sid, k) = add(&mut t);
    // no time limit: no countdown until something ends the dungeon
    let id = create(&mut t, sid, E_CREATE_2);
    assert!(dungeon(&t, id).timer.is_none());
    t.step(|w| dg::destroy(w, id, dg::DestroyType::QuestCancel));
    assert!(dungeon(&t, id).timer.is_some_and(|x| t.w.task_active(x)));
    let sent = t.sent(sid);
    assert!(sent.is_empty(), "the creator is not inside, so no message");
    // a piece that is not hosted: no dungeon and no instance left behind
    let maps_before = t.w.maps.len();
    assert_eq!(create(&mut t, sid, E_CREATE_3), 0);
    assert_eq!(t.w.maps.len(), maps_before);
    assert_eq!(t.w.pc(k).expect("pc").dungeon_id, id);
}

/// Daily join creates the dungeon and warps the creator to its entrance. The exit pays the daily reward once, and
/// only after a boss kill.
#[test]
fn daily_dungeon_join_and_reward() {
    use lumeris_map_core::content::daily_dungeon;
    let mut t = tw();
    let (sid, k) = add(&mut t);
    if daily_dungeon::is_lockout_window(chrono::Local::now().naive_local()) {
        return;
    }
    t.w.pc_mut(k).expect("pc").race = lumeris_db::global::PcRace::Dem;
    t.packet(sid, &hex("1F 78 02")).expect("ok");
    let id = t.w.pc(k).expect("pc").dungeon_id;
    assert_ne!(id, 0);
    let d = dungeon(&t, id).clone();
    assert_eq!(d.template, 104);
    assert_eq!(cell(&t, k), (d.pieces[0].map_id, 25, 24));
    assert!(daily_dungeon::is_daily_dungeon_map(
        &t.w,
        d.pieces[1].map_id
    ));
    assert!(!daily_dungeon::is_daily_dungeon_map(&t.w, FIXTURE_MAP));
    let gold = t.w.pc(k).expect("pc").gold();
    // straight out without the boss: no reward
    run(&mut t, sid, 12001505);
    assert_eq!(t.w.pc(k).expect("pc").gold(), gold);
    assert!(!daily_dungeon::has_cleared_today(
        t.w.pc(k).expect("pc"),
        chrono::Local::now().naive_local()
    ));
    // back in, boss down, out: the first-clear gold, once
    run(&mut t, sid, E_WARP);
    t.step(|w| dg::on_end_map_cleared(w, d.pieces[d.end.expect("end")].map_id));
    run(&mut t, sid, 12001505);
    assert_eq!(
        t.w.pc(k).expect("pc").gold(),
        gold + 2 * daily_dungeon::GOLD_REWARD
    );
    run(&mut t, sid, E_WARP);
    run(&mut t, sid, 12001505);
    assert_eq!(
        t.w.pc(k).expect("pc").gold(),
        gold + 2 * daily_dungeon::GOLD_REWARD
    );
}

/// Returning home from a daily dungeon collapses it one second later.
#[tokio::test(start_paused = true)]
async fn daily_dungeon_return_home_collapses() {
    use lumeris_map_core::content::daily_dungeon;
    let mut t = tw();
    let (sid, k) = add(&mut t);
    if daily_dungeon::is_lockout_window(chrono::Local::now().naive_local()) {
        return;
    }
    t.w.pc_mut(k).expect("pc").race = lumeris_db::global::PcRace::Dem;
    t.packet(sid, &hex("1F 78 02")).expect("ok");
    let id = t.w.pc(k).expect("pc").dungeon_id;
    assert_ne!(id, 0);
    t.w.pc_mut(k).expect("pc").hp = 0;
    t.packet(sid, &hex("0F A3")).expect("ok");
    assert!(t.w.content.dungeon.dungeons.contains_key(&id));
    t.advance(1_000).await;
    assert!(!t.w.content.dungeon.dungeons.contains_key(&id));
    assert_eq!(t.w.pc(k).expect("pc").dungeon_id, 0);
}

/// security: a PC that leaves the party is sent out of a former member's dungeon; the leaver's own dungeon starts to
/// collapse.
#[test]
fn party_leave_sends_out_of_member_dungeon() {
    let mut t = tw();
    let (sa, a) = add(&mut t);
    let (_, b) = add(&mut t);
    let ida = create(&mut t, sa, E_CREATE_2);
    let mut party = Party {
        id: PartyId(9),
        ..Party::default()
    };
    for k in [a, b] {
        let p = t.w.pc_mut(k).expect("pc");
        p.party_id = Some(PartyId(9));
        party.leader = p.char_id;
        party.new_member(MemberRef {
            char_id: p.char_id,
            ..MemberRef::default()
        });
    }
    t.w.social.parties.insert(PartyId(9), party);
    let start = dungeon(&t, ida).pieces[0].map_id;
    t.step(|w| script::event_activate(w, t_sid(w, b), E_WARP));
    assert_eq!(t.w.pc(b).expect("pc").map_id, start);
    let cb = t.w.pc(b).expect("pc").char_id;
    t.step(|w| lumeris_map_core::social::party::delete_member(w, PartyId(9), cb, 0));
    assert_eq!(cell(&t, b), EXIT);
    // the party is down to one member and is dismissed: the creator's dungeon starts to collapse
    assert!(dungeon(&t, ida).timer.is_some_and(|x| t.w.task_active(x)));
}

fn t_sid(w: &lumeris_map_core::world::World, k: ActorKey) -> SessionId {
    w.session_of(k).expect("session")
}

/// Every shipped template lays out with the shipped pieces (skipped without the game data).
#[test]
fn shipped_templates_lay_out() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("run/DB/Dungeon"))
        .find(|d| d.is_dir());
    let Some(dir) = dir else { return };
    let read = |f: &str| {
        std::fs::read_to_string(dir.join(f))
            .expect("read")
            .trim_start_matches('\u{feff}')
            .to_owned()
    };
    let db = parse_dungeons(&read("DungeonMaps.xml"), &read("Dungeons.xml"));
    assert_eq!((db.maps.len(), db.templates.len()), (34, 77));
    for def in db.templates.iter() {
        for seed in 0..20u64 {
            let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
            let l = dg::layout(def, &db, &mut |a, b| rng.random_range(a..=b.max(a)));
            let l = l.unwrap_or_else(|| panic!("template {} seed {seed}", def.id));
            assert_eq!(l.pieces[0].def, def.start_map);
            assert_eq!(l.end.is_some(), def.end_map != 0, "template {}", def.id);
        }
    }
}

/// A private dungeon is shared with the creator's party, a stranger gets a fresh copy, and a copy nobody stands in
/// is removed at the next entry.
#[test]
fn private_dungeon_is_shared_with_the_party_and_empty_copies_go() {
    let mut t = tw();
    let (_, a) = add(&mut t);
    let (_, b) = add(&mut t);
    let (_, c) = add(&mut t);
    for k in [a, b] {
        t.w.pc_mut(k).expect("pc").party_id = Some(PartyId(11));
    }
    let exit = (FIXTURE_MAP, 1, 1);
    let ida = t.step(|w| dg::private_dungeon(w, a, FIXTURE_MAP, exit)).expect("created");
    assert!(dg::is_private_dungeon(&t.w, ida));
    // someone stands inside, so the copy survives the next entries
    t.add_pc(ida, 0, 0);
    assert_eq!(t.step(|w| dg::private_dungeon(w, b, FIXTURE_MAP, exit)), Some(ida));
    let idc = t.step(|w| dg::private_dungeon(w, c, FIXTURE_MAP, exit)).expect("created");
    assert_ne!(idc, ida);
    assert_eq!(t.step(|w| dg::private_dungeon(w, a, FIXTURE_MAP, exit)), Some(ida));
    assert!(!dg::is_private_dungeon(&t.w, idc) && !t.w.maps.contains_key(&idc));
}
