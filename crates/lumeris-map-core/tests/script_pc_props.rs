//! Script writes to PC properties: the look and stats-point setters send their update, the others send nothing.

use futures::future::BoxFuture;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::SessionId;
use lumeris_map_core::packets::script as S;
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};

const E_LOOK: u32 = 20201;
const E_SILENT: u32 = 20202;

fn s_look(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.set_hair_style(17)?;
        ctx.set_wig(255)?;
        ctx.set_hair_color(3)?;
        ctx.set_stats_point(2)
    })
}

fn s_silent(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.set_job(PcJob::BLADEMASTER)?;
        ctx.set_jexp(0)?;
        ctx.set_cexp(0)?;
        ctx.set_ep(30)
    })
}

static EVENTS: [EventDef; 2] = [
    event_def(E_LOOK, "Script.Look", EventKind::Npc, s_look),
    event_def(E_SILENT, "Script.Silent", EventKind::Npc, s_silent),
];

fn setup() -> (TestWorld, SessionId, ActorKey) {
    let mut tw = TestWorld::new();
    tw.w.script.registry = Registry::build(&[&EVENTS]);
    let (sid, pc) = tw.add_pc(FIXTURE_MAP, 0, 0);
    let p = tw.w.pc_mut(pc).unwrap();
    (p.jexp, p.cexp, p.invisible) = (500, 700, false);
    tw.sent(sid);
    (tw, sid, pc)
}

fn frame(id: u32, inner: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut v = vec![S::event_start(), S::event_start_result(id), S::current_event(id)];
    v.extend(inner);
    v.push(S::event_end());
    v
}

/// The script setters send what the plain property setters send, in the same order, inside the event frame.
#[test]
fn look_and_stats_point_send_their_updates() {
    let (mut want_tw, want_sid, want_pc) = setup();
    want_tw.step(|w| {
        let pc = w.pc_mut(want_pc).unwrap();
        pc.set_hair_style(17);
        pc.set_wig(255);
        pc.set_hair_color(3);
        pc.set_stats_point(2);
    });
    let updates = want_tw.sent(want_sid);
    // each look update re-sends the PC info, ring info, expression and paper; then one player level packet
    assert_eq!(updates.len(), 3 * 4 + 1);

    let (mut tw, sid, pc) = setup();
    tw.step(|w| script::event_activate(w, sid, E_LOOK));
    assert_eq!(tw.sent(sid), frame(E_LOOK, updates));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!((p.hair_style(), p.wig(), p.hair_color(), p.stats_point()), (17, 255, 3, 2));
}

#[test]
fn job_exp_and_ep_send_nothing() {
    let (mut tw, sid, pc) = setup();
    tw.step(|w| script::event_activate(w, sid, E_SILENT));
    assert_eq!(tw.sent(sid), frame(E_SILENT, Vec::new()));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!((p.job, p.jexp, p.cexp, p.ep), (PcJob::BLADEMASTER, 0, 0, 30));
}
