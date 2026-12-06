//! Shadow Blast: a weapon-element blast around the target, with extra dark hits while the target carries the darks
//! mark.
//! Registered ids: 8900.

use lumeris_map_core::combat::damage::{magic_attack_1, magic_attack_6};
use lumeris_map_core::combat::skill::show_effect_on_actor;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::area::targets;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::prelude::*;

/// The main hit factor of `level`.
// intentional: a level outside 1-5 gives factor 0
fn factor(level: u8) -> f32 {
    match level {
        1 => 2.0,
        2 => 2.1,
        3 => 2.4,
        4 => 2.7,
        5 => 3.0,
        _ => 0.0,
    }
}

/// The darks-mark bonus hit factor `1.1 + 0.1 * level` (in f32).
fn bonus(level: u8) -> f32 {
    1.1f32 + 0.1f32 * f32::from(level)
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid targets within 100 of `d` (`d` included); while `d.darks == 1` each one gets show-effect 5202 on `d` and a
/// bonus dark magic attack (`bonus(lv)`) with a fresh `ActorActive` arg; then `d.darks = 0` and a magic attack in
/// the caster's weapon element with `factor(lv)` on all of them. RNG: per valid target with the mark one magic
/// attack sequence in area order, then the main magic attack over `affected`; none of its own.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, level: u8) {
    let f = factor(level);
    let mut affected = Vec::new();
    for i in targets(w, s, d, 100, true) {
        affected.push(i);
        if w.resolve(d).is_some_and(|a| a.actor.darks == 1) {
            // intentional: the effect shows on `d`, once per valid target
            show_effect_on_actor(w, d, 5202);
            // intentional: the bonus arg is typed `ActorActive` but never broadcast, so no 0x13B0 is sent
            let mut add = SkillArg { arg_type: SkillArgType::ActorActive, skill: arg.skill.clone(), ..SkillArg::default() };
            magic_attack_1(w, s, i, &mut add, Element::Dark, bonus(level));
        }
    }
    // intentional: the mark is cleared even when nothing was hit
    if let Ok(a) = w.actor_mut(d) {
        a.darks = 0;
    }
    let e = weapon_element(w, s);
    magic_attack_6(w, s, &affected, arg, e, f);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::holy_light::tests::MAG;
    use crate::sunflower::passive_str::tests::{mob_at, run, tr, try_};

    fn darks(fx: &SkillFixture, k: ActorKey) -> u8 {
        fx.t.w.actor(k).map(|a| a.darks).expect("actor")
    }

    /// PC on the fixture mob d with a second mob next to it (d's 100 box also holds the PC and its partner).
    fn setup(marked: bool) -> (SkillFixture, ActorKey, ActorKey) {
        let mut fx = SkillFixture::new();
        let (pc, d) = (fx.pc, fx.mob);
        let mob2 = mob_at(&mut fx, 10200, 10050);
        if let Ok(a) = fx.t.w.actor_mut(d) {
            a.darks = u8::from(marked);
        }
        assert_eq!(try_(&mut fx, 8900, pc, Some(d)), 0);
        (fx, d, mob2)
    }

    /// Main and bonus factors (f32 bit patterns).
    #[test]
    fn shadow_blast_factors() {
        assert_eq!([1, 2, 3, 4, 5].map(factor), [2.0, 2.1, 2.4, 2.7, 3.0]);
        assert_eq!([1, 2, 3, 4, 5].map(|l| bonus(l).to_bits()), [0x3F99999A, 0x3FA66667, 0x3FB33334, 0x3FC00000, 0x3FCCCCCD]);
        assert_eq!((factor(0), factor(6)), (0.0, 0.0));
    }

    /// No mark: one main magic attack over [d, mob2], no effect, `darks` stays 0.
    #[test]
    fn shadow_blast_no_mark() {
        let (mut fx, d, _) = setup(false);
        fx.script(MAG.repeat(2));
        let pc = fx.pc;
        let sid = fx.sid;
        fx.t.ops(sid);
        run(&mut fx, 8900, pc, d, 3);
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 2, element: Element::Neutral as u8, k: 2.4 }]);
        assert!(!fx.t.ops(sid).contains(&0x0600));
        assert_eq!(fx.rng_args().len(), 4);
        assert_eq!(darks(&fx, d), 0);
        fx.check_clean("8900");
    }

    /// Marked, lv 3: per valid target effect 5202 + a bonus dark magic attack (x1.4000001), then the main magic
    /// attack; no 0x13B0.
    #[test]
    fn shadow_blast_marked_lv3() {
        let (mut fx, d, _) = setup(true);
        fx.script(MAG.repeat(4));
        let pc = fx.pc;
        let sid = fx.sid;
        fx.t.ops(sid);
        run(&mut fx, 8900, pc, d, 3);
        let b = Tr::Magic { n: 1, element: Element::Dark as u8, k: f32::from_bits(0x3FB33334) };
        assert_eq!(tr(&mut fx), [b.clone(), b, Tr::Magic { n: 2, element: Element::Neutral as u8, k: 2.4 }]);
        let ops = fx.t.ops(sid);
        assert_eq!(ops.iter().filter(|&&o| o == 0x0600).count(), 2, "one effect per valid target");
        assert!(!ops.contains(&0x13B0), "no 0x13B0");
        assert_eq!(fx.rng_args().len(), 8);
        assert_eq!(darks(&fx, d), 0);
    }

    /// Marked, nothing valid (a mob casts on its own ally): no effect, no draw, `darks` cleared.
    #[test]
    fn shadow_blast_edge_mark_cleared_without_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (mob, ally) = (fx.mob, mob_at(&mut fx, 10200, 10050));
        if let Ok(a) = fx.t.w.actor_mut(ally) {
            a.darks = 1;
        }
        if let Ok(a) = fx.t.w.actor_mut(fx.pc) {
            a.x = 12000;
        }
        if let Ok(a) = fx.t.w.actor_mut(fx.partner) {
            a.x = 12000;
        }
        run(&mut fx, 8900, mob, ally, 1);
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 0, element: Element::Neutral as u8, k: 2.0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(darks(&fx, ally), 0);
    }

    /// Level 6 gives the main hit factor 0.
    #[test]
    fn shadow_blast_edge_level_out_of_range() {
        let (mut fx, d, _) = setup(false);
        fx.script(MAG.repeat(2));
        let pc = fx.pc;
        run(&mut fx, 8900, pc, d, 6);
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 2, element: Element::Neutral as u8, k: 0.0 }]);
        assert_eq!(fx.rng_args().len(), 4);
    }
}
