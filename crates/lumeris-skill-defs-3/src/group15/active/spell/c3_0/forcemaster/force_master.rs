//! Force Master skill 3366: a stance buff that raises magic attack while the caster stands still.
//!
//! Also holds the helpers shared by the `group15` skills (short stat adds, learned-skill levels, the communion
//! buff, test utils).

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, Class, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::SkillList;
use lumeris_map_core::social::party::members_online;
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::{default_buff, stand_still};
use lumeris_skill::kit::common::pos;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

pub(crate) use lumeris_skill::kit::common::{bc_to as bc, set_flag as flag};

/// The level of skill `id` when the PC knows it in `list` or among its dual-job skills: `Some(max(dual lv, list lv))`.
/// `None` when the caster is not a PC or knows neither.
pub(crate) fn learned(w: &World, s: ActorKey, id: u32, list: SkillList) -> Option<u8> {
    let pc = w.pc(s).ok()?;
    let dict = match list {
        SkillList::Skills => &pc.skills,
        SkillList::Skills2 => &pc.skills2,
        SkillList::Skills2_1 => &pc.skills2_1,
        SkillList::Skills2_2 => &pc.skills2_2,
        SkillList::Skills3 => &pc.skills3,
        SkillList::SkillsReserve => &pc.skills_reserve,
    };
    let dual = pc.dual_job_skills.iter().find(|x| x.id() == id).map(|x| x.level);
    let main = dict.get(&id).map(|x| x.level);
    if dual.is_none() && main.is_none() {
        return None;
    }
    Some(dual.unwrap_or(0).max(main.unwrap_or(0)))
}

/// When `d` is the caster itself, shows `effect` on the caster to everyone who sees it.
pub(crate) fn self_effect(w: &mut World, s: ActorKey, d: ActorKey, effect: u32) {
    if s.id == d.id {
        send_effect(w, s, effect);
    }
}

/// The communion buff: `default_buff(name, 600000)` on every online party member that passes `party_ok` (its party
/// id against the caster's), is alive and on the caster's map, in party order. No distance check.
// a non-PC caster (or one without a party) applies nothing
pub(crate) fn communion_proc(
    w: &mut World,
    s: ActorKey,
    arg: &SkillArg,
    name: &str,
    party_ok: fn(u32, u32) -> bool,
    beh: FnBehavior,
) {
    let Some((party, map_id)) = w.pc(s).ok().and_then(|p| Some((p.party_id?, p.map_id))) else { return };
    let Some((members, _)) = members_online(w, party) else { return };
    for m in members {
        let ok = w.pc(m).is_ok_and(|p| {
            p.online
                && p.party_id.is_some_and(|id| party_ok(id.0, party.0))
                && !p.buff.test(BuffFlag::Dead)
                && p.map_id == map_id
        });
        if ok {
            additions::apply(w, m, default_buff(arg.skill.clone(), name, 600_000, 600_000, beh));
        }
    }
}

/// -12 under Sacrifice.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Sacrifice") { -12 } else { 0 }
}

/// Applies the `ForceMasterBuff` on the caster for (30 + 30 * lv) * 1000 ms with a 1000 ms period, the variable
/// `MdefDown = 50 + 10 * lv` (nothing reads it) and the move check as its update. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lv = i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
    let mut b = default_buff(arg.skill.clone(), "ForceMaster", (30 + lv * 30) * 1000, 1000, beh);
    b.class = Class::Custom("ForceMasterBuff");
    b.core.set_var("MdefDown", 50 + lv * 10);
    additions::apply(w, s, b);
}

/// A move ends the buff, then the flag is cleared again and the buff change goes to the others.
// intentional: the buff change is sent twice (by `end`, then here); the client sees both
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if stand_still::moved(w, a, c, "Save_X", "Save_Y") {
        stand_still::end_self(w, a, c, end);
        flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
        bc(w, a, false);
    }
}

/// Saves X/Y; min/max_matk_skill += `(bs * 1.5) as i32` (f32); `force_master_lv = lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    stand_still::save_pos(w, a, c, "Save_X", "Save_Y");
    let Some((min_bs, max_bs)) = w.resolve(a).map(|x| (x.actor.status.min_matk_bs, x.actor.status.max_matk_bs)) else {
        return;
    };
    let min = cast_i32_f32(f32::from(min_bs) * 1.5);
    let max = cast_i32_f32(f32::from(max_bs) * 1.5);
    c.set_var("ForceMaster_min_matk", min);
    c.set_var("ForceMaster_max_matk", max);
    add(w, a, |s| &mut s.min_matk_skill, min);
    add(w, a, |s| &mut s.max_matk_skill, max);
    let level = c.skill.as_ref().map_or(0, |s| s.level);
    if let Ok(x) = w.actor_mut(a) {
        x.status.force_master_lv = level;
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, true);
    bc(w, a, true);
}

/// Takes the matk bonus back, clears `force_master_lv` and the flag, and broadcasts the buff change.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, |s| &mut s.min_matk_skill, c.var("ForceMaster_min_matk").wrapping_neg());
    add(w, a, |s| &mut s.max_matk_skill, c.var("ForceMaster_max_matk").wrapping_neg());
    if let Ok(x) = w.actor_mut(a) {
        x.status.force_master_lv = 0;
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
    bc(w, a, true);
}

/// `check_actor_skill_in_range(x, y, r)` on the map of `a`.
pub(crate) fn skill_in_range(w: &World, a: ActorKey, x: i16, y: i16, r: i16) -> bool {
    pos(w, a).is_some_and(|(m, _, _)| lumeris_map_core::world::spatial::check_actor_skill_in_range(w, m, x, y, r))
}

/// Places a skill actor for `arg.skill` owned by `s` at `(x, y)` on `map_id` with `HandlerKind::Null`, registered
/// and shown (not stackable, the skill-actor default). `None` without a skill or when registering fails.
pub(crate) fn place(w: &mut World, s: ActorKey, arg: &SkillArg, map_id: u32, x: i16, y: i16) -> Option<ActorKey> {
    let skill = arg.skill.clone()?;
    lumeris_skill::kit::ground::place(w, skill, s, map_id, x, y, lumeris_map_core::world::HandlerKind::Null, 0)
}

#[cfg(test)]
pub(crate) mod testutil {
    use lumeris_db::ids::{ActorKey, PartyId};
    use lumeris_db::mob::MobType;
    use lumeris_db::social::MemberRef;
    use lumeris_db::social::party::Party;
    use lumeris_map_core::combat::additions::{self, concrete::KnowledgeBeh, concrete::SomeTypeBeh};
    use lumeris_map_core::events::SkillArg;
    use lumeris_map_core::testkit::trace::Tr;
    use lumeris_skill::registry::SkillEntry;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group15::reg::ROWS;

    /// The draws of one PC→mob magic attack on the fixture: matk `rnd(0, 0)`, weapon wear `rnd(0, 6000)`.
    pub(crate) const MAG: [i32; 2] = [0, 6000];
    /// The draws of one PC→mob physical attack on the fixture: hit/avoid/crit/guard rolls, atk, weapon wear.
    pub(crate) const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];

    /// The placed skill actors, by id.
    pub(crate) fn placed(fx: &SkillFixture) -> Vec<ActorKey> {
        let mut v: Vec<_> =
            fx.t.w
                .actors
                .values()
                .filter(|a| matches!(a.actor, lumeris_db::actor::Actor::Skill(_)))
                .map(|a| a.rt.key)
                .collect();
        v.sort_by_key(|k| k.id.0);
        v
    }

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// The fixture data has no skill rows: a cast arg whose skill carries `lv` (handlers read `skill.level`).
    pub(crate) fn with_level(fx: &SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let mut arg = fx.arg(id, lv, s, d);
        let mut sk = arg.skill.unwrap_or_default();
        sk.level = lv;
        let mut data = (*sk.data).clone();
        data.id = id;
        sk.data = std::sync::Arc::new(data);
        arg.skill = Some(sk);
        arg
    }

    /// `try_cast`, then `proc` when it returned 0, with a [`with_level`] arg; returns the `try_cast` code.
    pub(crate) fn cast(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> i32 {
        let mut arg = with_level(fx, id, lv, s, d);
        cast_arg(fx, id, lv, s, d, &mut arg)
    }

    /// [`cast`] with a prepared arg.
    pub(crate) fn cast_arg(
        fx: &mut SkillFixture,
        id: u32,
        lv: u8,
        s: ActorKey,
        d: ActorKey,
        arg: &mut SkillArg,
    ) -> i32 {
        let e = entry(id);
        fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), arg);
            if r == 0 {
                (e.proc)(w, s, d, arg, lv);
            }
            r
        })
    }

    /// `try_cast` alone.
    pub(crate) fn tc(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> i32 {
        let e = entry(id);
        let mut arg = with_level(fx, id, lv, s, d);
        fx.t.step(|w| (e.try_cast)(w, s, Some(d), &mut arg))
    }

    /// `proc` alone (as after a passed `try_cast`) with a [`with_level`] arg; returns the arg.
    pub(crate) fn run(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let e = entry(id);
        let mut arg = with_level(fx, id, lv, s, d);
        fx.t.step(|w| (e.proc)(w, s, d, &mut arg, lv));
        arg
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

    /// A `knowledge` passive: applied on the caster with the given mob type list; no draw.
    pub(crate) fn check_knowledge(id: u32, name: &str, types: &[MobType]) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, id, 1, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        let got =
            additions::get(&fx.t.w, pc, name).and_then(|b| b.behavior::<KnowledgeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(got, Some(types.to_vec()));
        fx.check_clean(name);
    }

    /// A `some_type` passive at lv 4: every type at 12 on the target; lv 6 (no table entry) applies nothing.
    pub(crate) fn check_some_type(id: u32, name: &str, types: &[MobType]) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, id, 4, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        let got =
            additions::get(&fx.t.w, pc, name).and_then(|b| b.behavior::<SomeTypeBeh>()).map(|k| k.mob_types.clone());
        assert_eq!(got, Some(types.iter().map(|&t| (t, 12)).collect()));
        fx.check_clean(name);
        let mut fx = SkillFixture::new();
        run(&mut fx, id, 6, pc, pc);
        assert!(!additions::has(&fx.t.w, pc, name));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::testutil::*;
    use super::*;

    fn matk(fx: &SkillFixture) -> Option<(i16, i16, u8)> {
        fx.t.w.actor(fx.pc).ok().map(|a| (a.status.min_matk_skill, a.status.max_matk_skill, a.status.force_master_lv))
    }

    #[test]
    fn force_master_try_cast_blocked_by_sacrifice() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 3366, 1, pc, pc), 0);
        additions::apply(fx.w(), pc, default_buff(None, "Sacrifice", 10000, 10000, FnBehavior::default()));
        assert_eq!(tc(&mut fx, 3366, 1, pc, pc), -12);
    }

    /// lv 2 with matk_bs 101/203: +151/+304 (f32 1.5), `force_master_lv` 2, lifetime 90 s; no draw.
    #[test]
    fn force_master_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.min_matk_bs, a.status.max_matk_bs) = (101, 203);
        }
        assert_eq!(cast(&mut fx, 3366, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "ForceMaster".into(), target: pc, life: 90_000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, "ForceMaster", "MdefDown"), Some(70));
        // `calc_status` rewrites the bs values; the skill adds were taken at start
        assert_eq!(matk(&fx).map(|m| m.2), Some(2));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::MainSkillPowerUp3RD)));
        additions::remove(fx.w(), pc, "ForceMaster");
        assert_eq!(matk(&fx), Some((0, 0, 0)));
        fx.check_clean("3366");
    }

    /// A move ends the buff at the next 1 s tick and clears `force_master_lv`.
    #[tokio::test(start_paused = true)]
    async fn force_master_ends_on_move() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        run(&mut fx, 3366, 1, pc, pc);
        fx.t.advance(1001).await;
        assert!(additions::has(&fx.t.w, pc, "ForceMaster"));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.x += 100;
        }
        fx.t.advance(1000).await;
        assert!(!additions::has(&fx.t.w, pc, "ForceMaster"));
        assert_eq!(matk(&fx).map(|m| m.2), Some(0));
        fx.check_clean("3366 move");
    }
}
