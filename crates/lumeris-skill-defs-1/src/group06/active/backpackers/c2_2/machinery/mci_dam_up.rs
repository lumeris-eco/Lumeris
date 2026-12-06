//! Machinery passive: damage up against machine-type mobs.
//! Registered ids: 506.

use lumeris_map_core::combat::additions::{self, Buff, concrete::SomeTypeBeh, concrete::some_type_dam_up};
use lumeris_skill::prelude::*;

use super::machine_info::MACHINE_TYPES;

const VALUES: [u16; 6] = [0, 3, 6, 9, 12, 15];

/// Shared body of the machine-type passives: `VALUES[lv]` is added for each of the 12 MACHINE types, then the
/// addition goes on `d`. No damage code reads these per-type values, so the passives have no effect.
pub(crate) fn mci(w: &mut World, d: ActorKey, lv: u8, mut b: Buff) {
    // intentional: a level past the table ends the skill here
    let Some(&v) = VALUES.get(usize::from(lv)) else { return };
    if let Some(beh) = b.behavior_mut::<SomeTypeBeh>() {
        for t in MACHINE_TYPES {
            beh.add_mob_type(t, v);
        }
    }
    additions::apply(w, d, b);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `some_type_dam_up("MciDamUp")` on `d` with the MACHINE types at `VALUES[lv]` (0, 3, 6, 9, 12, 15).
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    mci(w, d, lv, some_type_dam_up(arg.skill.clone(), "MciDamUp"));
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// The passive is applied on the target with 12 MACHINE entries at the level's value.
    pub(crate) fn check_mci(id: u32, name: &str) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(id), fx.pc, fx.pc, 4), 0);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: fx.pc, life: 0 }]);
        let types = additions::get(&fx.t.w, fx.pc, name).and_then(|b| b.behavior::<SomeTypeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(types, Some(MACHINE_TYPES.iter().map(|&t| (t, 12)).collect()));
        fx.check_clean(name);
    }

    #[test]
    fn mci_dam_up_lv4_trace() {
        check_mci(506, "MciDamUp");
    }
}
