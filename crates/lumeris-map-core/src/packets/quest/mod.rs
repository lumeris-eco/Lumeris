//! Quest, NPC visual, virtual shop, navi, mission and mob search packets. Every u8 count prefix is capped so it
//! equals the number of entries written (a raw `len as u8` would wrap).

use lumeris_lib::{Packet, text};

use crate::HErr;
use crate::packets::world::pkt;

fn with_u32(id: u16, len: usize, v: u32) -> Vec<u8> {
    let mut p = pkt(id, len);
    p.put_u32_at(v, 2);
    p.data
}

/// At most 255 entries, so a u8 count never wraps.
fn cap<T>(v: &[T]) -> &[T] {
    &v[..v.len().min(255)]
}

// ---- inbound ---------------------------------------------------------------------------------------------------

/// NPC event start (client, 0x05E6): the event id = u32@2 (X/Y are never read).
pub fn parse_event_start(data: &[u8]) -> Result<u32, HErr> {
    Ok(Packet::from_data(data.to_vec()).get_u32_at(2)?)
}

/// The u32@2 of the client quest select / quest detail request / mission accept / monster search / NC shop and
/// virtual shop category requests.
pub fn parse_u32(data: &[u8]) -> Result<u32, HErr> {
    Ok(Packet::from_data(data.to_vec()).get_u32_at(2)?)
}

/// Navi open / category / select (client): a packet shorter than 6 bytes returns the fallback id instead of being
/// dropped.
pub fn parse_navi_id(data: &[u8], short: u32) -> u32 {
    data.get(2..6)
        .map_or(short, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// Virtual / NC shop buy (client): u8 n@2, u32 id[i]@3+4i, one skipped byte, u32 count[i]@4+4n+4i.
pub fn parse_shop_buy(data: &[u8]) -> Result<Vec<(u32, u32)>, HErr> {
    let mut p = Packet::from_data(data.to_vec());
    let n = usize::from(p.get_u8_at(2)?);
    (0..n)
        .map(|i| Ok((p.get_u32_at(3 + 4 * i)?, p.get_u32_at(4 + 4 * n + 4 * i)?)))
        .collect()
}

// ---- NPC visuals -------------------------------------------------------------------------------------------------

/// NPC picture cancel / NPC hide (0x05E1).
pub fn npc_hide(npc: u32) -> Vec<u8> {
    with_u32(0x05E1, 6, npc)
}

/// NPC picture location (0x05E0); showing an NPC sends x = y = 0.
pub fn showpict_location(npc: u32, x: u8, y: u8, dir: u8) -> Vec<u8> {
    let mut p = pkt(0x05E0, 9);
    p.put_u32_at(npc, 2);
    p.put_u8_at(x, 6);
    p.put_u8_at(y, 7);
    p.put_u8_at(dir, 8);
    p.data
}

/// NPC picture view (0x05E8), sent when an NPC changes its view.
pub fn showpict_view(npc: u32, pict: u32) -> Vec<u8> {
    let mut p = pkt(0x05E8, 10);
    p.put_u32_at(npc, 2);
    p.put_u32_at(pict, 6);
    p.data
}

/// NPC move (0x05E9), 20 bytes.
#[allow(clippy::too_many_arguments)]
pub fn npc_move(
    npc: u32,
    x: u8,
    y: u8,
    speed: u16,
    dir: u8,
    show_type: u16,
    motion: u16,
    motion_speed: u16,
    kind: u8,
) -> Vec<u8> {
    let mut p = pkt(0x05E9, 20);
    p.put_u32_at(npc, 2);
    p.put_u8_at(x, 6);
    p.put_u8_at(y, 7);
    p.put_u16_at(speed, 8);
    p.put_u8_at(dir, 10);
    p.put_u16_at(show_type, 11);
    p.put_u16_at(motion, 13);
    p.put_u16_at(motion_speed, 15);
    p.put_u8_at(kind, 17);
    p.put_u8_at(0xFF, 18);
    p.put_u8_at(0xFF, 19);
    p.data
}

/// Show UI (0x0606): u32 1@2, type@6, FFFFFFFF, FFFFFFFF, 0.
pub fn show_ui(kind: u32) -> Vec<u8> {
    let mut p = pkt(0x0606, 10);
    p.put_u32_at(1, 2);
    p.put_u32_at(kind, 6);
    p.put_u32(0xFFFF_FFFF);
    p.put_u32(0xFFFF_FFFF);
    p.put_u8(0);
    p.data
}

/// Message box mode (0x0606, the show-UI packet with UI type 0): `galmode` switches NPC lines to the bottom box
/// with the speaker's portrait, false back to the normal window.
pub fn message_box(galmode: bool) -> Vec<u8> {
    let mut p = pkt(0x0606, 19);
    p.put_u32_at(u32::from(galmode), 2);
    p.put_u8_at(1, 18);
    p.data
}

/// Camera lock (0x0619), 23 bytes: camera position (16-bit map units and height), yaw and pitch in degrees, move
/// speed and a mode word.
// Limit: the field meaning is unconfirmed; check the values in the client
#[allow(clippy::too_many_arguments)]
pub fn lock_view_angle(x: i16, y: i16, z: i16, yaw: i16, pitch: i16, speed: u16, mode: u16) -> Vec<u8> {
    let mut p = pkt(0x0619, 23);
    p.put_i16_at(x, 2);
    p.put_i16_at(y, 4);
    p.put_i16_at(z, 6);
    p.put_i16_at(yaw, 8);
    p.put_i16_at(pitch, 10);
    p.put_u16_at(speed, 12);
    p.put_u16_at(mode, 14);
    p.data
}

/// Set event area (0x0C80), 27 bytes.
pub fn set_event_area(event: u32, sx: u32, sy: u32, ex: u32, ey: u32, effect: u32) -> Vec<u8> {
    let mut p = pkt(0x0C80, 27);
    for (i, v) in [event, sx, sy, ex, ey, effect].into_iter().enumerate() {
        p.put_u32_at(v, 2 + 4 * i);
    }
    p.data
}

/// NPC states (0x05E2): `4 + 5n` bytes (callers page by 100).
pub fn npc_states(states: &[(u32, bool)]) -> Vec<u8> {
    let s = cap(states);
    let n = s.len();
    let mut p = pkt(0x05E2, 4 + 5 * n);
    p.put_u8_at(n as u8, 2);
    for (i, (id, _)) in s.iter().enumerate() {
        p.put_u32_at(*id, 3 + 4 * i);
    }
    p.put_u8_at(n as u8, 3 + 4 * n);
    for (i, (_, on)) in s.iter().enumerate() {
        p.put_u8_at(u8::from(*on), 4 + 4 * n + i);
    }
    p.data
}

/// NPC job switch window (0x02BC): `18 + 3n` bytes for `n` skills.
pub fn job_switch(
    job: u16,
    reduced: u8,
    level: u8,
    item: u32,
    item_count: u32,
    reserve: u16,
    skills: &[(u16, u8)],
) -> Vec<u8> {
    let s = cap(skills);
    let n = s.len();
    let mut p = pkt(0x02BC, 18 + 3 * n);
    p.put_u16_at(job, 2);
    p.put_u8_at(reduced, 4);
    p.put_u8_at(level, 5);
    p.put_u32_at(item, 6);
    p.put_u32_at(item_count, 10);
    p.put_u16_at(reserve, 14);
    p.put_u8_at(n as u8, 16);
    p.put_u8_at(n as u8, 17 + 2 * n);
    for (j, (id, lv)) in s.iter().enumerate() {
        p.put_u16_at(*id, 17 + 2 * j);
        p.put_u8_at(*lv, 18 + 2 * n + j);
    }
    p.data
}

// ---- virtual shops -----------------------------------------------------------------------------------------------

/// Virtual shop categories (0x0640).
pub fn vshop_category(point: u32, names: &[&str]) -> Vec<u8> {
    let names = cap(names);
    let mut p = pkt(0x0640, 6);
    p.put_u32_at(point, 2);
    p.offset = 6;
    p.put_u8(names.len() as u8);
    for n in names {
        p.put_tstr(n);
    }
    p.put_u8(names.len() as u8);
    for i in 1..=names.len() {
        p.put_i32(i as i32);
    }
    p.data
}

/// NC / G shop categories (0x062C). `Err` when `Σ(1 + len(name)) < 2` (no names, or a single empty name): nothing is
/// sent. intentional: the client gets no category packet in that case.
pub fn ncshop_category(point: u32, kind: u8, names: &[&str]) -> Result<Vec<u8>, String> {
    let names: Vec<Vec<u8>> = cap(names)
        .iter()
        .map(|n| text::encode_max(n, 255))
        .collect();
    let n = names.len();
    let l: usize = names.iter().map(|b| 1 + b.len()).sum();
    if l < 2 {
        return Err("Destination array was not long enough. Check destIndex and length, and the array's lower bounds.".into());
    }
    let mut p = pkt(0x062C, 25 + 4 * n + l);
    p.put_u8_at(kind, 6);
    p.put_u32_at(point, 11);
    p.put_u8_at(n as u8, 23);
    for k in 0..n {
        p.put_i32_at(k as i32, 24 + 4 * k);
    }
    p.put_u8_at(n as u8, 24 + 4 * n);
    p.offset = 25 + 4 * n;
    for b in &names {
        p.put_u8(b.len() as u8);
        p.put_bytes(b);
    }
    Ok(p.data)
}

/// VShop (`nc = false`: 0x064F/0x0650/0x0651) or NC/G (`nc = true`: 0x062F/0x0630/0x0631) category page.
pub fn shop_info_header(nc: bool, page: u32) -> Vec<u8> {
    with_u32(if nc { 0x062F } else { 0x064F }, 6, page)
}

/// Virtual / NC shop item info: a missing comment is sent as "\0".
pub fn shop_info(nc: bool, point: u32, item: u32, comment: Option<&str>) -> Vec<u8> {
    let mut p = pkt(if nc { 0x0630 } else { 0x0650 }, 11);
    p.put_u32_at(point, 2);
    p.put_u32_at(item, 6);
    p.offset = 10;
    let b = text::encode_lp(comment.unwrap_or(""));
    p.put_u8(b.len() as u8);
    p.put_bytes(&b);
    p.data
}

pub fn shop_info_footer(nc: bool) -> Vec<u8> {
    pkt(if nc { 0x0631 } else { 0x0651 }, 2).data
}

// ---- quests ------------------------------------------------------------------------------------------------------

/// One row of the quest list.
pub struct QuestRow<'a> {
    pub id: u32,
    pub kind: u8,
    pub name: &'a str,
    pub time_limit: i32,
    pub min_level: u8,
}

/// Quest list (0x1964).
pub fn quest_list(quests: &[QuestRow]) -> Vec<u8> {
    let q = cap(quests);
    let n = q.len() as u8;
    let mut p = pkt(0x1964, 2);
    p.offset = 2;
    p.put_u8(n);
    q.iter().for_each(|r| p.put_u32(r.id));
    p.put_u8(n);
    q.iter().for_each(|r| p.put_u8(r.kind));
    p.put_u8(n);
    q.iter().for_each(|r| p.put_tstr(r.name));
    p.put_u8(n);
    q.iter().for_each(|r| p.put_i32(r.time_limit));
    p.put_u8(n);
    q.iter().for_each(|r| p.put_u8(r.min_level));
    p.data
}

/// Body of the quest activate packet.
pub struct QuestActivate {
    pub quest: u32,
    pub npcs: [u32; 3],
    pub status: u8,
    pub maps: [u32; 3],
    pub items: [u32; 3],
    pub amounts: [u32; 3],
    pub time: i32,
    pub exp: u32,
    pub jexp: u32,
    pub gold: u32,
}

/// Quest activate (0x1969), 83 bytes.
pub fn quest_activate(q: &QuestActivate) -> Vec<u8> {
    let mut p = pkt(0x1969, 83);
    p.put_u32_at(q.quest, 2);
    p.put_u8_at(3, 6);
    for (i, v) in q.npcs.iter().enumerate() {
        p.put_u32_at(*v, 7 + 4 * i);
    }
    p.put_u8_at(q.status, 19);
    for (at, vals) in [(20, q.maps), (33, q.items), (46, q.amounts)] {
        p.put_u8_at(3, at);
        for (i, v) in vals.iter().enumerate() {
            p.put_u32_at(*v, at + 1 + 4 * i);
        }
    }
    p.put_i32_at(q.time, 59);
    p.put_u32_at(0, 63);
    p.put_u32_at(q.exp, 67);
    p.put_u32_at(0, 71);
    p.put_u32_at(q.jexp, 75);
    p.put_u32_at(q.gold, 79);
    p.data
}

/// Body of the quest detail packet.
pub struct QuestDetail<'a> {
    pub kind: u8,
    pub name: &'a str,
    pub npc_maps: [u32; 3],
    pub npc_names: [&'a str; 3],
    pub maps: [u32; 3],
    pub items: [u32; 3],
    pub amounts: [u32; 3],
    pub time: i32,
}

/// Quest detail (0x1992): `68 + len(name+NUL) + Σlen(info)` bytes.
pub fn quest_detail(d: &QuestDetail) -> Vec<u8> {
    let mut p = pkt(0x1992, 2);
    p.offset = 2;
    p.put_u8(d.kind);
    p.put_string(d.name);
    let arr = |p: &mut Packet, v: [u32; 3]| {
        p.put_u8(3);
        v.iter().for_each(|x| p.put_u32(*x));
    };
    arr(&mut p, d.npc_maps);
    p.put_u8(3);
    d.npc_names.iter().for_each(|n| p.put_tstr(n));
    arr(&mut p, d.maps);
    arr(&mut p, d.items);
    arr(&mut p, d.amounts);
    p.put_i32(d.time);
    p.put_u32(0);
    p.data
}

/// Quest window (0x196A).
pub fn quest_window() -> Vec<u8> {
    pkt(0x196A, 2).data
}

/// Quest points (0x196E), 12 bytes.
pub fn quest_point(points: u16, reset_hours: u32) -> Vec<u8> {
    let mut p = pkt(0x196E, 12);
    p.put_u16_at(points, 2);
    p.put_u32_at(reset_hours, 4);
    p.data
}

/// Quest count update (0x1973), 15 bytes.
pub fn quest_count(c: [i32; 3]) -> Vec<u8> {
    let mut p = pkt(0x1973, 15);
    p.put_u8_at(3, 2);
    for (i, v) in c.iter().enumerate() {
        p.put_i32_at(*v, 3 + 4 * i);
    }
    p.data
}

/// Quest rest time update (0x1978), in minutes.
pub fn quest_rest_time(minutes: i32) -> Vec<u8> {
    let mut p = pkt(0x1978, 6);
    p.put_i32_at(minutes, 2);
    p.data
}

/// Quest status update (0x1987).
pub fn quest_status(status: u8) -> Vec<u8> {
    let mut p = pkt(0x1987, 3);
    p.put_u8_at(status, 2);
    p.data
}

/// Quest delete (0x198C).
pub fn quest_delete() -> Vec<u8> {
    pkt(0x198C, 2).data
}

// ---- navi and missions -------------------------------------------------------------------------------------------

/// One event row of the navi list: (state, display steps, finished steps).
pub type NaviRow = (u8, u32, u32);

/// Navi list (0x1EAD); callers pass at most 18 rows ordered by event id.
pub fn navi_list(category: u32, rows: &[NaviRow]) -> Vec<u8> {
    let rows = &rows[..rows.len().min(18)];
    let mut p = pkt(0x1EAD, 2);
    p.offset = 2;
    p.put_u32(category);
    p.put_u8(rows.len() as u8);
    rows.iter().for_each(|r| p.put_u8(r.0));
    p.put_u8((rows.len() * 4) as u8);
    for &(_, display, finished) in rows {
        p.put_u32(display);
        p.put_u32(0);
        p.put_u32(finished);
        p.put_u32(0);
    }
    p.data
}

/// Navi progress up (0x1EB0), 23 bytes; an unknown step sends (1, 0).
pub fn navi_progress_up(navi_id: u32, display: u32, finished: u32) -> Vec<u8> {
    let mut p = pkt(0x1EB0, 23);
    p.put_u32_at(navi_id, 2);
    p.put_u8_at(4, 6);
    p.put_u32_at(display, 7);
    p.put_u32_at(finished, 15);
    p.data
}

/// Mission list (0x1A04).
pub fn mission_list(ids: &[u32]) -> Vec<u8> {
    let ids = cap(ids);
    let mut p = pkt(0x1A04, 2);
    p.offset = 2;
    p.put_u8(ids.len() as u8);
    ids.iter().for_each(|i| p.put_u32(*i));
    p.data
}

/// Mission info (0x1A07): state is always 1 (working).
pub fn mission_info(id: u32, step: u16, progress: &[u16], total: u32) -> Vec<u8> {
    let progress = cap(progress);
    let mut p = pkt(0x1A07, 2);
    p.offset = 2;
    p.put_u32(id);
    p.put_u16(step);
    p.put_u8(1);
    p.put_u8(progress.len() as u8);
    progress.iter().for_each(|v| p.put_u16(*v));
    p.put_u32(total);
    p.data
}

/// Mission progress (0x1A08).
pub fn mission_progress(id: u32, step: u16, progress: &[u16]) -> Vec<u8> {
    let progress = cap(progress);
    let mut p = pkt(0x1A08, 2);
    p.offset = 2;
    p.put_u32(id);
    p.put_u16(step);
    p.put_u8(progress.len() as u8);
    progress.iter().for_each(|v| p.put_u16(*v));
    p.data
}

/// Mission state (0x1A09), 7 bytes.
pub fn mission_state(id: u32, state: u8) -> Vec<u8> {
    let mut p = pkt(0x1A09, 7);
    p.put_u32_at(id, 2);
    p.put_u8_at(state, 6);
    p.data
}

// ---- mob search and monster guide --------------------------------------------------------------------------------

/// Mob search list (0x0696).
pub fn mobsearch_list(ids: &[u32]) -> Vec<u8> {
    let ids = cap(ids);
    let mut p = pkt(0x0696, 2);
    p.offset = 2;
    p.put_u8(ids.len() as u8);
    ids.iter().for_each(|i| p.put_u32(*i));
    p.data
}

/// Mob search result (0x0698 monster / 0x069A boss).
pub fn mobsearch_result(op: u16, pos: &[(u8, u8)]) -> Vec<u8> {
    let pos = cap(pos);
    let mut p = pkt(op, 2);
    p.offset = 2;
    p.put_u8(pos.len() as u8);
    pos.iter().for_each(|(x, _)| p.put_u8(*x));
    p.put_u8(pos.len() as u8);
    pos.iter().for_each(|(_, y)| p.put_u8(*y));
    p.data
}

/// Monster guide new record (0x2289).
pub fn monster_guide_new_record(guide_id: i16) -> Vec<u8> {
    let mut p = pkt(0x2289, 6);
    p.put_i16_at(guide_id, 4);
    p.data
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::hex;

    #[test]
    fn npc_states_golden() {
        assert_eq!(
            npc_states(&[(11000001, false), (11000002, true)]),
            hex("05 E2 02 00 A7 D8 C1 00 A7 D8 C2 02 00 01")
        );
    }

    #[test]
    fn visuals_golden() {
        assert_eq!(
            npc_move(11000001, 10, 20, 300, 0, 0, 111, 100, 1),
            hex("05 E9 00 A7 D8 C1 0A 14 01 2C 00 00 00 00 6F 00 64 01 FF FF")
        );
        assert_eq!(
            showpict_location(11000001, 0, 0, 4),
            hex("05 E0 00 A7 D8 C1 00 00 04")
        );
        assert_eq!(npc_hide(11000001), hex("05 E1 00 A7 D8 C1"));
        assert_eq!(
            show_ui(7),
            hex("06 06 00 00 00 01 00 00 00 07 FF FF FF FF FF FF FF FF 00")
        );
        assert_eq!(set_event_area(5, 10, 20, 10, 20, 9005).len(), 27);
    }

    #[test]
    fn vshop_golden() {
        assert_eq!(
            vshop_category(300, &["A", "BC"]),
            hex("06 40 00 00 01 2C 02 01 41 02 42 43 02 00 00 00 01 00 00 00 02")
        );
        assert_eq!(
            ncshop_category(70, 1, &["A"]).unwrap(),
            hex(
                "06 2C 00 00 00 00 01 00 00 00 00 00 00 00 46 00 00 00 00 00 00 00 00 01 00 00 00 00 01 01 41"
            )
        );
        assert!(ncshop_category(70, 1, &[]).is_err());
        assert!(ncshop_category(70, 1, &[""]).is_err());
        assert_eq!(
            shop_info(false, 30, 10000000, Some("x")),
            hex("06 50 00 00 00 1E 00 98 96 80 02 78 00")
        );
        assert_eq!(
            shop_info(true, 30, 10000000, None),
            hex("06 30 00 00 00 1E 00 98 96 80 01 00")
        );
    }

    #[test]
    fn quest_activate_golden() {
        let q = QuestActivate {
            quest: 100,
            npcs: [0, 11000001, 11000002],
            status: 1,
            maps: [10023000, 0, 0],
            items: [10010100, 0, 0],
            amounts: [5, 0, 0],
            time: 30,
            exp: 500,
            jexp: 200,
            gold: 1000,
        };
        assert_eq!(
            quest_activate(&q),
            hex(
                "19 69 00 00 00 64 03 00 00 00 00 00 A7 D8 C1 00 A7 D8 C2 01 03 00 98 F0 58 00 00 00 00 00 00 00 00 03 00 98 BD F4 00 00 00 00 00 00 00 00 03 00 00 00 05 00 00 00 00 00 00 00 00 00 00 00 1E 00 00 00 00 00 00 01 F4 00 00 00 00 00 00 00 C8 00 00 03 E8"
            )
        );
    }

    #[test]
    fn quest_detail_golden() {
        let d = QuestDetail {
            kind: 1,
            name: "Q",
            npc_maps: [0; 3],
            npc_names: [" "; 3],
            maps: [10023000, 0, 0],
            items: [10010100, 0, 0],
            amounts: [5, 0, 0],
            time: 30,
        };
        assert_eq!(
            quest_detail(&d),
            hex(
                "19 92 01 02 51 00 03 00 00 00 00 00 00 00 00 00 00 00 00 03 01 20 01 20 01 20 03 00 98 F0 58 00 00 00 00 00 00 00 00 03 00 98 BD F4 00 00 00 00 00 00 00 00 03 00 00 00 05 00 00 00 00 00 00 00 00 00 00 00 1E 00 00 00 00"
            )
        );
    }

    #[test]
    fn quest_list_golden() {
        let rows = [
            QuestRow {
                id: 100,
                kind: 1,
                name: "Rat",
                time_limit: 30,
                min_level: 5,
            },
            QuestRow {
                id: 101,
                kind: 4,
                name: "Box",
                time_limit: -1,
                min_level: 255,
            },
        ];
        assert_eq!(
            quest_list(&rows),
            hex(
                "19 64 02 00 00 00 64 00 00 00 65 02 01 04 02 03 52 61 74 03 42 6F 78 02 00 00 00 1E FF FF FF FF 02 05 FF"
            )
        );
    }

    #[test]
    fn quest_small_goldens() {
        assert_eq!(
            quest_point(5, 23),
            hex("19 6E 00 05 00 00 00 17 00 00 00 00")
        );
        assert_eq!(
            quest_count([3, 0, 0]),
            hex("19 73 03 00 00 00 03 00 00 00 00 00 00 00 00")
        );
        assert_eq!(quest_rest_time(29), hex("19 78 00 00 00 1D"));
        assert_eq!(quest_status(2), hex("19 87 02"));
        assert_eq!(quest_window(), hex("19 6A"));
        assert_eq!(quest_delete(), hex("19 8C"));
    }

    #[test]
    fn navi_golden() {
        assert_eq!(
            navi_list(1, &[(1, 1, 0), (2, 3, 1)]),
            hex(
                "1E AD 00 00 00 01 02 01 02 08 00 00 00 01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 03 00 00 00 00 00 00 00 01 00 00 00 00"
            )
        );
        assert_eq!(
            navi_progress_up(10000450, 3, 1),
            hex("1E B0 00 98 98 42 04 00 00 00 03 00 00 00 00 00 00 00 01 00 00 00 00")
        );
        assert_eq!(
            navi_progress_up(7, 1, 0),
            hex("1E B0 00 00 00 07 04 00 00 00 01 00 00 00 00 00 00 00 00 00 00 00 00")
        );
    }

    #[test]
    fn mission_golden() {
        assert_eq!(
            mission_list(&[1, 2, 3, 4, 5, 6]),
            hex("1A 04 06 00 00 00 01 00 00 00 02 00 00 00 03 00 00 00 04 00 00 00 05 00 00 00 06")
        );
        assert_eq!(
            mission_info(1, 0, &[2, 0, 10], 5),
            hex("1A 07 00 00 00 01 00 00 01 03 00 02 00 00 00 0A 00 00 00 05")
        );
        assert_eq!(
            mission_info(1, 1, &[1, 3], 5),
            hex("1A 07 00 00 00 01 00 01 01 02 00 01 00 03 00 00 00 05")
        );
        assert_eq!(
            mission_progress(1, 0, &[3, 0, 10]),
            hex("1A 08 00 00 00 01 00 00 03 00 03 00 00 00 0A")
        );
        assert_eq!(mission_state(1, 1), hex("1A 09 00 00 00 01 01"));
    }

    #[test]
    fn mob_search_golden() {
        assert_eq!(
            mobsearch_list(&[10010100, 10020000]),
            hex("06 96 02 00 98 BD F4 00 98 E4 A0")
        );
        assert_eq!(
            mobsearch_result(0x0698, &[(10, 20), (30, 40)]),
            hex("06 98 02 0A 1E 02 14 28")
        );
        assert_eq!(mobsearch_result(0x069A, &[]), hex("06 9A 00 00"));
        assert_eq!(monster_guide_new_record(475), hex("22 89 00 00 01 DB"));
    }

    #[test]
    fn job_switch_layout() {
        assert_eq!(job_switch(1, 2, 3, 10024500, 4, 5, &[]).len(), 18);
        let p = job_switch(1, 2, 3, 10024500, 4, 5, &[(100, 7), (200, 9)]);
        assert_eq!(p.len(), 24);
        assert_eq!(&p[16..], &[2, 0, 100, 0, 200, 2, 7, 9]);
    }

    #[test]
    fn parsers() {
        assert_eq!(
            parse_shop_buy(&hex(
                "06 54 02 00 00 00 01 00 00 00 02 FF 00 00 00 05 00 00 00 06"
            )),
            Ok(vec![(1, 5), (2, 6)])
        );
        assert_eq!(
            parse_shop_buy(&hex("06 54 02 00 00 00 01")),
            Err(HErr::Short)
        );
        assert_eq!(parse_navi_id(&hex("1E AA"), 1), 1);
        assert_eq!(parse_navi_id(&hex("1E AA 00 00 00 03"), 1), 3);
        assert_eq!(parse_event_start(&hex("05 E6 00 A7 D8 C1")), Ok(11000001));
        assert_eq!(parse_event_start(&hex("05 E6 00 A7")), Err(HErr::Short));
    }
}
