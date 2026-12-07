//! Stamp script API: stamping, genre checks, clearing, packets and saves.

use futures::future::BoxFuture;
use lumeris_db::actor::StampGenre;
use lumeris_db::actor::stamp::stamp_slot;
use lumeris_db::bitmask::BitMask;
use lumeris_map_core::db_writer::{DbJob, DbQueue};
use lumeris_map_core::packets::pc as P;
use lumeris_map_core::packets::script as S;
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, hex, install_fixture};

const E_USE: u32 = 20200;
const E_CHECK: u32 = 20201;
const E_CLEAR: u32 = 20202;

fn s_use(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.use_stamp(StampGenre::Special2, stamp_slot::THREE)?;
        ctx.use_stamp(StampGenre::Special2, stamp_slot::THREE)?; // already stamped: still accepted
        ctx.use_stamp(StampGenre::Pururu, stamp_slot::TEN).map(drop)
    })
}

fn s_check(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (sp, f) = (
            ctx.check_stamp_genre(StampGenre::Special)?,
            ctx.check_stamp_genre(StampGenre::Field)?,
        );
        ctx.say(131, &format!("{sp} {f}"))
    })
}

fn s_clear(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.clear_stamp_genre(StampGenre::Field) })
}

static EVENTS: [EventDef; 3] = [
    event_def(E_USE, "Script.StampUse", EventKind::Npc, s_use),
    event_def(E_CHECK, "Script.StampCheck", EventKind::Npc, s_check),
    event_def(E_CLEAR, "Script.StampClear", EventKind::Npc, s_clear),
];

fn click(tw: &mut TestWorld, sid: lumeris_map_core::SessionId, id: u32) {
    tw.step(|w| script::event_activate(w, sid, id));
}

/// Names of the queued `Write` jobs.
fn writes(rx: &mut tokio::sync::mpsc::UnboundedReceiver<DbJob>) -> Vec<&'static str> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|j| match j {
            DbJob::Write { name, .. } => Some(name),
            _ => None,
        })
        .collect()
}

fn setup() -> (
    TestWorld,
    lumeris_map_core::SessionId,
    lumeris_db::ids::ActorKey,
    tokio::sync::mpsc::UnboundedReceiver<DbJob>,
) {
    install_fixture();
    let mut tw = TestWorld::new();
    tw.w.script.registry = Registry::build(&[&EVENTS]);
    let (q, rx) = DbQueue::channel();
    tw.w.db = q;
    let (sid, k) = tw.add_pc(FIXTURE_MAP, 10, 10);
    tw.sent(sid);
    (tw, sid, k, rx)
}

#[test]
fn stamp_use_packet_bytes() {
    assert_eq!(
        P::stamp_use(StampGenre::Special2),
        hex("1B C1 00 00 00 01 0B 00")
    );
    assert_eq!(
        P::stamp_use(StampGenre::SouthDungeon),
        hex("1B C1 00 00 00 00 0A 00")
    );
}

#[test]
fn use_stamp_sets_slot_saves_and_sends() {
    let (mut tw, sid, k, mut rx) = setup();
    click(&mut tw, sid, E_USE);
    let pc = tw.w.pc(k).unwrap();
    assert_eq!(
        (
            pc.stamp[StampGenre::Special2].value,
            pc.stamp[StampGenre::Pururu].value
        ),
        (0x4, 0x200)
    );
    let sent = tw.sent(sid);
    let uses: Vec<_> = sent
        .iter()
        .filter(|p| p[..2] == [0x1B, 0xC1])
        .cloned()
        .collect();
    assert_eq!(
        uses,
        [
            P::stamp_use(StampGenre::Special2),
            P::stamp_use(StampGenre::Special2),
            P::stamp_use(StampGenre::Pururu)
        ]
    );
    // the second save of Special2 replaces the queued one
    assert_eq!(writes(&mut rx), ["save_stamp", "save_stamp"]);
}

#[test]
fn check_stamp_genre_needs_every_slot() {
    let (mut tw, sid, k, _rx) = setup();
    let pc = tw.w.pc_mut(k).unwrap();
    pc.stamp[StampGenre::Special] = BitMask::new(0xFF);
    pc.stamp[StampGenre::Field] = BitMask::new(0x1FF);
    click(&mut tw, sid, E_CHECK);
    assert!(
        tw.sent(sid)
            .contains(&S::npc_message(E_CHECK, "true false", 131, ""))
    );
}

#[test]
fn clear_stamp_genre_resets_saves_and_resends_pages() {
    let (mut tw, sid, k, mut rx) = setup();
    tw.w.pc_mut(k).unwrap().stamp[StampGenre::Field] = BitMask::new(0x3FF);
    click(&mut tw, sid, E_CLEAR);
    let stamp = tw.w.pc(k).unwrap().stamp;
    assert_eq!(stamp[StampGenre::Field].value, 0);
    let sent = tw.sent(sid);
    let pages: Vec<_> = sent
        .iter()
        .filter(|p| p[..2] == [0x1B, 0xBC])
        .cloned()
        .collect();
    assert_eq!(pages, [P::stamp_info(0, &stamp), P::stamp_info(1, &stamp)]);
    assert_eq!(writes(&mut rx), ["save_stamp"]);
}
