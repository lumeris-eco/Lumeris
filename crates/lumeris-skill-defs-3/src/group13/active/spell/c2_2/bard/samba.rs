//! Samba: a song circle that raises defence.
//! Registered ids: 2310.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::common::bc;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use super::change_music::strings;
use super::classic::{Song, pc_or_pet, play};

const LDEF: [i32; 6] = [0, 5, 7, 8, 9, 10];
const FIELDS: [(&str, Field); 2] = [("DefUpCircle_LDef", |s| &mut s.def_skill), ("DefUpCircle_RDef", |s| &mut s.def_add_skill)];

static SAMBA: Song = Song {
    name: "DefUpCircle",
    caster: "DefUpCircle_Caster",
    life: |lv| 6000 + 2000 * lv,
    caster_life: |lv| 6000 + 2000 * lv,
    start,
    end,
    filter: pc_or_pet,
};

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Plays the song circle "DefUpCircle" (`play`) with a task life of 6000 + 2000 * lv ms. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    play(w, s, arg, lv, &SAMBA);
}

/// def +{0,5,7,8,9,10}[lv], def_add +10 * lv, then broadcasts `ChangeStatus`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = c.skill.as_ref().map_or(0, |k| k.level);
    // level 6 and above is not in the skill data; such a level adds 0 def
    let l = LDEF.get(usize::from(lv)).copied().unwrap_or(0);
    let [(k1, f1), (k2, f2)] = FIELDS;
    var_stat::start(w, a, c, &[(k1, f1, l), (k2, f2, 10 * i32::from(lv))]);
    broadcast(w, EventType::ChangeStatus, None, a, true);
}

/// Removes the bonuses.
// intentional: the end sends the buff-change broadcast (`bc`), not `ChangeStatus`
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;
    use crate::group13::active::spell::c2_2::bard::classic::tests::run_song;

    /// lv 2: L 10000; DefUpCircle on the PC, def +7, def_add +20; the circle is gone after 20 ticks.
    #[tokio::test(start_paused = true)]
    async fn samba_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (first, tick) = run_song(&mut fx, 2310, 2).await;
        assert!(first.contains(&apply("DefUpCircle_Caster", pc, 10000)));
        assert_eq!(tick, [apply("DefUpCircle", pc, 10000)]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.def_skill, a.status.def_add_skill)).ok();
        assert_eq!(st(&fx), Some((7, 20)));
        fx.t.advance(10_100).await;
        assert_eq!(st(&fx), Some((0, 0)));
        assert_eq!(placements(&fx), 0);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2310");
    }
}
