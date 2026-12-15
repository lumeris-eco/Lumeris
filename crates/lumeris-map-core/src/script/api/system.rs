//! Script API for server-side commands: map instances, skill and stat resets, server variables, spawn files, free
//! system text, item identification and the treasure box, fish book and recycle windows.

use lumeris_db::item::types::ContainerType;

use crate::combat::skill::send_skill_dummy;
use crate::l10n::{fmt_net, strings};
use crate::packets::{combat as cpk, pc as ppk};
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::script::item_name_by_type;
use crate::social::chat::send_system_text;
use crate::world::instance::{InstanceCreator, create_map_instance};

impl ScriptCtx {
    /// Creates an instance of `template` with the PC as creator, resurrection limit 999 and the instance id as the
    /// map id; `auto_dispose` deletes it when the creator logs out. 0 on failure.
    pub fn create_map_instance_basic(
        &mut self,
        template: i32,
        exit_map: u32,
        x: u8,
        y: u8,
        auto_dispose: bool,
    ) -> Result<i32, ScriptError> {
        self.with(|w, h| {
            create_map_instance(w, InstanceCreator::Pc(h.pc), template as u32, exit_map, x, y, auto_dispose, 999, false)
                as i32
        })
    }

    /// Removes and refunds the skills of tree `job` (1 basic, 2 expert/technical, 3 third), then sends the player
    /// info.
    pub fn reset_skill(&mut self, job: u8) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                crate::combat::skill::reset_skill(w, sid, job);
                crate::pc::info::send_player_info(w, sid);
            }
        })
    }

    /// Returns every spent stat point and resets the stats to the race's starting values.
    pub fn reset_status_point(&mut self) -> ScriptResult {
        self.with(|w, h| crate::pc::job::reset_status_point(w, h.pc))
    }

    /// Queues a save of the server variables now.
    pub fn save_server_svar(&mut self) -> ScriptResult {
        self.with(|w, _| crate::script::vars::save_server_vars(w))
    }

    /// Server int variable `k` (0 when unset).
    pub fn sint(&mut self, k: &str) -> Result<i32, ScriptError> {
        self.with(|w, _| w.server_vars.ints.get(k).copied().unwrap_or(0))
    }

    pub fn set_sint(&mut self, k: &str, v: i32) -> ScriptResult {
        self.with(|w, _| {
            w.server_vars.ints.insert(k.to_owned(), v);
        })
    }

    /// Server string variable `k` (empty when unset).
    pub fn sstr(&mut self, k: &str) -> Result<String, ScriptError> {
        self.with(|w, _| w.server_vars.strs.get(k).cloned().unwrap_or_default())
    }

    pub fn set_sstr(&mut self, k: &str, v: &str) -> ScriptResult {
        self.with(|w, _| {
            w.server_vars.strs.insert(k.to_owned(), v.to_owned());
        })
    }

    /// Spawns spawn file `file` (path relative to the data root) onto map `map_id`; returns the mobs spawned.
    pub fn load_spawn_file(&mut self, map_id: i32, file: &str) -> Result<usize, ScriptError> {
        self.with(|w, _| crate::combat::mob::load_spawn_file(w, file, map_id as u32))
    }

    /// Sends `text` as a system chat line to the PC.
    pub fn system_text(&mut self, text: &str) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                send_system_text(w, sid, text);
            }
        })
    }

    /// The treasure box select over the PC's timber boxes, treasure boxes and containers.
    pub async fn open_treasure_box(&mut self) -> ScriptResult {
        crate::script::skill_event::skill_open_treasure_box(self).await
    }

    /// A select over the unidentified body items (named by item type); the chosen one becomes identified, and the
    /// result line and a dummy use of skill 903 follow. Without such items: the no-need line and the dummy use.
    pub async fn identify(&mut self) -> ScriptResult {
        let items: Vec<(u32, &'static str, String)> = self.with(|w, h| {
            let db = &lumeris_db::data::gd().items.items;
            let Ok(pc) = w.pc(h.pc) else { return Vec::new() };
            pc.inventory
                .get_container(ContainerType::Body)
                .iter()
                .filter(|it| it.identified == 0)
                .map(|it| {
                    let d = it.base_data(db);
                    (it.slot, item_name_by_type(d.item_type), d.name.clone())
                })
                .collect()
        })?;
        let l = strings();
        if items.is_empty() {
            return self.with(|w, h| {
                if let Some(sid) = h.sid {
                    if let Some(t) = l.item_identify_no_need {
                        send_system_text(w, sid, t);
                    }
                    send_skill_dummy(w, sid, 903, 1);
                }
            });
        }
        let names: Vec<&str> = items.iter().map(|i| i.1).collect();
        let sel = self.select_cancel(l.item_identify.unwrap_or_default(), "", true, &names).await?;
        // a reply past the list counts as cancel
        let Some((slot, kind, name)) = usize::from(sel).checked_sub(1).and_then(|i| items.get(i)).filter(|_| sel != 255)
        else {
            return Ok(());
        };
        self.with(|w, h| {
            // the item may have moved or gone during the select; then nothing is identified
            let Some(it) = w.pc_mut(h.pc).ok().and_then(|pc| pc.inventory.get_item_mut(*slot)).filter(|it| it.identified == 0)
            else {
                return;
            };
            it.identified = 1;
            crate::item::send_item_identify(w, h.pc, *slot);
            if let Some(sid) = h.sid {
                if let Some(t) = l.item_identify_result.and_then(|t| fmt_net(t, &[&kind.replace('\0', ""), name])) {
                    send_system_text(w, sid, &t);
                }
                send_skill_dummy(w, sid, 903, 1);
            }
        })
    }

    /// Opens the fish book window (0x2170).
    pub fn open_fish_book(&mut self) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                w.send(sid, cpk::fishbook_open());
            }
        })
    }

    /// Opens the recycle activity window with the world gauge and the PC's recycle points.
    pub fn open_recycle(&mut self) -> ScriptResult {
        self.with(|w, h| {
            let Some(sid) = h.sid else { return };
            let g = w.server_vars.ints.get("Recycle_Percent").copied().unwrap_or(0);
            let Ok(pc) = w.pc(h.pc) else { return };
            let b = ppk::recycle_window(g as u16, pc.c_int["PC_Recycle_P"] as u32);
            w.send(sid, b);
        })
    }

    /// Opens the recycle delivery window.
    pub fn open_recycle_delivery(&mut self) -> ScriptResult {
        self.with(|w, h| {
            if let Some(sid) = h.sid {
                crate::pc::activity::open_recycle_delivery(w, sid);
            }
        })
    }

    /// Voice Machine: a whole-chat line (`chat_whole`) to every online session on the PC's map.
    pub fn broadcast_map_chat(&mut self, sender: &str, content: &str) -> Result<(), ScriptError> {
        let b = crate::packets::social::chat::chat_whole(sender, content);
        self.with(|w, h| {
            let map = w.pc(h.pc).map_err(|_| ScriptError::PcGone)?.map_id;
            let on_map: Vec<_> = w
                .online_players()
                .filter(|&s| w.session_pc(s).ok().and_then(|k| w.pc(k).ok()).is_some_and(|p| p.map_id == map))
                .collect();
            for s in on_map {
                w.send(s, b.clone());
            }
            Ok(())
        })?
    }
}
