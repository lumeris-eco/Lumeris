//! Per-character side tables: vars, skills, papers, stamps, monster guide, navi,
//! dual job, tamaire. `read_*`/`write_*` take a connection so `load_char`/`save_char` can run them
//! inside their own transaction; the `Db` methods are the partial saves, one transaction each.

use sqlx::PgConnection;
use tracing::warn;

use super::*;
use crate::persist::{
    BadBlob, DualJobRow, NaviRow, PaperRow, STAMP_GENRES, SkillRow, TamaireLendingRow, TamaireRentalRow, VarBlob,
    skill_blob,
};

fn bad_blob(table: &'static str, key: impl std::fmt::Display) -> impl FnOnce(BadBlob) -> DbError {
    let key = key.to_string();
    move |err| DbError::BadBlob { table, key, err }
}

// ---- vars -------------------------------------------------------------------------------------

pub(super) async fn read_var(c: &mut PgConnection, table: &'static str, id: u32) -> Result<VarBlob> {
    let sql = match table {
        "cvar" => "SELECT \"values\" FROM cvar WHERE char_id=$1",
        _ => "SELECT \"values\" FROM avar WHERE account_id=$1",
    };
    let b: Option<Vec<u8>> = sqlx::query_scalar(sql).bind(i64::from(id)).fetch_optional(&mut *c).await?;
    b.map_or(Ok(VarBlob::default()), |b| VarBlob::decode(&b).map_err(bad_blob(table, id)))
}

pub(super) async fn write_cvar(c: &mut PgConnection, char_id: u32, v: &VarBlob) -> Result<()> {
    sqlx::query("INSERT INTO cvar(char_id,\"values\") VALUES ($1,$2) ON CONFLICT (char_id) DO UPDATE SET \"values\"=EXCLUDED.\"values\"")
        .bind(i64::from(char_id))
        .bind(v.encode())
        .execute(&mut *c)
        .await?;
    Ok(())
}

pub(super) async fn write_avar(c: &mut PgConnection, account_id: u32, v: &VarBlob) -> Result<()> {
    sqlx::query("INSERT INTO avar(account_id,\"values\") VALUES ($1,$2) ON CONFLICT (account_id) DO UPDATE SET \"values\"=EXCLUDED.\"values\"")
        .bind(i64::from(account_id))
        .bind(v.encode())
        .execute(&mut *c)
        .await?;
    Ok(())
}

// ---- skills -----------------------------------------------------------------------------------

pub(super) async fn read_skills(c: &mut PgConnection, char_id: u32, jobbasic: u32) -> Result<Option<SkillRow>> {
    let r = sqlx::query(
        "SELECT skills,jobbasic,joblv,jobexp::text AS jobexp,skillpoint,skillpoint2x,skillpoint2t,skillpoint3 \
         FROM skill WHERE char_id=$1 AND jobbasic=$2",
    )
    .bind(i64::from(char_id))
    .bind(i64::from(jobbasic))
    .fetch_optional(&mut *c)
    .await?;
    let Some(r) = r else { return Ok(None) };
    let blob: Vec<u8> = r.try_get("skills")?;
    Ok(Some(SkillRow {
        jobbasic: int(&r, "jobbasic")?,
        joblv: int(&r, "joblv")?,
        jobexp: Col::get(&r, "jobexp")?,
        skillpoint: int(&r, "skillpoint")?,
        skillpoint2x: int(&r, "skillpoint2x")?,
        skillpoint2t: int(&r, "skillpoint2t")?,
        skillpoint3: int(&r, "skillpoint3")?,
        skills: skill_blob::decode(&blob).map_err(bad_blob("skill", char_id))?,
    }))
}

pub(super) async fn write_skills(c: &mut PgConnection, char_id: u32, s: &SkillRow) -> Result<()> {
    sqlx::query(
        "INSERT INTO skill(char_id,skills,jobbasic,joblv,jobexp,skillpoint,skillpoint2x,skillpoint2t,skillpoint3) \
         VALUES ($1,$2,$3,$4,$5::numeric,$6,$7,$8,$9) ON CONFLICT (char_id,jobbasic) DO UPDATE SET \
         skills=EXCLUDED.skills,joblv=EXCLUDED.joblv,jobexp=EXCLUDED.jobexp,skillpoint=EXCLUDED.skillpoint,\
         skillpoint2x=EXCLUDED.skillpoint2x,skillpoint2t=EXCLUDED.skillpoint2t,skillpoint3=EXCLUDED.skillpoint3",
    )
    .bind(i64::from(char_id))
    .bind(skill_blob::encode(&s.skills))
    .bind(i64::from(s.jobbasic))
    .bind(i16::from(s.joblv))
    .bind(s.jobexp.to_string())
    .bind(i32::from(s.skillpoint))
    .bind(i32::from(s.skillpoint2x))
    .bind(i32::from(s.skillpoint2t))
    .bind(i32::from(s.skillpoint3))
    .execute(&mut *c)
    .await?;
    Ok(())
}

// ---- another papers ---------------------------------------------------------------------------

pub(super) async fn read_papers(c: &mut PgConnection, char_id: u32) -> Result<Vec<PaperRow>> {
    let rows = sqlx::query("SELECT paper_id,paper_lv,paper_value::text AS paper_value FROM another_paper WHERE char_id=$1 ORDER BY paper_id")
        .bind(i64::from(char_id))
        .fetch_all(&mut *c)
        .await?;
    rows.iter()
        .map(|r| Ok(PaperRow { paper_id: int(r, "paper_id")?, lv: int(r, "paper_lv")?, value: Col::get(r, "paper_value")? }))
        .collect()
}

/// Delete + reinsert. A duplicate `paper_id` fails the PK and, inside `save_char`, rolls back the whole save.
pub(super) async fn write_papers(c: &mut PgConnection, char_id: u32, papers: &[PaperRow]) -> Result<()> {
    sqlx::query("DELETE FROM another_paper WHERE char_id=$1").bind(i64::from(char_id)).execute(&mut *c).await?;
    for p in papers {
        sqlx::query("INSERT INTO another_paper(char_id,paper_id,paper_lv,paper_value) VALUES ($1,$2,$3,$4::numeric)")
            .bind(i64::from(char_id))
            .bind(i64::from(p.paper_id))
            .bind(i16::from(p.lv))
            .bind(p.value.to_string())
            .execute(&mut *c)
            .await?;
    }
    Ok(())
}

// ---- stamps -----------------------------------------------------------------------------------

pub(super) async fn read_stamps(c: &mut PgConnection, char_id: u32) -> Result<[i16; STAMP_GENRES]> {
    let rows = sqlx::query("SELECT stamp_id,value FROM stamp WHERE char_id=$1").bind(i64::from(char_id)).fetch_all(&mut *c).await?;
    let mut out = [0; STAMP_GENRES];
    for r in &rows {
        let genre: u8 = int(r, "stamp_id")?;
        match out.get_mut(usize::from(genre)) {
            Some(v) => *v = r.try_get("value")?,
            // logged and skipped, so one stray row never aborts the rest of the load
            None => warn!(char_id, genre, "stamp genre out of range, ignored"),
        }
    }
    Ok(out)
}

/// All 22 genres in one upsert.
pub(super) async fn write_stamps(c: &mut PgConnection, char_id: u32, stamps: &[i16; STAMP_GENRES]) -> Result<()> {
    let genres: Vec<i16> = (0..STAMP_GENRES as i16).collect();
    sqlx::query(
        "INSERT INTO stamp(char_id,stamp_id,value) SELECT $1,g,v FROM UNNEST($2::int2[],$3::int2[]) AS t(g,v) \
         ON CONFLICT (char_id,stamp_id) DO UPDATE SET value=EXCLUDED.value",
    )
    .bind(i64::from(char_id))
    .bind(genres)
    .bind(stamps.to_vec())
    .execute(&mut *c)
    .await?;
    Ok(())
}

// ---- monster guide ----------------------------------------------------------------------------

pub(super) async fn read_mob_guide(c: &mut PgConnection, char_id: u32) -> Result<Vec<(u32, bool)>> {
    let rows = sqlx::query("SELECT mob_id,state FROM mobstates WHERE char_id=$1 ORDER BY mob_id")
        .bind(i64::from(char_id))
        .fetch_all(&mut *c)
        .await?;
    rows.iter().map(|r| Ok((int(r, "mob_id")?, r.try_get::<i16, _>("state")? != 0))).collect()
}

// ---- navi -------------------------------------------------------------------------------------

pub(super) async fn read_navi(c: &mut PgConnection, char_id: u32) -> Result<Vec<NaviRow>> {
    let rows = sqlx::query(
        "SELECT category_id,event_id,state,display_steps,finished_steps FROM navi WHERE char_id=$1 ORDER BY category_id,event_id",
    )
    .bind(i64::from(char_id))
    .fetch_all(&mut *c)
    .await?;
    rows.iter()
        .map(|r| {
            Ok(NaviRow {
                category_id: int(r, "category_id")?,
                event_id: int(r, "event_id")?,
                state: int(r, "state")?,
                display_steps: r.try_get("display_steps")?,
                finished_steps: r.try_get("finished_steps")?,
            })
        })
        .collect()
}

/// Delete + reinsert of the events that differ from the default. The step
/// bits are stored as integer bitmasks, so every step survives the round trip.
pub(super) async fn write_navi(c: &mut PgConnection, char_id: u32, navi: &[NaviRow]) -> Result<()> {
    sqlx::query("DELETE FROM navi WHERE char_id=$1").bind(i64::from(char_id)).execute(&mut *c).await?;
    for n in navi.iter().filter(|n| (n.state, n.display_steps, n.finished_steps) != (1, 1, 0)) {
        sqlx::query("INSERT INTO navi(char_id,category_id,event_id,state,display_steps,finished_steps) VALUES ($1,$2,$3,$4,$5,$6)")
            .bind(i64::from(char_id))
            .bind(i64::from(n.category_id))
            .bind(i64::from(n.event_id))
            .bind(i16::from(n.state))
            .bind(n.display_steps)
            .bind(n.finished_steps)
            .execute(&mut *c)
            .await?;
    }
    Ok(())
}

// ---- dual job ---------------------------------------------------------------------------------

pub(super) async fn read_dualjob(c: &mut PgConnection, char_id: u32, series: u8) -> Result<(Vec<DualJobRow>, Vec<(u32, u8)>)> {
    let rows = sqlx::query("SELECT series_id,level,exp::text AS exp FROM dualjob WHERE char_id=$1 ORDER BY series_id")
        .bind(i64::from(char_id))
        .fetch_all(&mut *c)
        .await?;
    let jobs = rows
        .iter()
        .map(|r| Ok(DualJobRow { series: int(r, "series_id")?, level: int(r, "level")?, exp: Col::get(r, "exp")? }))
        .collect::<Result<_>>()?;
    let rows = sqlx::query("SELECT skill_id,skill_level FROM dualjob_skill WHERE char_id=$1 AND series_id=$2 ORDER BY skill_id")
        .bind(i64::from(char_id))
        .bind(i16::from(series))
        .fetch_all(&mut *c)
        .await?;
    let skills = rows.iter().map(|r| Ok((int(r, "skill_id")?, int(r, "skill_level")?))).collect::<Result<_>>()?;
    Ok((jobs, skills))
}

/// Writes every series row; `skills` = Some writes the current series' skill list too.
pub(super) async fn write_dualjob(c: &mut PgConnection, char_id: u32, rows: &[DualJobRow], series: u8, skills: Option<&[(u32, u8)]>) -> Result<()> {
    let id = i64::from(char_id);
    sqlx::query("DELETE FROM dualjob WHERE char_id=$1").bind(id).execute(&mut *c).await?;
    for j in rows {
        sqlx::query("INSERT INTO dualjob(char_id,series_id,level,exp) VALUES ($1,$2,$3,$4::numeric)")
            .bind(id)
            .bind(i16::from(j.series))
            .bind(i16::from(j.level))
            .bind(j.exp.to_string())
            .execute(&mut *c)
            .await?;
    }
    if let Some(skills) = skills {
        sqlx::query("DELETE FROM dualjob_skill WHERE char_id=$1 AND series_id=$2").bind(id).bind(i16::from(series)).execute(&mut *c).await?;
        for (skill, lv) in skills {
            sqlx::query("INSERT INTO dualjob_skill(char_id,series_id,skill_id,skill_level) VALUES ($1,$2,$3,$4)")
                .bind(id)
                .bind(i16::from(series))
                .bind(i64::from(*skill))
                .bind(i16::from(*lv))
                .execute(&mut *c)
                .await?;
        }
    }
    Ok(())
}

// ---- tamaire ----------------------------------------------------------------------------------

pub(super) async fn read_tamaire_lending(c: &mut PgConnection, char_id: u32) -> Result<Option<TamaireLendingRow>> {
    let r = sqlx::query("SELECT jobtype,baselv,postdue,comment,renter1,renter2,renter3,renter4 FROM tamairelending WHERE char_id=$1")
        .bind(i64::from(char_id))
        .fetch_optional(&mut *c)
        .await?;
    let Some(r) = r else { return Ok(None) };
    let mut renters = Vec::new();
    for col in ["renter1", "renter2", "renter3", "renter4"] {
        let id: u32 = int(&r, col)?;
        if id != 0 {
            renters.push(id);
        }
    }
    Ok(Some(TamaireLendingRow {
        char_id,
        jobtype: int(&r, "jobtype")?,
        baselv: int(&r, "baselv")?,
        postdue: r.try_get("postdue")?,
        comment: r.try_get("comment")?,
        renters,
    }))
}

pub(super) async fn read_tamaire_rental(c: &mut PgConnection, char_id: u32) -> Result<Option<TamaireRentalRow>> {
    let sql = format!("SELECT {} FROM tamairerental WHERE char_id=$1", TamaireRentalRow::select_list());
    let r = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(i64::from(char_id)).fetch_optional(&mut *c).await?;
    r.as_ref().map(TamaireRentalRow::from_pg).transpose()
}

/// renter1..4; renters beyond 4 are dropped silently.
fn renters(l: &TamaireLendingRow) -> [i64; 4] {
    let mut out = [0; 4];
    for (o, r) in out.iter_mut().zip(&l.renters) {
        *o = i64::from(*r);
    }
    out
}

impl Db {
    async fn conn(&self) -> Result<sqlx::pool::PoolConnection<Postgres>> {
        Ok(self.pool.acquire().await?)
    }

    /// Saves cvar, and avar if given, in one transaction. Fails if
    /// the char row is gone.
    pub async fn save_var(&self, char_id: u32, cvar: &VarBlob, avar: Option<&VarBlob>) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        let account_id = lock_char(&mut tx, char_id).await?;
        write_cvar(&mut tx, char_id, cvar).await?;
        if let Some(a) = avar {
            write_avar(&mut tx, account_id, a).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Edits the cvar of an offline char under a row lock and never touches avar, so the account vars of
    /// another char of the account that is online are not overwritten.
    pub async fn update_cvar(&self, char_id: u32, f: impl FnOnce(&mut VarBlob)) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        lock_char(&mut tx, char_id).await?;
        let mut v = read_var(&mut tx, "cvar", char_id).await?;
        f(&mut v);
        write_cvar(&mut tx, char_id, &v).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn load_skills(&self, char_id: u32, jobbasic: u32) -> Result<Option<SkillRow>> {
        read_skills(&mut *self.conn().await?, char_id, jobbasic).await
    }

    /// Saves one skill row (used on a job change).
    pub async fn save_skills(&self, char_id: u32, s: &SkillRow) -> Result<()> {
        write_skills(&mut *self.conn().await?, char_id, s).await
    }

    /// Replaces the char's another-paper rows in one transaction.
    pub async fn save_papers(&self, char_id: u32, papers: &[PaperRow]) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        write_papers(&mut tx, char_id, papers).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Upserts one stamp genre (script command).
    pub async fn save_stamp(&self, char_id: u32, genre: u8, value: i16) -> Result<()> {
        sqlx::query("INSERT INTO stamp(char_id,stamp_id,value) VALUES ($1,$2,$3) ON CONFLICT (char_id,stamp_id) DO UPDATE SET value=EXCLUDED.value")
            .bind(i64::from(char_id))
            .bind(i16::from(genre))
            .bind(value)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Upserts one monster guide entry (one row per mob).
    pub async fn save_mob_guide(&self, char_id: u32, mob_id: u32, state: bool) -> Result<()> {
        sqlx::query("INSERT INTO mobstates(char_id,mob_id,state) VALUES ($1,$2,$3) ON CONFLICT (char_id,mob_id) DO UPDATE SET state=EXCLUDED.state")
            .bind(i64::from(char_id))
            .bind(i64::from(mob_id))
            .bind(i16::from(state))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn load_mob_guide(&self, char_id: u32) -> Result<Vec<(u32, bool)>> {
        read_mob_guide(&mut *self.conn().await?, char_id).await
    }

    /// Every dual-job series row and the skills of `series`.
    pub async fn load_dualjob(&self, char_id: u32, series: u8) -> Result<(Vec<DualJobRow>, Vec<(u32, u8)>)> {
        read_dualjob(&mut *self.conn().await?, char_id, series).await
    }

    /// Saves the dual-job rows (and skills, if given) in one transaction.
    pub async fn save_dualjob(&self, char_id: u32, rows: &[DualJobRow], series: u8, skills: Option<&[(u32, u8)]>) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        write_dualjob(&mut tx, char_id, rows, series, skills).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn get_tamaire_lending(&self, char_id: u32) -> Result<Option<TamaireLendingRow>> {
        read_tamaire_lending(&mut *self.conn().await?, char_id).await
    }

    /// Creates a lending; renters always start empty (renter1..4 = 0).
    pub async fn create_tamaire_lending(&self, l: &TamaireLendingRow) -> Result<()> {
        sqlx::query("INSERT INTO tamairelending(char_id,jobtype,baselv,postdue,comment) VALUES ($1,$2,$3,$4,$5)")
            .bind(i64::from(l.char_id))
            .bind(i16::from(l.jobtype))
            .bind(i16::from(l.baselv))
            .bind(l.postdue)
            .bind(&l.comment)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Updates postdue, comment and renters of a lending; jobtype/baselv are never updated.
    pub async fn save_tamaire_lending(&self, l: &TamaireLendingRow) -> Result<()> {
        let r = renters(l);
        sqlx::query("UPDATE tamairelending SET postdue=$2,comment=$3,renter1=$4,renter2=$5,renter3=$6,renter4=$7 WHERE char_id=$1")
            .bind(i64::from(l.char_id))
            .bind(l.postdue)
            .bind(&l.comment)
            .bind(r[0])
            .bind(r[1])
            .bind(r[2])
            .bind(r[3])
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Posts (or re-posts) a lending: job type, level, due and comment are replaced, the renters are kept.
    pub async fn post_tamaire_lending(&self, l: &TamaireLendingRow) -> Result<()> {
        sqlx::query(
            "INSERT INTO tamairelending(char_id,jobtype,baselv,postdue,comment) VALUES ($1,$2,$3,$4,$5) \
             ON CONFLICT (char_id) DO UPDATE SET jobtype=$2,baselv=$3,postdue=$4,comment=$5",
        )
        .bind(i64::from(l.char_id))
        .bind(i16::from(l.jobtype))
        .bind(i16::from(l.baselv))
        .bind(l.postdue)
        .bind(&l.comment)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// The account owning character `char_id` (`None` = no such character).
    pub async fn char_account(&self, char_id: u32) -> Result<Option<u32>> {
        let a: Option<i64> = sqlx::query_scalar("SELECT account_id FROM \"char\" WHERE char_id=$1")
            .bind(i64::from(char_id))
            .fetch_optional(&self.pool)
            .await?;
        Ok(a.map(|a| a as u32))
    }

    pub async fn delete_tamaire_lending(&self, char_id: u32) -> Result<()> {
        sqlx::query("DELETE FROM tamairelending WHERE char_id=$1").bind(i64::from(char_id)).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn get_tamaire_rental(&self, char_id: u32) -> Result<Option<TamaireRentalRow>> {
        read_tamaire_rental(&mut *self.conn().await?, char_id).await
    }

    /// Creates a rental row.
    pub async fn create_tamaire_rental(&self, t: &TamaireRentalRow) -> Result<()> {
        let (cols, vals) = TamaireRentalRow::insert_lists(0, 1);
        let sql = format!("INSERT INTO tamairerental({cols}) VALUES ({vals})");
        t.bind_into(0, sqlx::query(sqlx::AssertSqlSafe(sql))).execute(&self.pool).await?;
        Ok(())
    }

    /// Updates a rental: rentdue, currentlender, lastlender.
    pub async fn save_tamaire_rental(&self, t: &TamaireRentalRow) -> Result<()> {
        let sql = format!("UPDATE tamairerental SET {} WHERE char_id=$1", TamaireRentalRow::set_list(1));
        t.bind_into(0, sqlx::query(sqlx::AssertSqlSafe(sql))).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn delete_tamaire_rental(&self, char_id: u32) -> Result<()> {
        sqlx::query("DELETE FROM tamairerental WHERE char_id=$1").bind(i64::from(char_id)).execute(&self.pool).await?;
        Ok(())
    }
}

/// Locks the char row for the rest of the transaction and returns its account id; a missing char
/// is an error.
pub(super) async fn lock_char(c: &mut PgConnection, char_id: u32) -> Result<u32> {
    let id: Option<i64> = sqlx::query_scalar("SELECT account_id FROM \"char\" WHERE char_id=$1 FOR UPDATE")
        .bind(i64::from(char_id))
        .fetch_optional(&mut *c)
        .await?;
    let id = id.ok_or_else(|| DbError::BadRow(format!("char {char_id} does not exist")))?;
    conv(id, "account_id")
}
