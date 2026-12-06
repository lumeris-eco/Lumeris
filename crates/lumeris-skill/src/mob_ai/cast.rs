//! Mob skill casting.

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_db::skill::data::skill_flags;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::autocast;
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::skill::check_status_can_be_attacked;
use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs, SkillArg, SkillArgType};
use lumeris_map_core::hooks::hooks;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::partner::pet::{PetGrowthReason, process_pet_growth};
use lumeris_map_core::sched::MapTask;
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::spatial::get_length_d;
use tokio::time::Instant;

use super::{buff, dist, get_actor, has_task, me, ms, obj, obj_mut};

/// How `cast_skill` ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastOutcome {
    Cast,
    /// An `abort` path: the AutoCast cleanup already ran.
    Aborted,
    /// A silent return (no cleanup).
    Silent,
}

/// Whether the mob may try a skill now. RNG: world `rnd(0, 100)` when no blocking status.
pub fn can_use_skill(w: &mut World, k: ActorKey) -> bool {
    if [BuffFlag::Silence, BuffFlag::Stun, BuffFlag::Stone, BuffFlag::Frozen].iter().any(|&f| buff(w, k, f)) {
        return false;
    }
    w.rnd(0, 100) < 20
}

/// Drops a pending AutoCast and frees the mob.
fn abort_auto(w: &mut World, k: ActorKey) {
    if w.remove_task(k, "AutoCast")
        && let Ok(a) = w.actor_mut(k)
    {
        a.buff.set(BuffFlag::CannotMove, false);
    }
}

/// `arg.delay` of a mob cast.
// intentional (client-visible): `850.0f32.min(cspd as f32 / 1000.0)` caps nothing; a fast caster's negative delay
// wraps to ~4.29e9 in 0x1389 and the task's `delay as i32` due fires on the next pass
pub fn cast_delay(cast_time: i32, cspd: i32) -> u32 {
    cast_u32_f32(cast_time as f32 * (1.0f32 - 850f32.min(cspd as f32 / 1000.0)))
}

/// Casts skill `id` at level `lv` on `target_id` or the cell `(x, y)`.
pub fn cast_skill(w: &mut World, mob: ActorKey, id: u32, lv: u8, target_id: u32, x: i16, y: i16) -> CastOutcome {
    let Some(skill) = gd().skills.get_skill(id, lv) else { return CastOutcome::Silent };
    if !can_use_skill(w, mob) {
        return CastOutcome::Silent;
    }
    let Some(m) = me(w, mob) else { return CastOutcome::Silent };
    let Some(info) = w.maps.get(&m.map_id).map(|x| x.info) else { return CastOutcome::Silent };
    let mut arg = SkillArg { s_actor: m.id.0, ..Default::default() };
    if !check_status_can_be_attacked(w, mob, 2) {
        return CastOutcome::Silent;
    }
    let abort = |w: &mut World| {
        abort_auto(w, mob);
        CastOutcome::Aborted
    };
    if target_id != u32::MAX {
        let Some(d) = get_actor(w, m.map_id, lumeris_db::ids::ActorId(target_id)) else { return abort(w) };
        let Some(dm) = me(w, d) else { return abort(w) };
        if dist(&m, &dm) > f64::from(i32::from(skill.data.range).abs() * 145) {
            return abort(w);
        }
        let master = obj(w, mob).and_then(|o| o.st.master);
        let pet_owner = match w.resolve(mob).map(|a| &a.actor) {
            Some(Actor::Pet(p)) => Some(p.owner_pc),
            _ => None,
        };
        let me_or = |o: Option<ActorKey>| o.map_or(m.id.0, |k| k.id.0);
        arg.d_actor = match skill.data.target {
            2 if skill.support() => pet_owner.map_or_else(|| me_or(master), me_or),
            2 => target_id,
            1 => pet_owner.map_or(m.id.0, me_or),
            _ => u32::MAX,
        };
        if arg.d_actor != u32::MAX {
            let Some(dst) = get_actor(w, m.map_id, lumeris_db::ids::ActorId(arg.d_actor)) else { return abort(w) };
            if buff(w, dst, BuffFlag::Dead) != skill.dead_only() {
                return abort(w);
            }
        }
        if master.is_some_and(|ms| ms.id.0 == target_id) && !skill.support() {
            return abort(w);
        }
        arg.y = pos_y16to8(y, info.height);
    } else {
        arg.d_actor = u32::MAX;
        if get_length_d(m.x, m.y, x, y) > f64::from(i32::from(skill.data.cast_range) * 145) {
            return abort(w);
        }
        // intentional (client-visible): the ground cast's y cell is computed from x
        arg.y = pos_y16to8(x, info.height);
    }
    arg.x = pos_x16to8(x, info.width);
    arg.arg_type = SkillArgType::Cast;
    let cast_time = skill.data.cast_time;
    let flag = skill.data.flag;
    let (cspd, cspd_skill) = w.resolve(mob).map_or((0, 0), |a| (i32::from(a.actor.status.cspd), i32::from(a.actor.status.cspd_skill)));
    arg.delay = cast_delay(cast_time, cspd + cspd_skill);
    arg.skill = Some(skill);
    let ev = MapEventArgs::Skill(Box::new(arg));
    broadcast(w, EventType::Skill, Some(&ev), mob, false);
    let MapEventArgs::Skill(arg) = ev else { return CastOutcome::Silent };
    let mut arg = *arg;
    let target = get_actor(w, m.map_id, lumeris_db::ids::ActorId(target_id));
    (hooks().skill.mob_before_cast)(w, id, mob, target, &mut arg, lv);
    if arg.result != 0 {
        if let Some(o) = obj_mut(w, mob) {
            o.skill_ok = false;
        }
        return CastOutcome::Silent;
    }
    if cast_time > 0 {
        if flag & skill_flags::NO_INTERRUPT != 0
            && let Ok(a) = w.actor_mut(mob)
        {
            a.t_int["CanNotInterrupted"] = 1;
        }
        let delay = arg.delay as i32;
        // a SkillCast task already pending ends the cast here with `skill_ok` unchanged
        if w.add_task(mob, "SkillCast", Box::new(SkillCast { mob, arg }), delay, delay).is_none() {
            return CastOutcome::Silent;
        }
    } else {
        on_skill_cast_complete(w, mob, arg);
    }
    if let Some(o) = obj_mut(w, mob) {
        o.skill_ok = true;
    }
    CastOutcome::Cast
}

/// Finishes a mob cast: runs the skill on its target (or the mob), then broadcasts SKILL and the effect.
pub fn on_skill_cast_complete(w: &mut World, mob: ActorKey, mut arg: SkillArg) {
    if let Some(o) = obj_mut(w, mob)
        && o.mode.is_an_ai
    {
        o.cannot_attack = Instant::now() + ms(o.skill_delay);
        o.skill_delay = 0;
    }
    let map = w.resolve(mob).map_or(0, |a| a.actor.map_id);
    if arg.d_actor != u32::MAX {
        if let Some(d) = get_actor(w, map, lumeris_db::ids::ActorId(arg.d_actor)) {
            arg.arg_type = SkillArgType::Active;
            (hooks().skill.skill_cast)(w, mob, d, &mut arg);
        }
    } else {
        arg.arg_type = SkillArgType::Active;
        (hooks().skill.skill_cast)(w, mob, mob, &mut arg);
    }
    if matches!(w.resolve(mob).map(|a| &a.actor), Some(Actor::Pet(_))) {
        process_pet_growth(w, mob, PetGrowthReason::UseSkill);
    }
    let effect = arg.skill.as_ref().map_or(0, |s| s.data.effect);
    let (d, x, y) = (arg.d_actor, arg.x, arg.y);
    let ev = MapEventArgs::Skill(Box::new(arg));
    broadcast(w, EventType::Skill, Some(&ev), mob, false);
    if effect != 0 {
        let e = MapEventArgs::Effect(EffectArg { actor_id: d, effect_id: effect, x, y, ..Default::default() });
        broadcast(w, EventType::ShowEffect, Some(&e), mob, false);
    }
    if let MapEventArgs::Skill(arg) = &ev {
        autocast::on_cast_complete(w, mob, arg);
    }
}

/// The pending cast of a mob (due = period = `arg.delay as i32`, single shot). It takes no lock of its own.
struct SkillCast {
    mob: ActorKey,
    arg: SkillArg,
}

impl MapTask for SkillCast {
    fn name(&self) -> &str {
        "SkillCast"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        if let Ok(rt) = w.actor_rt_mut(self.mob) {
            rt.tasks.remove("SkillCast");
        }
        on_skill_cast_complete(w, self.mob, std::mem::take(&mut self.arg));
        if let Ok(a) = w.actor_mut(self.mob) {
            a.t_int["CanNotInterrupted"] = 0;
        }
        w.deactivate_task(me);
        Ok(())
    }
}

/// `true` while the mob has a pending SkillCast.
pub fn casting(w: &World, k: ActorKey) -> bool {
    has_task(w, k, "SkillCast")
}
