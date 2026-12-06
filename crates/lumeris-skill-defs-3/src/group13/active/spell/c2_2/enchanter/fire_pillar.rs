//! Fire Pillar: a placed pillar that knocks back and burns the actors on it; needs a fire tile.
//! Registered ids: 3010.

use lumeris_map_core::HResult;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, push_back};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::prelude::*;

use super::acid_mist::ground_check;

/// Needs a fire tile at the cast cell (`ground_check`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    ground_check(w, s, arg, Element::Fire)
}

/// State of the Fire Pillar ticker.
struct Activator {
    s: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    factor: f32,
    lifetime: i32,
}

/// Places an actor at the cast cell (no fire re-check) and starts the ticker (due 0, period 500 ms, life
/// 4000 + 1000 * lv ms). No random draws here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the placement uses the caster's map, so a missing target is harmless
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return };
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let Some(actor) = ground::place(w, arg.skill.clone().unwrap_or_default(), s, map_id, x, y, HandlerKind::Null, 0) else { return };
    let factor = 1.2f32 + 0.2f32 * f32::from(lv);
    let st = Activator { s, actor, arg: arg.partial_clone(), factor, lifetime: 4000 + 1000 * i32::from(lv) };
    Ticker::new("Activator", st, tick).start(w, 0, 500);
}

/// While `lifetime > 0`: clears `affected_actors`; each valid attack target of `area(actor, 50, true)` is listed and
/// pushed back 1 cell from the placement at once; then fire magic at `factor`, the skill packet, and
/// `lifetime -= 500`. Afterwards the task stops and the placement is removed. Random draws: those of `push_back`
/// per target, then those of `magic_attack_6`.
fn tick(w: &mut World, st: &mut Activator, me: TaskId) -> HResult {
    if st.lifetime > 0 {
        st.arg.affected_actors.clear();
        let mut list = Vec::new();
        for i in area::area(w, st.actor, 50, true) {
            if check_valid_attack_target(w, st.s, i) {
                list.push(i);
                push_back(w, st.actor, i, 1);
            }
        }
        magic_attack_6(w, st.s, &list, &mut st.arg, Element::Fire, st.factor);
        ground::send_skill(w, st.actor, &st.arg, false);
        st.lifetime -= 500;
    } else {
        w.deactivate_task(me);
        ground::remove(w, st.actor);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 1 on the mob's cell with fire (cast check -12 without): 10 ticks, the first two push and hit the mob
    /// (k 1.4), then it is out of the 50 range; deleted at the 11th tick.
    #[tokio::test(start_paused = true)]
    async fn fire_pillar_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.hp, a.max_hp) = (1_000_000, 1_000_000);
        }
        set_elem(&mut fx, Element::Fire, 0);
        assert_eq!(cast_with(&mut fx, 3010, pc, mob, 1, |a| (a.x, a.y) = (229, 27)).0, -12);
        set_elem(&mut fx, Element::Fire, 3);
        let (r, _) = cast_with(&mut fx, 3010, pc, mob, 1, |a| (a.x, a.y) = (229, 27));
        assert_eq!(r, 0);
        // two `push_back` rolls (same cell as the placement), then the magic hit; the knock move lands after the
        // 2nd tick
        fx.script([[1, 0, MAG[0], MAG[1]]; 2].concat());
        fx.t.advance(0).await;
        fx.t.advance(4_500).await;
        let k = 1.2f32 + 0.2f32 * 1.0;
        let tr = fx.trace();
        assert_eq!(tr.iter().filter(|t| matches!(t, Tr::Magic { k: kk, .. } if *kk == k)).count(), 10);
        assert_eq!(tr.iter().filter(|t| matches!(t, Tr::Magic { n: 1, .. })).count(), 2);
        assert!(tr.iter().any(|t| matches!(t, Tr::PushBack { .. })));
        assert_eq!(fx.rng_args(), [[(-1, 1), (-1, 1), (0, 0), (0, 6000)]; 2].concat());
        assert_eq!(placements(&fx), 1);
        fx.t.advance(500).await;
        assert_eq!(placements(&fx), 0);
    }
}
