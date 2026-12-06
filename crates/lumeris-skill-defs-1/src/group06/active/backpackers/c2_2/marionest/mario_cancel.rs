//! Marionest skill 3333: Mario Cancel, magic damage that can strip a marionette or stiffen.
//! Registered ids: 3333.

use std::any::Any;

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, concrete::stiff};
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_map_core::partner::marionette::marionette_deactivate;
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

/// A caster-held addition: the entry sits in the target's addition map, its handlers act on `caster`.
struct OnCaster {
    caster: ActorKey,
    inner: Vec<Box<dyn Behavior>>,
}

impl Behavior for OnCaster {
    fn start(&mut self, w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
        for h in &mut self.inner {
            h.start(w, self.caster, c);
        }
    }
    fn end(&mut self, w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
        for h in &mut self.inner {
            h.end(w, self.caster, c);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One `magic_attack_1` on `d` with the weapon element and factor `1.7 + 0.3 * lv` (+ `0.3 * level` of skill 2371
/// in `skills2` and in `skills_reserve`); `rnd(0, 99) < 30 + 10 * lv` → a PC target with a marionette loses it; a
/// MOB target: `can_addition_apply_default(Stiff, 40 + 5 * lv)` → the caster-held stiff of `4000 + 1000 * lv` ms is
/// put on `d`. RNG: [`magic_attack_1` draws] → `rnd(0, 99)` (always) → `rnd(0, 99)` (`can_addition_apply_default`,
/// MOB target).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a non-PC caster does nothing
    let Ok(pc) = w.pc(s) else { return };
    let mut factor = 1.7f32 + 0.3f32 * f32::from(lv);
    if let Some(k) = pc.skills2.get(&2371) {
        factor += 0.3f32 * f32::from(k.level);
    }
    if let Some(k) = pc.skills_reserve.get(&2371) {
        factor += 0.3f32 * f32::from(k.level);
    }
    let element = weapon_element(w, s);
    magic_attack_1(w, s, d, arg, element, factor);
    if w.rnd(0, 99) < 30 + 10 * i32::from(lv)
        && w.pc(d).is_ok_and(|p| p.marionette.is_some())
    {
        marionette_deactivate(w, d);
    }
    if w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob)
        && can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, 40 + 5 * i32::from(lv))
    {
        // intentional: the stiff is built for the caster but filed on the mob, so the caster is stiffened while the
        // entry sits on the mob; the client shows the caster frozen. Known gap: on natural expiry the entry also
        // leaves the mob instead of staying behind as a stale entry there; closing it needs engine support for
        // additions held on one actor for another
        let mut b = stiff(w, arg.skill.clone(), s, 4000 + 1000 * i32::from(lv));
        b.beh = vec![Box::new(OnCaster { caster: s, inner: std::mem::take(&mut b.beh) })];
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{MAG, entry};

    /// A PC target with a marionette loses it on a roll under 30+10*L; no Stiff roll for a PC.
    #[test]
    fn mario_cancel_pc_marionette() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::marionest::mario_earth_water::tests::set_marionette(&mut fx, 10019400);
        let mut s = MAG.to_vec();
        s.push(39);
        fx.script(s);
        let (pc, e) = (fx.pc, entry(3333));
        let mut arg = fx.arg(3333, 1, pc, pc);
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert!(fx.t.w.pc(pc).is_ok_and(|p| p.marionette.is_none()));
    }

    /// lv 1 on the mob: magic 2.0; rate draw; a 5000 ms stiff in the mob's additions stiffens the caster.
    #[test]
    fn mario_cancel_lv1_stiffens_caster() {
        let mut fx = SkillFixture::new();
        let mut s = MAG.to_vec();
        s.extend([99, 0]);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(fx.cast(entry(3333), pc, mob, 1), 0);
        let args = fx.rng_args();
        assert_eq!(args[args.len() - 2..], [(0, 99), (0, 99)]);
        assert_eq!(
            fx.trace(),
            [
                Tr::Magic { n: 1, element: 0, k: 1.7f32 + 0.3f32 },
                Tr::Remove { name: "Relement".into() },
                Tr::Apply { name: "Stiff".into(), target: mob, life: 5000 }
            ]
        );
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::Stiff)));
        assert!(!fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(BuffFlag::Stiff)));
        assert!(additions::has(&fx.t.w, mob, "Stiff"));
        // the caster is stiffened; ending the mob's entry frees the caster
        additions::remove(&mut fx.t.w, mob, "Stiff");
        assert!(!fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::Stiff)));
    }
}
