//! Hexa Gram (Sorcerer): a skill with no effect.
//! Registered ids: 3094.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Does nothing. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

/// Test helpers of the `group13` skills.
#[cfg(test)]
pub(crate) mod tu {
    use std::sync::Arc;

    use lumeris_db::actor::Actor;
    use lumeris_db::item::{ContainerType, Item};
    use lumeris_db::mob::{MobData, MobType};
    use lumeris_skill::registry::SkillEntry;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;

    /// `PC_POS` as a cast cell (`args.x/y`, 8-bit units of the 256x256 fixture map).
    pub(crate) const PC_CELL: (u8, u8) = (228, 27);
    /// One PC→mob magic attack target on the fixture: matk `next(0, 0)`, weapon wear `next(0, 6000)` = 6000.
    pub(crate) const MAG: [i32; 2] = [0, 6000];

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        crate::group13::reg::ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// The cast arg with a skill of level `lv` (the fixture data has no skill table).
    pub(crate) fn arg(fx: &SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let mut a = fx.arg(id, lv, s, d);
        let sk = a.skill.unwrap_or_default();
        let data = std::sync::Arc::new(lumeris_db::skill::SkillData { id, ..(*sk.data).clone() });
        a.skill = Some(lumeris_db::skill::Skill { level: lv, data, ..sk });
        a
    }

    /// `try_cast`, then `proc` when it returned 0, in one step; `prep` edits the arg first (cast cell, …).
    pub(crate) fn cast_with(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8, prep: impl FnOnce(&mut SkillArg)) -> (i32, SkillArg) {
        let mut a = arg(fx, id, lv, s, d);
        prep(&mut a);
        let e = entry(id);
        let r = fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut a);
            if r == 0 {
                (e.proc)(w, s, d, &mut a, lv);
            }
            r
        });
        (r, a)
    }

    pub(crate) fn cast(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> (i32, SkillArg) {
        cast_with(fx, id, s, d, lv, |_| {})
    }

    /// `cast_with` on the fixture PC's cell.
    pub(crate) fn cast_at_pc(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> (i32, SkillArg) {
        cast_with(fx, id, s, d, lv, |a| (a.x, a.y) = PC_CELL)
    }

    /// `proc` only, without `try_cast` (mob, partner and follow-up paths).
    pub(crate) fn proc_only(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        let mut a = arg(fx, id, lv, s, d);
        let e = entry(id);
        fx.t.step(|w| (e.proc)(w, s, d, &mut a, lv));
        a
    }

    pub(crate) fn apply(name: &str, target: ActorKey, life: i32) -> Tr {
        Tr::Apply { name: name.into(), target, life }
    }

    pub(crate) fn magic(n: usize, e: Element, k: f32) -> Tr {
        Tr::Magic { n, element: e as u8, k }
    }

    /// An item in the PC's RIGHT_HAND2 (the STRINGS alternative of `try_cast`).
    pub(crate) fn give_strings(fx: &mut SkillFixture) {
        let it = Item { id: 1, stack: 1, ..Default::default() };
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            let _ = p.inventory.add_item(ContainerType::RightHand2, it, &lumeris_db::data::gd().items.items);
        }
    }

    /// Sets field element `e` of the fixture map to `v` everywhere (the map info is static data, so a leaked copy).
    pub(crate) fn set_elem(fx: &mut SkillFixture, e: Element, v: u8) {
        let map = fx.t.w.actor(fx.pc).map(|a| a.map_id).unwrap_or_default();
        if let Some(m) = fx.t.w.maps.get_mut(&map) {
            let mut info = m.info.clone();
            info.elements[e] = lumeris_db::map::ElementPlane::Uniform(v);
            m.info = Box::leak(Box::new(info));
        }
    }

    pub(crate) fn mob_type(fx: &mut SkillFixture, k: ActorKey, t: MobType) {
        if let Some(m) = fx.t.w.actor_mut(k).ok().and_then(|a| a.as_mob_mut()) {
            m.base_data = Some(Arc::new(MobData { mob_type: t, ..Default::default() }));
        }
    }

    /// The additions `k` holds, in slot order.
    pub(crate) fn adds(fx: &SkillFixture, k: ActorKey) -> Vec<String> {
        fx.t.w.actor(k).map(|a| a.status.additions.keys().map(str::to_owned).collect()).unwrap_or_default()
    }

    /// Live skill placements in the world.
    pub(crate) fn placements(fx: &SkillFixture) -> usize {
        fx.t.w.actors.values().filter(|a| matches!(a.actor, Actor::Skill(_))).count()
    }

    pub(crate) fn flag(fx: &SkillFixture, k: ActorKey, f: lumeris_db::buff::BuffFlag) -> bool {
        fx.t.w.actor(k).is_ok_and(|a| a.buff.test(f))
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::tu::*;

    /// No effect: `try_cast` 0, nothing applied, no draw.
    #[test]
    fn hexa_gram_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3094, pc, mob, 1).0, 0);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3094");
    }
}
