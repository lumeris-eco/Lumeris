//! Custom AI sheets, `ai_mode` 3 and 4.

use std::collections::BTreeMap;

use lumeris_db::actor::ActorPartner;
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::ActorType;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::partner::cube::{ActCube, PartnerCubeType};
use lumeris_map_core::combat::numcast::{cast_i16_f64, cast_i32_f32};
use lumeris_map_core::world::World;
use tokio::time::Instant;

use super::state::{Cmd, CmdName, PartnerAiState};
use super::{after, len, map_actor, pos};

/// The reach of custom-AI skills and enemy picks.
const CUSTOM_RANGE: f64 = 1500.0;

/// `cur * 100 <= t * max` (or `>=`): u32 math that wraps; never true for `max == 0`.
fn pct(cur: u32, max: u32, t: i32, le: bool) -> bool {
    if max == 0 {
        return false;
    }
    let (a, b) = (cur.wrapping_mul(100), lumeris_map_core::combat::numcast::cast_u32(t).wrapping_mul(max));
    if le { a <= b } else { a >= b }
}

/// The custom-AI evaluation interval: `2000 - (2000 * aspd * 0.001)` ms, at least 500.
pub(crate) fn eval_interval(aspd: i16) -> i32 {
    (2000 - cast_i32_f32((2000 * i32::from(aspd)) as f32 * 0.001f32)).max(500)
}

/// Rule cooldown in seconds: `max(2, max(user interval, (cast + delay + single_cd) / 1000))`.
pub(crate) fn rule_gap(user: f64, skill: Option<(i32, i32, i32)>) -> f64 {
    let skill_gap = skill.map_or(0.0, |(c, d, s)| f64::from(c.wrapping_add(d).wrapping_add(s)) / 1000.0);
    2.0f64.max(user.max(skill_gap))
}

/// The sheet of `ai_mode` 4 (`_2`) or 3.
struct Sheet<'a> {
    conditions: &'a BTreeMap<u8, u16>,
    reactions: &'a BTreeMap<u8, u16>,
    intervals: &'a BTreeMap<u8, u16>,
    states: &'a BTreeMap<u8, bool>,
}

/// The enabled `(slot, condition, reaction, user interval)` rules of the active sheet.
pub(crate) fn custom_rules(p: &ActorPartner) -> Vec<(u8, u16, u16, f64)> {
    let s = if p.ai_mode == 4 {
        Sheet { conditions: &p.ai_conditions_2, reactions: &p.ai_reactions_2, intervals: &p.ai_intervals_2, states: &p.ai_states_2 }
    } else {
        Sheet { conditions: &p.ai_conditions, reactions: &p.ai_reactions, intervals: &p.ai_intervals, states: &p.ai_states }
    };
    // rules run in ascending slot order, also after a reload
    s.conditions
        .iter()
        // security: a rule whose cubes were deleted (c-partner-cube-delete) never fires
        .filter(|&(slot, c)| *c != 0 && s.states.get(slot) != Some(&false) && p.equipcubes_condition.contains(c))
        .filter_map(|(&slot, &c)| {
            let r = *s.reactions.get(&slot).filter(|&&r| r != 0)?;
            if !p.equipcubes_action.contains(&r) && !p.equipcubes_activeskill.contains(&r) {
                return None;
            }
            let user = s.intervals.get(&slot).filter(|&&i| i > 0).map_or(0.0, |&i| f64::from(i));
            Some((slot, c, r, user))
        })
        .collect()
}

impl PartnerAiState {
    /// Runs the first ready rule whose condition holds; true when its reaction fired. RNG: the reaction's draws.
    pub(crate) fn evaluate_custom_ai(&mut self, w: &mut World) -> bool {
        let now = Instant::now();
        let Some(p) = self.p(w) else { return false };
        if p.base.buff.test(BuffFlag::Dead) || !self.can_use_skill(w) || self.has_task(w, "SkillCast") || self.attack_stun.is_some_and(|t| t > now) {
            return false;
        }
        self.prune_far_hate(w);
        if self.next_custom_eval.is_some_and(|t| now < t) {
            return false;
        }
        let Some(p) = self.p(w) else { return false };
        self.next_custom_eval = Some(after(now, f64::from(eval_interval(p.base.status.aspd))));
        let two = p.ai_mode == 4;
        let rules = custom_rules(p);
        let cubes = &gd().partners.cubes;
        for (slot, c, r, user) in rules {
            let cd_slot = if two { slot.wrapping_add(10) } else { slot };
            if self.rule_next.get(&cd_slot).is_some_and(|&t| t > Instant::now()) {
                continue;
            }
            let (Some(cond), Some(react)) = (cubes.get_cube_unique_id(c), cubes.get_cube_unique_id(r)) else { continue };
            if !self.check_condition(w, cond) {
                continue;
            }
            let Some(target) = self.resolve_target(w, cond.parameter2) else { continue };
            let s = gd().skills.get_skill(react.skill_id, 1).filter(|_| react.skill_id != 0);
            let gap = rule_gap(user, s.map(|k| (k.data.cast_time, k.data.delay, k.data.single_cd)));
            self.rule_next.insert(cd_slot, after(Instant::now(), gap * 1000.0));
            if self.fire_reaction(w, react, target) {
                return true;
            }
            self.rule_next.insert(cd_slot, after(Instant::now(), 1000.0));
        }
        false
    }

    /// The HP/SP/MP percentage condition of a rule cube (partner, owner or enemy).
    pub(crate) fn check_condition(&mut self, w: &World, cond: &ActCube) -> bool {
        let t = cond.parameter1;
        let hms = |k: Option<ActorKey>| w.resolve(k?).map(|a| ([a.actor.hp, a.actor.sp, a.actor.mp], [a.actor.max_hp, a.actor.max_sp, a.actor.max_mp]));
        let (target, i, le) = match cond.action_id {
            1..=3 => (Some(self.partner), cond.action_id - 1, true),
            4..=6 => (self.owner(w), cond.action_id - 4, true),
            7..=9 => (Some(self.partner), cond.action_id - 7, false),
            10..=12 => (self.owner(w), cond.action_id - 10, false),
            13 | 15 => (self.enemy(w, false), 0, cond.action_id == 13),
            14 | 16 => (self.enemy(w, true), 0, cond.action_id == 14),
            _ => return false,
        };
        let i = usize::try_from(i).unwrap_or(0);
        hms(target).is_some_and(|(cur, max)| pct(cur[i], max[i], t, le))
    }

    /// The target of a rule: the owner (1, 4), an enemy (3) or the partner.
    fn resolve_target(&mut self, w: &World, t: i32) -> Option<ActorKey> {
        match t {
            1 | 4 => self.owner(w).filter(|&o| w.resolve(o).is_some()),
            3 => self.enemy(w, false),
            _ => Some(self.partner),
        }
    }

    /// The enemy target: the owner's partner target (`from_master`), else the nearest hated enemy within
    /// `CUSTOM_RANGE`; with `from_master` and no enemy, the partner itself.
    fn enemy(&self, w: &World, from_master: bool) -> Option<ActorKey> {
        let (px, py, map) = pos(w, self.partner)?;
        if from_master
            && let Some(t) = self.owner(w).and_then(|o| w.pc(o).ok()).and_then(|pc| pc.partner_target)
            && let Some(t) = w.resolve(t).and_then(|a| map_actor(w, map, a.actor.actor_id))
            && w.resolve(t).is_some_and(|a| a.actor.hp > 0)
        {
            return Some(t);
        }
        let skip = self.skip_ids(w);
        let mut best: Option<(f64, ActorId)> = None;
        for &hid in self.hate.keys() {
            if hid.0 == 0 || skip.contains(&Some(hid)) {
                continue;
            }
            let Some(c) = map_actor(w, map, hid).and_then(|k| w.resolve(k)) else { continue };
            if c.actor.hp == 0 || c.actor.map_id != map || matches!(c.actor.actor_type(), ActorType::Pc | ActorType::Partner | ActorType::Pet) {
                continue;
            }
            let d = len(px, py, c.actor.x, c.actor.y);
            if d <= CUSTOM_RANGE && best.is_none_or(|(b, _)| d < b) {
                best = Some((d, hid));
            }
        }
        match best {
            Some((_, id)) => map_actor(w, map, id),
            None => from_master.then_some(self.partner),
        }
    }

    /// Fires a rule's reaction cube (active skill or action) on `target`.
    fn fire_reaction(&mut self, w: &mut World, react: &ActCube, mut target: ActorKey) -> bool {
        let kind = react.kind();
        let is_mob = |w: &World, k: ActorKey| w.resolve(k).is_some_and(|a| a.actor.actor_type() == ActorType::Mob);
        let needs_enemy = (kind == Some(PartnerCubeType::ActiveSkill)
            && react.skill_id != 0
            && gd().skills.get_skill(react.skill_id, 1).is_some_and(|s| !s.support()))
            || (kind == Some(PartnerCubeType::Action) && react.action_id == 1003);
        if needs_enemy {
            let Some(e) = self.enemy(w, false) else { return false };
            if !is_mob(w, target) {
                target = e;
            }
        }
        let Some((tx, ty, _)) = pos(w, target) else { return false };
        if is_mob(w, target) && pos(w, self.partner).is_some_and(|(px, py, _)| len(px, py, tx, ty) > CUSTOM_RANGE) {
            return false;
        }
        let tid = w.resolve(target).map_or(0, |a| a.actor.actor_id.0);
        match kind {
            Some(PartnerCubeType::ActiveSkill) if react.skill_id != 0 => {
                self.cast_skill(w, react.skill_id, 1, tid, tx, ty, true);
                true
            }
            Some(PartnerCubeType::Action) => match react.action_id {
                1000 => {
                    self.commands.remove(&CmdName::Move);
                    self.commands.remove(&CmdName::Chase);
                    if let Some(p) = self.p_mut(w) {
                        p.standby_until = lumeris_map_core::partner::now() + std::time::Duration::from_secs(3);
                    }
                    true
                }
                1001 => self.move_to_owner(w, 0),
                1002 => self.move_to_owner(w, react.parameter1),
                1003 => self.cast_random_equipped_skill(w, target),
                _ => false,
            },
            _ => false,
        }
    }

    /// Moves the partner to its owner, `tiles` cells ahead of the owner's facing. RNG: `find_free_coord` of
    /// `new_move`.
    pub(crate) fn move_to_owner(&mut self, w: &mut World, tiles: i32) -> bool {
        let Some((ox, oy, omap, odir)) = self.owner(w).and_then(|o| w.resolve(o)).map(|a| (a.actor.x, a.actor.y, a.actor.map_id, a.actor.dir)) else {
            return false;
        };
        if pos(w, self.partner).is_none_or(|p| p.2 != omap) || !self.can_move(w) {
            return false;
        }
        let (mut x, mut y) = (ox, oy);
        if tiles > 0 {
            let rad = f64::from(odir) * std::f64::consts::PI / 180.0;
            let t = f64::from(tiles) * 100.0;
            // rounding is half-to-even; the i16 add wraps
            x = x.wrapping_add(cast_i16_f64((-rad.sin() * t).round_ties_even()));
            y = y.wrapping_add(cast_i16_f64((rad.cos() * t).round_ties_even()));
        }
        self.commands.remove(&CmdName::Chase);
        let mv = self.new_move(w, x, y);
        // intentional: the next attack update usually removes this move before it runs
        self.commands.insert(CmdName::Move, Cmd::Walk(mv));
        true
    }

    /// Casts a random equipped active-skill cube on `target`. RNG: `rnd(0, len - 1)` inclusive.
    pub(crate) fn cast_random_equipped_skill(&mut self, w: &mut World, target: ActorKey) -> bool {
        let Some(cubes) = self.p(w).map(|p| p.equipcubes_activeskill.clone()).filter(|c| !c.is_empty()) else { return false };
        let n = i32::try_from(cubes.len()).unwrap_or(i32::MAX);
        // RNG: custom AI random cube
        let i = usize::try_from(w.rnd(0, n - 1)).unwrap_or(0);
        let Some(c) = cubes.get(i).and_then(|&c| gd().partners.cubes.get_cube_unique_id(c)).filter(|c| c.skill_id != 0) else { return false };
        let Some((tx, ty, _)) = pos(w, target) else { return false };
        let tid = w.resolve(target).map_or(0, |a| a.actor.actor_id.0);
        self.cast_skill(w, c.skill_id, 1, tid, tx, ty, false);
        true
    }
}
