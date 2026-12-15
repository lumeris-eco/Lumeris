//! The addition framework (lifecycle vectors, the placeholder table, inline self-end order, `remove_only` keeping the
//! timer, detach, apply gates) and the boosts.

use std::any::Any;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::additions::{
    self as ad, AdditionCore, BaseKind, Behavior, Buff, Class, FnBehavior, boost, factory,
};
use lumeris_map_core::events::EventType;
use lumeris_map_core::hooks::StatDeltas;
use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld, op};
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;
use tokio::time::Instant;

type Log = Arc<Mutex<Vec<String>>>;

/// What the slot `name` holds right now: "buff", "placeholder" or "absent".
fn slot(w: &World, a: ActorKey, name: &str) -> &'static str {
    match w.resolve(a).and_then(|x| x.actor.status.additions.get(name)) {
        None => "absent",
        Some(o) if o.as_any().downcast_ref::<Buff>().is_some() => "buff",
        Some(_) => "placeholder",
    }
}

/// A recording behaviour: logs each handler with the slot state of its own name; optional flag set on start.
struct Rec {
    log: Log,
    flag: Option<BuffFlag>,
    /// Inside `update`: 0 nothing, 1 `end_self` (inline), 2 `remove` (deferred).
    self_end: u8,
}

impl Rec {
    fn push(&self, w: &World, a: ActorKey, c: &AdditionCore, what: &str) {
        self.log.lock().unwrap().push(format!("{what} {} {}", c.name, slot(w, a, &c.name)));
    }
    fn set(&self, w: &mut World, a: ActorKey, on: bool) {
        if let Some(f) = self.flag {
            w.actor_mut(a).unwrap().buff.set(f, on);
            broadcast(w, EventType::BuffChange, None, a, true);
        }
    }
}

impl Behavior for Rec {
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        self.push(w, a, c, "start");
        self.set(w, a, true);
    }
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        self.push(w, a, c, "end");
        self.set(w, a, false);
    }
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        self.push(w, a, c, "update");
        match self.self_end {
            1 => {
                let me = &mut *self;
                ad::end_self(w, a, c, |w, a, c| me.end(w, a, c));
            }
            2 => ad::remove(w, a, &c.name.clone()),
            _ => {}
        }
        self.push(w, a, c, "after");
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

fn rec(log: &Log, name: &str, kind: BaseKind, l: i32, p: i32) -> Buff {
    rec_with(log, name, kind, l, p, None, 0)
}

fn rec_with(log: &Log, name: &str, kind: BaseKind, l: i32, p: i32, flag: Option<BuffFlag>, self_end: u8) -> Buff {
    let class = if kind == BaseKind::Passive { Class::Passive } else { Class::DefaultBuff };
    let mut b = Buff::new(AdditionCore::new(name, kind, None, l, p), class);
    b.beh.push(Box::new(Rec { log: log.clone(), flag, self_end }));
    b
}

fn take(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.lock().unwrap())
}

fn pc(t: &mut TestWorld) -> (lumeris_map_core::ids::SessionId, ActorKey) {
    let (sid, k) = t.add_pc(FIXTURE_MAP, 100, 100);
    let a = t.w.actor_mut(k).unwrap();
    a.sight_range = 1000;
    a.invisible = false;
    t.sent(sid);
    (sid, k)
}

fn keys(w: &World, a: ActorKey) -> Vec<String> {
    w.resolve(a).unwrap().actor.status.additions.keys().map(str::to_owned).collect()
}

/// Word 0 of every 0x157C sent to `sid`.
fn buff_words(sent: &[Vec<u8>]) -> Vec<u32> {
    sent.iter().filter(|p| op(p) == 0x157C).map(|p| u32::from_be_bytes([p[6], p[7], p[8], p[9]])).collect()
}

// ---- framework vectors ----

#[tokio::test(start_paused = true)]
async fn v1_end_time() {
    let now = Instant::now() + Duration::from_secs(10);
    let ms = |l: i32| {
        let e = ad::end_time_after(now, l);
        if e >= now { (e - now).as_millis() as i64 } else { -((now - e).as_millis() as i64) }
    };
    assert_eq!([ms(1500), ms(61999), ms(500), ms(-1500)], [1000, 61000, 0, -1000]);
    assert_eq!(ad::rest_ms(Some(now + Duration::from_micros(100_900)), now), 100);
    assert_eq!(ad::rest_ms(Some(now - Duration::from_micros(1500)), now), -1);
    assert_eq!(ad::rest_ms(None, now), i32::MAX);
}

#[tokio::test(start_paused = true)]
async fn v2_plain_buff() {
    let mut t = TestWorld::new();
    let (sid, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| ad::apply(w, k, rec(&log, "X", BaseKind::Buff, 10000, 10000)));
    let start = t.sent(sid);
    assert!(!start.is_empty(), "start → calc_status + send_player_info");
    assert!(ad::get(&t.w, k, "X").unwrap().core.activated);
    t.advance(0).await;
    assert_eq!(take(&log), ["start X absent", "update X placeholder", "after X placeholder"]);
    t.advance(9999).await;
    assert!(take(&log).is_empty());
    t.sent(sid);
    t.advance(1).await;
    assert_eq!(take(&log), ["end X absent"]);
    assert!(!t.sent(sid).is_empty(), "end → calc_status + send_player_info");
    assert!(!ad::has(&t.w, k, "X"));
    assert!(t.w.detached_additions.is_empty());
}

#[tokio::test(start_paused = true)]
async fn v11_field_regen_mp() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    t.step(|w| boost::field_regen(w, k, 12000, 1));
    // after the start's `calc_status`, before the first tick
    let a = t.w.actor_mut(k).unwrap();
    a.max_mp = 1234;
    a.mp = 0;
    let mp = |t: &TestWorld| t.w.actor(k).unwrap().mp;
    t.advance(0).await;
    assert_eq!(mp(&t), 123);
    t.advance(5000).await;
    assert_eq!(mp(&t), 246);
    t.advance(5000).await;
    assert_eq!(mp(&t), 369);
    assert!(ad::has(&t.w, k, "FieldRegen_MP"));
    t.advance(5000).await;
    // t = 15000: rest -3000 → end (its `calc_status` recomputes `max_mp`)
    assert!(!ad::has(&t.w, k, "FieldRegen_MP"));
}

#[tokio::test(start_paused = true)]
async fn v13_extension() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| ad::apply(w, k, rec(&log, "X", BaseKind::Buff, 10000, 10000)));
    t.advance(3000).await;
    t.step(|w| ad::set_total_lifetime(w, k, "X", 15000));
    assert_eq!(ad::get(&t.w, k, "X").unwrap().core.lifetime_ms, 15000);
    take(&log);
    t.advance(7000).await;
    assert_eq!(take(&log), ["update X placeholder", "after X placeholder"], "t = 10000: rest 5000");
    t.advance(9999).await;
    assert!(take(&log).is_empty());
    t.advance(1).await;
    assert_eq!(take(&log), ["end X absent"], "t = 20000, not 15000");
}

#[tokio::test(start_paused = true)]
async fn replace_order() {
    let mut t = TestWorld::new();
    let (sid, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| {
        ad::apply(w, k, rec_with(&log, "Stun", BaseKind::Buff, 10000, 10000, Some(BuffFlag::Stun), 0));
        ad::apply(w, k, rec(&log, "Other", BaseKind::Buff, 10000, 10000));
    });
    let a = ad::get(&t.w, k, "Stun").unwrap().core.serial;
    t.sent(sid);
    take(&log);
    t.advance(1000).await;
    take(&log);
    t.step(|w| ad::apply(w, k, rec_with(&log, "Stun", BaseKind::Buff, 10000, 10000, Some(BuffFlag::Stun), 0)));
    assert_eq!(take(&log), ["end Stun absent", "start Stun absent"]);
    let sent = t.sent(sid);
    assert_eq!(buff_words(&sent), [0, 1 << 8], "A end BC (Stun off) then B start BC (Stun on)");
    let first_bc = sent.iter().position(|p| op(p) == 0x157C).unwrap();
    let second_bc = sent.iter().rposition(|p| op(p) == 0x157C).unwrap();
    assert!(second_bc > first_bc + 1, "A's calc_status + send_player_info between the two BCs");
    assert!(sent.len() > second_bc + 1, "B's calc_status + send_player_info after its BC");
    assert_eq!(keys(&t.w, k), ["Stun", "Other"], "B occupies A's former slot");
    let b = ad::get(&t.w, k, "Stun").unwrap();
    assert_ne!(b.core.serial, a);
    assert!(b.core.activated);
}

#[tokio::test(start_paused = true)]
async fn clear_task_addition_order() {
    let mut t = TestWorld::new();
    let (sid, k) = pc(&mut t);
    let log = Log::default();
    let add = |w: &mut World, n: &str, f: BuffFlag| {
        ad::apply(w, k, rec_with(&log, n, BaseKind::Buff, 60000, 60000, Some(f), 0))
    };
    t.step(|w| {
        add(w, "Poison", BuffFlag::Poison);
        add(w, "Stun", BuffFlag::Stun);
        add(w, "Sleep", BuffFlag::Sleep);
        ad::remove(w, k, "Stun");
        add(w, "Silence", BuffFlag::Silence);
    });
    assert_eq!(keys(&t.w, k), ["Poison", "Silence", "Sleep"]);
    t.sent(sid);
    take(&log);
    t.step(|w| ad::clear_task_addition(w, k));
    assert_eq!(buff_words(&t.sent(sid)), [0x18, 0x08, 0x00]);
    assert_eq!(take(&log), ["end Poison absent", "end Silence absent", "end Sleep absent"]);
    assert!(keys(&t.w, k).is_empty());
}

// ---- placeholder table, one test per row ----

#[tokio::test(start_paused = true)]
async fn placeholder_row_timer_update() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| ad::apply(w, k, rec(&log, "X", BaseKind::Other, 5000, 1000)));
    t.advance(0).await;
    assert_eq!(take(&log), ["start X absent", "update X placeholder", "after X placeholder"]);
    assert_eq!(slot(&t.w, k, "X"), "buff", "swapped back after the callback");
}

#[tokio::test(start_paused = true)]
async fn placeholder_row_timer_end() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| {
        ad::apply(w, k, rec(&log, "B", BaseKind::SkillCd, 1000, 1000));
        // no game passive is timed, but the path is generic: a timed passive stays in the map during its end
        ad::apply(w, k, rec(&log, "P", BaseKind::Passive, 1000, 1000));
    });
    t.advance(1000).await;
    let l = take(&log);
    assert!(l.contains(&"end B absent".to_owned()), "{l:?}");
    assert!(l.contains(&"end P placeholder".to_owned()), "{l:?}");
    assert_eq!(slot(&t.w, k, "B"), "absent");
    assert_eq!(slot(&t.w, k, "P"), "buff", "a passive does not remove itself");
    assert!(!ad::get(&t.w, k, "P").unwrap().core.timer.is_some_and(|x| t.w.task_active(x)));
}

#[test]
fn placeholder_row_start_from_apply() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| ad::apply(w, k, rec(&log, "X", BaseKind::Buff, 5000, 5000)));
    assert_eq!(take(&log), ["start X absent"]);
}

#[test]
fn placeholder_row_end_from_remove() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| {
        ad::apply(w, k, rec(&log, "B", BaseKind::Buff, 5000, 5000));
        ad::apply(w, k, rec(&log, "P", BaseKind::Passive, 0, 0));
    });
    take(&log);
    t.step(|w| {
        ad::remove(w, k, "B");
        ad::remove(w, k, "P");
    });
    assert_eq!(take(&log), ["end B absent", "end P absent"]);
    assert!(keys(&t.w, k).is_empty());
}

#[test]
fn placeholder_row_end_from_idioms() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    let both = |w: &mut World| {
        ad::apply(w, k, rec(&log, "B", BaseKind::Buff, 5000, 5000));
        ad::apply(w, k, rec(&log, "P", BaseKind::Passive, 0, 0));
    };
    t.step(both);
    take(&log);
    t.step(|w| {
        ad::end_only(w, k, "B");
        ad::end_only(w, k, "P");
    });
    assert_eq!(take(&log), ["end B absent", "end P placeholder"]);
    assert_eq!(keys(&t.w, k), ["P"], "end_only: Buff removes itself, a passive stays");
    t.step(|w| ad::end_and_remove(w, k, "P"));
    assert_eq!(take(&log), ["end P placeholder"]);
    assert!(keys(&t.w, k).is_empty());
    t.step(both);
    take(&log);
    assert_eq!(keys(&t.w, k), ["P", "B"], "the last freed slot is reused first (SlotDict)");
    t.step(|w| ad::clear_task_addition(w, k));
    assert_eq!(take(&log), ["end P placeholder", "end B absent"]);
    t.step(both);
    take(&log);
    let order = keys(&t.w, k);
    t.step(|w| {
        ad::apply(w, k, rec(&log, "B", BaseKind::Buff, 5000, 5000));
        ad::apply(w, k, rec(&log, "P", BaseKind::Passive, 0, 0));
    });
    // the old passive is ended but stays in the addition map until the new one's start has run
    assert_eq!(take(&log), ["end B absent", "start B absent", "end P placeholder", "start P buff"]);
    assert_eq!(keys(&t.w, k), order, "a replacement keeps the slot");
}

#[tokio::test(start_paused = true)]
async fn placeholder_row_self_end_in_update() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| ad::apply(w, k, rec_with(&log, "R", BaseKind::Buff, 60000, 1000, None, 1)));
    take(&log);
    t.advance(0).await;
    // the end runs inline (placeholder already gone), then the update continues on the held object
    assert_eq!(take(&log), ["update R placeholder", "end R absent", "after R absent"]);
    assert_eq!(slot(&t.w, k, "R"), "absent");
    t.advance(5000).await;
    assert!(take(&log).is_empty(), "the timer stopped with the inline end");
    assert!(t.w.detached_additions.is_empty());
}

// ---- inline end order (Zombie: BC Dead → end BC → HPU; Recovery: end → heal) ----

/// Zombie-shaped update: kill → BC(Dead) → `end_self` (the "Zombie" addition ends inline) → HPU.
struct ZombieLike;

fn zombie_end(w: &mut World, a: ActorKey, _: &mut AdditionCore) {
    w.actor_mut(a).unwrap().buff.set(BuffFlag::Zombie, false);
    broadcast(w, EventType::BuffChange, None, a, true);
}

impl Behavior for ZombieLike {
    fn start(&mut self, w: &mut World, a: ActorKey, _: &mut AdditionCore) {
        w.actor_mut(a).unwrap().buff.set(BuffFlag::Zombie, true);
    }
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        let x = w.actor_mut(a).unwrap();
        x.hp = 0;
        x.buff.set(BuffFlag::Dead, true);
        broadcast(w, EventType::BuffChange, None, a, true);
        ad::end_self(w, a, c, zombie_end);
        broadcast(w, EventType::HpmpspUpdate, None, a, true);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[tokio::test(start_paused = true)]
async fn zombie_inline_end_order() {
    let mut t = TestWorld::new();
    let (sid, k) = pc(&mut t);
    t.step(|w| {
        let mut b = Buff::new(AdditionCore::new("Zombie", BaseKind::Buff, None, i32::MAX, 10000), Class::Zombie);
        b.beh.push(Box::new(ZombieLike));
        ad::apply(w, k, b);
    });
    t.sent(sid);
    t.advance(0).await;
    let sent = t.sent(sid);
    let bcs: Vec<usize> = (0..sent.len()).filter(|&i| op(&sent[i]) == 0x157C).collect();
    assert_eq!(buff_words(&sent), [(1 << 9), (1 << 9)], "BC(Dead + Zombie) then BC(Zombie off, Dead kept)");
    let w5 = |p: &Vec<u8>| u32::from_be_bytes([p[26], p[27], p[28], p[29]]);
    assert_eq!((w5(&sent[bcs[0]]), w5(&sent[bcs[1]])), (1, 0));
    let hpu = sent.iter().rposition(|p| op(p) != 0x157C).unwrap();
    assert!(hpu > bcs[1], "HPU after the end's packets");
    assert!(!ad::has(&t.w, k, "Zombie"));
}

#[tokio::test(start_paused = true)]
async fn recovery_inline_end_then_heal() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    let mut b = rec_with(&log, "Marionette_HPRecovery", BaseKind::Buff, 60000, 1000, None, 1);
    b.core.name = "Marionette_HPRecovery".into();
    t.step(|w| ad::apply(w, k, b));
    take(&log);
    t.advance(0).await;
    let l = take(&log);
    assert_eq!(l.iter().map(|s| s.split(' ').next().unwrap()).collect::<Vec<_>>(), ["update", "end", "after"]);
}

#[tokio::test(start_paused = true)]
async fn deferred_remove_from_own_update() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| ad::apply(w, k, rec_with(&log, "fish", BaseKind::Buff, 60000, 1000, None, 2)));
    take(&log);
    t.advance(0).await;
    // Fish removes itself as its last statement: the end runs when the tick returns
    assert_eq!(take(&log), ["update fish placeholder", "after fish absent", "end fish absent"]);
    assert!(!ad::has(&t.w, k, "fish"));
    assert!(t.w.addition_pending.is_empty());
    t.advance(5000).await;
    assert!(take(&log).is_empty());
}

// ---- remove_only keeps the timer, detach ----

#[tokio::test(start_paused = true)]
async fn remove_only_keeps_timer() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| ad::apply(w, k, rec(&log, "MasterProtection", BaseKind::Buff, 5000, 5000)));
    t.advance(1000).await;
    t.step(|w| ad::remove_only(w, k, "MasterProtection"));
    assert!(!ad::has(&t.w, k, "MasterProtection"));
    assert_eq!(t.w.detached_additions.len(), 1);
    // a newer same-name object, longer-lived
    t.step(|w| ad::apply(w, k, rec(&log, "MasterProtection", BaseKind::Buff, 20000, 20000)));
    take(&log);
    t.advance(4000).await;
    // the newer one ticks at once; at t = 5000 the stale timer ends the old object, whose end removes the newer
    // one by name
    assert_eq!(
        take(&log),
        ["update MasterProtection placeholder", "after MasterProtection placeholder", "end MasterProtection absent"]
    );
    assert!(!ad::has(&t.w, k, "MasterProtection"));
    // the newer one is orphaned with its timer and still ends on its own
    assert_eq!(t.w.detached_additions.len(), 1);
    t.advance(16000).await;
    assert_eq!(take(&log), ["end MasterProtection absent"]);
    assert!(t.w.detached_additions.is_empty());
}

#[tokio::test(start_paused = true)]
async fn detach_ends_at_expiry() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    t.step(|w| ad::apply(w, k, rec(&log, "Parry", BaseKind::Buff, 3000, 3000)));
    take(&log);
    t.step(|w| ad::detach(w, k, "Parry"));
    assert!(!ad::has(&t.w, k, "Parry"));
    assert!(take(&log).is_empty(), "no end on detach");
    t.advance(3000).await;
    assert_eq!(take(&log), ["update Parry absent", "after Parry absent", "end Parry absent"]);
    assert!(t.w.detached_additions.is_empty());
}

// ---- apply gates ----

#[test]
fn apply_gates() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let log = Log::default();
    let mut off = rec(&log, "Off", BaseKind::Buff, 5000, 5000);
    off.core.enabled = false;
    let mut stored = rec(&log, "Stored", BaseKind::Passive, 0, 0);
    stored.core.if_activate = false;
    t.step(|w| {
        ad::apply(w, k, off);
        ad::apply(w, k, stored);
    });
    assert!(take(&log).is_empty());
    assert!(!ad::has(&t.w, k, "Off"));
    assert!(!ad::get(&t.w, k, "Stored").unwrap().core.activated);
    // `remove` of a non-activated one runs no end
    t.step(|w| ad::remove(w, k, "Stored"));
    assert!(take(&log).is_empty());
    t.w.pc_mut(k).unwrap().fictitious = true;
    t.step(|w| ad::apply(w, k, rec(&log, "F", BaseKind::Buff, 5000, 5000)));
    assert!(!ad::has(&t.w, k, "F"));
}

#[test]
fn variable_and_passive_value() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let mut b = Buff::new(AdditionCore::new("GoRiKi", BaseKind::Passive, None, 0, 0), Class::Passive);
    b.core.set_var("GoRiKi", 30);
    t.step(|w| ad::apply(w, k, b));
    assert_eq!(ad::variable(&t.w, k, "GoRiKi", "GoRiKi"), Some(30));
    assert_eq!(ad::variable(&t.w, k, "GoRiKi", "x"), None);
    assert_eq!(lumeris_map_core::status_calc::env(&t.w, k).goriki, Some(30));
    t.step(|w| ad::apply(w, k, Buff::new(AdditionCore::new("GoRiKi", BaseKind::Passive, None, 0, 0), Class::Passive)));
    assert_eq!(lumeris_map_core::status_calc::env(&t.w, k).goriki, Some(0), "indexer: 0 when the key is absent");
}

// ---- boosts and factory ----

#[tokio::test(start_paused = true)]
async fn boosts_apply_and_end() {
    let mut t = TestWorld::new();
    let (sid, k) = pc(&mut t);
    let d = StatDeltas { str: 5, vit: -3, hp: i16::MAX, ..Default::default() };
    t.step(|w| {
        boost::stat_boost(w, k, 2000, d);
        boost::speed_boost(w, k, 2000, 40);
        boost::cast_speed_boost(w, k, 2000, 70000);
    });
    let s = &t.w.actor(k).unwrap().status;
    assert_eq!((s.str_skill, s.vit_skill, s.hp_skill, s.speed_skill), (5, -3, i16::MAX, 40));
    assert_eq!(s.cspd_rate_skill, 100i16.wrapping_add(70000i32 as i16));
    assert!(t.w.actor(k).unwrap().buff.test(BuffFlag::MoveSpeedUp));
    let word3 = |p: &Vec<u8>| u32::from_be_bytes([p[18], p[19], p[20], p[21]]);
    assert!(t.sent(sid).iter().any(|p| op(p) == 0x157C && word3(p) & (1 << 3) != 0), "SpeedBoost start BC");
    t.advance(2000).await;
    let s = &t.w.actor(k).unwrap().status;
    assert_eq!((s.str_skill, s.vit_skill, s.hp_skill, s.speed_skill, s.cspd_rate_skill), (0, 0, 0, 0, 100));
    assert!(!t.w.actor(k).unwrap().buff.test(BuffFlag::MoveSpeedUp));
    assert!(keys(&t.w, k).is_empty());
}

#[tokio::test(start_paused = true)]
async fn boost_t4_long_lifetime_stays_timed() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    let thirty_days = 30 * 86_400_000u64;
    let t0 = Instant::now();
    t.step(|w| boost::recalc_buff(w, k, "CapacityBoost", thirty_days));
    let b = ad::get(&t.w, k, "CapacityBoost").unwrap();
    assert_eq!(b.core.end_time, Some(t0 + Duration::from_millis(thirty_days)));
    assert!(b.core.timer.is_some_and(|x| t.w.task_active(x)));
    t.advance(thirty_days - 1000).await;
    assert!(ad::has(&t.w, k, "CapacityBoost"));
    t.advance(1000).await;
    assert!(!ad::has(&t.w, k, "CapacityBoost"));
}

#[test]
fn factory_names() {
    let mut t = TestWorld::new();
    let (sid, k) = pc(&mut t);
    let w = &mut t.w;
    let shut = factory::create(w, k, "PartnerShutUp", 3000).unwrap();
    assert_eq!((shut.core.kind, shut.core.lifetime_ms, shut.core.period_ms), (BaseKind::Other, 3000, 3000));
    assert!(shut.beh.is_empty());
    assert_eq!(factory::create(w, k, "NotAtFreeTime", u64::MAX).unwrap().core.lifetime_ms, i32::MAX);
    assert!(factory::create(w, k, "StoneStatueKillCD", 20000).unwrap().behavior::<FnBehavior>().is_some());
    assert!(factory::create(w, k, "Nope", 1).is_none());
    let god = factory::create(w, k, "GodPossession", 60000).unwrap();
    t.step(|w| ad::apply(w, k, god));
    let s = &t.w.actor(k).unwrap().status;
    assert_eq!((s.min_matk_skill, s.max_matk_skill, s.def_add_skill, s.mdef_add_skill), (100, 100, 50, 50));
    t.sent(sid);
    t.step(|w| ad::remove(w, k, "GodPossession"));
    let s = &t.w.actor(k).unwrap().status;
    assert_eq!((s.min_matk_skill, s.def_add_skill), (0, 0));
    let ops: Vec<u16> = t.sent(sid).iter().map(|p| op(p)).collect();
    let off = ops.iter().position(|&o| o == 0x09EF).unwrap();
    assert_eq!(ops[off + 1], 0x09F0, "send_clear: possession off then visual, before calc_status/send_player_info");
    assert!(!ops.contains(&0x065E), "the possession icon is not an item boost panel");
}

#[tokio::test(start_paused = true)]
async fn head_mushroom_clears_at_its_end() {
    let mut t = TestWorld::new();
    let (_, k) = pc(&mut t);
    t.step(|w| ad::apply(w, k, ad::concrete::mushroom(60_000)));
    let flag = |t: &TestWorld| t.w.pc(k).unwrap().base.buff.test(BuffFlag::Mushroom);
    assert!(flag(&t));
    t.advance(59_999).await;
    assert!(flag(&t));
    t.advance(1).await;
    assert!(!flag(&t));
    assert!(!ad::has(&t.w, k, "Mushroom"));
}

#[tokio::test(start_paused = true)]
async fn hot_spring_town_rate_flag_and_death() {
    use lumeris_map_core::combat::additions::concrete::{HOT_SPRING, hot_spring};
    let mut t = TestWorld::new();
    let (sid, k) = pc(&mut t);
    t.step(|w| ad::apply(w, k, hot_spring(60_000)));
    let p = t.w.pc_mut(k).unwrap();
    (p.max_hp, p.hp, p.vit) = (2000, 0, 30);
    let flag = |t: &TestWorld| t.w.actor(k).unwrap().buff.test(BuffFlag::EffectOfHotSpring);
    assert!(flag(&t));
    t.advance(0).await;
    // 2000 * (100 + 30/3) / 2000
    assert_eq!(t.w.actor(k).unwrap().hp, 110);
    t.advance(5000).await;
    assert_eq!(t.w.actor(k).unwrap().hp, 220);
    t.step(|w| lumeris_map_core::combat::skill::on_pc_die(w, sid));
    assert!(!ad::has(&t.w, k, HOT_SPRING));
    assert!(!flag(&t));
}
