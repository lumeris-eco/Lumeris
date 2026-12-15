//! Partner trail and god possession timers.

use chrono::NaiveDateTime;
use lumeris_db::actor::VarHolder;
use lumeris_db::ids::ActorKey;

use crate::packets::partner as pk;
use crate::world::World;

const FMT: &str = "%Y-%m-%d %H:%M:%S";
pub const GOD_POSSESSION_DURATION_MIN: u32 = 30;

fn expiry(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, FMT).unwrap_or(NaiveDateTime::MIN)
}

fn remaining(s: &str) -> u32 {
    (expiry(s) - super::now())
        .num_seconds()
        .clamp(0, i64::from(u32::MAX)) as u32
}

fn set(
    v: &mut VarHolder<String>,
    n: &mut VarHolder<i32>,
    key: &str,
    item: &str,
    item_id: u32,
    minutes: u32,
) {
    let at = super::now() + chrono::TimeDelta::minutes(i64::from(minutes));
    v.0.insert(key.into(), at.format(FMT).to_string());
    n.0.insert(item.into(), item_id as i32);
}

/// Whether the partner trail has not expired yet.
pub fn partner_trail_active(w: &World, pc: ActorKey) -> bool {
    w.pc(pc)
        .is_ok_and(|p| super::now() <= expiry(&p.c_str["PartnerTrailExpiry"]))
}

/// Seconds left on the partner trail.
pub fn partner_trail_remaining(w: &World, pc: ActorKey) -> u32 {
    w.pc(pc)
        .map_or(0, |p| remaining(&p.c_str["PartnerTrailExpiry"]))
}

/// Item id of the partner trail.
pub fn partner_trail_item(w: &World, pc: ActorKey) -> u32 {
    w.pc(pc).map_or(0, |p| p.c_int["PartnerTrailItem"] as u32)
}

/// Script entry: starts the partner trail and shows the boost panel.
pub fn partner_trail_give(w: &mut World, pc: ActorKey, item_id: u32, minutes: u32) {
    let Ok(p) = w.pc_mut(pc) else { return };
    set(
        &mut p.c_str,
        &mut p.c_int,
        "PartnerTrailExpiry",
        "PartnerTrailItem",
        item_id,
        minutes,
    );
    let secs = partner_trail_remaining(w, pc);
    if let Some(sid) = w.session_of(pc) {
        crate::item::send_item_boost_panel(w, sid, crate::timed::boost::PARTNER_TRAIL_SLOT, item_id, secs);
    }
}

/// Starts god possession: session-only vars, the buff (none when the remaining time is 0), then the panel and the
/// visual.
pub fn god_possession_start(w: &mut World, pc: ActorKey, item_id: u32, minutes: u32) {
    crate::combat::additions::remove(w, pc, "GodPossession");
    let Ok(p) = w.pc_mut(pc) else { return };
    let b = &mut p.base;
    set(
        &mut b.t_str,
        &mut b.t_int,
        "GodPossessionExpiry",
        "GodPossessionItem",
        item_id,
        minutes,
    );
    let secs = remaining(&p.t_str["GodPossessionExpiry"]);
    let id = p.actor_id.0;
    if secs > 0 {
        super::add_other(w, pc, "GodPossession", u64::from(secs).saturating_mul(1000).min(i32::MAX as u64));
    }
    if let Some(sid) = w.session_of(pc) {
        // the possession icon and timer come from 0x09EF, not the item boost panel
        w.send(sid, pk::godsoul(item_id, secs));
        w.send(sid, pk::godsoul_partner(id, item_id));
    }
}

/// Map loaded: the client drops the possession panel and the partner visual on every map change, so a running god
/// possession sends both again (and re-arms its buff if it is gone).
pub fn god_possession_resend(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc(pc) else { return };
    let secs = remaining(&p.t_str["GodPossessionExpiry"]);
    let (item_id, id) = (p.t_int["GodPossessionItem"] as u32, p.actor_id.0);
    if secs == 0 {
        return;
    }
    if !crate::combat::additions::has(w, pc, "GodPossession") {
        super::add_other(w, pc, "GodPossession", u64::from(secs).saturating_mul(1000).min(i32::MAX as u64));
    }
    if let Some(sid) = w.session_of(pc) {
        w.send(sid, pk::godsoul(item_id, secs));
        w.send(sid, pk::godsoul_partner(id, item_id));
    }
}

/// Ends god possession: removes the buff when present, otherwise clears the vars, the panel and the visual.
pub fn god_possession_cancel(w: &mut World, pc: ActorKey) {
    if crate::combat::additions::has(w, pc, "GodPossession") {
        crate::combat::additions::remove(w, pc, "GodPossession");
        return;
    }
    let Ok(p) = w.pc_mut(pc) else { return };
    p.t_str.remove("GodPossessionExpiry");
    p.t_int.remove("GodPossessionItem");
    let id = p.actor_id.0;
    if let Some(sid) = w.session_of(pc) {
        w.send(sid, pk::godsoul(0, 0));
        w.send(sid, pk::godsoul_partner(id, 0));
    }
}
