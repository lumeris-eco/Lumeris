//! Soul Taker skill 3354: MATK Communion, a party buff that raises max magic attack.

use lumeris_db::actor::PlayerMode;
use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{communion_try_cast, lv_index};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group15::active::spell::c3_0::forcemaster::force_master::{bc, communion_proc, flag};

const EXERCISES: [i32; 6] = [0, 31, 58, 65, 72, 80];

/// Needs a party (`communion_try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    communion_try_cast(w, s)
}

/// The communion buff (`communion_proc`) on members whose party id is not 0. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    communion_proc(w, s, arg, "MATKCommunion", |id, _| id != 0, beh);
}

/// `max_matk_skill += 120 + 36 * lv`; in coliseum mode `{0,31,58,65,72,80}[lv]` instead.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = lv_index(c);
    let mut v = 120 + 36 * i32::try_from(l).unwrap_or(0);
    if w.pc(a).is_ok_and(|p| p.mode() == PlayerMode::ColiseumMode) {
        // a level above 5 is not in the coliseum table; such a level adds nothing
        let Some(&x) = EXERCISES.get(l) else { return };
        v = x;
    }
    c.set_var("MATKCommunion", v);
    add(w, a, |s| &mut s.max_matk_skill, v);
    flag(w, a, BuffFlag::MagicAtkUp3RD, true);
    bc(w, a, true);
}

/// Takes the bonus back and clears the flag.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.max_matk_skill, c.var("MATKCommunion").wrapping_neg());
    flag(w, a, BuffFlag::MagicAtkUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    #[test]
    fn matk_communion_try_cast_needs_a_party() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3354, 1, pc, pc), -12);
        party(&mut fx);
        assert_eq!(tc(&mut fx, 3354, 1, pc, pc), 0);
    }

    /// lv 5: +300 max_matk for 600 s; no draw.
    #[test]
    fn matk_communion_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        party(&mut fx);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3354, 5, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MATKCommunion".into(), target: pc, life: 600_000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.max_matk_skill).ok(), Some(300));
        additions::remove(fx.w(), pc, "MATKCommunion");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.max_matk_skill).ok(), Some(0));
        fx.check_clean("3354");
    }
}
