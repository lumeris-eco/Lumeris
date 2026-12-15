//! PC packets: status, level, exp, job, mode, map change, titles, stamps, FF info and more. Builders are pure
//! functions on `lumeris_lib::Packet`; the big actor layouts are in `info.rs`.

pub mod info;

use lumeris_db::actor::{PlayerMode, Stamp, StampGenre};
use lumeris_lib::Packet;

fn pk(id: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(id);
    p
}

/// Stats break (0x025D) with all six stats flagged.
pub fn stats_break() -> Vec<u8> {
    let mut p = pk(0x025D, 3);
    p.put_u8_at(0x3F, 2);
    p.data
}

/// Gold update (0x09EC).
pub fn gold_update(gold: u64) -> Vec<u8> {
    let mut p = pk(0x09EC, 10);
    p.put_u64_at(gold, 2);
    p.data
}

fn hpmpsp_layout(id: u16, actor: u32, v: [u32; 4]) -> Vec<u8> {
    let mut p = pk(id, 35);
    p.put_u32_at(actor, 2);
    p.put_u8_at(3, 6);
    p.put_u32_at(v[0], 11);
    p.put_u32_at(v[1], 19);
    p.put_u32_at(v[2], 27);
    p.put_u32_at(v[3], 31);
    p.data
}

/// Max hp/mp/sp/ep (0x0221).
pub fn max_hpmpsp(actor: u32, v: [u32; 4]) -> Vec<u8> {
    hpmpsp_layout(0x0221, actor, v)
}

/// Current hp/mp/sp/ep (0x021C).
pub fn hpmpsp(actor: u32, v: [u32; 4]) -> Vec<u8> {
    hpmpsp_layout(0x021C, actor, v)
}

/// Player status (0x0212). Arrays in str, dex, int, vit, agi, mag order.
pub fn player_status(base: [u16; 6], revide: [i16; 6], bonus: [u16; 6]) -> Vec<u8> {
    let mut p = pk(0x0212, 53);
    p.put_u8_at(8, 2);
    p.put_u8_at(8, 19);
    p.put_u8_at(8, 36);
    for i in 0..6 {
        p.put_u16_at(base[i], 3 + 2 * i);
        p.put_i16_at(revide[i], 20 + 2 * i);
        p.put_u16_at(bonus[i], 37 + 2 * i);
    }
    p.data
}

/// The common field block of `status_extend` and `stats_pre_calc`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExtStats {
    pub speed: u16,
    /// min, max of atk1, atk2, atk3
    pub atk_min: [u16; 3],
    pub atk_max: [u16; 3],
    pub matk_min: u16,
    pub matk_max: u16,
    pub def: u16,
    pub def_add: u16,
    pub mdef: u16,
    pub mdef_add: u16,
    pub hit_melee: u16,
    pub hit_ranged: u16,
    pub avoid_melee: u16,
    pub avoid_ranged: u16,
    pub aspd: i16,
    pub cspd: i16,
}

fn put_ext(p: &mut Packet, s: &ExtStats) {
    p.put_u8_at(0x13, 2);
    p.put_u16_at(s.speed, 3);
    for i in 0..3 {
        p.put_u16_at(s.atk_min[i], 5 + 2 * i);
        p.put_u16_at(s.atk_max[i], 11 + 2 * i);
    }
    for (i, v) in [
        s.matk_min,
        s.matk_max,
        s.def,
        s.def_add,
        s.mdef,
        s.mdef_add,
        s.hit_melee,
        s.hit_ranged,
        s.avoid_melee,
        s.avoid_ranged,
    ]
    .into_iter()
    .enumerate()
    {
        p.put_u16_at(v, 17 + 2 * i);
    }
    p.put_i16_at(s.aspd, 37);
    p.put_i16_at(s.cspd, 39);
}

/// Player status extend (0x0217).
pub fn status_extend(s: &ExtStats) -> Vec<u8> {
    let mut p = pk(0x0217, 41);
    put_ext(&mut p, s);
    p.data
}

/// Player status preview (0x0259). intentional: `hp/mp/sp` are u16 values sent in u32 fields.
pub fn stats_pre_calc(s: &ExtStats, hp: u16, mp: u16, sp: u16, capacity: u16, payload: u16) -> Vec<u8> {
    let mut p = pk(0x0259, 62);
    put_ext(&mut p, s);
    p.put_u8_at(3, 41);
    p.put_u32_at(u32::from(hp), 42);
    p.put_u32_at(u32::from(mp), 46);
    p.put_u32_at(u32::from(sp), 50);
    p.put_u16_at(capacity, 56);
    p.put_u16_at(payload, 60);
    p.data
}

/// Player capacity (0x0230).
pub fn capacity(volume: u32, payload: u32, max_volume: u32, max_payload: u32) -> Vec<u8> {
    let mut p = pk(0x0230, 18);
    p.put_u32_at(volume, 2);
    p.put_u32_at(payload, 6);
    p.put_u32_at(max_volume, 10);
    p.put_u32_at(max_payload, 14);
    p.data
}

/// Player job (0x0244). `joint` is the job value (written minus 1000), `dual` 0 = none.
pub fn player_job(job: u32, joint: Option<u32>, dual: u16) -> Vec<u8> {
    let mut p = pk(0x0244, 12);
    p.put_u32_at(job, 2);
    if let Some(j) = joint {
        p.put_u32_at(j.wrapping_sub(1000), 6);
    }
    p.put_u16_at(dual, 10);
    p.data
}

/// Fields of the player level packet.
#[derive(Debug, Clone, Copy, Default)]
pub struct LevelInfo {
    pub level: u8,
    pub job_levels: [u8; 4],
    pub dual: Option<u8>,
    pub stats_point: u16,
    pub skill_points: [u16; 4],
}

/// Player level (0x023A).
pub fn player_level(l: &LevelInfo) -> Vec<u8> {
    let mut p = pk(0x023A, 19);
    p.put_u8_at(l.level, 2);
    for (i, v) in l.job_levels.into_iter().enumerate() {
        p.put_u8_at(v, 3 + i);
    }
    if let Some(d) = l.dual {
        p.put_u8_at(1, 7);
        p.put_u8_at(d, 8);
    }
    p.put_u16_at(l.stats_point, 9);
    for (i, v) in l.skill_points.into_iter().enumerate() {
        p.put_u16_at(v, 11 + 2 * i);
    }
    p.data
}

/// Player exp (0x0235): exp and job exp percent, then WRP; the e-coin and raw exp fields stay 0.
pub fn player_exp(exp_pct: u32, jexp_pct: u32, wrp: i32) -> Vec<u8> {
    let mut p = pk(0x0235, 26);
    p.put_u32_at(exp_pct, 2);
    p.put_u32_at(jexp_pct, 6);
    p.put_u8_at(1, 10);
    p.put_i32_at(wrp, 11);
    p.data
}

/// Player extra stat points (0x0695).
pub fn expoint(ex_stat_point: u16, stats_point: u16, ex_skill_point: u8) -> Vec<u8> {
    let mut p = pk(0x0695, 13);
    p.put_u16_at(ex_stat_point, 2);
    p.put_u16_at(stats_point, 4);
    p.put_u8_at(ex_skill_point, 6);
    p.data
}

/// Player elements (0x0223), element order Neutral..Dark; values truncated to i16.
pub fn elements(attack: [i32; 7], defence: [i32; 7]) -> Vec<u8> {
    let mut p = pk(0x0223, 32);
    p.put_u8_at(7, 2);
    p.put_u8_at(7, 17);
    for i in 0..7 {
        p.put_i16_at(attack[i] as i16, 3 + 2 * i);
        p.put_i16_at(defence[i] as i16, 18 + 2 * i);
    }
    p.data
}

/// WRP ranking (0x0236).
pub fn wrp_ranking(actor: u32, ranking: u32) -> Vec<u8> {
    let mut p = pk(0x0236, 10);
    p.put_u32_at(actor, 2);
    p.put_u32_at(ranking, 6);
    p.data
}

/// Item equip (0x09E8) as sent for a range update (slot 0xFFFFFFFF, container NONE, result 1).
pub fn item_equip_range(range: u32) -> Vec<u8> {
    let mut p = pk(0x09E8, 12);
    p.put_u32_at(0xFFFF_FFFF, 2);
    p.put_u8_at(0xFF, 6);
    p.put_u8_at(1, 7);
    p.put_u32_at(range, 8);
    p.data
}

/// Player size (0x020F).
pub fn player_size(actor: u32, size: u32) -> Vec<u8> {
    let mut p = pk(0x020F, 14);
    p.put_u32_at(actor, 2);
    p.put_u32_at(size, 6);
    p.data
}

/// Actor speed (0x1239).
pub fn actor_speed(actor: u32, speed: u16) -> Vec<u8> {
    let mut p = pk(0x1239, 8);
    p.put_u32_at(actor, 2);
    p.put_u16_at(speed, 6);
    p.data
}

/// The mode wire values `(mode1, mode2, (emblem, metamo))` of each player mode.
pub fn mode_wire(m: PlayerMode) -> (i32, i32, Option<(u8, u8)>) {
    use PlayerMode as M;
    match m {
        M::Normal => (2, 0, None),
        M::ColiseumMode => (0x42, 1, None),
        M::KnightWar => (0x22, 2, None),
        M::Wrp => (0x102, 4, None),
        M::KnightEast => (0x22, 2, Some((1, 0))),
        M::KnightWest => (0x22, 2, Some((2, 0))),
        M::KnightSouth => (0x22, 2, Some((4, 0))),
        M::KnightNorth => (0x22, 2, Some((8, 0))),
        M::KnightFlower => (0x22, 2, Some((0, 1))),
        M::KnightRock => (0x22, 2, Some((0, 2))),
    }
}

/// Actor mode (0x0FA7).
pub fn actor_mode(actor: u32, m: PlayerMode) -> Vec<u8> {
    let (m1, m2, _) = mode_wire(m);
    let mut p = pk(0x0FA7, 14);
    p.put_u32_at(actor, 2);
    p.put_i32_at(m1, 6);
    p.put_i32_at(m2, 10);
    p.data
}

/// Change map (0x11FD). `dungeon` = the dungeon map's (dir, x, y), else the 4/0xFF/0xFF presets.
pub fn change_map(map: u32, x: u8, y: u8, dir: u8, dungeon: Option<(u8, u8, u8)>, fg_take_off: bool) -> Vec<u8> {
    let mut p = pk(0x11FD, 17);
    p.put_u32_at(map, 2);
    p.put_u8_at(x, 6);
    p.put_u8_at(y, 7);
    p.put_u8_at(dir, 8);
    let (dd, dx, dy) = dungeon.unwrap_or((4, 0xFF, 0xFF));
    p.put_u8_at(dd, 9);
    p.put_u8_at(dx, 10);
    p.put_u8_at(dy, 11);
    if fg_take_off {
        p.put_u8_at(1, 16);
    }
    p.data
}

/// Go to flying garden (0x1BE4).
pub fn goto_fg(map: u32, x: u8, y: u8, dir: u8, equips: [u32; 8]) -> Vec<u8> {
    let mut p = pk(0x1BE4, 57);
    p.put_u32_at(map, 2);
    p.put_u8_at(x, 6);
    p.put_u8_at(y, 7);
    p.put_u8_at(dir, 8);
    p.put_u8_at(9, 9);
    for (i, e) in equips.into_iter().enumerate() {
        p.put_u32_at(e, 10 + 4 * i);
    }
    p.put_u8_at(9, 46);
    p.put_u8_at(1, 56);
    p.data
}

/// FF enter (0x2008).
pub fn ff_enter(map: u32, x: u8, y: u8, dir: u8, ring: u32) -> Vec<u8> {
    let mut p = pk(0x2008, 37);
    p.put_u32_at(map, 2);
    p.put_u8_at(x, 6);
    p.put_u8_at(y, 7);
    p.put_u8_at(dir, 8);
    p.put_u32_at(ring, 9);
    p.put_u8_at(3, 13);
    p.put_u32_at(30_250_000, 14);
    p.data
}

/// Chat expression (0x1D0C).
pub fn chat_expression(actor: u32, motion: u8, looped: u8) -> Vec<u8> {
    let mut p = pk(0x1D0C, 9);
    p.put_u32_at(actor, 2);
    p.put_u8_at(motion, 6);
    p.put_u8_at(looped, 7);
    p.data
}

/// Actor change paper (0x23AE).
pub fn change_paper(actor: u32, paper: u16) -> Vec<u8> {
    let mut p = pk(0x23AE, 8);
    p.put_u32_at(actor, 2);
    p.put_u16_at(paper, 6);
    p.data
}

/// Login finished (0x1B67). intentional: the actor id field stays 0.
pub fn login_finished() -> Vec<u8> {
    pk(0x1B67, 7).data
}

/// Fixed `12 2A 00`, sent after a map change.
pub fn map_change_done() -> Vec<u8> {
    pk(0x122A, 3).data
}

/// Fixed face view reply `1C F3 00`.
pub fn face_view() -> Vec<u8> {
    pk(0x1CF3, 3).data
}

/// Rebirth reward window open (0x1EDD), open flag 0x0A.
pub fn rebirth_reward() -> Vec<u8> {
    let mut p = pk(0x1EDD, 14);
    p.put_u8_at(0x0A, 3);
    p.data
}

/// Mirror window open (0x02B3) with five empty lists.
pub fn mirror() -> Vec<u8> {
    let mut p = pk(0x02B3, 100);
    p.offset = 2;
    for _ in 0..3 {
        p.put_u8(20);
        for _ in 0..20 {
            p.put_u16(0xFFFF);
        }
    }
    p.put_u8(20);
    for _ in 0..20 {
        p.put_u32(0);
    }
    p.put_u8(20);
    for _ in 0..20 {
        p.put_u8(0xFF);
    }
    p.data
}

/// Change BGM (0x05EC).
pub fn change_bgm(sound: u32, looped: u8, volume: u32) -> Vec<u8> {
    let mut p = pk(0x05EC, 12);
    p.put_u32_at(sound, 2);
    p.put_u8_at(looped, 6);
    p.put_u32_at(volume, 8);
    p.data
}

/// FG weather change (0x13BC).
pub fn fg_weather(weather: u8) -> Vec<u8> {
    let mut p = pk(0x13BC, 3);
    p.put_u8_at(weather, 2);
    p.data
}

/// FG sky change (0x13BD).
pub fn fg_sky(sky: u8) -> Vec<u8> {
    let mut p = pk(0x13BD, 3);
    p.put_u8_at(sky, 2);
    p.data
}

pub const THEATER_MESSAGE: u32 = 0x0A;
pub const THEATER_MOVIE_ADDRESS: u32 = 0x14;

/// Theater info (0x1A90): type, then a length-prefixed string with NUL.
pub fn theater_info(kind: u32, text: &str) -> Vec<u8> {
    let mut p = pk(0x1A90, 7);
    p.put_u32_at(kind, 2);
    p.put_string_at(text, 6);
    p.data
}

/// Stamp info (0x1BBC). intentional: page 0 sends genres 0-9 and page 1 genres 11-20, so genre 10 is never sent.
pub fn stamp_info(page: i32, stamp: &Stamp) -> Vec<u8> {
    let mut p = pk(0x1BBC, 29);
    p.put_i32_at(page, 2);
    p.put_u8_at(0x0B, 6);
    let genres = match page {
        0 => 0..10,
        1 => 11..21,
        _ => 0..0,
    };
    for g in genres {
        let v = StampGenre::from_u8(g).map_or(0, |g| stamp[g].value);
        p.put_i16(v as i16);
    }
    p.data
}

/// Stamp use (0x1BC1): page u32, genre u8, slot byte. intentional: the slot byte is always 0, whatever slot was
/// stamped.
pub fn stamp_use(genre: StampGenre) -> Vec<u8> {
    let mut p = pk(0x1BC1, 8);
    p.put_u32_at(u32::from(genre.page()), 2);
    p.put_u8_at(genre as u8, 6);
    p.data
}

/// Show daily stamp (0x1F72).
pub fn show_daily_stamp(kind: u8) -> Vec<u8> {
    let mut p = pk(0x1F72, 3);
    p.put_u8_at(kind, 2);
    p.data
}

/// NPC daily stamp (0x1F75).
pub fn npc_daily_stamp(count: u8, kind: u8) -> Vec<u8> {
    let mut p = pk(0x1F75, 9);
    p.put_u8_at(count, 7);
    p.put_u8_at(kind, 8);
    p.data
}

/// Player title (0x2419): subject, conjunction, predicate, combat.
pub fn player_title(result: u8, ids: [u32; 4]) -> Vec<u8> {
    let mut p = pk(0x2419, 20);
    p.put_u8_at(result, 2);
    p.put_u8_at(4, 3);
    for (i, v) in ids.into_iter().enumerate() {
        p.put_u32_at(v, 4 + 4 * i);
    }
    p.data
}

/// Title list (0x2549): 214 bytes, then four `count + u64s` lists appended.
pub fn title_list(lists: [&[u64]; 4]) -> Vec<u8> {
    let mut p = pk(0x2549, 214);
    for l in lists {
        let at = p.data.len();
        p.put_u8_at(l.len() as u8, at);
        for (i, v) in l.iter().enumerate() {
            p.put_u64_at(*v, at + 1 + 8 * i);
        }
    }
    p.data
}

/// Title requirement (0x241C).
pub fn title_req(tid: u32, prerequisites: &[u64]) -> Vec<u8> {
    let mut p = pk(0x241C, 7 + 8 * prerequisites.len());
    p.put_u32_at(tid, 2);
    p.put_u8_at(prerequisites.len() as u8, 6);
    for (i, v) in prerequisites.iter().enumerate() {
        p.put_u64_at(*v, 7 + 8 * i);
    }
    p.data
}

/// Ano button appear (0x23A0).
pub fn ano_button(kind: u8) -> Vec<u8> {
    let mut p = pk(0x23A0, 5);
    p.put_u8_at(kind, 2);
    p.data
}

/// Ano paper equip result (0x23AB) / take-off result (0x23AD).
pub fn ano_paper_result(take_off: bool, paper: u16) -> Vec<u8> {
    let mut p = pk(if take_off { 0x23AD } else { 0x23AB }, 5);
    p.put_u16_at(paper, 3);
    p.data
}

/// Ano paper compound result (0x23A9).
pub fn ano_compound_result(paper: u8, lv: u8) -> Vec<u8> {
    let mut p = pk(0x23A9, 6);
    p.put_u8_at(paper, 4);
    p.put_u8_at(lv, 5);
    p.data
}

/// Ano paper use result (0x23A7).
pub fn ano_use_result(paper: u8, value: u64) -> Vec<u8> {
    let mut p = pk(0x23A7, 13);
    p.put_u8_at(paper, 4);
    p.put_u64_at(value, 5);
    p.data
}

/// One paper row of the Ano info box.
#[derive(Debug, Clone, Copy, Default)]
pub struct InfoboxPaper {
    pub id: u16,
    pub value: u64,
    pub lv: u8,
}

/// Ano info box (0x23A5): only index, current paper and paper rows are set; `cexp` is always 0.
pub fn ano_show_infobox(index: u8, using: InfoboxPaper, papers: &[InfoboxPaper]) -> Vec<u8> {
    let mut p = pk(0x23A5, 436);
    p.put_u8_at(1, 4);
    p.put_u8_at(1, 5);
    for at in [14, 29, 86, 94, 151, 208, 265, 322, 379] {
        p.put_u8_at(7, at);
    }
    p.put_u8_at(index, 3);
    p.put_u64_at(0, 6);
    p.put_u16_at(using.id, 15);
    for (i, x) in papers.iter().enumerate() {
        p.put_u16_at(x.id, 17 + 2 * i);
    }
    p.put_u64_at(using.value, 30);
    for (i, x) in papers.iter().enumerate() {
        p.put_u64_at(x.value, 38 + 8 * i);
    }
    p.put_u8_at(using.lv, 87);
    for (i, x) in papers.iter().enumerate() {
        p.put_u8_at(x.lv, 88 + i);
    }
    p.data
}

/// Public chat (0x03E9) with actor 0: a system announce.
pub fn chat_public_announce(text: &str) -> Vec<u8> {
    let mut p = pk(0x03E9, 7);
    p.put_u32_at(0, 2);
    p.put_string_at(text, 6);
    p.data
}

fn u8_packet(id: u16, v: u8) -> Vec<u8> {
    let mut p = pk(id, 3);
    p.put_u8_at(v, 2);
    p.data
}

fn u32_packet(id: u16, v: u32) -> Vec<u8> {
    let mut p = pk(id, 6);
    p.put_u32_at(v, 2);
    p.data
}

fn level_packet(id: u16, level: u32, value: u32) -> Vec<u8> {
    let mut p = pk(id, 10);
    p.put_u32_at(level, 2);
    p.put_u32_at(value, 6);
    p.data
}

/// The ring's FF state sent by `ring_ff`.
#[derive(Debug, Clone, Default)]
pub struct FfInfo {
    pub ob_mode: u8,
    pub health_mode: u8,
    pub is_lock: bool,
    pub name: String,
    pub material_point: u32,
    pub expand_point: u32,
    pub material_consume: u32,
    /// (level, exp) of FF, F, SU, BP, DEM
    pub levels: [(u32, u32); 5],
}

/// Exp message type for a Tamaire gain.
pub const EXP_MESSAGE_TAMAIRE: u8 = 3;

/// Exp message (0x0238, 27 bytes).
pub fn exp_message(exp: i64, jexp: i64, pexp: i64, ty: u8) -> Vec<u8> {
    let mut p = pk(0x0238, 27);
    p.put_u64_at(exp as u64, 2);
    p.put_u64_at(jexp as u64, 10);
    p.put_u64_at(pexp as u64, 18);
    p.put_u8_at(ty, 26);
    p.data
}

/// FF expand point (0x201E).
pub fn ff_expand_point(value: u32) -> Vec<u8> {
    let mut p = pk(0x201E, 10);
    p.put_u32_at(value, 6);
    p.data
}

/// The 13 FF info packets, in send order. `next_fee` = unix seconds of the local clock.
pub fn ring_ff(ff: &FfInfo, next_fee: u32) -> Vec<Vec<u8>> {
    let name = lumeris_lib::text::encode_max(&ff.name, 255);
    let mut self_name = pk(0x201B, 3 + name.len());
    self_name.put_u8_at(name.len() as u8, 2);
    self_name.put_bytes_at(&name, 3);
    let mut v = vec![
        u8_packet(0x2017, ff.ob_mode),
        u8_packet(0x2018, ff.health_mode),
        u8_packet(0x201A, u8::from(ff.is_lock)),
        self_name.data,
        u32_packet(0x201C, ff.material_point),
        ff_expand_point(ff.expand_point),
        u32_packet(0x201D, ff.material_consume),
    ];
    for (id, (lv, x)) in [0x2019, 0x201F, 0x2020, 0x2021, 0x2022].into_iter().zip(ff.levels) {
        v.push(level_packet(id, lv, x));
    }
    v.push(u32_packet(0x2023, next_fee));
    v
}

/// FF get-expansion result (0x2097).
pub fn get_expansion_result(v: u8) -> Vec<u8> {
    u8_packet(0x2097, v)
}

/// FF expansion window (0x20AF).
pub fn expansion_window(result: i32, category: u32, level: u32, capacity: u32, cost: u32) -> Vec<u8> {
    let mut p = pk(0x20AF, 22);
    p.put_i32_at(result, 2);
    p.put_u32_at(category, 6);
    p.put_u32_at(level, 10);
    p.put_u32_at(capacity, 14);
    p.put_u32_at(cost, 18);
    p.data
}

/// FF set-expansion result (category 1: 0x20A9, category 2: 0x20B3).
pub fn set_expansion_result(category: u32, result: i32) -> Vec<u8> {
    let mut p = pk(if category == 2 { 0x20B3 } else { 0x20A9 }, 6);
    p.put_i32_at(result, 2);
    p.data
}

/// Recycle activity window (0x226B).
pub fn recycle_window(percent: u16, pcount: u32) -> Vec<u8> {
    let mut p = pk(0x226B, 8);
    p.put_u16_at(percent, 2);
    p.put_u32_at(pcount, 4);
    p.data
}

/// Faction power window (0x1B81, "Military Gauge"). Arrays are a count byte then big-endian values.
pub struct FactionPower {
    /// Season power of East, West, South, North; their sum must not be 0 (the client divides by it).
    pub power: [u32; 4],
    pub points: u32,
    pub points_max: u32,
    /// The PC's faction, 1-based (0 = none: the army sections stay hidden).
    pub faction: u8,
    /// Army bonus and exercises bonus bits: next-period panel, then the panel in effect.
    pub army_next: u32,
    pub drill_next: u32,
    pub army_now: u32,
    pub drill_now: u32,
    /// World index (`% 5`); 0 hides the world-bonus section.
    pub world: u32,
    /// "Faction of the Week", 1-based (`% 5`).
    pub best: u32,
}

pub fn faction_power(f: &FactionPower) -> Vec<u8> {
    let mut v = 0x1B81u16.to_be_bytes().to_vec();
    v.push(4);
    f.power.iter().for_each(|x| v.extend(x.to_be_bytes()));
    v.extend(f.points.to_be_bytes());
    v.extend(f.points_max.to_be_bytes());
    v.push(f.faction);
    for x in [f.army_next, f.drill_next, f.army_now, f.drill_now, f.world, f.best] {
        v.extend(x.to_be_bytes());
    }
    // world bonus values (x0.01 %), two columns of two: none on a single world
    v.extend([2, 0, 0, 0, 0, 2, 0, 0, 0, 0]);
    v
}

/// Recycle delivery window (0x2274).
pub fn recycle_delivery_window(a: u16, b: u32, c: u16, d: u16) -> Vec<u8> {
    let mut p = pk(0x2274, 12);
    p.put_u16_at(a, 2);
    p.put_u32_at(b, 4);
    p.put_u16_at(c, 8);
    p.put_u16_at(d, 10);
    p.data
}

/// Recycle delivery result (0x2277).
pub fn recycle_delivery_result(status: u8, gauge: u16, pcount: u32) -> Vec<u8> {
    let mut p = pk(0x2277, 9);
    p.put_u8_at(status, 2);
    p.put_u16_at(gauge, 3);
    p.put_u32_at(pcount, 5);
    p.data
}

/// Recycle world log (0x2278).
pub fn recycle_worldlog(contribution: u64) -> Vec<u8> {
    let mut p = pk(0x2278, 10);
    p.put_u64_at(contribution, 2);
    p.data
}

/// NPC play sound (0x05F2), as sent by the daily stamp.
pub fn npc_play_sound(sound: u32, looped: u8, volume: u32, balance: u8) -> Vec<u8> {
    let mut p = pk(0x05F2, 13);
    p.put_u32_at(sound, 2);
    p.put_u8_at(looped, 6);
    p.put_u32_at(volume, 8);
    p.put_u8_at(balance, 12);
    p.data
}

/// Chat expression unlock (0x1D06).
pub fn expression_unlock(mask: u32) -> Vec<u8> {
    let mut p = pk(0x1D06, 15);
    p.put_u8_at(3, 2);
    p.put_u32_at(mask, 3);
    p.data
}

/// Extra emotion unlock (0x1CE8), five lists.
pub fn exemotion_unlock(lists: [u32; 5]) -> Vec<u8> {
    let mut p = pk(0x1CE8, 67);
    p.put_u8_at(0x10, 2);
    for (i, v) in lists.into_iter().enumerate() {
        p.put_u32_at(v, 3 + 4 * i);
    }
    p.data
}

/// Elekitel Lab card window (0x060A): `u32 1@2` (0 closes), `u32 points@6`, `u32 cap@10`, class name string @14.
/// The client draws CLASS from the string, NAME from its own character, then `POINT: points` and `/ cap`.
pub fn lab_card(points: u32, cap: u32, class: &str) -> Vec<u8> {
    let mut p = pk(0x060A, 14);
    p.put_u32_at(1, 2);
    p.put_u32_at(points, 6);
    p.put_u32_at(cap, 10);
    p.put_string_at(class, 14);
    p.data
}
