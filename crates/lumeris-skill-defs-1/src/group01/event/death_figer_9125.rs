//! Event skill 9125: death finger.
//! Registered ids: 9125.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::damage::fix_attack_2;
use lumeris_map_core::events::{ChatArg, EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Returns 0.
// The skill row (9125, lv 1) carries effect 5368, effect range 0, target 2 and target2 1 from load time; the cast
// never writes into the shared skill data.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Only on a PC `d`; every PC, mob, pet, shadow, golem or placed skill within 1000 of the caster is listed, the caster
/// says "Hahaha, how's this move?!" in CHAT, then `fix_attack_2(s, list, Neutral, 100000000)`.
/// RNG: [`fix_attack_2` draws].
// intentional: the mob test also covers pets, shadows, golems and placed skills.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(d).is_err() {
        return;
    }
    let list: Vec<_> = area::area(w, s, 1000, false)
        .into_iter()
        .filter(|&i| {
            w.resolve(i).is_some_and(|a| {
                matches!(a.actor.actor_type(), ActorType::Pc | ActorType::Mob | ActorType::Pet | ActorType::Shadow | ActorType::Golem | ActorType::Skill)
            })
        })
        .collect();
    arg.affected_actors.clear();
    let chat = MapEventArgs::Chat(ChatArg { content: "Hahaha, how's this move?!".into(), ..Default::default() });
    broadcast(w, EventType::Chat, Some(&chat), s, true);
    fix_attack_2(w, s, &list, arg, Element::Neutral, 100000000f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 9125).expect("9125 registered")
    }

    /// On a PC target: the mob is in the list (the partner is not a mob), fixed 100000000.
    #[test]
    fn death_figer_trace() {
        let mut fx = SkillFixture::new();
        fx.script([6000]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(9125, 1, pc, pc);
        fx.t.step(|w| (entry().proc)(w, pc, pc, &mut arg, 1));
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr[..2], [Tr::Fix { dmg: 100000000 }, Tr::Magic { n: 1, element: Element::Neutral as u8, k: 100000000.0 }]);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.hp), Ok(0));
    }

    #[test]
    fn death_figer_non_pc_target_is_noop() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(), fx.pc, fx.mob, 1), 0);
        assert!(fx.trace().is_empty());
    }
}
