//! Barrier Shield: a toggled magic-resist buff that lowers defence and drains MP every second.
//! Registered ids: 3388.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use super::force_master::{bc, flag};

const DEF_DOWN: [i32; 6] = [0, 100, 95, 85, 75, 60];
const MP_DOWN: [u32; 6] = [0, 30, 25, 20, 15, 10];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Toggles on `d`: absent → "BarrierShield" for 600000 ms with a 1000 ms update that drains MP; present → ends it
/// (its end handler runs). No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if additions::has(w, d, "BarrierShield") {
        additions::end_only(w, d, "BarrierShield");
        return;
    }
    let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "BarrierShield", 600_000, 1000, beh));
}

// A level above 5 uses the lv 5 row (the top level in the skill data).
fn row(c: &AdditionCore) -> usize {
    lv_index(c).min(DEF_DOWN.len() - 1)
}

/// Costs `MP_DOWN[lv]` MP a second; without enough MP the buff ends, then BUFF_CHANGE; the HP/MP/SP update goes out
/// every tick.
// intentional: when MP runs out the client gets BUFF_CHANGE twice (once from `end`, once here).
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let cost = MP_DOWN[row(c)];
    if w.resolve(a).is_some_and(|x| x.actor.mp < cost) {
        additions::end_self(w, a, c, end);
        bc(w, a, true);
    } else if let Ok(x) = w.actor_mut(a) {
        x.mp -= cost;
    }
    broadcast(w, EventType::HpmpspUpdate, None, a, true);
}

/// `def_skill -= DEF_DOWN[lv]`, or minus the whole def when def < that; sets DefRateDown and MagicResist3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let down = DEF_DOWN[row(c)];
    let Some(def) = w.resolve(a).map(|x| i32::from(x.actor.status.def)) else { return };
    let v = if def - down < 0 { i32::from(lumeris_map_core::combat::numcast::cast_i16(def)) } else { down };
    c.set_var("BarrierShield_Def", v);
    add(w, a, |s| &mut s.def_skill, v.wrapping_neg());
    flag(w, a, BuffFlag::DefRateDown, true);
    flag(w, a, BuffFlag::MagicResist3RD, true);
    bc(w, a, true);
}

/// Gives the stored def back and clears DefRateDown and MagicResist3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.def_skill, c.var("BarrierShield_Def"));
    flag(w, a, BuffFlag::DefRateDown, false);
    flag(w, a, BuffFlag::MagicResist3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    /// lv 3: on, flags set; a recast toggles it off; no draw.
    #[test]
    fn barrier_shield_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3388, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "BarrierShield".into(), target: pc, life: 600_000 }]);
        assert!(
            fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::MagicResist3RD) && a.buff.test(BuffFlag::DefRateDown))
        );
        assert_eq!(cast(&mut fx, 3388, 3, pc, pc), 0);
        assert!(!additions::has(&fx.t.w, pc, "BarrierShield"));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(BuffFlag::MagicResist3RD)));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.def_skill).ok(), Some(0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3388");
    }

    /// def 40 < 85: only 40 is taken (and given back).
    #[test]
    fn barrier_shield_def_floor() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.def = 40;
        }
        run(&mut fx, 3388, 3, mob, mob);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.def_skill).ok(), Some(-40));
        additions::remove(fx.w(), mob, "BarrierShield");
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.def_skill).ok(), Some(0));
    }

    /// MP 45 at lv 1 (30/s): one tick drains to 15, the next ends the buff.
    #[tokio::test(start_paused = true)]
    async fn barrier_shield_drains_mp_then_ends() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.mp = 45;
        }
        run(&mut fx, 3388, 1, mob, mob);
        fx.t.advance(1001).await;
        assert_eq!(fx.t.w.actor(mob).map(|a| a.mp).ok(), Some(15));
        fx.t.advance(1000).await;
        assert!(!additions::has(&fx.t.w, mob, "BarrierShield"));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.mp).ok(), Some(15));
        fx.check_clean("3388 mp");
    }
}
