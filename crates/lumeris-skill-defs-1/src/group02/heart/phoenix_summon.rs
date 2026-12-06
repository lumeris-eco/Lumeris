//! H.E.ART skill 10106: Phoenix Summon, revives dead PCs around the caster.
//! Registered ids: 10106.

use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::skill::revive_with_hp;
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

/// `frac = min(0.20 * orb, 1)`; each PC at HP 0 in `area(caster, 550, true)` comes back with
/// `clamp((max_hp * frac) as u32, 1, max_hp)`. RNG: none.
fn fire(w: &mut World, caster: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8, orbs: i32) {
    let frac = (0.20f32 * orbs as f32).min(1.0f32);
    for p in pcs_around(w, caster, 550) {
        let Some((hp, max)) = w.resolve(p).map(|a| (a.actor.hp, a.actor.max_hp)) else { continue };
        if hp != 0 {
            continue;
        }
        let new_hp = cast_u32_f32(max as f32 * frac).max(1).min(max);
        revive(w, p, new_hp);
    }
}

// Goes through the full revive flow (so natural regen restarts) but sends no 10002 revive-skill packet; then the HP
// update goes to the PC's own client.
fn revive(w: &mut World, p: ActorKey, hp: u32) {
    revive_with_hp(w, p, hp);
    send_own_hpmpsp(w, p);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::run;
    use crate::group02::heart::heart_skill_base::tests::{ep, heart_fail_paths, one_orb};

    #[test]
    fn phoenix_summon_fail_paths() {
        heart_fail_paths(10106, 30);
    }

    /// One orb: the dead helper (HP 0 of 1000) comes back with `(1000.0 * 0.2) as u32` = 200 HP and no Dead flag;
    /// the living caster is untouched.
    #[test]
    fn phoenix_summon_one_orb_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let helper = one_orb(&mut fx, 10106, 30);
        if let Ok(a) = fx.t.w.actor_mut(helper) {
            a.hp = 0;
            a.buff.set(BuffFlag::Dead, true);
        }
        fx.t.w.remove_task(helper, "Recover");
        let pc = fx.pc;
        run(&mut fx, 10106, pc, pc, 1);
        assert_eq!(ep(&fx), 0);
        let a = fx.t.w.actor(helper).expect("helper");
        assert_eq!((a.hp, a.buff.test(BuffFlag::Dead)), (200, false));
        // the revive restarts natural regen (Recover removed itself while the PC was dead)
        assert!(fx.t.w.actor_rt(helper).is_ok_and(|rt| rt.tasks.contains_key("Recover")));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp), Ok(1000));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("10106");
    }
}
