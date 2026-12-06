//! Maestro skill Weapon ATK Up: raises the ATK and critical rate of the friendly actors around the target.
//! Registered ids: 3401.

use lumeris_db::buff::BuffFlag;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, buff_change, level};

/// The six physical ATK `*_skill` fields (`max_atk1..3`, `min_atk1..3`).
pub(crate) const ATK6: [fn(&mut Status) -> &mut i16; 6] = [
    |s| &mut s.max_atk1_skill,
    |s| &mut s.max_atk2_skill,
    |s| &mut s.max_atk3_skill,
    |s| &mut s.min_atk1_skill,
    |s| &mut s.min_atk2_skill,
    |s| &mut s.min_atk3_skill,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each `act` within 200 of `d` (`d` included) that is **not** a valid attack target: buff "MA_WeaponAtkUp" of
/// `{0,120,120,180,180,210}[lv]` s, then effect 4334 on `act`. RNG: none.
// intentional (client-visible): the "not a valid attack target" test also buffs the caster, dead actors and placed
// skill actors
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&t) = [0, 120, 120, 180, 180, 210].get(usize::from(lv)) else { return };
    for act in area::area(w, d, 200, true) {
        if check_valid_attack_target(w, s, act) {
            continue;
        }
        additions::apply(w, act, buff(arg, "MA_WeaponAtkUp", t * 1000, start, end));
        send_effect(w, act, 4334);
    }
}

/// ATK `+= u = {0,15,30,45,60,75}[lv]`, `cri_skill_rate += u/5`, then sets WeaponEnhance3RD and CriticalRateUp.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // intentional: a level past the table leaves the stats unchanged
    let Some(&u) = [0, 15, 30, 45, 60, 75].get(usize::from(level(c))) else { return };
    c.set_var("MA_ATK_UP", u);
    for f in ATK6 {
        add16(w, a, f, u);
    }
    add16(w, a, |s| &mut s.cri_skill_rate, u / 5);
    flags(w, a, true);
}

/// Takes the bonuses back off and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let u = c.var("MA_ATK_UP");
    for f in ATK6 {
        add16(w, a, f, -u);
    }
    add16(w, a, |s| &mut s.cri_skill_rate, -(u / 5));
    flags(w, a, false);
}

fn flags(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::WeaponEnhance3RD, on);
        x.buff.set(BuffFlag::CriticalRateUp, on);
    }
    buff_change(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;

    /// lv 1 on the PC: the PC itself and the partner are not valid targets and get the buff; the mob does not.
    #[tokio::test(start_paused = true)]
    async fn weapon_atk_up_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob, p) = (fx.pc, fx.mob, fx.partner);
        run(&mut fx, 3401, 1, pc, pc);
        let tr = fx.trace();
        let applied: Vec<_> = tr.iter().filter_map(|t| if let Tr::Apply { target, life: 120000, .. } = t { Some(*target) } else { None }).collect();
        assert!(applied.contains(&pc) && applied.contains(&p) && !applied.contains(&mob), "{tr:?}");
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.max_atk1_skill, a.status.cri_skill_rate, a.buff.test(BuffFlag::WeaponEnhance3RD)), (15, 3, true));
        fx.t.advance(120_001).await;
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.max_atk1_skill, a.status.cri_skill_rate, a.buff.test(BuffFlag::WeaponEnhance3RD)), (0, 0, false));
        fx.check_clean("3401 lv1");
    }
}
