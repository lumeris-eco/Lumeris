//! `ReleaseAbility`, `AbilityVector` and `iris_ability_vector_info.csv`.

use crate::data::{Dup, LoadStat, Table};
use crate::partner::{col, enum_name, f_rows, num};

macro_rules! release_abilities {
    ($($v:ident),* $(,)?) => {
        /// Iris release abilities, numbered 0.. in declaration order and sent to the client as an i32. The
        /// spellings (`ELMDMG_PER_DWON`, `RECYCLE_WOLRDPOINT_UP`) are the CSV keys.
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u16)]
        pub enum ReleaseAbility { $($v),* }
        impl ReleaseAbility {
            pub const ALL: &[ReleaseAbility] = &[$(Self::$v),*];
            pub const NAMES: &[&str] = &[$(stringify!($v)),*];
        }
    };
}

#[rustfmt::skip]
release_abilities!(
    HP_MAX_UP, HP_PER_UP, MP_MAX_UP, MP_PER_UP, SP_MAX_UP, SP_PER_UP, HP_REC_UP, MP_REC_UP, SP_REC_UP,
    SKILL_MP_PER_DOWN, SKILL_SP_PER_DOWN, STR_UP, DEX_UP, INT_UP, VIT_UP, AGI_UP, MAG_UP, ATK_FIX_UP, ATK_PER_UP,
    MATK_FIX_UP, MATK_PER_UP, SHIT_FIX_UP, SHIT_PER_UP, LHIT_FIX_UP, LHIT_PER_UP, SAVOID_FIX_UP, SAVOID_PER_UP,
    LAVOID_FIX_UP, LAVOID_PER_UP, DEF_UP, DEF_PER_UP, MDEF_FIX_UP, MDEF_PER_UP, WEAPON_FIX_UP, WEAPON_PER_UP,
    EQUIP_DEF_FIX_UP, EQUIP_DEF_UP, HIT_UP, AVOID_UP, BDAMAGE_DOWN, MDAMAGE_DOWN, ELMDMG_PER_DWON, PT_DAMUP,
    PT_DAMDOWN, HELL_DAMUP, HELL_DAMDOWN, CRITICAL_UP, CRIAVOID_UP, GUARD_UP, PAYLOAD_FIX_UP, PAYLOAD_UP,
    CAPACITY_FIX_UP, CAPACITY_UP, DEAD_REVIVE, LV_DIFF_DOWN, REGI_POISON_UP, REGI_STONE_UP, REGI_SLEEP_UP,
    REGI_SILENCE_UP, REGI_SLOW_UP, REGI_CONFUSION_UP, REGI_ICE_UP, REGI_STUN_UP, CAN_BTPDOWN_PER, P_CSPD_PER_DOWN,
    P_CSPD_PER_UP, M_CSPD_PER_DOWN, M_CSPD_PER_UP, LV_DIFF_UP, PART_R_STPARAM0, PART_R_STPARAM1, PART_R_STPARAM2,
    PART_R_STPARAM3, PART_R_STPARAM4, PART_R_STPARAM5, PART_R_HPHEAL_UP, PART_R_HPMAX_FIX_UP, PART_R_HPMAX_UP,
    PART_MPHEAL_FIX_UP, PART_MPMAX_FIX_UP, PART_MPMAX_UP, PART_SPHEAL_FIX_UP, PART_SPMAX_FIX_UP, PART_SPMAX_UP,
    PART_ATK_FIX_UP, PART_ATK_PER_UP, PART_MATK_FIX_UP, PART_MATK_PER_UP, PART_SHIT_FIX_UP, PART_SHIT_PER_UP,
    PART_LHIT_FIX_UP, PART_LHIT_PER_UP, PART_SAVOID_FIX_UP, PART_SAVOID_PER_UP, PART_LAVOID_FIX_UP,
    PART_LAVOID_PER_UP, PART_DEF_MINUS_FIX_UP, PART_DEF_PER_FIX_UP, PART_MDEF_MINUS_FIX_UP, PART_MDEF_PER_FIX_UP,
    PART_MOVESPEED_UP, PART_R_ATKELEM_NONE, PART_R_ATKELEM_FIRE, PART_R_ATKELEM_WATER, PART_R_ATKELEM_WIND,
    PART_R_ATKELEM_EARTH, PART_R_ATKELEM_LIGHT, PART_R_ATKELEM_DARK, PART_R_DEFELEM_NONE, PART_R_DEFELEM_FIRE,
    PART_R_DEFELEM_WATER, PART_R_DEFELEM_WIND, PART_R_DEFELEM_EARTH, PART_R_DEFELEM_LIGHT, PART_R_DEFELEM_DARK,
    PART_EXP_UP, PART_RELIANCE_UP, PART_RELIANCE_HUMAN, PART_RELIANCE_BIRD, PART_RELIANCE_ANIMAL,
    PART_RELIANCE_INSECT, PART_RELIANCE_MAGIC_CREATURE, PART_RELIANCE_PLANT, PART_RELIANCE_WATER_ANIMAL,
    PART_RELIANCE_MACHINE, PART_RELIANCE_ROCK, PART_RELIANCE_ELEMENT, PART_RELIANCE_UNDEAD, PART_FOODTIME_PER,
    PART_DEATHPENA_TIME_FIX, PP_RELIANCE_UP, PP_PARTNER_POINT_UP, PP_POINT_UP, PP_PENA_TIME_DOWN, PP_WAVE_HP_REC,
    ELEMENT_ADD_DARK, ELEMENT_ADD_LIGHT, ELEMENT_ADD_FIRE, ELEMENT_ADD_WATER, ELEMENT_ADD_EARTH, ELEMENT_ADD_WIND,
    DUR_DAMAGE_DOWN, CHGSTATE_RATE_UP, FOOD_UP, POTION_UP, DAMUP_HUMAN, DAMUP_BIRD, DAMUP_ANIMAL, DAMUP_INSECT,
    DAMUP_MAGIC_CREATURE, DAMUP_PLANT, DAMUP_WATER_ANIMAL, DAMUP_MACHINE, DAMUP_ROCK, DAMUP_ELEMENT, DAMUP_UNDEAD,
    DAMDOWN_HUMAN, DAMDOWN_BIRD, DAMDOWN_ANIMAL, DAMDOWN_INSECT, DAMDOWN_MAGIC_CREATURE, DAMDOWN_PLANT,
    DAMDOWN_WATER_ANIMAL, DAMDOWN_MACHINE, DAMDOWN_ROCK, DAMDOWN_ELEMENT, DAMDOWN_UNDEAD, EXP_HUMAN, EXP_BIRD,
    EXP_ANIMAL, EXP_INSECT, EXP_MAGIC_CREATURE, EXP_PLANT, EXP_WATER_ANIMAL, EXP_MACHINE, EXP_ROCK, EXP_ELEMENT,
    EXP_UNDEAD, JEXP_HUMAN, JEXP_BIRD, JEXP_ANIMAL, JEXP_INSECT, JEXP_MAGIC_CREATURE, JEXP_PLANT, JEXP_WATER_ANIMAL,
    JEXP_MACHINE, JEXP_ROCK, JEXP_ELEMENT, JEXP_UNDEAD, HIT_HUMAN, HIT_BIRD, HIT_ANIMAL, HIT_INSECT,
    HIT_MAGIC_CREATURE, HIT_PLANT, HIT_WATER_ANIMAL, HIT_MACHINE, HIT_ROCK, HIT_ELEMENT, HIT_UNDEAD, AVOID_HUMAN,
    AVOID_BIRD, AVOID_ANIMAL, AVOID_INSECT, AVOID_MAGIC_CREATURE, AVOID_PLANT, AVOID_WATER_ANIMAL, AVOID_MACHINE,
    AVOID_ROCK, AVOID_ELEMENT, AVOID_UNDEAD, CRITICAL_HUMAN, CRITICAL_BIRD, CRITICAL_ANIMAL, CRITICAL_INSECT,
    CRITICAL_MAGIC_CREATURE, CRITICAL_PLANT, CRITICAL_WATER_ANIMAL, CRITICAL_MACHINE, CRITICAL_ROCK, CRITICAL_ELEMENT,
    CRITICAL_UNDEAD, MARIO_TIME_UP, MARIO_REUSE_TIME_CUT, A_TRANS_TIME_UP, A_TRANS_TIME_CUT, SELLRATE_UP,
    BUYRATE_DOWN, BOOST_POWER, BOOST_MAGIC, BOOST_HP, BOOST_CRITICAL, SLOT_ENCHANT, CARD_ASSEMBLY,
    EXPANSION_POINT_FIX_UP, SECT_POINT_PER_UP, MATERIAL_POINT_PER_UP, FISH_RARE_RATE_FIX_UP, FISH_BIG_RATE_FIX_UP,
    SEED_GROWTH_FIX_UP, SEED_AFFECTION_FIX_UP, TRANCE_SPEED_UP, TRANS_DAMAGE_NOCHG_UP, RECYCLE_WOLRDPOINT_UP,
    QUEST_EP_UP, QUEST_MP_UP, QUEST_UP, AM_FIX_UP, AM_PER_UP, EXP_UP, JEXP_UP, ITEMCREATE_EXP_UP, PAGE_EXP_UP,
    DJOB_JEXP_UP, CP_UP, RAREDROP_UP, AA_PENA_TIME_DOWN, SUB_CHAMP, KWAR_UP, KWAR_PENA_TIME_DOWN, SCALE_CHG,
    DROP_ITEM_ADD, ITEM_SYNTHE_FAIL_UP, ITEM_SYNTHE_SUCCESS_UP, REGI_HIPOISON_UP, NONE,
);

impl ReleaseAbility {
    /// Exact declared names only; numbers and comma lists are rejected.
    pub fn parse(s: &str) -> Option<Self> {
        Some(Self::ALL[enum_name(s, Self::NAMES)?])
    }
}

/// An iris ability vector: the abilities granted at each of its 10 levels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AbilityVector {
    pub id: u32,
    pub name: String,
    /// Index = level - 1; `None` = no entry for that level. Each level is cumulative, in first-insertion order (it
    /// reaches the client).
    pub levels: [Option<Vec<(ReleaseAbility, i32)>>; 10],
}

impl AbilityVector {
    /// The abilities at `lv`; a missing level is empty.
    pub fn level(&self, lv: u8) -> &[(ReleaseAbility, i32)] {
        let i = usize::from(lv).wrapping_sub(1);
        self.levels.get(i).and_then(Option::as_deref).unwrap_or(&[])
    }
}

/// `iris_ability_vector_info.csv` rows ([`f_rows`]), first id wins.
pub fn parse_vectors(file: &str, text: &str) -> (Table<u32, AbilityVector>, LoadStat) {
    let mut t = Table::default();
    let mut st = f_rows(file, text, |p| {
        let mut v = AbilityVector { id: num(p, 0)?, name: col(p, 1)?.to_owned(), ..Default::default() };
        let mut list: Vec<(ReleaseAbility, i32)> = Vec::new();
        for (i, slot) in v.levels.iter_mut().enumerate() {
            let name = col(p, 2 + 2 * i)?;
            if name == "0" {
                continue;
            }
            let ra = ReleaseAbility::parse(name).ok_or_else(|| format!("unknown ReleaseAbility {name:?}"))?;
            let value = num(p, 3 + 2 * i)?;
            match list.iter_mut().find(|(r, _)| *r == ra) {
                Some(e) => e.1 = value,
                None => list.push((ra, value)),
            }
            *slot = Some(list.clone());
        }
        Ok(t.insert(v.id, v, Dup::FirstWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discriminants() {
        use ReleaseAbility::*;
        assert_eq!(ReleaseAbility::ALL.len(), 266);
        let v = [(HP_MAX_UP, 0), (STR_UP, 11), (DEF_UP, 29), (PART_R_ATKELEM_NONE, 101), (ELEMENT_ADD_DARK, 135)];
        for (ra, d) in v.into_iter().chain([(EXP_UP, 249), (NONE, 265)]) {
            assert_eq!(ra as u16, d);
        }
        assert_eq!(ReleaseAbility::parse("ELMDMG_PER_DWON"), Some(ELMDMG_PER_DWON));
        assert_eq!(ReleaseAbility::parse("266"), None);
        assert_eq!(ReleaseAbility::parse("5"), None);
        assert_eq!(ReleaseAbility::parse("HP_MAX_UP,STR_UP"), None);
    }

    /// A vector whose first level is empty.
    #[test]
    fn skipped_levels() {
        let row = "9,X,0,0,STR_UP,3,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0\n";
        let (t, st) = parse_vectors("x", row);
        assert_eq!((st.rows, st.errors), (1, 0));
        let v = t.get(&9).unwrap();
        assert!(v.levels[0].is_none());
        assert_eq!(v.level(2), [(ReleaseAbility::STR_UP, 3)]);
        assert!((3..=10).all(|l| v.levels[l - 1].is_none()));
        assert!(v.level(0).is_empty() && v.level(11).is_empty());
        // an unknown name drops the row
        assert_eq!(parse_vectors("x", "9,X,FOO,1\n").1.errors, 1);
    }
}
