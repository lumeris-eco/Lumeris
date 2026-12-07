//! Script host: event start, dialog replies, timers and skill scripts.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Once};
use std::time::Duration;

use futures::future::BoxFuture;
use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::data::{Dup, GameData, install};
use lumeris_db::ids::{ActorId, ActorKey, CharId};
use lumeris_db::model::Account;
use lumeris_db::npc::Npc;
use lumeris_db::quest::{QUEST_STATUS_OPEN, Quest, QuestInfo};
use lumeris_lib::Packet;
use lumeris_lib::outbound::Outbound;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::packets::script as P;
use lumeris_map_core::script::pending::Pending;
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::timers::TimerTask;
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptError, ScriptResult, reply, runner};
use lumeris_map_core::sched::MapTask;
use lumeris_map_core::server::{Server, StepKind, finish_step};
use lumeris_map_core::session::Session;
use lumeris_map_core::world::{ActorRuntime, HandlerKind, MapActor, World};
use lumeris_map_core::SessionId;
use tokio::sync::{Notify, mpsc};

const NPC: u32 = 11000001;
const NPC_DEST: u32 = 11000002;
const QUEST: u32 = 500;

fn data() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut gd = GameData::default();
        for (id, name) in [(NPC, "Guide"), (NPC_DEST, "Dest")] {
            gd.npcs.0.insert(id, Npc { id, name: name.into(), ..Npc::default() }, Dup::FirstWins);
        }
        let q = QuestInfo { id: QUEST, npc_source: NPC, npc_destination: NPC_DEST, ..QuestInfo::default() };
        gd.quests.0.insert(QUEST, q, Dup::FirstWins);
        install(gd);
    });
}

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(s: impl Into<String>) {
    LOG.with(|l| l.borrow_mut().push(s.into()));
}

fn take_log() -> Vec<String> {
    LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

struct Tw {
    w: World,
    rx: HashMap<SessionId, mpsc::Receiver<Vec<u8>>>,
}

impl Tw {
    fn new() -> Self {
        data();
        let mut w = World::new();
        w.script.registry = Registry::build(&[&EVENTS]);
        Self { w, rx: HashMap::new() }
    }

    fn add_pc(&mut self, gm: u8) -> (SessionId, ActorKey) {
        let n = self.w.next_session;
        self.w.next_session += 1;
        let sid = SessionId(n);
        let kick = Arc::new(Notify::new());
        let (out, rx) = Outbound::channel(8192, kick.clone());
        let mut s = Session::new(out, kick, None);
        let key = ActorKey { id: ActorId(0x10 + n as u32), generation: self.w.next_gen };
        self.w.next_gen += 1;
        let mut pc = ActorPc::new();
        pc.base.actor_id = key.id;
        pc.base.name = format!("P{n}");
        pc.char_id = CharId(n as u32);
        pc.online = true;
        let actor = MapActor { actor: Actor::Pc(Box::new(pc)), rt: ActorRuntime::new(key, HandlerKind::Pc(Some(sid))) };
        self.w.actors.insert(key.generation, actor);
        s.account = Some(Account { gm_level: gm, ..Account::default() });
        s.pc = Some(key);
        self.w.sessions.insert(sid, s);
        self.rx.insert(sid, rx);
        (sid, key)
    }

    fn step(&mut self, f: impl FnOnce(&mut World)) {
        f(&mut self.w);
        finish_step(&mut self.w);
    }

    fn sent(&mut self, sid: SessionId) -> Vec<Vec<u8>> {
        let rx = self.rx.get_mut(&sid).expect("session");
        std::iter::from_fn(|| rx.try_recv().ok()).collect()
    }
}

fn ids(pkts: &[Vec<u8>]) -> Vec<u16> {
    pkts.iter().map(|p| u16::from_be_bytes([p[0], p[1]])).collect()
}

fn select_reply(w: &mut World, sid: SessionId, r: u8) {
    reply::on_npc_select(w, sid, &mut Packet::from_data(vec![0x05, 0xF7, r])).unwrap();
}

// ---- scripts --------------------------------------------------------------------------------------------------

const E_SELECT: u32 = 20001;
const E_A: u32 = 20002;
const E_B: u32 = 20003;
const E_ERR: u32 = NPC_DEST;
const E_PANIC: u32 = 20005;
const E_SHOP: u32 = 20006;
const E_NESTED: u32 = 20007;
const E_TIMER: u32 = 20008;
const E_ATOMIC: u32 = 20009;
const E_ITEM: u32 = 20010;
const E_MAP: u32 = 20011;
const E_DUP: u32 = 20012;

struct DropFlag;
impl Drop for DropFlag {
    fn drop(&mut self) {
        log("dropped");
    }
}

fn s_select(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let _guard = DropFlag;
        ctx.say(131, "Hi")?;
        let r = ctx.select("Q", "", &["A", "B"]).await?;
        ctx.say(131, &format!("r{r}"))?;
        std::mem::forget(_guard);
        Ok(())
    })
}

fn s_a(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "a1")?;
        ctx.start_event(E_B)?;
        ctx.say(131, "a2")?;
        // detached: a wait fails without sending anything
        let r = ctx.select("x", "", &["y"]).await;
        log(format!("a-select {r:?}"));
        Ok(())
    })
}

fn s_b(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "b1")?;
        ctx.select("B", "", &["1"]).await?;
        Ok(())
    })
}

fn s_err(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Err(ScriptError::Msg("boom".into())) })
}

fn s_panic(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { panic!("kaboom") })
}

fn s_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let r = ctx.wait_reply(Some(vec![0x06, 0x01]), Pending::Shop, Some(Duration::from_secs(30))).await?;
        ctx.say(131, if r.is_none() { "timeout" } else { "closed" })
    })
}

fn s_nested(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let inner = ctx.with(|_, _| runner::with_lent_world(|_| ()))?;
        log(format!("{inner:?}"));
        Ok(())
    })
}

fn s_timer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let key = ctx.add_timer("T", 1000, 500, true, true, true, timer_cb)?;
        ctx.activate_timer(&key)?;
        log(key);
        Ok(())
    })
}

fn timer_cb(ctx: &mut ScriptCtx, key: String) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, &key)?;
        ctx.select("t", "", &["ok"]).await?;
        Ok(())
    })
}

static ATOMIC: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

fn s_atomic(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.with(|_, _| ATOMIC.lock().unwrap().push("a1"))?;
        ctx.with(|_, _| ATOMIC.lock().unwrap().push("a2"))?;
        Ok(())
    })
}

fn s_log(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        log(format!("onevent {}", ctx.event_id));
        Ok(())
    })
}

fn s_dup2(_ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { Ok(()) })
}

fn q_update<'a>(ctx: &'a mut ScriptCtx, q: &'a Quest) -> BoxFuture<'a, ScriptResult> {
    Box::pin(async move {
        log(format!("update {} {:?}", ctx.event_id, q.current_count));
        Ok(())
    })
}

static EVENTS: [EventDef; 15] = [
    event_def(0, "Script.Zero", EventKind::Npc, s_dup2),
    event_def(E_SELECT, "Script.Select", EventKind::Npc, s_select),
    event_def(E_A, "Script.A", EventKind::Npc, s_a),
    event_def(E_B, "Script.B", EventKind::Npc, s_b),
    event_def(E_ERR, "Script.Err", EventKind::Npc, s_err),
    event_def(E_PANIC, "Script.Panic", EventKind::Npc, s_panic),
    event_def(E_SHOP, "Script.Shop", EventKind::Npc, s_shop),
    event_def(E_NESTED, "Script.Nested", EventKind::Npc, s_nested),
    event_def(E_TIMER, "Script.Timer", EventKind::Npc, s_timer),
    event_def(E_ATOMIC, "Script.Atomic", EventKind::Npc, s_atomic),
    event_def(E_ITEM, "Script.ItemEv", EventKind::Item, s_log),
    event_def(E_MAP, "Script.MapEv", EventKind::Npc, s_log),
    EventDef { on_quest_update: Some(q_update), ..event_def(NPC, "Script.Guide", EventKind::Npc, s_log) },
    event_def(E_DUP, "Script.First", EventKind::Npc, s_log),
    event_def(E_DUP, "Script.Second", EventKind::Npc, s_dup2),
];

// ---- behaviour vectors -----------------------------------------------------------------------------------------

#[test]
fn percent_transform() {
    assert_eq!(script::percent_transform("a%b%c"), "a$Pab$Pabc");
    let m = script::percent_transform("EXP gain increased by 50% for 60 minutes!");
    assert_eq!(m, "EXP gain increased by 50$PEXP gain increased by 50 for 60 minutes!");
    let chunks = script::message_chunks(&m);
    assert_eq!(chunks.iter().map(|c| c.encode_utf16().count()).collect::<Vec<_>>(), [50, 16]);
}

#[test]
fn chunking() {
    let m = format!("{}${}", "x".repeat(49), "y");
    assert_eq!(m.encode_utf16().count(), 51);
    let chunks = script::message_chunks(&m);
    assert_eq!(chunks.iter().map(|c| c.len()).collect::<Vec<_>>(), [49, 2]);
}

#[test]
fn say_split() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    tw.step(|w| script::say(w, sid, NPC, 131, "A;;B;", "N"));
    let p = tw.sent(sid);
    assert_eq!(p, [P::message_start(), P::npc_message(NPC, "A", 131, "N"), P::npc_message(NPC, "B", 131, "N"), P::message_end()]);
    tw.step(|w| script::say(w, sid, NPC, 131, "", "N"));
    assert_eq!(tw.sent(sid), [P::message_start(), P::message_end()]);
}

#[test]
fn unknown_event() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    tw.step(|w| script::event_activate(w, sid, 99999));
    let msg = "This feature is not yet implemented. Please wait for the next update.";
    let mut want = vec![P::event_start(), P::event_start_result(99999), P::current_event(99999), P::message_start()];
    want.extend(script::message_chunks(msg).iter().map(|c| P::npc_message(99999, c, 131, "")));
    want.extend([P::message_end(), P::event_end()]);
    assert_eq!(want.len(), 7 + 1);
    assert_eq!(tw.sent(sid), want);
    assert!(!script::script_busy(&tw.w, sid));
}

#[test]
fn cancel_by_drop() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    take_log();
    tw.step(|w| script::event_activate(w, sid, E_SELECT));
    assert_eq!(ids(&tw.sent(sid)), [0x05DC, 0x05E7, 0x05E4, 0x03F7, 0x03F9, 0x03FA, 0x05F6]);
    tw.step(|w| {
        script::on_logout(w, sid).unwrap();
        let s = &w.sessions[&sid].script;
        assert!(s.running.is_none() && s.pending.is_none() && s.dialog.is_none() && s.current_event.is_none());
        // dropped in the same step
        assert_eq!(take_log(), ["dropped"]);
    });
    assert!(tw.sent(sid).is_empty(), "no SELECT_RESULT or EVENT_END after a drop");
    assert!(tw.w.script.homes.is_empty());
}

#[test]
fn start_event() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    take_log();
    tw.step(|w| script::event_activate(w, sid, E_A));
    let p = tw.sent(sid);
    let say = |t: &str| vec![P::message_start(), P::npc_message(E_A, t, 131, ""), P::message_end()];
    let mut want = vec![P::event_start(), P::event_start_result(E_A), P::current_event(E_A)];
    want.extend(say("a1"));
    want.push(P::current_event(E_B));
    want.extend(say("a2"));
    want.push(P::event_end());
    want.extend([P::event_start(), P::event_start_result(E_B), P::current_event(E_B)]);
    want.extend([P::message_start(), P::npc_message(E_B, "b1", 131, ""), P::message_end()]);
    want.push(P::npc_select("B", "", &["1"], false).unwrap());
    assert_eq!(p, want);
    assert_eq!(take_log(), ["a-select Err(Msg(\"no dialog\"))"]);
    // A ended after B started and did not clear B's state
    let s = &tw.w.sessions[&sid].script;
    assert_eq!(s.current_event, Some(E_B));
    assert!(script::script_busy(&tw.w, sid));
    assert!(matches!(s.pending, Some(Pending::Select(_))));
}

#[test]
fn transport_source() {
    let mut tw = Tw::new();
    let (sid, pc) = tw.add_pc(0);
    tw.w.pc_mut(pc).unwrap().quest = Some(Quest { id: QUEST, status: QUEST_STATUS_OPEN, ..Quest::default() });
    take_log();
    tw.step(|w| script::event_activate(w, sid, NPC));
    assert_eq!(tw.w.pc(pc).unwrap().quest.as_ref().unwrap().current_count, [1, 0, 0]);
    assert_eq!(take_log(), [format!("update {NPC} [1, 0, 0]")]);
    let p = tw.sent(sid);
    // the empty transport_source text still sends msg-start + msg-end
    assert_eq!(p[3..5], [P::message_start(), P::message_end()]);
    assert!(p.contains(&P::npc_message(NPC, "Got courier luggage.", 131, " ")));
    assert!(p.contains(&P::play_sound(2030, 0, 100, 50, false)));
    assert_eq!(p.last(), Some(&P::event_end()));
    // second click: neither source branch matches, the destination does not match: `on_event` runs
    tw.step(|w| script::event_activate(w, sid, NPC));
    assert_eq!(take_log(), [format!("onevent {NPC}")]);
}

// ---- host acceptance ------------------------------------------------------------------------------------------

#[test]
fn select_round_trip_and_resume_before_next_packet() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    tw.step(|w| script::event_activate(w, sid, E_SELECT));
    tw.sent(sid);
    // a reply for another slot kind is ignored
    tw.step(|w| {
        reply::on_npc_input_box(w, sid, &mut Packet::from_data(vec![0x05, 0xF5, 1, 0x41])).unwrap();
    });
    assert!(tw.sent(sid).is_empty());
    tw.step(|w| select_reply(w, sid, 2));
    tw.step(|w| w.send(sid, vec![0xEE, 0xEE]));
    let p = tw.sent(sid);
    assert_eq!(p[0], P::select_result());
    assert_eq!(p[2], P::npc_message(E_SELECT, "r2", 131, ""));
    assert_eq!(p[4], P::event_end());
    assert_eq!(p[5], vec![0xEE, 0xEE]);
    assert!(!script::script_busy(&tw.w, sid));
    // a reply with no slot is ignored
    tw.step(|w| select_reply(w, sid, 1));
    assert!(tw.sent(sid).is_empty());
}

#[test]
fn abort_mid_dialog_drops_in_same_step() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    take_log();
    tw.step(|w| script::event_activate(w, sid, E_SELECT));
    tw.step(|w| {
        script::abort_script(w, sid);
        assert_eq!(take_log(), ["dropped"]);
        assert!(w.sessions[&sid].script.pending.is_none());
    });
    // a new event replaces the old run the same way: the old run is dropped
    tw.step(|w| script::event_activate(w, sid, E_SELECT));
    tw.step(|w| script::event_activate(w, sid, E_SELECT));
    assert_eq!(take_log(), ["dropped"]);
    assert_eq!(tw.w.script.homes.len(), 1);
}

#[test]
fn atomic_segment() {
    data();
    let mut w = World::new();
    w.script.registry = Registry::build(&[&EVENTS]);
    let mut tw = Tw { w, rx: HashMap::new() };
    let (sid, _) = tw.add_pc(0);
    let srv = Server::new(tw.w, None);
    let other = {
        let srv = srv.clone();
        std::thread::spawn(move || {
            for _ in 0..500 {
                srv.step(StepKind::Console, |_| ATOMIC.lock().unwrap().push("x"));
            }
        })
    };
    for _ in 0..200 {
        srv.step(StepKind::Packet(0x05E6), |w| script::event_activate(w, sid, E_ATOMIC));
    }
    other.join().unwrap();
    let log = ATOMIC.lock().unwrap();
    assert_eq!(log.iter().filter(|s| **s == "a1").count(), 200);
    for (i, s) in log.iter().enumerate() {
        if *s == "a1" {
            assert_eq!(log[i + 1], "a2", "another step landed between two `with` calls");
        }
    }
}

#[tokio::test(start_paused = true)]
async fn open_shop_buy_style_timeout() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    tw.step(|w| script::event_activate(w, sid, E_SHOP));
    assert_eq!(tw.sent(sid).last(), Some(&vec![0x06, 0x01]));
    tokio::time::advance(Duration::from_millis(29_999)).await;
    tokio::task::yield_now().await;
    tw.step(|_| {});
    assert!(tw.sent(sid).is_empty());
    tokio::time::advance(Duration::from_millis(1)).await;
    tokio::task::yield_now().await;
    tw.step(|_| {});
    let p = tw.sent(sid);
    assert_eq!(p[1], P::npc_message(E_SHOP, "timeout", 131, ""));
    assert_eq!(p.last(), Some(&P::event_end()));
}

#[tokio::test(start_paused = true)]
async fn shop_close_before_timeout() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    tw.step(|w| script::event_activate(w, sid, E_SHOP));
    tw.sent(sid);
    tw.step(|w| {
        script::pending::resolve_pending(w, sid, |p| match p {
            Pending::Shop(tx) => {
                let _ = tx.send(());
                Ok(())
            }
            o => Err(o),
        });
    });
    assert_eq!(tw.sent(sid)[1], P::npc_message(E_SHOP, "closed", 131, ""));
}

#[test]
fn nested_with_is_an_error() {
    let mut tw = Tw::new();
    let (sid, pc) = tw.add_pc(0);
    take_log();
    tw.step(|w| script::event_activate(w, sid, E_NESTED));
    assert_eq!(take_log(), ["Err(Msg(\"nested with\"))"]);
    let mut ctx = ScriptCtx::new(1, pc, Some(sid), lumeris_map_core::RunId(99), Vec::new());
    assert!(matches!(ctx.with(|_, _| ()), Err(ScriptError::Msg(_))));
}

#[test]
fn script_error_path() {
    let mut tw = Tw::new();
    let (gm, _) = tw.add_pc(3);
    let (user, _) = tw.add_pc(0);
    tw.step(|w| script::event_activate(w, gm, E_ERR));
    let p = tw.sent(gm);
    assert_eq!(
        p[3..],
        [
            P::message_start(),
            P::npc_message(E_ERR, "Script Error(Dest(11000002)):boom", 131, "System Error"),
            P::message_end(),
            P::event_end()
        ]
    );
    tw.step(|w| script::event_activate(w, user, E_PANIC));
    assert_eq!(tw.sent(user), [P::event_start(), P::event_start_result(E_PANIC), P::current_event(E_PANIC), P::event_end()]);
    tw.step(|w| script::event_activate(w, gm, E_PANIC));
    let p = tw.sent(gm);
    assert_eq!(p[4], P::npc_message(E_PANIC, "Script Error(Script.Panic):kaboom", 131, "System Error"));
    assert!(!script::script_busy(&tw.w, gm));
}

#[test]
fn registry_load_rules() {
    data();
    let r = Registry::build(&[&EVENTS]);
    assert!(!r.contains(0));
    assert_eq!(r.get(E_DUP).map(|d| d.name), Some("Script.First"));
    assert!(matches!(r.get(0xF100_0000).map(|d| d.kind), Some(EventKind::Portal { map: 32003001, x: 20, y: 81 })));
    assert!(r.contains(0xF100_0001));
    static OVERRIDE: [EventDef; 1] = [event_def(0xF100_0000, "Script.Mine", EventKind::Npc, s_dup2)];
    assert_eq!(Registry::build(&[&OVERRIDE]).get(0xF100_0000).map(|d| d.name), Some("Script.Mine"));
    assert_eq!(r.free_id_since(E_A, 3), E_B + 1);
    assert_eq!(r.free_id_since(E_SELECT, 3), u32::MAX);
    assert_eq!(r.free_id_since(0xF000_0100, 1000), 0xF000_0100);
}

#[test]
fn map_loaded_events() {
    let mut tw = Tw::new();
    let (sid, pc) = tw.add_pc(0);
    take_log();
    {
        let p = tw.w.pc_mut(pc).unwrap();
        p.base.t_int["NextMapEvent"] = E_SELECT as i32;
        p.base.map_id = E_MAP;
    }
    tw.step(|w| script::on_map_loaded(w, sid).unwrap());
    // the default event replaced the NextMapEvent run before either ran
    assert_eq!(take_log(), [format!("onevent {E_MAP}")]);
    assert_eq!(tw.w.pc(pc).unwrap().base.t_int["NextMapEvent"], 0);
    tw.w.pc_mut(pc).unwrap().base.map_id = E_ITEM;
    tw.step(|w| script::on_map_loaded(w, sid).unwrap());
    assert!(take_log().is_empty(), "Item events are not map defaults");
}

fn mob_cb(ctx: &mut ScriptCtx, _mob: ActorKey, _pc: Option<ActorKey>) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say(131, "mob")?;
        log(format!("{:?}", ctx.select("x", "", &["y"]).await));
        Ok(())
    })
}

#[test]
fn mob_hook_runs_in_background_without_dialog() {
    let mut tw = Tw::new();
    let (sid, pc) = tw.add_pc(0);
    take_log();
    tw.w.actor_rt_mut(pc).unwrap().mob_hooks.dying = Some(mob_cb);
    tw.step(|w| runner::fire_mob_hook(w, pc, MobCallbackKind::Dying, Some(pc)));
    assert_eq!(take_log(), ["Err(Msg(\"no dialog\"))"]);
    assert_eq!(ids(&tw.sent(sid)), [0x03F7, 0x03F9, 0x03FA]);
    assert!(tw.w.script.background.is_empty() && !script::script_busy(&tw.w, sid));
}

#[test]
fn timer_runs_as_dialog_without_framing() {
    let mut tw = Tw::new();
    let (sid, pc) = tw.add_pc(0);
    take_log();
    tw.step(|w| script::event_activate(w, sid, E_TIMER));
    let key = take_log().pop().unwrap();
    assert_eq!(key, "T:P1(1)");
    tw.sent(sid);
    let id = tw.w.script.timers.0[&key].task.unwrap();
    assert_eq!(tw.w.actor_rt(pc).unwrap().tasks.get(&key), Some(&id), "auto-dispose: logout stops it");
    let mut task = TimerTask { key: key.clone() };
    tw.step(|w| task.call(w, id).unwrap());
    let p = tw.sent(sid);
    assert_eq!(ids(&p), [0x03F7, 0x03F9, 0x03FA, 0x05F6]);
    // the callback is a method of the event that added it: its Say uses that event id
    assert_eq!(p[1], P::npc_message(E_TIMER, &key, 131, ""));
    // busy: the tick is skipped
    tw.step(|w| task.call(w, id).unwrap());
    assert!(tw.sent(sid).is_empty());
    tw.step(|w| select_reply(w, sid, 1));
    assert_eq!(tw.sent(sid), [P::select_result()], "no EVENT_END for a timer run");
    assert!(!script::script_busy(&tw.w, sid));
    // an offline PC's tick is skipped
    tw.w.sessions.remove(&sid);
    tw.step(|w| task.call(w, id).unwrap());
    assert!(tw.w.script.homes.is_empty());
}

#[test]
fn skill_script_busy_check() {
    let mut tw = Tw::new();
    let (sid, _) = tw.add_pc(0);
    assert!(script::skill_event::start_skill_script(&mut tw.w, sid, s_select));
    assert!(!script::skill_event::start_skill_script(&mut tw.w, sid, s_select), "-59 while busy");
    finish_step(&mut tw.w);
    // no event framing for a skill run
    assert_eq!(ids(&tw.sent(sid)), [0x03F7, 0x03F9, 0x03FA, 0x05F6]);
}
