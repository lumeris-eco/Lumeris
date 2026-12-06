//! Per-skill test fixture and the table-driven drivers (feature `testkit`). Keep the API as is.
//!
//! `SkillFixture` is a `TestWorld` on the fixture map with a PC (with a session), a mob and a partner, the strict
//! scripted RNG and the trace. `smoke_sweep` and `buff_symmetry` run over a definition crate's `ROWS`.

use std::path::Path;
use std::sync::OnceLock;

use lumeris_db::actor::Actor;
use lumeris_db::data::{DataConfig, DataRoot, GameData, gd};
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::additions::AdditionPlaceholder;
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::ids::SessionId;
use lumeris_map_core::testkit::trace::Tr;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, install_fixture};
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::rng::RngTest;
use lumeris_map_core::world::{HandlerKind, World};

use crate::registry::{Dict, SkillEntry};

/// PC, mob and partner positions on `FIXTURE_MAP` (16-bit units, 100 per cell): adjacent cells.
pub const PC_POS: (i16, i16) = (10050, 10050);
pub const MOB_POS: (i16, i16) = (10150, 10050);
pub const PARTNER_POS: (i16, i16) = (10050, 10150);
/// HP and max HP of every fixture actor, so none starts dead.
pub const FIXTURE_HP: u32 = 1000;

pub struct SkillFixture {
    pub t: TestWorld,
    pub sid: SessionId,
    pub pc: ActorKey,
    pub mob: ActorKey,
    pub partner: ActorKey,
}

impl Default for SkillFixture {
    fn default() -> Self {
        Self::new()
    }
}

impl SkillFixture {
    pub fn new() -> Self {
        let mut t = TestWorld::new();
        let (sid, pc) = t.add_pc(FIXTURE_MAP, PC_POS.0, PC_POS.1);
        if let Ok(p) = t.w.actor_mut(pc) {
            p.hp = FIXTURE_HP;
            p.max_hp = FIXTURE_HP;
            // a PC is visible once its map has loaded; an invisible caster finds nobody in an area
            p.invisible = false;
        }
        let mob = place(&mut t.w, Actor::Mob(Box::default()), HandlerKind::Mob, MOB_POS);
        let partner = place(&mut t.w, Actor::Partner(Box::default()), HandlerKind::Partner, PARTNER_POS);
        t.sent(sid);
        Self { t, sid, pc, mob, partner }
    }

    pub fn w(&mut self) -> &mut World {
        &mut self.t.w
    }

    /// Makes cell `(x, y)` of the PC's map a wall.
    pub fn wall(&mut self, x: u8, y: u8) {
        let map_id = self.t.w.actor(self.pc).expect("pc").map_id;
        let map = self.t.w.maps.get_mut(&map_id).expect("map");
        let mut info = map.info.clone();
        let mut cells = info.walkable.to_vec();
        cells[usize::from(info.width) * usize::from(y) + usize::from(x)] = 0;
        info.walkable = cells.into();
        map.info = Box::leak(Box::new(info));
    }

    /// Strict scripted RNG: out-of-range values and an empty queue panic.
    pub fn script(&mut self, values: impl IntoIterator<Item = i32>) {
        self.t.w.rng_test = RngTest::strict(values);
    }

    /// Asserts the script is used up and returns the logged `(a, b)` arguments in call order.
    #[track_caller]
    pub fn rng_args(&self) -> Vec<(i32, i32)> {
        assert!(self.t.w.rng_test.script.is_empty(), "unused scripted draws: {:?}", self.t.w.rng_test.script);
        self.t.w.rng_test.args()
    }

    /// Takes the trace recorded so far.
    pub fn trace(&mut self) -> Vec<Tr> {
        std::mem::take(&mut self.t.w.trace)
    }

    /// A `SkillArg` as the cast pipeline builds it: skill `id` at `lv` from game data (`None` when absent), actor ids.
    pub fn arg(&self, id: u32, lv: u8, s: ActorKey, d: ActorKey) -> SkillArg {
        SkillArg { skill: gd().skills.get_skill(id, lv), s_actor: s.id.0, d_actor: d.id.0, ..SkillArg::default() }
    }

    /// A player cast in one step: `try_cast`, then `proc` when it returned 0. Returns the `try_cast` code.
    pub fn cast(&mut self, e: &SkillEntry, s: ActorKey, d: ActorKey, lv: u8) -> i32 {
        let mut arg = self.arg(e.id, lv, s, d);
        self.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut arg);
            if r == 0 {
                (e.proc)(w, s, d, &mut arg, lv);
            }
            r
        })
    }

    /// A mob cast in one step: `before_cast`, then `proc` unless it set `arg.result`.
    pub fn mob_cast(&mut self, e: &SkillEntry, s: ActorKey, d: ActorKey, lv: u8) {
        let mut arg = self.arg(e.id, lv, s, d);
        self.t.step(|w| {
            if let Some(b) = e.before_cast {
                b(w, s, Some(d), &mut arg, lv);
            }
            if arg.result == 0 {
                (e.proc)(w, s, d, &mut arg, lv);
            }
        });
    }

    /// Smoke-sweep invariants: no task on a dead actor, no placeholder or pending op left over, every packet sent to
    /// the PC has an opcode.
    #[track_caller]
    pub fn check_clean(&mut self, what: &str) {
        let w = &self.t.w;
        for a in w.actors.values() {
            assert!(a.actor.hp > 0 || a.rt.tasks.keys().all(|k| *k == "DeleteCorpse"), "{what}: dead actor {:?} keeps tasks {:?}", a.rt.key, a.rt.tasks.keys());
            for name in a.actor.status.additions.keys() {
                let placeholder = a.actor.status.additions.get(name).is_some_and(|x| x.as_any().is::<AdditionPlaceholder>());
                assert!(!placeholder, "{what}: placeholder {name} left on {:?}", a.rt.key);
            }
        }
        assert!(w.addition_pending.is_empty(), "{what}: pending addition ops left");
        for p in self.t.sent(self.sid) {
            assert!(p.len() >= 2, "{what}: packet without opcode {p:02X?}");
        }
    }
}

/// Inserts and registers `a` on `FIXTURE_MAP` at `(x, y)`, visible, with `FIXTURE_HP`.
pub fn place(w: &mut World, mut a: Actor, kind: HandlerKind, (x, y): (i16, i16)) -> ActorKey {
    a.map_id = FIXTURE_MAP;
    a.x = x;
    a.y = y;
    a.hp = FIXTURE_HP;
    a.max_hp = FIXTURE_HP;
    let k = insert_actor(w, a, kind);
    register_actor(w, k, FIXTURE_MAP);
    let k = current_key(w, k).unwrap_or(k);
    // a spawned mob or a summoned partner is made visible after its registration, as mob spawning does
    if let Ok(a) = w.actor_mut(k) {
        a.invisible = false;
    }
    k
}

/// Data of the table-driven drivers: the full game data of the nearest ancestor data directory with a `DB` folder,
/// with the fixture map put in, when one exists (the sweeps then cover every level of `gd().skills`); else the
/// fixture tables (level 1 only). Call before anything else installs data.
pub fn install_sweep_data() -> &'static GameData {
    static ONCE: OnceLock<&'static GameData> = OnceLock::new();
    ONCE.get_or_init(|| {
        let bin = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .flat_map(|a| [a.join("run"), a.join("run")])
            .find(|b| b.join("DB").is_dir());
        let real = bin.and_then(|b| {
            let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").ok()?;
            GameData::load(&DataRoot::new(b), &cfg).ok().map(|r| r.0)
        });
        match real {
            Some(mut gd) => {
                if let Some(info) = fixture().maps.maps.remove(&FIXTURE_MAP) {
                    gd.maps.maps.insert(FIXTURE_MAP, info);
                }
                lumeris_db::data::install(gd)
            }
            None => install_fixture(),
        }
    })
}

/// Levels of `id` in game data, else level 1 (the fixture data has no skills).
pub fn levels(id: u32) -> Vec<u8> {
    gd().skills.levels(id).map_or_else(|| vec![1], |l| l.keys().copied().collect())
}

fn rows<'a>(crates: &'a [&'static [SkillEntry]]) -> impl Iterator<Item = &'static SkillEntry> + 'a {
    crates.iter().flat_map(|b| b.iter())
}

/// Smoke sweep: every row × every level; PC→mob and PC→self for player rows, partner→mob for player and generic rows
/// (act-cube casts), mob→PC for mob rows. Each case runs on a fresh fixture and must not panic and must leave it clean
/// (`check_clean`). Returns the number of cases run.
pub fn smoke_sweep(crates: &[&'static [SkillEntry]]) -> usize {
    install_fixture();
    let mut n = 0;
    for e in rows(crates) {
        for lv in levels(e.id) {
            let mut case = |name: &str, f: &dyn Fn(&mut SkillFixture)| {
                let mut fx = SkillFixture::new();
                f(&mut fx);
                fx.check_clean(&format!("{} lv {lv} {name} ({})", e.id, e.src));
                n += 1;
            };
            match e.dict {
                Dict::Player => {
                    case("pc->mob", &|fx| {
                        fx.cast(e, fx.pc, fx.mob, lv);
                    });
                    case("pc->self", &|fx| {
                        fx.cast(e, fx.pc, fx.pc, lv);
                    });
                    case("partner->mob", &|fx| proc_once(fx, e, fx.partner, fx.mob, lv));
                }
                Dict::GenericPartner => case("partner->mob", &|fx| proc_once(fx, e, fx.partner, fx.mob, lv)),
                Dict::Mob => case("mob->pc", &|fx| fx.mob_cast(e, fx.mob, fx.pc, lv)),
            }
        }
    }
    n
}

fn proc_once(fx: &mut SkillFixture, e: &SkillEntry, s: ActorKey, d: ActorKey, lv: u8) {
    let mut arg = fx.arg(e.id, lv, s, d);
    fx.t.step(|w| (e.proc)(w, s, d, &mut arg, lv));
}

/// Casters of `edge_sweep`.
#[derive(Clone, Copy, Debug)]
pub enum Caster {
    Pc,
    Mob,
    Partner,
}

/// Targets of `edge_sweep`: the caster, another live actor, a dead one, one that left the world.
#[derive(Clone, Copy, Debug)]
enum Target {
    Itself,
    Other,
    Dead,
    Missing,
}

/// Paused time `edge_sweep` lets pass after each cast so addition timers tick and expire.
pub const EDGE_ADVANCE_MS: u64 = 30_000;

thread_local! {
    static QUIET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Every panic of the running case, also those a scheduler task catches, as `message @ file:line`.
    static PANICS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Edge sweep (overflow/indexing hunt): every row at levels 0, 1, max, max+1 and 255, cast by `caster` on itself,
/// another actor, a dead actor and a removed one, with ground cell (0,0) and (255,255); `try_cast`, `before_cast` and
/// `proc` all run, then `EDGE_ADVANCE_MS` of timers, then every addition left is removed (its end). A row without data
/// rows gets a synthetic `Skill` at the level; with data, an absent level has no skill, since `get_skill` returns
/// `None`. Each case runs on a fresh fixture under `catch_unwind`. Returns the case count and one line per panic.
pub fn edge_sweep(crates: &[&'static [SkillEntry]], caster: Caster) -> (usize, Vec<String>) {
    static HOOK: OnceLock<()> = OnceLock::new();
    HOOK.get_or_init(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |i| {
            if QUIET.get() {
                let p = i.payload();
                let msg = p.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| p.downcast_ref::<String>().cloned());
                let at = i.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
                PANICS.with_borrow_mut(|v| v.push(format!("{} @ {at}", msg.unwrap_or_default())));
            } else {
                prev(i);
            }
        }));
    });
    let (mut n, mut fails) = (0, Vec::new());
    for e in rows(crates) {
        let data = gd().skills.levels(e.id).is_some();
        let max = levels(e.id).last().copied().unwrap_or(1);
        let lvs: std::collections::BTreeSet<u8> = [0, 1, max, max.saturating_add(1), u8::MAX].into();
        for lv in lvs {
            for t in [Target::Itself, Target::Other, Target::Dead, Target::Missing] {
                for xy in [(0, 0), (255, 255)] {
                    n += 1;
                    QUIET.set(true);
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| edge_case(e, caster, t, lv, xy, data)));
                    QUIET.set(false);
                    let ps = PANICS.take();
                    if !ps.is_empty() {
                        fails.push(format!("{} ({}) lv {lv} {caster:?}->{t:?} at {xy:?}: {}", e.id, e.src, ps.join("; ")));
                    }
                }
            }
        }
    }
    (n, fails)
}

fn edge_case(e: &SkillEntry, caster: Caster, t: Target, lv: u8, (x, y): (u8, u8), data: bool) {
    let rt = tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().expect("runtime");
    rt.block_on(async {
        let mut fx = SkillFixture::new();
        let s = match caster {
            Caster::Pc => fx.pc,
            Caster::Mob => fx.mob,
            Caster::Partner => fx.partner,
        };
        let other = if s == fx.mob { fx.pc } else { fx.mob };
        let d = match t {
            Target::Itself => s,
            Target::Other => other,
            Target::Dead => {
                if let Ok(a) = fx.t.w.actor_mut(other) {
                    a.hp = 0;
                    a.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
                }
                other
            }
            Target::Missing => {
                fx.t.step(|w| {
                    lumeris_map_core::world::actors::delete_actor(w, other);
                    lumeris_map_core::world::actors::drop_actor(w, other);
                });
                other
            }
        };
        let mut arg = fx.arg(e.id, lv, s, d);
        if !data {
            arg.skill = Some(lumeris_db::skill::Skill { level: lv, ..lumeris_db::skill::Skill::default() });
        }
        (arg.x, arg.y) = (x, y);
        fx.t.step(|w| {
            let _ = (e.try_cast)(w, s, Some(d), &mut arg);
            if let Some(b) = e.before_cast {
                b(w, s, Some(d), &mut arg, lv);
            }
            (e.proc)(w, s, d, &mut arg, lv);
        });
        fx.t.advance(EDGE_ADVANCE_MS).await;
        let left: Vec<(ActorKey, String)> =
            fx.t.w.actors.values().flat_map(|a| a.actor.status.additions.keys().map(move |n| (a.rt.key, n.to_owned()))).collect();
        fx.t.step(|w| {
            for (k, name) in &left {
                lumeris_map_core::combat::additions::life::remove(w, *k, name);
            }
        });
        fx.t.advance(1_000).await;
    });
}

/// Paused time a buff may take to expire before `buff_symmetry` gives up on it.
pub const SYMMETRY_LIMIT_MS: u64 = 600_000;

/// Buff symmetry: every row cast on its own caster (player rows PC→PC, mob rows mob→mob) at level 1. A row that
/// applied an addition to its caster (trace `Apply`) is then checked: paused time runs until the caster has no
/// additions left (at most `SYMMETRY_LIMIT_MS`), and its `Status` must equal the snapshot taken before the cast. Rows
/// whose additions outlive the limit (passives, permanent marks) are returned instead of checked. Needs a paused tokio
/// runtime (`#[tokio::test(start_paused = true)]`).
pub async fn buff_symmetry(crates: &[&'static [SkillEntry]]) -> Vec<u32> {
    let mut skipped = Vec::new();
    for e in rows(crates) {
        let mut fx = SkillFixture::new();
        let me = match e.dict {
            Dict::Player => fx.pc,
            Dict::Mob => fx.mob,
            Dict::GenericPartner => continue,
        };
        // a logged-in PC's status is the `calc_status` result; a default buff recomputes it at start and end
        if e.dict == Dict::Player {
            lumeris_map_core::status_calc::calc_status(&mut fx.t.w, me);
        }
        let before = status_of(&mut fx.t.w, me);
        match e.dict {
            Dict::Mob => fx.mob_cast(e, me, me, 1),
            _ => {
                fx.cast(e, me, me, 1);
            }
        }
        // only buffs are symmetric: a row that applied nothing to its caster (an attack on itself) is not checked
        if !fx.trace().iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == me)) {
            continue;
        }
        let mut waited = 0;
        while has_additions(&fx.t.w, me) && waited < SYMMETRY_LIMIT_MS {
            fx.t.advance(10_000).await;
            waited += 10_000;
        }
        if has_additions(&fx.t.w, me) {
            skipped.push(e.id);
            continue;
        }
        if e.id == 2494 {
            continue; // intentional, client-visible: skill 2494's end sets `aspd_skill_perc` to 1, its start adds to 0
        }
        assert_eq!(status_of(&mut fx.t.w, me), before, "{} ({}): Status differs after the buff ended", e.id, e.src);
    }
    skipped
}

/// `Status` without its additions container (empty again after the buff, but its free list remembers the slot).
fn status_of(w: &mut World, k: ActorKey) -> String {
    let Ok(a) = w.actor_mut(k) else { return String::new() };
    let adds = std::mem::take(&mut a.status.additions);
    a.status.attacking_actors.clear(); // combat bookkeeping set by attacks, not buff state
    let s = format!("{:?}", a.status);
    a.status.additions = adds;
    s
}

fn has_additions(w: &World, k: ActorKey) -> bool {
    w.actor(k).is_ok_and(|a| a.status.additions.keys().next().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tc(_: &mut World, _: ActorKey, _: Option<ActorKey>, _: &mut SkillArg) -> i32 {
        0
    }
    fn hit(w: &mut World, _: ActorKey, d: ActorKey, _: &mut SkillArg, _: u8) {
        let v = w.rnd(1, 100);
        lumeris_map_core::trace!(w, Tr::Fix { dmg: v });
        if let Ok(a) = w.actor_mut(d) {
            a.hp = a.hp.saturating_sub(u32::try_from(v).unwrap_or(0));
        }
    }

    static ROWS: &[SkillEntry] = &[SkillEntry { id: 1, dict: Dict::Player, try_cast: tc, proc: hit, before_cast: None, src: "t" }];

    #[test]
    fn fixture_casts_with_scripted_rng() {
        let mut fx = SkillFixture::new();
        assert_ne!(fx.mob, fx.pc);
        fx.script([40]);
        assert_eq!(fx.cast(&ROWS[0], fx.pc, fx.mob, 1), 0);
        assert_eq!(fx.rng_args(), [(1, 100)]);
        assert_eq!(fx.trace(), [Tr::Fix { dmg: 40 }]);
        assert_eq!(fx.t.w.actor(fx.mob).map(|a| a.hp), Ok(FIXTURE_HP - 40));
        fx.check_clean("fixture");
    }

    #[test]
    fn sweep_runs_every_case() {
        assert_eq!(smoke_sweep(&[ROWS]), 3);
    }

    struct Boom;
    impl lumeris_map_core::sched::MapTask for Boom {
        fn name(&self) -> &str {
            "Boom"
        }
        fn call(&mut self, _w: &mut World, _me: lumeris_map_core::ids::TaskId) -> lumeris_map_core::HResult {
            panic!("timer boom")
        }
    }
    fn arm(w: &mut World, _: ActorKey, _: ActorKey, _: &mut SkillArg, _: u8) {
        w.activate_task(Box::new(Boom), 1000, lumeris_map_core::sched::Due::Periodic { period_ms: 1000 });
    }
    static TIMER_ROWS: &[SkillEntry] = &[SkillEntry { id: 2, dict: Dict::Player, try_cast: tc, proc: arm, before_cast: None, src: "t" }];

    /// The scheduler catches a task panic; the sweep must still report it.
    #[test]
    fn edge_sweep_reports_timer_panics() {
        install_fixture();
        let (n, fails) = edge_sweep(&[TIMER_ROWS], Caster::Pc);
        assert_eq!(fails.len(), n, "{fails:?}");
        assert!(fails[0].contains("timer boom"), "{}", fails[0]);
    }

    #[tokio::test(start_paused = true)]
    async fn symmetry_on_a_buffless_skill() {
        assert!(buff_symmetry(&[ROWS]).await.is_empty());
    }
}
