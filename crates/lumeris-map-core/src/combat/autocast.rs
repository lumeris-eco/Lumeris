//! `AutoCast`: the task that casts the linked skills of a skill chain one after another (PC, mob, partner).

use std::time::Duration;

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;
use tokio::time::Instant;

use crate::HResult;
use crate::combat::numcast::cast_i16;
use crate::events::{EventType, SkillArg};
use crate::hooks::hooks;
use crate::ids::TaskId;
use crate::packets::combat::SkillCast;
use crate::sched::MapTask;
use crate::world::World;
use crate::world::broadcast::broadcast;

const NAME: &str = "AutoCast";
/// The pending-cast task of a PC (`combat/skill.rs`) and of a mob.
const SKILL_CAST: &str = "SkillCast";

/// The actor's `"AutoCast"` task: due 0, period 600000 ms; parked after each link, re-armed by the next cast
/// completion (`on_cast_complete`).
pub struct AutoCast {
    pub caster: ActorKey,
    pub arg: SkillArg,
    /// The current link's `delay`, applied at the next `reactivate_task`.
    pub due_ms: i32,
    /// Known from the first run; a later activation re-times the task with `due_ms` through it.
    me: Option<TaskId>,
}

fn after(ms: i32) -> Instant {
    Instant::now() + Duration::from_millis(u64::try_from(ms).unwrap_or(0))
}

/// The chain's end: key removed, `CannotMove` off, BUFF_CHANGE to the viewers when `bc`.
fn end(w: &mut World, caster: ActorKey, me: TaskId, bc: bool) {
    if !w.remove_task(caster, NAME) {
        w.deactivate_task(me);
    }
    if let Some(a) = w.resolve_mut(caster) {
        a.actor.buff.set(BuffFlag::CannotMove, false);
    }
    if bc {
        broadcast(w, EventType::BuffChange, None, caster, true);
    }
}

impl MapTask for AutoCast {
    fn name(&self) -> &str {
        NAME
    }

    /// Activating the existing task restarts it after the stored `due_ms`.
    fn on_activate(&mut self, w: &mut World) {
        if let Some(me) = self.me {
            w.set_task_due(me, after(self.due_ms));
        }
    }

    /// Casts the next link of the chain, or ends the chain when it is empty or the link cannot run.
    ///
    /// RNG: PC link only, one `rnd_full()` draw for the packet's `random`.
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        self.me = Some(me);
        w.park_task(me);
        let caster = self.caster;
        let Some(kind) = w.resolve(caster).map(|a| match &a.actor {
            Actor::Pc(_) => 0,
            Actor::Mob(m) if !m.another => 1,
            Actor::Partner(_) => 2,
            _ => 3,
        }) else {
            w.deactivate_task(me);
            return Ok(());
        };
        let is_pc = kind == 0;
        if self.arg.auto_cast.is_empty() {
            end(w, caster, me, is_pc);
            return Ok(());
        }
        let info = self.arg.auto_cast.remove(0);
        (self.arg.x, self.arg.y) = (info.x, info.y);
        let prev_due = self.due_ms;
        match kind {
            0 => {
                let Some(sid) = w.session_of(caster) else {
                    end(w, caster, me, true);
                    return Ok(());
                };
                if let Ok(s) = w.session_mut(sid) {
                    s.combat.skill_delay = Instant::now();
                }
                let random = cast_i16(w.rnd_full()); // the one RNG draw
                let p = SkillCast {
                    actor_id: self.arg.d_actor,
                    skill_id: info.skill_id as u16,
                    skill_lv: info.level,
                    x: self.arg.x,
                    y: self.arg.y,
                    random,
                };
                // a refused link is logged and handled as an abort below
                if let Err(e) = crate::combat::skill::skill_cast_request(w, sid, p, false, true) {
                    tracing::debug!("AutoCast link {}: {e}", info.skill_id);
                }
            }
            1 => {
                let map = w.resolve(caster).map_or(0, |a| a.actor.map_id);
                let (wd, ht) = w.maps.get(&map).map_or((0, 0), |m| (m.info.width, m.info.height));
                let (x, y) = (pos_x8to16(self.arg.x, wd), pos_y8to16(self.arg.y, ht));
                (hooks().ai.cast_skill)(w, caster, info.skill_id, info.level, self.arg.d_actor, x, y);
            }
            2 => {
                // a partner does not cast chain links: the whole chain is dropped and `CannotMove` cleared so the
                // partner is not stuck until dismissed
                end(w, caster, me, true);
                return Ok(());
            }
            _ => {
                // a pet/shadow/golem caster casts nothing: the chain ends so it does not stay frozen
                end(w, caster, me, false);
                return Ok(());
            }
        }
        let reactivated = w.task_active(me);
        let casting = w.actor_rt(caster).is_ok_and(|rt| rt.tasks.contains_key(SKILL_CAST));
        if !reactivated && !casting {
            // security: a link refused or aborted ends the chain; leaving the task parked would keep `CannotMove` on
            // forever (a frozen, farmable mob, or a stuck PC).
            end(w, caster, me, is_pc);
            return Ok(());
        }
        if reactivated {
            // intentional, client-visible: an inline completion re-activates the task before `due_ms` takes this
            // link's delay, so this link waits the previous delay
            w.set_task_due(me, after(prev_due));
        }
        self.due_ms = info.delay;
        Ok(())
    }
}

/// The chain step of a finished cast (PC, mob, partner): re-activate an existing task, else `CannotMove`,
/// BUFF_CHANGE and a new `AutoCast` when `arg.auto_cast` is non-empty.
pub fn on_cast_complete(w: &mut World, caster: ActorKey, arg: &SkillArg) {
    if let Some(id) = w.actor_rt(caster).ok().and_then(|rt| rt.tasks.get(NAME).copied()) {
        // the stored due is applied by `on_activate`, or by the running link
        w.reactivate_task(id, 0);
        return;
    }
    if arg.auto_cast.is_empty() {
        return;
    }
    let Some(a) = w.resolve_mut(caster) else { return };
    a.actor.buff.set(BuffFlag::CannotMove, true);
    broadcast(w, EventType::BuffChange, None, caster, true);
    let t = AutoCast { caster, arg: arg.clone(), due_ms: 0, me: None };
    w.add_task(caster, NAME, Box::new(t), 0, 600_000);
}

/// A skill-cast cancel on a caster whose chain waits for that cast: the chain ends as an abort does.
pub fn cancel(w: &mut World, caster: ActorKey) {
    let Some(id) = w.actor_rt(caster).ok().and_then(|rt| rt.tasks.get(NAME).copied()) else { return };
    if w.task_parked(id) {
        let bc = w.resolve(caster).is_some_and(|a| matches!(a.actor, Actor::Pc(_) | Actor::Partner(_)));
        end(w, caster, id, bc);
    }
}
