//! Druid skill 3258: a MAG, INT and DEX buff.
//! Registered ids: 3258.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

use super::str_vit_agi_up::{stat_buff, stat_start};
use crate::group12::active::spell::c1_0::wizard::mag_silence::common::flags_bc;

const KEYS: [(&str, var_stat::Field); 3] =
    [("MAG_INT_DEX_UP_DEX", |s| &mut s.dex_skill), ("MAG_INT_DEX_UP_INT", |s| &mut s.int_skill), ("MAG_INT_DEX_UP_MAG", |s| &mut s.mag_skill)];
const TABLE: [[i32; 5]; 3] = [[6, 8, 10, 12, 14], [6, 7, 8, 10, 11], [5, 6, 7, 9, 10]];
const FLAGS: [BuffFlag; 3] = [BuffFlag::MagUp, BuffFlag::INTUp, BuffFlag::DEXUp];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `stat_buff("MAG_INT_DEX_UP", effect 5178)`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    stat_buff(w, s, d, arg, "MAG_INT_DEX_UP", 5178, start, end);
}

/// DEX +{6,8,10,12,14}, INT +{6,7,8,10,11}, MAG +{5,6,7,9,10} by level.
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

    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 2 on the caster itself: show-effect first (a packet, no trace), DEX +8, INT +7, MAG +6.
    #[test]
    fn mag_int_dex_up_lv2_self_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        assert_eq!(tc(&mut fx, 3258, 2, pc, Some(pc)), 0);
        run(&mut fx, 3258, 2, pc, pc);
        assert_eq!(fx.trace(), [apply("MAG_INT_DEX_UP", pc, 180_000)]);
        let st = fx.t.w.actor(pc).map(|a| (a.status.dex_skill, a.status.int_skill, a.status.mag_skill));
        assert_eq!(st, Ok((8, 7, 6)));
        assert!(fx.rng_args().is_empty());
    }
}
