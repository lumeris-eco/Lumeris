//! Harvest box and farm: harvesting a ring castle's crops by hand, and the periodic auto-harvest.

use chrono::NaiveDateTime;
use lumeris_db::data::gd;
use lumeris_db::econ::farm::CropPlot;
use lumeris_db::econ::garden::FfGarden;
use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::housing::harvestbox;
use crate::world::World;

const OK: u8 = 0;
const ERR1: u8 = 1;
const ERR2: u8 = 2;
const MAX_ITERATIONS: usize = 1000;
const AUTO_MAX_ITERATIONS: usize = 5000;

/// Handles c-harvestbox (0x2141). The packet's target id and action are not used, so nothing is read.
pub fn on_harvest_box(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let now = chrono::Utc::now().naive_utc();
    harvest_crops(w, sid, now);
    Ok(())
}

/// (product, count) of one plot; product 0 = no crop info. `minimum` gives the first product, count 1.
fn resolve_product(w: &mut World, plot: &CropPlot, minimum: bool) -> (u32, u16) {
    let crops = &gd().econ.crops;
    let Some(info) = crops.get(plot.seed_item_id) else { return (0, 0) };
    let products = crops.products(info.category);
    let n = products.len();
    if n == 0 {
        return (0, 0);
    }
    if minimum {
        return (products[0], 1);
    }
    let love = plot.love_rate.clamp(0, 100) as usize;
    let min_idx = (n * love / 200).min(n - 1);
    // intentional: the draw includes `n`, and `idx == n` is clamped to the last product, so it gets double weight
    let idx = usize::try_from(w.rnd(i32::try_from(min_idx).unwrap_or(i32::MAX), i32::try_from(n).unwrap_or(i32::MAX)))
        .map_or(min_idx, |i| i.min(n - 1));
    let count = (1 + plot.growth_rate.max(0) / 100).clamp(1, 5);
    (products[idx], count as u16)
}

/// Hand harvest of the PC's ring castle into the harvest box. Another planter's crop is free to take after 3 days
/// past maturity; from day 7 a crop gives the minimum yield. A full box stops the run.
pub fn harvest_crops(w: &mut World, sid: SessionId, now: NaiveDateTime) {
    let pc = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()).map(|p| (p.ring_id, p.char_id));
    let ring = pc.and_then(|(r, _)| r).filter(|r| w.housing.ff.get(r).is_some_and(|s| !s.ff.crop_plots.is_empty()));
    let (Some(ring), Some((_, me))) = (ring, pc) else {
        w.send(sid, harvestbox(0, 0, ERR1));
        return;
    };
    let mut out = Vec::new();
    let (mut harvested, mut changed) = (0, false);
    let Some(plots) = w.housing.ff.get(&ring).map(|s| s.ff.crop_plots.clone()) else { return };
    for plot in plots.iter().take(MAX_ITERATIONS) {
        if plot.harvested || !plot.is_mature(now) {
            continue;
        }
        let day = plot.days_since_mature(now);
        if day <= 3 && plot.planter_char_id != me.0 {
            continue;
        }
        let (product, count) = resolve_product(w, plot, day >= 7);
        let Some(ff) = w.housing.ff.get_mut(&ring).map(|s| &mut s.ff) else { return };
        if product == 0 {
            remove_plot(ff, plot);
            changed = true;
            out.push(harvestbox(plot.plot_id, 0, ERR1));
            continue;
        }
        if ff.harvest_box.add(product, i32::from(count)) == 0 {
            out.push(harvestbox(plot.plot_id, product, ERR2));
            break;
        }
        remove_plot(ff, plot);
        ff.farm_harvest_count = ff.farm_harvest_count.saturating_add(1);
        ff.recalc_farm_level();
        changed = true;
        harvested += 1;
        out.push(harvestbox(plot.plot_id, product, OK));
    }
    for p in out {
        w.send(sid, p);
    }
    if changed {
        super::save_ff(w, ring);
    }
    // intentional: also sent after an ERR1/ERR2 line, so the client then gets two results
    if harvested == 0 {
        w.send(sid, harvestbox(0, 0, ERR1));
    }
}

/// Removes the first plot equal to the snapshot entry; whole entries are compared because plot ids can repeat.
fn remove_plot(ff: &mut FfGarden, plot: &CropPlot) {
    if let Some(i) = ff.crop_plots.iter().position(|p| p == plot) {
        ff.crop_plots.remove(i);
    }
}

/// Auto-harvest of one castle: crops 7 days past maturity go to the box as one minimum-yield product; a full box
/// loses the crop. True if anything changed.
pub fn auto_harvest_ring(ff: &mut FfGarden, now: NaiveDateTime) -> bool {
    let crops = &gd().econ.crops;
    let mut changed = false;
    for plot in ff.crop_plots.clone().iter().take(AUTO_MAX_ITERATIONS) {
        if plot.harvested || !plot.is_mature(now) || plot.days_since_mature(now) < 7 {
            continue;
        }
        let product = crops.get(plot.seed_item_id).and_then(|i| crops.products(i.category).first().copied());
        if let Some(p) = product {
            ff.harvest_box.add(p, 1);
        }
        remove_plot(ff, plot);
        ff.farm_harvest_count = ff.farm_harvest_count.saturating_add(1);
        ff.recalc_farm_level();
        changed = true;
    }
    changed
}

/// Auto-harvests every loaded castle with an id and saves the changed ones. The periodic task (every 600000 ms,
/// first run after 60000 ms) lives in the timed module and calls this.
pub fn auto_harvest_all(w: &mut World, now: NaiveDateTime) {
    let changed: Vec<_> = w
        .housing
        .ff
        .iter_mut()
        .filter(|(_, s)| s.ff.ff_id != 0)
        .filter_map(|(r, s)| auto_harvest_ring(&mut s.ff, now).then_some(*r))
        .collect();
    for r in changed {
        super::save_ff(w, r);
    }
}
