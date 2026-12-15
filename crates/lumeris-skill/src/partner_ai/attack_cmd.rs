//! The partner AI attack command.

use std::time::Duration;

use lumeris_db::actor::ActorPartner;
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{ActorType, pos_x16to8, pos_y16to8};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::combat::additions::has;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::hooks::{PartnerActivity, hooks};
use lumeris_map_core::world::World;
use lumeris_map_core::world::spatial::find_free_coord;
use tokio::time::Instant;

use super::state::{AttackTask, Cmd, CmdName, CmdStatus, PartnerAiState, flag};
use super::{get_dir, len, map_actor, pos};

/// Maps a basic AI mode of a custom sheet to the runtime mode.
pub(crate) fn basic_to_runtime(m: u8) -> u8 {
    match m {
        0 => 0,
        5 => 5,
        6 => 6,
        7 => 7,
        1 => 8,
        2 => 2,
        3 => 9,
        _ => 1,
    }
}

/// The runtime AI mode: custom sheets (`ai_mode` 3 and 4) use their basic mode, mapped by `basic_to_runtime`.
pub(crate) fn runtime_mode(p: &ActorPartner) -> u8 {
    match p.ai_mode {
        3 => basic_to_runtime(p.basic_ai_mode),
        4 => basic_to_runtime(p.basic_ai_mode_2),
        m => m,
    }
}

/// Lv-1 skill test of a skill id.
fn lv1(id: u32, f: impl Fn(&lumeris_db::skill::Skill) -> bool) -> bool {
    gd().skills.get_skill(id, 1).is_some_and(|s| f(&s))
}

impl PartnerAiState {
    /// True when an active-skill cube or an attacking-event skill of the partner is a support skill.
    pub(crate) fn has_support_skill(&self, w: &World) -> bool {
        let Some(p) = self.p(w) else { return false };
        let cubes = &gd().partners.cubes;
        p.equipcubes_activeskill
            .iter()
            .filter_map(|&c| cubes.get_cube_unique_id(c))
            .any(|c| c.skill_id != 0 && lv1(c.skill_id, |s| s.support()))
            || self.mode.event_attacking.iter().any(|&(id, _)| lv1(id, |s| s.support()))
    }

    /// Whether the partner may attack now.
    pub(crate) fn can_attack(&self, w: &World) -> bool {
        let Some(a) = w.resolve(self.partner) else { return false };
        let b = &a.actor.buff;
        !(self.flag(flag::NO_ATTACK)
            || [BuffFlag::Stone, BuffFlag::Stun, BuffFlag::Frozen].iter().any(|f| b.test(*f))
            || self.has_task(w, "SkillCast"))
    }

    /// Whether the partner may use a skill now; silence refuses only magic skills (`magical`).
    pub(crate) fn can_use_skill(&self, w: &World, magical: bool) -> bool {
        let Some(a) = w.resolve(self.partner) else { return false };
        let b = &a.actor.buff;
        !((magical && b.test(BuffFlag::Silence)) || [BuffFlag::Stun, BuffFlag::Stone, BuffFlag::Frozen].iter().any(|f| b.test(*f)))
    }

    /// True when an online PC on the partner's map is among its visible actors.
    fn has_player_in_sight(&self, w: &World) -> bool {
        let Some(a) = w.resolve(self.partner) else { return false };
        let map = a.actor.map_id;
        a.actor.visible_actors.iter().any(|&id| {
            map_actor(w, map, id).and_then(|k| w.resolve(k)).is_some_and(|i| i.actor.map_id == map && i.actor.as_pc().is_some_and(|pc| pc.online))
        })
    }

    /// Stops the attack task when the command's own `dest` differs from the new target.
    fn switch_target(&mut self, w: &mut World, to: ActorKey) {
        if self.atk.dest.is_some_and(|d| d.id != to.id) && self.task_active(w) {
            self.stop_attack_task(w);
        }
    }

    /// Picks the current target from the runtime mode and the hate table.
    fn current_target(&mut self, w: &mut World) -> Option<ActorKey> {
        let p = self.p(w)?;
        let owner = p.owner.filter(|&o| w.resolve(o).is_some())?;
        let rt_mode = runtime_mode(p);
        let map = p.base.map_id;
        if rt_mode == 2 || (rt_mode == 8 && self.has_support_skill(w)) {
            return Some(owner);
        }
        let owner_id = w.resolve(owner)?.actor.actor_id;
        if (rt_mode == 0 || (5..=7).contains(&rt_mode))
            && let Some(t) = w.pc(owner).ok().and_then(|pc| pc.partner_target)
        {
            let clicked = w.resolve(t).and_then(|a| map_actor(w, map, a.actor.actor_id));
            if let Some(c) = clicked.filter(|&c| w.resolve(c).is_some_and(|a| a.actor.hp > 0 && a.actor.actor_id != owner_id)) {
                self.switch_target(w, c);
                return Some(c);
            }
            if let Ok(pc) = w.pc_mut(owner) {
                pc.partner_target = None;
            }
        }
        let master_id = Self::id_of(w, self.master);
        let (mut best_id, mut best_hate) = (ActorId(0), 0u32);
        let keys: Vec<ActorId> = self.hate.keys().copied().collect();
        for hid in keys {
            if hid.0 == 0 || hid == owner_id || Some(hid) == master_id {
                continue;
            }
            let Some(c) = map_actor(w, map, hid).and_then(|k| w.resolve(k)).filter(|c| c.actor.hp != 0 && c.actor.map_id == map) else {
                self.hate.remove(&hid);
                continue;
            };
            if matches!(c.actor.actor_type(), ActorType::Pc | ActorType::Partner | ActorType::Pet) {
                continue;
            }
            let h = self.hate.get(&hid).copied().unwrap_or(0);
            if h >= best_hate {
                best_hate = h;
                best_id = hid;
            }
        }
        if best_id.0 != 0 {
            let t = map_actor(w, map, best_id)?;
            self.switch_target(w, t);
            return Some(t);
        }
        Some(owner)
    }

    /// Scans the visible actors for the nearest reachable enemy within 1000 and adds it to the hate table. A
    /// partner's master is a PC, so there is no shadow handling; defence-war symbols are never picked.
    pub(crate) fn check_aggro(&mut self, w: &mut World) {
        self.prune_far_hate(w);
        if let Some(m) = Self::id_of(w, self.master)
            && !self.hate.contains_key(&m)
        {
            self.hate.insert(m, 1);
        }
        let Some(a) = w.resolve(self.partner) else { return };
        let (px, py, map, zombie) = (a.actor.x, a.actor.y, a.actor.map_id, a.actor.buff.test(BuffFlag::Zombie));
        let visible = a.actor.visible_actors.clone();
        let mut cands = Vec::new();
        for id in visible {
            let Some(k) = map_actor(w, map, id) else { continue };
            let Some(i) = w.resolve(k) else { continue };
            if i.actor.buff.test(BuffFlag::Transparent) || i.actor.map_id != map || has(w, k, "IAmTree") || has(w, k, "Through") || i.actor.hp == 0 {
                continue;
            }
            // a partner's master is always a PC: candidates are mobs, or for a zombie partner any actor but a PC, pet
            // or shadow
            let ty = i.actor.actor_type();
            if (!zombie && ty != ActorType::Mob) || matches!(ty, ActorType::Shadow | ActorType::Pet | ActorType::Pc) {
                continue;
            }
            if ty == ActorType::Mob
                && ((hooks().ai.state)(w, k).and_then(|s| s.master) == self.master || lumeris_map_core::combat::skill_util::is_symbol_mob(w, k))
            {
                continue;
            }
            // only a candidate within 1000 can be picked, so farther ones are never pathed
            let l = len(i.actor.x, i.actor.y, px, py);
            if l <= 1000.0 {
                cands.push((l, id, i.actor.x, i.actor.y));
            }
        }
        let Some(info) = w.maps.get(&map).map(|m| m.info) else { return };
        let from = (pos_x16to8(px, info.width), pos_y16to8(py, info.height));
        // nearest first (stable: the first visible one wins a tie); the first one with a path that reaches its cell
        cands.sort_by(|a, b| a.0.total_cmp(&b.0));
        let best = cands.into_iter().find_map(|(_, id, x, y)| {
            let to = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
            (crate::path::find_path(info, from, to).last() == Some(&to)).then_some(id)
        });
        if let Some(b) = best
            && !self.hate.contains_key(&b)
        {
            self.hate.insert(b, 20);
        }
    }

    /// One update of the attack command. RNG, in order: the custom AI, the master-combat `rnd(0, 99)` [+ pick], the
    /// skill `rnd(0, 99)` [+ pick], `find_free_coord`, `new_chase`, the in-reach `rnd(0, 99)`.
    pub(crate) fn attack_update(&mut self, w: &mut World) {
        let now = Instant::now();
        // a hated actor that is gone or beyond the 2000 chase ceiling is dropped in every mode
        self.prune_far_hate(w);
        let Some(p) = self.p(w) else { return };
        let (ai_mode, mut rt_mode) = (p.ai_mode, runtime_mode(p));
        if matches!(ai_mode, 3 | 4) {
            if self.evaluate_custom_ai(w) {
                return;
            }
            rt_mode = self.p(w).map_or(rt_mode, runtime_mode);
        }
        if self.hate.is_empty() && !self.has_player_in_sight(w) {
            self.atk.counter += 1;
            if self.atk.counter > 100 {
                lumeris_map_core::hooks::PartnerAi::pause(self, w);
                self.atk.counter = 0;
                return;
            }
        }
        let owner = self.owner(w);
        for id in self.skip_ids(w).into_iter().flatten() {
            if !self.hate.contains_key(&id) {
                self.hate.insert(id, 1);
            }
        }
        if self.has_task(w, "AutoCast") {
            self.stop_attack_task(w);
            self.atk.attacking = false;
            return;
        }
        if now.saturating_duration_since(self.last_skill_cast) >= Duration::from_secs(1)
            && let Some(o) = owner
            && w.pc(o).is_ok_and(|pc| pc.battle_status == 1)
            // RNG: master-combat gate (every tick while the owner is in battle: rate 0 still draws)
            && w.rnd(0, 99) < self.mode.event_master_combat_skill_rate
        {
            let list = self.mode.event_master_combat.clone();
            self.on_should_cast_skill(w, &list, o);
            self.last_skill_cast = now;
        }
        if self.attack.is_none() {
            self.attack = Some(AttackTask { d_actor: self.atk.dest, period: super::attack_task::calc_delay(w, self.partner), task: None });
        }
        self.atk.dest = self.current_target(w);
        let support_attacker = rt_mode == 8 && !self.has_support_skill(w);
        if (rt_mode == 0 || (5..=7).contains(&rt_mode) || support_attacker) && self.atk.dest.is_none_or(|d| Some(d) == self.master) {
            self.check_aggro(w);
            self.atk.dest = self.current_target(w);
        }
        let Some(dest) = self.atk.dest else {
            self.set_act(w, PartnerActivity::Idle);
            self.commands.remove(&CmdName::Chase);
            return;
        };
        self.set_act(w, PartnerActivity::Busy);
        self.commands.remove(&CmdName::Move);
        if let Some(a) = self.attack.as_mut() {
            a.d_actor = Some(dest);
        }
        let is_owner = |k: ActorKey| owner.is_some_and(|o| o.id == k.id);
        if now.saturating_duration_since(self.last_skill_cast) >= Duration::from_secs(10) && (!is_owner(dest) || rt_mode == 8) {
            self.skill_branch(w, rt_mode, dest, owner);
            self.last_skill_cast = now;
        }
        let dest_is_enemy = !is_owner(dest) && self.master.is_none_or(|m| m.id != dest.id);
        if self.commands.contains_key(&CmdName::Chase) {
            if !dest_is_enemy {
                self.stop_attack_task(w);
                self.atk.attacking = false;
                return;
            }
            self.commands.remove(&CmdName::Chase);
        }
        let Some(size) = self.size(w) else { return };
        let following_owner = is_owner(dest);
        // the attack range sets how close the partner gets to an enemy; it follows the owner about one cell behind
        let reach = if following_owner { super::moves::FOLLOW_STOP } else { f64::from(size * 150.0) };
        let (Some((px, py, map)), Some((dx, dy, _))) = (pos(w, self.partner), pos(w, dest)) else { return };
        let enemy_in_range = !is_owner(dest) && len(px, py, dx, dy) <= reach;
        if !enemy_in_range && !following_owner && (self.atk.x, self.atk.y) != (px, py) {
            // RNG: settle-nudge `find_free_coord`
            let (fx, fy) = find_free_coord(w, map, px, py, &[self.partner]);
            if (fx, fy) == (px, py) || self.flag(flag::RUN_AWAY) {
                (self.atk.x, self.atk.y) = (px, py);
            } else {
                let speed = w.resolve(self.partner).map_or(0, |a| a.actor.speed());
                self.move_partner(w, [fx, fy, 0], get_dir(0, 0), speed / 20, false, MoveType::RUN);
                return;
            }
        }
        if w.resolve(dest).is_some_and(|d| d.actor.hp == 0) && !is_owner(dest) {
            let id = dest.id;
            self.hate.remove(&id);
            self.stop_attack_task(w);
            self.attack = None;
            return;
        }
        let (Some((px, py, _)), Some((dx, dy, _))) = (pos(w, self.partner), pos(w, dest)) else { return };
        let d = len(px, py, dx, dy);
        if d > reach {
            let ceiling = if following_owner { 6000.0 } else { 2000.0 };
            if d >= ceiling && !following_owner {
                // an enemy beyond the chase ceiling is given up: the next tick follows the owner again
                self.hate.remove(&dest.id);
                if let Some(Ok(pc)) = owner.map(|o| w.pc_mut(o))
                    && pc.partner_target.is_some_and(|t| t.id == dest.id)
                {
                    pc.partner_target = None;
                }
                self.stop_attack_task(w);
                self.attack = None;
                return;
            }
            // an owner found unreachable is not searched for again until the held jump can run
            if following_owner && self.owner_blocked && self.owner_jump_held(w, now) {
                return;
            }
            if d < ceiling && self.attack_stun.is_none_or(|t| t < now) {
                // RNG: `new_chase` (RUN_AWAY draws only)
                let c = self.new_chase(w, dest);
                self.stop_attack_task(w);
                self.atk.attacking = false;
                if following_owner
                    && c.status == CmdStatus::Init
                    && !self.flag(flag::RUN_AWAY)
                    && self.smoke_if_unreachable(w, &c.path, c.x, c.y)
                {
                    return;
                }
                self.commands.insert(CmdName::Chase, Cmd::Walk(c));
            }
        } else {
            // intentional: `rnd(0, 99) < 100` is always true but uses one draw
            let _ = w.rnd(0, 99);
            if self.can_attack(w) {
                if is_owner(dest) {
                    return;
                }
                if !self.task_active(w) {
                    self.start_attack_task(w);
                }
                self.atk.attacking = true;
            }
        }
    }

    /// The skill choice of an attack update, by runtime mode.
    fn skill_branch(&mut self, w: &mut World, rt_mode: u8, dest: ActorKey, owner: Option<ActorKey>) {
        let rate = self.mode.event_attacking_skill_rate;
        let filtered = |s: &Self, f: fn(&lumeris_db::skill::Skill) -> bool| -> Vec<(u32, i32)> {
            s.mode.event_attacking.iter().copied().filter(|&(id, _)| lv1(id, f)).collect()
        };
        match rt_mode {
            5 | 9 => {}
            6 | 7 => {
                // RNG: skill rate
                if w.rnd(0, 99) < rate {
                    let list = filtered(self, if rt_mode == 6 { |s| s.physical() } else { |s| s.magical() });
                    if !list.is_empty() {
                        self.on_should_cast_skill(w, &list, dest);
                    }
                }
            }
            8 => {
                // RNG: skill rate
                if w.rnd(0, 99) < rate {
                    if self.has_support_skill(w) {
                        let list = filtered(self, |s| s.support());
                        if let Some(o) = owner.filter(|_| !list.is_empty()) {
                            self.on_should_cast_skill(w, &list, o);
                        }
                    } else if owner.is_none_or(|o| o.id != dest.id) {
                        let list = self.mode.event_attacking.clone();
                        self.on_should_cast_skill(w, &list, dest);
                    }
                }
            }
            _ => {
                // RNG: skill rate
                if w.rnd(0, 99) < rate {
                    let list = self.mode.event_attacking.clone();
                    self.on_should_cast_skill(w, &list, dest);
                }
            }
        }
    }
}
