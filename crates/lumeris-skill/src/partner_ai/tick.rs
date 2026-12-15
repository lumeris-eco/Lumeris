//! The partner AI runner task and the per-tick callback.

use std::time::Duration;

use lumeris_db::actor::ActorPartner;
use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::numcast::cast_i16_f64;
use lumeris_map_core::events::MoveType;
use lumeris_map_core::hooks::PartnerActivity;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::sched::{Due, MapTask};
use lumeris_map_core::world::World;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_map_core::world::spatial::find_free_coord;
use tokio::time::Instant;

use super::state::{Cmd, CmdName, CmdStatus, PartnerAiState};
use super::{len, pos, with_ai};

/// Move type 13 (smoke), not among the core `MoveType` constants.
const SMOKE: MoveType = MoveType(13);

/// Idle-follow target: one `speed` step from the partner toward the master, the f64 result cast to i16.
pub(crate) fn follow_step((px, py): (i16, i16), (mx, my): (i16, i16), speed: u16) -> (i16, i16) {
    let d = len(px, py, mx, my);
    let s = f64::from(speed);
    let step = |p: i16, m: i16| cast_i16_f64(f64::from(p) + f64::from(i32::from(m) - i32::from(p)) / d * s);
    (step(px, mx), step(py, my))
}

/// One unnamed `Due::Dynamic` task per partner; it is not listed in `rt.tasks`.
struct PartnerAiTask {
    partner: ActorKey,
}

impl MapTask for PartnerAiTask {
    fn name(&self) -> &str {
        "PartnerAI"
    }

    /// Runs one AI tick and reschedules for the returned instant; deactivates when the AI stops or the partner is gone.
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let next = with_ai(w, self.partner, |ai, w| ai.tick(w, Instant::now()));
        match next.flatten() {
            Some(t) if w.resolve(self.partner).is_some() => w.set_task_due(me, t),
            _ => w.deactivate_task(me),
        }
        Ok(())
    }
}

pub(super) fn activate_runner(w: &mut World, partner: ActorKey) -> TaskId {
    w.activate_task(Box::new(PartnerAiTask { partner }), 0, Due::Dynamic)
}

impl PartnerAiState {
    /// One runner pass: the callback runs once `now` reaches `next_update` (the scheduler's due instant).
    pub(super) fn run_tick(&mut self, w: &mut World, now: Instant) -> Option<Instant> {
        if !self.activated {
            return None;
        }
        if now >= self.next_update {
            self.callback(w);
            self.next_update = Instant::now() + Duration::from_millis(u64::try_from(self.period_ms).unwrap_or(0));
        }
        // `attack_update` can pause the AI inside the callback, which already dropped the runner
        self.activated.then_some(self.next_update)
    }

    /// The per-tick callback: the partner dies when its master is gone, offline or on another map; a partner far from
    /// the master jumps back; 30 minutes without a master action set AI mode 2; an idle partner follows the master;
    /// then the commands run. RNG: return free cell, follow move, then the commands, in that order.
    pub(crate) fn callback(&mut self, w: &mut World) {
        let now = Instant::now();
        let Some((dead, px, py, pmap, dir, speed)) =
            w.resolve(self.partner).map(|a| (a.actor.buff.test(BuffFlag::Dead), a.actor.x, a.actor.y, a.actor.map_id, a.actor.dir, a.actor.speed()))
        else {
            return;
        };
        if dead {
            return;
        }
        let master = self.master.and_then(|m| pos(w, m).map(|p| (m, p)));
        if let Some(m) = self.master {
            let online = w.pc(m).map_or(w.resolve(m).is_some(), |pc| pc.online);
            if master.is_none_or(|(_, (_, _, mm))| mm != pmap) || !online {
                lumeris_map_core::events::on_die(w, self.partner);
                return;
            }
        }
        let chrono_now = lumeris_map_core::partner::now();
        let Some((standby, idle)) = self.p(w).map(|p| (p.standby_until > chrono_now, chrono_now - p.last_master_action_time)) else {
            return;
        };
        if let Some((mk, (mx, my, _))) = master {
            if !standby && now > self.back_timer {
                let gap = len(px, py, mx, my);
                let fighting = self.has_live_enemy_target(w);
                if gap > 6000.0 || (gap > 3500.0 && !fighting) {
                    self.smoke_to_master(w, now, mk, (mx, my, pmap), dir, speed);
                }
            }
            if idle.num_minutes() >= 30
                && let Some(p) = self.p_mut(w)
                && p.ai_mode != 2
            {
                // intentional: normal attacks do not reset the idle timer; no packet is sent and nothing is saved here
                p.ai_mode = 2;
            }
        }
        if self.commands.len() == 1 && self.commands.contains_key(&CmdName::Attack) && self.hate.is_empty() {
            self.set_act(w, PartnerActivity::Idle);
            if let Some((_, (mx, my, _))) = master
                && !standby
                && let Some((px, py, _)) = pos(w, self.partner)
                && len(px, py, mx, my) > 500.0
            {
                self.set_act(w, PartnerActivity::Busy);
                let speed = w.resolve(self.partner).map_or(0, |a| a.actor.speed());
                let (x, y) = follow_step((px, py), (mx, my), speed);
                // RNG: the new move's `find_free_coord`
                let mv = self.new_move(w, x, y);
                self.commands.insert(CmdName::Move, Cmd::Walk(mv));
            }
        }
        self.run_commands(w);
    }

    /// Steps every command still in `CmdStatus::Init` over a snapshot of the keys, looking each up again; finished ones
    /// are marked `Deleting` and removed afterwards.
    fn run_commands(&mut self, w: &mut World) {
        let keys: Vec<CmdName> = self.commands.keys().copied().collect();
        let mut gone = Vec::new();
        for k in keys {
            let finished = match self.commands.get(&k).cloned() {
                None => continue,
                Some(Cmd::Attack) => {
                    if self.atk.status == CmdStatus::Init {
                        self.attack_update(w);
                    }
                    let f = self.atk.status == CmdStatus::Finished;
                    if f {
                        self.atk.status = CmdStatus::Deleting;
                    }
                    f
                }
                Some(Cmd::Walk(mut c)) => {
                    if c.status == CmdStatus::Init {
                        if k == CmdName::Chase { self.chase_update(w, &mut c) } else { self.move_update(w, &mut c) }
                    }
                    let f = c.status == CmdStatus::Finished;
                    if f {
                        c.status = CmdStatus::Deleting;
                    }
                    // Chase/Move updates never touch `commands`; the key can only have gone through Attack
                    if let Some(Cmd::Walk(slot)) = self.commands.get_mut(&k) {
                        *slot = c;
                    }
                    f
                }
            };
            if finished {
                gone.push(k);
            }
        }
        for k in gone {
            self.commands.remove(&k);
        }
    }

    /// Jumps the partner to a free cell next to the master with the smoke effect: every hate entry but owner and
    /// master and the owner's partner target are dropped, the chase ends. RNG: free cell near the master (0 or 2 draws).
    fn smoke_to_master(&mut self, w: &mut World, now: Instant, mk: ActorKey, (mx, my, map): (i16, i16, u32), dir: u16, speed: u16) {
        let (tx, ty) = find_free_coord(w, map, mx, my, &[self.partner]);
        self.back_timer = now + Duration::from_millis(800);
        let keep = [PartnerAiState::id_of(w, self.owner(w)), PartnerAiState::id_of(w, Some(mk))];
        let keys: Vec<_> = self.hate.keys().copied().collect();
        for hid in keys {
            if !keep.contains(&Some(hid)) {
                self.hate.remove(&hid);
            }
        }
        if let Some(Ok(o)) = self.owner(w).map(|o| w.pc_mut(o)) {
            o.partner_target = None;
        }
        self.commands.remove(&CmdName::Chase);
        self.move_partner(w, [tx, ty, 0], dir, speed, true, SMOKE);
    }

    /// The owner cannot be reached on foot (the path toward it ends short): the partner jumps to the master instead
    /// of walking a partial path; on standby or inside the 800 ms jump debounce it waits. True when the path does not
    /// reach, so the caller does not walk it.
    pub(crate) fn smoke_if_unreachable(&mut self, w: &mut World, path: &[(u8, u8)], x: i16, y: i16) -> bool {
        let now = Instant::now();
        let Some(mk) = self.master else { return false };
        let (Some((mx, my, map)), Some(a)) = (pos(w, mk), w.resolve(self.partner)) else { return false };
        let (dir, speed) = (a.actor.dir, a.actor.speed());
        let Some(info) = w.maps.get(&map).map(|m| m.info) else { return false };
        let to = (lumeris_db::global::pos_x16to8(x, info.width), lumeris_db::global::pos_y16to8(y, info.height));
        if path.last().is_some_and(|&(cx, cy)| cx.abs_diff(to.0) <= 1 && cy.abs_diff(to.1) <= 1) {
            self.owner_blocked = false;
            return false;
        }
        self.owner_blocked = self.owner_jump_held(w, now);
        if !self.owner_blocked {
            self.smoke_to_master(w, now, mk, (mx, my, map), dir, speed);
        }
        true
    }

    /// The jump to the master waits: on standby or inside the 800 ms jump debounce.
    pub(crate) fn owner_jump_held(&self, w: &World, now: Instant) -> bool {
        now <= self.back_timer || self.p(w).is_some_and(|p| p.standby_until > lumeris_map_core::partner::now())
    }

    /// Moves the partner (`move_actor` with `MoveKind::Start`) and applies the AI side of the APPEAR/DISAPPEAR events
    /// it gets itself, from the `visible_actors` diff: the AI is taken out during the move and cannot receive them.
    pub(crate) fn move_partner(&mut self, w: &mut World, at: [i16; 3], dir: u16, speed: u16, to_self: bool, mt: MoveType) {
        let before = w.resolve(self.partner).map(|a| a.actor.visible_actors.clone()).unwrap_or_default();
        move_actor(w, MoveKind::Start, self.partner, at, dir, speed, to_self, mt);
        let Some((after, map)) = w.resolve(self.partner).map(|a| (a.actor.visible_actors.clone(), a.actor.map_id)) else {
            return;
        };
        let owner = PartnerAiState::id_of(w, self.owner(w));
        for id in before.iter().filter(|i| !after.contains(i)) {
            let pc = super::map_actor(w, map, *id).is_some_and(|k| w.pc(k).is_ok());
            if pc && Some(*id) != owner {
                self.hate.remove(id);
            }
        }
        if let Some(o) = owner
            && after.contains(&o)
            && !before.contains(&o)
            && !self.hate.contains_key(&o)
        {
            self.hate.insert(o, 1);
        }
    }

    /// True when a living mob on the partner's map is in the hate table; dead, missing or off-map entries are dropped
    /// on the way. Owner, master and id 0 are skipped.
    pub(crate) fn has_live_enemy_target(&mut self, w: &World) -> bool {
        let skip = self.skip_ids(w);
        let Some((_, _, map)) = pos(w, self.partner) else { return false };
        let keys: Vec<_> = self.hate.keys().copied().collect();
        for hid in keys {
            if hid.0 == 0 || skip.contains(&Some(hid)) {
                continue;
            }
            let Some(a) = super::map_actor(w, map, hid).and_then(|k| w.resolve(k)) else {
                self.hate.remove(&hid);
                continue;
            };
            if a.actor.hp == 0 || a.actor.map_id != map {
                self.hate.remove(&hid);
                continue;
            }
            if a.actor.actor_type() == lumeris_db::global::ActorType::Mob {
                return true;
            }
        }
        false
    }

    /// Drops hate entries whose actor is missing, has 0 hp, is on another map or is farther than 2000 from the partner.
    /// The owner, the master and id 0 are kept.
    pub(crate) fn prune_far_hate(&mut self, w: &World) {
        let skip = self.skip_ids(w);
        let Some((px, py, map)) = pos(w, self.partner) else { return };
        let keys: Vec<_> = self.hate.keys().copied().collect();
        for hid in keys {
            if hid.0 == 0 || skip.contains(&Some(hid)) {
                continue;
            }
            let far = super::map_actor(w, map, hid)
                .and_then(|k| w.resolve(k))
                .is_none_or(|a| a.actor.hp == 0 || a.actor.map_id != map || len(px, py, a.actor.x, a.actor.y) > 2000.0);
            if far {
                self.hate.remove(&hid);
            }
        }
    }

    /// Owner and master ids, skipped by every hate scan.
    pub(crate) fn skip_ids(&self, w: &World) -> [Option<lumeris_db::ids::ActorId>; 2] {
        [PartnerAiState::id_of(w, self.owner(w)), PartnerAiState::id_of(w, self.master)]
    }

    pub(crate) fn ai_mode(&self, w: &World) -> u8 {
        self.p(w).map_or(0, |p: &ActorPartner| p.ai_mode)
    }
}
