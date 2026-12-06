//! Registry rows of the `extra` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 1508, dict: Dict::Player, try_cast: crate::extra::weapon::passive::min_cri_rate_up::try_cast, proc: crate::extra::weapon::passive::min_cri_rate_up::proc, before_cast: None, src: "MinCriRateUp" },
    SkillEntry { id: 2078, dict: Dict::Player, try_cast: crate::extra::repair::metal_repair::try_cast, proc: crate::extra::repair::metal_repair::proc, before_cast: None, src: "MetalRepair" },
    SkillEntry { id: 8900, dict: Dict::Player, try_cast: crate::extra::c1skill::shadow_blast::try_cast, proc: crate::extra::c1skill::shadow_blast::proc, before_cast: None, src: "ShadowBlast" },
];
