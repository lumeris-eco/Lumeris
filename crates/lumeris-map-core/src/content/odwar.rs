//! ODWar: symbol wars over a map. Off by default: no task or startup call starts a war, so only a GM command
//! starts it; the task stays unregistered.

use std::collections::BTreeMap;

use lumeris_db::data::gd;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::actor::Actor;
use lumeris_db::ids::{ActorId, ActorKey};

use crate::core::announce_all;
use crate::packets::content as pk;
use crate::world::World;
use crate::world::broadcast::{announce, map_pcs};
use crate::world::spatial::spawn_mob;

/// Result of a symbol revive (returned to scripts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviveResult {
    Success,
    NotDown,
    StillTrash,
    Faild,
}

/// Runtime state of one ODWar map.
#[derive(Debug, Default, Clone)]
pub struct OdWarState {
    /// symbol number -> (actor id, broken)
    pub symbols: BTreeMap<i32, (ActorId, bool)>,
    /// Score per actor, insertion order.
    pub score: Vec<(ActorId, i32)>,
    pub started: bool,
}

#[derive(Debug, Default)]
pub struct OdWarWorld {
    pub maps: BTreeMap<u32, OdWarState>,
}

fn captured_key(map: u32) -> String {
    format!("ODWar{map}Captured")
}

/// True while the map is not captured (the war is a defence).
pub fn is_defence(w: &World, map: u32) -> bool {
    w.server_vars.ints.get(&captured_key(map)).copied().unwrap_or(0) == 0
}

fn pos(w: &World, map: u32, x: u8, y: u8) -> Option<(i16, i16)> {
    let info = w.maps.get(&map)?.info;
    Some((pos_x8to16(x, info.width), pos_y8to16(y, info.height)))
}

/// Starts the war: spawns the symbols in a defence, the trash symbols otherwise.
pub fn start(w: &mut World, map: u32) {
    let Some(war) = gd().odwar.get(&map) else { return };
    let defence = is_defence(w, map);
    let mut st = OdWarState::default();
    for (&n, s) in &war.symbols {
        let Some((x, y)) = pos(w, map, s.x, s.y) else { return };
        let mob = if defence { s.mob_id } else { war.symbol_trash };
        let id = spawn_mob(w, map, mob, x, y, 2000, None).map_or(ActorId(0), |k| k.id);
        st.symbols.insert(n, (id, !defence));
    }
    st.started = true;
    w.content.odwar.maps.insert(map, st);
}

/// Adds to an actor's score, clamped at 0; only for ODWar maps.
pub fn update_score(w: &mut World, map: u32, actor: ActorId, delta: i32) {
    if gd().odwar.get(&map).is_none() {
        return;
    }
    let st = w.content.odwar.maps.entry(map).or_default();
    match st.score.iter_mut().find(|(a, _)| *a == actor) {
        Some(e) => e.1 = e.1.saturating_add(delta).max(0),
        None => st.score.push((actor, delta.max(0))),
    }
}

/// A symbol mob died: a symbol becomes a trash symbol, a dead trash symbol leaves an empty slot. A defence ends
/// lost once every symbol is broken.
pub fn odwar_symbol_down(w: &mut crate::world::World, map: u32, mob: lumeris_db::ids::ActorId) {
    let Some(war) = gd().odwar.get(&map) else { return };
    let Some((mob_id, x, y)) = w
        .maps
        .get(&map)
        .and_then(|m| m.get_actor(mob))
        .and_then(|k| w.resolve(k))
        .and_then(|a| a.actor.as_mob().map(|m| (m.mob_id(), a.actor.x, a.actor.y)))
    else {
        return;
    };
    let nums: Vec<i32> = w.content.odwar.maps.get(&map).map(|s| s.symbols.keys().copied().collect()).unwrap_or_default();
    let mut all_down = true;
    for n in nums {
        let Some(&(id, broken)) = w.content.odwar.maps.get(&map).and_then(|s| s.symbols.get(&n)) else { continue };
        let mut now = (id, broken);
        if id == mob {
            if mob_id == war.symbol_trash {
                now.0 = ActorId(0);
            } else if war.symbols.get(&n).is_some_and(|s| s.mob_id == mob_id) {
                now = (spawn_mob(w, map, war.symbol_trash, x, y, 10, None).map_or(ActorId(0), |k| k.id), true);
                if let Some(t) = crate::l10n::strings().odwar_symbol_down {
                    let t = crate::l10n::fmt_net(t, &[&n]).unwrap_or_default();
                    announce(w, map, &t);
                }
            }
        }
        if let Some(s) = w.content.odwar.maps.get_mut(&map) {
            s.symbols.insert(n, now);
        }
        all_down &= now.1;
    }
    if is_defence(w, map) && all_down {
        end(w, map, false);
    }
}

/// Revives a broken, cleared symbol at half HP; an attack ends won once no symbol is broken.
pub fn revive_symbol(w: &mut World, map: u32, number: i32) -> ReviveResult {
    let Some(war) = gd().odwar.get(&map) else { return ReviveResult::Faild };
    let (Some(sym), Some(&(id, broken))) =
        (war.symbols.get(&number), w.content.odwar.maps.get(&map).and_then(|s| s.symbols.get(&number)))
    else {
        return ReviveResult::Faild;
    };
    if !broken {
        return ReviveResult::NotDown;
    }
    if id != ActorId(0) {
        return ReviveResult::StillTrash;
    }
    let Some((x, y)) = pos(w, map, sym.x, sym.y) else { return ReviveResult::Faild };
    let Some(k) = spawn_mob(w, map, sym.mob_id, x, y, 10, None) else { return ReviveResult::Faild };
    if let Ok(a) = w.actor_mut(k) {
        a.hp = a.max_hp / 2;
    }
    crate::world::broadcast::broadcast(w, crate::events::EventType::HpmpspUpdate, None, k, false);
    if let Some(s) = w.content.odwar.maps.get_mut(&map) {
        s.symbols.insert(number, (k.id, false));
    }
    if let Some(t) = crate::l10n::strings().odwar_symbol_activate {
        let t = crate::l10n::fmt_net(t, &[&number]).unwrap_or_default();
        announce(w, map, &t);
    }
    if !is_defence(w, map) && w.content.odwar.maps.get(&map).is_some_and(|s| s.symbols.values().all(|x| !x.1)) {
        end(w, map, true);
    }
    ReviveResult::Success
}

/// True when a defence war of the map starts today and the apply window is still open.
pub fn can_apply(w: &World, map: u32, now: chrono::NaiveDateTime) -> bool {
    use chrono::{Datelike, Timelike};
    if !is_defence(w, map) {
        return false;
    }
    let Some(war) = gd().odwar.get(&map) else { return false };
    let day = now.weekday().num_days_from_sunday() as u8;
    war.start_time.get(&day).is_some_and(|&h| now.hour() < u32::from(h) || now.minute() < 15)
}

/// Result arithmetic in f32, truncated: (score/CP, EXP shown in the packet). The score is capped at 3000, x1.5
/// for WRP ranking <= 10, x0.75 on a loss, at least 200 on a win.
pub fn result_points(score: i32, wrp_ranking: u32, win: bool) -> (u32, u32) {
    let mut s = (score.max(0) as u32).min(3000);
    if wrp_ranking <= 10 {
        s = (s as f32 * 1.5f32) as u32;
    }
    if !win {
        s = (s as f32 * 0.75f32) as u32;
    }
    if win && s < 200 {
        s = 200;
    }
    (s, (s as f32 * 0.6f32) as u32)
}

/// Grants each online scorer its CP. intentional (client-visible): the EXP is shown in the result but never applied.
fn send_result(w: &mut World, map: u32, win: bool) {
    let score = w.content.odwar.maps.get(&map).map(|s| s.score.clone()).unwrap_or_default();
    for (id, sc) in score {
        let Some(k) = w.maps.get(&map).and_then(|m| m.get_actor(id)) else { continue };
        let Ok(pc) = w.pc_mut(k) else { continue };
        if !pc.online {
            continue;
        }
        let (cp, exp) = result_points(sc, pc.wrp_ranking, win);
        pc.set_cp(pc.cp().wrapping_add(cp));
        if let Some(sid) = w.session_of(k) {
            w.send(sid, pk::odwar_result(win, exp, exp, cp));
        }
    }
}

/// Ends the war: announces the outcome, sets or clears the captured flag, kills the map's other mobs (not after a
/// lost attack), sends the results of a defence, then the event areas.
pub fn end(w: &mut World, map: u32, win: bool) {
    let s = crate::l10n::strings();
    let defence = is_defence(w, map);
    let kill = if defence {
        if win {
            for t in [s.odwar_win, s.odwar_win2, s.odwar_win3, s.odwar_win4].into_iter().flatten() {
                announce_all(w, t);
            }
        } else {
            w.server_vars.ints.insert(captured_key(map), 1);
            if let Some(t) = s.odwar_lose {
                announce_all(w, t);
            }
        }
        true
    } else if win {
        w.server_vars.ints.insert(captured_key(map), 0);
        if let Some(t) = s.odwar_capture {
            announce_all(w, t);
        }
        true
    } else {
        false
    };
    if kill {
        // the war's own symbol mobs are spared; every other mob of the map that is not an `another` mob dies
        let symbols: Vec<ActorId> = w.content.odwar.maps.get(&map).map(|s| s.symbols.values().map(|v| v.0).collect()).unwrap_or_default();
        let mobs: Vec<ActorKey> = w.maps.get(&map).map_or_else(Vec::new, |m| m.actors_by_id.values().copied().collect());
        for k in mobs {
            if !symbols.contains(&k.id) && w.resolve(k).is_some_and(|a| matches!(&a.actor, Actor::Mob(m) if !m.another)) {
                crate::combat::mob::on_die(w, k);
            }
        }
    }
    if defence {
        send_result(w, map, win);
    }
    for k in map_pcs(w, map) {
        if w.pc(k).is_ok_and(|p| p.online)
            && let Some(sid) = w.session_of(k)
        {
            w.send(sid, pk::npc_set_event_area(0xF100_0000, 6, 127, 6, 127, 9005));
            w.send(sid, pk::npc_set_event_area(0xF100_0001, 245, 127, 245, 127, 9005));
        }
    }
    if let Some(st) = w.content.odwar.maps.get_mut(&map) {
        st.score.clear();
        st.started = false;
    }
}
