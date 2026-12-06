//! HighHeal: heals the most wounded non-attackable actor near the caster.
//! Registered ids: 27054.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::numcast::{cast_i32_u32, cast_u32_f32};
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area::area;
use lumeris_skill::kit::common::hpmpsp;
use lumeris_skill::prelude::*;

/// `a.hp / a.max_hp < b.hp / b.max_hp` with integer division (0 unless full HP).
// a max HP of 0 makes the comparison false instead of dividing by zero
pub(crate) fn lower_ratio(w: &World, a: ActorKey, b: ActorKey) -> bool {
    let r = |k| w.resolve(k).and_then(|x| x.actor.hp.checked_div(x.actor.max_hp));
    matches!((r(a), r(b)), (Some(x), Some(y)) if x < y)
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `low = s`; each non-attackable, non-skill actor within 500 of s with a lower integer HP ratio becomes `low`;
/// `real = max(5000, (max_hp * 0.05) as u32)`; `NoRegen` → return; heal, clamp, `affected += low`, `init()`,
/// `flag[0] |= HP_HEAL | NO_DAMAGE`, `hp[0] = real`, HP/MP/SP update on low.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut low = s;
    for act in area(w, s, 500, false) {
        let skill = w.resolve(act).is_some_and(|a| a.actor.actor_type() == ActorType::Skill);
        if !check_valid_attack_target(w, s, act) && !skill && lower_ratio(w, act, low) {
            low = act;
        }
    }
    let Some(l) = w.resolve(low).map(|a| &a.actor) else { return };
    let heal = cast_u32_f32(l.max_hp as f32 * 0.05);
    let real = heal.max(5000);
    if l.buff.test(BuffFlag::NoRegen) {
        return;
    }
    if let Ok(a) = w.actor_mut(low) {
        // security: saturate, so an overflow cannot wrap to a small value that skips the clamp
        a.hp = a.hp.saturating_add(real);
        if a.hp > a.max_hp {
            a.hp = a.max_hp;
        }
    }
    arg.affected_actors.push(low);
    arg.init();
    if let (Some(f), Some(hp)) = (arg.flag.first_mut(), arg.hp.first_mut()) {
        *f |= flag::HP_HEAL | flag::NO_DAMAGE;
        *hp = cast_i32_u32(real);
    }
    hpmpsp(w, low);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::sunflower::passive_str::tests::{mob_at, run};

    /// Mob caster, a second mob at 300/1000 HP: ratio 0 < the caster's 1, so it is healed by max(5000, 50) = 5000,
    /// clamped to 1000.
    #[test]
    fn high_heal_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        let ally = mob_at(&mut fx, 10250, 10050);
        if let Ok(a) = fx.t.w.actor_mut(ally) {
            a.hp = 300;
        }
        let arg = run(&mut fx, 27054, mob, mob, 1);
        assert_eq!(fx.t.w.actor(ally).map(|a| a.hp), Ok(1000));
        assert_eq!(arg.affected_actors, [ally]);
        assert_eq!(arg.flag, [flag::HP_HEAL | flag::NO_DAMAGE]);
        assert_eq!(arg.hp, [5000]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("27054");
    }

    /// NoRegen on the chosen actor: nothing healed, nothing added.
    #[test]
    fn high_heal_no_regen() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.buff.set(BuffFlag::NoRegen, true);
            a.hp = 10;
        }
        let arg = run(&mut fx, 27054, pc, pc, 1);
        assert!(arg.affected_actors.is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp), Ok(10));
    }

    /// An actor with max HP 0 is skipped (no division by zero) and the caster is healed.
    #[test]
    fn high_heal_edge_zero_max_hp() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        let ally = mob_at(&mut fx, 10250, 10050);
        if let Ok(a) = fx.t.w.actor_mut(ally) {
            (a.hp, a.max_hp) = (0, 0);
        }
        let arg = run(&mut fx, 27054, mob, mob, 1);
        assert_eq!(arg.affected_actors, [mob]);
    }
}
