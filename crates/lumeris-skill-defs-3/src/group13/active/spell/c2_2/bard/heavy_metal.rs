//! Heavy Metal: a song circle that raises melee and ranged avoid.
//! Registered ids: 2311.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

use super::change_music::strings;
use super::classic::{Song, pc_or_pet, play};

static HEAVY_METAL: Song = Song {
    name: "HeavyMetal",
    caster: "HeavyMetal_Caster",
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
    play(w, s, arg, lv, &HEAVY_METAL);
}

fn avoid(w: &mut World, a: ActorKey, c: &AdditionCore, sign: i16) {
    let v = sign.wrapping_mul(cast_i16(2 + 8 * i32::from(c.skill.as_ref().map_or(0, |k| k.level))));
    if let Ok(x) = w.actor_mut(a) {
        x.status.avoid_melee_skill = x.status.avoid_melee_skill.wrapping_add(v);
        x.status.avoid_ranged_skill = x.status.avoid_ranged_skill.wrapping_add(v);
    }
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// Melee and ranged avoid +(2 + 8 * level), then broadcasts `ChangeStatus`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    avoid(w, a, c, 1);
}

/// Takes the avoid bonus back and broadcasts `ChangeStatus`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    avoid(w, a, c, -1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;
    use crate::group13::active::spell::c2_2::bard::classic::tests::run_song;

    /// lv 1: only the PC (PC/PET filter) gets HeavyMetal 60000, avoid +10/+10.
    #[tokio::test(start_paused = true)]
    async fn heavy_metal_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (first, tick) = run_song(&mut fx, 2311, 1).await;
        assert!(first.contains(&apply("HeavyMetal_Caster", pc, 60000)));
        assert_eq!(tick, [apply("HeavyMetal", pc, 60000)]);
        let av = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.avoid_melee_skill, a.status.avoid_ranged_skill)).ok();
        assert_eq!(av(&fx), Some((10, 10)));
        fx.t.advance(61_000).await;
        assert_eq!(av(&fx), Some((0, 0)));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2311");
    }
}
