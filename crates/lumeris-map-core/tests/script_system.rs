//! Script server commands: instances, server variables, system text, identify and the fish book and recycle windows.

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_lib::Packet;
use lumeris_map_core::SessionId;
use lumeris_map_core::packets::script as S;
use lumeris_map_core::packets::world::actor::chat_public;
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult, reply};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, hex};

const E_INST: u32 = 20301;
const E_VARS: u32 = 20302;
const E_WINDOWS: u32 = 20303;
const E_IDENTIFY: u32 = 20304;
const E_WARE_PUT: u32 = 20305;

fn s_inst(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let id = ctx.create_map_instance_basic(FIXTURE_MAP as i32, FIXTURE_MAP, 1, 2, true)?;
        ctx.pc_mut(|pc| pc.c_int["Inst"] = id)
    })
}

fn s_vars(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let n = ctx.sint("Count")?;
        ctx.set_sint("Count", n + 5)?;
        ctx.set_sstr("Name", "abc")?;
        let s = ctx.sstr("Name")?;
        ctx.set_sint("Len", s.len() as i32)?;
        ctx.save_server_svar()
    })
}

fn s_windows(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.open_fish_book()?;
        ctx.open_recycle()?;
        ctx.system_text("hi")
    })
}

fn s_identify(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.identify().await })
}

fn s_ware_put(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.send_ware_put_result(-7) })
}

static EVENTS: [EventDef; 5] = [
    event_def(E_INST, "Script.Inst", EventKind::Npc, s_inst),
    event_def(E_VARS, "Script.Vars", EventKind::Npc, s_vars),
    event_def(E_WINDOWS, "Script.Windows", EventKind::Npc, s_windows),
    event_def(E_IDENTIFY, "Script.Identify", EventKind::Npc, s_identify),
    event_def(E_WARE_PUT, "Script.WarePut", EventKind::Npc, s_ware_put),
];

fn setup() -> (TestWorld, SessionId, ActorKey) {
    let mut tw = TestWorld::new();
    tw.w.script.registry = Registry::build(&[&EVENTS]);
    let (sid, pc) = tw.add_pc(FIXTURE_MAP, 0, 0);
    tw.sent(sid);
    (tw, sid, pc)
}

fn frame(id: u32, inner: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut v = vec![S::event_start(), S::event_start_result(id), S::current_event(id)];
    v.extend(inner);
    v.push(S::event_end());
    v
}

/// The short instance form honours `auto_dispose` and uses resurrection limit 999.
#[test]
fn instance_basic_keeps_auto_dispose() {
    let (mut tw, sid, pc) = setup();
    tw.step(|w| script::event_activate(w, sid, E_INST));
    let id = tw.w.pc(pc).unwrap().c_int["Inst"] as u32;
    assert_eq!(id, FIXTURE_MAP + 1);
    let inst = tw.w.maps[&id].inst.as_ref().expect("instance");
    assert!(inst.auto_dispose);
    assert_eq!((inst.resurrection_limit, inst.exit_x, inst.exit_y), (999, 1, 2));
}

#[test]
fn server_vars_read_and_write() {
    let (mut tw, sid, _) = setup();
    tw.w.server_vars.ints.insert("Count".into(), 2);
    tw.step(|w| script::event_activate(w, sid, E_VARS));
    let v = &tw.w.server_vars;
    assert_eq!((v.ints["Count"], v.ints["Len"], v.strs["Name"].as_str()), (7, 3, "abc"));
}

/// Fish book (0x2170), recycle window (0x226B: gauge u16, points u32) and a system chat line, byte-exact.
#[test]
fn windows_and_system_text() {
    let (mut tw, sid, pc) = setup();
    tw.w.server_vars.ints.insert("Recycle_Percent".into(), 42);
    tw.w.pc_mut(pc).unwrap().c_int["PC_Recycle_P"] = 7;
    tw.step(|w| script::event_activate(w, sid, E_WINDOWS));
    let want = frame(
        E_WINDOWS,
        vec![hex("21 70"), hex("22 6B 00 2A 00 00 00 07"), chat_public(0xFFFF_FFFF, "hi")],
    );
    assert_eq!(tw.sent(sid), want);
}

/// The chosen unidentified item becomes identified and the client gets its identify packet (0x09D1).
#[test]
fn identify_marks_the_chosen_item() {
    let (mut tw, sid, pc) = setup();
    let slot = {
        let p = tw.w.pc_mut(pc).unwrap();
        let mut it = lumeris_db::data::gd().items.items.new_item(10000000, false);
        it.identified = 0;
        p.inventory.add_item(ContainerType::Body, it, &lumeris_db::data::gd().items.items).expect("add").slot
    };
    tw.step(|w| script::event_activate(w, sid, E_IDENTIFY));
    tw.sent(sid);
    tw.step(|w| reply::on_npc_select(w, sid, &mut Packet::from_data(vec![0x05, 0xF7, 1])).unwrap());
    let mut want = hex("09 D1");
    want.extend(slot.to_be_bytes());
    want.extend(1i32.to_be_bytes());
    let sent = tw.sent(sid);
    assert!(sent.contains(&want), "{sent:02X?}");
    assert_eq!(tw.w.pc(pc).unwrap().inventory.get_item(slot).unwrap().identified, 1);
}

/// Without unidentified items only the no-need line is sent.
#[test]
fn identify_without_items() {
    let (mut tw, sid, _) = setup();
    tw.step(|w| script::event_activate(w, sid, E_IDENTIFY));
    let want = frame(E_IDENTIFY, vec![chat_public(0xFFFF_FFFF, "There is no need to identify the items")]);
    assert_eq!(tw.sent(sid), want);
}

/// The warehouse put result (0x09FD) carries the code as an i32, byte-exact.
#[test]
fn ware_put_result_sends_the_code() {
    let (mut tw, sid, _) = setup();
    tw.step(|w| script::event_activate(w, sid, E_WARE_PUT));
    assert_eq!(tw.sent(sid), frame(E_WARE_PUT, vec![hex("09 FD FF FF FF F9")]));
}
