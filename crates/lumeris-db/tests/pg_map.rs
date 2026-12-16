//! Map-server queries (online flags, API item claims, partner rows) against the dev
//! PostgreSQL (`LUMERIS_TEST_PG`, one throwaway database per test).

use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{Local, NaiveDate, NaiveDateTime, TimeDelta};
use lumeris_db::global::DATETIME_MIN;
use lumeris_db::model::NewChar;
use lumeris_db::persist::{PartnerRecord, PartnerRow};
use lumeris_db::pg::Db;
use lumeris_db::pg::map::{API_DONE, API_PENDING, ApiItemRow};
use sqlx::PgPool;

struct TestDb {
    db: Db,
    admin: PgPool,
    name: String,
}

async fn test_db(tag: &str) -> TestDb {
    static N: AtomicU32 = AtomicU32::new(0);
    let base = std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG");
    let name = format!("lumeris_pgmap_{tag}_{}_{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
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
    async fn scalar(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned())).fetch_one(self.db.pool()).await.unwrap()
    }
    async fn finish(self) {
        self.db.pool().close().await;
        lumeris_db::pg::drop_database(&self.admin, &self.name).await.unwrap();
    }
    async fn new_char(&self, name: &str) -> u32 {
        let acc = self.db.create_account(name, "pw").await.unwrap();
        let nc = NewChar { account_id: acc, name: name.into(), map_id: 10023000, x: 128, y: 129, ..Default::default() };
        self.db.create_char(&nc, b"inv", b"ware").await.unwrap()
    }
    async fn online(&self, char_id: u32) -> i64 {
        self.scalar(&format!("SELECT online::bigint FROM \"char\" WHERE char_id={char_id}")).await
    }
    async fn status(&self, id: u32) -> i64 {
        self.scalar(&format!("SELECT status::bigint FROM apiitem WHERE apiitem_id={id}")).await
    }
}

fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, mi, s).unwrap()
}

#[tokio::test]
async fn set_online_round_trip() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("online").await;
    let (a, b) = (t.new_char("Alpha").await, t.new_char("Beta").await);
    t.db.set_char_online(a, true).await.unwrap();
    t.db.set_char_online(b, true).await.unwrap();
    assert_eq!((t.online(a).await, t.online(b).await), (1, 1));
    t.db.set_char_online(a, false).await.unwrap();
    assert_eq!((t.online(a).await, t.online(b).await), (0, 1));
    t.db.set_char_online(a, true).await.unwrap();
    t.db.set_all_chars_offline().await.unwrap();
    assert_eq!((t.online(a).await, t.online(b).await), (0, 0));
    // unknown char: a plain UPDATE, so no row and no error
    t.db.set_char_online(b + 100, true).await.unwrap();
    t.finish().await;
}

#[tokio::test]
async fn delete_logs_before_cutoff() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("log").await;
    t.exec(
        "INSERT INTO log(eventtype,eventtime,src) VALUES \
         ('a','2026-01-01 00:00:00','x'),('b','2026-01-15 23:59:59','x'),('c','2026-01-16 00:00:00','x'),('d','2026-02-01 00:00:00','x')",
    )
    .await;
    assert_eq!(t.db.delete_logs_before(dt(2026, 1, 16, 0, 0, 0)).await.unwrap(), 2);
    assert_eq!(t.scalar("SELECT COUNT(*) FROM log").await, 2);
    assert_eq!(t.scalar("SELECT COUNT(*) FROM log WHERE eventtype IN ('c','d')").await, 2);
    t.finish().await;
}

#[tokio::test]
async fn char_exists_by_name() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("exists").await;
    let c = t.new_char("Gamma").await;
    assert!(t.db.char_exists(c).await.unwrap());
    assert!(!t.db.char_exists(c + 1).await.unwrap());
    assert!(!t.db.char_exists(u32::MAX).await.unwrap());
    t.finish().await;
}

#[tokio::test]
async fn insert_api_item_row() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("apiins").await;
    let before = Local::now().naive_local() - TimeDelta::seconds(1);
    let q = t.db.insert_api_item(7, 100, 3, API_PENDING).await.unwrap();
    let d = t.db.insert_api_item(7, 101, 65535, API_DONE).await.unwrap();
    assert_eq!(t.status(q).await, 0);
    assert_eq!(t.status(d).await, 1);
    assert_eq!(t.scalar(&format!("SELECT COUNT(*) FROM apiitem WHERE apiitem_id={q} AND process_time IS NULL")).await, 1);
    assert_eq!(t.scalar(&format!("SELECT COUNT(*) FROM apiitem WHERE apiitem_id={d} AND process_time=request_time")).await, 1);
    let req: NaiveDateTime = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT request_time FROM apiitem WHERE apiitem_id={q}"))).fetch_one(t.db.pool()).await.unwrap();
    assert!(req >= before && req.and_utc().timestamp_subsec_nanos() == 0);
    t.finish().await;
}

#[tokio::test]
async fn claim_api_items_once() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("claim").await;
    t.exec(
        "INSERT INTO apiitem(apiitem_id,char_id,item_id,qty,request_time,status) VALUES \
         (1,7,100,1,'2026-01-01 00:00:00',0),(2,7,999,2,'2026-01-03 00:00:00',0),(3,7,101,3,'2026-01-03 00:00:00',0),\
         (4,7,102,4,'2026-01-02 00:00:00',1),(5,8,100,5,'2026-01-05 00:00:00',0),(6,7,103,6,'2026-01-04 00:00:00',2)",
    )
    .await;
    let got = t.db.claim_api_items(7, |id| id != 999).await.unwrap();
    // newest request first, ties by id; the unknown item (999) is not returned
    assert_eq!(
        got,
        [
            ApiItemRow { apiitem_id: 3, item_id: 101, qty: 3, request_time: dt(2026, 1, 3, 0, 0, 0) },
            ApiItemRow { apiitem_id: 1, item_id: 100, qty: 1, request_time: dt(2026, 1, 1, 0, 0, 0) },
        ]
    );
    let st = [t.status(1).await, t.status(2).await, t.status(3).await, t.status(4).await, t.status(5).await, t.status(6).await];
    assert_eq!(st, [1, 2, 1, 1, 0, 2]);
    assert_eq!(t.scalar("SELECT COUNT(*) FROM apiitem WHERE apiitem_id IN (1,2,3) AND process_time IS NOT NULL").await, 3);
    // a second claim (as on a relog) finds nothing
    assert!(t.db.claim_api_items(7, |_| true).await.unwrap().is_empty());

    // revert only touches claimed (status 1) rows
    t.db.revert_api_items(&[1, 2, 3]).await.unwrap();
    let st = [t.status(1).await, t.status(2).await, t.status(3).await, t.status(4).await];
    assert_eq!(st, [0, 2, 0, 1]);
    assert_eq!(t.scalar("SELECT COUNT(*) FROM apiitem WHERE apiitem_id IN (1,3) AND process_time IS NULL").await, 2);
    assert_eq!(t.db.claim_api_items(7, |_| true).await.unwrap().iter().map(|r| r.apiitem_id).collect::<Vec<_>>(), [3, 1]);
    t.db.revert_api_items(&[]).await.unwrap();
    t.finish().await;
}

#[tokio::test]
async fn claim_api_items_atomic() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("claimrace").await;
    for i in 0..50 {
        t.db.insert_api_item(9, 100 + i, 1, API_PENDING).await.unwrap();
    }
    let claims: Vec<_> = (0..8)
        .map(|_| {
            let db = t.db.clone();
            tokio::spawn(async move { db.claim_api_items(9, |_| true).await.unwrap() })
        })
        .collect();
    let mut ids = Vec::new();
    for c in claims {
        ids.extend(c.await.unwrap().into_iter().map(|r| r.apiitem_id));
    }
    ids.sort_unstable();
    let n = ids.len();
    ids.dedup();
    assert_eq!((n, ids.len()), (50, 50), "every row claimed exactly once");
    assert_eq!(t.scalar("SELECT COUNT(*) FROM apiitem WHERE status=1").await, 50);
    t.finish().await;
}

/// `DATETIME_MIN` (the transfer reset) round-trips through `timestamp(0)`.
#[tokio::test]
async fn partner_nextfeedtime_min_round_trip() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("feedmin").await;
    let row = PartnerRow { pid: 1, name: "Pal".into(), lv: 1, aimode: 1, nextfeedtime: dt(2026, 5, 1, 12, 0, 0), ai_slot_count: 5, ai_slot_count_2: 5, ..Default::default() };
    let apid = t.db.create_partner(&row).await.unwrap();
    let rec = PartnerRecord { row: PartnerRow { apid, nextfeedtime: DATETIME_MIN, ..row }, equips: vec![], cubes: vec![], ai: vec![] };
    t.db.save_partner(&rec).await.unwrap();
    assert_eq!(t.db.get_partner(apid).await.unwrap().unwrap().row.nextfeedtime, DATETIME_MIN);
    t.db.save_partner_row(&PartnerRow { nextfeedtime: dt(2026, 5, 1, 12, 0, 0), ..rec.row.clone() }).await.unwrap();
    t.db.save_partner_row(&rec.row).await.unwrap();
    assert_eq!(t.db.get_partner(apid).await.unwrap().unwrap().row.nextfeedtime, DATETIME_MIN);
    t.finish().await;
}

/// A ticket is stored once, claimed once (also under a race) and can be made usable again only by its claimer.
#[tokio::test]
async fn item_ticket_claim_once() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("ticket").await;
    let codes = ["1234567890123456".to_string(), "1234567890123456".to_string(), "0000000000000001".to_string()];
    let made = t.db.create_item_tickets(&codes, 10000100, 3).await.unwrap();
    assert_eq!(made, [codes[0].clone(), codes[2].clone()], "a duplicate code is skipped");
    assert_eq!(t.db.claim_item_ticket("9999999999999999", 7).await.unwrap(), None, "unknown code");

    let claims: Vec<_> = (0..8)
        .map(|i| {
            let db = t.db.clone();
            tokio::spawn(async move { db.claim_item_ticket("1234567890123456", 100 + i).await.unwrap() })
        })
        .collect();
    let mut won = 0;
    for c in claims {
        if let Some(got) = c.await.unwrap() {
            assert_eq!(got, (10000100, 3));
            won += 1;
        }
    }
    assert_eq!(won, 1, "claimed exactly once");
    let owner = t.scalar("SELECT used_by FROM itemticket WHERE code='1234567890123456'").await as u32;
    t.db.unclaim_item_ticket("1234567890123456", owner + 1000).await.unwrap();
    assert_eq!(t.db.claim_item_ticket("1234567890123456", 1).await.unwrap(), None, "only the claimer unclaims");
    t.db.unclaim_item_ticket("1234567890123456", owner).await.unwrap();
    assert_eq!(t.db.claim_item_ticket("1234567890123456", 1).await.unwrap(), Some((10000100, 3)));
    t.finish().await;
}
