//! Event skills that heal to full and dismiss the caster's last summon.
//! Registered ids: 9130, 9132, 9134, 9152, 9153, 9154, 9209.

use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::kit::summon::{NULL_SLAVE, delete_slave};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `fix_attack_1(s, d, Neutral, -9999)` (a heal), then the caster's last slave is cleared, deleted and dropped from
/// the list. RNG: [`fix_attack_1` draws].
// A `NULL_SLAVE` entry (a spawn refused at the slave cap) is only popped from the list.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    fix_attack_1(w, s, d, arg, Element::Neutral, -9999f32);
    let Some(m) = w.resolve(s).and_then(|a| a.actor.slaves.last().copied()) else { return };
    if m == NULL_SLAVE {
        if let Ok(a) = w.actor_mut(s) {
            a.slaves.pop();
        }
        return;
    }
    delete_slave(w, s, m);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 9130).expect("9130 registered")
    }

    /// Heal of 9999 on the PC; the mob (registered as the caster's slave) is deleted.
    #[test]
    fn hp_recovery_max_trace() {
        let mut fx = SkillFixture::new();
        fx.script([6000]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.slaves.push(mob);
        }
        assert_eq!(fx.cast(entry(), pc, pc, 1), 0);
        assert_eq!(fx.rng_args(), [(0, 6000)]);
        assert_eq!(fx.trace()[..2], [Tr::Fix { dmg: -9999 }, Tr::Magic { n: 1, element: Element::Neutral as u8, k: -9999.0 }]);
        assert!(fx.t.w.resolve(mob).is_none());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.slaves.len()), Ok(0));
    }

    /// A `NULL_SLAVE` last entry is dropped without a crash.
    #[test]
    fn hp_recovery_max_null_slave_is_removed() {
        let mut fx = SkillFixture::new();
        fx.script([6000]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.slaves.push(NULL_SLAVE);
        }
        fx.cast(entry(), pc, pc, 1);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.slaves.len()), Ok(0));
    }
}
