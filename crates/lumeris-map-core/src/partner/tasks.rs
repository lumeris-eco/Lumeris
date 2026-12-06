//! Partner, possession, marionette and golem tasks.

use std::time::Duration;

use lumeris_db::actor::{Actor, ActorGolem, GolemType};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{MotionType, PossessionPosition};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_db::marionette::GatherType;
use tokio::time::Instant;

use super::{basic_detail, calc, items, partner_mut, partner_ref, pc_calc};
use crate::HResult;
use crate::config::cfg;
use crate::events::EventType;
use crate::ids::TaskId;
use crate::sched::MapTask;
use crate::world::World;
use crate::world::broadcast::broadcast;

fn stop(w: &mut World, owner: ActorKey, name: &str, me: TaskId) {
    if !w.remove_task(owner, name) {
        w.deactivate_task(me);
    }
}

/// Partner feeding (one-shot).
struct Feed(ActorKey);

impl MapTask for Feed {
    fn name(&self) -> &str {
        "Feed"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let k = self.0;
        stop(w, k, "Feed", me);
        let Some(a) = partner_mut(w, k) else {
            return Ok(());
        };
        a.reliability_up_rate = 100;
        let owner = a.owner;
        calc(w, k);
        let Some(pc) = owner else { return Ok(()) };
        if let Some(sid) = w.session_of(pc) {
            basic_detail(w, sid);
        }
        pc_calc(w, pc, false);
        if w.pc(pc).is_ok_and(|p| p.partner == Some(k)) {
            super::partner::try_auto_feed(w, pc);
        }
        Ok(())
    }
}

pub(crate) fn start_feed(w: &mut World, partner: ActorKey, due_ms: i32) {
    w.add_task(partner, "Feed", Box::new(Feed(partner)), due_ms, 5000);
}

/// Partner free-time talk.
pub struct TalkAtFreeTime {
    pub partner: ActorKey,
    pub count: u8,
}

impl MapTask for TalkAtFreeTime {
    fn name(&self) -> &str {
        "TalkAtFreeTime"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let Some(owner) = partner_ref(w, self.partner).and_then(|p| p.owner) else {
            w.deactivate_task(me);
            return Ok(());
        };
        let busy = crate::combat::additions::has(w, self.partner, "NotAtFreeTime");
        if self.count < 10 && !busy {
            self.count += 1;
            if w.rnd(0, 100) < 20
                && let Some(sid) = w.session_of(owner)
            {
                super::partner_talking(w, sid, super::TalkEvent::NORMAL, 100, 20000);
            }
        }
        if busy {
            self.count = 0;
        }
        Ok(())
    }
}

/// Partner idle whisper: only the gating runs; no proactive chat request is sent.
struct IdleWhisper(ActorKey);

impl MapTask for IdleWhisper {
    fn name(&self) -> &str {
        "IdleWhisper"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        if partner_ref(w, self.0).and_then(|p| p.owner).is_none() {
            w.deactivate_task(me);
        }
        // no proactive chat request is made until a chat service exists; the task only ends once the partner has no
        // owner
        Ok(())
    }
}

/// Partner HP/MP/SP recovery.
struct Recover(ActorKey);

/// `+ max(floor, (max * pct) as u32)` capped at max (f64 math).
fn regen(cur: u32, max: u32, pct: f64, floor: u32) -> u32 {
    if cur >= max {
        cur
    } else {
        cur.saturating_add(((max as f64 * pct) as u32).max(floor))
            .min(max)
    }
}

impl MapTask for Recover {
    fn name(&self) -> &str {
        "Recover"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let k = self.0;
        let alive = partner_ref(w, k).is_some_and(|p| p.online && !p.buff.test(BuffFlag::Dead));
        if !alive {
            stop(w, k, "Recover", me);
            return Ok(());
        }
        let owner = partner_ref(w, k).and_then(|p| p.owner);
        let map = partner_ref(w, k).map_or(0, |p| p.map_id);
        let healing =
            crate::world::flags::map_has_flag(w, map, lumeris_db::map::MapFlags::HEALING.0 as u32);
        let sit = owner
            .and_then(|o| w.pc(o).ok())
            .is_some_and(|p| p.motion == MotionType::SIT);
        let Some(a) = partner_mut(w, k) else {
            return Ok(());
        };
        let before = (a.hp, a.mp, a.sp);
        let b = &mut a.base;
        if healing || sit {
            let (pct, floor) = if healing { (0.05, 2) } else { (0.02, 2) };
            b.hp = regen(b.hp, b.max_hp, pct, floor);
            b.mp = regen(b.mp, b.max_mp, pct, floor);
            b.sp = regen(b.sp, b.max_sp, pct, floor);
        } else {
            let add = |cur: u32, max: u32, r: i16| {
                if r > 0 && cur < max {
                    cur.saturating_add(r as u32).min(max)
                } else {
                    cur
                }
            };
            b.hp = add(b.hp, b.max_hp, b.status.hp_recover);
            b.mp = add(b.mp, b.max_mp, b.status.mp_recover);
            b.sp = add(b.sp, b.max_sp, b.status.sp_recover);
        }
        if (b.hp, b.mp, b.sp) != before {
            broadcast(w, EventType::HpmpspUpdate, None, k, true);
        }
        Ok(())
    }
}

/// Starts `TalkAtFreeTime`, `IdleWhisper` (config-gated) and `Recover` for a summoned partner.
pub(crate) fn start_partner_tasks(w: &mut World, k: ActorKey) {
    w.add_task(
        k,
        "TalkAtFreeTime",
        Box::new(TalkAtFreeTime {
            partner: k,
            count: 0,
        }),
        50000,
        50000,
    );
    let c = cfg();
    if c.partner_ai_enabled && c.partner_ai_proactive_enabled && c.partner_ai_idle_whisper_sec > 0 {
        let ms = c.partner_ai_idle_whisper_sec.saturating_mul(1000);
        w.add_task(k, "IdleWhisper", Box::new(IdleWhisper(k)), ms, ms);
    }
    w.add_task(k, "Recover", Box::new(Recover(k)), 3000, 5000);
}

/// Possession cast (one-shot) that ends in `possession::perform`.
struct Possession {
    pc: ActorKey,
    target: Option<ActorKey>,
    pos: PossessionPosition,
    comment: String,
}

impl MapTask for Possession {
    fn name(&self) -> &str {
        "Possession"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let pc = self.pc;
        stop(w, pc, "Possession", me);
        if let Some(a) = w.resolve_mut(pc) {
            a.actor.buff.set(BuffFlag::GetReadyPossession, false);
        }
        broadcast(w, EventType::BuffChange, None, pc, true);
        super::possession::perform(
            w,
            pc,
            self.target,
            self.pos,
            &std::mem::take(&mut self.comment),
        );
        Ok(())
    }
}

pub(crate) fn start_possession(
    w: &mut World,
    pc: ActorKey,
    target: Option<ActorKey>,
    pos: PossessionPosition,
    comment: String,
    reduce: i32,
) -> bool {
    let ms = 10000 - reduce.clamp(0, 9) * 1000;
    w.add_task(
        pc,
        "Possession",
        Box::new(Possession {
            pc,
            target,
            pos,
            comment,
        }),
        ms,
        ms,
    )
    .is_some()
}

/// HP/MP/SP recovery while possessing.
struct PossessionRecover(ActorKey);

/// One stat: `cur + max * (100 + bonus) / 1000` in i64, cast to u32, capped at max.
pub fn possession_regen(cur: u32, max: u32, bonus: i64) -> u32 {
    let add = (i64::from(max) * (100 + bonus) / 1000) as u32;
    cur.wrapping_add(add).min(max)
}

impl MapTask for PossessionRecover {
    fn name(&self) -> &str {
        "PossessionRecover"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let k = self.0;
        let Ok(p) = w.pc_mut(k) else {
            w.deactivate_task(me);
            return Ok(());
        };
        if p.possession_target == 0 {
            stop(w, k, "PossessionRecover", me);
            return Ok(());
        }
        let s = &p.status;
        let (vit, mag, int) = (i64::from(p.vit), i64::from(p.mag), i64::from(p.int));
        let vit_b = vit + i64::from(s.vit_item) + i64::from(s.vit_rev);
        let mag_b = mag + i64::from(s.mag_item) + i64::from(s.mag_rev);
        let int_b = int + i64::from(s.int_item) + i64::from(s.int_rev);
        p.hp = possession_regen(p.hp, p.max_hp, vit_b / 3);
        p.mp = possession_regen(p.mp, p.max_mp, mag_b / 3);
        p.sp = possession_regen(p.sp, p.max_sp, (int_b + vit_b) / 6);
        broadcast(w, EventType::HpmpspUpdate, None, k, true);
        Ok(())
    }
}

pub(crate) fn start_possession_recover(w: &mut World, pc: ActorKey) {
    w.add_task(
        pc,
        "PossessionRecover",
        Box::new(PossessionRecover(pc)),
        10000,
        10000,
    );
}

/// Marionette duration (one-shot).
struct Marionette(ActorKey);

impl MapTask for Marionette {
    fn name(&self) -> &str {
        "Marionette"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        super::marionette::deactivate(w, self.0, false);
        stop(w, self.0, "Marionette", me);
        Ok(())
    }
}

pub(crate) fn start_marionette(w: &mut World, pc: ActorKey, ms: i32) {
    w.add_task(pc, "Marionette", Box::new(Marionette(pc)), ms, ms);
}

/// The golem's work task, run under the world lock once a minute, with the gather roll.
struct GolemTask {
    golem: ActorKey,
    counter: u32,
    next_gather: Instant,
    span: Duration,
}

/// The gather type and treasure group of a gatherer golem.
fn gather_of(t: GolemType) -> Option<(GatherType, &'static str)> {
    Some(match t {
        GolemType::Plant => (GatherType::Plant, "Gather_Plant"),
        GolemType::Mineral => (GatherType::Mineral, "Gather_Mineral"),
        GolemType::Food => (GatherType::Food, "Gather_Food"),
        GolemType::Magic => (GatherType::Magic, "Gather_Magic"),
        GolemType::TreasureBox => (GatherType::Treasurebox, "Gather_Treasurebox"),
        GolemType::Excavation => (GatherType::Excavation, "Gather_Excavation"),
        GolemType::Any => (GatherType::Any, "Gather_Any"),
        GolemType::Strange => (GatherType::Strange, "Gather_Strange"),
        _ => return None,
    })
}

fn golem_of(w: &World, k: ActorKey) -> Option<&ActorGolem> {
    match &w.resolve(k)?.actor {
        Actor::Golem(g) => Some(g),
        _ => None,
    }
}

/// One gather step of a golem.
///
/// RNG: `rnd(0, 99)` only for a marionette that cannot gather the type, then the treasure group draw when the roll
/// passes.
fn gather(w: &mut World, k: ActorKey) {
    let Some(g) = golem_of(w, k) else { return };
    let Some((ty, group)) = gather_of(g.golem_type) else { return };
    let owner = g.owner_pc.and_then(|c| w.pc_by_char.get(&c).copied());
    let Some(mario) = g.item.as_ref().and_then(|i| gd().marionettes.get(i.base_data(items()).marionette_id)) else {
        return;
    };
    let mut det = 0;
    // intentional: the check is inverted, which players can see: a marionette that can gather always reaches the
    // treasure draw, one that cannot passes 11/100 (inclusive `rnd(0, 99) <= 10`)
    if !mario.can_gather(ty) {
        det = w.rnd(0, 99); // first draw
    }
    if det > 10 {
        return;
    }
    let r = crate::world::ground_item::treasure_draw(w, group); // second draw
    let Some(t) = gd().treasure.pick(group, r) else { return };
    if t.id == 0 {
        return;
    }
    let mut item = items().new_item(t.id, true);
    item.stack = crate::combat::numcast::cast_u16(t.count);
    // a stack of 0 adds nothing
    if item.stack == 0 {
        return;
    }
    // the logged-out owner actor: its inventory goes back to the owner at the next login (`reclaim_on_login`)
    let Some(p) = owner.and_then(|o| w.pc_mut(o).ok()) else { return };
    if let Err(e) = p.inventory.add_item(ContainerType::GolemWarehouse, item, items()) {
        tracing::debug!("golem gather: {e:?}");
    }
}

impl MapTask for GolemTask {
    fn name(&self) -> &str {
        "GolemTask"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        self.counter += 1;
        if self.counter == 1440 {
            if let Some(a) = w.resolve_mut(self.golem) {
                a.actor.invisible = true;
            }
            crate::world::visibility::on_actor_visibility_change(w, self.golem);
            stop(w, self.golem, "GolemTask", me);
        }
        // the +24 h call still gathers
        if self.next_gather <= Instant::now() {
            gather(w, self.golem);
            self.next_gather += self.span;
        }
        Ok(())
    }
}

/// Starts the golem task. A map without a gather interval for the type never gathers: the task ends at +24 h,
/// before the +2 days default.
pub fn start_golem_task(w: &mut World, golem: ActorKey) {
    let now = Instant::now();
    let mut t = GolemTask { golem, counter: 0, next_gather: now + Duration::from_secs(2 * 86400), span: Duration::ZERO };
    let ty = golem_of(w, golem).and_then(|g| gather_of(g.golem_type)).map(|g| g.0);
    let map = w.resolve(golem).map_or(0, |a| a.actor.map_id);
    if let Some(ty) = ty
        && let Some(&min) = w.maps.get(&map).and_then(|m| m.info.gather_interval.get(ty as usize))
        && min > 0
    {
        t.span = Duration::from_secs(u64::from(min) * 60);
        t.next_gather = now + t.span;
    }
    w.add_task(golem, "GolemTask", Box::new(t), 60000, 60000);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn possession_recover_vit30() {
        assert_eq!(possession_regen(0, 1000, 30 / 3), 110);
        assert_eq!(possession_regen(950, 1000, 10), 1000);
    }

    #[test]
    fn recover_floor_and_cap() {
        assert_eq!(regen(10, 20, 0.05, 2), 12);
        assert_eq!(regen(990, 1000, 0.05, 2), 1000);
        assert_eq!(regen(1000, 1000, 0.05, 2), 1000);
    }
}
