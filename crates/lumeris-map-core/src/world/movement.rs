//! Movement: `move_actor`, `teleport_actor` and the player move handler (0x11F8).

use std::time::Duration;

use tokio::time::Instant;

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{ActorType, MotionType};
use lumeris_db::ids::ActorKey;
use lumeris_lib::Packet;

use crate::HResult;
use crate::combat::additions::end_and_remove;
use crate::events::{self, EventType, MoveType};
use crate::hooks::hooks;
use crate::ids::SessionId;
use crate::packets::world::map::ClientPlayerMove;
use crate::pc::PcSession;
use crate::session::SessionState;
use crate::world::actors::possessed_actors;
use crate::world::broadcast::broadcast;
use crate::world::pc_view::{self, Throw};
use crate::world::region::{get_region, neighbours};
use crate::world::visibility::{can_see, can_see_at, can_see_from, send_visible_actors_to_actor};
use crate::world::{HandlerKind, World};

/// Whether a move starts or stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    Start,
    Stop,
}

type Tr = Result<(), Throw>;

fn handler(w: &World, k: ActorKey) -> Option<HandlerKind> {
    w.resolve(k).map(|a| a.rt.handler)
}

fn is_ai(h: HandlerKind) -> bool {
    matches!(
        h,
        HandlerKind::Mob | HandlerKind::Pet | HandlerKind::Partner | HandlerKind::Skill
    )
}

/// Tells `viewer` that `src` appears. An error is passed up, not caught per viewer, so it aborts the whole move.
fn ev_appear(w: &mut World, viewer: ActorKey, src: ActorKey) -> Tr {
    match handler(w, viewer) {
        Some(HandlerKind::Pc(Some(sid))) => pc_view::appears(w, sid, src),
        Some(h) if is_ai(h) => {
            (hooks().ai.on_actor_appears)(w, viewer, src);
            Ok(())
        }
        _ => Ok(()),
    }
}

fn ev_disappear(w: &mut World, viewer: ActorKey, src: ActorKey) {
    events::dispatch(w, EventType::Disappear, viewer, src, None);
}

#[allow(clippy::too_many_arguments)]
fn ev_move(
    w: &mut World,
    kind: MoveKind,
    v: ActorKey,
    m: ActorKey,
    pos: [i16; 3],
    dir: u16,
    speed: u16,
    mt: MoveType,
) -> Tr {
    match (handler(w, v), kind) {
        (Some(HandlerKind::Pc(Some(sid))), MoveKind::Start) => {
            pc_view::starts_moving(w, sid, m, pos, dir, speed, mt)
        }
        (Some(HandlerKind::Pc(Some(sid))), MoveKind::Stop) => {
            pc_view::stops_moving(w, sid, m, pos, dir, speed)
        }
        (_, MoveKind::Start) => {
            events::on_actor_starts_moving(w, v, m, pos, dir, speed, mt);
            Ok(())
        }
        (_, MoveKind::Stop) => {
            events::on_actor_stops_moving(w, v, m, pos, dir, speed);
            Ok(())
        }
    }
}

/// Moves actor `m` to `pos`: informs the viewers, updates position, direction and region; possessing actors follow.
#[allow(clippy::too_many_arguments)]
pub fn move_actor(
    w: &mut World,
    kind: MoveKind,
    m: ActorKey,
    pos: [i16; 3],
    dir: u16,
    speed: u16,
    send_to_self: bool,
    move_type: MoveType,
) {
    for n in ["Meditatioon", "Hiding", "fish", "IAmTree"] {
        end_and_remove(w, m, n);
    }
    let Some(a) = w.resolve(m) else { return };
    let (mut pos, mut dir, mut send_to_self) = (pos, dir, send_to_self);
    let ty = a.actor.actor_type();
    let knock_back = a.actor.hp == 0 && !matches!(ty, ActorType::Golem | ActorType::Skill);
    if knock_back {
        pos = [a.actor.x, a.actor.y, pos[2]];
        dir = 600;
        send_to_self = true;
    }
    let sid = match a.rt.handler {
        HandlerKind::Pc(s) => s,
        _ => None,
    };
    if let Some(wait) = a.actor.as_pc().map(|pc| pc.c_int["WaitEventID"]) {
        if wait != 0 {
            if let Some(sid) = sid {
                crate::script::event_activate(w, sid, wait as u32);
            }
            if let Ok(pc) = w.pc_mut(m) {
                pc.c_int["WaitEventID"] = 0;
            }
        }
        if w.actor(m).is_ok_and(|a| a.buff.test(BuffFlag::Sit)) {
            if let Ok(a) = w.actor_mut(m) {
                a.buff.set(BuffFlag::Sit, false);
            }
            broadcast(w, EventType::BuffChange, None, m, true);
        }
        if let Ok(pc) = w.pc_mut(m) {
            pc.motion = MotionType::STAND;
            pc.motion_loop = false;
        }
        if !knock_back {
            let map_id = w.actor(m).map(|a| a.map_id).unwrap_or(0);
            for i in possessed_actors(w, m) {
                if i != m && w.actor(i).is_ok_and(|a| a.map_id == map_id) {
                    // intentional, client-visible: the follow-move drops move_type and send_to_self
                    move_actor(w, kind, i, pos, dir, speed, false, MoveType::RUN);
                }
            }
            party_position(w, m, sid);
        }
    }
    if knock_back {
        let _ = ev_move(w, MoveKind::Stop, m, m, pos, 600, speed, MoveType::RUN);
    } else if inform(w, kind, m, pos, dir, speed, send_to_self, move_type).is_err() {
        // intentional: an error while informing viewers aborts the rest, position update included
        return;
    }
    let Some(a) = w.resolve_mut(m) else { return };
    let c = &mut a.actor;
    c.last_x = c.x;
    c.last_y = c.y;
    c.x = pos[0];
    c.y = pos[1];
    if let Actor::Furniture(f) = c {
        // intentional: a knock-back of furniture ends here, so z, dir and region keep their old values
        if knock_back {
            return;
        }
        f.z = pos[2];
    }
    if dir <= 360 {
        c.dir = dir;
    }
    let (old, new, map_id) = (
        c.region,
        get_region(f32::from(pos[0]), f32::from(pos[1])),
        c.map_id,
    );
    if old != new {
        c.region = new;
        if let Some(map) = w.maps.get_mut(&map_id) {
            map.region_remove(old, m);
            map.region_push(new, m);
        }
    }
}

/// The party position update of a move (at most every 2 s).
fn party_position(w: &mut World, m: ActorKey, sid: Option<SessionId>) {
    let Ok(pc) = w.pc(m) else { return };
    let (online, party, char_id) = (pc.online, pc.party_id, pc.char_id);
    let Some(s) = sid.and_then(|s| w.sessions.get_mut(&s)) else {
        return;
    };
    if !online {
        return;
    }
    let now = tokio::time::Instant::now();
    if s.world
        .move_stamp
        .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(2))
    {
        s.world.move_stamp = Some(now);
        if party.is_some() {
            crate::social::party::update_member_position(w, char_id);
        }
    }
}

/// Informs the viewers in the neighbour regions of a move, in both directions (who sees `m`, whom `m` sees).
#[allow(clippy::too_many_arguments)]
fn inform(
    w: &mut World,
    kind: MoveKind,
    m: ActorKey,
    pos: [i16; 3],
    dir: u16,
    speed: u16,
    to_self: bool,
    mt: MoveType,
) -> Tr {
    let Some((map_id, region, mid)) = w
        .resolve(m)
        .map(|a| (a.actor.map_id, a.actor.region, a.actor.actor_id))
    else {
        return Ok(());
    };
    for r in neighbours(region, 10000) {
        let Some(list) = w
            .maps
            .get(&map_id)
            .and_then(|x| x.actors_by_region.get(&r))
            .cloned()
        else {
            continue;
        };
        for v in list {
            // still in region `r` of this map: an earlier event of this loop may have moved or removed it; a deleted
            // actor (respawn-pending mob, unequipped partner) keeps its stale map/region fields, so check the map too
            let Some(vid) = w
                .resolve(v)
                .filter(|a| a.actor.map_id == map_id && a.actor.region == r)
                .map(|a| a.actor.actor_id)
                .filter(|_| w.maps.get(&map_id).is_some_and(|x| x.actors_by_id.get(&v.id) == Some(&v)))
            else {
                continue;
            };
            if vid == mid && !to_self {
                continue;
            }
            if can_see(w, v, m) {
                if can_see_at(w, v, m, pos[0], pos[1]) {
                    ev_move(w, kind, v, m, pos, dir, speed, mt)?;
                } else {
                    ev_disappear(w, v, m);
                }
            } else if can_see_at(w, v, m, pos[0], pos[1]) {
                ev_appear(w, v, m)?;
                ev_move(w, kind, v, m, pos, dir, speed, mt)?;
            }
            if can_see(w, m, v) {
                if !can_see_from(w, m, pos[0], pos[1], v) {
                    ev_disappear(w, m, v);
                }
            } else if can_see_from(w, m, pos[0], pos[1], v) {
                ev_appear(w, m, v)?;
            }
        }
    }
    Ok(())
}

/// Teleports actor `s` to (`x`, `y`) on its current map; hiding, fishing and similar additions end first.
pub fn teleport_actor(w: &mut World, s: ActorKey, x: i16, y: i16) {
    for n in [
        "Meditatioon",
        "Hiding",
        "fish",
        "Cloaking",
        "IAmTree",
        "Invisible",
    ] {
        end_and_remove(w, s, n);
    }
    let Some(a) = w.resolve(s) else { return };
    if a.actor.hp == 0 {
        return;
    }
    let is_pc = a.actor.as_pc().is_some();
    if !is_pc {
        broadcast(w, EventType::Disappear, None, s, false);
    }
    let Some(a) = w.resolve_mut(s) else { return };
    let (old, map_id) = (a.actor.region, a.actor.map_id);
    a.actor.x = x;
    a.actor.y = y;
    a.actor.region = get_region(f32::from(x), f32::from(y));
    let (new, h, dir, speed) = (a.actor.region, a.rt.handler, a.actor.dir, a.actor.speed());
    if let Some(map) = w.maps.get_mut(&map_id) {
        map.region_remove(old, s);
        map.region_push(new, s);
    }
    match h {
        HandlerKind::Pc(_) => events::on_teleport(w, s, x, y),
        // intentional, client-visible: for these handlers the teleport ends here, so no APPEAR follows
        HandlerKind::Mob | HandlerKind::Pet | HandlerKind::Partner | HandlerKind::Item => return,
        HandlerKind::Skill | HandlerKind::Null => {}
    }
    if is_pc {
        // intentional, client-visible: the position is already updated, so viewers near the old spot keep the PC
        move_actor(
            w,
            MoveKind::Start,
            s,
            [x, y, 0],
            dir,
            speed,
            false,
            MoveType::VANISH2,
        );
    } else {
        broadcast(w, EventType::Appear, None, s, false);
    }
    send_visible_actors_to_actor(w, s);
}

/// Takes one client step (Chebyshev distance) from the move budget. The budget refills at twice the speed per real
/// second and is capped at 3 s of that plus two tiles, so neither idle time nor a packet flood adds up past the cap.
fn take_step(pc: &mut PcSession, now: Instant, speed: u16, from: [i16; 2], to: [i16; 2]) -> bool {
    let rate = f64::from(speed) * 2.0;
    let cap = rate * 3.0 + 200.0;
    let refill = pc.move_check_stamp.map_or(cap, |t| now.saturating_duration_since(t).as_secs_f64() * rate);
    pc.move_budget = (pc.move_budget + refill).min(cap);
    pc.move_check_stamp = Some(now);
    let step = (0..2).map(|i| (i32::from(from[i]) - i32::from(to[i])).abs()).max().map_or(0.0, f64::from);
    if step > pc.move_budget {
        return false;
    }
    pc.move_budget -= step;
    true
}

/// security: a PC cannot move off the map, onto or through a wall (walkable 0), or while held by Stun, Sleep,
/// Frozen, Stone or `CannotMove` (root).
fn may_stand(w: &World, k: ActorKey, from: [i16; 2], x: i16, y: i16) -> bool {
    if ["Stun", "Sleep", "Frozen", "Stone", "CannotMove"].iter().any(|n| crate::combat::additions::has(w, k, n)) {
        return false;
    }
    let Some(info) = w.actor(k).ok().and_then(|a| w.maps.get(&a.map_id)).map(|m| m.info) else { return true };
    // pos_x16to8 / pos_y16to8 put a cell's centre on the whole number, so the cell is that number +-0.5: +0.5 before
    // the floor gives the cell the client stands in (without it the server's cells sat half a cell off the client's and
    // refused paths the client walks, e.g. Downtown 140-142,167-169). No clamp: an off-map position stays off the map.
    let walkable = |x: i16, y: i16| {
        let tx = (f64::from(x) - 50.0) / 100.0 + f64::from(info.width) / 2.0 + 0.5;
        let ty = -(f64::from(y) + 50.0) / 100.0 + f64::from(info.height) / 2.0 + 0.5;
        let inside = (0.0..f64::from(info.width)).contains(&tx) && (0.0..f64::from(info.height)).contains(&ty);
        inside.then(|| info.tile_passable_at(tx as u8, ty as u8).unwrap_or(false))
    };
    // a point within a quarter tile of a walkable cell counts: the client cuts wall corners by a little (Uptown's west
    // side), and with half-tile samples a 1-tile wall still has a sample more than a quarter tile deep
    let near = |x: i16, y: i16| {
        let off = [(0, 0), (-25, -25), (25, -25), (-25, 25), (25, 25)];
        if off.iter().any(|&(ox, oy)| walkable(x.saturating_add(ox), y.saturating_add(oy)) == Some(true)) {
            Some(true)
        } else {
            walkable(x, y)
        }
    };
    // security: the cells between must be walkable too (else one budget-sized step jumps ~26 tiles past a wall),
    // sampled every half tile. The map file's own grid is used: `MapObjects.dat` footprints block cells the client
    // walks through (Uptown's east gate). A PC on a blocked cell may move within the blocked run it stands in, but
    // never from a walkable cell onto or across a blocked one (else walls could be chained).
    let (dx, dy) = (i32::from(x) - i32::from(from[0]), i32::from(y) - i32::from(from[1]));
    let n = (dx.abs().max(dy.abs()) / 50).max(1);
    let mut leaving = walkable(from[0], from[1]) == Some(false);
    for i in 1..=n {
        let at = |o: i16, d: i32| (i32::from(o) + d * i / n) as i16;
        match near(at(from[0], dx), at(from[1], dy)) {
            Some(true) => leaving = false,
            Some(false) if leaving => {}
            _ => return false,
        }
    }
    true
}

/// Player move (0x11F8).
pub fn on_move(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let mv = ClientPlayerMove::parse(&p.data)?;
    let k = w.session_pc(sid)?;
    if !w.pc(k)?.online || w.session(sid)?.state != SessionState::Loaded {
        return Ok(());
    }
    let (speed, cur) = w.actor(k).map(|a| (a.speed(), [a.x, a.y]))?;
    let mt = MoveType(mv.move_type);
    // security: every client move is bounded, so no x/y can teleport; a step past the budget is answered with the
    // server position instead. CHANGE_DIR counts too, since it moves the actor as well.
    if matches!(mt, MoveType::RUN | MoveType::WALK | MoveType::CHANGE_DIR) {
        let stand = may_stand(w, k, cur, mv.x, mv.y);
        if !stand || !take_step(&mut w.session_mut(sid)?.player, Instant::now(), speed, cur, [mv.x, mv.y]) {
            tracing::debug!("move refused: {cur:?} -> ({}, {}), {}", mv.x, mv.y, if stand { "step budget" } else { "blocked" });
            move_actor(w, MoveKind::Stop, k, [cur[0], cur[1], 0], mv.dir, speed, true, MoveType::RUN);
            return Ok(());
        }
    }
    let pos = [mv.x, mv.y, 0];
    match mt {
        MoveType::RUN => move_actor(
            w,
            MoveKind::Start,
            k,
            pos,
            mv.dir,
            speed,
            false,
            MoveType::RUN,
        ),
        MoveType::CHANGE_DIR => move_actor(
            w,
            MoveKind::Stop,
            k,
            pos,
            mv.dir,
            speed,
            false,
            MoveType::RUN,
        ),
        MoveType::WALK => move_actor(
            w,
            MoveKind::Start,
            k,
            pos,
            mv.dir,
            speed,
            false,
            MoveType::WALK,
        ),
        _ => {}
    }
    crate::partner::reset_partner_idle_timer(w, k);
    let next = w.pc(k)?.c_int["NextMoveEventID"];
    if next != 0 {
        let pc = w.pc_mut(k)?;
        pc.c_int["NextMoveEventID"] = 0;
        pc.c_int.remove("NextMoveEventID");
        crate::script::event_activate(w, sid, next as u32);
    }
    w.actor_mut(k)?.t_time["SpecialBladeAttackInterval"] = chrono::Local::now().naive_local();
    Ok(())
}

#[cfg(test)]
mod move_bound_tests {
    use super::*;

    #[test]
    fn take_step_rejects_a_teleport() {
        let t0 = Instant::now();
        let mut pc = PcSession::default();
        assert!(take_step(&mut pc, t0, 410, [1000, 1000], [1400, 1000]));
        assert!(!take_step(&mut pc, t0 + Duration::from_millis(200), 410, [1400, 1000], [9000, 1000]));
        assert!(!take_step(&mut PcSession::default(), t0, 410, [0, 0], [i16::MAX, i16::MIN]));
    }
}
