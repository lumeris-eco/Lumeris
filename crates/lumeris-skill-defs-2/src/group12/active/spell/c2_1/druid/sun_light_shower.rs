//! Druid skill 3163: Sun Light Shower, a heal on the PCs around the caster.
//! Registered ids: 3163.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::cardinal;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The heal factor before the cardinal rank: `2.0 + lv * (lv / 10)`, negated.
// intentional: `lv / 10` is integer division, so every level below 10 heals with the lv 1 factor -2.0
fn factor(lv: u8) -> f32 {
    let mut f = 2.0f32;
    for _ in 1..=lv {
        f += f32::from(lv / 10);
    }
    -f
}

/// `factor(lv) + cardinal rank`; the PCs within `range` of the caster, itself included (350, or 150 while
/// possessing), that the caster may not attack take `magic_attack_6(Holy, f)`. RNG: [magic attack draws].
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let f = factor(lv) + cardinal(w, s);
    let Ok(possessing) = w.pc(s).map(|p| p.possession_target != 0) else { return };
    let range = if possessing { 150 } else { 350 };
    let list: Vec<_> = area::area(w, s, range, true)
        .into_iter()
        .filter(|&a| w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Pc) && !check_valid_attack_target(w, s, a))
        .collect();
    magic_attack_6(w, s, &list, arg, Element::Holy, f);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn sun_light_shower_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3163, 5, pc, Some(pc)), 0);
        fx.script([0, 0]);
        let a = run(&mut fx, 3163, 5, pc, pc);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Holy, -2.0)]);
        assert_eq!(a.affected_actors, [pc]);
    }

    /// intentional: `lv / 10` is integer division; levels 1..9 all give -2.0, 10 gives -12.
    #[test]
    fn sun_light_shower_integer_division() {
        for lv in 1..=9 {
            assert_eq!(factor(lv), -2.0);
        }
        assert_eq!(factor(10), -12.0);
    }

    /// A mob caster does nothing.
    #[test]
    fn sun_light_shower_non_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3163, 1, mob, pc);
        assert!(fx.trace().is_empty());
    }
}
