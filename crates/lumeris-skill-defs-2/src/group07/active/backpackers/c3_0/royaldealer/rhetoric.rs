//! Royal Dealer skill Rhetoric: raises the MP and SP of the friendly actors around the caster.
//! Registered ids: 3404.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, flag_bc, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every `act` within 250 of the caster (the caster included) that is **not** a valid attack target: buff "Rhetoric"
/// of `30000+30000*lv` ms. RNG: none.
// intentional (client-visible): as with Weapon ATK Up, the "not a valid attack target" test also buffs the caster,
// dead actors and placed skill actors
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 30000 + 30000 * i32::from(lv);
    for act in area::area(w, s, 250, true) {
        if !check_valid_attack_target(w, s, act) {
            additions::apply(w, act, buff(arg, "Rhetoric", lifetime, start, end));
        }
    }
}

/// `mp_skill` and `sp_skill` each `+= 80+70*lv`, then sets Rhetoric3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let up = 80 + 70 * i32::from(level(c));
    c.set_var("Rhetoric", up);
    add16(w, a, |s| &mut s.mp_skill, up);
    add16(w, a, |s| &mut s.sp_skill, up);
    flag_bc(w, a, BuffFlag::Rhetoric3RD, true, true);
}

/// Takes the MP/SP bonus back off and clears Rhetoric3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let up = c.var("Rhetoric");
    add16(w, a, |s| &mut s.mp_skill, -up);
    add16(w, a, |s| &mut s.sp_skill, -up);
    flag_bc(w, a, BuffFlag::Rhetoric3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, run};

    /// lv 1: the caster and the partner (not valid targets) get Rhetoric 60 s with mp/sp +150; the mob does not.
    #[tokio::test(start_paused = true)]
    async fn rhetoric_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob, p) = (fx.pc, fx.mob, fx.partner);
        assert_eq!(tc(&mut fx, 3404, 1, pc, pc), 0);
        run(&mut fx, 3404, 1, pc, pc);
        let applied: Vec<_> = fx.trace().into_iter().filter_map(|t| if let Tr::Apply { target, life: 60000, .. } = t { Some(target) } else { None }).collect();
        assert!(applied.contains(&pc) && applied.contains(&p) && !applied.contains(&mob), "{applied:?}");
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.mp_skill == 150 && a.status.sp_skill == 150 && a.buff.test(BuffFlag::Rhetoric3RD)));
        fx.t.advance(60_001).await;
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.mp_skill == 0 && !a.buff.test(BuffFlag::Rhetoric3RD)));
        fx.check_clean("3404 lv1");
    }
}
