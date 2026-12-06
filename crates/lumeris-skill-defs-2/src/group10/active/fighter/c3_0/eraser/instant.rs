//! Eraser skill Instant: the caster jumps behind the target and strikes.
//! Registered ids: 2543.

use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::map::MapInfo;
use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::{DefType, physical_attack_6};
use lumeris_map_core::combat::geom::get_t_pos;
use lumeris_map_core::combat::skill::set_next_combo_skill;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::weapon_element;

const CRIT_BONUS: [i32; 6] = [0, 10, 15, 20, 30, 40];

/// The cell behind an actor (`get_t_pos` backwards) in 16-bit units; `None` when the wrapped cell is off the map.
fn behind(info: &MapInfo, x: i16, y: i16, dir: u16) -> Option<[i16; 3]> {
    let (bx, by) = get_t_pos(info, x, y, dir, false);
    (u16::from(bx) < info.width && u16::from(by) < info.height)
        .then(|| [pos_x8to16(bx, info.width), pos_y8to16(by, info.height), 0])
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The caster moves (QUICKEN, speed 20000, dir `d.dir / 45`) to the cell behind `d`; a `Stiff` addition roll at 50 →
/// 3000 ms stiff on `d`; next combo 2516; `attack_type` from the caster; one `physical_attack_6` (Def,
/// k `12.5+5.5·lv`, crit bonus `CRIT_BONUS[lv]`). RNG: one `rnd(0, 99)` → [`physical_attack_6` draws].
// At a map edge the 8-bit cell wraps to an off-map destination; then the move is skipped.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level outside the table does nothing
    let Some(&crit) = CRIT_BONUS.get(usize::from(lv)) else { return };
    let factor = 12.5f32 + 5.5f32 * f32::from(lv);
    let info = w.resolve(s).and_then(|a| w.maps.get(&a.actor.map_id)).map(|m| m.info);
    let dest = w.resolve(d).map(|a| (a.actor.x, a.actor.y, a.actor.dir));
    if let (Some(info), Some((x, y, dir))) = (info, dest)
        && let Some(pos) = behind(info, x, y, dir)
    {
        move_actor(w, MoveKind::Start, s, pos, dir / 45, 20000, true, MoveType::QUICKEN);
    }
    // the stiff roll comes before the physical draws
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, 50) {
        let b = stiff(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
    }
    set_next_combo_skill(w, s, 2516);
    if let Some(a) = w.resolve(s) {
        arg.attack_type = a.actor.status.attack_type as u8;
    }
    let e = weapon_element(w, s);
    physical_attack_6(w, s, &[d], arg, DefType::Def, e, 0, factor, false, 0.0, false, 0, crit);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, run};

    /// lv 1, mob facing 0 (south): the PC lands on the cell behind it (8-bit y - 1); roll 49 stiffens it; physical
    /// k 18, crit +10.
    #[test]
    fn instant_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([49].into_iter().chain(PHYS));
        run(&mut fx, 2543, 1, pc, mob);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Stiff".into(), target: mob, life: 3000 }));
        assert!(tr.iter().any(|t| matches!(t, Tr::Phys { n: 1, def_type: 0, overload: 6, .. })));
        let (mx, my) = fx.t.w.actor(mob).map(|a| (a.x, a.y)).expect("mob");
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.x, a.y)), Ok((mx, my + 100)));
        fx.rng_args();
    }

    /// On a 5×5 map, the cell behind (0, y) of an actor facing 270 wraps to x 255 and is rejected.
    #[test]
    fn instant_skips_off_map_cell() {
        let info = MapInfo { width: 5, height: 5, ..Default::default() };
        let (x, y) = (pos_x8to16(0, 5), pos_y8to16(2, 5));
        assert_eq!(behind(&info, x, y, 270), None);
        assert_eq!(behind(&info, pos_x8to16(1, 5), y, 270), Some([x, y, 0]));
    }
}
