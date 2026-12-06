//! Elementaler skill 3159: Zen, boosts the elemental spells of the caster or its possession host.
//! Registered ids: 3159.

use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{buff, level};

const LIFETIME: [i32; 7] = [0, 15000, 25000, 35000, 45000, 45000, 60000];
/// The skills Zen boosts, in this order (3409 is listed twice on purpose).
const ZEN_OUT: [u32; 16] = [3016, 3040, 3053, 3028, 3260, 3264, 3265, 3301, 3302, 3296, 3409, 7746, 3433, 3432, 3409, 3398];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC caster puts the default buff "Zensss" for `LIFETIME[lv]` ms on the possession host (else itself); other
/// casters do nothing. RNG: none.
// a level past the table does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    let t = get_possessed_actor(w, s);
    additions::apply(w, t, buff(arg, "Zensss", life, start, end));
}

/// Sets the "Zensss" variable to `(1 + 0.2 * lv) * 10` truncated to i32 and appends the boosted ids to `zen_out_list`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Zensss", cast_i32_f32((1.0f32 + 0.2f32 * f32::from(level(c))) * 10.0));
    if let Ok(x) = w.actor_mut(a) {
        x.zen_out_list.extend(ZEN_OUT);
    }
}

/// Removes the "Zensss" variable and clears `zen_out_list`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "Zensss");
    if let Ok(x) = w.actor_mut(a) {
        x.zen_out_list.clear();
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 3: Zensss 35000 with factor 16 and the 16 ids; cleared at the end. A mob caster and lv 7 do nothing.
    #[tokio::test(start_paused = true)]
    async fn zen_lv3_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 3159, 3, pc, Some(pc)), 0);
        run(&mut fx, 3159, 3, pc, pc);
        assert_eq!(fx.trace(), [apply("Zensss", pc, 35000)]);
        assert_eq!(additions::get(&fx.t.w, pc, "Zensss").map(|b| b.core.var("Zensss")), Some(16));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.zen_out_list.clone()), Ok(ZEN_OUT.to_vec()));
        fx.t.advance(35_001).await;
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.zen_out_list.is_empty()));
        run(&mut fx, 3159, 3, mob, mob);
        run(&mut fx, 3159, 7, pc, pc);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
