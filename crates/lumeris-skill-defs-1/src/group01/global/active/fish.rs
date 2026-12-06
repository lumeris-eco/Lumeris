//! Fishing.
//! Registered ids: 10502.

use lumeris_db::econ::fish::{cast_reduction, is_rod};
use lumeris_db::item::EquipSlot;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::social::chat::send_system_text;
use lumeris_map_core::world::actors::possessed_actors;
use lumeris_skill::prelude::*;

/// -13 while possessed, off a fishing map or tile, without a rod in the right hand or without bait (the client shows
/// the three messages).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    let say = |w: &mut World, text: &str| {
        if let Some(sid) = w.session_of(s) {
            send_system_text(w, sid, text);
        }
    };
    if !possessed_actors(w, s).is_empty() {
        say(w, "Cannot fish while possessing");
        return -13;
    }
    let Ok(pc) = w.pc(s) else { return -13 };
    let Some(info) = w.maps.get(&pc.map_id).map(|m| &m.info) else { return -13 };
    if info.fish.is_empty() || u16::from(arg.x) >= info.width || u16::from(arg.y) >= info.height {
        return -13;
    }
    let t = info.canfish(arg.x, arg.y);
    if !((1..=255).contains(&t) || (41000000..42000000).contains(&t)) {
        return -13;
    }
    if !pc.inventory.equipment(EquipSlot::RightHand).is_some_and(|rod| is_rod(rod.id)) {
        say(w, "No fishing rod equipped");
        return -13;
    }
    if pc.equiped_bait_id != 0 {
        return 0;
    }
    say(w, "No bait");
    -13
}

/// The `"fish"` addition on the caster for 10000000 ms, period `60000 - cast_reduction(bait) * 1000` ms, with the
/// water group of the cast tile. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(a) = w.resolve(s).map(|a| &a.actor) else { return };
    let group = w.maps.get(&a.map_id).map_or("Freshwater", |m| water_group(m.info.canfish(arg.x, arg.y)));
    let bait = w.pc(s).map_or(0, |p| p.equiped_bait_id);
    let period = 60000 - i32::try_from(cast_reduction(bait)).unwrap_or(0) * 1000;
    additions::apply(w, s, concrete::fish(arg.skill.clone(), 10_000_000, period, group));
}

/// A 41Wxxxxx marker's W (1 Saltwater, 2 Muddy), else Freshwater.
fn water_group(marker: u32) -> &'static str {
    if !(41000000..42000000).contains(&marker) {
        return "Freshwater";
    }
    match (marker / 100000) % 10 {
        1 => "Saltwater",
        2 => "Muddy",
        _ => "Freshwater",
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// The fixture map has no canfish layer: -13, no addition.
    #[test]
    fn fish_try_cast_minus_13_off_water() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 10502).expect("10502 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 1), -13);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }

    /// A salt-water tile with no rod: -13 and the message; with `proc` forced: `fish` with the salt group.
    #[test]
    fn fish_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let map = lumeris_map_core::testkit::FIXTURE_MAP;
        if let Some(m) = fx.w().maps.get_mut(&map) {
            let mut info = m.info.clone();
            info.fish.insert(10 * info.width + 10, 41100005);
            m.info = Box::leak(Box::new(info));
        }
        let e = ROWS.iter().find(|e| e.id == 10502).expect("10502 registered");
        let pc = fx.pc;
        let mut arg = fx.arg(10502, 1, pc, pc);
        (arg.x, arg.y) = (10, 10);
        assert_eq!((e.try_cast)(fx.w(), pc, Some(pc), &mut arg), -13, "no rod");
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Apply { name: "fish".into(), target: pc, life: 10_000_000 }]);
        let b = additions::get(&fx.t.w, pc, "fish").and_then(|b| b.beh.iter().find_map(|x| x.as_any().downcast_ref::<concrete::FishBeh>().cloned()));
        assert_eq!(b.map(|b| b.water_group), Some("Saltwater".into()));
        assert_eq!(additions::get(&fx.t.w, pc, "fish").map(|b| b.core.period_ms), Some(60000));
    }

    #[test]
    fn fish_water_group() {
        assert_eq!(water_group(41000000), "Freshwater");
        assert_eq!(water_group(41100000), "Saltwater");
        assert_eq!(water_group(41250000), "Muddy");
        assert_eq!(water_group(41399999), "Freshwater");
        assert_eq!(water_group(7), "Freshwater");
    }
}
