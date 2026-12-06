//! Stryder skill Artful Trap: a trap-strengthening buff on the players and partners around the target.
//! Registered ids: 2552.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc};

const NAMES: [&str; 5] = ["ArtFullTrap1", "ArtFullTrap2", "ArtFullTrap3", "ArtFullTrap4", "ArtFullTrap5"];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The actors within 200 of `d`, then `d` itself last; every PC or partner among them (no ally check): removes
/// "ArtFullTrap1".."ArtFullTrap5", then buff `"ArtFullTrap<lv>"` 300000 ms (the hit code reads it). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut list = area::area(w, d, 200, false);
    list.push(d);
    for act in list {
        if !w.resolve(act).is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Pc | ActorType::Partner)) {
            continue;
        }
        for n in NAMES {
            additions::remove(w, act, n);
        }
        if let Some(name) = usize::from(lv).checked_sub(1).and_then(|i| NAMES.get(i)) {
            additions::apply(w, act, buff(arg, name, 300000, start, end));
        }
    }
}

/// Sets ArtfulTrap and broadcasts the buff change.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::ArtfulTrap, true, true);
}

/// Clears ArtfulTrap and broadcasts the buff change.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::ArtfulTrap, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};

    /// lv 2 on the PC: the PC and the partner get "ArtFullTrap2" 300 s (after the five removes); the mob does not; a
    /// lv 3 cast then replaces it.
    #[test]
    fn art_full_trap_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob, p) = (fx.pc, fx.mob, fx.partner);
        assert_eq!(tc(&mut fx, 2552, 2, pc, pc), 0);
        run(&mut fx, 2552, 2, pc, pc);
        let applied: Vec<_> = fx.trace().into_iter().filter_map(|t| if let Tr::Apply { name, target, life: 300000 } = t { Some((name, target)) } else { None }).collect();
        assert!(applied.contains(&("ArtFullTrap2".into(), pc)) && applied.contains(&("ArtFullTrap2".into(), p)), "{applied:?}");
        assert!(!applied.iter().any(|(_, t)| *t == mob));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::ArtfulTrap)));
        run(&mut fx, 2552, 3, pc, pc);
        assert!(!additions::has(&fx.t.w, pc, "ArtFullTrap2") && additions::has(&fx.t.w, pc, "ArtFullTrap3"));
        fx.check_clean("2552 lv2");
    }
}
