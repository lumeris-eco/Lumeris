//! Swordman skill Provocation: adds hate on a mob.
//! Registered ids: 2107.

use lumeris_db::global::ActorType;
use lumeris_skill::mob_ai::add_hate;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A mob target gets `max_hp * 5` added to its hate for the caster (u32, wrapping). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let Some(id) = w.resolve(s).map(|a| a.actor.actor_id) else { return };
    let Some(hp) = w.resolve(d).filter(|a| a.actor.actor_type() == ActorType::Mob).map(|a| a.actor.max_hp) else {
        return;
    };
    add_hate(w, d, id, hp.wrapping_mul(5));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::mob_ai::hate_mut;

    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    #[test]
    fn provocation_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2107, pc, mob, 1);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        let id = fx.t.w.actor(pc).expect("pc").actor_id;
        let max = fx.t.w.actor(mob).expect("mob").max_hp;
        if let Some(h) = hate_mut(&mut fx.t.w, mob) {
            assert_eq!(h.get(&id).copied(), Some(max.wrapping_mul(5)));
        }
    }
}
