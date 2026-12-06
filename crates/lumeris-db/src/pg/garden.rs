//! Flying garden (account) and flying castle (ring) persistence.

use sqlx::PgConnection;
use tracing::warn;

use super::*;
use crate::persist::{CropPlotRow, FGardenRow, FfCrops, FfRow, FfSave, FurnitureRow};

/// `ff_furniture` key of the server-wide castle.
pub const SERVER_FF_ID: u32 = 99999;

/// `table` is `ff_furniture` (owner column `ff_id`) or `fgarden_furniture` (`fgarden_id`).
async fn read_furniture(c: &mut PgConnection, table: &str, owner: &str, id: u32) -> Result<Vec<FurnitureRow>> {
    let sql = format!("SELECT {} FROM {table} WHERE {owner}=$1 ORDER BY seq", FurnitureRow::select_list());
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(i64::from(id)).fetch_all(&mut *c).await?;
    rows.iter().map(FurnitureRow::from_pg).collect()
}

/// Delete + reinsert in list order.
async fn write_furniture(c: &mut PgConnection, table: &str, owner: &str, id: u32, f: &[FurnitureRow]) -> Result<()> {
    sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {table} WHERE {owner}=$1"))).bind(i64::from(id)).execute(&mut *c).await?;
    let (cols, vals) = FurnitureRow::insert_lists(0, 3);
    let sql = format!("INSERT INTO {table}({owner},seq,{cols}) VALUES ($1,$2,{vals})");
    for (seq, row) in f.iter().enumerate() {
        let seq = i32::try_from(seq).map_err(|_| DbError::BadRow("too much furniture".into()))?;
        // name is varchar(50) and shipped furniture names reach 54 chars: cut to 50 chars
        let row = FurnitureRow { name: row.name.chars().take(50).collect(), ..row.clone() };
        let q = sqlx::query(sqlx::AssertSqlSafe(sql.clone())).bind(i64::from(id)).bind(seq);
        row.bind_into(0, q).execute(&mut *c).await?;
    }
    Ok(())
}

// ---- flying garden ---------------------------------------------------------------------------

/// Every garden of the account with its furniture, ordered by garden_no. Furniture of a place other
/// than GARDEN/ROOM is skipped, so one stray row never aborts the rest of the load.
pub(super) async fn read_fgardens(c: &mut PgConnection, account_id: u32) -> Result<Vec<FGardenRow>> {
    let rows = sqlx::query(
        "SELECT fgarden_id,garden_no,part1,part2,part3,part4,part5,part6,part7,part8,fuel,storage_cap \
         FROM fgarden WHERE account_id=$1 ORDER BY garden_no",
    )
    .bind(i64::from(account_id))
    .fetch_all(&mut *c)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let mut parts = [0; 8];
        for (i, p) in parts.iter_mut().enumerate() {
            *p = int(r, &format!("part{}", i + 1))?;
        }
        let id = int(r, "fgarden_id")?;
        let mut furniture = read_furniture(c, "fgarden_furniture", "fgarden_id", id).await?;
        furniture.retain(|f| {
            let ok = f.place < 2;
            if !ok {
                warn!(fgarden_id = id, place = f.place, "fgarden furniture place out of range, ignored");
            }
            ok
        });
        out.push(FGardenRow { id, garden_no: int(r, "garden_no")?, parts, fuel: int(r, "fuel")?, storage_cap: int(r, "storage_cap")?, furniture });
    }
    Ok(out)
}

/// Upserts each garden by (account_id, garden_no), then its furniture. Returns (garden_no, id).
pub(super) async fn write_fgardens(c: &mut PgConnection, account_id: u32, gardens: &[FGardenRow]) -> Result<Vec<(u8, u32)>> {
    let mut ids = Vec::with_capacity(gardens.len());
    for g in gardens {
        let mut q = sqlx::query_scalar(
            "INSERT INTO fgarden(account_id,garden_no,fuel,storage_cap,part1,part2,part3,part4,part5,part6,part7,part8) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) ON CONFLICT (account_id,garden_no) DO UPDATE SET \
             fuel=EXCLUDED.fuel,storage_cap=EXCLUDED.storage_cap,part1=EXCLUDED.part1,part2=EXCLUDED.part2,\
             part3=EXCLUDED.part3,part4=EXCLUDED.part4,part5=EXCLUDED.part5,part6=EXCLUDED.part6,part7=EXCLUDED.part7,\
             part8=EXCLUDED.part8 RETURNING fgarden_id",
        )
        .bind(i64::from(account_id))
        .bind(i16::from(g.garden_no))
        .bind(i64::from(g.fuel))
        .bind(i32::from(g.storage_cap));
        for p in g.parts {
            q = q.bind(i64::from(p));
        }
        let id: i64 = q.fetch_one(&mut *c).await?;
        let id = conv(id, "fgarden_id")?;
        write_furniture(c, "fgarden_furniture", "fgarden_id", id, &g.furniture).await?;
        ids.push((g.garden_no, id));
    }
    Ok(ids)
}

// ---- flying castle ---------------------------------------------------------------------------

async fn read_crops(c: &mut PgConnection, ff_id: u32) -> Result<FfCrops> {
    let sql = format!("SELECT {} FROM crop_plot WHERE ff_id=$1 ORDER BY plot_id", CropPlotRow::select_list());
    let rows = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(i64::from(ff_id)).fetch_all(&mut *c).await?;
    // every column is read at its own width; a bad plot fails the load instead of dropping all three tables
    let plots = rows.iter().map(CropPlotRow::from_pg).collect::<Result<_>>()?;
    let rows = sqlx::query("SELECT item_id,count FROM harvest_box WHERE ff_id=$1 ORDER BY item_id").bind(i64::from(ff_id)).fetch_all(&mut *c).await?;
    let harvest = rows.iter().map(|r| Ok((int(r, "item_id")?, r.try_get("count")?))).collect::<Result<_>>()?;
    let rows = sqlx::query("SELECT kind,value FROM farm_book WHERE ff_id=$1 ORDER BY kind,value").bind(i64::from(ff_id)).fetch_all(&mut *c).await?;
    let book = rows.iter().map(|r| Ok((int(r, "kind")?, r.try_get("value")?))).collect::<Result<_>>()?;
    Ok(FfCrops { plots, harvest, book })
}

/// Rewrites plots, harvest box and farm book: harvested plots are not written; `plot_id`s are reassigned.
async fn write_crops(c: &mut PgConnection, ff_id: u32, crops: &FfCrops) -> Result<()> {
    let id = i64::from(ff_id);
    for t in ["crop_plot", "harvest_box", "farm_book"] {
        sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {t} WHERE ff_id=$1"))).bind(id).execute(&mut *c).await?;
    }
    let (cols, vals) = CropPlotRow::insert_lists(2, 2);
    let sql = format!("INSERT INTO crop_plot(ff_id,{cols}) VALUES ($1,{vals})");
    for p in crops.plots.iter().filter(|p| !p.harvested) {
        p.bind_into(2, sqlx::query(sqlx::AssertSqlSafe(sql.clone())).bind(id)).execute(&mut *c).await?;
    }
    for (item, count) in &crops.harvest {
        sqlx::query("INSERT INTO harvest_box(ff_id,item_id,count) VALUES ($1,$2,$3)").bind(id).bind(i64::from(*item)).bind(count).execute(&mut *c).await?;
    }
    for (kind, value) in &crops.book {
        sqlx::query("INSERT INTO farm_book(ff_id,kind,value) VALUES ($1,$2,$3)").bind(id).bind(i16::from(*kind)).bind(value).execute(&mut *c).await?;
    }
    Ok(())
}

impl Db {
    /// Every castle row.
    pub async fn ff_list(&self) -> Result<Vec<FfRow>> {
        let sql = format!("SELECT {} FROM ff ORDER BY ff_id", FfRow::select_list());
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql)).fetch_all(&self.pool).await?;
        rows.iter().map(FfRow::from_pg).collect()
    }

    /// Ring id of a castle: 0 if there is no such castle.
    pub async fn ff_ring_id(&self, ff_id: u32) -> Result<u32> {
        let v: Option<i64> = sqlx::query_scalar("SELECT ring_id FROM ff WHERE ff_id=$1").bind(i64::from(ff_id)).fetch_optional(&self.pool).await?;
        v.map_or(Ok(0), |v| conv(v, "ring_id"))
    }

    /// One castle row.
    pub async fn ff_get(&self, ff_id: u32) -> Result<Option<FfRow>> {
        let sql = format!("SELECT {} FROM ff WHERE ff_id=$1", FfRow::select_list());
        let r = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(i64::from(ff_id)).fetch_optional(&self.pool).await?;
        r.as_ref().map(FfRow::from_pg).transpose()
    }

    /// Inserts the castle and points the ring at it, in one transaction. Returns the new id, assigned
    /// by the database, so every castle gets its own id.
    pub async fn ff_create(&self, ff: &FfRow) -> Result<u32> {
        let mut tx = self.pool.begin().await?;
        let id: i64 = sqlx::query_scalar("INSERT INTO ff(ring_id,name,content,level) VALUES ($1,$2,$3,$4) RETURNING ff_id")
            .bind(i64::from(ff.ring_id))
            .bind(&ff.name)
            .bind(&ff.content)
            .bind(i64::from(ff.level))
            .fetch_one(&mut *tx)
            .await?;
        sqlx::query("UPDATE ring SET ff_id=$1 WHERE ring_id=$2").bind(id).bind(i64::from(ff.ring_id)).execute(&mut *tx).await?;
        tx.commit().await?;
        conv(id, "ff_id")
    }

    /// Saves the castle row, furniture and crops in one transaction. A castle without an id is not saved,
    /// so nothing is ever written under ff_id 0.
    pub async fn ff_save(&self, s: &FfSave) -> Result<()> {
        if s.ff.ff_id == 0 {
            return Ok(());
        }
        let mut tx = self.pool.begin().await?;
        let sql = format!("UPDATE ff SET {} WHERE ff_id=$1", FfRow::set_list(2));
        s.ff.bind_into(0, sqlx::query(sqlx::AssertSqlSafe(sql))).execute(&mut *tx).await?;
        write_furniture(&mut tx, "ff_furniture", "ff_id", s.ff.ff_id, &s.furniture).await?;
        write_crops(&mut tx, s.ff.ff_id, &s.crops).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Furniture and crops of one castle.
    pub async fn ff_furniture(&self, ff_id: u32) -> Result<(Vec<FurnitureRow>, FfCrops)> {
        let mut tx = self.pool.begin().await?;
        let f = read_furniture(&mut tx, "ff_furniture", "ff_id", ff_id).await?;
        let crops = read_crops(&mut tx, ff_id).await?;
        tx.commit().await?;
        Ok((f, crops))
    }

    /// Furniture of the server-wide castle. Rows with place ≥ 5 would be garden lists at `place - 4`;
    /// nothing writes such rows.
    pub async fn server_ff_load(&self) -> Result<Vec<FurnitureRow>> {
        read_furniture(&mut *self.pool.acquire().await?, "ff_furniture", "ff_id", SERVER_FF_ID).await
    }

    /// Replaces the server-wide castle's furniture (places GARDEN, ROOM and HOUSE).
    pub async fn server_ff_save(&self, f: &[FurnitureRow]) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        write_furniture(&mut tx, "ff_furniture", "ff_id", SERVER_FF_ID, f).await?;
        tx.commit().await?;
        Ok(())
    }
}
