//! PC event handlers: what a PC session receives when an actor it sees changes.

use lumeris_db::actor::Actor;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;

use super::{info, ride_pet, self_pc};
use crate::events::MapEventArgs;
use crate::ids::SessionId;
use crate::packets::pc::{self as pk, info::PcInfoCtx};
use crate::partner::TalkEvent;
use crate::world::World;

/// The PC's own actor was created on a map: the first time sends the full char info, later times the map-change
/// packets; then closes a stale player shop and fires the master-login partner talk.
pub fn on_create(w: &mut World, sid: SessionId, success: bool) {
    let Some((k, pc)) = self_pc(w, sid) else {
        return;
    };
    if !success {
        return;
    }
    let speed = pc.speed();
    let unlocked = super::actor::another_unlocked(pc);
    let first = w.session(sid).is_ok_and(|s| s.player.first_login);
    if first {
        info::send_actor_speed(w, sid, speed);
        info::send_actor_mode(w, sid);
        crate::item::send_items(w, k);
        info::send_char_info(w, sid);
        info::send_ring_ff(w, sid);
        if unlocked {
            w.send(sid, pk::ano_button(1));
        }
        if let Ok(s) = w.session_mut(sid) {
            s.player.first_login = false;
        }
    } else {
        let map = pc.map_id;
        if map / 1000 == 70000 || map / 1000 == 75000 {
            info::send_goto_fg(w, sid);
        } else if map / 10 == 9000000 || map / 10 == 9100000 || map == 90001999 {
            info::send_goto_ff(w, sid);
        } else {
            info::send_change_map(w, sid);
        }
        w.send(sid, pk::map_change_done());
        if w.pc(k).is_ok_and(|p| p.partner.is_some()) {
            crate::partner::partner::delete_partner(w, k);
        }
        // security: the capture unit stays on its map, so a map change ends capture mode and removes it
        crate::partner::partner::delete_unit(w, k);
        // The possession READY flag is cleared together with the pending possession task.
        crate::partner::possession::possession_prepare_cancel(w, k, false);
    }
    let gm = w.session(sid).ok().and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level);
    let Ok(pc) = w.pc_mut(k) else { return };
    let map = pc.map_id;
    if map != 90001999 && !pc.player_shop_list.is_empty() && gm < 200 {
        pc.player_shop_list.clear();
        pc.fictitious = false;
        if let Ok(s) = w.session_mut(sid) {
            s.player.shop_switch = 0;
        }
        crate::social::shop::on_player_shop_change_close(w, sid, k, None);
    }
    if map == 90001999 {
        crate::world::custom_map::enter_ff_on_map_loaded(w, sid);
    }
    crate::partner::partner_talking(w, sid, TalkEvent::MASTERLOGIN, 100, 0);
}

/// The PC died: deactivates the marionette, then runs the combat and skill death hooks.
pub fn on_die(w: &mut World, sid: SessionId) {
    let Some((k, pc)) = self_pc(w, sid) else {
        return;
    };
    if pc.marionette.is_some() {
        crate::partner::marionette::marionette_deactivate(w, k);
    }
    crate::combat::skill::on_pc_die(w, sid);
    (crate::hooks::hooks().skill.on_pc_die)(w, k);
}

/// The s-actor-pc-info bytes for a PC actor; `None` for other actor types.
pub fn pc_info_packet(w: &World, a: ActorKey) -> Option<Vec<u8>> {
    let pc = w.pc(a).ok()?;
    let shop = w.session_of(a).and_then(|s| w.session(s).ok()).map(|s| &s.player);
    let cx = PcInfoCtx {
        party: pc.party_id.and_then(|id| w.social.parties.get(&id)).map(|p| (p.name.clone(), p.leader == pc.char_id)),
        ring_leader: pc.ring_id.and_then(|id| w.social.rings.get(&id)).is_some_and(|r| r.leader == pc.char_id),
        shop_title: shop.filter(|p| p.shop_switch != 0).map(|p| p.shop_title.clone()),
        ride_pet: ride_pet(w, pc),
        marionette_pict: pc.marionette.as_ref().map(|m| m.pict_id),
    };
    Some(pk::info::actor_pc_info(pc, &cx, &gd().items.items))
}

/// Sends the PC info of actor `a`, its ring info, its expression and its paper.
pub fn on_char_info_update(w: &mut World, sid: SessionId, a: ActorKey, args: Option<&MapEventArgs>) {
    // Only PCs are answered; the pet/shadow/mob/partner pc-info layouts are not sent from this handler.
    let Some(b) = pc_info_packet(w, a) else {
        return;
    };
    w.send(sid, b);
    crate::social::ring::on_actor_ring_update(w, sid, a, args);
    let Ok(pc) = w.pc(a) else { return };
    let (id, wait, paper) = (pc.actor_id.0, pc.wait_type(), pc.using_paper_id);
    w.send(sid, pk::chat_expression(id, wait, 0));
    w.send(sid, pk::change_paper(id, paper));
}

/// Sends the actor's size.
pub fn on_player_size_change(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(pc) = w.pc(a) else { return };
    let b = pk::player_size(pc.actor_id.0, pc.size);
    w.send(sid, b);
}

/// Sends the actor's HP/MP/SP, and the partner block when `a` is this PC's partner.
pub fn on_hpmpsp_update(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    info::send_actor_hpmpsp(w, sid, a);
    let partner = self_pc(w, sid).and_then(|(_, p)| p.partner);
    if partner == Some(a) {
        crate::partner::send_partner_hpmpsp(w, sid);
    }
}

/// Sends the actor's player mode.
pub fn on_player_mode(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(pc) = w.pc(a) else { return };
    let b = pk::actor_mode(pc.actor_id.0, pc.mode());
    w.send(sid, b);
}

/// Sends the actor's speed.
pub fn on_actor_speed_change(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(x) = w.actor(a) else { return };
    let b = pk::actor_speed(x.actor_id.0, x.speed());
    w.send(sid, b);
}

/// Sends a PC actor's WRP ranking.
pub fn on_actor_wrp_ranking_update(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(Actor::Pc(pc)) = w.actor(a) else {
        return;
    };
    let b = pk::wrp_ranking(pc.actor_id.0, pc.wrp_ranking);
    w.send(sid, b);
}

/// Sends the actor's paper.
pub fn on_actor_paper_change(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(pc) = w.pc(a) else { return };
    let b = pk::change_paper(pc.actor_id.0, pc.using_paper_id);
    w.send(sid, b);
}
