//! World soak: the map server in-process with every map of the real `Config/LumerisMap.xml` hosted, the real
//! `DB/Spawns` (~43k mobs, all ticking, none dormant), the full skill registry, and bots speaking the client protocol
//! over TCP. Bots stand among the mobs of the two busiest maps (aggro, chase, mob attacks and casts), walk, chat, ping
//! and change maps; a heal task keeps them alive so the AI load stays. The run gates lock-hold p99 < 1 ms and AI duty
//! (time inside the maps' `mob_ai` ticks / wall time) < 10 % and prints the runner scan time and the `find_path` worst
//! case.
//!
//! `soak_world_smoke` (10 bots, 10 s, debug bounds) runs with the suite. The full run is ignored; build it in release
//! outside the main tree's `target/`:
//! `cargo test --release --target-dir <scratch> -p lumeris-map --test soak_world -- --ignored --nocapture`;
//! `LUMERIS_SOAK_BOTS` / `LUMERIS_SOAK_SECS` override its 200 bots / 1800 s.

#[allow(dead_code)]
#[path = "../../lumeris-map-core/tests/common/login.rs"]
mod login;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use lumeris_db::data::{DataConfig, DataRoot, GameData, gd};
use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_db::ids::CharId;
use lumeris_db::item::blob;
use lumeris_db::model::NewChar;
use lumeris_db::pg::{Db, md5_hex, password_challenge};
use lumeris_lib::frame::Prefix;
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use lumeris_map_core::config::{self, Config};
use lumeris_map_core::core::{shutdown, startup};
use lumeris_map_core::db_writer::DbWriter;
use lumeris_map_core::sched::{Due, MapTask};
use lumeris_map_core::server::{HOLD_WARN, Server, StepKind};
use lumeris_map_core::testkit::{hex, op};
use lumeris_map_core::world::World;
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_map_core::{HResult, TaskId, link};
use lumeris_skill::mob_ai::runner::{STATS, ext};
use sqlx::PgPool;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout};

const CHANGE_MAP: u16 = 0x11FD;
const WAIT: Duration = Duration::from_secs(20);

struct Plan {
    bots: usize,
    secs: u64,
    warmup_secs: u64,
    /// Lock-hold p99 bound (bucket upper bound, µs).
    p99_us: u64,
    /// AI duty bound (fraction of wall time inside map ticks).
    duty: f64,
    /// The full-run gates (p99, duty, no hold over `HOLD_WARN`, every warp completed); the debug smoke only checks
    /// that the pipeline runs.
    strict: bool,
    path_samples: usize,
    /// `None`: every map of the real `LumerisMap.xml`.
    maps: Option<&'static [u32]>,
}

/// A small splitmix PRNG: lumeris-map has no `rand` dev-dependency.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// `lo..hi`, `hi > lo`.
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next() % u64::from((hi - lo) as u32)) as i32
    }
}

// ---- server ------------------------------------------------------------------------------------------------------

fn bin() -> Option<PathBuf> {
    let bin = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("run")).find(|b| b.join("DB").is_dir());
    if bin.is_none() {
        eprintln!("run/ missing: skipped");
    }
    bin
}

/// The `<mapID>`s of the real `Config/LumerisMap.xml`.
fn hosted_maps(bin: &Path) -> Vec<u32> {
    let xml = std::fs::read_to_string(bin.join("Config/LumerisMap.xml")).expect("LumerisMap.xml");
    xml.split("<mapID>").skip(1).filter_map(|s| s.split('<').next()?.trim().parse().ok()).collect()
}

/// Real data, the skill hooks and the config, once per test binary. `false` when another test of this binary installed
/// a config hosting other maps (`cfg()` is process-wide).
fn install(bin: &Path, maps: Option<&[u32]>) -> bool {
    static DATA: OnceLock<()> = OnceLock::new();
    DATA.get_or_init(|| {
        let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").expect("encodings");
        let (data, _) = GameData::load(&DataRoot::new(bin), &cfg).expect("run loads");
        lumeris_db::data::install(data);
        lumeris_map_core::hooks::install(lumeris_skill::install(&[
            lumeris_skill_defs_1::ROWS,
            lumeris_skill_defs_2::ROWS,
            lumeris_skill_defs_3::ROWS,
        ]));
    });
    let hosted = maps.map_or_else(|| hosted_maps(bin), <[u32]>::to_vec);
    let login = login::fake_login().addr;
    config::install(Config {
        port: 0,
        host: "127.0.0.1".into(),
        login_host: login.ip().to_string(),
        login_port: login.port(),
        login_pass: login::FAKE_PASSWORD.into(),
        client_encoding: "Shift_JIS".into(),
        hosted_maps: hosted.clone(),
        sql_log: false,
        ..Config::default()
    });
    let ok = config::cfg().hosted_maps == hosted;
    if !ok {
        eprintln!("another soak installed the config first in this test binary: skipped");
    }
    ok
}

fn pg_url() -> String {
    std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG")
}

struct SoakServer {
    srv: Arc<Server>,
    addr: std::net::SocketAddr,
    db: Db,
    db_name: String,
    admin: PgPool,
    writer: Option<DbWriter>,
    mobs: usize,
}

impl SoakServer {
    /// `core::startup` as the binary runs it, including the spawn overlay the `TestServer` skips.
    async fn start(maps: Option<&[u32]>) -> Option<Self> {
        let bin = bin()?;
        if !install(&bin, maps) {
            return None;
        }
        let db_name = format!("lumeris_map_soak5_{}", std::process::id());
        let admin = PgPool::connect(&pg_url()).await.expect("PostgreSQL reachable (LUMERIS_TEST_PG)");
        for sql in [format!("DROP DATABASE IF EXISTS \"{db_name}\" WITH (FORCE)"), format!("CREATE DATABASE \"{db_name}\"")] {
            sqlx::query(sqlx::AssertSqlSafe(sql)).execute(&admin).await.unwrap();
        }
        let db = Db::connect(&format!("{}/{db_name}", pg_url())).await.unwrap();
        db.migrate().await.unwrap();
        let (queue, writer) = DbWriter::start(db.clone());
        let t0 = std::time::Instant::now();
        let mut world = startup::new_world(queue).expect("world");
        // `startup::load_overlays`, keeping the spawn count
        let spawned = lumeris_map_core::combat::mob::load_spawns(&mut world, &DataRoot::new(&bin), "DB/Spawns");
        lumeris_map_core::housing::fictitious::region_fictitious_actors(&mut world);
        eprintln!("soak: {} maps hosted, {spawned} mobs spawned in {:?}", world.maps.len(), t0.elapsed());
        let srv = Server::new(world, Some(db.clone()));
        let (id_tx, id_rx) = tokio::sync::oneshot::channel();
        tokio::spawn(link::run(srv.clone(), link::LinkConfig::from_cfg(), Some(id_tx)));
        id_rx.await.expect("identified at FakeLogin");
        startup::after_link(&srv, &db).await.expect("after link");
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        startup::start_tasks(&srv);
        tokio::spawn(startup::accept(srv.clone(), listener));
        // every runner's first wake moves its `adding` into `ais`
        tokio::time::sleep(Duration::from_secs(2)).await;
        let mobs = srv.step(StepKind::Console, |w| ext(w).map_or(0, |e| e.runners.values().map(|r| r.ais.len()).sum()));
        Some(Self { srv, addr, db, db_name, admin, writer: Some(writer), mobs })
    }

    fn step<R>(&self, f: impl FnOnce(&mut World) -> R) -> R {
        self.srv.step(StepKind::Console, f)
    }

    async fn stop(mut self) {
        shutdown::shutdown(self.srv.clone(), self.writer.take()).await;
        self.db.pool().close().await;
        let sql = format!("DROP DATABASE \"{}\" WITH (FORCE)", self.db_name);
        sqlx::query(sqlx::AssertSqlSafe(sql)).execute(&self.admin).await.unwrap();
    }
}

/// The `n` maps with the most AI-driven mobs, busiest first.
fn busiest_maps(w: &World, n: usize) -> Vec<u32> {
    let mut maps: Vec<(usize, u32)> = ext(w).map_or(Vec::new(), |e| e.runners.iter().map(|(&m, r)| (r.ais.len(), m)).collect());
    maps.sort_unstable_by(|a, b| b.cmp(a));
    maps.into_iter().take(n).map(|(_, m)| m).collect()
}

/// A mob's position on `map`, the bot's anchor.
fn mob_spot(w: &World, map: u32, roll: u64) -> (i16, i16) {
    let ais = ext(w).and_then(|e| e.runners.get(&map)).map(|r| r.ais.as_slice()).unwrap_or_default();
    let k = ais.get((roll % ais.len().max(1) as u64) as usize).copied();
    k.and_then(|k| w.actor(k).ok()).map_or((0, 0), |a| (a.x, a.y))
}

/// Keeps a point inside the map (one cell of margin).
fn clamp(map: u32, (x, y): (i16, i16)) -> (i16, i16) {
    let info = gd().maps.get(map).expect("hosted map info");
    let hx = (i32::from(info.width) / 2 - 1).clamp(0, 300) as i16 * 100;
    let hy = (i32::from(info.height) / 2 - 1).clamp(0, 300) as i16 * 100;
    (x.clamp(-hx, hx), y.clamp(-hy, hy))
}

// ---- bot ---------------------------------------------------------------------------------------------------------

fn login_packet(user: &str, hash: &str) -> Vec<u8> {
    let mut d = vec![0x00, 0x10, user.len() as u8 + 1];
    d.extend_from_slice(user.as_bytes());
    d.push(0);
    d.push(hash.len() as u8 + 1);
    d.extend_from_slice(hash.as_bytes());
    d.extend_from_slice(&[0, 0, 0x00, 0x11]);
    // one MAC per bot: a third login from one MAC would kick the oldest
    d.extend_from_slice(&user.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))).to_be_bytes());
    d
}

async fn expect<R: tokio::io::AsyncRead + Unpin>(r: &mut PacketReader<R>, want: u16) -> Vec<u8> {
    loop {
        let p = timeout(WAIT, r.next()).await.expect("timeout").expect("read").expect("EOF during login");
        if op(&p) == want {
            return p;
        }
    }
}

#[derive(Default)]
struct Counters {
    packets: AtomicU64,
    /// Connections closed by the server during the run (kicks).
    closed: AtomicU64,
    warps: AtomicU64,
    warp_failed: AtomicU64,
}

struct Bot {
    w: PacketWriter<OwnedWriteHalf>,
    changed: mpsc::Receiver<()>,
    c: Arc<Counters>,
    char_id: CharId,
    rng: Rng,
    maps: [u32; 2],
    map: u32,
    anchor: (i16, i16),
    pos: (i16, i16),
}

async fn connect_bot(addr: std::net::SocketAddr, srv: Arc<Server>, i: usize, char_id: CharId, maps: [u32; 2], c: Arc<Counters>) -> Bot {
    let user = format!("bot{i}");
    let mut sock = TcpStream::connect(addr).await.unwrap();
    let cipher = timeout(WAIT, net::connect(&mut sock)).await.unwrap().unwrap();
    let (r, w) = sock.into_split();
    let mut r = PacketReader::new(r, cipher.clone(), Prefix::U16);
    let mut w = PacketWriter::new(w, cipher, Prefix::U16);
    w.send(&hex("00 0A 00 00 11 22 33 44 55 66")).await.unwrap();
    let allowed = expect(&mut r, 0x000F).await;
    let front = u32::from_be_bytes(allowed[2..6].try_into().unwrap());
    let back = u32::from_be_bytes(allowed[6..10].try_into().unwrap());
    w.send(&login_packet(&user, &password_challenge(&md5_hex("pass"), front, back))).await.unwrap();
    assert_eq!(expect(&mut r, 0x0011).await[2..6], [0, 0, 0, 0], "{user}: LOGIN_ACK ok");
    w.send(&hex("01 FD 00 00 00 00 00")).await.unwrap();
    expect(&mut r, 0x0223).await;
    w.send(&hex("11 FE")).await.unwrap();

    let (tx, changed) = mpsc::channel(4);
    let rc = c.clone();
    tokio::spawn(async move {
        loop {
            match r.next().await {
                Ok(Some(p)) => {
                    rc.packets.fetch_add(1, Ordering::Relaxed);
                    if op(&p) == CHANGE_MAP {
                        let _ = tx.try_send(());
                    }
                }
                _ => {
                    rc.closed.fetch_add(1, Ordering::Relaxed);
                    return;
                }
            }
        }
    });
    let pos = srv.step(StepKind::Console, |w| w.pc(w.pc_by_char[&char_id]).map(|p| (p.x, p.y)).unwrap());
    Bot { w, changed, c, char_id, rng: Rng(i as u64), maps, map: maps[i % 2], anchor: pos, pos }
}

impl Bot {
    /// One action per second: walk around the anchor (among mobs), chat, ping, or a server-side warp to the other
    /// busy map (bots answer the CHANGE_MAP with map-loaded like the client).
    async fn run(mut self, srv: Arc<Server>, until: Instant) -> Self {
        let mut tick = tokio::time::interval(Duration::from_millis(1000));
        tokio::time::sleep(Duration::from_millis(self.rng.next() % 1000)).await;
        let mut n = 0u32;
        while Instant::now() < until {
            tick.tick().await;
            n += 1;
            let sent = if n.is_multiple_of(10) {
                self.w.send(&hex("00 32")).await
            } else if n % 45 == 14 {
                self.warp(&srv).await;
                Ok(())
            } else if self.rng.next() % 100 < 80 {
                let to = (self.pos.0 + self.rng.range(-600, 600) as i16, self.pos.1 + self.rng.range(-600, 600) as i16);
                let (ax, ay) = self.anchor;
                self.pos = clamp(self.map, (to.0.clamp(ax - 1500, ax + 1500), to.1.clamp(ay - 1500, ay + 1500)));
                let mut mv = hex("11 F8");
                for v in [self.pos.0 as u16, self.pos.1 as u16, (self.rng.next() % 8) as u16, 7] {
                    mv.extend_from_slice(&v.to_be_bytes());
                }
                self.w.send(&mv).await
            } else {
                let text = format!("soak {n}");
                let mut p = hex("03 E8");
                p.push(text.len() as u8 + 1);
                p.extend_from_slice(text.as_bytes());
                p.push(0);
                self.w.send(&p).await
            };
            if sent.is_err() {
                break; // counted by the reader
            }
        }
        self
    }

    async fn warp(&mut self, srv: &Server) {
        let map = if self.map == self.maps[0] { self.maps[1] } else { self.maps[0] };
        let (id, roll) = (self.char_id, self.rng.next());
        let to = srv.step(StepKind::Console, |w| {
            let &k = w.pc_by_char.get(&id)?;
            // a dead PC does not change maps (`send_actor_to_map` checks HP): revive first
            if let Ok(pc) = w.pc(k)
                && pc.hp == 0
            {
                lumeris_map_core::combat::skill::revive_with_hp(w, k, pc.max_hp);
            }
            let to = mob_spot(w, map, roll);
            send_actor_to_map(w, k, map, to.0, to.1, false);
            Some(to)
        });
        if let Some(to) = to
            && timeout(WAIT, self.changed.recv()).await.ok().flatten().is_some()
            && self.w.send(&hex("11 FE")).await.is_ok()
        {
            (self.map, self.anchor, self.pos) = (map, to, to);
            self.c.warps.fetch_add(1, Ordering::Relaxed);
        } else {
            self.c.warp_failed.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Keeps the bots alive (revives the dead) so the mobs keep fighting them.
struct Heal(Vec<CharId>);

impl MapTask for Heal {
    fn name(&self) -> &str {
        "SoakHeal"
    }

    fn call(&mut self, w: &mut World, _: TaskId) -> HResult {
        for id in &self.0 {
            let Some(&k) = w.pc_by_char.get(id) else { continue };
            let Ok(pc) = w.pc_mut(k) else { continue };
            let max = pc.max_hp;
            if pc.buff.test(lumeris_db::buff::BuffFlag::Dead) {
                lumeris_map_core::combat::skill::revive_with_hp(w, k, max);
            } else {
                pc.hp = max;
            }
        }
        Ok(())
    }
}

// ---- metrics -----------------------------------------------------------------------------------------------------

fn holds(srv: &Server) -> [u64; 32] {
    std::array::from_fn(|i| srv.holds.buckets[i].load(Ordering::Relaxed))
}

/// Upper bound (µs) of the bucket holding the `q` quantile.
fn quantile_us(h: &[u64; 32], q: f64) -> u64 {
    let total: u64 = h.iter().sum();
    let mut cum = 0;
    for (i, n) in h.iter().enumerate() {
        cum += n;
        if cum as f64 >= q * total as f64 {
            return 1 << (i + 1);
        }
    }
    u64::MAX
}

#[derive(Clone, Copy)]
struct RunnerSnap {
    busy_ns: u64,
    wakes: u64,
    callbacks: u64,
}

fn runner_snap() -> RunnerSnap {
    RunnerSnap {
        busy_ns: STATS.busy_ns.load(Ordering::Relaxed),
        wakes: STATS.wakes.load(Ordering::Relaxed),
        callbacks: STATS.callbacks.load(Ordering::Relaxed),
    }
}

/// AI time of the maps with bots (with dormant maps, only these would tick).
fn played_busy_ns(w: &World, maps: &[u32]) -> u64 {
    maps.iter().filter_map(|m| ext(w)?.runners.get(m)).map(|r| r.busy_ns).sum()
}

fn played_mobs(w: &World, maps: &[u32]) -> usize {
    maps.iter().filter_map(|m| ext(w)?.runners.get(m)).map(|r| r.ais.len()).sum()
}

/// `find_path` worst case: `samples` random walkable pairs per hosted map with walkability data, plus the far
/// corners. Returns (worst ns, map, mean ns, calls).
fn find_path_profile(maps: &[u32], samples: usize) -> (u64, u32, u64, u64) {
    let mut rng = Rng(7);
    let (mut worst, mut worst_map, mut total, mut calls) = (0u64, 0u32, 0u64, 0u64);
    for &m in maps {
        let Some(info) = gd().maps.get(m) else { continue };
        let (wd, ht) = (info.width.min(256) as i32, info.height.min(256) as i32);
        if wd < 2 || ht < 2 {
            continue;
        }
        let cell = |rng: &mut Rng| {
            for _ in 0..64 {
                let c = (rng.range(0, wd) as u8, rng.range(0, ht) as u8);
                if info.walkable_at(c.0, c.1) == Some(2) {
                    return Some(c);
                }
            }
            None
        };
        for _ in 0..samples {
            let (Some(a), Some(b)) = (cell(&mut rng), cell(&mut rng)) else { break };
            let t0 = std::time::Instant::now();
            std::hint::black_box(lumeris_skill::path::find_path(info, a, b));
            let ns = t0.elapsed().as_nanos() as u64;
            (total, calls) = (total + ns, calls + 1);
            if ns > worst {
                (worst, worst_map) = (ns, m);
            }
        }
    }
    (worst, worst_map, total / calls.max(1), calls)
}

// ---- the run -----------------------------------------------------------------------------------------------------

async fn soak(plan: Plan) {
    let Some(s) = SoakServer::start(plan.maps).await else { return };
    let maps = s.step(|w| busiest_maps(w, 2));
    let [m0, m1] = maps[..] else { panic!("two maps with mobs: {maps:?}") };
    let maps = [m0, m1];
    eprintln!("soak: {} AI mobs; bots on maps {m0} and {m1}", s.mobs);

    let mut ids = Vec::with_capacity(plan.bots);
    for i in 0..plan.bots {
        let user = format!("bot{i}");
        let map = maps[i % 2];
        let info = gd().maps.get(map).expect("bot map");
        let (x, y) = s.step(|w| mob_spot(w, map, i as u64 * 7919));
        let acc = s.db.create_account(&user, "pass").await.unwrap();
        let (cx, cy) = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
        let nc = NewChar { account_id: acc, name: user, map_id: map, x: cx, y: cy, ..Default::default() };
        let enc = (blob::encode_inventory(&[]), blob::encode_new_warehouse());
        ids.push(CharId(s.db.create_char(&nc, &enc.0, &enc.1).await.unwrap()));
    }

    let counters = Arc::new(Counters::default());
    let t0 = Instant::now();
    let mut bots = Vec::with_capacity(plan.bots);
    for chunk in ids.iter().enumerate().collect::<Vec<_>>().chunks(20) {
        let mut set = JoinSet::new();
        for &(i, &id) in chunk {
            set.spawn(connect_bot(s.addr, s.srv.clone(), i, id, maps, counters.clone()));
        }
        while let Some(b) = set.join_next().await {
            bots.push(b.unwrap());
        }
    }
    eprintln!("soak: {} bots in the world after {:?}", plan.bots, t0.elapsed());
    s.step(|w| w.activate_task(Box::new(Heal(ids.clone())), 0, Due::Periodic { period_ms: 1000 }));

    let until = Instant::now() + Duration::from_secs(plan.warmup_secs + plan.secs);
    let runs: Vec<_> = bots.into_iter().map(|b| tokio::spawn(b.run(s.srv.clone(), until))).collect();
    tokio::time::sleep(Duration::from_secs(plan.warmup_secs)).await;
    let (base_holds, base_slow, base_ai) = (holds(&s.srv), s.srv.holds.slow.load(Ordering::Relaxed), runner_snap());
    STATS.max_tick_ns.store(0, Ordering::Relaxed);
    let base_played = s.step(|w| played_busy_ns(w, &maps));
    let wall0 = std::time::Instant::now();
    let mut bots = Vec::with_capacity(runs.len());
    for r in runs {
        bots.push(r.await.unwrap());
    }
    let wall = wall0.elapsed();

    let h = holds(&s.srv);
    let delta: [u64; 32] = std::array::from_fn(|i| h[i] - base_holds[i]);
    let steps: u64 = delta.iter().sum();
    let (p50, p99, p999) = (quantile_us(&delta, 0.5), quantile_us(&delta, 0.99), quantile_us(&delta, 0.999));
    let max_us = delta.iter().rposition(|&n| n > 0).map_or(0, |i| 1u64 << (i + 1));
    let slow = s.srv.holds.slow.load(Ordering::Relaxed) - base_slow;
    let ai = runner_snap();
    let (busy, wakes, cbs) = (ai.busy_ns - base_ai.busy_ns, ai.wakes - base_ai.wakes, ai.callbacks - base_ai.callbacks);
    let duty = busy as f64 / wall.as_nanos() as f64;
    let max_tick_us = STATS.max_tick_ns.load(Ordering::Relaxed) / 1000;
    let (online, hosted, played, played_mobs) =
        s.step(|w| (w.sessions.len(), w.hosted_maps.clone(), played_busy_ns(w, &maps), played_mobs(w, &maps)));
    let played_duty = (played - base_played) as f64 / wall.as_nanos() as f64;
    let secs = wall.as_secs_f64();
    eprintln!(
        "soak: {} bots {secs:.0} s, {} mobs: {steps} steps ({:.0}/s), hold p50 < {p50} µs, p99 < {p99} µs, \
         p99.9 < {p999} µs, max < {max_us} µs, over {HOLD_WARN:?}: {slow}; AI duty {:.2} %, {:.0} wakes/s, \
         {:.0} AI ticks/s, scan mean {} µs, max {max_tick_us} µs; the {played_mobs} mobs of the 2 maps \
         with bots {:.2} %, the other maps {:.2} %; packets to bots {}; closed {}; warps {}, failed {}",
        plan.bots,
        s.mobs,
        steps as f64 / secs,
        duty * 100.0,
        wakes as f64 / secs,
        cbs as f64 / secs,
        busy / wakes.max(1) / 1000,
        played_duty * 100.0,
        (duty - played_duty) * 100.0,
        counters.packets.load(Ordering::Relaxed),
        counters.closed.load(Ordering::Relaxed),
        counters.warps.load(Ordering::Relaxed),
        counters.warp_failed.load(Ordering::Relaxed),
    );
    let (worst, worst_map, mean, calls) = find_path_profile(&hosted, plan.path_samples);
    eprintln!("soak: find_path {calls} calls, mean {mean} ns, worst {worst} ns (map {worst_map})");

    assert_eq!(counters.closed.load(Ordering::Relaxed), 0, "no bot was kicked (outbound cap)");
    assert_eq!(online, plan.bots, "every bot is still online");
    assert!(cbs > 0, "mob AI ticked");
    if plan.strict {
        assert!(p99 <= plan.p99_us, "lock-hold p99 bucket bound {p99} µs > {} µs", plan.p99_us);
        assert_eq!(slow, 0, "holds over the {HOLD_WARN:?} watchdog threshold");
        assert!(duty < plan.duty, "AI duty {:.2} % >= {:.0} %", duty * 100.0, plan.duty * 100.0);
        assert_eq!(counters.warp_failed.load(Ordering::Relaxed), 0, "every warp completed");
    }

    drop(bots);
    s.stop().await;
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn soak_world_smoke() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    // debug build sharing the CPU with the rest of the suite: no timing gates; those are the release full run's
    // and two busy maps only: every map's AI saturates the world lock of a debug build
    let maps = Some(&[10013000, 10030002][..]);
    soak(Plan { bots: 10, secs: 10, warmup_secs: 5, p99_us: 0, duty: 0.0, strict: false, path_samples: 1, maps }).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "soak: real spawns, 200 bots, 30 min; release build, run with --ignored"]
async fn soak_world_200_bots_30_min() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let secs = env("LUMERIS_SOAK_SECS", 1800).max(1);
    let bots = env("LUMERIS_SOAK_BOTS", 200) as usize;
    soak(Plan { bots, secs, warmup_secs: (secs / 10).clamp(15, 120), p99_us: 1024, duty: 0.10, strict: true, path_samples: 200, maps: None })
        .await;
}
