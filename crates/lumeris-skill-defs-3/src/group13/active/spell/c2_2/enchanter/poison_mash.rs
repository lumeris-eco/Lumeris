//! Poison Mash: a placed poison swamp that deals fixed earth damage every 500 ms; needs an earth tile. Mobs use it
//! too, with a pre-cast ground check.
//! Registered ids: 3046, 7573.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::numcast::{cast_i16, cast_u32_f32};
use lumeris_map_core::combat::damage::fix_attack_2;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use super::acid_mist::{ground_check, ground_ok};

const LIFETIME: [i32; 6] = [0, 30000, 20000, 16000, 14000, 10000];
const TIMES: [i32; 6] = [0, 60, 40, 33, 28, 20];

/// Needs an earth tile at the cast cell (`ground_check`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg, _mob_use: bool) -> i32 {
    ground_check(w, s, arg, Element::Earth)
}

/// Pre-cast check for mob and partner casts: the earth `ground_check` result goes into `arg.result` (nonzero aborts
/// the cast). No random draws.
pub fn before_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg, _lv: u8, _mob_use: bool) {
    arg.result = cast_i16(ground_check(w, s, arg, Element::Earth));
}

/// State of the Poison Mash ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
    lifetime: i32,
    times: i32,
    count: i32,
}

/// Mob use is always level 1. Re-checks the earth tile, places an actor at the cast cell and starts the ticker
/// (due 0, period 500 ms, `factor = 0.02 * lv`). No random draws here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 1 } else { lv };
    // the level is checked before anything is placed, so a level outside the tables places nothing and cannot
    // leave a stray placement on the map
    let (Some(&lifetime), Some(&times)) = (LIFETIME.get(usize::from(lv)), TIMES.get(usize::from(lv))) else { return };
    // the placement uses the caster's map, so a missing target is harmless
    let Some(map_id) = ground_ok(w, s, arg, Element::Earth) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Activator { s, actor, arg: arg.partial_clone(), factor: 0.02f32 * f32::from(lv), lifetime, times, count: 0 };
    Ticker::new("Activator", st, tick).start(w, 0, 500);
}

/// Excluded: a mob-type actor (mob, pet, golem, …) that flies.
fn flies(w: &World, a: ActorKey) -> bool {
    // a mob-type actor without base data counts as not flying
    w.resolve(a).and_then(|m| m.actor.as_mob()).and_then(|m| m.base_data.as_ref()).is_some_and(|b| b.fly)
}

/// While `lifetime > 0 && count < times`: `d` is the caster's `max_hp * factor` truncated to u32; clears
/// `affected_actors`; the valid attack targets within 300 of the placement, minus flyers, take fixed earth damage
/// `d`; then the skill packet, `lifetime -= 500`, `count += 1`. Afterwards the task stops and the placement is
/// removed. Random draws: those of `fix_attack_2`, per tick.
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    if st.lifetime > 0 && st.count < st.times {
        let max_hp = w.resolve(st.s).map_or(0, |a| a.actor.max_hp);
        let d = cast_u32_f32(max_hp as f32 * st.factor);
        st.arg.affected_actors.clear();
        let mut list = Vec::new();
        for i in area::area(w, st.actor, 300, false) {
            if check_valid_attack_target(w, st.s, i) && !flies(w, i) {
                list.push(i);
            }
        }
        fix_attack_2(w, st.s, &list, &mut st.arg, Element::Earth, d as f32);
        ground::send_skill(w, st.actor, &st.arg, false);
        st.lifetime -= 500;
        st.count += 1;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 5 at the mob's cell: d = 1000 * (0.02 * 5 = 0.099999994 in f32) truncated = 99, 20 ticks, deleted at the
    /// 21st.
    #[tokio::test(start_paused = true)]
    async fn poison_mash_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        set_elem(&mut fx, Element::Earth, 1);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.max_hp = 1000;
        }
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (1_000_000, 1_000_000);
        }
        let (r, _) = cast_with(&mut fx, 3046, pc, mob, 5, |a| (a.x, a.y) = (229, 27));
        assert_eq!(r, 0);
        fx.script([6000; 20]); // fixed damage: one weapon-wear roll per tick
        fx.t.advance(0).await;
        fx.t.advance(9_500).await;
        let tr = fx.trace();
        let fixes = tr.iter().filter(|t| **t == Tr::Fix { dmg: 99 }).count();
        assert!(fixes == 20, "{tr:?}");
        assert_eq!(fixes, 20);
        assert_eq!(placements(&fx), 1);
        fx.t.advance(500).await;
        assert_eq!(placements(&fx), 0);
        assert_eq!(fx.rng_args(), [(0, 6000); 20]);
    }

    /// Pre-cast results: -12 off earth, 0 on earth, -17 next to a placement.
    #[test]
    fn poison_mash_before_cast_results() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let e = entry(7573);
        let Some(bc) = e.before_cast else { panic!("7573 has a before_cast") };
        let mut a = arg(&fx, 7573, 1, mob, pc);
        (a.x, a.y) = PC_CELL;
        set_elem(&mut fx, Element::Earth, 0);
        bc(&mut fx.t.w, mob, Some(pc), &mut a, 1);
        assert_eq!(a.result, -12);
        set_elem(&mut fx, Element::Earth, 1);
        bc(&mut fx.t.w, mob, Some(pc), &mut a, 1);
        assert_eq!(a.result, 0);
        fx.t.step(|w| (e.proc)(w, mob, pc, &mut a, 3));
        assert_eq!(placements(&fx), 1);
        bc(&mut fx.t.w, mob, Some(pc), &mut a, 1);
        assert_eq!(a.result, -17);
    }

    /// Level 6 is outside the tables and places nothing.
    #[test]
    fn poison_mash_level_6_places_nothing() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        set_elem(&mut fx, Element::Earth, 1);
        cast_at_pc(&mut fx, 3046, pc, pc, 6);
        assert_eq!(placements(&fx), 0);
    }
}
