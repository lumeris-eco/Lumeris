//! Flying garden rope: calls the garden's rope to the PC.
//! Registered ids: 3250.

use lumeris_db::actor::{Actor, ActorEventType};
use lumeris_db::ids::CharId;
use lumeris_db::map::info::MapFlags;
use lumeris_map_core::l10n::{fmt_net, strings};
use lumeris_map_core::social::chat::send_system_text;
use lumeris_map_core::world::actors::{delete_actor, drop_actor};
use lumeris_skill::kit::ground::place_event;
use lumeris_skill::prelude::*;

const ROPE_EVENT: u32 = 0xF000_0100;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC with a flying garden calls its rope on a map with the `FGARDEN` flag; a rope whose event is gone is replaced;
/// otherwise fg-not-found / fg-cannot / fg-already-called. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(pc) = w.pc(s) else { return };
    let (has_garden, char_id, map_id) = (pc.fgarden.is_some(), pc.char_id, pc.map_id);
    let l = strings();
    if !has_garden {
        say(w, s, l.fg_not_found);
        return;
    }
    let fg_map = w.maps.get(&map_id).is_some_and(|m| m.info.flags.test(MapFlags::FGARDEN));
    match rope_of(w, char_id) {
        Some((_, ev)) if w.script.registry.contains(ev) => say(w, s, l.fg_already_called),
        _ if !fg_map => say(w, s, l.fg_cannot),
        old => {
            if let Some((k, _)) = old {
                delete_actor(w, k);
                drop_actor(w, k);
            }
            let name = w.pc(s).map(|p| p.name.clone()).unwrap_or_default();
            let title = l.fg_name.and_then(|t| fmt_net(t, &[&name])).unwrap_or_default();
            place_event(w, s, arg, ROPE_EVENT, 1000, ActorEventType::Rope, title);
        }
    }
}

fn say(w: &mut World, s: ActorKey, text: Option<&str>) {
    if let (Some(sid), Some(t)) = (w.session_of(s), text) {
        send_system_text(w, sid, t);
    }
}

/// The rope event actor this PC placed (key, event id), lowest actor id first.
/// Found by scanning the world, since the garden record has no runtime rope field; a rope that left the
/// map but is still held cannot exist here, so that case places a new rope like the no-rope branch. Upgrade with a
/// runtime rope field on the garden.
fn rope_of(w: &World, char_id: CharId) -> Option<(ActorKey, u32)> {
    w.actors
        .values()
        .filter_map(|a| match &a.actor {
            Actor::Event(e) if e.event_type == ActorEventType::Rope && e.caster == char_id => Some((a.rt.key, e.event_id)),
            _ => None,
        })
        .min_by_key(|(k, _)| k.id.0)
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// No flying garden: fg-not-found only.
    #[test]
    fn fg_rope_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 3250).expect("3250 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert!(rope_of(&fx.t.w, fx.t.w.pc(fx.pc).map(|p| p.char_id).unwrap_or_default()).is_none());
    }

    /// With a garden but off an FGarden map: fg-cannot, nothing placed.
    #[test]
    fn fg_rope_cannot_off_garden_map() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.w().pc_mut(pc) {
            p.fgarden = Some(Default::default());
        }
        let e = ROWS.iter().find(|e| e.id == 3250).expect("3250 registered");
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        let cid = fx.t.w.pc(pc).map(|p| p.char_id).unwrap_or_default();
        assert!(rope_of(&fx.t.w, cid).is_none());
    }

    /// On an FGarden map: the rope is placed (fg-name title); a second call is fg-already-called; once its event is
    /// gone the old rope is deleted and a new one placed.
    #[test]
    fn fg_rope_places_and_replaces() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(p) = fx.w().pc_mut(pc) {
            p.fgarden = Some(Default::default());
        }
        let map = lumeris_map_core::testkit::FIXTURE_MAP;
        if let Some(m) = fx.w().maps.get_mut(&map) {
            let mut info = m.info.clone();
            info.flags = MapFlags(info.flags.0 | MapFlags::FGARDEN.0);
            m.info = Box::leak(Box::new(info));
        }
        let e = ROWS.iter().find(|e| e.id == 3250).expect("3250 registered");
        let cid = fx.t.w.pc(pc).map(|p| p.char_id).unwrap_or_default();
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        let (first, ev) = rope_of(&fx.t.w, cid).expect("rope placed");
        assert_eq!(ev, ROPE_EVENT);
        let name = fx.t.w.pc(pc).map(|p| p.name.clone()).unwrap_or_default();
        let want = strings().fg_name.and_then(|t| fmt_net(t, &[&name])).unwrap_or_default();
        assert!(matches!(fx.t.w.actor(first), Ok(Actor::Event(e)) if e.title() == want));
        // the fixture has no 0xF0000100 pattern, so no event was registered: the rope is replaced
        assert!(!fx.t.w.script.registry.contains(ev));
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        let (second, _) = rope_of(&fx.t.w, cid).expect("new rope");
        assert!(fx.t.w.resolve(first).is_none() && first != second);
        fx.check_clean("3250");
    }
}
