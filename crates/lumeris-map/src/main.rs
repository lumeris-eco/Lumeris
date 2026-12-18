//! lumeris-map binary: config, data load, DB, login link, listener, tasks, console, shutdown.
//! Usage: `lumeris-map [--dir <Bin>]`; `<Bin>` holds `Config/LumerisMap.xml` and the game data (default `.`).

mod config;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result, bail};
use lumeris_db::data::{DataConfig, DataRoot, GameData};
use lumeris_db::pg::Db;
use lumeris_map_core::core::{shutdown, startup};
use lumeris_map_core::db_writer::DbWriter;
use lumeris_map_core::link::{self, LinkConfig};
use lumeris_map_core::server::Server;
use lumeris_map_core::quest::seasonal;
use lumeris_map_core::{console, hooks, l10n, extras, stats};
use sqlx::postgres::PgConnectOptions;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let mut dir = PathBuf::from(".");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--dir" => dir = args.next().context("--dir needs a path")?.into(),
            _ => bail!("usage: lumeris-map [--dir <Bin>]"),
        }
    }
    // config first (parse errors are fatal), then logging at its <LogLevel>
    let mut cfg = config::load(&dir.join("Config/LumerisMap.xml"))?;
    config::apply_env(&mut cfg, lumeris_lib::env::process)?;
    let level = if cfg.log_level & 16 != 0 { "debug" } else { "info" };
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(format!("{level},sqlx=warn")));
    tracing_subscriber::fmt().with_env_filter(filter).init();
    tracing::info!("LumerisMap {} starting", env!("CARGO_PKG_VERSION"));
    tracing::info!("{}", l10n::ENGLISH.initialization.unwrap_or(""));
    if cfg.login_pass == "lumeris" {
        tracing::warn!("login-link password is the default \"lumeris\"; change <LoginPass> in LumerisMap.xml");
    }
    // client encoding: an unknown label warns and keeps UTF-8
    if !lumeris_lib::text::set_client_encoding(&cfg.client_encoding) {
        tracing::warn!("unknown <clientEncoding> {:?}: using UTF-8", cfg.client_encoding);
    }
    // language: case-sensitive name, unknown is fatal
    let lang = cfg.language.as_deref().unwrap_or("");
    let strings = l10n::by_name(lang).with_context(|| format!("unknown <language> {lang:?}"))?;
    l10n::set_language(strings);
    tracing::info!("language: {}", l10n::describe(strings));
    if cfg.db_port == 3306 {
        tracing::warn!("<dbport> is 3306 (the MySQL port); this server needs PostgreSQL, usually 5432");
    }
    lumeris_map_core::config::install(cfg);
    let cfg = lumeris_map_core::config::cfg();

    // game data (hosted maps are set up in `startup::new_world`; spawns and fictitious actors in `load_overlays`)
    let data_cfg = DataConfig::from_labels(&cfg.db_encoding, &cfg.client_encoding)?;
    let root = DataRoot::new(&dir);
    let (mut gd, report) = GameData::load(&root, &data_cfg).context("loading game data")?;
    tracing::info!("game data loaded: {} files", report.stats.len());
    // seasonal events drop disabled NPCs before the table is installed
    let seasonal = seasonal::load(&dir.join("Config/events.json"));
    seasonal.apply_to_npcs(&mut gd.npcs);
    seasonal::install(seasonal);
    lumeris_scripts_quests::amis_tutorial::chain_navi(&mut gd.navi);
    lumeris_scripts_quests::amis_tutorial::add_quests(&mut gd.quests);
    lumeris_scripts_quests::dem_tutorial_2::add_quests(&mut gd.quests);
    lumeris_db::install(gd);

    // skills, then GM command levels
    hooks::install(lumeris_skill::install(&[lumeris_skill_defs_1::ROWS, lumeris_skill_defs_2::ROWS, lumeris_skill_defs_3::ROWS]));
    extras::gm::gm_levels_init(&dir.join("Config/GMCommand.csv"))?;

    // DB before the link: the server object needs it (the order is not visible to clients)
    let opts = PgConnectOptions::new()
        .host(&cfg.db_host)
        .port(cfg.db_port)
        .username(&cfg.db_user)
        .password(&cfg.db_pass)
        .database(&cfg.db_name);
    let db = Db::connect_with(opts).await.context("connecting to PostgreSQL")?;
    db.migrate().await.context("running migrations")?;
    let (queue, writer) = DbWriter::start(db.clone());

    let mut world = startup::new_world(queue)?;
    // script registry
    let sets: Vec<&'static [lumeris_map_core::script::EventDef]> = [
        &[&lumeris_scripts::EVENTS[..], &lumeris_scripts::portals::PORTALS[..]][..],
        lumeris_scripts_acropolis::SETS,
        lumeris_scripts_quests::SETS,
        lumeris_scripts_fields::SETS,
        lumeris_scripts_misc::SETS,
    ]
    .concat();
    world.script.registry = lumeris_map_core::script::Registry::build(&sets);
    world.script.npc_visibility = |pc, npc| {
        lumeris_scripts_quests::amis_tutorial::npc_visible(pc, npc)
            .or_else(|| lumeris_scripts_quests::ancient_ark::npc_visible(pc, npc))
    };
    startup::load_overlays(&mut world, &root);
    let srv = Server::new(world, Some(db.clone()));

    // login link: wait for the first IDENTIFIED, then keep reconnecting in the background
    let (id_tx, id_rx) = tokio::sync::oneshot::channel();
    let link_srv = srv.clone();
    let (up, rejected) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let (link_up, link_rejected) = (up.clone(), rejected.clone());
    tokio::spawn(async move {
        let e = link::run(link_srv.clone(), LinkConfig::from_cfg(), Some(id_tx)).await;
        tracing::error!("{e}");
        if !link_up.load(Ordering::SeqCst) {
            std::process::exit(1);
        }
        // players may be online: the normal shutdown saves them first, then the process exits non-zero
        link_rejected.store(true, Ordering::SeqCst);
        link_srv.shutdown.notify_one();
    });
    // a dropped sender means the link task is exiting the process
    let _ = id_rx.await;
    up.store(true, Ordering::SeqCst);

    startup::after_link(&srv, &db).await?;
    tokio::spawn(extras::web::run(srv.clone()));

    // bind (fatal on failure), then the system tasks (after the DB)
    let listener = TcpListener::bind(("0.0.0.0", cfg.port)).await.with_context(|| format!("binding port {}", cfg.port))?;
    startup::start_tasks(&srv);
    if cfg.online_statistics
        && let Ok(t) = std::fs::read_to_string(dir.join("Config/OnlineStatisticTemplate.htm"))
    {
        let path = dir.join(cfg.statistic_page_path.replace('\\', "/"));
        tokio::spawn(stats::run(srv.clone(), t.trim_start_matches('\u{feff}').to_owned(), path));
    }
    // console, then the accept loop
    tokio::spawn(console::run(srv.clone()));
    tracing::info!("{}", l10n::strings().accepting_client.unwrap_or(""));
    tracing::info!("accepting clients on port {}", cfg.port);
    tokio::select! {
        _ = startup::accept(srv.clone(), listener) => {}
        _ = srv.shutdown.notified() => {}
        r = tokio::signal::ctrl_c() => r?,
        _ = sigterm() => {}
    }
    tracing::info!("shutting down");
    shutdown::shutdown(srv, Some(writer)).await;
    if rejected.load(Ordering::SeqCst) {
        std::process::exit(1);
    }
    Ok(())
}

#[cfg(unix)]
async fn sigterm() {
    match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
        Ok(mut s) => {
            s.recv().await;
        }
        Err(_) => std::future::pending().await,
    }
}

#[cfg(not(unix))]
async fn sigterm() {
    std::future::pending().await
}
