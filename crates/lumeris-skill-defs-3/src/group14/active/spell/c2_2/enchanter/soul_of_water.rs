//! Soul of Water: a buff that raises MDEF.
//! Registered ids: 2303.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::var_stat;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use super::soul_of_fire::{at, bc, buff, flag};

const LMDEF: [i32; 4] = [0, 5, 10, 20];
const RMDEF: [i32; 4] = [0, 20, 30, 40];
const FIELDS: [(&str, var_stat::Field); 2] = [
    ("SoulOfWater_mdef", |s| &mut s.mdef_skill),
    ("SoulOfWater_mdef_add", |s| &mut s.mdef_add_skill),
];

/// `d` holding "DivineBarrier" → -12.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| additions::has(w, d, "DivineBarrier")) {
        -12
    } else {
        0
    }
}

/// Gives `d` the "SoulOfWater" buff for 60000 * lv ms. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        ..Default::default()
    };
    additions::apply(w, d, buff(arg, "SoulOfWater", 60000 * i32::from(lv), beh));
}

/// Removes "MagicShield" first, then adds the MDEF bonus of the level; levels outside 1..3 add 0.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = [
        at(&LMDEF, lv_index(c)).unwrap_or(0),
        at(&RMDEF, lv_index(c)).unwrap_or(0),
    ];
    additions::remove(w, a, "MagicShield");
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
    flag(w, a, BuffFlag::MagicDefUp, true);
    flag(w, a, BuffFlag::MagicDefRateUp, true);
    bc(w, a, true);
}

/// Removes the bonuses and both flags, then the buff-change broadcast.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    flag(w, a, BuffFlag::MagicDefUp, false);
    flag(w, a, BuffFlag::MagicDefRateUp, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::{self, concrete::default_buff};

    use super::super::soul_of_fire::t::*;

    /// lv 3 on the mob: MagicShield removed, mdef +20 / mdef_add +40 for 180 s; reverted; no draw.
    #[tokio::test(start_paused = true)]
    async fn soul_of_water_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        additions::apply(&mut fx.t.w, mob, default_buff(None, "MagicShield", 100_000));
        fx.trace();
        assert_eq!(cast(&mut fx, 2303, 3, pc, mob), 0);
        assert_eq!(
            fx.trace(),
            [
                apply("SoulOfWater", mob, 180_000),
                Tr::Remove {
                    name: "MagicShield".into()
                }
            ]
        );
        assert!(!has(&fx, mob, "MagicShield"));
        let st = |fx: &SkillFixture| (status(fx, mob).mdef_skill, status(fx, mob).mdef_add_skill);
        assert_eq!(st(&fx), (20, 40));
        fx.t.advance(180_001).await;
        assert_eq!(st(&fx), (0, 0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2303 lv3");
    }

    #[test]
    fn soul_of_water_try_cast_divine_barrier() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_cast(&mut fx, 2303, 1, pc, mob), 0);
        additions::apply(
            &mut fx.t.w,
            mob,
            default_buff(None, "DivineBarrier", 100_000),
        );
        assert_eq!(try_cast(&mut fx, 2303, 1, pc, mob), -12);
    }
}
