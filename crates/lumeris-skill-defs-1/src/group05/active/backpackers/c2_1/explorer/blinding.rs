//! Explorer skill 2392: a physical hit that may blind (hit-rate down).
//! Registered ids: 2392.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const RATES: [i32; 4] = [0, 69, 78, 84];

const FIELDS: [(&str, var_stat::Field); 2] =
    [("Blinding_hit_melee", |s| &mut s.hit_melee_skill), ("Blinding_hit_ranged", |s| &mut s.hit_ranged_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(d, 2.0+1.5*lv)`; then `rnd(0, 99) < RATES[lv]` (no boss or resistance check) → the "Blinding"
/// buff on `d` for `6000+2000*lv` ms. RNG: [`physical_attack_1` draws] → one `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 2.0f32 + 1.5f32 * f32::from(lv);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
    let lifetime = 6000 + 2000 * i32::from(lv);
    let roll = w.rnd(0, 99);
    // intentional: a level above 3 has no rate entry and stops here, after the draw
    let Some(&rate) = RATES.get(usize::from(lv)) else { return };
    if roll < rate {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "Blinding", lifetime, lifetime, beh));
    }
}

/// hit_melee_skill `-= hit_melee * (0.32+0.04*lv)` and hit_ranged_skill `-= hit_ranged * (0.27+0.04*lv)`, in f32
/// cast to i32.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(st) = w.resolve(a).map(|m| &m.actor.status) else { return };
    let melee = -cast_i32_f32(f32::from(st.hit_melee) * (0.32f32 + 0.04f32 * lv));
    let ranged = -cast_i32_f32(f32::from(st.hit_ranged) * (0.27f32 + 0.04f32 * lv));
    let [(k1, f1), (k2, f2)] = FIELDS;
    var_stat::start(w, a, c, &[(k1, f1, melee), (k2, f2, ranged)]);
}

/// Takes both penalties back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: k 3.5; draw 68 < 69 applies `Blinding` for 8000 ms with hit -(0.32+0.04)/-(0.27+0.04) of 100.
    #[tokio::test(start_paused = true)]
    async fn blinding_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.hit_melee = 100;
            a.status.hit_ranged = 100;
        }
        fx.script(PHYS.into_iter().chain([68]));
        assert_eq!(cast(&mut fx, 2392, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(fx.trace(), [phys(2.0f32 + 1.5f32), apply("Blinding", mob, 8000)]);
        let st = status(&fx, mob);
        assert_eq!((st.hit_melee_skill, st.hit_ranged_skill), (-36, -31));
        fx.t.advance(8001).await;
        let st = status(&fx, mob);
        assert_eq!((st.hit_melee_skill, st.hit_ranged_skill), (0, 0));
        fx.check_clean("2392 lv1");
    }

    /// Level 4 is past the rate table: the draw is made, then the skill stops; no buff.
    #[test]
    fn blinding_level_past_table_draws_then_stops() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS.into_iter().chain([0]));
        cast(&mut fx, 2392, pc, mob, 4);
        assert_eq!(fx.rng_args().len(), PHYS.len() + 1);
        assert_eq!(fx.trace(), [phys(2.0f32 + 1.5f32 * 4.0)]);
    }
}
