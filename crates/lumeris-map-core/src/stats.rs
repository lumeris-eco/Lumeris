//! Online statistics page. Rows are rendered under the lock, the file is written outside it. The page is refreshed
//! on login and logout, written as UTF-8 (the template declares UTF-8), and written via a temp file + rename.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crate::server::{Server, StepKind};
use crate::world::World;

const ROW_OPEN: &str = "<template for one row>";
const ROW_CLOSE: &str = "</template for one row>";

/// Renders one row per online player. `None` if the template lacks the row markers (the page is then skipped).
pub fn render(w: &World, template: &str) -> Option<String> {
    let (header, rest) = template.split_once(ROW_OPEN)?;
    let (row, footer) = rest.split_once(ROW_CLOSE)?;
    let mut out = String::from(header);
    for sid in w.online_players() {
        let Some(pc) = w.sessions.get(&sid).and_then(|s| s.pc).and_then(|k| w.pc(k).ok()) else { continue };
        let job_lv = if pc.job == pc.job_basic() {
            pc.job_level1()
        } else if pc.job == pc.job_2x() {
            pc.job_level2x()
        } else if pc.job == pc.job_2t() {
            pc.job_level2t()
        } else {
            pc.job_level3()
        };
        let map = lumeris_db::gd().maps.get_or_template(pc.map_id).map_or("", |m| &m.name);
        out += &row
            .replace("{CharName}", &esc(&pc.name))
            .replace("{Job}", &esc(&pc.job.name()))
            .replace("{BaseLv}", &pc.level().to_string())
            .replace("{JobLv}", &job_lv.to_string())
            .replace("{Map}", &esc(map));
    }
    out += footer;
    Some(out)
}

/// security: player-chosen names are escaped, so they cannot inject markup into the public page.
fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o += "&amp;",
            '<' => o += "&lt;",
            '>' => o += "&gt;",
            '"' => o += "&quot;",
            '\'' => o += "&#39;",
            c => o.push(c),
        }
    }
    o
}

/// Rewrites `path` at startup, whenever `w.core.stats_dirty` was set (by logout) and whenever the online count
/// changed (covers logins), checked once a second.
pub async fn run(srv: Arc<Server>, template: String, path: PathBuf) {
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    let mut last_online = None;
    loop {
        tick.tick().await;
        let page = srv.step(StepKind::Async, |w| {
            let online = Some(w.online_players().count());
            let dirty = std::mem::take(&mut w.core.stats_dirty) || online != last_online;
            last_online = online;
            dirty.then(|| render(w, &template)).flatten()
        });
        let Some(page) = page else { continue };
        let tmp = path.with_extension("tmp");
        let written = match tokio::fs::write(&tmp, page).await {
            Ok(()) => tokio::fs::rename(&tmp, &path).await,
            Err(e) => Err(e),
        };
        if let Err(e) = written {
            tracing::warn!("statistics page {}: {e}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testkit::{FIXTURE_MAP, TestWorld};

    #[test]
    fn row_values_are_html_escaped() {
        let mut t = TestWorld::new();
        let (_, k) = t.add_pc(FIXTURE_MAP, 0, 0);
        t.w.pc_mut(k).unwrap().name = "<script>&\"'".into();
        let page = super::render(&t.w, "H<template for one row>[{CharName}]</template for one row>F").unwrap();
        assert!(page.starts_with("H[&lt;script&gt;&amp;&quot;&#39;]F"), "{page}");
    }
}
