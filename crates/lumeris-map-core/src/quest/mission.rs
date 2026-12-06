//! Infinite Corridor exploration missions. All run state lives in transient `t_int` variables, so a relog drops the
//! current run.

use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_lib::Packet;

use crate::combat::MobCallbackKind;
use crate::ids::SessionId;
use crate::packets::quest as P;
use crate::script::ctx::{ScriptCtx, ScriptResult};
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::{HErr, HResult};

/// The mission ticket item id.
pub const MISSION_TICKET: u32 = 10056800;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Talk {
        map: u32,
        npcs: &'static [u32],
    },
    Hunt {
        map: u32,
        targets: &'static [(u32, i32)],
    },
    Boss {
        targets: &'static [(u32, i32)],
    },
}

impl Step {
    fn targets(&self) -> &'static [(u32, i32)] {
        match *self {
            Step::Talk { .. } => &[],
            Step::Hunt { targets, .. } | Step::Boss { targets } => targets,
        }
    }
}

/// One mission. Its time limit is never enforced, so it is not stored.
#[derive(Debug)]
pub struct MissionDef {
    pub id: u32,
    pub name: &'static str,
    pub ticket_cost: i32,
    pub giver: u32,
    pub arena: u32,
    pub steps: [Step; 5],
}

impl MissionDef {
    /// Missions named "Lower..." unlock the Lower flag, all others the Middle flag.
    fn unlock_key(&self) -> &'static str {
        if self.name.starts_with("Lower") {
            "MissionUnlockLower"
        } else {
            "MissionUnlockMiddle"
        }
    }
}

const fn talk(map: u32, npcs: &'static [u32]) -> Step {
    Step::Talk { map, npcs }
}
const fn hunt(map: u32, targets: &'static [(u32, i32)]) -> Step {
    Step::Hunt { map, targets }
}
const fn boss(mob: &'static [(u32, i32)]) -> Step {
    Step::Boss { targets: mob }
}

/// The fixed mission table.
pub static MISSIONS: [MissionDef; 12] = [
    MissionDef {
        id: 1,
        name: "Lower Corridor Exploration 1",
        ticket_cost: 6,
        giver: 11003464,
        arena: 60916000,
        steps: [
            hunt(20214007, &[(15140100, 10), (10082001, 10), (15190201, 10)]),
            talk(20215007, &[11003486, 11003487, 11003488]),
            hunt(20216007, &[(14160502, 10), (15180100, 10), (26040003, 10)]),
            talk(20217002, &[11003474]),
            boss(&[(14170101, 1)]),
        ],
    },
    MissionDef {
        id: 2,
        name: "Lower Corridor Exploration 2",
        ticket_cost: 6,
        giver: 11003464,
        arena: 60917000,
        steps: [
            talk(20215010, &[11003499, 11003501, 11003502]),
            hunt(20216010, &[(15620100, 15), (19080002, 10), (16270000, 5)]),
            talk(20213010, &[11003513, 11003514, 11003515]),
            talk(20217000, &[11003475]),
            boss(&[(15520001, 1)]),
        ],
    },
    MissionDef {
        id: 3,
        name: "Lower Corridor Exploration 3",
        ticket_cost: 8,
        giver: 11003464,
        arena: 60918000,
        steps: [
            hunt(20215008, &[(15490100, 5), (15160200, 5), (15450200, 20)]),
            hunt(20214008, &[(14530300, 20), (14700100, 5), (14710100, 5)]),
            talk(20213008, &[11003528, 11003529, 11003532]),
            talk(20217005, &[11003476]),
            boss(&[(16260001, 1)]),
        ],
    },
    MissionDef {
        id: 4,
        name: "Lower Corridor Exploration 4",
        ticket_cost: 8,
        giver: 11003464,
        arena: 60919000,
        steps: [
            talk(20216009, &[11003535, 11003536, 11003537]),
            talk(20214009, &[11003541, 11003542, 11003545]),
            hunt(20213009, &[(15430300, 15), (10860500, 10), (15670100, 10)]),
            talk(20217003, &[11003477]),
            boss(&[(14630101, 1)]),
        ],
    },
    MissionDef {
        id: 5,
        name: "Lower Corridor Exploration 5",
        ticket_cost: 10,
        giver: 11003464,
        arena: 60920000,
        steps: [
            hunt(20213012, &[(15510100, 15), (15530100, 15), (15160300, 5)]),
            hunt(20214012, &[(15460100, 20), (26050010, 7), (10431001, 8)]),
            hunt(20215012, &[(14301001, 15), (16280001, 15), (10871101, 10)]),
            talk(20217004, &[11003478]),
            boss(&[(14560902, 1)]),
        ],
    },
    MissionDef {
        id: 6,
        name: "Lower Corridor Exploration 6",
        ticket_cost: 10,
        giver: 11003464,
        arena: 60921000,
        steps: [
            talk(20214011, &[11003573, 11003574, 11003575]),
            talk(20215011, &[11003578, 11003579, 11003580]),
            talk(20216011, &[11003582, 11003583, 11003584]),
            talk(20217001, &[11003479]),
            boss(&[(16250001, 1)]),
        ],
    },
    MissionDef {
        id: 7,
        name: "Middle Corridor Exploration 1",
        ticket_cost: 3,
        giver: 11003468,
        arena: 60922000,
        steps: [
            hunt(20216000, &[(15140200, 5), (14290002, 5)]),
            talk(20215000, &[11003730]),
            hunt(20213007, &[(26100022, 5), (10062002, 5), (10070802, 3)]),
            talk(20217008, &[11003468]),
            boss(&[(15540002, 1)]),
        ],
    },
    MissionDef {
        id: 8,
        name: "Middle Corridor Exploration 2",
        ticket_cost: 3,
        giver: 11003468,
        arena: 60923000,
        steps: [
            talk(20213005, &[11003737, 11003739]),
            hunt(20216005, &[(10350102, 10), (10200300, 3)]),
            hunt(20214010, &[(10270002, 7), (10340003, 7)]),
            talk(20217006, &[11003469]),
            boss(&[(14551401, 1)]),
        ],
    },
    MissionDef {
        id: 9,
        name: "Middle Corridor Exploration 3",
        ticket_cost: 4,
        giver: 11003468,
        arena: 60924000,
        steps: [
            talk(20213002, &[11003755]),
            talk(20215002, &[11003764, 11003765]),
            hunt(20216008, &[(10870001, 5), (15480201, 5), (15550100, 5)]),
            talk(20217011, &[11003470]),
            boss(&[(15530301, 1)]),
        ],
    },
    MissionDef {
        id: 10,
        name: "Middle Corridor Exploration 4",
        ticket_cost: 4,
        giver: 11003468,
        arena: 60925000,
        steps: [
            hunt(20214003, &[(26060403, 10), (26091300, 10)]),
            hunt(20213003, &[(15630300, 10), (10401001, 5)]),
            talk(20215009, &[11003786, 11003789, 11003790]),
            talk(20217009, &[11003471]),
            boss(&[(15630401, 1)]),
        ],
    },
    MissionDef {
        id: 11,
        name: "Middle Corridor Exploration 5",
        ticket_cost: 5,
        giver: 11003468,
        arena: 60926000,
        steps: [
            hunt(20214004, &[(10000305, 3), (10030909, 15)]),
            hunt(20215004, &[(10380009, 40)]),
            hunt(20216012, &[(14660003, 10), (14300202, 5), (15480101, 10)]),
            talk(20217010, &[11003472]),
            boss(&[(16280901, 1)]),
        ],
    },
    MissionDef {
        id: 12,
        name: "Middle Corridor Exploration 6",
        ticket_cost: 5,
        giver: 11003468,
        arena: 60927000,
        steps: [
            talk(20216001, &[11003809, 11003810, 11003811]),
            hunt(20214001, &[(10190102, 10), (15620101, 8), (10410502, 8)]),
            hunt(20213011, &[(14280401, 10), (15380400, 10), (15630100, 10)]),
            talk(20217007, &[11003473]),
            boss(&[(16000903, 1)]),
        ],
    },
];

pub fn get(id: u32) -> Option<&'static MissionDef> {
    MISSIONS.iter().find(|m| m.id == id)
}

const K_ID: &str = "MissionID";
const K_STEP: &str = "MissionStep";
const K_KILL: [&str; 3] = ["MissionKill0", "MissionKill1", "MissionKill2"];
const K_TALK: &str = "MissionTalkMask";
const K_ARENA: &str = "MissionArena";

/// The active mission and its current step index (in range).
fn active(w: &World, sid: SessionId) -> Option<(ActorKey, &'static MissionDef, usize)> {
    let k = w.session_pc(sid).ok()?;
    let pc = w.pc(k).ok()?;
    let def = get(pc.mission_id())?;
    let idx = usize::try_from(pc.mission_step())
        .ok()
        .filter(|&i| i < def.steps.len())?;
    Some((k, def, idx))
}

fn t_int<'a>(w: &'a mut World, k: ActorKey, key: &str) -> Option<&'a mut i32> {
    w.pc_mut(k).ok().map(|pc| &mut pc.base.t_int[key])
}

fn clear_counters(w: &mut World, k: ActorKey) {
    for key in K_KILL.into_iter().chain([K_TALK]) {
        if let Some(v) = t_int(w, k, key) {
            *v = 0;
        }
    }
}

fn clear_active(w: &mut World, k: ActorKey) {
    for key in [K_ID, K_STEP, K_ARENA] {
        if let Some(v) = t_int(w, k, key) {
            *v = 0;
        }
    }
    clear_counters(w, k);
}

/// `[talked, npcs]` for a Talk step, else the first ≤3 kill counters.
fn progress(w: &World, k: ActorKey, step: Step) -> Vec<u16> {
    let Ok(pc) = w.pc(k) else { return Vec::new() };
    match step {
        Step::Talk { npcs, .. } => {
            let mask = pc.base.t_int[K_TALK];
            let done = (0..npcs.len()).filter(|&i| mask & (1 << i) != 0).count();
            vec![done as u16, npcs.len() as u16]
        }
        _ => (0..step.targets().len().min(3))
            .map(|t| pc.base.t_int[K_KILL[t]] as u16)
            .collect(),
    }
}

/// Sends the mission info (0x1A07).
pub fn send_mission_info(w: &mut World, sid: SessionId) {
    let Some((k, def, idx)) = active(w, sid) else {
        return;
    };
    let p = progress(w, k, def.steps[idx]);
    w.send(
        sid,
        P::mission_info(def.id, idx as u16, &p, def.steps.len() as u32),
    );
}

/// Sends the mission progress (0x1A08).
pub fn send_mission_progress(w: &mut World, sid: SessionId) {
    let Some((k, def, idx)) = active(w, sid) else {
        return;
    };
    let p = progress(w, k, def.steps[idx]);
    w.send(sid, P::mission_progress(def.id, idx as u16, &p));
}

/// Sends the giver's mission ids, sorted.
pub fn send_mission_list(w: &mut World, sid: SessionId, giver: u32) {
    let mut ids: Vec<u32> = MISSIONS
        .iter()
        .filter(|m| m.giver == giver)
        .map(|m| m.id)
        .collect();
    ids.sort_unstable();
    if let Some(s) = w.sessions.get_mut(&sid) {
        s.quest.mission_giver = Some(giver);
    }
    w.send(sid, P::mission_list(&ids));
}

/// Handles c-mission-accept (0x1A05).
pub fn on_mission_accept(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let Some(def) = get(P::parse_u32(&p.data)?) else {
        return Ok(());
    };
    // security: only a mission from the open giver's list is accepted, and a Middle mission only after a Lower
    // mission was cleared.
    if w.session(sid)?.quest.mission_giver != Some(def.giver) {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    let pc = w.pc(k)?;
    if def.unlock_key() == "MissionUnlockMiddle" && pc.c_int["MissionUnlockLower"] == 0 {
        return Ok(());
    }
    if pc.mission_id() != 0 {
        send_system_text(w, sid, "You already have an active mission.");
        return Ok(());
    }
    let party = pc.party_id.and_then(|id| w.social.parties.get(&id));
    if party.is_some_and(|p| p.leader != pc.char_id) {
        send_system_text(w, sid, "Only the party leader may accept a mission.");
        return Ok(());
    }
    let pc = w.pc(k)?;
    // Only the first ticket stack counts.
    let tickets = pc
        .inventory
        .get_item_by(MISSION_TICKET, SearchType::ItemId)
        .map_or(0, |i| i32::from(i.stack));
    if tickets < def.ticket_cost {
        send_system_text(
            w,
            sid,
            &format!(
                "You need {} Mission Tickets to accept this.",
                def.ticket_cost
            ),
        );
        return Ok(());
    }
    // security: completion refunds the cost, so no mission starts unless the tickets are really taken.
    if crate::item::delete_item_id(w, k, MISSION_TICKET, def.ticket_cost as u16, true).is_none() {
        return Ok(());
    }
    clear_active(w, k);
    *t_int(w, k, K_ID).ok_or(HErr::NotInWorld)? = def.id as i32;
    // security: an accept uses up the giver's list; another accept needs another talk to the giver.
    w.session_mut(sid)?.quest.mission_giver = None;
    send_mission_info(w, sid);
    Ok(())
}

/// Counts a talk to `npc` for the active Talk step; runs before the NPC's event starts.
pub fn on_talk_npc(w: &mut World, sid: SessionId, npc: u32) {
    let Some((k, def, idx)) = active(w, sid) else {
        return;
    };
    let Step::Talk { npcs, .. } = def.steps[idx] else {
        return;
    };
    let Some(i) = npcs.iter().position(|&n| n == npc) else {
        return;
    };
    let Some(mask) = t_int(w, k, K_TALK) else {
        return;
    };
    *mask |= 1 << i;
    let full = (1 << npcs.len()) - 1;
    if *mask & full == full {
        advance(w, sid);
    } else {
        send_mission_progress(w, sid);
    }
}

/// Counts a kill of `mob` on `map` for the active Hunt or Boss step.
pub fn on_mob_killed(w: &mut World, sid: SessionId, mob: u32, map: u32) {
    let Some((k, def, idx)) = active(w, sid) else {
        return;
    };
    let step = def.steps[idx];
    match step {
        Step::Talk { .. } => return,
        Step::Hunt { map: m, .. } if m != 0 && m != map => return,
        // security: the boss counts only in the mission's arena (`map` is the instance's template id).
        Step::Boss { .. } if map != def.arena => return,
        _ => {}
    }
    let mut changed = false;
    for (t, &(target, count)) in step.targets().iter().enumerate().take(3) {
        if let Some(v) = t_int(w, k, K_KILL[t])
            && target == mob
            && *v < count
        {
            *v += 1;
            changed = true;
        }
    }
    if !changed {
        return;
    }
    let done = w.pc(k).is_ok_and(|pc| {
        step.targets()
            .iter()
            .take(3)
            .enumerate()
            .all(|(t, &(_, c))| pc.base.t_int[K_KILL[t]] >= c)
    });
    if done {
        advance(w, sid);
    } else {
        send_mission_progress(w, sid);
    }
}

/// Moves the active mission to its next step, or completes it after the last.
fn advance(w: &mut World, sid: SessionId) {
    let Some((k, def, idx)) = active(w, sid) else {
        return;
    };
    let next = idx + 1;
    clear_counters(w, k);
    if next >= def.steps.len() {
        complete(w, sid, k, def);
        return;
    }
    if let Some(v) = t_int(w, k, K_STEP) {
        *v = next as i32;
    }
    if matches!(def.steps[next], Step::Boss { .. }) {
        enter_arena(w, sid, k, def);
    }
    send_mission_info(w, sid);
}

/// Creates the boss arena and warps the party into it.
fn enter_arena(w: &mut World, sid: SessionId, k: ActorKey, def: &MissionDef) {
    // security: arenas are freed, so the template's 998 instance ids never run out. A creator keeps one arena (the
    // previous one is deleted first) and it is deleted at the creator's logout.
    let Ok(me) = w.pc(k).map(|p| p.char_id) else {
        return;
    };
    let old: Vec<u32> = w
        .maps
        .iter()
        .filter(|(_, m)| m.inst.as_ref().is_some_and(|i| i.creator == Some(me)) && MISSIONS.iter().any(|d| d.arena == m.ori_id))
        .map(|(&id, _)| id)
        .collect();
    for id in old {
        crate::world::instance::delete_map_instance(w, id);
    }
    let Ok(from) = w.pc(k).map(|p| p.map_id) else {
        return;
    };
    let creator = crate::world::instance::InstanceCreator::Pc(k);
    let arena = crate::world::instance::create_map_instance(
        w, creator, def.arena, from, 100, 100, true, 999, false,
    );
    if arena == 0 {
        send_system_text(w, sid, "Could not open the boss arena.");
        return;
    }
    if let Some(v) = t_int(w, k, K_ARENA) {
        *v = arena as i32;
    }
    let Some((width, height)) = w.maps.get(&arena).map(|m| (m.info.width, m.info.height)) else {
        return;
    };
    if let Some(&(mob, _)) = def.steps[def.steps.len() - 1].targets().first()
        && let Some(m) = crate::world::spatial::spawn_mob(
            w,
            arena,
            mob,
            pos_x8to16(60, width),
            pos_y8to16(60, height),
            1000,
            None,
        )
    {
        crate::combat::set_mob_callback(w, m, MobCallbackKind::Dying, boss_dying);
    }
    let (x, y) = (pos_x8to16(87, width), pos_y8to16(32, height));
    let party = w.pc(k).ok().and_then(|p| p.party_id).and_then(|id| crate::social::party::members_online(w, id));
    let members = party.map_or_else(|| vec![k], |m| m.0);
    for m in members {
        if w.pc(m).is_ok_and(|p| p.online && p.map_id == from) {
            crate::world::map_change::send_actor_to_map(w, m, arena, x, y, false);
        }
    }
}

/// Boss death: every online PC within 12700 units counts the kill on the instance's template map id.
fn boss_dying(
    ctx: &mut ScriptCtx,
    mob: ActorKey,
    _pc: Option<ActorKey>,
) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.with(|w, _| {
            let Some((mob_id, map)) = w
                .actor(mob)
                .ok()
                .and_then(|a| a.as_mob())
                .map(|m| (m.base_data.as_ref().map_or(0, |d| d.id), m.base.map_id))
            else {
                return;
            };
            let ori = w.maps.get(&map).map_or(0, |m| m.ori_id);
            let near = crate::world::spatial::get_actors_area(w, mob, 12700, false, false);
            let sids: Vec<SessionId> = near
                .into_iter()
                .filter(|&a| w.pc(a).is_ok_and(|p| p.online))
                .filter_map(|a| w.session_of(a))
                .collect();
            for sid in sids {
                on_mob_killed(w, sid, mob_id, ori);
            }
        })
    })
}

/// Completes a mission: tickets back, the layer-6 skill point, the unlock flag, 0x1A09, the message.
fn complete(w: &mut World, sid: SessionId, k: ActorKey, def: &MissionDef) {
    give_item(w, k, MISSION_TICKET, def.ticket_cost as u16);
    // security: the skill point is given once per mission, not on every repeat.
    let once = format!("MissionSkillPoint{}", def.id);
    if (def.id == 6 || def.id == 12) && w.pc(k).is_ok_and(|pc| pc.c_int[once.as_str()] == 0) {
        if let Ok(pc) = w.pc_mut(k) {
            pc.set_skill_point(pc.skill_point().saturating_add(1));
            pc.c_int[once.as_str()] = 1;
        }
        w.flush_events();
        crate::pc::info::send_player_level(w, sid);
        send_system_text(w, sid, "Skill point increased by 1!");
    }
    if let Ok(pc) = w.pc_mut(k) {
        pc.c_int[def.unlock_key()] = 1;
    }
    w.send(sid, P::mission_state(def.id, 1));
    send_system_text(w, sid, &format!("Mission complete: {}", def.name));
    clear_active(w, k);
}

/// Gives an identified item; a non-stackable item is added `count` times, each a fresh item.
pub(crate) fn give_item(w: &mut World, k: ActorKey, id: u32, count: u16) {
    let items = &gd().items.items;
    if items.get(id).is_none() {
        return;
    }
    let mut item = items.new_item(id, true);
    if item.stackable(items) {
        item.stack = count;
        crate::item::add_item(w, k, item, true, false);
    } else {
        for _ in 0..count {
            crate::item::add_item(w, k, items.new_item(id, true), true, false);
        }
    }
}
