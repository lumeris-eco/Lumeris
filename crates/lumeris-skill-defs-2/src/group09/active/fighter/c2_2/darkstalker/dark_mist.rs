//! Dark Stalker skill 2357: a magic hit that can lower the target's avoid.
//! Registered ids: 2357.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::{self, at, weapon_element};

const FACTORS: [f32; 6] = [0.0, 1.2, 1.4, 1.6, 1.8, 2.1];
const FIELDS: [(&str, var_stat::Field); 2] = [
    ("DarkMist_avo_range_down", |s| &mut s.avoid_ranged_skill),
    ("DarkMist_avo_melee_down", |s| &mut s.avoid_melee_skill),
];

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// One magic attack on `d` with the weapon element at `FACTORS[lv]`; then `rnd(0, 99) < 15+5*lv` puts the "DarkMist"
/// buff on `d` for `rate*1000` ms. RNG: [`magic_attack_1` draws] → one debuff roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = at(&FACTORS, lv).unwrap_or(0.0);
    let element = weapon_element(w, s);
    magic_attack_1(w, s, d, arg, element, factor);
    let rate = 15 + 5 * i32::from(lv);
    if w.rnd(0, 99) < rate {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "DarkMist", rate * 1000, rate * 1000, beh));
    }
}

/// Lowers ranged and melee avoid by `avoid*(0.2+0.05*lv)` (f32, truncated to i32); no buff broadcast.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Ok(st) = w.actor(a).map(|x| &x.status) else { return };
    let k = 0.2f32 + 0.05f32 * lv;
    let v = [-cast_i32_f32(f32::from(st.avoid_ranged) * k), -cast_i32_f32(f32::from(st.avoid_melee) * k)];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Reverts the avoid change.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 1 on a mob with avoid 100/100: magic attack at factor 1.2, draw 19 < 20 → 20 s of avoid −25; reverted.
    #[tokio::test(start_paused = true)]
    async fn dark_mist_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().into_iter().chain([19]));
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.status.avoid_ranged, a.status.avoid_melee) = (100, 100);
        }
        let mut arg = fx.arg(2357, 1, pc, mob);
        arg.skill = Some(sk(2357, 1));
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Magic { n: 1, element: 0, k: 1.2 }));
        assert_eq!(tr.last(), Some(&Tr::Apply { name: "DarkMist".into(), target: mob, life: 20000 }));
        let av = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.avoid_ranged_skill, a.status.avoid_melee_skill));
        assert_eq!(av(&fx), Ok((-25, -25)));
        fx.t.advance(20_001).await;
        assert_eq!(av(&fx), Ok((0, 0)));
    }
}
