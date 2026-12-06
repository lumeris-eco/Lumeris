//! Energy Freak: neutral magic with chances of Silence, Poison and Stone.
//! Registered ids: 2330.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::at;

/// Builder of one ailment buff (`concrete::silence`, `poison` or `stone`) from skill, target and lifetime.
type Ailment = fn(&mut World, Option<lumeris_db::skill::Skill>, ActorKey, i32) -> additions::Buff;

const LIFETIME: [i32; 6] = [0, 4500, 5300, 6500, 7300, 8500];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Neutral magic on `d`, factor 1.0 + 0.4 * lv; then Silence, Poison and Stone each pass
/// `can_addition_apply_default` at rate `10 * lv` → that ailment for `LIFETIME[lv]` ms. Random draws: those of
/// `magic_attack_1`, then one per ailment.
// A level above 5 does nothing.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(life) = at(&LIFETIME, lv) else {
        return;
    };
    let rate = 10 * i32::from(lv);
    magic_attack_1(
        w,
        s,
        d,
        arg,
        Element::Neutral,
        1.0f32 + 0.4f32 * f32::from(lv),
    );
    let make: [(DefaultAdditions, Ailment); 3] = [
        (DefaultAdditions::Silence, concrete::silence),
        (DefaultAdditions::Poison, concrete::poison),
        (DefaultAdditions::Stone, concrete::stone),
    ];
    for (which, f) in make {
        if can_addition_apply_default(w, s, d, which, rate) {
            let b = f(w, arg.skill.clone(), d, life);
            additions::apply(w, d, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 at the mob: neutral magic 1.4; Silence 9 < 10 hits, Poison 10 misses, Stone 0 hits (4500 ms).
    #[test]
    fn energy_freak_lv1_trace() {
        let mut fx = SkillFixture::new();
        let mut s = mag1();
        s.extend([9, 10, 0]);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2330, 1, pc, mob), 0);
        let t = fx.trace();
        assert!(t.contains(&magic(1, Element::Neutral, 1.4)));
        assert!(t.contains(&apply("Silence", mob, 4500)));
        assert!(t.contains(&apply("Stone", mob, 4500)));
        assert!(!t.contains(&apply("Poison", mob, 4500)));
        assert_eq!(fx.rng_args().len(), 5);
    }
}
