//! Dark Stalker skill HP Lost Damage Up: a timed damage buff, shown to clients as the bloody-weapon flag.
//! Registered ids: 2358.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::at;

const VALUES: [i32; 4] = [0, 50, 100, 500];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts "HpLostDamUp" on `d` for `5000+5000·lv` ms with vars `DamUp = HPLost = {0,50,100,500}[lv]` (read by the
/// physical damage code of the attacker). RNG: none. Levels above 3 use the lv 3 value.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 5000 + 5000 * i32::from(lv);
    let v = at(&VALUES, lv).unwrap_or(0);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    let mut b = default_buff(arg.skill.clone(), "HpLostDamUp", lifetime, lifetime, beh);
    b.core.set_var("DamUp", v);
    b.core.set_var("HPLost", v);
    additions::apply(w, d, b);
}

/// Sets the bloody-weapon flag and broadcasts BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, true);
}

/// Clears the bloody-weapon flag and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, false);
}

fn set(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::BloodyWeapon, on);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 5 uses the lv 3 values 500/500; 30 s; flag on then off.
    #[tokio::test(start_paused = true)]
    async fn hp_lost_dam_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut arg = fx.arg(2358, 5, pc, pc);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 5));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "HpLostDamUp".into(), target: pc, life: 30000 }]);
        let vars = lumeris_map_core::combat::skill_util::addition(&fx.t.w, pc, "HpLostDamUp").map(|b| (b.core.var("DamUp"), b.core.var("HPLost")));
        assert_eq!(vars, Some((500, 500)));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.buff.test(BuffFlag::BloodyWeapon)), Ok(true));
        fx.t.advance(30_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.buff.test(BuffFlag::BloodyWeapon)), Ok(false));
    }
}
