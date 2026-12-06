//! The drain handler for queued actor property updates.

use lumeris_db::actor::{ActorUpdate, UpdateEvent};

use super::info;
use crate::db_writer::DbJob;
use crate::events::EventType;
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::broadcast::broadcast;

/// Applies one queued property update: sends the matching packets and messages. Does nothing when the key is stale or
/// the actor has no session.
pub fn property_update(w: &mut World, u: ActorUpdate) {
    let Some(sid) = w.session_of(u.actor) else {
        return;
    };
    let k = u.actor;
    let para = u.para;
    let l = crate::l10n::strings();
    match u.event {
        UpdateEvent::Gold => info::send_gold_update(w, sid),
        UpdateEvent::ECoin => {
            info::send_exp(w, sid);
            gain_text(w, sid, para, l.npc_shop_ecoin_get, l.npc_shop_ecoin_lost);
        }
        UpdateEvent::Cp if para != 0 => gain_text(w, sid, para, l.npc_shop_cp_get, l.npc_shop_cp_lost),
        UpdateEvent::NcPoint if para != 0 => gain_text(w, sid, para, Some("NC Point +{0}"), Some("NC Point -{0}")),
        UpdateEvent::Ep => {
            if para > 0 {
                gain_text(w, sid, para, l.ep_increased, None);
            }
            info::send_actor_hpmpsp(w, sid, k);
        }
        UpdateEvent::Speed => broadcast(w, EventType::SpeedUpdate, None, k, true),
        UpdateEvent::CharInfo => broadcast(w, EventType::CharInfoUpdate, None, k, true),
        UpdateEvent::Level => {
            crate::status_calc::calc_status(w, k);
            info::send_player_info(w, sid);
        }
        UpdateEvent::StatPoint => info::send_player_level(w, sid),
        UpdateEvent::Mode => broadcast(w, EventType::PlayerMode, None, k, true),
        UpdateEvent::Wrp if para != 0 => {
            if let Ok(pc) = w.pc(k) {
                let (c, v) = (pc.char_id.0, pc.wrp());
                w.db.push(DbJob::Write {
                    name: "save_wrp",
                    run: Box::new(move |db| Box::pin(async move { db.save_wrp(c, v).await })),
                });
            }
            info::send_exp(w, sid);
            gain_text(w, sid, para, l.wrp_got, l.wrp_lost);
        }
        UpdateEvent::QuestPoint => crate::quest::quest::send_quest_points(w, sid),
        // The VShop save is done by the shop's own `add_vshop` call, so nothing posts `VcashPoint`.
        UpdateEvent::Cp
        | UpdateEvent::NcPoint
        | UpdateEvent::Wrp
        | UpdateEvent::VcashPoint
        | UpdateEvent::EventTitle => {}
    }
}

/// Formats `got` (para > 0) or `lost` with `|para|` and sends it as a system message. A template the language does
/// not define sends nothing.
fn gain_text(w: &mut World, sid: crate::ids::SessionId, para: i32, got: Option<&str>, lost: Option<&str>) {
    let (tpl, n) = if para > 0 { (got, i64::from(para)) } else { (lost, -i64::from(para)) };
    if let Some(t) = tpl.and_then(|t| crate::l10n::fmt_net(t, &[&n])) {
        send_system_text(w, sid, &t);
    }
}
