//! Fusion: a song circle that raises STR, VIT and AGI.
//! Registered ids: 2307.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use super::change_music::strings;
use super::classic::{Song, play};

const STR: [i32; 5] = [3, 4, 5, 6, 7];
const VIT: [i32; 5] = [3, 4, 5, 6, 7];
const AGI: [i32; 5] = [5, 6, 7, 8, 9];
const FIELDS: [(&str, Field); 3] =
    [("Fusion_STR", |s| &mut s.str_skill), ("Fusion_VIT", |s| &mut s.vit_skill), ("Fusion_AGI", |s| &mut s.agi_skill)];

// intentional: the filter is the negation of `check_valid_attack_target`, so it also takes the caster, partners and
// mobs that cannot be attacked
fn not_attackable(w: &mut World, caster: ActorKey, act: ActorKey) -> bool {
    !check_valid_attack_target(w, caster, act)
}

static FUSION: Song = Song {
    name: "Fusion",
    caster: "Fusion_Caster",
    life: |lv| 30000 + 30000 * lv,
    caster_life: |lv| 30000 + 30000 * lv,
    start,
    end,
    filter: not_attackable,
};

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Plays the song circle (`play`) with a task life of 30000 + 30000 * lv ms. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    play(w, s, arg, lv, &FUSION);
}

/// Adds STR/VIT/AGI from the tables at index `level - 1` and broadcasts `ChangeStatus`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(c.skill.as_ref().map_or(0, |k| k.level));
    // level 0 or above 5 is not in the skill data; such a level adds 0
    let v = |t: [i32; 5]| lv.checked_sub(1).and_then(|i| t.get(i)).copied().unwrap_or(0);
    let [(k1, f1), (k2, f2), (k3, f3)] = FIELDS;
    var_stat::start(w, a, c, &[(k1, f1, v(STR)), (k2, f2, v(VIT)), (k3, f3, v(AGI))]);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// Removes the bonuses and broadcasts `ChangeStatus`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;
    use crate::group13::active::spell::c2_2::bard::classic::tests::run_song;

    /// lv 2: caster buff 90000; the first tick gives Fusion 90000 to the PC and the partner (not attackable), not
    /// to the mob; STR +4.
    #[tokio::test(start_paused = true)]
    async fn fusion_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, partner, mob) = (fx.pc, fx.partner, fx.mob);
        let (first, tick) = run_song(&mut fx, 2307, 2).await;
        assert!(first.contains(&apply("Fusion_Caster", pc, 90000)));
        assert!(tick.contains(&apply("Fusion", pc, 90000)));
        assert!(tick.contains(&apply("Fusion", partner, 90000)));
        assert!(!tick.iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == mob)));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.str_skill).ok(), Some(4));
        assert!(fx.rng_args().is_empty());
        fx.t.advance(91_000).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.str_skill).ok(), Some(0));
        fx.check_clean("2307");
    }
}
