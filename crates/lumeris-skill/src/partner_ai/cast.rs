//! Partner skill casting: the weighted skill pick, `cast_skill`, `cast_complete` and the partner `SkillCast` task.

use std::time::Duration;

use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::numcast::{cast_u32, cast_u32_f32};
use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs, SkillArg, SkillArgType};
use lumeris_map_core::hooks::hooks;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::sched::MapTask;
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;
use tokio::time::Instant;

use super::state::PartnerAiState;
use super::{after, len, map_actor, pos, with_ai};

const NO_TARGET: u32 = 0xFFFF_FFFF;

/// The first entry whose running weight sum reaches `r` (`r <= sum`).
pub(crate) fn weighted_pick(list: &[(u32, i32)], r: i32) -> Option<u32> {
    let mut det = 0i32;
    list.iter().find(|(_, wt)| {
        det = det.wrapping_add(*wt);
        r <= det
    })
    .map(|e| e.0)
}

/// `max(0, cast_time * (1 - cspd / 1000))`, computed in f32.
pub(crate) fn cast_ms(cast_time: i32, cspd: i16) -> f32 {
    (cast_time as f32 * (1.0f32 - f32::from(cspd) / 1000.0f32)).max(0.0)
}

/// The partner's pending cast (due = period = `arg.delay`).
struct PartnerSkillCast {
    partner: ActorKey,
    arg: Option<SkillArg>,
}

impl MapTask for PartnerSkillCast {
    fn name(&self) -> &str {
        "SkillCast"
    }

    /// Finishes the cast once. It takes no lock of its own, so an error cannot leave one held.
    fn call(&mut self, w: &mut World, _me: TaskId) -> HResult {
        w.remove_task(self.partner, "SkillCast");
        if let Some(arg) = self.arg.take() {
            with_ai(w, self.partner, |ai, w| ai.on_skill_cast_complete(w, arg));
        }
        Ok(())
    }
}

impl PartnerAiState {
    /// Casts a weighted pick from `list` on `target`. RNG: `rnd(0, total)` inclusive.
    pub(crate) fn on_should_cast_skill(&mut self, w: &mut World, list: &[(u32, i32)], target: ActorKey) {
        if self.has_task(w, "SkillCast") || list.is_empty() {
            return;
        }
        let total = list.iter().fold(0i32, |s, (_, r)| s.wrapping_add(*r));
        // RNG: weighted pick
        let r = w.rnd(0, total);
        if let Some(id) = weighted_pick(list, r).filter(|&id| id != 0)
            && let Some((x, y, _)) = pos(w, target)
        {
            let tid = w.resolve(target).map_or(0, |a| a.actor.actor_id.0);
            self.cast_skill(w, id, 1, tid, x, y, false);
        }
    }

    /// Drops a pending AutoCast and frees the partner on a refused chained cast (no packet).
    fn end_auto_cast(&mut self, w: &mut World) {
        if w.remove_task(self.partner, "AutoCast")
            && let Some(a) = w.resolve_mut(self.partner)
        {
            a.actor.buff.set(BuffFlag::CannotMove, false);
        }
    }

    /// Casts skill `id` at level `lv` on `target` or the cell `(x, y)`; `force_target` keeps a support skill on
    /// `target` instead of the master.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn cast_skill(&mut self, w: &mut World, id: u32, lv: u8, target: u32, x: i16, y: i16, force_target: bool) {
        let now = Instant::now();
        let Some(skill) = gd().skills.get_skill(id, lv) else { return };
        if !self.can_use_skill(w) || self.has_task(w, "SkillCast") || self.attack_stun.is_some_and(|t| t > now) {
            return;
        }
        if let Some(&t) = self.skill_cd.get(&id) {
            if t > now {
                return;
            }
            self.skill_cd.remove(&id);
        }
        let Some(a) = w.resolve_mut(self.partner) else { return };
        let p = &mut a.actor;
        let (smp, ssp) = (u32::from(skill.data.mp), u32::from(skill.data.sp));
        if p.max_mp > 0 || p.max_sp > 0 {
            if smp > p.mp || ssp > p.sp {
                return;
            }
            if smp > 0 || ssp > 0 {
                // intentional (client-visible MP): paid before the target checks, never refunded
                p.mp -= smp;
                p.sp -= ssp;
                broadcast(w, EventType::HpmpspUpdate, None, self.partner, true);
            }
        }
        let Some((px, py, map)) = pos(w, self.partner) else { return };
        let Some(info) = w.maps.get(&map).map(|m| m.info) else { return };
        let cspd = w.resolve(self.partner).map_or(0, |a| a.actor.status.cspd);
        let mut arg = SkillArg { s_actor: w.resolve(self.partner).map_or(0, |a| a.actor.actor_id.0), ..SkillArg::default() };
        if target != NO_TARGET {
            let Some((dx, dy, _)) = map_actor(w, map, ActorId(target)).and_then(|k| pos(w, k)) else {
                self.end_auto_cast(w);
                return;
            };
            let range = i32::from(skill.data.range);
            if !(len(px, py, dx, dy) <= f64::from(range * 145) || range == -1) {
                self.end_auto_cast(w);
                return;
            }
            let me = w.resolve(self.partner).map_or(0, |a| a.actor.actor_id.0);
            arg.d_actor = match skill.data.target {
                2 if skill.support() && !force_target => PartnerAiState::id_of(w, self.master).map(|i| i.0).unwrap_or(me),
                2 => target,
                1 => me,
                _ => NO_TARGET,
            };
            if arg.d_actor != NO_TARGET {
                let dead = map_actor(w, map, ActorId(arg.d_actor)).and_then(|k| w.resolve(k)).map(|d| d.actor.buff.test(BuffFlag::Dead));
                if dead.is_none_or(|dead| dead != skill.dead_only()) {
                    self.end_auto_cast(w);
                    return;
                }
            }
            if PartnerAiState::id_of(w, self.master).map(|i| i.0) == Some(target) && !skill.support() {
                self.end_auto_cast(w);
                return;
            }
            arg.delay = cast_u32_f32(cast_ms(skill.data.cast_time, cspd));
        } else {
            arg.d_actor = NO_TARGET;
            if len(px, py, x, y) > f64::from(u32::from(skill.data.cast_range) * 145) {
                self.end_auto_cast(w);
                return;
            }
            arg.delay = cast_u32(skill.data.cast_time);
        }
        arg.x = pos_x16to8(x, info.width);
        arg.y = pos_y16to8(y, info.height);
        arg.arg_type = SkillArgType::Cast;
        arg.skill = Some(skill.clone());
        broadcast(w, EventType::Skill, Some(&MapEventArgs::Skill(Box::new(arg.clone()))), self.partner, false);
        let c = cast_ms(skill.data.cast_time, cspd);
        let hold = (f64::from(c) + f64::from(skill.data.delay)).max(300.0);
        self.attack_stun = Some(after(now, hold));
        if skill.data.cast_time > 0 {
            let d = map_actor(w, map, ActorId(target));
            (hooks().skill.mob_before_cast)(w, id, self.partner, d, &mut arg, lv);
            if arg.delay == 0 {
                arg.delay = cast_u32_f32(c);
                arg.arg_type = SkillArgType::Cast;
            }
            let delay = i32::try_from(arg.delay).unwrap_or(i32::MAX);
            w.add_task(self.partner, "SkillCast", Box::new(PartnerSkillCast { partner: self.partner, arg: Some(arg) }), delay, delay);
        } else {
            self.cast_complete(w, arg);
        }
        let cd = if skill.support() { 30_000 } else { 1500 };
        self.skill_cd.insert(id, now + Duration::from_millis(cd));
    }

    /// Finishes a partner cast: runs the skill on its target (or the partner), then broadcasts SKILL and the effect.
    pub(crate) fn cast_complete(&mut self, w: &mut World, mut arg: SkillArg) {
        let now = Instant::now();
        if self.mode.is_an_ai {
            self.cannot_attack = after(now, f64::from(self.skill_delay));
            self.skill_delay = 0;
        }
        let map = pos(w, self.partner).map_or(0, |p| p.2);
        if arg.d_actor != NO_TARGET {
            if let Some(d) = map_actor(w, map, ActorId(arg.d_actor)) {
                arg.arg_type = SkillArgType::Active;
                lumeris_map_core::combat::skill::skill_cast(w, self.partner, d, &mut arg);
            }
        } else {
            arg.arg_type = SkillArgType::Active;
            lumeris_map_core::combat::skill::skill_cast(w, self.partner, self.partner, &mut arg);
        }
        // intentional: sent even when the target was gone
        broadcast(w, EventType::Skill, Some(&MapEventArgs::Skill(Box::new(arg.clone()))), self.partner, false);
        let (effect, delay) = arg.skill.as_ref().map_or((0, 0), |s| (s.data.effect, s.data.delay));
        if effect != 0 {
            let e = EffectArg { actor_id: arg.d_actor, effect_id: effect, x: arg.x, y: arg.y, ..EffectArg::default() };
            broadcast(w, EventType::ShowEffect, Some(&MapEventArgs::Effect(e)), self.partner, false);
        }
        self.attack_stun = Some(after(now, f64::from(if delay > 0 { delay } else { 500 })));
        lumeris_map_core::combat::autocast::on_cast_complete(w, self.partner, &arg);
    }
}

