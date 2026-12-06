//! Classic (Bard): a song circle raising HP/MP/SP of the PCs and pets in it; also the song circle shared by the Bard
//! songs.
//! Registered ids: 2313.

use std::any::Any;

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, Behavior, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i16_f64};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::spatial::get_length_d;
use lumeris_skill::kit::common::{bc, hpmpsp, set_flag};
use lumeris_skill::kit::stand_still::end_self;
use lumeris_skill::kit::{Ticker, area, default_buff, ground};
use lumeris_skill::prelude::*;

use super::change_music::strings;

/// One song circle: the member addition, the caster's `Playing` buff and the member filter.
pub(crate) struct Song {
    /// Addition given to the members.
    pub name: &'static str,
    /// The caster's `*_Caster` Playing buff.
    pub caster: &'static str,
    /// The ticker life `L` by level (members get `L - count * 500`).
    pub life: fn(i32) -> i32,
    /// The caster buff life by level.
    pub caster_life: fn(i32) -> i32,
    pub start: BehFn,
    pub end: BehFn,
    /// `pc_or_pet` for all songs but Fusion.
    pub filter: fn(&mut World, ActorKey, ActorKey) -> bool,
}

/// The common song filter.
pub(crate) fn pc_or_pet(w: &mut World, _caster: ActorKey, act: ActorKey) -> bool {
    w.resolve(act).is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Pc | ActorType::Pet))
}

/// Plays a song: a circle at the caster's cell, its ticker (due 0, period 500 ms, `L / 500` ticks), the caster's
/// `Playing` buff, then the caster's previous song circle is deleted. RNG: none.
pub(crate) fn play(w: &mut World, s: ActorKey, arg: &SkillArg, lv: u8, song: &'static Song) {
    let Some((map_id, x, y)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(circle) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let life = (song.life)(i32::from(lv));
    let st = Activator { song, caster: s, circle, pos: (x, y), arg: arg.partial_clone(), count: 0, count_max: life / 500, life };
    Ticker::new("Activator", st, tick).start(w, 0, 500);
    let c = (song.caster_life)(i32::from(lv));
    let b = default_buff(arg.skill.clone(), song.caster, c, c, FnBehavior { start: Some(playing_on), end: Some(playing_off), ..Default::default() });
    additions::apply(w, s, b);
    let old = w.actor_mut(s).ok().and_then(|a| a.skill_song.replace(circle));
    if let Some(old) = old {
        ground::remove(w, old);
    }
}

fn playing_on(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Playing, true);
    bc(w, a);
}

// intentional: any song's caster buff ending clears `Playing`, even while another song plays
fn playing_off(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Playing, false);
    bc(w, a);
}

/// State of a song circle's ticker.
struct Activator {
    song: &'static Song,
    caster: ActorKey,
    circle: ActorKey,
    pos: (i16, i16),
    arg: SkillArg,
    count: i32,
    count_max: i32,
    life: i32,
}

/// While `count < count_max`: every filtered actor within 200 of the circle (the circle excluded) without the
/// addition gets it for `L - count * 500` ms (period 200 ms, leashed); SKILL from the circle. Then the ticker stops
/// and the circle is deleted. RNG: none.
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    // security: a replaced song's circle is gone, so its ticker stops here instead of buffing at the old spot
    if w.resolve(st.circle).is_none() {
        w.deactivate_task(me);
        return Ok(());
    }
    if st.count < st.count_max {
        st.arg.affected_actors.clear();
        for act in area::area(w, st.circle, 200, false) {
            if (st.song.filter)(w, st.caster, act) && !additions::has(w, act, st.song.name) {
                let life = st.life - st.count * 500;
                let mut b = default_buff(st.arg.skill.clone(), st.song.name, life, 200, FnBehavior::default());
                b.beh = vec![Box::new(Member { start: st.song.start, end: st.song.end, pos: st.pos })];
                additions::apply(w, act, b);
            }
        }
        ground::send_skill(w, st.circle, &st.arg, false);
        st.count += 1;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.circle);
    }
    Ok(())
}

/// A member's song buff: the song's start/end and the 200 ms leash to the circle's cell (the leash stays on that
/// cell after the circle is deleted).
struct Member {
    start: BehFn,
    end: BehFn,
    pos: (i16, i16),
}

impl Behavior for Member {
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        (self.start)(w, a, c);
    }
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        (self.end)(w, a, c);
    }
    /// Ends the buff once the member is more than 200 from the circle's cell.
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let Some((x, y)) = w.resolve(a).map(|m| (m.actor.x, m.actor.y)) else { return };
        if cast_i16_f64(get_length_d(self.pos.0, self.pos.1, x, y)) > 200 {
            let end = self.end;
            end_self(w, a, c, end);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

static CLASSIC: Song = Song {
    name: "Classic",
    caster: "HPSPMPUPCircle_Caster",
    life: |lv| 30000 + 30000 * lv,
    // intentional: the caster buff lasts `60000 * lv`, not the song life, as the client shows it
    caster_life: |lv| 60000 * lv,
    start,
    end,
    filter: pc_or_pet,
};

/// Needs strings (see `strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// Plays the song with `L = 30000 + 30000 * lv`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    play(w, s, arg, lv, &CLASSIC);
}

fn level(c: &AdditionCore) -> i32 {
    i32::from(c.skill.as_ref().map_or(0, |k| k.level))
}

/// Adds (sign +1) or removes (sign -1) the level's hp/mp/sp bonus, each as i16.
fn add(w: &mut World, a: ActorKey, lv: i32, sign: i16) {
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    s.hp_skill = s.hp_skill.wrapping_add(sign.wrapping_mul(cast_i16(300 * lv)));
    s.mp_skill = s.mp_skill.wrapping_add(sign.wrapping_mul(cast_i16(300 * lv)));
    s.sp_skill = s.sp_skill.wrapping_add(sign.wrapping_mul(cast_i16(25 + 75 * lv)));
}

/// hp/mp `+300 * lv`, sp `+25 + 75 * lv`, hpmpsp-update.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, level(c), 1);
    hpmpsp(w, a);
}

/// Takes the bonus back off, hpmpsp-update.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, level(c), -1);
    hpmpsp(w, a);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// A song cast by the fixture PC: `try_cast` -5 without strings, then 0 with them; returns the cast trace and the
    /// first tick's trace.
    pub(crate) async fn run_song(fx: &mut SkillFixture, id: u32, lv: u8) -> (Vec<Tr>, Vec<Tr>) {
        let pc = fx.pc;
        assert_eq!(cast(fx, id, pc, pc, lv).0, -5);
        give_strings(fx);
        assert_eq!(cast(fx, id, pc, pc, lv).0, 0);
        let first = fx.trace();
        fx.t.advance(0).await;
        (first, fx.trace())
    }

    pub(crate) fn hp_skill(fx: &SkillFixture, k: ActorKey) -> i16 {
        fx.t.w.actor(k).map(|a| a.status.hp_skill).unwrap_or_default()
    }

    /// lv 1 with an RIGHT_HAND2 item: circle at the PC, caster buff 60000, the PC (the partner is no PC/PET) gets
    /// Classic 60000 at the first tick, 59500 is never re-applied; 120 ticks, deleted at the 121st.
    #[tokio::test(start_paused = true)]
    async fn classic_lv1_trace() {
        let mut fx = SkillFixture::new();
        give_strings(&mut fx);
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2313, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }, apply("HPSPMPUPCircle_Caster", pc, 60000)]);
        assert!(flag(&fx, pc, BuffFlag::Playing));
        assert_eq!(placements(&fx), 1);
        fx.t.advance(0).await;
        assert_eq!(fx.trace(), [apply("Classic", pc, 60000)]);
        assert_eq!(hp_skill(&fx, pc), 300);
        fx.t.advance(59_600).await;
        assert_eq!(placements(&fx), 1);
        fx.t.advance(500).await;
        assert_eq!(placements(&fx), 0);
        fx.t.advance(1_000).await;
        assert_eq!(hp_skill(&fx, pc), 0);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2313");
    }

    /// The leash: a member farther than 200 from the circle loses the buff at the next 200 ms update.
    #[tokio::test(start_paused = true)]
    async fn classic_leash_ends_member() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        proc_only(&mut fx, 2313, pc, pc, 1);
        fx.t.advance(0).await;
        assert!(additions::has(&fx.t.w, pc, "Classic"));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.x += 300;
        }
        fx.t.advance(200).await;
        assert!(!additions::has(&fx.t.w, pc, "Classic"));
        assert_eq!(hp_skill(&fx, pc), 0);
    }

    /// A second song deletes the first circle and the first circle's ticker stops.
    #[tokio::test(start_paused = true)]
    async fn classic_replaced_song_stops() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        proc_only(&mut fx, 2313, pc, pc, 1);
        fx.t.advance(0).await;
        proc_only(&mut fx, 2313, pc, pc, 1);
        assert_eq!(placements(&fx), 1);
        fx.t.advance(0).await;
        fx.trace();
        // only one task is left: its ticks reach no new member (the PC already holds Classic)
        fx.t.advance(60_100).await;
        assert_eq!(placements(&fx), 0);
        fx.check_clean("2313 replaced");
    }

    /// Without strings: -5.
    #[test]
    fn classic_try_cast_no_strings() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2313, pc, pc, 1).0, -5);
    }
}
