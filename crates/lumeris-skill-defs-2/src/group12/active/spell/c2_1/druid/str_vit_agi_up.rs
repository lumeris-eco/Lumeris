//! Druid skill 3257: a STR, VIT and AGI buff.
//! Registered ids: 3257.
//!
//! Also holds the cast and start bodies shared with the MAG, INT and DEX buff.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn};
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{buff, effect, flags_bc, level};

const KEYS: [(&str, var_stat::Field); 3] =
    [("STR_VIT_AGI_UP_STR", |s| &mut s.str_skill), ("STR_VIT_AGI_UP_VIT", |s| &mut s.vit_skill), ("STR_VIT_AGI_UP_AGI", |s| &mut s.agi_skill)];
const TABLE: [[i32; 5]; 3] = [[3, 4, 5, 6, 8], [4, 5, 7, 9, 10], [7, 9, 11, 13, 15]];
const FLAGS: [BuffFlag; 3] = [BuffFlag::STRUp, BuffFlag::AGIUp, BuffFlag::VITUp];

/// The cast of both stat buffs: the default buff `name` for 180000 ms on `d`, show-effect `effect_id` on `d` before
/// the apply when `d` is the caster. RNG: none.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stat_buff(w: &mut World, s: ActorKey, d: ActorKey, arg: &SkillArg, name: &str, effect_id: u32, start: BehFn, end: BehFn) {
    let b = buff(arg, name, 180_000, start, end);
    if d == s {
        effect(w, d, d, effect_id);
    }
    additions::apply(w, d, b);
}

/// The start body: `field += table[i][lv - 1]`, stored in its variable, then the flags and BUFF_CHANGE.
// a level outside 1..5 adds nothing
pub(crate) fn stat_start(w: &mut World, a: ActorKey, c: &mut AdditionCore, keys: &[(&str, var_stat::Field); 3], table: &[[i32; 5]; 3], flags: &[BuffFlag]) {
    let Some(i) = usize::from(level(c)).checked_sub(1).filter(|&i| i < 5) else { return };
    let list: Vec<_> = keys.iter().zip(table).map(|(&(k, f), t)| (k, f, t[i])).collect();
    var_stat::start(w, a, c, &list);
    flags_bc(w, a, flags, true);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `stat_buff("STR_VIT_AGI_UP", effect 5177)`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    stat_buff(w, s, d, arg, "STR_VIT_AGI_UP", 5177, start, end);
}

/// STR +{3,4,5,6,8}, VIT +{4,5,7,9,10}, AGI +{7,9,11,13,15} by level.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    stat_start(w, a, c, &KEYS, &TABLE, &FLAGS);
}

/// Reverts the three stats and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &KEYS);
    flags_bc(w, a, &FLAGS, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    fn stats(fx: &SkillFixture, k: ActorKey) -> (i16, i16, i16) {
        fx.t.w.actor(k).map(|a| (a.status.str_skill, a.status.vit_skill, a.status.agi_skill)).unwrap_or_default()
    }

    /// lv 5 on the mob: STR +8, VIT +10, AGI +15 for 180000 ms, reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn str_vit_agi_up_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 3257, 5, pc, Some(mob)), 0);
        run(&mut fx, 3257, 5, pc, mob);
        assert_eq!(fx.trace(), [apply("STR_VIT_AGI_UP", mob, 180_000)]);
        assert_eq!(stats(&fx, mob), (8, 10, 15));
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(BuffFlag::AGIUp)));
        fx.t.advance(180_001).await;
        assert_eq!(stats(&fx, mob), (0, 0, 0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3257");
    }

    /// A level outside 1..5 adds nothing.
    #[test]
    fn str_vit_agi_up_level_out_of_table() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3257, 6, pc, mob);
        assert_eq!(stats(&fx, mob), (0, 0, 0));
    }
}
