//! In-process test kit: a `World` with fixture game data and sessions whose outbound queues the test reads. No
//! sockets, no lock: `TestWorld::step` is `f` plus `finish_step`, as `Server::step` does.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use rand::SeedableRng;
use rand::rngs::StdRng;
use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::data::GameData;
use lumeris_db::ids::{ActorId, ActorKey, CharId};
use lumeris_db::map::MapInfo;
use lumeris_lib::Packet;
use lumeris_lib::outbound::Outbound;
use tokio::sync::{Notify, mpsc};

pub mod trace;

use crate::HErr;
use crate::HResult;
use crate::ids::SessionId;
use crate::net::dispatch::{Route, route};
use crate::server::finish_step;
use crate::session::{Session, SessionState};
use crate::sched::scheduler::run_due;
use crate::world::actors::{insert_actor, register_actor_with_id};
use crate::world::{HandlerKind, World};

/// The one map of the fixture data: 256 x 256, all walkable.
pub const FIXTURE_MAP: u32 = 10023000;
/// Outbound cap of a test session.
pub const OUT_CAP: usize = 8192;

/// Chip-shop entry of the fixture: costs 100 CEXP and 50 JEXP.
pub const FIXTURE_CHIP: u32 = 50000002;
/// Chip-shop entry of the fixture's level-200 category.
pub const FIXTURE_CHIP_HIGH: u32 = 50000003;

/// Fixture `GameData` built in code: empty tables plus `FIXTURE_MAP` and one chip-shop category.
pub fn fixture() -> GameData {
    let mut gd = GameData::default();
    let info = MapInfo {
        id: FIXTURE_MAP,
        name: "fixture".into(),
        width: 256,
        height: 256,
        walkable: vec![2; 256 * 256].into(),
        ..Default::default()
    };
    gd.maps.maps.insert(FIXTURE_MAP, info);
    let mut cat = lumeris_db::econ::shop::ChipShopCategory { id: 1, ..Default::default() };
    let chip = lumeris_db::econ::shop::ShopChip { item_id: FIXTURE_CHIP, exp: 100, jexp: 50, description: None };
    cat.items.insert(FIXTURE_CHIP, chip, lumeris_db::data::table::Dup::FirstWins);
    gd.econ.chip_shop.categories.insert(1, cat, lumeris_db::data::table::Dup::FirstWins);
    let mut high = lumeris_db::econ::shop::ChipShopCategory { id: 2, possible_lv: 200, ..Default::default() };
    let chip = lumeris_db::econ::shop::ShopChip { item_id: FIXTURE_CHIP_HIGH, exp: 1, jexp: 1, description: None };
    high.items.insert(FIXTURE_CHIP_HIGH, chip, lumeris_db::data::table::Dup::FirstWins);
    gd.econ.chip_shop.categories.insert(2, high, lumeris_db::data::table::Dup::FirstWins);
    partner_ai_fixture(&mut gd);
    gd
}

/// Partner custom-AI fixture skill: attack, range 3, 10 MP.
pub const FIXTURE_ATTACK_SKILL: u32 = 9_990_001;
/// Partner custom-AI fixture skill: magic support, range 3, 10 MP.
pub const FIXTURE_SUPPORT_SKILL: u32 = 9_990_002;
/// Partner fixture passive skill.
pub const FIXTURE_PASSIVE_SKILL: u32 = 9_990_003;
/// Partner custom-AI fixture skill: self-centred attack (target 1), range 0, 10 SP.
pub const FIXTURE_SELF_ATTACK_SKILL: u32 = 9_990_004;
/// Partner custom-AI fixture skill: magic revive (dead targets only), range 3, 10 MP.
pub const FIXTURE_REVIVE_SKILL: u32 = 9_990_005;
/// Partner custom-AI fixture skill: magic attack, range 3, no MP cost.
pub const FIXTURE_MAGIC_ATTACK_SKILL: u32 = 9_990_006;

/// Partner custom-AI fixture: four skills and these cubes (unique ids). Conditions: 65001 owner HP <= 100% <master>,
/// 65002 self HP <= 100% <enemy>, 65003 own enemy HP <= ○% (free setting), 65004 owner HP <= 100% <ally>, 65005 self
/// HP <= 100% <master>, 65006 self HP <= 100% <self>. Active skills: 65011 attack, 65012 support, 65013 self-centred
/// attack, 65014 revive, 65015 free magic attack. Actions: 65021 standby, 65022 return, 65023
/// random skill.
fn partner_ai_fixture(gd: &mut GameData) {
    use lumeris_db::skill::{SkillData, skill_flags};
    for (id, active, flag) in [
        (FIXTURE_ATTACK_SKILL, true, skill_flags::ATTACK),
        (FIXTURE_SUPPORT_SKILL, true, skill_flags::SUPPORT | skill_flags::MAGIC),
        (FIXTURE_PASSIVE_SKILL, false, 0),
        (FIXTURE_REVIVE_SKILL, true, skill_flags::SUPPORT | skill_flags::MAGIC | skill_flags::DEAD_ONLY),
    ] {
        gd.skills.insert(SkillData { id, active, lv: 1, max_lv: 1, mp: 10, range: 3, target: 2, flag, ..Default::default() });
    }
    let flag = skill_flags::ATTACK;
    gd.skills.insert(SkillData { id: FIXTURE_SELF_ATTACK_SKILL, active: true, lv: 1, max_lv: 1, sp: 10, target: 1, flag, ..Default::default() });
    let flag = skill_flags::ATTACK | skill_flags::MAGIC;
    gd.skills.insert(SkillData { id: FIXTURE_MAGIC_ATTACK_SKILL, active: true, lv: 1, max_lv: 1, range: 3, target: 2, flag, ..Default::default() });
    // uid, type, skill, action, p1, p2, free; the columns follow `partner_actcube.csv`
    let rows: [(u16, u8, u32, i32, i32, i32, u8); 14] = [
        (65001, 0, 0, 4, 100, 1, 0),
        (65002, 0, 0, 1, 100, 3, 0),
        (65003, 0, 0, 13, 0, 0, 1),
        (65004, 0, 0, 4, 100, 4, 0),
        (65005, 0, 0, 1, 100, 1, 0),
        (65006, 0, 0, 1, 100, 2, 0),
        (65011, 2, FIXTURE_ATTACK_SKILL, 0, 0, 0, 0),
        (65012, 2, FIXTURE_SUPPORT_SKILL, 0, 0, 0, 0),
        (65013, 2, FIXTURE_SELF_ATTACK_SKILL, 0, 0, 0, 0),
        (65014, 2, FIXTURE_REVIVE_SKILL, 0, 0, 0, 0),
        (65015, 2, FIXTURE_MAGIC_ATTACK_SKILL, 0, 0, 0, 0),
        (65021, 1, 0, 1000, 0, 0, 0),
        (65022, 1, 0, 1001, 0, 0, 0),
        (65023, 1, 0, 1003, 0, 0, 0),
    ];
    let csv: Vec<String> = rows
        .iter()
        .map(|(u, t, sk, a, p1, p2, f)| format!("{u},{},{t},c,0,0,0,0,0,0,0,0,0,0,0,0,0,0,c$Rc,{sk},0,{a},{p1},{p2},0,{f},", 99_000_000 + u32::from(*u)))
        .collect();
    gd.partners.cubes = lumeris_db::partner::cube::parse_actcube("fixture", &csv.join("\n")).0;
}

/// Installs `fixture()` unless a test of this binary installed game data first (`lumeris_db::data::install` keeps the
/// first). Real-data tests therefore live in their own test binary.
pub fn install_fixture() -> &'static GameData {
    lumeris_db::data::install(fixture())
}

/// Hex literal of an expected packet, whitespace ignored: `hex("11 FD 00 01")`.
pub fn hex(s: &str) -> Vec<u8> {
    let digits: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    assert!(digits.len().is_multiple_of(2), "odd hex length: {s}");
    digits
        .chunks(2)
        .map(|d| u8::from_str_radix(std::str::from_utf8(d).unwrap_or("?"), 16).unwrap_or_else(|_| panic!("bad hex: {s}")))
        .collect()
}

/// Opcode of a packet (opcode + body); 0 for a packet shorter than 2 bytes.
pub fn op(p: &[u8]) -> u16 {
    p.get(..2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]))
}

/// A world for in-process tests with captured outbound packets.
pub struct TestWorld {
    pub w: World,
    out: BTreeMap<SessionId, mpsc::Receiver<Vec<u8>>>,
}

impl Default for TestWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl TestWorld {
    /// Fixture data installed, rng seeded with 0.
    pub fn new() -> Self {
        install_fixture();
        let mut w = World::new();
        w.rng = StdRng::seed_from_u64(0);
        Self { w, out: BTreeMap::new() }
    }

    /// A connected session in state LOGIN, as after the key exchange.
    pub fn add_session(&mut self) -> SessionId {
        let sid = SessionId(self.w.next_session);
        self.w.next_session += 1;
        let kick = Arc::new(Notify::new());
        let (out, rx) = Outbound::channel(OUT_CAP, kick.clone());
        self.w.sessions.insert(sid, Session::new(out, kick, None));
        self.out.insert(sid, rx);
        sid
    }

    /// Adds a session in state LOADED with an online PC registered on `map_id` at (x, y) (map-world
    /// `insert_actor` + `register_actor_with_id`, as a map change does). Packets it queues are left for `sent`.
    pub fn add_pc(&mut self, map_id: u32, x: i16, y: i16) -> (SessionId, ActorKey) {
        let sid = self.add_session();
        let w = &mut self.w;
        if !w.maps.contains_key(&map_id) {
            crate::world::instance::load_maps(w, &[map_id]);
        }
        let id = ActorId(w.next_pc_id);
        w.next_pc_id += 1;
        let mut pc = ActorPc::new();
        pc.char_id = CharId(w.next_gen);
        pc.online = true;
        pc.actor_id = id;
        pc.name = format!("pc{}", w.next_gen);
        pc.map_id = map_id;
        pc.x = x;
        pc.y = y;
        let char_id = pc.char_id;
        let key = insert_actor(w, Actor::Pc(Box::new(pc)), HandlerKind::Pc(Some(sid)));
        if let Some(s) = w.sessions.get_mut(&sid) {
            s.pc = Some(key);
            s.char_id = Some(char_id);
        }
        register_actor_with_id(w, key, map_id);
        if let Some(s) = w.sessions.get_mut(&sid) {
            s.state = SessionState::Loaded;
        }
        (sid, key)
    }

    /// One step: `f`, then `finish_step`.
    pub fn step<R>(&mut self, f: impl FnOnce(&mut World) -> R) -> R {
        let r = f(&mut self.w);
        finish_step(&mut self.w);
        r
    }

    /// A client packet (opcode + body) through the dispatch table and the session gate, in one step. A packet the
    /// gate refuses is dropped with `Ok`, as the connection task does.
    pub fn packet(&mut self, sid: SessionId, data: &[u8]) -> HResult {
        let (gate, r) = route(op(data)).ok_or(HErr::Other("unknown opcode"))?;
        if !gate.allows(self.w.session(sid)?) {
            return Ok(());
        }
        match r {
            Route::Sync(h) => self.step(|w| h(w, sid, &mut Packet::from_data(data.to_vec()))),
            Route::NoOp => Ok(()),
            Route::Async(_) => Err(HErr::Other("async route: use TestServer")),
        }
    }

    /// Packets queued to `sid` since the last call.
    pub fn sent(&mut self, sid: SessionId) -> Vec<Vec<u8>> {
        let Some(rx) = self.out.get_mut(&sid) else { return Vec::new() };
        std::iter::from_fn(|| rx.try_recv().ok()).collect()
    }

    /// Opcodes queued to `sid` since the last call.
    pub fn ops(&mut self, sid: SessionId) -> Vec<u16> {
        self.sent(sid).iter().map(|p| op(p)).collect()
    }

    /// Asserts the opcodes queued to `sid` since the last call, in order.
    #[track_caller]
    pub fn expect_ops(&mut self, sid: SessionId, want: &[u16]) {
        let got = self.ops(sid);
        assert_eq!(got, want, "opcodes sent to {sid:?}: got {got:04X?}, want {want:04X?}");
    }

    /// Lets `ms` of paused tokio time pass (`tokio::time::pause()` or `start_paused`); a sleep auto-advances the
    /// paused clock, which needs no `test-util` in the library build.
    /// Due map tasks run at their due times, each in its own step.
    pub async fn advance(&mut self, ms: u64) {
        let end = tokio::time::Instant::now() + Duration::from_millis(ms);
        while let Some(at) = run_due(&mut self.w).filter(|&at| at <= end) {
            tokio::time::sleep_until(at).await;
        }
        tokio::time::sleep_until(end).await;
        run_due(&mut self.w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_with_fixture_data() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let mut t = TestWorld::new();
        assert_eq!(lumeris_db::data::gd().maps.get(FIXTURE_MAP).map(|m| m.width), Some(256));
        let (a, ka) = t.add_pc(FIXTURE_MAP, 100, 200);
        let (b, kb) = t.add_pc(FIXTURE_MAP, 0, 0);
        assert_ne!(a, b);
        assert_ne!(ka, kb);
        assert_eq!(ka.id, ActorId(0x10));
        assert_eq!(t.w.session_pc(a), Ok(ka));
        assert_eq!(t.w.session_of(kb), Some(b));
        assert_eq!(t.w.pc_by_char.get(&t.w.pc(ka).unwrap().char_id), Some(&ka));
        assert_eq!(t.w.online_players().collect::<Vec<_>>(), [a, b]);
        let p = t.w.pc(ka).unwrap();
        assert_eq!((p.map_id, p.x, p.y), (FIXTURE_MAP, 100, 200));
    }

    #[test]
    fn sent_drains_in_order() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let mut t = TestWorld::new();
        let (a, _) = t.add_pc(FIXTURE_MAP, 0, 0);
        let b = t.add_session();
        t.sent(a);
        t.step(|w| {
            w.send(a, vec![0x11, 0xFD, 1]);
            w.send(b, vec![0x00, 0x33]);
            w.send(a, vec![0x12, 0x2A]);
        });
        t.expect_ops(a, &[0x11FD, 0x122A]);
        assert_eq!(t.sent(a), Vec::<Vec<u8>>::new());
        assert_eq!(t.sent(b), [hex("00 33")]);
    }

    #[test]
    fn packet_routes_through_gate() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let mut t = TestWorld::new();
        let s = t.add_session();
        // 0x1CF6 is a NoOp row; an unknown opcode is an error; an InWorld row (0x2418) is gated away in LOGIN
        assert_eq!(t.packet(s, &hex("1C F6")), Ok(()));
        assert_eq!(t.packet(s, &hex("FF 00")), Err(HErr::Other("unknown opcode")));
        assert_eq!(t.packet(s, &hex("24 18 00 00 00 01")), Ok(()));
        assert!(t.sent(s).is_empty());
    }

    #[test]
    fn hex_and_op() {
        assert_eq!(hex("11 fd\n0A"), [0x11, 0xFD, 0x0A]);
        assert_eq!(op(&[0x12, 0x2A, 0]), 0x122A);
        assert_eq!(op(&[1]), 0);
    }

    struct Count(Arc<std::sync::atomic::AtomicU32>);
    impl crate::sched::MapTask for Count {
        fn name(&self) -> &str {
            "Count"
        }
        fn call(&mut self, _w: &mut World, _me: crate::ids::TaskId) -> HResult {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Ok(())
        }
    }

    #[tokio::test(start_paused = true)]
    async fn advance_runs_due_tasks() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let mut t = TestWorld::new();
        let n = Arc::new(std::sync::atomic::AtomicU32::new(0));
        t.w.activate_task(Box::new(Count(n.clone())), 0, crate::sched::Due::Periodic { period_ms: 1000 });
        t.advance(2500).await;
        // due at 0, 1000 and 2000
        assert_eq!(n.load(std::sync::atomic::Ordering::Relaxed), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn advance_moves_paused_clock() {
        if std::env::var_os("LUMERIS_TEST_PG").is_none() {
            eprintln!("LUMERIS_TEST_PG unset: skipped");
            return;
        }
        let mut t = TestWorld::new();
        let t0 = tokio::time::Instant::now();
        t.advance(1500).await;
        assert_eq!(t0.elapsed(), Duration::from_millis(1500));
    }
}
