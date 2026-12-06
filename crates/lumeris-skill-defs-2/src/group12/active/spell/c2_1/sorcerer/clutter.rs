//! Sorcerer skill 3256: Clutter, a magic debuff on the target.
//! Registered ids: 3256.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{bc_to, buff, level, set_flag};

const LIFETIME: [i32; 6] = [0, 15000, 20000, 25000, 27000, 30000];
const INT_MAG: [i32; 6] = [0, 6, 7, 9, 11, 12];
const PC_FLAGS: [BuffFlag; 3] = [BuffFlag::INTDown, BuffFlag::DEXDown, BuffFlag::MAGDown];
const MOB_FLAGS: [BuffFlag; 4] = [BuffFlag::MinMagicAtkDown, BuffFlag::MaxMagicAtkDown, BuffFlag::MagicAvoidDown, BuffFlag::MagicDefDown];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `rnd(0, 99) < 10 + 10 * lv` → the default buff "MagIntDexDownOne" for `LIFETIME[lv]` ms on `d` (no resist
/// check). RNG: one `rnd(0, 99)`.
// a level past the table does nothing and draws nothing
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    // the only draw
    if w.rnd(0, 99) < 10 + 10 * i32::from(lv) {
        additions::apply(w, d, buff(arg, "MagIntDexDownOne", life, start, end));
    }
}

fn add(v: &mut i16, d: i32) {
    *v = v.wrapping_add(cast_i16(d));
}

/// A PC gets INT/MAG `-{6,7,9,11,12}` and DEX `-(6 + 2 * lv)` stored as negatives; a mob loses `0.10 + 0.04 * lv` of
/// its min/max MATK, that many percent of `magic_reduce_rate` and `10 + 4 * lv` MDEF. BUFF_CHANGE to self only for a
/// PC.
// intentional: the PC branch subtracts the negative values, so INT, MAG and DEX go up while the client shows the
// Down icons
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    let is_pc = w.pc(a).is_ok();
    let Some(&im) = INT_MAG.get(usize::from(lv)) else { return };
    let Ok(x) = w.actor_mut(a) else { return };
    let is_mob = x.as_mob().is_some();
    let st = &mut x.status;
    if is_pc {
        let (int, mag, dex) = (-im, -im, -(6 + i32::from(lv) * 2));
        c.set_var("MagIntDexDownOne_int", int);
        add(&mut st.int_skill, -int);
        c.set_var("MagIntDexDownOne_mag", mag);
        add(&mut st.mag_skill, -mag);
        c.set_var("MagIntDexDownOne_dex", dex);
        add(&mut st.dex_skill, -dex);
        PC_FLAGS.iter().for_each(|&f| set_flag(w, a, f, true));
    } else if is_mob {
        let k = 0.10f32 + 0.04f32 * f32::from(lv);
        let (max, min) = (cast_i32_f32(f32::from(st.max_matk) * k), cast_i32_f32(f32::from(st.min_matk) * k));
        let reduce = cast_i32_f32(k * 100.0f32);
        let mdef = 10 + 4 * i32::from(lv);
        c.set_var("MagIntDexDownOne_MinMatk", min);
        add(&mut st.min_matk_skill, -min);
        c.set_var("MagIntDexDownOne_MaxMatk", max);
        add(&mut st.max_matk_skill, -max);
        c.set_var("MagIntDexDownOne_MagicReduce", reduce);
        st.magic_reduce_rate -= f32::from(cast_i16(reduce));
        c.set_var("MagIntDexDownOne_MDef", mdef);
        add(&mut st.mdef_skill, -mdef);
        MOB_FLAGS.iter().for_each(|&f| set_flag(w, a, f, true));
    }
    bc_to(w, a, is_pc);
}

/// Gives back the stored amounts and clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let is_pc = w.pc(a).is_ok();
    let Ok(x) = w.actor_mut(a) else { return };
    let is_mob = x.as_mob().is_some();
    let st = &mut x.status;
    if is_pc {
        add(&mut st.int_skill, c.var("MagIntDexDownOne_int"));
        add(&mut st.mag_skill, c.var("MagIntDexDownOne_mag"));
        add(&mut st.dex_skill, c.var("MagIntDexDownOne_dex"));
        PC_FLAGS.iter().for_each(|&f| set_flag(w, a, f, false));
    } else if is_mob {
        add(&mut st.min_matk_skill, c.var("MagIntDexDownOne_MinMatk"));
        add(&mut st.max_matk_skill, c.var("MagIntDexDownOne_MaxMatk"));
        st.magic_reduce_rate += f32::from(cast_i16(c.var("MagIntDexDownOne_MagicReduce")));
        add(&mut st.mdef_skill, c.var("MagIntDexDownOne_MDef"));
        MOB_FLAGS.iter().for_each(|&f| set_flag(w, a, f, false));
    }
    bc_to(w, a, is_pc);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 on the mob (rate 20): draw 19 applies 15000; MATK 100/50 → -14/-7, reduce -14, MDEF -14; all reverted.
    #[tokio::test(start_paused = true)]
    async fn clutter_mob_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        {
            let st = &mut fx.t.w.actor_mut(mob).expect("mob").status;
            (st.max_matk, st.min_matk) = (100, 50);
        }
        assert_eq!(tc(&mut fx, 3256, 1, pc, Some(mob)), 0);
        fx.script([19]);
        run(&mut fx, 3256, 1, pc, mob);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [apply("MagIntDexDownOne", mob, 15000)]);
        let get = |fx: &SkillFixture| {
            fx.t.w.actor(mob).map(|a| (a.status.max_matk_skill, a.status.min_matk_skill, a.status.magic_reduce_rate, a.status.mdef_skill))
        };
        assert_eq!(get(&fx), Ok((-14, -7, -14.0, -14)));
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.buff.test(BuffFlag::MagicAvoidDown)));
        fx.t.advance(15_001).await;
        assert_eq!(get(&fx), Ok((0, 0, 0.0, 0)));
        fx.script([20]);
        run(&mut fx, 3256, 1, pc, mob);
        fx.rng_args();
        assert!(fx.trace().is_empty());
    }

    /// intentional: on a PC the "down" buff raises INT/MAG by 6 and DEX by 8 at lv 1.
    #[test]
    fn clutter_pc_stats_go_up() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([0]);
        run(&mut fx, 3256, 1, pc, pc);
        fx.rng_args();
        let st = fx.t.w.actor(pc).map(|a| (a.status.int_skill, a.status.mag_skill, a.status.dex_skill));
        assert_eq!(st, Ok((6, 6, 8)));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::INTDown)));
        additions::remove(&mut fx.t.w, pc, "MagIntDexDownOne");
        let st = fx.t.w.actor(pc).map(|a| (a.status.int_skill, a.status.mag_skill, a.status.dex_skill));
        assert_eq!(st, Ok((0, 0, 0)));
    }

    #[test]
    fn clutter_level_out_of_table() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        run(&mut fx, 3256, 6, pc, mob);
        assert!(fx.rng_args().is_empty());
    }
}
