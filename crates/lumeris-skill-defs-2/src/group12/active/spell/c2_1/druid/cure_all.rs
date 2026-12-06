//! Druid skill 3146: Cure All, a holy heal that may cleanse nine statuses.
//! Registered ids: 3146.

use lumeris_db::global::ActorType;
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::mob_ai;
use lumeris_skill::prelude::*;

const FACTOR: [f32; 11] = [-0.0, -1.0, -1.0, -1.0, -1.7, -1.7, -2.3, -2.3, -2.7, -2.7, -3.0];
const RATE: [i32; 10] = [92, 96, 96, 97, 98, 99, 99, 99, 99, 99];
/// The nine statuses of the cleanse, in removal order.
pub(crate) const CLEANSE: [&str; 9] = ["Poison", "MoveSpeedDown", "MoveSpeedDown2", "Stone", "Silence", "Stun", "Sleep", "Frozen", "Confuse"];

/// -14 on a mob whose AI mode is `SYMBOL`.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let Some(d) = d else { return 0 };
    let mob = w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob);
    if mob && mob_ai::obj(w, d).is_some_and(|o| o.has(ai_flag::SYMBOL)) { -14 } else { 0 }
}

/// `magic_attack_4(d, IgnoreAll, Holy, f[lv] + cardinal rank)` (the rank is added unconditionally), then
/// `rnd(0, 99) < rate[lv - 1]` removes the nine statuses in `CLEANSE` order.
/// RNG: [magic attack draws] → one `rnd(0, 99)`.
// a level outside 1..10 does nothing
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(&f), Some(&rate)) = (FACTOR.get(usize::from(lv)), RATE.get(usize::from(lv).wrapping_sub(1))) else { return };
    let rank = w.resolve(s).map_or(0.0, |a| a.actor.status.cardinal_rank);
    magic_attack_4(w, s, d, arg, DefType::IgnoreAll, Element::Holy, f + rank);
    // the cleanse roll
    if w.rnd(0, 99) < rate {
        for n in CLEANSE {
            if additions::has(w, d, n) {
                additions::remove(w, d, n);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::concrete;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 on the PC: heal k -1.0, draw 91 < 92 cleanses Poison.
    #[test]
    fn cure_all_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3146, 1, pc, Some(pc)), 0);
        let b = concrete::default_buff(None, "Poison", 100_000);
        additions::apply(&mut fx.t.w, pc, b);
        fx.trace();
        fx.script(MAG1.into_iter().chain([91]));
        run(&mut fx, 3146, 1, pc, pc);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(core(&mut fx), [mag(1, Element::Holy, -1.0), Tr::Remove { name: "Poison".into() }]);
    }

    /// Draw 92 fails the lv 1 roll; lv 0 and lv 11 do nothing.
    #[test]
    fn cure_all_roll_fails_and_level_bounds() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        additions::apply(&mut fx.t.w, pc, concrete::default_buff(None, "Poison", 100_000));
        fx.script(MAG1.into_iter().chain([92]));
        run(&mut fx, 3146, 1, pc, pc);
        fx.rng_args();
        assert!(additions::has(&fx.t.w, pc, "Poison"));
        fx.trace();
        run(&mut fx, 3146, 0, pc, pc);
        run(&mut fx, 3146, 11, pc, pc);
        assert!(fx.trace().is_empty());
    }

    /// `try_cast` is 0 on a plain mob and with no target.
    #[test]
    fn cure_all_try_cast() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3146, 1, pc, Some(mob)), 0);
        assert_eq!(tc(&mut fx, 3146, 1, pc, None), 0);
    }

    /// `try_cast` is -14 on a mob whose AI mode is `SYMBOL`.
    #[test]
    fn cure_all_try_cast_symbol_mob() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        mob_ai::events::init_spawned(fx.w(), mob, lumeris_map_core::hooks::SpawnAi::default());
        let o = mob_ai::obj_mut(fx.w(), mob).expect("mob ai");
        o.mode = std::sync::Arc::new(lumeris_db::mob::ai::AiMode { ai: ai_flag::SYMBOL, ..(*o.mode).clone() });
        assert_eq!(tc(&mut fx, 3146, 1, pc, Some(mob)), -14);
    }
}
