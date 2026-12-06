//! Skill MobDefUpSelf: the "HeavyArmor" defence and magic defence buff on the caster.
//! Registered ids: 2003, 7752.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Sets `arg.d_actor` to the caster, then puts the "HeavyArmor" buff on `d` for `280000-20000*lv` ms. RNG: none.
// intentional: the mob variant (`_mob_use`) also uses the cast level, not a fixed level 5
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, _mob_use: bool) {
    arg.d_actor = s.id.0;
    let lifetime = 280000 - 20000 * i32::from(lv);
    additions::apply(w, d, buff(arg, "HeavyArmor", lifetime, start, end));
}

/// `BUFF_CHANGE` with the self flag false for a mob.
fn bc(w: &mut World, a: ActorKey) {
    let to_self = w.resolve(a).is_none_or(|x| x.actor.actor_type() != ActorType::Mob);
    broadcast(w, EventType::BuffChange, None, a, to_self);
}

/// def `{0,5,5,8,8,11}`, def_add `8+2*lv`, mdef `{0,4,4,7,7,10}`, mdef_add `5+2*lv`; sets DefUp and MagicDefUp.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    // intentional: a level past the table ends the buff start here, with no stat change and no flags
    let (Some(&ld), Some(&lm)) = ([0, 5, 5, 8, 8, 11].get(usize::from(lv)), [0, 4, 4, 7, 7, 10].get(usize::from(lv))) else { return };
    let (rd, rm) = (8 + 2 * i32::from(lv), 5 + 2 * i32::from(lv));
    c.set_var("HeavyArmor_leftdef", ld);
    add16(w, a, |s| &mut s.def_skill, ld);
    c.set_var("HeavyArmor_rightdef", rd);
    add16(w, a, |s| &mut s.def_add_skill, rd);
    c.set_var("HeavyArmor_leftmdef", lm);
    add16(w, a, |s| &mut s.mdef_skill, lm);
    c.set_var("HeavyArmor_rightmdef", rm);
    add16(w, a, |s| &mut s.mdef_add_skill, rm);
    flags(w, a, true);
}

/// Reverts in the order mdef_add, mdef, def_add, def, then clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add16(w, a, |s| &mut s.mdef_add_skill, -c.var("HeavyArmor_rightmdef"));
    add16(w, a, |s| &mut s.mdef_skill, -c.var("HeavyArmor_leftmdef"));
    add16(w, a, |s| &mut s.def_add_skill, -c.var("HeavyArmor_rightdef"));
    add16(w, a, |s| &mut s.def_skill, -c.var("HeavyArmor_leftdef"));
    flags(w, a, false);
}

fn flags(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::DefUp, on);
        x.buff.set(BuffFlag::MagicDefUp, on);
    }
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};

    /// lv 3 on the PC: `d_actor` = caster, HeavyArmor 220 s, def +8, def_add +14, mdef +7, mdef_add +11; reverted.
    #[tokio::test(start_paused = true)]
    async fn mob_def_up_self_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 2003, 3, pc, pc), 0);
        let arg = run(&mut fx, 2003, 3, pc, pc);
        assert_eq!(arg.d_actor, pc.id.0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "HeavyArmor".into(), target: pc, life: 220000 }]);
        let a = fx.t.w.actor(pc).expect("pc");
        let st = &a.status;
        assert_eq!((st.def_skill, st.def_add_skill, st.mdef_skill, st.mdef_add_skill, a.buff.test(BuffFlag::DefUp)), (8, 14, 7, 11, true));
        fx.t.advance(220_001).await;
        let a = fx.t.w.actor(pc).expect("pc");
        let st = &a.status;
        assert_eq!((st.def_skill, st.def_add_skill, st.mdef_skill, st.mdef_add_skill, a.buff.test(BuffFlag::DefUp)), (0, 0, 0, 0, false));
        fx.check_clean("2003 lv3");
    }

    /// The mob id 7752 uses its cast level (lv 1 → def +5), not 5.
    #[test]
    fn mob_def_up_self_mob_uses_cast_level() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 7752, 1, mob, mob);
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.status.def_skill == 5 && a.status.def_add_skill == 10));
    }
}
