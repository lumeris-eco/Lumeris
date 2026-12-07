//! Script NPC motions, heal, jump, pet picture swap and full durability repair.

use std::sync::atomic::{AtomicI32, Ordering};

use futures::future::BoxFuture;
use lumeris_db::data::GameData;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::types::{ContainerType, EquipSlot};
use lumeris_map_core::SessionId;
use lumeris_map_core::packets::item as ipk;
use lumeris_map_core::packets::script as S;
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, hex};

const E_MOTION: u32 = 20301;
const E_HEAL: u32 = 20302;
const E_JUMP: u32 = 20303;
const E_PET: u32 = 20304;
const E_REPAIR: u32 = 20305;

const SWORD: u32 = 20;
const PET: u32 = 40;

static REPAIRED: AtomicI32 = AtomicI32::new(-1);
static JUMP_TO: AtomicI32 = AtomicI32::new(0);

fn s_motion(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.npc_motion(11000002, 0x87)?;
        ctx.npc_motion_ex(11000002, 0x6F, true, 50)
    })
}

fn s_heal(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.heal() })
}

fn s_jump(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.jump(JUMP_TO.load(Ordering::SeqCst) as u32) })
}

fn s_pet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.pet_show_replace(777) })
}

fn s_repair(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        REPAIRED.store(ctx.restore_all_durability()?, Ordering::SeqCst);
        Ok(())
    })
}

static EVENTS: [EventDef; 5] = [
    event_def(E_MOTION, "Script.Motion", EventKind::Npc, s_motion),
    event_def(E_HEAL, "Script.Heal", EventKind::Npc, s_heal),
    event_def(E_JUMP, "Script.Jump", EventKind::Npc, s_jump),
    event_def(E_PET, "Script.Pet", EventKind::Npc, s_pet),
    event_def(E_REPAIR, "Script.Repair", EventKind::Npc, s_repair),
];

fn setup() -> (TestWorld, SessionId, ActorKey) {
    let row = |id: u32, ty: &str, dur: &str| {
        let mut f = vec!["0".to_string(); 171];
        f[0] = id.to_string();
        f[3] = format!("i{id}");
        f[5] = ty.into();
        f[21] = dur.into();
        f.join(",")
    };
    let mut gd: GameData = fixture();
    let csv = [row(10_000_000, "NONE", "0"), row(SWORD, "SWORD", "10"), row(PET, "PET", "0")].join("\n");
    gd.items.items.add_csv("t.csv", &csv, &Default::default());
    lumeris_db::data::install(gd);
    let mut tw = TestWorld::new();
    tw.w.script.registry = Registry::build(&[&EVENTS]);
    let (sid, pc) = tw.add_pc(FIXTURE_MAP, 1000, 1000);
    let p = tw.w.pc_mut(pc).unwrap();
    // a visible, living PC: the hpmpsp broadcast reaches it and a map change accepts it
    (p.invisible, p.base.hp) = (false, 1);
    for c in [ContainerType::Body, ContainerType::RightBag] {
        p.inventory.set_max_payload(c, 100_000);
        p.inventory.set_max_volume(c, 100_000);
    }
    tw.sent(sid);
    (tw, sid, pc)
}

fn items() -> &'static lumeris_db::item::ItemDb {
    &lumeris_db::data::gd().items.items
}

fn frame(id: u32, inner: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut v = vec![S::event_start(), S::event_start_result(id), S::current_event(id)];
    v.extend(inner);
    v.push(S::event_end());
    v
}

#[test]
fn npc_motion_goes_to_this_client_only() {
    let (mut tw, sid, _) = setup();
    let (other, _) = tw.add_pc(FIXTURE_MAP, 1000, 1000);
    tw.sent(other);
    tw.step(|w| script::event_activate(w, sid, E_MOTION));
    let want = vec![
        hex("12 1C 00 A7 D8 C2 00 87 00 00 00 00 00 00"),
        hex("12 1C 00 A7 D8 C2 00 6F 01 00 00 00 00 32"),
    ];
    assert_eq!(tw.sent(sid), frame(E_MOTION, want));
    assert!(tw.sent(other).is_empty());
}

#[test]
fn heal_fills_and_sends_the_update() {
    let (mut want_tw, want_sid, want_pc) = setup();
    let (mut tw, sid, pc) = setup();
    for (t, k) in [(&mut want_tw, want_pc), (&mut tw, pc)] {
        let b = &mut t.w.pc_mut(k).unwrap().base;
        (b.max_hp, b.max_mp, b.max_sp, b.hp, b.mp, b.sp) = (100, 50, 40, 1, 2, 3);
    }
    want_tw.step(|w| {
        let b = &mut w.pc_mut(want_pc).unwrap().base;
        (b.hp, b.mp, b.sp) = (100, 50, 40);
        lumeris_map_core::combat::skill::hpmpsp(w, want_pc);
    });
    let updates = want_tw.sent(want_sid);
    assert!(!updates.is_empty());
    tw.step(|w| script::event_activate(w, sid, E_HEAL));
    assert_eq!(tw.sent(sid), frame(E_HEAL, updates));
    let b = &tw.w.pc(pc).unwrap().base;
    assert_eq!((b.hp, b.mp, b.sp), (100, 50, 40));
}

#[test]
fn jump_moves_to_an_online_character() {
    let (mut tw, sid, pc) = setup();
    let (_, target) = tw.add_pc(FIXTURE_MAP, 3000, 2000);
    JUMP_TO.store(tw.w.pc(target).unwrap().char_id.0 as i32, Ordering::SeqCst);
    tw.step(|w| script::event_activate(w, sid, E_JUMP));
    let p = tw.w.pc(pc).unwrap();
    assert_eq!((p.x, p.y), (3000, 2000));
}

#[test]
fn pet_show_replace_sets_picture_and_unequips() {
    let (mut tw, sid, pc) = setup();
    let it = items().new_item(PET, true);
    let slot = tw.w.pc_mut(pc).unwrap().inventory.add_item(ContainerType::Pet, it, items()).unwrap().slot;
    tw.step(|w| script::event_activate(w, sid, E_PET));
    let inv = &tw.w.pc(pc).unwrap().inventory;
    assert_eq!(inv.equipment(EquipSlot::Pet), None);
    assert_eq!(inv.get_container_type(slot), ContainerType::Body);
    assert_eq!(inv.get_item(slot).map(|i| i.pict_id), Some(777));
}

#[test]
fn restore_all_durability_repairs_worn_items_only() {
    let (mut tw, sid, pc) = setup();
    let mut it = items().new_item(SWORD, true);
    (it.durability, it.max_durability) = (3, 8);
    let p = tw.w.pc_mut(pc).unwrap();
    let slot = p.inventory.add_item(ContainerType::RightHand, it, items()).unwrap().slot;
    let mut bag = items().new_item(SWORD, true);
    (bag.durability, bag.max_durability) = (1, 1);
    p.inventory.add_item(ContainerType::Body, bag, items()).unwrap();
    tw.step(|w| script::event_activate(w, sid, E_REPAIR));
    assert_eq!(REPAIRED.load(Ordering::SeqCst), 1);
    let p = tw.w.pc(pc).unwrap();
    let e = p.inventory.equipment(EquipSlot::RightHand).unwrap();
    assert_eq!((e.durability, e.max_durability), (10, 10));
    let info = ipk::item_info(slot, ContainerType::RightHand, e, items());
    assert_eq!(tw.sent(sid), frame(E_REPAIR, vec![info, ipk::item_info_end()]));
}
