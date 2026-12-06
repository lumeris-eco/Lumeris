//! Dark Light: a placed field that keeps lowering the hit rate of the PCs and mobs inside it.
//! Registered ids: 3288.

use lumeris_db::global::ActorType;
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::ids::TaskId;
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::kit::common::{lv_index, pos};
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::{buff, occupied, place};

/// A non-stackable placement within 350 of the cast cell → -17.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    match area::ground(w, s, arg) {
        Some((x, y)) if !occupied(w, s, x, y, 350) => 0,
        _ => -17,
    }
}

/// Places a skill actor at the cast cell and starts the ticker: due 0, period 1000 ms, lifetime
/// `15000 + 5000 * lv` ms. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(map), Some((x, y))) = (pos(w, s).map(|p| p.0), area::ground(w, s, arg)) else {
        return;
    };
    let Some(placement) = place(w, arg.skill.clone(), s, (map, x, y)) else {
        return;
    };
    let st = Field {
        s,
        placement,
        arg: arg.partial_clone(),
        lifetime: 15000 + 5000 * i32::from(lv),
    };
    Ticker::new("Activator", st, tick).start(w, 0, 1000);
}

struct Field {
    s: ActorKey,
    placement: ActorKey,
    arg: SkillArg,
    lifetime: i32,
}

/// While `lifetime >= 0` (21-41 ticks): every PC or mob of `area(placement, 350, false)` except the caster that
/// lacks "DarkLight" gets the "DarkLight" buff for 1000 ms; then the skill packet from the placement and
/// `lifetime -= 1000`. Afterwards the placement is removed. No random draws.
// intentional: no `check_valid_attack_target`, so allies and party members get the debuff too
fn tick(w: &mut World, st: &mut Field, me: TaskId) -> HResult {
    if st.lifetime < 0 {
        w.deactivate_task(me);
        ground::remove(w, st.placement);
        return Ok(());
    }
    let list: Vec<_> = area::area(w, st.placement, 350, false)
        .into_iter()
        .filter(|&a| {
            a != st.s
                && w.resolve(a)
                    .is_some_and(|x| matches!(x.actor.actor_type(), ActorType::Pc | ActorType::Mob))
        })
        .collect();
    st.arg.affected_actors.clear();
    for a in list {
        if !additions::has(w, a, "DarkLight") {
            let beh = FnBehavior {
                start: Some(start),
                end: Some(end),
                ..Default::default()
            };
            additions::apply(w, a, buff(&st.arg, "DarkLight", 1000, beh));
        }
    }
    ground::send_skill(w, st.placement, &st.arg, false);
    st.lifetime -= 1000;
    Ok(())
}

/// Sets the variable "DarkLight" to level * 10 (read by `attack_result` on the holder's own attacks).
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("DarkLight", i32::try_from(lv_index(c) * 10).unwrap_or(0));
}

/// Drops the "DarkLight" variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "DarkLight");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use super::super::super::enchanter::soul_of_fire::t::*;

    fn at_pc(fx: &mut SkillFixture, lv: u8) -> i32 {
        let pc = fx.pc;
        let mut a = arg(fx, 3288, lv, pc, pc);
        (a.x, a.y) = PC_CELL;
        cast_arg(fx, 3288, lv, pc, pc, a)
    }

    /// lv 1 at the PC: the mob (not the caster, not the partner) gets "DarkLight" 1000 ms with variable 10 each tick
    /// it lacks it; 21 effect ticks, deleted on the 22nd; no draw.
    #[tokio::test(start_paused = true)]
    async fn dark_light_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(at_pc(&mut fx, 1), 0);
        let [p] = placed(&fx)[..] else {
            panic!("one placement")
        };
        let mob = fx.mob;
        fx.t.advance(0).await;
        assert_eq!(
            fx.trace(),
            [
                Tr::Task {
                    name: "Activator".into(),
                    due: 0
                },
                apply("DarkLight", mob, 1000)
            ]
        );
        assert_eq!(
            additions::variable(&fx.t.w, mob, "DarkLight", "DarkLight"),
            Some(10)
        );
        assert!(!has(&fx, fx.pc, "DarkLight"));
        fx.t.advance(20_000).await;
        assert!(fx.t.w.resolve(p).is_some());
        fx.t.advance(1000).await;
        assert!(fx.t.w.resolve(p).is_none());
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn dark_light_try_cast_occupied() {
        let mut fx = SkillFixture::new();
        assert_eq!(at_pc(&mut fx, 1), 0);
        assert_eq!(at_pc(&mut fx, 1), -17);
        assert_eq!(placed(&fx).len(), 1);
    }
}
