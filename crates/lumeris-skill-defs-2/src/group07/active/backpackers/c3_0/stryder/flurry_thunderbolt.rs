//! Stryder skill Flurry Thunderbolt: raises the DEX and AGI of the players around the caster.
//! Registered ids: 3403.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, buff_change, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC within 100 of the caster (the caster included; no party or enemy check): buff "FlurryThunderbolt" of
/// `{0,120,120,120,180,180}[lv]` s. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&t) = [0, 120, 120, 120, 180, 180].get(usize::from(lv)) else { return };
    for i in area::area(w, s, 100, true) {
        if w.resolve(i).is_some_and(|a| a.actor.actor_type() == ActorType::Pc) {
            additions::apply(w, i, buff(arg, "FlurryThunderbolt", t * 1000, start, end));
        }
    }
}

/// `dex_skill` and `agi_skill` each `+= 7+lv`, then sets DEXUp and AGIUp.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let add = 7 + i32::from(level(c));
    c.set_var("FlurryThunderbolt_DEX", add);
    add16(w, a, |s| &mut s.dex_skill, add);
    add16(w, a, |s| &mut s.agi_skill, add);
    flags(w, a, true);
}

/// Takes the DEX/AGI bonus back off and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let add = c.var("FlurryThunderbolt_DEX");
    add16(w, a, |s| &mut s.dex_skill, -add);
    add16(w, a, |s| &mut s.agi_skill, -add);
    flags(w, a, false);
}

fn flags(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::DEXUp, on);
        x.buff.set(BuffFlag::AGIUp, on);
    }
    buff_change(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};

    /// lv 1: only the PC (the mob and the partner are not PCs), dex/agi +8 for 120 s.
    #[tokio::test(start_paused = true)]
    async fn flurry_thunderbolt_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3403, 1, pc, pc), 0);
        run(&mut fx, 3403, 1, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "FlurryThunderbolt".into(), target: pc, life: 120000 }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.dex_skill == 8 && a.status.agi_skill == 8 && a.buff.test(BuffFlag::AGIUp)));
        fx.t.advance(120_001).await;
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.dex_skill == 0 && !a.buff.test(BuffFlag::DEXUp)));
        fx.check_clean("3403 lv1");
    }
}
