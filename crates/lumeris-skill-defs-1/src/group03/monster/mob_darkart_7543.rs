//! Monster skill 7543: dark magic around the caster that also hits the caster.
//! Registered ids: 7543.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 100 of the caster, then the caster itself, takes
/// `magic_attack_6(list, Dark, 2.0)`. RNG: [`magic_attack_6` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let mut list = area::targets(w, s, s, 100, false);
    // intentional: the caster hits itself, last in the list, and the client shows that hit
    list.push(s);
    magic_attack_6(w, s, &list, arg, Element::Dark, 2f32);
}

/// Shared test helpers of the group 03 monster skills.
#[cfg(test)]
pub(crate) mod t {
    use std::sync::Arc;

    use lumeris_db::item::{ContainerType, EquipSlot, Item};
    use lumeris_db::mob::{MobData, MobType};
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::prelude::*;
    use lumeris_skill::registry::SkillEntry;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::reg::ROWS;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// One mob→PC magic attack target on the fixture: the matk roll `rnd(min_matk, max_matk)` = 0..0.
    pub(crate) const MAG: i32 = 0;
    /// One mob→PC physical attack: the three 1..100 hit/crit rolls and the atk roll 0..0.
    pub(crate) const PHYS: [i32; 4] = [6, 10, 40, 0];

    /// The fixture PC's cell in 8-bit units (`ground` of a cast on it).
    pub(crate) const PC_CELL: (u8, u8) = (228, 27);

    /// Casts `id` from `s` on `d` the way its registry table runs it (`before_cast` + `proc` for the mob table,
    /// `try_cast` + `proc` otherwise).
    pub(crate) fn cast(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        run_with(fx, id, s, d, lv, |_| {})
    }

    /// `cast` with the arg prepared by `prep` first (cast cell, …); returns the arg after the cast.
    pub(crate) fn run_with(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8, prep: impl FnOnce(&mut SkillArg)) -> SkillArg {
        let e = entry(id);
        let mut arg = fx.arg(id, lv, s, d);
        prep(&mut arg);
        fx.t.step(|w| match e.dict {
            Dict::Mob => {
                if let Some(b) = e.before_cast {
                    b(w, s, Some(d), &mut arg, lv);
                }
                if arg.result == 0 {
                    (e.proc)(w, s, d, &mut arg, lv);
                }
            }
            _ => {
                if (e.try_cast)(w, s, Some(d), &mut arg) == 0 {
                    (e.proc)(w, s, d, &mut arg, lv);
                }
            }
        });
        arg
    }

    /// `run_with` on the fixture PC's cell.
    pub(crate) fn cast_at_pc(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        run_with(fx, id, s, d, lv, |a| (a.x, a.y) = PC_CELL)
    }

    /// Makes `k` a boss mob (`MobType` containing BOSS).
    pub(crate) fn boss(fx: &mut SkillFixture, k: ActorKey) {
        if let Some(m) = fx.t.w.actor_mut(k).ok().and_then(|a| a.as_mob_mut()) {
            m.base_data = Some(Arc::new(MobData { mob_type: MobType::ANIMAL_BOSS, ..Default::default() }));
        }
    }

    /// A second PC on the fixture PC's cell that possesses the fixture PC's right-hand item.
    pub(crate) fn possessor(fx: &mut SkillFixture) -> ActorKey {
        let (_, p) = fx.t.add_pc(FIXTURE_MAP, 10050, 10050);
        let it = Item { id: 1, stack: 1, ..Default::default() };
        let host = fx.t.w.pc_mut(fx.pc).expect("pc");
        host.inventory.add_item(ContainerType::RightHand, it, &lumeris_db::data::gd().items.items).expect("equip");
        let c = fx.t.w.pc(p).expect("possessor").char_id;
        if let Some(e) = fx.t.w.pc_mut(fx.pc).expect("pc").inventory.equipment_mut(EquipSlot::RightHand) {
            e.possessioned_actor = Some(c);
        }
        p
    }

    /// A second visible mob registered on the fixture map at `(x, y)`.
    pub(crate) fn mob_at(fx: &mut SkillFixture, x: i16, y: i16) -> ActorKey {
        use lumeris_db::actor::Actor;
        use lumeris_map_core::world::HandlerKind;
        use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
        let mut a = Actor::Mob(Box::default());
        (a.map_id, a.x, a.y, a.hp, a.max_hp) = (FIXTURE_MAP, x, y, 1000, 1000);
        let k = insert_actor(&mut fx.t.w, a, HandlerKind::Mob);
        register_actor(&mut fx.t.w, k, FIXTURE_MAP);
        let k = current_key(&fx.t.w, k).unwrap_or(k);
        if let Ok(a) = fx.t.w.actor_mut(k) {
            a.invisible = false;
        }
        k
    }

    /// The additions `k` holds, in the order of the addition map.
    pub(crate) fn adds(fx: &SkillFixture, k: ActorKey) -> Vec<String> {
        fx.t.w.actor(k).map(|a| a.status.additions.keys().map(str::to_owned).collect()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::t::*;
    use super::*;

    /// Mob caster: PC and partner are in range and valid; the caster is appended: 3 magic attack targets.
    #[test]
    fn mob_darkart_trace() {
        let mut fx = SkillFixture::new();
        fx.script([MAG; 3]);
        let (mob, pc) = (fx.mob, fx.pc);
        cast(&mut fx, 7543, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 3]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: MOB_POS, r: 100, n: 2 }, Tr::Magic { n: 3, element: Element::Dark as u8, k: 2.0 }]
        );
        fx.check_clean("7543");
    }

    /// The caster damages itself: it is the last target.
    #[test]
    fn mob_darkart_caster_damages_itself() {
        let mut fx = SkillFixture::new();
        fx.script([MAG; 3]);
        let mut arg = fx.arg(7543, 1, fx.mob, fx.pc);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.t.step(|w| proc(w, mob, pc, &mut arg, 1));
        fx.rng_args();
        assert_eq!(arg.affected_actors.last(), Some(&mob));
    }
}
