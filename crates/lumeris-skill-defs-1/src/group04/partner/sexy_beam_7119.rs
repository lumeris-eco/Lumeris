//! Partner skill 7119: area magic hit that marks each target with "DamageUp".
//! Registered ids: 7119.

use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f64};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, dead, hp, live, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The partner skill effect row parameters `(factor, aoe, element)`; a missing or out-of-range value falls back to
/// 1.0, 3 and Neutral.
pub(crate) fn row_params(id: u32) -> (f32, u8, Element) {
    let e = gd().partners.get_skill_effect(id);
    let factor = e.filter(|e| e.power > 0).map_or(1.0, |e| e.power as f32 / 100.0);
    let aoe = e.filter(|e| e.aoe > 1).map_or(3, |e| e.aoe);
    let elem = e.filter(|e| e.element <= 6).and_then(|e| Element::from_u8(e.element)).unwrap_or(Element::Neutral);
    (factor, aoe, elem)
}

/// `((aoe - 1) / 2.0 * 145)` truncated to i16, at least 145.
pub(crate) fn radius(aoe: u8) -> i16 {
    cast_i16(cast_i32_f64((f64::from(aoe) - 1.0) / 2.0 * 145.0)).max(145)
}

/// Needs a live, valid attack target `d`. Takes factor, aoe and element from the effect row; hits every actor within
/// `radius(aoe)` of `d` (self included) except HP 0, dead and invalid attack targets (just `d` when none remain) with
/// `magic_attack_6`, then puts the 30 s "DamageUp" mark on each target still alive. RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if !live(w, d) || !check_valid_attack_target(w, s, d) {
        return;
    }
    let (factor, aoe, elem) = row_params(arg.skill.as_ref().map_or(0, |k| k.id()));
    let mut hostiles: Vec<_> = area::area(w, d, radius(aoe), true)
        .into_iter()
        .filter(|&a| hp(w, a) != 0 && !dead(w, a) && check_valid_attack_target(w, s, a))
        .collect();
    if hostiles.is_empty() {
        hostiles.push(d);
    }
    magic_attack_6(w, s, &hostiles, arg, elem, factor);
    for a in hostiles {
        if dead(w, a) {
            continue;
        }
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, a, default_buff(arg.skill.clone(), "DamageUp", 30000, 30000, beh));
    }
}

fn mark(w: &mut World, a: ActorKey, lv: u8) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.damage_up_lv = lv;
    }
    set_flag(w, a, BuffFlag::GetDamageUpDamageMark3RD, lv != 0);
    bc(w, a, true);
}

/// Sets the damage-up mark (level 1).
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    mark(w, a, 1);
}

/// Clears the damage-up mark.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    mark(w, a, 0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, relement};

    #[test]
    fn radius_table() {
        assert_eq!([radius(1), radius(3), radius(5), radius(7)], [145, 145, 290, 435]);
    }

    #[test]
    fn sexy_beam_trace() {
        let mut fx = SkillFixture::new();
        let (factor, _, elem) = row_params(7119);
        fx.script([0]);
        fcast!(fx, 7119, partner, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        let tr = fx.trace();
        assert_eq!(
            tr,
            [
                Tr::Magic { n: 1, element: elem as u8, k: factor },
                relement(),
                Tr::Apply { name: "DamageUp".into(), target: fx.mob, life: 30000 },
            ]
        );
        assert_eq!(fx.t.w.actor(fx.mob).unwrap().status.damage_up_lv, 1);
    }
}
