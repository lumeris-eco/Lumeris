//! `partner_talks_db.csv` and the default talk table.

use std::sync::LazyLock;

use super::{col, num, s_rows};
use crate::data::{LoadStat, Table};

/// The 17 [`TalkInfo`] lists, in file column order 1..=17.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TalkKind {
    OnSummoned = 0,
    OnBattle,
    OnMasterDead,
    OnNormal,
    OnJoinParty,
    OnLeaveParty,
    OnMasterFighting,
    OnMasterLevelUp,
    OnMasterQuit,
    OnMasterSit,
    OnMasterRelax,
    OnMasterBow,
    OnMasterLogin,
    OnLevelUp,
    OnEquip,
    OnEat,
    OnEatReady,
}

/// A partner's chat lines, one list per [`TalkKind`].
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TalkInfo {
    pub lines: [Vec<String>; 17],
}

impl TalkInfo {
    pub fn get(&self, kind: TalkKind) -> &[String] {
        &self.lines[kind as usize]
    }
}

/// The default talk table, shown in client chat; `name` is replaced with the master's name by the caller.
const DEFAULT_TALKS: [&[&str]; 17] = [
    &["Reporting for duty, name!", "I'm here, name!", "Ready when you are, name."],
    &["Here they come!", "Leave this to me!", "Let's do this!"],
    &["name! Hang in there!", "No... name!", "Get up, name!"],
    &["Nice weather today.", "What should we do next, name?", "Hmm hmm~", "I could use a little rest."],
    &["A party! How fun!", "Nice to meet everyone!"],
    &["Just the two of us again.", "Back to you and me, name."],
    &["I've got your back, name!", "Don't push too hard!"],
    &["You leveled up! Amazing, name!", "As expected of you, name!"],
    &["Leaving already? See you soon, name.", "Don't be gone too long, name."],
    &["Taking a break?", "A rest sounds nice."],
    &["Feeling relaxed?", "Phew, nice and easy."],
    &["So polite, name!", "*bows back*"],
    &["Welcome back, name!", "I missed you, name!"],
    &["I got stronger!", "Did you see that? I leveled up!"],
    &["How do I look?", "Thanks for the gear, name!"],
    &["Yum! Thank you, name!", "Delicious~"],
    &["I'm getting hungry, name...", "Got anything to eat?"],
];

pub(crate) fn default_talks() -> &'static TalkInfo {
    static T: LazyLock<TalkInfo> =
        LazyLock::new(|| TalkInfo { lines: DEFAULT_TALKS.map(|l| l.iter().map(|s| (*s).to_owned()).collect()) });
    &T
}

/// Comma-split rows, no normalisation; rows with the same id accumulate, empty cells are skipped.
/// A row shorter than 18 columns is rejected whole, before any of its lines are added.
pub fn parse_talks(file: &str, text: &str) -> (Table<u32, TalkInfo>, LoadStat) {
    let mut t: Table<u32, TalkInfo> = Table::default();
    let mut st = s_rows(file, text, false, |p| {
        let id: u32 = num(p, 0)?;
        col(p, 17)?;
        let new = !t.contains_key(&id);
        let ti = t.entry_or_default(id);
        for (list, s) in ti.lines.iter_mut().zip(&p[1..=17]) {
            if !s.is_empty() {
                list.push((*s).to_owned());
            }
        }
        Ok(new)
    });
    st.keys = t.len() as u32;
    (t, st)
}
