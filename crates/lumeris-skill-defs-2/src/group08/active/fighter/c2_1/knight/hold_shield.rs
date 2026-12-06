//! Knight shield hold: stiffens the caster.
//! Registered ids: 2248.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::skill::cancel_skill_cast;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag};

/// Always castable.
// intentional: no wall or shield is required
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Builds a `1000*lv` ms stiff for s and applies it to s; a stiff for d is only built (its boss rule runs on d);
/// then the stiff of s is applied to d: d's own stiff ends, and the stiff of s starts again on s
/// (BUFF_CHANGE + `cancel_skill_cast` + `calc_status`/`send_player_info` of s; the timer restarts at the same instant).
/// RNG: none.
// intentional: d is never stiffened, and s gets its start twice (the client sees both)
// the stiff of s is not inserted into d's table, so d keeps no dangling entry
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let ms = 1000 * i32::from(lv);
    let skills = stiff(w, arg.skill.clone(), s, ms);
    let enabled = skills.core.enabled;
    additions::apply(w, s, skills);
    let _skilld = stiff(w, arg.skill.clone(), d, ms);
    // applying to d returns at once for a disabled addition or a fictitious PC d
    if !enabled || w.pc(d).is_ok_and(|p| p.fictitious) {
        return;
    }
    if d == s {
        // the same table: the ordinary recast (end, then start of the same object)
        let again = stiff(w, arg.skill.clone(), s, ms);
        additions::apply(w, s, again);
        return;
    }
    trace!(w, Tr::Apply { name: "Stiff".into(), target: d, life: ms });
    match additions::get(w, d, "Stiff").map(|b| b.core.activated) {
        Some(true) => additions::end_only(w, d, "Stiff"),
        Some(false) => additions::detach(w, d, "Stiff"),
        None => {}
    }
    set_flag(w, s, BuffFlag::Stiff, true);
    bc(w, s);
    cancel_skill_cast(w, s);
    if w.pc(s).is_ok() {
        lumeris_map_core::status_calc::calc_status(w, s);
        if let Some(sid) = w.session_of(s) {
            lumeris_map_core::pc::info::send_player_info(w, sid);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 2: s is stiffened for 2 s; the mob is not, and its table gets no entry.
    #[tokio::test(start_paused = true)]
    async fn hold_shield_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2248, pc, mob, 2);
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "Stiff".into(), target: pc, life: 2000 },
                Tr::Apply { name: "Stiff".into(), target: mob, life: 2000 },
            ]
        );
        assert!(fx.rng_args().is_empty());
        assert!(flag(&fx, pc, BuffFlag::Stiff));
        assert!(!flag(&fx, mob, BuffFlag::Stiff));
        assert!(!additions::has(&fx.t.w, mob, "Stiff"));
        fx.t.advance(2001).await;
        assert!(!flag(&fx, pc, BuffFlag::Stiff));
    }

    /// d already stiff: its own Stiff ends and is gone.
    #[test]
    fn hold_shield_ends_target_stiff() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| {
            let b = stiff(w, None, mob, 5000);
            additions::apply(w, mob, b);
        });
        proc_only(&mut fx, 2248, pc, mob, 1);
        assert!(!flag(&fx, mob, BuffFlag::Stiff));
        assert!(!additions::has(&fx.t.w, mob, "Stiff"));
    }

    /// A fictitious PC d: applying to d returns at once, so s gets no second start.
    #[test]
    fn hold_shield_fictitious_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.pc_mut(pc).expect("pc").fictitious = true;
        proc_only(&mut fx, 2248, mob, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Stiff".into(), target: mob, life: 1000 }]);
    }
}
