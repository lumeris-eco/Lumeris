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
    /// `target` instead of the master (custom AI). True when the cast started; a refused cast costs nothing.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn cast_skill(&mut self, w: &mut World, id: u32, lv: u8, target: u32, x: i16, y: i16, force_target: bool) -> bool {
        let now = Instant::now();
        let Some(skill) = gd().skills.get_skill(id, lv) else { return false };
        if !self.can_use_skill(w, skill.magical()) || self.has_task(w, "SkillCast") || self.attack_stun.is_some_and(|t| t > now) {
            return false;
        }
        if let Some(&t) = self.skill_cd.get(&id) {
            if t > now {
                return false;
            }
            self.skill_cd.remove(&id);
        }
        let Some(a) = w.resolve(self.partner) else { return false };
        let (smp, ssp) = (u32::from(skill.data.mp), u32::from(skill.data.sp));
        let pays = a.actor.max_mp > 0 || a.actor.max_sp > 0;
        if pays && (smp > a.actor.mp || ssp > a.actor.sp) {
            return false;
        }
        let Some((px, py, map)) = pos(w, self.partner) else { return false };
        let Some(info) = w.maps.get(&map).map(|m| m.info) else { return false };
        let cspd = w.resolve(self.partner).map_or(0, |a| a.actor.status.cspd);
        let mut arg = SkillArg { s_actor: w.resolve(self.partner).map_or(0, |a| a.actor.actor_id.0), ..SkillArg::default() };
        if target != NO_TARGET {
            if map_actor(w, map, ActorId(target)).and_then(|k| pos(w, k)).is_none() {
                self.end_auto_cast(w);
                return false;
            }
            let me = w.resolve(self.partner).map_or(0, |a| a.actor.actor_id.0);
            arg.d_actor = match skill.data.target {
                2 if skill.support() && !force_target => PartnerAiState::id_of(w, self.master).map(|i| i.0).unwrap_or(me),
                2 => target,
                1 => me,
                _ => NO_TARGET,
            };
            // the range is measured to the actor that receives the skill (the master of a redirected support skill)
            let to = if arg.d_actor != NO_TARGET && arg.d_actor != me { arg.d_actor } else { target };
            let range = i32::from(skill.data.range);
            let in_range = map_actor(w, map, ActorId(to)).and_then(|k| pos(w, k)).is_some_and(|(dx, dy, _)| len(px, py, dx, dy) <= f64::from(range * 145));
            if !(in_range || range == -1) {
                self.end_auto_cast(w);
                return false;
            }
            if arg.d_actor != NO_TARGET {
                let dead = map_actor(w, map, ActorId(arg.d_actor)).and_then(|k| w.resolve(k)).map(|d| d.actor.buff.test(BuffFlag::Dead));
                if dead.is_none_or(|dead| dead != skill.dead_only()) {
                    self.end_auto_cast(w);
                    return false;
                }
            }
            if PartnerAiState::id_of(w, self.master).map(|i| i.0) == Some(target) && !skill.support() {
                self.end_auto_cast(w);
                return false;
            }
            arg.delay = cast_u32_f32(cast_ms(skill.data.cast_time, cspd));
        } else {
            arg.d_actor = NO_TARGET;
            if len(px, py, x, y) > f64::from(u32::from(skill.data.cast_range) * 145) {
                self.end_auto_cast(w);
                return false;
            }
            arg.delay = cast_u32(skill.data.cast_time);
        }
        // the cost is paid once every check passed: a refused cast keeps the MP/SP
        if pays
            && (smp > 0 || ssp > 0)
            && let Some(a) = w.resolve_mut(self.partner)
        {
            a.actor.mp -= smp;
            a.actor.sp -= ssp;
            broadcast(w, EventType::HpmpspUpdate, None, self.partner, true);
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
        // a custom-AI rule is paced by its own reuse time: only the skill's own cooldown applies there
        let cd = if force_target { u64::try_from(skill.data.single_cd).unwrap_or(0) } else if skill.support() { 30_000 } else { 1500 };
        self.skill_cd.insert(id, now + Duration::from_millis(cd));
        true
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

