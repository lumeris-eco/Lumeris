//! Script API for quests, missions, NPC display, inventory queries and the bank and shop openers.

use lumeris_db::actor::PlayerUsingShopType;
use lumeris_db::data::gd;
use lumeris_db::item::{ContainerType, SearchType};
use lumeris_db::quest::{
    QUEST_STATUS_COMPLETED, QUEST_STATUS_FAILED, QUEST_STATUS_OPEN, QUEST_TYPE_GATHER, Quest,
    QuestDifficulty, QuestInfo,
};
use tokio::sync::watch;

use crate::packets::quest as P;
use crate::quest::mission::give_item;
use crate::quest::quest as Q;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::script::pending::{Pending, install_pending};
use crate::script::registry::QuestTexts;

/// The "none" values of job, job type, race and gender as stored raw in `QuestInfo`.
const JOB_NONE: i32 = 1043;
const JOB_TYPE_NONE: i32 = 4;
/// Job type NOVICE in the quest data means "no job limit" (it is set on quests that also name a first job).
const JOB_TYPE_NOVICE: i32 = 0;
const RACE_NONE: i32 = 4;
const GENDER_NONE: i32 = 2;
/// EP for completing a quest (EP-only quests give 30 on the official page; no quest row marks them).
const QUEST_EP: u32 = 3;

fn l(s: Option<&'static str>) -> &'static str {
    s.unwrap_or("")
}

impl ScriptCtx {
    fn quest_now(&mut self) -> Result<Option<(Quest, &'static QuestInfo)>, ScriptError> {
        Ok(self
            .pc_mut(|pc| pc.quest.clone())?
            .and_then(|q| gd().quests.get(q.id).map(|i| (q, i))))
    }

    async fn on_quest_update_hook(&mut self) -> ScriptResult {
        let Some(hook) = self.with(|w, h| {
            w.script
                .registry
                .get(h.event_id)
                .and_then(|d| d.on_quest_update)
        })?
        else {
            return Ok(());
        };
        let Some((q, _)) = self.quest_now()? else {
            return Ok(());
        };
        hook(self, &q).await
    }

    fn event_texts(&mut self) -> Result<&'static QuestTexts, ScriptError> {
        static DEFAULT: QuestTexts = QuestTexts::DEFAULT;
        self.with(|w, h| {
            w.script
                .registry
                .get(h.event_id)
                .map_or(&DEFAULT, |d| &d.texts)
        })
    }

    /// Quest delete + optional player info, after `pc.quest = None`.
    fn drop_quest(&mut self, player_info: bool) -> ScriptResult {
        self.pc_mut(|pc| pc.quest = None)?;
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                w.send(sid, P::quest_delete());
                if player_info {
                    crate::pc::info::send_player_info(w, sid);
                }
            }
        })
    }

    /// The cancel and FAILED endings of `handle_quest`: the quest dungeon collapses, then texts, sound, one fame
    /// lost, the quest dropped.
    async fn quest_fail_ending(
        &mut self,
        text: &str,
        l10n: &str,
        set_failed: bool,
    ) -> ScriptResult {
        self.quest_dungeon_cancel()?;
        self.say(131, text)?;
        self.say(131, l10n)?;
        self.play_sound(4007, false, 100, 50)?;
        self.pc_mut(|pc| {
            if pc.fame() > 0 {
                pc.set_fame(pc.fame() - 1);
            }
            if set_failed && let Some(q) = pc.quest.as_mut() {
                q.status = QUEST_STATUS_FAILED;
            }
        })?;
        self.on_quest_update_hook().await?;
        self.drop_quest(false)
    }

    /// The COMPLETED ending of a quest: texts, sound, gold/CP/fame/EXP, the special reward draw, ring fame and the
    /// reward item.
    pub async fn complete_quest(&mut self) -> ScriptResult {
        let Some((q, info)) = self.quest_now()? else {
            return Ok(());
        };
        if q.status != QUEST_STATUS_COMPLETED {
            return Ok(());
        }
        self.quest_dungeon_cancel()?;
        let texts = self.event_texts()?;
        self.say(131, texts.quest_completed)?;
        self.say(131, l(crate::l10n::strings().quest_rewarded))?;
        self.play_sound(4006, false, 100, 50)?;
        let c = crate::config::cfg();
        self.with(|w, h| {
            let gm = w
                .session_of(h.pc)
                .and_then(|s| w.session(s).ok())
                .and_then(|s| s.account.as_ref())
                .map_or(0, |a| a.gm_level);
            let Ok(pc) = w.pc_mut(h.pc) else { return };
            let level = i32::from(pc.level());
            let min = i32::from(info.min_level);
            let factor = if level < min + 5 {
                1.0
            } else if level < min + 10 {
                0.6
            } else {
                0.1
            };
            let too_easy = info.difficulty(pc.level()) == QuestDifficulty::TooEasy;
            // the f32 product is truncated to i32, then added to the i64 gold
            pc.set_gold(
                pc.gold()
                    + i64::from(
                        (info.gold as f32 * c.calc_quest_gold_rate(i32::from(gm), level)) as i32,
                    ),
            );
            pc.set_cp(pc.cp().wrapping_add(info.cp));
            // a quest completion gives 3 EP, raised by the EP boost, capped at max EP; the player info sent when the
            // quest is dropped shows it (official H.E.ART page, heartskill.html: 通常クエストを達成する 3ポイント)
            let ep = if info.ep > 0 { info.ep } else { QUEST_EP };
            pc.ep = pc.ep.saturating_add(crate::timed::EPBoost::gain(pc, ep, Q::now())).min(pc.max_ep);
            if !too_easy {
                pc.set_fame(pc.fame().wrapping_add(info.fame));
            }
            let ring = pc.ring_id;
            crate::combat::exp::apply_exp(
                w,
                h.pc,
                u64::from(info.exp),
                u64::from(info.jexp),
                factor,
            );
            // the draw happens only when the first two checks pass
            if c.active_quest_special_reward && !too_easy && w.rnd(0, 10000) <= c.quest_special_reward_rate {
                give_item(
                    w,
                    h.pc,
                    c.quest_special_reward_id,
                    u16::from(info.required_quest_point) * 2,
                );
            }
            if let Some(r) = ring {
                if let Some(ring) = w.social.rings.get_mut(&r) {
                    ring.fame = ring.fame.saturating_add(info.fame);
                }
                crate::social::ring::update_ring_info(
                    w,
                    r,
                    crate::social::ring::RingInfoReason::Updated,
                );
            }
            if info.reward_item != 0 {
                give_item(w, h.pc, info.reward_item, info.reward_count.into());
            }
        })?;
        self.on_quest_update_hook().await?;
        self.drop_quest(true)
    }

    /// The GATHER delivery of `handle_quest`: items that are no quest object go back, each counter is raised and its
    /// excess returned, then `send_quest_count` (which may complete the quest).
    fn deliver(&mut self, info: &QuestInfo, traded: Vec<lumeris_db::item::Item>) -> ScriptResult {
        for it in traded {
            if !info.object_id.contains(&it.id) {
                // the traded object itself goes back, so refine, slots and cards are kept
                self.give_item_obj(it.clone())?;
            }
            // security: what one counter does not need flows to the next one listing the same id; the whole stack is
            // never counted per counter, so an id listed twice cannot come back twice
            let mut left = it.stack;
            for i in 0..3 {
                left = self.pc_mut(|pc| {
                    let Some(q) = pc.quest.as_mut().filter(|_| it.id == info.object_id[i]) else { return left };
                    let have = q.current_count[i].saturating_add(i32::from(left));
                    q.current_count[i] = have.min(info.count[i]);
                    u16::try_from(have - q.current_count[i]).map_or(left, |n| n.min(left))
                })?;
            }
            if left > 0 && info.object_id.contains(&it.id) {
                // security: the excess comes back as the traded item itself with stack `left`, so rental, change
                // mode, possession and lock are kept (a fresh item by id would shed them)
                self.give_item_obj(lumeris_db::item::Item { stack: left, ..it.clone() })?;
                self.send_items()?;
            }
        }
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                Q::send_quest_count(w, sid);
            }
        })
    }

    /// Quest giver talk: deliver or cancel the open quest, end a completed or failed one, or offer the quest list of
    /// `group` and take the chosen quest.
    pub async fn handle_quest(&mut self, group: u32) -> ScriptResult {
        let s = crate::l10n::strings();
        let texts = self.event_texts()?;
        if let Some((q, info)) = self.quest_now()? {
            if q.status == QUEST_STATUS_OPEN {
                let has_object = info.quest_type == QUEST_TYPE_GATHER
                    && self.pc_mut(|pc| {
                        pc.inventory
                            .get_item_by(info.object_id[0], SearchType::ItemId)
                            .is_some_and(|i| i.stack > 0)
                    })?;
                if has_object {
                    self.say(131, texts.already_has_quest)?;
                    let sel = self
                        .select(
                            l(s.quest_how_to_do),
                            "",
                            &[l(s.quest_deliver), l(s.quest_cancel), l(s.quest_not_cancel)],
                        )
                        .await?;
                    if sel == 2 {
                        return self
                            .quest_fail_ending(texts.quest_canceled, l(s.quest_canceled), true)
                            .await;
                    }
                    if sel != 1 {
                        return Ok(());
                    }
                    self.say(131, texts.transport)?;
                    let traded = self.npc_trade("").await?;
                    self.deliver(info, traded)?;
                } else {
                    self.say(131, texts.already_has_quest)?;
                    if self
                        .select(
                            l(s.quest_how_to_do),
                            "",
                            &[l(s.quest_not_cancel), l(s.quest_cancel)],
                        )
                        .await?
                        == 2
                    {
                        return self
                            .quest_fail_ending(texts.quest_canceled, l(s.quest_canceled), true)
                            .await;
                    }
                }
            }
            match self.quest_now()?.map(|(q, _)| q.status) {
                Some(QUEST_STATUS_COMPLETED) => return self.complete_quest().await,
                Some(QUEST_STATUS_FAILED) => {
                    return self
                        .quest_fail_ending(texts.quest_failed, l(s.quest_failed), false)
                        .await;
                }
                _ => return Ok(()),
            }
        }
        if i32::from(self.pc_mut(|pc| pc.quest_remaining())?) < texts.least_quest_point {
            return self.say(131, texts.not_enough_quest_point);
        }
        let Some(info) = self.send_quest_list(group).await? else {
            return Ok(());
        };
        let (remaining, level) = self.pc_mut(|pc| (pc.quest_remaining(), pc.level()))?;
        if remaining < u16::from(info.required_quest_point) {
            return self.say(131, texts.not_enough_quest_point);
        }
        // intentional: the client shows GATHER quests with the transport text and TRANSPORT quests with the normal one
        let got = if info.quest_type != QUEST_TYPE_GATHER {
            texts.got_normal_quest
        } else {
            texts.got_transport_quest
        };
        let d = info.difficulty(level);
        // intentional: accepting a too easy or too hard quest skips `can_take_quest` and `on_quest_update`
        if matches!(d, QuestDifficulty::TooEasy | QuestDifficulty::TooHard) {
            self.say(
                131,
                if d == QuestDifficulty::TooEasy {
                    texts.quest_too_easy
                } else {
                    texts.quest_too_hard
                },
            )?;
            if self
                .select(
                    l(s.quest_if_take_quest),
                    "",
                    &[l(s.quest_take), l(s.quest_not_take)],
                )
                .await?
                == 1
            {
                self.say(131, got)?;
                self.take_quest(info)?;
            }
            return Ok(());
        }
        let can_take = self.with(|w, h| {
            w.script
                .registry
                .get(h.event_id)
                .and_then(|d| d.can_take_quest)
        })?;
        let q = Quest {
            id: info.id,
            status: QUEST_STATUS_OPEN,
            end_time: Q::now(),
            current_count: [0; 3],
        };
        if can_take.is_none_or(|f| f(self, &q)) {
            self.say(131, got)?;
            self.take_quest(info)?;
            self.on_quest_update_hook().await?;
        }
        Ok(())
    }

    /// The PC's quest: its id and status.
    pub fn quest_state(&mut self) -> Result<Option<(u32, u8)>, ScriptError> {
        self.pc_mut(|pc| pc.quest.as_ref().map(|q| (q.id, q.status)))
    }

    /// Gives quest `id` without the quest list, as a quest a story NPC hands out; a PC already on it gets its info
    /// again. False when the PC has another quest, the id is unknown or the PC lacks its quest points.
    pub fn give_quest(&mut self, id: u32) -> Result<bool, ScriptError> {
        let Some(info) = gd().quests.get(id) else {
            return Ok(false);
        };
        let (free, same) = self.pc_mut(|pc| {
            let same = pc.quest.as_ref().is_some_and(|q| q.id == id);
            (pc.quest.is_none() && pc.quest_remaining() >= u16::from(info.required_quest_point), same)
        })?;
        if free {
            self.take_quest(info)?;
        }
        if same {
            self.with(|w, h| {
                if let Some(sid) = h.sid {
                    Q::send_quest_info(w, sid);
                }
            })?;
        }
        Ok(free || same)
    }

    /// Drops the PC's quest with no ending.
    pub fn cancel_quest(&mut self) -> ScriptResult {
        self.drop_quest(true)
    }

    /// `Q::activate` + `quest_remaining -= required` + `send_quest_points`.
    fn take_quest(&mut self, info: &'static QuestInfo) -> ScriptResult {
        self.with(|w, h| {
            let Some(sid) = h.sid else { return };
            if Q::activate(w, sid, info.id, info.time_limit, Q::now()).is_err() {
                return;
            }
            if let Ok(pc) = w.pc_mut(h.pc) {
                // cannot go below 0: the caller has checked remaining >= required
                pc.set_quest_remaining(
                    pc.quest_remaining()
                        .saturating_sub(u16::from(info.required_quest_point)),
                );
            }
            Q::send_quest_points(w, sid);
        })
    }

    /// Sends the quest list of `group` filtered by level, job, job type, race and gender, then waits for the 0x1965
    /// reply. `None` = an id that is unknown or not in the list.
    async fn send_quest_list(
        &mut self,
        group: u32,
    ) -> Result<Option<&'static QuestInfo>, ScriptError> {
        let run = self.run();
        let (list, rx) = self
            .with(|w, h| {
                let pc = w.pc(h.pc).ok()?;
                let lv = pc.level();
                let (job, job_type, race, gender) = (
                    i32::from(pc.job.0),
                    pc.job_type() as i32,
                    pc.race as i32,
                    pc.gender as i32,
                );
                let list: Vec<&'static QuestInfo> = gd()
                    .quests
                    .0
                    .iter()
                    .filter(|q| {
                        q.group_id == group
                            && ((lv >= q.min_level && lv <= q.max_level) || q.min_level == 255)
                            && (q.job == job || q.job == JOB_NONE)
                            && (q.job_type == job_type
                                || q.job_type == JOB_TYPE_NONE
                                || q.job_type == JOB_TYPE_NOVICE)
                            && (q.race == race || q.race == RACE_NONE)
                            && (q.gender == gender || q.gender == GENDER_NONE)
                    })
                    .collect();
                let sid = h.sid.filter(|s| {
                    w.sessions
                        .get(s)
                        .is_some_and(|s| s.script.dialog == Some(run))
                })?;
                let rows: Vec<P::QuestRow> = list
                    .iter()
                    .map(|q| P::QuestRow {
                        id: q.id,
                        kind: q.quest_type,
                        name: &q.name,
                        time_limit: q.time_limit,
                        min_level: q.min_level,
                    })
                    .collect();
                let (tx, rx) = watch::channel(0u32);
                install_pending(w, sid, Pending::QuestSelect(tx));
                w.send(sid, P::quest_list(&rows));
                Some((list, rx))
            })?
            .ok_or_else(|| ScriptError::Msg("no dialog".into()))?;
        let mut rx = rx;
        // intentional: a 0 reply from the client is ignored and the wait goes on
        let id = loop {
            rx.changed().await.map_err(|_| ScriptError::PcGone)?;
            let id = *rx.borrow_and_update();
            if id != 0 {
                break id;
            }
        };
        Ok(gd()
            .quests
            .get(id)
            .filter(|q| list.iter().any(|l| l.id == q.id)))
    }

    /// Sends the mission list of `giver`; called by the two Infinite Corridor givers.
    pub fn send_mission_list(&mut self, giver: u32) -> ScriptResult {
        self.with(|w, h| {
            h.sid
                .map(|sid| crate::quest::mission::send_mission_list(w, sid, giver))
        })
        .map(drop)
    }

    /// Opens the mob search window.
    pub fn open_mob_search(&mut self) -> ScriptResult {
        self.with(|w, h| {
            h.sid
                .map(|sid| crate::quest::mob_search::open_mob_search(w, sid))
        })
        .map(drop)
    }

    /// Hides an NPC on this client only; `npc_states` stays untouched.
    pub fn npc_hide(&mut self, npc: u32) -> ScriptResult {
        self.send_raw(P::npc_hide(npc))
    }

    /// Shows an NPC on this client (x = y = 0).
    pub fn npc_show(&mut self, npc: u32, dir: u8) -> ScriptResult {
        self.send_raw(P::showpict_location(npc, 0, 0, dir))
    }

    /// Sends the PC's NPC states for its map again, so a change of the script's NPC visibility shows at once.
    pub fn refresh_npc_states(&mut self) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                crate::quest::quest::send_npc_states(w, sid);
            }
        })
    }

    /// Changes the look of an NPC on this client.
    pub fn npc_change_view(&mut self, npc: u32, view: u32) -> ScriptResult {
        self.send_raw(P::showpict_view(npc, view))
    }

    /// Moves an NPC on this client with the actor move packet (`actor_move`).
    pub fn npc_move_actor(
        &mut self,
        npc: u32,
        x: i16,
        y: i16,
        dir: i16,
        move_type: u16,
    ) -> ScriptResult {
        self.send_raw(crate::packets::world::actor::actor_move(
            npc, x, y, dir as u16, move_type,
        ))
    }

    /// Moves an NPC on this client with speed, direction, kind, motion, motion speed and show type (the 8-argument
    /// script form passes dir = `show_type` = 0).
    #[allow(clippy::too_many_arguments)]
    pub fn npc_move(
        &mut self,
        npc: u32,
        x: u8,
        y: u8,
        speed: u16,
        dir: u8,
        kind: u8,
        motion: u16,
        motion_speed: u16,
        show_type: u16,
    ) -> ScriptResult {
        self.send_raw(P::npc_move(
            npc,
            x,
            y,
            speed,
            dir,
            show_type,
            motion,
            motion_speed,
            kind,
        ))
    }

    /// Opens the client window `kind`.
    pub fn show_ui(&mut self, kind: u32) -> ScriptResult {
        self.send_raw(P::show_ui(kind))
    }

    /// Bottom message box with the speaker's portrait (`true`) or the normal NPC window (`false`).
    pub fn message_box(&mut self, galmode: bool) -> ScriptResult {
        self.send_raw(P::message_box(galmode))
    }

    /// Locks this client's camera (see `packets::quest::lock_view_angle`).
    #[allow(clippy::too_many_arguments)]
    pub fn lock_view_angle(
        &mut self,
        x: i16,
        y: i16,
        z: i16,
        yaw: i16,
        pitch: i16,
        speed: u16,
        mode: u16,
    ) -> ScriptResult {
        self.send_raw(P::lock_view_angle(x, y, z, yaw, pitch, speed, mode))
    }

    /// True when item `id` is equipped.
    pub fn is_equipped(&mut self, id: u32) -> Result<bool, ScriptError> {
        self.with(|w, h| w.pc(h.pc).is_ok_and(|p| p.inventory.equipments().iter().flatten().any(|i| i.id == id)))
    }

    /// Gives `pct` percent of the base EXP between the PC's level and the next, unscaled; false (nothing given) at
    /// the cap level.
    pub fn grant_exp_percent_to_next(&mut self, pct: u64) -> Result<bool, ScriptError> {
        self.with(|w, h| {
            let exp = w.pc(h.pc).map_or(0, |p| crate::combat::exp::base_exp_percent_to_next(p, pct));
            crate::combat::exp::apply_exp_unscaled(w, h.pc, exp);
            exp > 0
        })
    }

    /// Base and job EXP as a script reward, scaled like quest EXP.
    pub fn give_exp(&mut self, exp: u32, jexp: u32) -> ScriptResult {
        self.with(|w, h| crate::combat::exp::apply_exp(w, h.pc, u64::from(exp), u64::from(jexp), 1.0))
    }

    /// Shows a portal event area to every online PC on the PC's map (effect 9005 by default).
    pub fn show_portal(&mut self, x: u8, y: u8, event: u32, effect: Option<u32>) -> ScriptResult {
        self.with(|w, h| {
            let Ok(map) = w.pc(h.pc).map(|p| p.map_id) else {
                return;
            };
            let p = P::set_event_area(
                event,
                x.into(),
                y.into(),
                x.into(),
                y.into(),
                effect.unwrap_or(9005),
            );
            for k in crate::world::broadcast::map_pcs(w, map) {
                if w.pc(k).is_ok_and(|p| p.online)
                    && let Some(sid) = w.session_of(k)
                {
                    w.send(sid, p.clone());
                }
            }
        })
    }

    /// Marks a navi step finished and sends the progress; an unknown step does nothing.
    pub fn navi_quest_completed_up(&mut self, navi_id: u32) -> ScriptResult {
        self.with(|w, h| {
            let Ok(pc) = w.pc_mut(h.pc) else { return };
            let Some(r) = pc.navi.unique_steps.get(&navi_id).copied() else {
                return;
            };
            if let Some(e) = pc.navi.event_mut(r.category, r.event) {
                e.set_step_finished(r.step, true);
            }
            if let Some(sid) = h.sid {
                crate::quest::navi::send_navi_progress(w, sid, navi_id);
            }
        })
    }

    /// Marks a navi step displayed and sends the progress; an unknown step does nothing.
    pub fn navi_quest_mark_up(&mut self, navi_id: u32) -> ScriptResult {
        self.with(|w, h| {
            let Ok(pc) = w.pc_mut(h.pc) else { return };
            let Some(r) = pc.navi.unique_steps.get(&navi_id).copied() else {
                return;
            };
            if let Some(e) = pc.navi.event_mut(r.category, r.event) {
                e.set_step_display(r.step, true);
            }
            if let Some(sid) = h.sid {
                crate::quest::navi::send_navi_progress(w, sid, navi_id);
            }
        })
    }

    /// Sets the state (bit0 show, bit1 finished, bit2 not rewarded) of the navi event owning step `navi_id`; an
    /// unknown step does nothing.
    pub fn open_navi(&mut self, navi_id: u32, state: u8) -> ScriptResult {
        self.pc_mut(|pc| {
            if let Some(r) = pc.navi.unique_steps.get(&navi_id).copied()
                && let Some(e) = pc.navi.event_mut(r.category, r.event)
            {
                e.set_state(state);
            }
        })
    }

    /// Sets the save (home) point.
    pub fn set_home_point(&mut self, map: u32, x: u8, y: u8) -> ScriptResult {
        self.pc_mut(|pc| {
            pc.save_map = map;
            pc.save_x = x;
            pc.save_y = y;
        })
    }

    /// Adds skill points to a pool (`pool` 0 = base, 1 = 2X, 2 = 2T). intentional: the u16 adds wrap.
    pub fn skill_point_bonus(&mut self, pool: u8, n: u8) -> ScriptResult {
        self.with(|w, h| {
            if let Ok(pc) = w.pc_mut(h.pc) {
                match pool {
                    1 => pc.set_skill_point2x(pc.skill_point2x().wrapping_add(n.into())),
                    2 => pc.set_skill_point2t(pc.skill_point2t().wrapping_add(n.into())),
                    _ => pc.set_skill_point(pc.skill_point().wrapping_add(n.into())),
                }
            }
            w.flush_events();
            if let Some(sid) = h.sid {
                crate::pc::info::send_player_level(w, sid);
            }
        })
    }

    /// The map name, "" unless the map is hosted here.
    pub fn get_map_name(&mut self, map: u32) -> Result<String, ScriptError> {
        self.with(|w, _| {
            if !crate::config::cfg().hosted_maps.contains(&map) {
                return String::new();
            }
            w.maps
                .get(&map)
                .map_or_else(String::new, |m| m.info.name.clone())
        })
    }

    /// `flag` is set on hosted map (or instance) `map`; false for a map not hosted here.
    pub fn check_map_flag(&mut self, map: u32, flag: lumeris_db::map::MapFlags) -> Result<bool, ScriptError> {
        self.with(|w, _| crate::world::flags::map_has_flag(w, map, flag.0 as u32))
    }

    /// `flag` is set on the PC's current map.
    pub fn check_pc_map_flag(&mut self, flag: lumeris_db::map::MapFlags) -> Result<bool, ScriptError> {
        let map = self.pc_mut(|pc| pc.map_id)?;
        self.check_map_flag(map, flag)
    }

    /// The stack of the first matching item. intentional: only the first stack counts.
    pub fn count_item(&mut self, id: u32) -> Result<i32, ScriptError> {
        self.pc_mut(|pc| {
            pc.inventory
                .get_item_by(id, SearchType::ItemId)
                .map_or(0, |i| i32::from(i.stack))
        })
    }

    /// The number of items in container `c`.
    pub fn get_item_count(&mut self, c: ContainerType) -> Result<i32, ScriptError> {
        self.pc_mut(|pc| pc.inventory.get_container(c).len() as i32)
    }

    /// Free slots out of 100 over body and the three bags.
    pub fn item_free_slot_count(&mut self) -> Result<i32, ScriptError> {
        let mut n = 0;
        for c in [
            ContainerType::Body,
            ContainerType::BackBag,
            ContainerType::RightBag,
            ContainerType::LeftBag,
        ] {
            n += self.get_item_count(c)?;
        }
        Ok((100 - n).max(0))
    }

    /// Whether `amount` of item `id` fits into the body (payload, volume, fewer than 100 items).
    pub fn check_inventory(&mut self, id: u32, amount: i32) -> Result<bool, ScriptError> {
        // intentional: an unknown id ends the script with a `ScriptError`
        let d = gd().items.items.get(id).ok_or_else(|| {
            ScriptError::Msg("unknown item id".into())
        })?;
        let (vol, wt) = (
            i64::from(d.volume) * i64::from(amount),
            i64::from(d.weight) * i64::from(amount),
        );
        self.pc_mut(|pc| {
            let inv = &pc.inventory;
            let b = ContainerType::Body;
            i64::from(inv.payload(b)) + wt < i64::from(inv.max_payload(b))
                && i64::from(inv.volume(b)) + vol < i64::from(inv.max_volume(b))
                && inv.get_container(b).len() < 100
        })
    }

    /// Gives one draw of treasure `group`. The identified roll is drawn, but `give_item` always gives it identified.
    pub fn give_random_treasure(&mut self, group: &str) -> ScriptResult {
        self.with(|w, h| {
            let r = crate::world::ground_item::treasure_draw(w, group);
            let item = gd().treasure.pick(group, r).ok_or_else(|| {
                ScriptError::Msg("a required object is missing.".into())
            })?;
            // intentional: the identified roll is drawn (it advances the RNG) and ignored
            let _identified = w.rnd(0, 99);
            give_item(w, h.pc, item.id, item.count as u16);
            Ok(())
        })?
    }

    /// Opens the VShop category list (no shop-in-use check).
    pub fn v_shop_open(&mut self) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                crate::quest::npc::v_shop_open(w, sid, h.pc);
            }
        })
    }

    /// Opens the NC, G or G-action shop; see [`crate::quest::npc::nc_shop_open`].
    pub fn nc_shop_open(&mut self, kind: PlayerUsingShopType) -> ScriptResult {
        self.with(|w, h| match h.sid {
            Some(sid) => crate::quest::npc::nc_shop_open(w, sid, h.pc, kind).map_err(ScriptError::Msg),
            None => Ok(()),
        })?
    }

    /// Bank deposit (`deposit`) or withdrawal of an amount typed into an input box.
    pub async fn bank(&mut self, deposit: bool) -> ScriptResult {
        let s = crate::l10n::strings();
        let bank = self.with(|w, h| {
            h.sid
                .and_then(|sid| w.session(sid).ok())
                .and_then(|s| s.account.as_ref())
                .map_or(0, |a| a.bank)
        })?;
        let title = l(s.npc_input_bank).replace("{0}", &bank.to_string());
        let input = self.input_box(&title, 2).await?;
        if input.is_empty() {
            return Ok(());
        }
        // parsed as u32: a bad number is a script error
        let amount: u32 = input
            .trim()
            .parse()
            // intentional: bad input ends the script with a `ScriptError` instead of asking again
            .map_err(|_| ScriptError::Msg("not a number".into()))?;
        let ok = self.with(|w, h| {
            let Some(sid) = h.sid else { return false };
            let gold = w.pc(h.pc).map_or(0, |p| p.gold());
            let Some(bank) = w
                .session(sid)
                .ok()
                .and_then(|s| s.account.as_ref())
                .map(|a| a.bank)
            else {
                return false;
            };
            let enough = if deposit {
                gold >= i64::from(amount)
            } else {
                bank >= amount
            };
            if !enough {
                return false;
            }
            // security: checked bank add, so a u32 overflow cannot wrap and lose the gold
            let Some(new_bank) = (if deposit {
                bank.checked_add(amount)
            } else {
                Some(bank - amount)
            }) else {
                return false;
            };
            if let Ok(pc) = w.pc_mut(h.pc) {
                pc.set_gold(if deposit {
                    gold - i64::from(amount)
                } else {
                    gold + i64::from(amount)
                });
            }
            if let Some(a) = w.session_mut(sid).ok().and_then(|s| s.account.as_mut()) {
                a.bank = new_bank;
            }
            true
        })?;
        if !ok {
            self.say(131, l(s.npc_bank_not_enough_gold))?;
        }
        Ok(())
    }
}
