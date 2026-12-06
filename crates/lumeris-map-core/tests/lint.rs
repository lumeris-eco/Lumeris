//! Static rules the compiler cannot check: the world is locked only in `server.rs`, no `tokio::spawn` and no
//! `async fn` taking `&mut World` outside `spawn.rs`, and every Level-hooked setter is followed by `flush_events()`
//! within 3 lines unless the next statement sends. Comments and literals are blanked first.

use std::path::{Path, PathBuf};

/// Setters that post `UpdateEvent::Level` (lumeris-db `ActorPc`, `ActorPartner`).
const LEVEL_SETTERS: &[&str] = &[
    "set_level",
    "set_dominion_level",
    "set_dominion_job_level",
    "set_joint_job_level",
    "set_job_level1",
    "set_job_level2x",
    "set_job_level2t",
    "set_job_level3",
];

/// Replaces comments, string and char literals with spaces, keeping line breaks.
fn blank(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let keep_nl = |c: char| if c == '\n' { '\n' } else { ' ' };
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < b.len() && b[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && b.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(keep_nl(b[i]));
                    i += 1;
                }
            }
        } else if c == 'r' && (next == Some('"') || next == Some('#')) && !b[..i].last().is_some_and(|p| p.is_alphanumeric() || *p == '_') {
            let hashes = b[i + 1..].iter().take_while(|&&h| h == '#').count();
            if b.get(i + 1 + hashes) != Some(&'"') {
                out.push(c);
                i += 1;
                continue;
            }
            let close: Vec<char> = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
            out.push_str(&" ".repeat(2 + hashes));
            i += 2 + hashes;
            while i < b.len() && !b[i..].starts_with(&close) {
                out.push(keep_nl(b[i]));
                i += 1;
            }
            out.push_str(&" ".repeat(close.len()));
            i += close.len();
        } else if c == '"' {
            out.push(' ');
            i += 1;
            while i < b.len() && b[i] != '"' {
                let n = if b[i] == '\\' { 2 } else { 1 };
                for &x in &b[i..(i + n).min(b.len())] {
                    out.push(keep_nl(x));
                }
                i += n;
            }
            out.push(' ');
            i += 1;
        } else if c == '\'' && (b.get(i + 2) == Some(&'\'') || next == Some('\\')) {
            // char literal ('x' or '\n', '\u{..}'); a lifetime has no closing quote
            let end = b[i + 1..].iter().position(|&x| x == '\'').map_or(b.len(), |p| i + 2 + p);
            out.push_str(&" ".repeat(end - i));
            i = end;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// `(line, message)` of every violation in one file's source.
fn check(file: &str, src: &str) -> Vec<(usize, String)> {
    let code = blank(src);
    let lines: Vec<&str> = code.lines().collect();
    let mut v = Vec::new();
    let is_server = file.ends_with("lumeris-map-core/src/server.rs");
    let is_spawn = file.ends_with("lumeris-map-core/src/spawn.rs");

    for (n, l) in lines.iter().enumerate() {
        if !is_server && (l.contains("WorldCell") || (l.contains(".lock()") && l.to_lowercase().contains("world"))) {
            v.push((n + 1, "the world is locked only in server.rs".into()));
        }
        for s in LEVEL_SETTERS {
            let call = format!(".{s}(");
            let Some(at) = l.find(&call) else { continue };
            if l[at..].contains("flush_events()") {
                continue;
            }
            let rest: Vec<&str> = lines[n + 1..].iter().copied().filter(|x| !x.trim().is_empty()).take(3).collect();
            let sends = rest.first().is_some_and(|x| x.contains("send") || x.contains("broadcast"));
            if !sends && !rest.iter().any(|x| x.contains("flush_events()")) {
                v.push((n + 1, format!("{s} must be followed by w.flush_events() within 3 lines")));
            }
        }
    }

    if !is_spawn {
        // `impl World { .. }` bodies: there `&mut self` is a `&mut World`
        let impl_world: Vec<(usize, usize)> = code
            .match_indices("impl World")
            .filter(|(i, _)| code[i + 10..].trim_start().starts_with('{'))
            .filter_map(|(i, _)| {
                let open = i + code[i..].find('{')?;
                Some((open, block_end(&code, open)))
            })
            .collect();
        let mut at = 0;
        while let Some(p) = code[at..].find("fn ") {
            let start = at + p;
            at = start + 3;
            if start > 0 && code[..start].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let Some(sig_end) = code[start..].find(['{', ';']).map(|e| start + e) else { break };
            let sig = &code[start..sig_end];
            let in_impl = impl_world.iter().any(|&(a, b)| a < start && start < b);
            if !(takes_mut_world(sig) || in_impl && sig.contains("&mut self")) || code.as_bytes()[sig_end] == b';' {
                continue;
            }
            let line = code[..start].matches('\n').count() + 1;
            let head = code[..start].rsplit('\n').next().unwrap_or("");
            if head.split_whitespace().any(|t| t == "async") {
                v.push((line, "async fn taking &mut World".into()));
            }
            let body = &code[sig_end..block_end(&code, sig_end)];
            if ["tokio::spawn", "task::spawn", "spawn_blocking", "thread::spawn"].iter().any(|s| body.contains(s)) {
                v.push((line, "spawn inside a fn taking &mut World: use w.spawn".into()));
            }
        }
    }
    v
}

/// A parameter typed `&mut World` (`w: &mut World`, `w: &mut crate::world::World`), not a closure type such as
/// `impl FnOnce(&mut World)`.
fn takes_mut_world(sig: &str) -> bool {
    sig.match_indices("&mut ").any(|(i, m)| {
        let path: String = sig[i + m.len()..].chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':').collect();
        sig[..i].trim_end().ends_with(':') && path.rsplit("::").next() == Some("World")
    })
}

/// End (exclusive) of the `{ .. }` block opening at `open`; the source end when unbalanced.
fn block_end(code: &str, open: usize) -> usize {
    let mut depth = 0;
    for (i, ch) in code[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return open + i + 1;
        }
    }
    code.len()
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn source_tree_is_clean() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rs_files(&root.join("src"), &mut files);
    rs_files(&root.join("../lumeris-map/src"), &mut files);
    assert!(files.len() > 50, "source tree not found");
    let mut bad = Vec::new();
    for f in &files {
        let name = f.to_string_lossy().replace('\\', "/");
        let src = std::fs::read_to_string(f).unwrap();
        bad.extend(check(&name, &src).into_iter().map(|(l, m)| format!("{name}:{l}: {m}")));
    }
    assert!(bad.is_empty(), "lint violations:\n{}", bad.join("\n"));
}

const CORE: &str = "crates/lumeris-map-core/src/item/use_item.rs";

#[test]
fn catches_world_lock_outside_server() {
    let src = "fn f(srv: &Server) {\n    let g = srv.world.lock().unwrap();\n}\n";
    assert_eq!(check(CORE, src).len(), 1);
    assert!(check("crates/lumeris-map-core/src/server.rs", src).is_empty());
    assert_eq!(check("crates/lumeris-map-core/src/link/login_server.rs", src).len(), 1);
    assert_eq!(check(CORE, "struct X(WorldCell);").len(), 1);
    // other mutexes, comments and strings are fine
    assert!(check(CORE, "fn f() { STATS.lock(); }\n// world.lock()\nconst S: &str = \"world.lock()\";").is_empty());
}

#[test]
fn catches_spawn_in_world_fn() {
    let src = "pub fn on_x(w: &mut World, sid: SessionId) -> HResult {\n    if a { tokio::spawn(async {}); }\n    Ok(())\n}\n";
    assert_eq!(check(CORE, src), [(1, "spawn inside a fn taking &mut World: use w.spawn".to_string())]);
    assert!(check("crates/lumeris-map-core/src/spawn.rs", src).is_empty());
    // spawning outside a world fn, or after its body ended, is fine
    let ok = "fn on_x(w: &mut World) { let _ = w; }\nasync fn run(srv: Arc<Server>) { tokio::spawn(x()); }\n";
    assert!(check(CORE, ok).is_empty());
    assert!(check(CORE, "trait T { fn f(w: &mut World); }\nfn g() { tokio::spawn(x()); }").is_empty());
    // a method of `impl World` is a world fn; a closure parameter over `&mut World` is not
    assert_eq!(check(CORE, "impl World {\n    pub fn x(&mut self) { tokio::spawn(y()); }\n}").len(), 1);
    assert!(check(CORE, "impl Foo {\n    pub fn x(&mut self) { tokio::spawn(y()); }\n}").is_empty());
    assert!(check(CORE, "fn run(f: impl FnOnce(&mut World)) { tokio::spawn(y()); }").is_empty());
    assert_eq!(check(CORE, "fn run(w: &mut World, s: &mut WorldStats) { tokio::spawn(y()); }").len(), 1);
    assert_eq!(check(CORE, "fn run(w: &mut crate::world::World) { tokio::spawn(y()); }").len(), 1);
    assert!(check(CORE, "fn run(s: &mut WorldStats) { tokio::spawn(y()); }").is_empty());
    assert_eq!(check("crates/lumeris-map/src/spawn.rs", src).len(), 1);
}

#[test]
fn catches_async_world_fn() {
    let src = "pub async fn on_x(w: &mut World) {\n    work().await;\n}\n";
    assert_eq!(check(CORE, src).len(), 1);
    assert_eq!(check(CORE, "impl World {\n    async fn x(&mut self) {}\n}").len(), 1);
    assert!(check(CORE, "async fn run(srv: Arc<Server>, f: impl FnOnce(&mut World)) {}").is_empty());
}

#[test]
fn catches_level_setter_without_flush() {
    let bad = "fn f(w: &mut World) {\n    w.pc_mut(k)?.set_level(10);\n    let x = 1;\n    let y = 2;\n    let z = 3;\n    w.flush_events();\n}\n";
    assert_eq!(check(CORE, bad).len(), 1);
    let flushed = "fn f(w: &mut World) {\n    w.pc_mut(k)?.set_job_level1(10);\n\n    w.flush_events();\n}\n";
    assert!(check(CORE, flushed).is_empty());
    let sends = "fn f(w: &mut World) {\n    p.set_level(3);\n    send_player_level(w, sid);\n}\n";
    assert!(check(CORE, sends).is_empty());
    assert!(check(CORE, "fn f(w: &mut World) {\n    p.set_level(3); w.flush_events();\n}\n").is_empty());
    assert!(check(CORE, "pub fn set_level(&mut self, v: u8) {}").is_empty());
}

#[test]
fn blank_keeps_lines_and_code() {
    let src = "let a = 'x'; // c\nlet s = r#\"a\"b\"#; /* x\n y */ let c: &'static str = \"q\\\"\";\nfn z() {}";
    let b = blank(src);
    assert_eq!(b.lines().count(), src.lines().count());
    assert!(b.contains("let a =") && b.contains("let c: &'static str =") && b.contains("fn z() {}"));
    assert!(!b.contains('x') && !b.contains('q') && !b.contains("a\"b"));
}
