//! Ring castle expansion: the attraction and furniture slot purchases.

use lumeris_db::econ::garden::FfGarden;
use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::pc as pk;
use crate::world::World;

const ATTRACTION: u32 = 1;
const FURNITURE: u32 = 2;
const STEP_COST: u32 = 2500;

/// The castle garden of the player's ring.
fn my_ff(w: &mut World, sid: SessionId) -> Option<&mut FfGarden> {
    let ring = w.session_pc(sid).and_then(|k| w.pc(k)).ok()?.ring_id?;
    // the ring's live castle garden is the one held in `w.housing.ff`
    Some(&mut w.housing.ff.get_mut(&ring)?.ff)
}

/// The expansion window for one category: steps bought, current cap and the next step's cost (0 at the max).
pub fn expansion_window(ff: &FfGarden, category: u32) -> Vec<u8> {
    let (steps, cap, max) = if category == FURNITURE {
        (ff.furniture_expand_steps, ff.max_furniture_count(), 20)
    } else {
        (ff.attraction_expand_steps, ff.max_attraction_count(), 8)
    };
    pk::expansion_window(0, category, steps, cap, if steps >= max { 0 } else { STEP_COST })
}

/// Handles the expansion window open request (0x20AE).
pub fn on_expansion_window_open(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let out = match my_ff(w, sid) {
        None => vec![pk::get_expansion_result(0xFF)],
        Some(ff) => vec![
            pk::get_expansion_result(0),
            pk::ff_expand_point(ff.expand_point),
            expansion_window(ff, ATTRACTION),
            expansion_window(ff, FURNITURE),
        ],
    };
    for b in out {
        w.send(sid, b);
    }
    Ok(())
}

/// One expansion purchase: the reply packets, `Err` holding the lone result packet.
pub fn purchase(ff: Option<&mut FfGarden>, category: u32) -> Result<Vec<Vec<u8>>, Vec<u8>> {
    let Some(ff) = ff else {
        return Err(pk::set_expansion_result(category, -1));
    };
    let furniture = category == FURNITURE;
    let steps = if furniture { ff.furniture_expand_steps } else { ff.attraction_expand_steps };
    if steps >= if furniture { 20 } else { 8 } {
        return Err(pk::set_expansion_result(category, -2));
    }
    if ff.expand_point < STEP_COST {
        return Err(pk::set_expansion_result(category, -3));
    }
    ff.expand_point -= STEP_COST;
    if furniture {
        ff.furniture_expand_steps = steps + 1;
    } else {
        ff.attraction_expand_steps = steps + 1;
    }
    Ok(vec![
        pk::set_expansion_result(category, 0),
        pk::ff_expand_point(ff.expand_point),
        expansion_window(ff, category),
    ])
}

/// Handles the expansion purchase request (0x20A8).
pub fn on_set_expansion(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    // a short packet reads category 0 (attraction); `amount` is ignored
    let category = match p.get_u32_at(2) {
        Ok(0) | Err(_) => ATTRACTION,
        Ok(c) => c,
    };
    // security: only the ring leader or castle-right holders may spend the ring's shared points
    let pc = w.session_pc(sid).and_then(|k| w.pc(k))?;
    let (ring, c) = (pc.ring_id, pc.char_id);
    if ring.is_some_and(|r| !crate::housing::ff_garden::has_ff_right(w, r, c)) {
        w.send(sid, pk::set_expansion_result(category, -1));
        return Ok(());
    }
    let out = match purchase(my_ff(w, sid), category) {
        Ok(out) => {
            // save the ring's garden
            if let Some(r) = w.session_pc(sid).and_then(|k| w.pc(k)).ok().and_then(|p| p.ring_id) {
                crate::housing::save_ff(w, r);
            }
            out
        }
        Err(e) => vec![e],
    };
    for b in out {
        w.send(sid, b);
    }
    Ok(())
}
