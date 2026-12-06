//! Healing: heals the target by a share of its max HP.
//! Registered ids: 3170.

use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::prelude::*;

/// -7 while the caster holds "Spell", else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Spell") { -7 } else { 0 }
}

/// `hp = max_hp * 0.08 * lv` (as u32); a Holy `fix_attack_1` of `-hp` heals d (the negation is done in f32, so the
/// u32 never wraps). RNG: [`fix_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(max_hp) = w.resolve(d).map(|a| a.actor.max_hp) else { return };
    let hp = cast_u32_f32(max_hp as f32 * 0.08f32 * f32::from(lv));
    fix_attack_1(w, s, d, arg, Element::Holy, -(hp as f32));
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::{AdditionCore, BaseKind, Buff, Class};

    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn healing_try_cast_spell_blocks() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_(&mut fx, 3170, pc, pc, 1), 0);
        additions::apply(fx.w(), pc, Buff::new(AdditionCore::new("Spell", BaseKind::Passive, None, 0, 0), Class::Passive));
        assert_eq!(try_(&mut fx, 3170, pc, pc, 1), -7);
    }

    /// lv 2 on a 1000-HP PC: 160 HP healed.
    #[test]
    fn healing_lv2_trace() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").hp = 500;
        assert_eq!(cast(&mut fx, 3170, pc, pc, 2).0, 0);
        assert_eq!(fx.trace()[0], Tr::Fix { dmg: -160 });
        assert_eq!(hp(&fx, pc), 660);
        fx.check_clean("3170");
    }
}
