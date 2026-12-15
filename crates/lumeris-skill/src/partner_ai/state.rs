//! Partner AI state and life cycle.

use std::collections::HashMap;
use std::time::Duration;

use lumeris_db::actor::{ActorPartner, SlotDict};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::hooks::{PartnerActivity, PartnerAi, PartnerAiMode};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::World;
use tokio::time::Instant;

/// AI flag bits the partner AI reads.
pub(crate) mod flag {
    pub const NO_ATTACK: i32 = 0x2;
    pub const NO_MOVE: i32 = 0x4;
    pub const RUN_AWAY: i32 = 0x8;
    pub const HATE_HEAL: i32 = 0x20;
    pub const HATE_MAGIC: i32 = 0x40;
}

/// Keys of `PartnerAiState::commands`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CmdName {
    Attack,
    Move,
    Chase,
}

/// Command status; only these three occur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CmdStatus {
    Init,
    Finished,
    Deleting,
}

/// The chase command (`dest` set) or the move command.
#[derive(Debug, Clone)]
pub(crate) struct Walk {
    pub status: CmdStatus,
    pub dest: Option<ActorKey>,
    pub x: i16,
    pub y: i16,
    pub path: Vec<(u8, u8)>,
    pub index: i32,
}

/// A `commands` entry; the one `Attack` command keeps its fields in `PartnerAiState::atk`.
#[derive(Debug, Clone)]
pub(crate) enum Cmd {
    Attack,
    Walk(Walk),
}

/// Fields of the attack command.
#[derive(Debug, Clone)]
pub(crate) struct AttackCmd {
    pub status: CmdStatus,
    pub dest: Option<ActorKey>,
    pub attacking: bool,
    pub x: i16,
    pub y: i16,
    pub counter: i32,
}

/// The partner's attack task.
#[derive(Debug, Clone)]
pub(crate) struct AttackTask {
    pub d_actor: Option<ActorKey>,
    pub period: i32,
    pub task: Option<TaskId>,
}

/// Partner AI state of one partner.
pub struct PartnerAiState {
    pub(crate) partner: ActorKey,
    pub(crate) master: Option<ActorKey>,
    pub(crate) mode: PartnerAiMode,
    pub(crate) activity: PartnerActivity,
    pub(crate) period_ms: i32,
    /// partner speed at the last `set_activity` with the world (the trait setter has no world)
    pub(crate) speed: u16,
    pub(crate) activated: bool,
    pub(crate) next_update: Instant,
    pub(crate) runner: Option<TaskId>,
    pub(crate) commands: SlotDict<CmdName, Cmd>,
    pub(crate) atk: AttackCmd,
    pub(crate) hate: SlotDict<ActorId, u32>,
    pub(crate) back_timer: Instant,
    /// The last path toward the owner fell short and the jump was held (debounce or standby).
    pub(crate) owner_blocked: bool,
    pub(crate) last_skill_cast: Instant,
    pub(crate) cannot_attack: Instant,
    pub(crate) skill_delay: i32,
    pub(crate) skill_cd: HashMap<u32, Instant>,
    /// When the attack stun was last set; `None` = never set.
    // an unset timer reads as the earliest possible time, which has no effect; `None` stands for it
    pub(crate) attack_stun: Option<Instant>,
    pub(crate) rule_next: HashMap<u8, Instant>,
    pub(crate) next_custom_eval: Option<Instant>,
    /// When `reset_rule_timers` last cleared the row timers.
    pub(crate) last_rule_reset: Option<Instant>,
    pub(crate) attack: Option<AttackTask>,
}

impl PartnerAiState {
    /// New AI: period 1000 ms, Lazy activity, `last_skill_cast = now`.
    pub fn new(partner: ActorKey, master: Option<ActorKey>, mode: PartnerAiMode) -> Self {
        let now = Instant::now();
        Self {
            partner,
            master,
            mode,
            activity: PartnerActivity::Lazy,
            period_ms: 1000,
            speed: 0,
            activated: false,
            next_update: now,
            runner: None,
            commands: SlotDict::new(),
            atk: AttackCmd { status: CmdStatus::Init, dest: None, attacking: false, x: 0, y: 0, counter: 0 },
            hate: SlotDict::new(),
            back_timer: now,
            owner_blocked: false,
            last_skill_cast: now,
            cannot_attack: now,
            skill_delay: 0,
            skill_cd: HashMap::new(),
            attack_stun: None,
            rule_next: HashMap::new(),
            next_custom_eval: None,
            last_rule_reset: None,
            attack: None,
        }
    }

    pub(crate) fn p<'a>(&self, w: &'a World) -> Option<&'a ActorPartner> {
        w.resolve(self.partner)?.actor.as_partner()
    }

    pub(crate) fn p_mut<'a>(&self, w: &'a mut World) -> Option<&'a mut ActorPartner> {
        w.resolve_mut(self.partner)?.actor.as_partner_mut()
    }

    /// The partner's owner.
    pub(crate) fn owner(&self, w: &World) -> Option<ActorKey> {
        self.p(w)?.owner
    }

    pub(crate) fn id_of(w: &World, k: Option<ActorKey>) -> Option<ActorId> {
        w.resolve(k?).map(|a| a.actor.actor_id)
    }

    pub(crate) fn has_task(&self, w: &World, name: &str) -> bool {
        w.actor_rt(self.partner).is_ok_and(|rt| rt.tasks.contains_key(name))
    }

    pub(crate) fn flag(&self, f: i32) -> bool {
        self.mode.ai & f != 0
    }

    /// Sets the activity, first taking the partner's current speed for the period.
    pub(crate) fn set_act(&mut self, w: &World, a: PartnerActivity) {
        self.speed = w.resolve(self.partner).map_or(self.speed, |p| p.actor.speed());
        self.set_activity(a);
    }

    pub(crate) fn task_active(&self, w: &World) -> bool {
        self.attack.as_ref().and_then(|a| a.task).is_some_and(|t| w.task_active(t))
    }

    /// Deactivates the attack task if it runs.
    pub(crate) fn stop_attack_task(&mut self, w: &mut World) {
        if let Some(t) = self.attack.as_ref().and_then(|a| a.task)
            && w.task_active(t)
        {
            w.deactivate_task(t);
        }
    }

    /// New attack command at the partner's position, with a new, not yet activated attack task and no target.
    pub(crate) fn new_attack_cmd(&mut self, w: &World) {
        let (x, y) = w.resolve(self.partner).map_or((0, 0), |p| (p.actor.x, p.actor.y));
        self.atk = AttackCmd { status: CmdStatus::Init, dest: None, attacking: false, x, y, counter: 0 };
        self.attack = Some(AttackTask { d_actor: None, period: super::attack_task::calc_delay(w, self.partner), task: None });
    }

    /// Disposes the attack command.
    fn dispose_attack(&mut self, w: &mut World) {
        // intentional: with no dest it returns before the status change (`commands` is cleared right after)
        if self.atk.dest.is_none() {
            return;
        }
        if self.atk.attacking {
            self.stop_attack_task(w);
        }
        self.attack = None;
        self.atk.status = CmdStatus::Finished;
    }
}

impl PartnerAi for PartnerAiState {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    /// Starts the AI: ensures the runner task, clears hate and commands, and installs a fresh attack command.
    fn start(&mut self, w: &mut World) {
        if self.runner.is_none_or(|r| !w.task_active(r)) {
            self.runner = Some(super::tick::activate_runner(w, self.partner));
        }
        // stop an older attack task first, or it would keep swinging beside the new one
        self.stop_attack_task(w);
        self.hate.clear();
        self.commands.clear();
        self.commands.insert(CmdName::Attack, Cmd::Attack);
        self.new_attack_cmd(w);
        self.set_act(w, PartnerActivity::Lazy);
        self.activated = true;
    }

    /// Pauses the AI: finishes and drops every command, clears visible and attacking actors, stops the runner.
    fn pause(&mut self, w: &mut World) {
        let keys: Vec<CmdName> = self.commands.keys().copied().collect();
        for k in keys {
            match self.commands.get_mut(&k) {
                Some(Cmd::Attack) => self.dispose_attack(w),
                Some(Cmd::Walk(c)) => c.status = CmdStatus::Finished,
                None => {}
            }
        }
        self.commands.clear();
        if let Some(a) = w.resolve_mut(self.partner) {
            a.actor.visible_actors.clear();
            a.actor.status.attacking_actors.clear();
        }
        if let Some(r) = self.runner.take() {
            w.deactivate_task(r);
        }
        self.activated = false;
    }

    fn activated(&self) -> bool {
        self.activated
    }

    fn set_activated(&mut self, on: bool) {
        self.activated = on;
    }

    fn mode_mut(&mut self) -> &mut PartnerAiMode {
        &mut self.mode
    }

    fn hate_mut(&mut self) -> &mut SlotDict<ActorId, u32> {
        &mut self.hate
    }

    /// Speed 0 gives 1000 ms; otherwise Busy 100000/speed, Lazy 200000/speed, Idle 1000 ms.
    fn set_activity(&mut self, a: PartnerActivity) {
        self.activity = a;
        let s = i32::from(self.speed);
        self.period_ms = match a {
            _ if s == 0 => 1000,
            PartnerActivity::Busy => 100_000 / s,
            PartnerActivity::Lazy => 200_000 / s,
            PartnerActivity::Idle => 1000,
        };
    }

    fn wake_now(&mut self, w: &mut World) {
        self.next_update = Instant::now();
        if let Some(r) = self.runner {
            w.set_task_due(r, self.next_update);
        }
    }

    /// Clears the hate table.
    fn stop_attacking(&mut self, _w: &mut World) {
        self.hate.clear();
    }

    fn reset_rule_timers(&mut self) {
        let now = Instant::now();
        // security: at most one reset per minimum row gap (2 s), so resent 0x2180/0x2184 cannot fire rows faster
        if self.last_rule_reset.is_some_and(|t| now < t + Duration::from_secs(2)) {
            return;
        }
        self.last_rule_reset = Some(now);
        self.rule_next.clear();
        self.next_custom_eval = None;
    }

    fn on_seen_skill_use(&mut self, w: &mut World, arg: &SkillArg) {
        self.seen_skill_use(w, arg);
    }

    fn on_skill_cast_complete(&mut self, w: &mut World, arg: SkillArg) {
        self.cast_complete(w, arg);
    }

    fn on_master_attack(&mut self, w: &mut World, target: ActorKey) {
        self.master_attack(w, target);
    }

    fn on_attack(&mut self, w: &mut World, attacker: ActorKey, arg: &SkillArg) {
        self.attacked_master(w, attacker, arg);
    }

    fn on_self_attacked(&mut self, w: &mut World, attacker: ActorKey, damage: i32) {
        self.self_attacked(w, attacker, damage);
    }

    fn tick(&mut self, w: &mut World, now: Instant) -> Option<Instant> {
        self.run_tick(w, now)
    }

    /// After a path interruption, recomputes the path of the Move and then the Chase command, from index 0.
    fn on_path_interrupt(&mut self, w: &World) {
        for name in [CmdName::Move, CmdName::Chase] {
            let Some(Cmd::Walk(c)) = self.commands.get(&name) else { continue };
            let path = self.path_to(w, c.x, c.y);
            if let Some(Cmd::Walk(c)) = self.commands.get_mut(&name) {
                (c.path, c.index) = (path, 0);
            }
        }
    }
}
