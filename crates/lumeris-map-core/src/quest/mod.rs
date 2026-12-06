//! NPC interaction, quests, navigation, missions, mob search.

use crate::HResult;
use crate::ids::SessionId;
use crate::world::World;

pub mod mission;
pub mod mob_search;
pub mod navi;
pub mod npc;
#[allow(clippy::module_inception)]
pub mod quest;
pub mod seasonal;

/// Quest per-session state.
#[derive(Debug, Default)]
pub struct QuestSession {
    /// The VShop closed state; `None` = the `<VShopClosed>` config default.
    pub vshop_closed: Option<bool>,
    /// The giver of the last mission list sent. security: missions are accepted only from it.
    pub mission_giver: Option<u32>,
    /// security: the mob search answers only after the script opened it on this map.
    pub mob_search_open: bool,
}

impl QuestSession {
    pub fn vshop_closed(&self) -> bool {
        self.vshop_closed
            .unwrap_or(crate::config::cfg().vshop_closed)
    }
}

/// Quest world state.
#[derive(Debug, Default)]
pub struct QuestWorld {}

/// Disconnect step: mission state lives in transient `t_int` variables and the quest time task goes with the PC's
/// tasks, so nothing is left to do.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    let _ = (w, sid);
    Ok(())
}

/// Enter-map step: quest info burst and the quest time task.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    let Ok(k) = w.session_pc(sid) else {
        return Ok(());
    };
    // security: a map change closes the G/NC shop, so a client that never sends the close (0x062D) cannot buy from
    // any map.
    w.pc_mut(k)?.using_shop_type = lumeris_db::actor::PlayerUsingShopType::None;
    w.session_mut(sid)?.quest.mob_search_open = false;
    // security: a mission giver's list closes with the map.
    w.session_mut(sid)?.quest.mission_giver = None;
    quest::send_quest_login_burst(w, sid);
    w.add_task(
        k,
        quest::QUEST_TIME.0,
        Box::new(quest::QuestTime { pc: k }),
        quest::QUEST_TIME.1,
        quest::QUEST_TIME.2,
    );
    Ok(())
}
