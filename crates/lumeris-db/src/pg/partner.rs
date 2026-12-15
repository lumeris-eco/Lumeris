//! Partner persistence. Names are bound, never formatted into SQL.

use sqlx::PgConnection;

use super::*;
use crate::persist::{PartnerEquipRow, PartnerRecord, PartnerRow};

async fn write_children(c: &mut PgConnection, p: &PartnerRecord) -> Result<()> {
    let apid = i64::from(p.row.apid);
    for t in ["partnerequip", "partnercube", "partnerai"] {
        sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {t} WHERE apid=$1"))).bind(apid).execute(&mut *c).await?;
    }
    // identity keys grow in insert order, which is the list order on read
    for e in &p.equips {
        sqlx::query("INSERT INTO partnerequip(apid,type,item_id,count,item) VALUES ($1,$2,$3,$4,$5)")
            .bind(apid)
            .bind(i16::from(e.kind))
            .bind(i64::from(e.item_id))
            .bind(i32::from(e.count))
            .bind(e.item.as_deref())
            .execute(&mut *c)
            .await?;
    }
    for (kind, id) in &p.cubes {
        sqlx::query("INSERT INTO partnercube(apid,type,unique_id) VALUES ($1,$2,$3)")
            .bind(apid)
            .bind(i16::from(*kind))
            .bind(i32::from(*id))
            .execute(&mut *c)
            .await?;
    }
    for (kind, index, value) in &p.ai {
        sqlx::query("INSERT INTO partnerai(apid,type,index,value) VALUES ($1,$2,$3,$4)")
            .bind(apid)
            .bind(i16::from(*kind))
            .bind(i16::from(*index))
            .bind(i32::from(*value))
            .execute(&mut *c)
            .await?;
    }
    Ok(())
}

impl Db {
    /// Inserts every field but `apid` and returns the new apid.
    pub async fn create_partner(&self, p: &PartnerRow) -> Result<u32> {
        let (cols, vals) = PartnerRow::insert_lists(1, 1);
        let sql = format!("INSERT INTO partner({cols}) VALUES ({vals}) RETURNING apid");
        let r = p.bind_into(1, sqlx::query(sqlx::AssertSqlSafe(sql))).fetch_one(&self.pool).await?;
        int(&r, "apid")
    }

    /// Partner row and children; None without a partner row. Slot counts below 5 read as 5.
    pub async fn get_partner(&self, apid: u32) -> Result<Option<PartnerRecord>> {
        let mut tx = self.pool.begin().await?;
        let sql = format!("SELECT {} FROM partner WHERE apid=$1", PartnerRow::select_list());
        let Some(r) = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(i64::from(apid)).fetch_optional(&mut *tx).await? else {
            return Ok(None);
        };
        let mut row = PartnerRow::from_pg(&r)?;
        row.ai_slot_count = row.ai_slot_count.max(5);
        row.ai_slot_count_2 = row.ai_slot_count_2.max(5);
        let id = i64::from(apid);
        let rows = sqlx::query("SELECT type,item_id,count,item FROM partnerequip WHERE apid=$1 ORDER BY partnerequip_id").bind(id).fetch_all(&mut *tx).await?;
        let equips = rows
            .iter()
            .map(|r| {
                let (kind, item_id, count) = (int(r, "type")?, int(r, "item_id")?, int(r, "count")?);
                Ok(PartnerEquipRow { kind, item_id, count, item: r.try_get("item")? })
            })
            .collect::<Result<_>>()?;
        let rows = sqlx::query("SELECT type,unique_id FROM partnercube WHERE apid=$1 ORDER BY partnercube_id").bind(id).fetch_all(&mut *tx).await?;
        let cubes = rows.iter().map(|r| Ok((int(r, "type")?, int(r, "unique_id")?))).collect::<Result<_>>()?;
        let rows = sqlx::query("SELECT type,index,value FROM partnerai WHERE apid=$1 ORDER BY parthnerai_id").bind(id).fetch_all(&mut *tx).await?;
        let ai = rows.iter().map(|r| Ok((int(r, "type")?, int(r, "index")?, int(r, "value")?))).collect::<Result<_>>()?;
        tx.commit().await?;
        Ok(Some(PartnerRecord { row, equips, cubes, ai }))
    }

    /// Saves the partner row and its equipment, cube and AI tables in one transaction.
    pub async fn save_partner(&self, p: &PartnerRecord) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        update_row(&mut tx, &p.row).await?;
        write_children(&mut tx, p).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Saves the partner row alone (not the child tables).
    pub async fn save_partner_row(&self, p: &PartnerRow) -> Result<()> {
        update_row(&mut *self.pool.acquire().await?, p).await
    }

    /// Partner memory: (summary, recent); NULL reads as "". apid 0 → None.
    pub async fn partner_memory_load(&self, apid: u32) -> Result<Option<(String, String)>> {
        if apid == 0 {
            return Ok(None);
        }
        let r: Option<(Option<String>, Option<String>)> = sqlx::query_as("SELECT summary,recent FROM partner_memory WHERE apid=$1")
            .bind(i64::from(apid))
            .fetch_optional(&self.pool)
            .await?;
        Ok(r.map(|(s, r)| (s.unwrap_or_default(), r.unwrap_or_default())))
    }

    /// Upserts partner memory (updated = now). apid 0 is a no-op.
    pub async fn partner_memory_save(&self, apid: u32, summary: &str, recent: &str) -> Result<()> {
        if apid == 0 {
            return Ok(());
        }
        sqlx::query(
            "INSERT INTO partner_memory(apid,summary,recent,updated) VALUES ($1,$2,$3,$4) \
             ON CONFLICT (apid) DO UPDATE SET summary=EXCLUDED.summary,recent=EXCLUDED.recent,updated=EXCLUDED.updated",
        )
        .bind(i64::from(apid))
        .bind(summary)
        .bind(recent)
        .bind(now_local())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn partner_memory_delete(&self, apid: u32) -> Result<()> {
        sqlx::query("DELETE FROM partner_memory WHERE apid=$1").bind(i64::from(apid)).execute(&self.pool).await?;
        Ok(())
    }
}

async fn update_row(c: &mut PgConnection, p: &PartnerRow) -> Result<()> {
    let sql = format!("UPDATE partner SET {} WHERE apid=$1", PartnerRow::set_list(1));
    p.bind_into(0, sqlx::query(sqlx::AssertSqlSafe(sql))).execute(&mut *c).await?;
    Ok(())
}
