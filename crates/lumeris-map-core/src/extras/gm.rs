//! Chat commands: the open commands the client's own buttons type (the shop, the mall, the inventory trash can),
//! `/customize` (the Customize Anywhere menu), and the GM commands allowed by the account's GM level (`!item` so far).

use std::path::Path;

use lumeris_db::actor::PlayerUsingShopType;

use crate::ids::SessionId;
use crate::world::World;

static GM_LEVELS: std::sync::OnceLock<std::collections::HashMap<String, u8>> = std::sync::OnceLock::new();

/// Loads the GM level of each command from `GMCommand.csv` (`command,level`, `#` lines skipped).
pub fn gm_levels_init(path: &Path) -> anyhow::Result<()> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let _ = GM_LEVELS.set(parse_gm_levels(&text));
    Ok(())
}

fn parse_gm_levels(text: &str) -> std::collections::HashMap<String, u8> {
    text.lines()
        .map(|l| l.trim_start_matches('\u{feff}').trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let (cmd, lv) = l.split_once(',')?;
            Some((cmd.trim().to_lowercase(), lv.trim().parse().ok()?))
        })
        .collect()
}

/// The account's GM level reaches the command's level; a command missing from the table is refused.
fn gm_allowed(w: &World, sid: SessionId, cmd: &str) -> bool {
    let need = GM_LEVELS.get().and_then(|m| m.get(cmd)).copied();
    let have = w.sessions.get(&sid).and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level);
    need.is_some_and(|need| have >= need)
}

/// `!item <id> [count]`: gives an item; a stackable one as one stack.
fn gm_item(w: &mut World, sid: SessionId, args: &str) {
    use crate::combat::skill_util::give_item;
    let Ok(k) = w.session_pc(sid) else { return };
    let mut it = args.split_whitespace();
    let id = it.next().and_then(|v| v.parse::<u32>().ok());
    let count = it.next().and_then(|v| v.parse::<u16>().ok()).unwrap_or(1).clamp(1, 999);
    let items = &lumeris_db::data::gd().items.items;
    let Some(id) = id.filter(|id| items.get(*id).is_some()) else {
        return crate::social::chat::send_system_text(w, sid, "Usage: !item <item id> [count]");
    };
    let mut item = items.new_item(id, true);
    if item.stackable(items) {
        item.stack = count;
        item.identified = 1;
        crate::item::add_item(w, k, item, true, true);
    } else {
        give_item(w, k, id, count, true);
    }
}

/// True if `text` was a command (then it is not sent as chat). Only the first word counts, case ignored.
pub fn process_command(w: &mut World, sid: SessionId, text: &str) -> bool {
    let cmd = text.split(' ').next().unwrap_or_default().to_lowercase();
    if cmd.starts_with('!') {
        // security: GM commands only for an account whose GM level reaches the command's level
        if gm_allowed(w, sid, &cmd) && cmd == "!item" {
            gm_item(w, sid, text[cmd.len()..].trim());
            return true;
        }
        return false;
    }
    if cmd == "/customize" {
        customize_anywhere(w, sid);
        return true;
    }
    if cmd != "/ncshop" && cmd != "/vcashshop" && cmd != "/dustbox" {
        return false;
    }
    let Ok(k) = w.session_pc(sid) else { return true };
    if cmd == "/dustbox" {
        dustbox(w, sid);
        return true;
    }
    if cmd == "/ncshop" {
        if let Err(e) = crate::quest::npc::nc_shop_open(w, sid, k, PlayerUsingShopType::NcShop) {
            tracing::warn!("/ncshop: {e}");
        }
    } else if crate::config::cfg().vshop_closed {
        // security: a mall closed by the operator stays closed for the client button
        crate::social::chat::send_system_text(w, sid, "The mall is closed.");
    } else {
        crate::quest::npc::v_shop_open(w, sid, k);
    }
    true
}

/// The inventory trash can: an NPC trade window whose handed-over items are deleted. Nothing is paid for them.
fn dustbox(w: &mut World, sid: SessionId) {
    use crate::script::pending::{Pending, install_pending};
    // security: not over a running script, another pending reply or an open trade
    let busy = w.sessions.get(&sid).is_none_or(|s| s.script.dialog.is_some() || s.script.pending.is_some());
    if busy || crate::social::trade::in_trade(w, sid) {
        return;
    }
    // nobody waits for the items: the receiver is dropped, so the trade only deletes them
    let (tx, _) = tokio::sync::oneshot::channel();
    crate::social::trade::start_npc(w, sid, "Trash Can");
    install_pending(w, sid, Pending::Trade(tx));
}

/// The item event that holds the Customize Anywhere menu (any of its four items starts the same menu).
pub const CUSTOMIZE_ANYWHERE_EVENT: u32 = 90000285;

/// `/customize`: a DEM whose Customize Anywhere window runs opens the Customization Room menu wherever they are.
/// The event sees `USED_ITEM` 0, so it takes nothing and only opens the menu.
fn customize_anywhere(w: &mut World, sid: SessionId) {
    use crate::timed::boost::CUSTOMIZE_ANYWHERE;
    let Ok(k) = w.session_pc(sid) else { return };
    let now = chrono::Local::now().naive_local();
    let ok = w.pc(k).is_ok_and(|pc| pc.race == lumeris_db::global::PcRace::Dem && CUSTOMIZE_ANYWHERE.is_active(pc, now));
    if !ok {
        return crate::social::chat::send_system_text(w, sid, "Customize Anywhere is not active.");
    }
    // security: not over a running script, another pending reply or an open trade
    let busy = w.sessions.get(&sid).is_none_or(|s| s.script.dialog.is_some() || s.script.pending.is_some());
    if busy || crate::social::trade::in_trade(w, sid) {
        return;
    }
    if let Ok(pc) = w.pc_mut(k) {
        pc.base.t_int[crate::script::USED_ITEM] = 0;
    }
    crate::script::event_activate(w, sid, CUSTOMIZE_ANYWHERE_EVENT);
}

/// GM motion-mask command; a no-op.
pub fn send_motion_mask_raw(w: &mut World, sid: SessionId) {
    let _ = (w, sid);
}

/// GM PK mode switch; a no-op.
pub fn pk_mode(w: &mut World, on: bool) {
    let _ = (w, on);
}

#[cfg(test)]
mod tests {
    #[test]
    fn gm_levels_parse_the_csv() {
        let m = super::parse_gm_levels("\u{feff}#Command,GMLevel\n/dustbox,0\n!item,60\nbad\n");
        assert_eq!(m.get("!item"), Some(&60));
        assert_eq!(m.get("/dustbox"), Some(&0));
        assert_eq!(m.len(), 2);
    }
}
