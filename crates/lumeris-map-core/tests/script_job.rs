//! Script job, skill, hair, map flag and max boost commands on a running server with the real game data and
//! PostgreSQL. Each test prints "skipped" without `LUMERIS_TEST_PG` or the game data.

mod common;

use std::sync::Mutex;

use common::*;
use futures::future::BoxFuture;
use lumeris_db::data::gd;
use lumeris_db::global::{PcGender, PcJob};
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::item::blob;
use lumeris_db::map::MapFlags;
use lumeris_db::model::NewChar;
use lumeris_db::pg::{md5_hex, password_challenge};
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::world::World;

const E_BLADE: u32 = 21_900_001;
const E_FENCER: u32 = 21_900_002;
const E_SWORD: u32 = 21_900_003;
const E_LEARN: u32 = 21_900_004;
const E_LEARN_ANY: u32 = 21_900_005;
const E_HAIR: u32 = 21_900_006;
const E_FLAG: u32 = 21_900_007;
const E_BOOST: u32 = 21_900_008;
const HAIR_TICKET: u32 = 10075265;

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
static FLAGS: Mutex<Option<[bool; 4]>> = Mutex::new(None);

fn log(s: String) {
    LOG.lock().unwrap().push(s);
}

fn job(ctx: &mut ScriptCtx, j: PcJob) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.change_player_job(j).await })
}

fn s_blade(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    job(ctx, PcJob::BLADEMASTER)
}

fn s_fencer(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    job(ctx, PcJob::FENCER)
}

fn s_sword(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    job(ctx, PcJob::SWORDMAN)
}

fn s_learn(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.learn_skill(100, false)?;
        // not in the swordman list
        ctx.learn_skill(3001, false)
    })
}

fn s_learn_any(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.learn_skill(3001, true) })
}

fn s_hair(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        log(format!("{:?}", ctx.get_hair_list()?));
        for h in ctx.get_hair_styles(HAIR_TICKET)? {
            log(format!("{} {} {}", h.name, h.hair_style, h.wig));
        }
        log(format!("{}", ctx.get_hair_styles(10020750)?.len()));
        Ok(())
    })
}

fn s_flag(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let a = ctx.check_pc_map_flag(MapFlags::HEALING)?;
        let b = ctx.check_map_flag(FIXTURE_MAP, MapFlags::FGARDEN)?;
        let c = ctx.check_map_flag(FIXTURE_MAP, MapFlags::DOMINION)?;
        // a map with flags that this server does not host
        let d = ctx.check_map_flag(10001000, MapFlags::FGARDEN)?;
        *FLAGS.lock().unwrap() = Some([a, b, c, d]);
        Ok(())
    })
}

fn s_boost(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.give_max_hp_boost(16000601, 60) })
}

static EVENTS: [EventDef; 8] = [
    event_def(E_BLADE, "Script.Blade", EventKind::Npc, s_blade),
    event_def(E_FENCER, "Script.Fencer", EventKind::Npc, s_fencer),
    event_def(E_SWORD, "Script.Sword", EventKind::Npc, s_sword),
    event_def(E_LEARN, "Script.Learn", EventKind::Npc, s_learn),
    event_def(E_LEARN_ANY, "Script.LearnAny", EventKind::Npc, s_learn_any),
    event_def(E_HAIR, "Script.Hair", EventKind::Npc, s_hair),
    event_def(E_FLAG, "Script.Flag", EventKind::Npc, s_flag),
    event_def(E_BOOST, "Script.Boost", EventKind::Npc, s_boost),
];

async fn server() -> Option<TestServer> {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return None;
    }
    TestServer::start_with(|w| w.script.registry = Registry::build(&[&EVENTS])).await
}

/// Logs `user` in with a new character on `FIXTURE_MAP` and enters the map.
async fn enter(s: &TestServer, user: &str) -> (TestClient, CharId) {
    let db = &s.pg.db;
    let acc = db.create_account(user, "pass").await.unwrap();
    let nc = NewChar { account_id: acc, name: user.into(), map_id: FIXTURE_MAP, x: 128, y: 128, ..Default::default() };
    let char_id = CharId(db.create_char(&nc, &blob::encode_inventory(&[]), &blob::encode_new_warehouse()).await.unwrap());
    let mut c = s.client().await;
    c.send(&hex("00 0A 00 00 11 22 33 44 55 66")).await;
    c.expect(0x000B).await;
    let allowed = c.expect(0x000F).await;
    let front = u32::from_be_bytes(allowed[2..6].try_into().unwrap());
    let back = u32::from_be_bytes(allowed[6..10].try_into().unwrap());
    let hash = password_challenge(&md5_hex("pass"), front, back);
    let mut d = vec![0x00, 0x10, user.len() as u8 + 1];
    d.extend_from_slice(user.as_bytes());
    d.push(0);
    d.push(hash.len() as u8 + 1);
    d.extend_from_slice(hash.as_bytes());
    d.extend_from_slice(&[0, 0, 0x00, 0x11]);
    d.extend_from_slice(&user.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))).to_be_bytes());
    c.send(&d).await;
    c.expect(0x0011).await;
    c.send(&hex("01 FD 00 00 00 00 00")).await;
    c.drain_for(300).await;
    c.send(&hex("11 FE")).await;
    c.drain_for(300).await;
    (c, char_id)
}

fn key(s: &TestServer, char_id: CharId) -> ActorKey {
    s.step(|w| w.pc_by_char[&char_id])
}

/// Runs event `id` for the PC and returns what its client received.
async fn run(s: &TestServer, c: &mut TestClient, k: ActorKey, id: u32) -> Vec<Vec<u8>> {
    s.step(|w| {
        let sid = w.session_of(k).unwrap();
        script::event_activate(w, sid, id);
    });
    let got = c.drain_for(500).await;
    s.step(|w| assert!(!script::script_busy(w, w.session_of(k).unwrap()), "event {id} still running"));
    got
}

fn skills(w: &World, k: ActorKey) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let pc = w.pc(k).unwrap();
    let ids = |m: &lumeris_db::actor::SlotDict<u32, lumeris_db::skill::Skill>| m.keys().copied().collect();
    (ids(&pc.skills), ids(&pc.skills2), ids(&pc.skills_reserve))
}

/// The skill row of the old basic job is saved and the new basic job's row loaded: a change inside the swordman tree
/// keeps the swordman skills and points, a change to another tree starts empty, and the way back restores them.
#[tokio::test]
async fn change_player_job_saves_and_loads_the_skill_rows() {
    let Some(s) = server().await else { return };
    let (mut c, char_id) = enter(&s, "jobber").await;
    let k = key(&s, char_id);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = PcJob::SWORDMAN;
        pc.skills.insert(2115, gd().skills.get_skill(2115, 3).unwrap());
        pc.set_skill_point(7);
        pc.jexp = 500;
        w.flush_events();
    });

    let got = run(&s, &mut c, k, E_BLADE).await;
    assert!(got.iter().any(|p| op(p) == 0x0226), "player info with the skill list is sent");
    s.step(|w| {
        let pc = w.pc(k).unwrap();
        assert_eq!((pc.job, pc.skill_point(), pc.jexp), (PcJob::BLADEMASTER, 7, 1));
        assert_eq!(pc.skills.get(&2115).map(|s| s.level), Some(3));
        assert_eq!((pc.hp, pc.mp, pc.sp), (pc.max_hp, pc.max_mp, pc.max_sp));
    });
    let row = s.pg.db.load_skills(char_id.0, 1).await.unwrap().expect("swordman row saved");
    assert_eq!((row.skillpoint, row.jobexp, row.skills.clone()), (7, 500, vec![(2115, 3)]));

    run(&s, &mut c, k, E_FENCER).await;
    s.step(|w| {
        assert_eq!(skills(w, k), (vec![], vec![], vec![]));
        let pc = w.pc(k).unwrap();
        assert_eq!((pc.job, pc.skill_point(), pc.skill_point2x(), pc.jexp), (PcJob::FENCER, 0, 0, 1));
    });

    run(&s, &mut c, k, E_SWORD).await;
    s.step(|w| {
        assert_eq!(skills(w, k), (vec![2115], vec![], vec![]));
        assert_eq!((w.pc(k).unwrap().job, w.pc(k).unwrap().skill_point()), (PcJob::SWORDMAN, 7));
    });
    s.stop().await;
}

/// The skill goes in only when listed for the current job and the job level reaches its entry; with the list ignored
/// any known skill goes in at job level 1.
#[tokio::test]
async fn learn_skill_checks_the_list_and_job_level() {
    let Some(s) = server().await else { return };
    let (mut c, char_id) = enter(&s, "learner").await;
    let k = key(&s, char_id);
    let need = gd().skills.skill_list(PcJob::SWORDMAN).iter().find(|e| e.0 == 100).unwrap().1;
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = PcJob::SWORDMAN;
        pc.set_job_level1(need - 1);
        w.flush_events();
    });
    run(&s, &mut c, k, E_LEARN).await;
    s.step(|w| assert!(skills(w, k).0.is_empty(), "job level too low"));

    s.step(|w| {
        w.pc_mut(k).unwrap().set_job_level1(need);
        w.flush_events();
    });
    let got = run(&s, &mut c, k, E_LEARN).await;
    assert!(got.iter().any(|p| op(p) == 0x0226));
    s.step(|w| {
        assert_eq!(skills(w, k).0, vec![100]);
        assert_eq!(w.pc(k).unwrap().skills.get(&100).map(|s| s.level), Some(1));
    });

    run(&s, &mut c, k, E_LEARN_ANY).await;
    s.step(|w| assert_eq!(skills(w, k).0, vec![100, 3001]));
    s.stop().await;
}

/// The ticket list holds each held ticket once; the styles are the ticket's rows for the PC's gender plus the
/// gender 2 rows, in file order; a ticket the PC lacks offers nothing.
#[tokio::test]
async fn hair_lists_follow_the_inventory_and_gender() {
    let Some(s) = server().await else { return };
    let (mut c, char_id) = enter(&s, "stylist").await;
    let k = key(&s, char_id);
    s.step(|w| {
        w.pc_mut(k).unwrap().gender = PcGender::Male;
        let it = gd().items.items.new_item(HAIR_TICKET, true);
        lumeris_map_core::item::add_item(w, k, it, false, false);
    });
    run(&s, &mut c, k, E_HAIR).await;
    let got = std::mem::take(&mut *LOG.lock().unwrap());
    assert_eq!(
        got,
        [
            "[10075265]",
            "Free-Spirited Hairstyle(None) 25 65535",
            "Languid Hairstyle(Short with hairpin) 36 65535",
            "Languid Hairstyle(Annui short) 35 65535",
            "Sacred Feeling Hairstyle(None) 61 65535",
            "Fantasy Hairstyle(None) 23 65535",
            "Full-Speed Youth Hairstyle(Taste buds) 48 65535",
            "Full-Speed Youth Hairstyle(Nemaili ponies) 49 54",
            "0",
        ]
    );
    s.stop().await;
}

/// Flags of a hosted map are read from its info; a map not hosted here is false.
#[tokio::test]
async fn check_map_flag_reads_hosted_maps_only() {
    let Some(s) = server().await else { return };
    let (mut c, char_id) = enter(&s, "flagger").await;
    let k = key(&s, char_id);
    run(&s, &mut c, k, E_FLAG).await;
    // FIXTURE_MAP carries flags 65: HEALING and FGARDEN
    assert_eq!(*FLAGS.lock().unwrap(), Some([true, true, false, false]));
    s.stop().await;
}

/// The max HP boost starts the stat window of its item: the max HP window when the item row raises only max HP.
#[tokio::test]
async fn max_hp_boost_starts_the_stat_window() {
    let Some(s) = server().await else { return };
    let (mut c, char_id) = enter(&s, "booster").await;
    let k = key(&s, char_id);
    run(&s, &mut c, k, E_BOOST).await;
    let now = chrono::Local::now().naive_local();
    let win = lumeris_map_core::timed::boost::stat_window(16000601);
    s.step(|w| assert!(win.is_active(w.pc(k).unwrap(), now)));
    s.stop().await;
}
