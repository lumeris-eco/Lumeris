//! Harvest skill CAPA Communion: raises the carry capacity (`payl_item`) of the caster's party.
//! Registered ids: 3360.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::social::party::members_online;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc, level};

/// `try_cast` of the four Communion skills: -12 without a party.
pub(crate) fn party_try_cast(w: &World, s: ActorKey) -> i32 {
    if w.pc(s).is_ok_and(|p| p.party_id.is_some()) { 0 } else { -12 }
}

/// The party members that are online, in a party, alive and on the caster's map, in slot order. `None` when the
/// caster has no party.
// a non-PC caster, or a caster without a party (an auto-cast or partner path that skips `try_cast`), gets `None`, so
// nothing is applied
pub(crate) fn party_targets(w: &World, s: ActorKey) -> Option<Vec<ActorKey>> {
    let p = w.pc(s).ok()?;
    let (map_id, members) = (p.map_id, members_online(w, p.party_id?)?.0);
    Some(
        members
            .into_iter()
            .filter(|&k| w.pc(k).is_ok_and(|m| m.online && m.party_id.is_some() && !m.buff.test(BuffFlag::Dead) && m.map_id == map_id))
            .collect(),
    )
}

/// The Communion start of `payl_item`: stores `v = 200 + 60*lv` in the "CAPACommunion" variable, adds `v` (as i16) to
/// `payl_item`, then sets `f` and broadcasts the buff change (shared with the Royal Dealer CAPA Communion).
pub(crate) fn capa_start(w: &mut World, a: ActorKey, c: &mut AdditionCore, f: BuffFlag) {
    let v = 200 + 60 * i32::from(level(c));
    c.set_var("CAPACommunion", v);
    if let Ok(x) = w.actor_mut(a) {
        x.status.payl_item = x.status.payl_item.wrapping_add(i32::from(cast_i16(v)));
    }
    flag_bc(w, a, f, true, true);
}

/// The Communion end of `payl_item`.
pub(crate) fn capa_end(w: &mut World, a: ActorKey, c: &mut AdditionCore, f: BuffFlag) {
    let v = c.var("CAPACommunion");
    if let Ok(x) = w.actor_mut(a) {
        x.status.payl_item = x.status.payl_item.wrapping_sub(i32::from(cast_i16(v)));
    }
    flag_bc(w, a, f, false, true);
}

/// -12 without a party.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    party_try_cast(w, s)
}

/// Buff "CAPACommunion" 600000 ms on every online, living party member on the caster's map. RNG: none.
// intentional (harmless): the status recalculation right after start and end resets `payl_item`, so for a PC the
// buff only sets the flag
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in party_targets(w, s).unwrap_or_default() {
        additions::apply(w, act, buff(arg, "CAPACommunion", 600000, start, end));
    }
}

/// Adds the capacity bonus and sets CAPAUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    capa_start(w, a, c, BuffFlag::CAPAUp3RD);
}

/// Removes the capacity bonus and clears CAPAUp3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    capa_end(w, a, c, BuffFlag::CAPAUp3RD);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::ids::PartyId;
    use lumeris_db::social::Party;
    use lumeris_map_core::social::member_ref;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{entry, run};

    /// Puts the fixture PC into a one-member party.
    pub(crate) fn join_party(fx: &mut SkillFixture) {
        let pc = fx.pc;
        let m = fx.t.w.pc(pc).map(member_ref).expect("pc");
        let mut p = Party { id: PartyId(7), ..Party::default() };
        p.new_member(m);
        fx.t.w.social.parties.insert(PartyId(7), p);
        if let Ok(x) = fx.t.w.pc_mut(pc) {
            x.party_id = Some(PartyId(7));
        }
    }

    #[test]
    fn capa_communion_try_cast_without_party() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(3360), fx.pc, fx.pc, 1), -12);
    }

    /// One online member on the map: CAPACommunion 600 s with the CAPAUp3RD flag.
    #[test]
    fn capa_communion_party_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        join_party(&mut fx);
        let pc = fx.pc;
        assert_eq!(fx.cast(entry(3360), pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "CAPACommunion".into(), target: pc, life: 600000 }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::CAPAUp3RD)));
        fx.check_clean("3360");
    }

    /// A partner caster has no party: nothing is applied.
    #[test]
    fn capa_communion_non_pc_caster() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let p = fx.partner;
        run(&mut fx, 3360, 1, p, p);
        assert!(fx.trace().is_empty());
    }
}
