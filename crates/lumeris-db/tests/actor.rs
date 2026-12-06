//! Actor test vectors: job helpers, currency setters, vars, stamp and defaults, plus the actor shape checks.
//! Building mobs and pets from data, and fictitious actors, are tested in `mob_skill.rs`, `partner_iris.rs` and
//! `pc_roundtrip.rs`.

use std::sync::mpsc;

use lumeris_db::actor::element::pick_element;
use lumeris_db::actor::job::{is_rebirth, job_2t, job_2x, job_3, job_basic, job_type};
use lumeris_db::actor::stamp::stamp_slot;
use lumeris_db::actor::*;
use lumeris_db::bitmask::BitMask;
use lumeris_db::global::{DemForm, Element, ElementArray, JobType, MotionType, PcGender, PcJob, PcRace, Race};
use lumeris_db::ids::{ActorId, ActorKey, CharId};
use lumeris_db::item::{Item, ItemDb};

fn key(id: u32) -> ActorKey {
    ActorKey { id: ActorId(id), generation: 1 }
}

/// Registers a sink on the actor and returns the receiving end.
fn attach(c: &mut ActorCommon) -> mpsc::Receiver<ActorUpdate> {
    let (tx, rx) = mpsc::channel();
    c.e = Some(EventSink::new(tx, key(7)));
    rx
}

fn drain(rx: &mpsc::Receiver<ActorUpdate>) -> Vec<(UpdateEvent, i32)> {
    rx.try_iter().map(|u| (u.event, u.para)).collect()
}

/// Job id helpers: base, 2-x, 2-t and third job, job type and rebirth flag.
#[test]
fn job_helpers() {
    use JobType::*;
    #[rustfmt::skip]
    let rows: [(u16, u16, u16, u16, u16, JobType, bool); 10] = [
        (0, 0, 0, 0, 120, Novice, false),
        (1, 1, 3, 5, 7, Fighter, false),
        (7, 1, 3, 5, 7, Fighter, true),
        (13, 11, 13, 15, 17, Fighter, false),
        (47, 41, 43, 45, 47, SpellUser, true),
        (71, 71, 73, 75, 77, SpellUser, false),
        (117, 111, 113, 115, 117, BackPacker, true),
        (120, 0, 0, 0, 120, Novice, true),
        (1041, 0, 0, 0, 120, Novice, false),
        (2, 0, 0, 0, 120, Novice, false),
    ];
    for (j, b, x, t, three, ty, rb) in rows {
        let j = PcJob(j);
        assert_eq!(
            (job_basic(j).0, job_2x(j).0, job_2t(j).0, job_3(j).0, job_type(j), is_rebirth(j)),
            (b, x, t, three, ty, rb),
            "job {}",
            j.0
        );
    }
    // the login copy agrees on every byte
    for b in 0..=u8::MAX {
        assert_eq!(is_rebirth(PcJob(u16::from(b))), lumeris_db::pg::is_rebirth(b), "{b}");
    }
}

/// `current_job_level` per job tier and with a dual job.
#[test]
fn current_job_level() {
    let mut pc = ActorPc::new();
    pc.set_job_level1(10);
    pc.set_job_level2x(20);
    pc.set_job_level2t(30);
    pc.set_job_level3(40);
    for (job, lv) in [(1, 10), (3, 20), (5, 30), (7, 40), (0, 10), (120, 40), (1041, 10)] {
        pc.job = PcJob(job);
        assert_eq!(pc.current_job_level(), lv, "job {job}");
    }
    pc.dual_job_id = 3;
    // a dual job id without an entry in the list falls back to the job chain
    assert_eq!(pc.current_job_level(), 10);
    pc.player_dual_job_list.insert(3, PlayerDualJobInfo { dual_job_id: 3, dual_job_level: 12, dual_job_exp: 0 });
    for job in [0, 7, 120] {
        pc.job = PcJob(job);
        assert_eq!(pc.current_job_level(), 12);
    }
}

/// Gold, CP, e-coin, NC point, WRP and fame: caps, wrapping and the events each set posts.
#[test]
fn currency_setters() {
    let mut pc = ActorPc::new();
    let rx = attach(&mut pc.base);

    pc.set_gold(1_000_000_000_000);
    assert_eq!(pc.gold(), 999_999_999_999);
    pc.set_gold(50);
    pc.set_gold(-5);
    assert_eq!(pc.gold(), 0);
    assert_eq!(drain(&rx), [(UpdateEvent::Gold, 0); 3]);

    pc.set_cp(100);
    drain(&rx);
    pc.set_cp(50);
    assert_eq!(pc.cp(), 50);
    pc.set_cp(0);
    pc.set_cp(100_000_000);
    assert_eq!(pc.cp(), 99_999_999);
    assert_eq!(drain(&rx), [(UpdateEvent::Cp, -50), (UpdateEvent::Cp, -50), (UpdateEvent::Cp, 99_999_999)]);

    pc.set_ecoin(10);
    drain(&rx);
    pc.set_ecoin(7);
    assert_eq!((pc.ecoin(), drain(&rx)), (7, vec![(UpdateEvent::ECoin, -3)]));

    pc.set_ncpoint(123_456_789);
    assert_eq!((pc.ncpoint(), drain(&rx)), (99_999_999, vec![(UpdateEvent::NcPoint, 99_999_999)]));

    pc.set_wrp(5);
    drain(&rx);
    pc.set_wrp(-5);
    assert_eq!((pc.wrp(), drain(&rx)), (-5, vec![(UpdateEvent::Wrp, -10)]));
    pc.set_wrp(i32::MIN);
    pc.set_wrp(i32::MAX);
    assert_eq!(drain(&rx).last(), Some(&(UpdateEvent::Wrp, -1)), "int overflow wraps");

    pc.set_fame(2_147_483_647);
    assert_eq!(pc.fame(), 2_147_483_647);
    pc.set_fame(9);
    pc.set_fame(2_147_483_648);
    assert_eq!(pc.fame(), 0);
    assert!(drain(&rx).is_empty(), "fame has no event");

    // the gold setter writes no "<name>角色收入/支出" (income/expense) char vars
    assert!(pc.c_int.0.is_empty());
}

#[test]
fn hooked_setters_post_events_only_when_registered() {
    let mut pc = ActorPc::new();
    pc.set_level(5);
    pc.set_speed(100);
    assert_eq!((pc.level(), pc.speed()), (5, 100));

    let rx = attach(&mut pc.base);
    pc.set_hair_style(3);
    pc.set_face(131);
    pc.set_level(6);
    pc.set_job_level3(1);
    pc.set_skill_point3(2);
    pc.set_stats_point(4);
    pc.set_mode(PlayerMode::Wrp);
    pc.set_speed(410);
    pc.job = PcJob::KNIGHT; // plain field, no event
    use UpdateEvent::*;
    assert_eq!(
        drain(&rx),
        [(CharInfo, 0), (CharInfo, 0), (Level, 0), (Level, 0), (StatPoint, 0), (StatPoint, 0), (Mode, 0), (Speed, 0)]
    );
    let (tx, rx2) = mpsc::channel();
    pc.e = Some(EventSink::new(tx, key(9)));
    pc.set_wing_color(1);
    let u = rx2.try_recv().unwrap();
    assert_eq!((u.actor, u.event, u.para), (key(9), CharInfo, 0));

    let mut partner = ActorPartner::default();
    let rx = attach(&mut partner.base);
    partner.set_level(3);
    assert_eq!((partner.level(), drain(&rx)), (3, vec![(Level, 0)]));

    let mut ev = ActorEvent::new(CharId(1));
    let rx = attach(&mut ev.base);
    ev.set_title("tent".into());
    assert_eq!((ev.title(), drain(&rx)), ("tent", vec![(EventTitle, 0)]));
}

/// Var holders: reads of a missing key, insertion and removal.
#[test]
fn var_holders() {
    let mut h = VarHolder::<i32>::default();
    assert_eq!(h["q"], 0);
    assert_eq!(h.0.len(), 0);
    h["q"] += 0;
    assert_eq!(h.0.len(), 1);
    assert!(h.remove("q"));
    assert!(!h.remove("q"));

    let s = VarHolder::<String>::default();
    assert_eq!(s["missing"], "");

    let mut m = MaskVars::default();
    assert_eq!(m.get_mut("m").value, 0);
    assert_eq!(m.0.len(), 1);
    m.get_mut("m").set_value(0x4, true);
    assert_eq!(m.get_mut("m").value, 4);
    assert!(!m.test("n", 0x4));
    assert_eq!(m.get("n"), BitMask::default());
    assert_eq!(m.0.len(), 1, "reads never insert (persistence P17 fix)");
    m.set_value("k", 0x3, true);
    m.set_value("k", 0x1, false);
    assert_eq!(m.get("k").value, 0x2);

    #[derive(Clone, Copy)]
    struct Flag;
    impl MaskFlags for Flag {
        const KEY: &'static str = "Quest_A";
        fn bits(self) -> i32 {
            0x10
        }
    }
    m.set_flag(Flag, true);
    assert!(m.test_flag(Flag));
    assert_eq!(m.get("Quest_A").value, 0x10);

    let mut a = VarHolderA::<String, VarHolderA<i32, i32>>::default();
    assert!(a.peek(&"x".to_owned()).is_none());
    *a.get_mut("x".to_owned()).get_mut(5) += 2;
    assert_eq!(a.peek(&"x".to_owned()).and_then(|i| i.peek(&5)), Some(&2));

    let mut pc = ActorPc::new();
    pc.c_int["WaitType"] = 0x1FF;
    assert_eq!(pc.wait_type(), 0xFF);
    pc.set_wait_type(3);
    assert_eq!(pc.c_int["WaitType"], 3);
    pc.a_int["RemainingQuestPoints"] = 70000;
    assert_eq!(pc.quest_remaining(), 4464);
    pc.set_quest_remaining(5);
    assert_eq!(pc.a_int["RemainingQuestPoints"], 5);
    assert!(!pc.def_war_show());
    pc.set_def_war_show(true);
    assert_eq!(pc.t_int["DefWarShow"], 1);
    pc.t_int["MissionID"] = -1;
    pc.t_int["MissionStep"] = 4;
    assert_eq!((pc.mission_id(), pc.mission_step()), (u32::MAX, 4));
    assert_eq!(pc.t_time["never"], lumeris_db::global::DATETIME_MIN);
}

/// Element pick (the Coccor row is in tests/mob_skill.rs `actor_mob_from_data`)
#[test]
fn element_pick() {
    let z = ElementArray::<i32>::default();
    assert_eq!(pick_element(&ElementArray([0, 10, 0, 0, 0, 0, 0]), &z, &z, &z), Element::Fire);
    assert_eq!(pick_element(&z, &z, &z, &z), Element::Neutral);
    assert_eq!(pick_element(&ElementArray([0, 5, 5, 0, 0, 0, 0]), &z, &z, &z), Element::Fire);
    assert_eq!(pick_element(&ElementArray([-1, -2, 0, 0, 0, 0, 0]), &z, &z, &z), Element::Neutral);
    let w = ElementArray([0, 0, 0, 0, 0, 0, 3]);
    assert_eq!(pick_element(&ElementArray([0, 1, 0, 0, 0, 0, 0]), &z, &w, &z), Element::Dark);
}

/// Stamp vectors
#[test]
fn stamp() {
    assert_eq!(StampGenre::SouthDungeon.page(), 0);
    assert_eq!(StampGenre::Special2.page(), 1);
    assert_eq!(StampGenre::from_u8(21), Some(StampGenre::DominianField));
    assert_eq!(StampGenre::from_u8(22), None);
    let mut s = Stamp::default();
    s[StampGenre::Field] = BitMask::new(0x3FF);
    assert!(s[StampGenre::Field].test(stamp_slot::TEN));
    s[StampGenre::Special] = BitMask::new(0xFF);
    s[StampGenre::Field] = BitMask::new(0xFF);
    assert!(s.is_complete(StampGenre::Special));
    assert!(!s.is_complete(StampGenre::Field));
    s[StampGenre::Cave].set_value(stamp_slot::ONE, true);
    assert_eq!(s[StampGenre::Cave].value, 1);

    // `BitMask::set_value` with multi-bit masks
    for (start, on, end) in [(0x1, false, 0x2), (0x1, true, 0x1), (0x0, true, 0x3)] {
        let mut b = BitMask::new(start);
        b.set_value(0x3, on);
        assert_eq!(b.value, end, "{start:#x} {on}");
    }
}

/// Defaults after construction
#[test]
fn defaults() {
    let pc = ActorPc::new();
    let a = Actor::Pc(Box::new(pc.clone()));
    assert_eq!(a.actor_type(), lumeris_db::global::ActorType::Pc);
    assert_eq!((pc.speed(), pc.sight_range, pc.job, pc.job_joint, pc.level()), (410, 8000, PcJob(0), PcJob(1043), 0));
    assert_eq!((pc.active_garden_no, pc.pupilin_limit, pc.mode()), (1, 1, PlayerMode::Normal));
    assert_eq!((pc.race, pc.gender, pc.form, pc.base.race), (PcRace::Emil, PcGender::Male, DemForm::Normal, Race::NONE));
    assert!(
        [
            pc.can_trade,
            pc.can_party,
            pc.can_possession,
            pc.can_ring,
            pc.show_revive,
            pc.can_work,
            pc.can_mentor,
            pc.show_equipment,
            pc.can_change_partner_display,
            pc.can_friend,
        ]
        .iter()
        .all(|&b| b)
    );
    let ap = &pc.appearance;
    assert_eq!((ap.race, ap.gender, ap.form), (PcRace::None, PcGender::None, DemForm::None));
    assert_eq!((ap.tail_style, ap.wing_style, ap.wing_color, ap.hair_style, ap.wig, ap.face), (0xFF, 0xFF, 0xFF, 0, 0, 0));
    assert!(ap.equips.is_empty() && ap.marionette_pict_id == 0);
    assert_eq!(pc.stamp, Stamp::default());
    assert!(pc.equips.is_none() && pc.e.is_none());
    assert_eq!(pc.motion, MotionType::NONE);

    let g = ActorGolem::default();
    assert_eq!((g.speed(), g.sight_range, g.golem_type, g.golem_type as u8), (410, 1500, GolemType::None, 0xFF));

    let item = Item { id: 10_000_000, ..Item::default() };
    let it = ActorItem::new(item, &ItemDb::default());
    assert_eq!((it.looted_by, it.name.as_str()), (0xFFFF_FFFF, ""));
    assert_eq!(Actor::Item(Box::new(it)).level(), 0);

    // name from the real item table (item.csv: 10136900,0,10136900,Pururu,…)
    let db = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../run/DB");
    if db.exists() {
        let items = ItemDb::load(&db, encoding_rs::UTF_8).unwrap();
        let it = ActorItem::new(Item { id: 10_136_900, ..Item::default() }, &items);
        assert_eq!(it.name, "Pururu");
    } else {
        eprintln!("run/DB missing: real-data ActorItem name skipped");
    }

    let f = ActorFurniture::default();
    assert_eq!(f.motion, 111);

    let p = ActorPartner::default();
    assert_eq!((p.ai_slot_count, p.ai_slot_count_2, p.mood), (5, 5, 100));
}

#[test]
fn actor_shape() {
    assert_eq!(size_of::<Actor>(), 2 * size_of::<usize>());

    let mut mob = ActorMob { level: 8, ..ActorMob::default() };
    mob.hp = 50;
    let mut shadow = ActorShadow::default();
    shadow.base.owner_pc = Some(key(1));
    shadow.level = 3; // ActorShadow → ActorPet → ActorMob
    shadow.hp = 1; // … → ActorCommon
    let golem = ActorGolem::default();
    let skill = ActorSkill::new(Default::default(), key(2));
    let pet = ActorPet { ride: true, ..ActorPet::default() };

    use lumeris_db::global::ActorType as T;
    let mut actors = vec![
        Actor::Mob(Box::new(mob)),
        Actor::Pet(Box::new(pet)),
        Actor::Shadow(Box::new(shadow)),
        Actor::Skill(Box::new(skill)),
        Actor::Golem(Box::new(golem)),
    ];
    assert!(actors.iter().all(|a| a.as_mob().is_some() && a.as_partner().is_none()));
    assert_eq!(actors.iter().map(Actor::level).collect::<Vec<_>>(), [8, 0, 3, 0, 0]);
    assert_eq!(actors.iter().map(Actor::actor_type).collect::<Vec<_>>(), [T::Mob, T::Pet, T::Shadow, T::Skill, T::Golem]);
    for a in &mut actors {
        if let Some(m) = a.as_mob_mut() {
            m.another = true;
        }
        a.x = 12; // Actor derefs to ActorCommon
    }
    assert_eq!(
        actors.iter().map(Actor::actor_type).collect::<Vec<_>>(),
        [T::AnotherMob, T::Pet, T::AnotherMob, T::Skill, T::Golem]
    );
    assert!(actors.iter().all(|a| a.x == 12));
    assert_eq!(actors[0].hp, 50);

    let mut partner = ActorPartner::default();
    partner.set_level(9);
    let unit = ActorPartnerUnit { base: partner.clone(), ..Default::default() };
    let others = [
        Actor::Pc(Box::new(ActorPc::new())),
        Actor::Partner(Box::new(partner)),
        Actor::PartnerUnit(Box::new(unit)),
        Actor::Item(Box::new(ActorItem::new(Item::default(), &ItemDb::default()))),
        Actor::Event(Box::new(ActorEvent::new(CharId(3)))),
        Actor::Furniture(Box::default()),
        Actor::Furniture(Box::new(ActorFurniture { unit: true, ..ActorFurniture::default() })),
    ];
    assert!(others.iter().all(|a| a.as_mob().is_none()));
    assert_eq!(others.iter().filter(|a| a.as_partner().is_some()).count(), 2);
    assert_eq!(
        others.iter().map(Actor::actor_type).collect::<Vec<_>>(),
        [T::Pc, T::Partner, T::Partner, T::Item, T::Event, T::Furniture, T::FurnitureUnit]
    );
    assert_eq!(others.iter().map(Actor::level).collect::<Vec<_>>(), [0, 9, 9, 0, 0, 0, 0]);
}

#[test]
fn pc_gardens() {
    use lumeris_db::econ::garden::FGarden;
    let mut pc = ActorPc::new();
    assert_eq!(pc.garden_count(), 0);
    pc.fgarden2 = Some(FGarden::default());
    assert_eq!(pc.garden_count(), 1);
    pc.switch_garden(1); // already active
    pc.switch_garden(3); // out of range
    assert!(pc.fgarden.is_none() && pc.active_garden_no == 1);
    pc.switch_garden(2);
    assert!(pc.fgarden.is_some() && pc.fgarden2.is_none() && pc.active_garden_no == 2);
}
