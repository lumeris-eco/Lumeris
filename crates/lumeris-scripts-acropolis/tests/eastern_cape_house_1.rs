//! Mama's carapace collection on the real server: the first talk, a counted hand-in, a cancelled trade and the
//! management menu that only GMs see. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::DFHJFlags;
use lumeris_scripts_acropolis::eastern_cape_house_1::EVENTS;
use support::*;

const MAMA: u32 = 11000330;
const CARAPACE: u32 = 10007500;
const OTHER: u32 = 10000000;
const TOTAL: &str = "Mamasan_Carapace";

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn dfhj(s: &TestServer, k: ActorKey, f: DFHJFlags) -> bool {
    s.step(|w| w.pc(k).unwrap().c_mask.test("DFHJ", f as i32))
}

fn started(s: &TestServer, k: ActorKey) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_value("DFHJ", DFHJFlags::ShellCollectStarted as i32, true));
}

fn total(s: &TestServer) -> i32 {
    s.step(|w| w.server_vars.ints.get(TOTAL).copied().unwrap_or(0))
}

fn slot(s: &TestServer, k: ActorKey, id: u32) -> u32 {
    s.step(|w| w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap().slot)
}

/// Trade item list (0x0A1B) offering `n` from each slot, no gold.
fn offer(slots: &[(u32, u16)]) -> Vec<u8> {
    let mut d = vec![0x0A, 0x1B, slots.len() as u8];
    slots.iter().for_each(|(s, _)| d.extend(s.to_be_bytes()));
    d.push(slots.len() as u8);
    slots.iter().for_each(|(_, n)| d.extend(n.to_be_bytes()));
    d.extend([0; 8]);
    d
}

#[tokio::test]
async fn first_talk_starts_the_collection() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    has(&a.activate(&s, MAMA).await, 0x05DD);
    assert!(dfhj(&s, k, DFHJFlags::ShellCollectStarted));
    assert_eq!(total(&s), 0);
}

#[tokio::test]
async fn handed_in_carapaces_add_to_the_total() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    started(&s, k);
    give(&s, k, CARAPACE, 7);
    give(&s, k, OTHER, 1);
    let (c, o) = (slot(&s, k, CARAPACE), slot(&s, k, OTHER));
    a.activate(&s, MAMA).await;
    has(&a.select(1).await, 0x0A0F);
    a.reply(&offer(&[(c, 5), (o, 1)])).await;
    has(&a.reply(&hex("0A 15 01")).await, 0x05DD);
    assert_eq!(total(&s), 5, "only the carapaces count");
    assert_eq!(s.step(|w| (count(w, k, CARAPACE), count(w, k, OTHER))), (2, 0));
}

#[tokio::test]
async fn a_cancelled_trade_counts_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    started(&s, k);
    give(&s, k, CARAPACE, 3);
    let c = slot(&s, k, CARAPACE);
    a.activate(&s, MAMA).await;
    a.select(1).await;
    a.reply(&offer(&[(c, 3)])).await;
    has(&a.reply(&hex("0A 16")).await, 0x05DD);
    assert_eq!(total(&s), 0);
    assert_eq!(s.step(|w| count(w, k, CARAPACE)), 3);
}

#[tokio::test]
async fn a_player_cannot_reach_the_management_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    started(&s, k);
    s.step(|w| {
        w.server_vars.ints.insert(TOTAL.into(), 150000);
        w.pc_mut(k).unwrap().c_mask.set_value("DFHJ", DFHJFlags::ShellCollect100k as i32, true);
    });
    // a player's first menu is the shop menu, so option 2 is the hand-in trade, not "Decrease"
    a.activate(&s, MAMA).await;
    has(&a.select(2).await, 0x0A0F);
    has(&a.reply(&hex("0A 16")).await, 0x05DD);
    assert_eq!(total(&s), 150000);
}
