//! PC status calculation. The public entry points take the world where game state beyond the PC is needed and
//! return their results instead of filling out-parameters. The calculation itself is in pure functions over
//! `&mut ActorPc` + [`Env`] (the game state read from outside the PC), so it needs no `World`.

pub mod item;
pub mod stats;

use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::types::EquipSlot;
use lumeris_db::item::{Item, ItemTables};
use lumeris_db::status::Status;
use lumeris_lib::Packet;

use crate::world::World;
use crate::{content, pc as pc_unit, timed};

pub use item::enhance_bonus;
pub use stats::possession_stat_factor;

/// The configuration values the status calculation reads; `Default` holds the stock values.
#[derive(Debug, Clone)]
pub struct StatusCfg {
    pub speed: u16,
    /// intentional, client-visible: the `basePhysicDef` config tag never matches, so this stays 50.
    pub base_physic_def: u16,
    pub base_magic_def: u16,
    pub max_physic_def: u16,
    pub max_magic_def: u16,
    pub payload_rate: f32,
    pub volume_rate: f32,
}

impl Default for StatusCfg {
    fn default() -> Self {
        Self {
            speed: 410,
            base_physic_def: 50,
            base_magic_def: 50,
            max_physic_def: 90,
            max_magic_def: 90,
            payload_rate: 1.0,
            volume_rate: 1.0,
        }
    }
}

/// The PC's pet while riding.
#[derive(Debug, Clone, Default)]
pub struct RidePet {
    pub status: Status,
    pub speed: u16,
    pub max_hp: u32,
    pub max_mp: u32,
    pub max_sp: u32,
}

/// One PC possessing this PC's equipment, other than the PC itself.
#[derive(Debug, Clone, Default)]
pub struct Possessor {
    pub level: u8,
    pub status: Status,
}

/// The state outside the PC that the calculation reads.
#[derive(Debug, Clone, Default)]
pub struct Env {
    pub cfg: StatusCfg,
    pub ride_pet: Option<RidePet>,
    pub possessors: Vec<Possessor>,
    /// The account's GM level.
    pub gm_level: u8,
    /// The ring's member count, `None` without a ring.
    pub ring_members: Option<usize>,
    /// `CapacityBoost::factor` of the PC; values up to 1 change nothing.
    pub capacity_factor: f32,
    pub ep_double: bool,
    /// The "GoRiKi" passive value when the addition is present.
    pub goriki: Option<i32>,
}

/// The value stored under `name` in the passive addition `name`; `None` without the addition, 0 when the key is
/// absent.
fn passive_value(s: &Status, name: &str) -> Option<i32> {
    let a = s.additions.get(name)?;
    // a passive that is out for its own handler (a placeholder entry) reads 0; its end puts it back for `calc_status`
    Some(a.as_any().downcast_ref::<crate::combat::additions::Buff>().map_or(0, |b| b.core.var(name)))
}

/// The possessors of CHEST_ACCE, UPPER_BODY, RIGHT_HAND, LEFT_HAND in that order, without duplicates, resolved to
/// PCs in the world.
pub fn possessed_actors(w: &World, pc: ActorKey) -> Vec<ActorKey> {
    let Ok(p) = w.pc(pc) else { return Vec::new() };
    let mut out = Vec::new();
    for s in [
        EquipSlot::ChestAcce,
        EquipSlot::UpperBody,
        EquipSlot::RightHand,
        EquipSlot::LeftHand,
    ] {
        if let Some(k) = p
            .inventory
            .equipment(s)
            .and_then(|i| i.possessioned_actor)
            .and_then(|c| w.pc_by_char.get(&c))
            && !out.contains(k)
        {
            out.push(*k);
        }
    }
    out
}

impl StatusCfg {
    /// The installed config values.
    pub fn from_cfg() -> Self {
        let c = crate::config::cfg();
        Self {
            speed: c.speed,
            base_physic_def: c.base_physic_def,
            base_magic_def: c.base_magic_def,
            max_physic_def: c.max_physic_def,
            max_magic_def: c.max_magic_def,
            payload_rate: c.payload_rate,
            volume_rate: c.volume_rate,
        }
    }
}

/// Builds the [`Env`] of `pc` from the world.
pub fn env(w: &World, k: ActorKey) -> Env {
    let mut e = Env { cfg: StatusCfg::from_cfg(), ..Env::default() };
    let Ok(pc) = w.pc(k) else { return e };
    let now = chrono::Local::now().naive_local();
    e.ride_pet = pc
        .pet
        .and_then(|p| w.resolve(p))
        .and_then(|a| match &a.actor {
            Actor::Pet(p) if p.ride => Some(RidePet {
                status: (*p.status).clone(),
                speed: p.speed(),
                max_hp: p.max_hp,
                max_mp: p.max_mp,
                max_sp: p.max_sp,
            }),
            _ => None,
        });
    e.possessors = possessed_actors(w, k)
        .into_iter()
        .filter(|&o| o != k)
        .filter_map(|o| w.pc(o).ok())
        .map(|o| Possessor {
            level: o.level(),
            status: (*o.status).clone(),
        })
        .collect();
    e.gm_level = w
        .session_of(k)
        .and_then(|s| w.sessions.get(&s))
        .and_then(|s| s.account.as_ref())
        .map_or(0, |a| a.gm_level);
    e.ring_members = pc.ring_id.and_then(|r| w.social.rings.get(&r)).map(|r| r.members.len());
    e.capacity_factor = timed::CapacityBoost::factor(pc, now);
    e.ep_double = timed::EPDoubleBoost::is_active(pc, now);
    e.goriki = passive_value(&pc.status, "GoRiKi");
    e
}

/// Everything of [`calc_status`] after the equipment bonus: marionette, another paper, range, stats, payload. Pure.
pub fn calc_status_rest(pc: &mut ActorPc, env: &Env, t: &ItemTables) {
    item::calc_marionette_bonus(pc);
    item::calc_another_paper_bonus(pc, t);
    stats::calc_range(pc, &t.items);
    stats::calc_stats_rev(pc);
    stats::calc_pay_v(pc, env, &t.items);
    stats::calc_hpmpsp(pc, env);
    stats::calc_stats(pc, env, &t.items);
    let form = pc.form;
    pc.inventory.calc_payload_volume(form, &t.items);
}

/// Full status recalculation of a PC: equipment, iris cards, elements, demic chips, then [`calc_status_rest`].
pub fn calc_status(w: &mut World, pc: ActorKey) {
    let t = &gd().items;
    let iris_items: Vec<Item> = {
        let Ok(p) = w.pc_mut(pc) else { return };
        let packing = passive_value(&p.status, "Packing");
        item::calc_equip_bonus(p, t, packing)
    };
    // the iris card abilities only touch iris state, so running them after the item loop gives the same result.
    for i in &iris_items {
        content::iris::apply_card_abilities(w, pc, i);
    }
    content::iris::apply_res(w, pc);
    if let Some(sid) = w.session_of(pc) {
        // re-sends the elements through the 0x0222 handler, which ignores its packet.
        let _ = pc_unit::actor::on_player_elements(w, sid, &mut Packet::default());
    }
    content::dem::calc_demic_chips(w, pc);
    let env = env(w, pc);
    if let Ok(p) = w.pc_mut(pc) {
        calc_status_rest(p, &env, t);
    }
}

/// Recalculation after a skill effect: `calc_hpmpsp` + `calc_stats`.
pub fn calc_status_on_skill_effect(w: &mut World, pc: ActorKey) {
    let env = env(w, pc);
    if let Ok(p) = w.pc_mut(pc) {
        stats::calc_hpmpsp(p, &env);
        stats::calc_stats(p, &env, &gd().items.items);
    }
}

/// Recalculates the attack range.
pub fn calc_range(pc: &mut ActorPc) {
    stats::calc_range(pc, &gd().items.items);
}

/// Recalculates payload and volume capacity.
pub fn calc_pay_v(w: &mut World, pc: ActorKey) {
    let env = env(w, pc);
    if let Ok(p) = w.pc_mut(pc) {
        stats::calc_pay_v(p, &env, &gd().items.items);
    }
}

/// Recalculates max HP, MP and SP.
pub fn calc_hpmpsp(w: &mut World, pc: ActorKey) {
    let env = env(w, pc);
    if let Ok(p) = w.pc_mut(pc) {
        stats::calc_hpmpsp(p, &env);
    }
}

/// Bonus points needed to raise a stat from `cur` (the formula lives in `lumeris_db::status`).
pub fn required_bonus_point(cur: u16) -> u16 {
    lumeris_db::status::required_bonus_point(cur)
}

/// Total bonus points to raise a stat from `start` to `stat`.
pub fn total_bonus_point_for_stats(start: u16, stat: u16) -> u16 {
    lumeris_db::status::total_bonus_point_for_stats(start, stat)
}

/// Enhance bonus of `item` for `kind`.
pub fn get_enhance_bonus(item: &Item, kind: u8) -> i16 {
    enhance_bonus(item, kind)
}
