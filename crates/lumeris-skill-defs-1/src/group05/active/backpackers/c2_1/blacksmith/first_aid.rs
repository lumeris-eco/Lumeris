//! Blacksmith skill 2198: first aid, a kit-fuelled heal.
//! Registered ids: 2198.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::{count_item, take_item};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::prelude::*;

const KIT: u32 = 10048800;

/// Takes one first-aid kit → 0, none → -2.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if count_item(w, s, KIT) > 0 {
        take_item(w, s, KIT, 1);
        return 0;
    }
    -2
}

/// Heals `max_hp * (0.06+0.04*lv)` in f32, cast to u32; flags HP_HEAL|NO_DAMAGE on `d`; hpmpsp-update.
/// RNG: none.
// intentional: `NoRegen` blocks only the partial heal; a heal that reaches past `max_hp` still fills HP
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(a) = w.actor_mut(d) else { return };
    let heal = cast_u32_f32(a.max_hp as f32 * (0.06f32 + 0.04f32 * f32::from(lv)));
    if u64::from(a.hp) + u64::from(heal) <= u64::from(a.max_hp) {
        if !a.buff.test(BuffFlag::NoRegen) {
            a.hp += heal;
        }
    } else {
        a.hp = a.max_hp;
    }
    arg.affected_actors.push(d);
    arg.init();
    if let Some(f) = arg.flag.first_mut() {
        *f |= flag::HP_HEAL | flag::NO_DAMAGE;
    }
    broadcast(w, EventType::HpmpspUpdate, None, d, true);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::flag;
    use lumeris_skill::testkit::SkillFixture;

    use super::BuffFlag;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    fn hp(fx: &mut SkillFixture, k: lumeris_db::ids::ActorKey, v: u32) {
        if let Ok(a) = fx.t.w.actor_mut(k) {
            a.hp = v;
        }
    }

    /// No kit: -2.
    #[test]
    fn first_aid_try_cast_without_kit() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2198, pc, pc, 1).0, -2);
    }

    /// lv 1 at HP 500/1000: +99 (`0.06f32 + 0.04f32` is 0.099999994), flagged HP_HEAL|NO_DAMAGE; no draw.
    #[test]
    fn first_aid_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        hp(&mut fx, pc, 500);
        let arg = proc(&mut fx, 2198, pc, pc, 1);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(599));
        assert_eq!(arg.flag, [flag::HP_HEAL | flag::NO_DAMAGE]);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2198 lv1");
    }

    /// `NoRegen` blocks the partial heal, but a heal past `max_hp` still fills HP.
    #[test]
    fn first_aid_no_regen_quirk() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.buff.set(BuffFlag::NoRegen, true);
        }
        hp(&mut fx, pc, 500);
        proc(&mut fx, 2198, pc, pc, 1);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(500));
        hp(&mut fx, pc, 950);
        proc(&mut fx, 2198, pc, pc, 1);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.hp).ok(), Some(1000));
    }
}
