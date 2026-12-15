//! The timed-window pattern and the 13 per-character boost helpers.

use chrono::{NaiveDateTime, TimeDelta};
use lumeris_db::actor::ActorPc;
use lumeris_db::actor::vars::VarHolder;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;

use crate::combat::additions::boost;
use crate::hooks::StatDeltas;
use crate::ids::SessionId;
use crate::packets::timed as P;
use crate::world::World;

/// The stored expiry layout: four-digit year, then two-digit month, day, hour, minute and second.
pub const FMT: &str = "%Y-%m-%d %H:%M:%S";

/// Parses a stored expiry: exactly the [`FMT`] layout, two-digit fields, no surrounding spaces.
pub fn parse_time(s: &str) -> Option<NaiveDateTime> {
    let b = s.as_bytes();
    let layout_ok = b.len() == 19
        && b.iter().enumerate().all(|(i, &c)| match i {
            4 | 7 => c == b'-',
            10 => c == b' ',
            13 | 16 => c == b':',
            _ => c.is_ascii_digit(),
        });
    layout_ok.then(|| NaiveDateTime::parse_from_str(s, FMT).ok()).flatten()
}

/// The expiry stored under `key`: "" or unparsable -> None.
pub fn expiry(c_str: &VarHolder<String>, key: &str) -> Option<NaiveDateTime> {
    parse_time(&c_str[key])
}

/// Active while `now <= expiry`.
pub fn is_active(c_str: &VarHolder<String>, key: &str, now: NaiveDateTime) -> bool {
    expiry(c_str, key).is_some_and(|e| now <= e)
}

/// Whole seconds until expiry (truncated), 0 when expired, capped at `u32::MAX`.
pub fn remaining_secs(c_str: &VarHolder<String>, key: &str, now: NaiveDateTime) -> u32 {
    let Some(e) = expiry(c_str, key) else {
        return 0;
    };
    let secs = (e - now).as_seconds_f64();
    if secs <= 0.0 { 0 } else { secs.min(f64::from(u32::MAX)) as u32 }
}

/// Starts a window: expiry = now + minutes, formatted to the second (so the panel then shows `M*60 - 1`).
pub fn start_window(c_str: &mut VarHolder<String>, key: &str, now: NaiveDateTime, minutes: u32) {
    if let Some(e) = now.checked_add_signed(TimeDelta::minutes(i64::from(minutes))) {
        c_str[key] = e.format(FMT).to_string();
    }
}

/// One boost window: its `c_str` expiry key and `c_int` item key.
#[derive(Debug, Clone, Copy)]
pub struct Window {
    pub expiry: &'static str,
    pub item: &'static str,
}

impl Window {
    pub fn is_active(self, pc: &ActorPc, now: NaiveDateTime) -> bool {
        is_active(&pc.c_str, self.expiry, now)
    }
    pub fn remaining_secs(self, pc: &ActorPc, now: NaiveDateTime) -> u32 {
        remaining_secs(&pc.c_str, self.expiry, now)
    }
    pub fn expiry_at(self, pc: &ActorPc) -> Option<NaiveDateTime> {
        expiry(&pc.c_str, self.expiry)
    }
    /// The item that started the window: `c_int[item]` as u32.
    pub fn item_id(self, pc: &ActorPc) -> u32 {
        pc.c_int[self.item] as u32
    }
}

const fn win(expiry: &'static str, item: &'static str) -> Window {
    Window { expiry, item }
}

/// EXP boost (base and job windows).
pub const EXP_BASE: Window = win("ExpBoostBaseExpiry", "ExpBoostBaseItem");
pub const EXP_JOB: Window = win("ExpBoostJobExpiry", "ExpBoostJobItem");
/// Stat boost of an item that raises stats of more than one kind below (or an unknown item).
pub const STAT: Window = win("StatBoostExpiry", "StatBoostItem");
/// Max HP, MP and SP boosts, and the STR/VIT, MAG/INT and DEX/AGI books: each kind runs beside the others.
pub const MAX_HP: Window = win("MaxHpBoostExpiry", "MaxHpBoostItem");
pub const MAX_MP: Window = win("MaxMpBoostExpiry", "MaxMpBoostItem");
pub const MAX_SP: Window = win("MaxSpBoostExpiry", "MaxSpBoostItem");
pub const STR_BOOK: Window = win("StrBookBoostExpiry", "StrBookBoostItem");
pub const MAG_BOOK: Window = win("MagBookBoostExpiry", "MagBookBoostItem");
pub const SPD_BOOK: Window = win("SpdBookBoostExpiry", "SpdBookBoostItem");

/// Every stat window with its addition name, so the windows do not replace each other's buff.
const STAT_KINDS: [(Window, &str); 7] = [
    (STAT, "StatBoost"),
    (MAX_HP, "MaxHpBoost"),
    (MAX_MP, "MaxMpBoost"),
    (MAX_SP, "MaxSpBoost"),
    (STR_BOOK, "StrBookBoost"),
    (MAG_BOOK, "MagBookBoost"),
    (SPD_BOOK, "SpdBookBoost"),
];

/// The window a stat boost item runs in: the one kind its item row raises (max HP, max MP, max SP, STR/VIT,
/// MAG/INT or DEX/AGI), else [`STAT`].
pub fn stat_window(item: u32) -> Window {
    let Some(d) = gd().items.items.get(item) else { return STAT };
    let kinds = [
        (d.hp != 0, MAX_HP),
        (d.mp != 0, MAX_MP),
        (d.sp != 0, MAX_SP),
        (d.str != 0 || d.vit != 0, STR_BOOK),
        (d.mag != 0 || d.int != 0, MAG_BOOK),
        (d.dex != 0 || d.agi != 0, SPD_BOOK),
    ];
    let mut raised = kinds.iter().filter(|k| k.0);
    match (raised.next(), raised.next()) {
        (Some(&(_, win)), None) => win,
        _ => STAT,
    }
}

fn stat_addition(w: Window) -> &'static str {
    STAT_KINDS.iter().find(|k| k.0.expiry == w.expiry).map_or("StatBoost", |k| k.1)
}
/// Capacity boost.
pub const CAPACITY: Window = win("CapacityBoostExpiry", "CapacityBoostItem");
/// Move speed boost.
pub const SPEED: Window = win("SpeedBoostExpiry", "SpeedBoostItem");
/// Cast speed boost.
pub const CAST_SPEED: Window = win("CastSpeedBoostExpiry", "CastSpeedBoostItem");
/// Drop boost.
pub const DROP: Window = win("DropBoostExpiry", "DropBoostItem");
/// Trust boost.
pub const TRUST: Window = win("TrustBoostExpiry", "TrustBoostItem");
/// EP boost.
pub const EP: Window = win("EPBoostExpiry", "EPBoostItem");
/// EP double boost.
pub const EP_DOUBLE: Window = win("EPDoubleBoostExpiry", "EPDoubleBoostItem");
/// Veggie boost.
pub const VEGGIE: Window = win("VeggieBoostExpiry", "VeggieBoostItem");
/// No-injury boost.
pub const NO_INJURY: Window = win("NoInjuryBoostExpiry", "NoInjuryBoostItem");
/// Warp key rental.
pub const WARP_KEY: Window = win("WarpKeyRentalExpiry", "WarpKeyRentalItem");
/// DEMIC customise: a DEMIC page reset costs no EP (`content::dem::on_dem_demic_initialize`).
pub const DEMIC_FREE: Window = win("DemicFreeExpiry", "DemicFreeItem");
/// Cost Limit Addition alpha and beta: the extra DEMIC pages (`content::dem::ALPHA_PAGE` / `BETA_PAGE`).
pub const COST_LIMIT_ALPHA: Window = win("CostLimitAlphaExpiry", "CostLimitAlphaItem");
pub const COST_LIMIT_BETA: Window = win("CostLimitBetaExpiry", "CostLimitBetaItem");
/// Customize Anywhere: a DEM can call the Customization Room functions from any map (`/customize`).
pub const CUSTOMIZE_ANYWHERE: Window = win("CustomizeAnywhereExpiry", "CustomizeAnywhereItem");
/// Pirate Sonar: fishing spawns no Evil Fish and catches treasure chests more often (`concrete::fish`).
pub const PIRATE_SONAR: Window = win("PirateSonarExpiry", "PirateSonarItem");
/// Additional Needle +1: each fishing catch gives twice the count.
pub const ADDITIONAL_NEEDLE: Window = win("AdditionalNeedleExpiry", "AdditionalNeedleItem");
/// Golem Gathering Permission: the PC may give its golem a gather task (`partner::golem::set_golem_type`).
pub const GOLEM_GATHER: Window = win("GolemGatherPermitExpiry", "GolemGatherPermitItem");
/// No Morg Fuel: the character's flying garden takes off without burning Morgan charcoal (the helm script).
pub const NO_FUEL: Window = win("NoFuelExpiry", "NoFuelItem");

/// Abyss Jewel: more AM points from defeated abyss monsters. One window for the small, medium and large jewel; it
/// ends at logout ([`clear_am_boost`]).
pub const AM_JEWEL: Window = win("AmJewelExpiry", "AmJewelItem");

/// Wind Guardian: the PC takes `WindGuardianRate` percent less damage ([`wind_guardian_cut`]).
pub const WIND_GUARDIAN: Window = win("WindGuardianExpiry", "WindGuardianItem");
/// Hyper Mana Guardian: a death in the Dominion world costs no EXP (`combat::penalty::death_penalty`).
pub const MANA_GUARDIAN: Window = win("ManaGuardianExpiry", "ManaGuardianItem");

/// The damage PC `k` takes after its Wind Guardian cut; damage at or below 0 (a heal) and other actors pass.
pub fn wind_guardian_cut(w: &World, k: ActorKey, damage: i32) -> i32 {
    if damage <= 0 {
        return damage;
    }
    let Ok(pc) = w.pc(k) else { return damage };
    if !WIND_GUARDIAN.is_active(pc, chrono::Local::now().naive_local()) {
        return damage;
    }
    let rate = i64::from(pc.c_int["WindGuardianRate"].clamp(0, 100));
    // the product of an i32 and at most 100, back in range after the division
    (i64::from(damage) * (100 - rate) / 100) as i32
}

/// Abyss Jewel AM gain: `factor` is `1 + rate / 100` while active.
pub struct AmBoost;
impl AmBoost {
    pub fn factor(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        rate_factor(pc, AM_JEWEL, "AmJewelRate", now)
    }
}

/// Logout step: the Abyss Jewel window does not outlive the session.
pub fn clear_am_boost(pc: &mut ActorPc) {
    pc.c_str[AM_JEWEL.expiry] = String::new();
    pc.c_int[AM_JEWEL.item] = 0;
    pc.c_int["AmJewelRate"] = 0;
}

/// Field regen window keys per resource `r`: `FieldRegenExpiry{r}` / `FieldRegenItem{r}`.
fn field_regen_keys(r: i32) -> (String, String) {
    (format!("FieldRegenExpiry{r}"), format!("FieldRegenItem{r}"))
}

/// `1.0 + rate / 100.0` (f32) while active, else 1.
fn rate_factor(pc: &ActorPc, w: Window, rate: &str, now: NaiveDateTime) -> f32 {
    if w.is_active(pc, now) { 1.0 + pc.c_int[rate] as f32 / 100.0 } else { 1.0 }
}

/// `rate / 100.0` (f32) while active, else 0 (`EPBoost`, `VeggieBoost`).
fn rate_fraction(pc: &ActorPc, w: Window, rate: &str, now: NaiveDateTime) -> f32 {
    if w.is_active(pc, now) { pc.c_int[rate] as f32 / 100.0 } else { 0.0 }
}

/// EXP boost queries.
pub struct ExpBoost;
impl ExpBoost {
    /// Base / job window active (used by the EXP Boost item scripts).
    pub fn base_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        EXP_BASE.is_active(pc, now)
    }
    pub fn job_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        EXP_JOB.is_active(pc, now)
    }
    pub fn base_factor(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        rate_factor(pc, EXP_BASE, "ExpBoostBaseRate", now)
    }
    /// The EXP boost also raises job EXP, and adds to a job EXP boost running at the same time.
    pub fn job_factor(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        rate_factor(pc, EXP_BASE, "ExpBoostBaseRate", now) + rate_factor(pc, EXP_JOB, "ExpBoostJobRate", now) - 1.0
    }
}

/// Drop boost: `factor` is `1 + rate / 100` while active.
pub struct DropBoost;
impl DropBoost {
    pub fn is_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        DROP.is_active(pc, now)
    }
    pub fn factor(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        rate_factor(pc, DROP, "DropBoostRate", now)
    }
}

/// Trust boost: `c_int["TrustBoostMult"]` holds the multiplier x100; 1 when inactive or not positive.
pub struct TrustBoost;
impl TrustBoost {
    pub fn multiplier(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        let m = pc.c_int["TrustBoostMult"];
        if !TRUST.is_active(pc, now) || m <= 0 { 1.0 } else { m as f32 / 100.0 }
    }
}

/// Veggie boost factor. Fraction, 0 when inactive.
pub struct VeggieBoost;
impl VeggieBoost {
    pub fn factor(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        rate_fraction(pc, VEGGIE, "VeggieBoostRate", now)
    }
}

/// EP boost factor. Fraction, 0 when inactive.
pub struct EPBoost;
impl EPBoost {
    pub fn factor(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        rate_fraction(pc, EP, "EPBoostRate", now)
    }
    /// `base` EP raised by the boost (greeting and quest completion): `base * (1 + factor)` in f32, widened to f64
    /// only for the rounding (half to even).
    pub fn gain(pc: &ActorPc, base: u32, now: NaiveDateTime) -> u32 {
        f64::from(base as f32 * (1.0 + Self::factor(pc, now))).round_ties_even() as u32
    }
}

/// Capacity boost: `factor` is `1 + rate / 100` while active.
pub struct CapacityBoost;
impl CapacityBoost {
    pub fn is_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        CAPACITY.is_active(pc, now)
    }
    pub fn factor(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        rate_factor(pc, CAPACITY, "CapacityBoostRate", now)
    }
}

/// EP double boost window.
pub struct EPDoubleBoost;
impl EPDoubleBoost {
    pub fn is_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        EP_DOUBLE.is_active(pc, now)
    }
}

/// No-injury boost window.
pub struct NoInjuryBoost;
impl NoInjuryBoost {
    pub fn is_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        NO_INJURY.is_active(pc, now)
    }
}

/// Warp key rental window.
pub struct WarpKeyRental;
impl WarpKeyRental {
    pub fn is_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        WARP_KEY.is_active(pc, now)
    }
}

/// DEMIC customise window.
pub struct DemicFree;
impl DemicFree {
    pub fn is_active(pc: &ActorPc, now: NaiveDateTime) -> bool {
        DEMIC_FREE.is_active(pc, now)
    }
}

/// Addition lifetime for `remaining` seconds, in u64 ms: always the full remaining time, so a boost with more than
/// ~24.8 days left (past `i32::MAX` ms) still gets a timed addition.
fn lifetime_ms(remaining: u32) -> u64 {
    u64::from(remaining) * 1000
}

/// Arms "StatBoost" with the item row's deltas while the stat window is active.
pub fn apply_stat_boost(w: &mut World, k: ActorKey, now: NaiveDateTime) {
    apply_stat_window(w, k, STAT, now);
}

/// Arms the buff of stat window `win` with its item row's deltas while the window is active.
fn apply_stat_window(w: &mut World, k: ActorKey, win: Window, now: NaiveDateTime) {
    let Ok(pc) = w.pc(k) else { return };
    let item = win.item_id(pc);
    if !win.is_active(pc, now) || item == 0 {
        return;
    }
    let Some(d) = gd().items.items.get(item) else {
        return;
    };
    let deltas = StatDeltas {
        str: d.str,
        vit: d.vit,
        mag: d.mag,
        int: d.int,
        dex: d.dex,
        agi: d.agi,
        hp: d.hp,
        mp: d.mp,
        sp: d.sp,
    };
    let lt = lifetime_ms(win.remaining_secs(pc, now));
    if lt > 0 {
        boost::named_stat_boost(w, k, stat_addition(win), lt, deltas);
    }
}

/// Arms a plain "CapacityBoost" buff while the window is active.
pub fn apply_capacity_boost(w: &mut World, k: ActorKey, now: NaiveDateTime) {
    let Ok(pc) = w.pc(k) else { return };
    let lt = lifetime_ms(CAPACITY.remaining_secs(pc, now));
    if CAPACITY.is_active(pc, now) && lt > 0 {
        boost::recalc_buff(w, k, "CapacityBoost", lt);
    }
}

/// Arms the move speed boost (`SpeedBoostDelta`) while the window is active.
pub fn apply_speed_boost(w: &mut World, k: ActorKey, now: NaiveDateTime) {
    let Ok(pc) = w.pc(k) else { return };
    let delta = pc.c_int["SpeedBoostDelta"];
    let lt = lifetime_ms(SPEED.remaining_secs(pc, now));
    if SPEED.is_active(pc, now) && delta != 0 && lt > 0 {
        boost::speed_boost(w, k, lt, delta);
    }
}

/// Arms the cast speed boost (`CastSpeedBoostRate`) while the window is active.
pub fn apply_cast_speed_boost(w: &mut World, k: ActorKey, now: NaiveDateTime) {
    let Ok(pc) = w.pc(k) else { return };
    let rate = pc.c_int["CastSpeedBoostRate"];
    let lt = lifetime_ms(CAST_SPEED.remaining_secs(pc, now));
    if CAST_SPEED.is_active(pc, now) && rate != 0 && lt > 0 {
        boost::cast_speed_boost(w, k, lt, rate);
    }
}

/// Arms the field regen of `resource` while its window is active.
pub fn apply_field_regen(w: &mut World, k: ActorKey, resource: i32, now: NaiveDateTime) {
    let Ok(pc) = w.pc(k) else { return };
    let (exp, _) = field_regen_keys(resource);
    let lt = lifetime_ms(remaining_secs(&pc.c_str, &exp, now));
    if is_active(&pc.c_str, &exp, now) && lt > 0 {
        boost::field_regen(w, k, lt, resource);
    }
}

/// Sends the item boost panel; also sent when `secs` is 0.
fn panel(w: &mut World, sid: SessionId, item: u32, secs: u32, expiry: &str) {
    let mut pkt = P::item_boost_panel(item, secs);
    // the client keeps one icon per slot: each window gets its own, or a second boost replaces the first icon
    pkt[2..6].copy_from_slice(&slot_of(expiry).to_be_bytes());
    w.send(sid, pkt);
}

/// The icon slot of the partner trail panel (`partner::managers`), after the windows here.
pub const PARTNER_TRAIL_SLOT: u32 = 23;
/// The icon slot of the DEMIC customise window, after the partner trail.
const DEMIC_FREE_SLOT: u32 = 24;
/// The icon slots of the Cost Limit Addition alpha and beta windows.
const COST_LIMIT_ALPHA_SLOT: u32 = 25;
const COST_LIMIT_BETA_SLOT: u32 = 26;
/// The icon slot of the Customize Anywhere window.
const CUSTOMIZE_ANYWHERE_SLOT: u32 = 27;
/// The icon slots of the Pirate Sonar and Additional Needle windows.
const PIRATE_SONAR_SLOT: u32 = 28;
const ADDITIONAL_NEEDLE_SLOT: u32 = 29;
/// The icon slot of the Golem Gathering Permission window.
const GOLEM_GATHER_SLOT: u32 = 30;
/// The icon slot of the No Morg Fuel window.
const NO_FUEL_SLOT: u32 = 31;
/// The icon slot of the Abyss Jewel window.
const AM_JEWEL_SLOT: u32 = 32;
/// The icon slots of the Wind Guardian and Hyper Mana Guardian windows.
const WIND_GUARDIAN_SLOT: u32 = 33;
const MANA_GUARDIAN_SLOT: u32 = 34;

/// Icon slot of a window: 1..=19 for [`SLOTS`], 20..=22 for the HP, MP and SP field regen, else 0.
fn slot_of(expiry: &str) -> u32 {
    if let Some(i) = SLOTS.iter().position(|w| w.expiry == expiry) {
        return i as u32 + 1;
    }
    if expiry == DEMIC_FREE.expiry {
        return DEMIC_FREE_SLOT;
    }
    if expiry == COST_LIMIT_ALPHA.expiry {
        return COST_LIMIT_ALPHA_SLOT;
    }
    if expiry == COST_LIMIT_BETA.expiry {
        return COST_LIMIT_BETA_SLOT;
    }
    if expiry == CUSTOMIZE_ANYWHERE.expiry {
        return CUSTOMIZE_ANYWHERE_SLOT;
    }
    if expiry == PIRATE_SONAR.expiry {
        return PIRATE_SONAR_SLOT;
    }
    if expiry == ADDITIONAL_NEEDLE.expiry {
        return ADDITIONAL_NEEDLE_SLOT;
    }
    if expiry == GOLEM_GATHER.expiry {
        return GOLEM_GATHER_SLOT;
    }
    if expiry == NO_FUEL.expiry {
        return NO_FUEL_SLOT;
    }
    if expiry == AM_JEWEL.expiry {
        return AM_JEWEL_SLOT;
    }
    if expiry == WIND_GUARDIAN.expiry {
        return WIND_GUARDIAN_SLOT;
    }
    if expiry == MANA_GUARDIAN.expiry {
        return MANA_GUARDIAN_SLOT;
    }
    match expiry.strip_prefix("FieldRegenExpiry").and_then(|r| r.parse::<u32>().ok()) {
        Some(r @ 0..=2) => 20 + r,
        _ => 0,
    }
}

const SLOTS: [Window; 19] = [
    EXP_BASE, EXP_JOB, DROP, EP, VEGGIE, TRUST, NO_INJURY, EP_DOUBLE, CAPACITY, SPEED, STAT, CAST_SPEED, WARP_KEY, MAX_HP,
    MAX_MP, MAX_SP, STR_BOOK, MAG_BOOK, SPD_BOOK,
];

type ArmFn = dyn Fn(&mut World, ActorKey, NaiveDateTime);

/// The common body of the boost script commands: start the window (expiry, `c_int`s), arm, then the panel with the
/// remaining seconds of `exp`. An unresolved PC or one without a client is a no-op, not a script error.
#[allow(clippy::too_many_arguments)]
fn give(
    w: &mut World,
    k: ActorKey,
    now: NaiveDateTime,
    minutes: u32,
    item: u32,
    windows: &[(&str, &str)],
    ints: &[(&str, i32)],
    arm: Option<&ArmFn>,
) -> Option<SessionId> {
    let sid = w.session_of(k)?;
    let pc = w.pc_mut(k).ok()?;
    for &(exp, item_key) in windows {
        start_window(&mut pc.c_str, exp, now, minutes);
        pc.c_int[item_key] = item as i32;
    }
    for &(key, v) in ints {
        pc.c_int[key] = v;
    }
    if let Some(arm) = arm {
        arm(w, k, now);
    }
    let secs = w.pc(k).map_or(0, |pc| remaining_secs(&pc.c_str, windows[0].0, now));
    panel(w, sid, item, secs, windows[0].0);
    Some(sid)
}

fn pair(w: Window) -> (&'static str, &'static str) {
    (w.expiry, w.item)
}

/// Script command: starts the veggie boost.
pub fn give_veggie_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(VEGGIE)], &[("VeggieBoostRate", rate as i32)], None);
}

/// Script command: starts the trust boost.
pub fn give_trust_boost(w: &mut World, k: ActorKey, item: u32, mult: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(TRUST)], &[("TrustBoostMult", mult as i32)], None);
}

/// Script command: starts the no-injury boost.
pub fn give_no_injury_boost(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(NO_INJURY)], &[], None);
}

/// Script command: starts the EP double boost; panel, then `calc_status` and `send_player_info`.
pub fn give_ep_double_boost(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    if let Some(sid) = give(w, k, now, minutes, item, &[pair(EP_DOUBLE)], &[], None) {
        crate::status_calc::calc_status(w, k);
        crate::pc::info::send_player_info(w, sid);
    }
}

/// Script command: starts and arms the capacity boost.
pub fn give_capacity_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    let ints = [("CapacityBoostRate", rate as i32)];
    give(w, k, now, minutes, item, &[pair(CAPACITY)], &ints, Some(&apply_capacity_boost));
}

/// Script command: starts the Abyss Jewel window; a second jewel replaces the running one (rate and time).
pub fn give_am_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(AM_JEWEL)], &[("AmJewelRate", rate as i32)], None);
}

/// Script command: starts the warp key rental.
pub fn give_warp_key_rental(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(WARP_KEY)], &[], None);
}

/// Script command: starts the DEMIC customise window.
pub fn give_demic_free(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(DEMIC_FREE)], &[], None);
}

/// Script command: starts the Customize Anywhere window, or adds `minutes` to the one still running.
pub fn give_customize_anywhere(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    extend(w, k, CUSTOMIZE_ANYWHERE, item, minutes, now);
}

/// Script command: starts the Pirate Sonar (`needle` false) or Additional Needle window, or adds `minutes` to the
/// one still running.
pub fn give_fishing_boost(w: &mut World, k: ActorKey, item: u32, needle: bool, minutes: u32, now: NaiveDateTime) {
    extend(w, k, if needle { ADDITIONAL_NEEDLE } else { PIRATE_SONAR }, item, minutes, now);
}

/// Script command: starts the Golem Gathering Permission, or adds `minutes` to the one still running. The time runs
/// while logged out (a stored expiry).
pub fn give_golem_gather_permit(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    extend(w, k, GOLEM_GATHER, item, minutes, now);
}

/// Script command: starts the No Morg Fuel window, or adds `minutes` to the one still running. The time runs while
/// logged out (a stored expiry) and covers only this character.
pub fn give_no_fuel(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    extend(w, k, NO_FUEL, item, minutes, now);
}

/// Script command: starts the Wind Guardian window with a damage cut of `rate` percent, replacing a running one.
pub fn give_wind_guardian(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(WIND_GUARDIAN)], &[("WindGuardianRate", rate as i32)], None);
}

/// Script command: starts the Hyper Mana Guardian window, or adds `minutes` to the one still running.
pub fn give_mana_guardian(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    extend(w, k, MANA_GUARDIAN, item, minutes, now);
}

/// Starts `win`, or adds `minutes` to it while it still runs, then sends its panel.
fn extend(w: &mut World, k: ActorKey, win: Window, item: u32, minutes: u32, now: NaiveDateTime) {
    let Ok(pc) = w.pc_mut(k) else { return };
    // a running window is extended from its end, so a second item never cuts time off
    let from = win.expiry_at(pc).filter(|&e| e > now).unwrap_or(now);
    start_window(&mut pc.c_str, win.expiry, from, minutes);
    pc.c_int[win.item] = item as i32;
    let secs = win.remaining_secs(pc, now);
    // the window is saved even without a session: the item is already taken
    if let Some(sid) = w.session_of(k) {
        panel(w, sid, item, secs, win.expiry);
    }
}

/// Script command: opens the extra DEMIC page alpha (`beta` false) or beta for `minutes`.
pub fn give_cost_limit(w: &mut World, k: ActorKey, item: u32, beta: bool, minutes: u32, now: NaiveDateTime) {
    let win = if beta { COST_LIMIT_BETA } else { COST_LIMIT_ALPHA };
    give(w, k, now, minutes, item, &[pair(win)], &[], None);
}

/// Script commands for the stat and max HP/MP/SP boosts: starts and arms the stat boost (the stat name and value
/// are ignored; the item row gives the deltas).
pub fn give_stat_boost(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    let win = stat_window(item);
    let arm = move |w: &mut World, k: ActorKey, now: NaiveDateTime| apply_stat_window(w, k, win, now);
    give(w, k, now, minutes, item, &[pair(win)], &[], Some(&arm));
}

/// Script command: starts the EP boost.
pub fn give_ep_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(EP)], &[("EPBoostRate", rate as i32)], None);
}

/// Script command: starts both EXP windows, one panel with the base remaining time.
pub fn give_exp_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    // its own window, so a job EXP boost can run beside it (`ExpBoost::job_factor` adds both)
    give(w, k, now, minutes, item, &[pair(EXP_BASE)], &[("ExpBoostBaseRate", rate as i32)], None);
}

/// Script command: starts the job EXP window.
pub fn give_job_exp_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(EXP_JOB)], &[("ExpBoostJobRate", rate as i32)], None);
}

/// Script command: starts the drop boost.
pub fn give_drop_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(DROP)], &[("DropBoostRate", rate as i32)], None);
}

/// Script command: starts and arms the move speed boost.
pub fn give_speed_boost(w: &mut World, k: ActorKey, item: u32, delta: i32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(SPEED)], &[("SpeedBoostDelta", delta)], Some(&apply_speed_boost));
}

/// Script command: starts and arms the cast speed boost.
pub fn give_cast_speed_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    let ints = [("CastSpeedBoostRate", rate as i32)];
    give(w, k, now, minutes, item, &[pair(CAST_SPEED)], &ints, Some(&apply_cast_speed_boost));
}

/// Script command: starts and arms a field regen; resource 0 HP, 1 MP, 2 SP (any value is a key suffix).
pub fn give_field_regen(w: &mut World, k: ActorKey, item: u32, resource: i32, minutes: u32, now: NaiveDateTime) {
    let (exp, item_key) = field_regen_keys(resource);
    let arm = move |w: &mut World, k: ActorKey, now: NaiveDateTime| apply_field_regen(w, k, resource, now);
    give(w, k, now, minutes, item, &[(exp.as_str(), item_key.as_str())], &[], Some(&arm));
}

/// Map-loaded step: re-sends the panels and re-arms the additions.
/// intentional, client-visible: the EXP, drop and EP boost panels are not re-sent. intentional, client-visible:
/// re-arming replaces the running addition, so its end and start packets go out on every map load.
pub fn resend_on_map_loaded(w: &mut World, sid: SessionId, now: NaiveDateTime) {
    type Arm = fn(&mut World, ActorKey, NaiveDateTime);
    let Ok(k) = w.session_pc(sid) else { return };
    // the EXP, job EXP, drop and EP windows also get their icon back, or a running boost shows none after a relog
    let list: [(Window, Option<Arm>); 11] = [
        (EXP_BASE, None),
        (EXP_JOB, None),
        (DROP, None),
        (EP, None),
        (VEGGIE, None),
        (TRUST, None),
        (NO_INJURY, None),
        (EP_DOUBLE, None),
        (CAPACITY, Some(apply_capacity_boost)),
        (SPEED, Some(apply_speed_boost)),
        (CAST_SPEED, Some(apply_cast_speed_boost)),
    ];
    for (win, arm) in list {
        let Ok(pc) = w.pc(k) else { return };
        if win.is_active(pc, now) {
            let (item, secs) = (win.item_id(pc), win.remaining_secs(pc, now));
            panel(w, sid, item, secs, win.expiry);
            if let Some(arm) = arm {
                arm(w, k, now);
            }
        }
    }
    for (win, _) in STAT_KINDS {
        let Ok(pc) = w.pc(k) else { return };
        if win.is_active(pc, now) {
            let (item, secs) = (win.item_id(pc), win.remaining_secs(pc, now));
            panel(w, sid, item, secs, win.expiry);
            apply_stat_window(w, k, win, now);
        }
    }
    for r in 0..=2 {
        let Ok(pc) = w.pc(k) else { return };
        let (exp, item_key) = field_regen_keys(r);
        if is_active(&pc.c_str, &exp, now) {
            let (item, secs) = (pc.c_int[item_key.as_str()] as u32, remaining_secs(&pc.c_str, &exp, now));
            panel(w, sid, item, secs, &exp);
            apply_field_regen(w, k, r, now);
        }
    }
    // an expired alpha or beta page gives its chips back before the panels go out
    crate::content::dem::return_expired_pages(w, k, now);
    let wins = [
        WARP_KEY,
        DEMIC_FREE,
        COST_LIMIT_ALPHA,
        COST_LIMIT_BETA,
        CUSTOMIZE_ANYWHERE,
        PIRATE_SONAR,
        ADDITIONAL_NEEDLE,
        GOLEM_GATHER,
        NO_FUEL,
        AM_JEWEL,
        WIND_GUARDIAN,
        MANA_GUARDIAN,
    ];
    for win in wins {
        let Ok(pc) = w.pc(k) else { return };
        if win.is_active(pc, now) {
            let (item, secs) = (win.item_id(pc), win.remaining_secs(pc, now));
            panel(w, sid, item, secs, win.expiry);
        }
    }
}
