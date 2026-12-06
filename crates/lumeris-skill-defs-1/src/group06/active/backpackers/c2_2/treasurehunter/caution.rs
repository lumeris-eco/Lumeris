//! Treasure Hunter skill 2426: Caution, a hit followed by a defence buff on the target.
//! Registered ids: 2426.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::skill_break::weapon_element;

const FIELDS: [(&str, var_stat::Field); 1] = [("Caution_def", |s| &mut s.def_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One `physical_attack_1` on `d` with the weapon element at 1.0, then the "Caution" buff for `1000 * lv` ms on the
/// **target**. intentional: a ground cast (`0xFFFFFFFF`) has `d` = caster, so it hits and buffs the caster; the
/// client shows it that way. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, 1f32);
    let lifetime = 1000 * i32::from(lv);
    let b = default_buff(arg.skill.clone(), "Caution", lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// `def_skill += 10 + 2 * level`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 10 + 2 * i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
}

/// Takes the added defence back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// lv 2: physical attack 1.0, then def +14 on the mob for 2000 ms.
    #[tokio::test(start_paused = true)]
    async fn caution_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2426));
        let mut arg = fx.arg(2426, 2, pc, mob);
        arg.skill = Some(lumeris_db::skill::Skill { level: 2, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::Phys { n: 1, element: 0, atk_bonus: 1.0, def_type: 0, overload: 1 },
                Tr::Apply { name: "Caution".into(), target: mob, life: 2000 }
            ]
        );
        let def = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| a.status.def_skill);
        assert_eq!(def(&fx), Ok(14));
        fx.t.advance(2_001).await;
        assert_eq!(def(&fx), Ok(0));
    }
}
