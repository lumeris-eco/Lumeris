//! Dark Stalker skill 2404, the follow-up of Flare Sting: a dark magic hit and one delayed HP burn.
//! Registered ids: 2404.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::damage::{apply_damage_1, magic_attack_1};
use lumeris_map_core::events::EventType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::at;

const FACTORS: [f32; 6] = [0.0, 5.0, 5.5, 6.0, 6.5, 7.0];
const PCT: [f32; 6] = [0.0, 0.009, 0.009, 0.012, 0.012, 0.015];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

struct Sting {
    s: ActorKey,
    d: ActorKey,
    arg: SkillArg,
    map_id: u32,
    pct: f32,
    lifetime: i32,
}

/// One `magic_attack_1` on `d` (dark, `FACTORS[lv]`) on a copy of the arg, then one tick at +1 s (period 1000,
/// lifetime 1000). RNG: [`magic_attack_1` draws]; the tick draws none, or [`magic_attack_1` draws] on a kill.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let mut clone = arg.partial_clone();
    magic_attack_1(w, s, d, &mut clone, Element::Dark, at(&FACTORS, lv).unwrap_or(0.0));
    let st = Sting { s, d, arg: clone, map_id, pct: at(&PCT, lv).unwrap_or(0.0), lifetime: 1000 };
    Ticker::new("FlareSting2", st, tick).start(w, 1000, 1000);
}

/// The tick: `lost = max_hp · pct` (truncated to u32). When HP is above it, HP drops by `lost` and hpmpsp-update goes
/// out; otherwise HP becomes 0 and `magic_attack_1(d, dark, 1.0)` runs. Then SKILL from `d`; the next tick deactivates.
// A target that has died, has left the world or is off the map of the cast ends the task untouched. The caster
// leaving that map does not stop the tick: the task holds its own keys for the caster and the target.
// The magic hit may skip a no-touch or possessed target and leave it alive at 0 HP, so the death path runs after it.
fn tick(w: &mut World, st: &mut Sting, me: TaskId) -> HResult {
    let live = w
        .resolve(st.d)
        .is_some_and(|d| d.actor.map_id == st.map_id && !d.actor.buff.test(BuffFlag::Dead) && d.actor.hp > 0);
    if st.lifetime <= 0 || !live {
        w.deactivate_task(me);
        return Ok(());
    }
    let Ok(a) = w.actor_mut(st.d) else { return Ok(()) };
    let lost = cast_u32_f32(a.max_hp as f32 * st.pct);
    if a.hp > lost {
        a.hp -= lost;
        broadcast(w, EventType::HpmpspUpdate, None, st.d, true);
    } else {
        a.hp = 0;
        magic_attack_1(w, st.s, st.d, &mut st.arg, Element::Dark, 1.0);
        st.lifetime = 0;
        if w.resolve(st.d).is_some_and(|d| d.actor.hp == 0 && !d.actor.buff.test(BuffFlag::Dead)) {
            apply_damage_1(w, st.s, st.d, 0, None);
        }
    }
    ground::send_skill(w, st.d, &st.arg, false);
    st.lifetime -= 1000;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 1: dark magic k 5.0 now; at +1 s the mob loses 100000·0.009 truncated = 899.
    #[tokio::test(start_paused = true)]
    async fn flare_sting2_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (100_000, 100_000);
        }
        let mut arg = fx.arg(2404, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Magic { n: 1, element: Element::Dark as u8, k: 5.0 }));
        assert_eq!(tr.last(), Some(&Tr::Task { name: "FlareSting2".into(), due: 1000 }));
        let before = fx.t.w.actor(mob).map(|a| a.hp).unwrap_or(0);
        fx.t.advance(1_001).await;
        assert_eq!(fx.t.w.actor(mob).map(|a| a.hp), Ok(before - 899));
    }

    /// A target that died before the tick is left alone (no HP write, no second magic hit).
    #[tokio::test(start_paused = true)]
    async fn flare_sting2_dead_target_tick_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script(mag1());
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2404, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.hp = 0;
        }
        fx.trace();
        fx.t.advance(2_001).await;
        assert!(fx.trace().iter().all(|t| !matches!(t, Tr::Magic { .. })));
    }

    /// The caster moving to another map does not cancel the tick: the task keeps the map and the target of the cast.
    #[tokio::test(start_paused = true)]
    async fn flare_sting2_ticks_after_caster_left() {
        let mut fx = SkillFixture::new();
        fx.script(mag1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (100_000, 100_000);
        }
        let mut arg = fx.arg(2404, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.map_id = a.map_id.wrapping_add(1);
        }
        let before = fx.t.w.actor(mob).map(|a| a.hp).unwrap_or(0);
        fx.t.advance(1_001).await;
        assert_eq!(fx.t.w.actor(mob).map(|a| a.hp), Ok(before - 899));
    }
}
