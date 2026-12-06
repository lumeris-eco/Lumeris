//! Event skill 9108: dango cure-all (holy heal plus cleanse).
//! Registered ids: 9108.

use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_4(s, d, IgnoreAll, Holy, -0.9)`, then the eight debuffs are removed in this order through the
/// shared `additions::remove` (entry out, then its end handler when active).
/// RNG: [`magic_attack_4` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_4(w, s, d, arg, DefType::IgnoreAll, Element::Holy, -0.9f32);
    for n in ["Poison", "SlowFoot", "Stone", "Silence", "Stun", "Sleep", "Frozen", "Confuse"] {
        if additions::has(w, d, n) {
            additions::remove(w, d, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete::stun;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[test]
    fn cure_all_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let b = stun(fx.w(), None, pc, 10000);
        additions::apply(fx.w(), pc, b);
        fx.trace();
        fx.script([1, 6000]);
        let e = ROWS.iter().find(|e| e.id == 9108).expect("9108 registered");
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert_eq!(fx.rng_args(), [(1, 4), (0, 6000)]);
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Magic { n: 1, element: Element::Holy as u8, k: -0.9 }));
        assert!(tr.contains(&Tr::Remove { name: "Stun".into() }));
        assert!(!additions::has(&fx.t.w, pc, "Stun"));
        fx.check_clean("9108");
    }
}
