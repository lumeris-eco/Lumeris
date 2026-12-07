//! Downtown scenarios: the Lab Guide's DEM Customize Room, the medal Item Box and the Token Jewel service run on the
//! real server. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts::flags::DEMNewbie;
use lumeris_scripts_acropolis::agopolis_city_downtown_4::{
    COPPER_MEDAL, DEM_CUSTOMIZE_TEMPLATE, EVENTS, ITEM_BOX, LAB_GUIDE, TOKEN_JEWEL,
};
use support::*;

const GUILD_MERCHANT: u32 = 11000055;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[DEM_CUSTOMIZE_TEMPLATE as u32, 10023100]).await
}

#[tokio::test]
async fn lab_guide_opens_the_customize_room() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, LAB_GUIDE.id).await;
    a.select(2).await;
    let inst = s.step(|w| w.pc(k).unwrap().c_int["DEM_Customize_Map"]) as u32;
    assert_ne!(inst, 0, "instance created");
    assert!(flag(&s, k, DEMNewbie::MetLabGuide));
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == inst).await;
    s.stop().await;
}

#[tokio::test]
async fn lab_guide_replaces_the_previous_room() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    let mut rooms = Vec::new();
    for _ in 0..3 {
        a.activate(&s, LAB_GUIDE.id).await;
        a.select(2).await;
        let inst = s.step(|w| w.pc(k).unwrap().c_int["DEM_Customize_Map"]) as u32;
        wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == inst).await;
        rooms.push(inst);
    }
    let last = *rooms.last().unwrap();
    let live: Vec<u32> = s.step(|w| {
        w.maps.iter().filter(|(_, m)| m.inst.is_some() && m.ori_id == DEM_CUSTOMIZE_TEMPLATE as u32).map(|(&id, _)| id).collect()
    });
    assert_eq!(live, vec![last], "only the latest room is left: {rooms:?}");
    s.stop().await;
}

#[tokio::test]
async fn lab_guide_other_choices_change_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    a.activate(&s, LAB_GUIDE.id).await;
    has(&a.select(1).await, 0x05DD);
    assert!(!flag(&s, k, DEMNewbie::MetLabGuide));
    assert_eq!(s.step(|w| w.pc(k).unwrap().c_int["DEM_Customize_Map"]), 0);
    s.stop().await;
}

#[tokio::test]
async fn item_box_takes_one_medal_for_one_draw() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    give(&s, k, COPPER_MEDAL, 2);
    a.activate(&s, ITEM_BOX.id).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, COPPER_MEDAL)), 1);
    assert_eq!(s.step(|w| held(w, k).len()), 2, "one treasure drawn");
    s.stop().await;
}

#[tokio::test]
async fn item_box_gives_nothing_when_the_medal_leaves_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    give(&s, k, COPPER_MEDAL, 1);
    a.activate(&s, ITEM_BOX.id).await;
    a.select(1).await;
    // the medal is dropped while the handle menu is open
    s.step(|w| {
        let slot = w
            .pc(k)
            .unwrap()
            .inventory
            .bags_in_slot_order()
            .flat_map(|(_, b)| b)
            .find(|i| i.id == COPPER_MEDAL)
            .unwrap()
            .slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
    a.select(1).await;
    assert!(
        s.step(|w| held(w, k)).is_empty(),
        "no treasure without the medal"
    );
    s.stop().await;
}

#[tokio::test]
async fn token_jewels_buy_and_sell_for_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(3_000_000));
    a.activate(&s, GUILD_MERCHANT).await;
    a.select(6).await;
    a.select(1).await;
    a.select(1).await;
    a.reply(&input("2")).await;
    assert_eq!(
        s.step(|w| (count(w, k, TOKEN_JEWEL), w.pc(k).unwrap().gold())),
        (2, 3_000_000 - 2_020_000)
    );
    // sell one back
    a.activate(&s, GUILD_MERCHANT).await;
    a.select(6).await;
    a.select(2).await;
    a.select(1).await;
    a.reply(&input("1")).await;
    assert_eq!(
        s.step(|w| (count(w, k, TOKEN_JEWEL), w.pc(k).unwrap().gold())),
        (1, 1_980_000)
    );
    // three is more than the gold covers: nothing changes
    a.activate(&s, GUILD_MERCHANT).await;
    a.select(6).await;
    a.select(1).await;
    a.select(1).await;
    a.reply(&input("3")).await;
    assert_eq!(
        s.step(|w| (count(w, k, TOKEN_JEWEL), w.pc(k).unwrap().gold())),
        (1, 1_980_000)
    );
    s.stop().await;
}
