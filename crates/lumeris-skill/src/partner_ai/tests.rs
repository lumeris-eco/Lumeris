//! Partner AI tests. The AI is held by the test, as during its tick (taken out of `rt`).

use std::sync::Arc;
use std::time::Duration;

use lumeris_db::actor::{Actor, ActorPartner};
use lumeris_db::global::AttackType;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::partner::{ActCube, PartnerData, StatBlock};
use lumeris_db::skill::Skill;
use lumeris_map_core::combat::numcast::cast_u32_f32;
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::hooks::{PartnerActivity, PartnerAi, PartnerAiMode};
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};
use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
use lumeris_map_core::world::rng::RngTest;
use lumeris_map_core::world::{HandlerKind, World};
use tokio::time::Instant;

use super::attack_cmd::{basic_to_runtime, runtime_mode};
use super::attack_task::calc_delay;
use super::cast::{cast_ms, weighted_pick};
use super::custom::{custom_rules, eval_interval, rule_gap};
use super::state::{Cmd, CmdName, PartnerAiState};
use super::tick::follow_step;
use super::{get_dir, len};

fn data(range: f32) -> Arc<PartnerData> {
    let sb = StatBlock {
        hp: 1, mp: 1, sp: 1, hp_rec: 0, mp_rec: 0, sp_rec: 0, atk_min: 1, atk_max: 1, matk_min: 1, matk_max: 1, def: 1,
        def_add: 1, mdef: 1, mdef_add: 1, hit_melee: 1, hit_ranged: 1, hit_magic: 1, hit_critical: 1, avoid_melee: 0,
        avoid_ranged: 0, avoid_magic: 0, avoid_critical: 0, aspd: 0, cspd: 0,
    };
    Arc::new(PartnerData {
        id: 1,
        name: "p".into(),
        pictid: 0,
        partner_type: Default::default(),
        partner_system_id: 0,
        speed: 410,
        attack_type: AttackType::Blow,
        range,
        base_rank: 0,
        init: sb.clone(),
        fin: sb.clone(),
        init_re: sb.clone(),
        fin_re: sb,
        has_wiki_stats: false,
        born_skills: Vec::new(),
        born_cubes: Vec::new(),
    })
}

fn place(w: &mut World, mut a: Actor, kind: HandlerKind, (x, y): (i16, i16)) -> ActorKey {
    a.map_id = FIXTURE_MAP;
    a.x = x;
    a.y = y;
    a.hp = 1000;
    a.max_hp = 1000;
    a.set_speed(410);
    let k = insert_actor(w, a, kind);
    register_actor(w, k, FIXTURE_MAP);
    let k = current_key(w, k).unwrap_or(k);
    w.actor_mut(k).unwrap().invisible = false;
    k
}

struct Fx {
    t: TestWorld,
    sid: lumeris_map_core::ids::SessionId,
    pc: ActorKey,
    partner: ActorKey,
    ai: PartnerAiState,
}

impl Fx {
    /// Owner PC at `m`, its partner (range 1.0 = 150 units, speed 410) at `p`, the AI built but not started.
    fn new(p: (i16, i16), m: (i16, i16)) -> Self {
        let mut t = TestWorld::new();
        let (sid, pc) = t.add_pc(FIXTURE_MAP, m.0, m.1);
        if let Ok(a) = t.w.actor_mut(pc) {
            (a.hp, a.max_hp) = (1000, 1000);
            a.set_speed(410);
        }
        let mut ap = ActorPartner::default();
        (ap.owner, ap.base_data, ap.online) = (Some(pc), Some(data(1.0)), true);
        ap.base.name = "partner".into();
        let partner = place(&mut t.w, Actor::Partner(Box::new(ap)), HandlerKind::Partner, p);
        t.w.pc_mut(pc).unwrap().partner = Some(partner);
        let ai = PartnerAiState::new(partner, Some(pc), PartnerAiMode::default());
        t.sent(sid);
        Fx { t, sid, pc, partner, ai }
    }

    fn mob(&mut self, at: (i16, i16)) -> ActorKey {
        place(&mut self.t.w, Actor::Mob(Box::default()), HandlerKind::Mob, at)
    }

    fn id(&self, k: ActorKey) -> ActorId {
        self.t.w.actor(k).unwrap().actor_id
    }

    fn partner_mut(&mut self) -> &mut ActorPartner {
        self.t.w.resolve_mut(self.partner).unwrap().actor.as_partner_mut().unwrap()
    }

    fn pos(&self) -> (i16, i16) {
        let a = self.t.w.actor(self.partner).unwrap();
        (a.x, a.y)
    }

    fn script(&mut self, v: impl IntoIterator<Item = i32>) {
        self.t.w.rng_test = RngTest::strict(v);
    }

    #[track_caller]
    fn draws(&self) -> Vec<(i32, i32)> {
        assert!(self.t.w.rng_test.script.is_empty(), "unused draws {:?}", self.t.w.rng_test.script);
        self.t.w.rng_test.args()
    }

    fn hate(&self, k: ActorKey) -> Option<u32> {
        self.ai.hate.get(&self.id(k)).copied()
    }
}

fn ago(s: u64) -> Instant {
    Instant::now().checked_sub(Duration::from_secs(s)).unwrap()
}

#[test]
fn t1_period() {
    let mut s = PartnerAiState::new(ActorKey { id: ActorId(1), generation: 0 }, None, PartnerAiMode::default());
    let mut check = |speed: u16, busy: i32, lazy: i32, idle: i32| {
        s.speed = speed;
        for (a, want) in [(PartnerActivity::Busy, busy), (PartnerActivity::Lazy, lazy), (PartnerActivity::Idle, idle)] {
            s.set_activity(a);
            assert_eq!(s.period_ms, want, "speed {speed} {a:?}");
        }
    };
    check(410, 243, 487, 1000);
    check(0, 1000, 1000, 1000);
    check(1, 100_000, 200_000, 1000);
}

#[test]
fn t2_runtime_mode() {
    let p = |ai_mode, basic, basic2| {
        let mut a = ActorPartner::default();
        (a.ai_mode, a.basic_ai_mode, a.basic_ai_mode_2) = (ai_mode, basic, basic2);
        a
    };
    assert_eq!(runtime_mode(&p(3, 1, 0)), 8);
    assert_eq!(runtime_mode(&p(4, 0, 3)), 9);
    assert_eq!(runtime_mode(&p(3, 4, 0)), 1);
    assert_eq!(runtime_mode(&p(3, 9, 0)), 1);
    assert_eq!(runtime_mode(&p(0, 7, 7)), 0);
    assert_eq!((0..=7).map(basic_to_runtime).collect::<Vec<_>>(), [0, 8, 2, 9, 1, 5, 6, 7]);
}

/// Warp back to the master. The free-cell search at the master is not draw-free: the master stands on that cell, so
/// `find_free_coord` draws twice (scripted to land one cell east).
#[test]
fn t3_warp() {
    let mut f = Fx::new((0, 0), (3600, 0));
    let owner = f.id(f.pc);
    f.ai.hate.insert(owner, 1);
    f.t.w.pc_mut(f.pc).unwrap().partner_target = Some(f.pc);
    f.script([100, 0]);
    f.ai.back_timer = ago(1);
    f.ai.callback(&mut f.t.w);
    assert_eq!(f.draws(), [(-100, 100), (-100, 100)]);
    assert_eq!(f.pos(), (3700, 0));
    assert_eq!(f.t.w.pc(f.pc).unwrap().partner_target, None);
    assert!(f.ai.back_timer > Instant::now());
    // a second tick inside the 800 ms debounce does not warp
    f.t.w.actor_mut(f.partner).unwrap().x = 0;
    f.script([]);
    f.ai.callback(&mut f.t.w);
    assert_eq!(f.pos(), (0, 0));

    // a live mob in hate holds the soft threshold, not the hard one
    let mut f = Fx::new((0, 0), (3600, 0));
    let mob = f.mob((-500, 0));
    f.ai.hate.insert(f.id(mob), 5);
    f.ai.back_timer = ago(1);
    f.script([]);
    f.ai.callback(&mut f.t.w);
    assert_eq!(f.pos(), (0, 0));
    f.t.w.actor_mut(f.pc).unwrap().x = 6001;
    f.script([100, 0]);
    f.ai.callback(&mut f.t.w);
    assert_eq!(f.pos(), (6101, 0));
    assert_eq!(f.ai.hate.len(), 0, "every key but owner/master is dropped (owner was never inserted)");
}

#[test]
fn rule_30_min() {
    let mut f = Fx::new((0, 0), (100, 0));
    let now = lumeris_map_core::partner::now();
    f.partner_mut().last_master_action_time = now - Duration::from_secs(30 * 60);
    f.ai.callback(&mut f.t.w);
    assert_eq!(f.partner_mut().ai_mode, 2);
    f.partner_mut().ai_mode = 0;
    f.partner_mut().last_master_action_time = now - Duration::from_secs(29 * 60 + 59);
    f.ai.callback(&mut f.t.w);
    assert_eq!(f.partner_mut().ai_mode, 0);
    // a master move resets the timer
    f.partner_mut().last_master_action_time = now - Duration::from_secs(31 * 60);
    f.t.packet(f.sid, &[0x11, 0xF8, 0, 200, 0, 0, 0, 0, 0, 7]).unwrap();
    assert!(f.partner_mut().last_master_action_time >= now);
    f.ai.callback(&mut f.t.w);
    assert_eq!(f.partner_mut().ai_mode, 0);
}

#[test]
fn weighted_skill_pick() {
    let two = [(100, 20), (200, 20)];
    for (r, id) in [(0, 100), (20, 100), (21, 200), (40, 200)] {
        assert_eq!(weighted_pick(&two, r), Some(id), "draw {r}");
    }
    let three = [(100, 20), (200, 20), (300, 20)];
    assert_eq!(weighted_pick(&three, 41), Some(300));
    assert_eq!(weighted_pick(&three, 40), Some(200));
    // the draw is `rnd(0, total)`, inclusive
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((50, 0));
    f.script([40]);
    f.ai.on_should_cast_skill(&mut f.t.w, &two, mob);
    assert_eq!(f.draws(), [(0, 40)]);
}

#[test]
fn cast_timing() {
    for (ct, cspd, want) in [(1000, 0, 1000), (1000, 200, 800), (1000, 300, 700), (1500, 250, 1125), (2000, 333, 1334), (700, 150, 595)] {
        assert_eq!(cast_u32_f32(cast_ms(ct, cspd)), want, "cast {ct} cspd {cspd}");
    }
}

#[test]
fn attack_delay() {
    let mut f = Fx::new((0, 0), (100, 0));
    for (aspd, period) in [(0, 2000), (250, 1500), (300, 1400), (333, 1334), (455, 1090), (600, 800), (999, 2)] {
        f.t.w.actor_mut(f.partner).unwrap().status.aspd = aspd;
        assert_eq!(calc_delay(&f.t.w, f.partner), period, "aspd {aspd}");
    }
}

#[test]
fn custom_eval_interval() {
    assert_eq!([0, 600, 800].map(eval_interval), [2000, 800, 500]);
}

fn cube(action_id: i32, parameter1: i32) -> ActCube {
    ActCube {
        unique_id: 1,
        item_id: 1,
        cube_type: 0,
        name: String::new(),
        partner_rank: 0,
        system_id: 0,
        reliability: 0,
        rebirth: 0,
        skill_id: 0,
        action_id,
        parameter1,
        parameter2: 0,
    }
}

#[test]
fn t9_conditions() {
    let mut f = Fx::new((0, 0), (100, 0));
    let at = |f: &mut Fx, hp: u32, max: u32, action: i32| {
        let a = f.t.w.actor_mut(f.partner).unwrap();
        (a.hp, a.max_hp) = (hp, max);
        f.ai.check_condition(&f.t.w, &cube(action, 30))
    };
    assert!(at(&mut f, 300, 1000, 1) && at(&mut f, 300, 1000, 7));
    assert!(!at(&mut f, 301, 1000, 1) && at(&mut f, 301, 1000, 7));
    assert!(at(&mut f, 299, 1000, 1) && !at(&mut f, 299, 1000, 7));
    assert!(!at(&mut f, 0, 0, 1));
    f.partner_mut().owner = None;
    assert!(!f.ai.check_condition(&f.t.w, &cube(4, 30)));
}

#[test]
fn t10_rule_gap() {
    assert_eq!(rule_gap(5.0, Some((1000, 500, 2000))), 5.0);
    assert_eq!(rule_gap(0.0, Some((1000, 500, 2000))), 3.5);
    assert_eq!(rule_gap(0.0, None), 2.0);
    assert_eq!(rule_gap(1.0, Some((0, 0, 0))), 2.0);
}

#[test]
fn move_ahead() {
    for (dir, want) in [(0, (1000, 1300)), (90, (700, 1000)), (180, (1000, 700)), (270, (1300, 1000)), (45, (788, 1212))] {
        let mut f = Fx::new((0, 0), (1000, 1000));
        f.t.w.actor_mut(f.pc).unwrap().dir = dir;
        assert!(f.ai.move_to_owner(&mut f.t.w, 3));
        let Some(Cmd::Walk(m)) = f.ai.commands.get(&CmdName::Move) else { panic!("no Move") };
        assert_eq!((m.x, m.y), want, "dir {dir}");
    }
}

#[test]
fn idle_follow_step() {
    assert_eq!(follow_step((0, 0), (600, 800), 410), (246, 328));
    assert_eq!(follow_step((0, 0), (-600, 0), 410), (-410, 0));
}

#[test]
fn t13_get_dir() {
    assert_eq!([(0, 100), (100, 0), (-100, 0), (0, -100), (0, 0)].map(|(x, y)| get_dir(x, y)), [360, 270, 90, 180, 360]);
    assert!(len(0, 0, i16::MAX, i16::MAX) > 0.0);
}

#[test]
fn t14_find_path() {
    let info = lumeris_db::map::MapInfo { width: 5, height: 5, walkable: vec![2; 25].into(), ..Default::default() };
    assert_eq!(crate::path::find_path(&info, (0, 0), (2, 2)), [(1, 1), (2, 2)]);
    assert_eq!(crate::path::find_path(&info, (0, 0), (3, 0)), [(1, 0), (2, 0), (3, 0)]);
    assert_eq!(crate::path::find_path(&info, (4, 4), (0, 0)), [(3, 3), (2, 2), (1, 1), (0, 0)]);
    assert_eq!(crate::path::find_path(&info, (2, 2), (2, 2)), [(2, 2)]);
}

#[test]
fn hate_on_attacked() {
    let mut f = Fx::new((0, 0), (100, 0));
    let skills = |f: &mut Fx, lv: u8| {
        let pc = f.t.w.pc_mut(f.pc).unwrap();
        pc.skills2.insert(612, Skill { level: lv, ..Skill::default() });
    };
    f.ai.activated = true;
    for (lv, want) in [(1, 110), (3, 130), (5, 150)] {
        skills(&mut f, lv);
        f.ai.hate.clear();
        f.ai.on_attacked(&mut f.t.w, f.pc, 100);
        assert_eq!(f.hate(f.pc), Some(want), "lv {lv}");
    }
    skills(&mut f, 3);
    f.t.w.pc_mut(f.pc).unwrap().status.nooheito_rate = 50;
    f.ai.hate.clear();
    f.ai.on_attacked(&mut f.t.w, f.pc, 100);
    assert_eq!(f.hate(f.pc), Some(130));
    f.t.w.pc_mut(f.pc).unwrap().status.hatred_up_rate = 150;
    f.ai.hate.clear();
    f.ai.on_attacked(&mut f.t.w, f.pc, 100);
    assert_eq!(f.hate(f.pc), Some(260));
    f.ai.hate.clear();
    f.ai.on_attacked(&mut f.t.w, f.pc, 0);
    assert_eq!(f.hate(f.pc), Some(1));
    // inactive: `start` runs first (hate cleared), then the insert
    let mob = f.mob((50, 0));
    f.ai.activated = false;
    f.ai.on_attacked(&mut f.t.w, mob, 7);
    assert!(f.ai.activated);
    assert_eq!((f.ai.hate.len(), f.hate(mob)), (1, Some(7)));
}

#[test]
fn master_hit() {
    for (mode, want) in [(0u8, [240, 480]), (2, [0, 0]), (8, [0, 0]), (9, [0, 0])] {
        let mut f = Fx::new((0, 0), (100, 0));
        let mob = f.mob((150, 0));
        f.partner_mut().ai_mode = mode;
        f.ai.activated = true;
        f.ai.hate.insert(f.id(f.pc), 1);
        let arg = SkillArg { s_actor: f.id(mob).0, affected_actors: vec![f.pc], hp: vec![120], ..SkillArg::default() };
        for w in want {
            f.ai.on_attack(&mut f.t.w, mob, &arg);
            assert_eq!(f.hate(mob).unwrap_or(0), w, "mode {mode}");
        }
    }
}

/// Mode 0 fixture with a mob in reach and in hate: dest = the mob.
fn engaged(rate: i32) -> (Fx, ActorKey) {
    let mut f = Fx::new((0, 0), (300, 0));
    let mob = f.mob((100, 0));
    f.ai.start(&mut f.t.w);
    f.ai.hate.insert(f.id(mob), 50);
    f.ai.mode.event_attacking = vec![(100, 20)];
    f.ai.mode.event_attacking_skill_rate = rate;
    f.ai.last_skill_cast = ago(11);
    (f, mob)
}

#[test]
fn skill_rate_gate() {
    let (mut f, mob) = engaged(60);
    f.script([59, 0, 0]);
    f.ai.attack_update(&mut f.t.w);
    assert_eq!(f.draws(), [(0, 99), (0, 20), (0, 99)]);
    assert!(f.ai.last_skill_cast > ago(1));
    assert_eq!(f.ai.atk.dest, Some(mob));
    let (mut f, _) = engaged(60);
    f.script([60, 0]);
    f.ai.attack_update(&mut f.t.w);
    assert_eq!(f.draws(), [(0, 99), (0, 99)]);
    assert!(f.ai.last_skill_cast > ago(1));
    let (mut f, _) = engaged(60);
    f.partner_mut().ai_mode = 5;
    f.script([0]);
    f.ai.attack_update(&mut f.t.w);
    assert_eq!(f.draws(), [(0, 99)]);
    assert!(f.ai.last_skill_cast > ago(1));
}

/// Only the draw range is checked; picking the third cube's skill needs cube data (the fixture has none).
#[test]
fn random_equipped_skill() {
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((50, 0));
    f.partner_mut().equipcubes_activeskill = vec![1, 2, 3];
    f.script([2]);
    assert!(!f.ai.cast_random_equipped_skill(&mut f.t.w, mob), "cube 3 is not in the fixture cube table");
    assert_eq!(f.draws(), [(0, 2)]);
}

#[test]
fn attack_update_draw_order() {
    let (mut f, _) = engaged(60);
    f.t.w.pc_mut(f.pc).unwrap().battle_status = 1;
    f.script([50, 30, 0, 0]);
    f.ai.attack_update(&mut f.t.w);
    assert_eq!(f.draws(), [(0, 99), (0, 99), (0, 20), (0, 99)]);
    assert!(f.ai.task_active(&f.t.w), "in reach: PartnerAttack activated");
}

/// Re-entrancy: the partner's own move delivers APPEAR/DISAPPEAR to it mid-tick; the actor part updates
/// `visible_actors`, the mover applies the AI part from the diff (owner APPEAR → hate 1, other PC gone → removed).
#[test]
fn reentrancy_mid_tick_appear_disappear() {
    lumeris_map_core::hooks::install(crate::hooks_impl::HOOKS);
    let mut f = Fx::new((0, 0), (9000, 0));
    // a partner actor is created with MAX_SIGHT_RANGE; the fixture's default actor has 0
    f.t.w.actor_mut(f.partner).unwrap().sight_range = lumeris_db::actor::pc::MAX_SIGHT_RANGE;
    let (_, other) = f.t.add_pc(FIXTURE_MAP, 100, 0);
    let oid = f.id(other);
    for k in [f.pc, other] {
        f.t.w.actor_mut(k).unwrap().invisible = false;
    }
    f.t.w.actor_mut(f.partner).unwrap().visible_actors.push(oid);
    f.ai.hate.insert(oid, 5);
    f.ai.move_partner(&mut f.t.w, [9000, 100, 0], 0, 0, true, lumeris_map_core::events::MoveType::RUN);
    let vis = f.t.w.actor(f.partner).unwrap().visible_actors.clone();
    assert!(vis.contains(&f.id(f.pc)) && !vis.contains(&oid));
    assert_eq!((f.hate(f.pc), f.ai.hate.get(&oid)), (Some(1), None));
}

/// The visible-actors diff of `move_partner`, with the actor part applied by hand since the default hooks deliver
/// no events.
#[test]
fn reentrancy_diff_applies_ai_half() {
    let mut f = Fx::new((0, 0), (100, 0));
    let (_, other) = f.t.add_pc(FIXTURE_MAP, 100, 0);
    let (oid, me) = (f.id(other), f.id(f.pc));
    f.ai.hate.insert(oid, 5);
    // the NOOP hooks deliver nothing: the visible list is unchanged, so the AI half changes nothing either
    f.t.w.actor_mut(f.partner).unwrap().visible_actors = vec![oid];
    f.ai.move_partner(&mut f.t.w, [50, 0, 0], 0, 0, true, lumeris_map_core::events::MoveType::RUN);
    assert_eq!(f.ai.hate.get(&oid), Some(&5));
    // the events of the routed hooks: owner appears, other PC disappears (AI taken out: actor part only)
    super::events::on_actor_appears(&mut f.t.w, f.partner, f.pc);
    super::events::on_actor_disappears(&mut f.t.w, f.partner, other);
    assert_eq!(f.t.w.actor(f.partner).unwrap().visible_actors, [me]);
    assert!(f.ai.hate.get(&me).is_none(), "the AI half is skipped while the AI is out of rt");
}

/// The master attacks a mob, the partner engages it and its attack task swings (ATTACK reaches the owner).
#[tokio::test(start_paused = true)]
async fn master_attacks_partner_engages_and_swings() {
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((100, 50));
    let Fx { ref mut t, sid, pc, partner, .. } = f;
    t.w.actor_mut(pc).unwrap().sight_range = 2000;
    let ai: Box<dyn PartnerAi> = Box::new(PartnerAiState::new(partner, Some(pc), PartnerAiMode::default()));
    t.w.actor_rt_mut(partner).unwrap().partner_ai = Some(ai);
    t.step(|w| lumeris_map_core::partner::with_partner_ai(w, partner, |ai, w| ai.start(w)));
    t.step(|w| lumeris_map_core::partner::partner_on_master_attack(w, partner, mob));
    assert_eq!(t.w.pc(pc).unwrap().partner_target, Some(mob));
    t.sent(sid);
    t.advance(3000).await;
    let ops = t.ops(sid);
    assert!(ops.iter().any(|&o| o == 0x0FA1 || o == 0x0FA2), "no ATTACK packet: {ops:04X?}");
    let mob_id = t.w.actor(mob).unwrap().actor_id;
    let hate = lumeris_map_core::partner::with_partner_ai(&mut t.w, partner, |ai, _| ai.hate_mut().get(&mob_id).copied());
    assert!(hate.is_some(), "AI still in rt");
}

/// HATE_MAGIC with an empty hate table sends the aggro effect (0x0600, effect 4539) before the hate add.
#[test]
fn hate_magic_sends_aggro_effect_on_empty_hate() {
    let mut f = Fx::new((0, 0), (100, 0));
    f.t.w.actor_mut(f.pc).unwrap().sight_range = 2000;
    f.ai.activated = true;
    f.ai.mode.ai |= super::state::flag::HATE_MAGIC;
    let magic = Skill { data: Arc::new(lumeris_db::skill::SkillData { id: 9, flag: lumeris_db::skill::skill_flags::MAGIC, ..Default::default() }), ..Skill::default() };
    let arg = SkillArg { s_actor: f.id(f.pc).0, skill: Some(magic), ..SkillArg::default() };
    f.t.sent(f.sid);
    f.ai.on_seen_skill_use(&mut f.t.w, &arg);
    f.t.w.flush_events();
    assert!(f.t.ops(f.sid).contains(&0x0600), "no aggro effect");
    assert_eq!(f.hate(f.pc), Some(100));
    // the hate table is not empty now: no second effect
    f.ai.on_seen_skill_use(&mut f.t.w, &arg);
    f.t.w.flush_events();
    assert!(!f.t.ops(f.sid).contains(&0x0600));
    assert_eq!(f.hate(f.pc), Some(200));
}

/// security: a custom rule whose condition or reaction cube is not equipped does not fire.
#[test]
fn custom_rules_need_equipped_cubes() {
    let mut f = Fx::new((0, 0), (100, 0));
    let p = f.partner_mut();
    p.ai_mode = 3;
    p.ai_conditions.insert(0, 10);
    p.ai_reactions.insert(0, 20);
    p.ai_conditions.insert(1, 11);
    p.ai_reactions.insert(1, 21);
    (p.equipcubes_condition, p.equipcubes_action, p.equipcubes_activeskill) = (vec![10, 11], vec![20], vec![]);
    let slots = |f: &mut Fx| custom_rules(f.partner_mut()).iter().map(|r| r.0).collect::<Vec<_>>();
    assert_eq!(slots(&mut f), [0]);
    f.partner_mut().equipcubes_activeskill = vec![21];
    assert_eq!(slots(&mut f), [0, 1]);
    f.partner_mut().equipcubes_condition = vec![11];
    assert_eq!(slots(&mut f), [1]);
}

/// security: removing the last active-skill cube drops its skill from the attack list; born skills stay.
#[test]
fn empty_active_cubes_clear_attack_list() {
    lumeris_map_core::hooks::install(crate::hooks_impl::HOOKS);
    let mut f = Fx::new((0, 0), (100, 0));
    let mut d = (*data(1.0)).clone();
    d.born_skills = vec![7];
    f.partner_mut().base_data = Some(Arc::new(d));
    let mut ai = PartnerAiState::new(f.partner, Some(f.pc), PartnerAiMode::default());
    ai.mode.event_attacking = vec![(100, 20), (7, 20)];
    f.t.w.actor_rt_mut(f.partner).unwrap().partner_ai = Some(Box::new(ai));
    lumeris_map_core::partner::partner::set_partner_skills(&mut f.t.w, f.partner);
    let list = lumeris_map_core::partner::with_partner_ai(&mut f.t.w, f.partner, |ai, _| ai.mode_mut().event_attacking.clone());
    assert_eq!(list, Some(vec![(7, 20)]));
}

/// security: the killer bonus saturates instead of wrapping and is not subtracted from values that a status
/// recalculation inside the swing rewrote.
#[test]
fn killer_bonus_survives_recalc() {
    let mut f = Fx::new((0, 0), (100, 0));
    {
        let s = &mut f.t.w.actor_mut(f.partner).unwrap().status;
        (s.min_atk1, s.max_atk1) = (100, 65500);
    }
    let seen = f.ai.with_killer_bonus(&mut f.t.w, 50, |w| {
        let s = &mut w.resolve_mut(f.partner).unwrap().actor.status;
        let seen = (s.min_atk1, s.max_atk1);
        s.min_atk1 = 30; // recalculation mid-swing
        seen
    });
    assert_eq!(seen, (150, 65535));
    let s = &f.t.w.actor(f.partner).unwrap().status;
    assert_eq!((s.min_atk1, s.max_atk1), (30, 65500));
}
