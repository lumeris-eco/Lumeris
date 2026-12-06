//! Every `Hooks` field has a caller in the map core or the skill engine, and every call names a field.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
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

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// `Hooks` fields nobody calls, with the reason; every other field must have a caller outside hooks.rs, in core or
/// in the skill engine (currently empty).
const UNCALLED_HOOKS: &[(&str, &str)] = &[];

#[test]
fn hooks_are_all_called() {
    let hooks = read(&root().join("src/hooks.rs"));
    let mut fields = BTreeSet::new();
    let mut group = "";
    for l in hooks.lines() {
        if let Some(s) = l.strip_prefix("pub struct ") {
            group = match s.split_whitespace().next().unwrap_or("") {
                "SkillHooks" => "skill",
                "AiHooks" => "ai",
                "PartnerAiHooks" => "partner_ai",
                _ => "",
            };
        } else if l == "}" {
            group = "";
        } else if let Some((name, _)) = l.trim().strip_prefix("pub ").and_then(|f| f.split_once(": fn"))
            && !group.is_empty()
        {
            fields.insert(format!("{group}.{name}"));
        }
    }
    assert!(fields.len() > 30, "hooks.rs not parsed: {fields:?}");

    let mut files = Vec::new();
    rs_files(&root().join("src"), &mut files);
    rs_files(&root().join("../lumeris-skill/src"), &mut files);
    let mut called = BTreeSet::new();
    for f in files.iter().filter(|f| !f.ends_with("src/hooks.rs")) {
        let src: String = read(f).split_whitespace().collect();
        for (i, _) in src.match_indices("hooks().") {
            let path: String =
                src[i + 8..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.').collect();
            called.insert(path.trim_end_matches('.').to_string());
        }
    }
    let unknown: Vec<_> = called.difference(&fields).collect();
    assert!(unknown.is_empty(), "calls to fields not in Hooks: {unknown:?}");
    let expected: BTreeSet<String> =
        fields.iter().filter(|f| !UNCALLED_HOOKS.iter().any(|u| u.0 == f.as_str())).cloned().collect();
    let uncalled: Vec<_> = expected.difference(&called).collect();
    let now_called: Vec<_> = UNCALLED_HOOKS.iter().filter(|u| called.contains(u.0)).map(|u| u.0).collect();
    assert!(uncalled.is_empty(), "Hooks fields nobody calls: {uncalled:?}");
    assert!(now_called.is_empty(), "called now, remove from UNCALLED_HOOKS: {now_called:?}");
    assert!(UNCALLED_HOOKS.iter().all(|u| fields.contains(u.0)), "UNCALLED_HOOKS names a missing field");
}
