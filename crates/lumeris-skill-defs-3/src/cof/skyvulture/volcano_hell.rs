//! Volcano Hell: the Sky Vulture rains fire on a cell.
//! Registered ids: 20015.

use lumeris_db::actor::Actor;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area::{ground, targets_xy};
use lumeris_skill::mob_ai::hate;
use lumeris_skill::prelude::*;

/// A plain mob with a non-empty hate table draws `next(0, hate.len())` as an index into its keys; the picked actor
/// has no effect. RNG: that one draw.
// intentional: the draw's upper bound is inclusive, so a roll equal to the hate count (one past the last key) means
// the cast does not happen; it is aborted silently (result -1)
pub fn before_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg, _lv: u8) {
    if !w.resolve(s).is_some_and(|a| matches!(&a.actor, Actor::Mob(m) if !m.another)) {
        return;
    }
    let n = hate(w, s).map_or(0, |h| h.len());
    if n == 0 {
        return;
    }
    let count = i32::try_from(n).unwrap_or(i32::MAX);
    // the index draw
    if w.rnd(0, count) >= count {
        arg.result = -1;
    }
}

/// A fire magic attack (x30.0) on the valid targets within 300 of the cast cell. RNG: the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = ground(w, s, arg) else { return };
    let affected = targets_xy(w, s, x, y, 300);
    magic_attack_6(w, s, &affected, arg, Element::Fire, 30.0);
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::mob_ai::hate_mut;
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::sunflower::passive_str::tests::{arg, before, tr};

    fn with_hate(fx: &mut SkillFixture) {
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        lumeris_skill::mob_ai::events::init_spawned(&mut fx.t.w, mob, lumeris_map_core::hooks::SpawnAi::default());
        if let Some(h) = hate_mut(&mut fx.t.w, mob) {
            h.insert(pc.id, 10);
            h.insert(partner.id, 5);
        } else {
            panic!("mob AI");
        }
    }

    /// Two hate entries: one draw `next(0, 2)`; 1 keeps the cast, 2 (the inclusive bound) aborts it.
    #[test]
    fn volcano_hell_edge_inclusive_index() {
        for (r, result) in [(1, 0), (2, -1)] {
            let mut fx = SkillFixture::new();
            with_hate(&mut fx);
            fx.script([r]);
            let (mob, pc) = (fx.mob, fx.pc);
            let a = before(&mut fx, 20015, mob, Some(pc), 1);
            assert_eq!(a.result, result);
            assert_eq!(fx.rng_args(), [(0, 2)]);
        }
    }

    /// No hate: no draw.
    #[test]
    fn volcano_hell_before_cast_no_hate() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (mob, pc) = (fx.mob, fx.pc);
        assert_eq!(before(&mut fx, 20015, mob, Some(pc), 1).result, 0);
    }

    /// Cast on the PC's cell: PC and partner within 300 take a fire magic attack (x30).
    #[test]
    fn volcano_hell_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let info = fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.info).expect("map");
        let mut a = arg(&fx, 20015, 1, mob, pc);
        (a.x, a.y) = (pos_x16to8(PC_POS.0, info.width), pos_y16to8(PC_POS.1, info.height));
        fx.script(crate::cof::discard::cloud_palm::tests::mag_mob_pc(2));
        fx.t.step(|w| proc(w, mob, pc, &mut a, 1));
        assert_eq!(tr(&mut fx), [Tr::Magic { n: 2, element: Element::Fire as u8, k: 30.0 }]);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 0)]);
        fx.check_clean("20015");
    }
}
