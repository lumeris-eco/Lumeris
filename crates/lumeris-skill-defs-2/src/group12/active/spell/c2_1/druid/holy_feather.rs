//! Druid skill 3056: Holy Feather, a regen buff on the caster's party or match allies.
//! Registered ids: 3056.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, concrete};
use lumeris_map_core::content::enshu::{are_faction_allies, is_player_in_match};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group12::active::spell::c1_0::wizard::mag_silence::common::{buff, flags_bc};

const LIFETIME: [i32; 6] = [0, 60000, 75000, 90000, 105000, 120000];
const FLAGS: [BuffFlag; 4] = [BuffFlag::HolyFeather, BuffFlag::HPRegenUp, BuffFlag::SPRegenUp, BuffFlag::MPRegenUp];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// In a party or a match: the allied, alive, non-possessing PCs within 300 of the caster (itself included) without
/// NoRegen; solo: the caster. They become the affected list (`init`), then each gets `mp_recovery(life, 5000)`,
/// `sp_recovery(life, 5000)` and the default buff "HolyFeather" for `life` ms. RNG: none.
// a non-PC caster does nothing
// a level past the table applies nothing, after the affected list is set
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Ok(party) = w.pc(s).map(|p| p.party_id) else { return };
    let in_match = is_player_in_match(w, s);
    let list: Vec<ActorKey> = if party.is_some() || in_match {
        area::area(w, s, 300, true)
            .into_iter()
            .filter(|&a| {
                let Ok(p) = w.pc(a) else { return false };
                let ally = if in_match { are_faction_allies(w, s, a) } else { p.party_id.is_some_and(|id| Some(id) == party && id.0 != 0) };
                ally && !p.buff.test(BuffFlag::Dead) && p.possession_target == 0 && !p.buff.test(BuffFlag::NoRegen)
            })
            .collect()
    } else {
        vec![s]
    };
    arg.affected_actors = list.clone();
    arg.init();
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    for act in list {
        additions::apply(w, act, concrete::mp_recovery(arg.skill.clone(), life, 5000, false));
        additions::apply(w, act, concrete::sp_recovery(arg.skill.clone(), life, 5000, false));
        additions::apply(w, act, buff(arg, "HolyFeather", life, start, end));
    }
}

fn regen(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        let st = &mut x.status;
        st.mp_recover_skill = st.mp_recover_skill.wrapping_add(v);
        st.hp_recover_skill = st.hp_recover_skill.wrapping_add(v);
        st.sp_recover_skill = st.sp_recover_skill.wrapping_add(v);
    }
}

/// Adds 15 to the three regen values and sets the four flags.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    regen(w, a, 15);
    flags_bc(w, a, &FLAGS, true);
}

/// Subtracts 15 from the three regen values and clears the four flags.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    regen(w, a, -15);
    flags_bc(w, a, &FLAGS, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// Solo lv 1: the caster alone gets MPRecovery, SPRecovery and HolyFeather (60000); regen +15 until the end.
    #[tokio::test(start_paused = true)]
    async fn holy_feather_solo_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        assert_eq!(tc(&mut fx, 3056, 1, pc, Some(pc)), 0);
        let a = run(&mut fx, 3056, 1, pc, pc);
        assert_eq!(a.affected_actors, [pc]);
        assert_eq!(
            fx.trace(),
            [apply("MPRecovery", pc, 60000), apply("SPRecovery", pc, 60000), apply("HolyFeather", pc, 60000)]
        );
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.hp_recover_skill), Ok(15));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::HolyFeather)));
        fx.t.advance(60_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.hp_recover_skill), Ok(0));
        assert!(fx.rng_args().is_empty());
    }

    /// Level above 5: the affected list is still set, nothing is applied.
    #[test]
    fn holy_feather_level_out_of_table() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let a = run(&mut fx, 3056, 6, pc, pc);
        assert_eq!(a.affected_actors, [pc]);
        assert!(fx.trace().is_empty());
    }

    /// A mob caster does nothing.
    #[test]
    fn holy_feather_non_pc_caster_fix() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        run(&mut fx, 3056, 1, mob, mob);
        assert!(fx.trace().is_empty());
    }
}
