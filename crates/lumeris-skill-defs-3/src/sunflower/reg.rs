//! Registry rows of the `sunflower` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 4901, dict: Dict::Player, try_cast: crate::sunflower::mode_change::try_cast, proc: crate::sunflower::mode_change::proc, before_cast: None, src: "ModeChange" },
    SkillEntry { id: 25000, dict: Dict::Player, try_cast: crate::sunflower::passive_str::try_cast, proc: crate::sunflower::passive_str::proc, before_cast: None, src: "PassiveStr" },
    SkillEntry { id: 25001, dict: Dict::Player, try_cast: crate::sunflower::passive_agi::try_cast, proc: crate::sunflower::passive_agi::proc, before_cast: None, src: "PassiveAgi" },
    SkillEntry { id: 25002, dict: Dict::Player, try_cast: crate::sunflower::passive_int::try_cast, proc: crate::sunflower::passive_int::proc, before_cast: None, src: "PassiveInt" },
    SkillEntry { id: 25003, dict: Dict::Player, try_cast: crate::sunflower::passive_vit::try_cast, proc: crate::sunflower::passive_vit::proc, before_cast: None, src: "PassiveVit" },
    SkillEntry { id: 25004, dict: Dict::Player, try_cast: crate::sunflower::passive_dex::try_cast, proc: crate::sunflower::passive_dex::proc, before_cast: None, src: "PassiveDex" },
    SkillEntry { id: 25005, dict: Dict::Player, try_cast: crate::sunflower::passive_mag::try_cast, proc: crate::sunflower::passive_mag::proc, before_cast: None, src: "PassiveMag" },
    SkillEntry { id: 27052, dict: Dict::Player, try_cast: crate::sunflower::holy_light::try_cast, proc: crate::sunflower::holy_light::proc, before_cast: None, src: "HolyLight" },
    SkillEntry { id: 27053, dict: Dict::Player, try_cast: crate::sunflower::kyrie_eleison::try_cast, proc: crate::sunflower::kyrie_eleison::proc, before_cast: None, src: "KyrieEleison" },
    SkillEntry { id: 27054, dict: Dict::Player, try_cast: crate::sunflower::high_heal::try_cast, proc: crate::sunflower::high_heal::proc, before_cast: None, src: "HighHeal" },
    SkillEntry { id: 27055, dict: Dict::Player, try_cast: crate::sunflower::assumptio::try_cast, proc: crate::sunflower::assumptio::proc, before_cast: None, src: "Assumptio" },
    SkillEntry { id: 27056, dict: Dict::Player, try_cast: crate::sunflower::judex::try_cast, proc: crate::sunflower::judex::proc, before_cast: None, src: "Judex" },
    SkillEntry { id: 27057, dict: Dict::Player, try_cast: crate::sunflower::adoramus::try_cast, proc: crate::sunflower::adoramus::proc, before_cast: None, src: "Adoramus" },
    SkillEntry { id: 27058, dict: Dict::Player, try_cast: crate::sunflower::oratio::try_cast, proc: crate::sunflower::oratio::proc, before_cast: None, src: "Oratio" },
    SkillEntry { id: 27059, dict: Dict::Player, try_cast: crate::sunflower::turn_undead::try_cast, proc: crate::sunflower::turn_undead::proc, before_cast: None, src: "TurnUndead" },
    SkillEntry { id: 27060, dict: Dict::Player, try_cast: crate::sunflower::equip_change::try_cast, proc: crate::sunflower::equip_change::proc, before_cast: None, src: "EquipChange" },
];
