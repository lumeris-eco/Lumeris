//! Script API for timed boosts: the `give_*_boost` family and the theater schedule. Every command acts on the run's
//! PC.

use lumeris_db::data::gd;
use lumeris_db::theater::Movie;

use crate::packets::timed as P;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};
use crate::timed::boost as B;
use crate::timed::tasks::secs_of_day;

fn now() -> chrono::NaiveDateTime {
    chrono::Local::now().naive_local()
}

impl ScriptCtx {
    /// Starts the veggie boost.
    pub fn give_veggie_boost(&mut self, item: u32, rate: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_veggie_boost(w, h.pc, item, rate, minutes, now()))
    }

    /// Starts the trust boost.
    pub fn give_trust_boost(&mut self, item: u32, mult: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_trust_boost(w, h.pc, item, mult, minutes, now()))
    }

    /// Starts the no-injury boost.
    pub fn give_no_injury_boost(&mut self, item: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_no_injury_boost(w, h.pc, item, minutes, now()))
    }

    /// Starts the EP double boost.
    pub fn give_ep_double_boost(&mut self, item: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_ep_double_boost(w, h.pc, item, minutes, now()))
    }

    /// Starts the capacity boost.
    pub fn give_capacity_boost(&mut self, item: u32, rate: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_capacity_boost(w, h.pc, item, rate, minutes, now()))
    }

    /// Starts the warp key rental.
    pub fn give_warp_key_rental(&mut self, item: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_warp_key_rental(w, h.pc, item, minutes, now()))
    }

    /// The warp key rental is active now.
    pub fn is_warp_key_rental_active(&mut self) -> Result<bool, ScriptError> {
        self.pc_mut(|pc| B::WarpKeyRental::is_active(pc, now()))
    }

    /// Starts the stat boost; the script's stat name and value arguments have no effect, so they are not taken.
    pub fn give_stat_boost(&mut self, item: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_stat_boost(w, h.pc, item, minutes, now()))
    }

    /// Starts the stat boost of a max HP item; the deltas come from the item row, as for `give_stat_boost`.
    pub fn give_max_hp_boost(&mut self, item: u32, minutes: u32) -> ScriptResult {
        self.give_stat_boost(item, minutes)
    }

    /// Starts the stat boost of a max MP item; the deltas come from the item row, as for `give_stat_boost`.
    pub fn give_max_mp_boost(&mut self, item: u32, minutes: u32) -> ScriptResult {
        self.give_stat_boost(item, minutes)
    }

    /// Starts the stat boost of a max SP item; the deltas come from the item row, as for `give_stat_boost`.
    pub fn give_max_sp_boost(&mut self, item: u32, minutes: u32) -> ScriptResult {
        self.give_stat_boost(item, minutes)
    }

    /// Starts the EP boost.
    pub fn give_ep_boost(&mut self, item: u32, rate: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_ep_boost(w, h.pc, item, rate, minutes, now()))
    }

    /// Starts the base exp boost.
    pub fn give_exp_boost(&mut self, item: u32, rate: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_exp_boost(w, h.pc, item, rate, minutes, now()))
    }

    /// Starts the job exp boost.
    pub fn give_job_exp_boost(&mut self, item: u32, rate: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_job_exp_boost(w, h.pc, item, rate, minutes, now()))
    }

    /// Starts the drop boost.
    pub fn give_drop_boost(&mut self, item: u32, rate: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_drop_boost(w, h.pc, item, rate, minutes, now()))
    }

    /// Starts the speed boost.
    pub fn give_speed_boost(&mut self, item: u32, delta: i32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_speed_boost(w, h.pc, item, delta, minutes, now()))
    }

    /// Starts the cast speed boost.
    pub fn give_cast_speed_boost(&mut self, item: u32, rate: u32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_cast_speed_boost(w, h.pc, item, rate, minutes, now()))
    }

    /// Starts the field regeneration boost.
    pub fn give_field_regen(&mut self, item: u32, resource: i32, minutes: u32) -> ScriptResult {
        self.with(|w, h| B::give_field_regen(w, h.pc, item, resource, minutes, now()))
    }

    /// Sends the theater schedule of `map_id` to the online PC.
    pub fn show_theater_schedule(&mut self, map_id: u32) -> ScriptResult {
        self.with(|w, h| {
            let online = w.pc(h.pc).is_ok_and(|p| p.online);
            let Some(sid) = w.session_of(h.pc).filter(|_| online) else {
                return;
            };
            for p in theater_schedule_packets(map_id) {
                w.send(sid, p);
            }
        })
    }

    /// The next movie on `map_id`.
    pub fn get_next_movie(&self, map_id: u32) -> Option<Movie> {
        gd().theater.next_movie(map_id, secs_of_day(now())).cloned()
    }

    /// The movie playing on `map_id` now.
    pub fn get_current_movie(&self, map_id: u32) -> Option<Movie> {
        gd().theater.current_movie(map_id, secs_of_day(now())).cloned()
    }
}

/// The theater schedule packets: header and rows only for a known map, the footer always.
pub fn theater_schedule_packets(map_id: u32) -> Vec<Vec<u8>> {
    let t = &gd().theater;
    let mut out = Vec::new();
    if t.0.get(&map_id).is_some() {
        let rows = t.schedule(map_id);
        out.push(P::theater_schedule_header(map_id, rows.len() as i32));
        for (j, m) in (0i32..).zip(rows) {
            let time = format!("{:02}:{:02}", m.start / 3600, m.start % 3600 / 60);
            out.push(P::theater_schedule(j, m.ticket, &time, &m.name));
        }
    }
    out.push(P::theater_schedule_footer(map_id));
    out
}
