//! Pets, partners, possession and golems.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::NaiveDateTime;
use lumeris_db::actor::{ActorGolem, ActorPartner};
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, Inventory, Item, ItemDb};
use lumeris_db::partner::talk::TalkKind;
use lumeris_db::persist::PartnerRecord;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::partner as pk;
use crate::world::World;

pub mod golem;
pub mod managers;
pub mod marionette;
#[allow(clippy::module_inception)]
pub mod partner;
pub mod pc_view;
pub mod pet;
pub mod possession;
pub mod status;
pub mod tasks;

/// Partner per-session state.
#[derive(Debug, Default)]
pub struct PartnerSession {
    /// The owner's golem while the owner is online; spawned as `Actor::Golem` at logout.
    pub golem: Option<ActorGolem>,
    /// A golem was handed back at login; its result packets (none for a gatherer) go out at the next map-loaded.
    pub golem_results: Option<Vec<Vec<u8>>>,
}

/// Partner world state.
#[derive(Debug, Default)]
pub struct PartnerWorld {
    /// Write-through cache of partner records by apid: every save updates it and queues `save_partner`; a miss is
    /// loaded with `db_then`. Entries of a PC's partner items are dropped at logout.
    pub store: HashMap<u32, PartnerRecord>,
    /// Prefetches in flight, by (owner, item slot, item id): a repeat waits for the first, so one item never
    /// creates more than one record.
    pub loading: HashSet<(ActorKey, u32, u32)>,
}

/// Partner per-actor state.
#[derive(Debug, Default)]
pub struct PartnerActor {
    /// Golem actor: the offline owner's inventory snapshot that the sell listing reads and the golem task gathers
    /// into (its golem warehouse).
    pub owner_inventory: Option<Box<Inventory>>,
}

pub(crate) fn items() -> &'static ItemDb {
    &gd().items.items
}

pub fn now() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}

/// Millisecond tick counter (i32, wraps).
pub(crate) fn tick() -> i32 {
    chrono::Utc::now().timestamp_millis() as i32
}

pub(crate) fn sys(w: &mut World, sid: SessionId, text: &str) {
    crate::social::chat::send_system_text(w, sid, text);
}

pub(crate) fn sys_pc(w: &mut World, pc: ActorKey, text: &str) {
    if let Some(sid) = w.session_of(pc) {
        sys(w, sid, text);
    }
}

/// Replaces `{n}` placeholders with `args[n]` (the partner strings use no format specs).
pub(crate) fn fmt(tpl: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = tpl.to_owned();
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("{{{i}}}"), &a.to_string());
    }
    s
}

/// The PET equip item if it is a partner item (`is_partner`).
pub(crate) fn pet_item(w: &World, pc: ActorKey) -> Option<&Item> {
    let it = w.pc(pc).ok()?.inventory.equipment(EquipSlot::Pet)?;
    it.base_data(items()).item_type.is_partner().then_some(it)
}

/// The equipped PET item plus a live partner: (pc, partner, PET slot).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ctx {
    pub pc: ActorKey,
    pub partner: ActorKey,
    pub slot: u32,
}

pub(crate) fn gpet(w: &World, pc: ActorKey) -> Option<Ctx> {
    let slot = pet_item(w, pc)?.slot;
    let partner = w
        .pc(pc)
        .ok()?
        .partner
        .filter(|&k| partner_ref(w, k).is_some())?;
    Some(Ctx { pc, partner, slot })
}

pub(crate) fn gpet_sid(w: &World, sid: SessionId) -> Option<Ctx> {
    gpet(w, w.session_pc(sid).ok()?)
}

pub(crate) fn partner_ref(w: &World, k: ActorKey) -> Option<&ActorPartner> {
    w.resolve(k)?.actor.as_partner()
}

pub(crate) fn partner_mut(w: &mut World, k: ActorKey) -> Option<&mut ActorPartner> {
    w.resolve_mut(k)?.actor.as_partner_mut()
}

/// Records the owner's last action on its partner, which resets the partner's idle timer.
pub fn reset_partner_idle_timer(w: &mut World, pc: ActorKey) {
    let Some(k) = w.pc(pc).ok().and_then(|p| p.partner) else { return };
    if let Some(a) = partner_mut(w, k) {
        a.last_master_action_time = now();
    }
}

/// Takes the partner's AI out of `rt`, runs `f`, puts it back if the partner still resolves and has no AI again.
/// `None` when there is no AI or it is already taken out by an outer call (no re-entry).
pub fn with_partner_ai<R>(
    w: &mut World,
    k: ActorKey,
    f: impl FnOnce(&mut dyn crate::hooks::PartnerAi, &mut World) -> R,
) -> Option<R> {
    let mut ai = w.actor_rt_mut(k).ok()?.partner_ai.take()?;
    let r = f(ai.as_mut(), w);
    if let Ok(rt) = w.actor_rt_mut(k)
        && rt.partner_ai.is_none()
    {
        rt.partner_ai = Some(ai);
    }
    Some(r)
}

/// Path interrupt of a partner's AI (no-op without an AI or while it is taken out).
pub fn on_path_interrupt(w: &mut World, k: ActorKey) {
    with_partner_ai(w, k, |ai, w| ai.on_path_interrupt(w));
}

/// The summoned partner of `pc`.
pub(crate) fn summoned(w: &World, pc: ActorKey) -> Option<ActorKey> {
    w.pc(pc)
        .ok()?
        .partner
        .filter(|&k| partner_ref(w, k).is_some())
}

pub(crate) fn owner_info(w: &World, pc: Option<ActorKey>) -> Option<status::Owner> {
    let p = w.pc(pc?).ok()?;
    Some(status::Owner {
        level: p.level(),
        breeder: p.job == lumeris_db::global::PcJob::BREEDER,
    })
}

/// Recalculates the status of a spawned partner.
pub fn calc(w: &mut World, k: ActorKey) {
    let owner = partner_ref(w, k).and_then(|p| owner_info(w, p.owner));
    let Some(p) = partner_mut(w, k) else { return };
    if status::calc_partner_status(p, owner, items()) {
        let v = p.base.speed();
        p.base.set_speed(v); // re-sends the speed; only spawned partners get here
    }
}

/// Every partner save (row/equip/cube/AI) is one full `save_partner`.
pub(crate) fn save(w: &mut World, k: ActorKey) {
    if let Some(p) = partner_ref(w, k) {
        let rec = PartnerRecord::capture(p);
        save_record(w, rec);
    }
}

pub(crate) fn save_record(w: &mut World, rec: PartnerRecord) {
    if rec.row.apid == 0 {
        return;
    }
    w.partner.store.insert(rec.row.apid, rec.clone());
    let (apid, rec) = (rec.row.apid, Arc::new(rec));
    w.db.push_latest(
        "save_partner",
        u64::from(apid),
        Box::new(move |db| {
            let rec = rec.clone();
            Box::pin(async move { db.save_partner(&rec).await })
        }),
    );
}

/// Basic info, then detail info (which adds HP/MP/SP).
pub(crate) fn basic_detail(w: &mut World, sid: SessionId) {
    send_pet_basic_info(w, sid);
    send_pet_detail_info(w, sid);
}

/// Recalculates the PC's status and, with `info`, sends the player info.
pub(crate) fn pc_calc(w: &mut World, pc: ActorKey, info: bool) {
    crate::status_calc::calc_status(w, pc);
    if info && let Some(sid) = w.session_of(pc) {
        crate::pc::info::send_player_info(w, sid);
    }
}

/// Partner part of the logout sequence: ends the marionette, releases possessors, places the golem, then removes the
/// pet and the partner.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    let Ok(k) = w.session_pc(sid) else {
        return Ok(());
    };
    if w.pc(k)?.marionette.is_some() {
        marionette::deactivate(w, k, true);
    }
    possession::release_on_host_logout(w, k);
    let golem_logout = w.session(sid)?.golem_logout;
    if golem_logout && w.pc(k)?.possession_target == 0 {
        golem::place_golem(w, sid, k);
    }
    pet::delete_pet(w, k);
    if w.pc(k)?.partner.is_some() {
        partner::delete_partner(w, k);
    }
    // security: the capture unit leaves with its owner, so logging out leaves no ownerless unit on the map
    partner::delete_unit(w, k);
    let apids: Vec<u32> = w
        .pc(k)?
        .inventory
        .equipments()
        .iter()
        .flatten()
        .map(|i| i.actor_partner_id)
        .collect();
    for a in apids.into_iter().filter(|&a| a != 0) {
        w.partner.store.remove(&a);
    }
    Ok(())
}

/// Partner part of the map-loaded sequence: golem login results, then the pet or partner of the PET slot.
/// Not sent yet: the partner AI login whisper (needs a chat service) and the possession appearance.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    let Ok(k) = w.session_pc(sid) else {
        return Ok(());
    };
    // golem results held since login
    if let Some(r) = w.session_mut(sid).ok().and_then(|s| s.partner.golem_results.take()) {
        golem::send_login_results(w, sid, r);
    }
    managers::god_possession_resend(w, k);
    let Some(it) = w.pc(k)?.inventory.equipment(EquipSlot::Pet) else {
        return Ok(());
    };
    let (ty, slot) = (it.base_data(items()).item_type, it.slot);
    if ty == lumeris_db::item::ItemType::PET {
        pet::send_pet(w, k);
    } else if ty == lumeris_db::item::ItemType::PARTNER {
        partner::send_partner(w, k, slot);
        partner_talking(w, sid, TalkEvent::MASTERLOGIN, 100, 20000);
    }
    Ok(())
}

/// A partner dies: injury and mood loss (unless the owner has the no-injury boost), PET item durability loss, the
/// effect, then the partner is saved and removed.
pub fn partner_on_die(w: &mut World, partner: ActorKey) {
    if let Some(a) = w.resolve_mut(partner) {
        a.actor.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
    }
    crate::combat::additions::clear_task_addition(w, partner);
    let Some(owner) = partner_ref(w, partner).and_then(|p| p.owner) else {
        return;
    };
    // a fallen capture unit is a failed capture: the unit and its bonus go, the partner item and record are untouched
    if matches!(w.resolve(partner).map(|a| &a.actor), Some(lumeris_db::actor::Actor::PartnerUnit(_))) {
        if w.pc(owner).is_ok_and(|p| p.partner_unit == Some(partner)) {
            partner::deactivate_unit_mode(w, owner, false);
        }
        return;
    }
    let no_injury = w.pc(owner).is_ok_and(|p| crate::timed::boost::NoInjuryBoost::is_active(p, now()));
    use lumeris_db::actor::PlayerMode as M;
    let mood_kept = no_injury || w.pc(owner).is_ok_and(|p| matches!(p.mode(), M::ColiseumMode | M::KnightWar));
    if let Some(p) = partner_mut(w, partner)
        && !no_injury
    {
        p.is_injured = true;
        p.injury_start_time = Some(now());
        if p.mood > 0 && !mood_kept {
            p.mood -= 1;
        }
    }
    let name = partner_ref(w, partner)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    if let Ok(pc) = w.pc_mut(owner)
        && let Some(it) = pc.inventory.equipment_mut(EquipSlot::Pet)
    {
        // the item durability is the partner's mood
        if !mood_kept && it.durability != 0 {
            it.durability -= 1;
        }
        let slot = it.slot;
        crate::item::send_item_info(w, owner, slot, true);
        if let Some(tpl) = crate::l10n::strings().pet_friendly_down {
            sys_pc(w, owner, &fmt(tpl, &[&name]));
        }
        if let (Some(sid), Some(id)) = (
            w.session_of(owner),
            w.resolve(owner).map(|a| a.actor.actor_id.0),
        ) {
            let arg = crate::events::MapEventArgs::Effect(crate::events::EffectArg {
                actor_id: id,
                effect_id: 8044,
                ..Default::default()
            });
            crate::world::pc_view::on_show_effect(w, sid, owner, Some(&arg));
        }
        crate::item::equip::on_item_move(w, owner, slot, lumeris_db::item::ContainerType::Body as u8, 1, false);
    }
    save(w, partner);
    if w.pc(owner).is_ok_and(|p| p.partner == Some(partner)) {
        partner::delete_partner(w, owner);
    }
}

/// Partner talk events. An open newtype: the values are keys of the partner speech lookups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TalkEvent(pub u32);

impl TalkEvent {
    pub const SUMMONED: Self = Self(10000);
    pub const BATTLE: Self = Self(10002);
    pub const MASTERDEAD: Self = Self(10003);
    pub const NORMAL: Self = Self(10004);
    pub const MASTERDEBUFF: Self = Self(10006);
    pub const JOINPARTY: Self = Self(10007);
    pub const LEAVEPARTY: Self = Self(10008);
    pub const MASTEROVERWEIGHT: Self = Self(10009);
    pub const MASTERFIGHTING: Self = Self(10018);
    pub const MASTERLVUP: Self = Self(10019);
    pub const MASTERQUIT: Self = Self(10020);
    pub const MASTERSIT: Self = Self(10026);
    pub const MASTERRALEX: Self = Self(10027);
    pub const MASTERBOW: Self = Self(10028);
    pub const MASTERLOGIN: Self = Self(80101);
    pub const LVUP: Self = Self(80102);
    pub const EQUIP: Self = Self(80103);
    pub const EAT: Self = Self(80105);
    pub const EATREADY: Self = Self(80106);

    /// The talk kind of the event; MASTERDEBUFF / MASTEROVERWEIGHT have none.
    fn kind(self) -> Option<TalkKind> {
        use TalkKind as K;
        Some(match self {
            Self::SUMMONED => K::OnSummoned,
            Self::BATTLE => K::OnBattle,
            Self::MASTERDEAD => K::OnMasterDead,
            Self::NORMAL => K::OnNormal,
            Self::JOINPARTY => K::OnJoinParty,
            Self::LEAVEPARTY => K::OnLeaveParty,
            Self::MASTERFIGHTING => K::OnMasterFighting,
            Self::MASTERLVUP => K::OnMasterLevelUp,
            Self::MASTERQUIT => K::OnMasterQuit,
            Self::MASTERSIT => K::OnMasterSit,
            Self::MASTERRALEX => K::OnMasterRelax,
            Self::MASTERBOW => K::OnMasterBow,
            Self::MASTERLOGIN => K::OnMasterLogin,
            Self::LVUP => K::OnLevelUp,
            Self::EQUIP => K::OnEquip,
            Self::EAT => K::OnEat,
            Self::EATREADY => K::OnEatReady,
            _ => return None,
        })
    }
}

/// The owner attacks `target`: in an attacking AI mode the partner records a live monster target; the hate, start
/// and wake are the AI's.
pub fn partner_on_master_attack(w: &mut World, partner: ActorKey, target: ActorKey) {
    let Some(p) = partner_ref(w, partner) else {
        return;
    };
    let (mode, owner) = (p.ai_mode, p.owner);
    let live_mob = w
        .resolve(target)
        .is_some_and(|a| a.actor.as_mob().is_some() && a.actor.hp > 0);
    if !matches!(mode, 0 | 1 | 3..=7) || !live_mob {
        return;
    }
    if let Some(Ok(pc)) = owner.map(|o| w.pc_mut(o)) {
        pc.partner_target = Some(target);
    }
    with_partner_ai(w, partner, |ai, w| ai.on_master_attack(w, target));
}

/// The partner reacts to damage dealt to itself (called from `apply_damage`).
pub fn partner_on_attacked(w: &mut World, partner: ActorKey, attacker: ActorKey, damage: i32) {
    with_partner_ai(w, partner, |ai, w| ai.on_self_attacked(w, attacker, damage));
}

/// The owner's partner reacts to an attack on its master (called from the monster attack path).
pub fn partner_on_attacked_master(
    w: &mut World,
    partner: ActorKey,
    attacker: ActorKey,
    arg: &crate::events::SkillArg,
) {
    with_partner_ai(w, partner, |ai, w| ai.on_attack(w, attacker, arg));
}

/// Partner speech: a CHAT broadcast to the partner's viewers.
pub(crate) fn speak(w: &mut World, partner: ActorKey, msg: &str) {
    if msg.is_empty() {
        return;
    }
    let arg = crate::events::MapEventArgs::Chat(crate::events::ChatArg {
        content: msg.to_owned(),
        motion: lumeris_db::global::MotionType(0),
        r#loop: 0,
        emotion: 0,
        expression: 0,
    });
    crate::world::broadcast::broadcast(
        w,
        crate::events::EventType::Chat,
        Some(&arg),
        partner,
        false,
    );
}

/// Applies the named addition for `ms` ms through the addition factory.
pub(crate) fn add_other(w: &mut World, k: ActorKey, name: &str, ms: u64) {
    if let Some(a) = crate::combat::additions::factory::create(w, k, name, ms) {
        crate::combat::additions::apply(w, k, a);
    }
}

/// Partner speech for `kind`, with a `rate` percent chance; `delay_ms` sets a quiet period.
pub fn partner_talking(w: &mut World, sid: SessionId, kind: TalkEvent, rate: i32, delay_ms: i32) {
    use crate::combat::additions::has;
    let Ok(pc) = w.session_pc(sid) else { return };
    let Some(partner) = summoned(w, pc) else {
        return;
    };
    if w.rnd(0, 100) > rate {
        return;
    }
    let shut_up = has(w, partner, "PartnerShutUp");
    if shut_up && delay_ms != 0 {
        return;
    }
    if kind != TalkEvent::NORMAL {
        if delay_ms > 0 && !shut_up {
            add_other(w, partner, "PartnerShutUp", delay_ms as u64);
        }
        // intentional: an existing NotAtFreeTime is not refreshed
        if !has(w, partner, "NotAtFreeTime") {
            add_other(w, partner, "NotAtFreeTime", 50000);
        }
    }
    // a missing PET item returns
    let Some(item_id) = w
        .pc(pc)
        .ok()
        .and_then(|p| p.inventory.equipment(EquipSlot::Pet))
        .map(|i| i.id)
    else {
        return;
    };
    let pid = partner_ref(w, partner).map_or(0, |p| p.partner_id);
    let lines = kind
        .kind()
        .map(|k| gd().partners.get_partner_talks(pid).get(k))
        .unwrap_or(&[]);
    let line = match lines.len() {
        0 => None,
        1 => Some(&lines[0]),
        // the draw includes `n`; `idx == n` is clamped to the last line
        n => lines.get(usize::try_from(w.rnd(0, i32::try_from(n).unwrap_or(i32::MAX))).unwrap_or(0).min(n - 1)),
    };
    if let Some(l) = line {
        let name = w.pc(pc).map(|p| p.name.clone()).unwrap_or_default();
        // intentional: plain replace, also inside words
        let msg = l.replace("name", &name);
        speak(w, partner, &msg);
    }
    w.send(sid, pk::send_talk(item_id, kind.0));
}

/// Sends the partner's basic info.
pub fn send_pet_basic_info(w: &mut World, sid: SessionId) {
    let Some(c) = gpet_sid(w, sid) else { return };
    let Some(p) = partner_ref(w, c.partner) else {
        return;
    };
    let lv = p.level();
    let (bexp, next) = crate::combat::partner_exp::lv_exp_bounds(lv, p.rebirth);
    let b = pk::InfoBasic {
        slot: c.slot,
        level: lv,
        exp_pct: status::exp_pct(p.exp, bexp, next),
        rebirth: p.rebirth,
        // the window shows the base rank plus the earned rank; the rank checks use the earned one
        rank: p.rank.wrapping_add(p.base_data.as_ref().map_or(0, |d| d.base_rank as u8)),
        reliability: p.reliability,
        uprate: p.reliability_up_rate,
        next_feed: feed_remaining(p),
        ai_mode: p.ai_mode,
        custom_ai2: p.custom_ai2_unlocked,
        slots1: p.ai_slot_count,
        slots2: p.ai_slot_count_2,
        perk_point: p.perk_point,
        perks: [p.perk0, p.perk1, p.perk2, p.perk3, p.perk4, p.perk5],
        weapon: p.equipments.get(&0).map_or(0, |i| i.id),
        armor: p.equipments.get(&1).map_or(0, |i| i.id),
    };
    w.send(sid, pk::info_basic(&b));
}

/// Whole seconds until the next feed, 0 if past.
pub(crate) fn feed_remaining(p: &ActorPartner) -> u32 {
    let s = (p.next_feed_time - now()).num_seconds();
    s.clamp(0, i64::from(u32::MAX)) as u32
}

/// Sends the partner's detail info, then HP/MP/SP.
pub fn send_pet_detail_info(w: &mut World, sid: SessionId) {
    let Some(c) = gpet_sid(w, sid) else { return };
    let Some(p) = partner_ref(w, c.partner) else {
        return;
    };
    let b = pk::info_detail(c.slot, p);
    w.send(sid, b);
    send_partner_hpmpsp(w, sid);
}

/// Sends the partner's HP/MP/SP.
pub fn send_partner_hpmpsp(w: &mut World, sid: SessionId) {
    let Some(c) = gpet_sid(w, sid) else { return };
    let Some(p) = partner_ref(w, c.partner) else {
        return;
    };
    let b = pk::hpmpsp(
        p.actor_id.0,
        [p.hp, p.mp, p.sp],
        [p.max_hp, p.max_mp, p.max_sp],
    );
    w.send(sid, b);
}

/// Recalculates the partner, then sends detail info, HP/MP/SP and basic info.
pub fn send_pet_info(w: &mut World, sid: SessionId) {
    let Some(c) = gpet_sid(w, sid) else { return };
    calc(w, c.partner);
    send_pet_detail_info(w, sid);
    send_pet_basic_info(w, sid);
}
