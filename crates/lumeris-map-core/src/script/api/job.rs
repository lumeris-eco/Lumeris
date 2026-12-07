//! Script API for job changes and skill grants. Every command acts on the run's PC.

use lumeris_db::actor::SlotDict;
use lumeris_db::data::gd;
use lumeris_db::global::PcJob;
use lumeris_db::persist::hydrate::{classify_skills, skill_row};
use lumeris_db::skill::Skill;

use crate::db_writer::DbJob;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};

impl ScriptCtx {
    /// Changes the PC's job: saves the skill row of the old basic job, clears every skill map and skill point,
    /// loads the skill row of the new basic job, sets the job exp to 1, refills HP/MP/SP and sends the player info.
    pub async fn change_player_job(&mut self, job: PcJob) -> ScriptResult {
        let (char_id, queue) = self.with(|w, h| {
            let pc = w.pc(h.pc).map_err(|_| ScriptError::PcGone)?;
            let (char_id, row) = (pc.char_id.0, skill_row(pc));
            w.db.push(DbJob::Write {
                name: "save_skills",
                run: Box::new(move |db| {
                    let row = row.clone();
                    Box::pin(async move { db.save_skills(char_id, &row).await })
                }),
            });
            Ok((char_id, w.db.clone()))
        })??;
        // the new job may share the old basic job, so the row is read only after the save above is written
        queue.barrier().await;
        let basic = u32::from(lumeris_db::actor::job::job_basic(job).0);
        let row = self.db(move |db| Box::pin(async move { db.load_skills(char_id, basic).await })).await?;
        // a failed load aborts before the PC changes, so the next save cannot overwrite the row with empty skills
        let row = row.map_err(|e| ScriptError::Msg(format!("skill row load failed: {e}")))?;
        self.with(|w, h| {
            let pc = w.pc_mut(h.pc).map_err(|_| ScriptError::PcGone)?;
            for m in [&mut pc.skills, &mut pc.skills2, &mut pc.skills2_1, &mut pc.skills2_2, &mut pc.skills_reserve, &mut pc.skills3] {
                m.clear();
            }
            pc.set_skill_point(0);
            pc.set_skill_point2t(0);
            pc.set_skill_point2x(0);
            pc.set_skill_point3(0);
            pc.job = job;
            if let Some(s) = row {
                pc.jexp = s.jobexp;
                pc.set_skill_point(s.skillpoint);
                pc.set_skill_point2x(s.skillpoint2x);
                pc.set_skill_point2t(s.skillpoint2t);
                pc.set_skill_point3(s.skillpoint3);
                classify_skills(pc, &s.skills, &gd().skills);
                pc.set_job_level3(if s.joblv == 0 { 1 } else { s.joblv });
            }
            pc.jexp = 1;
            w.flush_events();
            crate::status_calc::calc_status(w, h.pc);
            let pc = w.pc_mut(h.pc).map_err(|_| ScriptError::PcGone)?;
            (pc.hp, pc.mp, pc.sp) = (pc.max_hp, pc.max_mp, pc.max_sp);
            crate::item::player_info(w, h.pc);
            Ok(())
        })?
    }

    /// Grants level 1 of skill `id` to the skill map of the PC's current job tier when the tier's job level reaches
    /// the level the job's skill list sets for it; a skill already known is kept. Without `ignore_skill_list` a
    /// skill missing from the current job's list is refused; with it the needed job level is 1.
    pub fn learn_skill(&mut self, id: u32, ignore_skill_list: bool) -> ScriptResult {
        self.with(|w, h| {
            let pc = w.pc_mut(h.pc).map_err(|_| ScriptError::PcGone)?;
            let job_lv = if ignore_skill_list {
                1
            } else {
                match gd().skills.skill_list(pc.job).iter().find(|&&(i, _)| i == id) {
                    Some(&(_, lv)) => lv,
                    None => return Ok(()),
                }
            };
            let Some(skill) = gd().skills.get_skill(id, 1) else { return Ok(()) };
            let add = |m: &mut SlotDict<u32, Skill>| {
                if !m.contains_key(&id) {
                    m.insert(id, skill.clone());
                }
            };
            // four independent checks: a novice matches the basic and both second tiers
            if pc.job == pc.job_basic() {
                if pc.job_level1() < job_lv {
                    return Ok(());
                }
                add(&mut pc.skills);
            }
            if pc.job == pc.job_2x() {
                if pc.job_level2x() < job_lv {
                    return Ok(());
                }
                add(&mut pc.skills2);
            }
            if pc.job == pc.job_2t() {
                if pc.job_level2t() < job_lv {
                    return Ok(());
                }
                add(&mut pc.skills2);
            }
            if pc.job == pc.job_3() {
                if pc.job_level3() < job_lv {
                    return Ok(());
                }
                add(&mut pc.skills3);
            }
            crate::status_calc::calc_status(w, h.pc);
            crate::item::player_info(w, h.pc);
            Ok(())
        })?
    }
}
