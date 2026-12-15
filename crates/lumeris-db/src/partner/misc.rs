//! Partner food, food recipes, skill effects and motions.

use super::{num, s_rows};
use crate::data::num::parse_int;
use crate::data::{Dup, LoadStat, Table};

/// One partner food row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerFood {
    pub item_id: u32,
    /// seconds
    pub next_feed_time: u32,
    pub rank_exp: u32,
    pub reliability_up_rate: u16,
    /// partner ranks that may eat it
    pub rank_min: u8,
    pub rank_max: u8,
    /// partner system it is for, 0 = any
    pub system_id: u8,
}

/// `partner_food.csv`: rows as in `s_rows` with the `"" / "null" -> "0"` pass, first id wins.
pub fn parse_food(file: &str, text: &str) -> (Table<u32, PartnerFood>, LoadStat) {
    let mut t = Table::default();
    let mut st = s_rows(file, text, true, |p| {
        let item_id = num(p, 0)?;
        let (rank_min, rank_max, system_id) = (num(p, 1)?, num(p, 2)?, num(p, 3)?);
        // minutes → seconds; the u32 multiply wraps
        let next_feed_time = num::<u32>(p, 4)?.wrapping_mul(60);
        let f = PartnerFood {
            item_id,
            next_feed_time,
            rank_exp: num(p, 5)?,
            reliability_up_rate: num(p, 6)?,
            rank_min,
            rank_max,
            system_id,
        };
        Ok(t.insert(item_id, f, Dup::FirstWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}

/// One partner food recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerFoodRecipe {
    pub input_id: u32,
    pub material_id: u32,
    pub count: u16,
    pub output_id: u32,
    // the cooking level column is validated, not kept
}

/// `partner_food_recipe.csv`: rows shorter than 5 fields are skipped, every row is appended to its
/// input id's list in file order (no duplicate check).
pub fn parse_recipes(file: &str, text: &str) -> (Table<u32, Vec<PartnerFoodRecipe>>, LoadStat) {
    let mut t: Table<u32, Vec<PartnerFoodRecipe>> = Table::default();
    let mut st = s_rows(file, text, true, |p| {
        if p.len() < 5 {
            return Err(format!("{} fields, need 5", p.len()));
        }
        num::<u8>(p, 3)?;
        let r = PartnerFoodRecipe {
            input_id: num(p, 0)?,
            material_id: num(p, 1)?,
            count: num(p, 2)?,
            output_id: num(p, 4)?,
        };
        t.entry_or_default(r.input_id).push(r);
        Ok(true)
    });
    st.keys = t.len() as u32;
    (t, st)
}

/// One partner skill effect. The timing fields are -1 when the file leaves them out
/// ("keep the skill table's value").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerSkillEffect {
    pub skill_id: u32,
    /// lower-cased: `magic|phys|heal|buff|none`
    pub category: String,
    pub power: i32,
    pub element: u8,
    pub aoe: u8,
    pub duration: i32,
    /// lower-cased; `-` = none
    pub buff_type: String,
    pub buff_value: i32,
    pub cast_time: i32,
    pub delay: i32,
    pub single_cd: i32,
    pub mp: i32,
    pub sp: i32,
}

/// `partner_skill_effect.csv`: rows under 8 fields are skipped, fields are trimmed, last id wins.
pub fn parse_skill_effects(file: &str, text: &str) -> (Table<u32, PartnerSkillEffect>, LoadStat) {
    let mut t = Table::default();
    let mut st = s_rows(file, text, false, |p| {
        if p.len() < 8 {
            return Err(format!("{} fields, need 8", p.len()));
        }
        let p: Vec<&str> = p.iter().map(|s| s.trim()).collect();
        let opt = |i: usize| p.get(i).and_then(|s| parse_int(s)).unwrap_or(-1);
        let e = PartnerSkillEffect {
            skill_id: num(&p, 0)?,
            category: p[1].to_ascii_lowercase(),
            power: num(&p, 2)?,
            element: num(&p, 3)?,
            aoe: num(&p, 4)?,
            duration: num(&p, 5)?,
            buff_type: p[6].to_ascii_lowercase(),
            buff_value: num(&p, 7)?,
            cast_time: opt(8),
            delay: opt(9),
            single_cd: opt(10),
            mp: opt(11),
            sp: opt(12),
        };
        Ok(t.insert(e.skill_id, e, Dup::LastWins))
    });
    st.keys = t.len() as u32;
    (t, st)
}

/// One joint motion of player and partner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerMotion {
    pub id: u8,
    pub master_motion: u32,
    pub partner_motion: u32,
    /// Where the partner stands first (85 = a cell beside the master, 0 = where it is).
    pub position: u8,
    /// Facings in 45° steps clockwise from the direction the master looks at the partner.
    pub partner_dir: u8,
    pub master_dir: u8,
}

/// `partner_motion_together.csv`: rows as in `s_rows`, no normalisation, appended per partner item id in file order.
pub fn parse_motions(file: &str, text: &str) -> (Table<u32, Vec<PartnerMotion>>, LoadStat) {
    let mut t: Table<u32, Vec<PartnerMotion>> = Table::default();
    let mut st = s_rows(file, text, false, |p| {
        let item: u32 = num(p, 0)?;
        let m = PartnerMotion {
            id: num(p, 1)?,
            master_motion: num(p, 6)?,
            partner_motion: num(p, 4)?,
            position: num(p, 2)?,
            partner_dir: num(p, 3)?,
            master_dir: num(p, 5)?,
        };
        t.entry_or_default(item).push(m);
        Ok(true)
    });
    st.keys = t.len() as u32;
    (t, st)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal row: the timing fields default to -1; a short row is an error.
    #[test]
    fn skill_effect_defaults() {
        let (t, st) = parse_skill_effects("x", "1,PHYS,100,0,0,0,ATK,5\n1,x\n");
        assert_eq!((st.rows, st.errors), (2, 1));
        let e = t.get(&1).unwrap();
        assert_eq!((e.category.as_str(), e.buff_type.as_str()), ("phys", "atk"));
        assert_eq!([e.cast_time, e.delay, e.single_cd, e.mp, e.sp], [-1; 5]);
    }

    /// The joint motion row keeps the stand position and both facings.
    #[test]
    fn motion_layout_columns() {
        let (t, _) = parse_motions("x", "10158800,0,85,2,9000,1,2048,note,\n");
        let m = &t.get(&10158800).unwrap()[0];
        assert_eq!((m.partner_motion, m.master_motion), (9000, 2048));
        assert_eq!((m.position, m.partner_dir, m.master_dir), (85, 2, 1));
    }
}
