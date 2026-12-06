//! Partner skill 6760: holy heal on the partner or its owner, with a 30 % cleanse.
//! Registered ids: 6760.

use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{CLEANSE9, cleanse, is_partner, owner};

/// HP ratio `hp as f32 / max_hp as f32`; 0.0 for a stale key.
fn ratio(w: &World, a: ActorKey) -> f32 {
    w.resolve(a).map_or(0.0, |x| x.actor.hp as f32 / x.actor.max_hp as f32)
}

/// 0 when the partner or its owner is below 75 % HP, else -1.
// a non-partner caster or a partner whose owner is gone gets -13 (no PC learns this skill)
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let Some(o) = owner(w, s).filter(|_| is_partner(w, s)) else { return -13 };
    if ratio(w, s) < 0.75 || ratio(w, o) < 0.75 { 0 } else { -1 }
}

/// Factor `-2.8 + cardinal_rank`; the partner picks itself (draw 1) or its owner (draw 2), heals it with
/// `magic_attack_4(IgnoreAll, Holy, factor)`, then `rnd(0, 99) < 30` removes [`CLEANSE9`] from it.
/// RNG: one `rnd(1, 2)` → [`magic_attack_4` draws] → one `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let factor = -2.8 + w.resolve(s).map_or(0.0, |x| x.actor.status.cardinal_rank);
    let a = w.rnd(1, 2);
    // a non-partner caster still makes the draw and heals itself
    let t = if is_partner(w, s) && a == 2 {
        // the draw is inclusive, so 2 picks the owner
        match owner(w, s) {
            Some(o) => o,
            None => return,
        }
    } else {
        s
    };
    magic_attack_4(w, s, t, arg, DefType::IgnoreAll, Element::Holy, factor);
    if w.rnd(0, 99) < 30 {
        cleanse(w, t, &CLEANSE9);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{relement, set_owner};

    fn with_owner() -> SkillFixture {
        let mut fx = SkillFixture::new();
        set_owner(&mut fx);
        fx
    }

    /// Partner AI path (no `try_cast`): draw 2 heals the owner, draw 29 < 30 cleanses it.
    #[test]
    fn the_revelation_of_kuo_trace() {
        let mut fx = with_owner();
        let (pa, mob) = (fx.partner, fx.mob);
        let mut arg = fx.arg(6760, 1, pa, mob);
        fx.script([2, 0, 29]);
        fx.t.step(|w| proc(w, pa, mob, &mut arg, 1));
        assert_eq!(fx.rng_args(), [(1, 2), (0, 0), (0, 99)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Holy as u8, k: -2.8 }, relement()]);
    }

    /// A non-partner caster consumes the first draw, then heals itself.
    #[test]
    fn the_revelation_of_kuo_non_partner() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(6760, 1, pc, mob);
        fx.script([2, 0, 6000, 30]);
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args(), [(1, 2), (0, 0), (0, 6000), (0, 99)]);
    }

    /// `try_cast`: full-HP partner and owner → -1; owner below 75 % → 0; a PC caster → -13.
    #[test]
    fn the_revelation_of_kuo_try_cast() {
        let mut fx = with_owner();
        let (pa, pc) = (fx.partner, fx.pc);
        let mut arg = fx.arg(6760, 1, pa, pa);
        assert_eq!(fx.t.step(|w| try_cast(w, pa, None, &mut arg)), -1);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 100;
        }
        assert_eq!(fx.t.step(|w| try_cast(w, pa, None, &mut arg)), 0);
        assert_eq!(fx.t.step(|w| try_cast(w, pc, None, &mut arg)), -13);
    }
}
