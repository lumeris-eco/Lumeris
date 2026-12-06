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
/// Stat boost.
pub const STAT: Window = win("StatBoostExpiry", "StatBoostItem");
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
    pub fn job_factor(pc: &ActorPc, now: NaiveDateTime) -> f32 {
        rate_factor(pc, EXP_JOB, "ExpBoostJobRate", now)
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

/// Addition lifetime for `remaining` seconds, in u64 ms: always the full remaining time, so a boost with more than
/// ~24.8 days left (past `i32::MAX` ms) still gets a timed addition.
fn lifetime_ms(remaining: u32) -> u64 {
    u64::from(remaining) * 1000
}

/// Arms "StatBoost" with the item row's deltas while the stat window is active.
pub fn apply_stat_boost(w: &mut World, k: ActorKey, now: NaiveDateTime) {
    let Ok(pc) = w.pc(k) else { return };
    let item = STAT.item_id(pc);
    if !STAT.is_active(pc, now) || item == 0 {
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
    let lt = lifetime_ms(STAT.remaining_secs(pc, now));
    if lt > 0 {
        boost::stat_boost(w, k, lt, deltas);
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
fn panel(w: &mut World, sid: SessionId, item: u32, secs: u32) {
    w.send(sid, P::item_boost_panel(item, secs));
}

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
    panel(w, sid, item, secs);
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

/// Script command: starts the warp key rental.
pub fn give_warp_key_rental(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(WARP_KEY)], &[], None);
}

/// Script commands for the stat and max HP/MP/SP boosts: starts and arms the stat boost (the stat name and value
/// are ignored; the item row gives the deltas).
pub fn give_stat_boost(w: &mut World, k: ActorKey, item: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(STAT)], &[], Some(&apply_stat_boost));
}

/// Script command: starts the EP boost.
pub fn give_ep_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    give(w, k, now, minutes, item, &[pair(EP)], &[("EPBoostRate", rate as i32)], None);
}

/// Script command: starts both EXP windows, one panel with the base remaining time.
pub fn give_exp_boost(w: &mut World, k: ActorKey, item: u32, rate: u32, minutes: u32, now: NaiveDateTime) {
    let ints = [("ExpBoostBaseRate", rate as i32), ("ExpBoostJobRate", rate as i32)];
    give(w, k, now, minutes, item, &[pair(EXP_BASE), pair(EXP_JOB)], &ints, None);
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
    let list: [(Window, Option<Arm>); 8] = [
        (VEGGIE, None),
        (TRUST, None),
        (NO_INJURY, None),
        (EP_DOUBLE, None),
        (CAPACITY, Some(apply_capacity_boost)),
        (SPEED, Some(apply_speed_boost)),
        (STAT, Some(apply_stat_boost)),
        (CAST_SPEED, Some(apply_cast_speed_boost)),
    ];
    for (win, arm) in list {
        let Ok(pc) = w.pc(k) else { return };
        if win.is_active(pc, now) {
            let (item, secs) = (win.item_id(pc), win.remaining_secs(pc, now));
            panel(w, sid, item, secs);
            if let Some(arm) = arm {
                arm(w, k, now);
            }
        }
    }
    for r in 0..=2 {
        let Ok(pc) = w.pc(k) else { return };
        let (exp, item_key) = field_regen_keys(r);
        if is_active(&pc.c_str, &exp, now) {
            let (item, secs) = (pc.c_int[item_key.as_str()] as u32, remaining_secs(&pc.c_str, &exp, now));
            panel(w, sid, item, secs);
            apply_field_regen(w, k, r, now);
        }
    }
    let Ok(pc) = w.pc(k) else { return };
    if WARP_KEY.is_active(pc, now) {
        let (item, secs) = (WARP_KEY.item_id(pc), WARP_KEY.remaining_secs(pc, now));
        panel(w, sid, item, secs);
    }
}
