//! Pop Music: a song circle that raises DEX, INT and MAG.
//! Registered ids: 2308.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use super::change_music::strings;
use super::classic::{Song, pc_or_pet, play};

const DEX: [i32; 5] = [6, 7, 8, 9, 10];
const INT: [i32; 5] = [5, 6, 7, 9, 10];
const MAG: [i32; 5] = [5, 6, 7, 9, 10];
const FIELDS: [(&str, Field); 3] =
    [("PopMusic_DEX", |s| &mut s.dex_skill), ("PopMusic_INT", |s| &mut s.int_skill), ("PopMusic_MAG", |s| &mut s.mag_skill)];

static POP_MUSIC: Song = Song {
    name: "PopMusic",
    caster: "MAGINTDEXUPCircle_Caster",
    life: |lv| 30000 + 30000 * lv,
    caster_life: |lv| 30000 + 30000 * lv,
    start,
    end,
    filter: pc_or_pet,
};

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Plays the song circle (`play`) with a task life of 30000 + 30000 * lv ms. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    play(w, s, arg, lv, &POP_MUSIC);
}

/// Adds DEX/INT/MAG from the tables at index `level - 1` and broadcasts `ChangeStatus`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(c.skill.as_ref().map_or(0, |k| k.level));
    // level 0 or above 5 is not in the skill data; such a level adds 0
    let v = |t: [i32; 5]| lv.checked_sub(1).and_then(|i| t.get(i)).copied().unwrap_or(0);
    let [(k1, f1), (k2, f2), (k3, f3)] = FIELDS;
    var_stat::start(w, a, c, &[(k1, f1, v(DEX)), (k2, f2, v(INT)), (k3, f3, v(MAG))]);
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

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;
    use crate::group13::active::spell::c2_2::bard::classic::tests::run_song;

    /// lv 4: PopMusic 150000 on the PC, DEX/INT/MAG +9/+9/+9.
    #[tokio::test(start_paused = true)]
    async fn pop_music_lv4_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (first, tick) = run_song(&mut fx, 2308, 4).await;
        assert!(first.contains(&apply("MAGINTDEXUPCircle_Caster", pc, 150000)));
        assert_eq!(tick, [apply("PopMusic", pc, 150000)]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.dex_skill, a.status.int_skill, a.status.mag_skill)).ok();
        assert_eq!(st(&fx), Some((9, 9, 9)));
        fx.t.advance(151_000).await;
        assert_eq!(st(&fx), Some((0, 0, 0)));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2308");
    }
}
