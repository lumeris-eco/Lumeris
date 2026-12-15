//! Runtime `Item`: every persisted field of item blob v12 as the blob has it, then the runtime fields.

use super::data::{ItemData, ItemDb};
use super::types::EquipSlot;
use crate::ids::CharId;

/// Local-kind flag (bit 63) of a 64-bit binary timestamp; the low 62 bits are then UTC ticks.
pub(super) const BINARY_LOCAL: i64 = i64::MIN;
/// Default rental time. It only matters when `rental` is set, so a fixed value keeps blobs deterministic:
/// 2000-01-01T00:00:00Z as a local-kind binary timestamp
/// (630822816000000000 ticks | local flag).
pub const DEFAULT_RENTAL_TIME: i64 = BINARY_LOCAL | 630_822_816_000_000_000;

/// `refine_stats` index of the DEF / MDEF refine values (blob order).
const REFINE_DEF: usize = 8;
const REFINE_MDEF: usize = 9;

/// One item record, every field of item blob v12 plus the runtime fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    pub id: u32,
    pub durability: u16,
    /// 0 = equip-slot dummy
    pub stack: u16,
    pub identified: u8,
    /// agi, atk1, atk2, atk3, avoid_critical, avoid_magic, avoid_melee, avoid_ranged, cha, def, dex,
    /// hit_critical, hit_magic, hit_melee, hit_ranged, hp, hp_recover, intel, luk, mag, matk, mdef, mp,
    /// mp_recover, sp, speed_up, str, vit, volume_up, weight_up, aspd, cspd (blob order)
    pub stats: [i16; 32],
    pub refine: u16,
    pub pict_id: u32,
    /// inventory handle; renumbered on every load
    pub slot: u32,
    /// raw value; read it through [`Item::current_slot_or_base`]
    pub current_slot: u8,
    /// Iris card ids. Kept raw, including ids missing from the iris card table, so a save never deletes them; the
    /// iris code filters at use.
    pub cards: Vec<u32>,
    pub locked: bool,
    pub rental: bool,
    /// 64-bit binary timestamp, see [`BINARY_LOCAL`]
    pub rental_time: i64,
    pub change_mode: bool,
    pub change_mode2: bool,
    /// refine type keys 0..11 in order
    pub refine_type: [u16; 12],
    /// refine_ sharp, enchanted, vitality, regeneration, lucky, dexterity, atk rate, matk rate, def, mdef
    pub refine_stats: [u32; 10],
    /// round-trip only: the hit bonus reads the DEF refine value, see [`Item::refine_hit`]
    pub refine_hit: u32,
    pub refine_mhit: u32,
    pub actor_partner_id: u32,
    pub name: String,
    pub partner_level: u8,
    pub partner_rebirth: u8,
    pub old: bool,
    pub potential: bool,
    /// The potential enhance roll: `stats` index and the value added there, so a reset can take it back out.
    /// Written as blob v12; `None` on older blobs.
    pub potential_bonus: Option<(u8, i16)>,
    pub release: bool,
    pub max_durability: u16,
    pub life_enhance: u8,
    pub power_enhance: u8,
    pub crit_enhance: u8,
    pub mag_enhance: u8,
    pub dye: u8,
    /// Runtime, not persisted (changes are lost on relog); read it through [`Item::max_slot_or_base`]
    pub max_slot: u8,
    /// Runtime, not persisted
    pub sp_recover: i16,
    /// Runtime: the refine bonuses, written only by [`Item::calc_refine_bonus`]
    pub refine_bonus: RefineBonus,
    /// Runtime: the character possessing this item, not persisted
    pub possessioned_actor: Option<CharId>,
    /// Runtime: the owning character while possessed; another character's items are not saved
    pub possession_owner: Option<CharId>,
}

/// Outputs of [`Item::calc_refine_bonus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RefineBonus {
    pub atk: i16,
    pub matk: i16,
    pub hp: i16,
    pub hit: i16,
    pub mhit: i16,
    pub recover: i16,
    pub cri: i16,
    pub spd: i16,
    pub atkrate: i16,
    pub matkrate: i16,
    pub defrate: i16,
    pub mdefrate: i16,
}

impl Item {
    /// The base item data: uncached lookup, `EMPTY` for an unknown id.
    pub fn base_data<'a>(&self, items: &'a ItemDb) -> &'a ItemData {
        items.base(self.id)
    }

    /// Whether the base item stacks.
    pub fn stackable(&self, items: &ItemDb) -> bool {
        self.base_data(items).stock
    }

    /// Equip slots of the base item.
    pub fn equip_slots(&self, items: &ItemDb) -> &'static [EquipSlot] {
        self.base_data(items).equip_slots()
    }

    /// A raw 0 reads as the base value. Every observable value is the same either way, so the blob keeps the raw
    /// field.
    pub fn current_slot_or_base(&self, items: &ItemDb) -> u8 {
        if self.current_slot == 0 {
            self.base_data(items).current_slot
        } else {
            self.current_slot
        }
    }

    /// A raw 0 reads as the base value.
    pub fn max_slot_or_base(&self, items: &ItemDb) -> u8 {
        if self.max_slot == 0 {
            self.base_data(items).max_slot
        } else {
            self.max_slot
        }
    }

    /// intentional (the client sees it): the hit refine bonus reads the DEF refine value, so it follows DEF.
    pub fn refine_hit(&self) -> u32 {
        self.refine_stats[REFINE_DEF]
    }

    /// intentional (the client sees it): the magic hit refine bonus reads the MDEF refine value.
    pub fn refine_mhit(&self) -> u32 {
        self.refine_stats[REFINE_MDEF]
    }

    /// A copy with slot 0. Everything except `slot` is copied (and `refine_bonus`, which `calc_refine_bonus`
    /// recomputes), so the stored blob does not change.
    pub fn clone_item(&self) -> Item {
        Item {
            slot: 0,
            refine_bonus: RefineBonus::default(),
            ..self.clone()
        }
    }

    /// Resets the per-instance stats, name, partner, refine, enhance and flag fields.
    pub fn clear(&mut self) {
        self.stats = [0; 32];
        self.sp_recover = 0;
        self.name.clear();
        self.partner_level = 0;
        self.partner_rebirth = 0;
        self.refine = 0;
        self.life_enhance = 0;
        self.power_enhance = 0;
        self.crit_enhance = 0;
        self.mag_enhance = 0;
        self.dye = 0;
        self.old = false;
        self.potential = false;
        self.potential_bonus = None;
        self.release = false;
    }

    /// Whether [`Item::reset_potential`] would act: potential, abilities not released, and the roll recorded (an
    /// older blob has none).
    pub fn can_reset_potential(&self) -> bool {
        self.potential && !self.release && self.potential_bonus.is_some_and(|(i, _)| usize::from(i) < self.stats.len())
    }

    /// Takes the potential enhance roll back out of `stats` and clears the potential flag, so the item can be
    /// potential-enhanced again. False, with nothing changed, when [`Item::can_reset_potential`] is false.
    pub fn reset_potential(&mut self) -> bool {
        if !self.can_reset_potential() {
            return false;
        }
        if let Some((i, v)) = self.potential_bonus.take() {
            self.stats[usize::from(i)] = self.stats[usize::from(i)].wrapping_sub(v);
        }
        self.potential = false;
        true
    }

    /// Refine bonuses from the refine stats and the first equip slot's coefficients. Leaves `refine_bonus`
    /// unchanged (stale) when `refine == 0` or the first slot has no coefficients; a refined non-equipment item is a
    /// no-op.
    pub fn calc_refine_bonus(&mut self, base: &ItemData) {
        if self.refine == 0 {
            return;
        }
        // sharp, enchanted, vitality, regeneration, lucky, dexterity, atk rate, matk rate, def, mdef
        let k: [u32; 10] = match base.equip_slots().first() {
            Some(EquipSlot::ChestAcce) => [1, 1, 15, 8, 1, 2, 2, 2, 1, 2],
            Some(EquipSlot::LeftHand | EquipSlot::RightHand) => [2, 2, 10, 5, 2, 3, 4, 4, 1, 1],
            Some(EquipSlot::UpperBody) => [1, 1, 20, 10, 1, 2, 2, 2, 2, 1],
            _ => return,
        };
        let r = |i: usize| self.refine_stats[i].wrapping_mul(k[i]) as i16; // wraps in u32, then truncates
        self.refine_bonus = RefineBonus {
            atk: r(0),
            matk: r(1),
            hp: r(2),
            hit: self.refine_hit() as i16,
            mhit: self.refine_mhit() as i16,
            recover: r(3),
            cri: r(4),
            spd: r(5),
            atkrate: r(6),
            matkrate: r(7),
            defrate: r(8),
            mdefrate: r(9),
        };
    }
}
