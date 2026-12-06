//! Soul of Fire: a buff that raises minimum and maximum ATK.
//! Registered ids: 2302.
//!
//! Also the helpers shared by the `group14` skills (buff-change broadcast, flags, i16 stat adds, placements,
//! skill-list checks).

use lumeris_db::actor::ActorPc;
use lumeris_map_core::combat::additions::{self, AdditionCore, Buff, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{default_buff, ground, var_stat};
use lumeris_skill::kit::common::{lv_index, pos};
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use lumeris_db::buff::BuffFlag;
pub(crate) use lumeris_skill::kit::common::{bc_to as bc, set_flag as flag};

/// `table[level]`; `None` for a level past the table.
pub(crate) fn at<T: Copy>(table: &[T], lv: impl Into<usize>) -> Option<T> {
    table.get(lv.into()).copied()
}

/// A default buff of the cast skill named `name`, lasting `life` ms, with the given handlers.
pub(crate) fn buff(arg: &SkillArg, name: &str, life: i32, beh: FnBehavior) -> Buff {
    default_buff(arg.skill.clone(), name, life, life, beh)
}

/// Places a skill actor of `caster` at `(x, y)` with `HandlerKind::Null`, registered and shown (not stackable). A
/// missing skill becomes the default record.
pub(crate) fn place(
    w: &mut World,
    skill: Option<lumeris_db::skill::Skill>,
    caster: ActorKey,
    at: (u32, i16, i16),
) -> Option<ActorKey> {
    ground::place(
        w,
        skill.unwrap_or_default(),
        caster,
        at.0,
        at.1,
        at.2,
        HandlerKind::Null,
        0,
    )
}

/// `check_actor_skill_in_range(x, y, r)` on `s`'s map; a caster out of the world counts as blocked.
pub(crate) fn occupied(w: &World, s: ActorKey, x: i16, y: i16, r: i16) -> bool {
    pos(w, s).is_none_or(|(m, ..)| {
        lumeris_map_core::world::spatial::check_actor_skill_in_range(w, m, x, y, r)
    })
}

/// Whether the PC knows skill `id` in `list` or among its dual-job skills; returns the higher of the two levels
/// (`lvmax`).
pub(crate) fn has_skill(
    pc: &ActorPc,
    id: u32,
    list: lumeris_map_core::combat::skill_util::SkillList,
) -> Option<u8> {
    use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
    let main = match list {
        SkillList::Skills2_1 => &pc.skills2_1,
        SkillList::Skills2_2 => &pc.skills2_2,
        SkillList::Skills3 => &pc.skills3,
        SkillList::Skills2 => &pc.skills2,
        SkillList::SkillsReserve => &pc.skills_reserve,
        SkillList::Skills => &pc.skills,
    };
    (main.contains_key(&id) || pc.dual_job_skills.iter().any(|s| s.id() == id))
        .then(|| lvmax(pc, id, &[list]))
}

const MIN: [i32; 4] = [0, 20, 30, 40];
const MAX: [i32; 4] = [0, 10, 20, 30];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Gives `d` the "SoulOfFire" buff for 60000 * lv ms. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        ..Default::default()
    };
    additions::apply(w, d, buff(arg, "SoulOfFire", 60000 * i32::from(lv), beh));
}

/// Adds the max/min ATK bonus of the level; levels outside 1..3 add 0.
// intentional: `min_atk3_skill` is assigned, not added (the client shows this ATK)
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (min, max) = (at(&MIN, lv_index(c)).unwrap_or(0), at(&MAX, lv_index(c)).unwrap_or(0));
    for (k, f) in [
        (
            "SoulOfFire_max_atk1",
            (|s| &mut s.max_atk1_skill) as var_stat::Field,
        ),
        ("SoulOfFire_max_atk2", |s| &mut s.max_atk2_skill),
        ("SoulOfFire_max_atk3", |s| &mut s.max_atk3_skill),
    ] {
        c.set_var(k, max);
        add(w, a, f, max);
    }
    c.set_var("SoulOfFire_min_atk1", min);
    add(w, a, |s| &mut s.min_atk1_skill, min);
    c.set_var("SoulOfFire_min_atk2", min);
    add(w, a, |s| &mut s.min_atk2_skill, min);
    c.set_var("SoulOfFire_min_atk3", min);
    if let Ok(x) = w.actor_mut(a) {
        x.status.min_atk3_skill = cast_i16(min);
    }
    flag(w, a, BuffFlag::MinAtkUp, true);
    flag(w, a, BuffFlag::MaxAtkUp, true);
    bc(w, a, true);
}

/// Removes the bonuses and both flags, then the buff-change broadcast.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(
        w,
        a,
        c,
        &[
            ("SoulOfFire_max_atk1", |s| &mut s.max_atk1_skill),
            ("SoulOfFire_max_atk2", |s| &mut s.max_atk2_skill),
            ("SoulOfFire_max_atk3", |s| &mut s.max_atk3_skill),
            ("SoulOfFire_min_atk1", |s| &mut s.min_atk1_skill),
            ("SoulOfFire_min_atk2", |s| &mut s.min_atk2_skill),
            ("SoulOfFire_min_atk3", |s| &mut s.min_atk3_skill),
        ],
    );
    flag(w, a, BuffFlag::MinAtkUp, false);
    flag(w, a, BuffFlag::MaxAtkUp, false);
    bc(w, a, true);
}

/// Test helpers of the `group14` skills.
#[cfg(test)]
pub(crate) mod t {
    pub use lumeris_skill::prelude::*;
    pub use lumeris_skill::registry::SkillEntry;
    #[allow(unused_imports)]
    pub use lumeris_skill::testkit::{MOB_POS, PC_POS, SkillFixture};

    pub use crate::group14::reg::ROWS;

    /// `PC_POS` as a cast cell (`args.x/y`, 8-bit units of the 256x256 fixture map).
    pub const PC_CELL: (u8, u8) = (228, 27);
    /// `MOB_POS` as a cast cell.
    pub const MOB_CELL: (u8, u8) = (229, 27);

    pub fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// A learned skill record `id` at `lv` (the fixture data has no skill rows).
    pub fn sk(id: u32, lv: u8) -> lumeris_db::skill::Skill {
        let data = lumeris_db::skill::SkillData {
            id,
            ..Default::default()
        };
        lumeris_db::skill::Skill {
            data: std::sync::Arc::new(data),
            level: lv,
            ..Default::default()
        }
    }

    pub fn arg(fx: &SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let mut a = fx.arg(id, lv, s, d);
        a.skill = Some(sk(id, lv));
        a
    }

    /// A player cast: `try_cast`, then `proc` when it returned 0. Returns the `try_cast` code.
    pub fn cast(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> i32 {
        cast_arg(fx, id, lv, s, d, arg(fx, id, lv, s, d))
    }

    pub fn cast_arg(
        fx: &mut SkillFixture,
        id: u32,
        lv: u8,
        s: ActorKey,
        d: ActorKey,
        mut a: SkillArg,
    ) -> i32 {
        let e = entry(id);
        fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut a);
            if r == 0 {
                (e.proc)(w, s, d, &mut a, lv);
            }
            r
        })
    }

    /// `try_cast` alone.
    pub fn try_cast(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> i32 {
        let mut a = arg(fx, id, lv, s, d);
        let e = entry(id);
        fx.t.step(|w| (e.try_cast)(w, s, Some(d), &mut a))
    }

    /// `proc` alone (mob and follow-up casts); returns the arg.
    pub fn run(fx: &mut SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let mut a = arg(fx, id, lv, s, d);
        let e = entry(id);
        fx.t.step(|w| (e.proc)(w, s, d, &mut a, lv));
        a
    }

    pub fn apply(name: &str, target: ActorKey, life: i32) -> Tr {
        Tr::Apply {
            name: name.into(),
            target,
            life,
        }
    }

    pub fn magic(n: usize, element: Element, k: f32) -> Tr {
        Tr::Magic {
            n,
            element: element as u8,
            k,
        }
    }

    /// One PC→mob magic attack target: atk, then the caster's weapon-wear roll 6000.
    pub fn mag1() -> Vec<i32> {
        vec![0, 6000]
    }

    /// One PC→mob physical attack target: hit/avoid/crit/guard rolls give a hit, atk 0..0, weapon-wear roll 6000.
    pub fn phys1() -> Vec<i32> {
        vec![6, 10, 40, 17, 0, 6000]
    }

    /// The placed skill actors in id order.
    pub fn placed(fx: &SkillFixture) -> Vec<ActorKey> {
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

    pub fn status(fx: &SkillFixture, k: ActorKey) -> lumeris_db::status::Status {
        (*fx.t.w.actor(k).expect("actor").status).clone()
    }

    pub fn has(fx: &SkillFixture, k: ActorKey, name: &str) -> bool {
        lumeris_map_core::combat::additions::has(&fx.t.w, k, name)
    }

    pub fn buff_on(fx: &SkillFixture, k: ActorKey, f: lumeris_db::buff::BuffFlag) -> bool {
        fx.t.w.actor(k).is_ok_and(|a| a.buff.test(f))
    }

    /// Puts the fixture PC into party 7 alone (slot 0).
    pub fn party(fx: &mut SkillFixture) {
        use lumeris_db::ids::PartyId;
        let pc = fx.pc;
        let char_id = fx.t.w.pc(pc).map(|p| p.char_id).expect("pc");
        let mut p = lumeris_db::social::party::Party {
            id: PartyId(7),
            ..Default::default()
        };
        p.members.insert(
            0,
            lumeris_db::social::MemberRef {
                char_id,
                ..Default::default()
            },
        );
        fx.t.w.social.parties.insert(PartyId(7), p);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.party_id = Some(PartyId(7));
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    use super::t::*;

    fn atk(fx: &SkillFixture, k: ActorKey) -> [i16; 6] {
        let s = status(fx, k);
        [
            s.max_atk1_skill,
            s.max_atk2_skill,
            s.max_atk3_skill,
            s.min_atk1_skill,
            s.min_atk2_skill,
            s.min_atk3_skill,
        ]
    }

    /// lv 2 on the mob: 120 s, max +20, min +30; flags and BC; reverted at the end; no draw.
    #[tokio::test(start_paused = true)]
    async fn soul_of_fire_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2302, 2, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("SoulOfFire", mob, 120_000)]);
        assert_eq!(atk(&fx, mob), [20, 20, 20, 30, 30, 30]);
        assert!(buff_on(&fx, mob, BuffFlag::MinAtkUp) && buff_on(&fx, mob, BuffFlag::MaxAtkUp));
        fx.t.advance(120_001).await;
        assert_eq!(atk(&fx, mob), [0; 6]);
        assert!(!buff_on(&fx, mob, BuffFlag::MaxAtkUp));
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2302 lv2");
    }

    /// intentional: `min_atk3_skill` is assigned, so it overwrites another buff's contribution and the end leaves
    /// it at old − min.
    #[tokio::test(start_paused = true)]
    async fn soul_of_fire_min_atk3_assignment_kept() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.min_atk3_skill = 7;
        }
        let pc = fx.pc;
        cast(&mut fx, 2302, 1, pc, mob);
        assert_eq!(atk(&fx, mob)[5], 20);
        fx.t.advance(60_001).await;
        assert_eq!(atk(&fx, mob)[5], 0);
    }
}
