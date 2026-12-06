//! Marionest skill 2370: Marionette Harmony, a stat and element buff matching the marionette.
//! Registered ids: 2370.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior};
use lumeris_skill::kit::stand_still::end_self;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const NAME: &str = "MarionetteHarmony";

/// Stat variable keys in start/end order: Str, Agi, Vit, Int, Dex, Mag, Hp, Mp, Sp.
const FIELDS: [(&str, var_stat::Field); 9] = [
    ("MarionetteStr", |s| &mut s.str_skill),
    ("MarionetteAgi", |s| &mut s.agi_skill),
    ("MarionetteVit", |s| &mut s.vit_skill),
    ("MarionetteInt", |s| &mut s.int_skill),
    ("MarionetteDex", |s| &mut s.dex_skill),
    ("MarionetteMag", |s| &mut s.mag_skill),
    ("MarionetteHp", |s| &mut s.hp_skill),
    ("MarionetteMp", |s| &mut s.mp_skill),
    ("MarionetteSp", |s| &mut s.sp_skill),
];

/// (marionette id, skill level `try_cast` requires, element, Str, Dex, Int, Vit, Agi, Mag, Hp, Mp, Sp).
type Row = (u32, u8, Element, [i32; 9]);
const ROWS: [Row; 5] = [
    (10050700, 1, Element::Neutral, [0, 0, 8, -8, 0, 16, 0, 300, 125]),
    (10027000, 2, Element::Earth, [9, 10, 0, -12, 18, 5, 200, 300, 100]),
    (10019300, 3, Element::Water, [0, 0, 18, -5, 0, 16, 200, 450, 125]),
    (10030001, 4, Element::Wind, [18, 5, -10, 25, -9, -16, 0, 500, 150]),
    (10021700, 5, Element::Fire, [18, 5, -10, 25, -9, -16, 300, 400, 150]),
];

fn marionette_id(w: &World, a: ActorKey) -> Option<u32> {
    w.pc(a).ok().and_then(|p| p.marionette.as_ref()).map(|m| m.id)
}

/// The PC's marionette must match the skill level
/// (Teddy L1, Pino L2, Ice spirit L3, Circuit machine L4, Phoenix L5), else -12.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let lv = arg.skill.as_ref().map_or(0, |k| k.level);
    let id = marionette_id(w, s);
    if ROWS.iter().any(|r| Some(r.0) == id && r.1 == lv) { 0 } else { -12 }
}

/// Puts the 180 s "MarionetteHarmony" buff, updated every 1000 ms, on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut b = default_buff(arg.skill.clone(), NAME, 180000, 1000, Default::default());
    b.beh = vec![Box::new(Harmony { ele: None })];
    additions::apply(w, d, b);
}

/// The handlers with the element of this buff.
// `ele` is kept per buff, so `end` takes the bonus off the element `start` raised; Teddy is Neutral
struct Harmony {
    ele: Option<Element>,
}

impl Behavior for Harmony {
    /// PC only: `elements_skill[ele] += 50` and the stat row of the marionette (an unlisted id adds 0s).
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        // a holder without a marionette gets nothing, and `end` then has nothing to take off
        let Some(id) = marionette_id(w, a) else { return };
        let (ele, v) = ROWS.iter().find(|r| r.0 == id).map_or((Element::Neutral, [0; 9]), |r| (r.2, r.3));
        let [str_, dex, int, vit, agi, mag, hp, mp, sp] = v;
        if let Ok(x) = w.actor_mut(a) {
            x.status.elements_skill[ele] = x.status.elements_skill[ele].wrapping_add(50);
        }
        self.ele = Some(ele);
        let vals = [str_, agi, vit, int, dex, mag, hp, mp, sp];
        let list: Vec<_> = FIELDS.iter().zip(vals).map(|(&(k, f), v)| (k, f, v)).collect();
        var_stat::start(w, a, c, &list);
    }

    /// Takes the element bonus and the stat row back off.
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let Some(ele) = self.ele else { return };
        if let Ok(x) = w.actor_mut(a) {
            x.status.elements_skill[ele] = x.status.elements_skill[ele].wrapping_sub(50);
        }
        var_stat::end(w, a, c, &FIELDS);
    }

    /// A PC whose marionette is gone or not one of the five ends the buff.
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if w.pc(a).is_ok() && !marionette_id(w, a).is_some_and(|id| ROWS.iter().any(|r| r.0 == id)) {
            end_self(w, a, c, |w, a, c| self.end(w, a, c));
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::cast_lv;
    use crate::group06::active::backpackers::c2_2::marionest::mario_earth_water::tests::set_marionette;

    fn stats(fx: &SkillFixture) -> (i32, i16, i16, i16) {
        fx.t.w.actor(fx.pc).map(|a| (a.status.elements_skill[Element::Fire], a.status.str_skill, a.status.vit_skill, a.status.hp_skill)).unwrap_or_default()
    }

    /// Phoenix at lv 5: Fire +50, Str +18, Vit +25, Hp +300 for 180 s; reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn marionette_harmony_lv5_trace() {
        let mut fx = SkillFixture::new();
        set_marionette(&mut fx, 10021700);
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast_lv(&mut fx, 2370, pc, pc, 5), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: NAME.into(), target: pc, life: 180000 }]);
        assert_eq!(stats(&fx), (50, 18, 25, 300));
        fx.t.advance(180_001).await;
        assert_eq!(stats(&fx), (0, 0, 0, 0));
    }

    /// The marionette goes away: the next 1 s update ends the buff.
    #[tokio::test(start_paused = true)]
    async fn marionette_harmony_ends_without_marionette() {
        let mut fx = SkillFixture::new();
        set_marionette(&mut fx, 10021700);
        fx.script([]);
        let pc = fx.pc;
        cast_lv(&mut fx, 2370, pc, pc, 5);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.marionette = None;
        }
        fx.t.advance(1_001).await;
        assert!(!additions::has(&fx.t.w, pc, NAME));
        assert_eq!(stats(&fx), (0, 0, 0, 0));
    }

    /// Teddy after a Phoenix cast adds +50 Neutral, not Fire: the element is per buff.
    #[test]
    fn marionette_harmony_teddy_element_per_buff() {
        let mut fx = SkillFixture::new();
        set_marionette(&mut fx, 10021700);
        let pc = fx.pc;
        cast_lv(&mut fx, 2370, pc, pc, 5);
        additions::remove(&mut fx.t.w, pc, NAME);
        set_marionette(&mut fx, 10050700);
        cast_lv(&mut fx, 2370, pc, pc, 1);
        let el = fx.t.w.actor(pc).map(|a| (a.status.elements_skill[Element::Neutral], a.status.elements_skill[Element::Fire]));
        assert_eq!(el, Ok((50, 0)));
        additions::remove(&mut fx.t.w, pc, NAME);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.elements_skill[Element::Neutral]), Ok(0));
    }

    #[test]
    fn marionette_harmony_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast_lv(&mut fx, 2370, pc, pc, 1), -12);
        set_marionette(&mut fx, 10021700);
        assert_eq!(cast_lv(&mut fx, 2370, pc, pc, 4), -12);
    }
}
