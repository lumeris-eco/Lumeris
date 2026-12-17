//! Script API for content windows and wars. The modal openers set their window flag, send the UI and poll the flag
//! without the lock (100 ms for DEM, 500 ms for Iris and dual job) until the client closes the window.

use std::time::Duration;

use lumeris_db::data::gd;
use lumeris_db::event::DefWar;
use lumeris_db::global::PcRace;
use lumeris_db::item::{ContainerType, ItemType, SearchType};

use crate::content::{ContentSession, defwar, dem, dual_job, iris, odwar};
use crate::packets::content as pk;
use crate::script::ctx::{ScriptCtx, ScriptResult};

const DEM_POLL: Duration = Duration::from_millis(100);
const IRIS_POLL: Duration = Duration::from_millis(500);

impl ScriptCtx {
    /// Polls `open` on the run's session until it is false or the session is gone.
    async fn wait_window(&mut self, poll: Duration, open: fn(&ContentSession) -> bool) -> ScriptResult {
        loop {
            let still = self.with(|w, h| h.sid.and_then(|s| w.sessions.get(&s)).is_some_and(|s| open(&s.content)))?;
            if !still {
                return Ok(());
            }
            self.sleep(poll).await?;
        }
    }

    /// Sends `packets` and sets the window flag with `set`; false when the run has no session.
    fn open_window(&mut self, packets: Vec<Vec<u8>>, set: fn(&mut ContentSession)) -> Result<bool, crate::script::ctx::ScriptError> {
        self.with(|w, h| {
            let Some(sid) = h.sid else { return false };
            let Some(s) = w.sessions.get_mut(&sid) else { return false };
            set(&mut s.content);
            for p in packets {
                w.send(sid, p);
            }
            true
        })
    }

    fn is_dem(&mut self) -> Result<bool, crate::script::ctx::ScriptError> {
        self.pc_mut(|p| p.race == PcRace::Dem)
    }

    /// Adds `n` CL to a DEM (clamped to the max CL, with its level-up); the CL gained, 0 for a non-DEM.
    pub fn add_cl(&mut self, n: i16) -> Result<i16, crate::script::ctx::ScriptError> {
        self.with(|w, h| dem::add_cl(w, h.pc, n))
    }

    /// Opens the Iris gacha window and waits until it closes.
    pub async fn open_iris_gacha(&mut self) -> ScriptResult {
        if self.open_window(vec![pk::iris_gacha_ui_open()], |f| f.iris_gacha = true)? {
            self.wait_window(IRIS_POLL, |f| f.iris_gacha).await?;
        }
        Ok(())
    }

    /// Opens the add-slot window; an empty list answers add-slot-result(0) without a window.
    pub async fn item_add_slot(&mut self) -> ScriptResult {
        let opened = self.with(|w, h| {
            let Some(sid) = h.sid else { return false };
            let list = iris::add_slot_list(w, h.pc);
            if list.is_empty() {
                w.send(sid, pk::iris_add_slot_result(pk::ADD_SLOT_FAILED));
                return false;
            }
            if let Some(s) = w.sessions.get_mut(&sid) {
                s.content.iris_add_slot = true;
            }
            crate::combat::skill::send_skill_dummy(w, sid, 2090, 1);
            w.send(sid, pk::iris_add_slot_item_list(&list));
            true
        })?;
        if opened {
            self.wait_window(IRIS_POLL, |f| f.iris_add_slot).await?;
        }
        Ok(())
    }

    /// Opens the Iris card assembly window: the upgradable cards of the body bag plus owned support items.
    pub async fn iris_card_assemble(&mut self) -> ScriptResult {
        let opened = self.with(|w, h| {
            let Some(sid) = h.sid else { return false };
            let Ok(pc) = w.pc(h.pc) else { return false };
            let t = &gd().items.items;
            let mut cards: Vec<(u32, u32)> = pc
                .inventory
                .get_container(ContainerType::Body)
                .iter()
                .filter(|i| i.base_data(t).item_type == ItemType::IRIS_CARD)
                .filter(|i| gd().iris.cards.get(&i.id).is_some_and(|c| c.next_card != 0))
                .map(|i| (i.slot, i.id))
                .collect();
            if cards.is_empty() {
                w.send(sid, pk::iris_card_assemble_result(pk::ASSEMBLE_NO_ITEM));
                return false;
            }
            for id in [16003600, 16003700, 16003701, 16003702, 16003703, 10087100, 10087101] {
                if !cards.iter().any(|c| c.1 == id)
                    && crate::item::count_item(w, h.pc, id) > 0
                    && let Some(i) = pc.inventory.get_item_by(id, SearchType::ItemId)
                {
                    cards.push((i.slot, id));
                }
            }
            if let Some(s) = w.sessions.get_mut(&sid) {
                s.content.iris_card_assemble = true;
            }
            crate::combat::skill::send_skill_dummy(w, sid, 2091, 1);
            let slots: Vec<u32> = cards.iter().map(|c| c.0).collect();
            w.send(sid, pk::iris_card_assemble_list(&slots));
            true
        })?;
        if opened {
            self.wait_window(IRIS_POLL, |f| f.iris_card_assemble).await?;
        }
        Ok(())
    }

    /// Opens the DEM CL window (DEM only) and waits until it closes.
    pub async fn dem_cl(&mut self) -> ScriptResult {
        self.dem_cl_open()?;
        self.dem_cl_wait().await
    }

    /// Opens the DEM CL window (DEM only) without waiting, so the NPC can go on talking while it is open.
    pub fn dem_cl_open(&mut self) -> ScriptResult {
        if !self.is_dem()? {
            return Ok(());
        }
        let p = self.pc_mut(|p| pk::dem_cost_limit(p.ep_used, dem::ep_required(p).wrapping_sub(p.ep_used)))?;
        self.open_window(vec![p], |f| f.dem_cl_buy = true)?;
        Ok(())
    }

    /// Waits until the DEM CL window opened by [`Self::dem_cl_open`] closes (at once when it is not open).
    pub async fn dem_cl_wait(&mut self) -> ScriptResult {
        self.wait_window(DEM_POLL, |f| f.dem_cl_buy).await
    }

    /// Opens the DEM parts window (DEM only).
    pub async fn dem_parts(&mut self) -> ScriptResult {
        if !self.is_dem()? {
            return Ok(());
        }
        if self.open_window(vec![pk::dem_parts()], |f| f.dem_parts = true)? {
            self.wait_window(DEM_POLL, |f| f.dem_parts).await?;
        }
        Ok(())
    }

    /// True when a DEMIC chip is still in the bags (a chip set on the panel leaves the bag).
    pub fn has_unset_chips(&mut self) -> Result<bool, crate::script::ctx::ScriptError> {
        self.pc_mut(|p| {
            // the four bags; the golem warehouse (last) is not carried
            p.inventory.bags_in_slot_order().take(4).any(|(_, items)| items.iter().any(|i| gd().econ.chips.get(i.id).is_some()))
        })
    }

    /// Opens the DEM IC window (DEM only; the normal panels) and waits until it closes.
    pub async fn dem_ic(&mut self) -> ScriptResult {
        self.dem_ic_open()?;
        self.dem_ic_wait().await
    }

    /// Opens the DEM IC window (DEM only) without waiting, so the NPC can go on talking while it is open.
    pub fn dem_ic_open(&mut self) -> ScriptResult {
        if !self.is_dem()? {
            return Ok(());
        }
        // a closed alpha or beta page gives its chips back before the panel opens
        self.with(|w, h| dem::return_expired_pages(w, h.pc, chrono::Local::now().naive_local()))?;
        let p = self.pc_mut(dem::demic_window)?;
        self.open_window(p, |f| f.demic = true)?;
        Ok(())
    }

    /// Waits until the DEM IC window opened by [`Self::dem_ic_open`] closes (at once when it is not open).
    pub async fn dem_ic_wait(&mut self) -> ScriptResult {
        self.wait_window(DEM_POLL, |f| f.demic).await
    }

    /// Opens the DEM chip shop (no race check).
    pub async fn dem_chip_shop(&mut self) -> ScriptResult {
        let p = self.pc_mut(|p| dem::chip_shop_window(p))?;
        if self.open_window(vec![p], |f| f.chip_shop = true)? {
            self.wait_window(DEM_POLL, |f| f.chip_shop).await?;
        }
        Ok(())
    }

    /// Opens the dual job window and waits until it closes.
    pub async fn open_dual_job_ui(&mut self, change_dual_job: bool) -> ScriptResult {
        let opened = self.with(|w, h| {
            h.sid.map(|sid| dual_job::open_window(w, sid, change_dual_job)).is_some()
        })?;
        if opened {
            self.wait_window(IRIS_POLL, |f| f.change_dual_job).await?;
        }
        Ok(())
    }

    /// The PC may apply for the ODWar on `map` now.
    pub fn odwar_can_apply(&mut self, map: u32) -> Result<bool, crate::script::ctx::ScriptError> {
        self.with(|w, _| odwar::can_apply(w, map, chrono::Local::now().naive_local()))
    }

    /// Revives an ODWar symbol.
    pub fn odwar_revive_symbol(&mut self, map: u32, symbol: u8) -> Result<odwar::ReviveResult, crate::script::ctx::ScriptError> {
        self.with(|w, _| odwar::revive_symbol(w, map, i32::from(symbol)))
    }

    /// The ODWar on `map` is in its defence part.
    pub fn odwar_is_defence(&mut self, map: u32) -> Result<bool, crate::script::ctx::ScriptError> {
        self.with(|w, _| odwar::is_defence(w, map))
    }

    /// Adds a defence war entry to `map`.
    pub fn defwar_add(&mut self, map: u32, d: DefWar) -> ScriptResult {
        self.with(|w, _| defwar::add(w, map, d))
    }

    /// Sets a defence war entry (`number` = the war's current number).
    pub fn defwar_set(&mut self, map: u32, id: u32, number: u8, r1: u8, r2: u8) -> ScriptResult {
        self.with(|w, _| defwar::set(w, map, id, number, r1, r2))
    }

    /// Sends the defence war result.
    #[allow(clippy::too_many_arguments)]
    pub fn defwar_result(&mut self, map: u32, r1: u8, r2: u8, exp: i32, jexp: i32, cp: i32, u: u8) -> ScriptResult {
        self.with(|w, _| defwar::result(w, map, r1, r2, exp, jexp, cp, u))
    }

    /// Sends the defence war state of `map`.
    pub fn defwar_state(&mut self, map: u32, rate: u8) -> ScriptResult {
        self.with(|w, _| defwar::state(w, map, rate))
    }

    /// Sends the defence war states of several maps.
    pub fn defwar_states(&mut self, rates: &[(u32, u8)]) -> ScriptResult {
        self.with(|w, _| defwar::states(w, rates))
    }

    /// Clears the defence wars of `map`.
    pub fn defwar_map_clear(&mut self, map: u32) -> ScriptResult {
        self.with(|w, _| defwar::map_clear(w, map))
    }

    /// Clears every defence war.
    pub fn defwar_all_clear(&mut self) -> ScriptResult {
        self.with(|w, _| defwar::all_clear(w))
    }
}
