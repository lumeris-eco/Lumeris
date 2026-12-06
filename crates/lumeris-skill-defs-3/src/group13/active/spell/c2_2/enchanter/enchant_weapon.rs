//! Enchant Weapon: a 120 s buff whose level the attack path reads.
//! Registered ids: 3317.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Gives `d` the "EnchantWeapon" buff for 120000 ms; the attack path reads `c_int["EnchantWeaponLevel"]` while it
/// lasts. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "EnchantWeapon", 120000, 120000, beh));
}

fn set_level(w: &mut World, a: ActorKey, v: i32) {
    if let Ok(pc) = w.pc_mut(a) {
        pc.c_int["EnchantWeaponLevel"] = v;
    }
}

/// Sets a PC's `c_int["EnchantWeaponLevel"]` to the skill level.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set_level(w, a, i32::from(c.skill.as_ref().map_or(0, |k| k.level)));
}

/// Sets it back to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_level(w, a, 0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    #[tokio::test(start_paused = true)]
    async fn enchant_weapon_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3317, pc, pc, 2).0, 0);
        assert_eq!(fx.trace(), [apply("EnchantWeapon", pc, 120000)]);
        let lvl = |fx: &SkillFixture| fx.t.w.pc(pc).map(|p| p.c_int["EnchantWeaponLevel"]).ok();
        assert_eq!(lvl(&fx), Some(2));
        fx.t.advance(120_001).await;
        assert_eq!(lvl(&fx), Some(0));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3317");
    }
}
