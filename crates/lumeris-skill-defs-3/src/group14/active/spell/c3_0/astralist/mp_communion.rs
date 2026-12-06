//! MP Communion: a max-MP buff for the party members on the caster's map.
//! Registered ids: 3351.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::PartyId;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::social::party::members_online;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{bc, buff, flag};

/// In a party → 0, else -12.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.pc(s).is_ok_and(|p| p.party_id.is_some()) {
        0
    } else {
        -12
    }
}

/// Every online member of the caster's party (id ≠ 0, alive, on the caster's map) gets "MPCommunion" for 600000 ms.
/// No random draws.
// A non-PC or party-less caster does nothing.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((id, map)) = w.pc(s).ok().and_then(|p| Some((p.party_id?, p.map_id))) else {
        return;
    };
    let Some((members, _)) = members_online(w, id) else {
        return;
    };
    for m in members {
        let ok = w
            .pc(m)
            .is_ok_and(|p| id != PartyId(0) && !p.buff.test(BuffFlag::Dead) && p.map_id == map);
        if ok {
            let beh = FnBehavior {
                start: Some(start),
                end: Some(end),
                ..Default::default()
            };
            additions::apply(w, m, buff(arg, "MPCommunion", 600000, beh));
        }
    }
}

/// Adds 400 + 120 * level to `max_mp` (kept in a variable) and sets MaxMPUp3RD.
// intentional: the next `calc_status` recomputes `max_mp` and drops the bonus, while the end still subtracts it.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let add = 400 + 120 * i32::try_from(lv_index(c)).unwrap_or(0);
    c.set_var("MPCommunion", add);
    if let Ok(x) = w.actor_mut(a) {
        x.max_mp = x.max_mp.wrapping_add(add.cast_unsigned());
    }
    flag(w, a, BuffFlag::MaxMPUp3RD, true);
    bc(w, a, true);
}

/// Subtracts the stored bonus from `max_mp` and clears MaxMPUp3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("MPCommunion").cast_unsigned();
    if let Ok(x) = w.actor_mut(a) {
        // security: saturating, because `calc_status` has usually dropped the bonus already; a wrap would leave
        // `max_mp` near u32::MAX until the next `calc_status`
        x.max_mp = x.max_mp.saturating_sub(v);
    }
    flag(w, a, BuffFlag::MaxMPUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// No party → -12; in party 7 alone at lv 1: 600 s of MaxMPUp3RD; the +520 is erased by `calc_status` at once,
    /// as intended, and `max_mp` is unchanged after the end.
    #[tokio::test(start_paused = true)]
    async fn mp_communion_lv1_bonus_erased() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_cast(&mut fx, 3351, 1, pc, mob), -12);
        party(&mut fx);
        assert_eq!(cast(&mut fx, 3351, 1, pc, mob), 0);
        // the fixture's `calc_status` value, without the 520
        let max = fx.t.w.actor(pc).map(|a| a.max_mp).unwrap_or(0);
        assert!(max < 520);
        assert_eq!(fx.trace(), [apply("MPCommunion", pc, 600_000)]);
        assert!(buff_on(&fx, pc, lumeris_db::buff::BuffFlag::MaxMPUp3RD));
        fx.t.advance(600_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.max_mp), Ok(max));
        assert!(fx.rng_args().is_empty());
    }
}
