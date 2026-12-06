//! WRP ranking.

use lumeris_db::ids::CharId;
use lumeris_db::map::MapFlags;

use crate::events::EventType;
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::flags::map_has_flag;

/// Reloads the WRP ranking; the DB read runs through `w.spawn.db_then`, and only one reload runs at a time.
/// Ranks <= 10 on a Dominion map get skill 10500 Lv1 (not saved); everyone else loses it.
pub fn update_ranking(w: &mut World) {
    if std::mem::replace(&mut w.social.wrp_loading, true) {
        return;
    }
    w.spawn.db_then(
        |db| Box::pin(async move { db.get_wrp_ranking().await }),
        |w, r| {
            w.social.wrp_loading = false;
            match r {
                Ok(v) => w.social.wrp_ranking = Some(v),
                Err(e) => return tracing::warn!("get_wrp_ranking: {e}"),
            }
            let pcs: Vec<_> = w.online_players().filter_map(|s| w.session_pc(s).ok()).collect();
            for k in pcs {
                let Ok(c) = w.pc(k).map(|p| p.char_id) else { continue };
                let rank = ranking_of(w, c);
                let map = w.actor(k).map_or(0, |a| a.map_id);
                let on = rank <= 10 && map_has_flag(w, map, MapFlags::DOMINION.0 as u32);
                let Ok(pc) = w.pc_mut(k) else { continue };
                pc.wrp_ranking = rank;
                if !on {
                    pc.skills.remove(&10500);
                } else if !pc.skills.contains_key(&10500)
                    && let Some(mut sk) = lumeris_db::gd().skills.get_skill(10500, 1)
                {
                    sk.no_save = true;
                    pc.skills.insert(10500, sk);
                }
                broadcast(w, EventType::WrpRankingUpdate, None, k, true);
            }
        },
    );
}

/// WRP rank of a character (1-based); 268 when not ranked.
pub fn ranking_of(w: &World, pc: CharId) -> u32 {
    w.social
        .wrp_ranking
        .as_ref()
        .and_then(|v| v.iter().position(|e| e.char_id == pc.0))
        .map_or(268, |i| i as u32 + 1)
}
