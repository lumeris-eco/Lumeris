//! Joker skill 2560: a timed HP/MP/SP and attack bonus ("Joker1").
//! Registered ids: 2560.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 11] = [
    ("Joker1_HP", |s| &mut s.hp_skill),
    ("Joker1_MP", |s| &mut s.mp_skill),
    ("Joker1_SP", |s| &mut s.sp_skill),
    ("Joker1_MAX_ATK1", |s| &mut s.max_atk1_skill),
    ("Joker1_MAX_ATK2", |s| &mut s.max_atk2_skill),
    ("Joker1_MAX_ATK3", |s| &mut s.max_atk3_skill),
    ("Joker1_MIN_ATK1", |s| &mut s.min_atk1_skill),
    ("Joker1_MIN_ATK2", |s| &mut s.min_atk2_skill),
    ("Joker1_MIN_ATK3", |s| &mut s.min_atk3_skill),
    ("Joker1_MAX_MATK", |s| &mut s.max_matk_skill),
    ("Joker1_MIN_MATK", |s| &mut s.min_matk_skill),
];

const FLAGS: [BuffFlag; 7] = [
    BuffFlag::MaxHPUp,
    BuffFlag::MaxSPUp,
    BuffFlag::MaxMPUp,
    BuffFlag::MaxAtkUp,
    BuffFlag::MinAtkUp,
    BuffFlag::MinMagicAtkUp,
    BuffFlag::MaxMagicAtkUp,
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "Joker1" buff on the caster for `60000 * lv` ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 60000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "Joker1", life, life, beh));
}

fn set_flags(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        for f in FLAGS {
            x.buff.set(f, on);
        }
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Adds 20 % per level of max HP/MP/SP and 50 % per level of the base attack and magic attack, stores every value on
/// the addition and raises the matching buff flags.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(x) = w.resolve(a).map(|m| &m.actor) else { return };
    let st = &x.status;
    let hp = cast_i32_f32(x.max_hp as f32 * 0.2f32 * lv);
    let mp = cast_i32_f32(x.max_mp as f32 * 0.2f32 * lv);
    let sp = cast_i32_f32(x.max_sp as f32 * 0.2f32 * lv);
    let max_atk = cast_i32_f32(f32::from(st.max_atk_bs) * (0.5f32 * lv));
    let min_atk = cast_i32_f32(f32::from(st.min_atk_bs) * (0.5f32 * lv));
    let max_matk = cast_i32_f32(f32::from(st.max_matk_bs) * 0.5f32 * lv);
    let min_matk = cast_i32_f32(f32::from(st.min_matk_bs) * 0.5f32 * lv);
    let v = [hp, mp, sp, max_atk, max_atk, max_atk, min_atk, min_atk, min_atk, max_matk, min_matk];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
    set_flags(w, a, true);
}

/// Reverts all 11 stored values through the `Joker1_*` keys (HP/MP/SP included, so nothing is gained for good) and
/// clears the flags.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
    set_flags(w, a, false);
}

/// Shared helpers of the `group05` per-skill tests.
#[cfg(test)]
pub(crate) mod tu {
    use lumeris_map_core::events::SkillArg;
    use lumeris_skill::registry::SkillEntry;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;

    /// One PC→mob physical attack on the fixture, in engine draw order: hit/avoid/crit/guard rolls Hit, atk 0..0,
    /// weapon wear `rnd(0,6000)` = 6000 (no wear).
    pub const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];

    /// `PC_POS` as a cast cell (`arg.x`/`arg.y`, 8-bit units of the 256x256 fixture map).
    pub const PC_CELL: (u8, u8) = (228, 27);

    pub fn entry(id: u32) -> &'static SkillEntry {
        crate::group05::reg::ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// The cast arg with a skill of level `lv` (the fixture data has no skill table).
    pub fn arg(fx: &SkillFixture, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        let mut a = fx.arg(id, lv, s, d);
        a.skill = Some(lumeris_db::skill::Skill { level: lv, ..a.skill.unwrap_or_default() });
        a
    }

    /// Order of a player cast: `try_cast`, then `proc` when it did not fail. Returns the code and the arg.
    pub fn cast(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> (i32, SkillArg) {
        let mut a = arg(fx, id, lv, s, d);
        let e = entry(id);
        let r = fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut a);
            if r >= 0 {
                (e.proc)(w, s, d, &mut a, lv);
            }
            r
        });
        (r, a)
    }

    /// `proc` only (pet, mob and follow-up casts: `try_cast` does not run).
    pub fn proc(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        let mut a = arg(fx, id, lv, s, d);
        let e = entry(id);
        fx.t.step(|w| (e.proc)(w, s, d, &mut a, lv));
        a
    }

    pub fn apply(name: &str, target: ActorKey, life: i32) -> Tr {
        Tr::Apply { name: name.into(), target, life }
    }

    /// `physical_attack_1` (one target).
    pub fn phys(k: f32) -> Tr {
        Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: k, def_type: 0, overload: 1 }
    }

    /// `physical_attack_2` over `n` targets.
    pub fn physl(n: usize, k: f32) -> Tr {
        Tr::Phys { n, element: Element::Neutral as u8, atk_bonus: k, def_type: 0, overload: 2 }
    }

    /// The placed skill actors (traps, ground placements) in id order.
    pub fn placed(fx: &SkillFixture) -> Vec<ActorKey> {
        let mut v: Vec<_> =
            fx.t.w.actors.values().filter(|a| matches!(a.actor, lumeris_db::actor::Actor::Skill(_))).map(|a| a.rt.key).collect();
        v.sort_by_key(|k| k.id.0);
        v
    }

    pub fn status(fx: &SkillFixture, k: ActorKey) -> lumeris_db::status::Status {
        (*fx.t.w.actor(k).expect("actor").status).clone()
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::tu::*;
    use super::*;

    /// lv 2 on the PC (max HP 1000, atk_bs 0): Joker1 for 120000 ms, hp_skill +400, flags up; no draw.
    #[tokio::test(start_paused = true)]
    async fn joker_none_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, _) = cast(&mut fx, 2560, pc, mob, 2);
        assert_eq!(r, 0);
        assert_eq!(fx.trace(), [apply("Joker1", pc, 120000)]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(status(&fx, pc).hp_skill, 400);
        assert!(fx.t.w.actor(pc).expect("pc").buff.test(BuffFlag::MaxAtkUp));
        fx.check_clean("2560 lv2");
    }

    /// The end handler reverts every stat and clears every flag.
    #[tokio::test(start_paused = true)]
    async fn joker_none_end_reverts_everything() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let before = status(&fx, pc).hp_skill;
        cast(&mut fx, 2560, pc, pc, 1);
        fx.t.advance(60_001).await;
        assert!(!additions::has(&fx.t.w, pc, "Joker1"));
        assert_eq!(status(&fx, pc).hp_skill, before);
        let b = &fx.t.w.actor(pc).expect("pc").buff;
        assert!(FLAGS.iter().all(|&f| !b.test(f)));
    }
}
