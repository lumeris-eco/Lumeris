//! Validation server binary, `[--config path]`. Accounts are shared with the login server (its `create-account`).

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use lumeris_db::pg::Db;
use lumeris_validation::config::{self, Config};
use sqlx::postgres::PgConnectOptions;
use tokio::net::TcpListener;

/// Discrete options, not a URL: `dbhost` may be an IPv6 literal or a Unix-socket directory (leading `/`).
fn db_options(c: &Config) -> PgConnectOptions {
    PgConnectOptions::new().host(&c.db_host).port(c.db_port).username(&c.db_user).password(&c.db_pass).database(&c.db_name)
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut config_path = PathBuf::from("Config/LumerisValidation.xml");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--config" => config_path = args.next().context("--config needs a path")?.into(),
            _ => bail!("usage: lumeris-validation [--config path]"),
        }
    }
    let mut cfg = config::load(&config_path)?;
    cfg.apply_env(lumeris_lib::env::process)?;
    // LogLevel bit 16 = debug
    let level = if cfg.log_level & 16 != 0 { "debug" } else { "info" };
    // RUST_LOG overrides; sqlx query logging is noise even at debug.
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(format!("{level},sqlx=warn")));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    if cfg.db_port == 3306 {
        tracing::warn!("<dbport> is 3306 (the MySQL port); this server needs PostgreSQL, usually 5432");
    }
    let db = Db::connect_with(db_options(&cfg)).await.context("connecting to PostgreSQL")?;
    db.migrate().await.context("running migrations")?;

    if cfg.client_version_lock && !cfg.client_version_whitelist.is_empty() {
        tracing::info!("client version lock: ENABLED, whitelist = {:?} (GM bypass enabled)", cfg.client_version_whitelist);
    } else {
        tracing::info!("client version lock: DISABLED (accepting all client versions)");
    }
    let listener = TcpListener::bind(("0.0.0.0", cfg.port)).await?;
    tracing::info!("accepting clients on port {}", cfg.port);
    tokio::select! {
        _ = lumeris_validation::run(cfg, db, listener) => {}
        r = tokio::signal::ctrl_c() => {
            r?;
            tracing::info!("shutting down");
        }
    }
    Ok(())
}
