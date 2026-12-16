//! The mob AI attack command.

use std::time::Duration;

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{ActorType, pos_x16to8, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_db::mob::MobType;
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::combat::mob::{MobAttack, mob_attack_period};
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, is_pc_ally_npc};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::sched::Due;
use lumeris_map_core::world::World;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_map_core::world::spatial::find_free_coord;
use tokio::time::Instant;

use super::chase::ChaseCmd;
use super::geom::get_dir;
use super::{
    Activity, CmdStatus, Mover, buff, can_attack, dist, events, get_actor, has_addition, mark_battle_start, me, obj,
    obj_mut, send_aggro_effect, set_activity, set_next_update, skill_use,
};
use crate::path::find_path;

/// The MobAttack object of the command: `id` is `Some` while activated.
pub struct AtkTask {
    pub id: Option<TaskId>,
    pub period: i32,
}

pub struct AttackCmd {
    pub dest: Option<ActorKey>,
    pub attacking: bool,
    pub task: Option<AtkTask>,
    pub x: i16,
    pub y: i16,
    pub status: CmdStatus,
}

/// The error that aborts the rest of an attack update; `update` discards it.
pub struct Throw;

impl AttackCmd {
    /// A new command: an inactive MobAttack with no target yet.
    pub fn new(w: &World, mob: ActorKey) -> Self {
        let (x, y) = w.resolve(mob).map_or((0, 0), |a| (a.actor.x, a.actor.y));
        Self {
            dest: None,
            attacking: false,
            task: Some(AtkTask { id: None, period: mob_attack_period(w, mob) }),
            x,
            y,
            status: CmdStatus::Init,
        }
    }

    pub fn task_active(&self, w: &World) -> bool {
        self.task.as_ref().and_then(|t| t.id).is_some_and(|id| w.task_active(id))
    }

    fn deactivate(&mut self, w: &mut World) {
        if let Some(id) = self.task.as_mut().and_then(|t| t.id.take()) {
            w.deactivate_task(id);
        }
    }

    /// Starts the MobAttack task unless it already runs: first swing now (due 0).
    fn activate(&mut self, w: &mut World, mob: ActorKey, dest: ActorKey) {
        let active = self.task_active(w);
        let Some(t) = self.task.as_mut() else { return };
        if !active {
            let task = MobAttack { mob, target: dest };
            t.id = Some(w.activate_task(Box::new(task), 0, Due::Periodic { period_ms: t.period }));
        }
    }

    /// Ends the command. With no target the MobAttack keeps running and ends itself.
    pub fn dispose(&mut self, w: &mut World) {
        if self.dest.is_none() {
            return;
        }
        if self.attacking {
            self.deactivate(w);
        }
        self.task = None;
        self.status = CmdStatus::Finished;
    }

    /// Picks the most hated valid target and drops hidden, gone or untargetable entries from the hate table.
    // intentional: after removing a hidden or gone actor the scan restarts at snapshot index 1 and the bound is the
    // live count, so trailing entries can be skipped
    // intentional: a Through/IAmTree target is removed from hate but stays the best candidate
    pub(super) fn current_target(&mut self, w: &mut World, mob: ActorKey) -> Option<ActorKey> {
        let m = me(w, mob)?;
        let o = obj(w, mob)?;
        let master = o.st.master;
        let active_mode = o.has(ai_flag::ACTIVE);
        let ids: Vec<_> = o.st.hate.keys().copied().collect();
        let (mut id, mut best, mut i) = (None, 0u32, 0usize);
        let hate_len = |w: &World| obj(w, mob).map_or(0, |o| o.st.hate.len());
        let remove = |w: &mut World, k| {
            if let Some(o) = obj_mut(w, mob) {
                o.st.hate.remove(&k);
            }
        };
        while i < hate_len(w) {
            let Some(&k) = ids.get(i) else { break };
            let hv = obj(w, mob).and_then(|o| o.st.hate.get(&k).copied());
            let skip = k.0 == 0 || k == m.id || master.is_some_and(|ms| ms.id == k && hate_len(w) > 1);
            let Some(hv) = hv.filter(|_| !skip) else {
                i += 1;
                continue;
            };
            if best < hv {
                best = hv;
                id = Some(k);
                let tmp = get_actor(w, m.map_id, k);
                let gone = tmp.is_none_or(|t| has_addition(w, t, "Hiding") || has_addition(w, t, "Cloaking"));
                if gone {
                    remove(w, k);
                    (id, best, i) = (None, 0, 1);
                    continue;
                }
                let t = tmp?;
                if has_addition(w, t, "Through") || has_addition(w, t, "IAmTree") {
                    remove(w, k);
                    i += 1;
                    continue;
                }
                let possessed = w.pc(t).is_ok_and(|p| p.possession_target != 0);
                if possessed && !matches!(m.ty, ActorType::Pet | ActorType::Partner) {
                    remove(w, k);
                    (id, best) = (None, 0);
                    i = 0;
                }
            }
            i += 1;
        }
        let mut tmp = None;
        if let Some(k) = id {
            tmp = get_actor(w, m.map_id, k);
            if let Some(t) = tmp
                && w.resolve(t).is_some_and(|a| a.actor.hp == 0)
            {
                remove(w, k);
                if active_mode && let Some(p) = w.pc(t).ok().and_then(|p| p.partner) {
                    let ok = me(w, p).is_some_and(|pm| pm.hp > 0 && pm.map_id == m.map_id && super::dist(&pm, &m) <= 4000.0);
                    if ok {
                        if let Some(o) = obj_mut(w, mob)
                            && !o.st.hate.contains_key(&p.id)
                        {
                            o.st.hate.insert(p.id, 20);
                        }
                        return Some(p);
                    }
                }
                id = None;
            }
        }
        // there is no priority-target override: the hate pick stands
        let id = id?;
        if self.dest.is_some_and(|d| d.id != id) && self.task_active(w) {
            self.deactivate(w);
        }
        tmp
    }

    /// Scans the visible actors for a new target and adds it to the hate table. `Err` when a Symbol mob is met that
    /// is already hated.
    // intentional: a Symbol mob that is already in the hate table aborts the whole update
    fn check_aggro(&mut self, w: &mut World, mob: ActorKey) -> Result<(), Throw> {
        let Some(m) = me(w, mob) else { return Ok(()) };
        let Some(info) = w.maps.get(&m.map_id).map(|x| x.info) else { return Ok(()) };
        let Some(o) = obj_mut(w, mob) else { return Ok(()) };
        let master = o.st.master;
        let run_away = o.has(ai_flag::RUN_AWAY);
        if let Some(ms) = master
            && !o.st.hate.contains_key(&ms.id)
        {
            o.st.hate.insert(ms.id, 1);
        }
        let slave_of_pc = master.is_some_and(|ms| w.pc(ms).is_ok());
        let zombie = buff(w, mob, BuffFlag::Zombie);
        let ids = w.resolve(mob).map(|a| a.actor.visible_actors.clone()).unwrap_or_default();
        let (mut distance, mut target) = (f64::MAX, None);
        let from = (pos_x16to8(m.x, info.width), pos_y16to8(m.y, info.height));
        for id in ids {
            let Some(i) = get_actor(w, m.map_id, id) else { continue };
            let Some(im) = me(w, i) else { continue };
            if buff(w, i, BuffFlag::Transparent)
                || im.map_id != m.map_id
                || has_addition(w, i, "IAmTree")
                || has_addition(w, i, "Through")
                || im.hp == 0
            {
                continue;
            }
            if m.ty != ActorType::Pc && im.ty == ActorType::Mob {
                let symbol = obj(w, i).is_some_and(|x| x.has(ai_flag::SYMBOL));
                if symbol && !slave_of_pc {
                    let o = obj_mut(w, mob).ok_or(Throw)?;
                    if o.st.hate.contains_key(&id) {
                        return Err(Throw);
                    }
                    o.st.hate.insert(id, 20);
                }
            }
            let ally_npc = im.ty == ActorType::Mob && is_pc_ally_npc(w, i);
            if ally_npc && (slave_of_pc || matches!(m.ty, ActorType::Pc | ActorType::Golem)) {
                continue;
            }
            let fighter =
                matches!(im.ty, ActorType::Pc | ActorType::Pet | ActorType::Partner | ActorType::Shadow) || ally_npc;
            if !(matches!(m.ty, ActorType::Pc | ActorType::Golem)
                || zombie
                || fighter
                || (im.ty == ActorType::Mob && slave_of_pc))
            {
                continue;
            }
            if m.ty == ActorType::Golem
                && ((im.ty == ActorType::Pc && !run_away) || (im.ty == ActorType::Mob && run_away))
            {
                continue;
            }
            if m.ty == ActorType::Pc && !check_valid_attack_target(w, mob, i) {
                continue;
            }
            if slave_of_pc && matches!(im.ty, ActorType::Shadow | ActorType::Pet | ActorType::Partner | ActorType::Pc) {
                continue;
            }
            if slave_of_pc && im.ty == ActorType::Mob && obj(w, i).and_then(|x| x.st.master) == master {
                continue;
            }
            if m.ty != ActorType::Pc && w.pc(i).is_ok_and(|p| p.possession_target != 0) {
                continue;
            }
            let len = dist(&im, &m);
            if len < distance {
                let to = (pos_x16to8(im.x, info.width), pos_y16to8(im.y, info.height));
                // a candidate needs a path that reaches its cell
                if find_path(info, from, to).last() == Some(&to) {
                    distance = if im.ty == ActorType::Shadow && target != Some(i) { 0.0 } else { len };
                    target = Some(i);
                }
            }
        }
        let r = if m.ty == ActorType::Golem { 5000.0 } else { 4000.0 };
        let Some(t) = target.filter(|_| distance <= r) else { return Ok(()) };
        let now = Instant::now();
        if obj(w, mob).is_some_and(|o| o.st.hate.is_empty()) {
            mark_battle_start(w, mob, now);
        }
        if let Some(o) = obj_mut(w, mob)
            && !o.st.hate.contains_key(&t.id)
        {
            o.st.hate.insert(t.id, 20);
        }
        send_aggro_effect(w, mob, true);
        super::fast_period(w, mob, 300, 500);
        set_next_update(w, mob, now);
        Ok(())
    }
}

fn mob_type(w: &World, k: ActorKey) -> Option<MobType> {
    w.resolve(k)?.actor.as_mob()?.base_data.as_ref().map(|b| b.mob_type)
}

/// The reach of the mob in an update (`plus` = 1 for the attack command, 0 for the chase command).
pub fn size(w: &World, mob: ActorKey, plus: f32) -> f32 {
    let Some(o) = obj(w, mob) else { return 0.0 };
    if o.mode.is_an_ai {
        return o.needlen;
    }
    let Some(a) = w.resolve(mob) else { return 0.0 };
    match &a.actor {
        Actor::Pc(_) => 1.0,
        x => {
            let mut s = 0.0;
            if let Some(m) = x.as_mob() {
                if let Some(b) = &m.base_data {
                    s = b.range + plus;
                }
                if m.mob_range != 0.0 {
                    s = m.mob_range + plus;
                }
            }
            if matches!(x, Actor::Golem(_)) {
                s = x.range as f32;
            }
            s
        }
    }
}

/// `mob is PET && base_data.mob_type == MAGIC_CREATURE` (the "neko" pet).
pub fn is_neko(w: &World, mob: ActorKey) -> bool {
    super::tick::is_type(w, mob, ActorType::Pet) && mob_type(w, mob) == Some(MobType::MAGIC_CREATURE)
}

/// One update of the attack command. RNG (world, in order): `rnd(0, 99)` for the master-combat skill rate and the
/// skill pick of `on_should_cast_skill`, the picks of `on_should_cast_skill_an` / `on_should_cast_skill_new`,
/// `rnd(0, 99)` for the attacking skill rate and its pick, the two `rnd(-100, 100)` of `find_free_coord`, the RUN_AWAY
/// `rnd(0, 99)`, then the draws of `ChaseCmd::new`; casts add the draws of `can_use_skill` and the cast.
pub fn update(w: &mut World, mob: ActorKey, cmd: &mut AttackCmd) {
    let _ = update_inner(w, mob, cmd);
}

fn update_inner(w: &mut World, mob: ActorKey, c: &mut AttackCmd) -> Result<(), Throw> {
    let now = Instant::now();
    let o = obj_mut(w, mob).ok_or(Throw)?;
    if o.st.hate.is_empty() && now > o.back_timer + Duration::from_secs(5) {
        o.back_timer = now;
    }
    // intentional: there is no 20 s return-home check, as `back_timer` is reset after 5 s and it could never fire
    if o.cannot_attack > now && o.mode.is_an_ai {
        return Ok(());
    }
    let master = o.st.master;
    if let Some(ms) = master
        && !o.st.hate.contains_key(&ms.id)
    {
        o.st.hate.insert(ms.id, 1);
    }
    let mode = o.mode.clone();
    if super::has_task(w, mob, "AutoCast") {
        c.deactivate(w);
        c.attacking = false;
        return Ok(());
    }
    if obj(w, mob).is_some_and(|o| now.duration_since(o.last_skill_cast) >= Duration::from_secs(1))
        && let Some(ms) = master
        && w.pc(ms).is_ok_and(|p| p.battle_status == 1)
        && w.rnd(0, 99) < mode.event_master_combat_skill_rate
    {
        skill_use::on_should_cast_skill(w, mob, &mode.event_master_combat, ms);
        if let Some(o) = obj_mut(w, mob) {
            o.last_skill_cast = now;
        }
    }
    if c.task.is_none() {
        c.task = Some(AtkTask { id: None, period: mob_attack_period(w, mob) });
    }
    c.dest = c.current_target(w, mob);
    let aggro = mode.has(ai_flag::ACTIVE) || buff(w, mob, BuffFlag::Zombie);
    match c.dest {
        Some(d) => {
            if aggro && Some(d) == master {
                c.check_aggro(w, mob)?;
            }
        }
        None => {
            if aggro {
                c.check_aggro(w, mob)?;
            }
            c.dest = c.current_target(w, mob);
        }
    }
    let Some(dest) = c.dest else {
        set_activity(w, mob, Activity::Lazy);
        if let Some(o) = obj_mut(w, mob)
            && o.commands.has_chase()
        {
            o.commands.mover = None;
        }
        return Ok(());
    };
    set_activity(w, mob, Activity::Busy);
    if let Some(o) = obj_mut(w, mob) {
        if o.commands.has_move() {
            o.commands.mover = None;
        }
        o.st.attack_target = Some(dest);
    }
    if mode.is_an_ai {
        skill_use::on_should_cast_skill_an(w, mob, dest);
    }
    if mode.is_new_ai {
        skill_use::on_should_cast_skill_new(w, mob, dest)?;
    }
    let m = me(w, mob).ok_or(Throw)?;
    if m.hp == 0 {
        return Ok(());
    }
    if obj(w, mob).is_some_and(|o| now.duration_since(o.last_skill_cast) >= Duration::from_secs(2))
        && w.rnd(0, 99) < mode.event_attacking_skill_rate
    {
        skill_use::on_should_cast_skill(w, mob, &mode.event_attacking, dest);
        if let Some(o) = obj_mut(w, mob) {
            o.last_skill_cast = now;
        }
    }
    if obj(w, mob).is_some_and(|o| o.commands.has_chase()) {
        c.deactivate(w);
        c.attacking = false;
        return Ok(());
    }
    // "spread out" shuffle
    let m = me(w, mob).ok_or(Throw)?;
    if (c.x, c.y) != (m.x, m.y) {
        let (fx, fy) = find_free_coord(w, m.map_id, m.x, m.y, &[mob]);
        let skip = is_neko(w, mob);
        if !((fx, fy) == (m.x, m.y) || mode.has(ai_flag::RUN_AWAY) || skip) {
            // intentional: the client receives dir 360 here (`get_dir` of the zero vector)
            move_actor(w, MoveKind::Start, mob, [fx, fy, 0], get_dir(0, 0), m.speed / 20, false, MoveType::RUN);
            return Ok(());
        }
        c.x = m.x;
        c.y = m.y;
    }
    // a target that left the world counts as HP 0
    let dm = me(w, dest);
    if dm.is_none_or(|d| d.hp == 0) {
        if let Some(o) = obj_mut(w, mob) {
            o.st.hate.remove(&dest.id);
        }
        c.deactivate(w);
        c.task = None;
        return Ok(());
    }
    let dm = dm.ok_or(Throw)?;
    let size = size(w, mob, 1.0);
    let d = dist(&m, &dm);
    let if_chase = is_neko(w, mob) && dm.ty == ActorType::Pc && d > 0.0;
    let run_away = mode.has(ai_flag::RUN_AWAY);
    let chase = |w: &mut World, c: &mut AttackCmd| {
        let ch = ChaseCmd::new(w, mob, dest);
        if let Some(o) = obj_mut(w, mob) {
            o.commands.add(Mover::Chase(ch));
        }
        c.deactivate(w);
        c.attacking = false;
    };
    if d > f64::from(size * 150.0) || if_chase {
        if !run_away || d < 2000.0 {
            chase(w, c);
        }
    // the `rnd` draw happens only for RUN_AWAY
    } else if !run_away || w.rnd(0, 99) < 70 {
        if can_attack(w, mob) {
            c.activate(w, mob, dest);
            c.attacking = true;
        }
    } else {
        chase(w, c);
    }
    events::fire_callback(w, mob, MobCallbackKind::Updating, false);
    Ok(())
}
