//! Energy Flare: neutral magic plus a damage-over-time debuff. The DoT buff is shared with Luminary Nova.
//! Registered ids: 3291.

use std::any::Any;

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::concrete::is_boss;
use lumeris_map_core::combat::additions::{self, AdditionCore, BaseKind, Behavior, Buff, Class};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::{fix_attack_1, magic_attack_1};
use lumeris_map_core::combat::skill_util::{can_addition_apply, check_valid_attack_target};
use lumeris_map_core::events::{EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::{broadcast, send_effect};
use lumeris_skill::kit::ground;
use lumeris_skill::prelude::*;

/// A valid attack target → 0, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) {
        0
    } else {
        -14
    }
}

/// Neutral magic on `d`, factor 6.0 + 0.7 * lv; then, if `can_addition_apply("EnergyFlare", 40)` passes and `d`
/// is not a boss, the EnergyFlare DoT (20000 ms, period 2000 ms) on `d`. Random draws: those of `magic_attack_1`,
/// then one from `can_addition_apply` (none for a boss).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    magic_attack_1(
        w,
        s,
        d,
        arg,
        Element::Neutral,
        6.0f32 + 0.7f32 * f32::from(lv),
    );
    if can_addition_apply(w, s, d, "EnergyFlare", 40) && !is_boss(w, d) {
        additions::apply(w, d, dot(arg, s, Dot::Flare));
    }
}

/// Which DoT: EnergyFlare (SKILL from the target) or LuminaryNova (effect 5059 and ATTACK to everyone).
#[derive(Clone, Copy)]
pub(crate) enum Dot {
    Flare,
    Nova,
}

/// Builds the EnergyFlare or LuminaryNova DoT (20000 ms, period 2000 ms); the arg is cloned when the buff is built.
pub(crate) fn dot(arg: &SkillArg, s: ActorKey, kind: Dot) -> Buff {
    let name = match kind {
        Dot::Flare => "EnergyFlare",
        Dot::Nova => "LuminaryNova",
    };
    let mut b = Buff::new(
        AdditionCore::new(name, BaseKind::Buff, arg.skill.clone(), 20000, 2000),
        Class::DefaultBuff,
    );
    b.beh.push(Box::new(DotBeh {
        s,
        arg: arg.partial_clone(),
        kind,
    }));
    b
}

struct DotBeh {
    s: ActorKey,
    arg: SkillArg,
    kind: Dot,
}

impl Behavior for DotBeh {
    /// A living holder takes `min(max_hp * (base + step * level), 3000)` (truncated to i32) fixed neutral damage:
    /// Flare 0.013 + 0.004 * level, then SKILL from the holder; Nova 0.015 + 0.002 * level, after effect 5059, then
    /// ATTACK to everyone. A dead holder ends the buff without handlers. No random draws.
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let Some((hp, max, dead)) = w.resolve(a).map(|x| {
            (
                x.actor.hp,
                x.actor.max_hp,
                x.actor.buff.test(BuffFlag::Dead),
            )
        }) else {
            return;
        };
        if hp == 0 || dead {
            additions::end_self(w, a, c, |_, _, _| {});
            return;
        }
        let level = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
        let pct = match self.kind {
            Dot::Flare => 0.013f32 + 0.004f32 * level,
            Dot::Nova => 0.015f32 + 0.002f32 * level,
        };
        let dmg = cast_i32_f32(max as f32 * pct).min(3000);
        match self.kind {
            Dot::Flare => {
                fix_attack_1(w, self.s, a, &mut self.arg, Element::Neutral, dmg as f32);
                ground::send_skill(w, a, &self.arg, false);
            }
            Dot::Nova => {
                send_effect(w, a, 5059);
                fix_attack_1(w, self.s, a, &mut self.arg, Element::Neutral, dmg as f32);
                broadcast(
                    w,
                    EventType::Attack,
                    Some(&MapEventArgs::Skill(Box::new(self.arg.clone()))),
                    a,
                    true,
                );
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 at the mob (max HP 1000): neutral magic 6.7, roll 39 → EnergyFlare; ticks every 2 s deal 17 fixed
    /// damage (1000 * 0.017 truncated); no further draws.
    #[tokio::test(start_paused = true)]
    async fn energy_flare_lv1_trace() {
        let mut fx = SkillFixture::new();
        let mut s = mag1();
        s.push(39);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3291, 1, pc, mob), 0);
        let t = fx.trace();
        assert!(t.contains(&magic(1, Element::Neutral, 6.7)));
        assert_eq!(t.last(), Some(&apply("EnergyFlare", mob, 20_000)));
        let hp = fx.t.w.actor(mob).map(|m| m.hp).unwrap_or(0);
        fx.t.advance(2001).await;
        assert!(fx.trace().contains(&Tr::Fix { dmg: 17 }));
        assert_eq!(fx.t.w.actor(mob).map(|m| m.hp), Ok(hp - 17));
        assert_eq!(fx.rng_args().len(), 3);
    }

    #[test]
    fn energy_flare_try_cast_needs_target() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_cast(&mut fx, 3291, 1, pc, pc), -14);
    }
}
