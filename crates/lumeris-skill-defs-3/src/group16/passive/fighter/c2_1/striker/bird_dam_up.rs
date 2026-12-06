//! Striker skill 6550: minimum attack bonus while the caster has a bird pet.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level, pet_of};

const FIELDS: [(&str, Field); 3] = [
    ("BirdDamUp_min_atk1", |s| &mut s.min_atk1_skill),
    ("BirdDamUp_min_atk2", |s| &mut s.min_atk2_skill),
    ("BirdDamUp_min_atk3", |s| &mut s.min_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the passive "BirdDamUp" on `d`, active only when the caster's pet is a BIRD type. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let active = pet_of(w, s, "BIRD").is_some_and(|(_, bird)| bird);
    apply_passive(w, d, arg, "BirdDamUp", active, start, end);
}

/// min_atk1-3 `+5 * lv` (5 more at lv 5).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let v = 5 * lv + if lv == 5 { 5 } else { 0 };
    let list: Vec<_> = FIELDS.iter().map(|&(k, f)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, round_trip, traced};

    /// No pet: stored inactive; a BIRD_* pet: active, lv 5 → +30 on min_atk1-3.
    #[test]
    fn bird_dam_up_trace() {
        traced(&mut SkillFixture::new(), 6550, 5, "BirdDamUp", false);
        let mut fx = SkillFixture::new();
        add_pet(&mut fx, MobType::BIRD, 100);
        traced(&mut fx, 6550, 5, "BirdDamUp", true);
        let f = |s: &lumeris_db::status::Status| [s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill];
        round_trip(6550, 5, "BirdDamUp", (start, end), f, [30, 30, 30]);
        round_trip(6550, 2, "BirdDamUp", (start, end), f, [10, 10, 10]);
    }
}
