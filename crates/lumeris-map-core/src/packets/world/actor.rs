//! Actor visibility and movement packets: players, monsters, pets, skill actors, event tents, golems, buffs,
//! furniture sitting, NPC effects and public chat.

use lumeris_db::buff::BuffSet;

use super::{pkt, put_lp};
use crate::events::EffectArg;

/// Actor move (0x11F9), 14 bytes. `dir` is 0 unless the caller passes one.
pub fn actor_move(actor_id: u32, x: i16, y: i16, dir: u16, move_type: u16) -> Vec<u8> {
    let mut p = pkt(0x11F9, 14);
    p.put_u32_at(actor_id, 2);
    p.put_i16_at(x, 6);
    p.put_i16_at(y, 8);
    p.put_u16_at(dir, 10);
    p.put_u16_at(move_type, 12);
    p.data
}

/// Raw 0x11FA "move stop / knock-back".
pub fn move_stop_raw(map_id: u32, viewer_x: i16, viewer_y: i16) -> Vec<u8> {
    let mut p = pkt(0x11FA, 11);
    p.put_u8_at(0xFF, 2);
    p.put_u32_at(map_id, 3);
    p.put_i16_at(viewer_x, 7);
    p.put_i16_at(viewer_y, 9);
    p.data
}

/// Player appear (0x120C), 24 bytes.
#[allow(clippy::too_many_arguments)]
pub fn pc_appear(
    id: u32,
    x8: u8,
    y8: u8,
    speed: u16,
    dir8: u8,
    poss_id: u32,
    poss_pos: u8,
    hp: u32,
    max_hp: u32,
) -> Vec<u8> {
    let mut p = pkt(0x120C, 24);
    p.put_u32_at(id, 2);
    p.put_u8_at(x8, 6);
    p.put_u8_at(y8, 7);
    p.put_u16_at(speed, 8);
    p.put_u8_at(dir8, 10);
    p.put_u32_at(poss_id, 11);
    p.put_u8_at(poss_pos, 15);
    p.put_u32_at(hp, 16);
    p.put_u32_at(max_hp, 20);
    p.data
}

/// Monster appear (0x1220), 31 bytes (HP/max HP written twice).
#[allow(clippy::too_many_arguments)]
pub fn mob_appear(
    id: u32,
    mob_id: u32,
    x8: u8,
    y8: u8,
    speed: u16,
    dir8: u8,
    hp: u32,
    max_hp: u32,
) -> Vec<u8> {
    let mut p = pkt(0x1220, 31);
    p.put_u32_at(id, 2);
    p.put_u32_at(mob_id, 6);
    p.put_u8_at(x8, 10);
    p.put_u8_at(y8, 11);
    p.put_u16_at(speed, 12);
    p.put_u8_at(dir8, 14);
    p.put_u32_at(hp, 15);
    p.put_u32_at(max_hp, 19);
    p.put_u32_at(hp, 23);
    p.put_u32_at(max_hp, 27);
    p.data
}

/// Another-camp monster appear (0x2328), 35 bytes.
#[allow(clippy::too_many_arguments)]
pub fn another_mob_appear(
    id: u32,
    mob_id: u32,
    camp: u32,
    x8: u8,
    y8: u8,
    speed: u16,
    dir8: u8,
    hp: u32,
    max_hp: u32,
) -> Vec<u8> {
    let mut p = pkt(0x2328, 35);
    p.put_u32_at(id, 2);
    p.put_u32_at(mob_id, 6);
    p.put_u32_at(camp, 10);
    p.put_u8_at(x8, 14);
    p.put_u8_at(y8, 15);
    p.put_u16_at(speed, 16);
    p.put_u8_at(dir8, 18);
    p.put_u32_at(hp, 23);
    p.put_u32_at(max_hp, 31);
    p.data
}

pub const ACTOR_DELETE: u16 = 0x1211;
pub const MOB_DELETE: u16 = 0x1225;
/// intentional: the opcode is 0x0919 (decimal 2329), not 0x2329 like `another_mob_appear`.
pub const ANOTHER_MOB_DELETE: u16 = 0x0919;
pub const SKILL_DELETE: u16 = 0x13A6;
pub const EVENT_DISAPPEAR: u16 = 0x0BB9;
pub const FG_ACTOR_DISAPPEAR: u16 = 0x1C0D;
pub const GOLEM_ACTOR_DISAPPEAR: u16 = 0x17D5;

/// The 6-byte delete packets.
pub fn actor_delete(opcode: u16, id: u32) -> Vec<u8> {
    let mut p = pkt(opcode, 6);
    p.put_u32_at(id, 2);
    p.data
}

/// Pet delete (0x1234), 7 bytes.
pub fn pet_delete(id: u32) -> Vec<u8> {
    let mut p = pkt(0x1234, 7);
    p.put_u32_at(id, 2);
    p.data
}

/// Pet appear fields (0x122F).
#[derive(Debug, Clone, Default)]
pub struct PetAppear {
    pub id: u32,
    pub union: u8,
    pub owner_actor: u32,
    pub owner_char: u32,
    pub owner_level: u8,
    pub owner_wrp: u32,
    pub x8: u8,
    pub y8: u8,
    pub speed: u16,
    pub dir8: u8,
    pub hp: u32,
    pub max_hp: u32,
}

/// Pet appear (0x122F), 42 bytes. HP goes at 26, then `max_hp` at 30, 34 and 38.
pub fn pet_appear(a: &PetAppear) -> Vec<u8> {
    let mut p = pkt(0x122F, 42);
    p.put_u32_at(a.id, 2);
    p.put_u8_at(a.union, 6);
    p.put_u32_at(a.owner_actor, 7);
    p.put_u32_at(a.owner_char, 11);
    p.put_u8_at(a.owner_level, 15);
    p.put_u32_at(a.owner_wrp, 16);
    p.put_u8_at(a.x8, 21);
    p.put_u8_at(a.y8, 22);
    p.put_u16_at(a.speed, 23);
    p.put_u8_at(a.dir8, 25);
    p.put_u32_at(a.hp, 26);
    for i in [30, 34, 38] {
        p.put_u32_at(a.max_hp, i);
    }
    p.data
}

/// Skill actor appear (0x13A1), 14 bytes.
pub fn skill_appear(
    id: u32,
    skill_id: u16,
    x8: u8,
    y8: u8,
    speed: u16,
    lv: u8,
    dir8: u8,
) -> Vec<u8> {
    let mut p = pkt(0x13A1, 14);
    p.put_u32_at(id, 2);
    p.put_u16_at(skill_id, 6);
    p.put_u8_at(x8, 8);
    p.put_u8_at(y8, 9);
    p.put_u16_at(speed, 10);
    p.put_u8_at(lv, 12);
    p.put_u8_at(dir8, 13);
    p.data
}

/// Skill actor move (0x13AB), 10 bytes.
pub fn skill_move(id: u32, x: i16, y: i16) -> Vec<u8> {
    let mut p = pkt(0x13AB, 10);
    p.put_u32_at(id, 2);
    p.put_i16_at(x, 6);
    p.put_i16_at(y, 8);
    p.data
}

/// Event actor appear (0x0BB8), `19 + O + T` bytes. `rope` = rope model, else tent.
#[allow(clippy::too_many_arguments)]
pub fn event_appear(
    id: u32,
    rope: bool,
    x8: u8,
    y8: u8,
    event_id: u32,
    title: &str,
    caster_char: u32,
) -> Vec<u8> {
    let mut p = pkt(0x0BB8, 19);
    p.put_u32_at(id, 2);
    put_lp(&mut p, if rope { "fg_rope_01" } else { "33_tent01" });
    p.put_u8(x8);
    p.put_u8(y8);
    p.put_u8(if rope { 6 } else { 4 });
    p.put_u32(event_id);
    put_lp(&mut p, title);
    p.put_u32(caster_char);
    p.data
}

/// Golem appear (0x17D4), `30 + N + T` bytes.
#[allow(clippy::too_many_arguments)]
pub fn golem_appear(
    pict: u32,
    id: u32,
    x8: u8,
    y8: u8,
    speed: u16,
    dir8: u8,
    golem_type: u8,
    name: &str,
    title: &str,
) -> Vec<u8> {
    let mut p = pkt(0x17D4, 30);
    p.put_u32_at(pict, 2);
    p.put_u32_at(id, 6);
    p.put_u8_at(x8, 10);
    p.put_u8_at(y8, 11);
    p.put_u16_at(speed, 12);
    p.put_u8_at(dir8, 14);
    p.put_u32_at(id, 15);
    p.put_u8_at(golem_type, 19);
    p.offset = 20;
    let n = put_lp(&mut p, name) as u8;
    p.offset = 21 + usize::from(n);
    let t = put_lp(&mut p, title) as u8;
    // the name and title lengths add as u8 and wrap
    let len = usize::from(n.wrapping_add(t));
    p.put_u32_at(1, 22 + len);
    p.put_u32_at(1, 26 + len);
    p.data
}

/// Actor buffs (0x157C), 54 bytes: 12 buff words.
pub fn actor_buff(id: u32, buff: &BuffSet) -> Vec<u8> {
    let mut p = pkt(0x157C, 6);
    p.put_u32_at(id, 2);
    buff.write_be(12, &mut p.data);
    p.data
}

/// Stand up from furniture (0x2066), 14 bytes. The actor field carries the char id.
pub fn furniture_sit_up(char_id: u32, furniture_id: u32, unknown: i32) -> Vec<u8> {
    let mut p = pkt(0x2066, 14);
    p.put_u32_at(char_id, 2);
    p.put_u32_at(furniture_id, 6);
    p.put_i32_at(unknown, 10);
    p.data
}

/// NPC effect (0x0600), 25 bytes.
pub fn npc_show_effect(a: &EffectArg) -> Vec<u8> {
    let mut p = pkt(0x0600, 25);
    p.put_u8_at(0xFF, 10);
    p.put_u8_at(0xFF, 11);
    p.put_u32_at(0xFFFF_FFFF, 12);
    p.put_u8_at(0xFF, 18);
    p.put_u32_at(0xFFFF_FFFF, 19);
    p.put_u8_at(0xFF, 23);
    p.put_u32_at(a.actor_id, 2);
    p.put_u32_at(a.effect_id, 6);
    p.put_u8_at(a.x, 14);
    p.put_u8_at(a.y, 15);
    p.put_u16_at(a.height, 16);
    p.put_u8_at(u8::from(a.one_time), 24);
    p.data
}

/// Public chat (0x03E9), `7 + M` bytes; the announce form uses actor 0.
pub fn chat_public(actor_id: u32, msg: &str) -> Vec<u8> {
    let mut p = pkt(0x03E9, 6);
    p.put_u32_at(actor_id, 2);
    put_lp(&mut p, msg);
    p.data
}

/// Chat motion (0x121C), 14 bytes (motion speed not set here).
pub fn chat_motion(id: u32, motion: u16, r#loop: u8) -> Vec<u8> {
    let mut p = pkt(0x121C, 14);
    p.put_u32_at(id, 2);
    p.put_u16_at(motion, 6);
    p.put_u8_at(r#loop, 8);
    p.data
}

/// Chat motion (0x121C) with the motion speed (u32 at 10: 0 = default, 10 = 1x, 50 = 5x, below 10 slower).
pub fn chat_motion_speed(id: u32, motion: u16, r#loop: u8, speed: u32) -> Vec<u8> {
    let mut p = chat_motion(id, motion, r#loop);
    p[10..14].copy_from_slice(&speed.to_be_bytes());
    p
}
