//! Addition lifecycle: `apply`, `remove`, `remove_only`, `clear_task_addition`, the shared start/end of the four
//! base kinds, and the direct map operations other modules use (`end_and_remove`, `end_only`, `detach`, …). An
//! addition is taken out of `status.additions` while its own handlers run; an `AdditionPlaceholder` keeps its slot
//! for as long as the addition is logically still in the map. An object that leaves the map without its end while
//! its timer runs is an orphan: it moves to `detached_additions` on `World`, where its timer still finds it.

use std::time::Duration;

use lumeris_db::ids::ActorKey;
use lumeris_db::status::AdditionObj;
use tokio::time::Instant;

use super::placeholder::{hold, release};
use super::timer::AdditionTimer;
use super::{AdditionCore, AdditionPlaceholder, BaseKind, Buff, Class, PendingOp, pending};
use crate::sched::Due;
use crate::world::World;

/// What `status.additions[name]` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Slot {
    Buff(u64),
    Held(u64),
}

pub(super) fn slot(w: &World, a: ActorKey, name: &str) -> Option<Slot> {
    let x = w.resolve(a)?.actor.status.additions.get(name)?.as_any();
    match x.downcast_ref::<Buff>() {
        Some(b) => Some(Slot::Buff(b.core.serial)),
        None => x.downcast_ref::<AdditionPlaceholder>().map(|p| Slot::Held(p.serial)),
    }
}

/// The addition object under `name` (not a placeholder).
pub fn get<'a>(w: &'a World, a: ActorKey, name: &str) -> Option<&'a Buff> {
    w.resolve(a)?.actor.status.additions.get(name)?.as_any().downcast_ref()
}

fn get_mut<'a>(w: &'a mut World, a: ActorKey, name: &str) -> Option<&'a mut Buff> {
    w.actor_mut(a).ok()?.status.additions.get_mut(name)?.as_any_mut().downcast_mut()
}

pub(super) fn into_buff(obj: Box<dyn AdditionObj>) -> Option<Buff> {
    let any: Box<dyn std::any::Any> = obj;
    any.downcast::<Buff>().ok().map(|b| *b)
}

/// Removes the `name` entry without running its end.
fn evict(w: &mut World, a: ActorKey, name: &str) {
    let Some(obj) = w.actor_mut(a).ok().and_then(|x| x.status.additions.remove(name)) else {
        return;
    };
    // a placeholder's object sees the missing slot when it comes back (placeholder::release)
    if let Some(b) = into_buff(obj) {
        orphan(w, a, b);
    }
}

/// An object out of the map without its end: kept while its timer is still running, so the timer can end it.
pub(super) fn orphan(w: &mut World, a: ActorKey, b: Buff) {
    if b.core.timer.is_some_and(|t| w.task_active(t)) {
        w.detached_additions.insert(b.core.serial, (a, b));
    }
}

/// `t` moved by a signed number of milliseconds, saturating at what `Instant` can represent.
fn shift(t: Instant, ms: i64) -> Instant {
    let d = Duration::from_millis(ms.unsigned_abs());
    if ms >= 0 { t.checked_add(d).unwrap_or(t) } else { t.checked_sub(d).unwrap_or(t) }
}

/// End time of a lifetime started at `now`: now + trunc(L/1000) whole seconds.
// intentional, client-visible: the sub-second part of the lifetime is dropped.
pub fn end_time_after(now: Instant, lifetime_ms: i32) -> Instant {
    shift(now, i64::from(lifetime_ms / 1000) * 1000)
}

/// Remaining lifetime in ms, `end - now` truncated toward zero (negative once past) and clamped to `i32`; `i32::MAX`
/// without an end time.
pub fn rest_ms(end: Option<Instant>, now: Instant) -> i32 {
    let Some(end) = end else { return i32::MAX };
    let ms = if end >= now {
        i64::try_from((end - now).as_millis()).unwrap_or(i64::MAX)
    } else {
        -i64::try_from((now - end).as_millis()).unwrap_or(i64::MAX)
    };
    i32::try_from(ms.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or(0)
}

/// Sets the total lifetime to `v`: the end time moves by the full-ms delta, the period stays. A passive ignores the
/// write.
pub(super) fn set_lifetime(c: &mut AdditionCore, v: i32) {
    if c.kind == BaseKind::Passive {
        return;
    }
    let delta = v.wrapping_sub(c.lifetime_ms);
    c.lifetime_ms = v;
    c.end_time = c.end_time.map(|t| shift(t, i64::from(delta)));
}

/// The PC part of start/end: `calc_status` (Other: `calc_status_on_skill_effect`, skipped with `donotsendinfo`) and
/// `send_player_info`. A non-PC or gone actor: nothing.
fn pc_part(w: &mut World, a: ActorKey, kind: BaseKind, donotsendinfo: bool) {
    if w.pc(a).is_err() {
        return;
    }
    if kind == BaseKind::Other {
        if donotsendinfo {
            return;
        }
        crate::status_calc::calc_status_on_skill_effect(w, a);
    } else {
        crate::status_calc::calc_status(w, a);
    }
    // a PC without a session gets no player-info send
    if let Some(sid) = w.session_of(a) {
        crate::pc::info::send_player_info(w, sid);
    }
}

/// Start of the four base kinds. `activated` is set by the caller.
fn start(w: &mut World, a: ActorKey, b: &mut Buff) {
    let c = &mut b.core;
    let timed = if c.kind == BaseKind::Passive {
        c.can_end = true;
        // passive timers are unused in practice: every creator passes lifetime 0
        c.lifetime_ms != 0
    } else {
        c.period_ms != i32::MAX
    };
    if timed {
        c.end_time = Some(end_time_after(Instant::now(), c.lifetime_ms));
        let t = AdditionTimer { actor: a, name: c.name.clone(), serial: c.serial };
        c.timer = Some(w.activate_task(Box::new(t), 0, Due::Periodic { period_ms: c.period_ms }));
    }
    // a disposed actor runs no handler
    if w.resolve(a).is_some() {
        for h in &mut b.beh {
            h.start(w, a, &mut b.core);
        }
    }
    pc_part(w, b.core.attached.unwrap_or(a), b.core.kind, b.core.donotsendinfo);
}

/// The self-removal inside an end: whatever holds the name leaves the map and the **ending** object is marked not
/// activated; a different object removed this way stays activated with its timer.
fn self_remove(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if slot(w, a, &c.name).is_none() {
        return;
    }
    evict(w, a, &c.name);
    c.activated = false;
}

/// The part of an end before the handlers; returns whether the handlers run.
fn end_prefix(w: &mut World, a: ActorKey, c: &mut AdditionCore, remove_self: bool) -> bool {
    let alive = w.resolve(a).is_some();
    if c.kind == BaseKind::Passive {
        if c.lifetime_ms != 0
            && let Some(t) = c.timer
        {
            w.deactivate_task(t);
        }
        // a passive without an end behaviour simply runs nothing
        return alive && c.can_end;
    }
    if remove_self {
        self_remove(w, a, c);
    }
    if let Some(t) = c.timer {
        w.deactivate_task(t);
    }
    alive
}

/// End of the four base kinds over a held or removed object. `remove_self` is false when the name was already
/// removed before the end runs (a deferred `PendingOp`).
pub(super) fn end(w: &mut World, a: ActorKey, b: &mut Buff, remove_self: bool) {
    if end_prefix(w, a, &mut b.core, remove_self) {
        for h in &mut b.beh {
            h.end(w, a, &mut b.core);
        }
    }
    let (kind, quiet, to) = (b.core.kind, b.core.donotsendinfo, b.core.attached.unwrap_or(a));
    if kind == BaseKind::Passive && slot(w, a, &b.core.name) == Some(Slot::Held(b.core.serial)) {
        // a passive is still in the map during its end: `calc_status` reads its variables (GoRiKi, Packing)
        let (name, serial) = (b.core.name.clone(), b.core.serial);
        let me = std::mem::replace(b, Buff::new(AdditionCore::new("", kind, None, 0, 0), Class::Passive));
        put_back(w, a, me);
        pc_part(w, to, kind, quiet);
        if let Some(me) = hold(w, a, &name, serial) {
            *b = me;
        }
        return;
    }
    pc_part(w, to, kind, quiet);
}

/// Puts `b` into its placeholder's slot (keeps the slot position in the map).
pub(super) fn put_back(w: &mut World, a: ActorKey, b: Buff) {
    match w.actor_mut(a) {
        Ok(x) => {
            let name = b.core.name.clone();
            x.status.additions.insert(name, Box::new(b));
        }
        Err(_) => orphan(w, a, b),
    }
}

/// The addition ending itself from inside its own `update` (Zombie death, Recovery marionette): the generic end over
/// `c` with `handlers` as the end handlers, at the point of the call. The placeholder leaves the map, so the timer
/// driver drops the object afterwards.
pub fn end_self(
    w: &mut World,
    a: ActorKey,
    c: &mut AdditionCore,
    handlers: impl FnOnce(&mut World, ActorKey, &mut AdditionCore),
) {
    if end_prefix(w, a, c, true) {
        handlers(w, a, c);
    }
    pc_part(w, c.attached.unwrap_or(a), c.kind, c.donotsendinfo);
}

fn next_serial(w: &mut World) -> u64 {
    let s = w.next_addition_serial;
    w.next_addition_serial += 1;
    s
}

/// Applies `add` to `target`: a disabled addition or a fictitious PC target does nothing. An existing entry of the
/// same name is ended (if activated) first; the new addition starts outside the map and then takes the slot.
pub fn apply(w: &mut World, target: ActorKey, mut add: Buff) {
    if !add.core.enabled {
        return;
    }
    if w.pc(target).is_ok_and(|pc| pc.fictitious) {
        return;
    }
    let name = add.core.name.clone();
    crate::trace!(w, crate::testkit::trace::Tr::Apply { name: name.clone(), target, life: add.core.lifetime_ms });
    if add.core.serial == 0 {
        add.core.serial = next_serial(w);
    }
    // no buff/debuff merging: every addition replaces the same-name entry
    let present = match slot(w, target, &name) {
        Some(Slot::Buff(s)) => {
            if let Some(mut old) = hold(w, target, &name, s) {
                if old.core.activated {
                    end(w, target, &mut old, true);
                }
                release(w, target, old);
            }
            true
        }
        Some(Slot::Held(s)) => {
            pending::push(w, target, s, PendingOp::ReplacedEnd);
            true
        }
        None => false,
    };
    // the new addition is not in the map during its own start
    if add.core.if_activate {
        start(w, target, &mut add);
        add.core.activated = true;
    }
    if present {
        evict(w, target, &name);
    } else if slot(w, target, &name).is_some() {
        orphan(w, target, add);
        return;
    }
    put_back(w, target, add);
}

/// Starts the active object `a` holds under `name` once more, without its end (a still-active object applied to
/// another actor, Demacia): the timer restarts from now, the start handlers and the PC part run again. Nothing when
/// `name` is absent or held.
pub fn restart(w: &mut World, a: ActorKey, name: &str) {
    let Some(Slot::Buff(s)) = slot(w, a, name) else { return };
    let Some(mut b) = hold(w, a, name, s) else { return };
    if let Some(t) = b.core.timer.take() {
        w.deactivate_task(t);
    }
    start(w, a, &mut b);
    b.core.activated = true;
    release(w, a, b);
}

/// Removes `name` from `target`: the object leaves the map, ends if activated and is marked not activated.
pub fn remove(w: &mut World, target: ActorKey, name: &str) {
    crate::trace!(w, crate::testkit::trace::Tr::Remove { name: name.to_owned() });
    match slot(w, target, name) {
        Some(Slot::Buff(_)) => {
            let Some(mut b) =
                w.actor_mut(target).ok().and_then(|x| x.status.additions.remove(name)).and_then(into_buff)
            else {
                return;
            };
            if b.core.activated {
                end(w, target, &mut b, true);
            }
            b.core.activated = false;
            orphan(w, target, b);
        }
        Some(Slot::Held(s)) => {
            evict(w, target, name);
            pending::push(w, target, s, PendingOp::RemoveEnd);
        }
        None => {}
    }
}

/// Removes `name` from `target` without its end and marks it not activated; the timer keeps running and ends it
/// later by name.
// intentional, client-visible: a stale object's end can remove a newer same-name entry; the serial check of the
// timer keeps a queued tick from acting on the wrong object.
pub fn remove_only(w: &mut World, target: ActorKey, name: &str) {
    crate::trace!(w, crate::testkit::trace::Tr::Remove { name: name.to_owned() });
    match slot(w, target, name) {
        Some(Slot::Buff(_)) => {
            if let Some(mut b) =
                w.actor_mut(target).ok().and_then(|x| x.status.additions.remove(name)).and_then(into_buff)
            {
                b.core.activated = false;
                orphan(w, target, b);
            }
        }
        Some(Slot::Held(s)) => {
            evict(w, target, name);
            pending::push(w, target, s, PendingOp::RemoveOnly);
        }
        None => {}
    }
}

/// Whether `a` has an entry `name` (a placeholder counts).
pub fn has(w: &World, a: ActorKey, name: &str) -> bool {
    w.resolve(a).is_some_and(|x| x.actor.status.additions.contains_key(name))
}

/// Ends the `name` entry if present, then removes the name: no `activated` check; the removal takes whatever holds
/// the name by then.
pub fn end_and_remove(w: &mut World, a: ActorKey, name: &str) {
    if slot(w, a, name).is_none() {
        return;
    }
    end_only(w, a, name);
    evict(w, a, name);
}

/// Ends the `name` entry if present: no `activated` check; Buff/SkillCd/Other remove themselves, a passive stays.
pub fn end_only(w: &mut World, a: ActorKey, name: &str) {
    match slot(w, a, name) {
        Some(Slot::Buff(s)) => {
            if let Some(mut b) = hold(w, a, name, s) {
                end(w, a, &mut b, true);
                release(w, a, b);
            }
        }
        // limit: an end requested while the object is in its own callback runs when it comes back and drops a
        // passive too; no caller does this (Hiding/Cloaking/move lists target buffs outside their callbacks)
        Some(Slot::Held(s)) => {
            evict(w, a, name);
            pending::push(w, a, s, PendingOp::RemoveEnd);
        }
        None => {}
    }
}

/// Removes `name` without its end (a knight attack dropping Parry): the object moves to `detached_additions` on
/// `World` and its timer still ends it later.
// intentional, client-visible: the detached Parry still ends (and sends its end) at expiry.
pub fn detach(w: &mut World, a: ActorKey, name: &str) {
    evict(w, a, name);
}

/// Deactivates and drops every task of `a`, ends every activated addition in map slot order, then clears the
/// map.
pub fn clear_task_addition(w: &mut World, a: ActorKey) {
    let tasks: Vec<_> = w.actor_rt_mut(a).map(|rt| rt.tasks.drain().map(|(_, t)| t).collect()).unwrap_or_default();
    for t in tasks {
        w.deactivate_task(t);
    }
    let snap: Vec<(String, Slot)> = w
        .resolve(a)
        .map(|x| x.actor.status.additions.keys().map(str::to_owned).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|n| slot(w, a, &n).map(|s| (n, s)))
        .collect();
    for (n, s) in snap {
        if slot(w, a, &n) != Some(s) {
            continue;
        }
        match s {
            Slot::Buff(serial) => {
                if let Some(mut b) = hold(w, a, &n, serial) {
                    if b.core.activated {
                        end(w, a, &mut b, true);
                    }
                    release(w, a, b);
                }
            }
            Slot::Held(serial) => pending::push(w, a, serial, PendingOp::RemoveEnd),
        }
    }
    let names: Vec<String> =
        w.resolve(a).map(|x| x.actor.status.additions.keys().map(str::to_owned).collect()).unwrap_or_default();
    for n in names {
        evict(w, a, &n);
    }
}

/// Variable `key` of addition `name`; `None` when the addition or the key is absent, or while the addition is out for
/// its own callback (it reads its `AdditionCore` directly then).
pub fn variable(w: &World, a: ActorKey, name: &str, key: &str) -> Option<i32> {
    get(w, a, name)?.core.var_opt(key)
}

/// Sets the total lifetime of `name` to `v` (deferred while the addition is out for a callback).
pub fn set_total_lifetime(w: &mut World, a: ActorKey, name: &str, v: i32) {
    match slot(w, a, name) {
        Some(Slot::Buff(_)) => {
            if let Some(b) = get_mut(w, a, name) {
                set_lifetime(&mut b.core, v);
            }
        }
        Some(Slot::Held(s)) => pending::push(w, a, s, PendingOp::SetTotalLifetime(v)),
        None => {}
    }
}

/// Sets the end time of `name` to `t` (movement skills; deferred while the addition is out for a callback).
pub fn set_end_time(w: &mut World, a: ActorKey, name: &str, t: Instant) {
    match slot(w, a, name) {
        Some(Slot::Buff(_)) => {
            if let Some(b) = get_mut(w, a, name) {
                b.core.end_time = Some(t);
            }
        }
        Some(Slot::Held(s)) => pending::push(w, a, s, PendingOp::SetEndTime(t)),
        None => {}
    }
}
