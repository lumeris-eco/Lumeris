//! The reaper's level-3 follow-up of Summon Death: dark magic around the target, then the reaper vanishes. Also
//! the shared `vanish` of the level 3-5 follow-ups.
//! Registered ids: 3327.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::kit::summon::delete_slave;
use lumeris_skill::mob_ai::obj;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The valid attack targets within 100 of `d` take dark magic, factor 5.0; then a mob caster vanishes.
/// Random draws: those of `magic_attack_6`, per target.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 100, true);
    magic_attack_6(w, s, &list, arg, Element::Dark, 5.0);
    vanish(w, s);
}

/// The end of the level 3-5 follow-ups: a mob caster leaves its AI master's slaves and is deleted (`delete_slave`);
/// a mob without an AI master stays.
pub(crate) fn vanish(w: &mut World, s: ActorKey) {
    if w.resolve(s)
        .is_none_or(|a| a.actor.actor_type() != ActorType::Mob)
    {
        return;
    }
    if let Some(master) = obj(w, s).and_then(|o| o.st.master) {
        delete_slave(w, master, s);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// PC caster at the mob: dark magic (5.0) on the mob; a PC caster does not vanish.
    #[test]
    fn sum_death4_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1());
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3327, 1, pc, mob);
        assert_eq!(
            fx.trace()[..2],
            [
                Tr::Area {
                    center: MOB_POS,
                    r: 100,
                    n: 3
                },
                magic(1, Element::Dark, 5.0)
            ]
        );
        assert!(fx.t.w.resolve(pc).is_some());
        assert_eq!(fx.rng_args().len(), 2);
    }

    /// A mob caster without an AI master stays.
    #[test]
    fn sum_death4_mob_without_master_stays() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        super::vanish(&mut fx.t.w, mob);
        assert!(fx.t.w.resolve(mob).is_some());
    }
}
