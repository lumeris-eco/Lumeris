//! Luminary Nova: a damage-over-time debuff and neutral magic around the cast cell.
//! Registered ids: 3312.

use lumeris_map_core::combat::additions::{self, concrete::is_boss};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::energy_flare::{Dot, dot};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each valid attack target within 300 of the cast cell: `can_addition_apply("LuminaryNova", 40)` and not a boss
/// → the LuminaryNova DoT (20000 ms, period 2000 ms; the arg is cloned before the attack); then neutral magic on the
/// list, factor 3.2 + lv. Random draws: one per target from `can_addition_apply` (none for a boss), then those of
/// `magic_attack_6`.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else {
        return;
    };
    let list = area::targets_xy(w, s, x, y, 300);
    for &a in &list {
        if can_addition_apply(w, s, a, "LuminaryNova", 40) && !is_boss(w, a) {
            additions::apply(w, a, dot(arg, s, Dot::Nova));
        }
    }
    magic_attack_6(w, s, &list, arg, Element::Neutral, 3.2f32 + f32::from(lv));
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 at the mob's cell: roll 39 → LuminaryNova on the mob, neutral magic 4.2; the 2 s tick deals
    /// 1000 * 0.017 truncated = 17.
    #[tokio::test(start_paused = true)]
    async fn luminary_nova_lv1_trace() {
        let mut fx = SkillFixture::new();
        let mut s = vec![39];
        s.extend(mag1());
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(&fx, 3312, 1, pc, mob);
        (a.x, a.y) = MOB_CELL;
        assert_eq!(cast_arg(&mut fx, 3312, 1, pc, mob, a), 0);
        let t = fx.trace();
        assert!(t.contains(&apply("LuminaryNova", mob, 20_000)));
        assert!(t.contains(&magic(1, Element::Neutral, 4.2)));
        fx.t.advance(2001).await;
        assert!(fx.trace().contains(&Tr::Fix { dmg: 17 }));
        assert_eq!(fx.rng_args().len(), 3);
    }
}
