//! PC tests: login and actor packet vectors, the enter-map sequence, `property_update` and the PC tasks.

use std::sync::Arc;

use lumeris_db::actor::{Actor, ActorPc, ActorUpdate, EventSink, PlayerMode, UpdateEvent};
use lumeris_db::global::{DemForm, PcGender, PcRace, pos_x8to16, pos_y8to16};
use lumeris_db::ids::{ActorId, ActorKey, CharId};
use lumeris_lib::Packet;
use lumeris_lib::outbound::Outbound;
use lumeris_map_core::SessionId;
use lumeris_map_core::db_writer::{DbJob, DbQueue};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::packets::pc as pk;
use lumeris_map_core::pc;
use lumeris_map_core::sched::MapTask;
use lumeris_map_core::session::{Session, SessionState};
use lumeris_map_core::world::{ActorRuntime, HandlerKind, MapActor, World};
use tokio::sync::{Notify, mpsc};

fn hex(s: &str) -> Vec<u8> {
    s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
}

/// Recyclable items: `RECYCLE_10` (10 points each), `RECYCLE_MAX` (i32::MAX points each).
const RECYCLE_10: u32 = 9_000_001;
const RECYCLE_MAX: u32 = 9_000_002;

fn gd() {
    let row = |id: u32, pts: u32| {
        let mut f = vec!["0".to_string(); 180];
        f[0] = id.to_string();
        f[5] = "USE".into();
        f[179] = pts.to_string();
        f.join(",")
    };
    let mut gd = lumeris_db::data::GameData::default();
    let csv = [row(RECYCLE_10, 10), row(RECYCLE_MAX, i32::MAX as u32)].join("\n");
    gd.items.items.add_csv("t.csv", &csv, &Default::default());
    let start = lumeris_db::title::Title { id: 200001, ..Default::default() };
    gd.titles.0.insert(200001, start, lumeris_db::data::Dup::FirstWins);
    lumeris_db::data::install(gd);
}

/// The sample PC: actor 0x10, char 0x2A, "Abc" at 0x80/0x80 of a 256x256 map.
fn sample_pc() -> ActorPc {
    let mut pc = ActorPc::new();
    pc.actor_id = ActorId(0x10);
    pc.char_id = CharId(0x2A);
    pc.name = "Abc".into();
    pc.race = PcRace::Emil;
    pc.form = DemForm::Normal;
    pc.gender = PcGender::Female;
    pc.set_hair_style(5);
    pc.set_hair_color(7);
    pc.set_wig(0xFFFF);
    pc.set_face(3);
    pc.set_tail_style(0);
    pc.set_wing_style(0);
    pc.set_wing_color(0);
    pc.map_id = 10023000;
    pc.x = pos_x8to16(0x80, 256);
    pc.y = pos_y8to16(0x80, 256);
    pc.dir = 90;
    (pc.hp, pc.max_hp, pc.mp, pc.max_mp, pc.sp, pc.max_sp, pc.ep) = (100, 120, 50, 60, 40, 45, 30);
    [pc.str, pc.dex, pc.int, pc.vit, pc.agi, pc.mag] = [8, 7, 6, 5, 4, 3];
    pc.set_gold(1000);
    pc.range = 1;
    pc.online = true;
    pc
}

struct T {
    w: World,
    sid: SessionId,
    k: ActorKey,
    rx: mpsc::Receiver<Vec<u8>>,
}

impl T {
    fn new(pc: ActorPc) -> T {
        gd();
        let mut w = World::new();
        let sid = SessionId(1);
        let k = ActorKey { id: pc.actor_id, generation: 1 };
        let kick = Arc::new(Notify::new());
        let (out, rx) = Outbound::channel(4096, kick.clone());
        let mut s = Session::new(out, kick, None);
        s.state = SessionState::Loading;
        s.pc = Some(k);
        s.char_id = Some(pc.char_id);
        w.sessions.insert(sid, s);
        let mut actor = Actor::Pc(Box::new(pc));
        if let Some(p) = actor.as_pc_mut() {
            p.e = Some(EventSink::new(w.events_tx.clone(), k));
        }
        w.actors.insert(1, MapActor { actor, rt: ActorRuntime::new(k, HandlerKind::Pc(Some(sid))) });
        T { w, sid, k, rx }
    }

    fn sent(&mut self) -> Vec<Vec<u8>> {
        self.w.flush_events();
        std::iter::from_fn(|| self.rx.try_recv().ok()).collect()
    }

    fn ops(&mut self) -> Vec<u16> {
        self.sent().iter().map(|p| u16::from_be_bytes([p[0], p[1]])).collect()
    }

    fn pc(&mut self) -> &mut ActorPc {
        self.w.pc_mut(self.k).unwrap()
    }
}

// --- builder vectors ---

#[test]
fn login_finished() {
    assert_eq!(pk::login_finished(), hex("1B 67 00 00 00 00 00"));
}

/// exp-message 0x0238 for a tamaire gain.
#[test]
fn exp_message_tamaire() {
    assert_eq!(
        pk::exp_message(5, 3, 0, pk::EXP_MESSAGE_TAMAIRE),
        hex("02 38 00 00 00 00 00 00 00 05 00 00 00 00 00 00 00 03 00 00 00 00 00 00 00 00 03")
    );
}

/// H.E.ART tab 0x022D: the set of the job line (race and gender do not matter), at most 5 ids, which the client
/// keeps; a longer list is dropped by the client.
#[test]
fn heart_skill_list() {
    use lumeris_db::global::{JobType, PcJob};
    use lumeris_map_core::combat::skill::heart_skills;
    use lumeris_db::actor::job::job_type;
    let bytes = |job: PcJob| lumeris_map_core::packets::combat::heart_skill_list(heart_skills(job_type(job)));
    assert_eq!(bytes(PcJob::NOVICE), hex("02 2D 03 27 74 27 76 27 75"));
    assert_eq!(bytes(PcJob::JOKER), hex("02 2D 03 27 74 27 76 27 75"));
    assert_eq!(bytes(PcJob::BREEDER), hex("02 2D 03 27 74 27 76 27 75"));
    for j in [PcJob::SWORDMAN, PcJob::GLADIATOR, PcJob::KNIGHT, PcJob::ASSASSIN, PcJob::HAWKEYE] {
        assert_eq!(bytes(j), hex("02 2D 04 27 74 27 76 27 77 27 78"), "{j:?}");
    }
    for j in [PcJob::WIZARD, PcJob::ASTRALIST, PcJob::CARDINAL, PcJob::WARLOCK, PcJob::SOULTAKER] {
        assert_eq!(bytes(j), hex("02 2D 04 27 74 27 76 27 79 27 7A"), "{j:?}");
    }
    for j in [PcJob::TATARABE, PcJob::HARVEST, PcJob::STRIDER, PcJob::MERCHANT, PcJob::ROYALDEALER] {
        assert_eq!(bytes(j), hex("02 2D 04 27 74 27 76 27 7B 27 7D"), "{j:?}");
    }
    for t in [JobType::Novice, JobType::Fighter, JobType::SpellUser, JobType::BackPacker, JobType::None] {
        assert!(heart_skills(t).len() <= 5 && !heart_skills(t).contains(&10108), "{t:?}");
    }
}

/// The player info starts with the H.E.ART list, so a job change refreshes the tab.
#[test]
fn player_info_sends_job_heart_list() {
    let mut pc = sample_pc();
    pc.job = lumeris_db::global::PcJob::WIZARD;
    let mut t = T::new(pc);
    t.sent();
    pc::info::send_player_info(&mut t.w, t.sid);
    assert_eq!(t.sent()[0], hex("02 2D 04 27 74 27 76 27 79 27 7A"));
}

#[test]
fn stats_break() {
    assert_eq!(pk::stats_break(), hex("02 5D 3F"));
}

#[test]
fn raw_0x122a() {
    assert_eq!(pk::map_change_done(), hex("12 2A 00"));
}

#[test]
fn raw_face_view_0x1cf3() {
    assert_eq!(pk::face_view(), hex("1C F3 00"));
}

#[test]
fn gold_update_1000() {
    assert_eq!(pk::gold_update(1000), hex("09 EC 00 00 00 00 00 00 03 E8"));
}

#[test]
fn max_hpmpsp_a0x10_120_60_45_ep30() {
    let want =
        hex("02 21 00 00 00 10 03 00 00 00 00 00 00 00 78 00 00 00 00 00 00 00 3C 00 00 00 00 00 00 00 2D 00 00 00 1E");
    assert_eq!(pk::max_hpmpsp(0x10, [120, 60, 45, 30]), want);
}

#[test]
fn hpmpsp_a0x10_100_50_40_ep30() {
    let want =
        hex("02 1C 00 00 00 10 03 00 00 00 00 00 00 00 64 00 00 00 00 00 00 00 32 00 00 00 00 00 00 00 28 00 00 00 1E");
    assert_eq!(pk::hpmpsp(0x10, [100, 50, 40, 30]), want);
}

#[test]
fn actor_speed_a0x10_410() {
    assert_eq!(pk::actor_speed(0x10, 410), hex("12 39 00 00 00 10 01 9A"));
}

#[test]
fn actor_mode_a0x10_normal() {
    assert_eq!(pk::actor_mode(0x10, PlayerMode::Normal), hex("0F A7 00 00 00 10 00 00 00 02 00 00 00 00"));
}

#[test]
fn chat_expression_a0x10_4_loop() {
    assert_eq!(pk::chat_expression(0x10, 4, 1), hex("1D 0C 00 00 00 10 04 01 00"));
}

#[test]
fn player_status_base_rev_bonus() {
    let want = hex(
        "02 12 08 00 08 00 07 00 06 00 05 00 04 00 03 00 00 00 00 08 00 01 00 00 00 00 00 01 00 01 00 00 00 00 00 00 \
         08 00 02 00 02 00 01 00 01 00 01 00 01 00 00 00 00",
    );
    assert_eq!(pk::player_status([8, 7, 6, 5, 4, 3], [1, 0, 0, 1, 1, 0], [2, 2, 1, 1, 1, 1]), want);
}

#[test]
fn capacity_10_20_2000_3000() {
    assert_eq!(pk::capacity(10, 20, 2000, 3000), hex("02 30 00 00 00 0A 00 00 00 14 00 00 07 D0 00 00 0B B8"));
}

#[test]
fn job_novice_no_joint() {
    assert_eq!(pk::player_job(0, None, 0), hex("02 44 00 00 00 00 00 00 00 00 00 00"));
}

#[test]
fn level_lv10_jl1_5_sp3_skp1() {
    let l =
        pk::LevelInfo { level: 10, job_levels: [5, 0, 0, 0], dual: None, stats_point: 3, skill_points: [1, 0, 0, 0] };
    assert_eq!(pk::player_level(&l), hex("02 3A 0A 05 00 00 00 00 00 00 03 00 01 00 00 00 00 00 00"));
}

#[test]
fn exp_500_250_wrp0() {
    let want = hex("02 35 00 00 01 F4 00 00 00 FA 01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00");
    assert_eq!(pk::player_exp(500, 250, 0), want);
}

#[test]
fn expoint_bytes() {
    assert_eq!(pk::expoint(0, 3, 0), hex("06 95 00 00 00 03 00 00 00 00 00 00 00"));
}

#[test]
fn change_map_10023000_x80_y80_d90() {
    let want = hex("11 FD 00 98 F0 58 80 80 02 04 FF FF 00 00 00 00 00");
    assert_eq!(pk::change_map(10023000, 0x80, 0x80, 2, None, false), want);
}

#[test]
fn show_dailystamp_1() {
    assert_eq!(pk::show_daily_stamp(1), hex("1F 72 01"));
}

#[test]
fn change_bgm_1100_loop50_vol100() {
    assert_eq!(pk::change_bgm(1100, 50, 100), hex("05 EC 00 00 04 4C 32 00 00 00 00 64"));
}

#[test]
fn item_equip_range_1() {
    assert_eq!(pk::item_equip_range(1), hex("09 E8 FF FF FF FF FF 01 00 00 00 01"));
}

#[test]
fn player_info_sample() {
    let want = hex(
        "01 FF 00 00 00 10 00 00 00 2A 00 00 00 01 00 04 41 62 63 00 00 00 01 00 05 07 FF FF FF 00 03 00 00 00 00 00
         98 F0 58 80 80 02 00 00 00 64 00 00 00 78 00 00 00 32 00 00 00 3C 00 00 00 28 00 00 00 2D 00 00 00 1E 00 00
         00 00 00 00 08 00 08 00 07 00 06 00 05 00 04 00 03 00 64 00 64 14 00 00 00 00 00 00 00 00 00 00 00 00 00 00
         00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 FF FF FF FF FF 00 00 00
         00 00 00 03 E8 00 00 00 00 00 00 00 00 00 0E 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
         00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 03
         00 00 00 00 00 00 03 00 00 00 00 00 00 03 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00
         02 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 00 00 00 0F 00 00 00 00 00 00 00 02 04 36 04 00 00 00 00 00
         00 00 00 00 00 00 00 00 00 00 00",
    );
    assert_eq!(want.len(), 299);
    gd();
    let cx = pk::info::PlayerInfoCtx { width: 256, height: 256, possession_is_item: false, ride_pet: false };
    assert_eq!(pk::info::player_info(&sample_pc(), cx, &lumeris_db::data::gd().items.items), want);
}

// --- parse vectors and the prefix test ---

#[test]
fn parse_char_slot_slot2() {
    assert_eq!(pc::char_slot::parse_char_slot(&mut Packet::from_data(hex("01 FD 00 00 00 00 02"))), Ok(2));
}

#[test]
fn parse_stats_up_str3() {
    let mut p = Packet::from_data(hex("02 08 00 00 03 00 00 00 00 00 00 00 00 00 00"));
    assert_eq!(pc::actor::parse_stats(&mut p), Ok([3, 0, 0, 0, 0, 0]));
}

/// Every strict prefix of a valid packet is a short read (an `Err`), never a panic.
#[test]
fn parsers_reject_every_prefix() {
    fn each_prefix(full: &str, f: impl Fn(&mut Packet) -> bool) {
        let full = hex(full);
        for n in 0..full.len() {
            assert!(!f(&mut Packet::from_data(full[..n].to_vec())), "prefix {n} accepted");
        }
        assert!(f(&mut Packet::from_data(full)));
    }
    each_prefix("01 FD 00 00 00 00 02", |p| pc::char_slot::parse_char_slot(p).is_ok());
    each_prefix("02 08 00 00 03 00 00 00 00 00 00 00 00 00 00", |p| pc::actor::parse_stats(p).is_ok());
    each_prefix("24 18 00 00 00 00 01 00 00 00 02 00 00 00 03 00 00 00 04", |p| pc::actor::parse_set_title(p).is_ok());
    each_prefix("02 BE 00 00 00 01 00 00 00 02 02 00 0A 00 0B", |p| pc::job::parse_npc_job_switch(p).is_ok());
    each_prefix("22 76 02 00 00 00 01 00 00 00 02 02 00 05 00 06", |p| pc::activity::parse_recycle_submit(p).is_some());
}

#[test]
fn parse_recycle_submit_pairs_and_caps() {
    let mut p = Packet::from_data(hex("22 76 02 00 00 00 01 00 00 00 02 01 00 05"));
    assert_eq!(pc::activity::parse_recycle_submit(&mut p), Some((vec![1, 2], vec![5])));
    // 0xFD marker with a count over 100, and the unknown 0xFE marker: not handled.
    assert_eq!(pc::activity::parse_recycle_submit(&mut Packet::from_data(hex("22 76 FD 00 00 00 65"))), None);
    assert_eq!(pc::activity::parse_recycle_submit(&mut Packet::from_data(hex("22 76 FE"))), None);
}

// --- quirks ---

/// intentional: ids 128, 192, … land on index 0 with mask 0.
#[test]
fn title_page_math() {
    assert_eq!(pc::actor::title_page(1), (1, 1));
    assert_eq!(pc::actor::title_page(64), (1, 1 << 63));
    assert_eq!(pc::actor::title_page(65), (2, 1));
    assert_eq!(pc::actor::title_page(128), (3, 0));
}

/// Unlocking sets the owned and new bits once; `check_title` then sees it, and ids without a bit stay locked.
#[test]
fn unlock_title_sets_owned_and_new_bits_once() {
    let mut pc = ActorPc::new();
    assert!(pc::actor::unlock_title(&mut pc, 29));
    assert_eq!(pc::actor::check_title(&pc, 29), Some(true));
    assert_eq!(pc.a_str["称号记录1"], (1u64 << 28).to_string());
    assert_eq!(pc.a_str["N称号记录1"], (1u64 << 28).to_string());
    assert!(!pc::actor::unlock_title(&mut pc, 29), "a second unlock changes nothing");
    assert!(pc::actor::unlock_title(&mut pc, 65));
    assert_eq!(pc.a_str["称号记录2"], "1");
    assert!(!pc::actor::unlock_title(&mut pc, 128), "no bit");
    assert!(!pc::actor::unlock_title(&mut pc, 100001), "event titles have no bit");
}

/// security: the compound mask is the level's own page byte, shifted in u64, so lv 5 gets byte 4 and not byte 0.
#[test]
fn compound_mask_is_the_level_byte() {
    assert_eq!(pc::actor::compound_mask(1), 0xFF);
    assert_eq!(pc::actor::compound_mask(2), 0xFF00);
    assert_eq!(pc::actor::compound_mask(4), 0xFF00_0000);
    assert_eq!(pc::actor::compound_mask(5), 0xFF_0000_0000);
    assert_eq!(pc::actor::compound_mask(8), 0xFF00_0000_0000_0000);
    assert_eq!(pc::actor::compound_mask(9), 0);
}

/// `rnd(0, 31)` is inclusive, so case 31 (motion 2139) is drawn.
#[test]
fn greet_table_reaches_case_31() {
    assert_eq!(pc::actor::GREET_TABLE.len(), 32);
    assert_eq!(pc::actor::GREET_TABLE[31], (2139, 0));
}

// --- handlers ---

#[test]
fn stats_up_sends_one_level_per_point_then_trailer() {
    let mut t = T::new(sample_pc());
    // str 8 and 9 cost 2 points each (ceil((stat+1)/6)): 4 points buy 2 of the 3 asked.
    t.pc().set_stats_point(4);
    t.sent();
    let mut p = Packet::from_data(hex("02 08 00 00 03 00 00 00 00 00 00 00 00 00 00"));
    pc::actor::on_stats_up(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().str, 10);
    assert_eq!(t.pc().stats_point(), 0);
    let ops = t.ops();
    assert_eq!(&ops[..2], &[0x023A, 0x023A]);
    assert_eq!(ops.last(), Some(&0x023A));
}

/// security: a stat stops at 100; the Status Limit Breakthrough bit for that stat moves its cap to 120.
#[test]
fn stats_up_stops_at_the_stat_cap() {
    let mut t = T::new(sample_pc());
    t.pc().race = lumeris_db::global::PcRace::Emil;
    t.pc().str = 100;
    t.pc().set_stats_point(1000);
    let up = || Packet::from_data(hex("02 08 00 00 03 00 00 00 00 00 00 00 00 00 00"));
    pc::actor::on_stats_up(&mut t.w, t.sid, &mut up()).unwrap();
    assert_eq!((t.pc().str, t.pc().stats_point()), (100, 1000));
    t.pc().c_int[pc::actor::STAT_LIMIT_BREAK] = 1;
    t.pc().str = 119;
    pc::actor::on_stats_up(&mut t.w, t.sid, &mut up()).unwrap();
    assert_eq!(t.pc().str, 120);
}

#[test]
fn stats_pre_calc_restores_stats_and_vitals() {
    let mut t = T::new(sample_pc());
    let mut p = Packet::from_data(hex("02 58 00 00 63 00 01 00 01 00 01 00 01 00 01"));
    pc::actor::on_stats_pre_calc(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!((t.pc().str, t.pc().dex, t.pc().hp), (8, 7, 100));
    // the handler runs `calc_status` twice (temp stats, restore); each sends player-elements 0x0223.
    assert_eq!(t.ops(), [0x0223, 0x0223, 0x0259]);
}

#[test]
fn set_option_bits_clear_flags() {
    let mut t = T::new(sample_pc());
    let mut p = Packet::from_data(hex("1A 5E 00 00 01 01"));
    pc::actor::on_player_set_option(&mut t.w, t.sid, &mut p).unwrap();
    let pc = t.pc();
    assert!(!pc.can_trade && !pc.can_mentor && pc.can_party && pc.can_friend);
    assert_eq!((pc.c_int["canTrade"], pc.c_int["canParty"]), (0, 1));
}

#[test]
fn daily_stamp_saturates_at_10() {
    let mut t = T::new(sample_pc());
    t.pc().a_int["DailyStamp"] = 10;
    pc::actor::on_player_open_daily_stamp(&mut t.w, t.sid, &mut Packet::from_data(hex("1F 73"))).unwrap();
    assert_eq!(t.pc().a_int["DailyStamp"], 10);
    // then event 19230001 runs (the unknown-event sequence without scripts loaded)
    assert_eq!(t.ops()[..3], [0x05F2, 0x1F72, 0x1F75]);
    pc::actor::on_player_open_daily_stamp(&mut t.w, t.sid, &mut Packet::from_data(hex("1F 73"))).unwrap();
    assert_eq!(t.sent(), [pk::npc_play_sound(3501, 0, 100, 50), pk::npc_daily_stamp(10, 1)]);
}

#[test]
fn face_change_unknown_face_dropped() {
    let mut t = T::new(sample_pc());
    let mut p = Packet::from_data(hex("1C F4 00 00 00 05 00 07"));
    pc::actor::on_player_face_change(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().face(), 3);
    assert!(t.sent().is_empty());
}

#[test]
fn expansion_without_ff() {
    let mut t = T::new(sample_pc());
    pc::expansion::on_expansion_window_open(&mut t.w, t.sid, &mut Packet::from_data(hex("20 AE"))).unwrap();
    pc::expansion::on_set_expansion(&mut t.w, t.sid, &mut Packet::from_data(hex("20 A8 00 00 00 02"))).unwrap();
    assert_eq!(t.sent(), [hex("20 97 FF"), hex("20 B3 FF FF FF FF")]);
}

#[test]
fn expansion_purchase_steps() {
    let mut ff = lumeris_db::econ::garden::FfGarden::default();
    (ff.expand_point, ff.attraction_expand_steps) = (2600, 7);
    let ok = pc::expansion::purchase(Some(&mut ff), 1).unwrap();
    assert_eq!((ff.expand_point, ff.attraction_expand_steps), (100, 8));
    assert_eq!(ok[0], hex("20 A9 00 00 00 00"));
    assert_eq!(ok[1], pk::ff_expand_point(100));
    let cap = ff.max_attraction_count();
    assert_eq!(ok[2], pk::expansion_window(0, 1, 8, cap, 0), "max reached: no next cost");
    assert_eq!(pc::expansion::purchase(Some(&mut ff), 1), Err(hex("20 A9 FF FF FF FE")));
    ff.furniture_expand_steps = 0;
    assert_eq!(pc::expansion::purchase(Some(&mut ff), 2), Err(hex("20 B3 FF FF FF FD")));
}

#[test]
fn recycle_request_and_invalid_submit() {
    let mut t = T::new(sample_pc());
    t.w.server_vars.ints.insert("Recycle_Percent".into(), 42);
    t.pc().c_int["PC_Recycle_P"] = 7;
    pc::activity::on_activity_recycle_request(&mut t.w, t.sid, &mut Packet::from_data(hex("22 6A"))).unwrap();
    let mut p = Packet::from_data(hex("22 76 01 00 00 00 09 01 00 01"));
    pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.sent(), [pk::recycle_window(42, 7)], "no delivery window open");
    open_delivery(&mut t);
    pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.sent(), [pk::recycle_delivery_result(0xFE, 42, 7)]);
}

fn open_delivery(t: &mut T) {
    pc::activity::open_recycle_delivery(&mut t.w, t.sid);
    t.sent();
}

/// security: a submit needs the delivery window a script opened, and the window takes at most 100 entries.
#[test]
fn recycle_needs_window_and_cap() {
    let mut t = T::new(sample_pc());
    let slot = give(&mut t, RECYCLE_10, 200);
    pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut submit(&[slot], &[1])).unwrap();
    assert_eq!(t.pc().c_int["PC_Recycle_P"], 0, "no window");
    open_delivery(&mut t);
    for _ in 0..100 {
        pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut submit(&[slot], &[1])).unwrap();
    }
    pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut submit(&[slot], &[1])).unwrap();
    assert_eq!(t.pc().c_int["PC_Recycle_P"], 1000, "the 101st entry is refused");
}

/// security: a worn item is not recycled (deleting it would skip the unequip cleanup and keep its skills).
#[test]
fn recycle_refuses_worn_item() {
    let mut t = T::new(sample_pc());
    let items = &lumeris_db::data::gd().items.items;
    let mut item = items.new_item(RECYCLE_10, true);
    item.stack = 1;
    let slot = t.pc().inventory.add_item(lumeris_db::item::ContainerType::RightHand, item, items).unwrap().slot;
    open_delivery(&mut t);
    pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut submit(&[slot], &[1])).unwrap();
    assert_eq!(t.sent(), [pk::recycle_delivery_result(0xFE, 0, 0)]);
    assert!(t.pc().inventory.get_item(slot).is_some());
}

fn give(t: &mut T, id: u32, stack: u16) -> u32 {
    let items = &lumeris_db::data::gd().items.items;
    let mut item = items.new_item(id, true);
    item.stack = stack;
    t.pc().inventory.add_item(lumeris_db::item::ContainerType::Body, item, items).unwrap().slot
}

fn submit(slots: &[u32], counts: &[u16]) -> Packet {
    let mut d = vec![0x22, 0x76, slots.len() as u8];
    slots.iter().for_each(|s| d.extend(s.to_be_bytes()));
    d.push(counts.len() as u8);
    counts.iter().for_each(|c| d.extend(c.to_be_bytes()));
    Packet::from_data(d)
}

#[test]
fn recycle_repeated_slot_is_rejected() {
    let mut t = T::new(sample_pc());
    open_delivery(&mut t);
    let slot = give(&mut t, RECYCLE_10, 5);
    pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut submit(&[slot, slot], &[5, 5])).unwrap();
    assert_eq!(t.sent(), [pk::recycle_delivery_result(0xFE, 0, 0)]);
    assert_eq!(t.pc().c_int["PC_Recycle_P"], 0);
}

#[test]
fn recycle_overflow_is_rejected() {
    let mut t = T::new(sample_pc());
    open_delivery(&mut t);
    let slot = give(&mut t, RECYCLE_MAX, 2);
    pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut submit(&[slot], &[2])).unwrap();
    assert_eq!(t.sent(), [pk::recycle_delivery_result(0xFE, 0, 0)]);
    assert_eq!(t.pc().c_int["PC_Recycle_P"], 0);
}

#[test]
fn recycle_credits_only_removed_items() {
    let mut t = T::new(sample_pc());
    open_delivery(&mut t);
    let slot = give(&mut t, RECYCLE_10, 5);
    let stack = |t: &mut T| t.pc().inventory.get_item(slot).map_or(0, |it| it.stack);
    let before = stack(&mut t);
    pc::activity::on_activity_recycle_delivery_submit(&mut t.w, t.sid, &mut submit(&[slot], &[3])).unwrap();
    let removed = i32::from(before - stack(&mut t));
    assert_eq!(t.pc().c_int["PC_Recycle_P"], 10 * removed);
}

#[test]
fn set_title_requires_owned_ids() {
    let mut t = T::new(sample_pc());
    t.pc().a_str["称号记录1"] = (1u64 << 4).to_string(); // title 5 unlocked
    let set = |t: &mut T, ids: [u32; 4]| {
        let mut d = vec![0x24, 0x18, 0];
        ids.iter().for_each(|i| d.extend(i.to_be_bytes()));
        pc::actor::on_player_set_title(&mut t.w, t.sid, &mut Packet::from_data(d)).unwrap();
        ["Title_Subject", "Title_Conjunction", "Title_Predicate", "Title_Combat"].map(|k| t.pc().a_int[k])
    };
    assert_eq!(set(&mut t, [6, 0, 0, 0]), [0; 4], "locked title below 100000");
    assert_eq!(set(&mut t, [0, 6, 0, 0]), [0; 4], "conjunction is checked");
    assert_eq!(set(&mut t, [0, 0, 0, 100005]), [0; 4], "unknown id above 100000");
    assert_eq!(set(&mut t, [100003, 0, 0, 0]), [0; 4], "event title nothing grants");
    assert_eq!(set(&mut t, [0, 0, 0, 300000]), [0; 4], "unknown starting title");
    assert_eq!(set(&mut t, [5, 0, 200001, 0]), [5, 0, 200001, 0]);
}

// --- enter-map sequence ---

#[test]
fn enter_map_sequence() {
    let mut t = T::new(sample_pc());
    t.sent();
    pc::map_loaded::on_map_loaded(&mut t.w, t.sid, &mut Packet::from_data(hex("11 FE"))).unwrap();
    let sent = t.sent();
    let ops: Vec<u16> = sent.iter().map(|p| u16::from_be_bytes([p[0], p[1]])).collect();
    // stamp x2, title list, WRP ranking; the player info (skill list after the job, no CL for a non-DEM,
    // dual-job info and skills last); then login-finished, speed, daily stamp icon.
    let player_info = [
        0x022D, 0x025D, 0x09EC, 0x0221, 0x021C, 0x0212, 0x09E8, 0x0217, 0x0230, 0x0244, 0x0226, 0x0226, 0x022E, 0x022F,
        0x023A, 0x0235, 0x0FA7, 0x1D06, 0x1CE8, 0x0695, 0x22D4, 0x22D2,
    ];
    // first `calc_status` -> player-elements, then the buff packet
    // + the equipment 0x09E9 after 0x0223 (item), quest-point 0x196E after 0x157C (quest), and the bond list after
    // the player info (social).
    // the player info starts with `heart_skill_list` 0x022D.
    let mut want = vec![0x0223, 0x09E9, 0x157C, 0x196E, 0x1BBC, 0x1BBC, 0x2549, 0x0236];
    want.extend(player_info);
    want.extend([0x1FEA, 0x1FEA, 0x1FEA, 0x1FEA, 0x1FEC, 0x1B67, 0x1239, 0x1F72]);
    assert_eq!(ops, want, "{ops:04X?}");
    assert_eq!(sent[sent.len() - 3], pk::login_finished());
    assert_eq!(sent[sent.len() - 2], pk::actor_speed(0x10, 410));
    assert_eq!(sent[sent.len() - 1], pk::show_daily_stamp(1));
    assert_eq!(t.w.session(t.sid).unwrap().state, SessionState::Loaded);
    let tasks = &t.w.actor_rt(t.k).unwrap().tasks;
    assert!(tasks.contains_key("AutoSave") && !tasks.contains_key("CityRecover"));
}

// --- property_update per UpdateEvent ---

fn post(t: &mut T, event: UpdateEvent, para: i32) -> Vec<u16> {
    t.sent();
    t.w.events_tx.send(ActorUpdate { actor: t.k, event, para }).unwrap();
    t.ops()
}

#[test]
fn property_update_each_event() {
    let mut t = T::new(sample_pc());
    assert_eq!(post(&mut t, UpdateEvent::Gold, 0), [0x09EC]);
    assert_eq!(post(&mut t, UpdateEvent::StatPoint, 0), [0x023A]);
    assert_eq!(post(&mut t, UpdateEvent::ECoin, 5).first(), Some(&0x0235));
    assert_eq!(post(&mut t, UpdateEvent::Ep, 0), [0x0221, 0x021C]);
    let level = post(&mut t, UpdateEvent::Level, 0);
    assert_eq!(level[..3], [0x0223, 0x022D, 0x025D]);
    for e in [UpdateEvent::Cp, UpdateEvent::NcPoint, UpdateEvent::Wrp, UpdateEvent::VcashPoint, UpdateEvent::EventTitle]
    {
        assert!(post(&mut t, e, 0).is_empty(), "{e:?}");
    }
    // Text events: the system texts (0x03E9) are tested with the chat code and filtered out here.
    let no_text = |v: Vec<u16>| v.into_iter().filter(|&o| o != 0x03E9).collect::<Vec<_>>();
    for (e, want) in [
        (UpdateEvent::Cp, &[][..]),
        (UpdateEvent::NcPoint, &[]),
        (UpdateEvent::Wrp, &[0x0235]),
        (UpdateEvent::Ep, &[0x0221, 0x021C]),
    ] {
        assert_eq!(no_text(post(&mut t, e, 3)), want, "{e:?}");
    }
    // Broadcast events reach self only through the map's PC arms.
    assert!(post(&mut t, UpdateEvent::Speed, 0).iter().all(|&o| o == 0x1239));
    assert!(post(&mut t, UpdateEvent::Mode, 0).iter().all(|&o| o == 0x0FA7));
    assert!(post(&mut t, UpdateEvent::CharInfo, 0).iter().all(|o| [0x020D, 0x1AD1, 0x1D0C, 0x1D06].contains(o)));
}

#[test]
fn property_update_without_session_is_dropped() {
    let mut t = T::new(sample_pc());
    t.w.actor_rt_mut(t.k).unwrap().handler = HandlerKind::Pc(None);
    assert!(post(&mut t, UpdateEvent::Gold, 0).is_empty());
}

// --- PC tasks (the scheduler is tested on its own; each body runs once through `call`) ---

fn run<M: MapTask>(t: &mut T, f: fn(ActorKey) -> M) {
    let mut task = f(t.k);
    task.call(&mut t.w, TaskId::default()).unwrap();
}

#[test]
fn task_city_recover_heals_by_formula() {
    let mut t = T::new(sample_pc());
    t.pc().hp = 10;
    run(&mut t, |k| pc::tasks::CityRecover { pc: k });
    // 120 * (100 + 5/3) / 2000 = 6; mp 60 * (100 + 3/3) / 2000 = 3; sp 45 * (100 + 11/6) / 2000 = 2
    assert_eq!([t.pc().hp, t.pc().mp, t.pc().sp], [16, 53, 42]);
}

#[test]
fn task_city_recover_full_does_nothing() {
    let mut pc = sample_pc();
    (pc.hp, pc.mp, pc.sp) = (120, 60, 45);
    let mut t = T::new(pc);
    run(&mut t, |k| pc::tasks::CityRecover { pc: k });
    assert_eq!(t.pc().hp, 120);
}

#[test]
fn task_city_down_floors_at_1() {
    let mut t = T::new(sample_pc());
    run(&mut t, |k| pc::tasks::CityDown { pc: k });
    assert_eq!(t.pc().hp, 95);
    t.pc().hp = 5;
    run(&mut t, |k| pc::tasks::CityDown { pc: k });
    assert_eq!(t.pc().hp, 1);
}

#[test]
fn task_regeneration_ten_percent_clamped() {
    let mut t = T::new(sample_pc());
    run(&mut t, |k| pc::tasks::Regeneration { pc: k });
    assert_eq!([t.pc().hp, t.pc().mp, t.pc().sp], [112, 56, 44]);
    run(&mut t, |k| pc::tasks::Regeneration { pc: k });
    assert_eq!([t.pc().hp, t.pc().mp, t.pc().sp], [120, 60, 45]);
}

#[test]
fn task_regeneration_knight_east_removes_itself() {
    let mut t = T::new(sample_pc());
    pc::tasks::add(&mut t.w, t.k, pc::tasks::REGENERATION, Box::new(pc::tasks::Regeneration { pc: t.k }));
    t.pc().set_mode(PlayerMode::KnightEast);
    run(&mut t, |k| pc::tasks::Regeneration { pc: k });
    assert!(!t.w.actor_rt(t.k).unwrap().tasks.contains_key("Regeneration"));
    assert_eq!(t.pc().hp, 112, "the body still runs once");
}

#[test]
fn task_auto_save_pushes_items_save() {
    let mut t = T::new(sample_pc());
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    t.w.db = DbQueue::new(tx);
    run(&mut t, |k| pc::tasks::AutoSave { pc: k });
    assert!(matches!(rx.try_recv(), Ok(DbJob::SaveChar(..))));
    t.pc().online = false;
    run(&mut t, |k| pc::tasks::AutoSave { pc: k });
    assert!(rx.try_recv().is_err());
}

#[test]
fn task_recover_registers_and_revives_dead_flag() {
    let mut t = T::new(sample_pc());
    t.pc().buff.set(lumeris_db::buff::BuffFlag::Dead, true);
    run(&mut t, |k| pc::tasks::Recover { pc: k });
    assert!(!t.pc().buff.test(lumeris_db::buff::BuffFlag::Dead));
    assert!(t.w.actor_rt(t.k).unwrap().tasks.contains_key("Recover"));
}

#[test]
fn task_recover_dead_pc_removes_itself() {
    let mut pc = sample_pc();
    pc.hp = 0;
    let mut t = T::new(pc);
    run(&mut t, |k| pc::tasks::Recover { pc: k });
    assert!(!t.w.actor_rt(t.k).unwrap().tasks.contains_key("Recover"));
}

/// intentional: the ping timeout never fires; the daily-login counters advance and Recover is re-armed.
#[test]
fn task_ping_never_times_out() {
    let mut t = T::new(sample_pc());
    t.w.session_mut(t.sid).unwrap().last_ping = tokio::time::Instant::now() - std::time::Duration::from_secs(600);
    run(&mut t, |k| pc::tasks::Ping { pc: k });
    assert_eq!(t.pc().a_int["AccumulatedOnlineTime10sPlus1"], 1);
    assert!(t.w.actor_rt(t.k).unwrap().tasks.contains_key("Recover"));
    let kick = t.w.session(t.sid).unwrap().kick.clone();
    assert!(futures::FutureExt::now_or_never(kick.notified()).is_none());
}

/// security: a level needs all 8 of its pages; one page does not compound level 1.
#[test]
fn ano_compound_needs_full_page_set() {
    let mut t = T::new(sample_pc());
    pc::actor::unlock_another(t.pc());
    let d = lumeris_db::actor::AnotherDetail { lv: 0, value: 1 };
    t.pc().another_papers.insert(3, d);
    let mut p = Packet::from_data(hex("23 A8 00 03 00 00 00 00"));
    pc::actor::on_ano_paper_compound(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().another_papers[&3].lv, 0);
    t.pc().another_papers.get_mut(&3).unwrap().value = 0xFF;
    let mut p = Packet::from_data(hex("23 A8 00 03 00 00 00 00"));
    pc::actor::on_ano_paper_compound(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().another_papers[&3].lv, 1);
}

#[test]
fn lab_points_cap_and_card_packet() {
    let mut p = ActorPc::new();
    assert_eq!(p.add_lab_points(250), 250);
    assert_eq!(p.add_lab_points(u32::MAX), 4999); // Part-timer cap
    p.c_int["LabClass"] = 3;
    assert_eq!(p.add_lab_points(20_000), 19999); // Ruin Diver cap
    // 0x060A, open=1, points 100, cap 4999, "Part-timer" as a length-prefixed NUL-ended string
    let mut want = hex("06 0A 00 00 00 01 00 00 00 64 00 00 13 87 0B");
    want.extend_from_slice(b"Part-timer\0");
    assert_eq!(pk::lab_card(100, 4999, "Part-timer"), want);
}

/// security: an unfinished page cannot be worn, and a second change waits out the 1-minute cooldown.
#[test]
fn ano_equip_needs_finished_page_and_cooldown() {
    let mut t = T::new(sample_pc());
    pc::actor::unlock_another(t.pc());
    t.pc().another_papers.insert(3, lumeris_db::actor::AnotherDetail { lv: 0, value: 0 });
    t.pc().another_papers.insert(4, lumeris_db::actor::AnotherDetail { lv: 1, value: 0xFF });
    let equip = |t: &mut T, id: u8| {
        let mut p = Packet::from_data(hex(&format!("23 AA 00 {id:02X}")));
        pc::actor::on_ano_paper_equip(&mut t.w, t.sid, &mut p).unwrap();
        t.pc().using_paper_id
    };
    assert_eq!(equip(&mut t, 3), 0, "level 0 page");
    assert_eq!(equip(&mut t, 4), 4);
    let mut p = Packet::from_data(hex("23 AC"));
    pc::actor::on_ano_paper_take_off(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().using_paper_id, 4, "take-off inside the cooldown");
    let back = tokio::time::Instant::now() - pc::actor::PAPER_CHANGE_COOLDOWN;
    t.w.session_mut(t.sid).unwrap().player.paper_change_stamp = Some(back);
    let mut p = Packet::from_data(hex("23 AC"));
    pc::actor::on_ano_paper_take_off(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().using_paper_id, 0);
}

/// security: before the Another Book is unlocked every Another packet is ignored.
#[test]
fn ano_packets_ignored_before_unlock() {
    let mut t = T::new(sample_pc());
    assert!(!pc::actor::another_unlocked(t.pc()));
    t.pc().another_papers.insert(4, lumeris_db::actor::AnotherDetail { lv: 1, value: 0xFF });
    let mut p = Packet::from_data(hex("23 AA 00 04"));
    pc::actor::on_ano_paper_equip(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().using_paper_id, 0);
    t.pc().another_papers.get_mut(&4).unwrap().value = 0xFFFF;
    let mut p = Packet::from_data(hex("23 A8 00 04 00 00 00 00"));
    pc::actor::on_ano_paper_compound(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().another_papers[&4].lv, 1);
    pc::actor::unlock_another(t.pc());
    assert!(pc::actor::another_unlocked(t.pc()));
    let mut p = Packet::from_data(hex("23 AA 00 04"));
    pc::actor::on_ano_paper_equip(&mut t.w, t.sid, &mut p).unwrap();
    assert_eq!(t.pc().using_paper_id, 4);
}
