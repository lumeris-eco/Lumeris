//! lumeris-login [--config path] [--data-dir path] [create-account <user> <password>]

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use lumeris_db::item::data::ItemDb;
use lumeris_db::pg::Db;
use lumeris_login::config::{self, Config};
use sqlx::postgres::PgConnectOptions;
use tokio::net::TcpListener;

/// Discrete options, not a URL: `dbhost` may be an IPv6 literal or a Unix-socket directory (leading `/`).
fn db_options(c: &Config) -> PgConnectOptions {
    PgConnectOptions::new().host(&c.db_host).port(c.db_port).username(&c.db_user).password(&c.db_pass).database(&c.db_name)
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut config_path = PathBuf::from("Config/LumerisLogin.xml");
    let mut data_dir = PathBuf::from(".");
    let mut rest = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--config" => config_path = args.next().context("--config needs a path")?.into(),
            "--data-dir" => data_dir = args.next().context("--data-dir needs a path")?.into(),
            _ => rest.push(a),
        }
    }
    let mut cfg = config::load(&config_path)?;
    cfg.apply_env(lumeris_lib::env::process)?;
    // `<LogLevel>` bit 16 in the config file = Debug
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

    match rest.as_slice() {
        [] => {}
        [cmd, user, pass] if cmd == "create-account" => {
            let id = db.create_account(user, pass).await?;
            println!("created account {user} (id {id})");
            return Ok(());
        }
        // password from stdin, so it stays out of argv (ps) and shell history
        [cmd, user] if cmd == "create-account" => {
            let mut pass = String::new();
            std::io::stdin().read_line(&mut pass)?;
            let pass = pass.trim_end_matches(['\r', '\n']);
            if pass.is_empty() {
                bail!("empty password on stdin");
            }
            let id = db.create_account(user, pass).await?;
            println!("created account {user} (id {id})");
            return Ok(());
        }
        // prints the new codes; hand each one out once
        [cmd, item, rest @ ..] if cmd == "create-ticket" && rest.len() <= 2 => {
            let num = |i: usize, default: u32| rest.get(i).map_or(Ok(default), |v| v.parse::<u32>());
            let (item_id, qty, n) = (item.parse::<u32>()?, num(0, 1)?, num(1, 1)?);
            let qty = u16::try_from(qty).ok().filter(|&q| q > 0).context("count must be 1..=65535")?;
            if !(1..=1000).contains(&n) {
                bail!("number of tickets must be 1..=1000");
            }
            let items = ItemDb::load(&data_dir.join("DB"), cfg.db_encoding).context("loading DB/item*.csv")?;
            if items.get(item_id).is_none() {
                bail!("unknown item id {item_id}");
            }
            let mut made = Vec::new();
            while made.len() < n as usize {
                let codes: Vec<String> = (made.len()..n as usize).map(|_| ticket_code()).collect();
                made.extend(db.create_item_tickets(&codes, item_id, qty).await?);
            }
            for c in made {
                println!("{c}");
            }
            return Ok(());
        }
        _ => bail!(
            "usage: lumeris-login [--config path] [--data-dir path] [create-account <user> [<password>]] (no password: read from stdin)\n       lumeris-login create-ticket <item id> [count] [number of tickets]"
        ),
    }

    let items = ItemDb::load(&data_dir.join("DB"), cfg.db_encoding).context("loading DB/item*.csv")?;
    let listener = TcpListener::bind(("0.0.0.0", cfg.port)).await?;
    tracing::info!("accepting clients on port {}", cfg.port);
    tokio::select! {
        _ = lumeris_login::run(cfg, db, items, listener) => {}
        r = tokio::signal::ctrl_c() => {
            r?;
            tracing::info!("shutting down");
        }
    }
    Ok(())
}

/// A random 16-digit item ticket code.
fn ticket_code() -> String {
    format!("{:016}", rand::random_range(0..10_000_000_000_000_000u64))
}
