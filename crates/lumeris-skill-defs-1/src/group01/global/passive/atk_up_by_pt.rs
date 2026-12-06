//! AtkUpByPt: a passive attack bonus while the PC is in a party.
//! Registered ids: 978.

use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, Buff, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

const RATE: [f32; 4] = [0.0, 0.01, 0.03, 0.06];

const FIELDS: [(&str, var_stat::Field); 6] = [
    ("AtkUpByPt_max_atk1", |s| &mut s.max_atk1_skill),
    ("AtkUpByPt_max_atk2", |s| &mut s.max_atk2_skill),
    ("AtkUpByPt_max_atk3", |s| &mut s.max_atk3_skill),
    ("AtkUpByPt_min_atk1", |s| &mut s.min_atk1_skill),
    ("AtkUpByPt_min_atk2", |s| &mut s.min_atk2_skill),
    ("AtkUpByPt_min_atk3", |s| &mut s.min_atk3_skill),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Passive `"AtkUpByPt"`, active while the PC is in a party. RNG: none.
// a caster that is not a PC gets nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(pc) = w.pc(s) else { return };
    let active = pc.party_id.is_some();
    additions::apply(w, s, buff(arg.skill.clone(), active));
}

fn buff(skill: Option<Skill>, active: bool) -> Buff {
    let mut b = default_passive_skill(skill, "AtkUpByPt", active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// Each max_atk gets `max_atk_bs * rate` and each min_atk `min_atk_bs * rate`, truncated to i32, rate
/// `{0, 1%, 3%, 6%}[level]`.
// a level above 3 is clamped to 3
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(c.skill.as_ref().map_or(0, |s| s.level)).min(3);
    let Ok(st) = w.actor(a).map(|x| &x.status) else { return };
    let max = cast_i32_f32(f32::from(st.max_atk_bs) * RATE[lv]);
    let min = cast_i32_f32(f32::from(st.min_atk_bs) * RATE[lv]);
    let list: Vec<_> = FIELDS.iter().zip([max, max, max, min, min, min]).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the stored values back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn atk(fx: &SkillFixture) -> Option<[i16; 6]> {
        let s = &fx.t.w.actor(fx.pc).ok()?.status;
        Some([s.max_atk1_skill, s.max_atk2_skill, s.max_atk3_skill, s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill])
    }

    /// Without a party the passive is added inactive.
    #[test]
    fn atk_up_by_pt_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 978).expect("978 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 3), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AtkUpByPt".into(), target: fx.pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(atk(&fx), Some([0; 6]));
        let mob = fx.mob;
        assert_eq!(fx.cast(e, mob, mob, 3), 0);
        assert!(fx.trace().is_empty(), "non-PC caster: no-op");
        fx.check_clean("978");
    }

    /// lv 3 (6%): max_atk_bs 250 gives 15, min_atk_bs 99 gives 5.94 truncated to 5; reverted at the end.
    fn values(lv: u8) -> Option<[i16; 6]> {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.w().actor_mut(pc) {
            a.status.max_atk_bs = 250;
            a.status.min_atk_bs = 99;
        }
        // `additions::apply` runs `calc_status`, which recomputes the `*_bs` values from the PC; run the handlers
        // directly on the set values
        let mut core = buff(Some(Skill { level: lv, ..Skill::default() }), true).core;
        start(fx.w(), pc, &mut core);
        let up = atk(&fx);
        end(fx.w(), pc, &mut core);
        assert_eq!(atk(&fx), Some([0; 6]));
        up
    }

    #[test]
    fn atk_up_by_pt_values() {
        assert_eq!(values(3), Some([15, 15, 15, 5, 5, 5]));
        assert_eq!(values(1), Some([2, 2, 2, 0, 0, 0]));
    }

    #[test]
    fn atk_up_by_pt_level_above_3_is_clamped() {
        assert_eq!(values(4), Some([15, 15, 15, 5, 5, 5]));
    }
}
