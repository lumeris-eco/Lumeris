//! Persistence: blob vectors, never-panic decoders, and PostgreSQL schema/transaction tests
//! against the dev server (`LUMERIS_TEST_PG`, one throwaway database per test).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{NaiveDate, NaiveDateTime};
use lumeris_db::model::NewChar;
use lumeris_db::persist::*;
use lumeris_db::pg::{Db, DbError, char::job_basic};
use sqlx::PgPool;

// ---- blobs -----------------------------------------------------------------------------------

#[test]
fn skill_blob_round_trip() {
    let full = skill_blob::encode(&[(2115, 1), (100, 3)]);
    assert_eq!(full, [2, 0, 0, 0, 0x43, 8, 0, 0, 1, 0x64, 0, 0, 0, 3]);
    // skill 100 marked `no_save`: the caller leaves it out and it is not counted
    assert_eq!(skill_blob::encode(&[(2115, 1)]), [1, 0, 0, 0, 0x43, 8, 0, 0, 1]);
    assert_eq!(skill_blob::encode(&[]), [0, 0, 0, 0]);
    assert_eq!(skill_blob::decode(&full).unwrap(), [(2115, 1), (100, 3)]);
    // count 3 with one entry: rejected as truncated
    assert!(skill_blob::decode(&[3, 0, 0, 0, 0x43, 8, 0, 0, 1]).is_err());
    // trailing bytes are ignored
    assert_eq!(skill_blob::decode(&[1, 0, 0, 0, 0x43, 8, 0, 0, 1, 9, 9]).unwrap(), [(2115, 1)]);
}

fn var(ints: &[(&str, i32)], masks: &[(&str, i32)], strs: &[(&str, &str)]) -> VarBlob {
    VarBlob {
        ints: ints.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        masks: masks.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        strs: strs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
    }
}

#[test]
fn var_blob_round_trip() {
    let v = var(&[("a", 5)], &[("m", 257)], &[("k", "v")]);
    let b = v.encode();
    #[rustfmt::skip]
    let want = [
        1, 0, 0, 0, 1, 0, 0, 0, 0x61, 5, 0, 0, 0,
        1, 0, 0, 0, 1, 0, 0, 0, 0x6D, 1, 1, 0, 0,
        1, 0, 0, 0, 1, 0, 0, 0, 0x6B, 1, 0, 0, 0, 0x76,
    ];
    assert_eq!(b, want);
    assert_eq!(VarBlob::decode(&b).unwrap(), v);
    assert_eq!(VarBlob::default().encode(), [0; 12]);
    let kin = var(&[("金", -1)], &[], &[]).encode();
    assert_eq!(kin, [1, 0, 0, 0, 3, 0, 0, 0, 0xE9, 0x87, 0x91, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0]);
    // duplicate key: last wins
    let mut dup = vec![2, 0, 0, 0, 1, 0, 0, 0, 0x61, 1, 0, 0, 0, 1, 0, 0, 0, 0x61, 2, 0, 0, 0];
    dup.extend([0; 8]);
    assert_eq!(VarBlob::decode(&dup).unwrap(), var(&[("a", 2)], &[], &[]));
    // invalid UTF-8 becomes U+FFFD (lossy decode)
    let bad = [1, 0, 0, 0, 1, 0, 0, 0, 0xFF, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(VarBlob::decode(&bad).unwrap(), var(&[("\u{FFFD}", 7)], &[], &[]));
}

/// Every proper prefix fails, and bit flips never panic.
fn never_panics(valid: &[u8], decode: impl Fn(&[u8]) -> bool) {
    for n in 0..valid.len() {
        assert!(!decode(&valid[..n]), "prefix {n} decoded");
    }
    let mut seed = 0x9E37_79B9u32;
    for _ in 0..20_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let mut b = valid.to_vec();
        let i = seed as usize % (b.len() * 8);
        b[i / 8] ^= 1 << (i % 8);
        decode(&b);
    }
}

#[test]
fn var_blob_prefix_and_bitflip_never_panic() {
    let v = var(&[("a", 5), ("bb", -3)], &[("m", 257)], &[("k", "v"), ("名前", "値")]);
    never_panics(&v.encode(), |b| VarBlob::decode(b).is_ok());
}

#[test]
fn skill_blob_prefix_and_bitflip_never_panic() {
    never_panics(&skill_blob::encode(&[(2115, 1), (100, 3), (982, 5)]), |b| skill_blob::decode(b).is_ok());
}

#[test]
fn blob_caps() {
    // a count larger than the cap or than the bytes left allocates nothing and fails
    assert!(skill_blob::decode(&10_001i32.to_le_bytes()).is_err());
    assert!(skill_blob::decode(&i32::MAX.to_le_bytes()).is_err());
    assert!(skill_blob::decode(&(-1i32).to_le_bytes()).is_err());
    assert!(VarBlob::decode(&100_001i32.to_le_bytes()).is_err());
    let mut long_key = vec![1, 0, 0, 0];
    long_key.extend(((64 << 10) + 1i32).to_le_bytes());
    long_key.extend(vec![b'a'; (64 << 10) + 1 + 4 + 8]);
    assert!(VarBlob::decode(&long_key).is_err());
}

#[test]
fn job_basic_follows_actor_pc() {
    for (job, basic) in [(0, 0), (1, 1), (3, 1), (5, 1), (7, 1), (11, 11), (17, 11), (117, 111), (115, 111), (9, 0), (120, 0), (2, 0)] {
        assert_eq!(job_basic(job), basic, "{job}");
    }
}

// ---- PostgreSQL ------------------------------------------------------------------------------

struct TestDb {
    db: Db,
    admin: PgPool,
    name: String,
}

async fn test_db(tag: &str) -> TestDb {
    static N: AtomicU32 = AtomicU32::new(0);
    let base = std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG");
    let name = format!("lumeris_persist_{tag}_{}_{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
    let admin = PgPool::connect(&base).await.expect("PostgreSQL at LUMERIS_TEST_PG reachable");
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"))).execute(&admin).await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE \"{name}\""))).execute(&admin).await.unwrap();
    let db = Db::connect(&format!("{base}/{name}")).await.unwrap();
    db.migrate().await.unwrap();
    TestDb { db, admin, name }
}

impl TestDb {
    async fn exec(&self, sql: &str) {
        sqlx::query(sqlx::AssertSqlSafe(sql.to_owned())).execute(self.db.pool()).await.unwrap();
    }
    async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned())).fetch_one(self.db.pool()).await.unwrap()
    }
    async fn finish(self) {
        self.db.pool().close().await;
        lumeris_db::pg::drop_database(&self.admin, &self.name).await.unwrap();
    }
    /// A fresh account with one char; returns (account_id, char_id).
    async fn new_char(&self, name: &str) -> (u32, u32) {
        let acc = self.db.create_account(name, "pw").await.unwrap();
        let nc = NewChar { account_id: acc, name: name.into(), map_id: 10023000, x: 128, y: 129, ..Default::default() };
        let c = self.db.create_char(&nc, b"inv", b"ware").await.unwrap();
        (acc, c)
    }
}

fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, mi, s).unwrap()
}

/// Every column of the char row set to a distinctive value, with the integer edges.
fn full_row(char_id: u32, account_id: u32) -> CharRow {
    CharRow {
        char_id,
        account_id,
        name: "Saved".into(),
        race: 2,
        gender: 1,
        job: 7,
        hairstyle: 65535,
        haircolor: 255,
        wig: 3,
        face: 4,
        mapid: 4294967295,
        x: 255,
        y: 1,
        dir: 7,
        lv: 110,
        lv1: 5,
        jlv1: 50,
        jlv2x: 51,
        jlv2t: 52,
        jlv3: 53,
        jointjlv: 54,
        questremaining: 65535,
        slot: 2,
        hp: u32::MAX,
        max_hp: 1,
        mp: 2,
        max_mp: 3,
        sp: 4,
        max_sp: 5,
        str: 6,
        dex: 7,
        intel: 8,
        vit: 9,
        agi: 10,
        mag: 11,
        statspoint: 12,
        skillpoint: 13,
        skillpoint2x: 14,
        skillpoint2t: 15,
        skillpoint3: 16,
        exstatpoint: 17,
        exskillpoint: 18,
        gold: i64::MIN,
        cexp: u64::MAX,
        jexp: 19,
        jjexp: 20,
        explorerexp: u64::MAX - 1,
        save_map: 21,
        save_x: 22,
        save_y: 23,
        possession_target: 24,
        questid: 25,
        questendtime: Some(dt(2026, 12, 3, 1, 2, 3)),
        queststatus: 2,
        questcurrentcount1: -1,
        questcurrentcount2: i32::MAX,
        questcurrentcount3: i32::MIN,
        questresettime: dt(2026, 12, 4, 0, 0, 0),
        fame: 26,
        party: 27,
        ring: 28,
        golem: 29,
        cp: 30,
        ecoin: 31,
        ncpoint: 32,
        wrp: -33,
        ep: 34,
        eplogindate: dt(1, 1, 1, 0, 0, 0),
        epgreetingdate: dt(2026, 1, 2, 3, 4, 5),
        epused: -35,
        cl: 36,
        tailstyle: 37,
        wingstyle: 38,
        wingcolor: 39,
        usingpaper_id: 40,
        title_id: 41,
        abyssfloor: -42,
        dualjobid: 3,
        pageexp: 43,
    }
}

fn full_save(char_id: u32, account_id: u32) -> CharSave {
    let mut stamps = [0; STAMP_GENRES];
    stamps[1] = 5; // Pururu, slots One|Three
    stamps[21] = 0x3FF;
    let furn = |place, item_id| FurnitureRow { place, item_id, pict_id: 9, x: -1, y: 2, z: 3, xaxis: 4, yaxis: 5, zaxis: 6, motion: 65535, name: "chair".into() };
    CharSave {
        row: full_row(char_id, account_id),
        cvar: var(&[("a", 5)], &[("m", 257)], &[("k", "v")]),
        avar: Some(var(&[("acc", 1)], &[], &[])),
        papers: vec![PaperRow { paper_id: 7, lv: 2, value: u64::MAX }, PaperRow { paper_id: 3, lv: 1, value: 0 }],
        fgardens: vec![
            FGardenRow { id: 0, garden_no: 1, parts: [1, 2, 3, 4, 5, 6, 7, 8], fuel: 9, storage_cap: 100, furniture: vec![furn(1, 30), furn(0, 20), furn(0, 10)] },
            FGardenRow { id: 0, garden_no: 2, parts: [0; 8], fuel: 0, storage_cap: 200, furniture: vec![] },
        ],
        navi: vec![
            NaviRow { category_id: 1, event_id: 5, state: 1, display_steps: 0b011, finished_steps: 0b010 },
            NaviRow { category_id: 1, event_id: 1, state: 1, display_steps: 1, finished_steps: 0 },
        ],
        items: Some((b"inventory v6".to_vec(), Some(b"warehouse v6".to_vec()))),
        skills: Some(SkillRow { jobbasic: 1, joblv: 50, jobexp: u64::MAX, skillpoint: 1, skillpoint2x: 2, skillpoint2t: 3, skillpoint3: 4, skills: vec![(2115, 1), (904, 3), (956, 2), (982, 0)] }),
        dualjob: Some(DualJobSave { rows: vec![DualJobRow { series: 1, level: 2, exp: 3 }, DualJobRow { series: 3, level: 4, exp: u64::MAX }], series: 3, skills: vec![(100, 1), (101, 2)] }),
        stamps,
    }
}

#[tokio::test]
async fn save_char_load_char_round_trip() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("roundtrip").await;
    let db = &t.db;
    let (acc, c) = t.new_char("Alpha").await;
    assert!(db.load_char(c + 100).await.unwrap().is_none());

    let s = full_save(c, acc);
    let mut account = db.get_account("Alpha").await.unwrap().unwrap();
    account.bank = 777;
    let ids = db.save_char(&s, Some(&account)).await.unwrap();
    assert_eq!(ids.fgardens.iter().map(|g| g.0).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(db.get_account("Alpha").await.unwrap().unwrap().bank, 777);

    let r = db.load_char(c).await.unwrap().unwrap();
    assert_eq!(r.row, s.row);
    assert_eq!(r.cvar, s.cvar);
    assert_eq!(Some(&r.avar), s.avar.as_ref());
    assert_eq!(r.papers, [PaperRow { paper_id: 3, lv: 1, value: 0 }, PaperRow { paper_id: 7, lv: 2, value: u64::MAX }]);
    assert_eq!(r.inventory.as_deref(), Some(&b"inventory v6"[..]));
    assert_eq!(r.warehouse.as_deref(), Some(&b"warehouse v6"[..]));
    assert_eq!(r.skills, s.skills); // job 7 GLADIATOR -> jobbasic 1
    assert_eq!(r.stamps, s.stamps);
    // the diverged event is one row, the default event none
    assert_eq!(r.navi, [s.navi[0]]);
    assert_eq!(t.count(&format!("SELECT COUNT(*) FROM navi WHERE char_id={c}")).await, 1);
    let mut gardens = s.fgardens.clone();
    for (g, (_, id)) in gardens.iter_mut().zip(&ids.fgardens) {
        g.id = *id;
    }
    assert_eq!(r.fgardens, gardens);
    let d = s.dualjob.as_ref().unwrap();
    assert_eq!((&r.dualjob, &r.dualjob_skills), (&d.rows, &d.skills));
    assert_eq!(r.vshop, (0, 0));

    // saving again is idempotent and keeps the garden ids
    assert_eq!(db.save_char(&s, None).await.unwrap(), ids);
    assert_eq!(db.load_char(c).await.unwrap().unwrap().fgardens, gardens);

    // avar None leaves the account vars alone; items None leaves the blobs alone
    let mut s2 = s.clone();
    s2.avar = None;
    s2.items = None;
    s2.cvar = VarBlob::default();
    db.save_char(&s2, None).await.unwrap();
    let r2 = db.load_char(c).await.unwrap().unwrap();
    assert_eq!((Some(&r2.avar), r2.cvar, r2.inventory), (s.avar.as_ref(), VarBlob::default(), Some(b"inventory v6".to_vec())));

    // item 31156406's 54-char name: cut to the varchar(50) column, the save still succeeds
    let mut s3 = s.clone();
    s3.fgardens[0].furniture[0].name = "Sky Castle Block Triangular Prism (Horizontal) 1 x 0.5".into();
    db.save_char(&s3, None).await.unwrap();
    let f = &db.load_char(c).await.unwrap().unwrap().fgardens[0].furniture[0];
    assert_eq!(f.name, "Sky Castle Block Triangular Prism (Horizontal) 1 x");

    // a char that does not exist (or another account's) is not saved
    let mut other = s.clone();
    other.row.account_id = acc + 1;
    assert!(matches!(db.save_char(&other, None).await, Err(DbError::BadRow(_))));
    t.finish().await;
}

#[tokio::test]
async fn save_char_failing_step_changes_nothing() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("atomic").await;
    let db = &t.db;
    let (acc, c) = t.new_char("Beta").await;
    let before = db.load_char(c).await.unwrap().unwrap();
    let mut s = full_save(c, acc);
    // two papers with the same id: the primary key fails while papers are written, after the char row and vars
    s.papers = vec![PaperRow { paper_id: 7, lv: 1, value: 1 }, PaperRow { paper_id: 7, lv: 2, value: 2 }];
    let mut account = db.get_account("Beta").await.unwrap().unwrap();
    account.bank = 5;
    assert!(db.save_char(&s, Some(&account)).await.is_err());
    assert_eq!(db.load_char(c).await.unwrap().unwrap(), before);
    assert_eq!(db.get_account("Beta").await.unwrap().unwrap().bank, 0);
    for tbl in ["cvar", "another_paper", "navi", "stamp", "skill", "dualjob"] {
        assert_eq!(t.count(&format!("SELECT COUNT(*) FROM {tbl}")).await, 0, "{tbl}");
    }
    assert_eq!(t.count("SELECT COUNT(*) FROM fgarden").await, 0);
    assert_eq!(t.count("SELECT COUNT(*) FROM avar").await, 0);
    t.finish().await;
}

#[tokio::test]
async fn load_char_refuses_a_bad_blob() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("badblob").await;
    let (_, c) = t.new_char("Gamma").await;
    t.exec(&format!("INSERT INTO cvar(char_id,\"values\") VALUES ({c},'\\x0300000001')")).await;
    assert!(matches!(t.db.load_char(c).await, Err(DbError::BadBlob { table: "cvar", .. })));
    t.exec(&format!("DELETE FROM cvar WHERE char_id={c}")).await;
    t.exec(&format!("INSERT INTO skill(char_id,skills,jobbasic) VALUES ({c},'\\x030000004308000001',0)")).await;
    assert!(matches!(t.db.load_char(c).await, Err(DbError::BadBlob { table: "skill", .. })));
    t.finish().await;
}

#[tokio::test]
async fn skills_per_basic_job() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("partner").await;
    let db = &t.db;
    let (_, c) = t.new_char("Delta").await;
    let sword = SkillRow { jobbasic: 1, joblv: 10, skills: vec![(2115, 1)], ..Default::default() };
    let fencer = SkillRow { jobbasic: 11, joblv: 20, skills: vec![(904, 2)], ..Default::default() };
    db.save_skills(c, &sword).await.unwrap();
    db.save_skills(c, &fencer).await.unwrap();
    assert_eq!(db.load_skills(c, 1).await.unwrap(), Some(sword));
    assert_eq!(db.load_skills(c, 11).await.unwrap(), Some(fencer));
    assert_eq!(db.load_skills(c, 21).await.unwrap(), None);
    t.finish().await;
}

#[tokio::test]
async fn papers_per_char() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("papers").await;
    let db = &t.db;
    let (_, c1) = t.new_char("Eps").await;
    let (_, c2) = t.new_char("Zeta").await;
    let p = [PaperRow { paper_id: 7, lv: 3, value: 9 }];
    db.save_papers(c1, &p).await.unwrap();
    db.save_papers(c2, &p).await.unwrap();
    assert_eq!(db.load_char(c1).await.unwrap().unwrap().papers, p);
    assert_eq!(db.load_char(c2).await.unwrap().unwrap().papers, p);
    t.finish().await;
}

#[tokio::test]
async fn mob_guide_keeps_every_mob() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("mob_guide").await;
    let db = &t.db;
    let (_, c) = t.new_char("Eta").await;
    db.save_mob_guide(c, 10000000, true).await.unwrap();
    db.save_mob_guide(c, 10000001, true).await.unwrap();
    db.save_mob_guide(c, 10000000, true).await.unwrap();
    assert_eq!(db.load_mob_guide(c).await.unwrap(), [(10000000, true), (10000001, true)]);
    t.finish().await;
}

#[tokio::test]
async fn stamp_rows() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("stamps").await;
    let db = &t.db;
    let (_, c) = t.new_char("Theta").await;
    db.save_stamp(c, 1, 5).await.unwrap();
    assert_eq!(t.count(&format!("SELECT COUNT(*) FROM stamp WHERE char_id={c} AND stamp_id=1 AND value=5")).await, 1);
    // genre 22 does not exist: ignored with a warning instead of aborting the load
    db.save_stamp(c, 22, 1).await.unwrap();
    let r = db.load_char(c).await.unwrap().unwrap();
    let mut want = [0; STAMP_GENRES];
    want[1] = 5;
    assert_eq!(r.stamps, want);
    t.finish().await;
}

#[tokio::test]
async fn server_vars() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("server_vars").await;
    let db = &t.db;
    let mut v = ServerVars::default();
    v.strs.insert("x".into(), "a'b".into());
    v.strs.insert("long".into(), "z".repeat(500));
    v.ints.insert("x".into(), 1);
    v.masks.insert("x".into(), -1);
    v.dicts.insert("d".into(), BTreeMap::from([("k1".into(), 5), ("k'2".into(), -6)]));
    db.save_server_vars(&v).await.unwrap();
    assert_eq!(db.load_server_vars().await.unwrap(), v);
    // a full replace drops removed names
    v.ints.clear();
    db.save_server_vars(&v).await.unwrap();
    assert_eq!(db.load_server_vars().await.unwrap(), v);
    // an unparsable row is skipped
    t.exec("INSERT INTO svar(name,type,content) VALUES ('bad',1,'abc')").await;
    assert_eq!(db.load_server_vars().await.unwrap(), v);
    t.finish().await;
}

#[tokio::test]
async fn flying_castle() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("ff").await;
    let db = &t.db;
    t.exec("INSERT INTO ring(ring_id,name) VALUES (1,'R1'),(2,'R2')").await;
    let a = db.ff_create(&FfRow { ring_id: 1, name: "R1".into(), content: "c".into(), level: 1, ..Default::default() }).await.unwrap();
    let b = db.ff_create(&FfRow { ring_id: 2, name: "R2".into(), content: "c".into(), level: 1, ..Default::default() }).await.unwrap();
    assert_ne!(a, b);
    // player castle ids never collide with the server castle's furniture key
    assert!(a > lumeris_db::pg::garden::SERVER_FF_ID && b > lumeris_db::pg::garden::SERVER_FF_ID);
    assert!(sqlx::query("INSERT INTO ff(ff_id,ring_id,name,content,level) VALUES (99999,1,'x','c',1)").execute(db.pool()).await.is_err());
    assert_eq!(t.count("SELECT ff_id FROM ring WHERE ring_id=2").await, i64::from(b));
    assert_eq!(db.ff_ring_id(b).await.unwrap(), 2);
    assert_eq!(db.ff_ring_id(999).await.unwrap(), 0);

    let ff = FfRow { ff_id: a, ring_id: 1, name: "Renamed'".into(), content: "hello".into(), level: 3, expand_point: 4, attraction_expand: 5, furniture_expand: 6, farm_level: 7, farm_harvest_count: u32::MAX };
    let furn: Vec<_> = (0..5).map(|p| FurnitureRow { place: 4 - p, item_id: u32::MAX, pict_id: u32::from(p), motion: 65535, name: "it's".into(), ..Default::default() }).collect();
    let plot = |harvested, furrow| CropPlotRow { ff_id: a, furrow, product_count: 65535, planted_time: dt(2026, 1, 1, 9, 0, 0), harvested, ..Default::default() };
    let crops = FfCrops { plots: vec![plot(false, 2), plot(true, 1), plot(false, 0)], harvest: vec![(10, 99), (11, 1)], book: vec![(0, 10000000), (1, 3)] };
    db.ff_save(&FfSave { ff: ff.clone(), furniture: furn.clone(), crops: crops.clone() }).await.unwrap();
    assert_eq!(db.ff_get(a).await.unwrap(), Some(ff.clone()));
    let (f, c) = db.ff_furniture(a).await.unwrap();
    assert_eq!(f, furn);
    assert_eq!(c.plots.iter().map(|p| p.furrow).collect::<Vec<_>>(), [2, 0]); // harvested plot dropped
    assert!(c.plots.iter().all(|p| p.product_count == 65535 && !p.harvested));
    assert_eq!((c.harvest, c.book), (crops.harvest, crops.book));
    assert_eq!(db.ff_list().await.unwrap().len(), 2);

    db.server_ff_save(&furn[..2]).await.unwrap();
    assert_eq!(db.server_ff_load().await.unwrap(), furn[..2]);
    assert_eq!(db.ff_furniture(a).await.unwrap().0, furn);
    t.finish().await;
}

#[tokio::test]
async fn vshop_delta_is_atomic() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("vshop").await;
    let db = &t.db;
    let (acc, _) = t.new_char("Iota").await;
    let tasks: Vec<_> = (0..20)
        .map(|_| {
            let db = db.clone();
            tokio::spawn(async move { db.add_vshop(acc, 10, 1).await.unwrap() })
        })
        .collect();
    for h in tasks {
        h.await.unwrap();
    }
    assert_eq!(db.get_vshop(acc).await.unwrap(), (200, 20));
    assert_eq!(db.add_vshop(acc, -50, 0).await.unwrap(), (150, 20));
    // below zero fails and changes nothing
    assert!(db.add_vshop(acc, -151, 0).await.is_err());
    assert_eq!(db.get_vshop(acc).await.unwrap(), (150, 20));
    assert!(db.add_vshop(acc + 1, 1, 0).await.is_err());
    t.finish().await;
}

#[tokio::test]
async fn partial_saves() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("partial").await;
    let db = &t.db;
    let (acc, c) = t.new_char("Kappa").await;
    assert_eq!(db.get_char_name(c).await.unwrap().as_deref(), Some("Kappa"));
    assert_eq!(db.get_char_name(c + 1).await.unwrap(), None);

    // save_var writes both; update_cvar edits cvar only
    db.save_var(c, &var(&[("BondMaster", 1)], &[], &[]), Some(&var(&[("acc", 9)], &[], &[]))).await.unwrap();
    db.update_cvar(c, |v| *v.ints.entry("BondMaster".into()).or_default() += 1).await.unwrap();
    let r = db.load_char(c).await.unwrap().unwrap();
    assert_eq!((r.cvar.ints["BondMaster"], r.avar.ints["acc"]), (2, 9));
    assert!(db.save_var(c + 1, &VarBlob::default(), None).await.is_err());
    assert!(db.update_cvar(c + 1, |_| ()).await.is_err());

    db.save_wrp(c, -5).await.unwrap();
    assert_eq!(db.load_char(c).await.unwrap().unwrap().row.wrp, -5);

    // dual job: the skills of other series are kept when one series is saved
    db.save_dualjob(c, &[DualJobRow { series: 1, level: 5, exp: 6 }], 1, Some(&[(1, 1)])).await.unwrap();
    db.save_dualjob(c, &[DualJobRow { series: 1, level: 5, exp: 6 }, DualJobRow { series: 2, level: 1, exp: 0 }], 2, Some(&[(2, 2)])).await.unwrap();
    db.save_dualjob(c, &[DualJobRow { series: 1, level: 7, exp: 8 }, DualJobRow { series: 2, level: 1, exp: 0 }], 2, None).await.unwrap();
    let (rows, skills) = db.load_dualjob(c, 1).await.unwrap();
    assert_eq!((rows[0], skills), (DualJobRow { series: 1, level: 7, exp: 8 }, vec![(1, 1)]));
    assert_eq!(db.load_dualjob(c, 2).await.unwrap().1, [(2, 2)]);

    // tamaire
    let lend = TamaireLendingRow { char_id: c, jobtype: 2, baselv: 50, postdue: dt(2026, 12, 5, 0, 0, 0), comment: "hi'".into(), renters: vec![] };
    // create never stores renters (renter1..4 are inserted as 0)
    db.create_tamaire_lending(&TamaireLendingRow { renters: vec![7], ..lend.clone() }).await.unwrap();
    assert_eq!(db.get_tamaire_lending(c).await.unwrap(), Some(lend.clone()));
    let mut lend2 = TamaireLendingRow { jobtype: 9, comment: "bye".into(), renters: vec![1, 2, 3, 4, 5], ..lend.clone() };
    db.save_tamaire_lending(&lend2).await.unwrap();
    lend2.jobtype = 2; // never updated
    lend2.renters.truncate(4); // a fifth renter is dropped
    assert_eq!(db.get_tamaire_lending(c).await.unwrap(), Some(lend2.clone()));
    let rent = TamaireRentalRow { char_id: c, rentdue: dt(2026, 12, 6, 0, 0, 0), currentlender: 1, lastlender: 2 };
    db.create_tamaire_rental(&rent).await.unwrap();
    let rent2 = TamaireRentalRow { currentlender: 0, lastlender: 1, ..rent };
    db.save_tamaire_rental(&rent2).await.unwrap();
    let r = db.load_char(c).await.unwrap().unwrap();
    assert_eq!((r.tamaire_lending, r.tamaire_rental), (Some(lend2), Some(rent2)));
    db.delete_tamaire_lending(c).await.unwrap();
    db.delete_tamaire_rental(c).await.unwrap();
    assert_eq!((db.get_tamaire_lending(c).await.unwrap(), db.get_tamaire_rental(c).await.unwrap()), (None, None));
    let _ = acc;
    t.finish().await;
}

#[tokio::test]
async fn partner_round_trip() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("partner").await;
    let db = &t.db;
    let row = PartnerRow { pid: 1, name: "Pal'o".into(), lv: 1, aimode: 1, hp: 10, maxhp: 10, nextfeedtime: dt(2000, 1, 1, 0, 0, 0), mood: 100, ai_slot_count: 5, ai_slot_count_2: 5, ..Default::default() };
    let apid = db.create_partner(&row).await.unwrap();
    let rec = db.get_partner(apid).await.unwrap().unwrap();
    assert_eq!(rec.row, PartnerRow { apid, ..row.clone() });
    assert!((rec.equips.is_empty(), rec.cubes.is_empty(), rec.ai.is_empty()) == (true, true, true));

    let full = PartnerRecord {
        row: PartnerRow { apid, rb: true, texp: u64::MAX, rankexp: 5, injured: true, injury_start: Some(dt(2026, 1, 1, 0, 0, 0)), custom_ai2: true, ai_slot_count: 7, ..row.clone() },
        equips: vec![PartnerEquipRow { kind: 3, item_id: 9, count: 2, item: None }, PartnerEquipRow { kind: 1, item_id: 8, count: 1, item: Some(vec![1, 2, 3]) }, PartnerEquipRow { kind: 3, item_id: 7, count: 3, item: None }],
        cubes: vec![(2, 5), (1, 6), (4, 65535)],
        ai: vec![(1, 0, 3), (4, 1, 1), (8, 255, 2)],
    };
    db.save_partner(&full).await.unwrap();
    assert_eq!(db.get_partner(apid).await.unwrap().unwrap(), full);
    // row-only save keeps the children; slot counts below 5 read as 5
    db.save_partner_row(&PartnerRow { ai_slot_count: 1, ai_slot_count_2: 0, ..full.row.clone() }).await.unwrap();
    let back = db.get_partner(apid).await.unwrap().unwrap();
    assert_eq!((back.row.ai_slot_count, back.row.ai_slot_count_2, back.equips.len()), (5, 5, 3));
    assert!(db.get_partner(apid + 1).await.unwrap().is_none());

    assert_eq!(db.partner_memory_load(apid).await.unwrap(), None);
    db.partner_memory_save(apid, "sum", "[]").await.unwrap();
    db.partner_memory_save(apid, "sum2", "[1]").await.unwrap();
    assert_eq!(db.partner_memory_load(apid).await.unwrap(), Some(("sum2".into(), "[1]".into())));
    db.partner_memory_delete(apid).await.unwrap();
    assert_eq!(db.partner_memory_load(apid).await.unwrap(), None);
    db.partner_memory_save(0, "x", "y").await.unwrap();
    assert_eq!(t.count("SELECT COUNT(*) FROM partner_memory").await, 0);
    t.finish().await;
}
