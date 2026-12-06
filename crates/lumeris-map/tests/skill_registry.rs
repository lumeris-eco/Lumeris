//! Boot of the full skill registry as `main` does it: 1435 + 20 rows, the id set of
//! `lumeris-skill/tests/data/skill_ids.tsv`, and with the game data the generic partner skill count (838).

use std::path::Path;

use lumeris_db::data::{DataConfig, DataRoot, GameData};
use lumeris_skill::registry::{Dict, registry};

fn bin() -> Option<std::path::PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("run")).find(|b| b.join("DB").is_dir())
}

#[test]
fn boot_builds_the_full_registry() {
    // real partner skill effects when the game data is present, else the empty fixture tables
    let real = bin().map(|b| {
        let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").unwrap();
        GameData::load(&DataRoot::new(b), &cfg).expect("run loads").0
    });
    let have_real = real.is_some();
    lumeris_db::data::install(real.unwrap_or_else(lumeris_map_core::testkit::fixture));

    let hooks = lumeris_skill::install(&[lumeris_skill_defs_1::ROWS, lumeris_skill_defs_2::ROWS, lumeris_skill_defs_3::ROWS]);
    let reg = registry().expect("installed");
    assert!(hooks.skill.try_cast as usize != lumeris_map_core::hooks::Hooks::NOOP.skill.try_cast as usize);

    let tsv = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../lumeris-skill/tests/data/skill_ids.tsv")).unwrap();
    let mut want: Vec<(u32, Dict)> = tsv
        .lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f[0].parse().unwrap(), if f[1] == "P" { Dict::Player } else { Dict::Mob })
        })
        .collect();
    let mut got: Vec<(u32, Dict)> = reg.player.keys().map(|&k| (k, Dict::Player)).chain(reg.mob.keys().map(|&k| (k, Dict::Mob))).collect();
    want.sort_by_key(|x| x.0);
    got.sort_by_key(|x| x.0);
    assert_eq!(got, want);
    assert!(reg.generic.is_some());
    if have_real {
        assert_eq!(reg.generic_partner.len(), 838);
    } else {
        eprintln!("run/ missing: GenericPartnerSkill count skipped");
    }
}
