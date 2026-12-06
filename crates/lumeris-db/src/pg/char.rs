//! Map-server character load and save.

use super::side::*;
use super::*;
use crate::persist::{AccountWrite, CharRecord, CharRow, CharSave, SaveIds};

/// Basic job of a row's job byte; selects the `skill` row.
pub fn job_basic(job: u8) -> u32 {
    u32::from(crate::actor::job::job_basic(crate::global::PcJob(u16::from(job))).0)
}

impl Db {
    /// Reads the full character record in one REPEATABLE READ transaction. Any SQL error, bad row or
    /// bad var/skill blob fails the whole load, so a partial pc never goes online and its next save never
    /// overwrites the good rows. None if the char does not exist.
    pub async fn load_char(&self, char_id: u32) -> Result<Option<CharRecord>> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY").execute(&mut *tx).await?;
        let sql = format!("SELECT {} FROM \"char\" WHERE char_id=$1", CharRow::select_list());
        let Some(r) = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(i64::from(char_id)).fetch_optional(&mut *tx).await? else {
            return Ok(None);
        };
        let row = CharRow::from_pg(&r)?;
        let acc = row.account_id;
        let c = &mut *tx;
        let inventory: Option<Option<Vec<u8>>> =
            sqlx::query_scalar("SELECT data FROM inventory WHERE char_id=$1").bind(i64::from(char_id)).fetch_optional(&mut *c).await?;
        let warehouse: Option<Option<Vec<u8>>> =
            sqlx::query_scalar("SELECT data FROM warehouse WHERE account_id=$1").bind(i64::from(acc)).fetch_optional(&mut *c).await?;
        let (dualjob, dualjob_skills) = read_dualjob(c, char_id, row.dualjobid).await?;
        let rec = CharRecord {
            skills: read_skills(c, char_id, job_basic(row.job)).await?,
            cvar: read_var(c, "cvar", char_id).await?,
            avar: read_var(c, "avar", acc).await?,
            papers: read_papers(c, char_id).await?,
            inventory: inventory.flatten(),
            warehouse: warehouse.flatten(),
            vshop: read_vshop(c, acc).await?,
            stamps: read_stamps(c, char_id).await?,
            tamaire_lending: read_tamaire_lending(c, char_id).await?,
            tamaire_rental: read_tamaire_rental(c, char_id).await?,
            mob_guide: read_mob_guide(c, char_id).await?,
            navi: read_navi(c, char_id).await?,
            fgardens: super::garden::read_fgardens(c, acc).await?,
            dualjob,
            dualjob_skills,
            row,
        };
        tx.commit().await?;
        Ok(Some(rec))
    }

    /// Saves the character and, when given, its account in one transaction, in this order: char row, vars,
    /// papers, gardens, navi, items, skills, dual job, stamps, account. A failing step rolls back everything.
    /// The char row must exist and belong to `row.account_id`.
    pub async fn save_char(&self, s: &CharSave, account: Option<&AccountWrite>) -> Result<SaveIds> {
        let r = &s.row;
        let mut tx = self.pool.begin().await?;
        let c = &mut *tx;
        let sql = format!("UPDATE \"char\" SET {} WHERE char_id=$1 AND account_id=$2", CharRow::set_list(2));
        let n = r.bind_into(0, sqlx::query(sqlx::AssertSqlSafe(sql))).execute(&mut *c).await?;
        if n.rows_affected() == 0 {
            return Err(DbError::BadRow(format!("char {} of account {} does not exist", r.char_id, r.account_id)));
        }
        write_cvar(c, r.char_id, &s.cvar).await?;
        if let Some(a) = &s.avar {
            write_avar(c, r.account_id, a).await?;
        }
        write_papers(c, r.char_id, &s.papers).await?;
        let fgardens = super::garden::write_fgardens(c, r.account_id, &s.fgardens).await?;
        write_navi(c, r.char_id, &s.navi).await?;
        if let Some((inv, ware)) = &s.items {
            // always an upsert, whatever the item count: a missing row is created
            sqlx::query("INSERT INTO inventory(char_id,data) VALUES ($1,$2) ON CONFLICT (char_id) DO UPDATE SET data=EXCLUDED.data")
                .bind(i64::from(r.char_id))
                .bind(inv)
                .execute(&mut *c)
                .await?;
            if let Some(w) = ware {
                sqlx::query("INSERT INTO warehouse(account_id,data) VALUES ($1,$2) ON CONFLICT (account_id) DO UPDATE SET data=EXCLUDED.data")
                    .bind(i64::from(r.account_id))
                    .bind(w)
                    .execute(&mut *c)
                    .await?;
            }
        }
        if let Some(sk) = &s.skills {
            write_skills(c, r.char_id, sk).await?;
        }
        if let Some(d) = &s.dualjob {
            write_dualjob(c, r.char_id, &d.rows, d.series, Some(&d.skills)).await?;
        }
        write_stamps(c, r.char_id, &s.stamps).await?;
        if let Some(a) = account {
            super::login::write_account_map(c, a).await?;
        }
        tx.commit().await?;
        Ok(SaveIds { fgardens })
    }

    /// Name of a char; None if it does not exist.
    pub async fn get_char_name(&self, char_id: u32) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT name FROM \"char\" WHERE char_id=$1").bind(i64::from(char_id)).fetch_optional(&self.pool).await?)
    }

    /// Writes the char's WRP.
    pub async fn save_wrp(&self, char_id: u32, wrp: i32) -> Result<()> {
        sqlx::query("UPDATE \"char\" SET wrp=$2 WHERE char_id=$1").bind(i64::from(char_id)).bind(wrp).execute(&self.pool).await?;
        Ok(())
    }

    /// (vshop_points, used_vshop_points) of an account. A missing account is an error.
    pub async fn get_vshop(&self, account_id: u32) -> Result<(u32, u32)> {
        read_vshop(&mut *self.pool.acquire().await?, account_id).await
    }

    /// Applies the change as one atomic delta, not a read-modify-write: an out-of-process
    /// top-up and the map server can both write. A result below 0 or above u32 fails the domain
    /// CHECK and changes nothing. Returns the new values.
    pub async fn add_vshop(&self, account_id: u32, d_points: i64, d_used: i64) -> Result<(u32, u32)> {
        let r: Option<(i64, i64)> = sqlx::query_as(
            "UPDATE login SET vshop_points=vshop_points+$2,used_vshop_points=used_vshop_points+$3 \
             WHERE account_id=$1 RETURNING vshop_points,used_vshop_points",
        )
        .bind(i64::from(account_id))
        .bind(d_points)
        .bind(d_used)
        .fetch_optional(&self.pool)
        .await?;
        let (p, u) = r.ok_or_else(|| DbError::BadRow(format!("account {account_id} does not exist")))?;
        Ok((conv(p, "vshop_points")?, conv(u, "used_vshop_points")?))
    }
}

async fn read_vshop(c: &mut sqlx::PgConnection, account_id: u32) -> Result<(u32, u32)> {
    let r: Option<(i64, i64)> = sqlx::query_as("SELECT vshop_points,used_vshop_points FROM login WHERE account_id=$1")
        .bind(i64::from(account_id))
        .fetch_optional(&mut *c)
        .await?;
    let (p, u) = r.ok_or_else(|| DbError::BadRow(format!("account {account_id} does not exist")))?;
    Ok((conv(p, "vshop_points")?, conv(u, "used_vshop_points")?))
}
