//! Eraser skill 984: Eraser Master, attack, hit and critical bonus with a short sword, claw or gun.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{AdditionCore, Buff};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

type Field = fn(&mut Status) -> &mut i16;
const ATK: [Field; 4] = [|s| &mut s.min_atk2_skill, |s| &mut s.min_atk3_skill, |s| &mut s.max_atk2_skill, |s| &mut s.max_atk3_skill];
const MAD: &str = "MartialArtDamUp";

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>) -> bool {
    matches!(right, Some(ItemType::SHORT_SWORD | ItemType::CLAW | ItemType::GUN))
}

/// PCs only: applies the passive "EraserMaster", active with a SHORT_SWORD, CLAW or GUN in the right hand.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, s, arg, "EraserMaster", on, start, end);
}

/// Adds `v` to the "MartialArtDamUp" variable of the MartialArtDamUp passive.
// intentional: the change depends on which passive is applied first, and nothing reads the value; when the passive
// or its variable is absent nothing changes
fn bump_martial(w: &mut World, a: ActorKey, v: i32) {
    let Ok(x) = w.actor_mut(a) else { return };
    let Some(b) = x.status.additions.get_mut(MAD).and_then(|o| o.as_any_mut().downcast_mut::<Buff>()) else { return };
    if let Some(cur) = b.core.var_opt(MAD) {
        b.core.set_var(MAD, cur.wrapping_add(v));
    }
}

/// atk `15 + 15 * lv` on min/max atk2-3 (not slot 1), hit_melee `+10 + 6 * lv`, cri `+3 * lv` (as i16), then stores
/// `128 + 6 * lv` as "EraserMasteryMartialArtDamUp" and adds it to the MartialArtDamUp passive's value when present.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let (atk, hit, cri, mad) = (15 + lv * 15, 10 + 6 * lv, cast_i16(3 * lv), 128 + 6 * lv);
    let Ok(x) = w.actor_mut(a) else { return };
    c.set_var("EraserMasteryATK", atk);
    for f in ATK {
        let y = f(&mut x.status);
        *y = y.wrapping_add(cast_i16(atk));
    }
    c.set_var("EraserMasteryHIT", hit);
    x.status.hit_melee_skill = x.status.hit_melee_skill.wrapping_add(cast_i16(hit));
    c.set_var("EraserCriUp", i32::from(cri));
    x.status.cri_skill = x.status.cri_skill.wrapping_add(cri);
    c.set_var("EraserMasteryMartialArtDamUp", mad);
    bump_martial(w, a, mad);
}

/// Subtracts the stored values, takes "EraserMasteryMartialArtDamUp" (as i16) back from MartialArtDamUp and removes
/// that key.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    let atk = cast_i16(c.var("EraserMasteryATK"));
    for f in ATK {
        let y = f(&mut x.status);
        *y = y.wrapping_sub(atk);
    }
    x.status.hit_melee_skill = x.status.hit_melee_skill.wrapping_sub(cast_i16(c.var("EraserMasteryHIT")));
    x.status.cri_skill = x.status.cri_skill.wrapping_sub(cast_i16(c.var("EraserCriUp")));
    bump_martial(w, a, -i32::from(cast_i16(c.var("EraserMasteryMartialArtDamUp"))));
    c.vars.retain(|(k, _)| k != "EraserMasteryMartialArtDamUp");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, round_trip, run, traced};

    #[test]
    fn eraser_master_trace() {
        assert!(active(Some(ItemType::SHORT_SWORD)) && active(Some(ItemType::CLAW)) && active(Some(ItemType::GUN)));
        assert!(!active(Some(ItemType::SWORD)));
        traced(&mut SkillFixture::new(), 984, 1, "EraserMaster", false);
        let f = |s: &Status| {
            [s.max_atk1_skill, s.min_atk2_skill, s.min_atk3_skill, s.max_atk2_skill, s.max_atk3_skill, s.hit_melee_skill, s.cri_skill]
        };
        round_trip(984, 5, "EraserMaster", (start, end), f, [0, 90, 90, 90, 90, 40, 15]);
    }

    /// MartialArtDamUp lv 3 (30) gains 128+6*2 = 140 while EraserMaster lv 2 runs, and loses it at its end.
    #[test]
    fn eraser_master_moves_martial_art_dam_up() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        run(&mut fx, 125, pc, pc, 3);
        forced(&mut fx, 984, 2, "EraserMaster", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, MAD, MAD), Some(170));
        additions::remove(&mut fx.t.w, pc, "EraserMaster");
        assert_eq!(additions::variable(&fx.t.w, pc, MAD, MAD), Some(30));
    }
}
