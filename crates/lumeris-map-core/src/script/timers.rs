//! Script timers, run as `MapTask`s.

use std::collections::HashMap;

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;

use crate::HResult;
use crate::ids::{SessionId, TaskId};
use crate::script::RunHome;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::script::runner::{self, RunningScript};
use crate::sched::{Due, MapTask};
use crate::world::World;

/// Registry key of a timer: `"{name}:{pc.name}({pc.char_id})"`, or `name + date` without a PC.
pub type TimerKey = String;

pub type TimerFn = for<'a> fn(&'a mut ScriptCtx, TimerKey) -> BoxFuture<'a, ScriptResult>;

/// Custom values a script stores on its timer.
#[derive(Debug, Clone)]
pub enum TimerData {
    Int(i64),
    Str(String),
    Actor(ActorKey),
}

pub struct ScriptTimer {
    pub name: String,
    pub period_ms: i32,
    pub due_ms: i32,
    pub pc: Option<ActorKey>,
    pub need_script: bool,
    /// Stored in the PC's `tasks` on activation, so logout stops it.
    pub auto_dispose: bool,
    /// The tick callback (scripts attach exactly one)
    pub callback: Option<TimerFn>,
    /// The event that added it: the callback runs as that event, so its `say` uses that event's id and NPC name.
    pub event_id: u32,
    pub custom: Vec<TimerData>,
    pub task: Option<TaskId>,
}

/// All script timers by key.
#[derive(Default)]
pub struct ScriptTimers(pub HashMap<TimerKey, ScriptTimer>);

fn pc_key(w: &World, name: &str, pc: ActorKey) -> Result<TimerKey, ScriptError> {
    let p = w.pc(pc).map_err(|_| ScriptError::PcGone)?;
    Ok(format!("{name}:{}({})", p.base.name, p.char_id.0))
}

/// The scheduler entry of one timer, looked up by key on every tick.
pub struct TimerTask {
    pub key: TimerKey,
}

impl MapTask for TimerTask {
    fn name(&self) -> &str {
        &self.key
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let Some(t) = w.script.timers.0.get(&self.key).filter(|t| t.task == Some(me)) else {
            w.deactivate_task(me);
            return Ok(());
        };
        let (pc, need_script, auto_dispose, event_id) = (t.pc, t.need_script, t.auto_dispose, t.event_id);
        let Some(cb) = t.callback else {
            // no callback: a PC timer skips the tick, a PC-less one returns an error (logged) every tick
            return if pc.is_some() { Ok(()) } else { Err(crate::HErr::Other("timer without callback")) };
        };
        let key = self.key.clone();
        let make = move |ctx: ScriptCtx| -> BoxFuture<'static, ScriptResult> {
            Box::pin(async move {
                let mut ctx = ctx;
                cb(&mut ctx, key).await
            })
        };
        let Some(pc) = pc else {
            start_background(w, event_id, None, ActorKey::default(), make);
            w.deactivate_task(me);
            return Ok(());
        };
        // an offline PC (no session) skips the tick; an auto-dispose timer stops
        let Some(sid) = w.session_of(pc).filter(|s| w.sessions.contains_key(s)) else {
            if auto_dispose {
                w.deactivate_task(me);
            }
            return Ok(());
        };
        if !need_script {
            start_background(w, event_id, Some(sid), pc, make);
        } else if !crate::script::script_busy(w, sid) {
            runner::start_dialog_raw(w, sid, pc, event_id, make);
        }
        Ok(())
    }
}

fn start_background(
    w: &mut World,
    event_id: u32,
    sid: Option<SessionId>,
    pc: ActorKey,
    make: impl FnOnce(ScriptCtx) -> BoxFuture<'static, ScriptResult>,
) {
    let run = runner::new_run(w);
    let fut = make(ScriptCtx::new(event_id, pc, sid, run, Vec::new()));
    runner::start(w, RunningScript { run, event_id, sid, framed: false, fut }, RunHome::Background);
}

impl ScriptCtx {
    /// Adds timer `name`. `with_pc` = the timer belongs to the run's PC (else to no PC). The short script forms:
    /// `(name, period, pc)` = due 500 + `need_script`; `(name, period, due, pc, need_script)` = `auto_dispose`. An
    /// existing timer with the key is stopped and replaced. Not started: call `activate_timer`.
    #[allow(clippy::too_many_arguments)]
    pub fn add_timer(
        &mut self,
        name: &str,
        period_ms: i32,
        due_ms: i32,
        with_pc: bool,
        need_script: bool,
        auto_dispose: bool,
        callback: TimerFn,
    ) -> Result<TimerKey, ScriptError> {
        self.with(|w, h| {
            let (key, pc) = if with_pc {
                (pc_key(w, name, h.pc)?, Some(h.pc))
            } else {
                // `name` + today's date in en-US form; only the uniqueness matters
                (format!("{name}{}", chrono::Local::now().format("%-m/%-d/%Y 12:00:00 AM")), None)
            };
            if let Some(old) = w.script.timers.0.remove(&key).and_then(|t| t.task) {
                w.deactivate_task(old);
            }
            if auto_dispose
                && let Some(pc) = pc
                && let Some(old) = w.actor_rt_mut(pc).ok().and_then(|rt| rt.tasks.remove(&key))
            {
                w.deactivate_task(old);
            }
            let t = ScriptTimer {
                name: name.to_owned(),
                period_ms,
                due_ms,
                pc,
                need_script,
                auto_dispose,
                callback: Some(callback),
                event_id: h.event_id,
                custom: Vec::new(),
                task: None,
            };
            w.script.timers.0.insert(key.clone(), t);
            Ok(key)
        })?
    }

    /// The timer's `custom` values and other fields; `None` if no timer has the key.
    pub fn timer_mut<R>(&mut self, key: &str, f: impl FnOnce(&mut ScriptTimer) -> R) -> Result<Option<R>, ScriptError> {
        self.with(|w, _| w.script.timers.0.get_mut(key).map(f))
    }

    /// (Re)starts the timer `due_ms` from now.
    pub fn activate_timer(&mut self, key: &str) -> ScriptResult {
        self.with(|w, _| {
            let Some(t) = w.script.timers.0.get(key) else { return };
            let (due, period, task, pc, auto) = (t.due_ms, t.period_ms, t.task, t.pc, t.auto_dispose);
            // a deactivated task's slot is freed, so restarting it means a new task
            let id = match task.filter(|&id| w.task_active(id)) {
                Some(id) => {
                    w.reactivate_task(id, due);
                    id
                }
                None => w.activate_task(Box::new(TimerTask { key: key.to_owned() }), due, Due::Periodic { period_ms: period }),
            };
            if let Some(t) = w.script.timers.0.get_mut(key) {
                t.task = Some(id);
            }
            if auto
                && let Some(pc) = pc
                && let Ok(rt) = w.actor_rt_mut(pc)
            {
                rt.tasks.insert(key.to_owned(), id);
            }
        })
    }

    /// Stops the timer (every script timer callback stops itself this way); `activate_timer` restarts it.
    pub fn deactivate_timer(&mut self, key: &str) -> ScriptResult {
        self.with(|w, _| {
            if let Some(id) = w.script.timers.0.get(key).and_then(|t| t.task) {
                w.deactivate_task(id);
            }
        })
    }

    /// Stops and removes the run PC's timer `name`.
    pub fn delete_timer(&mut self, name: &str) -> ScriptResult {
        self.with(|w, h| {
            let key = pc_key(w, name, h.pc)?;
            if let Some(id) = w.script.timers.0.remove(&key).and_then(|t| t.task) {
                w.deactivate_task(id);
            }
            Ok(())
        })?
    }
}
