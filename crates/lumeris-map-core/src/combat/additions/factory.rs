//! Builds named additions on request (partner, god-possession and mob-AI timers).

use lumeris_db::ids::ActorKey;

use super::{AdditionCore, BaseKind, Buff, Class, FnBehavior};
use crate::hooks::hooks;
use crate::packets::partner as pk;
use crate::world::World;

/// A plain timed addition with no source actor: period = lifetime, no handlers.
fn other(name: &str, l: i32) -> Buff {
    super::concrete::other_addition(None, name, l)
}

/// God possession start: +100 min/max MATK, +50 DEF/MDEF (skill bonuses).
fn god_start(w: &mut World, a: ActorKey, _: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    s.min_matk_skill = s.min_matk_skill.wrapping_add(100);
    s.max_matk_skill = s.max_matk_skill.wrapping_add(100);
    s.def_add_skill = s.def_add_skill.wrapping_add(50);
    s.mdef_add_skill = s.mdef_add_skill.wrapping_add(50);
}

/// God possession end: removes the bonuses, clears the expiry/item temp keys and sends the cleared possession icon
/// (0x09EF) and god-soul partner state to the client.
fn god_end(w: &mut World, a: ActorKey, _: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    s.min_matk_skill = s.min_matk_skill.wrapping_sub(100);
    s.max_matk_skill = s.max_matk_skill.wrapping_sub(100);
    s.def_add_skill = s.def_add_skill.wrapping_sub(50);
    s.mdef_add_skill = s.mdef_add_skill.wrapping_sub(50);
    let Ok(p) = w.pc_mut(a) else { return };
    p.t_str.remove("GodPossessionExpiry");
    p.t_int.remove("GodPossessionItem");
    let id = p.actor_id.0;
    if let Some(sid) = w.session_of(a) {
        w.send(sid, pk::godsoul(0, 0));
        w.send(sid, pk::godsoul_partner(id, 0));
    }
}

/// `StoneStatueKillCD` start: clears bit 1 of the AI mode mask.
fn stone_cd_start(w: &mut World, a: ActorKey, _: &mut AdditionCore) {
    (hooks().ai.set_mode_mask)(w, a, 1, false);
}

/// `StoneStatueKillCD` end: sets bit 1 of the AI mode mask again.
fn stone_cd_end(w: &mut World, a: ActorKey, _: &mut AdditionCore) {
    (hooks().ai.set_mode_mask)(w, a, 1, true);
}

/// `PartnerShutUp`, `NotAtFreeTime`, `GodPossession`, `PartnerInjuryDebuff`, `StoneStatueKillCD`, `Zombie`; `ms` is
/// clamped to `i32::MAX`. Unknown → `None`.
pub fn create(_w: &mut World, _a: ActorKey, name: &str, ms: u64) -> Option<Buff> {
    let l = i32::try_from(ms).unwrap_or(i32::MAX);
    match name {
        "PartnerShutUp" | "NotAtFreeTime" => Some(other(name, l)),
        "GodPossession" => {
            let mut b = Buff::new(AdditionCore::new(name, BaseKind::Buff, None, l, l), Class::DefaultBuff);
            b.beh.push(Box::new(FnBehavior { start: Some(god_start), end: Some(god_end), ..Default::default() }));
            Some(b)
        }
        "StoneStatueKillCD" => {
            let mut b = other(name, l);
            b.beh.push(Box::new(FnBehavior {
                start: Some(stone_cd_start),
                end: Some(stone_cd_end),
                ..Default::default()
            }));
            Some(b)
        }
        "PartnerInjuryDebuff" => Some(super::concrete::partner_injury_debuff(l)),
        "Zombie" => Some(super::concrete::zombie()),
        _ => None,
    }
}
