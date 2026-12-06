//! Which skill a mob casts.

use std::time::Duration;

use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::numcast::{cast_i32_f32, cast_i32_f64};
use lumeris_map_core::world::World;
use tokio::time::Instant;

use super::attack::Throw;
use super::cast::{cast_skill, casting};
use super::{dist, me, obj, obj_mut};

/// Casts skill `id` at level 1 on `target`: its id and position.
fn cast_at(w: &mut World, mob: ActorKey, id: u32, target: ActorKey) {
    let Some(t) = me(w, target) else { return };
    cast_skill(w, mob, id, 1, t.id.0, t.x, t.y);
}

/// The first entry whose running weight reaches `ran` (`ran <= acc`, so the first entry gets one extra outcome).
fn pick<T: Copy>(list: impl IntoIterator<Item = (T, i32)>, ran: i32) -> Option<T> {
    let mut acc = 0i32;
    list.into_iter().find_map(|(id, r)| {
        acc = acc.wrapping_add(r);
        (ran <= acc).then_some(id)
    })
}

/// Casts a weighted pick from `list` on `target`. RNG: world `rnd(0, total)`.
pub fn on_should_cast_skill(w: &mut World, mob: ActorKey, list: &[(u32, i32)], target: ActorKey) {
    if casting(w, mob) || list.is_empty() {
        return;
    }
    let total = list.iter().fold(0i32, |a, (_, r)| a.wrapping_add(*r));
    let ran = w.rnd(0, total);
    if let Some(id) = pick(list.iter().copied(), ran).filter(|&id| id != 0) {
        cast_at(w, mob, id, target);
    }
}

/// The skill choice of the new-style AI: HP-threshold skills first, then a weighted pick of the ready skills. RNG:
/// world `rnd(0, total)` only when `total > 1`. `Err` when max HP is 0 (the HP percentage divides by it), which
/// aborts the attack update.
pub fn on_should_cast_skill_new(w: &mut World, mob: ActorKey, target: ActorKey) -> Result<(), Throw> {
    if casting(w, mob) {
        return Ok(());
    }
    let Some(o) = obj(w, mob) else { return Ok(()) };
    let mode = o.mode.clone();
    let m = me(w, mob).ok_or(Throw)?;
    if !mode.skill_of_hp.is_empty() && mode.skill_of_hp.len() > o.skill_of_hp_used.len() {
        let (mut hp, mut id) = (0, 0);
        for &(k, v) in &mode.skill_of_hp {
            if hp < k && !o.skill_of_hp_used.contains(&k) {
                (hp, id) = (k, v);
            }
        }
        if hp > 0 {
            // intentional: `hp * 100` wraps in u32 above 42.9 M HP
            let pct = m.hp.wrapping_mul(100).checked_div(m.max_hp).ok_or(Throw)?;
            // the u32 percentage and the i32 threshold are compared as i64
            if i64::from(pct) <= i64::from(hp) {
                cast_at(w, mob, id, target);
                // intentional: the threshold is used up even if the cast silently failed
                if let Some(o) = obj_mut(w, mob) {
                    o.skill_of_hp_used.push(hp);
                }
                return Ok(());
            }
        }
    }
    let t = me(w, target).ok_or(Throw)?;
    let len = dist(&m, &t) / 145.0;
    let now = Instant::now();
    let o = obj(w, mob).ok_or(Throw)?;
    let list = if f64::from(mode.distance) < len && o.long_skill_time < now {
        &mode.skill_of_long[..]
    } else if o.short_skill_time < now {
        &mode.skill_of_short[..]
    } else {
        &[]
    };
    let used_time = used_time(w.resolve(mob).and_then(|a| a.actor.battle_start), now);
    let mut cands = Vec::new();
    for &(id, info) in list {
        let (max_lim, min_lim) = (hp_limit(m.max_hp, info.max_hp), hp_limit(m.max_hp, info.min_hp));
        if i64::from(max_lim) >= i64::from(m.hp) && i64::from(min_lim) <= i64::from(m.hp) && used_time > 0 {
            let o = obj_mut(w, mob).ok_or(Throw)?;
            match o.skill_cd.get(&id) {
                Some(&t) => {
                    if t < now {
                        cands.push((id, info));
                        o.skill_cd.remove(&id);
                    }
                }
                None => cands.push((id, info)),
            }
        }
    }
    let total = cands.iter().fold(0i32, |a, (_, i)| a.wrapping_add(i.rate));
    let ran = if total > 1 { w.rnd(0, total) } else { 0 };
    let mut id = pick(cands.iter().map(|(id, i)| (*id, i.rate)), ran).unwrap_or(0);
    let o = obj_mut(w, mob).ok_or(Throw)?;
    if o.next_surely_skill_id != 0 {
        id = std::mem::take(&mut o.next_surely_skill_id);
    }
    if id == 0 {
        return Ok(());
    }
    cast_at(w, mob, id, target);
    let o = obj_mut(w, mob).ok_or(Throw)?;
    // intentional: `skill_ok` may be left over from another cast path
    if o.skill_ok {
        let now = Instant::now();
        // a pick outside the candidates or one already on cooldown gets no new cooldown entry
        if let Some((_, info)) = cands.iter().find(|(c, _)| *c == id)
            && !o.skill_cd.contains_key(&id)
        {
            o.skill_cd.insert(id, now + secs(info.cd));
        }
        o.long_skill_time = now + secs(mode.long_cd);
        o.short_skill_time = now + secs(mode.short_cd);
        o.skill_ok = false;
    }
    Ok(())
}

/// Whole seconds since the battle start, as i32.
// intentional: a battle start that was never set gives `i32::MIN`, so no list skill qualifies
pub fn used_time(battle_start: Option<std::time::Instant>, now: Instant) -> i32 {
    battle_start.map_or(i32::MIN, |b| cast_i32_f64(now.into_std().saturating_duration_since(b).as_secs_f64()))
}

/// `(max_hp * (pct * 0.01)) as i32 + 1`, in f32.
pub fn hp_limit(max_hp: u32, pct: i32) -> i32 {
    cast_i32_f32(max_hp as f32 * (pct as f32 * 0.01f32)).wrapping_add(1)
}

/// Skill-list eligibility of the An-style AI (`hp` compared with `pct * hp / 100`, in i64).
// intentional: the HP band multiplies by the current HP, not the max
pub fn an_eligible(hp: u32, max_hp: i32, min_hp: i32) -> bool {
    let hp = i64::from(hp);
    hp >= i64::from(min_hp) * hp / 100 && hp <= i64::from(max_hp) * hp / 100
}

fn secs(s: i32) -> Duration {
    Duration::from_secs(u64::try_from(s).unwrap_or(0))
}

/// The skill choice of the An-style AI: a weighted skill list, then its skills in sequence; a failing step ends the
/// choice quietly. RNG: world `rnd(0, total)` when a new list is drawn.
pub fn on_should_cast_skill_an(w: &mut World, mob: ActorKey, target: ActorKey) {
    let _ = an(w, mob, target);
}

fn an(w: &mut World, mob: ActorKey, target: ActorKey) -> Option<()> {
    if casting(w, mob) {
        return Some(());
    }
    let mode = obj(w, mob)?.mode.clone();
    let m = me(w, mob)?;
    if obj(w, mob)?.need_new_skill_list {
        let temp: Vec<_> =
            mode.an_ai_skill_assemblage.iter().map(|(_, sl)| sl).filter(|sl| an_eligible(m.hp, sl.max_hp, sl.min_hp)).collect();
        let total = temp.iter().fold(0i32, |a, sl| a.wrapping_add(sl.rate));
        let ran = w.rnd(0, total);
        let now_list = pick(temp.iter().map(|sl| (*sl, sl.rate)), ran).cloned().unwrap_or_default();
        let o = obj_mut(w, mob)?;
        o.now_skill_list = now_list;
        // intentional: with no eligible list it stays false for good
        o.need_new_skill_list = false;
        o.sequence = 1;
    }
    let skills = obj(w, mob)?.now_skill_list.skills.clone();
    let now = Instant::now();
    for (key, si) in &skills {
        let skill = gd().skills.get_skill(si.skill_id, 1)?;
        let (m, t) = (me(w, mob)?, me(w, target)?);
        let ok = dist(&m, &t) <= f64::from(i32::from(skill.data.range) * 145);
        let o = obj_mut(w, mob)?;
        if !ok {
            // intentional: rewritten for every out-of-range entry, passed ones too
            o.needlen = (f32::from(skill.data.range) - 1.0).max(1.0);
        }
        if i64::from(*key) >= i64::from(o.sequence) {
            // intentional: the sequence advances even when the cast silently failed
            if ok {
                o.skill_delay = si.delay;
                cast_at(w, mob, si.skill_id, target);
                let o = obj_mut(w, mob)?;
                o.sequence = o.sequence.wrapping_add(1);
            } else if o.skill_wait <= now {
                o.sequence = o.sequence.wrapping_add(1);
                o.skill_wait = now + Duration::from_secs(5);
            }
            break;
        }
        if i64::from(o.sequence) > skills.len() as i64 {
            o.need_new_skill_list = true;
            break;
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::pick;

    /// `ran <= acc` gives the first entry one extra outcome.
    #[test]
    fn tv13_weighted_pick() {
        let l = [(1u32, 10), (2, 20), (3, 30)];
        assert_eq!(pick(l, 0), Some(1));
        assert_eq!(pick(l, 10), Some(1));
        assert_eq!(pick(l, 11), Some(2));
        assert_eq!(pick(l, 30), Some(2));
        assert_eq!(pick(l, 31), Some(3));
        assert_eq!(pick(l, 60), Some(3));
        assert_eq!(pick([(7u32, 0)], 0), Some(7));
        assert_eq!(pick::<u32>([], 0), None);
        let ev = [(100u32, 30), (101, 70)];
        assert_eq!((pick(ev, 30), pick(ev, 31), pick(ev, 99)), (Some(100), Some(101), Some(101)));
    }
}
