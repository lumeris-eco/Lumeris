//! Polling runs under the lock with the world lent by move, and the framing of event runs (event start and end,
//! transport quests, error reports).

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, mpsc};
use std::task::{Context, Poll, Wake, Waker};

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::quest::{QUEST_STATUS_COMPLETED, QUEST_STATUS_OPEN, Quest, QuestInfo};
use tokio::sync::Notify;

use crate::combat::MobCallbackKind;
use crate::ids::{RunId, SessionId};
use crate::packets::script as P;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::script::registry::{EventDef, EventKind};
use crate::script::{self as host, RunHome};
use crate::world::World;

/// A stored run.
pub struct RunningScript {
    pub run: RunId,
    pub event_id: u32,
    /// The session that receives its packets; kept when `start_event` detaches it to the background.
    pub sid: Option<SessionId>,
    /// An event run (event start/end framing and the error message to GMs); false for timer, skill and
    /// mob-callback runs, whose errors are only logged.
    pub framed: bool,
    pub fut: BoxFuture<'static, ScriptResult>,
}

thread_local! {
    /// The world of the poll in progress.
    static LENT: RefCell<Option<Box<World>>> = const { RefCell::new(None) };
    /// A placeholder swapped into the caller's `&mut World` during a poll, kept per thread.
    static SPARE: RefCell<Option<Box<World>>> = const { RefCell::new(None) };
}

/// Runs `f` on the world lent to the current poll. Outside a poll, or nested, `ScriptError::Msg`.
pub fn with_lent_world<R>(f: impl FnOnce(&mut World) -> R) -> Result<R, ScriptError> {
    LENT.with(|c| match c.try_borrow_mut() {
        Ok(mut g) => match g.as_deref_mut() {
            Some(w) => Ok(f(w)),
            None => Err(ScriptError::Msg("no world lent".into())),
        },
        Err(_) => Err(ScriptError::Msg("nested with".into())),
    })
}

/// Moves the world into `LENT` for `f`. `finish_step` only has `&mut World`, so the world is swapped with a spare
/// rather than moved out of the cell; no `unsafe` either way.
fn lend<R>(w: &mut World, f: impl FnOnce() -> R) -> R {
    let mut b = SPARE.with(|s| s.borrow_mut().take()).unwrap_or_else(|| Box::new(World::new()));
    std::mem::swap(w, &mut *b);
    LENT.with(|c| *c.borrow_mut() = Some(b));
    let r = f();
    let mut b = LENT.with(|c| c.borrow_mut().take()).expect("the lent world comes back after its poll");
    std::mem::swap(w, &mut *b);
    SPARE.with(|s| *s.borrow_mut() = Some(b));
    r
}

/// A wake queues the run for the next `finish_step` and pokes the script-driver task.
struct ScriptWaker {
    run: RunId,
    tx: mpsc::Sender<RunId>,
    driver: Arc<Notify>,
}

impl Wake for ScriptWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let _ = self.tx.send(self.run);
        self.driver.notify_one();
    }
}

pub fn new_run(w: &mut World) -> RunId {
    w.script.next_run += 1;
    RunId(w.script.next_run)
}

/// Stores a run and marks it ready; it is first polled by `finish_step` (starting never polls inline).
pub fn start(w: &mut World, rs: RunningScript, home: RunHome) {
    let run = rs.run;
    match home {
        RunHome::Dialog(sid) => {
            let Some(s) = w.sessions.get_mut(&sid) else { return };
            s.script.dialog = Some(run);
            s.script.running = Some(rs);
        }
        RunHome::Background => {
            w.script.background.insert(run, rs);
        }
    }
    w.script.homes.insert(run, home);
    let _ = w.script.ready_tx.send(run);
}

/// Starts `make(ctx)` as the session's dialog run without event framing (timer and skill scripts).
pub fn start_dialog_raw(
    w: &mut World,
    sid: SessionId,
    pc: ActorKey,
    event_id: u32,
    make: impl FnOnce(ScriptCtx) -> BoxFuture<'static, ScriptResult>,
) {
    let run = new_run(w);
    let fut = make(ScriptCtx::new(event_id, pc, Some(sid), run, Vec::new()));
    start(w, RunningScript { run, event_id, sid: Some(sid), framed: false, fut }, RunHome::Dialog(sid));
}

/// Polls every run woken during the step, in wake order (called by `finish_step`).
pub fn poll_ready(w: &mut World) {
    // a poll in progress on this thread (finish_step reached from inside a script) leaves the queue to it
    if LENT.with(|c| c.try_borrow().map_or(true, |g| g.is_some())) {
        return;
    }
    while let Ok(run) = w.script.ready_rx.try_recv() {
        poll_one(w, run);
        w.flush_events();
    }
}

fn poll_one(w: &mut World, run: RunId) {
    let Some(&home) = w.script.homes.get(&run) else { return };
    let rs = match home {
        RunHome::Dialog(sid) => w.sessions.get_mut(&sid).and_then(|s| s.script.running.take_if(|r| r.run == run)),
        RunHome::Background => w.script.background.remove(&run),
    };
    let Some(mut rs) = rs else { return };
    let waker = Waker::from(Arc::new(ScriptWaker { run, tx: w.script.ready_tx.clone(), driver: w.script.driver.clone() }));
    let polled = lend(w, || catch_unwind(AssertUnwindSafe(|| rs.fut.as_mut().poll(&mut Context::from_waker(&waker)))));
    let done = match polled {
        Ok(Poll::Pending) => None,
        Ok(Poll::Ready(r)) => Some(r),
        Err(panic) => Some(Err(ScriptError::Msg(panic_text(&*panic)))),
    };
    // the home may have changed during the poll: aborted (gone), detached by `start_event` (Background)
    let Some(home) = w.script.homes.get(&run).copied() else { return };
    let Some(result) = done else {
        match home {
            RunHome::Dialog(sid) => match w.sessions.get_mut(&sid) {
                Some(s) if s.script.dialog == Some(run) => s.script.running = Some(rs),
                _ => {
                    w.script.homes.remove(&run);
                }
            },
            RunHome::Background => {
                w.script.background.insert(run, rs);
            }
        }
        return;
    };
    w.script.homes.remove(&run);
    if let RunHome::Dialog(sid) = home
        && let Some(s) = w.sessions.get_mut(&sid)
        && s.script.dialog == Some(run)
    {
        s.script.dialog = None;
        s.script.current_event = None;
        s.script.pending = None;
    }
    if let Err(e) = result {
        report_error(w, &rs, e);
    }
}

fn panic_text(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_default()
}

/// Logs a failed run; for a framed run of an online PC, a GM above level 2 also sees the error and the run gets
/// its event end.
/// `PcGone` ends quietly.
fn report_error(w: &mut World, rs: &RunningScript, e: ScriptError) {
    let ScriptError::Msg(msg) = e else { return };
    let id = rs.event_id;
    // "<npc name>(<id>)", else the event's script name
    let label = match gd().npcs.get(id) {
        Some(n) => format!("{}({id})", n.name),
        None => w.script.registry.get(id).map_or_else(String::new, |d| d.name.to_owned()),
    };
    tracing::warn!("Script Error({label}):{msg}");
    let Some(sid) = rs.sid.filter(|_| rs.framed) else { return };
    let online = w.session_pc(sid).and_then(|k| w.pc(k)).is_ok_and(|p| p.online);
    if !online {
        return;
    }
    let gm = w.session(sid).ok().and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level);
    if gm > 2 {
        host::send_npc_message_start(w, sid);
        host::send_npc_message(w, sid, id, &format!("Script Error({label}):{msg}"), 131, "System Error");
        host::send_npc_message_end(w, sid);
    }
    host::send_event_end(w, sid);
}

/// The future of an event run: event start (ids below 0xFFFF0000), the current event, the transport-quest check,
/// the event body and the event end. Clearing the session state and the error report happen in `poll_one`.
pub fn event_future(def: &'static EventDef, ctx: ScriptCtx) -> BoxFuture<'static, ScriptResult> {
    Box::pin(async move {
        let mut ctx = ctx;
        let id = ctx.event_id;
        let framed = id < 0xFFFF_0000;
        ctx.with(|w, h| {
            let Some(sid) = h.sid else { return };
            if framed {
                host::send_event_start(w, sid, id);
                w.send(sid, P::current_event(id));
            }
            if let Some(s) = w.sessions.get_mut(&sid) {
                s.script.current_event = Some(id);
            }
        })?;
        if !transport(&mut ctx, def).await? {
            (def.on_event)(&mut ctx).await?;
        }
        if framed {
            ctx.with(|w, h| {
                if let Some(sid) = h.sid {
                    host::send_event_end(w, sid);
                }
            })?;
        }
        Ok(())
    })
}

/// The PC's quest and its static row.
fn quest_now(ctx: &mut ScriptCtx) -> Result<Option<(Quest, &'static QuestInfo)>, ScriptError> {
    Ok(ctx.pc_mut(|pc| pc.quest.clone())?.and_then(|q| gd().quests.get(q.id).map(|i| (q, i))))
}

fn set_quest(ctx: &mut ScriptCtx, f: impl FnOnce(&mut Quest)) -> ScriptResult {
    ctx.pc_mut(|pc| pc.quest.as_mut().map(f)).map(drop)
}

async fn quest_update(ctx: &mut ScriptCtx, def: &'static EventDef) -> ScriptResult {
    let (Some(hook), Some((q, _))) = (def.on_quest_update, quest_now(ctx)?) else { return Ok(()) };
    hook(ctx, &q).await
}

/// The transport-quest check before the event body. True = `on_event` does not run. intentional: the source and
/// destination checks are two separate `if`s, not `else if`, so one NPC can be both.
async fn transport(ctx: &mut ScriptCtx, def: &'static EventDef) -> Result<bool, ScriptError> {
    let id = ctx.event_id;
    let hooks = def.transport.as_ref();
    let mut handled = false;
    if let Some((q, info)) = quest_now(ctx)?
        && info.npc_source == id
    {
        if q.current_count[0] == 0 && q.status == QUEST_STATUS_OPEN {
            set_quest(ctx, |q| q.current_count[0] = 1)?;
            match hooks.and_then(|h| h.source) {
                Some(f) => f(ctx).await?,
                None => transport_source(ctx, def, info)?,
            }
            quest_update(ctx, def).await?;
            handled = true;
        } else if q.current_count[1] == 1 {
            match hooks.and_then(|h| h.complete_src) {
                Some(f) => f(ctx).await?,
                None => ctx.say_t(131, def.texts.transport_complete_src, "")?,
            }
            handled = true;
        }
    }
    if let Some((q, info)) = quest_now(ctx)?
        && info.npc_destination == id
    {
        if q.current_count[1] == 0 && q.status == QUEST_STATUS_OPEN {
            match hooks.and_then(|h| h.dest) {
                Some(f) => f(ctx).await?,
                None => transport_dest(ctx, def, info)?,
            }
            if quest_now(ctx)?.is_some_and(|(q, _)| q.current_count[2] == 0) {
                set_quest(ctx, |q| {
                    q.current_count[1] = 1;
                    q.status = QUEST_STATUS_COMPLETED;
                })?;
                quest_update(ctx, def).await?;
                ctx.send_raw(P::quest_status(QUEST_STATUS_COMPLETED))?;
                handled = true;
            }
        } else {
            match hooks.and_then(|h| h.complete_dest) {
                Some(f) => f(ctx).await?,
                None => ctx.say_t(131, def.texts.transport_complete_dest, "")?,
            }
            handled = true;
        }
    }
    Ok(handled)
}

/// The default transport source hook: hands over the courier items.
fn transport_source(ctx: &mut ScriptCtx, def: &EventDef, info: &QuestInfo) -> ScriptResult {
    ctx.say_t(131, def.texts.transport_source, "")?;
    for k in 0..3 {
        if info.object_id[k] != 0 {
            give_item(ctx, info.object_id[k], info.count[k].clamp(0, i32::from(u16::MAX)) as u16)?; // a negative count must not wrap to ~65k
        }
    }
    ctx.say_t(131, "Got courier luggage.", " ")?;
    ctx.play_sound(2030, false, 100, 50)
}

/// The default transport destination hook: takes the courier items. intentional: `current_count[2]` is never reset,
/// so one visit without the items blocks the quest. security: an id listed in two counters needs their sum in its
/// first stack (each counter alone is not enough), and a take that is not exact fails the script before the quest
/// completes.
fn transport_dest(ctx: &mut ScriptCtx, def: &EventDef, info: &QuestInfo) -> ScriptResult {
    let need = |id: u32| (0..3).filter(|&j| info.object_id[j] == id).map(|j| info.count[j].max(0) as u32).sum::<u32>();
    for k in 0..3 {
        let id = info.object_id[k];
        if id != 0 && ctx.with(|w, h| crate::item::count_item(w, h.pc, id))? < need(id) {
            set_quest(ctx, |q| q.current_count[2] = 1)?;
        }
    }
    if quest_now(ctx)?.is_none_or(|(q, _)| q.current_count[2] != 0) {
        return Ok(());
    }
    ctx.say_t(131, def.texts.transport_dest, "")?;
    for k in 0..3 {
        let (id, n) = (info.object_id[k], info.count[k] as u16);
        // a counter without a positive count asks for nothing (as `need`)
        if id != 0 && info.count[k] > 0 && !ctx.with(|w, h| crate::script::api::item::take_exact(w, h.pc, id, n))? {
            return Err(ScriptError::Msg(format!("courier item {id} cannot be taken")));
        }
    }
    ctx.say_t(131, "Gave courier luggage.", " ")?;
    ctx.play_sound(2040, false, 100, 50)?;
    if let Some(name) = info.quest_counter_name.as_deref().filter(|n| !n.is_empty()) {
        ctx.pc_mut(|pc| pc.c_int[name] += 1)?;
    }
    Ok(())
}

/// Gives `count` of item `id`, always identified; a non-stackable item is added `count` times, each a separate
/// clone. A local copy of the give rule; `ScriptCtx::give_item` in `api/item.rs` could take its place.
fn give_item(ctx: &mut ScriptCtx, id: u32, count: u16) -> ScriptResult {
    ctx.with(|w, h| {
        let items = &gd().items.items;
        let mut item = items.new_item(id, true);
        if item.stackable(items) {
            item.stack = count;
            crate::item::add_item(w, h.pc, item, true, false);
        } else {
            for _ in 0..count {
                crate::item::add_item(w, h.pc, item.clone(), true, false);
            }
        }
        crate::item::send_items(w, h.pc);
    })
}

/// The one built-in body of the `Portal`, `RandomPortal` and `RandomPortalForInstance` events; also the West Fort
/// built-ins.
pub fn portal_event(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let id = ctx.event_id;
        let Some(kind) = ctx.with(|w, _| w.script.registry.get(id).map(|d| d.kind))? else { return Ok(()) };
        match kind {
            EventKind::Portal { map, x, y } => ctx.warp(map, x, y),
            // both draws happen before the instance check
            EventKind::RandomPortal { map, x1, y1, x2, y2 } => {
                let x = ctx.random(x1.into(), x2.into())? as u8;
                let y = ctx.random(y1.into(), y2.into())? as u8;
                if ctx.with(|w, h| w.pc(h.pc).is_ok_and(|p| crate::world::instance::is_map_instance(w, p.base.map_id)))? {
                    return ctx.say_t(0, "处于无法跳跃普通传送点的地图。", "可能处于副本中");
                }
                ctx.warp(map, x, y)
            }
            EventKind::RandomPortalForInstance { map, x1, y1, x2, y2 } => {
                if ctx.pc_mut(|pc| pc.party_id.is_none())? {
                    return ctx.say(131, "你不能通过这个传送门。");
                }
                // the leader's `t_int` (0 when the leader is offline: temp vars do not outlive the session)
                let key = format!("S{map}");
                let id = ctx.with(|w, h| {
                    let leader = w.pc(h.pc).ok()?.party_id.and_then(|p| w.social.parties.get(&p))?.leader;
                    Some(w.pc(*w.pc_by_char.get(&leader)?).ok()?.t_int[key.as_str()] as u32)
                })?;
                let id = id.unwrap_or(0);
                if id == 0 {
                    return ctx.say(131, &format!("你不能通过这个传送门。。S{map} {id}"));
                }
                let x = ctx.random(x1.into(), x2.into())? as u8;
                let y = ctx.random(y1.into(), y2.into())? as u8;
                ctx.warp(id, x, y)
            }
            _ => Ok(()),
        }
    })
}

/// Starts a mob script callback as a background run.
pub fn fire_mob_hook(w: &mut World, mob: ActorKey, kind: MobCallbackKind, pc: Option<ActorKey>) {
    let Ok(rt) = w.actor_rt(mob) else { return };
    let h = rt.mob_hooks;
    let cb = match kind {
        MobCallbackKind::Dying => h.dying,
        MobCallbackKind::SkillUsing => h.skill_using,
        MobCallbackKind::Moving => h.moving,
        MobCallbackKind::Attacking => h.attacking,
        MobCallbackKind::Defending => h.defending,
        MobCallbackKind::Returning => h.returning,
        MobCallbackKind::FirstTimeDefending => h.first_time_defending,
        MobCallbackKind::Updating => h.updating,
    };
    let Some(cb) = cb else { return };
    let sid = pc.and_then(|k| w.session_of(k));
    let run = new_run(w);
    let ctx = ScriptCtx::new(0, pc.unwrap_or_default(), sid, run, Vec::new());
    let fut = Box::pin(async move {
        let mut ctx = ctx;
        cb(&mut ctx, mob, pc).await
    });
    start(w, RunningScript { run, event_id: 0, sid, framed: false, fut }, RunHome::Background);
}
