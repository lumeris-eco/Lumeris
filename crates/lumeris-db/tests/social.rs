//! Social test vectors plus PostgreSQL tests of the party/ring/BBS/gift queries.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use chrono::NaiveDateTime;
use lumeris_db::announce::{self, Announce, parse_announce};
use lumeris_db::bitmask::BitMask;
use lumeris_db::data::{DataConfig, DataRoot, LoadCx};
use lumeris_db::event::{EnshuEndCondition, Wave, load_enshu, load_odwar, parse_enshu};
use lumeris_db::global::PcJob;
use lumeris_db::ids::{CharId, PartyId, RingId};
use lumeris_db::model::{Gift, NewChar};
use lumeris_db::pg::Db;
use lumeris_db::social::{
    MASTER_RIGHTS, MemberRef, NO_SLOT, Party, Ring, RingElection, RingFameTable, RingRight, Team, load_ring_fame,
    parse_ring_fame,
};
use sqlx::postgres::PgPool;

fn root() -> Option<DataRoot> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../run");
    if dir.join("DB").is_dir() {
        Some(DataRoot::new(dir))
    } else {
        eprintln!("run/ missing: skipped");
        None
    }
}

fn cfg() -> DataConfig {
    DataConfig::from_labels("utf-8", "shift_jis").unwrap()
}

fn m(id: u32) -> MemberRef {
    MemberRef { char_id: CharId(id), name: format!("c{id}"), job: PcJob(id as u16) }
}

fn fame_table() -> RingFameTable {
    let levels: String = (1..=40)
        .map(|l| {
            let f = [0, 278, 589][(l as usize).saturating_sub(16).min(2)];
            format!("<Level><Level>{l}</Level><Fame>{}</Fame></Level>", if l > 18 { 19847 } else { f })
        })
        .collect();
    parse_ring_fame(&format!("<RingFame>{levels}</RingFame>"))
}

#[test]
fn ring_fame_xml() {
    let Some(r) = root() else { return };
    let cfg = cfg();
    let mut cx = LoadCx::new(&r, &cfg);
    let t = load_ring_fame(&mut cx).unwrap();
    let stat = cx.report.get("DB/RingFame.xml").unwrap();
    assert_eq!((stat.rows, stat.keys, stat.dups, stat.errors), (40, 40, 0, 0));
    let fame = |l: u32| t.levels.get(&l).unwrap().fame;
    assert_eq!((fame(1), fame(16), fame(17), fame(40)), (0, 0, 278, 19847));
    let above_16: Vec<u32> = (17..=40).map(fame).collect();
    assert_eq!(
        above_16,
        [
            278, 589, 936, 1321, 1745, 2210, 2719, 3273, 3874, 4524, 5225, 5979, 6788, 7653, 8577, 9561, 10608, 11719,
            12897, 14143, 15459, 16847, 18309, 19847
        ]
    );
    assert!((1..=16).all(|l| fame(l) == 0));
    let mut ring = Ring::default();
    let keys: Vec<i32> = (1..=17).map(|i| ring.new_member(m(i), &t)).collect();
    assert_eq!((keys[0], keys[15], keys[16]), (8, 23, -1), "ring slots on the shipped table");
    for (f, want) in [(0, 16), (277, 16), (278, 17), (589, 18), (19846, 39), (19847, 40), (1_000_000, 40)] {
        assert_eq!(t.max_member_count(f), want, "fame {f}");
    }
    assert_eq!(RingFameTable::default().max_member_count(1_000_000), 0);
}

#[test]
fn ring_fame_stops_at_first_missing_level() {
    let t = parse_ring_fame(
        "<R><Level><Level>1</Level><Fame>0</Fame></Level><Level><Level>3</Level><Fame>0</Fame></Level></R>",
    );
    assert_eq!(t.max_member_count(0), 1);
    // bad number: the element is skipped, the record (level 0) is still stored, last wins
    let t = parse_ring_fame(
        "<R><Level><Level>1</Level><Fame>x</Fame></Level><Level><Level>1</Level><Fame>5</Fame></Level></R>",
    );
    assert_eq!((t.levels.len(), t.levels.get(&1).unwrap().fame), (1, 5));
    assert!(parse_ring_fame("<R><unclosed></R>").levels.is_empty());
}

#[test]
fn ring_slots() {
    let t = fame_table();
    assert_eq!(t.max_member_count(0), 16);
    let mut ring = Ring::default();
    let keys: Vec<i32> = (1..=16).map(|i| ring.new_member(m(i), &t)).collect();
    assert_eq!((keys[0], keys[15]), (8, 23));
    assert_eq!(ring.new_member(m(17), &t), -1);
    assert_eq!(ring.member_count(), 16);
    assert_eq!(ring.new_member(m(5), &t), 12, "existing member keeps its key");
    assert_eq!(ring.index_of(CharId(99)), -1);
    ring.rights.get_mut(&9).unwrap().set_value(RingRight::KickRight as i32, true);
    ring.delete_member(CharId(2));
    assert!(!ring.rights.contains_key(&9) && !ring.is_member(CharId(2)));
    assert_eq!(ring.new_member(m(17), &t), 9);
    assert_eq!(ring.rights[&9], BitMask::default(), "rights reset on reuse");
}

#[test]
fn ring_leader_and_election() {
    let t = fame_table();
    let mut ring = Ring::default();
    for i in 1..=4 {
        ring.new_member(m(i), &t);
    }
    ring.leader = CharId(1);
    ring.rights.insert(8, BitMask { value: MASTER_RIGHTS });
    assert!(!ring.set_leader(CharId(1)), "already master");
    assert!(!ring.set_leader(CharId(9)), "not a member");
    assert!(ring.set_leader(CharId(3)));
    assert_eq!((ring.leader, ring.rights[&8].value, ring.rights[&10].value), (CharId(3), 0, MASTER_RIGHTS));

    let ends = chrono::NaiveDateTime::default();
    ring.election = Some(RingElection { candidate: CharId(2), ends, votes: [CharId(4)].into() });
    assert!(!ring.election_won(), "2 of 4 is not more than half");
    ring.election.as_mut().unwrap().votes.insert(CharId(9));
    assert!(!ring.election_won(), "a non-member vote does not count");
    ring.delete_member(CharId(1));
    assert!(ring.election_won(), "2 of 3 after a member left");
    ring.delete_member(CharId(4));
    assert!(!ring.election.as_ref().unwrap().votes.contains(&CharId(4)), "a leaving voter's vote is dropped");
    ring.delete_member(CharId(2));
    assert!(ring.election.is_none(), "a leaving candidate ends the election");
}

#[test]
fn party_and_team_slots() {
    let mut p = Party::default();
    assert_eq!(p.new_member(m(1)), 0);
    assert_eq!((p.new_member(m(2)), p.new_member(m(3))), (1, 2));
    p.delete_member(CharId(2));
    assert_eq!(p.new_member(m(4)), 1);
    for i in 5..=9 {
        p.new_member(m(i));
    }
    assert_eq!(p.member_count(), 8);
    assert_eq!(p.new_member(m(10)), NO_SLOT);
    assert_eq!(p.member_count(), 8);
    assert_eq!(p.index_of(CharId(10)), 255);
    p.delete_member(CharId(10)); // removes key 255: no-op
    assert_eq!(p.member_count(), 8);
    assert_eq!(p.search_member(CharId(4)).map(|x| x.name.as_str()), Some("c4"));

    let mut t = Team::default();
    assert_eq!(t.max_member, 8);
    for i in 1..=8 {
        assert_eq!(t.new_member(m(i)), (i - 1) as u8);
    }
    assert_eq!(t.new_member(m(9)), NO_SLOT);
    assert_eq!((t.member_count(), t.index_of(CharId(9))), (8, 255));
}

#[test]
fn odwar_xml() {
    let Some(r) = root() else { return };
    let cfg = cfg();
    let mut cx = LoadCx::new(&r, &cfg);
    let db = load_odwar(&mut cx).unwrap();
    assert_eq!(db.len(), 1);
    let w = db.get(&12021000).unwrap();
    assert_eq!(w.symbol_trash, 14460000);
    assert_eq!(w.start_time.iter().map(|(&d, &h)| (d, h)).collect::<Vec<_>>(), [(6, 21)]);
    let syms: Vec<_> = w.symbols.values().map(|s| (s.id, s.mob_id, s.x, s.y)).collect();
    assert_eq!(
        syms,
        [
            (1, 14450000, 42, 128),
            (2, 14450001, 73, 128),
            (3, 14450002, 110, 128),
            (4, 14450003, 89, 62),
            (5, 14450004, 89, 192),
            (6, 14450005, 128, 85),
            (7, 14450006, 128, 170)
        ]
    );
    assert_eq!((w.dem_champ.len(), w.dem_champ[0], w.dem_champ[11]), (12, 14310001, 14320201));
    assert_eq!((w.dem_normal.len(), w.dem_normal[0], w.dem_normal[25]), (26, 19070004, 14270900));
    assert_eq!(w.boss, [14470000]);
    assert_eq!(w.wave_weak, Some(Wave { dem_champ: 0, dem_normal: 5 }));
    assert_eq!(w.wave_strong, Some(Wave { dem_champ: 1, dem_normal: 10 }));
    assert_eq!(cx.report.get("DB/ODWar.xml").unwrap().errors, 0);
}

#[test]
fn odwar_synthetic() {
    let db = lumeris_db::event::parse_odwar(
        "<ODWars><ODWar><Map>5</Map><Mob>1</Mob>\
         <Symbol id='1' x='1' y='2'>10</Symbol><Symbol id='1' x='3' y='4'>11</Symbol><Symbol id='2' x='300' y='1'>12</Symbol>\
         <Schedules><Schedule time='21'>6</Schedule><Schedule time='9'>6</Schedule><Schedule time='25'>1</Schedule></Schedules>\
         <WaveWeak><Other/></WaveWeak></ODWar></ODWars>",
    );
    let w = db.get(&5).unwrap();
    assert_eq!(w.symbols.values().map(|s| (s.id, s.mob_id)).collect::<Vec<_>>(), [(1, 10)], "dup id: first wins");
    assert_eq!(w.start_time.iter().map(|(&d, &h)| (d, h)).collect::<Vec<_>>(), [(6, 21)]);
    assert!(w.dem_champ.is_empty() && w.boss.is_empty(), "<Mob> directly under <ODWar> is ignored");
    assert_eq!((w.wave_weak, w.wave_strong), (Some(Wave::default()), None));
}

#[test]
fn enshu_xml() {
    let Some(r) = root() else { return };
    let cfg = cfg();
    let mut cx = LoadCx::new(&r, &cfg);
    let db = load_enshu(&mut cx).unwrap();
    let keys: Vec<u32> = db.iter().map(|e| e.template_map_id).collect();
    assert_eq!(keys, [10023000, 10032000, 10064000, 10042000, 10034000, 20020000, 50249000]);
    for e in db.iter() {
        assert_eq!((e.end_condition, e.max_duration_sec), (EnshuEndCondition::Timer, 1800));
        assert!(e.statues.is_empty() && e.glints.is_empty() && e.leaders.is_empty());
    }
    let sp = |k: u32| db.get(&k).unwrap().spawns.iter().map(|(&f, &xy)| (f, xy)).collect::<Vec<_>>();
    assert_eq!(sp(10023000), [(1, (40, 128)), (2, (216, 128)), (4, (128, 40)), (8, (128, 216))]);
    assert_eq!(sp(10032000), [(1, (218, 192)), (2, (13, 64)), (4, (141, 38)), (8, (38, 166))]);
    assert_eq!(sp(10064000), [(1, (243, 230)), (2, (64, 38)), (4, (166, 141)), (8, (13, 243))]);
    assert_eq!(sp(10042000), [(1, (243, 218)), (2, (77, 115)), (4, (64, 13)), (8, (38, 205))]);
    assert_eq!(sp(10034000), [(1, (218, 13)), (2, (64, 166)), (4, (38, 64)), (8, (218, 243))]);
    assert_eq!(sp(20020000), [(1, (243, 128)), (2, (13, 128)), (4, (128, 38)), (8, (128, 243))]);
    assert_eq!(sp(50249000), sp(10023000));
    assert_eq!(cx.report.get("DB/EnshuMap.xml").unwrap().errors, 0);
}

#[test]
fn enshu_synthetic() {
    let one = |body: &str| {
        let db = parse_enshu(&format!("<EnshuMaps><EnshuMap><Map>1</Map>{body}</EnshuMap></EnshuMaps>"));
        db.get(&1).unwrap().clone()
    };
    assert_eq!(one("<EndCondition> LeaderDead </EndCondition>").end_condition, EnshuEndCondition::LeaderDead);
    assert_eq!(one("<EndCondition>allstatuesdown</EndCondition>").end_condition, EnshuEndCondition::AllStatuesDown);
    assert_eq!(
        one("<EndCondition>LeaderDead</EndCondition><EndCondition>Timerx</EndCondition>").end_condition,
        EnshuEndCondition::Timer
    );
    assert_eq!(one("<MaxDurationSec>0</MaxDurationSec>").max_duration_sec, 1800);
    assert_eq!(one("<MaxDurationSec> 600 </MaxDurationSec>").max_duration_sec, 600);
    assert!(one("<Spawn faction=\"1\" x=\"300\" y=\"1\"/>").spawns.is_empty());
    let e = one(
        "<Spawn faction='1' x='1' y='1'/><Spawn faction='1' x='2' y='3'/><Statue faction='2' x='4' y='5'>99</Statue><Leader x='1' y='1'>7</Leader>",
    );
    assert_eq!(e.spawns.get(&1), Some(&(2, 3)), "last wins per faction");
    assert_eq!((e.statues.len(), e.statues[0].mob_id, e.leaders.len()), (1, 99, 0));
}

#[test]
fn announce_csv() {
    if let Some(r) = root() {
        let cfg = cfg();
        let mut cx = LoadCx::new(&r, &cfg);
        assert!(announce::load(&mut cx).unwrap().is_empty());
    }
    assert_eq!(
        parse_announce("60000,300000,Hello, world\n#x,1,2\n\n1,0,zero period\nx,1,bad\n1,2\n5,6,ok"),
        [
            Announce { due_ms: 60000, period_ms: 300000, text: "Hello".into() },
            Announce { due_ms: 5, period_ms: 6, text: "ok".into() }
        ]
    );
}

// ---- PostgreSQL (LUMERIS_TEST_PG) ---------------------------------------------------------------

struct TestDb {
    db: Db,
    admin: PgPool,
    name: String,
}

async fn test_db(tag: &str) -> TestDb {
    static N: AtomicU32 = AtomicU32::new(0);
    let base = std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG");
    let name = format!("lumeris_test_social_{tag}_{}_{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
    let admin = PgPool::connect(&base).await.expect("PostgreSQL at LUMERIS_TEST_PG reachable");
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)")))
        .execute(&admin)
        .await
        .unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE \"{name}\""))).execute(&admin).await.unwrap();
    let db = Db::connect(&format!("{base}/{name}")).await.unwrap();
    db.migrate().await.unwrap();
    TestDb { db, admin, name }
}

impl TestDb {
    async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned())).fetch_one(self.db.pool()).await.unwrap()
    }
    async fn finish(self) {
        self.db.pool().close().await;
        lumeris_db::pg::drop_database(&self.admin, &self.name).await.unwrap();
    }
    /// A char row with `job`; returns its id.
    async fn char(&self, name: &str, job: u8) -> CharId {
        let nc = NewChar { account_id: 1, name: name.into(), slot: 0, ..NewChar::default() };
        let id = self.db.create_char(&nc, &[], &[]).await.unwrap();
        sqlx::query("UPDATE \"char\" SET job=$1 WHERE char_id=$2")
            .bind(i16::from(job))
            .bind(i64::from(id))
            .execute(self.db.pool())
            .await
            .unwrap();
        CharId(id)
    }
}

fn member_of(id: CharId, name: &str, job: u16) -> MemberRef {
    MemberRef { char_id: id, name: name.into(), job: PcJob(job) }
}

#[tokio::test]
async fn pg_party() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("party").await;
    let (a, b, c) = (t.char("A", 1).await, t.char("B", 2).await, t.char("C", 3).await);
    let mut p = Party { name: "x".repeat(40), leader: a, ..Party::default() };
    p.new_member(member_of(a, "A", 1));
    t.db.new_party(&mut p).await.unwrap();
    assert_ne!(p.id, PartyId(0));
    assert_eq!(t.count("SELECT COUNT(*) FROM partymember").await, 1);

    p.new_member(member_of(b, "B", 2));
    p.new_member(member_of(c, "C", 3));
    p.delete_member(b);
    p.new_member(member_of(CharId(9999), "ghost", 0)); // char row missing: dropped on load
    t.db.save_party(&p).await.unwrap();
    t.db.save_party(&p).await.unwrap(); // idempotent
    assert_eq!(t.count("SELECT COUNT(*) FROM partymember").await, 3);

    let got = t.db.get_party(p.id).await.unwrap().expect("party restored (Q1 option A)");
    assert_eq!(got.name.chars().count(), 30, "clipped to varchar(30)");
    assert_eq!(got.leader, a);
    let slots: Vec<_> = got.members.iter().map(|(&k, m)| (k, m.char_id, m.name.as_str(), m.job)).collect();
    assert_eq!(slots, [(0, a, "A", PcJob(1)), (1, c, "C", PcJob(3))]);

    // leader gone -> None
    let mut p2 = Party { name: "p2".into(), leader: CharId(4242), ..Party::default() };
    t.db.new_party(&mut p2).await.unwrap();
    assert!(t.db.get_party(p2.id).await.unwrap().is_none());
    assert!(t.db.get_party(PartyId(77777)).await.unwrap().is_none());

    t.db.delete_party(p.id).await.unwrap();
    assert!(t.db.get_party(p.id).await.unwrap().is_none());
    assert_eq!(t.count(&format!("SELECT COUNT(*) FROM partymember WHERE party_id={}", p.id.0)).await, 0);
    t.finish().await;
}

#[tokio::test]
async fn pg_ring() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("ring").await;
    let fame = fame_table();
    let (a, b, c) = (t.char("A", 1).await, t.char("B", 2).await, t.char("C", 3).await);
    let mut r = Ring { name: "Knights".into(), ..Ring::default() };
    assert!(t.db.new_ring(&mut r).await.unwrap());
    let mut dup = Ring { name: "kNIGHTS ".into(), ..Ring::default() };
    assert!(!t.db.new_ring(&mut dup).await.unwrap(), "name taken case-insensitively");
    assert_eq!(dup.id, RingId(0));

    r.leader = c;
    r.fame = 278;
    r.ff_id = 7;
    for (id, n, j) in [(a, "A", 1), (b, "B", 2), (c, "C", 3)] {
        r.new_member(member_of(id, n, j), &fame);
    }
    r.rights.get_mut(&10).unwrap().set_value(RingRight::RingMaster as i32, true);
    r.rights.get_mut(&8).unwrap().value = -1; // -1 as i32, stored in an unsigned column
    t.db.save_ring(&r, true).await.unwrap();
    assert_eq!(t.count("SELECT COUNT(*) FROM ringmember").await, 3);

    let got = t.db.get_ring(r.id, &fame).await.unwrap().expect("ring");
    assert_eq!((got.name.as_str(), got.leader, got.fame, got.ff_id), ("Knights", c, 278, 7));
    let keys: Vec<_> = got.members.iter().map(|(&k, m)| (k, m.char_id, got.rights[&k].value)).collect();
    assert_eq!(keys, [(8, c, 1), (9, a, -1), (10, b, 0)], "leader seated first, then by slot");

    // save without members keeps them; a NULL ff_id reads as 0
    t.db.save_ring(&Ring { members: Default::default(), ..r.clone() }, false).await.unwrap();
    sqlx::query("UPDATE ring SET ff_id=NULL").execute(t.db.pool()).await.unwrap();
    let got = t.db.get_ring(r.id, &fame).await.unwrap().unwrap();
    assert_eq!((got.member_count(), got.ff_id), (3, 0));

    // fame table caps reloaded members (leader always seated)
    let small = parse_ring_fame("<R><Level><Level>1</Level><Fame>0</Fame></Level></R>");
    let got = t.db.get_ring(r.id, &small).await.unwrap().unwrap();
    assert_eq!(got.members.keys().copied().collect::<Vec<_>>(), [8]);
    assert_eq!(got.members[&8].char_id, c);

    t.db.ring_emblem_update(r.id, &[0x89, 1, 2]).await.unwrap();
    let e: Vec<u8> = sqlx::query_scalar("SELECT emblem FROM ring").fetch_one(t.db.pool()).await.unwrap();
    assert_eq!(e, [0x89, 1, 2]);
    assert_eq!(t.count("SELECT COUNT(*) FROM ring WHERE emblem_date IS NOT NULL").await, 1);

    // an election round-trips with its votes, and a save without one clears them
    let ends = NaiveDateTime::parse_from_str("2026-12-17 12:00:00", "%Y-%m-%d %H:%M:%S").unwrap();
    let mut with_vote = r.clone();
    with_vote.election = Some(RingElection { candidate: a, ends, votes: [b].into() });
    t.db.save_ring(&with_vote, false).await.unwrap();
    let got = t.db.get_ring(r.id, &fame).await.unwrap().unwrap();
    assert_eq!(got.election, with_vote.election);
    t.db.save_ring(&r, false).await.unwrap();
    assert!(t.db.get_ring(r.id, &fame).await.unwrap().unwrap().election.is_none());
    assert_eq!(t.count("SELECT COUNT(*) FROM ringvote").await, 0);

    t.db.save_ring(&with_vote, false).await.unwrap();
    t.db.delete_ring(r.id).await.unwrap();
    assert!(t.db.get_ring(r.id, &fame).await.unwrap().is_none());
    assert_eq!(t.count("SELECT COUNT(*) FROM ringmember").await, 0);
    assert_eq!(t.count("SELECT COUNT(*) FROM ringvote").await, 0);
    t.finish().await;
}

#[tokio::test]
async fn pg_bbs() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("bbs").await;
    for i in 0..7 {
        assert!(t.db.bbs_new_post(CharId(1), "poster", 3, &format!("t{i}"), "body").await.unwrap());
    }
    assert!(t.db.bbs_new_post(CharId(1), "p", 4, "other board", "x").await.unwrap());
    assert!(!t.db.bbs_new_post(CharId(1), &"n".repeat(31), 3, "t", "c").await.unwrap());
    assert!(!t.db.bbs_new_post(CharId(1), "p", 3, &"é".repeat(257), "c").await.unwrap());
    assert!(t.db.bbs_new_post(CharId(1), "p", 3, &"é".repeat(256), "c").await.unwrap());
    // same-second posts: newest id first
    sqlx::query("UPDATE bbs SET postdate='2024-01-01 00:00:00'").execute(t.db.pool()).await.unwrap();
    let p1 = t.db.get_bbs_page(3, 1).await.unwrap();
    let titles: Vec<_> = p1.iter().map(|p| p.title.chars().next().unwrap()).collect();
    assert_eq!(titles, ['é', 't', 't', 't', 't']);
    assert_eq!(p1[1].title, "t6");
    let p2 = t.db.get_bbs_page(3, 2).await.unwrap();
    assert_eq!(p2.iter().map(|p| p.title.as_str()).collect::<Vec<_>>(), ["t2", "t1", "t0"]);
    assert_eq!(p2[0].date, NaiveDateTime::parse_from_str("2024-01-01 00:00:00", "%Y-%m-%d %H:%M:%S").unwrap());
    assert!(t.db.get_bbs_page(3, 0).await.unwrap().is_empty());
    assert!(t.db.get_bbs_page(3, -5).await.unwrap().is_empty());
    assert!(t.db.get_bbs_page(3, i32::MAX).await.unwrap().is_empty());
    assert!(t.db.get_mail(CharId(1)).is_empty());
    t.finish().await;
}

#[tokio::test]
async fn pg_delete_gift_only_that_gift() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("gift").await;
    let g = |a: u32| Gift {
        account_id: a,
        sender: "s".into(),
        title: "t".into(),
        items: vec![(100, 1)],
        ..Gift::default()
    };
    let g1 = t.db.add_gift(&g(1)).await.unwrap();
    t.db.add_gift(&g(1)).await.unwrap();
    t.db.add_gift(&g(2)).await.unwrap();
    assert!(t.db.delete_gift(g1).await.unwrap());
    assert!(!t.db.delete_gift(g1).await.unwrap());
    assert!(!t.db.delete_gift(u32::MAX).await.unwrap());
    assert_eq!(t.count("SELECT COUNT(*) FROM gifts").await, 2);
    assert_eq!(t.db.get_gifts(1).await.unwrap().len(), 1);
    t.finish().await;
}
