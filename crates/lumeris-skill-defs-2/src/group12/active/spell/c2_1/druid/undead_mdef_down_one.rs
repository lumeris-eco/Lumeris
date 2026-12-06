//! Druid skill 3267: Undead Mdef Down One, holy damage that hits undead mobs harder.
//! Registered ids: 3267.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

use super::super::cabalist::hit_and_away::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `f = 2.15 + 1.15 * lv` on an undead mob, else `1.9 + 0.9 * lv`; marker buff "UndeadMdefDownOne" for `1000 * lv`
/// ms on `d` (no stat effect), then `magic_attack_1(d, Holy, f)`. RNG: [magic attack draws].
// a mob without base data counts as not undead
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let undead = w.resolve(d).and_then(|a| a.actor.as_mob().filter(|_| a.actor.actor_type() == ActorType::Mob)?.base_data.as_ref().map(|b| b.undead));
    let f = if undead == Some(true) { 2.15f32 + 1.15f32 * f32::from(lv) } else { 1.9f32 + 0.9f32 * f32::from(lv) };
    marker(w, d, arg, "UndeadMdefDownOne", 1000 * i32::from(lv));
    magic_attack_1(w, s, d, arg, Element::Holy, f);
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn undead_mdef_down_one_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3267, 2, pc, Some(mob)), 0);
        fx.script(MAG);
        run(&mut fx, 3267, 2, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [apply("UndeadMdefDownOne", mob, 2000), mag(1, Element::Holy, 1.9f32 + 0.9f32 * 2.0)]);
        if let Some(m) = fx.t.w.resolve_mut(mob).and_then(|a| a.actor.as_mob_mut()) {
            m.base_data = Some(Arc::new(lumeris_db::mob::MobData { undead: true, ..Default::default() }));
        }
        fx.script(MAG);
        run(&mut fx, 3267, 2, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [apply("UndeadMdefDownOne", mob, 2000), mag(1, Element::Holy, 2.15f32 + 1.15f32 * 2.0)]);
    }
}
