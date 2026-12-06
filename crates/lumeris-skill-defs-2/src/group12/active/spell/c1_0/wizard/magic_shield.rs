//! Wizard skill Magic Shield: a magic defence buff; 7576 is the mob variant.
//! Registered ids: 3114, 3280, 7576.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::kit::{area, var_stat};
use lumeris_skill::prelude::*;

use super::mag_silence::common::{buff, flags_bc, level};

const FIELDS: [(&str, var_stat::Field); 2] = [("MagicShieldMDEF", |s| &mut s.mdef_skill), ("MagicShieldMDEFADD", |s| &mut s.mdef_add_skill)];
const MDEF_ADD: [i32; 6] = [0, 5, 10, 10, 15, 15];

/// -12 when `d` holds `"DivineBarrier"`.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    if d.is_some_and(|d| additions::has(w, d, "DivineBarrier")) { -12 } else { 0 }
}

/// Player: `"MagicShield"` on `d` for 9000000 ms. Mob use (the level is not read): every mob within 500 of the
/// caster, then the caster, each without `"MagicShield"`, gets it for 900000 ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8, mob_use: bool) {
    if !mob_use {
        additions::apply(w, d, buff(arg, "MagicShield", 9_000_000, start, end));
        return;
    }
    let mut list: Vec<_> =
        area::area(w, s, 500, false).into_iter().filter(|&a| w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Mob)).collect();
    list.push(s);
    for i in list {
        if !additions::has(w, i, "MagicShield") {
            additions::apply(w, i, buff(arg, "MagicShield", 900_000, start, end));
        }
    }
}

/// Adds `mdef_add_skill += {0,5,10,10,15,15}[lv]` and `mdef_skill += 4*lv` with `lv` the skill level, then
/// MagicDefUp.
// a level above 5 is outside the table and adds nothing
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    let Some(&add) = MDEF_ADD.get(usize::from(lv)) else { return };
    let [(k1, f1), (k2, f2)] = FIELDS;
    var_stat::start(w, a, c, &[(k1, f1, 4 * i32::from(lv)), (k2, f2, add)]);
    flags_bc(w, a, &[BuffFlag::MagicDefUp], true);
}

/// Reverts the magic defence bonus and clears MagicDefUp.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    flags_bc(w, a, &[BuffFlag::MagicDefUp], false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    fn mdef(fx: &SkillFixture, k: ActorKey) -> (i16, i16) {
        fx.t.w.actor(k).map(|a| (a.status.mdef_skill, a.status.mdef_add_skill)).unwrap_or_default()
    }

    /// 3114 / 3280 lv 3 on the mob: 9000000 ms, mdef +12, mdef_add +10, reverted at removal.
    #[test]
    fn magic_shield_player_trace() {
        for id in [3114, 3280] {
            let mut fx = SkillFixture::new();
            let (pc, mob) = (fx.pc, fx.mob);
            fx.script([]);
            assert_eq!(tc(&mut fx, id, 3, pc, Some(mob)), 0);
            run(&mut fx, id, 3, pc, mob);
            assert!(fx.rng_args().is_empty());
            assert_eq!(core(&mut fx), [apply("MagicShield", mob, 9_000_000)]);
            assert_eq!(mdef(&fx, mob), (12, 10));
            assert!(fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(BuffFlag::MagicDefUp)));
            additions::remove(&mut fx.t.w, mob, "MagicShield");
            assert_eq!(mdef(&fx, mob), (0, 0));
        }
    }

    /// Try-cast is -12 on a DivineBarrier holder.
    #[test]
    fn magic_shield_try_cast_divine_barrier() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        additions::apply(&mut fx.t.w, mob, lumeris_map_core::combat::additions::concrete::default_buff(None, "DivineBarrier", 1000));
        assert_eq!(tc(&mut fx, 3114, 1, pc, Some(mob)), -12);
    }

    /// 7576 (mob use): the casting mob gets the 900000 ms shield (the PC and partner are not mobs); a second cast
    /// skips the holder.
    #[test]
    fn magic_shield_mob_use_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        run(&mut fx, 7576, 1, mob, pc);
        assert_eq!(core(&mut fx), [apply("MagicShield", mob, 900_000)]);
        assert_eq!(mdef(&fx, mob), (4, 5));
        run(&mut fx, 7576, 1, mob, pc);
        assert!(core(&mut fx).is_empty());
        fx.rng_args();
    }

    /// A level outside the table adds nothing.
    #[test]
    fn magic_shield_level_out_of_table() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3114, 6, pc, mob);
        assert_eq!(mdef(&fx, mob), (0, 0));
    }
}
