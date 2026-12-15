//! Skill-engine glue: passive casting, buff validity checks, item use, skill casts and the hooks for granted skills,
//! PC death and skill reset.

use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ItemType;
use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::{self, Buff, Class};
use lumeris_map_core::combat::numcast::{cast_i32_i64, cast_u32_f32};
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill::check_status_can_be_attacked;
use lumeris_map_core::combat::skill_util::{SkillList, addition_core, lvmax};
use lumeris_map_core::events::{EventType, SkillArg};
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;

use crate::registry::{self, registry};

/// Does nothing: `crate::install` builds the registry.
pub fn init(_w: &mut World) -> anyhow::Result<()> {
    Ok(())
}

/// Whether `id` has a player handler (the player table, generic partner skill ids included).
pub fn has_player_handler(id: u32) -> bool {
    registry().is_some_and(|r| r.player_or_generic(id).is_some())
}

/// The class of the addition `name` when it is a `Buff`.
fn class_of(w: &World, a: ActorKey, name: &str) -> Option<Class> {
    w.resolve(a)?.actor.status.additions.get(name)?.as_any().downcast_ref::<Buff>().map(|b| b.class)
}

fn addition_names(w: &World, a: ActorKey) -> Vec<String> {
    w.resolve(a).map(|x| x.actor.status.additions.keys().map(str::to_owned).collect()).unwrap_or_default()
}

/// Ends every passive buff, then procs each passive with a handler, list by list, and recomputes the skill-effect status.
pub fn cast_passive_skills(w: &mut World, pc: ActorKey) {
    for n in addition_names(w, pc) {
        // intentional: only buffs whose class is exactly `Class::Passive` are removed; passive kinds with their own
        // class stay
        if class_of(w, pc, &n) == Some(Class::Passive) {
            additions::remove(w, pc, &n);
        }
    }
    let Ok(p) = w.pc(pc) else { return };
    let mut lists: Vec<Skill> = p.skills.values().cloned().collect();
    if !p.rebirth() || p.job != p.job_3() {
        lists.extend(p.skills2.values().cloned());
        lists.extend(p.skills_reserve.values().cloned());
    } else {
        lists.extend(p.skills2_1.values().cloned());
        lists.extend(p.skills2_2.values().cloned());
        lists.extend(p.skills3.values().cloned());
        lists.extend(p.dual_job_skills.iter().cloned());
    }
    for s in lists {
        if s.data.active || !has_player_handler(s.id()) {
            continue;
        }
        let (id, lv) = (s.id(), s.level);
        let mut arg = SkillArg { skill: Some(s), ..Default::default() };
        registry::proc_skill(w, id, pc, Some(pc), &mut arg, lv);
    }
    lumeris_map_core::status_calc::calc_status_on_skill_effect(w, pc);
}

/// Grants skill `id` at `lv` without saving it (marionette activation).
pub fn add_skill_nosave(w: &mut World, pc: ActorKey, id: u32, lv: u8) {
    if let Some(skill) = gd().skills.get_skill(id, lv) {
        grant(w, pc, skill);
    }
}

/// A no-save copy in `pc.skills` (an id the PC already has is left alone); a passive is cast at once.
fn grant(w: &mut World, pc: ActorKey, mut skill: Skill) {
    let Ok(p) = w.pc_mut(pc) else { return };
    if p.skills.contains_key(&skill.id()) {
        return;
    }
    skill.no_save = true;
    p.skills.insert(skill.id(), skill.clone());
    if !skill.data.active {
        let mut arg = SkillArg { skill: Some(skill), ..Default::default() };
        skill_cast(w, pc, pc, &mut arg);
    }
}

/// Removes a granted skill (marionette end) from `pc.skills` only; the caller re-casts passives.
pub fn remove_skill(w: &mut World, pc: ActorKey, id: u32) {
    if gd().skills.get_skill(id, 1).is_some()
        && let Ok(p) = w.pc_mut(pc)
    {
        p.skills.remove(&id);
    }
}

/// PC death hook: every skill step of a PC death runs in `combat::skill::on_pc_die`; nothing is left for this
/// hook.
pub fn on_pc_die(_w: &mut World, _pc: ActorKey) {}

/// Resets the skills of `page` for the PC's session through `combat::skill::reset_skill`.
pub fn reset_skill(w: &mut World, pc: ActorKey, page: u8) {
    if let Some(sid) = w.session_of(pc) {
        lumeris_map_core::combat::skill::reset_skill(w, sid, page);
    }
}

/// `1 + var[name] / 100` of the passive bonus `name`, else 1.
fn fighter_rate(w: &World, a: ActorKey, name: &str) -> f32 {
    // an addition without that var (or none at all) gives no bonus
    addition_core(w, a, name).and_then(|c| c.var_opt(name)).map_or(1.0, |v| v as f32 / 100.0 + 1.0)
}

/// The `103/104/105` recovery-skill bonus of a PC user: `15 + base * maxlv * 0.03`.
fn skill_bonus(w: &World, s: ActorKey, id: u32, base: i16) -> u32 {
    let Ok(pc) = w.pc(s) else { return 0 };
    if base <= 0 || !(pc.skills.contains_key(&id) || pc.dual_job_skills.iter().any(|k| k.id() == id)) {
        return 0;
    }
    let lv = i32::from(lvmax(pc, id, &[SkillList::Skills]));
    cast_u32_f32(15.0 + (i32::from(base) * lv) as f32 * 0.03)
}

/// The flag and value of one recovered stat: `> 0` heals, `< 0` damages, the value is `-x` as i32.
fn mark(base: i16, x: u32, heal: u32, damage: u32, f: &mut u32, v: &mut i32) {
    if base == 0 {
        return;
    }
    *f |= if base > 0 { heal } else { damage };
    *v = cast_i32_i64(-i64::from(x));
}

/// The `duration > 0` branch of `item_use`: per positive stat, its `*_medicine` field is set, then
/// `medicine1/2/3(None, d, duration)` is applied to d.
fn medicine(w: &mut World, d: ActorKey, hp: i16, mp: i16, sp: i16, duration: u32) {
    use additions::concrete::{medicine1, medicine2, medicine3};
    let life = lumeris_map_core::combat::numcast::cast_i32_u32(duration);
    type SetFn = fn(&mut lumeris_db::status::Status, i16);
    type Ctor = fn(&World, Option<Skill>, ActorKey, i32) -> Buff;
    let steps: [(i16, SetFn, Ctor); 3] = [
        (hp, |st, v| st.hp_medicine = v, medicine1),
        (mp, |st, v| st.mp_medicine = v, medicine2),
        (sp, |st, v| st.sp_medicine = v, medicine3),
    ];
    for (v, set, ctor) in steps {
        if v <= 0 {
            continue;
        }
        if let Ok(a) = w.actor_mut(d) {
            set(&mut a.status, v);
        }
        let m = ctor(w, None, d, life);
        additions::apply(w, d, m);
    }
}

/// Uses `arg.item` from s on d: medicine buffs for an item with a duration, else an instant HP/SP/MP/EP recovery.
pub fn item_use(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) {
    // a missing target or item does nothing
    let (Some(d), Some(item)) = (d, arg.item.as_ref()) else { return };
    let b = item.base_data(&gd().items.items).clone();
    arg.affected_actors = vec![d];
    arg.init();
    // a USE item with an event (max HP/MP/SP boosts) is the script's: its HP/MP/SP columns are the boost, not a heal
    if b.item_type == ItemType::USE && b.event_id != 0 {
        return;
    }
    if b.duration > 0 {
        medicine(w, d, b.hp, b.mp, b.sp, b.duration);
        return;
    }
    let mut counter = 0;
    for i in [d] {
        let Some(a) = w.resolve(i) else { continue };
        if a.actor.buff.test(lumeris_db::buff::BuffFlag::NoRegen) {
            continue;
        }
        let st = &a.actor.status;
        let iris = |gate: i16| if gate > 100 { f32::from(st.potion_iris) / 100.0 } else { 1.0 };
        let recover = match b.item_type {
            // intentional: the FOOD iris bonus is gated on foot_iris but reads potion_iris
            ItemType::FOOD => fighter_rate(w, i, "FoodFighter") + iris(st.foot_iris) - 1.0,
            ItemType::POTION => fighter_rate(w, i, "PotionFighter") + iris(st.potion_iris) - 1.0,
            _ => 1.0,
        };
        let (mut hp, mut sp, mut mp, ep) = if b.is_rate {
            let r = |max: u32, v: i16| cast_u32_f32((i64::from(max) * i64::from(v)) as f32 * recover / 100.0);
            (r(a.actor.max_hp, b.hp), r(a.actor.max_sp, b.sp), r(a.actor.max_mp, b.mp), b.delay / 100)
        } else {
            let r = |v: i16| cast_u32_f32(f32::from(v) * recover);
            (r(b.hp), r(b.sp), r(b.mp), b.delay)
        };
        hp = hp.wrapping_add(skill_bonus(w, s, 103, b.hp));
        mp = mp.wrapping_add(skill_bonus(w, s, 104, b.mp));
        sp = sp.wrapping_add(skill_bonus(w, s, 105, b.sp));
        if let Ok(a) = w.actor_mut(i) {
            a.hp = a.hp.wrapping_add(hp).min(a.max_hp);
            a.sp = a.sp.wrapping_add(sp).min(a.max_sp);
            a.mp = a.mp.wrapping_add(mp).min(a.max_mp);
            a.ep = a.ep.wrapping_add(ep).min(a.max_ep);
        }
        if let (Some(f), Some(vh), Some(vs), Some(vm)) =
            (arg.flag.get_mut(counter), arg.hp.get_mut(counter), arg.sp.get_mut(counter), arg.mp.get_mut(counter))
        {
            mark(b.hp, hp, flag::HP_HEAL, flag::HP_DAMAGE, f, vh);
            mark(b.sp, sp, flag::SP_HEAL, flag::SP_DAMAGE, f, vs);
            mark(b.mp, mp, flag::MP_HEAL, flag::MP_DAMAGE, f, vm);
        }
        counter += 1;
        broadcast(w, EventType::HpmpspUpdate, None, i, true);
    }
}

/// Casts `arg.skill` from s on d: player table, else mob table, else a warning and `affected = [d]`.
pub fn skill_cast(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg) {
    let aid = |w: &World, k: ActorKey| w.resolve(k).map_or(0, |a| a.actor.actor_id.0);
    arg.s_actor = aid(w, s);
    if arg.d_actor != 0xFFFF_FFFF {
        arg.d_actor = aid(w, d);
    }
    let Some(skill) = arg.skill.clone() else { return };
    let (id, lv) = (skill.id(), skill.level);
    let reg = registry();
    let player = reg.is_some_and(|r| r.player_or_generic(id).is_some());
    let mob = !player && reg.is_some_and(|r| r.mob(id).is_some());
    if player || mob {
        registry::proc_skill(w, id, s, Some(d), arg, lv);
        if arg.affected_actors.is_empty() && ![arg.s_actor, 0, 0xFFFF_FFFF].contains(&arg.d_actor) {
            if mob && !check_status_can_be_attacked(w, s, 3) {
                return;
            }
            arg.affected_actors.push(d);
            arg.init();
        }
    } else {
        arg.affected_actors.push(d);
        arg.init();
        tracing::warn!("No defination for skill:{}(ID:{id})", skill.data.name);
    }
}

/// Every `DefaultBuff` whose `check_valid` answers non-zero is removed (with its end).
pub fn check_buff_valid(w: &mut World, a: ActorKey) {
    for n in addition_names(w, a) {
        // the names are a snapshot: an entry removed by an earlier end is skipped
        if class_of(w, a, &n) != Some(Class::DefaultBuff) {
            continue;
        }
        let Some(mut b) = take(w, a, &n) else { continue };
        let mut result = None;
        for beh in &mut b.beh {
            if let Some(r) = beh.check_valid(w, a, &mut b.core) {
                result = Some(r);
            }
        }
        put(w, a, b);
        if result.is_some_and(|r| r != 0) {
            additions::remove(w, a, &n);
        }
    }
}

/// Out of `status.additions` for its own callback, so the handler gets `&mut World`.
fn take(w: &mut World, a: ActorKey, name: &str) -> Option<Buff> {
    let obj = w.actor_mut(a).ok()?.status.additions.remove(name)?;
    let any: Box<dyn std::any::Any> = obj;
    any.downcast::<Buff>().ok().map(|b| *b)
}

/// Back into the slot `take` freed (the additions map gives a new key the last freed slot first).
fn put(w: &mut World, a: ActorKey, b: Buff) {
    if let Ok(actor) = w.actor_mut(a) {
        let name = b.core.name.clone();
        actor.status.additions.remove(&name);
        actor.status.additions.insert(name, Box::new(b));
    }
}

#[cfg(test)]
mod tests;
