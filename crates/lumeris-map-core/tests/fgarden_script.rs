//! Flying garden script API: take-off, rope, second garden, garden switch and the G shops.

use std::sync::Once;

use futures::future::BoxFuture;
use lumeris_db::actor::{Actor, ActorEvent, ActorEventType, PlayerUsingShopType};
use lumeris_db::data::install;
use lumeris_db::data::table::Dup;
use lumeris_db::econ::garden::FGarden;
use lumeris_db::econ::shop::VShopCategory;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;
use lumeris_db::map::MapInfo;
use lumeris_map_core::config::cfg;
use lumeris_map_core::housing;
use lumeris_map_core::packets::quest as Q;
use lumeris_map_core::script::registry::{DynamicEvent, EventKind, Registry, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};
use lumeris_map_core::world::actors::{insert_actor, register_actor};
use lumeris_map_core::world::instance::{InstanceCreator, create_map_instance, load_maps};
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::SessionId;

const GARDEN: u32 = 70_000_000;
const ROOM: u32 = 75_000_000;
const E_TAKE_OFF: u32 = 20300;
const E_SECOND: u32 = 20301;
const E_SWITCH: u32 = 20302;
const E_TITLE: u32 = 20303;
const E_GSHOP: u32 = 20304;
const E_GSHOP_ACTION: u32 = 20305;
const E_ROPE: u32 = 0xF000_0100;

fn s_take_off(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.fg_take_off(FIXTURE_MAP, 5, 6) })
}

fn s_second(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let r = ctx.create_second_garden()?;
        ctx.say(131, &r.to_string())
    })
}

fn s_switch(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.switch_active_garden(2) })
}

fn s_title(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let me = ctx.pc();
        let rope = ctx.rope_actor(me)?;
        ctx.set_rope_title(me, "sign")?;
        ctx.say(131, &rope.is_some().to_string())
    })
}

fn s_gshop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.g_shop_open() })
}

fn s_gshop_action(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.g_shop_action_open() })
}

fn s_rope(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

static EVENTS: [EventDef; 7] = [
    event_def(E_TAKE_OFF, "Script.TakeOff", EventKind::Npc, s_take_off),
    event_def(E_SECOND, "Script.Second", EventKind::Npc, s_second),
    event_def(E_SWITCH, "Script.Switch", EventKind::Npc, s_switch),
    event_def(E_TITLE, "Script.Title", EventKind::Npc, s_title),
    event_def(E_GSHOP, "Script.GShop", EventKind::Npc, s_gshop),
    event_def(E_GSHOP_ACTION, "Script.GShopAction", EventKind::Npc, s_gshop_action),
    event_def(E_ROPE, "Script.Rope", EventKind::Npc, s_rope),
];

fn data() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut gd = lumeris_map_core::testkit::fixture();
        for id in [GARDEN, ROOM] {
            let info = MapInfo { id, width: 64, height: 64, walkable: vec![2; 64 * 64].into(), ..Default::default() };
            gd.maps.maps.insert(id, info);
        }
        let cat = VShopCategory { id: 7, name: "Cubes".into(), ..Default::default() };
        gd.econ.g_shop.categories.insert(7, cat, Dup::FirstWins);
        let cat = VShopCategory { id: 8, name: "Act".into(), ..Default::default() };
        gd.econ.g_shop_action.categories.insert(8, cat, Dup::FirstWins);
        install(gd);
    });
}

fn click(t: &mut TestWorld, sid: SessionId, id: u32) {
    t.step(|w| lumeris_map_core::script::event_activate(w, sid, id));
}

fn tw() -> TestWorld {
    data();
    let mut t = TestWorld::new();
    t.w.script.registry = Registry::build(&[&EVENTS]);
    load_maps(&mut t.w, &[GARDEN, ROOM]);
    t
}

fn add_pc(t: &mut TestWorld) -> (SessionId, ActorKey) {
    let (sid, k) = t.add_pc(FIXTURE_MAP, 1000, 1000);
    t.w.pc_mut(k).unwrap().hp = 100;
    t.step(|_| ());
    t.sent(sid);
    (sid, k)
}

/// Places `owner`'s rope on the fixture map with its event clone registered; returns (key, event id).
fn place_rope(t: &mut TestWorld, owner: ActorKey) -> (ActorKey, u32) {
    let char_id = t.w.pc(owner).unwrap().char_id;
    let ev_id = t.w.script.registry.free_id_since(E_ROPE + 1, 1000);
    let mut ev = ActorEvent::new(char_id);
    (ev.event_id, ev.event_type) = (ev_id, ActorEventType::Rope);
    let mut a = Actor::Event(Box::new(ev));
    (a.map_id, a.x, a.y) = (FIXTURE_MAP, 1200, 1200);
    let k = t.step(|w| {
        let k = insert_actor(w, a, HandlerKind::Item);
        assert!(register_actor(w, k, FIXTURE_MAP));
        k
    });
    let k = lumeris_map_core::world::actors::current_key(&t.w, k).unwrap();
    let def = t.w.script.registry.get(E_ROPE).unwrap();
    t.w.script.registry.insert_dynamic(ev_id, DynamicEvent { def, actor: k });
    (k, ev_id)
}

/// An owner with a garden and a room, the owner and a visitor on the garden, a third PC in the room, and a rope.
struct Fg {
    t: TestWorld,
    owner: (SessionId, ActorKey),
    visitor: (SessionId, ActorKey),
    roomer: (SessionId, ActorKey),
    garden: u32,
    room: u32,
    rope: (ActorKey, u32),
}

fn flying() -> Fg {
    let mut t = tw();
    let owner = add_pc(&mut t);
    let visitor = add_pc(&mut t);
    let roomer = add_pc(&mut t);
    let k = owner.1;
    t.w.pc_mut(k).unwrap().fgarden = Some(FGarden::default());
    let garden = t.step(|w| create_map_instance(w, InstanceCreator::Pc(k), GARDEN, FIXTURE_MAP, 1, 1, false, 999, false));
    let room = t.step(|w| create_map_instance(w, InstanceCreator::Pc(k), ROOM, garden, 6, 7, false, 999, false));
    let g = t.w.pc_mut(k).unwrap().fgarden.as_mut().unwrap();
    (g.map_id, g.room_map_id) = (garden, room);
    let rope = place_rope(&mut t, k);
    for (pc, map) in [(owner.1, garden), (visitor.1, garden), (roomer.1, room)] {
        t.step(|w| send_actor_to_map(w, pc, map, 20, 20, false));
        t.w.pc_mut(pc).unwrap().set_speed(200);
    }
    for s in [owner.0, visitor.0, roomer.0] {
        t.sent(s);
    }
    Fg { t, owner, visitor, roomer, garden, room, rope }
}

/// The owner's take-off moves every PC on the garden and the room to the target with the configured speed and the
/// take-off flag, stows the rope and disposes both instances.
#[test]
fn take_off_moves_everyone_and_disposes() {
    let mut f = flying();
    click(&mut f.t, f.owner.0, E_TAKE_OFF);
    let want = (FIXTURE_MAP, pos_x8to16(5, 256), pos_y8to16(6, 256));
    for (sid, k) in [f.owner, f.visitor, f.roomer] {
        let pc = f.t.w.pc(k).unwrap();
        assert_eq!((pc.map_id, pc.x, pc.y), want);
        assert_eq!(pc.speed(), cfg().speed);
        // the take-off flag goes out with the change-map packet
        let dir = (pc.dir / 45) as u8;
        let want = lumeris_map_core::packets::pc::change_map(FIXTURE_MAP, 5, 6, dir, None, true);
        assert!(f.t.sent(sid).contains(&want));
    }
    assert!(!f.t.w.maps.contains_key(&f.garden) && !f.t.w.maps.contains_key(&f.room));
    let g = f.t.w.pc(f.owner.1).unwrap().fgarden.clone().unwrap();
    assert_eq!((g.map_id, g.room_map_id), (0, 0));
    assert!(f.t.w.resolve(f.rope.0).is_none() && !f.t.w.script.registry.contains(f.rope.1));
}

/// A visitor cannot fly someone else's garden: nobody moves, the rope and instances stay.
#[test]
fn take_off_refused_for_visitor() {
    let mut f = flying();
    click(&mut f.t, f.visitor.0, E_TAKE_OFF);
    assert_eq!(f.t.w.pc(f.visitor.1).unwrap().map_id, f.garden);
    assert_eq!(f.t.w.pc(f.owner.1).unwrap().map_id, f.garden);
    assert!(f.t.w.maps.contains_key(&f.garden) && f.t.w.maps.contains_key(&f.room));
    assert!(f.t.w.resolve(f.rope.0).is_some() && f.t.w.script.registry.contains(f.rope.1));
}

/// Logout stows the rope with the instances.
#[test]
fn logout_stows_rope() {
    let mut f = flying();
    for (_, k) in [f.owner, f.visitor, f.roomer] {
        f.t.step(|w| send_actor_to_map(w, k, FIXTURE_MAP, 1000, 1000, false));
    }
    f.t.step(|w| housing::on_logout(w, f.owner.0)).unwrap();
    assert!(f.t.w.resolve(f.rope.0).is_none() && !f.t.w.script.registry.contains(f.rope.1));
    assert!(!f.t.w.maps.contains_key(&f.garden) && !f.t.w.maps.contains_key(&f.room));
}

/// The rope lookup and the sign: found for the owner, the title set; without a garden none.
#[test]
fn rope_actor_and_title() {
    let mut t = tw();
    let (sid, k) = add_pc(&mut t);
    t.w.pc_mut(k).unwrap().fgarden = Some(FGarden::default());
    let (rope, _) = place_rope(&mut t, k);
    click(&mut t, sid, E_TITLE);
    assert!(matches!(t.w.actor(rope), Ok(Actor::Event(e)) if e.title() == "sign"));
    t.sent(sid);
    // without a garden the rope is not looked up
    t.w.pc_mut(k).unwrap().fgarden = None;
    click(&mut t, sid, E_TITLE);
    assert!(t.sent(sid).iter().any(|p| p.windows(5).any(|w| w == b"false")));
}

/// A second garden needs a first one and is created once; switching stows the rope and swaps the gardens.
#[test]
fn second_garden_and_switch() {
    let mut t = tw();
    let (sid, k) = add_pc(&mut t);
    let said = |t: &mut TestWorld, s: &[u8]| t.sent(sid).iter().any(|p| p.windows(s.len()).any(|w| w == s));
    click(&mut t, sid, E_SECOND);
    assert!(said(&mut t, b"false") && t.w.pc(k).unwrap().fgarden2.is_none());
    // one garden: switching does nothing
    t.w.pc_mut(k).unwrap().fgarden = Some(FGarden { fgarden_id: 11, ..FGarden::default() });
    click(&mut t, sid, E_SWITCH);
    assert_eq!(t.w.pc(k).unwrap().active_garden_no, 1);
    click(&mut t, sid, E_SECOND);
    assert!(said(&mut t, b"true"));
    assert_eq!(t.w.pc(k).unwrap().fgarden2.as_ref().unwrap().garden_no, 2);
    click(&mut t, sid, E_SECOND);
    assert!(said(&mut t, b"false"));
    let (rope, ev) = place_rope(&mut t, k);
    click(&mut t, sid, E_SWITCH);
    let pc = t.w.pc(k).unwrap();
    assert_eq!((pc.active_garden_no, pc.fgarden.as_ref().unwrap().garden_no), (2, 2));
    assert_eq!(pc.fgarden2.as_ref().unwrap().fgarden_id, 11);
    assert!(t.w.resolve(rope).is_none() && !t.w.script.registry.contains(ev));
}

/// The G shop and the G-action shop send their category list with the gold as the point and mark the shop in use; a
/// second open while one is in use sends nothing.
#[test]
fn g_shops_open() {
    let mut t = tw();
    let (sid, k) = add_pc(&mut t);
    t.w.pc_mut(k).unwrap().set_gold(1234);
    t.sent(sid);
    click(&mut t, sid, E_GSHOP);
    let want = Q::ncshop_category(1234, 0, &["Cubes"]).unwrap();
    assert!(t.sent(sid).contains(&want));
    assert_eq!(t.w.pc(k).unwrap().using_shop_type, PlayerUsingShopType::GShop);
    click(&mut t, sid, E_GSHOP_ACTION);
    assert!(!t.sent(sid).iter().any(|p| p[..2] == [0x06, 0x2C]));
    t.w.pc_mut(k).unwrap().using_shop_type = PlayerUsingShopType::None;
    click(&mut t, sid, E_GSHOP_ACTION);
    assert!(t.sent(sid).contains(&Q::ncshop_category(1234, 0, &["Act"]).unwrap()));
    assert_eq!(t.w.pc(k).unwrap().using_shop_type, PlayerUsingShopType::GShopAction);
}
