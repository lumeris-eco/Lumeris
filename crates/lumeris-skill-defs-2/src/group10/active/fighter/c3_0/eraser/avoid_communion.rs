//! Eraser skill Avoid Communion: a party-wide avoid buff.
//! Registered ids: 3358.
//!
//! Also the helpers shared by this group's skills (BUFF_CHANGE, buff flags, 16-bit stat adds, the party-wide buff of
//! the communion skills).

use lumeris_db::actor::PlayerMode;
use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::social::party::members_online;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::{communion_try_cast, lv_index};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

pub(crate) use lumeris_skill::kit::common::{bc_to as bc, set_flag as flag};

/// The party-wide buff of the communion skills: `name` for 600000 ms on every online party member that is alive and
/// on the caster's map, in party order; `need_id` adds a nonzero party id test. No distance check.
// Only a PC caster applies anything; any other caster stops here.
pub(crate) fn communion_proc(w: &mut World, s: ActorKey, arg: &SkillArg, name: &str, need_id: bool, beh: FnBehavior) {
    let Some((party, map_id)) = w.pc(s).ok().and_then(|p| Some((p.party_id?, p.map_id))) else { return };
    let Some((members, _)) = members_online(w, party) else { return };
    for m in members {
        let ok = w.pc(m).is_ok_and(|p| {
            (!need_id || p.party_id.is_some_and(|id| id.0 != 0)) && !p.buff.test(BuffFlag::Dead) && p.map_id == map_id
        });
        if ok {
            additions::apply(w, m, default_buff(arg.skill.clone(), name, 600_000, 600_000, beh));
        }
    }
}

const EXERCISES: [i32; 7] = [0, 42, 57, 74, 90, 105, 200];

/// Requires a party (`communion_try_cast`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    communion_try_cast(w, s)
}

/// The party-wide buff "AVOIDCommunion" with the nonzero party id test. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    communion_proc(w, s, arg, "AVOIDCommunion", true, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
}

/// Adds `50+20·level` to both avoid stats (in coliseum mode the `EXERCISES` value instead), sets the flag, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = lv_index(c);
    let mut v = 50 + 20 * i32::try_from(l).unwrap_or(0);
    if w.pc(a).is_ok_and(|p| p.mode() == PlayerMode::ColiseumMode) {
        // a level outside the coliseum table adds nothing
        let Some(&x) = EXERCISES.get(l) else { return };
        v = x;
    }
    c.set_var("AVOIDCommunionAdd", v);
    add(w, a, |s| &mut s.avoid_melee_skill, v);
    add(w, a, |s| &mut s.avoid_ranged_skill, v);
    flag(w, a, BuffFlag::AvoidUp3RD, true);
    bc(w, a, true);
}

/// Removes the stored avoid change, clears the flag, BC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("AVOIDCommunionAdd").wrapping_neg();
    add(w, a, |s| &mut s.avoid_melee_skill, v);
    add(w, a, |s| &mut s.avoid_ranged_skill, v);
    flag(w, a, BuffFlag::AvoidUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::ids::PartyId;
    use lumeris_db::social::MemberRef;
    use lumeris_db::social::party::Party;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::reg::ROWS;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// One PC→mob `physical_attack` on the fixture, in draw order: hit/avoid/crit/guard roll a hit, atk 0..0, weapon
    /// wear `rnd(0,6000)` = 6000 (no wear).
    pub(crate) const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];

    /// The fixture data has no skill rows: a cast arg whose skill carries `lv` (handlers read `skill.level`).
    pub(crate) fn with_level(fx: &SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let mut arg = fx.arg(id, lv, s, d);
        arg.skill = Some(lumeris_db::skill::Skill { level: lv, ..arg.skill.unwrap_or_default() });
        arg
    }

    /// `fx.cast` with [`with_level`]: `try_cast`, then `proc` when it returned 0; returns the `try_cast` code.
    pub(crate) fn cast(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> i32 {
        let e = entry(id);
        let mut arg = with_level(fx, id, lv, s, d);
        fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut arg);
            if r == 0 {
                (e.proc)(w, s, d, &mut arg, lv);
            }
            r
        })
    }

    /// `proc` alone (as after a passed `try_cast`) with a [`with_level`] arg; returns the arg.
    pub(crate) fn run(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let e = entry(id);
        let mut arg = with_level(fx, id, lv, s, d);
        fx.t.step(|w| (e.proc)(w, s, d, &mut arg, lv));
        arg
    }

    /// A visible mob (HP 1000) on the fixture map at `(x, y)`.
    pub(crate) fn add_mob(fx: &mut SkillFixture, x: i16, y: i16) -> ActorKey {
        use lumeris_map_core::testkit::FIXTURE_MAP;
        use lumeris_map_core::world::HandlerKind;
        use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
        let mut a = lumeris_db::actor::Actor::Mob(Box::default());
        a.map_id = FIXTURE_MAP;
        a.x = x;
        a.y = y;
        a.hp = 1000;
        a.max_hp = 1000;
        let w = &mut fx.t.w;
        let k = insert_actor(w, a, HandlerKind::Mob);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        if let Ok(a) = w.actor_mut(k) {
            a.invisible = false;
        }
        k
    }

    /// Puts the fixture PC into party 7 alone (slot 0).
    pub(crate) fn party(fx: &mut SkillFixture) {
        let pc = fx.pc;
        let char_id = fx.t.w.pc(pc).map(|p| p.char_id).expect("pc");
        let mut p = Party { id: PartyId(7), ..Party::default() };
        p.members.insert(0, MemberRef { char_id, ..MemberRef::default() });
        fx.t.w.social.parties.insert(PartyId(7), p);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.party_id = Some(PartyId(7));
        }
    }

    #[test]
    fn avoid_communion_try_cast_needs_a_party() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(3358), fx.pc, fx.pc, 1), -12);
        party(&mut fx);
        assert_eq!(fx.cast(entry(3358), fx.pc, fx.pc, 1), 0);
    }

    /// lv 3 in a party of one: +110 avoid on the caster for 600 s, reverted on removal; no draw.
    #[test]
    fn avoid_communion_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        party(&mut fx);
        let mut arg = fx.arg(3358, 3, fx.pc, fx.pc);
        arg.skill = Some(lumeris_db::skill::Skill { level: 3, ..arg.skill.unwrap_or_default() });
        let pc = fx.pc;
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 3));
        assert_eq!(fx.trace(), [Tr::Apply { name: "AVOIDCommunion".into(), target: pc, life: 600_000 }]);
        let st = |fx: &SkillFixture| fx.t.w.actor(pc).map(|a| (a.status.avoid_melee_skill, a.status.avoid_ranged_skill));
        assert_eq!(st(&fx), Ok((110, 110)));
        additions::remove(&mut fx.t.w, pc, "AVOIDCommunion");
        assert_eq!(st(&fx), Ok((0, 0)));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3358");
    }

    /// Only a PC caster applies the buff: a partner caster applies nothing and does not panic.
    #[test]
    fn avoid_communion_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (p, mut arg) = (fx.partner, fx.arg(3358, 1, fx.partner, fx.partner));
        fx.t.step(|w| proc(w, p, p, &mut arg, 1));
        assert!(fx.trace().is_empty());
    }
}
