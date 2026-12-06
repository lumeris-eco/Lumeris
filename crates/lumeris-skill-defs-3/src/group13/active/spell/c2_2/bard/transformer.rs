//! Transformer: a song circle that raises ATK.
//! Registered ids: 2309.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::prelude::*;

use super::change_music::strings;
use super::classic::{Song, pc_or_pet, play};

static TRANSFORMER: Song = Song {
    name: "Transformer",
    caster: "ATKUPCircle_Caster",
    life: |lv| 6000 + 2000 * lv,
    // intentional: the caster buff outlasts the song
    caster_life: |lv| 30000 + 30000 * lv,
    start,
    end,
    filter: pc_or_pet,
};

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Plays the song circle (`play`) with a task life of 6000 + 2000 * lv ms. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    play(w, s, arg, lv, &TRANSFORMER);
}

/// max_atk1..3 `±= 18 * lv`, min_atk1..3 `±= 12 * lv` (each narrowed with `cast_i16`); no packet.
fn atk(w: &mut World, a: ActorKey, c: &AdditionCore, sign: i16) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |k| k.level));
    let (mx, mn) = (sign.wrapping_mul(cast_i16(18 * lv)), sign.wrapping_mul(cast_i16(12 * lv)));
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    for f in [&mut s.max_atk1_skill, &mut s.max_atk2_skill, &mut s.max_atk3_skill] {
        *f = f.wrapping_add(mx);
    }
    for f in [&mut s.min_atk1_skill, &mut s.min_atk2_skill, &mut s.min_atk3_skill] {
        *f = f.wrapping_add(mn);
    }
}

/// Adds the ATK bonus.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    atk(w, a, c, 1);
}

/// Takes the ATK bonus back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    atk(w, a, c, -1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;
    use crate::group13::active::spell::c2_2::bard::classic::tests::run_song;

    /// lv 1: song 8000, caster buff 60000 (outlasts the song); max_atk +18, min_atk +12.
    #[tokio::test(start_paused = true)]
    async fn transformer_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (first, tick) = run_song(&mut fx, 2309, 1).await;
        assert!(first.contains(&apply("ATKUPCircle_Caster", pc, 60000)));
        assert_eq!(tick, [apply("Transformer", pc, 8000)]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.max_atk3_skill, a.status.min_atk1_skill)).ok();
        assert_eq!(st(&fx), Some((18, 12)));
        fx.t.advance(8_100).await;
        assert_eq!(st(&fx), Some((0, 0)));
        assert!(lumeris_map_core::combat::additions::has(&fx.t.w, pc, "ATKUPCircle_Caster"));
        assert!(fx.rng_args().is_empty());
    }
}
