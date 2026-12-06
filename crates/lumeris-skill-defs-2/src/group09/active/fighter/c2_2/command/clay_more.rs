//! Command skill 2284: a mine that arms a short fuse on the caster and then explodes around them.
//! Registered ids: 2284.

use std::any::Any;

use lumeris_map_core::combat::additions::{self, AdditionCore, Behavior, concrete::default_buff};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::trap::{self, PosType, TrapDef};
use lumeris_skill::kit::{area, ground};
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

fn def(lv: u8) -> TrapDef {
    // one-time trap, range 300, on the caster, lifetime 20000 + 1000*lv ms
    TrapDef { one_times: true, range: 300, pos: PosType::SActor, lifetime: 20000 + 1000 * i32::from(lv), proc_skill }
}

/// `trap::try_cast`: takes trap item 10021900 if held; always 0.
// intentional: the claymore item 10022308 (and its -12 refusal) is never checked.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    trap::try_cast(w, s)
}

/// Places the mine on the caster for `20000+1000*lv` ms. RNG: none until a trigger.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    trap::proc(w, s, arg, lv, &def(lv));
}

/// Arms the "ClayMore" fuse buff (1500 ms, `ClayMoreBuff`) on the caster with a clone of the trap's arg.
// The buff is stored on and removed from the caster, so it leaves no stale entry and a later trigger explodes only
// once.
fn proc_skill(w: &mut World, s: ActorKey, _m: ActorKey, _trap: ActorKey, arg: &mut SkillArg, _lv: u8, _f: f32) {
    let mut b = default_buff(arg.skill.clone(), "ClayMore", 1500);
    b.beh.push(Box::new(ClayMoreBuff { s, arg: arg.partial_clone() }));
    additions::apply(w, s, b);
}

/// The fuse: explodes when the buff ends.
struct ClayMoreBuff {
    s: ActorKey,
    arg: SkillArg,
}

impl Behavior for ClayMoreBuff {
    /// One physical attack over the valid targets within 350 of the caster, weapon element, `2.5+0.5*lv`, then the
    /// SKILL broadcast. RNG: [`physical_attack_2` draws].
    // intentional: the explosion is centred on the caster, not the trap, and the trap damage bonus is not applied.
    fn end(&mut self, w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
        let lv = f32::from(c.skill.as_ref().map_or(0, |k| k.level));
        let factor = 2.5f32 + 0.5f32 * lv;
        let list = area::targets(w, self.s, self.s, 350, false);
        let element = weapon_element(w, self.s);
        physical_attack_2(w, self.s, &list, &mut self.arg, element, factor);
        // the trap actor is gone by now; the caster carries the SKILL broadcast
        ground::send_skill(w, self.s, &self.arg, false);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// Without the claymore item 10022308 the cast still succeeds.
    #[test]
    fn clay_more_try_cast_needs_no_item() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let mut arg = fx.arg(2284, 1, pc, pc);
        assert_eq!(fx.t.step(|w| try_cast(w, pc, Some(pc), &mut arg)), 0);
    }

    /// A trigger arms a 1500 ms fuse on the caster; it explodes once (physical attack at factor 3.0 over the mob) and
    /// leaves no entry.
    #[tokio::test(start_paused = true)]
    async fn clay_more_lv1_explodes_once_no_stale_entry() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2284, 1, pc, pc);
        arg.skill = Some(sk(2284, 1));
        let trap = fx.t.step(|w| trap::proc(w, pc, &arg, 1, &def(1)));
        let Some(trap) = trap else { panic!("trap placed") };
        fx.t.step(|w| trap::on_actor_move(w, trap, mob));
        assert!(fx.trace().contains(&Tr::Apply { name: "ClayMore".into(), target: pc, life: 1500 }));
        fx.t.advance(1_600).await;
        fx.rng_args();
        assert!(fx.trace().contains(&phys_tr(1, 3.0, 2)));
        assert!(!additions::has(&fx.t.w, pc, "ClayMore"));
    }
}
