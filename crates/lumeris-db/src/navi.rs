//! Event navigation: `naviinfo.csv` → the player navi template, `navirequire.csv` rules.
use std::collections::{BTreeMap, HashMap};

use crate::data::csv::factory_rows;
use crate::data::num::parse_int;
use crate::data::{LoadCx, LoadError, LoadStat};
use crate::quest::{PC_GENDER_NAMES, PC_JOB_NAMES, PC_RACE_NAMES, named_enum};

/// `1 << (id - 1)` with the shift count masked to 5 bits.
/// intentional: the client sees these bits, so step id 33 aliases id 1 and id 0 is bit 31.
pub fn step_bit(id: u32) -> u32 {
    1u32.wrapping_shl(id.wrapping_sub(1))
}

/// One player's navigation state. Ordered maps; `s-navi-list` sorts events itself.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Navi {
    pub categories: BTreeMap<u32, NaviCategory>,
    /// The navi id scripts use → its step.
    pub unique_steps: HashMap<u32, StepRef>,
}

/// One navi category: its events by id.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NaviCategory {
    pub events: BTreeMap<u32, NaviEvent>,
}

/// One navi event. Steps are `step id → unique id`; a step's owning event is the map key it sits under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaviEvent {
    /// bit0 show, bit1 finished, bit2 not rewarded; at most 7.
    pub state: u8,
    pub display_steps: u32,
    pub finished_steps: u32,
    pub steps: BTreeMap<u32, u32>,
}

/// The template defaults (`state = 1`, no step bits).
impl Default for NaviEvent {
    fn default() -> Self {
        Self { state: 1, display_steps: 0, finished_steps: 0, steps: BTreeMap::new() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepRef {
    pub category: u32,
    pub event: u32,
    pub step: u32,
}

fn set_bit(v: &mut u32, bit: u32, on: bool) {
    if on { *v |= bit } else { *v &= !bit }
}

impl NaviEvent {
    /// Clamps values above 7.
    pub fn set_state(&mut self, v: u8) {
        self.state = v.min(7);
    }

    pub fn show(&self) -> bool {
        self.state & 1 != 0
    }

    pub fn set_show(&mut self, on: bool) {
        self.state = if on { self.state | 1 } else { self.state & 0xFE };
    }

    pub fn finished(&self) -> bool {
        self.state & 2 != 0
    }

    pub fn set_finished(&mut self, on: bool) {
        self.state = if on { self.state | 2 } else { self.state & 0xFD };
    }

    pub fn not_rewarded(&self) -> bool {
        self.state & 4 != 0
    }

    pub fn set_not_rewarded(&mut self, on: bool) {
        self.state = if on { self.state | 4 } else { self.state & 0xFB };
    }

    /// Whether `step` is displayed.
    pub fn step_display(&self, step: u32) -> bool {
        self.display_steps & step_bit(step) != 0
    }

    pub fn set_step_display(&mut self, step: u32, on: bool) {
        set_bit(&mut self.display_steps, step_bit(step), on);
    }

    /// Whether `step` is finished.
    pub fn step_finished(&self, step: u32) -> bool {
        self.finished_steps & step_bit(step) != 0
    }

    pub fn set_step_finished(&mut self, step: u32, on: bool) {
        set_bit(&mut self.finished_steps, step_bit(step), on);
    }
}

/// One persisted navi event: the three event fields, stored directly per event. Step bits survive a relog, and an
/// event that differs from the default is saved even when it has no steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NaviRow {
    pub category: u32,
    pub event: u32,
    pub state: u8,
    pub display_steps: u32,
    pub finished_steps: u32,
}

impl Navi {
    /// The event that owns script step `navi_id`.
    pub fn event_of(&self, navi_id: u32) -> Option<(StepRef, &NaviEvent)> {
        let r = *self.unique_steps.get(&navi_id)?;
        Some((r, self.categories.get(&r.category)?.events.get(&r.event)?))
    }

    pub fn event_mut(&mut self, category: u32, event: u32) -> Option<&mut NaviEvent> {
        self.categories.get_mut(&category)?.events.get_mut(&event)
    }

    /// The rows to save: every event that differs from the player default
    /// (`state 1, display 1, finished 0`).
    pub fn rows_to_save(&self) -> impl Iterator<Item = NaviRow> + '_ {
        self.categories.iter().flat_map(|(&category, c)| {
            c.events.iter().filter(|(_, e)| e.state != 1 || e.display_steps != 1 || e.finished_steps != 0).map(
                move |(&event, e)| NaviRow {
                    category,
                    event,
                    state: e.state,
                    display_steps: e.display_steps,
                    finished_steps: e.finished_steps,
                },
            )
        })
    }

    /// Restores one saved row; rows for an unknown (category, event) are ignored. Step bits are restored as
    /// stored, also for steps the current data does not have.
    pub fn apply_row(&mut self, row: &NaviRow) {
        if let Some(e) = self.event_mut(row.category, row.event) {
            e.set_state(row.state);
            e.display_steps = row.display_steps;
            e.finished_steps = row.finished_steps;
        }
    }
}

/// Visibility rule of one navi event. Enum sets hold raw values; empty = any.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NaviRequirement {
    pub races: Vec<i32>,
    pub genders: Vec<i32>,
    pub jobs: Vec<i32>,
    /// 0 = no bound.
    pub min_level: u8,
    pub max_level: u8,
    /// 0 any, 1 must be reborn, 2 must not be reborn.
    pub awakening: u8,
    pub prereq_category: u32,
    /// 0 = none.
    pub prereq_event: u32,
}

/// The player facts [`NaviRequirement::matches`] reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct NaviSubject {
    pub race: i32,
    pub gender: i32,
    pub job: i32,
    pub job_basic: i32,
    pub level: u8,
    pub rebirth: bool,
}

impl NaviRequirement {
    /// True when the player passes every check and has finished the prerequisite event (if any).
    pub fn matches(&self, s: &NaviSubject, navi: &Navi) -> bool {
        let any_of = |set: &[i32], v: &[i32]| set.is_empty() || v.iter().any(|x| set.contains(x));
        if !any_of(&self.races, &[s.race])
            || !any_of(&self.genders, &[s.gender])
            || !any_of(&self.jobs, &[s.job, s.job_basic])
            || self.min_level > 0 && s.level < self.min_level
            || self.max_level > 0 && s.level > self.max_level
            || self.awakening == 1 && !s.rebirth
            || self.awakening == 2 && s.rebirth
        {
            return false;
        }
        self.prereq_event == 0
            || navi
                .categories
                .get(&self.prereq_category)
                .and_then(|c| c.events.get(&self.prereq_event))
                .is_some_and(|e| e.state & 2 != 0)
    }
}

/// The player navi template and the visibility rules.
#[derive(Debug, Default, Clone)]
pub struct NaviDb {
    /// Built once at load.
    pub template: Navi,
    pub requirements: HashMap<(u32, u32), NaviRequirement>,
}

impl NaviDb {
    /// A fresh navi for a new player (a copy of the template).
    pub fn new_player_navi(&self) -> Navi {
        self.template.clone()
    }

    /// No rule → visible.
    pub fn is_visible(&self, category: u32, event: u32, s: &NaviSubject, navi: &Navi) -> bool {
        self.requirements.get(&(category, event)).is_none_or(|r| r.matches(s, navi))
    }
}

/// `naviinfo.csv` → the player template.
/// intentional (client-visible): `unique_steps` are first-wins in walk order, so 10000450 → (1,3,3). The walk is
/// ascending ids, which equals the file order for the shipped data (pinned by a golden test).
pub fn parse_navi(text: &str) -> (Navi, LoadStat) {
    let mut st = LoadStat::default();
    let mut nav = Navi::default();
    for r in factory_rows(text) {
        st.rows += 1;
        let r = match r {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!("naviinfo.csv:{}: {}", e.line, e.reason);
                st.errors += 1;
                continue;
            }
        };
        // Divider rows ("1話「…」,,,,,100") fail here and are skipped silently.
        let col = |i| r.get(i).and_then(parse_int::<u32>);
        let (Some(unique), Some(cat), Some(ev), Some(step)) = (col(0), col(1), col(2), col(3)) else { continue };
        let e = nav.categories.entry(cat).or_default().events.entry(ev).or_default();
        match e.steps.entry(step) {
            std::collections::btree_map::Entry::Occupied(_) => st.dups += 1,
            std::collections::btree_map::Entry::Vacant(v) => {
                v.insert(unique);
                st.keys += 1;
            }
        }
    }
    for (&category, c) in &mut nav.categories {
        for (&event, e) in &mut c.events {
            e.display_steps = 1;
            for (&step, &unique) in &e.steps {
                nav.unique_steps.entry(unique).or_insert(StepRef { category, event, step });
            }
        }
    }
    (nav, st)
}

/// Case-insensitive enum names over a `|` list; `0` and empty tokens skipped, unknown names warned.
fn enum_list(field: &str, names: &[(&str, i32)]) -> Vec<i32> {
    let mut out = Vec::new();
    for t in field.split('|').map(str::trim).filter(|t| !t.is_empty() && *t != "0") {
        match named_enum(t, names, true) {
            Some(v) if !out.contains(&v) => out.push(v),
            Some(_) => {}
            None => tracing::warn!("navirequire.csv: unknown value {t:?}"),
        }
    }
    out
}

/// `navirequire.csv`: last rule per (category, event) wins.
pub fn parse_navi_require(text: &str) -> (HashMap<(u32, u32), NaviRequirement>, LoadStat) {
    let mut st = LoadStat::default();
    let mut out = HashMap::new();
    for r in factory_rows(text) {
        st.rows += 1;
        let r = match r {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!("navirequire.csv:{}: {}", e.line, e.reason);
                st.errors += 1;
                continue;
            }
        };
        let (Some(cat), Some(ev)) = (r.get(0).and_then(parse_int::<u32>), r.get(1).and_then(parse_int::<u32>)) else {
            continue;
        };
        let list = |i, names| r.get(i).map(|f| enum_list(f, names)).unwrap_or_default();
        // a bad number reads as 0
        let byte = |i| r.get(i).and_then(parse_int::<u8>).unwrap_or(0);
        let uint = |i| r.get(i).and_then(parse_int::<u32>).unwrap_or(0);
        let rule = NaviRequirement {
            races: list(2, PC_RACE_NAMES),
            genders: list(3, PC_GENDER_NAMES),
            jobs: list(4, PC_JOB_NAMES),
            min_level: byte(5),
            max_level: byte(6),
            awakening: byte(7),
            prereq_category: uint(8),
            prereq_event: uint(9),
        };
        if out.insert((cat, ev), rule).is_some() {
            st.dups += 1;
        }
    }
    st.keys = out.len() as u32;
    (out, st)
}

/// Loads `naviinfo.csv` and `navirequire.csv` (optional: loaded only if present).
pub fn load(cx: &mut LoadCx) -> Result<NaviDb, LoadError> {
    const INFO: &str = "DB/naviinfo.csv";
    const REQ: &str = "DB/navirequire.csv";
    let (template, st) = parse_navi(&cx.read_text(INFO)?);
    cx.report.push(LoadStat { file: INFO.into(), ..st });
    let requirements = match cx.read_text_opt(REQ) {
        Some(t) => {
            let (r, st) = parse_navi_require(&t);
            cx.report.push(LoadStat { file: REQ.into(), ..st });
            r
        }
        None => HashMap::new(),
    };
    Ok(NaviDb { template, requirements })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_bits() {
        assert_eq!((step_bit(1), step_bit(33), step_bit(46), step_bit(0)), (1, 1, 1 << 13, 1 << 31));
        let mut e = NaviEvent::default();
        e.set_state(9);
        assert_eq!(e.state, 7);
        e.set_finished(false);
        assert_eq!((e.state, e.show(), e.finished(), e.not_rewarded()), (5, true, false, true));
        e.set_step_display(33, true);
        assert!(e.step_display(1));
    }

    #[test]
    fn template_and_rows() {
        let text = "#h\n1話,,,,,100\n10,1,1,1\n11,1,1,2\n12,1,1,1\n10,1,2,1\n13,2,1,3\n";
        let (n, st) = parse_navi(text);
        assert_eq!((st.rows, st.keys, st.dups), (6, 4, 1));
        assert_eq!(n.unique_steps[&10], StepRef { category: 1, event: 1, step: 1 });
        assert!(!n.unique_steps.contains_key(&12));
        let (r, e) = n.event_of(13).unwrap();
        assert_eq!((r.step, e.state, e.display_steps, e.finished_steps), (3, 1, 1, 0));

        let mut p = n.clone();
        assert_eq!(p.rows_to_save().count(), 0);
        let e = p.event_mut(1, 1).unwrap();
        e.set_step_display(2, true);
        e.set_step_finished(2, true);
        let rows: Vec<_> = p.rows_to_save().collect();
        assert_eq!(rows, [NaviRow { category: 1, event: 1, state: 1, display_steps: 3, finished_steps: 2 }]);
        let mut q = n.clone();
        q.apply_row(&rows[0]);
        q.apply_row(&NaviRow { category: 9, ..rows[0] });
        q.apply_row(&NaviRow { event: 2, state: 9, ..rows[0] });
        assert!(q.event_of(11).unwrap().1.step_finished(2));
        assert_eq!(q.event_mut(1, 2).unwrap().state, 7);
    }

    #[test]
    fn requirements() {
        let text = "#c\n1,1,DEM|emil|bogus,,,0,0,0,0,0\n1,2,,,KNIGHT,30,0,2,0,0\n1,3,,,,x,0,0,1,1\n1,3,,,,0,0,0,1,1\n";
        let (r, st) = parse_navi_require(text);
        assert_eq!((st.rows, st.keys, st.dups), (4, 3, 1));
        assert_eq!(r[&(1, 1)].races, [3, 0]);
        let mut navi = Navi::default();
        let s = |level, rebirth| NaviSubject { race: 3, job: 1, job_basic: 13, level, rebirth, ..Default::default() };
        assert!(r[&(1, 1)].matches(&s(1, false), &navi));
        assert!(!r[&(1, 1)].matches(&NaviSubject { race: 1, ..s(1, false) }, &navi));
        let k = &r[&(1, 2)];
        assert!(!k.matches(&s(29, false), &navi) && k.matches(&s(30, false), &navi) && !k.matches(&s(30, true), &navi));
        let p = &r[&(1, 3)];
        navi.categories.entry(1).or_default().events.entry(1).or_default().set_state(1);
        assert!(!p.matches(&s(1, false), &navi));
        navi.event_mut(1, 1).unwrap().set_state(3);
        assert!(p.matches(&s(1, false), &navi));
    }
}
