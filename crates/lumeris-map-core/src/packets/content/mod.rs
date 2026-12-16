//! DEM, Iris card, dual job, faction war and daily dungeon packets. Every builder returns the full `data` (opcode
//! first). Count and length bytes are capped so they always equal what follows.

pub mod ancient_ark;

use lumeris_lib::text::encode_max;

/// Zeroed packet of `len` bytes with `op` at 0.
fn pkt(op: u16, len: usize) -> Vec<u8> {
    let mut d = vec![0u8; len.max(2)];
    d[..2].copy_from_slice(&op.to_be_bytes());
    d
}

/// Writes `b` at `i`, growing the buffer when needed.
fn put(d: &mut Vec<u8>, i: usize, b: &[u8]) {
    if d.len() < i + b.len() {
        d.resize(i + b.len(), 0);
    }
    d[i..i + b.len()].copy_from_slice(b);
}

// ---- DEM ----

/// DEM cost limit (0x1E5A), 6 bytes.
pub fn dem_cost_limit(current_ep: i16, ep_required: i16) -> Vec<u8> {
    let mut d = pkt(0x1E5A, 6);
    put(&mut d, 2, &current_ep.to_be_bytes());
    put(&mut d, 4, &ep_required.to_be_bytes());
    d
}

pub const CL_OK: u8 = 0;
pub const CL_FAILED: u8 = 0xFF;
pub const CL_NOT_ENOUGH_EP: u8 = 0xFE;

/// DEM cost limit update (0x1E5D), 9 bytes.
pub fn dem_cost_limit_update(result: u8, current_ep: i16, ep_required: i16, cl: i16) -> Vec<u8> {
    let mut d = pkt(0x1E5D, 9);
    d[2] = result;
    put(&mut d, 3, &current_ep.to_be_bytes());
    put(&mut d, 5, &ep_required.to_be_bytes());
    put(&mut d, 7, &cl.to_be_bytes());
    d
}

/// DEM parts (0x1E82), 2 bytes.
pub fn dem_parts() -> Vec<u8> {
    pkt(0x1E82, 2)
}

/// DEMIC header (0x1E46), 12 bytes.
pub fn dem_demic_header(cl: i16, alpha: bool, beta: bool) -> Vec<u8> {
    let mut d = pkt(0x1E46, 12);
    put(&mut d, 2, &cl.to_be_bytes());
    // the client reads one byte each at 4 and 5: page alpha (6) and page beta (7) are open; bytes 6..12 are unread
    d[4] = u8::from(alpha);
    d[5] = u8::from(beta);
    put(&mut d, 6, &0x01C0u16.to_be_bytes());
    put(&mut d, 8, &0x00D0u16.to_be_bytes());
    d
}

/// DEMIC data (0x1E4A), 166 bytes; `cells[x + 9y]`.
pub fn dem_demic_data(page: u8, cells: &[i16; 81]) -> Vec<u8> {
    let mut d = pkt(0x1E4A, 166);
    d[2] = page;
    d[3] = 81;
    for (i, v) in cells.iter().enumerate() {
        put(&mut d, 4 + 2 * i, &v.to_be_bytes());
    }
    d
}

/// DEMIC footer (0x1E4B), 2 bytes.
pub fn dem_demic_footer() -> Vec<u8> {
    pkt(0x1E4B, 2)
}

pub const DEMIC_OK: u8 = 0;
pub const DEMIC_FAILED: u8 = 0xFF;
pub const DEMIC_NOT_ENOUGH_EP: u8 = 0xFD;

/// DEMIC initialized (0x1E4D), 6 bytes; engage tasks encode 255 as 0, else task + 1.
pub fn dem_demic_initialized(page: u8, result: u8, task1: u8, task2: u8) -> Vec<u8> {
    let enc = |t: u8| if t == 255 { 0 } else { t + 1 };
    let mut d = pkt(0x1E4D, 6);
    d[2] = page;
    d[3] = result;
    d[4] = enc(task1);
    d[5] = enc(task2);
    d
}

/// DEMIC confirm result (0x1E4F), 4 bytes.
pub fn dem_demic_confirm_result(page: u8, result: u8) -> Vec<u8> {
    let mut d = pkt(0x1E4F, 4);
    d[2] = page;
    d[3] = result;
    d
}

/// DEM form change (0x1E7E), 3 bytes.
pub fn dem_form_change(form: u8) -> Vec<u8> {
    let mut d = pkt(0x1E7E, 3);
    d[2] = form;
    d
}

/// DEM chip shop categories (0x0636): ids, then names (client codec, u8 length).
pub fn dem_chip_shop_category(cats: &[(u32, &str)]) -> Vec<u8> {
    let cats = &cats[..cats.len().min(255)];
    let n = cats.len() as u8;
    let mut d = pkt(0x0636, 2);
    d.push(n);
    for (id, _) in cats {
        d.extend_from_slice(&id.to_be_bytes());
    }
    d.push(n);
    for (_, name) in cats {
        let b = encode_max(name, 255);
        d.push(b.len() as u8);
        d.extend_from_slice(&b);
    }
    d
}

/// DEM chip shop header (0x0639), 6 bytes.
pub fn dem_chip_shop_header(category: u32) -> Vec<u8> {
    let mut d = pkt(0x0639, 6);
    put(&mut d, 2, &category.to_be_bytes());
    d
}

/// DEM chip shop data (0x063A): `15 + len`, len counts the NUL; a missing description is "".
pub fn dem_chip_shop_data(exp: u32, jexp: u32, item_id: u32, desc: &str) -> Vec<u8> {
    let mut d = pkt(0x063A, 14);
    put(&mut d, 2, &exp.to_be_bytes());
    put(&mut d, 6, &jexp.to_be_bytes());
    put(&mut d, 10, &item_id.to_be_bytes());
    let b = lumeris_lib::text::encode_lp(desc);
    d.push(b.len() as u8);
    d.extend_from_slice(&b);
    d
}

/// DEM chip shop footer (0x063B), 6 bytes.
pub fn dem_chip_shop_footer() -> Vec<u8> {
    pkt(0x063B, 6)
}

/// Status values of the two status preview packets (`dem_stats_pre_calc`, `player_stats_pre_calc`).
#[derive(Debug, Clone, Copy, Default)]
pub struct PreCalc {
    pub speed: u16,
    pub atk_min: [u16; 3],
    pub atk_max: [u16; 3],
    pub matk_min: u16,
    pub matk_max: u16,
    pub def_base: u16,
    pub def_add: u16,
    pub mdef_base: u16,
    pub mdef_add: u16,
    pub hit_melee: u16,
    pub hit_ranged: u16,
    pub hit_magic: u16,
    pub hit_crit: u16,
    pub avoid_melee: u16,
    pub avoid_ranged: u16,
    pub avoid_magic: u16,
    pub avoid_crit: u16,
    pub aspd: i16,
    pub cspd: i16,
    pub hp: u16,
    pub mp: u16,
    pub sp: u16,
    pub capacity: u16,
    pub payload: u16,
}

fn put_common(d: &mut Vec<u8>, s: &PreCalc) {
    let v = [
        s.speed, s.atk_min[0], s.atk_min[1], s.atk_min[2], s.atk_max[0], s.atk_max[1], s.atk_max[2], s.matk_min,
        s.matk_max, s.def_base, s.def_add, s.mdef_base, s.mdef_add, s.hit_melee, s.hit_ranged,
    ];
    for (i, x) in v.iter().enumerate() {
        put(d, 3 + 2 * i, &x.to_be_bytes());
    }
}

/// DEM status preview (0x1E51), 74 bytes.
pub fn dem_stats_pre_calc(s: &PreCalc) -> Vec<u8> {
    let mut d = pkt(0x1E51, 74);
    d[2] = 0x1E;
    d[63] = 3;
    put_common(&mut d, s);
    for (i, x) in [s.hit_magic, s.hit_crit, s.avoid_melee, s.avoid_ranged, s.avoid_magic, s.avoid_crit]
        .iter()
        .enumerate()
    {
        put(&mut d, 33 + 2 * i, &x.to_be_bytes());
    }
    put(&mut d, 51, &s.aspd.to_be_bytes());
    put(&mut d, 53, &s.cspd.to_be_bytes());
    for (i, x) in [s.hp, s.mp, s.sp, s.capacity, s.payload].iter().enumerate() {
        put(&mut d, 64 + 2 * i, &x.to_be_bytes());
    }
    d
}

/// Player status preview (0x0259), 62 bytes. intentional: HP/MP/SP are u32 fields filled from the u16 max
/// values.
pub fn player_stats_pre_calc(s: &PreCalc) -> Vec<u8> {
    let mut d = pkt(0x0259, 62);
    d[2] = 0x13;
    d[41] = 3;
    put_common(&mut d, s);
    put(&mut d, 33, &s.avoid_melee.to_be_bytes());
    put(&mut d, 35, &s.avoid_ranged.to_be_bytes());
    put(&mut d, 37, &s.aspd.to_be_bytes());
    put(&mut d, 39, &s.cspd.to_be_bytes());
    put(&mut d, 42, &u32::from(s.hp).to_be_bytes());
    put(&mut d, 46, &u32::from(s.mp).to_be_bytes());
    put(&mut d, 50, &u32::from(s.sp).to_be_bytes());
    put(&mut d, 56, &s.capacity.to_be_bytes());
    put(&mut d, 60, &s.payload.to_be_bytes());
    d
}

// ---- Iris cards ----

fn slot_list(op: u16, slots: &[u32]) -> Vec<u8> {
    let slots = &slots[..slots.len().min(255)];
    let mut d = pkt(op, 2);
    d.push(slots.len() as u8);
    for s in slots {
        d.extend_from_slice(&s.to_be_bytes());
    }
    d.extend_from_slice(&[0, 0, 0, 0, 1, 0, 100, 0]);
    d
}

/// Iris slot-add item list (0x13E2), `11 + 4n`.
pub fn iris_add_slot_item_list(slots: &[u32]) -> Vec<u8> {
    slot_list(0x13E2, slots)
}

pub const ADD_SLOT_OK: u8 = 1;
pub const ADD_SLOT_FAILED: u8 = 0;
pub const ADD_SLOT_NOT_ENOUGH_GOLD: u8 = 0xFF;
pub const ADD_SLOT_NO_ITEM: u8 = 0xFE;
pub const ADD_SLOT_NO_RIGHT_MATERIAL: u8 = 0xFC;

/// Iris slot-add result (0x13E4), 5 bytes.
pub fn iris_add_slot_result(result: u8) -> Vec<u8> {
    vec![0x13, 0xE4, result, 0x00, 0x64]
}

/// Iris card assemble list (0x140A), `11 + 4n`.
pub fn iris_card_assemble_list(slots: &[u32]) -> Vec<u8> {
    slot_list(0x140A, slots)
}

pub const ASSEMBLE_OK: u8 = 1;
pub const ASSEMBLE_FAILED: u8 = 0;
pub const ASSEMBLE_NOT_ENOUGH_GOLD: u8 = 0xFF;
pub const ASSEMBLE_NO_ITEM: u8 = 0xFD;
pub const ASSEMBLE_SUCCESS_NOT_ENOUGH_ITEM: u8 = 0xFD;

/// Iris card assemble result (0x140C), 5 bytes.
pub fn iris_card_assemble_result(result: u8) -> Vec<u8> {
    vec![0x14, 0x0C, result, 0x00, 0x64]
}

fn i32_result(op: u16, v: i32) -> Vec<u8> {
    let mut d = pkt(op, 6);
    put(&mut d, 2, &v.to_be_bytes());
    d
}

/// Iris card open result (0x1DB1): OK 0, no-item -1, cannot-set-now -2, NO_SLOT -3.
pub fn iris_card_open_result(v: i32) -> Vec<u8> {
    i32_result(0x1DB1, v)
}

/// Iris card insert result (0x1DB7): OK 0, cannot-set-now -1, cannot-set -2, slot-over -3.
pub fn iris_card_insert_result(v: i32) -> Vec<u8> {
    i32_result(0x1DB7, v)
}

/// Iris card remove result (0x1DBC): OK 0, cannot-remove-now -1, FAILED -2.
pub fn iris_card_remove_result(v: i32) -> Vec<u8> {
    i32_result(0x1DBC, v)
}

/// Iris card lock result (0x1DCA), 6 zero bytes.
pub fn iris_card_lock_result() -> Vec<u8> {
    pkt(0x1DCA, 6)
}

/// Iris card unlock result (0x1DCC), 6 bytes.
pub fn iris_card_unlock_result(result: i16) -> Vec<u8> {
    let mut d = pkt(0x1DCC, 6);
    put(&mut d, 2, &result.to_be_bytes());
    d
}

/// Iris gacha UI open (0x1DD8), 16 zero bytes.
pub fn iris_gacha_ui_open() -> Vec<u8> {
    pkt(0x1DD8, 16)
}

/// Iris gacha result (0x1DDA), `19 + 4n`.
pub fn iris_gacha_result(ids: &[u32]) -> Vec<u8> {
    let ids = &ids[..ids.len().min(255)];
    let mut d = pkt(0x1DDA, 19);
    d[18] = ids.len() as u8;
    for id in ids {
        d.extend_from_slice(&id.to_be_bytes());
    }
    d
}

/// Item Iris card info (0x09D5), `9 + 4cs`: one u32 per slot (0 = empty).
pub fn item_iris_card_info(slot: u32, current_slot: u8, cards: &[u32]) -> Vec<u8> {
    let mut d = pkt(0x09D5, 7);
    put(&mut d, 2, &slot.to_be_bytes());
    d[6] = current_slot;
    for i in 0..usize::from(current_slot) {
        d.extend_from_slice(&cards.get(i).copied().unwrap_or(0).to_be_bytes());
    }
    d.extend_from_slice(&i16::from(current_slot).to_be_bytes());
    d
}

pub const ABILITY_DECK: u8 = 0;
pub const ABILITY_TOTAL: u8 = 1;
pub const ABILITY_MAX: u8 = 2;

/// Lists of one Iris card item ability packet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ability {
    pub vectors: Vec<u32>,
    pub vector_values: Vec<i16>,
    pub vector_levels: Vec<u8>,
    pub release_abilities: Vec<i32>,
    pub ability_values: Vec<i32>,
    /// Element order, 7 entries.
    pub elements_attack: [u16; 7],
    pub elements_defence: [u16; 7],
}

/// Iris card item ability (0x1DC5). intentional: the packet is sized `12 + 4n + 2m + k + 4r + 4r2 + 8e` but only
/// `11 + … + 4e` bytes are filled, leaving 29 trailing zeros.
pub fn iris_card_item_ability(ty: u8, a: &Ability) -> Vec<u8> {
    fn cap<T>(v: &[T]) -> &[T] {
        &v[..v.len().min(255)]
    }
    let (v, vv, vl, ra, av) = (
        cap(&a.vectors),
        cap(&a.vector_values),
        cap(&a.vector_levels),
        cap(&a.release_abilities),
        cap(&a.ability_values),
    );
    let alloc = 12 + 4 * v.len() + 2 * vv.len() + vl.len() + 4 * ra.len() + 4 * av.len() + 8 * 7;
    let mut d = pkt(0x1DC5, 2);
    d.push(ty);
    d.push(v.len() as u8);
    v.iter().for_each(|x| d.extend_from_slice(&x.to_be_bytes()));
    d.push(vv.len() as u8);
    vv.iter().for_each(|x| d.extend_from_slice(&x.to_be_bytes()));
    d.push(vl.len() as u8);
    d.extend_from_slice(vl);
    d.push(ra.len() as u8);
    ra.iter().for_each(|x| d.extend_from_slice(&x.to_be_bytes()));
    d.push(av.len() as u8);
    av.iter().for_each(|x| d.extend_from_slice(&x.to_be_bytes()));
    d.extend_from_slice(&[0, 7]);
    a.elements_attack.iter().for_each(|x| d.extend_from_slice(&x.to_be_bytes()));
    d.push(7);
    a.elements_defence.iter().for_each(|x| d.extend_from_slice(&x.to_be_bytes()));
    d.resize(alloc, 0);
    d
}

// ---- Dual job ----

const DUAL_SERIALS: [u8; 24] = [0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0, 7, 0, 8, 0, 9, 0, 10, 0, 11, 0, 12];

/// Dual job info (0x22D4), 41 bytes; `levels[series - 1]`.
pub fn dualjob_info_send(levels: &[u8; 12]) -> Vec<u8> {
    let mut d = pkt(0x22D4, 41);
    d[2] = 0x0C;
    put(&mut d, 3, &DUAL_SERIALS);
    d[27] = 0x0C;
    put(&mut d, 28, levels);
    d
}

/// Dual job set result (0x22D1), 4 bytes.
pub fn dualjob_set_dualjob_info(ok: bool, ret_type: u8) -> Vec<u8> {
    vec![0x22, 0xD1, if ok { 0 } else { 1 }, ret_type]
}

/// Dual job skills (0x22D2): ids then levels; length `max(36, 4 + 3n)`.
pub fn dualjob_skill_send(skills: &[(u16, u8)]) -> Vec<u8> {
    let skills = &skills[..skills.len().min(255)];
    let mut d = pkt(0x22D2, 2);
    d.push(skills.len() as u8);
    skills.iter().for_each(|(id, _)| d.extend_from_slice(&id.to_be_bytes()));
    d.push(skills.len() as u8);
    skills.iter().for_each(|(_, lv)| d.push(*lv));
    if d.len() < 36 {
        d.resize(36, 0);
    }
    d
}

/// Dual job window open (0x22CE), 87-byte base.
pub fn dualjob_window_open(can_change: bool, levels: &[u8; 12], current: u16, skills: &[u16]) -> Vec<u8> {
    let skills = &skills[..skills.len().min(255)];
    let mut d = pkt(0x22CE, 87);
    d[2] = u8::from(can_change);
    d[3] = 0x0C;
    put(&mut d, 4, &DUAL_SERIALS);
    d[28] = 0x0C;
    put(&mut d, 29, levels);
    put(&mut d, 41, &current.to_be_bytes());
    d[43] = skills.len() as u8;
    for (i, s) in skills.iter().enumerate() {
        put(&mut d, 44 + 2 * i, &s.to_be_bytes());
    }
    d
}

// ---- Enshu, ODWar, DefWar ----

/// One faction block of the Enshu status packet.
#[derive(Debug, Clone, Copy, Default)]
pub struct EnshuBlock {
    pub faction: u8,
    pub score: u32,
    pub members: u16,
}

/// Enshu status (0x22F6), 36 bytes.
pub fn enshu_status(phase: u8, my_faction: u8, remaining: u32, blocks: Option<&[EnshuBlock; 4]>) -> Vec<u8> {
    let mut d = pkt(0x22F6, 36);
    d[2] = phase;
    d[3] = my_faction;
    put(&mut d, 4, &remaining.to_be_bytes());
    for (i, b) in blocks.into_iter().flatten().enumerate() {
        let o = 8 + 7 * i;
        d[o] = b.faction;
        put(&mut d, o + 1, &b.score.to_be_bytes());
        put(&mut d, o + 5, &b.members.to_be_bytes());
    }
    d
}

/// ODWar result (0x1B85), 16 bytes.
pub fn odwar_result(win: bool, exp: u32, jexp: u32, cp: u32) -> Vec<u8> {
    let mut d = pkt(0x1B85, 16);
    d[2] = 1;
    d[3] = u8::from(win);
    put(&mut d, 4, &exp.to_be_bytes());
    put(&mut d, 8, &jexp.to_be_bytes());
    put(&mut d, 12, &cp.to_be_bytes());
    d
}

/// DefWar info (0x1BD0): 16 zero bytes when empty, else `11 + 20n` column-wise.
pub fn defwar_info(list: &[lumeris_db::event::DefWar]) -> Vec<u8> {
    let list = &list[..list.len().min(255)];
    let n = list.len();
    if n == 0 {
        return pkt(0x1BD0, 16);
    }
    let mut d = pkt(0x1BD0, 11 + 20 * n);
    let c = n as u8;
    for at in [2, 3 + n, 4 + 5 * n, 5 + 6 * n, 6 + 7 * n, 7 + 8 * n, 8 + 12 * n, 9 + 16 * n] {
        d[at] = c;
    }
    for (i, w) in list.iter().enumerate() {
        d[3 + i] = w.number;
        put(&mut d, 4 + n + 4 * i, &w.id.to_be_bytes());
        d[5 + 5 * n + i] = w.result1;
        d[6 + 6 * n + i] = w.result2;
        d[7 + 7 * n + i] = w.unknown1;
        put(&mut d, 8 + 8 * n + 4 * i, &w.unknown2.to_be_bytes());
        put(&mut d, 9 + 12 * n + 4 * i, &w.unknown3.to_be_bytes());
        put(&mut d, 10 + 16 * n + 4 * i, &w.unknown4.to_be_bytes());
    }
    d
}

/// DefWar set (0x1BD1), 14 bytes.
pub fn defwar_set(map_id: u32, w: &lumeris_db::event::DefWar) -> Vec<u8> {
    let mut d = pkt(0x1BD1, 14);
    d[2] = w.number;
    put(&mut d, 3, &w.id.to_be_bytes());
    d[7] = w.result1;
    d[8] = w.result2;
    d[9] = w.unknown1;
    put(&mut d, 10, &map_id.to_be_bytes());
    d
}

/// DefWar state (0x1BCA). intentional: the rate is written as a u32, so the packet grows to 10 bytes; the client
/// expects that length.
pub fn defwar_state(map_id: u32, rate: u8) -> Vec<u8> {
    let mut d = pkt(0x1BCA, 6);
    put(&mut d, 2, &map_id.to_be_bytes());
    put(&mut d, 6, &u32::from(rate).to_be_bytes());
    d
}

/// DefWar states (0x1BCB): 6-byte base, `6 + 6n` with entries.
pub fn defwar_states(list: &[(u32, u8)]) -> Vec<u8> {
    let list = &list[..list.len().min(255)];
    let n = list.len();
    let mut d = pkt(0x1BCB, 6 + 6 * n);
    d[2] = 1;
    if n == 0 {
        return d;
    }
    let c = n as u8;
    d[3] = c;
    d[4 + 4 * n] = c;
    d[5 + 5 * n] = c;
    for (i, (map, rate)) in list.iter().enumerate() {
        put(&mut d, 4 + 4 * i, &map.to_be_bytes());
        d[5 + 4 * n + i] = *rate;
        d[6 + 5 * n + i] = 1;
    }
    d
}

/// DefWar result (0x1BC6), 17 bytes.
pub fn defwar_result(r1: u8, r2: u8, exp: i32, jexp: i32, cp: i32, unknown: u8) -> Vec<u8> {
    let mut d = pkt(0x1BC6, 17);
    d[2] = r1;
    d[3] = r2;
    put(&mut d, 4, &exp.to_be_bytes());
    put(&mut d, 8, &jexp.to_be_bytes());
    put(&mut d, 12, &cp.to_be_bytes());
    d[16] = unknown;
    d
}

/// Set event area (0x0C80), 27 bytes (sent when an ODWar ends).
pub fn npc_set_event_area(event: u32, sx: u32, sy: u32, ex: u32, ey: u32, effect: u32) -> Vec<u8> {
    let mut d = pkt(0x0C80, 27);
    for (i, v) in [event, sx, sy, ex, ey, effect].iter().enumerate() {
        put(&mut d, 2 + 4 * i, &v.to_be_bytes());
    }
    d
}

/// Show NPC (0x05DF), 6 bytes: the NPC id at 2.
pub fn npc_show(npc: u32) -> Vec<u8> {
    let mut d = pkt(0x05DF, 6);
    put(&mut d, 2, &npc.to_be_bytes());
    d
}

// ---- Daily dungeon ----

/// Daily dungeon info (0x1F77): 10-byte base, grown past 3 ids.
pub fn daily_dungeon_info(remain_sec: u32, ids: &[u8]) -> Vec<u8> {
    let ids = &ids[..ids.len().min(255)];
    let mut d = pkt(0x1F77, 10);
    put(&mut d, 2, &remain_sec.to_be_bytes());
    d[6] = ids.len() as u8;
    put(&mut d, 7, ids);
    d
}
