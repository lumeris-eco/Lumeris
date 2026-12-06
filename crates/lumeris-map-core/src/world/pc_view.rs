//! How a viewing PC reacts to world events: the packets its client gets when actors appear, move, vanish and so on.
//!
//! The functions returning `Tr` return `Err(Throw)` for the intentional failure cases (a golem mover, an unexpected
//! handler, a missing map, owner or base data): a broadcast swallows it per viewer, `move_actor` aborts on it.

use lumeris_db::actor::{Actor, ActorEventType, ActorFurniture, GolemType};
use lumeris_db::data::gd;
use lumeris_db::global::{ActorType, MotionType, pos_x16to8, pos_y16to8};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::ItemType;
use lumeris_db::map::MapInfo;

use crate::events::{ChatArg, EventType, MapEventArgs, MoveType};
use crate::hooks::hooks;
use crate::ids::SessionId;
use crate::packets::world::{actor as pa, fg, item as pi};
use crate::world::broadcast::broadcast;
use crate::world::{HandlerKind, World};

/// A handler failure that aborts the rest of the current viewer reaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Throw;

type Tr = Result<(), Throw>;

pub(crate) fn map_info(w: &World, map_id: u32) -> Option<&'static MapInfo> {
    w.maps.get(&map_id).map(|m| m.info)
}

/// The viewer PC of a session; `None` when the session has no live PC.
fn viewer(w: &World, sid: SessionId) -> Option<ActorKey> {
    w.session_pc(sid).ok().filter(|&k| w.resolve(k).is_some())
}

fn xy8(info: &MapInfo, x: i16, y: i16) -> (u8, u8) {
    (pos_x16to8(x, info.width), pos_y16to8(y, info.height))
}

fn furniture_view(f: &ActorFurniture) -> fg::FurnitureView {
    fg::FurnitureView {
        actor_id: f.actor_id.0,
        item_id: f.item_id,
        pict_id: f.pict_id,
        x: f.x,
        y: f.y,
        z: f.z,
        x_axis: f.x_axis,
        y_axis: f.y_axis,
        z_axis: f.z_axis,
        motion: f.motion,
        name: f.name.clone(),
    }
}

fn is_ff_castle(item_id: u32) -> bool {
    gd().items.items.get_or_dummy(item_id).item_type == ItemType::FF_CASTLE
}

/// Owner fields of a pet appear: (actor id, char id, level, WRP ranking).
fn pet_owner(w: &World, owner: Option<ActorKey>) -> Result<(u32, u32, u8, u32), Throw> {
    let o = owner.and_then(|k| w.resolve(k)).ok_or(Throw)?;
    let pc = o.actor.as_pc().ok_or(Throw)?;
    Ok((pc.actor_id.0, pc.char_id.0, o.actor.level(), pc.wrp_ranking))
}

/// Actor `a` appears to the viewer: records it as visible and sends the appear packets for its type.
pub fn on_actor_appears(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let _ = appears(w, sid, a);
}

pub(crate) fn appears(w: &mut World, sid: SessionId, a: ActorKey) -> Tr {
    let Some(vk) = viewer(w, sid) else {
        return Ok(());
    };
    let Some(target) = w.resolve(a) else {
        return Ok(());
    };
    let aid = target.actor.actor_id;
    let ty = target.actor.actor_type();
    let (v_invisible, vid, vmap) = match w.resolve(vk) {
        Some(v) => (v.actor.invisible, v.actor.actor_id, v.actor.map_id),
        None => return Ok(()),
    };
    if v_invisible && aid != vid {
        return Ok(());
    }
    if let Ok(v) = w.actor_mut(vk)
        && !v.visible_actors.contains(&aid)
    {
        v.visible_actors.push(aid);
    }
    match ty {
        ActorType::Pc => {
            let Ok(pc) = w.pc_mut(a) else { return Ok(()) };
            if !pc.online && pc.possession_target == 0 && !pc.fictitious {
                return Ok(());
            }
            // intentional, client-visible: the temporary crit removal drops skills 1500..1507 from any PC that appears
            for i in 1500..1508 {
                pc.skills.remove(&i);
            }
            let pc = w.pc(a).map_err(|_| Throw)?;
            let info = map_info(w, vmap).ok_or(Throw)?;
            let (poss_id, poss_pos) = if pc.possession_target == 0 {
                (u32::MAX, 0xFF)
            } else {
                let t = w
                    .maps
                    .get(&vmap)
                    .and_then(|m| m.get_actor(ActorId(pc.possession_target)));
                let item = t
                    .and_then(|k| w.resolve(k))
                    .is_some_and(|t| matches!(t.actor, Actor::Item(_)));
                (
                    if item {
                        pc.actor_id.0
                    } else {
                        pc.possession_target
                    },
                    pc.possession_position as u8,
                )
            };
            let (x8, y8) = xy8(info, pc.x, pc.y);
            let p = pa::pc_appear(
                aid.0,
                x8,
                y8,
                pc.speed(),
                (pc.dir / 45) as u8,
                poss_id,
                poss_pos,
                pc.hp,
                pc.max_hp,
            );
            let sit = pc.furniture_id != 255;
            w.send(sid, p);
            if sit {
                on_actor_furniture_sit(w, sid, a, None);
            }
        }
        ActorType::Item => {
            let Some(Actor::Item(it)) = w.resolve(a).map(|m| &m.actor) else {
                return Ok(());
            };
            let info = map_info(w, it.map_id).ok_or(Throw)?;
            let (x8, y8) = xy8(info, it.x, it.y);
            let p = pi::item_actor_appear(
                aid.0,
                it.item.id,
                x8,
                y8,
                it.item.stack,
                it.item.possessioned_actor.is_some(),
                &it.comment,
                it.item.identified,
                it.item.pict_id != 0,
            );
            w.send(sid, p);
        }
        ActorType::Mob => {
            let Some(mob) = w.resolve(a).and_then(|m| m.actor.as_mob()) else {
                return Ok(());
            };
            let bd = mob.base_data.clone().ok_or(Throw)?;
            let info = map_info(w, mob.map_id).ok_or(Throw)?;
            let (x8, y8) = xy8(info, mob.x, mob.y);
            let dir8 = (mob.dir / 45) as u8;
            let (p, info_update) = if mob.another_id == 0 {
                (
                    pa::mob_appear(aid.0, bd.id, x8, y8, bd.speed, dir8, mob.hp, mob.max_hp),
                    mob.name != bd.name,
                )
            } else {
                let p = pa::another_mob_appear(
                    aid.0,
                    mob.another_id,
                    mob.camp,
                    x8,
                    y8,
                    bd.speed,
                    dir8,
                    mob.hp,
                    mob.max_hp,
                );
                (p, true)
            };
            w.send(sid, p);
            if info_update {
                crate::pc::view::on_char_info_update(w, sid, a, None);
            }
        }
        ActorType::Pet | ActorType::Partner | ActorType::Shadow => {
            let Some(m) = w.resolve(a) else { return Ok(()) };
            let (union, owner) = match &m.actor {
                Actor::Pet(p) => (0x17, pet_owner(w, p.owner_pc)?),
                Actor::Shadow(s) => {
                    let (id, ch, _, _) = pet_owner(w, s.base.owner_pc)?;
                    (0, (id, ch, 0, 0))
                }
                _ => (
                    0x17,
                    pet_owner(w, m.actor.as_partner().and_then(|p| p.owner))?,
                ),
            };
            let info = map_info(w, m.actor.map_id).ok_or(Throw)?;
            let (x8, y8) = xy8(info, m.actor.x, m.actor.y);
            let p = pa::pet_appear(&pa::PetAppear {
                id: aid.0,
                union,
                owner_actor: owner.0,
                owner_char: owner.1,
                owner_level: owner.2,
                owner_wrp: owner.3,
                x8,
                y8,
                speed: m.actor.speed(),
                dir8: (m.actor.dir / 45) as u8,
                hp: m.actor.hp,
                max_hp: m.actor.max_hp,
            });
            w.send(sid, p);
            if ty != ActorType::Shadow {
                crate::partner::send_pet_info(w, sid);
            }
        }
        ActorType::Skill => {
            let Some(Actor::Skill(s)) = w.resolve(a).map(|m| &m.actor) else {
                return Ok(());
            };
            let info = map_info(w, s.map_id).ok_or(Throw)?;
            let (x8, y8) = xy8(info, s.x, s.y);
            let p = pa::skill_appear(
                aid.0,
                s.skill.id() as u16,
                x8,
                y8,
                s.speed(),
                s.skill.level,
                (s.dir / 45) as u8,
            );
            w.send(sid, p);
        }
        ActorType::Event => {
            let Some(Actor::Event(e)) = w.resolve(a).map(|m| &m.actor) else {
                return Ok(());
            };
            // intentional, client-visible: map info is looked up by exact id, so instance maps fail here
            let info = map_info(w, e.map_id)
                .filter(|i| i.id == e.map_id)
                .ok_or(Throw)?;
            let (x8, y8) = xy8(info, e.x, e.y);
            let rope = e.event_type == ActorEventType::Rope;
            let p = pa::event_appear(aid.0, rope, x8, y8, e.event_id, e.title(), e.caster.0);
            w.send(sid, p);
        }
        ActorType::FurnitureUnit => {
            let Some(Actor::Furniture(f)) = w.resolve(a).map(|m| &m.actor) else {
                return Ok(());
            };
            let p = if is_ff_castle(f.item_id) {
                fg::ff_castle_appear()
            } else {
                fg::ff_unit_appear(aid.0, f.item_id, f.pict_id, f.x, f.z, f.y_axis)
            };
            w.send(sid, p);
        }
        ActorType::Furniture => {
            let Some(Actor::Furniture(f)) = w.resolve(a).map(|m| &m.actor) else {
                return Ok(());
            };
            let p = if vmap > 90001000 {
                if is_ff_castle(f.item_id) {
                    fg::ff_castle_appear()
                } else {
                    fg::ff_actor_appear(&furniture_view(f))
                }
            } else {
                fg::fg_actor_appear(&furniture_view(f))
            };
            w.send(sid, p);
        }
        ActorType::Golem => {
            let Some(Actor::Golem(g)) = w.resolve(a).map(|m| &m.actor) else {
                return Ok(());
            };
            let info = map_info(w, g.map_id).ok_or(Throw)?;
            let (x8, y8) = xy8(info, g.x, g.y);
            let gt: GolemType = g.golem_type;
            let p = pa::golem_appear(
                g.pict_id,
                aid.0,
                x8,
                y8,
                g.speed(),
                (g.dir / 45) as u8,
                gt as u8,
                &g.name,
                &g.title,
            );
            let motion = g.motion_loop.then_some(g.motion);
            w.send(sid, p);
            if let Some(motion) = motion {
                let arg = MapEventArgs::Chat(ChatArg {
                    motion: MotionType(motion),
                    r#loop: 1,
                    ..Default::default()
                });
                broadcast(w, EventType::Motion, Some(&arg), a, false);
            }
        }
        ActorType::AnotherMob => {}
    }
    if ty != ActorType::Furniture {
        on_actor_change_buff(w, sid, a, None);
    }
    Ok(())
}

/// Actor `a` disappears from the viewer: sends the delete packet for its type.
pub fn on_actor_disappears(
    w: &mut World,
    sid: SessionId,
    a: ActorKey,
    _args: Option<&MapEventArgs>,
) {
    let Some(vk) = viewer(w, sid) else { return };
    let Some(m) = w.resolve(a) else { return };
    let id = m.actor.actor_id;
    let p = match &m.actor {
        Actor::Pc(_) => Some(pa::actor_delete(pa::ACTOR_DELETE, id.0)),
        Actor::Item(it) => Some(pi::item_actor_disappear(
            id.0,
            it.item.stack as u8,
            it.looted_by,
        )),
        _ => match m.actor.actor_type() {
            ActorType::Mob if m.actor.as_mob().is_some_and(|x| x.another_id != 0) => {
                Some(pa::actor_delete(pa::ANOTHER_MOB_DELETE, id.0))
            }
            ActorType::Mob => Some(pa::actor_delete(pa::MOB_DELETE, id.0)),
            ActorType::Shadow | ActorType::Pet | ActorType::Partner => Some(pa::pet_delete(id.0)),
            ActorType::Skill => Some(pa::actor_delete(pa::SKILL_DELETE, id.0)),
            ActorType::Event => Some(pa::actor_delete(pa::EVENT_DISAPPEAR, id.0)),
            ActorType::Furniture => Some(pa::actor_delete(pa::FG_ACTOR_DISAPPEAR, id.0)),
            ActorType::Golem => Some(pa::actor_delete(pa::GOLEM_ACTOR_DISAPPEAR, id.0)),
            // intentional, client-visible: no delete packet for these
            _ => None,
        },
    };
    if let Ok(v) = w.actor_mut(vk)
        && let Some(i) = v.visible_actors.iter().position(|x| *x == id)
    {
        v.visible_actors.remove(i);
    }
    if let Some(p) = p {
        w.send(sid, p);
    }
}

/// Public chat of actor `a` to the viewer.
pub fn on_actor_chat(w: &mut World, sid: SessionId, a: ActorKey, args: Option<&MapEventArgs>) {
    let (Some(Some(id)), Some(MapEventArgs::Chat(c))) = (
        viewer(w, sid).map(|_| w.resolve(a).map(|m| m.actor.actor_id)),
        args,
    ) else {
        return;
    };
    w.send(sid, pa::chat_public(id.0, &c.content));
}

/// Buff change of actor `a` (not furniture); a party member of the viewer also gets the party member buff packet.
pub fn on_actor_change_buff(
    w: &mut World,
    sid: SessionId,
    a: ActorKey,
    _args: Option<&MapEventArgs>,
) {
    if viewer(w, sid).is_none() {
        return;
    }
    let Some(m) = w.resolve(a) else { return };
    if m.actor.actor_type() == ActorType::Furniture {
        return;
    }
    let p = pa::actor_buff(m.actor.actor_id.0, &m.actor.buff);
    w.send(sid, p);
    let Ok(pc) = w.pc(a) else { return };
    let me = w.session_pc(sid).and_then(|k| w.pc(k)).map(|v| v.char_id);
    let Some(party) = pc.party_id.and_then(|id| w.social.parties.get(&id)) else { return };
    if me.is_ok_and(|c| party.is_member(c)) {
        let b = crate::packets::social::party::party_member_buff(u32::from(party.index_of(pc.char_id)), pc.char_id.0, &pc.buff);
        w.send(sid, b);
    }
}

/// Shows an effect to the viewer.
pub fn on_show_effect(w: &mut World, sid: SessionId, _a: ActorKey, args: Option<&MapEventArgs>) {
    if let (Some(_), Some(MapEventArgs::Effect(e))) = (viewer(w, sid), args) {
        w.send(sid, pa::npc_show_effect(e));
    }
}

/// Furniture sit or stand-up of PC `a` (furniture id 255 means standing: id 0, old id -1).
pub fn on_actor_furniture_sit(
    w: &mut World,
    sid: SessionId,
    a: ActorKey,
    _args: Option<&MapEventArgs>,
) {
    if viewer(w, sid).is_none() {
        return;
    }
    let Ok(pc) = w.pc(a) else { return };
    let p = if pc.furniture_id != 255 {
        pa::furniture_sit_up(pc.char_id.0, pc.furniture_id, pc.furniture_id_old as i32)
    } else {
        pa::furniture_sit_up(pc.char_id.0, 0, -1)
    };
    w.send(sid, p);
}

/// Actor `m` starts moving, seen by the viewer.
#[allow(clippy::too_many_arguments)]
pub fn on_actor_starts_moving(
    w: &mut World,
    sid: SessionId,
    m: ActorKey,
    pos: [i16; 3],
    dir: u16,
    speed: u16,
    move_type: MoveType,
) {
    let _ = starts_moving(w, sid, m, pos, dir, speed, move_type);
}

/// Unseen mover: appears first (not in the viewer's visible list and not the viewer itself).
fn appear_if_unseen(w: &mut World, sid: SessionId, vk: ActorKey, m: ActorKey) -> Tr {
    let mid = w.resolve(m).map(|x| x.actor.actor_id);
    let seen = w.resolve(vk).is_some_and(|v| {
        mid.is_some_and(|id| v.actor.visible_actors.contains(&id) || id == v.actor.actor_id)
    });
    if !seen { appears(w, sid, m) } else { Ok(()) }
}

pub(crate) fn starts_moving(
    w: &mut World,
    sid: SessionId,
    m: ActorKey,
    pos: [i16; 3],
    dir: u16,
    _speed: u16,
    move_type: MoveType,
) -> Tr {
    let Some(vk) = viewer(w, sid) else {
        return Ok(());
    };
    appear_if_unseen(w, sid, vk, m)?;
    let Some(ma) = w.resolve(m) else {
        return Ok(());
    };
    let id = ma.actor.actor_id.0;
    let p = match ma.actor.actor_type() {
        ActorType::Furniture => pa_reconfig(id, pos, dir),
        ActorType::Skill => pa::skill_move(id, pos[0], pos[1]),
        ty => {
            let mut mt = if dir <= 360 {
                match ty {
                    ActorType::Shadow if ma.rt.handler != HandlerKind::Pet => return Err(Throw),
                    // intentional: golems carry a `Null` handler, so a golem mover fails here
                    ActorType::Mob | ActorType::Golem if ma.rt.handler != HandlerKind::Mob => {
                        return Err(Throw);
                    }
                    ActorType::Mob | ActorType::Golem | ActorType::Shadow => {
                        if (hooks().ai.ai_busy)(w, m).unwrap_or(false) {
                            MoveType::RUN
                        } else {
                            MoveType::WALK
                        }
                    }
                    ActorType::Pc if ma.rt.handler == HandlerKind::Pc(None) => return Err(Throw),
                    // a PC with a bot AI walks unless busy; no AI object => RUN
                    ActorType::Pc => match (hooks().ai.ai_busy)(w, m) {
                        Some(false) => MoveType::WALK,
                        _ => MoveType::RUN,
                    },
                    _ => MoveType::RUN,
                }
            } else {
                MoveType::FORCE_MOVEMENT
            };
            if move_type != MoveType::RUN {
                mt = move_type;
            }
            pa::actor_move(id, pos[0], pos[1], if dir <= 360 { dir } else { 0 }, mt.0)
        }
    };
    w.send(sid, p);
    Ok(())
}

fn pa_reconfig(id: u32, pos: [i16; 3], dir: u16) -> Vec<u8> {
    fg::fg_furniture_reconfig(id, pos[0], pos[1], pos[2], dir)
}

/// Actor `m` stops moving, seen by the viewer (a direction above 360 sends the raw stop at the viewer's position).
pub fn on_actor_stops_moving(
    w: &mut World,
    sid: SessionId,
    m: ActorKey,
    pos: [i16; 3],
    dir: u16,
    speed: u16,
) {
    let _ = stops_moving(w, sid, m, pos, dir, speed);
}

pub(crate) fn stops_moving(
    w: &mut World,
    sid: SessionId,
    m: ActorKey,
    pos: [i16; 3],
    dir: u16,
    _speed: u16,
) -> Tr {
    let Some(vk) = viewer(w, sid) else {
        return Ok(());
    };
    appear_if_unseen(w, sid, vk, m)?;
    let Some(ma) = w.resolve(m) else {
        return Ok(());
    };
    let p = if dir <= 360 {
        pa::actor_move(
            ma.actor.actor_id.0,
            pos[0],
            pos[1],
            dir,
            MoveType::CHANGE_DIR.0,
        )
    } else {
        let map_id = ma.actor.map_id;
        let Some(v) = w.resolve(vk) else {
            return Ok(());
        };
        pa::move_stop_raw(map_id, v.actor.x, v.actor.y)
    };
    w.send(sid, p);
    Ok(())
}

/// The viewer itself teleports: a VANISH2 move to (`x`, `y`).
pub fn on_teleport(w: &mut World, sid: SessionId, x: i16, y: i16) {
    let Some(v) = viewer(w, sid).and_then(|k| w.resolve(k)) else {
        return;
    };
    let p = pa::actor_move(v.actor.actor_id.0, x, y, v.actor.dir, MoveType::VANISH2.0);
    w.send(sid, p);
}

/// Sends the furniture of `list` as one flying garden appear packet.
pub fn on_actor_furniture_list(w: &mut World, sid: SessionId, list: &[ActorKey]) {
    let Some(map_id) = viewer(w, sid)
        .and_then(|k| w.resolve(k))
        .map(|v| v.actor.map_id)
    else {
        return;
    };
    let views: Vec<_> = list
        .iter()
        .filter_map(|&k| match w.resolve(k).map(|m| &m.actor) {
            Some(Actor::Furniture(f)) => Some(furniture_view(f)),
            _ => None,
        })
        .collect();
    w.send(sid, fg::ff_actors_appear(map_id, &views));
}
