//! Gunner skill Grenade Shot: a gun grenade that hits every valid target around the main target.
//! Registered ids: 2289.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::count_item;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::fast_draw::{rh_ok, weapon_element};

/// The grenade item the gun grenades require.
pub(crate) const GRENADE: u32 = 10053300;
pub(crate) const GUNS: [ItemType; 3] = [ItemType::GUN, ItemType::DUALGUN, ItemType::RIFLE];
const FACTOR: [f32; 4] = [0.0, 3.6, 3.8, 4.6];

/// The grenade cast check: a gun or an RH2 item (else -5), then `count_item(10053300) < 1` → -2.
pub(crate) fn grenade_try_cast(w: &World, s: ActorKey) -> i32 {
    if !rh_ok(w, s, &GUNS) {
        return -5;
    }
    if count_item(w, s, GRENADE) < 1 { -2 } else { 0 }
}

/// Requires a gun and a grenade (`grenade_try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    grenade_try_cast(w, s)
}

/// The valid targets of a 100-unit area around `d` take one `physical_attack_2`, k `[_, 3.6, 3.8, 4.6][lv]`.
/// RNG: [`physical_attack_2` draws] per target.
// intentional: the grenade is checked by `try_cast` but never consumed; players see their grenade stay.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level outside the table does nothing
    let Some(&factor) = FACTOR.get(usize::from(lv)) else { return };
    let list = area::targets(w, s, d, 100, true);
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, cast, run};

    #[test]
    fn grenade_shot_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2289, 1, pc, mob), -5);
    }

    /// lv 3 around the mob: the mob (the PC is not a valid target) takes physical k 4.6; the grenade stays.
    #[test]
    fn grenade_shot_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2289, 3, pc, mob);
        let tr = fx.trace();
        assert!(matches!(tr[0], Tr::Area { center: MOB_POS, r: 100, .. }));
        assert_eq!(tr[1], Tr::Phys { n: 1, element: 0, atk_bonus: 4.6, def_type: 0, overload: 2 });
        fx.rng_args();
    }

    #[test]
    fn grenade_shot_level_out_of_table_is_a_no_op() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2289, 4, pc, mob);
        assert!(fx.trace().is_empty());
    }
}
