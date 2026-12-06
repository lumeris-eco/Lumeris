//! Registry rows of the `cof` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 2178, dict: Dict::Player, try_cast: crate::cof::weaponskills::emergency_evade::try_cast, proc: crate::cof::weaponskills::emergency_evade::proc, before_cast: None, src: "EmergencyEvade" },
    SkillEntry { id: 20000, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::giantchicken::black_hole::proc, before_cast: Some(crate::cof::giantchicken::black_hole::before_cast), src: "BlackHole" },
    SkillEntry { id: 20001, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::giantchicken::gugu_poison::proc, before_cast: Some(crate::cof::giantchicken::gugu_poison::before_cast), src: "GuguPoison" },
    SkillEntry { id: 20002, dict: Dict::Player, try_cast: crate::cof::weaponskills::energy_one::try_cast, proc: crate::cof::weaponskills::energy_one::proc, before_cast: None, src: "EnergyOne" },
    SkillEntry { id: 20004, dict: Dict::Player, try_cast: crate::cof::weaponskills::iai::try_cast, proc: crate::cof::weaponskills::iai::proc, before_cast: None, src: "Iai" },
    SkillEntry { id: 20005, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::discard::ice_hole::proc, before_cast: Some(crate::cof::discard::ice_hole::before_cast), src: "IceHole" },
    SkillEntry { id: 20006, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::discard::cloud_palm::proc, before_cast: Some(crate::cof::discard::cloud_palm::before_cast), src: "CloudPalm" },
    SkillEntry { id: 20007, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::discard::wind_god_leg::proc, before_cast: Some(crate::cof::discard::wind_god_leg::before_cast), src: "WindGodLeg" },
    SkillEntry { id: 20009, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::beardad::attack::proc, before_cast: Some(crate::cof::beardad::attack::before_cast), src: "Attack" },
    SkillEntry { id: 20010, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::lordknight::knight_attack::proc, before_cast: Some(crate::cof::lordknight::knight_attack::before_cast), src: "KnightAttack" },
    SkillEntry { id: 20011, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::lordknight::ice_heart::proc, before_cast: Some(crate::cof::lordknight::ice_heart::before_cast), src: "IceHeart" },
    SkillEntry { id: 20012, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::lordknight::iceroad::proc, before_cast: Some(crate::cof::lordknight::iceroad::before_cast), src: "Iceroad" },
    SkillEntry { id: 20013, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::lordknight::ice_def::proc, before_cast: Some(crate::cof::lordknight::ice_def::before_cast), src: "IceDef" },
    SkillEntry { id: 20014, dict: Dict::Player, try_cast: crate::cof::weaponskills::snipe::try_cast, proc: crate::cof::weaponskills::snipe::proc, before_cast: None, src: "snipe" },
    SkillEntry { id: 20015, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::skyvulture::volcano_hell::proc, before_cast: Some(crate::cof::skyvulture::volcano_hell::before_cast), src: "VolcanoHell" },
    SkillEntry { id: 20017, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::cof::boss_pengpeng::black_hole_of_peng_peng::proc, before_cast: Some(crate::cof::boss_pengpeng::black_hole_of_peng_peng::before_cast), src: "BlackHoleOfPengPeng" },
];
