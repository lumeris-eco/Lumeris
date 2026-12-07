//! Recycle Device trip back from the Secret Place on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_map_core::world::instance::{InstanceCreator, create_map_instance};
use lumeris_scripts_misc::m_12021000_west_fort_nibelung_hair_salon_1_1::EVENTS;
use support::*;

const DEVICE: u32 = 11003344;
const SECRET_PLACE: u32 = 31301001;
const ATTRACTION_ZONE: u32 = 31301000;

/// A stored return point that is another character's instance sends the PC to the Attraction Zone instead, and the
/// stored point is cleared.
#[tokio::test]
async fn foreign_instance_is_never_a_return_point() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[ATTRACTION_ZONE]).await else { return };
    let mut a = enter(&s, "recycle_a").await;
    let b = enter(&s, "recycle_b").await;
    let (ka, kb) = (a.key(&s), b.key(&s));
    let foreign = s.step(|w| {
        create_map_instance(w, InstanceCreator::Pc(kb), FIXTURE_MAP, FIXTURE_MAP, 1, 1, false, 999, false)
    });
    assert!(foreign != 0);
    s.step(|w| {
        let pc = w.pc_mut(ka).unwrap();
        pc.map_id = SECRET_PLACE;
        pc.c_int["Recycle_RetMap"] = foreign as i32;
        pc.c_int["Recycle_RetX"] = 10;
        pc.c_int["Recycle_RetY"] = 10;
    });
    a.activate(&s, DEVICE).await;
    a.select(5).await;
    wait_until(&s, 2000, |w| w.pc(ka).unwrap().map_id != SECRET_PLACE).await;
    let (map, ret) = s.step(|w| {
        let pc = w.pc(ka).unwrap();
        (pc.map_id, pc.c_int["Recycle_RetMap"])
    });
    assert_eq!(map, ATTRACTION_ZONE);
    assert_eq!(ret, 0);
    s.stop().await;
}
