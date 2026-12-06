//! Hit and critical results of physical and magic attacks.

use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::data::gd;
use lumeris_db::global::Race;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_db::status::{AdditionMap, Status};

use crate::combat::additions::{self, Buff};
use crate::combat::numcast::cast_i32_f32;
use crate::combat::skill_util::{SkillList, lvmax};
use crate::world::World;

/// Outcome of an attack roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackResult {
    Hit,
    Miss,
    Avoid,
    Critical,
    Guard,
    Parry,
}

/// Skill `id` is in `list` or in the dual-job skills.
pub(crate) fn learned(pc: &ActorPc, id: u32, list: SkillList) -> bool {
    let dict = match list {
        SkillList::Skills => &pc.skills,
        SkillList::Skills2 => &pc.skills2,
        SkillList::Skills2_1 => &pc.skills2_1,
        SkillList::Skills2_2 => &pc.skills2_2,
        SkillList::Skills3 => &pc.skills3,
        SkillList::SkillsReserve => &pc.skills_reserve,
    };
    dict.contains_key(&id) || pc.dual_job_skills.iter().any(|k| k.id() == id)
}

/// The world's key of `a`, through its map's id table.
fn key_of(w: &World, a: &Actor) -> Option<ActorKey> {
    w.maps.get(&a.map_id)?.actors_by_id.get(&a.actor_id).copied().filter(|&k| w.resolve(k).is_some())
}

/// The additions of `a`: callers pass clones (a `&mut World` is held), and a clone has no additions
/// (`AdditionMap::clone` is empty), so the live actor's map is read when it is in the world.
fn adds<'a>(w: &'a World, a: &'a Actor) -> &'a AdditionMap {
    key_of(w, a).and_then(|k| w.resolve(k)).map_or(&a.status.additions, |m| &m.actor.status.additions)
}

/// The buff `name`; `None` when absent or a placeholder (read as no effect).
fn buff<'a>(m: &'a AdditionMap, name: &str) -> Option<&'a Buff> {
    m.get(name)?.as_any().downcast_ref::<Buff>()
}

/// The per-race value of `v`, in the order HUMAN, BIRD, ANIMAL, MAGIC_CREATURE, PLANT, WATER_ANIMAL, MACHINE, ROCK,
/// ELEMENT, UNDEAD; a race is one value, so the first match is the only one. INSECT has no value.
fn by_race(r: Race, v: [i16; 10]) -> Option<i16> {
    use Race as R;
    let order = [
        R::HUMAN,
        R::BIRD,
        R::ANIMAL,
        R::MAGIC_CREATURE,
        R::PLANT,
        R::WATER_ANIMAL,
        R::MACHINE,
        R::ROCK,
        R::ELEMENT,
        R::UNDEAD,
    ];
    order.iter().position(|&x| x == r).map(|i| v[i])
}

/// `<race>_cri_up_iris` of the attacker by the target's race, added when `> 0`.
fn race_cri(st: &Status, r: Race) -> i32 {
    let v = by_race(
        r,
        [
            st.human_cri_up_iris,
            st.bird_cri_up_iris,
            st.animal_cri_up_iris,
            st.magic_c_cri_up_iris,
            st.plant_cri_up_iris,
            st.water_a_cri_up_iris,
            st.machine_cri_up_iris,
            st.rock_cri_up_iris,
            st.element_cri_up_iris,
            st.undead_cri_up_iris,
        ],
    );
    v.filter(|&v| v > 0).map_or(0, i32::from)
}

/// `<race>_hit_up_iris` of the attacker by the target's race, applied when `> 100`.
fn race_hit(st: &Status, r: Race) -> Option<f32> {
    let v = by_race(
        r,
        [
            st.human_hit_up_iris,
            st.bird_hit_up_iris,
            st.animal_hit_up_iris,
            st.magic_c_hit_up_iris,
            st.plant_hit_up_iris,
            st.water_a_hit_up_iris,
            st.machine_hit_up_iris,
            st.rock_hit_up_iris,
            st.element_hit_up_iris,
            st.undead_hit_up_iris,
        ],
    );
    v.filter(|&v| v > 100).map(|v| f32::from(v) / 100.0)
}

/// `<race>_avoid_up_iris` of the PC target by the attacker's race, applied when `> 100`.
fn race_avoid(st: &Status, r: Race) -> Option<f32> {
    let v = by_race(
        r,
        [
            st.human_avoid_up_iris,
            st.bird_avoid_up_iris,
            st.animal_avoid_up_iris,
            st.magic_c_avoid_up_iris,
            st.plant_avoid_up_iris,
            st.water_a_avoid_up_iris,
            st.machine_avoid_up_iris,
            st.rock_avoid_up_iris,
            st.element_avoid_up_iris,
            st.undead_avoid_up_iris,
        ],
    );
    v.filter(|&v| v > 100).map(|v| f32::from(v) / 100.0)
}

/// The luck avoid of skill `id` (973 physical, 960 magic).
/// RNG: one `rnd(0, 99)` when `id` is learned (`skills2_2` or dual).
fn luck_avoid(w: &mut World, s: &Actor, id: u32) -> bool {
    let Actor::Pc(pc) = s else { return false };
    if !learned(pc, id, SkillList::Skills2_2) {
        return false;
    }
    let lv = i32::from(lvmax(pc, id, &[SkillList::Skills2_2]));
    // intentional, client-visible: the attacker's own luck skill makes its attack Avoid; the goddess bonus (1114
    // in `skills3`/dual) doubles the 973/960 level and the 1114 level itself is not used
    let godness = if learned(pc, 1114, SkillList::Skills3) { lv * 2 } else { 0 };
    w.rnd(0, 99) < lv * 4 + godness
}

/// Result of a physical attack from `s` on `d`, with the skill's hit and crit bonuses.
/// RNG: [`rnd(0,99)` 973 learned] → `rnd(1,100)` crit → `rnd(1,100)` hit → [`rnd(1,100)` avoid] →
/// [`rnd(1,100)` guard: PC with a shield, or MOB] → [`rnd(0,100)` Insight] → [`rnd(1,100)` Parry].
pub fn attack_result(w: &mut World, s: &Actor, d: &Actor, ranged: bool, skill_hit_bonus: i32, skill_cri_bonus: i32) -> AttackResult {
    // luck avoid roll
    if luck_avoid(w, s, 973) {
        return AttackResult::Avoid;
    }
    let (sa, da) = (adds(w, s), adds(w, d));
    if sa.contains_key("PrecisionFire") || sa.contains_key("RoyalDealer") {
        return AttackResult::Hit;
    }
    if da.contains_key("FortressCircleSEQ") {
        return AttackResult::Miss;
    }
    let dark_light = buff(sa, "DarkLight").map(|b| b.core.var("DarkLight"));
    let flash_light = sa.contains_key("FlashLight").then(|| buff(sa, "FlashLight").and_then(|b| b.core.skill.as_ref()));
    let flash_light = flash_light.map(|k| k.map_or(0, |k| k.level));
    let cri_up = da.contains_key("CriUp");
    let (insight, parry) = (da.contains_key("Insight"), da.contains_key("Parry"));
    let after_critical = sa.contains_key("AffterCritical");

    let (st, dt) = (&s.status, &d.status);
    let (s_hit, d_avoid) = if ranged {
        (i32::from(st.hit_ranged), i32::from(dt.avoid_ranged))
    } else {
        (i32::from(st.hit_melee), i32::from(dt.avoid_melee))
    };
    let q = skill_hit_bonus.wrapping_add(s_hit) as f32 / (d_avoid as f32 * 0.7) * 100.0;
    // 0/0 gives NaN, kept as NaN (`f32::min` would drop it): no clamp or comparison below holds, so the attack is
    // never a Miss
    let mut hit = if q.is_nan() { q } else { q.min(100.0) };
    let (sl, dl) = (i32::from(s.level()), i32::from(d.level()));
    let diff = (sl - dl).abs() as f32 / 100.0;
    // both iris fields are the attacker's
    if sl - dl < 0 {
        hit *= 1.0 - diff * (1.0 - f32::from(st.level_hit_iris) / 100.0);
    } else {
        hit *= 1.0 + diff * (1.0 - f32::from(st.level_avoid_iris) / 100.0);
    }
    if let Some(v) = dark_light {
        hit *= 1.0 - v as f32 / 100.0;
    }
    if let Some(lv) = flash_light {
        hit *= 1.0 - f32::from(lv) * 6.0 / 100.0;
    }
    let mut cri = f32::from(st.hit_critical)
        + f32::from(st.cri_skill)
        + f32::from(st.cri_skill_rate)
        + f32::from(st.cri_item)
        + f32::from(st.hit_critical_iris);
    let criavd = f32::from(dt.avoid_critical)
        + f32::from(dt.criavd_skill)
        + f32::from(dt.criavd_item)
        + f32::from(dt.avoid_critical_iris);
    if cri_up {
        cri += (5 + i32::from(dt.cri_up_lv) * 5) as f32;
    }
    let s_pc = matches!(s, Actor::Pc(_));
    if s_pc {
        cri += race_cri(st, d.race) as f32;
    }
    let cribonus = skill_cri_bonus as f32 + if cri > criavd { cri - criavd } else { 1.0 };
    // crit roll
    let mut res = if w.rnd(1, 100) as f32 <= cribonus {
        hit += 35.0;
        AttackResult::Critical
    } else {
        AttackResult::Hit
    };
    if s_pc && let Some(f) = race_hit(st, d.race) {
        hit *= f;
    }
    // `f32::clamp` keeps NaN (the attack stays a hit)
    hit = hit.clamp(5.0, 95.0);
    // hit roll
    let mut hit_res = w.rnd(1, 100);
    if matches!(d, Actor::Pc(_))
        && let Some(f) = race_avoid(dt, s.race)
    {
        hit_res = cast_i32_f32(hit_res as f32 * f);
    }
    if hit_res as f32 > hit {
        return AttackResult::Miss;
    }
    // flat 5% avoid roll
    if w.rnd(1, 100) <= 5 {
        return AttackResult::Avoid;
    }
    // guard roll
    let guard = match d {
        Actor::Pc(pc) => {
            let shield = pc
                .inventory
                .equipment(EquipSlot::LeftHand)
                .is_some_and(|i| i.base_data(&gd().items.items).item_type == ItemType::SHIELD);
            shield && w.rnd(1, 100) <= i32::from(dt.guard_item) + i32::from(dt.guard_skill) + i32::from(dt.guard_iris)
        }
        Actor::Mob(m) if !m.another => w.rnd(1, 100) <= i32::from(dt.guard_skill),
        _ => false,
    };
    if guard {
        return AttackResult::Guard;
    }
    // Insight roll; a failed Insight roll falls through to Parry
    if insight && w.rnd(0, 100) < i32::from(dt.syaringan_rate) {
        return AttackResult::Avoid;
    } else if parry && w.rnd(1, 100) <= 30 {
        // Parry roll
        return AttackResult::Parry;
    }
    let sk = key_of(w, s);
    if after_critical {
        res = AttackResult::Critical;
        if let Some(k) = sk {
            additions::remove(w, k, "AffterCritical");
        }
    }
    if s.status.miss_revenge_hit {
        if let Some(a) = sk.and_then(|k| w.actor_mut(k).ok()) {
            a.status.miss_revenge_hit = false;
        }
        res = AttackResult::Critical;
    }
    res
}

/// Critical damage multiplier: the attacker's crit sum by type (PC: four fields, MOB: two, other: none), the
/// target's crit avoid by type, CriUp, PC race iris; `hit_critical_rate_iris` for every attacker.
pub fn crit_bonus(s: &Actor, d: &Actor, skill_cri_bonus: i32) -> f32 {
    let (st, dt) = (&s.status, &d.status);
    let mut cri = skill_cri_bonus;
    match s {
        Actor::Pc(_) => {
            cri += i32::from(st.hit_critical)
                + i32::from(st.cri_skill)
                + i32::from(st.cri_item)
                + i32::from(st.hit_critical_iris);
        }
        Actor::Mob(m) if !m.another => cri += i32::from(st.hit_critical) + i32::from(st.cri_skill),
        _ => {}
    }
    let criavd = match d {
        Actor::Pc(_) => {
            i32::from(dt.avoid_critical)
                + i32::from(dt.criavd_skill)
                + i32::from(dt.criavd_item)
                + i32::from(dt.avoid_critical_iris)
        }
        Actor::Mob(m) if !m.another => i32::from(dt.avoid_critical) + i32::from(dt.criavd_skill),
        _ => 0,
    };
    if d.status.additions.contains_key("CriUp") {
        cri += 5 + i32::from(dt.cri_up_lv) * 5;
    }
    if matches!(s, Actor::Pc(_)) {
        cri += race_cri(st, d.race);
    }
    // intentional: the divide first; f32 rounding differs from `res * rate / 100` (crit 32 → 1.3199999)
    (1.0 + (cri - criavd).max(0) as f32 / 100.0) * (f32::from(st.hit_critical_rate_iris) / 100.0)
}

/// Result of a magic attack from `s` on `d`: luck avoid, then Insight, else a hit.
/// RNG: [`rnd(0,99)` 960 learned] → [`rnd(0,100)` d has Insight].
pub fn magic_attack_result(w: &mut World, s: &Actor, d: &Actor) -> AttackResult {
    // luck avoid roll
    if luck_avoid(w, s, 960) {
        return AttackResult::Avoid;
    }
    // Insight roll
    if adds(w, d).contains_key("Insight") && w.rnd(0, 100) < i32::from(d.status.syaringan_rate) {
        return AttackResult::Avoid;
    }
    AttackResult::Hit
}

#[cfg(test)]
mod tests {
    use lumeris_db::actor::Actor;

    use super::crit_bonus;
    use crate::combat::numcast::cast_i32_f32;

    /// Fixed f32 results of `res = 1 + (cri - criavd) / 100; res *= rate / 100`.
    #[test]
    fn crit_bonus_golden() {
        let mut s = Actor::Mob(Box::default());
        let d = Actor::Mob(Box::default());
        s.status.hit_critical = 32;
        // rate 100: 1.32 * 1.0 = 1.3199999 in f32 (not 1.32 as `1.32 * 100 / 100`), so 75 damage → 98 (not 99)
        assert_eq!(crit_bonus(&s, &d, 0), 1.319_999_9);
        assert_eq!(cast_i32_f32(75.0 * crit_bonus(&s, &d, 0)), 98);
        // the skill crit bonus adds to cri: 32 + 11 = 43 → 1.43 * 1.0 = 1.4300001
        assert_eq!(crit_bonus(&s, &d, 11), 1.430_000_1);
        // rate 52, cri 1: 1.01 * 0.52 = 0.52519995 → 10000 damage → 5251
        s.status.hit_critical = 1;
        s.status.hit_critical_rate_iris = 52;
        assert_eq!(crit_bonus(&s, &d, 0), 0.525_199_95);
        assert_eq!(cast_i32_f32(10_000.0 * crit_bonus(&s, &d, 0)), 5251);
    }
}
