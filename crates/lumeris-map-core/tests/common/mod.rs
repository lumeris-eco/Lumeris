//! Shared integration-test helpers: PostgreSQL fixture, the real game data, `FakeLogin`, `TestClient`, `TestServer`.
//! Self-tests: `tests/common/main.rs`.
#![allow(dead_code, unused_imports)]

mod client;
mod login;
mod server;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

use lumeris_db::data::{DataConfig, DataRoot, GameData};
use lumeris_db::pg::Db;
use sqlx::PgPool;

pub use client::{match_golden, TestClient};
pub use login::{fake_login, FakeLogin, FAKE_PASSWORD};
pub use lumeris_map_core::testkit::{hex, op, TestWorld, FIXTURE_MAP};
pub use server::{TestServer, SECOND_MAP};

/// Dev Postgres URL (`LUMERIS_TEST_PG`).
pub fn pg_url() -> String {
    std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG")
}

/// A fresh, migrated database for one test; `drop_db` removes it.
pub struct PgFixture {
    pub db: Db,
    pub name: String,
    admin: PgPool,
}

impl PgFixture {
    pub async fn new(tag: &str) -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let base = pg_url();
        let name = format!(
            "lumeris_map_{tag}_{}_{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        );
        let admin = PgPool::connect(&base)
            .await
            .expect("PostgreSQL reachable (LUMERIS_TEST_PG)");
        for sql in [
            format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
            format!("CREATE DATABASE \"{name}\""),
        ] {
            sqlx::query(sqlx::AssertSqlSafe(sql))
                .execute(&admin)
                .await
                .unwrap();
        }
        let db = Db::connect(&format!("{base}/{name}")).await.unwrap();
        db.migrate().await.unwrap();
        Self { db, name, admin }
    }

    pub async fn drop_db(self) {
        self.db.pool().close().await;
        let sql = format!("DROP DATABASE \"{}\" WITH (FORCE)", self.name);
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&self.admin)
            .await
            .unwrap();
    }
}

/// The game data directory (the first ancestor of the crate holding it with a `DB` folder); prints "skipped" when
/// absent.
pub fn bin() -> Option<PathBuf> {
    let bin = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("run"))
        .find(|b| b.join("DB").is_dir());
    if bin.is_none() {
        eprintln!("run/ missing: skipped");
    }
    bin
}

/// The real game data, installed process-wide. `None` (and "skipped") when the data directory is absent or when this
/// binary installed the fixture first: keep real-data tests out of binaries that use `TestWorld`.
pub fn real_data() -> Option<&'static GameData> {
    static REAL: OnceLock<Option<&'static GameData>> = OnceLock::new();
    *REAL.get_or_init(|| {
        let root = DataRoot::new(bin()?);
        let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").unwrap();
        let (gd, _) = GameData::load(&root, &cfg).expect("run loads");
        let maps = gd.maps.maps.len();
        let g = lumeris_db::data::install(gd);
        let ours = g.maps.maps.len() == maps;
        if !ours {
            eprintln!("fixture data installed first in this test binary: skipped");
        }
        ours.then_some(g)
    })
}
