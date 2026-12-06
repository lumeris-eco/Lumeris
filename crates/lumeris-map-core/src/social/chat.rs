//! Chat, motions, signs, gifts and the PC side of their map events.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_db::global::MotionType;
use lumeris_db::ids::ActorKey;
use lumeris_lib::Packet;

use crate::HResult;
use crate::events::{ChatArg, EventType, MapEventArgs};
use crate::ids::SessionId;
use crate::packets::social::chat as pk;
use crate::partner::TalkEvent;
use crate::server::{Server, StepKind};
use crate::world::World;
use crate::world::broadcast::broadcast;

pub use super::shop::{
    on_player_equip_close, on_player_equip_open, on_player_furniture_sit, on_player_set_shop, on_player_set_shop_setup,
    on_player_shop_buy_close, on_player_shop_open, on_player_shop_sell_buy,
};

/// PC motions that the partner copies.
const PARTNER_MOTIONS: [u16; 11] = [140, 141, 159, 113, 210, 555, 556, 557, 558, 559, 400];

fn chat_arg(motion: MotionType, r#loop: u8, emotion: u32, expression: u8) -> MapEventArgs {
    MapEventArgs::Chat(ChatArg { content: String::new(), motion, r#loop, emotion, expression })
}

fn actor_id(w: &World, a: ActorKey) -> Option<u32> {
    w.resolve(a).map(|m| m.actor.actor_id.0)
}

/// Renders a motion or expression map event to this client.
/// A furniture actor would need the furniture-use packet here; no furniture raises a motion event yet.
pub fn on_actor_change_motion(w: &mut World, sid: SessionId, a: ActorKey, args: Option<&MapEventArgs>) {
    let (Some(id), Some(MapEventArgs::Chat(c))) = (actor_id(w, a), args) else { return };
    let p = if c.expression != 0 {
        crate::packets::pc::chat_expression(id, c.expression, c.r#loop)
    } else {
        pk::chat_motion(id, c.motion.0, c.r#loop)
    };
    w.send(sid, p);
}

/// Renders an emotion map event to this client.
pub fn on_actor_change_emotion(w: &mut World, sid: SessionId, a: ActorKey, args: Option<&MapEventArgs>) {
    let (Some(id), Some(MapEventArgs::Chat(c))) = (actor_id(w, a), args) else { return };
    w.send(sid, pk::chat_emotion(id, c.emotion));
}

/// Renders a PC's sign update to this client. An event actor's sign (a title change) is not rendered; nothing
/// raises a sign update for one yet.
pub fn on_sign_update(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(pc) = w.pc(a) else { return };
    let p = pk::chat_sign(pc.actor_id.0, &pc.sign);
    w.send(sid, p);
}

/// Renders a wait type change to this client.
pub fn on_actor_change_wait_type(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(pc) = w.pc(a) else { return };
    let p = pk::chat_waittype(pc.actor_id.0, u16::from(pc.wait_type()));
    w.send(sid, p);
}

/// Handles a gift take (0x0690): kind 0 takes the items, any other kind only deletes the gift.
pub fn on_take_gift(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let mut p = Packet::from_data(data);
        let (Ok(gift_id), Ok(kind)) = (p.get_u32_at(2), p.get_u8_at(6)) else { return };
        let step = StepKind::Packet(0x0690);
        let Some(account) = srv.step(step.clone(), |w| {
            w.session_pc(sid).ok()?;
            w.sessions.get(&sid)?.account.as_ref().map(|a| a.account_id)
        }) else {
            return;
        };
        let Some(db) = srv.db.clone() else { return };
        let gifts = match db.get_gifts(account).await {
            Ok(g) => g,
            Err(e) => return tracing::warn!("gift take: {e}"),
        };
        let unexpected = |w: &mut World| send_system_text(w, sid, "unexpected command");
        let Some(gift) = gifts.iter().find(|g| g.mail_id == gift_id).cloned() else {
            return srv.step(step, unexpected);
        };
        if kind == 0 && gift.account_id != account {
            return srv.step(step, unexpected);
        }
        // the DB delete comes first: a crash loses the gift rather than duplicating it
        if !db.delete_gift(gift.gift_id).await.unwrap_or(false) {
            return srv.step(step, unexpected);
        }
        let given = srv.step(step, |w| {
            let live = w.session(sid).is_ok_and(|s| s.state != crate::session::SessionState::Disconnected);
            let Some(k) = w.session_pc(sid).ok().filter(|_| live) else { return false };
            if kind == 0 {
                for &(id, count) in &gift.items {
                    // an unknown id is skipped with a warning instead of becoming a blank item
                    let Some(data) = lumeris_db::gd().items.items.get(id) else {
                        tracing::warn!("gift {}: unknown item {id}", gift.gift_id);
                        continue;
                    };
                    let mut item = lumeris_db::gd().items.items.new_item(data.id, true);
                    item.stack = count;
                    crate::item::add_item(w, k, item, true, false);
                }
            }
            if let Ok(pc) = w.pc_mut(k) {
                pc.gifts.retain(|g| g.mail_id != gift_id);
            }
            w.send(sid, pk::gift_take_recipt(kind, gift_id));
            true
        });
        // the session ended during the delete (disconnect, kick, shutdown): the gift goes back to the mailbox
        if !given && kind == 0 && let Err(e) = db.add_gift(&gift).await {
            tracing::error!("gift {} of account {account} lost: re-insert failed: {e}", gift.gift_id);
        }
    })
}

/// Handles public chat (0x03E8): GM commands first, then the broadcast.
pub fn on_chat(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let content = pk::parse_chat_public(p)?;
    if crate::extras::gm::process_command(w, sid, &content) {
        return Ok(());
    }
    // an empty message is dropped
    if content.is_empty() {
        return Ok(());
    }
    if content.starts_with('!') {
        if super::gm_level(w, sid) > 100 {
            send_system_text(w, sid, "Command error.");
        }
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let arg = MapEventArgs::Chat(ChatArg {
        content,
        motion: MotionType::NONE,
        r#loop: 0,
        emotion: 0,
        expression: 0,
    });
    broadcast(w, EventType::Chat, Some(&arg), k, true);
    // the partner does not reply to chat: there is no partner chat hook yet
    Ok(())
}

/// Handles party chat (0x0406): sent to every online party member.
pub fn on_chat_party(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let content = pk::parse_chat_party(p)?;
    if content.is_empty() || content.starts_with('!') {
        return Ok(());
    }
    let pc = w.pc(w.session_pc(sid)?)?;
    let (name, party) = (pc.name.clone(), pc.party_id);
    let Some(party) = party.and_then(|id| w.social.parties.get(&id)) else { return Ok(()) };
    let to: Vec<_> = party.members.values().filter_map(|m| super::find_client(w, m.char_id)).collect();
    let b = pk::chat_party(&name, &content);
    for (s, _) in to {
        w.send(s, b.clone());
    }
    Ok(())
}

/// Handles a sign change (0x041A).
pub fn on_sign(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let content = pk::parse_chat_public(p)?;
    let k = w.session_pc(sid)?;
    w.pc_mut(k)?.sign = content;
    broadcast(w, EventType::SignUpdate, None, k, true);
    Ok(())
}

/// Handles a wait type change (0x121D).
pub fn on_wait_type(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let t = p.get_u8_at(3)?;
    let k = w.session_pc(sid)?;
    w.pc_mut(k)?.set_wait_type(t);
    broadcast(w, EventType::Waittype, None, k, true);
    Ok(())
}

/// Handles an expression (0x1D0B); `e_motion` only keeps ids 0..=4.
pub fn on_expression(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (motion, r#loop) = (p.get_u8_at(2)?, p.get_u8_at(3)?);
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    pc.e_motion_loop = r#loop != 0;
    if motion <= 4 {
        pc.e_motion = motion;
    }
    // intentional: the client's loop flag is stored but not broadcast; other clients see loop 0
    broadcast(w, EventType::Motion, Some(&chat_arg(MotionType::NONE, 0, 0, motion)), k, true);
    Ok(())
}

/// Handles an emotion (0x1216).
pub fn on_emotion(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let e = p.get_u32_at(2)?;
    let k = w.session_pc(sid)?;
    broadcast(w, EventType::Emotion, Some(&chat_arg(MotionType::NONE, 0, e, 0)), k, true);
    Ok(())
}

/// The partner copy of a PC motion.
fn partner_motion(w: &mut World, k: ActorKey, motion: MotionType, r#loop: u8) {
    let Some(pk) = w.pc(k).ok().and_then(|pc| pc.partner) else { return };
    let Some(p) = w.resolve_mut(pk).and_then(|m| m.actor.as_partner_mut()) else { return };
    p.motion = motion;
    p.motion_loop = true;
    broadcast(w, EventType::Motion, Some(&chat_arg(motion, r#loop, 0, 0)), pk, true);
}

/// Handles a motion (0x121B); it ends Cloaking, and the partner copies `PARTNER_MOTIONS`.
pub fn on_motion(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (motion, r#loop) = (MotionType(p.get_u16_at(2)?), p.get_u8_at(4)?);
    let k = w.session_pc(sid)?;
    if crate::combat::additions::has(w, k, "Cloaking") {
        crate::combat::additions::remove(w, k, "Cloaking");
    }
    let pc = w.pc_mut(k)?;
    pc.motion = motion;
    pc.motion_loop = r#loop == 1;
    broadcast(w, EventType::Motion, Some(&chat_arg(motion, r#loop, 0, 0)), k, true);
    if PARTNER_MOTIONS.contains(&motion.0) {
        partner_motion(w, k, motion, 1);
    }
    Ok(())
}

/// Handles sit/stand (0x13BA): sitting starts the regeneration task, standing stops it.
pub fn on_sit(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let k = w.session_pc(sid)?;
    let arg = if w.pc(k)?.motion != MotionType::SIT {
        let pc = w.pc_mut(k)?;
        pc.motion = MotionType::SIT;
        pc.motion_loop = true;
        pc.buff.set(lumeris_db::buff::BuffFlag::Sit, true);
        crate::partner::partner_talking(w, sid, TalkEvent::MASTERSIT, 50, 5000);
        partner_motion(w, k, MotionType(135), 1);
        if !w.actor_rt(k)?.tasks.contains_key("Regeneration") {
            let t = Box::new(crate::pc::tasks::Regeneration { pc: k });
            crate::pc::tasks::add(w, k, crate::pc::tasks::REGENERATION, t);
        }
        chat_arg(MotionType::SIT, 1, 0, 0)
    } else {
        w.remove_task(k, "Regeneration");
        let pc = w.pc_mut(k)?;
        pc.motion = MotionType::NONE;
        pc.motion_loop = false;
        pc.buff.set(lumeris_db::buff::BuffFlag::Sit, false);
        chat_arg(MotionType::STAND, 0, 0, 0)
    };
    broadcast(w, EventType::Motion, Some(&arg), k, true);
    broadcast(w, EventType::BuffChange, None, k, true);
    Ok(())
}

/// A system message id of the client's message table. An open newtype: the ids are not listed as an enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemMessage(pub u32);

/// Sends `text` as a system chat line (sender 0xFFFFFFFF) while the PC is online.
pub fn send_system_text(w: &mut World, s: SessionId, text: &str) {
    if w.session_pc(s).and_then(|k| w.pc(k).map(|p| p.online)).unwrap_or(false) {
        w.send(s, pk::chat_public(0xFFFF_FFFF, text));
    }
}

/// Sends system message `id` from the client's message table.
pub fn send_system_message(w: &mut World, s: SessionId, id: SystemMessage) {
    w.send(s, pk::system_message(id.0 as u16));
}

/// Plays `motion` on the session's PC (a non-looped one returns to STAND); the partner copies `PARTNER_MOTIONS`.
pub fn send_motion(w: &mut World, s: SessionId, motion: MotionType, looped: u8) {
    let Ok(k) = w.session_pc(s) else { return };
    let Ok(pc) = w.pc_mut(k) else { return };
    pc.motion = motion;
    pc.motion_loop = looped == 1;
    broadcast(w, EventType::Motion, Some(&chat_arg(motion, looped, 0, 0)), k, true);
    if looped == 0
        && let Ok(pc) = w.pc_mut(k)
    {
        pc.motion = MotionType::STAND;
    }
    if PARTNER_MOTIONS.contains(&motion.0) {
        partner_motion(w, k, motion, looped);
    }
}
