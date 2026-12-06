//! Script entry points of skills: identify, treasure box opening, synthesis and the skill script start.

use lumeris_db::data::gd;
use lumeris_db::item::types::ContainerType;
use lumeris_db::item::ItemType;

use crate::combat::numcast::cast_u16;
use crate::ids::SessionId;
use crate::l10n::strings;
use crate::social::chat::send_system_text;
use crate::world::ground_item::treasure_draw;
use crate::script::ctx::{ScriptCtx, ScriptFn, ScriptResult};
use crate::script::runner::start_dialog_raw;
use crate::script::script_busy;
use crate::world::World;

/// Skill 903 Identify. The script body is empty: casting it does nothing.
pub async fn skill_identify(ctx: &mut ScriptCtx) -> ScriptResult {
    let _ = ctx;
    Ok(())
}

/// Ranger Unlock: a select over the timber boxes, treasure boxes and containers in the body container; the chosen
/// box is taken for a random item of treasure group `"<item type name><id - icon_id>"`. RNG: the treasure draw,
/// then `rnd(0, 99)` for identified (ignored: `give_item` identifies anyway).
pub async fn skill_open_treasure_box(ctx: &mut ScriptCtx) -> ScriptResult {
    let boxes: Vec<(u32, String, String)> = ctx.with(|w, h| {
        let db = &gd().items.items;
        let Ok(pc) = w.pc(h.pc) else { return Vec::new() };
        pc.inventory
            .get_container(ContainerType::Body)
            .iter()
            .filter_map(|it| {
                let d = it.base_data(db);
                matches!(d.item_type, ItemType::TIMBER_BOX | ItemType::TREASURE_BOX | ItemType::CONTAINER)
                    .then(|| (it.id, d.name.clone(), format!("{}{}", d.item_type.name(), d.id.wrapping_sub(d.icon_id))))
            })
            .collect()
    })?;
    let l = strings();
    if boxes.is_empty() {
        return ctx.with(|w, h| {
            if let (Some(sid), Some(t)) = (h.sid, l.item_treasure_no_need) {
                send_system_text(w, sid, t);
            }
        });
    }
    let names: Vec<&str> = boxes.iter().map(|b| b.1.as_str()).collect();
    let sel = ctx.select_cancel(l.item_treasure_open.unwrap_or_default(), "", true, &names).await?;
    // a reply past the list counts as cancel
    let Some((id, _, group)) = usize::from(sel).checked_sub(1).and_then(|i| boxes.get(i)).filter(|_| sel != 255) else {
        return Ok(());
    };
    // an unknown group does nothing, and the box is kept (it is taken only after a successful draw)
    if gd().treasure.get(group).is_none() {
        return Ok(());
    }
    let pick = ctx.with(|w, _| {
        let r = treasure_draw(w, group);
        gd().treasure.pick(group, r).map(|t| (t.id, t.count))
    })?;
    let Some((res_id, count)) = pick else { return Ok(()) };
    ctx.take_item(*id, 1)?;
    // the identified roll: drawn to keep the RNG order, ignored because `give_item` identifies every item
    ctx.with(|w, _| w.rnd(0, 99))?;
    ctx.give_item(res_id, cast_u16(count), 0, 0)
}

/// The synthesis skills; `no_money` skips the gold check and charge.
pub async fn skill_synthese(ctx: &mut ScriptCtx, skill_id: u16, level: u8, no_money: bool) -> ScriptResult {
    ctx.synthese(skill_id, level, no_money).await
}

/// Starts `f` as the caster's dialog run (no event framing; errors are only logged). False (skill error -59) when
/// the client is busy.
pub fn start_skill_script(w: &mut World, sid: SessionId, f: ScriptFn) -> bool {
    let Ok(pc) = w.session_pc(sid) else { return false };
    if script_busy(w, sid) {
        return false;
    }
    start_dialog_raw(w, sid, pc, 0, move |ctx| {
        Box::pin(async move {
            let mut ctx = ctx;
            f(&mut ctx).await
        })
    });
    true
}
