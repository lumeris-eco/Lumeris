//! Load and soak. Bots speak the real client protocol over TCP against the in-process server (`TestServer`:
//! PostgreSQL, FakeLogin, the real game data), walk, chat, ping and change maps; the run then checks the lock-hold
//! histogram (p99 < 1 ms, no hold over `HOLD_WARN`), that no bot was kicked (outbound cap), that a probe task keeps
//! its period (no scheduler drift) and that RSS stays flat.
//!
//! `soak_smoke` (20 bots, 10 s) runs with the suite. The full soak run is ignored and meant for a release build:
//! `cargo test --release -p lumeris-map-core --test soak -- --ignored --nocapture`; `LUMERIS_SOAK_BOTS` / `LUMERIS_SOAK_SECS`
//! override its 200 bots / 1800 s.

mod common;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use lumeris_db::ids::CharId;
use lumeris_db::item::blob;
use lumeris_db::model::NewChar;
use lumeris_db::pg::{md5_hex, password_challenge};
use lumeris_lib::frame::Prefix;
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use lumeris_map_core::HResult;
use lumeris_map_core::TaskId;
use lumeris_map_core::sched::{Due, MapTask};
use lumeris_map_core::server::{HOLD_WARN, Server, StepKind};
use lumeris_map_core::world::World;
use lumeris_map_core::world::map_change::send_actor_to_map;
use tokio::net::TcpStream;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::sync::mpsc;
use tokio::time::{Instant, timeout};

const CHANGE_MAP: u16 = 0x11FD;
const WAIT: Duration = Duration::from_secs(10);
/// Probe task period (drift check).
const PROBE_MS: u64 = 1000;

struct Plan {
    bots: usize,
    secs: u64,
    /// Activity before the baseline (hold histogram, RSS, task count) is taken; covers the first ping, which adds
    /// the per-PC Ping task (`on_ping`).
    warmup_secs: u64,
    /// Lock-hold p99 bound (bucket upper bound, µs).
    p99_us: u64,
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

/// What every bot's reader counts.
#[derive(Default)]
struct Counters {
    packets: AtomicU64,
    /// Connections closed by the server during the run (kicks).
    closed: AtomicU64,
    warps: AtomicU64,
    /// Warps whose CHANGE_MAP never arrived or whose map-loaded could not be sent.
    warp_failed: AtomicU64,
}

struct Bot {
    w: PacketWriter<OwnedWriteHalf>,
    changed: mpsc::Receiver<()>,
    c: Arc<Counters>,
    char_id: CharId,
    rng: StdRng,
    map: u32,
    anchor: (i16, i16),
    pos: (i16, i16),
}

/// Key exchange, version, LOGIN, char-slot 0 and map-loaded; then a reader task drains the socket for the rest of
/// the run (a bot that stops reading would fill its own outbound queue).
async fn connect_bot(s: &TestServer, i: usize, char_id: CharId, c: Arc<Counters>) -> Bot {
    let user = format!("bot{i}");
    let mut sock = TcpStream::connect(s.addr).await.unwrap();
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
        let c = rc;
        loop {
            match r.next().await {
                Ok(Some(p)) => {
                    c.packets.fetch_add(1, Ordering::Relaxed);
                    if op(&p) == CHANGE_MAP && tx.try_send(()).is_err() {
                        tracing::warn!("bot{i}: CHANGE_MAP not consumed");
                    }
                }
                _ => {
                    c.closed.fetch_add(1, Ordering::Relaxed);
                    return;
                }
            }
        }
    });
    let pos = s.step(|w| w.pc(w.pc_by_char[&char_id]).map(|p| (p.x, p.y)).unwrap());
    let mut rng = StdRng::seed_from_u64(i as u64);
    let anchor = clamp(FIXTURE_MAP, (pos.0 + rng.random_range(-3000..3000), pos.1 + rng.random_range(-3000..3000)));
    Bot { w, changed, c, char_id, rng, map: FIXTURE_MAP, anchor, pos }
}

/// Keeps a point inside the map (one cell of margin).
fn clamp(map: u32, (x, y): (i16, i16)) -> (i16, i16) {
    let info = lumeris_db::gd().maps.get(map).expect("hosted map info");
    let hx = (i32::from(info.width) / 2 - 1).clamp(0, 300) as i16 * 100;
    let hy = (i32::from(info.height) / 2 - 1).clamp(0, 300) as i16 * 100;
    (x.clamp(-hx, hx), y.clamp(-hy, hy))
}

impl Bot {
    /// One action per second: walk, chat, ping, or a server-side warp to the other map (a portal; bots answer the
    /// CHANGE_MAP with map-loaded like the client).
    /// Returns the bot so its connection stays open until the checks ran.
    async fn run(mut self, srv: Arc<Server>, until: Instant) -> Self {
        let mut tick = tokio::time::interval(Duration::from_millis(1000));
        tokio::time::sleep(Duration::from_millis(self.rng.random_range(0..1000))).await;
        let mut n = 0u32;
        while Instant::now() < until {
            tick.tick().await;
            n += 1;
            let roll = self.rng.random_range(0..100);
            let sent = if n.is_multiple_of(10) {
                self.w.send(&hex("00 32")).await
            } else if n % 25 == 14 {
                // never a multiple of 10 (ping); the first comes at ~14 s, after the smoke run's 12 s warmup
                self.warp(&srv).await;
                Ok(())
            } else if roll < 75 {
                let to = (self.pos.0 + self.rng.random_range(-600..600), self.pos.1 + self.rng.random_range(-600..600));
                let (ax, ay) = self.anchor;
                self.pos = clamp(self.map, (to.0.clamp(ax - 1500, ax + 1500), to.1.clamp(ay - 1500, ay + 1500)));
                let mut mv = hex("11 F8");
                for v in [self.pos.0 as u16, self.pos.1 as u16, self.rng.random_range(0..8), 7] {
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
        let map = if self.map == FIXTURE_MAP { SECOND_MAP } else { FIXTURE_MAP };
        let to = clamp(map, (self.rng.random_range(-2000..2000), self.rng.random_range(-2000..2000)));
        let id = self.char_id;
        let ok = srv.step(StepKind::Console, |w| {
            let Some(&k) = w.pc_by_char.get(&id) else { return false };
            send_actor_to_map(w, k, map, to.0, to.1, false);
            true
        });
        if ok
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

// ---- probes ------------------------------------------------------------------------------------------------------

/// Records the gap between its runs.
struct Probe {
    last: Option<Instant>,
    gaps_ms: Arc<Mutex<Vec<u64>>>,
}

impl MapTask for Probe {
    fn name(&self) -> &str {
        "SoakProbe"
    }

    fn call(&mut self, _: &mut World, _: TaskId) -> HResult {
        let now = Instant::now();
        if let Some(last) = self.last.replace(now) {
            self.gaps_ms.lock().unwrap_or_else(|e| e.into_inner()).push((now - last).as_millis() as u64);
        }
        Ok(())
    }
}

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

/// Resident set size of this process in KiB (`ps`, on Linux and Mac).
fn rss_kib() -> u64 {
    let out = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output();
    out.ok().and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok()).unwrap_or(0)
}

fn median(v: &[u64]) -> u64 {
    let mut v = v.to_vec();
    v.sort_unstable();
    v.get(v.len() / 2).copied().unwrap_or(0)
}

// ---- the run -----------------------------------------------------------------------------------------------------

async fn soak(plan: Plan) {
    let Some(mut s) = TestServer::start().await else { return };
    let mut ids = Vec::with_capacity(plan.bots);
    for i in 0..plan.bots {
        let user = format!("bot{i}");
        let acc = s.pg.db.create_account(&user, "pass").await.unwrap();
        let nc = NewChar { account_id: acc, name: user, map_id: FIXTURE_MAP, x: 128, y: 128, ..Default::default() };
        let enc = (blob::encode_inventory(&[]), blob::encode_new_warehouse());
        ids.push(CharId(s.pg.db.create_char(&nc, &enc.0, &enc.1).await.unwrap()));
    }

    let counters = Arc::new(Counters::default());
    let t0 = Instant::now();
    let mut bots = Vec::with_capacity(plan.bots);
    for chunk in ids.iter().enumerate().collect::<Vec<_>>().chunks(20) {
        let logins = chunk.iter().map(|&(i, &id)| connect_bot(&s, i, id, counters.clone()));
        bots.extend(futures::future::join_all(logins).await);
    }
    eprintln!("soak: {} bots in the world after {:?}", plan.bots, t0.elapsed());

    let gaps = Arc::new(Mutex::new(Vec::new()));
    let probe = Probe { last: None, gaps_ms: gaps.clone() };
    s.step(|w| w.activate_task(Box::new(probe), 0, Due::Periodic { period_ms: PROBE_MS as i32 }));

    let until = Instant::now() + Duration::from_secs(plan.warmup_secs + plan.secs);
    let runs: Vec<_> = bots.into_iter().map(|b| tokio::spawn(b.run(s.srv.clone(), until))).collect();

    tokio::time::sleep(Duration::from_secs(plan.warmup_secs)).await;
    let base_holds = holds(&s.srv);
    let base_slow = s.srv.holds.slow.load(Ordering::Relaxed);
    let base_tasks = s.step(|w| w.task_names());
    gaps.lock().unwrap().clear();
    let sample = Duration::from_secs((plan.secs / 30).max(1));
    let mut rss = Vec::new();
    while Instant::now() < until {
        rss.push(rss_kib());
        tokio::time::sleep(sample).await;
    }
    let mut bots = Vec::with_capacity(runs.len());
    for r in runs {
        bots.push(r.await.unwrap());
    }

    let h = holds(&s.srv);
    let delta: [u64; 32] = std::array::from_fn(|i| h[i] - base_holds[i]);
    let steps: u64 = delta.iter().sum();
    let (p50, p99, p999) = (quantile_us(&delta, 0.5), quantile_us(&delta, 0.99), quantile_us(&delta, 0.999));
    let max_us = delta.iter().rposition(|&n| n > 0).map_or(0, |i| 1u64 << (i + 1));
    let slow = s.srv.holds.slow.load(Ordering::Relaxed) - base_slow;
    let (tasks, online) = s.step(|w| (w.task_names(), w.sessions.len()));
    let grown: Vec<_> = {
        let mut names: std::collections::BTreeSet<_> = tasks.iter().collect();
        names.retain(|n| tasks.iter().filter(|t| t == n).count() > base_tasks.iter().filter(|t| t == n).count());
        names.into_iter().collect()
    };
    let (base_tasks, tasks) = (base_tasks.len(), tasks.len());
    let warps = counters.warps.load(Ordering::Relaxed);
    let gaps = gaps.lock().unwrap().clone();
    let late: Vec<u64> = gaps.iter().map(|g| g.saturating_sub(PROBE_MS)).collect();
    let third = rss.len() / 3;
    let (rss_first, rss_last) = (median(&rss[..third.max(1)]), median(&rss[rss.len() - third.max(1)..]));
    eprintln!(
        "soak: {} bots {} s: {steps} steps ({:.0}/s), hold p50 < {p50} µs, p99 < {p99} µs, p99.9 < {p999} µs, \
         max < {max_us} µs, over {HOLD_WARN:?}: {slow}; packets to bots {}; closed {}; warps {warps}, failed {}; tasks {base_tasks} -> {tasks}; \
         probe runs {}, lateness median {} ms max {} ms; RSS KiB first third {rss_first}, last third {rss_last}",
        plan.bots,
        plan.secs,
        steps as f64 / plan.secs as f64,
        counters.packets.load(Ordering::Relaxed),
        counters.closed.load(Ordering::Relaxed),
        counters.warp_failed.load(Ordering::Relaxed),
        gaps.len(),
        median(&late),
        late.iter().max().copied().unwrap_or(0),
    );

    assert_eq!(counters.closed.load(Ordering::Relaxed), 0, "no bot was kicked (outbound cap, M13)");
    assert_eq!(online, plan.bots, "every bot is still online");
    assert!(p99 <= plan.p99_us, "lock-hold p99 bucket bound {p99} µs > {} µs", plan.p99_us);
    assert_eq!(slow, 0, "no hold over the {HOLD_WARN:?} watchdog threshold");
    // the period counts from dispatch: each run's few ms of lateness add up, so allow 1 %
    assert!((gaps.len() as u64 + 2) * 100 >= plan.secs * 1000 / PROBE_MS * 99, "probe runs: {}", gaps.len());
    assert!(late.iter().all(|&l| l < 100), "scheduler drift: max lateness {:?} ms", late.iter().max());
    assert_eq!(counters.warp_failed.load(Ordering::Relaxed), 0, "every warp completed");
    assert!(warps >= plan.bots as u64, "bots changed maps during the run: {warps}");
    // a leak of one task per bot must fail; a few transient tasks may still be alive when the bots stop
    assert!(tasks <= base_tasks + 5, "task count grew {base_tasks} -> {tasks}: {grown:?}");
    assert!(rss_last <= rss_first + rss_first / 10 + 16 * 1024, "RSS not flat: {rss_first} -> {rss_last} KiB");

    s.shutdown().await;
    drop(bots);
    s.stop().await;
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn soak_smoke() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    // debug build sharing the CPU with the rest of the suite: 4 ms; the 1 ms bound is the release run's
    soak(Plan { bots: 20, secs: 10, warmup_secs: 12, p99_us: 4096 }).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "soak: 200 bots for 30 min; run with --ignored"]
async fn soak_200_bots_30_min() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let secs = env("LUMERIS_SOAK_SECS", 1800).max(1);
    let bots = env("LUMERIS_SOAK_BOTS", 200) as usize;
    // p99 < 1 ms
    soak(Plan { bots, secs, warmup_secs: (secs / 10).clamp(15, 120), p99_us: 1024 }).await;
}
