//! Lint over the sources of this crate and the region script crates: every `give_*` call in a script follows a
//! `take_item` or `exchange` in the same fn, or carries a `// gift:` comment on the line above saying why it is free.
//! Line-based on purpose: a false alarm is fixed with the comment.

use std::fs;
use std::path::Path;

fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push((p.display().to_string(), fs::read_to_string(&p).unwrap()));
        }
    }
}

fn unguarded(src: &str) -> Vec<usize> {
    let (mut taken, mut prev, mut bad) = (false, "", Vec::new());
    for (n, line) in src.lines().enumerate() {
        let t = line.trim_start();
        let t = t.strip_prefix("pub(crate) ").or_else(|| t.strip_prefix("pub ")).unwrap_or(t);
        if t.starts_with("fn ") || t.starts_with("async fn ") {
            taken = false;
        }
        taken |= line.contains(".take_item") || line.contains(".exchange(");
        if line.contains(".give_") && !taken && !prev.contains("// gift:") {
            bad.push(n + 1);
        }
        prev = line;
    }
    bad
}

#[test]
fn every_give_is_paid_for() {
    let mut files = Vec::new();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let region = ["acropolis", "quests", "fields", "misc"].map(|r| format!("lumeris-scripts-{r}"));
    for c in std::iter::once("lumeris-scripts").chain(region.iter().map(String::as_str)) {
        sources(&crates.join(c).join("src"), &mut files);
    }
    let bad: Vec<String> = files
        .iter()
        .flat_map(|(f, s)| unguarded(s).into_iter().map(move |n| format!("{f}:{n}")))
        .collect();
    assert!(bad.is_empty(), "give_* without a take/exchange before it in the same fn: {bad:?}");
}

#[test]
fn the_lint_catches_a_give_before_the_take() {
    let src = "fn a(ctx: &mut ScriptCtx) {\n    ctx.give_item(1, 1, 0, 0)?;\n    ctx.take_item(2, 1)?;\n}\n";
    assert_eq!(unguarded(src), [2]);
    let ok = "fn a(ctx: &mut ScriptCtx) {\n    ctx.take_item(2, 1)?;\n    ctx.give_item(1, 1, 0, 0)?;\n}\n";
    assert!(unguarded(ok).is_empty());
}
