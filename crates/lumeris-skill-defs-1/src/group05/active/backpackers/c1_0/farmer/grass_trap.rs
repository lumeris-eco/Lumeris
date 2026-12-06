//! Farmer skill 2169: a one-time damage trap.
//! Registered ids: 2169.

use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::kit::trap::{self, PosType, TrapDef};
use lumeris_skill::prelude::*;

/// Takes one trap item when the caster has one; always returns 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    trap::try_cast(w, s)
}

/// Places a one-time trap of range 100 on the caster, lifetime `17000 - 2000 * lv` ms. RNG: none at placement.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let def =
        TrapDef { one_times: true, range: 100, pos: PosType::SActor, lifetime: 17000 - 2000 * i32::from(lv), proc_skill };
    trap::proc(w, s, arg, lv, &def);
}

/// `fix_attack_1(s, m, weapon element, min(m.hp * 0.33, 1000 + 1000 * lv))`. RNG: [`fix_attack_1` draws].
fn proc_skill(w: &mut World, s: ActorKey, m: ActorKey, _trap: ActorKey, arg: &mut SkillArg, lv: u8, _factor: f32) {
    let hp = w.resolve(m).map_or(0, |a| a.actor.hp);
    // f32 product of the u32 HP and 0.33, capped by the level maximum as f32
    let dmg = (hp as f32 * 0.33f32).min((1000 + 1000 * i32::from(lv)) as f32);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    fix_attack_1(w, s, m, arg, element, dmg);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::kit::trap;
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: a one-time trap on the PC; the mob (HP 1000) steps on it: fixed damage 330 (below the cap of 2000; the
    /// PC's weapon wear `rnd(0,6000)` = 6000), trap gone.
    #[tokio::test(start_paused = true)]
    async fn grass_trap_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([6000]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2169, pc, mob, 1).0, 0);
        let [t] = placed(&fx)[..] else { panic!("one trap") };
        assert_eq!(fx.trace(), [Tr::Task { name: "Trap".into(), due: 0 }]);
        fx.t.step(|w| trap::on_actor_move(w, t, mob));
        assert_eq!(fx.trace().first(), Some(&Tr::Fix { dmg: 330 }));
        assert!(placed(&fx).is_empty(), "one-time trap removed");
        assert_eq!(fx.rng_args(), [(0, 6000)]);
        fx.check_clean("2169 lv1");
    }

    /// Unfired, the lv 5 trap lives 7000 ms and is deleted on the tick after.
    #[tokio::test(start_paused = true)]
    async fn grass_trap_expires() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2169, pc, mob, 5);
        fx.t.advance(6999).await;
        assert_eq!(placed(&fx).len(), 1);
        fx.t.advance(1).await;
        assert!(placed(&fx).is_empty());
    }
}
