//! Player info (0x01FF) and the PC layout of actor PC info (0x020D). Both write fields in a fixed order with a
//! running `offset`, so later writes overwrite earlier ones and the buffer grows by exactly the bytes written.

use lumeris_db::actor::ActorPc;
use lumeris_db::global::{DemForm, PcGender, PcJob, PcRace};
use lumeris_db::item::{EquipSlot, Item, ItemDb, ItemType};
use lumeris_lib::Packet;

use super::mode_wire;
use lumeris_db::global::{pos_x16to8 as pos_x16_to8, pos_y16to8 as pos_y16_to8};

/// Equip sound value of an item type; `None` = the type has no equip sound.
fn equip_sound(t: ItemType) -> Option<u8> {
    Some(match t {
        ItemType::SHORT_SWORD => 1,
        ItemType::SWORD => 2,
        ItemType::RAPIER => 3,
        ItemType::CLAW => 4,
        ItemType::HAMMER => 6,
        ItemType::AXE => 7,
        ItemType::SPEAR => 8,
        ItemType::STAFF => 9,
        _ => return None,
    })
}

fn equipped(pc: &ActorPc, s: EquipSlot) -> Option<&Item> {
    pc.inventory.equipment(s)
}

/// Inputs of the player info packet that live outside the `ActorPc`.
#[derive(Debug, Clone, Copy)]
pub struct PlayerInfoCtx {
    pub width: u16,
    pub height: u16,
    /// The possession target resolves to an ITEM actor.
    pub possession_is_item: bool,
    /// The PC has a pet and rides it.
    pub ride_pet: bool,
}

/// Player info (0x01FF).
pub fn player_info(pc: &ActorPc, cx: PlayerInfoCtx, items: &ItemDb) -> Vec<u8> {
    let mut p = Packet::with_len(250 + 8 + 4 + 8 + 9 + 17);
    p.set_id(0x01FF);
    p.put_u32_at(pc.actor_id.0, 2);
    p.put_u32_at(pc.char_id.0, 6);
    p.put_u32_at(1, 10);
    let name = lumeris_lib::text::encode(&pc.name.replace('\0', ""));
    p.data.resize(p.data.len() + name.len(), 0);
    p.put_u16_at(name.len() as u16 + 1, 14);
    p.put_bytes_at(&name, 16);
    let mut o = 17 + name.len();

    p.put_u8_at(pc.race as u8, o);
    p.put_u8_at(pc.form as u8, o + 1);
    p.put_u8_at(pc.gender as u8, o + 2);
    p.put_u16_at(pc.hair_style(), o + 3);
    p.put_u8_at(pc.hair_color(), o + 5);
    p.put_u16_at(pc.wig(), o + 6);
    p.put_u8_at(0xFF, o + 8);
    p.put_u16_at(pc.face(), o + 9);
    p.put_u8_at(if pc.rebirth() { 0x6E } else { 0 }, o + 11);
    p.put_u8_at(pc.tail_style(), o + 12);
    p.put_u8_at(pc.wing_style(), o + 13);
    p.put_u8_at(pc.wing_color(), o + 14);
    p.put_u32_at(pc.map_id, o + 15);
    o += 3;
    p.put_u8_at(pos_x16_to8(pc.x, cx.width), o + 16);
    p.put_u8_at(pos_y16_to8(pc.y, cx.height), o + 17);
    p.put_u8_at((pc.dir / 45) as u8, o + 18);
    for (i, v) in [pc.hp, pc.max_hp, pc.mp, pc.max_mp, pc.sp, pc.max_sp, pc.ep, 0].into_iter().enumerate() {
        p.put_u32_at(v, o + 19 + 4 * i);
    }
    p.put_i16_at(pc.cl, o + 51);
    p.put_u8_at(8, o + 53);
    for (i, v) in [pc.str, pc.dex, pc.int, pc.vit, pc.agi, pc.mag, 100, 100].into_iter().enumerate() {
        p.put_u16_at(v, o + 54 + 2 * i);
    }
    p.put_u8_at(0x14, o + 70);
    // a possession target that is missing from the world still sends its id, like the pc appear packet
    let possession = match (pc.possession_target, cx.possession_is_item) {
        (0, _) => 0xFFFF_FFFF,
        (_, true) => pc.actor_id.0,
        (t, false) => t,
    };
    p.put_u32_at(possession, o + 113);
    p.put_u8_at(if pc.possession_target == 0 { 0xFF } else { pc.possession_position as u8 }, o + 117);
    p.put_u32_at(0, o + 118);
    o += 4;
    p.put_u32_at(pc.gold() as u32, o + 118);
    p.put_u8_at(pc.status.attack_type as u8, o + 122);
    p.put_u32_at(0, o + 123);
    o += 8;
    p.put_u8_at(14, o + 123);
    let hawkeye = pc.job == PcJob::HAWKEYE;
    let ranged = pc.t_int["ScoutRangedMode"] == 1;
    for (j, slot) in EquipSlot::ALL.into_iter().enumerate() {
        let Some(item) = equipped(pc, slot) else {
            continue;
        };
        if item.stack == 0 {
            continue;
        }
        let base = item.base_data(items);
        let at = o + 124 + 4 * j;
        p.put_u32_at(if item.pict_id == 0 { base.image_id } else { item.pict_id }, at);
        if hawkeye && !base.double_hand && ((j == 9 && !ranged) || (j == 8 && ranged)) {
            p.put_u32_at(0, at);
        }
    }
    o += 4;
    // intentional: this 3 overwrites the high byte of equipment slot 14.
    p.put_u8_at(3, o + 176);
    let hands = pc.marionette.is_none() && pc.trance_id == 0;
    match equipped(pc, EquipSlot::LeftHand).filter(|_| hands) {
        Some(item) => {
            let base = item.base_data(items);
            p.put_u16_at(base.hand_motion, o + 177);
            o += 2;
            p.put_u16_at(equip_sound(base.item_type).map_or(u16::from(base.hand_motion2), u16::from), o + 179);
            o += 1;
        }
        None => o += 3,
    }
    p.put_u8_at(3, o + 180);
    match equipped(pc, EquipSlot::RightHand).filter(|_| hands) {
        Some(item) => {
            let base = item.base_data(items);
            p.put_u16_at(base.hand_motion, o + 181);
            o += 2;
            p.put_u16_at(equip_sound(base.item_type).map_or(u16::from(base.hand_motion2), u16::from), o + 183);
            o += 1;
        }
        None => o += 3,
    }
    p.put_u8_at(3, o + 184);
    if let Some(pet) = equipped(pc, EquipSlot::Pet).filter(|_| cx.ride_pet) {
        p.put_u16_at(pet.base_data(items).hand_motion, o + 185);
        p.put_u8_at(0xFF, o + 189);
        p.put_u8_at(0xFF, o + 190);
        p.put_u32_at(pet.id, o + 191);
    }
    o += 3;
    p.put_u32_at(pc.range, o + 193);
    let (m1, m2, emblem) = mode_wire(pc.mode());
    p.put_i32_at(m1, o + 201);
    p.put_i32_at(m2, o + 205);
    if let Some((e, m)) = emblem {
        p.put_u8_at(e, o + 209);
        p.put_u8_at(m, o + 210);
    }
    p.put_u8_at(pc.wait_type(), o + 225);
    p.put_u8_at(1, o + 219);
    p.put_u8_at(15, o + 223);
    p.put_u16_at(pc.using_paper_id, o + 226);
    p.put_u16_at(0, o + 228);
    p.put_u32_at(132_150, o + 230);
    p.put_u8_at(4, o + 234);
    for (i, k) in TITLE_KEYS.into_iter().enumerate() {
        p.put_u32_at(pc.a_int[k] as u32, o + 235 + 4 * i);
    }
    p.data
}

pub const TITLE_KEYS: [&str; 4] = ["Title_Subject", "Title_Conjunction", "Title_Predicate", "Title_Combat"];

/// Inputs of the PC layout of actor PC info that live outside the `ActorPc`.
#[derive(Debug, Clone, Default)]
pub struct PcInfoCtx {
    /// party name and whether the PC leads it
    pub party: Option<(String, bool)>,
    /// the PC is the leader of its ring
    pub ring_leader: bool,
    /// the session's player-shop title while the shop is open (never for fictitious PCs)
    pub shop_title: Option<String>,
    /// the PC has a pet and rides it
    pub ride_pet: bool,
    /// the marionette picture id
    pub marionette_pict: Option<u32>,
}

fn grow(p: &mut Packet, n: usize) {
    p.data.resize(p.data.len() + n, 0);
}

/// Actor PC info (0x020D), PC layout.
/// Actor info (0x020D) for a partner: name and model picture. The client asks for it (0x020C) after a pet appear and
/// draws no model until it arrives.
pub fn actor_partner_info(id: u32, name: &str, pict: u32, motion: u16) -> Vec<u8> {
    let mut p = Packet::with_len(239);
    p.set_id(0x020D);
    p.put_u32_at(id, 2);
    p.put_u32_at(u32::MAX, 6);
    let name = lumeris_lib::text::encode_lp(name);
    let size = name.len() as u8;
    p.data.resize(p.data.len() - 1 + usize::from(size), 0);
    p.put_u8_at(size, 10);
    p.put_bytes_at(&name, 11);
    let o = 11 + usize::from(size);
    for i in 0..15 {
        p.put_u8_at(0xFF, o + i);
    }
    p.put_u8_at(14, o + 15);
    p.put_u32_at(pict, o + 16);
    for i in [72, 79, 86] {
        p.put_u8_at(3, o + i);
    }
    for i in [103, 110, 113, 115] {
        p.put_u8_at(1, o + i);
    }
    p.put_u32_at(1000, o + 118);
    p.put_u16_at(motion, o + 122);
    p.put_u32_at(2, o + 129);
    p.put_u8_at(1, o + 145);
    p.put_u32_at(u32::MAX, o + 146);
    p.put_u32_at(u32::MAX, o + 150);
    p.put_u8_at(0xFF, o + 154);
    p.put_u32_at(u32::MAX, o + 162);
    p.data.push(0);
    p.data
}

pub fn actor_pc_info(pc: &ActorPc, cx: &PcInfoCtx, items: &ItemDb) -> Vec<u8> {
    let mut p = Packet::with_len(239);
    p.set_id(0x020D);
    p.put_u32_at(pc.actor_id.0, 2);
    p.put_u32_at(pc.char_id.0, 6);
    let name = lumeris_lib::text::encode_lp(&pc.name);
    let size = name.len() as u8;
    p.data.resize(p.data.len() - 1 + usize::from(size), 0);
    p.put_u8_at(size, 10);
    p.put_bytes_at(&name, 11);
    let mut o = 11 + usize::from(size);

    let ap = &pc.appearance;
    if ap.marionette_pict_id == 0 && pc.marionette.is_none() && pc.illusion_pict_id == 0 && pc.trance_id == 0 {
        p.put_u8_at(if ap.race == PcRace::None { pc.race } else { ap.race } as u8, o);
        p.put_u8_at(if ap.form == DemForm::None { pc.form } else { ap.form } as u8, o + 1);
        p.put_u8_at(if ap.gender == PcGender::None { pc.gender } else { ap.gender } as u8, o + 2);
        p.put_u16_at(if ap.hair_style == 0 { pc.hair_style() } else { ap.hair_style }, o + 3);
        p.put_u8_at(if ap.hair_color == 0 { pc.hair_color() } else { ap.hair_color }, o + 5);
        p.put_u16_at(if ap.wig == 0 { pc.wig() } else { ap.wig }, o + 6);
        p.put_u8_at(0xFF, o + 8);
        p.put_u16_at(if ap.face == 0 { pc.face() } else { ap.face }, o + 9);
        p.put_u8_at(0, o + 11);
        p.put_u8_at(if ap.tail_style == 0xFF { pc.tail_style() } else { ap.tail_style }, o + 12);
        p.put_u8_at(if ap.wing_style == 0xFF { pc.wing_style() } else { ap.wing_style }, o + 13);
        p.put_u8_at(if ap.wing_color == 0xFF { pc.wing_color() } else { ap.wing_color }, o + 14);
    } else {
        for i in 0..15 {
            p.put_u8_at(0xFF, o + i);
        }
    }
    p.put_u8_at(14, o + 15);

    let machina = pc.form == DemForm::Machina;
    let own = |s: EquipSlot| {
        if machina { pc.inventory.parts()[s as usize].as_ref() } else { equipped(pc, s) }
    };
    // `Some(None)` = an appearance override that hides the slot (no item shown).
    let pick = |s: EquipSlot| -> Option<Option<&Item>> {
        match ap.equips.get(&(s as u8)) {
            Some(o) => Some(o.as_ref()),
            None => own(s).map(Some),
        }
    };
    let hawkeye = pc.job == PcJob::HAWKEYE;
    let ranged = pc.t_int["ScoutRangedMode"] == 1;
    if pc.marionette.is_none() && ap.marionette_pict_id == 0 {
        if pc.trance_id == 0 && pc.illusion_pict_id == 0 {
            for (j, slot) in EquipSlot::ALL.into_iter().enumerate() {
                let Some(Some(item)) = pick(slot) else {
                    continue;
                };
                if item.stack == 0 {
                    continue;
                }
                let base = item.base_data(items);
                let at = o + 16 + 4 * j;
                if item.pict_id == 0 {
                    p.put_u32_at(base.image_id, at);
                } else if !matches!(base.item_type, ItemType::PET_NEKOMATA | ItemType::PARTNER | ItemType::RIDE_PARTNER)
                {
                    p.put_u32_at(item.pict_id, at);
                }
                if hawkeye && !base.double_hand && ((j == 9 && !ranged) || (j == 8 && ranged)) {
                    p.put_u32_at(0, at);
                }
            }
        } else {
            p.put_u32_at(if pc.illusion_pict_id == 0 { pc.trance_id } else { pc.illusion_pict_id }, o + 16);
        }
    } else {
        let pict = if ap.marionette_pict_id == 0 { cx.marionette_pict.unwrap_or(0) } else { ap.marionette_pict_id };
        p.put_u32_at(pict, o + 16);
    }

    let hands = pc.marionette.is_none() && pc.trance_id == 0;
    p.put_u8_at(3, o + 72);
    // an appearance override that hides the left hand counts as no item
    match pick(EquipSlot::LeftHand).flatten().filter(|_| hands) {
        Some(item) => {
            let base = item.base_data(items);
            if base.hand_motion > 255 {
                p.put_u16_at(base.hand_motion, o + 73);
            } else {
                p.put_u8_at(base.hand_motion as u8, o + 74);
            }
            o += 2;
            p.put_u16_at(equip_sound(base.item_type).map_or(u16::from(base.hand_motion2), u16::from), o + 75);
            o += 1;
            if ranged && hawkeye {
                let s = match base.item_type {
                    ItemType::BOW => 0x0A,
                    ItemType::RIFLE => 0x0B,
                    ItemType::GUN => 0x0C,
                    ItemType::DUALGUN => 0x0D,
                    _ => 0,
                };
                p.put_u8_at(s, o + 75);
            }
        }
        None => o += 3,
    }
    p.put_u8_at(3, o + 76);
    match pick(EquipSlot::RightHand).flatten().filter(|_| hands) {
        Some(item) => {
            let base = item.base_data(items);
            if base.hand_motion > 255 {
                p.put_u16_at(base.hand_motion, o + 77);
            } else {
                p.put_u8_at(base.hand_motion as u8, o + 78);
            }
            o += 2;
            p.put_u8_at(equip_sound(base.item_type).unwrap_or(base.hand_motion2), o + 79);
            o += 1;
        }
        None => o += 3,
    }
    p.put_u8_at(3, o + 80);
    let pet = own(EquipSlot::Pet).filter(|_| cx.ride_pet);
    match pet {
        Some(item) => {
            let base = item.base_data(items);
            if base.hand_motion > 255 {
                p.put_u16_at(base.hand_motion, o + 81);
            } else {
                p.put_u8_at(base.hand_motion as u8, o + 82);
            }
            o += 2;
            p.put_u8_at(0xFF, o + 83);
            p.put_u8_at(0xFF, o + 84);
            o += 1;
        }
        None => o += 3,
    }
    if let Some(item) = pet {
        p.put_u32_at(item.id, o + 84);
    }
    p.put_u8_at(0, o + 89);
    o += 4;

    match &cx.party {
        Some((party, leader)) => {
            let buf = lumeris_lib::text::encode_lp(party);
            grow(&mut p, buf.len());
            p.put_u8_at(buf.len() as u8, o + 90);
            p.put_bytes_at(&buf, o + 91);
            o += buf.len() - 1;
            p.put_u8_at(u8::from(*leader), o + 92);
        }
        None => {
            p.put_u8_at(1, o + 90);
            p.put_u8_at(1, o + 92);
        }
    }
    if pc.player_title.is_empty() {
        p.put_u8_at(1, o + 97);
        p.put_u8_at(1, o + 99);
    } else {
        let buf = lumeris_lib::text::encode_lp(&pc.player_title);
        grow(&mut p, buf.len());
        p.put_u8_at(buf.len() as u8, o + 97);
        p.put_bytes_at(&buf, o + 98);
        o += buf.len() - 1;
        p.put_u8_at(u8::from(cx.ring_leader), o + 99);
    }
    let sign = lumeris_lib::text::encode_lp(&pc.sign);
    grow(&mut p, sign.len());
    p.put_u8_at(sign.len() as u8, o + 100);
    p.put_bytes_at(&sign, o + 101);
    o += sign.len() - 1;
    match cx.shop_title.as_deref().filter(|_| !pc.fictitious) {
        Some(title) => {
            let buf = lumeris_lib::text::encode_lp(title);
            grow(&mut p, buf.len());
            p.put_u8_at(buf.len() as u8, o + 102);
            p.put_bytes_at(&buf, o + 103);
            o += buf.len() - 1;
            p.put_u8_at(1, o + 104);
        }
        None => p.put_u8_at(1, o + 102),
    }
    let size = pc.t_int["playersize"];
    p.put_u32_at(if size != 0 { size as u32 } else { 1000 }, o + 105);
    p.put_u16_at(pc.motion.0, o + 109);
    if pc.e_motion_loop {
        p.put_u8_at(pc.e_motion, o + 111);
    }
    // the knight flower and rock modes write nothing here
    if !matches!(pc.mode(), lumeris_db::actor::PlayerMode::KnightFlower | lumeris_db::actor::PlayerMode::KnightRock) {
        let (m1, m2, emblem) = mode_wire(pc.mode());
        p.put_i32_at(m1, o + 116);
        p.put_i32_at(m2, o + 120);
        if let Some((e, _)) = emblem {
            p.put_i32_at(i32::from(e), o + 124);
        }
    }
    p.put_u8_at(0, o + 128);
    p.put_u32_at(u32::from(pc.level()), o + 128);
    p.put_u32_at(pc.wrp_ranking, o + 132);
    p.put_u8_at(0xFF, o + 141);
    p.put_u8_at(pc.wait_type(), o + 143);
    p.put_u16_at(pc.using_paper_id, o + 144);
    let slots = [
        pc.possession_partner_slot_id_in_right_hand,
        pc.possession_partner_slot_id_in_left_hand,
        pc.possession_partner_slot_id_in_accesory,
        pc.possession_partner_slot_id_in_clothes,
    ];
    for base in [146, 163] {
        p.put_u8_at(4, o + base);
        for (i, v) in slots.into_iter().enumerate() {
            p.put_u32_at(v, o + base + 1 + 4 * i);
        }
    }
    p.put_u8_at(4, o + 180);
    for i in 0..5 {
        p.put_u32_at(0, o + 181 + 4 * i);
    }
    p.put_u8_at(3, o + 202);
    for (i, k) in TITLE_KEYS[..3].iter().enumerate() {
        p.put_u32_at(pc.a_int[k] as u32, o + 203 + 4 * i);
    }
    p.data
}
