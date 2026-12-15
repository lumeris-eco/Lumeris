//! DEM: cost limit, parts, DEMIC panels, chip shop, form change and the stats pre-calc.

use lumeris_db::actor::ActorPc;
use lumeris_db::data::gd;
use lumeris_db::econ::demic::ChipData;
use lumeris_db::global::{DemForm, PcRace};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, DemicPanel, Inventory, PlacedChip};
use lumeris_db::map::MapFlags;
use lumeris_lib::Packet;

use super::{flags, me};
use crate::HResult;
use crate::events::EventType;
use crate::hooks::hooks;
use crate::ids::SessionId;
use crate::packets::content as pk;
use crate::pc::info;
use crate::session::SessionState;
use crate::status_calc::calc_status;
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::flags::map_has_flag;
use crate::{item, packets};

/// (CL threshold, EP required) per CL bracket.
const CL_TABLE: [(i16, i16); 54] = [
    (0, 1), (82, 3), (96, 4), (124, 5), (152, 6), (163, 11), (177, 12), (192, 13), (207, 14), (223, 15), (238, 16),
    (243, 23), (248, 24), (258, 25), (269, 26), (279, 27), (289, 28), (300, 29), (310, 30), (320, 31), (320, 31),
    (325, 41), (332, 42), (340, 43), (347, 44), (355, 45), (363, 46), (371, 47), (380, 48), (388, 49), (395, 50),
    (402, 51), (406, 63), (409, 64), (415, 65), (422, 66), (427, 67), (433, 68), (440, 69), (446, 70), (448, 90),
    (452, 91), (457, 92), (461, 93), (465, 94), (468, 95), (475, 96), (474, 97), (477, 98), (480, 99), (484, 100),
    (486, 500), (30000, 70), (30000, 70),
];

/// EP required at a CL: the entry of the last threshold <= CL. A CL outside the table (CL < 0 or
/// CL >= 30000) returns 0.
pub fn ep_required_cl(cl: i16) -> i16 {
    match CL_TABLE.iter().position(|&(t, _)| cl < t) {
        Some(i) if i > 0 => CL_TABLE[i - 1].1,
        _ => 0,
    }
}

/// EP required at the PC's CL; DEM only, 0 for other races.
pub fn ep_required(pc: &ActorPc) -> i16 {
    if pc.race == PcRace::Dem { ep_required_cl(pc.cl) } else { 0 }
}

/// The highest normal CL: six DEMIC pages of 81 cells (the two paid pages are extra panels, not CL). Source:
/// http://manchi.extrem.ne.jp/ecohp/econline.gungho.jp/game_help/system/demic.html
pub const MAX_CL: i16 = 6 * 81;

/// Adds `n` CL to a DEM, clamped to `MAX_CL` (the rest is lost), with the base level the CL implies (at most 110),
/// then sends the status, player info and cost-limit update. Returns the CL gained: 0 for a non-DEM or at the cap.
pub fn add_cl(w: &mut World, k: ActorKey, n: i16) -> i16 {
    use crate::combat::exp::{LevelType, send_level_up};
    let Ok(p) = w.pc_mut(k) else { return 0 };
    if p.race != PcRace::Dem || n <= 0 || p.cl >= MAX_CL {
        return 0;
    }
    let old = p.cl;
    p.cl = p.cl.saturating_add(n).min(MAX_CL);
    let gained = p.cl - old;
    // same level rule as spending EP, capped at the max base level
    let should = ((i32::from(p.cl) - 9) / 4 + 1).clamp(1, 110) as u8;
    if should > p.level() {
        let up = should - p.level();
        send_level_up(w, k, LevelType::CLevel, up);
    }
    calc_status(w, k);
    // the player-info burst carries the cost-limit update
    if let Some(sid) = crate::combat::exp::sid_of(w, k) {
        info::send_player_info(w, sid);
    }
    gained
}

fn cl_update(pc: &ActorPc, result: u8) -> Vec<u8> {
    pk::dem_cost_limit_update(result, pc.ep_used, ep_required(pc).wrapping_sub(pc.ep_used), pc.cl)
}

/// Sends the DEM cost-limit update (player-info burst, called from `pc::info::send_player_info`).
pub fn send_cl(w: &mut World, sid: SessionId) {
    let Ok(s) = w.session(sid) else { return };
    if s.state == SessionState::Authenticated {
        return;
    }
    let Some(b) = me(w, sid).and_then(|k| w.pc(k).ok()).filter(|p| p.race == PcRace::Dem).map(|p| cl_update(p, 0))
    else {
        return;
    };
    w.send(sid, b);
}

/// True when the PC's map id in the map table has the Dominion flag.
fn in_dominion_world(pc: &ActorPc) -> bool {
    gd().maps.get(pc.map_id).is_some_and(|m| m.flags.test(MapFlags::DOMINION))
}

// ---- DEMIC panel logic ----

/// Cells open on a page: the CL left after the earlier pages (81 per page), clamped to 0..=81.
fn panel_count(cl: i16, page: u8) -> i32 {
    (i32::from(cl) - i32::from(page) * 81).clamp(0, 81)
}

/// Valid-cell table of a DEMIC page for a CL, `t[x][y]`: page 0 starts with a 3x3 square, then one cell opens per CL.
pub fn valid_table(cl: i16, page: u8) -> [[bool; 9]; 9] {
    let mut t = [[false; 9]; 9];
    let (start, mut x, mut y, mut width, mut height): (i32, i32, i32, i32, i32);
    if page == 0 {
        for row in t.iter_mut().take(3) {
            row[..3].fill(true);
        }
        (start, x, y, width, height) = (9, 3, 0, 3, 3);
    } else {
        (start, x, y, width, height) = (0, 0, 0, 0, 0);
    }
    for _ in start..panel_count(cl, page) {
        // The walk never leaves the 9x9 grid for CL <= 81 per page; the bounds check only keeps a bad state from
        // panicking.
        if let Some(c) = usize::try_from(x).ok().zip(usize::try_from(y).ok()).and_then(|(a, b)| t.get_mut(a)?.get_mut(b))
        {
            *c = true;
        }
        if y < height {
            y += 1;
        }
        if y == height && x >= width {
            width += 1;
            if height == 0 {
                height += 1;
            }
            if x > 0 {
                x = width - 1;
            } else {
                x += 1;
            }
            continue;
        }
        if x >= 0 && y >= height {
            x -= 1;
        }
        if x == -1 && y >= height {
            x = width;
            height += 1;
            if y > 0 {
                y = 0;
            } else {
                y += 1;
            }
        }
    }
    t
}

/// The board as the client reads it: 0 empty, 10000 at engage cells, chip id at each centre;
/// `cells[x + 9y]`.
pub fn chip_list(panel: &DemicPanel) -> [i16; 81] {
    let mut res = [0i16; 81];
    for t in [panel.engage_task1, panel.engage_task2] {
        if let Some(c) = res.get_mut(usize::from(t)) {
            *c = 10000;
        }
    }
    for c in &panel.chips {
        if c.x < 9
            && c.y < 9
            && let Some(v) = res.get_mut(usize::from(c.x) + 9 * usize::from(c.y))
        {
            *v = c.chip_id;
        }
    }
    res
}

fn pages_mut(inv: &mut Inventory, dominion: bool) -> &mut Vec<(u8, DemicPanel)> {
    if dominion { inv.dominion_demic_mut() } else { inv.demic_mut() }
}

/// The client page of Cost Limit Addition alpha: the client shows pages 0-5 from the CL, then alpha and beta.
pub const ALPHA_PAGE: u8 = 6;
/// The client page of Cost Limit Addition beta.
pub const BETA_PAGE: u8 = 7;

fn now() -> chrono::NaiveDateTime {
    chrono::Local::now().naive_local()
}

/// True when `page` is the alpha or beta page and its window runs. The extra pages belong to the normal panels
/// only: the client gets them in the normal DEMIC header.
pub fn extra_page_open(pc: &ActorPc, page: u8, dominion: bool, now: chrono::NaiveDateTime) -> bool {
    use crate::timed::boost::{COST_LIMIT_ALPHA, COST_LIMIT_BETA};
    !dominion
        && match page {
            ALPHA_PAGE => COST_LIMIT_ALPHA.is_active(pc, now),
            BETA_PAGE => COST_LIMIT_BETA.is_active(pc, now),
            _ => false,
        }
}

/// The valid-cell table of a page: alpha and beta are a full 81-cell grid while open and closed otherwise
/// (independent of the CL), the other pages follow the CL.
fn page_table(pc: &ActorPc, cl: i16, page: u8, dominion: bool, now: chrono::NaiveDateTime) -> [[bool; 9]; 9] {
    match page {
        ALPHA_PAGE | BETA_PAGE => [[extra_page_open(pc, page, dominion, now); 9]; 9],
        _ => valid_table(cl, page),
    }
}

/// Makes sure the DEMIC pages `0..=cl/81` exist, and the alpha and beta pages while they are open.
pub fn ensure_pages(pc: &mut ActorPc, dominion: bool) {
    let cl = if dominion { pc.dominion_cl } else { pc.cl };
    let count = (i32::from(cl) / 81 + 1).clamp(0, 256);
    let t = now();
    let extra: Vec<u8> = [ALPHA_PAGE, BETA_PAGE].into_iter().filter(|&p| extra_page_open(pc, p, dominion, t)).collect();
    let pages = pages_mut(&mut pc.inventory, dominion);
    for p in (0..count).map(|i| i as u8).chain(extra) {
        if !pages.iter().any(|(k, _)| *k == p) {
            pages.push((p, DemicPanel::default()));
        }
    }
}

/// Gives the chips of a closed alpha or beta page back to the bag (normal panels only).
pub fn return_expired_pages(w: &mut World, k: ActorKey, now: chrono::NaiveDateTime) {
    let Ok(pc) = w.pc_mut(k) else { return };
    if pc.race != PcRace::Dem {
        return;
    }
    let mut removed = Vec::new();
    for page in [ALPHA_PAGE, BETA_PAGE] {
        if extra_page_open(pc, page, false, now) {
            continue;
        }
        if let Some((_, pn)) = pc.inventory.demic_mut().iter_mut().find(|(p, _)| *p == page) {
            removed.append(&mut pn.chips);
            pn.engage_task1 = 255;
            pn.engage_task2 = 255;
        }
    }
    if !removed.is_empty() {
        return_chips(w, k, &removed);
        calc_status(w, k);
        if let Some(sid) = w.session_of(k) {
            info::send_player_info(w, sid);
        }
    }
}

/// Puts taken-off chips back in the bag and drops the chip skill levels they gave.
fn return_chips(w: &mut World, k: ActorKey, removed: &[PlacedChip]) {
    for c in removed {
        let Some(d) = gd().econ.chips.by_chip_id(c.chip_id) else { continue };
        let Ok(pc) = w.pc_mut(k) else { return };
        for s in d.skills.into_iter().filter(|&s| s != 0) {
            match pc.skills.get_mut(&s) {
                // security: a chip-only skill (not saved) is removed outright, so a chip next to an engage cell
                // (lv 2) leaves no level behind once it is back in the bag; calc_status re-grants what other chips
                // give.
                Some(sk) if sk.no_save => {
                    pc.skills.remove(&s);
                }
                Some(sk) if sk.level > 1 => sk.level -= 1,
                Some(_) => {
                    pc.skills.remove(&s);
                }
                None => {}
            }
        }
        let it = gd().items.items.new_item(d.item_id, true);
        item::add_item(w, k, it, true, false);
    }
}

/// Number of chips with this id over all pages.
fn count_chip(inv: &Inventory, chip_id: i16, dominion: bool) -> usize {
    let pages = if dominion { inv.dominion_demic() } else { inv.demic() };
    pages.iter().flat_map(|(_, p)| &p.chips).filter(|c| c.chip_id == chip_id).count()
}

/// The board cells of a chip of `data` centred at (x, y).
fn chip_cells(data: &ChipData, x: u8, y: u8) -> Vec<(i32, i32)> {
    let Some(m) = gd().econ.chip_models.get(data.model_id) else {
        return Vec::new();
    };
    m.cells
        .iter()
        .map(|&(cx, cy)| {
            (
                i32::from(x) + i32::from(cx) - i32::from(m.center.0),
                i32::from(y) + i32::from(cy) - i32::from(m.center.1),
            )
        })
        .collect()
}

/// Places a chip on a page; at most 10 of one chip, 1 of a kind-30 chip. security: every cell of the new chip
/// is checked against the 9x9 bounds, the valid table, the engage cells and the occupied cells, also on an
/// empty page, so no chip can reach outside the grid.
pub fn insert_chip(pc: &mut ActorPc, page: u8, chip: PlacedChip, data: &ChipData, dominion: bool) -> bool {
    let n = count_chip(&pc.inventory, chip.chip_id, dominion);
    if n >= 10 || (data.kind == 30 && n >= 1) {
        return false;
    }
    // the valid table is always built; a page without a panel is rejected below
    // security: a Dominion panel opens with the Dominion CL
    let table = page_table(pc, if dominion { pc.dominion_cl } else { pc.cl }, page, dominion, now());
    let cells = chip_cells(data, chip.x, chip.y);
    let Some((_, panel)) = pages_mut(&mut pc.inventory, dominion).iter_mut().find(|(k, _)| *k == page) else {
        return false;
    };
    if cells.is_empty() {
        return false;
    }
    let engage: Vec<(i32, i32)> = [panel.engage_task1, panel.engage_task2]
        .into_iter()
        .filter(|&t| t != 255)
        .map(|t| (i32::from(t % 9), i32::from(t / 9)))
        .collect();
    let occupied: Vec<(i32, i32)> = panel
        .chips
        .iter()
        .filter_map(|c| gd().econ.chips.by_chip_id(c.chip_id).map(|d| chip_cells(d, c.x, c.y)))
        .flatten()
        .collect();
    let ok = cells.iter().all(|&(x, y)| {
        (0..9).contains(&x)
            && (0..9).contains(&y)
            && table[x as usize][y as usize]
            && !engage.contains(&(x, y))
            && !occupied.contains(&(x, y))
    });
    if ok {
        panel.chips.push(chip);
    }
    ok
}

/// Adds the DEMIC chips of the current world (normal or Dominion) to the status: stats, HP/SP/MP rates and chip
/// skills. A stat or skill chip next to an engage cell counts double, a kind-30 chip there uses its engage-task chip
/// instead; chip skill levels apply only in Machina form.
pub fn calc_demic_chips(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc_mut(pc) else { return };
    let dominion = in_dominion_world(p);
    ensure_pages(p, dominion);
    let t = now();
    let closed: Vec<u8> = [ALPHA_PAGE, BETA_PAGE].into_iter().filter(|&pg| !extra_page_open(p, pg, dominion, t)).collect();
    let pages = if dominion { p.inventory.dominion_demic() } else { p.inventory.demic() };
    let chips = &gd().econ.chips;
    let models = &gd().econ.chip_models;
    let mut stats = [0i16; 6]; // str agi vit dex int mag
    let mut rates = [0i32; 3]; // hp sp mp
    let mut skills: Vec<(u32, i32)> = Vec::new();
    // chips left on a closed alpha or beta page count for nothing until they go back to the bag
    for (_, panel) in pages.iter().filter(|(pg, _)| !closed.contains(pg)) {
        let engage: Vec<(u8, u8)> = [panel.engage_task1, panel.engage_task2]
            .into_iter()
            .map(|t| if t == 255 { (255, 255) } else { (t % 9, t / 9) })
            .collect();
        for c in &panel.chips {
            let Some(d) = chips.by_chip_id(c.chip_id) else { continue };
            let near = models
                .get(d.model_id)
                .is_some_and(|m| engage.iter().any(|&(x, y)| m.is_near(c.x, c.y, x, y)));
            if d.kind < 20 {
                let r: i16 = if near { 2 } else { 1 };
                for (s, v) in stats.iter_mut().zip([d.str, d.agi, d.vit, d.dex, d.int, d.mag]) {
                    *s = s.wrapping_add(r.wrapping_mul(v));
                }
            } else if d.kind < 30 {
                let lv = if near { 2 } else { 1 };
                for s in d.skills {
                    if let Some(e) = skills.iter_mut().find(|(id, _)| *id == s) {
                        e.1 += lv;
                    } else if s != 0 {
                        skills.push((s, lv));
                    }
                }
            } else {
                let n = if near { chips.by_chip_id(d.engage_task_chip).unwrap_or(d) } else { d };
                for (s, v) in stats.iter_mut().zip([n.str, n.agi, n.vit, n.dex, n.int, n.mag]) {
                    *s = s.wrapping_add(v);
                }
                for (r, v) in rates.iter_mut().zip([n.hp_pct, n.sp_pct, n.mp_pct]) {
                    *r += i32::from(v);
                }
            }
        }
    }
    let st = &mut p.status;
    for (f, v) in [
        &mut st.str_chip,
        &mut st.agi_chip,
        &mut st.vit_chip,
        &mut st.dex_chip,
        &mut st.int_chip,
        &mut st.mag_chip,
    ]
    .into_iter()
    .zip(stats)
    {
        *f = f.wrapping_add(v);
    }
    st.hp_rate_item += rates[0];
    st.sp_rate_item += rates[1];
    st.mp_rate_item += rates[2];
    let machina = p.form == DemForm::Machina;
    for (id, lv) in skills {
        let lv = if machina { lv.clamp(0, 255) as u8 } else { 0 };
        if let Some(s) = p.skills.get_mut(&id) {
            if s.level != lv {
                s.level = lv.min(s.data.max_lv);
            }
        } else if let Some(mut s) = gd().skills.get_skill(id, 1) {
            s.level = lv.min(s.data.max_lv);
            s.no_save = true;
            p.skills.insert(id, s);
        }
    }
}

/// Fits a bag item into the DEM parts slots; whatever those slots hold goes back to the body first.
pub fn parts_equip(w: &mut World, pc: ActorKey, slot: u32) {
    use lumeris_db::item::EquipSlot;
    let items = item::items();
    let Ok(p) = w.pc(pc) else { return };
    // security: only a bag item can be fitted (never equipment or parts)
    let src = p.inventory.get_container_type(slot);
    let Some(it) = p.inventory.get_item(slot).filter(|_| p.race == PcRace::Dem && src.is_bag()).cloned() else {
        return;
    };
    let r = item::equip::check_equip_requirement(w, pc, &it);
    if r < 0 {
        item::equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, r as i8);
        return;
    }
    let slots = it.equip_slots(items);
    for &s in slots {
        let Some(ori) = w.pc(pc).ok().and_then(|p| p.inventory.parts()[s as usize].clone()) else { continue };
        for &j in ori.equip_slots(items) {
            let Ok(p) = w.pc_mut(pc) else { return };
            let Some(d) = p.inventory.parts()[j as usize].clone() else { continue };
            if d.stack == 0 {
                p.inventory.remove_parts(j);
                continue;
            }
            let Some(c) = j.parts_container() else { continue };
            if p.inventory.move_item(c, d.slot, ContainerType::Body, i32::from(d.stack), items).is_some() {
                item::send_pc(w, pc, packets::item::container_change(d.slot, 0, ContainerType::Body));
                item::equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, 1);
                calc_status(w, pc);
                item::player_info(w, pc);
            }
        }
    }
    let Some((&first, Some(dst))) = slots.first().map(|s| (s, s.parts_container())) else { return };
    let Ok(p) = w.pc_mut(pc) else { return };
    if it.stack == 0 || p.inventory.move_item(src, slot, dst, i32::from(it.stack), items).is_none() {
        return;
    }
    crate::status_calc::calc_range(p);
    item::equip_result(w, pc, slot, first.container(), 2);
    for &s in &slots[1..] {
        let mut dummy = it.clone();
        dummy.stack = 0;
        if let (Some(c), Ok(p)) = (s.parts_container(), w.pc_mut(pc)) {
            let _ = p.inventory.add_item(c, dummy, items);
        }
    }
    if first == EquipSlot::RightHand {
        item::attack_type(w, pc);
        (hooks().skill.cast_passive_skills)(w, pc);
    }
    calc_status(w, pc);
    item::player_info(w, pc);
    broadcast(w, EventType::ChangeEquip, None, pc, true);
}

/// Moves one piece of a parts item back to BODY.
pub fn parts_unequip(w: &mut World, pc: ActorKey, slot: u32) {
    use crate::packets::world::item::{item_count_update, item_delete};
    use lumeris_db::item::EquipSlot;
    let items = item::items();
    let Ok(p) = w.pc_mut(pc) else { return };
    let src = p.inventory.get_container_type(slot);
    let Some(it) = p.inventory.get_item(slot).filter(|_| src.is_parts()).cloned() else { return };
    let slots = it.equip_slots(items);
    for &s in slots.iter().skip(1) {
        p.inventory.remove_parts(s);
    }
    let full = it.stack <= 1;
    let added = p.inventory.move_item(src, slot, ContainerType::Body, 1, items);
    let last = p.inventory.last_item().and_then(|s| p.inventory.get_item(s).cloned());
    if let (Some(added), Some(last)) = (added, last) {
        if !full {
            let rest = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).map_or(0, |i| i.stack);
            item::send_pc(w, pc, item_count_update(slot, rest));
            if last.stack == 1 {
                item::send_pc(w, pc, packets::item::item_add(last.slot, ContainerType::Body, &last, items));
            } else {
                item::send_pc(w, pc, item_count_update(last.slot, last.stack));
            }
        } else if last.slot == slot && added.slot == slot {
            item::send_pc(w, pc, packets::item::container_change(slot, 0, ContainerType::Body));
            if let Ok(p) = w.pc_mut(pc) {
                crate::status_calc::calc_range(p);
            }
            if slots.first() == Some(&EquipSlot::RightHand) {
                item::attack_type(w, pc);
                (hooks().skill.cast_passive_skills)(w, pc);
            }
            item::equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, 3);
            broadcast(w, EventType::ChangeEquip, None, pc, true);
            calc_status(w, pc);
            item::player_info(w, pc);
        } else {
            // merged into a BODY stack
            item::send_pc(w, pc, item_delete(slot));
            item::send_pc(w, pc, item_count_update(added.slot, added.stack));
        }
    }
    item::cap(w, pc);
}

// ---- handlers ----

/// Handles the chip shop close (0x0637).
pub fn on_dem_chip_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.chip_shop = false;
    }
    Ok(())
}

/// Handles the chip shop category request (0x0638).
pub fn on_dem_chip_category(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let cat = p.get_u32_at(2)?;
    if !w.session(sid)?.content.chip_shop {
        return Ok(());
    }
    // security: only the categories the window offered (possible_lv <= level)
    let lv = w.pc(w.session_pc(sid)?)?.level();
    let Some(c) = gd().econ.chip_shop.get(cat).filter(|c| c.possible_lv <= lv) else {
        return Ok(());
    };
    w.send(sid, pk::dem_chip_shop_header(cat));
    for i in c.items.iter() {
        let b = pk::dem_chip_shop_data(i.exp as u32, i.jexp as u32, i.item_id, i.description.as_deref().unwrap_or(""));
        w.send(sid, b);
    }
    w.send(sid, pk::dem_chip_shop_footer());
    Ok(())
}

/// security: counts above this are skipped like counts <= 0, so the bought stack always fits u16.
pub const CHIP_BUY_MAX: i32 = 999;

/// Handles the chip buy (0x063C).
pub fn on_dem_chip_buy(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let n = usize::from(p.get_u8_at(2)?);
    let mut buys = Vec::with_capacity(n);
    for i in 0..n {
        buys.push((p.get_u32_at(3 + 4 * i)?, p.get_i32_at(4 + 4 * n + 4 * i)?));
    }
    if !w.session(sid)?.content.chip_shop {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let lv = w.pc(k)?.level();
    for (id, count) in buys {
        // security: only chips of the categories offered at this level
        let shop = &gd().econ.chip_shop;
        if let Some(chip) = shop.categories_for_level(lv).find_map(|c| c.items.get(&id))
            && (1..=CHIP_BUY_MAX).contains(&count)
        {
            let n = count as u64;
            let pc = w.pc_mut(k)?;
            // intentional (client-visible): strict `>`, so EXP cannot be spent down to 0. security: the full cost is
            // deducted in u64 and every product is overflow-checked.
            if let (Some(cost), Some(jcost)) = (chip.exp.checked_mul(n), chip.jexp.checked_mul(n))
                && pc.cexp > cost
                && pc.jexp > jcost
            {
                pc.cexp -= cost;
                pc.jexp -= jcost;
                let mut it = gd().items.items.new_item(id, true);
                it.stack = count as u16;
                item::add_item(w, k, it, true, false);
            }
        }
        // intentional (client-visible): the EXP update is sent once per entry, also for unknown items and skipped
        // counts.
        info::send_exp(w, sid);
    }
    Ok(())
}

/// Handles the DEMIC window close (0x1E47).
pub fn on_dem_demic_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.demic = false;
    }
    Ok(())
}

/// Handles the DEMIC page initialize (0x1E4C): spends 1 EP (none while the DEMIC customise window runs), returns
/// the page's chips and draws new engage cells.
pub fn on_dem_demic_initialize(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let page = p.get_u8_at(2)?;
    if !w.session(sid)?.content.demic {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let map = w.pc(k)?.map_id;
    let dominion = map_has_flag(w, map, MapFlags::DOMINION.0 as u32);
    let pc = w.pc_mut(k)?;
    ensure_pages(pc, dominion);
    let table = page_table(pc, pc.cl, page, dominion, now());
    let has_panel = pages_mut(&mut pc.inventory, dominion).iter().any(|(k, _)| *k == page);
    if !has_panel {
        w.send(sid, pk::dem_demic_initialized(page, pk::DEMIC_FAILED, 0, 0));
        return Ok(());
    }
    // a running DEMIC customise item makes the reset free; placing engage tasks still costs EP
    let free = crate::timed::boost::DemicFree::is_active(pc, now());
    if !free {
        if pc.ep == 0 {
            w.send(sid, pk::dem_demic_initialized(page, pk::DEMIC_NOT_ENOUGH_EP, 0, 0));
            return Ok(());
        }
        pc.ep -= 1;
    }
    let removed: Vec<PlacedChip> = pages_mut(&mut pc.inventory, dominion)
        .iter_mut()
        .find(|(k, _)| *k == page)
        .map(|(_, pn)| std::mem::take(&mut pn.chips))
        .unwrap_or_default();
    return_chips(w, k, &removed);
    let term = w.rnd(0, 99);
    let count = if term <= 10 {
        2
    } else if term <= 40 {
        1
    } else {
        0
    };
    // cells collected with y outer, x inner; this order decides which cell a roll picks
    let valid: Vec<u8> = (0..9u8).flat_map(|y| (0..9u8).map(move |x| (x, y))).filter(|&(x, y)| table[x as usize][y as usize]).map(|(x, y)| x + 9 * y).collect();
    let mut tasks = [255u8; 2];
    for t in tasks.iter_mut().take(count) {
        // an empty cell list draws no task (the EP is already spent and the chips returned).
        if !valid.is_empty() {
            // `rnd(0, len - 1)` is inclusive: every cell can be picked
            let i = usize::try_from(w.rnd(0, valid.len() as i32 - 1)).unwrap_or(0);
            *t = valid.get(i).copied().unwrap_or(255);
        }
    }
    if let Some((_, pn)) = pages_mut(&mut w.pc_mut(k)?.inventory, dominion).iter_mut().find(|(k, _)| *k == page) {
        pn.engage_task1 = tasks[0];
        pn.engage_task2 = tasks[1];
    }
    info::send_actor_hpmpsp(w, sid, k);
    calc_status(w, k);
    info::send_player_info(w, sid);
    w.send(sid, pk::dem_demic_initialized(page, pk::DEMIC_OK, tasks[0], tasks[1]));
    Ok(())
}

/// Handles the DEMIC confirm (0x1E4E): places each sent chip the PC holds and takes the item.
pub fn on_dem_demic_confirm(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let page = p.get_u8_at(2)?;
    let mut cells = [0i16; 81];
    for (i, c) in cells.iter_mut().enumerate() {
        *c = p.get_i16_at(4 + 2 * i)?;
    }
    if !w.session(sid)?.content.demic {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    for (i, &id) in cells.iter().enumerate() {
        if id == 0 || id == 10000 {
            continue;
        }
        let Some(d) = gd().econ.chips.by_chip_id(id) else { continue };
        if item::count_item(w, k, d.item_id) == 0 {
            continue;
        }
        let chip = PlacedChip { chip_id: id, x: (i % 9) as u8, y: (i / 9) as u8 };
        let pc = w.pc_mut(k)?;
        let dominion = in_dominion_world(pc);
        if insert_chip(pc, page, chip, d, dominion) {
            item::delete_item_id(w, k, d.item_id, 1, true);
        }
    }
    w.send(sid, pk::dem_demic_confirm_result(page, pk::DEMIC_OK));
    calc_status(w, k);
    (hooks().skill.cast_passive_skills)(w, k);
    info::send_player_info(w, sid);
    Ok(())
}

/// Handles the DEM stats pre-calc (0x1E50). The live PC is restored from a copy taken before the trial
/// calculation, so the step ends with no state change.
pub fn on_dem_stats_pre_calc(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let mut v = [0u16; 6];
    for (i, s) in v.iter_mut().enumerate() {
        *s = p.get_u16_at(5 + 2 * i)?;
    }
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    let backup = pc.clone();
    [pc.str, pc.dex, pc.int, pc.vit, pc.agi, pc.mag] = v;
    calc_status(w, k);
    let pc = w.pc(k)?;
    let s = &pc.status;
    let sum = |f: fn(&Inventory, ContainerType) -> u32| {
        [ContainerType::Body, ContainerType::RightBag, ContainerType::LeftBag, ContainerType::BackBag]
            .into_iter()
            .fold(0u32, |a, c| a.wrapping_add(f(&pc.inventory, c)))
    };
    let pre = pk::PreCalc {
        speed: pc.speed(),
        atk_min: [s.min_atk1, s.min_atk2, s.min_atk3],
        atk_max: [s.max_atk1, s.max_atk2, s.max_atk3],
        matk_min: s.min_matk,
        matk_max: s.max_matk,
        def_base: s.def,
        def_add: s.def_add as u16,
        mdef_base: s.mdef,
        mdef_add: s.mdef_add as u16,
        hit_melee: s.hit_melee,
        hit_ranged: s.hit_ranged,
        hit_magic: s.hit_magic,
        hit_crit: s.hit_critical,
        avoid_melee: s.avoid_melee,
        avoid_ranged: s.avoid_ranged,
        avoid_magic: s.avoid_magic,
        avoid_crit: s.avoid_critical,
        aspd: s.aspd,
        cspd: s.cspd,
        hp: pc.max_hp as u16,
        mp: pc.max_mp as u16,
        sp: pc.max_sp as u16,
        capacity: sum(Inventory::max_volume) as u16,
        payload: sum(Inventory::max_payload) as u16,
    };
    *w.pc_mut(k)? = backup;
    w.send(sid, pk::player_stats_pre_calc(&pre));
    w.send(sid, pk::dem_stats_pre_calc(&pre));
    Ok(())
}

/// Handles the cost-limit window close (0x1E5B).
pub fn on_dem_cost_limit_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.dem_cl_buy = false;
    }
    Ok(())
}

/// Handles the cost-limit buy (0x1E5C).
pub fn on_dem_cost_limit_buy(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let ep = p.get_i16_at(2)?;
    if !w.session(sid)?.content.dem_cl_buy {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    let result = if ep < 0 {
        // a negative amount is refused; it would add EP.
        pk::CL_FAILED
    } else if pc.ep >= ep as u32 {
        pc.ep -= ep as u32;
        crate::combat::exp::apply_ep(w, k, i32::from(ep));
        calc_status(w, k);
        info::send_player_info(w, sid);
        pk::CL_OK
    } else {
        pk::CL_NOT_ENOUGH_EP
    };
    let b = cl_update(w.pc(k)?, result);
    w.send(sid, b);
    Ok(())
}

/// Handles the DEM form change (0x1E7D).
pub fn on_dem_form_change(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let Some(form) = DemForm::from_u8(p.get_u8_at(2)?) else {
        return Ok(());
    };
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    // only a DEM can change form.
    if pc.race != PcRace::Dem || pc.form == form {
        return Ok(());
    }
    pc.form = form;
    (hooks().skill.cast_passive_skills)(w, k);
    calc_status(w, k);
    broadcast(w, EventType::CharInfoUpdate, None, k, true);
    info::send_player_info(w, sid);
    info::send_attack_type(w, sid);
    w.send(sid, pk::dem_form_change(form as u8));
    Ok(())
}

/// Handles the parts window close (0x1E83).
pub fn on_dem_parts_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(f) = flags(w, sid) {
        f.dem_parts = false;
    }
    Ok(())
}

fn parts_window(w: &World, sid: SessionId) -> Option<ActorKey> {
    let k = me(w, sid)?;
    (w.session(sid).ok()?.content.dem_parts && w.pc(k).ok()?.race == PcRace::Dem).then_some(k)
}

/// Handles the parts equip (0x1E87).
pub fn on_dem_parts_equip(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    if let Some(k) = parts_window(w, sid) {
        parts_equip(w, k, slot);
    }
    Ok(())
}

/// Handles the parts unequip (0x1E88).
pub fn on_dem_parts_unequip(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    if let Some(k) = parts_window(w, sid) {
        parts_unequip(w, k, slot);
    }
    Ok(())
}

/// The DEMIC panel packets of the script command that opens the panel: HEADER, one DATA per normal page,
/// FOOTER.
pub fn demic_window(pc: &mut ActorPc) -> Vec<Vec<u8>> {
    ensure_pages(pc, false);
    let t = now();
    let (alpha, beta) = (extra_page_open(pc, ALPHA_PAGE, false, t), extra_page_open(pc, BETA_PAGE, false, t));
    let mut out = vec![pk::dem_demic_header(pc.cl, alpha, beta)];
    for (page, panel) in pc.inventory.demic() {
        out.push(pk::dem_demic_data(*page, &chip_list(panel)));
    }
    out.push(pk::dem_demic_footer());
    out
}

/// The chip shop category packet of the script command that opens the shop.
pub fn chip_shop_window(pc: &ActorPc) -> Vec<u8> {
    let cats: Vec<(u32, &str)> =
        gd().econ.chip_shop.categories_for_level(pc.level()).map(|c| (c.id, c.name.as_str())).collect();
    packets::content::dem_chip_shop_category(&cats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(cl: i16, page: u8) -> Vec<(usize, usize)> {
        let t = valid_table(cl, page);
        (0..9).flat_map(|x| (0..9).map(move |y| (x, y))).filter(|&(x, y)| t[x][y]).collect()
    }

    fn square(n: usize) -> Vec<(usize, usize)> {
        (0..n).flat_map(|x| (0..n).map(move |y| (x, y))).collect()
    }

    /// Valid-table fixture: page 0 and later pages over a range of CL values.
    #[test]
    fn valid_table_fixture() {
        assert_eq!(cells(0, 0), square(3));
        assert_eq!(cells(9, 0), square(3));
        let mut c10 = square(3);
        c10.push((3, 0));
        c10.sort();
        assert_eq!(cells(10, 0), c10);
        assert_eq!(cells(16, 0), square(4));
        assert_eq!(cells(25, 0), square(5));
        assert_eq!(cells(81, 0).len(), 81);
        assert_eq!(cells(90, 0).len(), 81);
        assert!(cells(81, 1).is_empty());
        assert_eq!(cells(82, 1), [(0, 0)]);
        assert_eq!(cells(85, 1), square(2));
        assert_eq!(cells(90, 1), square(3));
        assert_eq!(cells(162, 1).len(), 81);
        assert_eq!(cells(200, 2).len(), 38);
        for cl in [-5, 0, 1, 50, 81, 100, 162, 243, 400, i16::MAX] {
            for page in 0..4 {
                valid_table(cl, page);
            }
        }
    }

    /// Fill order of new cells (page 0 from CL 10, page >= 1).
    #[test]
    fn valid_table_fill_order() {
        let order = |page: u8, base: i16, n: i16| -> Vec<(usize, usize)> {
            (1..=n)
                .map(|i| {
                    let (a, b) = (cells(base + i - 1, page), cells(base + i, page));
                    *b.iter().find(|c| !a.contains(c)).expect("one new cell")
                })
                .collect()
        };
        assert_eq!(order(0, 9, 7), [(3, 0), (3, 1), (3, 2), (3, 3), (2, 3), (1, 3), (0, 3)]);
        assert_eq!(order(1, 81, 10), [(0, 0), (1, 0), (1, 1), (0, 1), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2), (3, 0)]);
    }

    #[test]
    fn ep_required_table() {
        assert_eq!(ep_required_cl(0), 1);
        assert_eq!(ep_required_cl(81), 1);
        assert_eq!(ep_required_cl(82), 3);
        assert_eq!(ep_required_cl(486), 500);
        assert_eq!(ep_required_cl(-1), 0);
        assert_eq!(ep_required_cl(30000), 0);
    }

    #[test]
    fn chip_list_marks_engage_and_centres() {
        let panel = DemicPanel {
            engage_task1: 12,
            engage_task2: 255,
            chips: vec![PlacedChip { chip_id: 7, x: 2, y: 1 }, PlacedChip { chip_id: 9, x: 20, y: 0 }],
        };
        let l = chip_list(&panel);
        assert_eq!(l[12], 10000);
        assert_eq!(l[2 + 9], 7);
        assert_eq!(l.iter().filter(|&&v| v != 0).count(), 2);
    }
}
