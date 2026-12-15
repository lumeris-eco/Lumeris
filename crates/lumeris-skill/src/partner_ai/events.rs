//! The AI side of the partner event handlers. The `AiHooks` bodies (`mob_ai::hooks_impl`) call the four `pub fn`s
//! below for `HandlerKind::Partner` viewers. The actor part (`visible_actors`, speed) always runs; the AI part is
//! skipped while the AI is taken out of its slot by an outer `with_partner_ai` call (no re-entry).

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs, SkillArg};
use lumeris_map_core::hooks::{PartnerActivity, PartnerAi, hooks};
use lumeris_map_core::partner::with_partner_ai;
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;

use super::map_actor;
use super::state::{PartnerAiState, flag};

fn owner_id(w: &World, me: ActorKey) -> Option<ActorId> {
    let o = w.resolve(me)?.actor.as_partner()?.owner?;
    w.resolve(o).map(|a| a.actor.actor_id)
}

/// Adds a newly visible actor to `visible_actors`; when it is the owner, it also enters the hate table with 1.
pub fn on_actor_appears(w: &mut World, me: ActorKey, a: ActorKey) {
    let Some(id) = w.resolve(a).map(|x| x.actor.actor_id) else { return };
    if let Some(p) = w.resolve_mut(me)
        && !p.actor.visible_actors.contains(&id)
    {
        p.actor.visible_actors.push(id);
    }
    if owner_id(w, me) == Some(id) {
        with_partner_ai(w, me, |ai, _| {
            let h = ai.hate_mut();
            if !h.contains_key(&id) {
                h.insert(id, 1);
            }
        });
    }
}

/// Drops a vanished actor from `visible_actors`; a PC other than the owner also leaves the hate table.
pub fn on_actor_disappears(w: &mut World, me: ActorKey, a: ActorKey) {
    let Some((id, pc)) = w.resolve(a).map(|x| (x.actor.actor_id, x.actor.actor_type() == ActorType::Pc)) else { return };
    if let Some(p) = w.resolve_mut(me) {
        p.actor.visible_actors.retain(|&v| v != id);
    }
    if pc && owner_id(w, me) != Some(id) {
        with_partner_ai(w, me, |ai, _| {
            ai.hate_mut().remove(&id);
        });
    }
}

/// Dispatches SKILL, ATTACK and speed-update events that reach a partner; every other event does nothing.
pub fn on_map_event(w: &mut World, ev: EventType, me: ActorKey, a: ActorKey, arg: Option<&MapEventArgs>) {
    let skill = match arg {
        Some(MapEventArgs::Skill(s)) => Some(s.as_ref()),
        _ => None,
    };
    match (ev, skill) {
        (EventType::Skill, Some(s)) => {
            with_partner_ai(w, me, |ai, w| ai.on_seen_skill_use(w, s));
        }
        (EventType::Attack, Some(s)) => {
            with_partner_ai(w, me, |ai, w| ai.on_attack(w, a, s));
        }
        (EventType::SpeedUpdate, _) => speed_change(w, me, a),
        _ => {}
    }
}

/// Copies the owner's new speed to the partner; speed changes of any other actor are ignored.
fn speed_change(w: &mut World, me: ActorKey, mover: ActorKey) {
    let Some(p) = w.resolve(me).and_then(|x| x.actor.as_partner()) else { return };
    if p.owner.is_none_or(|o| o.id != mover.id) {
        return;
    }
    let Some(s) = w.resolve(mover).map(|m| m.actor.speed()) else { return };
    if let Some(p) = w.resolve_mut(me)
        && p.actor.speed() != s
    {
        p.actor.set_speed(s);
    }
}

/// On delete: clears `visible_actors` and pauses the AI.
pub fn on_delete(w: &mut World, me: ActorKey) {
    if let Some(p) = w.resolve_mut(me) {
        p.actor.visible_actors.clear();
    }
    with_partner_ai(w, me, |ai, w| ai.pause(w));
}

impl PartnerAiState {
    fn reactive(&self, w: &World) -> bool {
        matches!(self.ai_mode(w), 0 | 1 | 3..=7)
    }

    /// The owner attacked `target`: a living mob enters the hate table with 10, then the AI starts (if not active) and
    /// wakes. The caller has already set `owner.partner_target`.
    pub(crate) fn master_attack(&mut self, w: &mut World, target: ActorKey) {
        if self.master.is_none_or(|m| self.owner(w).is_none_or(|o| o.id != m.id)) || !self.reactive(w) {
            return;
        }
        let Some(t) = w.resolve(target).filter(|t| t.actor.actor_type() == ActorType::Mob && t.actor.hp > 0) else { return };
        let id = t.actor.actor_id;
        if !self.hate.contains_key(&id) {
            self.hate.insert(id, 10);
        }
        if !self.activated {
            // `start` clears the hate table: only `partner_target` survives
            self.start(w);
        }
        self.wake_now(w);
    }

    /// An attack hit the master: the attacker gains hate and the AI turns busy; the swing is then also handled as a
    /// seen skill use.
    pub(crate) fn attacked_master(&mut self, w: &mut World, attacker: ActorKey, arg: &SkillArg) {
        if let Some(m) = self.master
            && self.reactive(w)
            && attacker.id != m.id
            && arg.affected_actors.iter().any(|a| a.id == m.id)
            && let Some(aid) = w.resolve(attacker).map(|a| a.actor.actor_id)
        {
            // intentional: the hate comes from `hp[0]`, not from the master's entry
            let hp = arg.hp.first().copied().unwrap_or(1);
            let v = hp.unsigned_abs().max(1);
            match self.hate.get_mut(&aid) {
                Some(h) => *h = h.wrapping_add(v),
                None => {
                    self.hate.insert(aid, v);
                }
            }
            if !self.activated {
                self.start(w);
            }
            self.set_act(w, PartnerActivity::Busy);
            self.wake_now(w);
        }
        // intentional: a swing at the master is handled twice (here, and again when the swing is broadcast)
        self.seen_skill_use(w, arg);
    }

    /// A hit on the partner itself: the attacker gains hate in every runtime mode but follow (2), which never fights.
    /// Mode 9 reacts only here, never to a hit on the master.
    pub(crate) fn self_attacked(&mut self, w: &mut World, attacker: ActorKey, damage: i32) {
        let skip = self.skip_ids(w);
        let attacker_id = w.resolve(attacker).map(|a| a.actor.actor_id);
        if self.p(w).is_none_or(|p| super::attack_cmd::runtime_mode(p) == 2) || attacker_id.is_none() || skip.contains(&attacker_id) {
            return;
        }
        // a mob of the same master (the owner's summon) is never hated: the partner would chase it and never swing
        let mob = w.resolve(attacker).is_some_and(|a| a.actor.actor_type() == ActorType::Mob);
        if mob && self.master.is_some() && (hooks().ai.state)(w, attacker).and_then(|s| s.master) == self.master {
            return;
        }
        self.on_attacked(w, attacker, damage);
    }

    /// Reacts to a skill seen near the partner: hits on the master add hate, and the HATE_HEAL / HATE_MAGIC flags add
    /// hate for support and magic skills cast by PCs.
    pub(crate) fn seen_skill_use(&mut self, w: &mut World, arg: &SkillArg) {
        let Some(map) = w.resolve(self.partner).map(|a| a.actor.map_id) else { return };
        let src = |w: &World| map_actor(w, map, ActorId(arg.s_actor));
        if let Some(m) = self.master
            && self.reactive(w)
        {
            for (i, a) in arg.affected_actors.iter().enumerate() {
                if a.id != m.id {
                    continue;
                }
                let Some(s) = src(w) else { continue };
                // intentional: an `arg.hp` shorter than the affected list ends the handler here
                let Some(&hp) = arg.hp.get(i) else { return };
                self.on_attacked(w, s, hp);
                if self.hate.len() == 1 {
                    self.send_aggro_effect(w);
                }
            }
        }
        let a = src(w);
        let a_pc = a.and_then(|k| w.resolve(k)).is_some_and(|x| x.actor.actor_type() == ActorType::Pc);
        let hate_heal = self.flag(flag::HATE_HEAL);
        if hate_heal
            && let Some(a) = a
            && let Some(s) = arg.skill.as_ref()
            && !self.hate.is_empty()
            && s.support()
            && a_pc
        {
            let dmg = arg.hp.iter().fold(0i32, |d, &h| d.wrapping_sub(h));
            if dmg > 0 {
                self.on_attacked(w, a, dmg);
            }
        }
        if let Some(s) = arg.skill.as_ref() {
            if s.support() && !hate_heal {
                // intentional: a support skill whose caster is gone ends the handler here
                if a.is_none() {
                    return;
                }
            } else if s.data.id == 3055 {
                let d = map_actor(w, map, ActorId(arg.d_actor));
                if a.is_none() || (a_pc && d.is_none()) {
                    return;
                }
            }
        }
        if self.flag(flag::HATE_MAGIC)
            && let Some(a) = a
            && arg.skill.as_ref().is_some_and(|s| s.magical())
            && a_pc
        {
            // unlike the HATE_HEAL branch, there is no non-empty hate gate, so the aggro effect can show here
            if self.hate.is_empty() {
                self.send_aggro_effect(w);
            }
            let v = w.resolve(self.partner).map_or(0, |p| p.actor.max_hp / 10);
            self.on_attacked(w, a, lumeris_map_core::combat::numcast::cast_i32_u32(v));
        }
    }

    /// Adds hate for `damage` (at least 1) from `s`, starting the AI if needed and marking it busy. Skill 612 adds 10%
    /// per level; `nooheito_rate` lowers and `hatred_up_rate` raises the amount.
    pub(crate) fn on_attacked(&mut self, w: &mut World, s: ActorKey, damage: i32) {
        if w.resolve(self.partner).is_none_or(|p| p.actor.buff.test(BuffFlag::Dead)) {
            return;
        }
        if !self.activated {
            self.start(w);
        }
        let Some(sa) = w.resolve(s) else { return };
        if s.id == self.partner.id {
            return;
        }
        let mut tmp = damage.unsigned_abs();
        if let Some(pc) = sa.actor.as_pc() {
            if let Some(sk) = pc.skills2.get(&612) {
                tmp = tmp.wrapping_add(lumeris_map_core::combat::numcast::cast_u32_f32(tmp as f32 * (0.1f32 * f32::from(sk.level))));
            }
            // intentional: `rate / 100` is integer division of a byte, so a rate below 100 has no effect
            let (no, up) = (u32::from(pc.status.nooheito_rate), u32::from(pc.status.hatred_up_rate));
            if no > 0 {
                tmp = tmp.wrapping_sub(tmp.wrapping_mul(no / 100));
            }
            if up > 0 {
                tmp = tmp.wrapping_add(tmp.wrapping_mul(up / 100));
            }
        }
        let tmp = tmp.max(1);
        let id = sa.actor.actor_id;
        match self.hate.get_mut(&id) {
            Some(h) => *h = h.wrapping_add(tmp),
            None => {
                self.hate.insert(id, tmp);
            }
        }
        if self.activity != PartnerActivity::Busy {
            self.set_act(w, PartnerActivity::Busy);
        }
        self.wake_now(w);
    }

    /// Shows effect 4539 on the partner to the actors around it, not to the partner itself.
    fn send_aggro_effect(&self, w: &mut World) {
        let Some(id) = w.resolve(self.partner).map(|a| a.actor.actor_id.0) else { return };
        let e = EffectArg { actor_id: id, effect_id: 4539, ..EffectArg::default() };
        broadcast(w, EventType::ShowEffect, Some(&MapEventArgs::Effect(e)), self.partner, false);
    }
}
