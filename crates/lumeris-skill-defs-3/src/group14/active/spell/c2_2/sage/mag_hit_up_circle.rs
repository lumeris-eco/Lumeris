//! Magic Hit Up Circle: raises the ailment success rate of the PCs around the caster.
//! Registered ids: 3293.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions;
use lumeris_map_core::combat::skill_util::RateBuff;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::buff;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC within 100 of the caster (the caster excluded) gets "MagHitUpCircle" for `1000 * lv` ms with a
/// `RateBuff` of 1.0 + 0.2 * lv (read by `can_addition_apply`). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 1.0f32 + 0.2f32 * f32::from(lv);
    for a in area::area(w, s, 100, false) {
        if w.resolve(a)
            .is_some_and(|x| x.actor.actor_type() == ActorType::Pc)
        {
            let mut b = buff(
                arg,
                "MagHitUpCircle",
                1000 * i32::from(lv),
                Default::default(),
            );
            b.beh.push(Box::new(RateBuff { rate }));
            additions::apply(w, a, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_map_core::combat::skill_util::RateBuff;

    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 2: the casting PC is outside its own area (self excluded); a second PC next to it gets rate 1.4 for 2 s.
    /// Mobs are skipped. No draw.
    #[test]
    fn mag_hit_up_circle_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob, partner) = (fx.pc, fx.mob, fx.partner);
        cast(&mut fx, 3293, 2, partner, mob);
        let rate = additions::get(&fx.t.w, pc, "MagHitUpCircle")
            .and_then(|b| b.behavior::<RateBuff>())
            .map(|r| r.rate);
        assert_eq!(rate, Some(1.4));
        assert_eq!(fx.trace(), [apply("MagHitUpCircle", pc, 2000)]);
        assert!(fx.rng_args().is_empty());
    }
}
