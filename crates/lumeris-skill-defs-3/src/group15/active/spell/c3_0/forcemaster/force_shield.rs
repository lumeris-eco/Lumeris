//! Force Master skill 1105: Force Shield, a passive id that the passive refresh runs; below 40 % HP it gives a
//! defence buff.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::social::chat::send_system_text;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

/// `(left_def, right_def)` bonus by the base data `lv` of first-job skill 3113, `(left_mdef, right_mdef)` by 3114.
const DEF: [(i32, i32); 6] = [(0, 0), (3, 5), (3, 10), (6, 10), (6, 15), (9, 15)];
const MDEF: [(i32, i32); 6] = [(0, 0), (15, 5), (20, 10), (25, 10), (30, 15), (35, 15)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC below 40 % HP gets `default_buff("ForceShield", 15000 + 3000 * lv)`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let low = w.pc(d).is_ok_and(|p| f64::from(p.hp) < f64::from(p.max_hp) * 0.4);
    if low {
        let life = 15_000 + 3_000 * i32::from(lv);
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "ForceShield", life, life, beh));
    }
}

fn message(w: &mut World, a: ActorKey, text: &str) {
    if let Some(sid) = w.session_of(a) {
        send_system_text(w, sid, text);
    }
}

/// def 15/80 and mdef 15/80 plus the first-job 3113/3114 bonuses; sends "ForceShield triggered!".
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Ok(pc) = w.pc(a) else { return };
    let bonus = |id: u32, t: &[(i32, i32); 6]| {
        pc.skills.get(&id).and_then(|s| t.get(usize::from(s.data.lv)).copied()).unwrap_or((0, 0))
    };
    let (ld, rd) = bonus(3113, &DEF);
    let (lm, rm) = bonus(3114, &MDEF);
    let rows: [(&str, lumeris_skill::kit::var_stat::Field, i32); 4] = [
        ("ForceShield_Left_Def", |s| &mut s.def_skill, 15 + ld),
        ("ForceShield_Right_Def", |s| &mut s.def_add_skill, 80 + rd),
        ("ForceShield_Left_MDef", |s| &mut s.mdef_skill, 15 + lm),
        ("ForceShield_Right_MDef", |s| &mut s.mdef_add_skill, 80 + rm),
    ];
    for (k, f, v) in rows {
        c.set_var(k, v);
        add(w, a, f, v);
    }
    message(w, a, "ForceShield triggered!");
}

/// Takes the bonuses back and sends "ForceShield ended!".
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.def_skill, c.var("ForceShield_Left_Def").wrapping_neg());
    add(w, a, |s| &mut s.def_add_skill, c.var("ForceShield_Right_Def").wrapping_neg());
    add(w, a, |s| &mut s.mdef_skill, c.var("ForceShield_Left_MDef").wrapping_neg());
    add(w, a, |s| &mut s.mdef_add_skill, c.var("ForceShield_Right_MDef").wrapping_neg());
    message(w, a, "ForceShield ended!");
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::*;

    fn defs(fx: &SkillFixture) -> Option<(i16, i16, i16, i16)> {
        fx.t.w
            .actor(fx.pc)
            .ok()
            .map(|a| (a.status.def_skill, a.status.def_add_skill, a.status.mdef_skill, a.status.mdef_add_skill))
    }

    /// At full HP the passive refresh does nothing.
    #[test]
    fn force_shield_full_hp_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 1105, 5, pc, pc), 0);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }

    /// HP 399/1000 with 3113 lv 2 learned: def +18/+90, mdef +15/+80 for 30 s at lv 5, message sent; reverted at end.
    #[test]
    fn force_shield_low_hp_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut sk = lumeris_db::skill::Skill::default();
        std::sync::Arc::make_mut(&mut sk.data).lv = 2;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.hp = 399;
            p.skills.insert(3113, sk);
        }
        fx.t.sent(fx.sid);
        assert_eq!(cast(&mut fx, 1105, 5, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ForceShield".into(), target: pc, life: 30_000 }]);
        assert_eq!(defs(&fx), Some((18, 90, 15, 80)));
        assert!(!fx.t.sent(fx.sid).is_empty());
        additions::remove(fx.w(), pc, "ForceShield");
        assert_eq!(defs(&fx), Some((0, 0, 0, 0)));
        fx.check_clean("1105");
    }
}
