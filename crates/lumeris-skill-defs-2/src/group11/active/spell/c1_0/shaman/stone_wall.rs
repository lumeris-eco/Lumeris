//! Shaman skill Stone Wall: three wall mobs around the cast cell for 60 s.
//! Registered ids: 3047.

use std::any::Any;

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, Class, concrete::default_buff};
use lumeris_map_core::combat::geom::{ActorDirection as D, get_direction, get_related_pos};
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_map_core::world::spatial::spawn_mob;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts a 60 s `StoneWall<r>` buff on the caster that raises the walls; a repeated `r` replaces that wall, others
/// coexist. RNG: one `rnd(0, 99)` for `r`, then the spawn draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // the name draw
    let r = w.rnd(0, 99);
    let name = format!("StoneWall{r}");
    let mut b = default_buff(arg.skill.clone(), &name, 60000);
    b.class = Class::Custom("StoneWallBuff");
    b.beh.push(Box::new(Wall { x: arg.x, y: arg.y, mobs: Vec::new() }));
    additions::apply(w, s, b);
}

/// Wall mob id of skill level `lv`: `30470000 + lv - 1`.
fn wall_mob_id(lv: u8) -> u32 {
    30469999 + u32::from(lv)
}

/// The wall buff: the cast cell and the wall mobs it spawned.
struct Wall {
    x: u8,
    y: u8,
    mobs: Vec<ActorKey>,
}

impl Behavior for Wall {
    /// Spawns mob `30470000+lv-1` on the cast cell and on the two cells across the caster's facing (move range 50,
    /// no master).
    // intentional: "no direction" (8) puts the two side walls on cell (0,0)
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let Some((map_id, dir)) = w.resolve(a).map(|x| (x.actor.map_id, x.actor.dir)) else { return };
        let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
        let mob_id = wall_mob_id(c.skill.as_ref().map_or(0, |k| k.level));
        let o = (self.x, self.y);
        let rel = |dx, dy| get_related_pos(o, dx, dy).unwrap_or(o);
        let side = match get_direction(dir) {
            d if d == D::North as u8 || d == D::South as u8 => [rel(1, 0), rel(-1, 0)],
            d if d == D::NorthEast as u8 || d == D::SouthWest as u8 => [rel(1, -1), rel(-1, 1)],
            d if d == D::SouthEast as u8 || d == D::NorthWest as u8 => [rel(-1, -1), rel(1, 1)],
            d if d == D::West as u8 || d == D::East as u8 => [rel(0, -1), rel(0, 1)],
            _ => [(0, 0); 2],
        };
        for (x, y) in [rel(0, 0), side[0], side[1]] {
            if let Some(k) = spawn_mob(w, map_id, mob_id, pos_x8to16(x, info.width), pos_y8to16(y, info.height), 50, None) {
                self.mobs.push(k);
            }
        }
    }

    /// Deletes each wall mob.
    // a wall already killed or removed is skipped
    fn end(&mut self, w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {
        for k in self.mobs.drain(..) {
            if w.resolve(k).is_some_and(|m| !m.actor.buff.test(BuffFlag::Dead)) {
                delete_actor(w, k);
                drop_actor(w, k);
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
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// One `(0, 99)` draw names the buff; 60 s on the caster (the fixture has no wall mob rows, so none spawn).
    #[tokio::test(start_paused = true)]
    async fn stone_wall_trace() {
        let mut fx = SkillFixture::new();
        fx.script([42]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3047, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [Tr::Apply { name: "StoneWall42".into(), target: pc, life: 60000 }]);
        fx.t.advance(60_001).await;
        assert!(!additions::has(&fx.t.w, pc, "StoneWall42"));
    }

    /// `30470000+lv-1` in i32 arithmetic for every byte level, without overflow (level 0 when there is no skill).
    #[test]
    fn wall_mob_id_matches_i32() {
        for lv in 0..=u8::MAX {
            assert_eq!(i64::from(wall_mob_id(lv)), 30470000 + i64::from(lv) - 1, "lv {lv}");
        }
    }

    /// A wall started without a skill (level 0) must not overflow.
    #[test]
    fn wall_start_without_skill() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut wall = Wall { x: 0, y: 0, mobs: Vec::new() };
        let mut c = AdditionCore::new("StoneWall0", additions::BaseKind::Buff, None, 0, 0);
        fx.t.step(|w| wall.start(w, pc, &mut c));
    }

    /// A dead wall is left to its corpse handling; only the live ones are deleted.
    #[test]
    fn stone_wall_end_skips_dead() {
        let mut fx = SkillFixture::new();
        let (mob, live) = (fx.mob, mob_at(&mut fx, 10200, 10200));
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.buff.set(BuffFlag::Dead, true);
        }
        let mut wall = Wall { x: 0, y: 0, mobs: vec![mob, live] };
        let mut c = AdditionCore::new("StoneWall0", additions::BaseKind::Buff, None, 0, 0);
        fx.t.step(|w| wall.end(w, mob, &mut c));
        assert!(fx.t.w.resolve(mob).is_some());
        assert!(fx.t.w.resolve(live).is_none());
    }
}
