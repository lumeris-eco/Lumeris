//! Snipe (weapon skill): a piercing shot that hits everyone along the path, then the target five times as hard.
//! Registered ids: 20014.

use std::sync::Arc;

use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::skill::{Skill, SkillData};
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::combat::damage::{DefType, physical_attack_2, physical_attack_6};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area::targets_xy;
use lumeris_skill::kit::ground::send_skill;
use lumeris_skill::path::find_path;
use lumeris_skill::prelude::*;

/// A copy of `skill` whose data id is `id`, for SKILL events that must carry another id; the shared `SkillData`
/// stays untouched.
pub(crate) fn with_id(skill: &Option<Skill>, id: u32) -> Option<Skill> {
    skill.as_ref().map(|s| Skill { data: Arc::new(SkillData { id, ..(*s.data).clone() }), ..s.clone() })
}

/// 0 for a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// The mob-AI path from the caster's cell to `d`'s, extended by one cell; every valid target within 50 of each node
/// (duplicates kept) minus the first `d`; a neutral physical attack (x3.0) on that list as skill 100, SKILL (id 100)
/// to everyone who sees the caster; then a neutral physical attack on `d` (`DefType::Def`, x5.0, skill hit bonus
/// 100). RNG: the two attacks' draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let (Some(sa), Some(da)) = (w.resolve(s), w.resolve(d)) else { return };
    let ((sx, sy, map_id), (dx, dy)) = ((sa.actor.x, sa.actor.y, sa.actor.map_id), (da.actor.x, da.actor.y));
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let from = (pos_x16to8(sx, info.width), pos_y16to8(sy, info.height));
    let mut path = find_path(info, from, (pos_x16to8(dx, info.width), pos_y16to8(dy, info.height)));
    // intentional: the extension node wraps to u8
    let ext = |a: u8, b: u8| cast_u8(2 * i32::from(a) - i32::from(b));
    if let [.., p, l] = path[..] {
        path.push((ext(l.0, p.0), ext(l.1, p.1)));
    } else if let [l] = path[..] {
        path.push((ext(l.0, from.0), ext(l.1, from.1)));
    }
    let mut affected = Vec::new();
    for (x, y) in path {
        affected.extend(targets_xy(w, s, pos_x8to16(x, info.width), pos_y8to16(y, info.height), 50));
    }
    if let Some(i) = affected.iter().position(|&a| a == d) {
        affected.remove(i);
    }
    // the area attack runs as skill 100
    let mut arg2 = arg.partial_clone();
    arg2.skill = with_id(&arg.skill, 100);
    physical_attack_2(w, s, &affected, &mut arg2, Element::Neutral, 3.0);
    send_skill(w, s, &arg2, true);
    physical_attack_6(w, s, &[d], arg, DefType::Def, Element::Neutral, 0, 5.0, false, 0.0, false, 100, 0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::cof::weaponskills::iai::tests::PHYS;
    use crate::sunflower::passive_str::tests::{mob_at, run, tr, try_};

    #[test]
    fn snipe_try_cast_needs_valid_target() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 20014, pc, Some(mob)), 0);
        assert_eq!(try_(&mut fx, 20014, pc, Some(pc)), -14);
    }

    /// PC → adjacent mob d with a second mob one cell behind it: path [d's cell], extended to the cell behind; the
    /// area attack (skill 100) hits mob2 only (d removed), then the 5x hit on d.
    #[test]
    fn snipe_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        mob_at(&mut fx, 10250, 10050);
        fx.script(PHYS.repeat(2));
        let sid = fx.sid;
        fx.t.ops(sid);
        run(&mut fx, 20014, pc, mob, 1);
        let ne = Element::Neutral as u8;
        assert_eq!(
            tr(&mut fx),
            [
                Tr::Phys { n: 1, element: ne, atk_bonus: 3.0, def_type: DefType::Def as u8, overload: 2 },
                Tr::Phys { n: 1, element: ne, atk_bonus: 5.0, def_type: DefType::Def as u8, overload: 6 },
            ]
        );
        assert_eq!(fx.rng_args().len(), 12);
        let o = fx.t.ops(sid); assert!(o.contains(&0x1392), "SKILL event of the area hit {o:04X?}");
        fx.check_clean("20014");
    }

    #[test]
    fn with_id_copies() {
        let k = crate::sunflower::passive_str::tests::skill(20014, 3);
        let c = with_id(&k, 100);
        assert_eq!(c.as_ref().map(|s| (s.id(), s.level)), Some((100, 3)));
        assert_eq!(k.map(|s| s.id()), Some(20014));
    }
}
