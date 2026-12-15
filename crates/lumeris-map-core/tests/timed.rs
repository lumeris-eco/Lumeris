//! Timed managers: packet builders, the timed window, handler scenarios and the theater schedule.

use std::sync::Once;

use chrono::{NaiveDate, NaiveDateTime, TimeDelta};
use lumeris_db::actor::ActorPc;
use lumeris_db::econ::farm::{CropPlot, parse_farm};
use lumeris_db::econ::garden::FfGarden;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::ContainerType;
use lumeris_db::theater::Movie;
use lumeris_map_core::db_writer::{DbJob, DbQueue};
use lumeris_map_core::packets::timed as P;
use lumeris_map_core::script::api::boost::theater_schedule_packets;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, fixture, hex, op};
use lumeris_map_core::timed::boost::{self as B, remaining_secs, start_window};
use lumeris_map_core::timed::managers::{self as M, EngagePoint, NetCafe, RecycleWorldBuff};
use lumeris_map_core::timed::tasks::{self as T, dungeon_countdown_text};
use lumeris_map_core::timed::{DropBoost, EPBoost, ExpBoost, TrustBoost};
use lumeris_map_core::world::World;

const TICKET: u32 = 10_000_000;
const SEED: u32 = 70_000;
const PRODUCT_A: u32 = 500;
const PRODUCT_B: u32 = 501;
const HP_UP: u32 = 16000600;
const MP_UP: u32 = 16000700;
const STR_BOOK: u32 = 16001806;
const MAG_BOOK: u32 = 16001906;

/// Game data (fixture + one movie at 20:00 on the fixture map + a farm book) once per binary.
/// The boost panel with its icon slot (each boost window has its own).
fn slotted(slot: u32, item: u32, secs: u32) -> Vec<u8> {
    let mut p = P::item_boost_panel(item, secs);
    p[2..6].copy_from_slice(&slot.to_be_bytes());
    p
}

fn tw() -> TestWorld {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let mut gd = fixture();
        let movie = Movie {
            name: "Movie".into(),
            map_id: FIXTURE_MAP,
            ticket: TICKET,
            url: "http://a/b".into(),
            start: 20 * 3600,
            duration_min: 90,
        };
        gd.theater.0.entry_or_default(FIXTURE_MAP).push(movie);
        let seeds = format!("{SEED},0,0,0,0,0,0,100");
        // Book rows 0, 1, 2 are Vegetable, Fruit, Grain; seed type 0 is Grain.
        let book = format!("0,a,b,c,0,0,0,0,x,x,x,x,900\n1,a,b,c,0,0,0,0,x,x,x,x,901\n2,a,b,c,0,0,0,0,x,x,x,x,{PRODUCT_A},x,x,x,x,{PRODUCT_B}");
        gd.econ.crops = parse_farm(Some(&seeds), Some(&book)).0;
        // 171-field item rows, (column, value) pairs: 41 max HP, 42 max MP, 47 STR, 48 MAG, 49 VIT, 52 INT
        let rows: Vec<String> = [
            (HP_UP, &[(41, 150)][..]),
            (MP_UP, &[(42, 100)]),
            (STR_BOOK, &[(47, 7), (49, 7)]),
            (MAG_BOOK, &[(48, 7), (52, 8)]),
        ]
        .iter()
        .map(|&(id, cols)| {
            let mut f = vec!["0".to_string(); 171];
            (f[0], f[5]) = (id.to_string(), "USE".into());
            for &(c, v) in cols {
                f[c - 1] = v.to_string();
            }
            f.join(",")
        })
        .collect();
        gd.items.items.add_csv("t.csv", &rows.join("\n"), &Default::default());
        lumeris_db::data::install(gd);
    });
    TestWorld::new()
}

fn at(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.f").unwrap()
}

// ---- packets ----

#[test]
fn panel_exp_boost() {
    assert_eq!(P::item_boost_panel(16000100, 3599), hex("06 5E 00 00 00 00 00 F4 24 64 00 00 00 00 00 00 0E 0F 00 01"));
}

#[test]
fn panel_warp_key() {
    assert_eq!(
        P::item_boost_panel(16000307, 2591999),
        hex("06 5E 00 00 00 00 00 F4 25 33 00 00 00 00 00 27 8C FF 00 01")
    );
}

#[test]
fn panel_field_regen() {
    assert_eq!(P::item_boost_panel(16002200, 1799), hex("06 5E 00 00 00 00 00 F4 2C 98 00 00 00 00 00 00 07 07 00 01"));
}

#[test]
fn theater_stop_bgm() {
    assert_eq!(P::theater_info(P::THEATER_STOP_BGM, None), hex("1A 90 00 00 00 1F 00"));
}

#[test]
fn theater_play() {
    assert_eq!(P::theater_info(P::THEATER_PLAY, Some("")), hex("1A 90 00 00 00 28 01 00"));
}

#[test]
fn p6_theater_welcome() {
    assert_eq!(
        P::theater_info(P::THEATER_MESSAGE, Some("Welcome to cinema!")),
        hex("1A 90 00 00 00 0A 13 57 65 6C 63 6F 6D 65 20 74 6F 20 63 69 6E 65 6D 61 21 00")
    );
}

#[test]
fn p7_theater_countdown() {
    let text = lumeris_map_core::l10n::fmt_net("{0} will be showed in {1} minutes", &[&"Movie", &10]).unwrap();
    assert_eq!(
        P::theater_info(P::THEATER_MESSAGE, Some(&text)),
        hex(
            "1A 90 00 00 00 0A 23 4D 6F 76 69 65 20 77 69 6C 6C 20 62 65 20 73 68 6F 77 65 64 20 69 6E 20 31 30 20 6D 69 6E 75 74 65 73 00"
        )
    );
}

#[test]
fn theater_movie_address() {
    assert_eq!(
        P::theater_info(P::THEATER_MOVIE_ADDRESS, Some("http://a/b")),
        hex("1A 90 00 00 00 14 0B 68 74 74 70 3A 2F 2F 61 2F 62 00")
    );
}

#[test]
fn net_cafe_expired_message() {
    let b = lumeris_map_core::packets::world::actor::chat_public(0xFFFF_FFFF, "Your Net Cafe Points have expired.");
    assert_eq!(
        b,
        hex(
            "03 E9 FF FF FF FF 23 59 6F 75 72 20 4E 65 74 20 43 61 66 65 20 50 6F 69 6E 74 73 20 68 61 76 65 20 65 78 70 69 72 65 64 2E 00"
        )
    );
}

#[test]
fn recycle_announce() {
    let mut t = tw();
    let (sid, _) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    t.step(|w| M::recycle_world_buff_activate(w, at("2026-12-03 12:00:00")));
    let mut want = hex("03 E9 00 00 00 00 52");
    want.extend_from_slice(b"The World Recycle Gauge is full! Base EXP +50% for everyone for the next 2 weeks!\0");
    assert_eq!(t.sent(sid), [want]);
}

#[test]
fn dungeon_announce_7200() {
    let text = dungeon_countdown_text(7200).unwrap();
    assert_eq!(text, "This dungeon will collapse in 2Hour.");
    let b = lumeris_map_core::packets::pc::chat_public_announce(&text);
    assert_eq!(&b[..7], hex("03 E9 00 00 00 00 25"));
    assert_eq!(&b[b.len() - 7..], hex("32 48 6F 75 72 2E 00"));
}

#[test]
fn dungeon_announce_15() {
    let text = dungeon_countdown_text(15).unwrap();
    assert_eq!(text, "This dungeon will collapse in 15Second.");
    let b = lumeris_map_core::packets::pc::chat_public_announce(&text);
    assert_eq!(&b[..7], hex("03 E9 00 00 00 00 28"));
    assert_eq!(dungeon_countdown_text(16), None);
    assert_eq!(dungeon_countdown_text(120).as_deref(), Some("This dungeon will collapse in 2Minute."));
}

#[test]
fn theater_schedule_golden() {
    let mut gd = fixture();
    let m = Movie { name: "Abc".into(), map_id: 30020001, ticket: 10000000, start: 20 * 3600, ..Default::default() };
    gd.theater.0.entry_or_default(30020001).push(m);
    // The builders only; the lookup is checked against installed data below.
    let row = &gd.theater.schedule(30020001)[0];
    assert_eq!(P::theater_schedule_header(30020001, 1), hex("1A 9A 01 CA 11 A1 00 00 00 01"));
    assert_eq!(
        P::theater_schedule(0, row.ticket, "20:00", &row.name),
        hex("1A 9B 00 00 00 00 00 98 96 80 06 32 30 3A 30 30 00 04 41 62 63 00")
    );
    assert_eq!(P::theater_schedule_footer(30020001), hex("1A 9C 01 CA 11 A1"));
}

#[test]
fn theater_schedule_lookup() {
    let _t = tw();
    let p = theater_schedule_packets(FIXTURE_MAP);
    assert_eq!(p.iter().map(|b| op(b)).collect::<Vec<_>>(), [0x1A9A, 0x1A9B, 0x1A9C]);
    assert_eq!(&p[1][10..17], b"\x0620:00\0");
    assert_eq!(theater_schedule_packets(12345), [hex("1A 9C 00 00 30 39")]);
}

// ---- timed window ----

fn pc() -> ActorPc {
    ActorPc::new()
}

#[test]
fn window_truncates_to_the_second() {
    let mut p = pc();
    let now = at("2026-12-03 12:00:00.300");
    start_window(&mut p.c_str, "K", now, 60);
    assert_eq!(p.c_str["K"], "2026-12-03 13:00:00");
    assert_eq!(remaining_secs(&p.c_str, "K", now + TimeDelta::milliseconds(1)), 3599);
    assert!(B::is_active(&p.c_str, "K", at("2026-12-03 13:00:00")));
    assert!(!B::is_active(&p.c_str, "K", at("2026-12-03 13:00:00.001")));
    assert_eq!(remaining_secs(&p.c_str, "K", at("2026-12-03 13:00:00")), 0);
}

#[test]
fn unparsable_expiry_is_inactive() {
    let now = at("2026-12-03 12:00:00");
    for s in ["", "garbage", "2026-12-03T13:00:00", " 2026-12-03 13:00:00", "2026-12-3 13:00:00"] {
        let mut p = pc();
        p.c_str["K"] = s.to_owned();
        assert!(!B::is_active(&p.c_str, "K", now), "{s:?}");
        assert_eq!(remaining_secs(&p.c_str, "K", now), 0);
    }
}

#[test]
fn exact_second() {
    let mut p = pc();
    let now = at("2026-12-03 12:00:00");
    start_window(&mut p.c_str, "K", now, 10);
    assert_eq!(remaining_secs(&p.c_str, "K", now), 600);
}

#[test]
fn exp_factor() {
    let mut p = pc();
    let now = at("2026-12-03 12:00:00");
    p.c_int["ExpBoostBaseRate"] = 50;
    assert_eq!(ExpBoost::base_factor(&p, now), 1.0);
    start_window(&mut p.c_str, B::EXP_BASE.expiry, now, 60);
    assert_eq!(ExpBoost::base_factor(&p, now), 1.5f32);
    // the EXP boost raises job EXP too, and a job EXP boost adds to it
    assert_eq!(ExpBoost::job_factor(&p, now), 1.5f32);
    p.c_int["ExpBoostJobRate"] = 50;
    start_window(&mut p.c_str, B::EXP_JOB.expiry, now, 60);
    assert_eq!(ExpBoost::job_factor(&p, now), 2.0f32);
}

#[test]
fn trust_multiplier() {
    let mut p = pc();
    let now = at("2026-12-03 12:00:00");
    start_window(&mut p.c_str, B::TRUST.expiry, now, 60);
    p.c_int["TrustBoostMult"] = 0;
    assert_eq!(TrustBoost::multiplier(&p, now), 1.0);
    p.c_int["TrustBoostMult"] = 250;
    assert_eq!(TrustBoost::multiplier(&p, now), 2.5);
}

#[test]
fn ep_boost_greeting_gain() {
    let now = at("2026-12-03 12:00:00");
    for (rate, gain) in [(0, 10), (25, 12), (35, 14), (100, 20), (15, 12), (50, 15)] {
        let mut p = pc();
        start_window(&mut p.c_str, B::EP.expiry, now, 60);
        p.c_int["EPBoostRate"] = rate;
        assert_eq!(EPBoost::gain(&p, 10, now), gain, "rate {rate}");
    }
    // quest completion: 3 EP, doubled by EP Increase 100, 0 % leaves it at 3
    for (rate, gain) in [(0, 3), (50, 4), (100, 6)] {
        let mut p = pc();
        start_window(&mut p.c_str, B::EP.expiry, now, 60);
        p.c_int["EPBoostRate"] = rate;
        assert_eq!(EPBoost::gain(&p, 3, now), gain, "rate {rate}");
    }
}

/// Security: greeting oneself pays no greeting EP.
#[test]
fn self_greeting_pays_nothing() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let p = t.w.pc_mut(k).unwrap();
    (p.ep, p.max_ep) = (0, 100);
    let me = p.actor_id.0;
    t.packet(sid, &[hex("1D 4C"), me.to_be_bytes().to_vec()].concat()).unwrap();
    assert_eq!(t.w.pc(k).unwrap().ep, 0);
}

#[test]
fn field_regen_tick_amount() {
    // The field regen tick heals `(0.1f32 * max as f32) as u32`.
    assert_eq!((0.1f32 * 999.0) as u32, 99);
    assert_eq!((0.1f32 * 1000.0) as u32, 100);
}

#[test]
fn item_id_round_trip() {
    let mut p = pc();
    p.c_int[B::STAT.item] = 0xF000_0000u32 as i32;
    assert_eq!(p.c_int[B::STAT.item], -268435456);
    assert_eq!(B::STAT.item_id(&p), 0xF000_0000);
}

// ---- handler scenarios ----

#[test]
fn h1_give_exp_boost() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    t.step(|w| B::give_exp_boost(w, k, 16000100, 50, 60, at("2026-12-03 12:00:00.300")));
    let p = t.w.pc(k).unwrap();
    assert_eq!(p.c_str["ExpBoostBaseExpiry"], "2026-12-03 13:00:00");
    assert_eq!(p.c_int["ExpBoostBaseRate"], 50);
    assert_eq!(p.c_int["ExpBoostBaseItem"], 16000100);
    // the job window stays free for a job EXP boost
    assert_eq!(p.c_str["ExpBoostJobExpiry"], "");
    assert_eq!(t.sent(sid), [slotted(1, 16000100, 3599)]);
}

/// Customize Anywhere extends a running window from its end, starts an expired one from now, and has its own slot.
#[test]
fn give_customize_anywhere_extends() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    t.step(|w| B::give_customize_anywhere(w, k, 16006003, 60, at("2026-12-03 12:00:00")));
    assert_eq!(t.sent(sid), [slotted(27, 16006003, 3600)]);
    t.step(|w| B::give_customize_anywhere(w, k, 16006002, 420, at("2026-12-03 12:30:00")));
    let p = t.w.pc(k).unwrap();
    assert_eq!(p.c_str["CustomizeAnywhereExpiry"], "2026-12-03 20:00:00");
    assert_eq!(p.c_int["CustomizeAnywhereItem"], 16006002);
    assert_eq!(t.sent(sid), [slotted(27, 16006002, 27000)]);
    t.step(|w| B::give_customize_anywhere(w, k, 16006003, 60, at("2026-12-04 00:00:00")));
    assert_eq!(t.w.pc(k).unwrap().c_str["CustomizeAnywhereExpiry"], "2026-12-04 01:00:00");
    assert!(B::CUSTOMIZE_ANYWHERE.is_active(t.w.pc(k).unwrap(), at("2026-12-04 00:59:59")));
}

/// The two fishing windows run side by side, each in its own icon slot.
#[test]
fn give_fishing_boosts() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    t.step(|w| B::give_fishing_boost(w, k, 16015900, false, 60, at("2026-12-03 12:00:00")));
    t.step(|w| B::give_fishing_boost(w, k, 16016000, true, 60, at("2026-12-03 12:00:00")));
    assert_eq!(t.sent(sid), [slotted(28, 16015900, 3600), slotted(29, 16016000, 3600)]);
    let p = t.w.pc(k).unwrap();
    assert!(B::PIRATE_SONAR.is_active(p, at("2026-12-03 13:00:00")));
    assert!(!B::ADDITIONAL_NEEDLE.is_active(p, at("2026-12-03 13:00:01")));
}

/// The Abyss Jewels share one window (a second replaces the first), and logout clears it.
#[test]
fn am_jewel_one_window_cleared_at_logout() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    t.step(|w| B::give_am_boost(w, k, 10151200, 20, 60, at("2026-12-03 12:00:00")));
    t.step(|w| B::give_am_boost(w, k, 10151400, 100, 60, at("2026-12-03 12:30:00")));
    assert_eq!(t.sent(sid), [slotted(32, 10151200, 3600), slotted(32, 10151400, 3600)]);
    assert_eq!(B::AmBoost::factor(t.w.pc(k).unwrap(), at("2026-12-03 13:20:00")), 2.0);
    let p = t.w.pc_mut(k).unwrap();
    B::clear_am_boost(p);
    assert_eq!(B::AmBoost::factor(p, at("2026-12-03 12:31:00")), 1.0);
    assert_eq!(p.add_am(100), 100);
    assert_eq!(p.add_am(u32::MAX), lumeris_db::actor::pc::AM_CAP);
}

#[test]
fn h2_give_ep_double_boost() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    t.step(|w| B::give_ep_double_boost(w, k, 16006300, 60, at("2026-12-03 12:00:00")));
    let sent = t.sent(sid);
    assert_eq!(sent[0], slotted(8, 16006300, 3600));
    assert!(sent.len() > 1, "send_player_info follows the panel");
}

#[test]
fn give_speed_boost_arms_before_panel() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    t.step(|w| B::give_speed_boost(w, k, 16001000, 50, 60, at("2026-12-03 12:00:00")));
    // the SpeedBoost addition's packets (`calc_status` + `send_player_info`) come before the panel
    let sent = t.sent(sid);
    assert_eq!(sent.last(), Some(&slotted(10, 16001000, 3600)));
    assert!(sent.len() > 1);
    assert_eq!(t.w.pc(k).unwrap().c_int["SpeedBoostDelta"], 50);
    assert!(lumeris_map_core::combat::additions::has(&t.w, k, "SpeedBoost"));
    assert_eq!(t.w.pc(k).unwrap().status.speed_skill, 50);
}

#[test]
fn map_load_resends_panel_then_rearms() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let now = chrono::Local::now().naive_local();
    t.step(|w| B::give_speed_boost(w, k, 16001000, 50, 60, now));
    t.step(|w| B::give_field_regen(w, k, 16002200, 0, 30, now));
    t.sent(sid);
    t.step(|w| lumeris_map_core::timed::on_map_loaded_boosts(w, sid).unwrap());
    let sent = t.sent(sid);
    // each panel is followed by its re-armed addition's packets (old end, new start)
    let panels: Vec<usize> = (0..sent.len()).filter(|&i| op(&sent[i]) == 0x065E).collect();
    assert_eq!(panels.len(), 2);
    assert_eq!(panels[0], 0);
    assert!(panels[1] > 1 && panels[1] + 1 < sent.len());
    assert_eq!(&sent[panels[0]][6..10], 16001000u32.to_be_bytes());
    assert_eq!(&sent[panels[1]][6..10], 16002200u32.to_be_bytes());
}

#[test]
fn running_boosts_get_their_panel_back_on_map_load() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let now = chrono::Local::now().naive_local();
    t.step(|w| {
        B::give_drop_boost(w, k, 16000500, 100, 60, now);
        B::give_exp_boost(w, k, 16000100, 50, 60, now);
        B::give_ep_boost(w, k, 16000600, 50, 60, now);
    });
    t.sent(sid);
    t.step(|w| lumeris_map_core::timed::on_map_loaded_boosts(w, sid).unwrap());
    // each running boost gets its icon back (remaining seconds may tick between give and resend)
    let sent = t.sent(sid);
    assert_eq!(sent.len(), 3);
    assert_eq!(&sent[0][..10], &slotted(1, 16000100, 0)[..10]);
    assert_eq!(&sent[1][..10], &slotted(3, 16000500, 0)[..10]);
    assert_eq!(&sent[2][..10], &slotted(4, 16000600, 0)[..10]);
    assert_eq!(DropBoost::factor(t.w.pc(k).unwrap(), now), 2.0);
}

#[test]
fn field_regen_icons_have_their_own_slots() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let now = chrono::Local::now().naive_local();
    t.sent(sid);
    t.step(|w| {
        for r in 0..=2 {
            B::give_field_regen(w, k, 16002200 + r as u32, r, 30, now);
        }
    });
    let slots: Vec<u32> = t
        .sent(sid)
        .iter()
        .filter(|p| op(p) == 0x065E)
        .map(|p| u32::from_be_bytes(p[2..6].try_into().unwrap()))
        .collect();
    assert_eq!(slots, [20, 21, 22]);
}

#[test]
fn stat_boosts_of_each_kind_run_side_by_side() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let now = chrono::Local::now().naive_local();
    t.sent(sid);
    t.step(|w| {
        B::give_stat_boost(w, k, HP_UP, 60, now);
        B::give_stat_boost(w, k, MP_UP, 60, now);
        B::give_stat_boost(w, k, STR_BOOK, 30, now);
        B::give_stat_boost(w, k, MAG_BOOK, 30, now);
    });
    let slots: Vec<u32> = t
        .sent(sid)
        .iter()
        .filter(|p| op(p) == 0x065E)
        .map(|p| u32::from_be_bytes(p[2..6].try_into().unwrap()))
        .collect();
    assert_eq!(slots, [14, 15, 17, 18]);
    let pc = t.w.pc(k).unwrap();
    assert_eq!((pc.status.hp_skill, pc.status.mp_skill), (150, 100));
    let s = &pc.status;
    assert_eq!((s.str_skill, s.vit_skill, s.mag_skill, s.int_skill), (7, 7, 7, 8));
    assert!(B::MAX_HP.is_active(pc, now) && B::MAX_MP.is_active(pc, now) && !B::STAT.is_active(pc, now));
}

#[test]
fn stat_boost_unknown_item() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    t.step(|w| B::give_stat_boost(w, k, 99_999_999, 60, at("2026-12-03 12:00:00")));
    assert_eq!(t.w.pc(k).unwrap().c_str["StatBoostExpiry"], "2026-12-03 13:00:00");
    assert_eq!(t.sent(sid), [slotted(11, 99_999_999, 3600)]);
}

#[test]
fn give_without_session_is_a_noop() {
    let mut w = World::new();
    B::give_exp_boost(&mut w, key(1), 1, 50, 60, at("2026-12-03 12:00:00"));
}

#[test]
fn net_cafe_expiry() {
    let mut t = tw();
    let (_, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let now = at("2026-12-03 12:00:00");
    let pc = t.w.pc_mut(k).unwrap();
    NetCafe::mark_use(pc, now - TimeDelta::days(183));
    pc.set_ncpoint(40);
    pc.a_int["NCPointCounter"] = 5;
    t.step(|w| M::check_nc_point_reward(w, k, now));
    let pc = t.w.pc(k).unwrap();
    assert_eq!(pc.ncpoint(), 0);
    assert_eq!(pc.a_int["NCPointCounter"], 5, "no accrual after expiry");
}

#[test]
fn net_cafe_accrual() {
    let mut t = tw();
    let (_, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let now = at("2026-12-03 12:00:00");
    let pc = t.w.pc_mut(k).unwrap();
    NetCafe::mark_use(pc, now - TimeDelta::days(10));
    pc.set_ncpoint(7);
    pc.a_int["NCPointCounter"] = 5;
    t.step(|w| M::check_nc_point_reward(w, k, now));
    let pc = t.w.pc(k).unwrap();
    assert_eq!((pc.a_int["NCPointCounter"], pc.ncpoint()), (0, 8));
    assert!(NetCafe::is_active(pc, now));
    assert!(!NetCafe::is_active(pc, now + TimeDelta::days(173)));
}

#[test]
fn net_cafe_counter_at_i32_max_does_not_overflow() {
    let mut t = tw();
    let (_, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let now = at("2026-12-03 12:00:00");
    let pc = t.w.pc_mut(k).unwrap();
    NetCafe::mark_use(pc, now);
    pc.set_ncpoint(7);
    pc.a_int["NCPointCounter"] = i32::MAX;
    t.step(|w| M::check_nc_point_reward(w, k, now));
    let pc = t.w.pc(k).unwrap();
    assert_eq!((pc.a_int["NCPointCounter"], pc.ncpoint()), (0, 8));
}

#[test]
fn net_cafe_expiry_messages() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let now = at("2026-12-03 12:00:00");
    let pc = t.w.pc_mut(k).unwrap();
    NetCafe::mark_use(pc, now - TimeDelta::days(183));
    pc.set_ncpoint(40);
    t.step(|w| w.flush_events());
    t.sent(sid);
    t.step(|w| M::check_nc_point_reward(w, k, now));
    let chat = lumeris_map_core::packets::world::actor::chat_public;
    assert_eq!(
        t.sent(sid),
        [chat(0xFFFF_FFFF, "NC Point -40"), chat(0xFFFF_FFFF, "Your Net Cafe Points have expired.")]
    );
}

#[test]
fn recycle_activate() {
    let mut t = tw();
    let (q, mut rx) = DbQueue::channel();
    t.w.db = q;
    let now = at("2026-12-03 12:00:00");
    t.w.server_vars.ints.insert("Recycle_Percent".into(), 0);
    t.step(|w| M::recycle_world_buff_activate(w, now));
    let Ok(DbJob::SaveServerVars(v)) = rx.try_recv() else { panic!("SaveServerVars queued") };
    assert_eq!(v.ints["Recycle_Percent"], 0);
    assert_eq!(v.strs[RecycleWorldBuff::KEY], "2026-12-17 12:00:00");
    assert_eq!(RecycleWorldBuff::factor(&t.w.server_vars, now), 1.5);
    assert_eq!(RecycleWorldBuff::factor(&t.w.server_vars, now + TimeDelta::days(15)), 1.0);
}

fn give_ticket(t: &mut TestWorld, k: ActorKey) {
    let items = &lumeris_db::data::gd().items.items;
    let mut item = items.new_item(TICKET, true);
    item.id = TICKET;
    item.stack = 1;
    t.w.pc_mut(k).unwrap().inventory.add_item(ContainerType::Body, item, items).unwrap();
}

fn secs(h: u32, m: u32, s: u32) -> u32 {
    h * 3600 + m * 60 + s
}

#[test]
fn h10_theater_countdown() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    give_ticket(&mut t, k);
    t.sent(sid);
    t.step(|w| T::theater_tick(w, secs(19, 50, 30)));
    t.step(|w| T::theater_tick(w, secs(19, 51, 30)));
    assert!(t.sent(sid).is_empty());
    t.step(|w| T::theater_tick(w, secs(19, 49, 30)));
    assert_eq!(
        t.sent(sid),
        [
            P::theater_info(P::THEATER_MESSAGE, Some("Welcome to cinema!")),
            P::theater_info(P::THEATER_MOVIE_ADDRESS, Some("http://a/b")),
            P::theater_info(P::THEATER_MESSAGE, Some("Movie will be showed in 10 minutes")),
        ]
    );
    t.step(|w| T::theater_tick(w, secs(19, 58, 30)));
    assert_eq!(
        t.sent(sid),
        [
            P::theater_info(P::THEATER_MESSAGE, Some("Movie will be showed in 1 minutes")),
            P::theater_info(P::THEATER_STOP_BGM, None),
        ]
    );
}

#[test]
fn theater_ticketless_pc_aborts_the_tick() {
    let mut t = tw();
    let (a, _) = t.add_pc(FIXTURE_MAP, 0, 0);
    let (b, kb) = t.add_pc(FIXTURE_MAP, 0, 0);
    give_ticket(&mut t, kb);
    t.sent(a);
    t.sent(b);
    t.step(|w| T::theater_tick(w, secs(19, 49, 30)));
    assert!(t.sent(a).is_empty());
    assert!(t.sent(b).is_empty());
}

#[test]
fn theater_plays_twice_around_the_start() {
    let mut t = tw();
    let (sid, _) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    let play = P::theater_info(P::THEATER_PLAY, Some(""));
    t.step(|w| T::theater_tick(w, secs(19, 59, 30)));
    assert_eq!(t.sent(sid), std::slice::from_ref(&play));
    t.step(|w| T::theater_tick(w, secs(20, 0, 30)));
    assert_eq!(t.sent(sid), [play]);
}

#[test]
fn h13_farm_harvest() {
    let _t = tw();
    let planted = at("2026-11-01 00:00:00");
    let plot = |seed, days: i64| CropPlot {
        seed_item_id: seed,
        planted_time: planted - TimeDelta::days(days),
        growth_seconds: 100,
        ..Default::default()
    };
    let now = planted + TimeDelta::days(7) + TimeDelta::seconds(100);
    let mut ff = FfGarden::default();
    ff.ff_id = 1;
    ff.crop_plots = vec![plot(SEED, 0), plot(SEED, -2), plot(12345, 0)];
    let mut no_ff = FfGarden::default();
    let saves = T::farm_harvest([(&mut ff, "r"), (&mut no_ff, "")], now);
    assert_eq!(ff.harvest_box.get(PRODUCT_A), 1);
    assert_eq!(ff.harvest_box.get(PRODUCT_B), 0);
    assert_eq!(ff.crop_plots.len(), 1, "the 6-day plot stays; the unknown seed is removed without product");
    assert_eq!(ff.farm_harvest_count, 2);
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].ff.farm_harvest_count, 2);
    let mut again = ff.clone();
    assert!(T::farm_harvest([(&mut again, "r")], now).is_empty());
}

#[tokio::test(start_paused = true)]
async fn dungeon_countdown() {
    let mut t = tw();
    let (sid, _) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.sent(sid);
    let id = T::spawn_dungeon_timer(&mut t.w, 1, vec![FIXTURE_MAP], 16);
    t.advance(15_000).await;
    let sent = t.sent(sid);
    assert_eq!(sent.len(), 15);
    assert!(sent[0].ends_with(b"15Second.\0"));
    assert!(sent[14].ends_with(b" 1Second.\0"));
    assert!(t.w.task_active(id));
    t.advance(1_000).await;
    assert!(t.sent(sid).is_empty());
    assert!(!t.w.task_active(id));
}

#[tokio::test(start_paused = true)]
async fn dungeon_non_positive_lifetime_ends() {
    let mut t = tw();
    let id = T::spawn_dungeon_timer(&mut t.w, 1, vec![], 0);
    t.advance(1_000).await;
    assert!(!t.w.task_active(id));
}

fn key(n: u32) -> ActorKey {
    ActorKey { id: ActorId(n), generation: n }
}

#[test]
fn heart_levels_cap_at_3() {
    let mut w = World::new();
    let now = at("2026-12-03 12:00:00");
    let c = key(1);
    assert_eq!(w.heart_open(c, 10102, 3000, now).level_cap, 3);
    let levels: Vec<i32> = [2, 2, 3, 4, 5].iter().map(|&s| w.heart_accept(c, key(s), now)).collect();
    assert_eq!(levels, [1, 1, 2, 3, 3]);
    assert!(w.heart_get(c, now).is_some());
}

#[test]
fn heart_expires() {
    let mut w = World::new();
    let now = at("2026-12-03 12:00:00");
    let c = key(1);
    w.heart_open(c, 10102, 3000, now);
    assert_eq!(w.heart_accept(c, key(2), now + TimeDelta::milliseconds(3001)), -1);
    assert!(w.timed.heart.is_empty());
    assert!(w.heart_close(c).is_none());
}

#[test]
fn heart_level_cap_table() {
    use lumeris_map_core::timed::HeartSession;
    let caps: Vec<i32> = [0, 20, 21, 40, 60, 80, 81].map(HeartSession::level_cap_for).to_vec();
    assert_eq!(caps, [3, 3, 4, 4, 5, 6, 7]);
}

#[test]
fn engage_point_grants() {
    let mut p = pc();
    let day = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap().and_hms_opt(8, 0, 0).unwrap();
    EngagePoint::login_grant(&mut p, day);
    EngagePoint::login_grant(&mut p, day);
    assert_eq!(p.c_int["HeartEP"], 10);
    assert_eq!(p.c_str["HeartEPLoginDay"], "20261203");
    EngagePoint::greet_grant(&mut p, day);
    EngagePoint::greet_grant(&mut p, day);
    assert_eq!(p.c_int["HeartEP"], 11);
    EngagePoint::grant(&mut p, 100);
    assert_eq!(EngagePoint::current(&p), 30);
    EngagePoint::spend(&mut p, 50);
    assert_eq!(p.c_int["HeartEP"], 0);
    M::engage_point_set(&mut p, 500);
    assert_eq!((p.c_int["HeartEP"], EngagePoint::current(&p)), (500, 30));
    assert!(EngagePoint::is_enough(&p, 30) && !EngagePoint::is_enough(&p, 31));
}

#[test]
fn ff_list_paging() {
    let rows = vec![lumeris_db::persist::FfRow::default(); 31];
    assert_eq!(M::ff_list_page(&rows, 0).0.len(), 15);
    assert_eq!(M::ff_list_page(&rows, 2), (&rows[30..31], 3));
    assert_eq!(M::ff_list_page(&rows, 9).0.len(), 0);
    assert_eq!(M::ff_list_page(&[], 0).1, 0);
    assert_eq!(M::ff_list_page(&rows, usize::MAX).0.len(), 0);
}

#[test]
fn expired_window_is_not_resent_or_rearmed() {
    let mut t = tw();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    let long_ago = chrono::Local::now().naive_local() - TimeDelta::hours(2);
    t.step(|w| B::give_speed_boost(w, k, 16001000, 50, 60, long_ago));
    t.sent(sid);
    t.step(|w| lumeris_map_core::timed::on_map_loaded_boosts(w, sid).unwrap());
    assert!(t.sent(sid).is_empty());
}

#[test]
fn wind_guardian_cuts_damage_while_active() {
    let mut t = tw();
    let (_, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    assert_eq!(B::wind_guardian_cut(&t.w, k, 100), 100);
    let now = chrono::Local::now().naive_local();
    t.step(|w| B::give_wind_guardian(w, k, 10060201, 25, 30, now));
    assert_eq!(B::wind_guardian_cut(&t.w, k, 100), 75);
    assert_eq!(B::wind_guardian_cut(&t.w, k, -40), -40);
    t.step(|w| B::give_wind_guardian(w, k, 10060201, 25, 30, now - TimeDelta::hours(1)));
    assert_eq!(B::wind_guardian_cut(&t.w, k, 100), 100);
}
