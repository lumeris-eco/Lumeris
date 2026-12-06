//! Registry rows of the `group18` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 23001, dict: Dict::Player, try_cast: crate::group18::newskill::traveler::hart_heal::try_cast, proc: crate::group18::newskill::traveler::hart_heal::proc, before_cast: None, src: "HartHeal" },
    SkillEntry { id: 23002, dict: Dict::Player, try_cast: crate::group18::newskill::traveler::thunder_fall::try_cast, proc: crate::group18::newskill::traveler::thunder_fall::proc, before_cast: None, src: "ThunderFall" },
    SkillEntry { id: 23003, dict: Dict::Player, try_cast: crate::group18::newskill::traveler::thunder_fall_effect::try_cast, proc: crate::group18::newskill::traveler::thunder_fall_effect::proc, before_cast: None, src: "ThunderFall_Effect" },
    SkillEntry { id: 23004, dict: Dict::Player, try_cast: crate::group18::newskill::traveler::silva::try_cast, proc: crate::group18::newskill::traveler::silva::proc, before_cast: None, src: "Silva" },
    SkillEntry { id: 23005, dict: Dict::Player, try_cast: crate::group18::newskill::traveler::earth_quake::try_cast, proc: crate::group18::newskill::traveler::earth_quake::proc, before_cast: None, src: "EarthQuake" },
    SkillEntry { id: 23006, dict: Dict::Player, try_cast: crate::group18::newskill::traveler::earth_quake_effect::try_cast, proc: crate::group18::newskill::traveler::earth_quake_effect::proc, before_cast: None, src: "EarthQuake_Effect" },
];
