//! Requiem: a placed song that hits undead around the caster with holy magic.
//! Registered ids: 2314.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::common::test_flag;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use super::change_music::strings;

const COUNTS: [i32; 6] = [0, 75, 40, 33, 28, 25];

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// State of the Requiem ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    lifetime: i32,
    counts: i32,
}

/// Places an actor at the cast cell and starts the ticker (due 0, period 1000 ms, life 5000 ms, hit budget
/// `{0,75,40,33,28,25}[lv]`). No random draws here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the level is checked before anything is placed, so a level outside the budget table places nothing and
    // cannot leave a stray placement on the map
    let Some(&counts) = COUNTS.get(usize::from(lv)) else { return };
    // the placement uses the caster's map, so a missing target is harmless
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let st = Activator { s, actor, arg: arg.partial_clone(), lifetime: 5000, counts };
    Ticker::new("Activator", st, tick).start(w, 0, 1000);
}

/// An undead target: a mob whose `mob_type` name starts with "UNDEAD", or a PC with `BuffFlag::Undead`.
fn undead(w: &World, a: ActorKey) -> bool {
    let Some(m) = w.resolve(a) else { return false };
    match m.actor.actor_type() {
        ActorType::Mob => m.actor.as_mob().and_then(|x| x.base_data.as_ref()).is_some_and(|d| d.mob_type.name().starts_with("UNDEAD")),
        ActorType::Pc => test_flag(w, a, BuffFlag::Undead),
        _ => false,
    }
}

/// While `lifetime > 0 && counts > 0`: the undead valid targets of `area(caster, 200, false)` until the budget
/// runs out take holy magic, factor 0.37 + 0.43 * skill level, and `lifetime -= 1000`; then the task stops and the
/// placement is removed. No skill broadcast. Random draws: those of `magic_attack_6`, per tick.
// intentional: the area follows the caster, not the placement
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    if st.lifetime > 0 && st.counts > 0 {
        let factor = 0.37f32 + 0.43f32 * f32::from(st.arg.skill.as_ref().map_or(0, |k| k.level));
        let mut list = Vec::new();
        for act in area::area(w, st.s, 200, false) {
            if check_valid_attack_target(w, st.s, act) && undead(w, act) {
                list.push(act);
                st.counts -= 1;
                if st.counts == 0 {
                    break;
                }
            }
        }
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Holy, factor);
        st.lifetime -= 1000;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 2 with an undead mob: 5 ticks of one magic hit (k 1.23), the placement deleted at the 6th.
    #[tokio::test(start_paused = true)]
    async fn requiem_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast_at_pc(&mut fx, 2314, pc, pc, 2).0, -5);
        give_strings(&mut fx);
        mob_type(&mut fx, mob, MobType::UNDEAD);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (1_000_000, 1_000_000);
        }
        fx.script([MAG; 5].concat());
        assert_eq!(cast_at_pc(&mut fx, 2314, pc, pc, 2).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "Activator".into(), due: 0 }]);
        fx.t.advance(0).await;
        fx.t.advance(4_000).await;
        assert_eq!(fx.rng_args().len(), 10);
        let k = 0.37f32 + 0.43f32 * 2.0;
        assert_eq!(fx.trace().iter().filter(|t| **t == magic(1, Element::Holy, k)).count(), 5);
        assert_eq!(placements(&fx), 1);
        fx.t.advance(1_000).await;
        assert_eq!(placements(&fx), 0);
        fx.check_clean("2314");
    }

    /// A living mob is no target: magic attacks on an empty list, no draws.
    #[tokio::test(start_paused = true)]
    async fn requiem_skips_living() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        cast_with(&mut fx, 2314, pc, pc, 1, |a| (a.x, a.y) = PC_CELL);
        proc_only(&mut fx, 2314, pc, pc, 1);
        fx.t.advance(0).await;
        assert!(fx.rng_args().is_empty());
    }

    /// Level 6 is outside the budget table and places nothing.
    #[test]
    fn requiem_level_6_places_nothing() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        proc_only(&mut fx, 2314, pc, pc, 6);
        assert_eq!(placements(&fx), 0);
    }
}
