//! The only bridge between rows and actors: `ActorPc::from_record` and `CharSave::capture`, both pure and sync.

use std::collections::BTreeMap;

use super::{CharRecord, CharRow, CharSave, DualJobSave, FGardenRow, FurnitureRow, NaviRow, PaperRow, SaveScope, SkillRow, VarBlob};
use crate::actor::{ActorFurniture, ActorPc, AnotherDetail, SlotDict, PlayerDualJobInfo};
use crate::bitmask::BitMask;
use crate::data::GameData;
use crate::econ::demic::ChipDb;
use crate::econ::garden::FGarden;
use crate::econ::tamaire::TamaireRental;
use crate::global::{PcGender, PcJob, PcRace, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use crate::ids::{AccountId, ActorId, CharId, PartyId, RingId};
use crate::item::Inventory;
use crate::item::blob::BlobError;
use crate::map::MapDb;
use crate::model::TamaireLending;
use crate::navi;
use crate::quest::Quest;
use crate::skill::{Skill, SkillDb};

/// A character that must not go online.
#[derive(Debug, thiserror::Error)]
pub enum HydrateError {
    /// Neither the map, its template, nor the save map is known; the pc is refused instead of going online half-loaded.
    #[error("char {char_id}: unknown map {map_id} and save map {save_map}")]
    UnknownMap { char_id: u32, map_id: u32, save_map: u32 },
    #[error("char {char_id}: {what}: {source}")]
    Blob { char_id: u32, what: &'static str, source: BlobError },
    #[error("char {char_id}: {what} out of range")]
    BadRow { char_id: u32, what: &'static str },
}

/// Chip-id lookup over [`ChipDb`], the one lookup inventory decoding needs.
struct Chips<'a>(&'a ChipDb);

impl crate::item::DecodeLookups for Chips<'_> {
    fn chip_known(&self, chip_id: i16) -> bool {
        self.0.by_chip_id(chip_id).is_some()
    }
}

/// Current UTC time in 100 ns ticks since 0001-01-01, the time unit of the rental filter in the inventory decode.
fn now_ticks_utc() -> i64 {
    const UNIX_EPOCH_TICKS: i64 = 621_355_968_000_000_000;
    chrono::Utc::now().timestamp_micros().saturating_mul(10).saturating_add(UNIX_EPOCH_TICKS)
}

/// Sorts a saved skill blob into the pc's skill maps by job: the inverse of [`skills_to_save`].
/// Unknown (id, level) pairs are dropped with a warning; the first entry of an id wins; maps keep blob order.
pub fn classify_skills(pc: &mut ActorPc, blob: &[(u32, u8)], skills: &SkillDb) {
    let has = |job: PcJob, id: u32| skills.skill_list(job).iter().any(|(i, _)| *i == id);
    let (job, basic, x, t, three, rebirth) = (pc.job, pc.job_basic(), pc.job_2x(), pc.job_2t(), pc.job_3(), pc.rebirth());
    for &(id, lv) in blob {
        let Some(s) = skills.get_skill(id, lv) else {
            tracing::warn!(char_id = pc.char_id.0, id, lv, "unknown skill dropped");
            continue;
        };
        let add = |m: &mut SlotDict<u32, Skill>, s: &Skill| {
            if !m.contains_key(&id) {
                m.insert(id, s.clone());
            }
        };
        if has(basic, id) {
            add(&mut pc.skills, &s);
        } else if has(x, id) || has(t, id) {
            let second = if has(x, id) { x } else { t };
            if !rebirth {
                add(if job == second { &mut pc.skills2 } else { &mut pc.skills_reserve }, &s);
            } else {
                add(if second == x { &mut pc.skills2_1 } else { &mut pc.skills2_2 }, &s);
                add(&mut pc.skills2, &s);
            }
        } else if has(three, id) {
            add(&mut pc.skills3, &s);
        } else {
            add(&mut pc.skills, &s);
        }
    }
}

/// Skill blob write order: reborn `skills, skills2_1, skills2_2, skills3`, else
/// `skills, skills2, skills_reserve`, each in map order; `no_save` skills are left out.
pub fn skills_to_save(pc: &ActorPc) -> Vec<(u32, u8)> {
    let maps = if pc.rebirth() {
        [&pc.skills, &pc.skills2_1, &pc.skills2_2, &pc.skills3]
    } else {
        [&pc.skills, &pc.skills2, &pc.skills_reserve, &SlotDict::new()]
    };
    maps.into_iter().flat_map(|m| m.values()).filter(|s| !s.no_save).map(|s| (s.id(), s.level)).collect()
}

/// The `skill` row of the PC's current basic job.
pub fn skill_row(pc: &ActorPc) -> SkillRow {
    SkillRow {
        jobbasic: u32::from(pc.job_basic().0),
        // `joblv` is the third job level, not the current job's level
        joblv: pc.job_level3(),
        jobexp: pc.jexp,
        skillpoint: pc.skill_point(),
        skillpoint2x: pc.skill_point2x(),
        skillpoint2t: pc.skill_point2t(),
        skillpoint3: pc.skill_point3(),
        skills: skills_to_save(pc),
    }
}

fn vars_into(v: VarBlob, ints: &mut BTreeMap<String, i32>, masks: &mut BTreeMap<String, BitMask>, strs: &mut BTreeMap<String, String>) {
    // insert-or-replace over what the char row already set (such as the remaining quest count)
    ints.extend(v.ints);
    masks.extend(v.masks.into_iter().map(|(k, m)| (k, BitMask::new(m))));
    strs.extend(v.strs);
}

fn vars_of(ints: &BTreeMap<String, i32>, masks: &BTreeMap<String, BitMask>, strs: &BTreeMap<String, String>) -> VarBlob {
    VarBlob { ints: ints.clone(), masks: masks.iter().map(|(k, m)| (k.clone(), m.value)).collect(), strs: strs.clone() }
}

/// Rows of a place other than GARDEN/ROOM were already dropped by `read_fgardens`.
fn garden_of(g: FGardenRow) -> FGarden {
    let mut furnitures: [Vec<ActorFurniture>; 2] = Default::default();
    for f in g.furniture {
        let Some(list) = furnitures.get_mut(usize::from(f.place)) else { continue };
        let mut a = ActorFurniture { item_id: f.item_id, z: f.z, x_axis: f.xaxis, y_axis: f.yaxis, z_axis: f.zaxis, motion: f.motion, ..ActorFurniture::default() };
        (a.name, a.pict_id, a.x, a.y) = (f.name, f.pict_id, f.x, f.y);
        list.push(a);
    }
    FGarden { fgarden_id: g.id, equipments: g.parts, fuel: g.fuel, garden_no: g.garden_no, storage_cap: g.storage_cap, furnitures, ..FGarden::default() }
}

fn furniture_rows(g: &FGarden) -> Vec<FurnitureRow> {
    g.furnitures
        .iter()
        .zip(0u8..)
        .flat_map(|(list, place)| {
            list.iter().map(move |a| FurnitureRow {
                place,
                item_id: a.item_id,
                pict_id: a.pict_id,
                x: a.x,
                y: a.y,
                z: a.z,
                xaxis: a.x_axis,
                yaxis: a.y_axis,
                zaxis: a.z_axis,
                motion: a.motion,
                name: a.name.clone(),
            })
        })
        .collect()
}

impl ActorPc {
    /// Builds a pc from a full character record, dual-job data included. The record fails as a whole: an
    /// unknown map and save map, a bad blob or an out-of-range enum refuses the login. Unknown ids inside the
    /// data (skills, mobs, quest, navi events, DEMIC chips) are dropped with a warning.
    pub fn from_record(rec: CharRecord, gd: &GameData) -> Result<ActorPc, HydrateError> {
        let r = rec.row;
        let char_id = r.char_id;
        let bad = |what| HydrateError::BadRow { char_id, what };
        let mut pc = ActorPc::new();
        pc.char_id = CharId(char_id);
        pc.account_id = AccountId(r.account_id);
        pc.base.name = r.name;
        pc.race = match r.race {
            4 => PcRace::None,
            b => PcRace::from_u8(b).ok_or_else(|| bad("race"))?,
        };
        pc.gender = match r.gender {
            2 => PcGender::None,
            b => PcGender::from_u8(b).ok_or_else(|| bad("gender"))?,
        };
        pc.using_paper_id = r.usingpaper_id;
        pc.page_exp = r.pageexp;
        pc.player_title_id = r.title_id;
        pc.set_tail_style(r.tailstyle);
        pc.set_wing_style(r.wingstyle);
        pc.set_wing_color(r.wingcolor);
        pc.set_hair_style(r.hairstyle);
        pc.set_hair_color(r.haircolor);
        pc.set_wig(r.wig);
        pc.set_face(r.face);
        pc.job = PcJob(u16::from(r.job));
        // an unknown map falls back to the save point, so a pc never goes online half-loaded
        let (map_id, cx, cy, info) = match gd.maps.get_or_template(r.mapid) {
            Some(i) => (r.mapid, r.x, r.y, i),
            None => match gd.maps.get_or_template(r.save_map) {
                Some(i) => (r.save_map, r.save_x, r.save_y, i),
                None => return Err(HydrateError::UnknownMap { char_id, map_id: r.mapid, save_map: r.save_map }),
            },
        };
        pc.base.map_id = map_id;
        pc.base.x = pos_x8to16(cx, info.width);
        pc.base.y = pos_y8to16(cy, info.height);
        pc.set_level(r.lv);
        pc.level1 = r.lv1;
        pc.set_job_level1(r.jlv1);
        pc.set_job_level2x(r.jlv2x);
        pc.set_job_level2t(r.jlv2t);
        pc.set_job_level3(r.jlv3);
        pc.set_joint_job_level(r.jointjlv);
        pc.set_quest_remaining(r.questremaining);
        pc.quest_next_reset_time = r.questresettime;
        pc.set_fame(r.fame);
        pc.slot = r.slot;
        pc.base.dir = u16::from(r.dir) * 45;
        (pc.save_map, pc.save_x, pc.save_y) = (r.save_map, r.save_x, r.save_y);
        let b = &mut pc.base;
        (b.hp, b.mp, b.sp, b.max_hp, b.max_mp, b.max_sp, b.ep) = (r.hp, r.mp, r.sp, r.max_hp, r.max_mp, r.max_sp, r.ep);
        pc.ep_login_time = r.eplogindate;
        pc.ep_greeting_time = r.epgreetingdate;
        pc.ep_used = r.epused;
        pc.cl = r.cl;
        (pc.str, pc.dex, pc.int, pc.vit, pc.agi, pc.mag) = (r.str, r.dex, r.intel, r.vit, r.agi, r.mag);
        pc.set_stats_point(r.statspoint);
        pc.set_skill_point(r.skillpoint);
        pc.set_skill_point2x(r.skillpoint2x);
        pc.set_skill_point2t(r.skillpoint2t);
        pc.set_skill_point3(r.skillpoint3);
        pc.ex_stat_point = r.exstatpoint;
        pc.ex_skill_point = r.exskillpoint;
        pc.set_gold(r.gold);
        pc.set_cp(r.cp);
        pc.set_ecoin(r.ecoin);
        pc.set_ncpoint(r.ncpoint);
        pc.cexp = r.cexp;
        pc.joint_jexp = r.jjexp;
        pc.explorer_exp = r.explorerexp;
        // `jexp` is not read back: the skill row's `jobexp` is the JEXP
        pc.set_wrp(r.wrp);
        pc.possession_target = r.possession_target;
        pc.abyss_floor = r.abyssfloor;
        pc.party_id = (r.party != 0).then_some(PartyId(r.party));
        pc.ring_id = (r.ring != 0).then_some(RingId(r.ring));
        pc.golem_id = (r.golem != 0).then_some(ActorId(r.golem));
        pc.dual_job_id = r.dualjobid;
        // an unknown quest id or a missing end time leaves the pc without a quest
        if r.questid != 0 {
            pc.quest = r.questendtime.and_then(|end| {
                let mut q = Quest::new(r.questid, &gd.quests)?;
                q.end_time = end;
                q.status = r.queststatus;
                q.current_count = [r.questcurrentcount1, r.questcurrentcount2, r.questcurrentcount3];
                Some(q)
            });
            if pc.quest.is_none() {
                tracing::warn!(char_id, quest = r.questid, "unknown quest or no end time: quest dropped");
            }
        }

        if let Some(s) = rec.skills {
            pc.set_job_level3(if s.joblv == 0 { 1 } else { s.joblv });
            pc.jexp = s.jobexp;
            // the skill row overrides the char row's points
            pc.set_skill_point(s.skillpoint);
            pc.set_skill_point2x(s.skillpoint2x);
            pc.set_skill_point2t(s.skillpoint2t);
            pc.set_skill_point3(s.skillpoint3);
            classify_skills(&mut pc, &s.skills, &gd.skills);
        }
        // full load order: skills, gardens, vars, navi
        let (mut g1, mut g2) = (None, None);
        for g in rec.fgardens {
            if g.garden_no == 2 || g1.is_some() {
                g2 = Some(garden_of(g));
            } else {
                g1 = Some(garden_of(g));
            }
        }
        if g1.is_none()
            && let Some(g) = g2.take()
        {
            pc.active_garden_no = g.garden_no;
            g1 = Some(g);
        }
        (pc.fgarden, pc.fgarden2) = (g1, g2);
        vars_into(rec.cvar, &mut pc.c_int.0, &mut pc.c_mask.0, &mut pc.c_str.0);
        vars_into(rec.avar, &mut pc.a_int.0, &mut pc.a_mask.0, &mut pc.a_str.0);
        pc.navi = gd.navi.new_player_navi();
        for n in &rec.navi {
            pc.navi.apply_row(&navi::NaviRow {
                category: n.category_id,
                event: n.event_id,
                state: n.state,
                // bit patterns: the column is a signed int
                display_steps: n.display_steps as u32,
                finished_steps: n.finished_steps as u32,
            });
        }

        for p in &rec.papers {
            // first wins on a duplicate id
            pc.another_papers.entry(p.paper_id).or_insert(AnotherDetail { lv: p.lv, value: p.value });
        }
        let items = &gd.items.items;
        let chips = Chips(&gd.econ.chips);
        if let Some(blob) = &rec.inventory {
            pc.inventory = Inventory::decode(blob, items, &chips, now_ticks_utc())
                .map_err(|source| HydrateError::Blob { char_id, what: "inventory", source })?;
        }
        if let Some(blob) = &rec.warehouse {
            pc.inventory
                .decode_warehouse(blob, items)
                .map_err(|source| HydrateError::Blob { char_id, what: "warehouse", source })?;
        }
        (pc.vshop_points, pc.used_vshop_points) = rec.vshop;
        for (m, v) in pc.stamp.0.iter_mut().zip(rec.stamps) {
            *m = BitMask::new(i32::from(v));
        }
        pc.tamaire_lending = rec.tamaire_lending.map(|l| TamaireLending {
            lender: l.char_id,
            lender_name: pc.base.name.clone(),
            job_type: l.jobtype,
            base_level: l.baselv,
            post_due: Some(l.postdue),
            comment: l.comment,
            renters: l.renters,
        });
        pc.tamaire_rental = rec.tamaire_rental.map(|t| TamaireRental {
            renter: t.char_id,
            current_lender: t.currentlender,
            last_lender: t.lastlender,
            rent_due: t.rentdue,
            ..TamaireRental::default()
        });
        for (mob, state) in rec.mob_guide {
            if gd.mobs.contains(mob) {
                pc.monster_guide.insert(mob, state);
            } else {
                tracing::warn!(char_id, mob, "monster guide: unknown mob dropped");
            }
        }
        if !rec.dualjob.is_empty() {
            pc.player_dual_job_list = rec
                .dualjob
                .iter()
                .map(|d| (d.series, PlayerDualJobInfo { dual_job_id: d.series, dual_job_level: d.level, dual_job_exp: d.exp }))
                .collect();
        }
        pc.dual_job_skills = rec
            .dualjob_skills
            .iter()
            .filter_map(|&(id, lv)| {
                let s = gd.skills.get_skill(id, lv);
                if s.is_none() {
                    tracing::warn!(char_id, id, lv, "dual job: unknown skill dropped");
                }
                s
            })
            .collect();
        Ok(pc)
    }
}

impl CharSave {
    /// security: leaves the account-wide warehouse, account vars and gardens alone. An offline golem owner's
    /// copies are stale once another char of the account has logged in, and saving them would roll the live ones back.
    pub fn drop_account_parts(&mut self) {
        if let Some(items) = self.items.as_mut() {
            items.1 = None;
        }
        self.avar = None;
        self.fgardens.clear();
    }

    /// The owned snapshot a save writes, taken under the world lock. Autosave passes `full_info: true` too, so
    /// skills and dual job are never left stale. The inventory and warehouse are always written when `item_info` is
    /// set, with no gate on item count or on an empty or unchanged container. A caller saving a char whose
    /// account-wide parts must not be written (offline golem owner) calls `drop_account_parts`.
    pub fn capture(pc: &ActorPc, scope: SaveScope, maps: &MapDb) -> CharSave {
        // unhosted map (no info for it or its template): the player returns to the save point
        let (mapid, x, y) = match maps.get_or_template(pc.map_id) {
            Some(i) => (pc.map_id, pos_x16to8(pc.x, i.width), pos_y16to8(pc.y, i.height)),
            None => (pc.save_map, pc.save_x, pc.save_y),
        };
        let q = pc.quest.as_ref();
        let row = CharRow {
            char_id: pc.char_id.0,
            account_id: pc.account_id.0,
            name: pc.name.clone(),
            race: pc.race as u8,
            gender: pc.gender as u8,
            // stored as one byte: every defined job fits except BREEDER/GARDNER, which are truncated to the low byte
            job: pc.job.0 as u8,
            hairstyle: pc.hair_style(),
            haircolor: pc.hair_color(),
            wig: pc.wig(),
            face: pc.face(),
            mapid,
            x,
            y,
            dir: (pc.dir / 45) as u8,
            lv: pc.level(),
            lv1: pc.level1,
            jlv1: pc.job_level1(),
            jlv2x: pc.job_level2x(),
            jlv2t: pc.job_level2t(),
            jlv3: pc.job_level3(),
            jointjlv: pc.joint_job_level(),
            questremaining: pc.quest_remaining(),
            slot: pc.slot,
            hp: pc.hp,
            max_hp: pc.max_hp,
            mp: pc.mp,
            max_mp: pc.max_mp,
            sp: pc.sp,
            max_sp: pc.max_sp,
            str: pc.str,
            dex: pc.dex,
            intel: pc.int,
            vit: pc.vit,
            agi: pc.agi,
            mag: pc.mag,
            statspoint: pc.stats_point(),
            skillpoint: pc.skill_point(),
            skillpoint2x: pc.skill_point2x(),
            skillpoint2t: pc.skill_point2t(),
            skillpoint3: pc.skill_point3(),
            exstatpoint: pc.ex_stat_point,
            exskillpoint: pc.ex_skill_point,
            gold: pc.gold(),
            cexp: pc.cexp,
            jexp: pc.jexp,
            jjexp: pc.joint_jexp,
            explorerexp: pc.explorer_exp,
            save_map: pc.save_map,
            save_x: pc.save_x,
            save_y: pc.save_y,
            possession_target: pc.possession_target,
            // no quest: id 0, status 1 (OPEN), no end time (nothing reads it back)
            questid: q.map_or(0, |q| q.id),
            questendtime: q.map(|q| q.end_time),
            queststatus: q.map_or(1, |q| q.status),
            questcurrentcount1: q.map_or(0, |q| q.current_count[0]),
            questcurrentcount2: q.map_or(0, |q| q.current_count[1]),
            questcurrentcount3: q.map_or(0, |q| q.current_count[2]),
            questresettime: pc.quest_next_reset_time,
            fame: pc.fame(),
            party: pc.party_id.map_or(0, |p| p.0),
            ring: pc.ring_id.map_or(0, |r| r.0),
            golem: pc.golem_id.map_or(0, |g| g.0),
            cp: pc.cp(),
            ecoin: pc.ecoin(),
            ncpoint: pc.ncpoint(),
            wrp: pc.wrp(),
            ep: pc.ep,
            eplogindate: pc.ep_login_time,
            epgreetingdate: pc.ep_greeting_time,
            epused: pc.ep_used,
            cl: pc.cl,
            tailstyle: pc.tail_style(),
            wingstyle: pc.wing_style(),
            wingcolor: pc.wing_color(),
            usingpaper_id: pc.using_paper_id,
            title_id: pc.player_title_id,
            abyssfloor: pc.abyss_floor,
            dualjobid: pc.dual_job_id,
            pageexp: pc.page_exp,
        };
        let fgardens = [&pc.fgarden, &pc.fgarden2]
            .into_iter()
            .flatten()
            .map(|g| FGardenRow {
                id: g.fgarden_id,
                garden_no: g.garden_no,
                parts: g.equipments,
                fuel: g.fuel,
                storage_cap: g.storage_cap,
                furniture: furniture_rows(g),
            })
            .collect();
        let navi = pc
            .navi
            .rows_to_save()
            .map(|n| NaviRow {
                category_id: n.category,
                event_id: n.event,
                state: n.state,
                display_steps: n.display_steps as i32,
                finished_steps: n.finished_steps as i32,
            })
            .collect();
        let full = scope.full_info;
        CharSave {
            row,
            cvar: vars_of(&pc.c_int.0, &pc.c_mask.0, &pc.c_str.0),
            avar: Some(vars_of(&pc.a_int.0, &pc.a_mask.0, &pc.a_str.0)),
            papers: pc.another_papers.iter().map(|(&paper_id, d)| PaperRow { paper_id, lv: d.lv, value: d.value }).collect(),
            fgardens,
            navi,
            items: scope.item_info.then(|| (pc.inventory.encode(pc.char_id), Some(pc.inventory.encode_ware()))),
            skills: full.then(|| skill_row(pc)),
            dualjob: full.then(|| DualJobSave {
                rows: pc
                    .player_dual_job_list
                    .iter()
                    .map(|(&series, d)| super::DualJobRow { series, level: d.dual_job_level, exp: d.dual_job_exp })
                    .collect(),
                series: pc.dual_job_id,
                skills: pc.dual_job_skills.iter().map(|s| (s.id(), s.level)).collect(),
            }),
            // `value as i16` into the smallint column; stamp masks use 10 bits, so nothing is lost
            stamps: std::array::from_fn(|i| pc.stamp.0[i].value as i16),
        }
    }
}
