//! NPC click, quests, navi, missions, virtual shops and seasonal events.

use std::sync::Arc;

use chrono::{NaiveDate, NaiveDateTime, TimeDelta};
use futures::future::BoxFuture;
use lumeris_db::actor::{Actor, ActorMob, PlayerUsingShopType};
use lumeris_db::data::{Dup, gd, install};
use lumeris_db::econ::shop::{ShopItem, VShopCategory, VShopDb};
use lumeris_db::global::pos_x8to16;
use lumeris_db::ids::ActorKey;
use lumeris_db::mob::MobData;
use lumeris_db::navi::{Navi, NaviCategory, NaviEvent, StepRef};
use lumeris_db::npc::{Npc, NpcDb};
use lumeris_db::quest::{
    QUEST_STATUS_COMPLETED, QUEST_STATUS_FAILED, QUEST_STATUS_OPEN, QUEST_TYPE_HUNT, Quest,
    QuestInfo,
};
use lumeris_lib::Packet;
use lumeris_map_core::SessionId;
use lumeris_map_core::packets::quest as P;
use lumeris_map_core::packets::script as S;
use lumeris_map_core::quest::seasonal;
use lumeris_map_core::quest::{mission, navi, npc, quest as Q};
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult, reply};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, hex, op};
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{insert_actor, register_actor_with_id};

const NPC_A: u32 = 11000001;
const NPC_B: u32 = 11000002;
const NPC_OTHER_MAP: u32 = 11000003;
const AREA: u32 = 12345;
const AREA_HI: u32 = 12_000_000;
const E_QUEST: u32 = 20100;
const E_LONG: u32 = 20101;
const HUNT: u32 = 100;
const GATHER: u32 = 101;
const GATHER_TWICE: u32 = 102;
const COURIER_TWICE: u32 = 103;
const COURIER_ZERO: u32 = 104;
const STACKABLE: u32 = 10000002;
const JOB_GROUP: u32 = 9;
const Q_NOVICE: u32 = 105;
const Q_FIGHTER: u32 = 106;
const Q_SPELL: u32 = 107;

fn data() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let mut gd = fixture();
        if let Some(m) = gd.maps.maps.get_mut(&FIXTURE_MAP) {
            m.events.insert(AREA, vec![(20, 20)]);
            m.events.insert(AREA_HI, vec![(20, 20)]);
        }
        for (id, name, map) in [
            (NPC_A, "A", FIXTURE_MAP),
            (NPC_B, "B", FIXTURE_MAP),
            (NPC_OTHER_MAP, "C", 1),
        ] {
            gd.npcs.0.insert(
                id,
                Npc {
                    id,
                    name: name.into(),
                    map_id: map,
                    x: 10,
                    y: 10,
                },
                Dup::FirstWins,
            );
        }
        let q = QuestInfo {
            id: HUNT,
            group_id: 1,
            name: "Rat".into(),
            quest_type: QUEST_TYPE_HUNT,
            time_limit: 30,
            required_quest_point: 1,
            min_level: 0,
            max_level: 255,
            object_id: [100, 0, 0],
            count: [5, 3, 0],
            map_id: [FIXTURE_MAP, 0, 0],
            ..QuestInfo::default()
        };
        gd.quests.0.insert(HUNT, q, Dup::FirstWins);
        let g = QuestInfo {
            id: GATHER,
            group_id: 2,
            name: "Box".into(),
            quest_type: lumeris_db::quest::QUEST_TYPE_GATHER,
            time_limit: 30,
            max_level: 255,
            object_id: [10000000, 0, 0],
            count: [1, 0, 0],
            ..QuestInfo::default()
        };
        gd.quests.0.insert(GATHER, g, Dup::FirstWins);
        let g2 = QuestInfo {
            id: GATHER_TWICE,
            group_id: 3,
            name: "Twice".into(),
            quest_type: lumeris_db::quest::QUEST_TYPE_GATHER,
            time_limit: 30,
            max_level: 255,
            object_id: [STACKABLE, STACKABLE, 0],
            count: [1, 1, 0],
            ..QuestInfo::default()
        };
        gd.quests.0.insert(GATHER_TWICE, g2, Dup::FirstWins);
        let c = QuestInfo {
            id: COURIER_TWICE,
            npc_destination: NPC_B,
            object_id: [STACKABLE, STACKABLE, 0],
            count: [2, 2, 0],
            ..QuestInfo::default()
        };
        gd.quests.0.insert(COURIER_TWICE, c, Dup::FirstWins);
        let z = QuestInfo {
            id: COURIER_ZERO,
            npc_destination: NPC_B,
            object_id: [STACKABLE, 10000001, 10000000],
            count: [2, 0, -1],
            ..QuestInfo::default()
        };
        gd.quests.0.insert(COURIER_ZERO, z, Dup::FirstWins);
        for (id, job_type) in [(Q_NOVICE, 0), (Q_FIGHTER, 1), (Q_SPELL, 2)] {
            let q = QuestInfo {
                id,
                group_id: JOB_GROUP,
                name: "J".into(),
                quest_type: QUEST_TYPE_HUNT,
                max_level: 255,
                job_type,
                ..QuestInfo::default()
            };
            gd.quests.0.insert(id, q, Dup::FirstWins);
        }
        let mut cat = VShopCategory {
            id: 0,
            name: "A".into(),
            items: Default::default(),
        };
        cat.items.insert(
            10000000,
            ShopItem {
                item_id: 10000000,
                points: 30,
                rental_minutes: 0,
                comment: None,
            },
            Dup::FirstWins,
        );
        cat.items.insert(
            10000001,
            ShopItem {
                item_id: 10000001,
                points: u32::MAX,
                rental_minutes: 0,
                comment: None,
            },
            Dup::FirstWins,
        );
        gd.econ.eco_shop.categories.insert(0, cat, Dup::FirstWins);
        let row = |id: u32| {
            let mut f = vec!["0".to_string(); 180];
            f[0] = id.to_string();
            f[5] = "USE".into();
            f.join(",")
        };
        let mut stackable = row(STACKABLE).split(',').map(String::from).collect::<Vec<_>>();
        stackable[17] = "1".into();
        let csv = [row(10000000), row(10000001), row(mission::MISSION_TICKET), stackable.join(",")].join("\n");
        gd.items.items.add_csv("t.csv", &csv, &Default::default());
        install(gd);
    });
}

fn s_log(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.say(131, "ran") })
}

fn s_quest(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.handle_quest(1).await })
}

fn s_job_list(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.handle_quest(JOB_GROUP).await })
}

fn s_long(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.select("Q", "", &["A"]).await.map(drop) })
}

fn s_take(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.take_item(STACKABLE, 3)?;
        ctx.give_item(10000001, 1, 0, 0)
    })
}

fn s_exchange(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let done = ctx.exchange(&[(STACKABLE, 3)], &[(10000001, 1)])?;
        ctx.say(131, if done { "done" } else { "refused" })
    })
}

fn s_exchange_dup(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let done = ctx.exchange(&[(STACKABLE, 3), (STACKABLE, 3)], &[(10000001, 1)])?;
        ctx.say(131, if done { "done" } else { "refused" })
    })
}

const E_INTERNAL: u32 = 19_230_001;
const E_TAKE: u32 = 20102;
const E_EXCHANGE: u32 = 20103;
const E_TAKE_BIG: u32 = 20104;
const E_EXCHANGE_DUP: u32 = 20105;
const E_JOB_LIST: u32 = 20106;

fn s_take_big(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.take_item(STACKABLE, 10_000)?;
        ctx.give_item(10000001, 1, 0, 0)
    })
}

static EVENTS: [EventDef; 11] = [
    event_def(E_JOB_LIST, "Script.JobList", EventKind::Npc, s_job_list),
    event_def(E_EXCHANGE_DUP, "Script.ExchangeDup", EventKind::Npc, s_exchange_dup),
    event_def(E_TAKE_BIG, "Script.TakeBig", EventKind::Npc, s_take_big),
    event_def(E_INTERNAL, "Script.Internal", EventKind::Npc, s_log),
    event_def(NPC_A, "Script.A", EventKind::Npc, s_log),
    event_def(NPC_B, "Script.B", EventKind::Npc, s_log),
    event_def(AREA, "Script.Area", EventKind::Npc, s_log),
    event_def(E_QUEST, "Script.Quest", EventKind::Npc, s_quest),
    event_def(E_LONG, "Script.Long", EventKind::Npc, s_long),
    event_def(E_TAKE, "Script.Take", EventKind::Npc, s_take),
    event_def(E_EXCHANGE, "Script.Exchange", EventKind::Npc, s_exchange),
];

fn tw() -> TestWorld {
    data();
    let mut tw = TestWorld::new();
    tw.w.script.registry = Registry::build(&[&EVENTS]);
    tw
}

/// `add_pc` with the login packets it queued drained.
fn add_pc(tw: &mut TestWorld, x: i16, y: i16) -> (SessionId, ActorKey) {
    let r = tw.add_pc(FIXTURE_MAP, x, y);
    tw.sent(r.0);
    r
}

fn click(tw: &mut TestWorld, sid: SessionId, id: u32) {
    let mut p = Packet::from_data(hex("05 E6 00 00 00 00 00 00"));
    p.put_u32_at(id, 2);
    tw.step(|w| npc::on_npc_event_start(w, sid, &mut Packet::from_data(p.data.clone())))
        .unwrap();
}

fn bounce(id: u32) -> Vec<Vec<u8>> {
    vec![
        S::event_start(),
        S::event_start_result(id),
        S::current_event(id),
        S::event_end(),
    ]
}

fn dt(h: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 1, 1)
        .and_then(|d| d.and_hms_opt(h, 0, 0))
        .unwrap()
}

// ---- NPC event start ---------------------------------------------------------------------------------------------

#[test]
fn busy_click_bounces_and_keeps_the_running_script() {
    let mut tw = tw();
    let (sid, _) = add_pc(&mut tw, pos_x8to16(10, 256), pos_x8to16(10, 256));
    tw.step(|w| script::event_activate(w, sid, E_LONG));
    tw.sent(sid);
    click(&mut tw, sid, NPC_A);
    assert_eq!(tw.sent(sid), bounce(NPC_A));
    assert!(script::script_busy(&tw.w, sid));
}

#[test]
fn npc_distance_700_runs_701_bounces() {
    let mut tw = tw();
    let x = pos_x8to16(10, 256);
    let (sid, pc) = add_pc(&mut tw, x + 701, lumeris_db::global::pos_y8to16(10, 256));
    click(&mut tw, sid, NPC_A);
    assert_eq!(tw.sent(sid), bounce(NPC_A));
    tw.w.pc_mut(pc).unwrap().x = x + 700;
    click(&mut tw, sid, NPC_A);
    let p = tw.sent(sid);
    assert_eq!(op(&p[0]), 0x05DC, "{p:02X?}");
    assert_eq!(op(p.last().unwrap()), 0x05DD);
    assert!(p.len() > 4, "the script ran");
    // an NPC of another map bounces
    click(&mut tw, sid, NPC_OTHER_MAP);
    assert_eq!(tw.sent(sid), bounce(NPC_OTHER_MAP));
}

/// Security: a non-NPC event >= 11M (built-in portal, internal script) cannot be started by a click.
#[test]
fn non_npc_event_above_11m_bounces() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    click(&mut tw, sid, 0xF100_0000);
    assert_eq!(tw.sent(sid), bounce(0xF100_0000));
    assert_eq!(tw.w.pc(pc).unwrap().map_id, FIXTURE_MAP);
    // an internal script event with no NPC behind it does not run either
    click(&mut tw, sid, E_INTERNAL);
    assert_eq!(tw.sent(sid), bounce(E_INTERNAL));
}

/// Security: a map event >= 11M needs the PC in range like an area event; it never runs from anywhere on the map.
#[test]
fn map_event_above_11m_needs_range() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let set = |tw: &mut TestWorld, x: u8| {
        let p = tw.w.pc_mut(pc).unwrap();
        p.x = pos_x8to16(x, 256);
        p.y = lumeris_db::global::pos_y8to16(20, 256);
    };
    set(&mut tw, 100);
    click(&mut tw, sid, AREA_HI);
    assert_eq!(tw.sent(sid), bounce(AREA_HI));
    set(&mut tw, 22);
    click(&mut tw, sid, AREA_HI);
    assert_ne!(tw.sent(sid), bounce(AREA_HI));
}

#[test]
fn area_event_range_and_hack_counter() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let set = |tw: &mut TestWorld, x: u8, y: u8| {
        let p = tw.w.pc_mut(pc).unwrap();
        p.x = pos_x8to16(x, 256);
        p.y = lumeris_db::global::pos_y8to16(y, 256);
    };
    set(&mut tw, 23, 17);
    click(&mut tw, sid, AREA);
    assert!(tw.sent(sid).contains(&S::npc_message(AREA, "ran", 131, "")));
    set(&mut tw, 24, 20);
    for n in 1..=3 {
        click(&mut tw, sid, AREA);
        assert_eq!(
            tw.sent(sid).len(),
            if n > 2 { 5 } else { 4 },
            "bounce, plus the \"Dont hack\" system text from the third failure"
        );
        assert_eq!(tw.w.session(sid).unwrap().player.hack_counter, n);
    }
}

/// Security: the 11th hack announces "Dont hack" to everyone once and disconnects, so the announce never repeats.
#[test]
fn eleventh_hack_announces_once_and_disconnects() {
    let mut tw = tw();
    let (sid, _) = add_pc(&mut tw, 0, 0);
    let (other, _) = add_pc(&mut tw, 0, 0);
    for _ in 0..10 {
        click(&mut tw, sid, AREA);
    }
    assert!(tw.sent(other).is_empty());
    click(&mut tw, sid, AREA);
    assert_eq!(tw.sent(other).len(), 1, "one announce");
    assert!(!tw.w.sessions.contains_key(&sid), "disconnected");
}

// ---- quests -----------------------------------------------------------------------------------------------------

#[test]
fn quest_points_vector_8() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let now = dt(12);
    {
        let p = tw.w.pc_mut(pc).unwrap();
        p.quest_next_reset_time = now - TimeDelta::hours(30);
        p.set_quest_remaining(3);
    }
    tw.step(|w| Q::send_quest_points_with(w, sid, || now));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!(p.quest_remaining(), 13);
    assert_eq!(p.quest_next_reset_time, now + TimeDelta::hours(18));
    assert_eq!(tw.sent(sid), [P::quest_point(13, 18)]);
    // a clock that moves a little between the reads truncates to 17 h
    tw.w.pc_mut(pc).unwrap().quest_next_reset_time = now - TimeDelta::hours(30);
    let mut t = now;
    tw.step(|w| {
        Q::send_quest_points_with(w, sid, || {
            let r = t;
            t += TimeDelta::seconds(1);
            r
        })
    });
    assert_eq!(op(&tw.sent(sid)[0]), 0x196E);
    // unset next reset → now + 24 h, points unchanged
    let before = tw.w.pc(pc).unwrap().quest_remaining();
    tw.w.pc_mut(pc).unwrap().quest_next_reset_time = lumeris_db::global::DATETIME_MIN;
    tw.step(|w| Q::send_quest_points_with(w, sid, || now));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!(
        (p.quest_remaining(), p.quest_next_reset_time),
        (before, now + TimeDelta::hours(24))
    );
}

fn spawn_mob(tw: &mut TestWorld, id: u32) -> ActorKey {
    let mut m = ActorMob {
        base_data: Some(Arc::new(MobData {
            id,
            name: "Rat".into(),
            ..MobData::default()
        })),
        ..ActorMob::default()
    };
    m.base.map_id = FIXTURE_MAP;
    m.base.actor_id = lumeris_db::ids::ActorId(0x1000 + tw.w.next_gen);
    let k = insert_actor(&mut tw.w, Actor::Mob(Box::new(m)), HandlerKind::Mob);
    assert!(register_actor_with_id(&mut tw.w, k, FIXTURE_MAP));
    k
}

#[test]
fn hunt_count_vector_9_and_completion() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().quest = Some(Quest {
        id: HUNT,
        status: QUEST_STATUS_OPEN,
        end_time: dt(23),
        current_count: [0; 3],
    });
    let mob = spawn_mob(&mut tw, 100);
    let other = spawn_mob(&mut tw, 7);
    tw.step(|w| Q::quest_mob_killed(w, sid, mob, false));
    assert_eq!(
        tw.w.pc(pc).unwrap().quest.as_ref().unwrap().current_count,
        [1, 1, 0]
    );
    assert_eq!(tw.sent(sid), [P::quest_count([1, 1, 0])]);
    // a party kill of a non-party quest does not count
    tw.step(|w| Q::quest_mob_killed(w, sid, mob, true));
    assert!(tw.sent(sid).is_empty());
    for _ in 0..4 {
        tw.step(|w| Q::quest_mob_killed(w, sid, mob, false));
    }
    tw.sent(sid);
    tw.step(|w| Q::quest_mob_killed(w, sid, other, false));
    let q = tw.w.pc(pc).unwrap().quest.clone().unwrap();
    assert_eq!(
        (q.current_count, q.status),
        ([5, 3, 0], QUEST_STATUS_COMPLETED)
    );
    assert_eq!(
        tw.sent(sid),
        [
            P::quest_count([5, 3, 0]),
            P::quest_status(QUEST_STATUS_COMPLETED)
        ]
    );
}

#[test]
fn quest_expiry_vector_10() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().quest = Some(Quest {
        id: HUNT,
        status: QUEST_STATUS_OPEN,
        end_time: dt(10),
        current_count: [0; 3],
    });
    tw.step(|w| Q::send_quest_time_at(w, sid, dt(9) + TimeDelta::seconds(30)));
    assert_eq!(tw.sent(sid), [P::quest_rest_time(59)]);
    tw.step(|w| Q::send_quest_time_at(w, sid, dt(11)));
    assert_eq!(
        tw.sent(sid),
        [P::quest_status(QUEST_STATUS_FAILED), P::quest_rest_time(0)]
    );
    assert_eq!(
        tw.w.pc(pc).unwrap().quest.as_ref().unwrap().status,
        QUEST_STATUS_FAILED
    );
}

fn select(tw: &mut TestWorld, sid: SessionId, r: u8) {
    tw.step(|w| reply::on_npc_select(w, sid, &mut Packet::from_data(vec![0x05, 0xF7, r])))
        .unwrap();
}

#[test]
fn quest_accept_complete_fail_cancel() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().set_quest_remaining(5);
    tw.w.pc_mut(pc).unwrap().quest_next_reset_time =
        chrono::Local::now().naive_local() + TimeDelta::hours(5);

    // accept: list, a 0 reply keeps waiting, then the pick
    tw.step(|w| script::event_activate(w, sid, E_QUEST));
    let p = tw.sent(sid);
    assert_eq!(
        p.last().unwrap(),
        &P::quest_list(&[P::QuestRow {
            id: HUNT,
            kind: 1,
            name: "Rat",
            time_limit: 30,
            min_level: 0
        }])
    );
    tw.packet(sid, &hex("19 65 00 00 00 00")).unwrap();
    assert!(tw.sent(sid).is_empty());
    tw.packet(sid, &hex("19 65 00 00 00 64")).unwrap();
    let ops: Vec<u16> = tw.sent(sid).iter().map(|p| op(p)).collect();
    assert_eq!(ops, [0x03F7, 0x03FA, 0x1969, 0x196A, 0x196E, 0x05DD]);
    let q = tw.w.pc(pc).unwrap().quest.clone().unwrap();
    assert_eq!((q.id, q.status), (HUNT, QUEST_STATUS_OPEN));
    assert_eq!(tw.w.pc(pc).unwrap().quest_remaining(), 4);

    // cancel from the OPEN menu
    tw.step(|w| script::event_activate(w, sid, E_QUEST));
    tw.sent(sid);
    select(&mut tw, sid, 2);
    assert!(tw.w.pc(pc).unwrap().quest.is_none());
    assert!(tw.sent(sid).contains(&P::quest_delete()));

    // FAILED: fame - 1, quest removed
    tw.w.pc_mut(pc).unwrap().set_fame(2);
    tw.w.pc_mut(pc).unwrap().quest = Some(Quest {
        id: HUNT,
        status: QUEST_STATUS_FAILED,
        end_time: dt(1),
        current_count: [0; 3],
    });
    tw.step(|w| script::event_activate(w, sid, E_QUEST));
    assert_eq!(tw.w.pc(pc).unwrap().fame(), 1);
    assert!(tw.w.pc(pc).unwrap().quest.is_none());
    assert!(tw.sent(sid).contains(&P::quest_delete()));

    // COMPLETED: reward path, quest removed, player info after the delete
    tw.w.pc_mut(pc).unwrap().quest = Some(Quest {
        id: HUNT,
        status: QUEST_STATUS_COMPLETED,
        end_time: dt(1),
        current_count: [5, 3, 0],
    });
    tw.step(|w| script::event_activate(w, sid, E_QUEST));
    assert!(tw.w.pc(pc).unwrap().quest.is_none());
    let ops: Vec<u16> = tw.sent(sid).iter().map(|p| op(p)).collect();
    let del = ops.iter().position(|&o| o == 0x198C).expect("QUEST_DELETE");
    assert!(ops[..del].contains(&0x05F2), "sound 4006 before the delete");

    // no points left: the not-enough text and no list
    tw.w.pc_mut(pc).unwrap().set_quest_remaining(0);
    tw.step(|w| script::event_activate(w, sid, E_QUEST));
    assert!(!tw.sent(sid).iter().any(|p| op(p) == 0x1964));
}

/// Job type NOVICE in the quest data means no job limit; a quest limited to another job type stays hidden.
#[test]
fn quest_list_job_type_filter() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let p = tw.w.pc_mut(pc).unwrap();
    p.set_quest_remaining(5);
    p.quest_next_reset_time = chrono::Local::now().naive_local() + TimeDelta::hours(5);
    p.job = lumeris_db::global::PcJob::SWORDMAN;
    tw.step(|w| script::event_activate(w, sid, E_JOB_LIST));
    let row = |id| P::QuestRow {
        id,
        kind: QUEST_TYPE_HUNT,
        name: "J",
        time_limit: 0,
        min_level: 0,
    };
    assert_eq!(
        tw.sent(sid).last().unwrap(),
        &P::quest_list(&[row(Q_NOVICE), row(Q_FIGHTER)])
    );
}

/// Selection 1: the courier delivery trades the object in, gives other items back, completes and
/// rewards the quest in the same call.
#[test]
fn gather_quest_delivery() {
    use lumeris_db::item::ContainerType;
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().quest =
        Some(Quest { id: GATHER, status: QUEST_STATUS_OPEN, end_time: dt(23), current_count: [0; 3] });
    let items = &gd().items.items;
    let mut slots = Vec::new();
    for id in [10000000, 10000001] {
        let p = tw.w.pc_mut(pc).unwrap();
        slots.push(p.inventory.add_item(ContainerType::Body, items.new_item(id, true), items).unwrap().slot);
    }
    tw.step(|w| script::event_activate(w, sid, E_QUEST));
    tw.sent(sid);
    select(&mut tw, sid, 1);
    // trade-item: n=2, two slots, two counts of 1, gold 0; then PERFORM
    let mut d = vec![0x0A, 0x1B, 2];
    slots.iter().for_each(|s| d.extend(s.to_be_bytes()));
    d.push(2);
    d.extend([0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    tw.packet(sid, &d).unwrap();
    tw.packet(sid, &hex("0A 15 01")).unwrap();
    let p = tw.w.pc(pc).unwrap();
    assert!(p.quest.is_none(), "completed and rewarded in the same call");
    assert_eq!(lumeris_map_core::item::count_item(&tw.w, pc, 10000000), 0);
    assert_eq!(lumeris_map_core::item::count_item(&tw.w, pc, 10000001), 1, "the non-object item came back");
}

/// Security: the excess of a delivery is the traded item itself (rental kept), and an id listed in two counters
/// is not returned twice (never two fresh stacks of 4 for 5 traded).
#[test]
fn gather_excess_is_the_traded_item_once() {
    use lumeris_db::item::ContainerType;
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().quest =
        Some(Quest { id: GATHER_TWICE, status: QUEST_STATUS_OPEN, end_time: dt(23), current_count: [0; 3] });
    let items = &gd().items.items;
    let mut it = items.new_item(STACKABLE, true);
    it.stack = 5;
    it.rental = true;
    let slot = tw.w.pc_mut(pc).unwrap().inventory.add_item(ContainerType::Body, it, items).unwrap().slot;
    tw.step(|w| script::event_activate(w, sid, E_QUEST));
    tw.sent(sid);
    select(&mut tw, sid, 1);
    let mut d = vec![0x0A, 0x1B, 1];
    d.extend(slot.to_be_bytes());
    d.push(1);
    d.extend([0, 5, 0, 0, 0, 0, 0, 0, 0, 0]);
    tw.packet(sid, &d).unwrap();
    tw.packet(sid, &hex("0A 15 01")).unwrap();
    let p = tw.w.pc(pc).unwrap();
    let back = p.inventory.get_item_by(STACKABLE, lumeris_db::item::SearchType::ItemId).expect("excess returned");
    assert_eq!((back.stack, back.rental), (3, true));
    assert_eq!(lumeris_map_core::item::count_item(&tw.w, pc, STACKABLE), 3);
}

fn give_stack(tw: &mut TestWorld, pc: ActorKey, n: u16) {
    let items = &gd().items.items;
    let mut it = items.new_item(STACKABLE, true);
    it.stack = n;
    tw.w.pc_mut(pc).unwrap().inventory.add_item(lumeris_db::item::ContainerType::Body, it, items).unwrap();
}

/// Security: a short take fails the script and takes nothing; it never takes the 2 and goes on to give.
#[test]
fn short_take_item_fails_before_the_give() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    give_stack(&mut tw, pc, 2);
    tw.step(|w| script::event_activate(w, sid, E_TAKE));
    assert_eq!(lumeris_map_core::item::count_item(&tw.w, pc, STACKABLE), 2);
    assert_eq!(lumeris_map_core::item::count_item(&tw.w, pc, 10000001), 0);
}

fn stacks(tw: &TestWorld, pc: ActorKey) -> Vec<(u16, bool)> {
    let inv = &tw.w.pc(pc).unwrap().inventory;
    let body = inv.get_container(lumeris_db::item::ContainerType::Body);
    body.iter().filter(|i| i.id == STACKABLE).map(|i| (i.stack, i.change_mode)).collect()
}

/// Security: take_item takes exactly `n` from the first stack or nothing; a count split over two stacks is
/// refused.
#[test]
fn take_item_split_over_two_stacks_is_refused() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    give_stack(&mut tw, pc, 9999);
    give_stack(&mut tw, pc, 2);
    assert_eq!(stacks(&tw, pc), [(9999, false), (2, false)]);
    tw.step(|w| script::event_activate(w, sid, E_TAKE_BIG));
    assert_eq!(stacks(&tw, pc), [(9999, false), (2, false)]);
    assert_eq!(lumeris_map_core::item::count_item(&tw.w, pc, 10000001), 0);
}

/// A locked (change_mode) stack is never taken: take_item uses the first unlocked one.
#[test]
fn take_item_ignores_a_locked_stack() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    give_stack(&mut tw, pc, 9999);
    let inv = &mut tw.w.pc_mut(pc).unwrap().inventory;
    let slot = inv.get_container(lumeris_db::item::ContainerType::Body)[0].slot;
    inv.get_item_mut(slot).unwrap().change_mode = true;
    give_stack(&mut tw, pc, 2);
    tw.step(|w| script::event_activate(w, sid, E_TAKE));
    assert_eq!(stacks(&tw, pc), [(9999, true), (2, false)]);
    assert_eq!(lumeris_map_core::item::count_item(&tw.w, pc, 10000001), 0);
    give_stack(&mut tw, pc, 1);
    tw.step(|w| script::event_activate(w, sid, E_TAKE));
    assert_eq!(stacks(&tw, pc), [(9999, true)]);
    assert_eq!(lumeris_map_core::item::count_item(&tw.w, pc, 10000001), 1);
}

/// Security: a courier quest listing one id twice needs both counts summed; checking each alone would complete the
/// quest after taking 3 of 2+2.
#[test]
fn courier_with_one_id_twice_needs_the_sum() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().quest =
        Some(Quest { id: COURIER_TWICE, status: QUEST_STATUS_OPEN, end_time: dt(23), current_count: [1, 0, 0] });
    give_stack(&mut tw, pc, 3);
    tw.step(|w| script::event_activate(w, sid, NPC_B));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!(p.quest.as_ref().map(|q| (q.status, q.current_count[1])), Some((QUEST_STATUS_OPEN, 0)));
    assert_eq!(stacks(&tw, pc), [(3, false)]);
}

/// A courier counter with no positive count asks for nothing and does not fail the delivery after the earlier
/// counters' items are taken.
#[test]
fn courier_counter_without_count_is_skipped() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().quest =
        Some(Quest { id: COURIER_ZERO, status: QUEST_STATUS_OPEN, end_time: dt(23), current_count: [1, 0, 0] });
    give_stack(&mut tw, pc, 2);
    tw.step(|w| script::event_activate(w, sid, NPC_B));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!(p.quest.as_ref().map(|q| q.status), Some(QUEST_STATUS_COMPLETED));
    assert_eq!(stacks(&tw, pc), []);
}

/// An id listed twice in an exchange needs the sum: 3 owned do not pay for 3 + 3.
#[test]
fn exchange_with_one_id_twice_needs_the_sum() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let inv = &mut tw.w.pc_mut(pc).unwrap().inventory;
    inv.set_max_payload(lumeris_db::item::ContainerType::Body, 1000);
    inv.set_max_volume(lumeris_db::item::ContainerType::Body, 1000);
    give_stack(&mut tw, pc, 3);
    tw.step(|w| script::event_activate(w, sid, E_EXCHANGE_DUP));
    assert!(tw.sent(sid).contains(&S::npc_message(E_EXCHANGE_DUP, "refused", 131, "")));
    assert_eq!(stacks(&tw, pc), [(3, false)]);
    give_stack(&mut tw, pc, 3);
    tw.step(|w| script::event_activate(w, sid, E_EXCHANGE_DUP));
    assert!(tw.sent(sid).contains(&S::npc_message(E_EXCHANGE_DUP, "done", 131, "")));
    assert_eq!(stacks(&tw, pc), []);
}

#[test]
fn exchange_is_all_or_nothing() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let count = |tw: &TestWorld, id| lumeris_map_core::item::count_item(&tw.w, pc, id);
    give_stack(&mut tw, pc, 2);
    tw.step(|w| script::event_activate(w, sid, E_EXCHANGE));
    assert!(tw.sent(sid).contains(&S::npc_message(E_EXCHANGE, "refused", 131, "")));
    assert_eq!((count(&tw, STACKABLE), count(&tw, 10000001)), (2, 0));
    give_stack(&mut tw, pc, 1);
    // enough items, but the max payload of the test PC is 0: no room
    tw.step(|w| script::event_activate(w, sid, E_EXCHANGE));
    assert!(tw.sent(sid).contains(&S::npc_message(E_EXCHANGE, "refused", 131, "")));
    assert_eq!(count(&tw, STACKABLE), 3);
    let inv = &mut tw.w.pc_mut(pc).unwrap().inventory;
    inv.set_max_payload(lumeris_db::item::ContainerType::Body, 1000);
    inv.set_max_volume(lumeris_db::item::ContainerType::Body, 1000);
    tw.step(|w| script::event_activate(w, sid, E_EXCHANGE));
    assert!(tw.sent(sid).contains(&S::npc_message(E_EXCHANGE, "done", 131, "")));
    assert_eq!((count(&tw, STACKABLE), count(&tw, 10000001)), (0, 1));
}

#[test]
fn quest_detail_request() {
    let mut tw = tw();
    let (sid, _) = add_pc(&mut tw, 0, 0);
    tw.packet(sid, &hex("19 91 00 00 00 64")).unwrap();
    let p = tw.sent(sid);
    assert_eq!(op(&p[0]), 0x1992);
    tw.packet(sid, &hex("19 91 00 00 03 E7")).unwrap();
    assert!(tw.sent(sid).is_empty());
}

// ---- navi -------------------------------------------------------------------------------------------------------

#[test]
fn navi_open_select_and_script_progress() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let mut navi = Navi::default();
    let mut cat = NaviCategory::default();
    cat.events.insert(1, NaviEvent::default());
    cat.events.insert(
        2,
        NaviEvent {
            state: 2,
            display_steps: 3,
            finished_steps: 1,
            ..NaviEvent::default()
        },
    );
    navi.categories.insert(1, cat);
    navi.unique_steps.insert(
        10000450,
        StepRef {
            category: 1,
            event: 2,
            step: 2,
        },
    );
    tw.w.pc_mut(pc).unwrap().navi = navi;

    // short packet = category 1
    tw.packet(sid, &hex("1E AA")).unwrap();
    assert_eq!(
        tw.sent(sid),
        [hex(
            "1E AD 00 00 00 01 02 01 02 08 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 03 00 00 00 00 00 00 00 01 00 00 00 00"
        )]
    );
    tw.packet(sid, &hex("1E AC 00 00 00 09")).unwrap();
    assert!(tw.sent(sid).is_empty(), "unknown category sends nothing");
    tw.packet(sid, &hex("1E AE 00 98 98 42")).unwrap();
    assert_eq!(
        tw.sent(sid),
        [hex(
            "1E B0 00 98 98 42 04 00 00 00 03 00 00 00 00 00 00 00 01 00 00 00 00"
        )]
    );
    tw.packet(sid, &hex("1E AE 00 00 00 07")).unwrap();
    assert!(tw.sent(sid).is_empty());

    tw.step(|w| navi::send_navi_progress(w, sid, 7));
    assert_eq!(tw.sent(sid), [P::navi_progress_up(7, 1, 0)]);
}

// ---- missions ---------------------------------------------------------------------------------------------------

#[test]
fn mission_accept_without_tickets_changes_nothing() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.step(|w| mission::send_mission_list(w, sid, 11003464));
    tw.sent(sid);
    tw.packet(sid, &hex("1A 05 00 00 00 01")).unwrap();
    assert_eq!(tw.w.pc(pc).unwrap().mission_id(), 0);
    // the "You need N Mission Tickets" system text only
    assert_eq!(tw.sent(sid).iter().map(|p| op(p)).collect::<Vec<_>>(), [0x03E9]);
    // unknown mission
    tw.packet(sid, &hex("1A 05 00 00 00 63")).unwrap();
    assert!(tw.sent(sid).is_empty());
}

#[test]
fn mission_accept_needs_the_tickets_really_taken() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let items = &gd().items.items;
    let mut t = items.new_item(mission::MISSION_TICKET, true);
    t.stack = 6;
    tw.w.pc_mut(pc)
        .unwrap()
        .inventory
        .add_item(lumeris_db::item::ContainerType::Body, t, items)
        .unwrap();
    // security: completion refunds the cost, so a delete that removed nothing starts no mission
    tw.step(|w| mission::send_mission_list(w, sid, 11003464));
    tw.packet(sid, &hex("1A 05 00 00 00 01")).unwrap();
    let p = tw.w.pc(pc).unwrap();
    let left = p
        .inventory
        .get_item_by(mission::MISSION_TICKET, lumeris_db::item::SearchType::ItemId)
        .map_or(0, |i| i.stack);
    assert_eq!(p.mission_id() != 0, left < 6, "started iff the tickets were taken");
}

/// Security: a mission is accepted only from the giver whose list is open, Middle only after a Lower clear, and
/// the layer skill point is paid once.
#[test]
fn mission_accept_needs_giver_and_unlock() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let items = &gd().items.items;
    let mut t = items.new_item(mission::MISSION_TICKET, true);
    t.stack = 50;
    tw.w.pc_mut(pc).unwrap().inventory.add_item(lumeris_db::item::ContainerType::Body, t, items).unwrap();
    tw.packet(sid, &hex("1A 05 00 00 00 01")).unwrap();
    assert_eq!(tw.w.pc(pc).unwrap().mission_id(), 0, "no list open");
    tw.step(|w| mission::send_mission_list(w, sid, 11003468));
    tw.packet(sid, &hex("1A 05 00 00 00 01")).unwrap();
    assert_eq!(tw.w.pc(pc).unwrap().mission_id(), 0, "another giver's mission");
    tw.packet(sid, &hex("1A 05 00 00 00 07")).unwrap();
    assert_eq!(tw.w.pc(pc).unwrap().mission_id(), 0, "Middle before any Lower clear");
    for round in 0..2 {
        let p = tw.w.pc_mut(pc).unwrap();
        p.base.t_int["MissionID"] = 6;
        p.base.t_int["MissionStep"] = 4;
        let before = p.skill_point();
        tw.step(|w| mission::on_mob_killed(w, sid, 16250001, 60921000));
        let p = tw.w.pc(pc).unwrap();
        assert_eq!(p.mission_id(), 0);
        assert_eq!(p.skill_point() - before, u16::from(round == 0), "round {round}");
    }
    tw.packet(sid, &hex("1A 05 00 00 00 07")).unwrap();
    assert_eq!(tw.w.pc(pc).unwrap().mission_id(), 7);
}

/// Security: the giver's list is used up by an accept and closed by a map change.
#[test]
fn mission_giver_list_expires() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let items = &gd().items.items;
    let mut t = items.new_item(mission::MISSION_TICKET, true);
    t.stack = 50;
    tw.w.pc_mut(pc).unwrap().inventory.add_item(lumeris_db::item::ContainerType::Body, t, items).unwrap();
    tw.step(|w| mission::send_mission_list(w, sid, 11003464));
    tw.step(|w| lumeris_map_core::quest::on_map_loaded(w, sid)).unwrap();
    tw.packet(sid, &hex("1A 05 00 00 00 01")).unwrap();
    assert_eq!(tw.w.pc(pc).unwrap().mission_id(), 0, "closed by the map change");
    tw.step(|w| mission::send_mission_list(w, sid, 11003464));
    tw.packet(sid, &hex("1A 05 00 00 00 01")).unwrap();
    assert_eq!(tw.w.pc(pc).unwrap().mission_id(), 1);
    assert_eq!(tw.w.session(sid).unwrap().quest.mission_giver, None, "used up");
}

/// Security: the Boss step counts a kill only in the mission's arena; each creator keeps one arena.
#[test]
fn mission_boss_only_in_arena_and_one_arena() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    let p = tw.w.pc_mut(pc).unwrap();
    p.base.t_int["MissionID"] = 6;
    p.base.t_int["MissionStep"] = 4;
    tw.step(|w| mission::on_mob_killed(w, sid, 16250001, FIXTURE_MAP));
    assert_eq!(tw.w.pc(pc).unwrap().mission_id(), 6, "a field kill does not count");
    let mut info = tw.w.maps[&FIXTURE_MAP].info.clone();
    info.id = 60921000;
    lumeris_map_core::world::instance::add_map(&mut tw.w, lumeris_map_core::world::map::Map::new(Box::leak(Box::new(info))));
    let arenas = |tw: &TestWorld| tw.w.maps.values().filter(|m| m.inst.is_some() && m.ori_id == 60921000).count();
    for _ in 0..3 {
        let p = tw.w.pc_mut(pc).unwrap();
        p.base.t_int["MissionStep"] = 3;
        tw.step(|w| mission::on_talk_npc(w, sid, 11003479));
        assert_eq!(tw.w.pc(pc).unwrap().mission_step(), 4);
        // back out of the arena, as a relog or a walk out would
        tw.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, pc, FIXTURE_MAP, 0, 0, false));
    }
    assert_eq!(arenas(&tw), 1);
}

#[test]
fn mission_talk_vector_14() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    {
        let p = tw.w.pc_mut(pc).unwrap();
        p.base.t_int["MissionID"] = 1;
        p.base.t_int["MissionStep"] = 1;
    }
    tw.step(|w| mission::on_talk_npc(w, sid, 11003487));
    assert_eq!(tw.w.pc(pc).unwrap().base.t_int["MissionTalkMask"], 0b010);
    assert_eq!(tw.sent(sid), [P::mission_progress(1, 1, &[1, 3])]);
    // an NPC of another step is ignored
    tw.step(|w| mission::on_talk_npc(w, sid, 11003474));
    assert!(tw.sent(sid).is_empty());
    tw.step(|w| mission::on_talk_npc(w, sid, 11003486));
    tw.step(|w| mission::on_talk_npc(w, sid, 11003488));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!((p.mission_step(), p.base.t_int["MissionTalkMask"]), (2, 0));
    assert_eq!(
        tw.sent(sid),
        [
            P::mission_progress(1, 1, &[2, 3]),
            P::mission_info(1, 2, &[0, 0, 0], 5)
        ]
    );
    // the second mission step is a hunt on map 20216007: a kill elsewhere does not count
    tw.step(|w| mission::on_mob_killed(w, sid, 14160502, FIXTURE_MAP));
    assert!(tw.sent(sid).is_empty());
    tw.step(|w| mission::on_mob_killed(w, sid, 14160502, 20216007));
    assert_eq!(tw.sent(sid), [P::mission_progress(1, 2, &[1, 0, 0])]);
}

// ---- virtual shops ----------------------------------------------------------------------------------------------

#[test]
fn vshop_buy_plan_skips_unknown_ids_and_refuses_overflow() {
    data();
    let shop = &gd().econ.eco_shop;
    // security: id 999 is in no category: neither charged nor given; count 0 and counts above u16 are skipped
    let plan = npc::buy_plan(
        shop,
        &[(999, 5), (10000000, 2), (10000000, 0), (10000000, 70000)],
    )
    .unwrap();
    assert_eq!(plan.total, 60);
    assert_eq!(
        plan.items
            .iter()
            .map(|i| (i.id, i.stack))
            .collect::<Vec<_>>(),
        [(10000000, 2)]
    );
    assert!(
        npc::buy_plan(shop, &[(10000001, 2)]).is_none(),
        "u32 overflow is refused"
    );
    assert!(
        npc::buy_plan(&VShopDb::default(), &[(10000000, 1)])
            .unwrap()
            .items
            .is_empty()
    );
    // in the shop but unknown to the item table: skipped, and nothing is charged for it
    let mut other = VShopDb::default();
    let mut cat = VShopCategory {
        id: 0,
        name: "X".into(),
        items: Default::default(),
    };
    cat.items.insert(
        42,
        ShopItem {
            item_id: 42,
            points: 1,
            rental_minutes: 0,
            comment: None,
        },
        Dup::FirstWins,
    );
    other.categories.insert(0, cat, Dup::FirstWins);
    assert_eq!(npc::buy_plan(&other, &[(42, 1)]).unwrap().total, 0);
}

#[test]
fn vshop_pay_is_all_or_nothing() {
    let mut tw = tw();
    let (_, pc) = add_pc(&mut tw, 0, 0);
    let plan = npc::buy_plan(&gd().econ.eco_shop, &[(10000000, 2)]).unwrap();
    tw.w.pc_mut(pc).unwrap().vshop_points = 59;
    assert!(!npc::pay_and_give(
        &mut tw.w,
        pc,
        npc::Wallet::VShop,
        plan.clone()
    ));
    assert_eq!(tw.w.pc(pc).unwrap().vshop_points, 59);
    tw.w.pc_mut(pc).unwrap().vshop_points = 60;
    assert!(npc::pay_and_give(&mut tw.w, pc, npc::Wallet::VShop, plan));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!((p.vshop_points, p.used_vshop_points), (0, 60));
}

#[test]
fn nc_shop_close_and_category_request() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().using_shop_type = PlayerUsingShopType::GShop;
    tw.packet(sid, &hex("06 2D")).unwrap();
    assert_eq!(
        tw.w.pc(pc).unwrap().using_shop_type,
        PlayerUsingShopType::None
    );
    assert!(tw.w.session(sid).unwrap().quest.vshop_closed());
    // NC key Page + 1: page 0 → NC category 1 (none in this data)
    tw.packet(sid, &hex("06 2E 00 00 00 00")).unwrap();
    assert!(tw.sent(sid).is_empty());
    // closed VShop: no category page
    tw.step(|w| npc::v_shop_category_request(w, sid, &hex("06 4A 00 00 00 00")))
        .unwrap();
    assert!(tw.sent(sid).is_empty());
    tw.w.session_mut(sid).unwrap().quest.vshop_closed = Some(false);
    tw.step(|w| npc::v_shop_category_request(w, sid, &hex("06 4A 00 00 00 00")))
        .unwrap();
    assert_eq!(
        tw.sent(sid),
        [
            P::shop_info_header(false, 0),
            P::shop_info(false, 30, 10000000, None),
            P::shop_info(false, u32::MAX, 10000001, None),
            P::shop_info_footer(false)
        ]
    );
}

/// The client's own shop and mall buttons type `/ncshop` and `/vcashshop` as public chat (0x03E8).
#[test]
fn shop_buttons_open_the_shops_from_chat() {
    use lumeris_map_core::extras::gm::process_command;
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().vshop_points = 70;
    tw.w.session_mut(sid).unwrap().quest.vshop_closed = Some(true);
    // the NC shop never opens the mall gate
    assert!(tw.step(|w| process_command(w, sid, "/ncshop")));
    assert!(tw.w.session(sid).unwrap().quest.vshop_closed());
    tw.sent(sid);
    tw.w.pc_mut(pc).unwrap().using_shop_type = PlayerUsingShopType::None;
    assert!(tw.step(|w| process_command(w, sid, "/VCashShop")));
    let names = |db: &VShopDb| db.categories.iter().map(|c| c.name.clone()).collect::<Vec<_>>();
    let eco = names(&gd().econ.eco_shop);
    let eco: Vec<&str> = eco.iter().map(String::as_str).collect();
    assert_eq!(tw.sent(sid), [P::vshop_category(70, &eco)]);
    assert!(!tw.w.session(sid).unwrap().quest.vshop_closed());

    let nc = names(&gd().econ.nc_shop);
    let nc: Vec<&str> = nc.iter().map(String::as_str).collect();
    let want = P::ncshop_category(0, 1, &nc);
    assert!(tw.step(|w| process_command(w, sid, "/ncshop")));
    assert_eq!(tw.sent(sid), want.iter().cloned().collect::<Vec<_>>());
    let open = if want.is_ok() { PlayerUsingShopType::NcShop } else { PlayerUsingShopType::None };
    assert_eq!(tw.w.pc(pc).unwrap().using_shop_type, open);

    // anything else is still chat
    assert!(!tw.step(|w| process_command(w, sid, "/ncshopx")));
    assert!(!tw.step(|w| process_command(w, sid, "hello /ncshop")));
}

// ---- NPC states, seasonal removal --------------------------------------------------------------------------------

/// Only NPCs with a state are sent, in table order: a "hidden" entry would hide an NPC the client shows by default.
#[test]
fn npc_states_of_the_map_in_table_order() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.step(|w| Q::send_npc_states(w, sid));
    assert!(tw.sent(sid).is_empty());
    tw.w.pc_mut(pc).unwrap().npc_states.insert(NPC_B, true);
    tw.w.pc_mut(pc).unwrap().npc_states.insert(NPC_A, false);
    tw.step(|w| Q::send_npc_states(w, sid));
    assert_eq!(
        tw.sent(sid),
        [P::npc_states(&[(NPC_A, false), (NPC_B, true)])]
    );
}

#[test]
fn script_npc_visibility_overrides_the_pc_states() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().npc_states.insert(NPC_B, true);
    // the script shows NPC_A and hides NPC_B whatever the PC's own states say
    tw.w.script.npc_visibility = |_, id| match id {
        NPC_A => Some(true),
        NPC_B => Some(false),
        _ => None,
    };
    tw.step(|w| Q::send_npc_states(w, sid));
    assert_eq!(tw.sent(sid), [P::npc_states(&[(NPC_A, true), (NPC_B, false)])]);
}

#[test]
fn seasonal_removal_keeps_npc_table_order() {
    let mut db = NpcDb::default();
    for id in [5, 1, 4, 2, 3] {
        db.0.insert(
            id,
            Npc {
                id,
                ..Npc::default()
            },
            Dup::FirstWins,
        );
    }
    let c = seasonal::parse(r#"{"events": {"off": {"enabled": false, "npcIds": [4, 1, 99]}}}"#);
    assert_eq!(c.apply_to_npcs(&mut db), 2);
    assert_eq!(db.0.iter().map(|n| n.id).collect::<Vec<_>>(), [5, 2, 3]);
}

#[test]
fn monster_guide_and_mob_search() {
    let mut tw = tw();
    let (sid, _) = add_pc(&mut tw, 0, 0);
    spawn_mob(&mut tw, 100);
    spawn_mob(&mut tw, 7);
    spawn_mob(&mut tw, 100);
    // security: no answer before the script opens the window
    tw.packet(sid, &hex("06 99")).unwrap();
    assert!(tw.sent(sid).is_empty());
    tw.step(|w| lumeris_map_core::quest::mob_search::open_mob_search(w, sid));
    assert_eq!(tw.sent(sid), [P::mobsearch_list(&[100, 7])]);
    tw.packet(sid, &hex("06 97 00 00 00 64")).unwrap();
    let p = tw.sent(sid);
    assert_eq!(&p[0][..3], &[0x06, 0x98, 2]);
    tw.packet(sid, &hex("06 99")).unwrap();
    assert_eq!(tw.sent(sid), [hex("06 9A 00 00")]);
}

#[test]
fn nc_shop_closes_on_map_change() {
    let mut tw = tw();
    let (sid, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().using_shop_type = PlayerUsingShopType::GShop;
    tw.step(|w| lumeris_map_core::quest::on_map_loaded(w, sid)).unwrap();
    assert_eq!(tw.w.pc(pc).unwrap().using_shop_type, PlayerUsingShopType::None);
}

/// A second combo hit on a corpse gives no second kill credit: credit needs a target without the `Dead` buff.
#[test]
fn hit_on_corpse_gives_no_kill_credit() {
    let mut tw = tw();
    let (_, pc) = add_pc(&mut tw, 0, 0);
    tw.w.pc_mut(pc).unwrap().quest = Some(Quest {
        id: HUNT,
        status: QUEST_STATUS_OPEN,
        end_time: dt(23),
        current_count: [0; 3],
    });
    let mob = spawn_mob(&mut tw, 100);
    let a = tw.w.actor_mut(mob).unwrap();
    a.hp = 0;
    a.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
    // a plain mob: the default type is a boss, credited only through its damage table
    let plain = lumeris_db::mob::MobType::parse("ANIMAL").unwrap();
    if let Some(m) = tw.w.actor_mut(mob).unwrap().as_mob_mut() {
        let mut d = (**m.base_data.as_ref().unwrap()).clone();
        d.mob_type = plain;
        m.base_data = Some(Arc::new(d));
    }
    tw.step(|w| lumeris_map_core::combat::damage::apply_damage_2(w, pc, mob, 10, false, None));
    assert_eq!(tw.w.pc(pc).unwrap().quest.as_ref().unwrap().current_count, [0; 3]);
}
