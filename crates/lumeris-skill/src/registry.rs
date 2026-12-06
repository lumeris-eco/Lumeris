//! Skill registry and dispatch.
//!
//! Two tables keyed by skill id: player handlers and mob handlers. Rows come from the generated `reg.rs` tables of the
//! definition crates; lookups never iterate the maps.

use std::collections::{HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::OnceLock;

use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::skill::check_status_can_be_attacked;
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::social::chat::send_system_text;
use lumeris_map_core::world::World;

/// Cast check: 0 = ok, negative = the skill-use result code.
pub type TryCastFn = fn(&mut World, ActorKey, Option<ActorKey>, &mut SkillArg) -> i32;
/// Skill effect: caster, target, arg and skill level.
pub type ProcFn = fn(&mut World, ActorKey, ActorKey, &mut SkillArg, u8);
/// Mob pre-cast step; `arg.result != 0` aborts the cast.
pub type BeforeFn = fn(&mut World, ActorKey, Option<ActorKey>, &mut SkillArg, u8);

/// The handler table of a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dict {
    Player,
    Mob,
    /// The one shared generic partner skill handler; its row has id 0 and is registered for the
    /// `partner_skill_effect.csv` ids at install time.
    GenericPartner,
}

/// One registered skill handler row.
pub struct SkillEntry {
    pub id: u32,
    pub dict: Dict,
    pub try_cast: TryCastFn,
    pub proc: ProcFn,
    pub before_cast: Option<BeforeFn>,
    /// Handler name, shown in panic and duplicate-id messages.
    pub src: &'static str,
}

/// Number of explicit player and mob handler rows.
pub const PLAYER_ROWS: usize = 1435;
pub const MOB_ROWS: usize = 20;

pub struct Registry {
    pub player: HashMap<u32, &'static SkillEntry>,
    pub mob: HashMap<u32, &'static SkillEntry>,
    /// Ids answered by `generic`.
    pub generic_partner: HashSet<u32>,
    pub generic: Option<&'static SkillEntry>,
}

impl Registry {
    /// Adds every row. Panics on a duplicate id, on an id in both tables and on a second generic row. The rows are
    /// compiled tables, not data, so this can only fail at boot.
    pub fn build(crates: &[&'static [&'static [SkillEntry]]]) -> Self {
        let mut r = Registry { player: HashMap::new(), mob: HashMap::new(), generic_partner: HashSet::new(), generic: None };
        for e in crates.iter().flat_map(|c| c.iter()).flat_map(|b| b.iter()) {
            let (map, other) = match e.dict {
                Dict::Player => (&mut r.player, &r.mob),
                Dict::Mob => (&mut r.mob, &r.player),
                Dict::GenericPartner => {
                    assert!(r.generic.replace(e).is_none(), "second GenericPartnerSkill row ({})", e.src);
                    continue;
                }
            };
            assert!(!other.contains_key(&e.id), "skill {} in both dictionaries ({})", e.id, e.src);
            if let Some(old) = map.insert(e.id, e) {
                panic!("skill {} registered twice ({} and {})", e.id, old.src, e.src);
            }
        }
        r
    }

    /// Every partner skill-effect id without a player handler is answered by the generic partner handler.
    /// Returns the number of ids added (838 with the shipped CSV).
    pub fn add_generic_partner(&mut self, ids: impl IntoIterator<Item = u32>) -> usize {
        if self.generic.is_none() {
            return 0;
        }
        let before = self.generic_partner.len();
        for id in ids {
            if !self.player.contains_key(&id) {
                self.generic_partner.insert(id);
            }
        }
        self.generic_partner.len() - before
    }

    /// Player handler for `id`, without the generic fallback.
    pub fn player(&self, id: u32) -> Option<&'static SkillEntry> {
        self.player.get(&id).copied()
    }

    /// Mob handler for `id`.
    pub fn mob(&self, id: u32) -> Option<&'static SkillEntry> {
        self.mob.get(&id).copied()
    }

    /// Player lookup as used for casting: the explicit row, else the generic partner handler.
    pub fn player_or_generic(&self, id: u32) -> Option<&'static SkillEntry> {
        self.player(id).or_else(|| self.generic.filter(|_| self.generic_partner.contains(&id)))
    }
}

static REG: OnceLock<Registry> = OnceLock::new();

/// Stores the registry once; a later call keeps the first (several installs in one test binary are harmless).
pub fn set(reg: Registry) -> &'static Registry {
    REG.get_or_init(|| reg)
}

/// The installed registry; `None` before `install` (every lookup then answers "no handler").
pub fn registry() -> Option<&'static Registry> {
    REG.get()
}

/// `try_cast` of a mob-table row: cast checks only read the player table, so dispatch never reaches this.
pub fn no_try_cast(_: &mut World, _: ActorKey, _: Option<ActorKey>, _: &mut SkillArg) -> i32 {
    0
}

/// Runs one handler call; a panic logs the skill id and aborts the rest of that call, so one broken skill cannot take
/// the map down. Test builds re-raise so a strict-RNG or assert failure inside a skill fails the test.
fn guarded<R>(id: u32, e: &SkillEntry, f: impl FnOnce() -> R) -> Option<R> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => Some(r),
        Err(p) => {
            tracing::error!("skill {id} ({}) panicked", e.src);
            if cfg!(any(test, feature = "testkit")) {
                std::panic::resume_unwind(p);
            }
            None
        }
    }
}

/// Hook `skill.try_cast`: no handler → 0.
pub fn try_cast(w: &mut World, id: u32, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let Some(e) = registry().and_then(|r| r.player_or_generic(id)) else { return 0 };
    try_cast_entry(w, id, e, s, d, arg)
}

/// A caster in a type-2 blocking state skips the handler's check, gets the "Cannot act state." text and is refused
/// with -7. `s` is always a PC here.
fn try_cast_entry(w: &mut World, id: u32, e: &SkillEntry, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    if !check_status_can_be_attacked(w, s, 2) {
        if let Some(sid) = w.session_of(s) {
            send_system_text(w, sid, "Cannot act state.");
        }
        // security: a stunned, silenced or skill-forbidden caster must not cast; refuse with -7 "Cannot use skills in
        // current state".
        return -7;
    }
    guarded(id, e, || (e.try_cast)(w, s, d, arg)).unwrap_or(0)
}

/// Hook `skill.proc_skill`: player table (including the generic partner handler), else mob table, else nothing.
/// Casting resolves the target first, so a call without one is skipped.
pub fn proc_skill(w: &mut World, id: u32, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg, lv: u8) {
    let Some(reg) = registry() else { return };
    let Some(e) = reg.player_or_generic(id).or_else(|| reg.mob(id)) else { return };
    let Some(d) = d else {
        tracing::debug!("skill {id}: Proc without a target skipped");
        return;
    };
    guarded(id, e, || (e.proc)(w, s, d, arg, lv));
}

/// Hook `skill.mob_before_cast`: the mob handler's `before_cast`, if it has one.
pub fn mob_before_cast(w: &mut World, id: u32, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg, lv: u8) {
    let Some(e) = registry().and_then(|r| r.mob(id)) else { return };
    if let Some(f) = e.before_cast {
        guarded(id, e, || f(w, s, d, arg, lv));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tc(_: &mut World, _: ActorKey, _: Option<ActorKey>, _: &mut SkillArg) -> i32 {
        -7
    }
    fn pr(_: &mut World, _: ActorKey, _: ActorKey, _: &mut SkillArg, _: u8) {}

    const fn row(id: u32, dict: Dict) -> SkillEntry {
        SkillEntry { id, dict, try_cast: tc, proc: pr, before_cast: None, src: "test" }
    }

    static A: &[&[SkillEntry]] = &[&[row(1, Dict::Player), row(2, Dict::Mob), row(0, Dict::GenericPartner)]];
    static DUP: &[&[SkillEntry]] = &[&[row(1, Dict::Player)], &[row(1, Dict::Player)]];
    static BOTH: &[&[SkillEntry]] = &[&[row(1, Dict::Player), row(1, Dict::Mob)]];

    #[test]
    fn build_and_generic_tail() {
        let mut r = Registry::build(&[A]);
        assert_eq!((r.player.len(), r.mob.len()), (1, 1));
        // id 1 has a player handler, 2 is only a mob skill (only player handlers count), 9 is new
        assert_eq!(r.add_generic_partner([1, 2, 9, 9]), 2);
        assert!(r.player_or_generic(9).is_some_and(|e| e.dict == Dict::GenericPartner));
        assert!(r.player_or_generic(1).is_some_and(|e| e.dict == Dict::Player));
        assert!(r.player_or_generic(3).is_none());
    }

    #[test]
    fn try_cast_blocked_state_skips_handler() {
        let mut t = lumeris_map_core::testkit::TestWorld::new();
        let (sid, pc) = t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, 10050, 10050);
        let e = row(1, Dict::Player);
        let mut arg = SkillArg::default();
        assert_eq!(try_cast_entry(&mut t.w, 1, &e, pc, None, &mut arg), -7);
        t.sent(sid);
        if let Ok(a) = t.w.actor_mut(pc) {
            a.status.additions.insert("Stun".into(), Box::new(lumeris_map_core::combat::additions::AdditionPlaceholder { serial: 0 }));
        }
        // security: a caster in a blocking state is refused with -7 and gets the text
        assert_eq!(try_cast_entry(&mut t.w, 1, &e, pc, None, &mut arg), -7);
        assert_eq!(t.sent(sid).len(), 1);
    }

    #[test]
    #[should_panic(expected = "registered twice")]
    fn duplicate_id_panics() {
        Registry::build(&[DUP]);
    }

    #[test]
    #[should_panic(expected = "both dictionaries")]
    fn id_in_both_dictionaries_panics() {
        Registry::build(&[BOTH]);
    }
}
