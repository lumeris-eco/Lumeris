//! Hawkeye skill 985: Hawkeye Master, attack, hit and critical bonus.

use lumeris_db::item::ItemType;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

type Field = fn(&mut Status) -> &mut i16;
const ATK: [Field; 6] = [
    |s| &mut s.max_atk1_skill,
    |s| &mut s.max_atk2_skill,
    |s| &mut s.max_atk3_skill,
    |s| &mut s.min_atk1_skill,
    |s| &mut s.min_atk2_skill,
    |s| &mut s.min_atk3_skill,
];

/// `-14` unless the right hand holds a BOW, GUN, EXGUN or DUALGUN (never consulted for a passive).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if is_equipment_right(w, s, &[ItemType::BOW, ItemType::GUN, ItemType::EXGUN, ItemType::DUALGUN]) { 0 } else { -14 }
}

/// Applies the always-active passive "HawkeyeMaster" on `d`. RNG: none.
// intentional: there is no weapon gate, and the hit bonus goes to melee hit
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, d, arg, "HawkeyeMaster", true, start, end);
}

/// `15 + 15 * lv` on max/min atk1-3 (stored under one key), hit_melee `+10 + 6 * lv`, cri `+3 * lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let (atk, hit, cri) = (15 + 15 * lv, 10 + 6 * lv, 3 * lv);
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    c.set_var("HawkeyeMaster_atk", atk);
    for f in ATK {
        let y = f(s);
        *y = y.wrapping_add(cast_i16(atk));
    }
    c.set_var("HawkeyeMaster_hit", hit);
    s.hit_melee_skill = s.hit_melee_skill.wrapping_add(cast_i16(hit));
    c.set_var("HawkeyeMaster_cri", cri);
    s.cri_skill = s.cri_skill.wrapping_add(cast_i16(cri));
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    let atk = cast_i16(c.var("HawkeyeMaster_atk"));
    for f in ATK {
        let y = f(s);
        *y = y.wrapping_sub(atk);
    }
    s.hit_melee_skill = s.hit_melee_skill.wrapping_sub(cast_i16(c.var("HawkeyeMaster_hit")));
    s.cri_skill = s.cri_skill.wrapping_sub(cast_i16(c.var("HawkeyeMaster_cri")));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, traced, try_};
    use crate::group16::passive::fighter::c3_0::gladiator::sword_master::tests::f;

    /// Active with empty hands; lv 3: atk +60, hit_melee +28, cri +9.
    #[test]
    fn hawkeye_master_trace() {
        traced(&mut SkillFixture::new(), 985, 3, "HawkeyeMaster", true);
        round_trip(985, 3, "HawkeyeMaster", (start, end), f, [60, 60, 60, 60, 60, 60, 28, 0, 9]);
    }

    #[test]
    fn hawkeye_master_try_cast_needs_a_ranged_weapon() {
        assert_eq!(try_(&mut SkillFixture::new(), 985, 1), -14);
    }
}
