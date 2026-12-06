//! Passive soul skills 4450-4455 and 4460-4466: stat bonuses from the current possession slot.
//! Registered ids: 4450-4455, 4460-4466.

use lumeris_db::global::PossessionPosition;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32};
use lumeris_skill::prelude::*;

use super::max_hp_up::apply_passive;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive "Soul" (every soul id shares the name). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "Soul", true, setup_skill, delete_skill);
}

/// Per possession slot: atk, matk, hit_melee, hit_ranged, avoid_melee, avoid_ranged, def, mdef, hp/mp/sp.
fn factors(pos: PossessionPosition) -> Option<[f32; 9]> {
    Some(match pos {
        PossessionPosition::RightHand => [0.14, 0.14, 0.14, 0.14, 0.065, 0.06, 0.045, 0.035, 0.05],
        PossessionPosition::LeftHand => [0.07, 0.07, 0.06, 0.06, 0.05, 0.14, 0.14, 0.14, 0.075],
        PossessionPosition::Neck => [0.08, 0.08, 0.09, 0.09, 0.14, 0.075, 0.08, 0.09, 0.075],
        PossessionPosition::Chest => [0.05, 0.05, 0.05, 0.05, 0.085, 0.065, 0.075, 0.075, 0.14],
        PossessionPosition::None => return None,
    })
}

/// Start handler: sets the `*_possession` fields from the base stats, scaled by the factors of the PC's
/// `possession_position`; without a possession nothing is set.
fn setup_skill(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    // Only a PC has a possession position; for any other actor nothing is set.
    let Ok(pc) = w.pc(a) else { return };
    let Some([atk, matk, shit, lhit, savoid, lavoid, ldef, lmdef, hp]) = factors(pc.possession_position) else { return };
    let st = &pc.status;
    let m = |b: u16, f: f32| cast_i32_f32(f32::from(b) * f);
    let max_atk = m(st.max_atk_bs, atk);
    let min_atk = m(st.min_atk_bs, atk);
    let pool = |b: u32| cast_i32_f32(b as f32 * hp);
    type Field = fn(&mut Status) -> &mut i16;
    let list: [(&str, Field, i32); 19] = [
        ("Soul_Max_MAtk", |s| &mut s.max_matk_possession, m(st.max_matk_bs, matk)),
        ("Soul_Min_MAtk", |s| &mut s.min_matk_possession, m(st.min_matk_bs, matk)),
        ("Soul_avo_melee_add", |s| &mut s.avoid_melee_possession, m(st.avoid_melee, savoid)),
        ("Soul_avo_ranged_add", |s| &mut s.avoid_ranged_possession, m(st.avoid_ranged, lavoid)),
        ("Soul_hit_melee_add", |s| &mut s.hit_melee_possession, m(st.hit_melee, shit)),
        ("Soul_hit_ranged_add", |s| &mut s.hit_ranged_possession, m(st.hit_ranged, lhit)),
        // "Soul_left_def_add" is replaced in place on every start, never stacked.
        ("Soul_left_def_add", |s| &mut s.def_possession, m(st.def, ldef)),
        ("Soul_right_def_add", |s| &mut s.def_add_possession, 0),
        ("Soul_left_mdef_add", |s| &mut s.mdef_possession, m(st.mdef, lmdef)),
        ("Soul_right_mdef_add", |s| &mut s.mdef_add_possession, 0),
        ("Soul_hp_add", |s| &mut s.hp_possession, pool(pc.max_hp)),
        ("Soul_mp_add", |s| &mut s.mp_possession, pool(pc.max_mp)),
        ("Soul_sp_add", |s| &mut s.sp_possession, pool(pc.max_sp)),
        ("Soul_max_atk_bs_add", |s| &mut s.max_atk1_possession, max_atk),
        ("Soul_max_atk_bs_add", |s| &mut s.max_atk2_possession, max_atk),
        ("Soul_max_atk_bs_add", |s| &mut s.max_atk3_possession, max_atk),
        ("Soul_min_atk_bs_add", |s| &mut s.min_atk1_possession, min_atk),
        ("Soul_min_atk_bs_add", |s| &mut s.min_atk2_possession, min_atk),
        ("Soul_min_atk_bs_add", |s| &mut s.min_atk3_possession, min_atk),
    ];
    let Ok(x) = w.actor_mut(a) else { return };
    for (key, f, v) in list {
        c.set_var(key, v);
        *f(&mut x.status) = cast_i16(v);
    }
}

/// End handler: sets every one of the 19 `*_possession` fields to 0.
fn delete_skill(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    let s = &mut x.status;
    for f in [
        &mut s.min_atk1_possession,
        &mut s.min_atk2_possession,
        &mut s.min_atk3_possession,
        &mut s.max_atk1_possession,
        &mut s.max_atk2_possession,
        &mut s.max_atk3_possession,
        &mut s.hp_possession,
        &mut s.mp_possession,
        &mut s.sp_possession,
        &mut s.max_matk_possession,
        &mut s.min_matk_possession,
        &mut s.avoid_melee_possession,
        &mut s.avoid_ranged_possession,
        &mut s.hit_melee_possession,
        &mut s.hit_ranged_possession,
        &mut s.def_possession,
        &mut s.def_add_possession,
        &mut s.mdef_possession,
        &mut s.mdef_add_possession,
    ] {
        *f = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{run, st};

    /// Right-hand possession, max_atk_bs 100, hit_melee 50, max HP 1000: atk1-3 = `(100.0 * 0.14) as i32` = 14,
    /// hit_melee = 7, hp = 50; the end handler zeroes all.
    #[test]
    fn soul_right_hand_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.possession_position = PossessionPosition::RightHand;
            p.status.max_atk_bs = 100;
            p.status.hit_melee = 50;
        }
        run(&mut fx, 4450, pc, pc, 1);
        let s = st(&fx, pc);
        assert_eq!(
            [s.max_atk1_possession, s.max_atk3_possession, s.min_atk1_possession, s.hit_melee_possession, s.hp_possession],
            [14, 14, 0, 7, 50]
        );
        assert!(fx.rng_args().is_empty());
        additions::remove(&mut fx.t.w, pc, "Soul");
        let s = st(&fx, pc);
        assert_eq!([s.max_atk1_possession, s.hit_melee_possession, s.hp_possession], [0, 0, 0]);
        fx.check_clean("4450");
    }

    /// No possession: the passive is stored, nothing is set.
    #[test]
    fn soul_without_possession_sets_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.possession_position = PossessionPosition::None;
        }
        run(&mut fx, 4466, pc, pc, 1);
        assert!(additions::has(&fx.t.w, pc, "Soul"));
        assert_eq!(st(&fx, pc).hp_possession, 0);
    }
}
