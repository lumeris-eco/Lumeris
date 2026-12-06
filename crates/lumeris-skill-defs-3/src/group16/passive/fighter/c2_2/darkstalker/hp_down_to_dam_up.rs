//! Dark Stalker skill 979: attack bonus that grows as HP drops.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::apply_passive;

const FIELDS: [(&str, Field); 6] = [
    ("HpDownToDamUp_max_atk1", |s| &mut s.max_atk1_skill),
    ("HpDownToDamUp_max_atk2", |s| &mut s.max_atk2_skill),
    ("HpDownToDamUp_max_atk3", |s| &mut s.max_atk3_skill),
    ("HpDownToDamUp_min_atk1", |s| &mut s.min_atk1_skill),
    ("HpDownToDamUp_min_atk2", |s| &mut s.min_atk2_skill),
    ("HpDownToDamUp_min_atk3", |s| &mut s.min_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "HpDownToDamUp" on the caster; the HP band is only evaluated when the passives
/// are refreshed. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "HpDownToDamUp", true, start, end);
}

/// The damage factor of the HP band, with the HP percent computed as `hp / max_hp * 100` in u32.
// intentional: the integer division gives 100 at full HP and 0 below, so the bonus is 0 at full HP and 0.1 at any
// lower HP (client-visible stats)
fn dam_up(hp: u32, max_hp: u32) -> Option<f32> {
    let pct = hp.checked_div(max_hp)?.wrapping_mul(100);
    Some(match pct {
        81..=100 => 0.0,
        61..=80 => 0.04,
        41..=60 => 0.06,
        21..=40 => 0.08,
        0..=20 => 0.1,
        _ => 0.0,
    })
}

/// `max_atk_bs * factor` on max_atk1-3 and `min_atk_bs * factor` on min_atk1-3, both truncated to i32.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(x) = w.actor(a) else { return };
    // MaxHP 0 ends the handler here without a bonus
    let Some(d) = dam_up(x.hp, x.max_hp) else { return };
    let (max, min) = (cast_i32_f32(f32::from(x.status.max_atk_bs) * d), cast_i32_f32(f32::from(x.status.min_atk_bs) * d));
    let list: Vec<_> = FIELDS.iter().enumerate().map(|(i, &(k, f))| (k, f, if i < 3 { max } else { min })).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    /// Full HP: no bonus.
    #[test]
    fn hp_down_to_dam_up_trace() {
        let mut fx = SkillFixture::new();
        traced(&mut fx, 979, 1, "HpDownToDamUp", true);
        assert_eq!(st(&fx, fx.pc).max_atk1_skill, 0);
    }

    /// HP 999/1000 counts as 0% (integer division) → factor 0.1; max_atk_bs 105 → +10, min_atk_bs 50 → +5.
    #[test]
    fn hp_down_to_dam_up_integer_division() {
        assert_eq!(dam_up(1000, 1000), Some(0.0));
        assert_eq!(dam_up(999, 1000), Some(0.1));
        assert_eq!(dam_up(1, 1000), Some(0.1));
        assert_eq!(dam_up(1, 0), None);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 999;
            (a.status.max_atk_bs, a.status.min_atk_bs) = (105, 50);
        }
        forced(&mut fx, 979, 1, "HpDownToDamUp", start, end);
        let s = st(&fx, pc);
        assert_eq!([s.max_atk1_skill, s.max_atk3_skill, s.min_atk1_skill, s.min_atk3_skill], [10, 10, 5, 5]);
        additions::remove(&mut fx.t.w, pc, "HpDownToDamUp");
        assert_eq!(st(&fx, pc).max_atk1_skill, 0);
    }
}
