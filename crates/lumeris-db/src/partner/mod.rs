//! Partner tables (stats, food, recipes, equipment, cubes, skill effects, talks, motions), plus the comma-split row
//! helpers the iris and marionette loaders share.

mod actor;
pub mod cube;
pub mod data;
pub mod equip;
pub mod misc;
pub mod talk;

use std::sync::Arc;

use encoding_rs::UTF_8;

use crate::data::csv::{factory_rows, s_lines};
use crate::data::num::{parse_f32, parse_int};
use crate::data::{LoadCx, LoadError, LoadStat, Table};
use crate::item::{ItemStatPatch, ItemTables};

pub use cube::{ActCube, PartnerCubeType};
pub use data::{PartnerData, PartnerType, StatBlock};
pub use equip::{PartnerEquip, PartnerEquipSlot};
pub use misc::{PartnerFood, PartnerFoodRecipe, PartnerMotion, PartnerSkillEffect};
pub use talk::{TalkInfo, TalkKind};

/// Partner lookup tables. Lookups return `None` for an unknown id.
#[derive(Debug, Default)]
pub struct PartnerDb {
    pub partners: Table<u32, Arc<PartnerData>>,
    pub foods: Table<u32, PartnerFood>,
    /// by input item id, file order
    pub recipes: Table<u32, Vec<PartnerFoodRecipe>>,
    pub equips: Table<u32, PartnerEquip>,
    pub cubes: cube::CubeDb,
    pub skill_effects: Table<u32, PartnerSkillEffect>,
    pub talks: Table<u32, TalkInfo>,
    /// by partner item id; the list position is the client's motion index
    pub motions: Table<u32, Vec<PartnerMotion>>,
}

impl PartnerDb {
    /// Partner stats by partner id.
    pub fn get_partner_data(&self, id: u32) -> Option<&Arc<PartnerData>> {
        self.partners.get(&id)
    }

    /// Food entry for a food item id.
    pub fn get_partner_food(&self, item_id: u32) -> Option<&PartnerFood> {
        self.foods.get(&item_id)
    }

    /// Recipe for `input` combined with `material`: the first match in file order.
    pub fn find_partner_food_recipe(&self, input: u32, material: u32) -> Option<&PartnerFoodRecipe> {
        self.recipes.get(&input)?.iter().find(|r| r.material_id == material)
    }

    /// Partner equipment entry for an item id.
    pub fn get_partner_equip(&self, item_id: u32) -> Option<&PartnerEquip> {
        self.equips.get(&item_id)
    }

    /// Partner skill effect for a skill id.
    pub fn get_skill_effect(&self, skill_id: u32) -> Option<&PartnerSkillEffect> {
        self.skill_effects.get(&skill_id)
    }

    /// The partner's own talk lines, else the shared default table.
    pub fn get_partner_talks(&self, partner_id: u32) -> &TalkInfo {
        self.talks.get(&partner_id).unwrap_or_else(|| talk::default_talks())
    }

    /// Motions for a partner item id, in client motion-index order.
    pub fn get_partner_motion(&self, item_id: u32) -> Option<&[PartnerMotion]> {
        self.motions.get(&item_id).map(Vec::as_slice)
    }
}

/// Loads the partner files in a fixed order (`monsterpict.csv` is unused and not opened). The `partner_equip.csv`
/// overrides come back as patches for the item table.
pub fn load(cx: &mut LoadCx, items: &ItemTables) -> Result<(PartnerDb, Vec<ItemStatPatch>), LoadError> {
    const BASESTAT: &str = "DB/partner_basestat.csv";
    let base = match cx.read_text_opt(BASESTAT) {
        Some(t) => data::parse_basestat(BASESTAT, &t),
        None => (Default::default(), LoadStat { file: BASESTAT.into(), ..Default::default() }),
    };
    cx.report.push(base.1);
    let mut partners = run(cx, "DB/partner_info.csv", |f, t| data::parse_partner_info(f, t, &base.0))?;
    let rank = cx.read_text("DB/partner_base_rank.csv")?;
    cx.report.push(data::apply_base_rank("DB/partner_base_rank.csv", &rank, &mut partners));
    let foods = run(cx, "DB/partner_food.csv", misc::parse_food)?;
    let recipes = run(cx, "DB/partner_food_recipe.csv", misc::parse_recipes)?;
    // The file on disk is `partner_equip.csv`; the name is resolved case-insensitively.
    let (equips, patches) = run(cx, "DB/partner_Equip.csv", |f, t| equip::parse_equip(f, t, &items.items))?;
    let talks = run(cx, "DB/partner_talks_db.csv", talk::parse_talks)?;
    let motions = run(cx, "DB/partner_motion_together.csv", misc::parse_motions)?;
    let cubes = run(cx, "DB/partner_actcube.csv", cube::parse_actcube)?;
    const EFFECTS: &str = "DB/partner_skill_effect.csv";
    // Always UTF-8; a missing file is logged and skipped.
    let (skill_effects, st) = match cx.read_text_opt_with(EFFECTS, UTF_8) {
        Some(t) => misc::parse_skill_effects(EFFECTS, &t),
        None => (Table::default(), LoadStat { file: EFFECTS.into(), ..Default::default() }),
    };
    cx.report.push(st);
    let db = PartnerDb { partners, foods, recipes, equips, cubes, skill_effects, talks, motions };
    Ok((db, patches))
}

/// Reads a required file, parses it, and records its stat.
pub(crate) fn run<T>(
    cx: &mut LoadCx,
    file: &str,
    parse: impl FnOnce(&str, &str) -> (T, LoadStat),
) -> Result<T, LoadError> {
    let text = cx.read_text(file)?;
    let (v, st) = parse(file, &text);
    cx.report.push(st);
    Ok(v)
}

/// What a row parser reports: `Ok(true)` a new key, `Ok(false)` a duplicate (dropped or overwritten, per loader).
pub(crate) type RowResult = Result<bool, String>;

fn tally(st: &mut LoadStat, line: u64, r: RowResult) {
    st.rows += 1;
    match r {
        Ok(true) => {}
        Ok(false) => {
            st.dups += 1;
            tracing::debug!("{}:{line}: duplicate key", st.file);
        }
        Err(e) => {
            st.errors += 1;
            tracing::warn!("{}:{line}: {e}", st.file);
        }
    }
}

/// Plain comma-split rows: `split(',')` over the lines [`s_lines`] keeps; `norm` is the
/// `"" / "null" -> "0"` pass most loaders apply. `keys` is left for the caller.
pub(crate) fn s_rows(file: &str, text: &str, norm: bool, mut row: impl FnMut(&[&str]) -> RowResult) -> LoadStat {
    let mut st = LoadStat { file: file.to_owned(), ..Default::default() };
    for (n, line) in s_lines(text, false) {
        let p: Vec<&str> = line
            .split(',')
            .map(|f| if norm && (f.is_empty() || f.eq_ignore_ascii_case("null")) { "0" } else { f })
            .collect();
        tally(&mut st, n.into(), row(&p));
    }
    st
}

/// Quoted CSV records from [`factory_rows`]: trimmed fields with `""` read as `"0"`.
pub(crate) fn f_rows(file: &str, text: &str, mut row: impl FnMut(&[&str]) -> RowResult) -> LoadStat {
    let mut st = LoadStat { file: file.to_owned(), ..Default::default() };
    for r in factory_rows(text) {
        match r {
            Ok(rec) => {
                let p: Vec<&str> = rec.fields().collect();
                tally(&mut st, rec.line, row(&p));
            }
            Err(e) => tally(&mut st, e.line, Err(e.reason)),
        }
    }
    st
}

/// Column `i`; a missing column is a row error.
pub(crate) fn col<'a>(p: &[&'a str], i: usize) -> Result<&'a str, String> {
    p.get(i).copied().ok_or_else(|| format!("column {i} missing"))
}

/// Column `i` parsed as an integer type; a bad value is a row error.
pub(crate) fn num<T: TryFrom<i128>>(p: &[&str], i: usize) -> Result<T, String> {
    let s = col(p, i)?;
    parse_int(s).ok_or_else(|| format!("column {i}: bad number {s:?}"))
}

/// Column `i` parsed as `f32`, locale-independent (`.` is always the decimal point).
pub(crate) fn float(p: &[&str], i: usize) -> Result<f32, String> {
    let s = col(p, i)?;
    parse_f32(s).ok_or_else(|| format!("column {i}: bad float {s:?}"))
}

/// Index of an exact declared enum name: no numeric or comma-combined forms.
pub(crate) fn enum_name(s: &str, names: &[&str]) -> Option<usize> {
    let s = s.trim();
    names.iter().position(|n| *n == s)
}

/// Column `i` as an integer: `None` on a bad value or a missing column.
pub(crate) fn try_num<T: TryFrom<i128>>(p: &[&str], i: usize) -> Option<T> {
    parse_int(p.get(i)?)
}
