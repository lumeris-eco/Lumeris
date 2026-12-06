//! One mob AI tick.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{ActorType, pos_x16to8, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::numcast::cast_i16_f64;
use lumeris_map_core::world::spatial::get_length_d;
use lumeris_map_core::world::{HandlerKind, World};

use super::{CmdStatus, Mover, attack, me, move_cmd::MoveCmd, obj, obj_mut};

/// True when an online, living, non-transparent PC is among the mob's visible actors.
fn has_player_in_sight(w: &World, mob: ActorKey) -> bool {
    let Some(a) = w.resolve(mob) else { return false };
    let map = a.actor.map_id;
    a.actor.visible_actors.iter().any(|&id| {
        super::get_actor(w, map, id)
            .and_then(|k| w.pc(k).ok().map(|p| (k, p)))
            .is_some_and(|(k, p)| p.online && p.hp > 0 && !super::buff(w, k, BuffFlag::Transparent))
    })
}

/// One AI tick. RNG: per-AI wander draws `next(150, 450)`, then per attempt two `next(-100, 100)` (at most 100
/// attempts), on failure `next(2000, 5000)`; world draws through `MoveCmd::new`, the attack update and the mover
/// update, in that order.
pub fn callback(w: &mut World, mob: ActorKey) {
    let Some(m) = me(w, mob) else { return };
    if super::buff(w, mob, BuffFlag::Dead) {
        return;
    }
    let Some(info) = w.maps.get(&m.map_id).map(|x| x.info) else { return };
    // a mob inside a no-spawn zone dies
    if !info.no_spawn_zones.is_empty()
        && info.is_in_no_spawn_zone(pos_x16to8(m.x, info.width), pos_y16to8(m.y, info.height))
    {
        // intentional: pets, shadows and the PC robot are left alone, so their tick ends here every time inside
        // the zone
        if w.resolve(mob).map(|a| a.rt.handler) != Some(HandlerKind::Mob) {
            return;
        }
        // intentional: the no-spawn-zone death drops no loot
        lumeris_map_core::combat::mob::on_die_with(w, mob, false);
        return;
    }
    // a vanished master counts as one on another map
    if let Some(master) = obj(w, mob).and_then(|o| o.st.master) {
        let gone = match w.resolve(master) {
            None => true,
            Some(a) => a.actor.map_id != m.map_id || a.actor.as_pc().is_some_and(|p| !p.online),
        };
        // intentional: the master-gone death is a full `on_die` (exp/drops)
        if gone {
            lumeris_map_core::events::on_die(w, mob);
            return;
        }
    }
    let Some(o) = obj_mut(w, mob) else { return };
    // hate cancels a wander move
    if !o.st.hate.is_empty() && o.commands.has_move() {
        o.commands.mover = None;
    }
    // no mover: idle behaviour, or the fast period while hating
    if o.commands.attack.is_some() && o.commands.mover.is_none() {
        if o.st.hate.is_empty() {
            idle(w, mob);
        } else {
            super::fast_period(w, mob, 300, 500);
        }
    }
    run_commands(w, mob);
}

/// The tick with an empty hate table: aggro-pending, return-to-spawn or wander.
fn idle(w: &mut World, mob: ActorKey) {
    let Some(m) = me(w, mob) else { return };
    let Some(info) = w.maps.get(&m.map_id).map(|x| x.info) else { return };
    let Some(o) = obj(w, mob) else { return };
    let (xs, ys, range) = (o.st.x_spawn, o.st.y_spawn, o.st.move_range);
    let aggro = o.has(ai_flag::ACTIVE) && !o.has(ai_flag::NO_ATTACK) && has_player_in_sight(w, mob);
    let no_move = obj(w, mob).is_some_and(|o| o.has(ai_flag::NO_MOVE));
    if aggro {
        if let Some(o) = obj_mut(w, mob) {
            o.st.period_ms = 250;
        }
    } else if no_move || m.speed == 0 {
    } else if ((i32::from(m.x) - i32::from(xs)).abs() > 4000 || (i32::from(m.y) - i32::from(ys)).abs() > 4000) && range != 0 {
        let len = get_length_d(xs, ys, m.x, m.y);
        let sp = f64::from(m.speed);
        let x = cast_i16_f64(f64::from(m.x) + f64::from(i32::from(xs) - i32::from(m.x)) / len * sp);
        let y = cast_i16_f64(f64::from(m.y) + f64::from(i32::from(ys) - i32::from(m.y)) / len * sp);
        add_move(w, mob, x, y);
    } else {
        // intentional: the wander ignores the move range
        let Some(o) = obj_mut(w, mob) else { return };
        let distance = f64::from(o.rng.next(150, 450));
        let (mut x, mut y);
        let (mut x8, mut y8);
        let mut counter = 0;
        loop {
            x = f64::from(o.rng.next(-100, 100));
            y = f64::from(o.rng.next(-100, 100));
            let len = get_length_d(0, 0, cast_i16_f64(x), cast_i16_f64(y));
            x = x / len * distance + f64::from(m.x);
            y = y / len * distance + f64::from(m.y);
            x8 = pos_x16to8(cast_i16_f64(x), info.width);
            y8 = pos_y16to8(cast_i16_f64(y), info.height);
            x8 = clamp_cell(x8, info.width);
            y8 = clamp_cell(y8, info.height);
            counter += 1;
            let ok = info.walkable_at(x8, y8) == Some(2) && !info.is_in_no_spawn_zone(x8, y8);
            if ok || counter >= 100 {
                break;
            }
        }
        if info.walkable_at(x8, y8) == Some(2) && !info.is_in_no_spawn_zone(x8, y8) {
            add_move(w, mob, cast_i16_f64(x), cast_i16_f64(y));
        } else {
            o.st.period_ms = o.rng.next(2000, 5000);
        }
    }
}

/// `v` clamped to `dim - 1`, computed in wrapping i32 and kept as the low byte (a 0-wide map gives 255, no underflow).
pub fn clamp_cell(v: u8, dim: u16) -> u8 {
    if u16::from(v) >= dim { dim.wrapping_sub(1) as u8 } else { v }
}

fn add_move(w: &mut World, mob: ActorKey, x: i16, y: i16) {
    let mv = MoveCmd::new(w, mob, x, y);
    if let Some(o) = obj_mut(w, mob) {
        o.commands.add(Mover::Move(mv));
        o.st.period_ms = 1200;
    }
}

/// Runs the attack command, then the mover present at the snapshot; a finished mover is dropped, a finished move
/// re-rolls the period `rng.next(2000, 5000)`.
fn run_commands(w: &mut World, mob: ActorKey) {
    let Some(o) = obj_mut(w, mob) else { return };
    let epoch = o.epoch;
    let snap_mover = o.commands.mover.as_ref().map(|(s, _)| *s);
    if let Some(mut a) = o.commands.attack.take() {
        if a.status != CmdStatus::Finished {
            attack::update(w, mob, &mut a);
        }
        if let Some(o) = obj_mut(w, mob)
            && o.epoch == epoch
            && o.commands.attack.is_none()
        {
            o.commands.attack = Some(a);
        }
    }
    let Some(serial) = snap_mover else { return };
    let Some(o) = obj_mut(w, mob) else { return };
    if o.epoch != epoch || o.commands.mover.as_ref().is_none_or(|(s, _)| *s != serial) {
        return;
    }
    let Some((s, mut mv)) = o.commands.mover.take() else { return };
    if mv.status() != CmdStatus::Finished {
        match &mut mv {
            Mover::Move(m) => m.update(w, mob),
            Mover::Chase(c) => c.update(w, mob),
        }
    }
    let Some(o) = obj_mut(w, mob) else { return };
    if o.epoch != epoch || o.commands.mover.is_some() {
        return;
    }
    if mv.status() == CmdStatus::Finished {
        if matches!(mv, Mover::Move(_)) {
            o.st.period_ms = o.rng.next(2000, 5000);
        }
    } else {
        o.commands.mover = Some((s, mv));
    }
}

/// True when `k` is an actor of type `t`.
pub fn is_type(w: &World, k: ActorKey, t: ActorType) -> bool {
    w.resolve(k).is_some_and(|a| a.actor.actor_type() == t)
}
