//! Addition slot order, mob abnormal resistances, field element layer, weapon/shield element and battle start.

use std::any::Any;
use std::path::Path;

use lumeris_db::actor::{ActorCommon, ActorMob, MobInfo};
use lumeris_db::data::{DataConfig, DataRoot, LoadCx};
use lumeris_db::global::Element;
use lumeris_db::item::ItemTables;
use lumeris_db::map::{ElementPlane, MapInfo};
use lumeris_db::status::{AdditionMap, AdditionObj};
use lumeris_db::{mob, treasure};

#[derive(Debug)]
struct Dummy(u32);

impl AdditionObj for Dummy {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

fn keys(m: &AdditionMap) -> Vec<&str> {
    m.keys().collect()
}

/// `AdditionMap` keeps insertion order, and a new key lands in the most recently freed slot.
#[test]
fn addition_map_slot_reuse_order() {
    let mut m = AdditionMap::default();
    for k in ["A", "B", "C", "D"] {
        assert!(m.insert(k.into(), Box::new(Dummy(0))).is_none());
    }
    assert!(m.remove("B").is_some());
    assert!(m.remove("D").is_some());
    m.insert("E".into(), Box::new(Dummy(1)));
    assert_eq!(keys(&m), ["A", "C", "E"]);
    m.insert("F".into(), Box::new(Dummy(2)));
    assert_eq!(keys(&m), ["A", "F", "C", "E"]);
    m.insert("G".into(), Box::new(Dummy(3)));
    assert_eq!(keys(&m), ["A", "F", "C", "E", "G"]);
    // replacing an existing key keeps its slot
    let old = m.insert("A".into(), Box::new(Dummy(9)));
    assert_eq!(old.and_then(|o| o.as_any().downcast_ref::<Dummy>().map(|d| d.0)), Some(0));
    assert_eq!(keys(&m), ["A", "F", "C", "E", "G"]);
    assert!(m.contains("F") && m.contains_key("F") && !m.contains("B"));
    if let Some(d) = m.get_mut("A").and_then(|a| a.as_any_mut().downcast_mut::<Dummy>()) {
        d.0 += 1;
    }
    assert_eq!(m.get("A").and_then(|a| a.as_any().downcast_ref::<Dummy>()).map(|d| d.0), Some(10));
    assert_eq!(m.len(), 5);
    assert!(m.remove("missing").is_none());
}

fn cx_mobs() -> Option<mob::MobDb> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../run");
    if !dir.join("DB").is_dir() {
        eprintln!("run/ missing: skipped");
        return None;
    }
    let r = DataRoot::new(dir);
    let cfg = DataConfig::from_labels("utf-8", "Shift_JIS").ok()?;
    let mut cx = LoadCx::new(&r, &cfg);
    let t = treasure::load(&mut cx).ok()?;
    mob::load(&mut cx, &ItemTables::default(), &t).ok()
}

/// Both `ActorMob::from_data` and `ActorMob::from_info` copy the mob's abnormal resistances into the actor-level
/// array.
#[test]
fn mob_abnormal_copied_to_actor() {
    let Some(db) = cx_mobs() else { return };
    // the shipped monster.csv has no non-zero resistance, so every mob is checked
    for d in db.mobs() {
        let m = ActorMob::from_data(&db, d.id).expect("known id");
        assert_eq!(m.abnormal, d.abnormal_status, "mob {}", d.id);
    }
    let d = db.mobs().next().expect("mobs loaded");

    let mut info = MobInfo::default();
    for (i, v) in info.abnormal.0.iter_mut().enumerate() {
        *v = i as i16 + 1;
    }
    let m = ActorMob::from_info(&db, d.id, &info).expect("known id");
    // MobData has 9 keys, so the skill-forbid slot (index 9) is never copied
    assert_eq!(m.abnormal.0, [1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);
}

/// The per-tile field element layer, uniform and grid planes, bounds-checked.
#[test]
fn field_element_layer() {
    let mut m = MapInfo { width: 3, height: 2, ..MapInfo::default() };
    m.elements[Element::Fire] = ElementPlane::Uniform(25);
    m.elements[Element::Dark] = ElementPlane::Grid(vec![0, 1, 2, 3, 4, 5].into_boxed_slice());
    assert_eq!(m.element_at(Element::Fire, 2, 1), Some(25));
    assert_eq!(m.element_at(Element::Dark, 2, 1), Some(5));
    assert_eq!(m.element_at(Element::Dark, 1, 0), Some(1));
    assert_eq!(m.element_at(Element::Water, 0, 0), Some(0));
    assert_eq!(m.element_at(Element::Fire, 3, 0), None);
    assert_eq!(m.element_at(Element::Dark, 0, 2), None);
}

/// `weapon_element` / `shield_element`: strict max over the four sources.
#[test]
fn weapon_and_shield_element() {
    let mut a = ActorCommon::default();
    assert_eq!((a.weapon_element(), a.shield_element()), (Element::Neutral, Element::Neutral));

    a.attack_elements[Element::Fire] = 10;
    a.status.attack_elements_item[Element::Water] = 5;
    a.status.attack_elements_skill[Element::Water] = 3;
    a.status.attackelements_iris[Element::Water] = 2;
    // Water ties Fire at 10: the earlier element wins
    assert_eq!(a.weapon_element(), Element::Fire);
    a.status.attackelements_iris[Element::Water] = 3;
    assert_eq!(a.weapon_element(), Element::Water);

    a.elements[Element::Holy] = -5;
    assert_eq!(a.shield_element(), Element::Neutral);
    a.status.elements_item[Element::Dark] = 1;
    a.status.elements_skill[Element::Earth] = 1;
    a.status.elements_iris[Element::Holy] = 6;
    // Earth 1 is found first; Holy 1 and Dark 1 do not beat it (strict)
    assert_eq!(a.shield_element(), Element::Earth);
    a.status.elements_iris[Element::Holy] = 8;
    assert_eq!(a.shield_element(), Element::Holy);

    // a positive Neutral is kept against an equal later element; an i32 sum that wraps negative never wins
    let mut b = ActorCommon::default();
    b.attack_elements[Element::Neutral] = 5;
    b.attack_elements[Element::Fire] = 5;
    assert_eq!(b.weapon_element(), Element::Neutral);
    b.attack_elements[Element::Neutral] = 0;
    b.attack_elements[Element::Fire] = i32::MAX;
    b.status.attack_elements_item[Element::Fire] = 1;
    b.status.attack_elements_skill[Element::Wind] = 1;
    assert_eq!(b.weapon_element(), Element::Wind);
}

/// `battle_start` lives on the actor, starts as `None` and is kept by copies.
#[test]
fn battle_start_on_actor() {
    let mut a = ActorCommon::default();
    assert!(a.battle_start.is_none());
    let t = std::time::Instant::now();
    a.battle_start = Some(t);
    assert_eq!(a.clone().battle_start, Some(t));
}
