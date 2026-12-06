//! Combat packets: attack and skill results, skill lists, fishing book. Builders are pure functions on
//! `lumeris_lib::Packet` that write fields in a fixed order; where field ranges overlap, the later write wins and that
//! is the byte layout sent. Parsers return `Err(Short)` on any truncated packet.

use lumeris_lib::Packet;

use crate::HErr;

fn pk(id: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(id);
    p
}

/// The per-target lists of a skill or item result as the builders read them; `c` is the target count as a u8.
#[derive(Debug, Clone, Copy)]
pub struct Lists<'a> {
    pub ids: &'a [u32],
    pub hp: &'a [i32],
    pub mp: &'a [i32],
    pub sp: &'a [i32],
    pub flag: &'a [u32],
}

impl Lists<'_> {
    /// The target count as a u8 (wraps past 255): both the count byte and the loop length.
    pub fn c(&self) -> usize {
        usize::from(self.ids.len() as u8)
    }

    /// Every list must have at least `c` entries; with a short list the caller sends nothing.
    pub fn complete(&self) -> bool {
        let c = self.c();
        self.hp.len() >= c && self.mp.len() >= c && self.sp.len() >= c && self.flag.len() >= c
    }
}

/// Attack result (0x0FA1, 47 bytes) of a normal attack. Uses index 0 of each list.
#[allow(clippy::too_many_arguments)]
pub fn attack_result(actor: u32, target: u32, attack_type: u8, hp: i32, mp: i32, sp: i32, flag: u32, delay: u32) -> Vec<u8> {
    let mut p = pk(0x0FA1, 47);
    p.put_u32_at(actor, 2);
    p.put_u32_at(flag, 35);
    p.put_u8_at(attack_type, 10);
    p.put_u32_at(delay, 39);
    p.put_u32_at(delay, 43);
    p.put_i32_at(hp, 11);
    p.put_i32_at(hp, 15);
    p.put_i32_at(mp, 19);
    p.put_i32_at(mp, 23);
    p.put_i32_at(sp, 27);
    p.put_i32_at(sp, 31);
    p.put_u32_at(target, 6);
    p.data
}

/// Combo attack result (0x0FA2, 26 + 33c). `skill` = (id, level) when the attack comes from a skill.
pub fn attack_combo(actor: u32, l: Lists, attack_type: u8, delay: u32, skill: Option<(u32, u8)>) -> Vec<u8> {
    let c = l.c();
    let mut p = pk(0x0FA2, 26 + 33 * c);
    let cb = c as u8;
    p.put_u32_at(actor, 2);
    p.put_u8_at(cb, 6);
    for i in 0..c {
        p.put_u32_at(l.ids[i], 7 + 4 * i);
    }
    p.put_u8_at(cb, 11 + 28 * c);
    for i in 0..c {
        p.put_u32_at(l.flag[i], 12 + 28 * c + 4 * i);
    }
    p.put_u8_at(attack_type, 7 + 4 * c);
    p.put_u32_at(delay, 13 + 33 * c);
    p.put_u32_at(delay, 17 + 33 * c);
    p.put_u8_at(cb, 8 + 4 * c);
    for i in 0..c {
        p.put_i32_at(l.hp[i], 9 + 4 * c + 4 * i);
        p.put_i32_at(l.hp[i], 9 + 8 * c + 4 * i);
    }
    p.put_u8_at(cb, 9 + 12 * c);
    for i in 0..c {
        p.put_i32_at(l.mp[i], 10 + 12 * c + 4 * i);
        p.put_i32_at(l.mp[i], 10 + 16 * c + 4 * i);
    }
    p.put_u8_at(cb, 10 + 20 * c);
    for i in 0..c {
        p.put_i32_at(l.sp[i], 11 + 20 * c + 4 * i);
        p.put_i32_at(l.sp[i], 11 + 24 * c + 4 * i);
    }
    p.put_u8_at(cb, 12 + 32 * c);
    for i in 0..c {
        p.put_u8_at(0, 13 + 32 * c + i);
    }
    if let Some((id, lv)) = skill {
        p.put_u32_at(id, 21 + 33 * c);
        p.put_u8_at(lv, 25 + 33 * c);
    }
    p.data
}

/// Skill cast result (0x1389, 21 bytes).
#[allow(clippy::too_many_arguments)]
pub fn cast_result(skill_id: u16, result: u8, actor: u32, cast_time: u32, target: u32, x: u8, y: u8, lv: u8) -> Vec<u8> {
    let mut p = pk(0x1389, 21);
    p.put_u32_at(actor, 5);
    p.put_u8_at(result, 4);
    p.put_u32_at(target, 13);
    p.put_u16_at(skill_id, 2);
    p.put_u32_at(cast_time, 9);
    p.put_u8_at(lv, 19);
    p.put_u8_at(x, 17);
    p.put_u8_at(y, 18);
    p.data
}

/// Skill active (0x1392, 22 + 32c). HP goes out as i64 per target, and the mp and sp arrays overlap the counts
/// written after them; intentional: the later writes win and that layout is what goes out.
pub fn skill_active(skill: Option<(u16, u8)>, actor: u32, target: u32, l: Lists, x: u8, y: u8) -> Vec<u8> {
    let c = l.c();
    let cb = c as u8;
    let mut p = pk(0x1392, 22 + 32 * c);
    p.put_u8_at(1, 4);
    if let Some((id, _)) = skill {
        p.put_u16_at(id, 2);
    }
    p.put_u32_at(actor, 6);
    p.put_u32_at(target, 10);
    p.put_u8_at(cb, 14);
    for i in 0..c {
        p.put_u32_at(l.ids[i], 15 + 4 * i);
    }
    p.put_u8_at(x, 15 + 4 * c);
    p.put_u8_at(y, 16 + 4 * c);
    p.put_u8_at(cb, 17 + 4 * c);
    for i in 0..c {
        p.put_i64_at(i64::from(l.hp[i]), 18 + 4 * c + 8 * i);
    }
    p.put_u8_at(cb, 18 + 12 * c);
    for i in 0..c {
        p.put_i32_at(l.mp[i], 19 + 16 * c + 4 * i);
        p.put_i32_at(l.mp[i], 19 + 20 * c + 4 * i);
    }
    p.put_u8_at(cb, 19 + 20 * c);
    for i in 0..c {
        p.put_i32_at(l.sp[i], 20 + 24 * c + 4 * i);
        p.put_i32_at(l.sp[i], 20 + 28 * c + 4 * i);
    }
    p.put_u8_at(cb, 20 + 28 * c);
    for i in 0..c {
        p.put_u32_at(l.flag[i], 21 + 28 * c + 4 * i);
    }
    if let Some((_, lv)) = skill {
        p.put_u8_at(lv, 21 + 32 * c);
    }
    p.data
}

/// Skill active on the floor (0x138D, 17 + 33c). Write order: actor, target ids, flags, hp, mp, sp, skill id,
/// skill level, x, y.
pub fn skill_active_floor(skill: Option<(u16, u8)>, actor: u32, l: Lists, x: u8, y: u8) -> Vec<u8> {
    let c = l.c();
    let cb = c as u8;
    let mut p = pk(0x138D, 17 + 33 * c);
    p.put_u32_at(actor, 5 + c);
    p.put_u8_at(cb, 9 + c);
    for i in 0..c {
        p.put_u32_at(l.ids[i], 10 + c + 4 * i);
    }
    p.put_u8_at(cb, 15 + 29 * c);
    for i in 0..c {
        p.put_u32_at(l.flag[i], 16 + 29 * c + 4 * i);
    }
    p.put_u8_at(cb, 12 + 5 * c);
    for i in 0..c {
        p.put_i32_at(l.hp[i], 13 + 5 * c + 4 * i);
        p.put_i32_at(l.hp[i], 13 + 9 * c + 4 * i);
    }
    p.put_u8_at(cb, 13 + 13 * c);
    for i in 0..c {
        p.put_i32_at(l.mp[i], 14 + 13 * c + 4 * i);
        p.put_i32_at(l.mp[i], 14 + 17 * c + 4 * i);
    }
    p.put_u8_at(cb, 14 + 21 * c);
    for i in 0..c {
        p.put_i32_at(l.sp[i], 15 + 21 * c + 4 * i);
        p.put_i32_at(l.sp[i], 15 + 25 * c + 4 * i);
    }
    if let Some((id, lv)) = skill {
        p.put_u16_at(id, 2);
        p.put_u8_at(cb, 4);
        for i in 0..c {
            p.put_u8_at(0, 5 + i);
        }
        p.put_u8_at(lv, 16 + 33 * c);
    }
    p.put_u8_at(x, 10 + 5 * c);
    p.put_u8_at(y, 11 + 5 * c);
    p.data
}

/// Skill active on an actor (0x13B0, 11 + 20c, grown to 11 + 32c by the later writes). HP is written as u32 with a
/// 2-byte stride, so entries overlap; intentional, that layout is what goes out.
pub fn skill_active_actor(actor: u32, l: Lists) -> Vec<u8> {
    let c = l.c();
    let cb = c as u8;
    let mut p = pk(0x13B0, 11 + 20 * c);
    p.put_u32_at(actor, 2);
    p.put_u8_at(cb, 6);
    for i in 0..c {
        p.put_u32_at(l.ids[i], 7 + 4 * i);
    }
    p.put_u8_at(cb, 10 + 28 * c);
    for i in 0..c {
        p.put_u32_at(l.flag[i], 11 + 28 * c + 4 * i);
    }
    p.put_u8_at(cb, 7 + 4 * c);
    for i in 0..c {
        p.put_u32_at(l.hp[i] as u32, 8 + 4 * c + 2 * i);
        p.put_u32_at(l.hp[i] as u32, 8 + 8 * c + 2 * i);
    }
    p.put_u8_at(cb, 8 + 12 * c);
    for i in 0..c {
        p.put_i32_at(l.mp[i], 9 + 12 * c + 4 * i);
        p.put_i32_at(l.mp[i], 9 + 16 * c + 4 * i);
    }
    p.put_u8_at(cb, 9 + 20 * c);
    for i in 0..c {
        p.put_i32_at(l.sp[i], 10 + 20 * c + 4 * i);
        p.put_i32_at(l.sp[i], 10 + 24 * c + 4 * i);
    }
    p.data
}

/// Item active (0x09C7) / item active on self (0x09C8), 17 + 32c. Write order: actor, target ids, flags, item id,
/// hp, mp, sp.
pub fn item_active(self_: bool, item_id: u32, actor: u32, l: Lists) -> Vec<u8> {
    let c = l.c();
    let cb = c as u8;
    let mut p = pk(if self_ { 0x09C8 } else { 0x09C7 }, 17 + 32 * c);
    p.put_u8_at(1, 6);
    p.put_u32_at(actor, 8);
    p.put_u8_at(cb, 12);
    for i in 0..c {
        p.put_u32_at(l.ids[i], 13 + 4 * i);
    }
    p.put_u8_at(cb, 16 + 28 * c);
    for i in 0..c {
        p.put_u32_at(l.flag[i], 17 + 28 * c + 4 * i);
    }
    p.put_u32_at(item_id, 2);
    p.put_u8_at(cb, 13 + 4 * c);
    for i in 0..c {
        p.put_i32_at(l.hp[i], 14 + 4 * c + 4 * i);
        p.put_i32_at(l.hp[i], 14 + 8 * c + 4 * i);
    }
    p.put_u8_at(cb, 14 + 12 * c);
    for i in 0..c {
        p.put_i32_at(l.mp[i], 15 + 12 * c + 4 * i);
        p.put_i32_at(l.mp[i], 15 + 16 * c + 4 * i);
    }
    p.put_u8_at(cb, 15 + 20 * c);
    for i in 0..c {
        p.put_i32_at(l.sp[i], 16 + 20 * c + 4 * i);
        p.put_i32_at(l.sp[i], 16 + 24 * c + 4 * i);
    }
    p.data
}

/// Item active on the floor (0x09C6, 19 + 14c). Write order: actor, target ids, flags, hp, mp, sp, item id, x, y.
pub fn item_active_floor(item_id: u32, actor: u32, l: Lists, x: u8, y: u8) -> Vec<u8> {
    let c = l.c();
    let cb = c as u8;
    let mut p = pk(0x09C6, 19 + 14 * c);
    p.put_u8_at(1, 6);
    p.put_u32_at(actor, 8);
    p.put_u8_at(cb, 12);
    for i in 0..c {
        p.put_u32_at(l.ids[i], 13 + 4 * i);
    }
    p.put_u8_at(cb, 18 + 10 * c);
    for i in 0..c {
        p.put_u32_at(l.flag[i], 19 + 10 * c + 4 * i);
    }
    p.put_u8_at(cb, 15 + 4 * c);
    for i in 0..c {
        p.put_i16_at(l.hp[i] as i16, 16 + 4 * c + 2 * i);
    }
    p.put_u8_at(cb, 16 + 6 * c);
    for i in 0..c {
        p.put_i16_at(l.mp[i] as i16, 17 + 6 * c + 2 * i);
    }
    p.put_u8_at(cb, 17 + 8 * c);
    for i in 0..c {
        p.put_i16_at(l.sp[i] as i16, 18 + 8 * c + 2 * i);
    }
    p.put_u32_at(item_id, 2);
    p.put_u8_at(x, 13 + 4 * c);
    p.put_u8_at(y, 14 + 4 * c);
    p.data
}

/// Item use (0x09C5, 25 bytes), the item-cast form.
#[allow(clippy::too_many_arguments)]
pub fn item_use(item_id: u32, caster: u32, result: i16, target: u32, skill_id: u16, cast: u32, x: u8, y: u8) -> Vec<u8> {
    let mut p = pk(0x09C5, 25);
    p.put_u32_at(item_id, 2);
    p.put_u32_at(caster, 8);
    p.put_i16_at(result, 6);
    p.put_u32_at(target, 16);
    p.put_u16_at(skill_id, 22);
    p.put_u32_at(cast, 12);
    p.put_u8_at(1, 24);
    p.put_u8_at(x, 20);
    p.put_u8_at(y, 21);
    p.data
}

/// One skill list (0x0226) entry: skill id, level, required job level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListEntry {
    pub id: u32,
    pub level: u8,
    pub job_lv: u8,
}

/// Skill list (0x0226, 8 + 5n). Count bytes are written per entry, so an empty list leaves them 0.
pub fn skill_list(list: &[ListEntry], job: u8) -> Vec<u8> {
    let n = list.len();
    let nb = n as u8;
    let mut p = pk(0x0226, 8 + 5 * n);
    for (i, s) in list.iter().enumerate() {
        p.put_u8_at(nb, 2);
        p.put_u16_at(s.id as u16, 3 + 2 * i);
        p.put_u8_at(nb, 3 + 2 * n);
        p.put_u8_at(s.level, 4 + 2 * n + i);
        p.put_u8_at(nb, 4 + 3 * n);
        p.put_u8_at(nb, 5 + 4 * n);
        p.put_u8_at(s.job_lv, 6 + 4 * n + i);
    }
    p.put_u8_at(job, 6 + 5 * n);
    p.data
}

/// Reserved skill list (0x022E, 4 + 3n).
pub fn reserve_list(list: &[(u32, u8)]) -> Vec<u8> {
    let n = list.len();
    let mut p = pk(0x022E, 4 + 3 * n);
    p.put_u8_at(n as u8, 2);
    for (i, &(id, _)) in list.iter().enumerate() {
        p.put_u16_at(id as u16, 3 + 2 * i);
    }
    p.put_u8_at(n as u8, 3 + 2 * n);
    for (i, &(_, lv)) in list.iter().enumerate() {
        p.put_u8_at(lv, 4 + 2 * n + i);
    }
    p.data
}

/// Joint skill list (0x022F, 3 + 2n).
pub fn joint_list(ids: &[u32]) -> Vec<u8> {
    let n = ids.len();
    let mut p = pk(0x022F, 3 + 2 * n);
    p.put_u8_at(n as u8, 2);
    for (i, &id) in ids.iter().enumerate() {
        p.put_u16_at(id as u16, 3 + 2 * i);
    }
    p.data
}

/// Skill learn (0x0228, 9 bytes).
pub fn skill_learn(skill_id: u16, sp: u16, sp2: u16, result: u8) -> Vec<u8> {
    let mut p = pk(0x0228, 9);
    p.put_u16_at(skill_id, 2);
    p.put_u16_at(sp, 4);
    p.put_u16_at(sp2, 6);
    p.put_u8_at(result, 8);
    p.data
}

/// Skill level up (0x022C, 10 bytes).
pub fn skill_level_up(skill_id: u16, sp: u16, sp2: u16, job: u8, result: u8) -> Vec<u8> {
    let mut p = pk(0x022C, 10);
    p.put_u16_at(skill_id, 2);
    p.put_u16_at(sp, 4);
    p.put_u16_at(sp2, 6);
    p.put_u8_at(job, 8);
    p.put_u8_at(result, 9);
    p.data
}

/// Battle status change (0x0FA6, 7 bytes).
pub fn change_status(actor: u32, status: u8) -> Vec<u8> {
    let mut p = pk(0x0FA6, 7);
    p.put_u32_at(actor, 2);
    p.put_u8_at(status, 6);
    p.data
}

/// Actor attack type (0x0FBF, 7 bytes).
pub fn attack_type(actor: u32, ty: u8) -> Vec<u8> {
    let mut p = pk(0x0FBF, 7);
    p.put_u32_at(actor, 2);
    p.put_u8_at(ty, 6);
    p.data
}

/// Ranged attack result (0x0FAB, 10 bytes).
pub fn range_attack(actor: u32, speed: u32) -> Vec<u8> {
    let mut p = pk(0x0FAB, 10);
    p.put_u32_at(actor, 2);
    p.put_u32_at(speed, 6);
    p.data
}

/// Skill cast cancel (0x138A, 7 bytes).
pub fn skill_cancel(actor: u32) -> Vec<u8> {
    let mut p = pk(0x138A, 7);
    p.put_u32_at(actor, 2);
    p.data
}

/// Actor level up (0x023F, 43 bytes): only actor, level and level type are set.
pub fn level_up(actor: u32, level: u8, lv_type: u8) -> Vec<u8> {
    let mut p = pk(0x023F, 43);
    p.put_u32_at(actor, 2);
    p.put_u8_at(level, 6);
    p.put_u8_at(lv_type, 42);
    p.data
}

/// Fish bait equip result (0x216D, 7 bytes).
pub fn fishbait_equip_result(slot: u32, is_equip: u8) -> Vec<u8> {
    let mut p = pk(0x216D, 7);
    p.put_u32_at(slot, 2);
    p.put_u8_at(is_equip, 6);
    p.data
}

/// Fish book open (0x2170, 2 bytes).
pub fn fishbook_open() -> Vec<u8> {
    pk(0x2170, 2).data
}

/// Fish book page (0x2173, 5 bytes).
pub fn fishbook_page(caught: u16, flag: u8) -> Vec<u8> {
    let mut p = pk(0x2173, 5);
    p.put_u16_at(caught, 2);
    p.put_u8_at(flag, 4);
    p.data
}

/// Fish book reward result (0x2175, 3 bytes).
pub fn fishbook_reward_result(result: u8) -> Vec<u8> {
    let mut p = pk(0x2175, 3);
    p.put_u8_at(result, 2);
    p.data
}

/// Job chat (0x0425) carrying a skill attack message: two u8-length-prefixed NUL-terminated strings.
pub fn chat_job(ty: u8, sender: &str, content: &str) -> Vec<u8> {
    let (a, b) = (lumeris_lib::text::encode_lp(sender), lumeris_lib::text::encode_lp(content));
    let mut p = pk(0x0425, 5 + a.len() + b.len());
    p.put_u8_at(ty, 2);
    p.put_u8_at(a.len() as u8, 3);
    p.put_bytes_at(&a, 4);
    p.put_u8_at(b.len() as u8, 4 + a.len());
    p.put_bytes_at(&b, 5 + a.len());
    p.data
}

// ---- client packets ----

/// Skill attack (client, 0x0F9F): target actor id = u32@2 (the i16 random value at 6 is never read).
pub fn parse_skill_attack(d: &[u8]) -> Result<u32, HErr> {
    Packet::from_data(d.to_vec()).get_u32_at(2).map_err(Into::into)
}

/// Skill cast (client, 0x1387, 14 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillCast {
    pub skill_id: u16,
    pub actor_id: u32,
    pub x: u8,
    pub y: u8,
    pub skill_lv: u8,
    pub random: i16,
}

pub fn parse_skill_cast(d: &[u8]) -> Result<SkillCast, HErr> {
    let mut p = Packet::from_data(d.to_vec());
    Ok(SkillCast {
        skill_id: p.get_u16_at(2)?,
        actor_id: p.get_u32_at(4)?,
        x: p.get_u8_at(8)?,
        y: p.get_u8_at(9)?,
        skill_lv: p.get_u8_at(10)?,
        random: p.get_i16_at(11)?,
    })
}

/// `u16 @2` (0x0227 learn, 0x022B level up).
pub fn parse_u16_at2(d: &[u8]) -> Result<u16, HErr> {
    Packet::from_data(d.to_vec()).get_u16_at(2).map_err(Into::into)
}

/// `u8 @2` (0x0FA5 battle status).
pub fn parse_u8_at2(d: &[u8]) -> Result<u8, HErr> {
    Packet::from_data(d.to_vec()).get_u8_at(2).map_err(Into::into)
}

/// `u32 @2` (0x0FAA range attack, 0x216C bait equip).
pub fn parse_u32_at2(d: &[u8]) -> Result<u32, HErr> {
    Packet::from_data(d.to_vec()).get_u32_at(2).map_err(Into::into)
}

/// Fish book page request (client, 0x2172): `u8 count @2`, then `u16` indices from @3, bounded by both the count
/// and the buffer.
pub fn parse_fishbook_page_request(d: &[u8]) -> Result<Vec<u16>, HErr> {
    let count = *d.get(2).ok_or(HErr::Short)?;
    Ok((0..usize::from(count))
        .map_while(|i| d.get(3 + 2 * i..5 + 2 * i).map(|b| u16::from_be_bytes([b[0], b[1]])))
        .collect())
}

/// H.E.ART skill tab (0x022D): `[count u8][id u16]*`.
pub fn heart_skill_list(ids: &[u16]) -> Vec<u8> {
    let mut p = pk(0x022D, 3 + 2 * ids.len());
    p.put_u8_at(ids.len() as u8, 2);
    for (i, &id) in ids.iter().enumerate() {
        p.put_u16_at(id, 3 + 2 * i);
    }
    p.data
}
