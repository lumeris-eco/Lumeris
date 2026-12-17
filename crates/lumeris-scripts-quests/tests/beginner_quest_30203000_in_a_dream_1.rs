//! The Picture Showhouse of the first dream on the real server: the EXP and the hammer at the clicks, each race's
//! pages and the stat lesson's two choices.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_map_core::config::{self, Config};
use lumeris_scripts_quests::beginner_quest_30203000_in_a_dream_1::EVENTS;
use support::*;

const EMIL: u32 = 18001632;
const TITANIA: u32 = 18001635;
const DOMINION: u32 = 18001638;
const HAMMER: u32 = 60044200;
const AIRSHIP: u32 = 20081002;
const AIRSHIP_TIP: u32 = 0xF000_2008;

/// The picture path of the 0x067C packet in `v`, if any.
fn picture(v: &[Vec<u8>]) -> Option<String> {
    let p = v.iter().find(|p| op(p) == 0x067C)?;
    let n = usize::from(p[2]);
    Some(String::from_utf8_lossy(&p[3..3 + n - 1]).into_owned())
}

async fn start() -> Option<TestServer> {
    // quest EXP at 100 % so the amounts can be checked; the harness keeps the first config of the binary
    config::install(Config {
        port: 0,
        host: "127.0.0.1".into(),
        login_host: fake_login().addr.ip().to_string(),
        login_port: fake_login().addr.port(),
        login_pass: FAKE_PASSWORD.into(),
        client_encoding: "Shift_JIS".into(),
        hosted_maps: vec![FIXTURE_MAP, SECOND_MAP, AIRSHIP],
        sql_log: false,
        quest_rate: 100,
        ..Config::default()
    });
    support::start(&[EVENTS], &[AIRSHIP]).await
}

/// True when `s` is in the joined NPC lines (0x03F9, one line each: the bottom box drops the breaks) or in any
/// other packet (select options); a long line comes in several chunks.
fn text(v: &[Vec<u8>], s: &str) -> bool {
    let lines: Vec<u8> = v
        .iter()
        .filter(|p| op(p) == 0x03F9 && p[8] == 1)
        .flat_map(|p| p[10..10 + usize::from(p[9])].to_vec())
        .collect();
    let found = |b: &[u8]| b.windows(s.len()).any(|w| w == s.as_bytes());
    found(&lines) || v.iter().any(|p| found(p))
}

fn step(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["Dream_Step"])
}

fn exp(s: &TestServer, k: ActorKey) -> (u64, u64) {
    s.step(|w| {
        let p = w.pc(k).unwrap();
        (p.cexp, p.jexp)
    })
}

fn equip_hammer(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let it = items.new_item(HAMMER, true);
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::RightHand, it, items).unwrap();
    });
}

/// Talk 1 pays 600 and the hammer at once, talk 2 pays 1400 once the hammer is worn, and talk 3 pays nothing: the
/// quick choice still needs STR 10 before she wakes the PC.
#[tokio::test]
async fn emil_dream_pays_at_the_clicks_and_waits_for_the_stat() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dreamemil").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().str = 1);
    let (e0, j0) = exp(&s, k);

    let v = a.activate(&s, EMIL).await;
    assert!(text(&v, "Welcome!"));
    assert!(text(&v, "you of the Emil race"));
    assert!(text(&v, "I got quite off track there."));
    assert!(text(&v, "Let's try equipping the item!"));
    assert_eq!(step(&s, k), 1);
    assert_eq!(s.step(|w| count(w, k, HAMMER)), 1);
    assert_eq!(exp(&s, k), (e0 + 600, j0 + 600));
    assert_eq!(picture(&v), None);
    let v = a.select(1).await;
    assert_eq!(picture(&v).as_deref(), Some("interface/event/tutorial01.bmp"));

    // abuse: talking again without the hammer worn pays nothing
    let v = a.activate(&s, EMIL).await;
    assert!(text(&v, "Equip the [Sturdy Hammer] first"));
    assert_eq!(exp(&s, k), (e0 + 600, j0 + 600));

    equip_hammer(&s, k);
    let v = a.activate(&s, EMIL).await;
    assert!(text(&v, "Oh, it suits you!"));
    assert!(text(&v, "[STR] to [10]"));
    assert!(text(&v, "Let's assign my stats!"));
    assert_eq!(step(&s, k), 2);
    assert_eq!(exp(&s, k), (e0 + 2000, j0 + 2000));
    let v = a.select(1).await;
    assert!(text(&v, "If you want to be quick"));
    assert_eq!(picture(&v).as_deref(), Some("interface/event/tutorial02a.bmp"));
    assert_eq!(step(&s, k), 2);

    let v = a.activate(&s, EMIL).await;
    assert!(text(&v, "Not done yet? Raise [STR]"));
    assert_eq!(step(&s, k), 2);

    s.step(|w| w.pc_mut(k).unwrap().str = 10);
    let v = a.activate(&s, EMIL).await;
    assert!(text(&v, "Yes, I can feel"));
    assert_eq!(step(&s, k), 3);
    assert_eq!(exp(&s, k), (e0 + 2000, j0 + 2000));

    // the wake leaves the airship One Point for the next map load, shown once
    assert_eq!(s.step(|w| w.pc(k).unwrap().base.t_int["NextMapEvent"]), AIRSHIP_TIP as i32);
    let v = a.activate(&s, AIRSHIP_TIP).await;
    assert!(text(&v, "First, talk to [Amis]"));
    let v = a.activate(&s, AIRSHIP_TIP).await;
    assert!(!text(&v, "First, talk to [Amis]"));
    s.stop().await;
}

/// A Titania hears its own race pages, not the Emil ones.
#[tokio::test]
async fn titania_dream_reads_the_titania_pages() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dreamtitania").await;
    let v = a.activate(&s, TITANIA).await;
    assert!(text(&v, "Titania race come to train"));
    assert!(text(&v, "secretive"));
    assert!(!text(&v, "Emil race"));
    assert!(!text(&v, "why did you"));
    assert!(text(&v, "I got quite off track there."));
    s.stop().await;
}

/// The Dominion lesson asks for VIT 5, and "Let's assign my stats!" shows no quick page.
#[tokio::test]
async fn dominion_lesson_asks_for_vit_and_the_second_choice_ends() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dreamdominion").await;
    let k = a.key(&s);
    let v = a.activate(&s, DOMINION).await;
    assert!(text(&v, "your Dominion race"));
    a.select(1).await;
    equip_hammer(&s, k);
    let v = a.activate(&s, DOMINION).await;
    assert!(text(&v, "[VIT] to [5]"));
    let v = a.select(2).await;
    assert!(!text(&v, "If you want to be quick"));
    assert_eq!(picture(&v).as_deref(), Some("interface/event/tutorial02b.bmp"));
    has(&v, 0x05DD);
    assert_eq!(step(&s, k), 2);
    s.stop().await;
}

/// The camera and move tips come on the first load of a dream map only, for every race's map.
#[tokio::test]
async fn dream_map_tips_show_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dreamtips").await;
    let v = a.activate(&s, 30204000).await;
    assert!(text(&v, "Hold the right mouse button"));
    assert!(text(&v, "First, click the NPC [???]"));
    for map in [30203000, 30204000, 30205000] {
        let v = a.activate(&s, map).await;
        assert!(!text(&v, "Hold the right mouse button"));
    }
    s.stop().await;
}
