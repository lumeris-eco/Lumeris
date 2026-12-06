//! Per-viewer packets for combat events: skill use, attack results, level-ups, status and attack-type changes.

use lumeris_db::actor::Actor;
use lumeris_db::ids::ActorKey;

use crate::combat::skill::{aid, send_change_status};
use crate::events::{MapEventArgs, SkillArg, SkillArgType};
use crate::ids::SessionId;
use crate::packets::combat::{self as pk, Lists};
use crate::world::World;

fn skill_arg(args: Option<&MapEventArgs>) -> Option<&SkillArg> {
    match args {
        Some(MapEventArgs::Skill(a)) => Some(a),
        _ => None,
    }
}

fn viewer(w: &World, sid: SessionId) -> Option<(ActorKey, bool)> {
    let k = w.session_pc(sid).ok()?;
    Some((k, w.pc(k).ok()?.online))
}

fn ids(w: &World, arg: &SkillArg) -> Vec<u32> {
    arg.affected_actors.iter().map(|&k| aid(w, k)).collect()
}

fn lists<'a>(ids: &'a [u32], arg: &'a SkillArg) -> Option<Lists<'a>> {
    let l = Lists { ids, hp: &arg.hp, mp: &arg.mp, sp: &arg.sp, flag: &arg.flag };
    // a list shorter than the affected actors sends nothing to this viewer
    l.complete().then_some(l)
}

/// Sends a skill or item use (cast, activation, attack) to the viewer.
pub fn on_actor_skill_use(w: &mut World, sid: SessionId, a: ActorKey, args: Option<&MapEventArgs>) {
    let Some(arg) = skill_arg(args) else { return };
    let src = aid(w, a);
    let skill = arg.skill.as_ref().map(|s| (s.id() as u16, s.level));
    let id_list = ids(w, arg);
    let pkt = match arg.arg_type {
        SkillArgType::ItemCast => {
            let Some(item) = &arg.item else { return };
            let base = item.base_data(&lumeris_db::data::gd().items.items);
            pk::item_use(item.id, src, arg.result, arg.d_actor, base.activate_skill as u16, base.cast as u32, arg.x, arg.y)
        }
        SkillArgType::ItemActive => {
            let Some(item) = &arg.item else { return };
            let Some(l) = lists(&id_list, arg) else { return };
            if arg.d_actor == 0xFFFF_FFFF {
                pk::item_active_floor(item.id, src, l, arg.x, arg.y)
            } else {
                let me = w.session_pc(sid).map_or(0, |k| aid(w, k));
                pk::item_active(arg.d_actor == me, item.id, src, l)
            }
        }
        SkillArgType::Cast => {
            let (id, lv) = skill.unwrap_or_default();
            pk::cast_result(id, arg.result as u8, src, arg.delay, arg.d_actor, arg.x, arg.y, lv)
        }
        SkillArgType::Active => {
            let Some(l) = lists(&id_list, arg) else { return };
            if arg.d_actor != 0xFFFF_FFFF {
                pk::skill_active(skill, src, arg.d_actor, l, arg.x, arg.y)
            } else {
                pk::skill_active_floor(skill, src, l, arg.x, arg.y)
            }
        }
        SkillArgType::ActorActive => {
            let Some(l) = lists(&id_list, arg) else { return };
            pk::skill_active_actor(src, l)
        }
        SkillArgType::Attack => return on_attack(w, sid, a, args),
    };
    w.send(sid, pkt);
}

/// Sends the actor's battle status (0x0FA6).
pub fn on_player_change_status(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(pc) = w.pc(a) else { return };
    let p = pk::change_status(aid(w, a), pc.battle_status);
    w.send(sid, p);
}

/// Sends an attack result (single target) or combo (several targets) to the viewer.
pub fn on_attack(w: &mut World, sid: SessionId, a: ActorKey, args: Option<&MapEventArgs>) {
    let Some(arg) = skill_arg(args) else { return };
    if let Some((me, _)) = viewer(w, sid)
        && w.resolve(a).is_some_and(|x| matches!(&x.actor, Actor::Mob(m) if !m.another))
        && arg.affected_actors.iter().any(|&k| aid(w, k) == aid(w, me))
        && arg.hp.iter().any(|&h| h < 0)
        && w.pc(me).is_ok_and(|pc| pc.battle_status == 0)
    {
        // intentional: damage values are positive, so this negative-hp check almost never fires
        if let Ok(pc) = w.pc_mut(me) {
            pc.battle_status = 1;
        }
        send_change_status(w, me);
    }
    let ty = if arg.result >= 0 { arg.attack_type } else { arg.result as u8 };
    let id_list = ids(w, arg);
    let pkt = if id_list.len() == 1 {
        let (Some(&hp), Some(&mp), Some(&sp), Some(&f)) = (arg.hp.first(), arg.mp.first(), arg.sp.first(), arg.flag.first())
        else {
            return;
        };
        pk::attack_result(arg.s_actor, id_list[0], ty, hp, mp, sp, f, arg.delay)
    } else {
        let Some(l) = lists(&id_list, arg) else { return };
        pk::attack_combo(arg.s_actor, l, ty, arg.delay, arg.skill.as_ref().map(|s| (s.id(), s.level)))
    };
    w.send(sid, pkt);
}

/// Sends level-up (0x023F), only while the viewer is online.
pub fn on_level_up(w: &mut World, sid: SessionId, a: ActorKey, args: Option<&MapEventArgs>) {
    let Some(arg) = skill_arg(args) else { return };
    if !viewer(w, sid).is_some_and(|(_, online)| online) {
        return;
    }
    let level = w.resolve(a).map_or(0, |x| x.actor.level());
    let p = pk::level_up(aid(w, a), level, arg.x);
    w.send(sid, p);
}

/// Sends the attack type (0x0FBF), only while the viewer is online and connected.
pub fn on_actor_change_attack_type(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let connected = w.session(sid).is_ok_and(|s| s.state != crate::session::SessionState::Disconnected);
    if !connected || !viewer(w, sid).is_some_and(|(_, online)| online) {
        return;
    }
    let Ok(pc) = w.pc(a) else { return };
    let p = pk::attack_type(aid(w, a), pc.status.attack_type as u8);
    w.send(sid, p);
}

/// Sends the skill cancel (0x138A).
pub fn on_actor_skill_cancel(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let p = pk::skill_cancel(aid(w, a));
    w.send(sid, p);
}
