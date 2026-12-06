//! Console commands. Each line runs as one step under the world lock. On stdin EOF the task ends instead of
//! spinning on the closed stream.

use std::sync::Arc;

use lumeris_db::global::{pos_x16to8, pos_y16to8};
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::core::disconnect::logout;
use crate::db_writer::DbJob;
use crate::server::{Server, StepKind};
use crate::world::World;
use crate::{core, l10n};

/// What the console loop does after a line.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
}

/// One console line, under the world lock.
pub fn command(w: &mut World, line: &str) -> Outcome {
    let args: Vec<&str> = line.split(' ').collect();
    match args[0].to_lowercase().as_str() {
        "printthreads" => tracing::warn!("sessions: {}", w.sessions.len()),
        "printtaskinfo" => {
            let ai: usize = w.ai_runners.values().map(|r| r.active_count()).sum();
            tracing::warn!("Active AI count:{ai}");
            let names = w.task_names();
            tracing::warn!("Active Tasks:{}", names.len());
            for n in names {
                tracing::warn!("{n}");
            }
        }
        // per-connection byte counters are not kept, so `printband` only reports that bandwidth is not tracked
        "printband" => tracing::warn!("Bandwidth usage information: not tracked"),
        // `args[1..]` re-joined with single spaces, so empty tokens keep double spaces
        "announce" if args.len() > 1 => core::announce_all(w, &args[1..].join(" ")),
        "kick" if args.len() > 1 => {
            let found = w.online_players().find(|s| {
                w.sessions[s].pc.and_then(|k| w.pc(k).ok()).is_some_and(|p| p.name == args[1])
            });
            if let Some(sid) = found {
                logout(w, sid);
            }
        }
        "kick2" if args.len() > 1 => {
            // an id that does not parse as u32 is ignored
            let Ok(id) = args[1].parse::<u32>() else { return Outcome::Continue };
            let found = w.online_players().find(|s| w.sessions[s].char_id.is_some_and(|c| c.0 == id));
            if let Some(sid) = found {
                logout(w, sid);
            }
        }
        "savevar" => {
            w.db.push(DbJob::SaveServerVars(Box::new(w.server_vars.clone())));
            tracing::info!("Saving ....");
        }
        "quit" => {
            tracing::info!("Closing.....");
            return Outcome::Quit;
        }
        "who" => who(w),
        "maintenance" => match args.get(1).map(|a| a.to_lowercase()).as_deref() {
            Some("on") => {
                w.stop_login = true;
                tracing::info!("Maintenance ON: new logins are now blocked. Server stays up for online players.");
            }
            Some("off") => {
                w.stop_login = false;
                tracing::info!("Maintenance OFF: logins re-enabled.");
            }
            _ => tracing::info!(
                "Maintenance is currently {}. Usage: maintenance on|off",
                if w.stop_login { "ON" } else { "OFF" }
            ),
        },
        _ => {}
    }
    Outcome::Continue
}

/// Console `who`: logs every online character with its map, cell and IP, then the online and per-IP counts.
fn who(w: &World) {
    let mut ips = Vec::new();
    for sid in w.online_players() {
        let s = &w.sessions[&sid];
        let Some(pc) = s.pc.and_then(|k| w.pc(k).ok()) else { continue };
        let info = lumeris_db::gd().maps.get_or_template(pc.map_id);
        let (name, wd, ht) = info.map_or(("", 0, 0), |m| (m.name.as_str(), m.width, m.height));
        let ip = s.account.as_ref().and_then(|a| a.last_ip.clone()).unwrap_or_default();
        tracing::info!(
            "{}(CharID:{})[{} {},{}] IP：{}",
            pc.name,
            pc.char_id.0,
            name,
            pos_x16to8(pc.x, wd),
            pos_y16to8(pc.y, ht),
            ip
        );
        if !ips.contains(&ip) {
            ips.push(ip);
        }
    }
    let n = w.online_players().count();
    tracing::info!("{}{n}", l10n::strings().atcommand_online_player_info.unwrap_or(""));
    tracing::info!("Online players by IP: {}", ips.len());
}

/// Reads stdin lines until EOF; `quit` wakes `srv.shutdown`.
pub async fn run(srv: Arc<Server>) {
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if srv.step(StepKind::Console, |w| command(w, &line)) == Outcome::Quit {
            srv.shutdown.notify_one();
            return;
        }
    }
}
