//! Status calculation vectors (stats, HP/MP/SP, attack and defence, item and enhance bonuses), including the
//! intentional rounding quirks and the enhance-level clamp.

use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::global::{PcJob, PcRace};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::{Item, ItemTables};
use lumeris_db::status::AdditionObj;
use lumeris_map_core::status_calc::{self as sf, Env, RidePet, stats};
use lumeris_map_core::world::{ActorRuntime, HandlerKind, MapActor, World};

#[derive(Debug)]
struct Flag;
impl AdditionObj for Flag {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Level 1 NOVICE, job level 1, no joint job, all six stats 5 except as given, no bonuses.
fn novice() -> ActorPc {
    let mut pc = ActorPc::new();
    (pc.str, pc.dex, pc.int, pc.vit, pc.agi, pc.mag) = (5, 5, 5, 5, 5, 5);
    pc.set_level(1);
    pc.set_job_level1(1);
    pc.job = PcJob::NOVICE;
    pc.job_joint = PcJob::NONE;
    pc
}

fn add(pc: &mut ActorPc, name: &str) {
    pc.status.additions.insert(name.into(), Box::new(Flag));
}

fn rest(pc: &mut ActorPc, env: &Env) {
    sf::calc_status_rest(pc, env, &ItemTables::default());
}

#[test]
fn required_bonus_point_vector() {
    for c in 0..=5 {
        assert_eq!(sf::required_bonus_point(c), 1);
    }
    assert_eq!(sf::required_bonus_point(6), 2);
    assert_eq!(sf::required_bonus_point(11), 2);
    assert_eq!(sf::required_bonus_point(12), 3);
}

#[test]
fn total_bonus_point_for_stats_vector() {
    assert_eq!(sf::total_bonus_point_for_stats(5, 12), 13);
}

#[test]
fn novice_level1_rev_is_zero() {
    let mut pc = novice();
    stats::calc_stats_rev(&mut pc);
    let s = &pc.status;
    assert_eq!(
        [
            s.str_rev, s.dex_rev, s.int_rev, s.vit_rev, s.agi_rev, s.mag_rev
        ],
        [0; 6]
    );
}

#[test]
fn novice_level1_hpmpsp_ep() {
    let mut pc = novice();
    rest(&mut pc, &Env::default());
    assert_eq!(
        (pc.max_hp, pc.max_mp, pc.max_sp, pc.max_ep),
        (68, 46, 31, 30)
    );
}

#[test]
fn novice_level1_atk() {
    let mut pc = novice();
    rest(&mut pc, &Env::default());
    let s = &pc.status;
    assert_eq!((s.min_atk_bs, s.max_atk_bs), (5, 14));
    assert_eq!(
        (s.min_atk1, s.max_atk1, s.min_atk3, s.max_atk3),
        (5, 14, 5, 14)
    );
}

#[test]
fn novice_level1_hit_avoid() {
    let mut pc = novice();
    rest(&mut pc, &Env::default());
    assert_eq!((pc.status.hit_melee, pc.status.avoid_melee), (9, 8));
}

#[test]
fn novice_level1_def_mdef() {
    let mut pc = novice();
    rest(&mut pc, &Env::default());
    assert_eq!((pc.status.def, pc.status.mdef), (1, 2));
}

#[test]
fn novice_level1_aspd_cspd() {
    let mut pc = novice();
    rest(&mut pc, &Env::default());
    assert_eq!((pc.status.aspd, pc.status.cspd), (193, 193));
    assert_eq!(pc.speed(), 410);
    assert_eq!(pc.range, 1);
}

#[test]
fn novice_payload_volume() {
    let mut pc = novice();
    pc.race = PcRace::None;
    rest(&mut pc, &Env::default());
    use lumeris_db::item::types::ContainerType::Body;
    // (5*2/3 + 5/3 + 400) * 0.7 * 10 = 2835; (1 + 0.5 + 200) * 0.85 * 10 = 1712.75 -> 1712
    assert_eq!(
        (
            pc.inventory.max_payload(Body),
            pc.inventory.max_volume(Body)
        ),
        (2835, 1712)
    );
}

/// `floor(...)` times the job HP factor runs in f64 with the f32 factor widened: 100 * 1.8 (f32) = 179.99999 -> 179.
#[test]
fn hp_job_factor_widened_to_double() {
    let mut pc = novice();
    pc.job = PcJob::SWORDMAN;
    pc.set_job_level1(0);
    pc.vit = 14;
    pc.set_level(2);
    stats::calc_hpmpsp(&mut pc, &Env::default());
    assert_eq!(pc.max_hp, 179);
}

#[test]
fn hp_mp_sp_clamped_to_max() {
    let mut pc = novice();
    (pc.base.hp, pc.base.mp, pc.base.sp, pc.base.ep) = (999, 999, 999, 999);
    stats::calc_hpmpsp(&mut pc, &Env::default());
    assert_eq!((pc.hp, pc.mp, pc.sp, pc.ep), (68, 46, 31, 30));
}

#[test]
fn ep_with_ring_and_double() {
    let mut pc = novice();
    let env = Env {
        ring_members: Some(50),
        ep_double: true,
        ..Env::default()
    };
    stats::calc_hpmpsp(&mut pc, &env);
    assert_eq!(pc.max_ep, 220);
}

#[test]
fn mode_change_swaps_mp_sp() {
    let mut pc = novice();
    add(&mut pc, "ModeChange");
    stats::calc_hpmpsp(&mut pc, &Env::default());
    assert_eq!((pc.max_mp, pc.max_sp), (31, 46));
}

#[test]
fn master_protection_scales() {
    let mut pc = novice();
    add(&mut pc, "MasterProtection");
    rest(&mut pc, &Env::default());
    assert_eq!(
        (pc.max_hp, pc.status.max_atk1, pc.status.hit_melee),
        (102, 21, 13)
    );
}

#[test]
fn ride_pet_max_matk_is_pet_min_matk() {
    let mut pc = novice();
    let mut pet = RidePet {
        speed: 300,
        ..RidePet::default()
    };
    (pet.status.min_matk, pet.status.max_matk) = (11, 77);
    rest(
        &mut pc,
        &Env {
            ride_pet: Some(pet),
            ..Env::default()
        },
    );
    assert_eq!((pc.status.min_matk, pc.status.max_matk), (11, 11));
}

#[test]
fn atk2_atk3_use_atk1_mario() {
    let mut pc = novice();
    stats::calc_stats(&mut pc, &Env::default(), &Default::default());
    let s = &mut pc.status;
    (s.min_atk1_mario, s.min_atk2_mario, s.min_atk3_mario) = (10, 90, 90);
    (s.max_atk1_mario, s.max_atk2_mario, s.max_atk3_mario) = (100, 0, 0);
    stats::calc_stats(&mut pc, &Env::default(), &Default::default());
    let s = &pc.status;
    assert_eq!((s.min_atk2, s.min_atk3), (15, 15));
    assert_eq!((s.max_atk2, s.max_atk3), (114, 114));
}

#[test]
fn max_matk_uses_min_matk_rates() {
    let mut pc = novice();
    let s = &mut pc.status;
    (s.min_matk_rate_iris, s.max_matk_rate_iris) = (200, 50);
    stats::calc_stats(&mut pc, &Env::default(), &Default::default());
    // maxmatk = 5 + floor(22 / 6.0)^2 = 14, doubled by the min rate
    assert_eq!(pc.status.max_matk, 28);
}

#[test]
fn mode_change_int_rate_division() {
    let mut pc = novice();
    add(&mut pc, "ModeChange");
    pc.status.max_atk1_rate_iris = 150;
    stats::calc_stats(&mut pc, &Env::default(), &Default::default());
    // ModeChange maxatk = mag + floor(22 / 6.0)^2 = 14; 150/100 = 1 in integer division, so no scaling.
    assert_eq!(pc.status.max_atk1, 14);
}

#[test]
fn unlisted_job_keeps_stale_rev() {
    let mut pc = novice();
    pc.job = PcJob::BREEDER;
    pc.status.str_rev = 7;
    stats::calc_stats_rev(&mut pc);
    assert_eq!(pc.status.str_rev, 7);
    pc.job_joint = PcJob::JOKER;
    stats::calc_stats_rev(&mut pc);
    assert_eq!(pc.status.str_rev, 7);
}

#[test]
fn joint_breeder_rev() {
    let mut pc = novice();
    pc.job_joint = PcJob::BREEDER;
    pc.set_joint_job_level(10);
    stats::calc_stats_rev(&mut pc);
    let s = &pc.status;
    // 3+13*0.143=4.859, 6+11*0.25=8.75, 1.4, 8.75, 9.8, 1.4
    assert_eq!(
        [
            s.str_rev, s.dex_rev, s.int_rev, s.vit_rev, s.agi_rev, s.mag_rev
        ],
        [4, 8, 1, 8, 9, 1]
    );
}

#[test]
fn third_job_rev_uses_f32_coefficients() {
    let mut pc = novice();
    pc.job = PcJob::GLADIATOR;
    pc.set_job_level3(20);
    stats::calc_stats_rev(&mut pc);
    let s = &pc.status;
    // 50 * [0.36, 0.27, 0.121, 0.23, 0.3, 0.0204] in f32
    assert_eq!(
        [
            s.str_rev, s.dex_rev, s.int_rev, s.vit_rev, s.agi_rev, s.mag_rev
        ],
        [18, 13, 6, 11, 15, 1]
    );
}

#[test]
fn ride_pet_speed_overwritten() {
    let mut pc = novice();
    let pet = RidePet {
        speed: 300,
        ..RidePet::default()
    };
    rest(
        &mut pc,
        &Env {
            ride_pet: Some(pet),
            ..Env::default()
        },
    );
    assert_eq!(pc.speed(), 410);
}

#[test]
fn ride_pet_max_hp_replaces_formula() {
    let mut pc = novice();
    let pet = RidePet {
        max_hp: 500,
        ..RidePet::default()
    };
    stats::calc_hpmpsp(
        &mut pc,
        &Env {
            ride_pet: Some(pet),
            ..Env::default()
        },
    );
    assert_eq!((pc.max_hp, pc.max_mp), (500, 46));
}

#[test]
fn possession_factor_table() {
    let f = sf::possession_stat_factor;
    assert_eq!(
        [f(110, 0), f(91, 0), f(61, 0), f(31, 0), f(30, 0)],
        [0.2, 0.4, 0.6, 0.8, 1.0]
    );
    assert_eq!(
        [f(0, 30), f(0, 31), f(0, 61), f(0, 91), f(0, 99), f(0, 100)],
        [1.0, 1.2, 1.4, 1.6, 1.6, 1.8]
    );
}

#[test]
fn enhance_bonus_tables() {
    let mut it = Item {
        life_enhance: 2,
        power_enhance: 30,
        crit_enhance: 1,
        mag_enhance: 3,
        ..Item::default()
    };
    assert_eq!(sf::get_enhance_bonus(&it, 0), 120);
    assert_eq!(sf::get_enhance_bonus(&it, 1), 300);
    assert_eq!(sf::get_enhance_bonus(&it, 2), 5);
    assert_eq!(sf::get_enhance_bonus(&it, 3), 17);
    assert_eq!(sf::get_enhance_bonus(&it, 4), 18);
    assert_eq!(sf::get_enhance_bonus(&it, 5), 0);
    // a level above 30 is clamped instead of failing.
    it.power_enhance = 200;
    assert_eq!(sf::get_enhance_bonus(&it, 1), 300);
}

#[test]
fn equip_bonus_adds_instance_stats_and_skips_dummies() {
    use lumeris_db::item::types::ContainerType;
    let db = lumeris_db::item::ItemDb::default();
    let mut pc = novice();
    let mut sword = Item {
        id: 1,
        stack: 1,
        ..Item::default()
    };
    sword.stats[26] = 3; // Str
    sword.stats[15] = 40; // HP
    let dummy = Item {
        id: 2,
        stack: 0,
        stats: [9; 32],
        ..Item::default()
    };
    pc.inventory
        .add_item(ContainerType::RightHand, sword, &db)
        .unwrap();
    pc.inventory
        .add_item(ContainerType::LeftHand, dummy, &db)
        .unwrap();
    let iris = sf::item::calc_equip_bonus(&mut pc, &ItemTables::default(), None);
    assert_eq!(iris.len(), 1);
    assert_eq!((pc.status.str_item, pc.status.hp_item), (3, 40));
}

#[test]
fn calc_status_on_world_pc() {
    lumeris_db::data::install(Default::default());
    let mut w = World::new();
    let k = ActorKey {
        id: ActorId(0x10),
        generation: 1,
    };
    let mut pc = novice();
    pc.base.actor_id = k.id;
    w.actors.insert(
        1,
        MapActor {
            actor: Actor::Pc(Box::new(pc)),
            rt: ActorRuntime::new(k, HandlerKind::Pc(None)),
        },
    );
    sf::calc_status(&mut w, k);
    let pc = w.pc(k).unwrap();
    assert_eq!((pc.max_hp, pc.status.aspd, pc.status.def), (68, 193, 1));
}

/// `calc_refine_bonus` writes the refine bonus onto the worn item, so it must survive `calc_equip_bonus` (the item
/// detail reads it).
#[test]
fn equip_bonus_stores_refine_bonus_on_worn_item() {
    use lumeris_db::item::types::{ContainerType, EquipSlot};
    let mut row = vec!["0".to_string(); 171];
    row[0] = "10".into();
    row[5] = "SWORD".into();
    let mut t = ItemTables::default();
    t.items
        .add_csv("t.csv", &row.join(","), &Default::default());
    let mut sword = Item {
        id: 10,
        stack: 1,
        refine: 1,
        ..Item::default()
    };
    sword.refine_stats[0] = 3; // sharp: atk = 3 * 2
    let mut pc = novice();
    pc.inventory
        .add_item(ContainerType::RightHand, sword, &t.items)
        .unwrap();
    sf::item::calc_equip_bonus(&mut pc, &t, None);
    let worn = pc.inventory.equipment(EquipSlot::RightHand).unwrap();
    assert_eq!(worn.refine_bonus.atk, 6);
}
