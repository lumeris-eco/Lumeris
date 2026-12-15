//! Item events, group 10: the Emblem of Brave, Jewel of Wisdom and Wing of Shadow stat boosts.

use lumeris_map_core::partner::now;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::timed::boost::stat_window;
use lumeris_scripts::base_event;

const STAT_BUSY: &str = "A stat-boosting effect is already active.$RYou can't use another until it ends.";

/// One boost per stat window at a time (shared with the stat books); the deltas come from the item row.
async fn stat_boost(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| stat_window(item).is_active(pc, now()))? {
        return ctx.say_t(0, STAT_BUSY, "");
    }
    // security: the take fails without the item, so the boost is never free
    ctx.take_item(item, 1)?;
    ctx.give_stat_boost(item, minutes)
}

/// Emblem of Brave (S) (90000093), item 10060500: STR +2 and VIT +3 for 30 minutes.
pub const EMBLEM_OF_BRAVE_S: EventDef =
    base_event!(90000093, "Script.ItemSpecific.S90000093", Npc, stat_boost(10060500, 30));
/// Emblem of Brave (M) (90000094), item 10060501: STR +5 and VIT +6 for 30 minutes.
pub const EMBLEM_OF_BRAVE_M: EventDef =
    base_event!(90000094, "Script.ItemSpecific.S90000094", Npc, stat_boost(10060501, 30));
/// Emblem of Brave: Large (90000095), item 10060502: STR +7 and VIT +7 for 30 minutes.
pub const EMBLEM_OF_BRAVE_L: EventDef =
    base_event!(90000095, "Script.ItemSpecific.S90000095", Npc, stat_boost(10060502, 30));
/// Jewel of Wisdom (S) (90000096), item 10060600: MAG +3 and INT +2 for 30 minutes.
pub const JEWEL_OF_WISDOM_S: EventDef =
    base_event!(90000096, "Script.ItemSpecific.S90000096", Npc, stat_boost(10060600, 30));
/// Jewel of Wisdom (M) (90000097), item 10060601: MAG +6 and INT +5 for 30 minutes.
pub const JEWEL_OF_WISDOM_M: EventDef =
    base_event!(90000097, "Script.ItemSpecific.S90000097", Npc, stat_boost(10060601, 30));
/// Jewel of Wisdom: Large (90000098), item 10060602: MAG +7 and INT +8 for 30 minutes.
pub const JEWEL_OF_WISDOM_L: EventDef =
    base_event!(90000098, "Script.ItemSpecific.S90000098", Npc, stat_boost(10060602, 30));
/// Wing of Shadow (S) (90000130), item 10060700: DEX +2 and AGI +3 for 30 minutes.
pub const WING_OF_SHADOW_S: EventDef =
    base_event!(90000130, "Script.ItemSpecific.S90000130", Npc, stat_boost(10060700, 30));

pub static EVENTS: &[EventDef] = &[
    EMBLEM_OF_BRAVE_S,
    EMBLEM_OF_BRAVE_M,
    EMBLEM_OF_BRAVE_L,
    JEWEL_OF_WISDOM_S,
    JEWEL_OF_WISDOM_M,
    JEWEL_OF_WISDOM_L,
    WING_OF_SHADOW_S,
];
