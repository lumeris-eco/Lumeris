//! Assassin skill ThrowThrowThrow: a volley of hits on a ground circle.
//! Registered ids: 26010.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::world::spatial::get_round_area_actors;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The valid targets (`check_valid_attack_target`) of `get_round_area_actors(ground, 400, true)` take one physical
/// attack at `1.5+0.5*lv`. RNG: [physical attack draws per target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let list = get_round_area_actors(w, map_id, x, y, 400, true);
    trace!(w, Tr::Area { center: (x, y), r: 400, n: list.len() });
    let hit: Vec<ActorKey> = list.into_iter().filter(|&t| check_valid_attack_target(w, s, t)).collect();
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &hit, arg, element, 1.5f32 + 0.5f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use lumeris_db::global::{pos_x16to8, pos_y16to8};

    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// Ground on the mob's cell: the mob is in the circle (the caster is dropped by `check_valid_attack_target`);
    /// lv 1 → one physical hit at 2.0.
    #[test]
    fn throw_throw_throw_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        let e = entry(26010);
        let mut arg = fx.arg(26010, 1, pc, mob);
        let (mx, my, info) = {
            let a = fx.t.w.actor(mob).expect("mob");
            let info = fx.t.w.maps.get(&a.map_id).expect("map").info;
            (a.x, a.y, info)
        };
        arg.x = pos_x16to8(mx, info.width);
        arg.y = pos_y16to8(my, info.height);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Area { r: 400, .. }));
        assert!(matches!(t[1], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 2.0).abs() < 1e-6));
    }
}
