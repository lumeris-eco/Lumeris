//! Monster skills: element load follow-up, an elemental magic hit with a status chance at one cell.
//! Registered ids: 7664, 7665, 7666, 7667, 7668.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{DefaultAdditions as D, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _element: Element) -> i32 {
    0
}

/// Every valid target in the box of 100 around the auto-cast cell (nobody is excluded); per
/// target a 20 % status by element (Earth stone, Water freeze, Fire stun, Wind slow foot, Dark none, 3000 ms), then
/// `magic_attack_6(list, element, 1.8)`; `arg.d_actor = 0xFFFFFFFF`.
/// RNG: per target `w.rnd(0, 99)` (not for Dark) → [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, element: Element) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let list = area::targets_xy(w, s, x, y, 100);
    for &act in &list {
        let (which, make): (D, fn(&mut World, _, ActorKey, i32) -> _) = match element {
            Element::Earth => (D::Stone, concrete::stone),
            Element::Water => (D::Frozen, concrete::freeze),
            Element::Fire => (D::Stun, concrete::stun),
            Element::Wind => (D::SlowFoot, concrete::slow_foot),
            _ => continue,
        };
        // status roll
        if can_addition_apply_default(w, s, act, which, 20) {
            let b = make(w, arg.skill.clone(), act, 3000);
            additions::apply(w, act, b);
        }
    }
    magic_attack_6(w, s, &list, arg, element, 1.8);
    arg.d_actor = 0xFFFF_FFFF;
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group04::partner::partner_support_skills::common::relement;

    fn run(element: Element, draws: &[i32]) -> SkillFixture {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let info = fx.t.w.maps[&fx.t.w.actor(mob).unwrap().map_id].info;
        let mut arg = fx.arg(7664, 1, mob, pc);
        arg.x = pos_x16to8(PC_POS.0, info.width);
        arg.y = pos_y16to8(PC_POS.1, info.height);
        fx.script(draws.iter().copied());
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 1, element));
        assert_eq!(arg.d_actor, 0xFFFF_FFFF);
        fx
    }

    /// Fire at the PC's cell: the box of 100 holds PC, mob and partner; PC and partner are valid for the mob caster.
    /// Per target a stun roll (19 < 20 on the PC, 20 on the partner); statuses land before the magic hit, so the
    /// stunned PC also rolls armor wear `(0, 3500)` when hit.
    #[test]
    fn mob_element_load_seq_trace() {
        let mut fx = run(Element::Fire, &[19, 20, 0, 3500, 0]);
        assert_eq!(fx.rng_args(), [(0, 99), (0, 99), (0, 0), (0, 3500), (0, 0)]);
        let pc = fx.pc;
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: PC_POS, r: 100, n: 3 },
                Tr::Apply { name: "Stun".into(), target: pc, life: 3000 },
                Tr::Magic { n: 2, element: Element::Fire as u8, k: 1.8 },
                relement(),
            ]
        );
    }

    /// Dark draws no status roll.
    #[test]
    fn mob_element_load_seq_dark_no_status() {
        let fx = run(Element::Dark, &[0, 0]);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 0)]);
    }
}
