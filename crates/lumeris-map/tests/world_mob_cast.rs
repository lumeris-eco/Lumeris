//! World test: a mob casts MobComboConShot (7740) on a PC with the full registry. Its skill body queues six
//! MobConShot (7741) links; the AutoCast chain freezes the mob (`CannotMove`), casts every link through the mob AI's
//! `cast_skill` (0x1389 + 0x1392 each, damage on the PC) and frees the mob after the last one.

use std::path::Path;
use std::sync::Arc;

use lumeris_db::actor::Actor;
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::{DataConfig, DataRoot, GameData, gd};
use lumeris_db::ids::ActorKey;
use lumeris_db::mob::AiMode;
use lumeris_map_core::hooks::{SpawnAi, hooks, install};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, op};
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::rng::RngTest;

fn install_data() -> bool {
    let Some(bin) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("run")).find(|b| b.join("DB").is_dir())
    else {
        return false;
    };
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").expect("encodings");
    let mut data = GameData::load(&DataRoot::new(bin), &cfg).expect("run loads").0;
    if let Some(info) = fixture().maps.maps.remove(&FIXTURE_MAP) {
        data.maps.maps.insert(FIXTURE_MAP, info);
    }
    lumeris_db::data::install(data);
    true
}

/// A mob with an AI object (not started: no wander/aggro draws) at (10150, 10050) and a PC at (10050, 10050).
fn setup() -> Option<(TestWorld, lumeris_map_core::ids::SessionId, ActorKey, ActorKey)> {
    if !install_data() {
            return None;
    }
    install(lumeris_skill::install(&[lumeris_skill_defs_1::ROWS, lumeris_skill_defs_2::ROWS, lumeris_skill_defs_3::ROWS]));
    let mut t = TestWorld::new();
    lumeris_map_core::world::instance::load_maps(&mut t.w, &[FIXTURE_MAP]);
    let mut a = Actor::Mob(Box::default());
    (a.map_id, a.x, a.y, a.hp, a.max_hp, a.sight_range) = (FIXTURE_MAP, 10150, 10050, 100_000, 100_000, 1500);
    (a.status.min_atk1, a.status.max_atk1) = (50, 50);
    let mob = insert_actor(&mut t.w, a, HandlerKind::Mob);
    let spawn = SpawnAi { mode_override: Some(Arc::new(AiMode::default())), x_spawn: 10150, y_spawn: 10050, ..Default::default() };
    (hooks().ai.init_spawned)(&mut t.w, mob, spawn);
    register_actor(&mut t.w, mob, FIXTURE_MAP);
    let mob = current_key(&t.w, mob).expect("mob");
    t.w.actor_mut(mob).expect("mob").invisible = false;
    let (sid, pc) = t.add_pc(FIXTURE_MAP, 10050, 10050);
    {
        let p = t.w.pc_mut(pc).expect("pc");
        (p.hp, p.max_hp) = (100_000, 100_000);
        p.invisible = false;
    }
    t.sent(sid);
    Some((t, sid, pc, mob))
}

/// `(opcode, skill id)` of the 0x1389/0x1392 skill packets in `sent`.
fn skill_packets(sent: &[Vec<u8>]) -> Vec<(u16, u16)> {
    sent.iter().filter(|p| matches!(op(p), 0x1389 | 0x1392)).map(|p| (op(p), u16::from_be_bytes([p[2], p[3]]))).collect()
}

#[tokio::test(start_paused = true)]
async fn mob_casts_7740_and_runs_the_autocast_chain() {
    let Some((mut t, sid, pc, mob)) = setup() else { return };
    let pc_id = t.w.actor(pc).expect("pc").actor_id.0;
    let link_ct = u64::try_from(gd().skills.get_skill(7741, 1).expect("7741").data.cast_time.max(0)).unwrap_or(0);
    let combo_ct = u64::try_from(gd().skills.get_skill(7740, 1).expect("7740").data.cast_time.max(0)).unwrap_or(0);
    // per cast: `can_use_skill` draws `rnd(0,100)` 1 (< 20); per link then no critical (100), hit (1), no avoid (100),
    // atk `rnd(50, 50)`
    const LINK: [i32; 5] = [1, 100, 1, 100, 50];
    // intentional: the first link re-arms with the previous (0 ms) delay, so links 1 and 2 run together
    t.w.rng_test = RngTest { script: std::iter::once(1).chain(LINK).chain(LINK).collect(), ..Default::default() };

    assert!(t.step(|w| (hooks().ai.cast_skill)(w, mob, 7740, 1, pc_id, 0, 0)), "the 7740 cast starts");
    t.advance(combo_ct + 1).await;
    assert!(t.w.actor(mob).expect("mob").buff.test(BuffFlag::CannotMove), "the chain freezes the mob");
    assert!(t.w.actor_rt(mob).expect("mob").tasks.contains_key("AutoCast"));

    // six links of (cast time + 700 ms) each, with slack
    for _ in 0..60 {
        t.w.rng_test.script = LINK.into();
        t.advance(link_ct.max(1) + 700).await;
        if !t.w.actor_rt(mob).expect("mob").tasks.contains_key("AutoCast") {
            break;
        }
    }
    let sent = t.sent(sid);
    let skills = skill_packets(&sent);
    assert_eq!(skills.iter().filter(|&&(o, id)| o == 0x1392 && id == 7740).count(), 1, "{skills:04X?}");
    assert_eq!(skills.iter().filter(|&&(o, id)| o == 0x1392 && id == 7741).count(), 6, "{skills:04X?}");
    assert_eq!(skills.iter().filter(|&&(o, id)| o == 0x1389 && id == 7741).count(), 6, "{skills:04X?}");
    assert!(t.w.actor(pc).expect("pc").hp < 100_000, "the links hit the PC");
    assert!(!t.w.actor_rt(mob).expect("mob").tasks.contains_key("AutoCast"), "the chain ended");
    assert!(!t.w.actor(mob).expect("mob").buff.test(BuffFlag::CannotMove), "the mob moves again");
    let w4 = t.w.rng_test.args().iter().filter(|&&a| a == (0, 100)).count();
    assert_eq!(w4, 7, "one can_use_skill draw per cast");
}
