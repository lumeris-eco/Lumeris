//! Cure All: rolls once per party member to cure eight ailments from the target.
//! Registered ids: 3380.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::PartyId;
use lumeris_map_core::combat::additions;
use lumeris_map_core::social::party::members_online;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::at;

const CURE_RATE: [i32; 7] = [0, 40, 60, 60, 60, 60, 100];
const AILMENTS: [&str; 8] = [
    "Poison", "SlowFoot", "Stone", "Silence", "Stun", "Sleep", "Frozen", "Confuse",
];

/// In a party → 0, else -12.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.pc(s).is_ok_and(|p| p.party_id.is_some()) {
        0
    } else {
        -12
    }
}

/// Per online party member (id ≠ 0, alive, on the caster's map): `rnd(0, 100) <= CURE_RATE[lv]` → the eight
/// ailments are removed from **`d`** (their end handlers run). Random draws: one per member.
// intentional: each successful roll cures the cast target, never the members.
// A non-PC or party-less caster, or a level above 6, does nothing and draws nothing.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    let Some(rate) = at(&CURE_RATE, lv) else {
        return;
    };
    let Some((id, map)) = w.pc(s).ok().and_then(|p| Some((p.party_id?, p.map_id))) else {
        return;
    };
    let Some((members, _)) = members_online(w, id) else {
        return;
    };
    for m in members {
        if !w
            .pc(m)
            .is_ok_and(|p| id != PartyId(0) && !p.buff.test(BuffFlag::Dead) && p.map_id == map)
        {
            continue;
        }
        if w.rnd(0, 100) <= rate {
            for n in AILMENTS {
                // removes it from the additions map; its end handler runs only when it is active
                if additions::has(w, d, n) {
                    additions::remove(w, d, n);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions::{self, concrete::default_buff};

    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// lv 1 in party 7 alone, target the mob holding Poison: 40 ≤ 40 cures it; no party → -12.
    #[test]
    fn cure_all_lv1_cures_target() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_cast(&mut fx, 3380, 1, pc, mob), -12);
        party(&mut fx);
        additions::apply(&mut fx.t.w, mob, default_buff(None, "Poison", 10_000));
        fx.trace();
        fx.script([40]);
        assert_eq!(cast(&mut fx, 3380, 1, pc, mob), 0);
        assert!(!has(&fx, mob, "Poison"));
        assert_eq!(
            fx.trace(),
            [Tr::Remove {
                name: "Poison".into()
            }]
        );
        assert_eq!(fx.rng_args(), [(0, 100)]);
    }

    /// 41 > 40: nothing cured.
    #[test]
    fn cure_all_miss() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        party(&mut fx);
        additions::apply(&mut fx.t.w, mob, default_buff(None, "Poison", 10_000));
        fx.script([41]);
        cast(&mut fx, 3380, 1, pc, mob);
        assert!(has(&fx, mob, "Poison"));
    }
}
