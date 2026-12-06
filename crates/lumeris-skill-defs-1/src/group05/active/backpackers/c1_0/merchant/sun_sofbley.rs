//! Merchant skill 2180: neutral magic damage scaled by the caster's HP and the party's HP/MP/SP.
//! Registered ids: 2180.

use lumeris_map_core::combat::numcast::{cast_i32_f32, cast_i32_f64, cast_i32_u32};
use lumeris_map_core::combat::damage::{DefType, magic_attack_12};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

const FACTORS: [f32; 6] = [0.0, 0.166, 0.2, 0.25, 0.33, 0.5];

/// The PCs within 300 of the caster that are in the caster's party.
// a caster without a party matches nobody
fn party_members(w: &World, s: ActorKey) -> Vec<ActorKey> {
    let Some(party) = w.pc(s).ok().and_then(|p| p.party_id) else { return Vec::new() };
    area::area(w, s, 300, false).into_iter().filter(|&m| w.pc(m).is_ok_and(|p| p.party_id == Some(party))).collect()
}

/// 0 when a party member is within 300 of the caster, else -12.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if party_members(w, s).is_empty() { -12 } else { 0 }
}

/// `bonus = floor(hp / 15) + floor(mp / 5) + floor(sp / 5)` (as i32) over the party members' summed HP/MP/SP;
/// `dmg = s.hp * FACTORS[lv] + bonus` (as i32); targets are `d` plus the valid attack targets within 150 of `d`;
/// `magic_attack_12(s, list, Def, Neutral, dmg, 0, set_atk)`. RNG: [`magic_attack_12` draws].
// intentional: above 10 targets the damage path drops the `set_atk` flag
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a non-PC caster or a level above 5 does nothing
    let (Ok(_), Some(&f)) = (w.pc(s), FACTORS.get(usize::from(lv))) else { return };
    let (mut hp, mut mp, mut sp) = (0i32, 0i32, 0i32);
    for m in party_members(w, s) {
        if let Some(a) = w.resolve(m) {
            hp = hp.wrapping_add(cast_i32_u32(a.actor.hp));
            mp = mp.wrapping_add(cast_i32_u32(a.actor.mp));
            sp = sp.wrapping_add(cast_i32_u32(a.actor.sp));
        }
    }
    let floor = |v: i32, by: f32| f64::from((v as f32 / by).floor());
    let bonus = cast_i32_f64(floor(hp, 15.0) + floor(mp, 5.0) + floor(sp, 5.0));
    let s_hp = w.resolve(s).map_or(0, |a| a.actor.hp);
    let dmg = cast_i32_f32(s_hp as f32 * f + bonus as f32);
    let mut list = vec![d];
    for act in area::area(w, d, 150, false) {
        if check_valid_attack_target(w, s, act) {
            list.push(act);
        }
    }
    magic_attack_12(w, s, &list, arg, DefType::Def, Element::Neutral, dmg as f32, 0, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::ids::PartyId;
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    fn with_member(fx: &mut SkillFixture, member_hp: u32) {
        let (_, m) = fx.t.add_pc(FIXTURE_MAP, 10050, 10150);
        for (k, hp) in [(fx.pc, 1000), (m, member_hp)] {
            if let Ok(p) = fx.t.w.pc_mut(k) {
                p.party_id = Some(PartyId(1));
            }
            if let Ok(a) = fx.t.w.actor_mut(k) {
                (a.hp, a.invisible) = (hp, false);
            }
        }
    }

    /// lv 1, caster HP 1000, one member with HP 150: bonus 10, dmg `1000 * 0.166 + 10` as i32 = 176; targets [mob].
    #[test]
    fn sun_sofbley_lv1_trace() {
        let mut fx = SkillFixture::new();
        with_member(&mut fx, 150);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2180, pc, mob, 1).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace().first(), Some(&Tr::Magic { n: 1, element: Element::Neutral as u8, k: 176.0 }));
        fx.check_clean("2180 lv1");
    }

    /// No party member around: -12.
    #[test]
    fn sun_sofbley_try_cast_needs_party() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2180, pc, mob, 1).0, -12);
    }

    /// A caster without a party next to a partied PC gets -12.
    #[test]
    fn sun_sofbley_partyless_caster_fails() {
        let mut fx = SkillFixture::new();
        with_member(&mut fx, 150);
        let pc = fx.pc;
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.party_id = None;
        }
        let mob = fx.mob;
        assert_eq!(cast(&mut fx, 2180, pc, mob, 1).0, -12);
    }
}
