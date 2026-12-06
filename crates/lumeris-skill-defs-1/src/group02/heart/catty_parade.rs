//! H.E.ART skill 10102: Catty Parade, an area heal scaled by the orb level.
//! Registered ids: 10102.

use lumeris_db::buff::BuffFlag;
use lumeris_skill::kit::heart;
use lumeris_skill::prelude::*;

use super::heart_skill_base::{pcs_around, send_own_hpmpsp};

const EP_COST: i32 = 30;

/// Needs 30 engage points and opens the orb session (`heart::try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    heart::try_cast(w, s, arg, EP_COST)
}

/// Closes the orb session, spends the EP and fires with the orb level (`heart::proc`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    heart::proc(w, s, d, arg, lv, EP_COST, fire);
}

/// Each living PC in `area(caster, 550, true)` heals `200 * orb` (capped at max HP), then its own client gets the HP
/// update. RNG: none.
fn fire(w: &mut World, caster: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8, orbs: i32) {
    let heal = 200i32.wrapping_mul(orbs).cast_unsigned();
    for p in pcs_around(w, caster, 550) {
        let Ok(a) = w.actor_mut(p) else { continue };
        // Dead PCs are skipped: HP on a dead PC would leave it "dead with HP".
        if a.hp == 0 || a.buff.test(BuffFlag::Dead) {
            continue;
        }
        a.hp = a.hp.wrapping_add(heal).min(a.max_hp);
        send_own_hpmpsp(w, p);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::run;
    use crate::group02::heart::heart_skill_base::tests::{ep, heart_fail_paths, one_orb};

    #[test]
    fn catty_parade_fail_paths() {
        heart_fail_paths(10102, 30);
    }

    /// One orb: the caster at 500/1000 HP heals 200 → 700; the helper at full stays at 1000.
    #[test]
    fn catty_parade_one_orb_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let helper = one_orb(&mut fx, 10102, 30);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 500;
        }
        fx.t.sent(fx.sid);
        run(&mut fx, 10102, pc, pc, 1);
        assert_eq!(ep(&fx), 0);
        let hp = |fx: &SkillFixture, k| fx.t.w.actor(k).map(|a| a.hp).unwrap_or_default();
        assert_eq!((hp(&fx, pc), hp(&fx, helper)), (700, 1000));
        assert!(!fx.t.sent(fx.sid).is_empty(), "HP update to the caster's client");
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("10102");
    }

    /// A PC at HP 0 is not healed.
    #[test]
    fn catty_parade_skips_dead_pcs() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let helper = one_orb(&mut fx, 10102, 30);
        if let Ok(a) = fx.t.w.actor_mut(helper) {
            a.hp = 0;
        }
        let pc = fx.pc;
        run(&mut fx, 10102, pc, pc, 1);
        assert_eq!(fx.t.w.actor(helper).map(|a| a.hp), Ok(0));
    }
}
