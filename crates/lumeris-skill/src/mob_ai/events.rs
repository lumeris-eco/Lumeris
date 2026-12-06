//! Mob AI lifecycle, hate and the mob/pet handler arms.

use std::time::Duration;

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::hooks::SpawnAi;
use lumeris_map_core::script::runner::fire_mob_hook;
use lumeris_map_core::world::World;
use lumeris_map_core::world::spatial::get_length_d;
use tokio::time::Instant;

use super::attack::{AttackCmd, Throw};
use super::rng::splitmix64;
use super::{
    Commands, fast_period, get_actor, has_addition, mark_battle_start, me, ms, obj, obj_mut, runner,
    send_aggro_effect, set_next_update,
};

/// Attaches a new mob AI object with the spawner's settings and an attack command.
pub fn init_spawned(w: &mut World, k: ActorKey, ai: SpawnAi) {
    let o = super::MobAiObj::new(ai);
    let Ok(rt) = w.actor_rt_mut(k) else { return };
    rt.ai = Some(Box::new(o));
    let a = AttackCmd::new(w, k);
    if let Some(o) = obj_mut(w, k) {
        o.commands.attack = Some(a);
    }
}

/// Starts the AI. RNG: per-AI only (reseeded here; the world RNG is untouched).
pub fn start(w: &mut World, k: ActorKey) {
    let Some(map) = w.resolve(k).map(|a| a.actor.map_id) else { return };
    let a = AttackCmd::new(w, k);
    let Some(o) = obj_mut(w, k) else { return };
    o.st.hate.clear();
    // old command objects are dropped without `dispose`; a fresh command set replaces them
    o.commands = Commands { attack: Some(a), ..Default::default() };
    o.rng.seed(splitmix64((u64::from(k.generation) << 32) | u64::from(o.start_count)));
    o.start_count = o.start_count.wrapping_add(1);
    o.epoch = o.epoch.wrapping_add(1);
    o.move_variance = 0.8 + o.rng.next_f64() * 0.4;
    o.st.period_ms = o.rng.next(2000, 5000);
    let due = Instant::now() + ms(o.rng.next(1000, 6000));
    o.next_update = due;
    o.st.activated = true;
    runner::register(w, map, k, due);
}

/// Pauses the AI. The hate table is kept.
pub fn pause(w: &mut World, k: ActorKey) {
    let Some(mut c) = obj_mut(w, k).map(|o| std::mem::take(&mut o.commands)) else { return };
    if let Some(a) = c.attack.as_mut() {
        a.dispose(w);
    }
    if let Ok(a) = w.actor_mut(k) {
        a.visible_actors.clear();
        a.status.attacking_actors.clear();
    }
    let map = w.resolve(k).map_or(0, |a| a.actor.map_id);
    let Some(o) = obj_mut(w, k) else { return };
    o.st.last_attacker = None;
    o.st.activated = false;
    o.epoch = o.epoch.wrapping_add(1);
    let slot = o.slot;
    if let Some((m, i)) = slot {
        runner::mirror(w, m, i, None);
    }
    runner::remove(w, map, k);
}

/// Takes the mob out of the AI runner without pausing it.
pub fn remove_ai(w: &mut World, k: ActorKey) {
    let map = w.resolve(k).map_or(0, |a| a.actor.map_id);
    runner::remove(w, map, k);
}

/// The map's spawned mobs leave the AI runner and lose every task; the spawn list is dropped.
pub fn destroy_map_spawns(w: &mut World, map: u32) {
    for k in w.combat.spawns.remove(&map).unwrap_or_default() {
        remove_ai(w, k);
        let tasks: Vec<_> = w.actor_rt_mut(k).map(|rt| rt.tasks.drain().map(|(_, t)| t).collect()).unwrap_or_default();
        for t in tasks {
            w.deactivate_task(t);
        }
    }
}

/// The pc argument of a script callback: the last attacker if a PC; with `shadow`, a shadow's PC master too.
fn callback_pc(w: &World, mob: ActorKey, shadow: bool) -> Option<ActorKey> {
    let last = obj(w, mob)?.st.last_attacker?;
    match w.resolve(last)?.actor.actor_type() {
        ActorType::Pc => Some(last),
        ActorType::Shadow if shadow => obj(w, last)?.st.master.filter(|&m| w.pc(m).is_ok()),
        _ => None,
    }
}

/// Fires the mob script callback `kind` with the pc argument of `callback_pc`.
pub fn fire_callback(w: &mut World, mob: ActorKey, kind: MobCallbackKind, shadow: bool) {
    let pc = callback_pc(w, mob, shadow);
    fire_mob_hook(w, mob, kind, pc);
}

/// The mob was hit by `s` for `damage`: hate, damage table and the AI start.
pub fn on_attacked(w: &mut World, mob: ActorKey, s: ActorKey, damage: i32) {
    let Some(m) = me(w, mob) else { return };
    if super::buff(w, mob, BuffFlag::Dead) {
        return;
    }
    if !obj(w, mob).is_some_and(|o| o.st.activated) {
        start(w, mob);
    }
    if s.id == m.id {
        return;
    }
    let Some(sa) = w.resolve(s) else { return };
    let mut tmp = damage.unsigned_abs();
    if sa.actor.actor_type() == ActorType::Pc {
        tmp = lumeris_map_core::combat::numcast::cast_u32_f32(tmp as f32 * sa.actor.status.hate_rate);
    }
    let mut hate_id = s.id;
    let mis = sa.actor.t_int["Misdirect"];
    if has_addition(w, s, "Misdirect") && mis != 0 && get_actor(w, m.map_id, ActorId(mis as u32)).is_some() {
        hate_id = ActorId(mis as u32);
    }
    let fa = match &sa.actor {
        Actor::Partner(p) => p.owner,
        _ => Some(s),
    };
    let tmp = tmp.max(1);
    let now = Instant::now();
    let empty = obj(w, mob).is_some_and(|o| o.st.hate.is_empty());
    if empty && !obj(w, mob).is_some_and(|o| o.st.hate.contains_key(&hate_id)) {
        mark_battle_start(w, mob, now);
    }
    let Some(o) = obj_mut(w, mob) else { return };
    o.st.last_attacker = Some(s);
    super::add_hate(w, mob, hate_id, tmp);
    fast_period(w, mob, 250, 250);
    set_next_update(w, mob, now);
    let Some(o) = obj_mut(w, mob) else { return };
    if damage > 0 {
        let cap = m.max_hp as i32;
        let v = o.st.damage_table.get(&s.id).map_or(damage, |d| d.wrapping_add(damage));
        o.st.damage_table.insert(s.id, if v > cap { cap } else { v });
    }
    match o.st.first_attacker {
        Some(f) if Some(f) == fa => o.attack_stamp = now,
        Some(_) => {
            if now.duration_since(o.attack_stamp) > Duration::from_secs(15 * 60) {
                o.st.first_attacker = fa;
                o.attack_stamp = now;
            }
        }
        None => {
            o.st.first_attacker = fa;
            o.attack_stamp = now;
        }
    }
}

fn ty(w: &World, k: ActorKey) -> Option<ActorType> {
    w.resolve(k).map(|a| a.actor.actor_type())
}

fn mob_type(w: &World, k: ActorKey) -> Option<lumeris_db::mob::MobType> {
    w.resolve(k)?.actor.as_mob()?.base_data.as_ref().map(|b| b.mob_type)
}

/// Reacts to a skill the mob sees. `Err` when an `hp` entry is missing, or when the caster or target the damage-table
/// update needs is gone.
// intentional: a missing caster or target there ends the call (and skips the Attacking callback)
pub fn on_seen_skill_use(w: &mut World, mob: ActorKey, arg: &SkillArg) -> Result<(), Throw> {
    let Some(m) = me(w, mob) else { return Ok(()) };
    if !w.maps.contains_key(&m.map_id) {
        tracing::warn!("mob {} sees a skill without a map", m.id.0);
        return Ok(());
    }
    let src = get_actor(w, m.map_id, ActorId(arg.s_actor));
    let o = obj(w, mob).ok_or(Throw)?;
    let (master, mode) = (o.st.master, o.mode.clone());
    let hp = |i: usize| arg.hp.get(i).copied().ok_or(Throw);
    // the master was hit: its attacker becomes hated
    if let Some(ms) = master {
        for (i, a) in arg.affected_actors.iter().enumerate() {
            if a.id == ms.id
                && let Some(s) = src
            {
                on_attacked(w, mob, s, hp(i)?);
                if obj(w, mob).is_some_and(|o| o.st.hate.len() == 1) {
                    send_aggro_effect(w, mob, false);
                }
            }
        }
    }
    let hate_empty = |w: &World| obj(w, mob).is_none_or(|o| o.st.hate.is_empty());
    let src_ty = src.and_then(|s| ty(w, s));
    // HELP_SAME_TYPE: help mobs of the same type
    if mode.has(ai_flag::HELP_SAME_TYPE) && m.ty == ActorType::Mob {
        let my = mob_type(w, mob);
        for (i, &a) in arg.affected_actors.iter().enumerate() {
            if ty(w, a) == Some(ActorType::Mob) && mob_type(w, a) == my && src_ty == Some(ActorType::Pc) {
                if hate_empty(w) {
                    send_aggro_effect(w, mob, false);
                }
                if let Some(s) = src {
                    on_attacked(w, mob, s, hp(i)?);
                }
            }
        }
        if src_ty == Some(ActorType::Mob) && src.and_then(|s| mob_type(w, s)) == my {
            for &a in &arg.affected_actors {
                if ty(w, a) == Some(ActorType::Pc) {
                    if hate_empty(w) {
                        send_aggro_effect(w, mob, false);
                    }
                    on_attacked(w, mob, a, 10);
                }
            }
        }
    }
    let heal = |arg: &SkillArg, f: i32| arg.hp.iter().fold(0i32, |a, h| a.wrapping_add(h.wrapping_neg().wrapping_mul(f)));
    let skill = arg.skill.as_ref();
    // HATE_HEAL: a PC's support skill seen by a mob that already hates adds the healed amount as hate
    if mode.has(ai_flag::HATE_HEAL)
        && let (Some(s), Some(sk)) = (src, skill)
        && !hate_empty(w)
        && sk.support()
        && src_ty == Some(ActorType::Pc)
    {
        let d = heal(arg, 1);
        if d > 0 {
            on_attacked(w, mob, s, d);
        }
    }
    // a PC's support skill (without HATE_HEAL) or skill 3055 raises the caster's damage-table entry (capped at max HP)
    if let Some(sk) = skill {
        let cap = |v: i32| if v > m.max_hp as i32 { m.max_hp as i32 } else { v };
        if sk.support() && !mode.has(ai_flag::HATE_HEAL) {
            let s = src.ok_or(Throw)?;
            if src_ty == Some(ActorType::Pc) {
                let d = heal(arg, 2);
                if let Some(o) = obj_mut(w, mob)
                    && let Some(v) = o.st.damage_table.get_mut(&s.id)
                {
                    *v = cap(v.wrapping_add(d));
                }
            }
        } else if sk.id() == 3055 {
            let s = src.ok_or(Throw)?;
            // the skill target is looked up only for a PC caster; any other caster stands in for it
            let d = if src_ty == Some(ActorType::Pc) {
                get_actor(w, m.map_id, ActorId(arg.d_actor)).ok_or(Throw)?
            } else {
                s
            };
            if src_ty == Some(ActorType::Pc) && ty(w, d) == Some(ActorType::Pc) {
                let add = (w.resolve(d).map_or(0, |a| a.actor.max_hp) as i32).wrapping_mul(2);
                if let Some(o) = obj_mut(w, mob) {
                    let v = o.st.damage_table.get(&s.id).map_or(add, |v| v.wrapping_add(add));
                    o.st.damage_table.insert(s.id, cap(v));
                }
            }
        }
    }
    // HATE_MAGIC: a PC's magic skill adds max HP / 10 as hate
    if mode.has(ai_flag::HATE_MAGIC)
        && let (Some(s), Some(sk)) = (src, skill)
        && sk.magical()
        && src_ty == Some(ActorType::Pc)
    {
        if hate_empty(w) {
            send_aggro_effect(w, mob, false);
        }
        on_attacked(w, mob, s, (m.max_hp / 10) as i32);
    }
    Ok(())
}

/// A mob sees `a` appear: a PC starts the AI and may draw aggro; a shadow joins a non-empty hate table.
pub fn mob_appears(w: &mut World, mob: ActorKey, a: ActorKey) {
    add_visible(w, mob, a);
    let (Some(m), Some(am)) = (me(w, mob), me(w, a)) else { return };
    if am.ty == ActorType::Pc {
        if !obj(w, mob).is_some_and(|o| o.st.activated) {
            start(w, mob);
        }
        if w.pc(a).is_ok_and(|p| p.possession_target != 0) || am.hp == 0 {
            return;
        }
        let aggro = obj(w, mob).is_some_and(|o| o.has(ai_flag::ACTIVE)) || super::buff(w, mob, BuffFlag::Zombie);
        if aggro && obj(w, mob).is_some_and(|o| o.st.hate.is_empty()) && get_length_d(m.x, m.y, am.x, am.y) <= 4000.0 {
            let now = Instant::now();
            mark_battle_start(w, mob, now);
            if let Some(o) = obj_mut(w, mob)
                && !o.st.hate.contains_key(&a.id)
            {
                o.st.hate.insert(a.id, 20);
            }
            send_aggro_effect(w, mob, true);
            fast_period(w, mob, 300, 500);
            set_next_update(w, mob, now);
        }
    }
    if am.ty == ActorType::Shadow
        && let Some(o) = obj_mut(w, mob)
        && !o.st.hate.is_empty()
        && !o.st.hate.contains_key(&a.id)
    {
        o.st.hate.insert(a.id, m.max_hp);
    }
}

fn add_visible(w: &mut World, mob: ActorKey, a: ActorKey) {
    if let Ok(x) = w.actor_mut(mob)
        && !x.visible_actors.contains(&a.id)
    {
        x.visible_actors.push(a.id);
    }
}

/// A mob loses sight of `a`; a PC also leaves the hate table unless it is `except` (the pet's owner).
pub fn mob_disappears(w: &mut World, mob: ActorKey, a: ActorKey, except: Option<ActorKey>) {
    if let Ok(x) = w.actor_mut(mob) {
        x.visible_actors.retain(|&v| v != a.id);
    }
    if ty(w, a) == Some(ActorType::Pc)
        && except.is_none_or(|e| e.id != a.id)
        && let Some(o) = obj_mut(w, mob)
    {
        o.st.hate.remove(&a.id);
    }
}

/// A pet sees `a` appear: its owner enters the hate table (shadows excepted).
pub fn pet_appears(w: &mut World, pet: ActorKey, a: ActorKey, owner: Option<ActorKey>) {
    add_visible(w, pet, a);
    if owner.is_some_and(|o| o.id == a.id)
        && ty(w, pet) != Some(ActorType::Shadow)
        && let Some(o) = obj_mut(w, pet)
        && !o.st.hate.contains_key(&a.id)
    {
        o.st.hate.insert(a.id, 1);
    }
}

/// The owner PC of a pet or shadow.
pub fn pet_owner(w: &World, k: ActorKey) -> Option<ActorKey> {
    match &w.resolve(k)?.actor {
        Actor::Pet(p) => p.owner_pc,
        Actor::Shadow(s) => s.base.owner_pc,
        _ => None,
    }
}
