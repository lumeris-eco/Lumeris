//! Partner AI tests. The AI is held by the test, as during its tick (taken out of `rt`).

use std::sync::Arc;
use std::time::Duration;

use lumeris_db::actor::{Actor, ActorPartner};
use lumeris_db::global::AttackType;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::partner::{PartnerData, StatBlock};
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

const ATTACK: u32 = lumeris_map_core::testkit::FIXTURE_ATTACK_SKILL;
const SUPPORT: u32 = lumeris_map_core::testkit::FIXTURE_SUPPORT_SKILL;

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

#[test]
fn t9_conditions() {
    let mut f = Fx::new((0, 0), (100, 0));
    let at = |f: &mut Fx, hp: u32, max: u32, action: i32| {
        let a = f.t.w.actor_mut(f.partner).unwrap();
        (a.hp, a.max_hp) = (hp, max);
        f.ai.check_condition(&f.t.w, action, 30)
    };
    assert!(at(&mut f, 300, 1000, 1) && at(&mut f, 300, 1000, 7));
    assert!(!at(&mut f, 301, 1000, 1) && at(&mut f, 301, 1000, 7));
    assert!(at(&mut f, 299, 1000, 1) && !at(&mut f, 299, 1000, 7));
    assert!(!at(&mut f, 0, 0, 1));
    f.partner_mut().owner = None;
    assert!(!f.ai.check_condition(&f.t.w, 4, 30));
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

/// スキルのランダム使用 picks among the learned skills that suit the target: support on the master, attack on a mob;
/// with none suitable it draws nothing and does not fire.
#[test]
fn random_equipped_skill() {
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((50, 0));
    f.partner_mut().equipcubes_activeskill = vec![1, 65011, 65012];
    f.script([0]);
    assert!(f.ai.cast_random_equipped_skill(&mut f.t.w, f.pc), "the support skill on the master");
    assert_eq!(f.draws(), [(0, 0)]);
    assert!(f.ai.skill_cd.contains_key(&SUPPORT));
    let mut f = Fx::new((0, 0), (100, 0));
    let mob2 = f.mob((50, 0));
    f.partner_mut().equipcubes_activeskill = vec![65012];
    f.script([]);
    assert!(!f.ai.cast_random_equipped_skill(&mut f.t.w, mob2), "no attack skill for the mob");
    assert_eq!(f.draws(), []);
    let _ = mob;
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

/// security: a stored rule past the sheet's unlocked slot count does not run.
#[test]
fn custom_rules_stop_at_slot_count() {
    let mut f = Fx::new((0, 0), (100, 0));
    let p = f.partner_mut();
    p.ai_mode = 3;
    for slot in [4, 5] {
        p.ai_conditions.insert(slot, 10);
        p.ai_reactions.insert(slot, 20);
    }
    (p.equipcubes_condition, p.equipcubes_action) = (vec![10], vec![20]);
    let slots = |f: &mut Fx| custom_rules(f.partner_mut()).iter().map(|r| r.0).collect::<Vec<_>>();
    assert_eq!(slots(&mut f), [4]);
    f.partner_mut().ai_slot_count = 10;
    assert_eq!(slots(&mut f), [4, 5]);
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

/// The AI of `f` put into `rt`, as while the partner runs.
fn ai_in_rt(f: &mut Fx) {
    let ai = PartnerAiState::new(f.partner, Some(f.pc), PartnerAiMode::default());
    f.t.w.actor_rt_mut(f.partner).unwrap().partner_ai = Some(Box::new(ai));
}

fn rt_hates(f: &mut Fx, k: ActorKey) -> bool {
    let id = f.id(k);
    lumeris_map_core::partner::with_partner_ai(&mut f.t.w, f.partner, |ai, _| ai.hate_mut().contains_key(&id)).unwrap()
}

/// A hit on the partner itself makes the attacker hated in every mode but follow (2); defence (9) fights back too.
#[test]
fn self_hit_engages_every_mode_but_follow() {
    for (mode, want) in [(0u8, true), (1, true), (9, true), (2, false)] {
        let mut f = Fx::new((0, 0), (100, 0));
        let mob = f.mob((200, 0));
        f.partner_mut().ai_mode = mode;
        ai_in_rt(&mut f);
        lumeris_map_core::combat::damage::apply::apply_damage(&mut f.t.w, mob, f.partner, 30, false, None);
        assert_eq!(rt_hates(&mut f, mob), want, "mode {mode}");
    }
}

/// A hit from a mob of the same master (the owner's summon) adds no hate.
#[test]
fn self_hit_by_owner_summon_is_not_hated() {
    lumeris_map_core::hooks::install(crate::hooks_impl::HOOKS);
    let mut f = Fx::new((0, 0), (100, 0));
    let summon = f.mob((200, 0));
    let spawn = lumeris_map_core::hooks::SpawnAi { master: Some(f.pc), ..Default::default() };
    f.t.w.actor_rt_mut(summon).unwrap().ai = Some(Box::new(crate::mob_ai::MobAiObj::new(spawn)));
    f.partner_mut().ai_mode = 1;
    ai_in_rt(&mut f);
    lumeris_map_core::combat::damage::apply::apply_damage(&mut f.t.w, summon, f.partner, 30, false, None);
    assert!(!rt_hates(&mut f, summon));
}

/// A hated enemy beyond the 2000 chase ceiling is dropped, so the partner follows its owner again; a clicked target
/// that far is given up too.
#[test]
fn far_enemy_is_given_up() {
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((2500, 0));
    f.partner_mut().ai_mode = 1;
    f.ai.hate.insert(f.id(mob), 10);
    f.ai.attack_update(&mut f.t.w);
    assert_eq!(f.hate(mob), None);
    assert!(!f.ai.has_live_enemy_target(&f.t.w));

    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((2500, 0));
    f.partner_mut().ai_mode = 0;
    f.t.w.pc_mut(f.pc).unwrap().partner_target = Some(mob);
    f.ai.attack_update(&mut f.t.w);
    assert_eq!(f.t.w.pc(f.pc).unwrap().partner_target, None);
    assert!(f.ai.attack.is_none());
}

/// A defence-war symbol is never picked by the aggro scan, never swung at and is no valid partner target.
#[test]
fn symbol_is_no_partner_target() {
    lumeris_map_core::hooks::install(crate::hooks_impl::HOOKS);
    let mut f = Fx::new((0, 0), (100, 0));
    let (symbol, mob) = (f.mob((200, 0)), f.mob((600, 0)));
    let mask = lumeris_db::mob::ai::ai_flag::SYMBOL;
    let spawn = lumeris_map_core::hooks::SpawnAi {
        mode_override: Some(Arc::new(lumeris_db::mob::AiMode { ai: mask, ..Default::default() })),
        ..Default::default()
    };
    f.t.w.actor_rt_mut(symbol).unwrap().ai = Some(Box::new(crate::mob_ai::MobAiObj::new(spawn)));
    let ids = [f.id(symbol), f.id(mob)];
    f.t.w.actor_mut(f.partner).unwrap().visible_actors.extend(ids);
    f.ai.check_aggro(&mut f.t.w);
    assert_eq!((f.hate(symbol), f.hate(mob)), (None, Some(20)));
    use lumeris_map_core::combat::skill_util::check_valid_attack_target;
    assert!(!check_valid_attack_target(&f.t.w, f.partner, symbol));
    assert!(check_valid_attack_target(&f.t.w, f.partner, mob));
}

/// The aggro scan takes the nearest reachable mob within 1000; a nearer one behind a wall and one past 1000 are not
/// taken.
#[test]
fn aggro_takes_nearest_reachable() {
    let mut f = Fx::new((0, 0), (100, 0));
    let mut info = f.t.w.maps[&FIXTURE_MAP].info.clone();
    // a closed box of walls around the cell of (-500, 0)
    let (cx, cy) = (lumeris_db::global::pos_x16to8(-500, 256), lumeris_db::global::pos_y16to8(0, 256));
    let mut walk = info.walkable.to_vec();
    for x in cx - 1..=cx + 1 {
        for y in cy - 1..=cy + 1 {
            if (x, y) != (cx, cy) {
                walk[usize::from(y) * 256 + usize::from(x)] = 0;
            }
        }
    }
    info.walkable = walk.into();
    f.t.w.maps.get_mut(&FIXTURE_MAP).unwrap().info = Box::leak(Box::new(info));
    let (boxed, near, far) = (f.mob((-500, 0)), f.mob((800, 0)), f.mob((0, 1100)));
    let ids = [f.id(boxed), f.id(far), f.id(near)];
    f.t.w.actor_mut(f.partner).unwrap().visible_actors.extend(ids);
    f.ai.check_aggro(&mut f.t.w);
    assert_eq!((f.hate(boxed), f.hate(near), f.hate(far)), (None, Some(20), None));
}

/// A ranged partner follows its owner about one cell behind, not at its attack range.
#[test]
fn ranged_partner_follows_close() {
    let mut f = Fx::new((0, 0), (400, 0));
    f.partner_mut().base_data = Some(data(6.0));
    f.partner_mut().ai_mode = 2;
    f.ai.attack_update(&mut f.t.w);
    assert!(f.ai.commands.contains_key(&CmdName::Chase), "no chase toward an owner 4 cells away");
}

/// An owner behind a wall it cannot walk around: the partner jumps next to it instead of walking a partial path.
#[test]
fn unreachable_owner_smoke_jump() {
    let mut f = Fx::new((0, 0), (1500, 0));
    let mut info = f.t.w.maps[&FIXTURE_MAP].info.clone();
    let wall = lumeris_db::global::pos_x16to8(700, 256);
    let mut walk = info.walkable.to_vec();
    for y in 0..256usize {
        walk[y * 256 + usize::from(wall)] = 0;
    }
    info.walkable = walk.into();
    f.t.w.maps.get_mut(&FIXTURE_MAP).unwrap().info = Box::leak(Box::new(info));
    f.partner_mut().ai_mode = 2;
    // inside the jump debounce the partner waits and remembers the owner is unreachable
    f.ai.back_timer = Instant::now() + Duration::from_secs(5);
    f.ai.attack_update(&mut f.t.w);
    assert!(f.ai.owner_blocked && !f.ai.commands.contains_key(&CmdName::Chase));
    assert_eq!(f.pos(), (0, 0));
    f.ai.back_timer = ago(1);
    f.ai.attack_update(&mut f.t.w);
    assert!(!f.ai.commands.contains_key(&CmdName::Chase));
    assert!(!f.ai.owner_blocked);
    let (x, y) = f.pos();
    assert!(len(x, y, 1500, 0) <= 150.0, "partner at ({x}, {y})");
}

/// Custom sheet 1 of `f` with `rows` of (condition, reaction) cubes, all learned; evaluation due now.
fn sheet(f: &mut Fx, rows: &[(u16, u16)]) {
    let p = f.partner_mut();
    p.ai_mode = 3;
    for (i, &(c, r)) in rows.iter().enumerate() {
        let i = u8::try_from(i).unwrap();
        p.ai_conditions.insert(i, c);
        p.ai_reactions.insert(i, r);
        p.equipcubes_condition.push(c);
        if (65011..=65015).contains(&r) {
            p.equipcubes_activeskill.push(r);
        } else {
            p.equipcubes_action.push(r);
        }
    }
    f.ai.next_custom_eval = None;
}

/// A refused skill row (silence, too little MP) takes the 1 s retry and the next row runs in the same evaluation;
/// actions still run under silence and the refused cast costs no MP.
#[test]
fn refused_rule_falls_through() {
    for silenced in [true, false] {
        let mut f = Fx::new((0, 0), (1000, 0));
        sheet(&mut f, &[(65001, 65012), (65005, 65022)]);
        let a = f.t.w.actor_mut(f.partner).unwrap();
        if silenced {
            a.buff.set(lumeris_db::buff::BuffFlag::Silence, true);
        } else {
            (a.mp, a.max_mp) = (5, 100);
        }
        assert!(f.ai.evaluate_custom_ai(&mut f.t.w), "silenced {silenced}: the return row fired");
        assert!(f.ai.commands.contains_key(&CmdName::Move));
        assert!(f.ai.rule_next[&0] < Instant::now() + Duration::from_millis(1100), "row 0 retries in 1 s");
        assert!(!f.ai.skill_cd.contains_key(&SUPPORT));
        assert_eq!(f.t.w.actor(f.partner).unwrap().mp, if silenced { 0 } else { 5 });
    }
}

/// Silence refuses a magic skill row but not a non-magic one: the row below fires (Partner/AI/Study, 瞑想 under
/// silence).
#[test]
fn silence_spares_non_magic_skills() {
    let mut f = Fx::new((0, 0), (100, 0));
    sheet(&mut f, &[(65005, 65012), (65006, 65013)]);
    f.t.w.actor_mut(f.partner).unwrap().buff.set(lumeris_db::buff::BuffFlag::Silence, true);
    assert!(f.ai.evaluate_custom_ai(&mut f.t.w));
    assert!(!f.ai.skill_cd.contains_key(&SUPPORT));
    assert!(f.ai.skill_cd.contains_key(&lumeris_map_core::testkit::FIXTURE_SELF_ATTACK_SKILL));
}

/// Silence keys on the magic flag, not the cost: a non-magic MP skill still fires, a magic skill is refused.
#[test]
fn silence_checks_magic_not_mp() {
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((100, 0));
    f.ai.atk.dest = Some(mob);
    sheet(&mut f, &[(65002, 65011)]);
    f.t.w.actor_mut(f.partner).unwrap().buff.set(lumeris_db::buff::BuffFlag::Silence, true);
    assert!(f.ai.evaluate_custom_ai(&mut f.t.w), "10 MP attack skill without the magic flag");
    assert!(!f.ai.can_use_skill(&f.t.w, true), "magic skill, whatever its cost");
    assert!(f.ai.can_use_skill(&f.t.w, false));
    let id = f.id(mob).0;
    assert!(!f.ai.cast_skill(&mut f.t.w, lumeris_map_core::testkit::FIXTURE_MAGIC_ATTACK_SKILL, 1, id, 100, 0, true), "magic skill without MP cost");
}

/// Under silence the random skill row draws only among the non-magic skills: one skill in the draw, the attack fires.
#[test]
fn silence_random_skill_skips_magic() {
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((50, 0));
    f.partner_mut().equipcubes_activeskill = vec![65015, 65011];
    f.t.w.actor_mut(f.partner).unwrap().buff.set(lumeris_db::buff::BuffFlag::Silence, true);
    f.script([0]);
    assert!(f.ai.cast_random_equipped_skill(&mut f.t.w, mob));
    assert_eq!(f.draws(), [(0, 0)]);
    assert!(f.ai.skill_cd.contains_key(&lumeris_map_core::testkit::FIXTURE_ATTACK_SKILL));
}

/// A custom-AI support cast keeps only the skill's own cooldown (0 here); the same skill from a thinking mode keeps
/// the 30 s support cooldown.
#[test]
fn custom_support_has_no_30s_cap() {
    for (force, capped) in [(true, false), (false, true)] {
        let mut f = Fx::new((0, 0), (100, 0));
        let id = f.id(f.pc).0;
        assert!(f.ai.cast_skill(&mut f.t.w, SUPPORT, 1, id, 100, 0, force));
        assert_eq!(f.ai.skill_cd[&SUPPORT] > Instant::now() + Duration::from_secs(20), capped);
    }
}

/// A thinking-mode support skill picked on a mob lands on the master, so the range is measured to the master; a
/// refused cast costs no MP.
#[test]
fn support_range_is_to_the_master() {
    for (master_x, ok) in [(1000, false), (100, true)] {
        let mut f = Fx::new((0, 0), (master_x, 0));
        let mob = f.mob((50, 0));
        let a = f.t.w.actor_mut(f.partner).unwrap();
        (a.mp, a.max_mp) = (100, 100);
        let id = f.id(mob).0;
        assert_eq!(f.ai.cast_skill(&mut f.t.w, SUPPORT, 1, id, 50, 0, false), ok, "master at {master_x}");
        assert_eq!(f.t.w.actor(f.partner).unwrap().mp, if ok { 90 } else { 100 });
    }
}

/// 自分の敵 is the partner's current target only: a hated mob it is not attacking does not count.
#[test]
fn own_enemy_is_the_current_target() {
    let mut f = Fx::new((0, 0), (100, 0));
    let (hated, target) = (f.mob((100, 0)), f.mob((300, 0)));
    f.ai.hate.insert(f.id(hated), 50);
    f.t.w.actor_mut(target).unwrap().hp = 200;
    assert!(!f.ai.check_condition(&f.t.w, 13, 100), "no current target");
    f.ai.atk.dest = Some(target);
    assert!(f.ai.check_condition(&f.t.w, 13, 20) && !f.ai.check_condition(&f.t.w, 13, 19));
}

/// An attack skill does not fire on a <master> row nor a support skill on an <enemy> row: the row falls through.
#[test]
fn skill_must_suit_the_row_target() {
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((100, 0));
    f.ai.atk.dest = Some(mob);
    sheet(&mut f, &[(65002, 65012), (65001, 65011)]);
    assert!(!f.ai.evaluate_custom_ai(&mut f.t.w));
    assert!(f.ai.skill_cd.is_empty());
    let mut f = Fx::new((0, 0), (100, 0));
    let mob = f.mob((100, 0));
    f.ai.atk.dest = Some(mob);
    sheet(&mut f, &[(65002, 65011)]);
    assert!(f.ai.evaluate_custom_ai(&mut f.t.w), "attack skill on the enemy row");
}

/// A self-centred attack skill (target 1, range 0) fires on a <self> row and falls through on an <enemy> row.
#[test]
fn self_centred_skill_only_on_self_row() {
    let self_atk = lumeris_map_core::testkit::FIXTURE_SELF_ATTACK_SKILL;
    for (cond, fires) in [(65006, true), (65002, false)] {
        let mut f = Fx::new((0, 0), (100, 0));
        let mob = f.mob((50, 0));
        f.ai.atk.dest = Some(mob);
        sheet(&mut f, &[(cond, 65013)]);
        assert_eq!(f.ai.evaluate_custom_ai(&mut f.t.w), fires, "condition {cond}");
        assert_eq!(f.ai.skill_cd.contains_key(&self_atk), fires);
    }
}

/// 待機 / 戻る are skipped while the partner targets an enemy; 戻る is skipped on the master's cell.
#[test]
fn move_actions_skip_while_fighting() {
    let mut f = Fx::new((0, 0), (1000, 0));
    let mob = f.mob((100, 0));
    sheet(&mut f, &[(65005, 65021)]);
    f.ai.atk.dest = Some(mob);
    assert!(!f.ai.evaluate_custom_ai(&mut f.t.w), "standby ignored while fighting");
    f.ai.atk.dest = None;
    f.ai.rule_next.clear();
    f.ai.next_custom_eval = None;
    assert!(f.ai.evaluate_custom_ai(&mut f.t.w), "standby with no enemy");
    let mut f = Fx::new((0, 0), (0, 0));
    sheet(&mut f, &[(65005, 65022)]);
    assert!(!f.ai.evaluate_custom_ai(&mut f.t.w), "return on the master's cell");
}

/// Puts the owner (HP 900/1000) and a new mate (HP 300/1000, at (200, 0)) of `f` in one party; returns the mate.
fn party(f: &mut Fx) -> ActorKey {
    let (_, mate) = f.t.add_pc(FIXTURE_MAP, 200, 0);
    let pid = lumeris_db::ids::PartyId(1);
    let mut party = lumeris_db::social::party::Party { id: pid, ..Default::default() };
    for k in [f.pc, mate] {
        let pc = f.t.w.pc_mut(k).unwrap();
        pc.party_id = Some(pid);
        (pc.hp, pc.max_hp) = (if k == mate { 300 } else { 900 }, 1000);
        party.new_member(lumeris_db::social::MemberRef { char_id: pc.char_id, name: pc.name.clone(), job: pc.job });
    }
    f.t.w.social.parties.insert(pid, party);
    f.ai.rule_next.clear();
    f.ai.next_custom_eval = None;
    mate
}

/// Which of `ks` a skill-cast packet (0x1392) sent to the owner names; drains the owner's queue.
fn cast_on<const N: usize>(f: &mut Fx, ks: [ActorKey; N]) -> [bool; N] {
    let casts: Vec<Vec<u8>> = f.t.sent(f.sid).into_iter().filter(|p| p.starts_with(&[0x13, 0x92])).collect();
    ks.map(|k| {
        let id = f.id(k).0.to_be_bytes();
        casts.iter().any(|p| p.windows(4).any(|w| w == id))
    })
}

/// Kills party member `k`: HP 0 and the dead flag.
fn kill(f: &mut Fx, k: ActorKey) {
    let a = f.t.w.actor_mut(k).unwrap();
    a.hp = 0;
    a.buff.set(lumeris_db::buff::BuffFlag::Dead, true);
}

/// <仲間> is a party member within reach, lowest HP % first; with no party the row does not fire. A dead mate stays
/// a candidate, so a revive row reaches it.
#[test]
fn ally_target_is_a_party_member() {
    let mut f = Fx::new((0, 0), (100, 0));
    sheet(&mut f, &[(65004, 65012)]);
    assert!(!f.ai.evaluate_custom_ai(&mut f.t.w), "no party");
    let mate = party(&mut f);
    assert!(f.ai.evaluate_custom_ai(&mut f.t.w));
    assert_eq!(cast_on(&mut f, [mate]), [true]);
    let mut f = Fx::new((0, 0), (100, 0));
    sheet(&mut f, &[(65004, 65014)]);
    let mate = party(&mut f);
    kill(&mut f, mate);
    assert!(f.ai.evaluate_custom_ai(&mut f.t.w), "revive on the dead mate");
    assert_eq!(cast_on(&mut f, [mate]), [true]);
}

/// A <仲間> skill the first candidate refuses goes to the next one: a heal skips the dead mate (0 %) and lands on
/// the owner.
#[test]
fn ally_refused_tries_next_member() {
    let mut f = Fx::new((0, 0), (100, 0));
    sheet(&mut f, &[(65004, 65012)]);
    let mate = party(&mut f);
    kill(&mut f, mate);
    assert!(f.ai.evaluate_custom_ai(&mut f.t.w));
    let owner = f.pc;
    assert_eq!(cast_on(&mut f, [owner, mate]), [true, false]);
}

/// `reset_rule_timers` clears the row timers and the sheet throttle: an armed row fires on the next evaluation. A
/// second reset within 2 s does nothing.
#[test]
fn reset_rule_timers_rearms_rows() {
    let mut f = Fx::new((0, 0), (1000, 0));
    sheet(&mut f, &[(65005, 65022)]);
    f.ai.rule_next.insert(0, Instant::now() + Duration::from_secs(999));
    f.ai.next_custom_eval = Some(Instant::now() + Duration::from_secs(5));
    assert!(!f.ai.evaluate_custom_ai(&mut f.t.w), "armed");
    f.ai.reset_rule_timers();
    assert!(f.ai.rule_next.is_empty() && f.ai.next_custom_eval.is_none());
    assert!(f.ai.evaluate_custom_ai(&mut f.t.w), "fires after the reset");
    f.ai.reset_rule_timers();
    assert!(!f.ai.rule_next.is_empty(), "a second reset within 2 s is ignored");
    f.ai.last_rule_reset = Some(Instant::now() - Duration::from_secs(2));
    f.ai.reset_rule_timers();
    assert!(f.ai.rule_next.is_empty(), "2 s later the reset runs again");
}

/// A free-setting condition cube uses the HP % and target the player set; without them the row never fires.
#[test]
fn free_setting_row_uses_player_values() {
    for (stored, mob_hp, fires) in [(Some((50u8, 3u8)), 400, true), (Some((50, 3)), 600, false), (None, 400, false)] {
        let mut f = Fx::new((0, 0), (100, 0));
        let mob = f.mob((100, 0));
        f.t.w.actor_mut(mob).unwrap().hp = mob_hp;
        f.ai.atk.dest = Some(mob);
        sheet(&mut f, &[(65003, 65011)]);
        if let Some(v) = stored {
            f.partner_mut().ai_free.insert(0, v);
        }
        assert_eq!(f.ai.evaluate_custom_ai(&mut f.t.w), fires, "{stored:?} at hp {mob_hp}");
    }
}

/// Learning a cube keeps the active born skills castable; a passive born skill is never in the attack list.
#[test]
fn born_skills_survive_cube_changes() {
    lumeris_map_core::hooks::install(crate::hooks_impl::HOOKS);
    let mut f = Fx::new((0, 0), (100, 0));
    let mut d = (*data(1.0)).clone();
    d.born_skills = vec![ATTACK, lumeris_map_core::testkit::FIXTURE_PASSIVE_SKILL];
    f.partner_mut().base_data = Some(Arc::new(d));
    f.partner_mut().equipcubes_activeskill = vec![65012];
    ai_in_rt(&mut f);
    lumeris_map_core::partner::partner::set_partner_skills(&mut f.t.w, f.partner);
    let list = lumeris_map_core::partner::with_partner_ai(&mut f.t.w, f.partner, |ai, _| ai.mode_mut().event_attacking.clone());
    assert_eq!(list, Some(vec![(SUPPORT, 20), (ATTACK, 20)]));
}
