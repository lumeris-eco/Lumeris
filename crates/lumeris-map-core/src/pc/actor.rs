//! Player actor handlers: titles, papers, face, stats, greetings, options and the daily stamp.

use lumeris_db::actor::{ActorPc, AnotherDetail};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{MotionType, PcRace};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_db::persist::PaperRow;
use lumeris_lib::Packet;

use super::{info, map_size, self_pc, tasks, today};
use crate::db_writer::DbJob;
use crate::events::{EventType, MoveType};
use crate::ids::SessionId;
use crate::packets::pc::{self as pk, InfoboxPaper};
use crate::social::chat::{send_motion, send_system_text};
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::movement::{MoveKind, move_actor};
use crate::world::spatial::calc_dir;
use crate::{HErr, HResult};

/// The actor `actor_id` on map `map_id`.
pub fn map_actor(w: &World, map_id: u32, actor_id: u32) -> Option<ActorKey> {
    w.maps.get(&map_id)?.get_actor(lumeris_db::ids::ActorId(actor_id))
}

/// Title progress hook; intentional no-op.
pub fn title_process(w: &mut World, pc: ActorKey, title_id: u32, n: u32) {
    let _ = (w, pc, title_id, n);
}

/// Title page and bit of title `id`: `(page, mask)`. intentional: ids 128, 192, … land on index 0, which has mask 0.
pub fn title_page(id: i32) -> (u8, u64) {
    let mut index = id;
    let mut page: u8 = 1;
    if index > 64 {
        page = page.wrapping_add((index / 64) as u8);
        index -= 64 * (i32::from(page) - 1);
    }
    let mask = if (1..=64).contains(&index) { 1u64 << (index - 1) } else { 0 };
    (page, mask)
}

/// The `a_str` value `name` parsed as u64, "" = 0; `None` when it does not parse (the handler stops).
fn astr_u64(pc: &ActorPc, name: &str) -> Option<u64> {
    let s = &pc.a_str[name];
    if s.is_empty() { Some(0) } else { s.parse().ok() }
}

/// Whether the PC owns title `id`. Starting titles (above 200000) need only exist in the title table; 100001-200000
/// (event titles) have no unlock bit and nothing grants them, so they are refused.
pub fn check_title(pc: &ActorPc, id: i32) -> Option<bool> {
    if id > 200000 {
        return Some(gd().titles.get(id as u32).is_some());
    }
    if id > 100000 {
        return Some(false);
    }
    let (page, mask) = title_page(id);
    Some(astr_u64(pc, &format!("称号记录{page}"))? & mask != 0)
}

/// Unlocks title `id` (1..=100000): sets its bit in the owned (`称号记录<page>`) and new (`N称号记录<page>`) records.
/// False when it was already owned or has no bit.
pub fn unlock_title(pc: &mut ActorPc, id: i32) -> bool {
    let (page, mask) = title_page(id);
    if mask == 0 || !(1..=100000).contains(&id) {
        return false;
    }
    let (owned_key, new_key) = (format!("称号记录{page}"), format!("N称号记录{page}"));
    let owned = astr_u64(pc, &owned_key).unwrap_or(0);
    if owned & mask != 0 {
        return false;
    }
    let new = astr_u64(pc, &new_key).unwrap_or(0);
    pc.a_str[&owned_key] = (owned | mask).to_string();
    pc.a_str[&new_key] = (new | mask).to_string();
    true
}

/// Set title request: subject, conjunction, predicate, battle at 3, 7, 11, 15.
pub fn parse_set_title(p: &mut Packet) -> Result<[u32; 4], HErr> {
    Ok([p.get_u32_at(3)?, p.get_u32_at(7)?, p.get_u32_at(11)?, p.get_u32_at(15)?])
}

/// Handles the set title request (0x2418).
pub fn on_player_set_title(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let [sub, conj, pred, battle] = parse_set_title(p)?;
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    // every non-zero id, the conjunction included, must be owned; 0 = none
    let ok = |id: u32| -> Option<bool> { Some(id == 0 || check_title(pc, id as i32)?) };
    let (Some(a), Some(b), Some(c), Some(d)) = (ok(sub), ok(conj), ok(pred), ok(battle)) else {
        return Ok(());
    };
    if !(a && b && c && d) {
        send_system_text(w, sid, "Invalid title ID");
        return Ok(());
    }
    for (key, v) in pk::info::TITLE_KEYS.into_iter().zip([sub, conj, pred, battle]) {
        pc.a_int[key] = v as i32;
    }
    crate::status_calc::calc_status(w, k);
    send_pc_title_info(w, sid);
    Ok(())
}

/// Sends the PC's title ids, then recalculates its status.
pub fn send_pc_title_info(w: &mut World, sid: SessionId) {
    let Some((k, pc)) = self_pc(w, sid) else {
        return;
    };
    let ids = pk::info::TITLE_KEYS.map(|key| pc.a_int[key] as u32);
    w.send(sid, pk::player_title(0, ids));
    crate::status_calc::calc_status(w, k);
}

/// Handles clearing a title's new mark (0x254C).
pub fn on_player_cancel_title_new(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let tid = p.get_u32_at(2)?;
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    let (page, mask) = title_page(tid as i32);
    let name = format!("N称号记录{page}");
    let Some(value) = astr_u64(pc, &name) else {
        return Ok(());
    };
    let bonus = value & mask != 0;
    pc.a_str[name.as_str()] = (value & !mask).to_string();
    // titles carry no bonus data, so only the "no rewards" message is reachable; a set bit with an unknown title
    // clears the bit and sends no message
    if bonus && let Some(t) = gd().titles.get(tid) {
        let msg = format!("The title '{}' has no item rewards.", t.name);
        send_system_text(w, sid, &msg);
    }
    Ok(())
}

/// Handles the title requirement request (0x241B).
pub fn on_player_title_require(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let _tid = p.get_u32_at(2)?;
    w.session_pc(sid)?;
    // intentional: the title is looked up by the opcode 0x241B, not by the requested id; the client shows that one
    if let Some(t) = gd().titles.get(0x241B) {
        let pre: Vec<u64> = t.prerequisites.iter().map(|(_, v)| *v).collect();
        w.send(sid, pk::title_req(t.id, &pre));
    }
    Ok(())
}

/// Wait between two paper equips or take-offs.
/// The finishing step of the navi event 「アナザークロニクル入手」: the Another Book is usable from then on.
pub const ANOTHER_UNLOCK_NAVI: u32 = 12120030;
const ANOTHER_UNLOCK_STEP: lumeris_db::navi::StepRef = lumeris_db::navi::StepRef { category: 11, event: 11, step: 3 };

/// Whether the PC has unlocked the Another Book.
pub fn another_unlocked(pc: &ActorPc) -> bool {
    pc.navi.event_of(ANOTHER_UNLOCK_NAVI).is_some_and(|(r, e)| e.step_finished(r.step))
}

/// Marks the Another Book unlocked; the step is added when the navi data lacks it.
pub fn unlock_another(pc: &mut ActorPc) {
    let r = *pc.navi.unique_steps.entry(ANOTHER_UNLOCK_NAVI).or_insert(ANOTHER_UNLOCK_STEP);
    let e = pc.navi.categories.entry(r.category).or_default().events.entry(r.event).or_default();
    e.steps.entry(r.step).or_insert(ANOTHER_UNLOCK_NAVI);
    e.set_step_finished(r.step, true);
}

/// The PC of `sid` when its Another Book is unlocked. security: every Another packet is ignored before the unlock.
fn unlocked_pc(w: &World, sid: SessionId) -> Result<Option<ActorKey>, HErr> {
    let k = w.session_pc(sid)?;
    Ok(another_unlocked(w.pc(k)?).then_some(k))
}

pub const PAPER_CHANGE_COOLDOWN: std::time::Duration = std::time::Duration::from_secs(60);

/// Starts the paper change cooldown, or false while it still runs.
fn take_paper_change(w: &mut World, sid: SessionId) -> Result<bool, HErr> {
    let now = tokio::time::Instant::now();
    let s = &mut w.session_mut(sid)?.player;
    if s.paper_change_stamp.is_some_and(|t| now.saturating_duration_since(t) < PAPER_CHANGE_COOLDOWN) {
        return Ok(false);
    }
    s.paper_change_stamp = Some(now);
    Ok(true)
}

/// Handles equipping a paper (0x23AA).
pub fn on_ano_paper_equip(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let paper = p.get_u8_at(3)?;
    let Some(k) = unlocked_pc(w, sid)? else { return Ok(()) };
    // security: only a page completed at least once can be worn
    if w.pc(k)?.another_papers.get(&u32::from(paper)).is_none_or(|d| d.lv == 0) || !take_paper_change(w, sid)? {
        return Ok(());
    }
    w.pc_mut(k)?.using_paper_id = u16::from(paper);
    crate::status_calc::calc_status(w, k);
    info::send_player_info(w, sid);
    w.send(sid, pk::ano_paper_result(false, u16::from(paper)));
    broadcast(w, EventType::PaperChange, None, k, true);
    Ok(())
}

/// Handles taking the paper off (0x23AC).
pub fn on_ano_paper_take_off(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let Some(k) = unlocked_pc(w, sid)? else { return Ok(()) };
    if w.pc(k)?.using_paper_id == 0 || !take_paper_change(w, sid)? {
        return Ok(());
    }
    w.pc_mut(k)?.using_paper_id = 0;
    crate::status_calc::calc_status(w, k);
    w.send(sid, pk::ano_paper_result(true, 0));
    broadcast(w, EventType::PaperChange, None, k, true);
    info::send_player_info(w, sid);
    Ok(())
}

/// Handles the paper window open (0x23A4).
pub fn on_ano_ui_open(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let index = p.get_u8_at(2)?;
    let Some(k) = unlocked_pc(w, sid)? else { return Ok(()) };
    let pc = w.pc_mut(k)?;
    let another = &gd().items.another;
    // the base papers are created first; a paper id missing from the table stops here with no reply
    for id in [1, 2, 4, 6, 7, 8, 9, 10, 11, 13] {
        if another.get(id, 1).is_none() {
            return Ok(());
        }
        pc.another_papers.entry(id).or_insert(AnotherDetail { lv: 0, value: 0 });
    }
    let row = |id: u32, d: &AnotherDetail| InfoboxPaper { id: id as u16, value: d.value, lv: d.lv };
    let papers: Vec<InfoboxPaper> = pc
        .another_papers
        .iter()
        .filter(|(id, _)| another.get(**id, 1).is_some_and(|a| a.kind == index))
        .map(|(id, d)| row(*id, d))
        .collect();
    let using = match pc.using_paper_id {
        0 => InfoboxPaper::default(),
        u => match pc.another_papers.get(&u32::from(u)) {
            Some(d) => InfoboxPaper { id: u, ..row(u32::from(u), d) },
            None => return Ok(()),
        },
    };
    w.send(sid, pk::ano_show_infobox(index, using, &papers));
    Ok(())
}

/// The page bit that `item_id` fills in level `lv` of `paper`.
fn paper_value(paper: u32, lv: u8, item_id: u32) -> u64 {
    let Some(a) = gd().items.another.get(paper, lv) else {
        return 0;
    };
    let Some(i) = a.page_slot(item_id) else {
        return 0;
    };
    (1u64 << i).wrapping_shl(u32::from(lv).wrapping_sub(1).wrapping_mul(8))
}

/// Handles using an item on a paper (0x23A6).
pub fn on_ano_paper_use(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let paper = p.get_u8_at(3)?;
    p.get_u8_at(4)?;
    let slot = p.get_u32_at(5)?;
    let Some(k) = unlocked_pc(w, sid)? else { return Ok(()) };
    let pc = w.pc_mut(k)?;
    let Some(item_id) = pc.inventory.get_item(slot).map(|i| i.id) else {
        return Ok(());
    };
    let paper = u32::from(paper);
    let Some(a) = gd().items.another.get(paper, 1) else {
        return Ok(());
    };
    let Some(d) = pc.another_papers.get_mut(&paper) else {
        return Ok(());
    };
    if a.page_slot(item_id).is_none() {
        return Ok(());
    }
    let lv = lumeris_db::item::another::paper_lv(d.value);
    let bit = paper_value(paper, lv + 1, item_id);
    if bit == 0 || d.value & bit != 0 {
        return Ok(());
    }
    d.value |= bit;
    let value = d.value;
    let char_id = pc.char_id.0;
    let rows: Vec<PaperRow> =
        pc.another_papers.iter().map(|(&paper_id, d)| PaperRow { paper_id, lv: d.lv, value: d.value }).collect();
    crate::item::delete_item(w, k, slot, 1, true);
    w.send(sid, pk::ano_use_result(paper as u8, value));
    w.db.push(DbJob::Write {
        name: "save_papers",
        run: Box::new(move |db| {
            let rows = rows.clone();
            Box::pin(async move { db.save_papers(char_id, &rows).await })
        }),
    });
    Ok(())
}

/// The page byte of level `lv` (1..=8); 0 past it. security: a full u64 shift, so from lv 5 on the mask never falls
/// on bytes filled at lower levels.
pub fn compound_mask(lv: u8) -> u64 {
    match lv {
        1..=8 => 0xFFu64 << (8 * (u32::from(lv) - 1)),
        _ => 0,
    }
}

/// Handles paper compound (0x23A8).
pub fn on_ano_paper_compound(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let paper = p.get_u8_at(3)?;
    let slot = p.get_u32_at(4)?;
    let Some(k) = unlocked_pc(w, sid)? else { return Ok(()) };
    let pc = w.pc(k)?;
    let Some(d) = pc.another_papers.get(&u32::from(paper)) else {
        return Ok(());
    };
    let lv = d.lv.wrapping_add(1);
    // security: every page of the level is needed, not just any one of the 8
    let mask = compound_mask(lv);
    if mask == 0 || d.value & mask != mask {
        return Ok(());
    }
    if lv > 1 {
        let Some(item_id) = pc.inventory.get_item(slot).map(|i| i.id) else {
            return Ok(());
        };
        let Some(a) = gd().items.another.get(u32::from(paper), lv) else {
            return Ok(());
        };
        if a.request_item2 != item_id && a.request_item1 != item_id {
            return Ok(());
        }
        if crate::item::count_item(w, k, item_id) < 1 {
            return Ok(());
        }
        crate::item::delete_item_id(w, k, item_id, 1, true);
    }
    if let Some(d) = w.pc_mut(k)?.another_papers.get_mut(&u32::from(paper)) {
        d.lv = lv;
    }
    w.send(sid, pk::ano_compound_result(paper, lv));
    Ok(())
}

/// Handles the face view request (0x1CF2).
pub fn on_player_face_view(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::face_view());
    Ok(())
}

/// Handles the face change (0x1CF4).
pub fn on_player_face_change(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    let face = p.get_u16_at(6)?;
    let k = w.session_pc(sid)?;
    // an empty slot or an unknown face drops the packet
    let Some(item_id) = w.pc(k)?.inventory.get_item(slot).map(|i| i.id) else {
        return Ok(());
    };
    if gd().items.faces.item_of(u32::from(face)) != Some(item_id) {
        return Ok(());
    }
    crate::item::delete_item(w, k, slot, 1, true);
    w.pc_mut(k)?.set_face(face);
    info::send_player_info(w, sid);
    Ok(())
}

/// Stats up / stats preview: u16 str, dex, int, vit, agi, mag at 3..13.
pub fn parse_stats(p: &mut Packet) -> Result<[u16; 6], HErr> {
    Ok([p.get_u16_at(3)?, p.get_u16_at(5)?, p.get_u16_at(7)?, p.get_u16_at(9)?, p.get_u16_at(11)?, p.get_u16_at(13)?])
}

fn stat_mut(pc: &mut ActorPc, i: usize) -> &mut u16 {
    match i {
        0 => &mut pc.str,
        1 => &mut pc.dex,
        2 => &mut pc.int,
        3 => &mut pc.vit,
        4 => &mut pc.agi,
        _ => &mut pc.mag,
    }
}

/// Persisted `c_int` bit mask of the stats whose cap the Status Limit Breakthrough item raised to 120: bit `i` is
/// stat `i` in STR, DEX, INT, VIT, AGI, MAG order.
pub const STAT_LIMIT_BREAK: &str = "Stat_Limit_Break";

/// The highest base value stat `i` (STR, DEX, INT, VIT, AGI, MAG order) can be raised to with bonus points: 100, or
/// 120 once the Status Limit Breakthrough item raised it. guess: DEM characters always get 120, as a forum post
/// (see the item source notes) says the item gives other races the DEM cap.
pub fn stat_cap(pc: &ActorPc, i: usize) -> u16 {
    if pc.race == PcRace::Dem || pc.c_int[STAT_LIMIT_BREAK] & (1 << i) != 0 { 120 } else { 100 }
}

/// Handles stats up (0x0208).
pub fn on_stats_up(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let ups = parse_stats(p)?;
    let k = w.session_pc(sid)?;
    for (i, n) in ups.into_iter().enumerate() {
        // capped at 1000 steps; points run out long before, so the output is the same
        for _ in 0..n.min(1000) {
            let pc = w.pc_mut(k)?;
            // security: a stat at its cap takes no more points, whatever the client asks
            if *stat_mut(pc, i) >= stat_cap(pc, i) {
                break;
            }
            let need = lumeris_db::status::required_bonus_point(*stat_mut(pc, i));
            if pc.stats_point() >= need {
                let left = pc.stats_point() - need;
                pc.set_stats_point(left);
                // the u16 stat wraps on overflow
                let v = stat_mut(pc, i);
                *v = v.wrapping_add(1);
            }
        }
    }
    crate::status_calc::calc_status(w, k);
    info::send_actor_hpmpsp(w, sid, k);
    info::send_status(w, sid);
    info::send_status_extend(w, sid);
    info::send_capacity(w, sid);
    info::send_player_level(w, sid);
    Ok(())
}

/// Handles the stats preview (0x0258).
pub fn on_stats_pre_calc(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let stats = parse_stats(p)?;
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    let saved: [u16; 6] = std::array::from_fn(|i| *stat_mut(pc, i));
    // the temporary status calc would clamp the real HP/MP/SP/EP, so they are restored afterwards
    let vitals = (pc.hp, pc.mp, pc.sp, pc.ep);
    for (i, v) in stats.into_iter().enumerate() {
        *stat_mut(pc, i) = v;
    }
    crate::status_calc::calc_status(w, k);
    let pc = w.pc_mut(k)?;
    let inv = &pc.inventory;
    let bags = [ContainerType::Body, ContainerType::LeftBag, ContainerType::RightBag, ContainerType::BackBag];
    let capacity = bags.iter().fold(0u32, |a, c| a.wrapping_add(inv.max_volume(*c))) as u16;
    let payload = bags.iter().fold(0u32, |a, c| a.wrapping_add(inv.max_payload(*c))) as u16;
    // intentional: max HP/MP/SP go out truncated to u16, as the client shows them
    let b = pk::stats_pre_calc(
        &info::ext_stats(pc, false),
        pc.max_hp as u16,
        pc.max_mp as u16,
        pc.max_sp as u16,
        capacity,
        payload,
    );
    for (i, v) in saved.into_iter().enumerate() {
        *stat_mut(pc, i) = v;
    }
    crate::status_calc::calc_status(w, k);
    let pc = w.pc_mut(k)?;
    (pc.hp, pc.mp, pc.sp, pc.ep) = vitals;
    w.send(sid, b);
    Ok(())
}

/// Handles the elements request (0x0222).
pub fn on_player_elements(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    info::send_elements(w, sid);
    Ok(())
}

/// Handles the PC info request (0x020C).
pub fn on_request_pc_info(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = p.get_u32_at(2)?;
    let k = w.session_pc(sid)?;
    let map = w.pc(k)?.map_id;
    let Some(t) = map_actor(w, map, id) else {
        return Ok(());
    };
    if let Ok(tp) = w.pc(t) {
        let r = crate::social::wrp::ranking_of(w, tp.char_id);
        w.pc_mut(t)?.wrp_ranking = r;
    }
    // PCs and partners are answered; other targets get no info packet until their info layouts are exposed
    let Some(b) = super::view::pc_info_packet(w, t).or_else(|| {
        let a = w.resolve(t)?.actor.as_partner()?;
        let pict = if a.base.pict_id != 0 { a.base.pict_id } else { a.base_data.as_ref()?.pictid };
        Some(crate::packets::pc::info::actor_partner_info(a.base.actor_id.0, &a.base.name, pict, a.motion.0))
    }) else {
        return Ok(());
    };
    w.send(sid, b);
    if w.pc(t)?.ring_id.is_some() {
        crate::social::ring::on_actor_ring_update(w, sid, t, None);
    }
    Ok(())
}

/// Handles the mirror open request (0x02B2).
pub fn on_mirror_open_require(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::mirror());
    Ok(())
}

/// Handles return home (0x0FA3).
pub fn on_player_return_home(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let k = w.session_pc(sid)?;
    let daily = {
        let pc = w.pc(k)?;
        Some(pc.dungeon_id).filter(|_| crate::content::dungeon::is_daily_map(w, pc.map_id))
    };
    let pc = w.pc_mut(k)?;
    // security: the client offers this only in the death dialog, so a living PC is never recalled
    if pc.hp != 0 && !pc.buff.test(BuffFlag::Dead) {
        return Ok(());
    }
    if pc.hp == 0 {
        (pc.hp, pc.mp, pc.sp) = (1, 1, 1);
    }
    if pc.save_map == 0 {
        (pc.save_map, pc.save_x, pc.save_y) = (10023100, 242, 128);
    }
    pc.battle_status = 0;
    // status change: stop regeneration, clear the motion, broadcast
    w.remove_task(k, tasks::REGENERATION.0);
    let pc = w.pc_mut(k)?;
    if pc.motion != MotionType::NONE && pc.motion != MotionType::DEAD {
        pc.motion = MotionType::NONE;
        pc.motion_loop = false;
    }
    broadcast(w, EventType::ChangeStatus, None, k, true);
    let pc = w.pc_mut(k)?;
    pc.buff.set(BuffFlag::Dead, false);
    pc.buff.set(BuffFlag::TurningPurple, false);
    pc.motion = MotionType::STAND;
    pc.motion_loop = false;
    broadcast(w, EventType::BuffChange, None, k, true);
    (crate::hooks::hooks().skill.cast_passive_skills)(w, k);
    info::send_player_info(w, sid);
    let pc = w.pc(k)?;
    let (map, save_map, sx, sy) = (pc.map_id, pc.save_map, pc.save_x, pc.save_y);
    if map == save_map {
        use crate::world::flags::map_has_flag;
        use lumeris_db::map::MapFlags;
        if map_has_flag(w, map, MapFlags::HEALING.0 as u32) {
            tasks::add(w, k, tasks::CITY_RECOVER, Box::new(tasks::CityRecover { pc: k }));
        } else {
            w.remove_task(k, tasks::CITY_RECOVER.0);
        }
        if map_has_flag(w, map, (MapFlags::COLD.0 | MapFlags::HOT.0 | MapFlags::WET.0) as u32) {
            tasks::add(w, k, tasks::CITY_DOWN, Box::new(tasks::CityDown { pc: k }));
        } else {
            w.remove_task(k, tasks::CITY_DOWN.0);
        }
    }
    if w.hosted_maps.contains(&save_map) {
        let (width, height) = map_size(save_map);
        let (x, y) = (lumeris_db::global::pos_x8to16(sx, width), lumeris_db::global::pos_y8to16(sy, height));
        crate::world::map_change::send_actor_to_map(w, k, save_map, x, y, false);
    }
    if let Some(d) = daily {
        crate::content::dungeon::collapse_on_return_home(w, d, sid);
    }
    Ok(())
}

/// The 32 greeting motions, drawn with `rnd(0, 31)` (inclusive, so entry 31, motion 2139, is drawn too).
pub const GREET_TABLE: [(u16, u8); 32] = [
    (113, 1),
    (163, 0),
    (509, 0),
    (159, 0),
    (210, 0),
    (509, 0),
    (300, 0),
    (2035, 0),
    (2040, 0),
    (1520, 0),
    (1521, 0),
    (2020, 0),
    (2020, 0),
    (2064, 0),
    (2065, 0),
    (2066, 0),
    (2067, 0),
    (2069, 0),
    (2070, 0),
    (1524, 0),
    (2084, 0),
    (2095, 0),
    (2091, 0),
    (2085, 0),
    (2109, 0),
    (2125, 0),
    (2098, 0),
    (2079, 1),
    (1523, 0),
    (2080, 0),
    (2138, 0),
    (2139, 0),
];

/// Handles the greeting (0x1D4C).
pub fn on_player_greetings(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = p.get_u32_at(2)?;
    let k = w.session_pc(sid)?;
    let now = chrono::Local::now().naive_local();
    let pc = w.pc(k)?;
    if pc.t_time["GreetingTime"] + chrono::TimeDelta::seconds(10) > now {
        send_system_text(w, sid, "You cannot greet too frequently.");
        return Ok(());
    }
    // a missing target drops the packet; security: greeting oneself is refused, so the daily greeting EP needs a
    // second player
    let Some(t) = map_actor(w, pc.map_id, id).filter(|&t| t != k) else {
        return Ok(());
    };
    if w.actor(t)?.buff.test(BuffFlag::FishingState) {
        send_system_text(w, sid, "The other player is fishing, please don't disturb them.");
        return Ok(());
    }
    let Ok(tp) = w.pc(t) else { return Ok(()) };
    let Some(tsid) = w.session_of(t) else {
        return Ok(());
    };
    if !(tp.online && pc.online) {
        return Ok(());
    }
    let dir = calc_dir(pc.x, pc.y, tp.x, tp.y);
    let dir2 = calc_dir(tp.x, tp.y, pc.x, pc.y);
    let face = |w: &mut World, a: ActorKey, dir: u16| {
        if let Ok(x) = w.actor(a) {
            let pos = [x.x, x.y, 0];
            move_actor(w, MoveKind::Start, a, pos, dir, 500, true, MoveType::CHANGE_DIR);
        }
    };
    let (my_partner, their_partner, my_name, their_name) = (pc.partner, tp.partner, pc.name.clone(), tp.name.clone());
    face(w, k, dir);
    if let Some(pt) = my_partner {
        face(w, pt, dir);
    }
    face(w, t, dir2);
    if let Some(pt) = their_partner {
        // intentional: the target's partner turns with `dir`, not `dir2`, as the client shows it
        face(w, pt, dir);
    }
    let (motion, looped) = usize::try_from(w.rnd(0, 31)).ok().and_then(|i| GREET_TABLE.get(i)).copied().unwrap_or((163, 0));
    send_motion(w, sid, MotionType(motion), looped);
    send_motion(w, tsid, MotionType(motion), looped);
    send_system_text(w, sid, &format!("You greeted {their_name}"));
    send_system_text(w, tsid, &format!("{my_name} is greeting you~"));

    let account = w.session(sid)?.account.as_ref().map_or(0, |a| a.account_id) as i32;
    let ep = crate::timed::EPBoost::gain(w.pc(t)?, 10, now);
    let tp = w.pc_mut(t)?;
    let day = today("%Y-%m-%d");
    if tp.a_str["GreetingDailyReset2"] != day {
        tp.a_str["GreetingDailyReset2"] = day;
        tp.ci_dict.get_mut("GreetingPlayer".to_owned()).0.clear();
        tp.a_int["TodayGreetedCount"] = 0;
    }
    let greeted = tp.ci_dict.get_mut("GreetingPlayer".to_owned());
    if let std::collections::btree_map::Entry::Vacant(e) = greeted.0.entry(account) {
        e.insert(0);
        if tp.a_int["TodayGreetedCount"] < 1 {
            tp.a_int["TodayGreetedCount"] += 1;
            // the EP gain sends no update, so it is silent
            tp.ep = tp.ep.wrapping_add(ep).min(tp.max_ep);
        }
    }
    let pc = w.pc_mut(k)?;
    pc.t_time["GreetingTime"] = now;
    crate::timed::managers::EngagePoint::greet_grant(pc, now);
    Ok(())
}

/// Handles the tail/wing form change (0x1EDE).
pub fn on_char_form_change(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (tail, wing, color) = (p.get_u8_at(2)?, p.get_u8_at(3)?, p.get_u8_at(4)?);
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    pc.set_tail_style(tail);
    pc.set_wing_style(wing);
    pc.set_wing_color(color);
    // one explicit `UpdateEvent::CharInfo` after the three setters
    if pc.e.is_some() {
        let u = lumeris_db::actor::ActorUpdate { actor: k, event: lumeris_db::actor::UpdateEvent::CharInfo, para: 0 };
        let _ = w.events_tx.send(u);
    }
    Ok(())
}

/// Handles the option flags (0x1A5E): a set bit turns that option off.
pub fn on_player_set_option(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let opt = p.get_u32_at(2)?;
    let k = w.session_pc(sid)?;
    let pc = w.pc_mut(k)?;
    type Field = fn(&mut ActorPc) -> &mut bool;
    let flags: [(u32, &str, Field); 10] = [
        (1, "canTrade", |p| &mut p.can_trade),
        (2, "canParty", |p| &mut p.can_party),
        (4, "canPossession", |p| &mut p.can_possession),
        (8, "canRing", |p| &mut p.can_ring),
        (16, "showRevive", |p| &mut p.show_revive),
        (32, "canWork", |p| &mut p.can_work),
        (256, "canMentor", |p| &mut p.can_mentor),
        (512, "showEquipment", |p| &mut p.show_equipment),
        (1024, "canChangePartnerDisplay", |p| &mut p.can_change_partner_display),
        (2048, "canFriend", |p| &mut p.can_friend),
    ];
    for (bit, name, field) in flags {
        let on = opt & bit == 0;
        *field(pc) = on;
        pc.c_int[name] = i32::from(on);
    }
    Ok(())
}

/// Handles the daily stamp open (0x1F73).
pub fn on_player_open_daily_stamp(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let k = w.session_pc(sid)?;
    w.send(sid, pk::npc_play_sound(3501, 0, 100, 50));
    let day = today("%-m/%-d/%Y");
    let pc = w.pc_mut(k)?;
    if pc.a_str["DailyStamp_DAY"] == day {
        let n = pc.a_int["DailyStamp"] as u8;
        w.send(sid, pk::npc_daily_stamp(n, 1));
        return Ok(());
    }
    let inv = &pc.inventory;
    if inv.get_container(ContainerType::Body).len() + inv.equipments().iter().flatten().count() > 100 {
        send_system_text(
            w,
            sid,
            "Your inventory is full. Free up a slot, then click the stamp icon again to receive today's reward.",
        );
        return Ok(());
    }
    pc.a_str["DailyStamp_DAY"] = day;
    if pc.a_int["DailyStamp"] < 10 {
        pc.a_int["DailyStamp"] += 1;
    }
    let n = pc.a_int["DailyStamp"] as u8;
    w.send(sid, pk::show_daily_stamp(0));
    w.send(sid, pk::npc_daily_stamp(n, 2));
    crate::script::event_activate(w, sid, 19230001);
    Ok(())
}

/// Handles the daily stamp view (0x1F74).
pub fn on_view_daily_stamp(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    crate::script::event_activate(w, sid, 19230000);
    Ok(())
}

/// Handles the rebirth reward request (0x1EDC).
pub fn on_require_rebirth_reward(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::rebirth_reward());
    Ok(())
}
