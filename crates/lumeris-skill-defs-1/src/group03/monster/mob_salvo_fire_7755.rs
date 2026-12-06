//! MobSalvoFire: a volley of shots spread at random over the targets near the caster.
//! Registered ids: 7755.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every target within 300 of the caster (caster included) that passes `check_valid_attack_target` goes into
/// the list 8 times (grouped); then `n = list.len()` picks of `list[rnd(0, n-1)]` form the final list for
/// `physical_attack_2` Neutral, k 0.58.
/// RNG: n draws `rnd(0, n-1)` in order, then the `physical_attack` draws; none on an empty list.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let times = 8;
    let list: Vec<ActorKey> = area::targets(w, s, s, 300, true).into_iter().flat_map(|a| std::iter::repeat_n(a, times)).collect();
    if list.is_empty() {
        return;
    }
    let last = i32::try_from(list.len() - 1).unwrap_or(i32::MAX);
    let mut picked = Vec::with_capacity(list.len());
    for _ in 0..list.len() {
        // one draw per pick
        let i = w.rnd(0, last);
        if let Some(&a) = usize::try_from(i).ok().and_then(|i| list.get(i)) {
            picked.push(a);
        }
    }
    physical_attack_2(w, s, &picked, arg, Element::Neutral, 0.58f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC and partner: 16 slots, 16 picks `rnd(0, 15)`; 16 entries take the more-than-10-targets path of
    /// `physical_attack`.
    #[test]
    fn mob_salvo_fire_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let picks = [0, 15, 7, 8, 1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14];
        let mut script = picks.to_vec();
        for _ in 0..16 {
            script.extend(PHYS);
        }
        fx.script(script);
        let arg = cast(&mut fx, 7755, mob, pc, 1);
        let args = fx.t.w.rng_test.args();
        assert_eq!(args[..16], [(0, 15); 16]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: MOB_POS, r: 300, n: 3 }, Tr::Phys { n: 16, element: Element::Neutral as u8, atk_bonus: 0.58, def_type: 0, overload: 2 }]
        );
        let _ = arg;
        fx.check_clean("7755");
    }

    /// No valid target: no draw at all.
    #[test]
    fn mob_salvo_fire_empty() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        // the PC's only valid target is the mob; move it out of range
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.x += 2000;
        }
        fx.script([]);
        cast(&mut fx, 7755, pc, mob, 1);
        assert!(fx.rng_args().is_empty());
    }
}
