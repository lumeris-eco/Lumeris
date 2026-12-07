//! The shared Token Jewel service on the real server: buying and selling, and the typed counts a modified client can
//! send. Each test prints "skipped" without PostgreSQL or the game data.

mod support;

use lumeris_map_core::script::EventDef;
use lumeris_scripts::base_event;
use lumeris_scripts::bases::{self, TOKEN_JEWEL};
use support::*;

const MERCHANT: u32 = 11000624;

static SET: [EventDef; 1] = [base_event!(MERCHANT, "Script.M10023100.S11000624", Npc, bases::token_jewel_service())];

/// Jewels held and gold.
fn state(s: &TestServer, k: lumeris_db::ids::ActorKey) -> (u32, i64) {
    s.step(|w| (count(w, k, TOKEN_JEWEL), w.pc(k).unwrap().gold()))
}

async fn buy(s: &TestServer, a: &mut Player, typed: &str) {
    a.activate(s, MERCHANT).await;
    a.select(1).await;
    a.select(1).await;
    a.reply(&input(typed)).await;
}

async fn sell(s: &TestServer, a: &mut Player, typed: &str) {
    a.activate(s, MERCHANT).await;
    a.select(2).await;
    a.select(1).await;
    a.reply(&input(typed)).await;
}

#[tokio::test]
async fn buy_takes_the_gold_and_refuses_bad_counts() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[&SET], &[]).await else { return };
    let mut a = enter(&s, "tjbuy").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(3_000_000));
    buy(&s, &mut a, "2").await;
    assert_eq!(state(&s, k), (2, 3_000_000 - 2_020_000));
    for typed in ["-1", "0", "70000", "4294967297", "3", "100", "abc"] {
        buy(&s, &mut a, typed).await;
        assert_eq!(state(&s, k), (2, 980_000), "typed {typed}");
    }
    s.stop().await;
}

#[tokio::test]
async fn sell_credits_the_gold_and_refuses_bad_counts() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[&SET], &[]).await else { return };
    let mut a = enter(&s, "tjsell").await;
    let k = a.key(&s);
    give(&s, k, TOKEN_JEWEL, 5);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(1_000));
    sell(&s, &mut a, "2").await;
    assert_eq!(state(&s, k), (3, 2_001_000));
    // negative, zero, past u16 and past i32, more than held
    for typed in ["-1", "-2147483648", "0", "65538", "4294967297", "4"] {
        sell(&s, &mut a, typed).await;
        assert_eq!(state(&s, k), (3, 2_001_000), "typed {typed}");
    }
    // the gold cap: 3 more would reach 101,001,000
    s.step(|w| w.pc_mut(k).unwrap().set_gold(98_000_000));
    sell(&s, &mut a, "3").await;
    assert_eq!(state(&s, k), (3, 98_000_000));
    sell(&s, &mut a, "1").await;
    assert_eq!(state(&s, k), (2, 99_000_000));
    s.stop().await;
}
