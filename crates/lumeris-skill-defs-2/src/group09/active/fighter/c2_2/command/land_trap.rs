//! Command skill 3095: a land mine that blasts the area around the caster when triggered.
//! Registered ids: 3095.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::kit::trap::{self, PosType, TrapDef};
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

/// One-time trap, range 100, placed on the caster, 30 s lifetime.
const DEF: TrapDef = TrapDef { one_times: true, range: 100, pos: PosType::SActor, lifetime: 30000, proc_skill };

/// `trap::try_cast`: takes trap item 10021900 if held; always 0.
// intentional: the land trap item 10022308 (and its -12 refusal) is never checked.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    trap::try_cast(w, s)
}

/// Places the trap on the caster. RNG: none until a trigger.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    trap::proc(w, s, arg, lv, &DEF);
}

/// One physical attack over the valid targets within 150 of the caster, weapon element, `1.5+lv`.
/// RNG: [`physical_attack_2` draws].
// intentional: the blast is centred on the caster, not the trap, and the trap damage bonus factor is ignored.
fn proc_skill(w: &mut World, s: ActorKey, _m: ActorKey, _trap: ActorKey, arg: &mut SkillArg, lv: u8, _f: f32) {
    let factor = 1.5f32 + f32::from(lv);
    let list = area::targets(w, s, s, 150, false);
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn land_trap_lv2_trigger_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(3095, 2, pc, pc);
        arg.skill = Some(sk(3095, 2));
        let trap = fx.t.step(|w| trap::proc(w, pc, &arg, 2, &DEF));
        let Some(trap) = trap else { panic!("trap placed") };
        fx.t.step(|w| trap::on_actor_move(w, trap, mob));
        fx.rng_args();
        assert!(fx.trace().contains(&phys_tr(1, 3.5, 2)));
    }
}
