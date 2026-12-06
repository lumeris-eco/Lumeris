//! Rock and Roll: a song circle that raises critical rate.
//! Registered ids: 2312.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

use super::change_music::strings;
use super::classic::{Song, pc_or_pet, play};

static ROCK_AND_ROLL: Song = Song {
    name: "RockAndRoll",
    caster: "RockAndRoll_Caster",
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
    play(w, s, arg, lv, &ROCK_AND_ROLL);
}

fn cri(w: &mut World, a: ActorKey, c: &AdditionCore, sign: i16) {
    let v = sign.wrapping_mul(cast_i16(2 + 3 * i32::from(c.skill.as_ref().map_or(0, |k| k.level))));
    if let Ok(x) = w.actor_mut(a) {
        x.status.cri_skill = x.status.cri_skill.wrapping_add(v);
    }
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// cri +(2 + 3 * level), then broadcasts `ChangeStatus`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    cri(w, a, c, 1);
}

/// Takes the cri bonus back and broadcasts `ChangeStatus`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    cri(w, a, c, -1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;
    use crate::group13::active::spell::c2_2::bard::classic::tests::run_song;

    /// lv 3: RockAndRoll 120000 on the PC, cri +11.
    #[tokio::test(start_paused = true)]
    async fn rock_and_roll_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (first, tick) = run_song(&mut fx, 2312, 3).await;
        assert!(first.contains(&apply("RockAndRoll_Caster", pc, 120000)));
        assert_eq!(tick, [apply("RockAndRoll", pc, 120000)]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.cri_skill).ok(), Some(11));
        fx.t.advance(121_000).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.cri_skill).ok(), Some(0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2312");
    }
}
