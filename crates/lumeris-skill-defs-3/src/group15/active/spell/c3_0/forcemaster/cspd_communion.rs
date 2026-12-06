//! CSPD Communion: a cast-speed buff for the party members on the caster's map.
//! Registered ids: 3359.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::common::{communion_try_cast, lv_index};
use lumeris_skill::prelude::*;

use super::force_master::{bc, communion_proc, flag};

/// Needs a party (`communion_try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    communion_try_cast(w, s)
}

/// `communion_proc` for every member whose party id is not 0. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    communion_proc(w, s, arg, "CSPDCommunion", |id, _| id != 0, beh);
}

/// Sets `communioncspdbonus` to 90 + 25 * lv (assigned, not added; the PC status calculation reads it for the cspd
/// cap) and sets CastSpeedUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 90 + 25 * i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("CSPDCommunionAdd", v);
    if let Ok(x) = w.actor_mut(a) {
        x.status.communioncspdbonus = cast_i16(v);
    }
    flag(w, a, BuffFlag::CastSpeedUp3RD, true);
    bc(w, a, true);
}

/// Resets `communioncspdbonus` to 0 and clears CastSpeedUp3RD.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.communioncspdbonus = 0;
    }
    flag(w, a, BuffFlag::CastSpeedUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    #[test]
    fn cspd_communion_try_cast_needs_a_party() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3359, 1, pc, pc), -12);
        party(&mut fx);
        assert_eq!(tc(&mut fx, 3359, 1, pc, pc), 0);
    }

    /// lv 4 in a party of one: bonus 190 on the caster for 600 s; no draw.
    #[test]
    fn cspd_communion_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        party(&mut fx);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3359, 4, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "CSPDCommunion".into(), target: pc, life: 600_000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.communioncspdbonus).ok(), Some(190));
        additions::remove(fx.w(), pc, "CSPDCommunion");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.communioncspdbonus).ok(), Some(0));
        fx.check_clean("3359");
    }

    /// PC-only cast: a partner caster applies nothing.
    #[test]
    fn cspd_communion_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        let p = fx.partner;
        run(&mut fx, 3359, 1, p, p);
        assert!(fx.trace().is_empty());
    }
}
