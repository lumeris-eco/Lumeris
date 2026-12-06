//! Command skill 2282: a grenade on the cast cell that slows the actors around it.
//! Registered ids: 2282.

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::at;

const RATE: [i32; 4] = [0, 40, 55, 70];
const LIFE: [i32; 4] = [0, 10000, 9000, 8000];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Each valid target within 350 of the cast cell (no skill actor is placed) rolls slow-foot at `RATE[lv]` → move speed
/// down for `LIFE[lv]` ms. RNG: one `rnd(0, 99)` per target.
// Levels above 3 use the level-3 entries.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (rate, life) = (at(&RATE, lv).unwrap_or(0), at(&LIFE, lv).unwrap_or(0));
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    for act in area::targets_xy(w, s, x, y, 350) {
        if can_addition_apply_default(w, s, act, DefaultAdditions::SlowFoot, rate) {
            let b = move_speed_down(w, arg.skill.clone(), act, life);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 9 clamps to lv 3 (rate 70, 8000 ms); the mob near the cast cell draws once.
    #[test]
    fn flash_hand_grenade_clamped_level_trace() {
        let mut fx = SkillFixture::new();
        fx.script([69]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2282, 9, pc, mob);
        let info = fx.t.w.resolve(mob).and_then(|a| fx.t.w.maps.get(&a.actor.map_id)).map(|m| m.info);
        let Some(info) = info else { panic!("fixture map") };
        arg.x = lumeris_db::global::pos_x16to8(MOB_POS.0, info.width);
        arg.y = lumeris_db::global::pos_y16to8(MOB_POS.1, info.height);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 9));
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
        let tr = fx.trace();
        assert!(tr.iter().any(|t| matches!(t, lumeris_skill::prelude::Tr::Apply { target, life: 8000, .. } if *target == mob)));
    }
}
