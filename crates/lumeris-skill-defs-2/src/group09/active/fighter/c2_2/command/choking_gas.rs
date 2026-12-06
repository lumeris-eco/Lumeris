//! Command skill 3131: a gas trap that silences the actor walking into it.
//! Registered ids: 3131.

use lumeris_map_core::combat::additions::{self, concrete::silence};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::trap::{self, PosType, TrapDef};
use lumeris_skill::prelude::*;

/// One-time trap, range 200, placed on the caster, 30 s lifetime.
const DEF: TrapDef = TrapDef { one_times: true, range: 200, pos: PosType::SActor, lifetime: 30000, proc_skill };

/// `trap::try_cast`: takes trap item 10021900 if held; always 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    trap::try_cast(w, s)
}

/// Places the gas trap on the caster. RNG: none until a trigger.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    trap::proc(w, s, arg, lv, &DEF);
}

/// A mover without "Silence" rolls silence at rate `35+10*lv` → 10 s silence. RNG: one `rnd(0, 99)` roll.
fn proc_skill(w: &mut World, s: ActorKey, m: ActorKey, _trap: ActorKey, arg: &mut SkillArg, lv: u8, _f: f32) {
    let rate = 35 + 10 * i32::from(lv);
    if additions::has(w, m, "Silence") {
        return;
    }
    if can_addition_apply_default(w, s, m, DefaultAdditions::Silence, rate) {
        let b = silence(w, arg.skill.clone(), m, 10000);
        additions::apply(w, m, b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 1: the mob walks into the gas; draw 44 < 45 silences it for 10 s; the one-time trap is gone.
    #[test]
    fn choking_gas_lv1_trigger_trace() {
        let mut fx = SkillFixture::new();
        fx.script([44]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(3131, 1, pc, pc);
        arg.skill = Some(sk(3131, 1));
        let trap = fx.t.step(|w| trap::proc(w, pc, &arg, 1, &DEF));
        let Some(trap) = trap else { panic!("trap placed") };
        fx.t.step(|w| trap::on_actor_move(w, trap, mob));
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert!(fx.trace().contains(&Tr::Apply { name: "Silence".into(), target: mob, life: 10000 }));
        assert!(!fx.t.step(|w| trap::is_trap(w, trap)));
    }

    #[test]
    fn choking_gas_try_cast_without_item_is_ok() {
        let mut fx = SkillFixture::new();
        assert_eq!(try_cast(&mut fx.t.w, fx.pc, None, &mut SkillArg::default()), 0);
    }
}
