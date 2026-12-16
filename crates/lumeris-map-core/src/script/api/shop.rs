//! Script openers of the item windows: NPC shops, warehouse, enhance, master enhance, exchange, fusion and synthesis.
//! Each sends its window, waits without the lock for the closing packet and then post-processes; the wait resolves
//! on the reply itself, no polling.

use std::time::Duration;

use lumeris_db::data::gd;
use lumeris_db::econ::shop::ShopType;
use lumeris_db::item::WarehousePlace;
use tokio::sync::oneshot;

use crate::ids::SessionId;
use crate::item::window::enhance::{ENHANCE_WAIT, FUSION_WAIT, opener_list};
use crate::item::window::exchange::EXCHANGE_WAIT;
use crate::item::window::{ItemWindowSession, ShopWindow, gold, set_gold, shop, state, ware};
use crate::packets::item_window::{self as P, FusionResult};
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::script::pending::Pending;
use crate::world::World;

fn enhance_slot(tx: oneshot::Sender<u32>) -> Pending {
    Pending::Other(ENHANCE_WAIT, tx)
}

fn exchange_slot(tx: oneshot::Sender<u32>) -> Pending {
    Pending::Other(EXCHANGE_WAIT, tx)
}

fn fusion_slot(tx: oneshot::Sender<u32>) -> Pending {
    Pending::Other(FUSION_WAIT, tx)
}

/// The bank gold of the session's account (0 without an account).
fn bank(w: &World, sid: SessionId) -> u32 {
    w.session(sid).ok().and_then(|s| s.account.as_ref()).map_or(0, |a| a.bank)
}

impl ScriptCtx {
    /// Runs `f` on the run's session window state (nothing for a run without a client).
    fn window_state(&mut self, f: impl FnOnce(&mut ItemWindowSession)) -> ScriptResult {
        self.with(|w, h| {
            if let Some(s) = h.sid.and_then(|sid| state(w, sid)) {
                f(s);
            }
        })
    }

    /// Opens a gold shop of `goods` at rate 1000.
    pub async fn open_shop_by_list_goods(&mut self, goods: &[u32]) -> ScriptResult {
        self.open_shop_by_list(1000, ShopType::None, goods).await
    }

    /// Opens a shop of `goods` with `rate` and currency `kind`. The goods are added to this run's list only for the
    /// time of the window, so the event's own goods stay intact.
    // the goods list belongs to this run, so one player's shop never changes another player's goods
    pub async fn open_shop_by_list(&mut self, rate: u32, kind: ShopType, goods: &[u32]) -> ScriptResult {
        let before = self.goods.len();
        self.goods.extend_from_slice(goods);
        let (run, all) = (self.run(), self.goods.clone());
        let pkt = self.with(|w, h| {
            let sid = h.sid?;
            let bank_none = bank(w, sid);
            let p = w.pc_mut(h.pc).ok()?;
            let (wallet, bank_) = match kind {
                ShopType::Cp => {
                    p.t_int["ShopType"] = 1;
                    (p.cp(), 0)
                }
                ShopType::ECoin => {
                    p.t_int["ShopType"] = 2;
                    (p.ecoin(), 0)
                }
                ShopType::None => (p.gold() as u32, bank_none),
                ShopType::Unknown => (0, 0),
            };
            p.status.buy_rate = rate as i16;
            if let Some(s) = state(w, sid) {
                s.shop = Some(ShopWindow { run, shop: None, goods: all, rate, sell: false });
            }
            Some(P::npc_shop_buy(rate, goods, wallet, bank_, kind as u8))
        })?;
        let Some(pkt) = pkt else {
            self.goods.truncate(before);
            return Err(ScriptError::PcGone);
        };
        let r = self.wait_reply(Some(pkt), Pending::Shop, None).await;
        self.goods.truncate(before);
        self.window_state(|s| s.shop = None)?;
        self.with(|w, h| {
            if let Ok(p) = w.pc_mut(h.pc) {
                p.status.buy_rate = 100;
                p.t_int["ShopType"] = 0;
            }
        })?;
        r.map(drop)
    }

    /// Opens the buy window of shop table entry `shop_id`; the server side closes after 30 s.
    pub async fn open_shop_buy(&mut self, shop_id: u32) -> ScriptResult {
        let Some(shop) = gd().econ.npc_shops.get(shop_id) else {
            tracing::error!("Shop ID {shop_id} not found in the shop table!");
            return self.say(131, "Error: Shop not found. Please contact a GM.");
        };
        let run = self.run();
        let pkt = self.with(|w, h| {
            let sid = h.sid?;
            let p = w.pc(h.pc).ok()?;
            let (wallet, bank_) = match shop.shop_type {
                ShopType::None => (p.gold() as u32, bank(w, sid)),
                ShopType::Cp => (p.cp(), 0),
                ShopType::ECoin => (p.ecoin(), 0),
                ShopType::Unknown => (0, 0),
            };
            if let Some(s) = state(w, sid) {
                s.shop = Some(ShopWindow { run, shop: Some(shop_id), ..Default::default() });
            }
            Some(P::npc_shop_buy(shop.sell_rate.wrapping_mul(5), &shop.goods, wallet, bank_, shop.shop_type as u8))
        })?;
        let pkt = pkt.ok_or(ScriptError::PcGone)?;
        // intentional: only this opener stops buying after 30 s; the client window stays open
        let r = self.wait_reply(Some(pkt), Pending::Shop, Some(Duration::from_secs(30))).await;
        if let Ok(None) = r {
            tracing::error!("Shop {shop_id} timeout after 30 seconds!");
        }
        self.window_state(|s| s.shop = None)?;
        r.map(drop)
    }

    /// Opens the buy window of the run's goods in event mode.
    pub async fn open_shop_buy_event(&mut self) -> ScriptResult {
        let (run, goods) = (self.run(), self.goods.clone());
        let pkt = self.with(|w, h| {
            let sid = h.sid?;
            let p = w.pc(h.pc).ok()?;
            let rate = (100 + i32::from(p.status.buy_rate)) as u32;
            let g = p.gold() as u32;
            let b = P::npc_shop_buy(rate, &goods, g, bank(w, sid), 0);
            if let Some(s) = state(w, sid) {
                s.shop = Some(ShopWindow { run, shop: None, goods, rate: 1000, sell: false });
            }
            Some(b)
        })?;
        let pkt = pkt.ok_or(ScriptError::PcGone)?;
        let r = self.wait_reply(Some(pkt), Pending::Shop, None).await;
        self.window_state(|s| s.shop = None)?;
        r.map(drop)
    }

    /// Opens the sell window of shop table entry `shop_id`. An unknown id is a script error.
    pub async fn open_shop_sell(&mut self, shop_id: u32) -> ScriptResult {
        let Some(shop) = gd().econ.npc_shops.get(shop_id) else {
            return Err(ScriptError::Msg(format!("shop {shop_id} not found")));
        };
        let run = self.run();
        self.window_state(|s| s.shop = Some(ShopWindow { run, shop: Some(shop_id), sell: true, ..Default::default() }))?;
        let pkt = P::npc_shop_sell(shop.buy_rate.wrapping_mul(10), shop.buy_limit);
        let r = self.wait_reply(Some(pkt), Pending::Shop, None).await;
        self.window_state(|s| s.shop = None)?;
        r.map(drop)
    }

    /// Opens the sell window in event mode; the limit is the event's `buy_limit`.
    pub async fn open_shop_sell_event(&mut self) -> ScriptResult {
        let (run, goods) = (self.run(), self.goods.clone());
        let (rate, buy_limit) = self.with(|w, h| {
            let limit = w.script.registry.get(h.event_id).map_or(2000, |d| d.buy_limit);
            (w.pc(h.pc).map_or(10, |p| (10 + i32::from(p.status.sell_rate)) as u32), limit)
        })?;
        self.window_state(|s| s.shop = Some(ShopWindow { run, shop: None, goods, sell: true, ..Default::default() }))?;
        let r = self.wait_reply(Some(P::npc_shop_sell(rate, buy_limit)), Pending::Shop, None).await;
        self.window_state(|s| s.shop = None)?;
        r.map(drop)
    }

    /// Opens the warehouse at `place` and waits for 0x09F7; a PAGE request may switch places.
    pub async fn open_ware_house(&mut self, place: WarehousePlace) -> ScriptResult {
        let run = self.run();
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                ware::open(w, sid, run, place);
            }
        })?;
        self.play_sound(2060, false, 100, 50)?;
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                ware::send_ware_items(w, sid, place);
            }
        })?;
        let r = self.wait_reply(None, Pending::Warehouse, None).await;
        self.window_state(|s| s.warehouse = None)?;
        r.map(drop)
    }

    /// Sends a warehouse put result (0x09FD) with `code`; nothing for a background run.
    pub fn send_ware_put_result(&mut self, code: i32) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                w.send(sid, P::ware_put_result(code));
            }
        })
    }

    /// Opens the enhance window: false (and no packet) when nothing can be enhanced. intentional: `price` is unused,
    /// the attempt costs a fixed 5000.
    pub async fn item_enhance(&mut self, price: u32) -> Result<bool, ScriptError> {
        let _ = price;
        self.open_enhance(false).await
    }

    /// Opens the enhance window for the DEM arm and body parts; false (and no packet) when none can be enhanced.
    pub async fn item_enhance_parts(&mut self) -> Result<bool, ScriptError> {
        self.open_enhance(true).await
    }

    async fn open_enhance(&mut self, parts: bool) -> Result<bool, ScriptError> {
        let run = self.run();
        let pkt = self.with(|w, h| {
            let list = opener_list(w, h.pc, parts);
            if list.is_empty() {
                return None;
            }
            if let Some(s) = h.sid.and_then(|sid| state(w, sid)) {
                s.enhance = Some(run);
            }
            Some(P::enhance_list(&list))
        })?;
        if pkt.is_none() {
            return Ok(false);
        }
        let r = self.wait_reply(pkt, enhance_slot, None).await;
        self.window_state(|s| s.enhance = None)?;
        r.map(|_| true)
    }

    /// Opens the master enhance list; no wait.
    pub fn item_master_enhance(&mut self) -> ScriptResult {
        self.with(|w, h| {
            let Some(sid) = h.sid else { return };
            crate::item::window::enhance::send_master_enhance_able_equi_list(w, sid);
            if let Some(s) = state(w, sid) {
                s.master_enhance = true;
            }
        })
    }

    /// Opens the exchange window of `kind` and waits for it to close.
    pub async fn item_exchange(&mut self, kind: i32) -> ScriptResult {
        let run = self.run();
        self.window_state(|s| s.exchange = Some(run))?;
        let r = self.wait_reply(Some(P::exchange_window_open(kind)), exchange_slot, None).await;
        self.window_state(|s| s.exchange = None)?;
        r.map(drop)
    }

    /// Opens the fusion window and asks `confirm` for each chosen pair. security: `fuse` enforces the check result it
    /// sends; a failed check charges nothing and moves no appearance.
    pub async fn item_fusion(&mut self, confirm: &str) -> ScriptResult {
        let rate = crate::config::cfg().item_fusion_rate;
        let mut sel = 0u8;
        loop {
            self.window_state(|s| s.fusion = (0, 0))?;
            self.wait_reply(Some(P::fusion()), fusion_slot, None).await?;
            let (view, effect) = self.with(|w, h| h.sid.and_then(|sid| state(w, sid)).map_or((0, 0), |s| s.fusion))?;
            if effect != 0 && view != 0 {
                let price = self.with(|w, h| {
                    let inv = &w.pc(h.pc).ok()?.inventory;
                    inv.get_item(view)?;
                    Some(i64::from(gd().items.items.base(inv.get_item(effect)?.id).possible_lv) * 1000)
                })?;
                let res = match price {
                    None => FusionResult::Failed,
                    Some(price) => {
                        let opt = format!("Success Rate{rate}% {price}G");
                        sel = self.select(confirm, "", &["I want to choose again", "I want to cancel it", &opt]).await?;
                        match sel {
                            1 | 2 => FusionResult::Canceled,
                            3 => {
                                let (res, ok) = self.with(|w, h| fuse(w, h.pc, view, effect, price, rate))?;
                                if ok {
                                    self.show_effect(5191)?;
                                }
                                res
                            }
                            _ => FusionResult::Ok,
                        }
                    }
                };
                if sel != 1 {
                    self.send_raw(P::fusion_result(res))?;
                }
            }
            if !(sel == 1 && effect != 0 && view != 0) {
                return Ok(());
            }
        }
    }

    /// Opens the client recipe window after sending the character's made-recipe record (the stars and unlocked
    /// pages are drawn by the client from it).
    pub fn open_recipe_book(&mut self) -> ScriptResult {
        let words = self.pc_mut(|p| shop::recipe_words(p))?;
        self.send_raw(P::recipe_record(&words))?;
        self.send_raw(P::recipe_window_open())
    }

    /// Opens the synthesis window of skill `skill_id` at `skill_lv` and crafts the chosen recipes.
    pub async fn synthese(&mut self, skill_id: u16, skill_lv: u8, no_money: bool) -> ScriptResult {
        self.window_state(|s| s.synthese = Some(Vec::new()))?;
        let r = self.wait_reply(Some(P::synthese_new_info(skill_id, skill_lv)), Pending::Synthese, None).await;
        self.window_state(|s| s.synthese = None)?;
        let mut chosen = r?.unwrap_or_default();
        // security: only recipes of the opened skill up to its level are crafted, whatever the client sends
        chosen.retain(|&(id, _)| shop::synthese_allowed(id, skill_id, skill_lv));
        self.with(|w, h| {
            shop::craft(w, h.pc, &chosen, no_money);
            if let Some(sid) = h.sid {
                crate::combat::skill::send_skill_dummy(w, sid, u32::from(skill_id), skill_lv);
                w.send(sid, P::synthese_result(1));
            }
        })
    }
}

/// The confirmed fusion: `(result, appearance changed)`. security: both items are looked up again after the select
/// wait, so a view item sold meanwhile cannot lend its appearance.
pub fn fuse(
    w: &mut World,
    pc: lumeris_db::ids::ActorKey,
    view: u32,
    effect: u32,
    price: i64,
    rate: i32,
) -> (FusionResult, bool) {
    let items = &gd().items.items;
    let Some((e, v)) = w.pc(pc).ok().and_then(|p| Some((p.inventory.get_item(effect)?.id, p.inventory.get_item(view)?.id)))
    // security: view and effect must be two items and the view item must sit in a bag; otherwise one item would be
    // deleted after the charge, or a worn view item deleted without the unequip cleanup (its skills would stay)
    .filter(|_| view != effect && w.pc(pc).is_ok_and(|p| p.inventory.get_container_type(view).is_bag()))
    else {
        return (FusionResult::Failed, false);
    };
    if gold(w, pc) < price {
        return (FusionResult::NotEnoughGold, false);
    }
    let (eb, vb) = (items.base(e), items.base(v));
    let res = if eb.possible_lv < vb.possible_lv {
        FusionResult::LvTooLow
    } else if eb.possible_job & !vb.possible_job != 0 {
        FusionResult::JobNotFit
    } else if eb.gender.iter().zip(vb.gender).any(|(a, b)| *a && !b) {
        FusionResult::GenderNotFit
    } else if eb.race.iter().zip(vb.race).any(|(a, b)| *a && !b) {
        FusionResult::NotFit
    } else {
        FusionResult::Ok
    };
    // security: a failed check charges nothing, rolls nothing and copies no appearance
    if res != FusionResult::Ok {
        return (res, false);
    }
    let g = gold(w, pc);
    set_gold(w, pc, g - price);
    if w.rnd(0, 99) >= rate {
        return (res, false);
    }
    // security: the appearance moves only when the view item really left (a locked transform original stays)
    if crate::item::delete_item(w, pc, view, 1, true) == 0 {
        return (res, false);
    }
    if let Some(it) = w.pc_mut(pc).ok().and_then(|p| p.inventory.get_item_mut(effect)) {
        it.pict_id = vb.image_id;
    }
    crate::item::send_item_info(w, pc, effect, true);
    (res, true)
}
