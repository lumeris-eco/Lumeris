//! Map-server housekeeping queries: online flags, log pruning, char checks and the item delivery queue.

use super::*;

/// One `apiitem` row claimed for delivery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiItemRow {
    pub apiitem_id: u32,
    pub item_id: u32,
    pub qty: u16,
    pub request_time: NaiveDateTime,
}

/// `apiitem.status` values.
pub const API_PENDING: i8 = 0;
pub const API_DONE: i8 = 1;
pub const API_UNKNOWN_ITEM: i8 = 2;

impl Db {
    /// `UPDATE char SET online=0` at startup.
    pub async fn set_all_chars_offline(&self) -> Result<()> {
        sqlx::query("UPDATE \"char\" SET online=0 WHERE online<>0").execute(&self.pool).await?;
        Ok(())
    }

    /// Sets the `online` flag of one char (on login and logout).
    pub async fn set_char_online(&self, char_id: u32, online: bool) -> Result<()> {
        sqlx::query("UPDATE \"char\" SET online=$2 WHERE char_id=$1").bind(i64::from(char_id)).bind(i16::from(online)).execute(&self.pool).await?;
        Ok(())
    }

    /// Deletes log rows older than `t`. Returns the rows removed.
    pub async fn delete_logs_before(&self, t: NaiveDateTime) -> Result<u64> {
        Ok(sqlx::query("DELETE FROM log WHERE eventtime<$1").bind(t).execute(&self.pool).await?.rows_affected())
    }

    /// Whether the char row exists.
    pub async fn char_exists(&self, char_id: u32) -> Result<bool> {
        Ok(sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM \"char\" WHERE char_id=$1)").bind(i64::from(char_id)).fetch_one(&self.pool).await?)
    }

    /// Claims every pending row of the char in one transaction, newest request first. Rows whose
    /// item `known` rejects end as status 2; the rest are returned as status 1 for the caller to grant.
    /// Rows are marked before the grant, so a fast relog can never claim and grant them twice.
    pub async fn claim_api_items(&self, char_id: u32, known: impl Fn(u32) -> bool) -> Result<Vec<ApiItemRow>> {
        let mut tx = self.pool.begin().await?;
        let rows = sqlx::query(
            "WITH c AS (UPDATE apiitem SET status=$2,process_time=$3 WHERE char_id=$1 AND status=0 \
             RETURNING apiitem_id,item_id,qty,request_time) SELECT * FROM c ORDER BY request_time DESC,apiitem_id",
        )
        .bind(i64::from(char_id))
        .bind(i16::from(API_DONE))
        .bind(now_local())
        .fetch_all(&mut *tx)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        let mut unknown = Vec::new();
        for r in &rows {
            let row = ApiItemRow { apiitem_id: int(r, "apiitem_id")?, item_id: int(r, "item_id")?, qty: int(r, "qty")?, request_time: r.try_get("request_time")? };
            if known(row.item_id) {
                out.push(row);
            } else {
                tracing::error!("check_api_item: no such ItemID {}, skipping apiitem {}", row.item_id, row.apiitem_id);
                unknown.push(i64::from(row.apiitem_id));
            }
        }
        if !unknown.is_empty() {
            sqlx::query("UPDATE apiitem SET status=$2 WHERE apiitem_id=ANY($1)").bind(unknown).bind(i16::from(API_UNKNOWN_ITEM)).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(out)
    }

    /// Puts claimed rows back in the queue when the session left before the grant.
    pub async fn revert_api_items(&self, ids: &[u32]) -> Result<()> {
        let ids: Vec<i64> = ids.iter().map(|&i| i64::from(i)).collect();
        sqlx::query("UPDATE apiitem SET status=0,process_time=NULL WHERE apiitem_id=ANY($1) AND status=$2")
            .bind(ids)
            .bind(i16::from(API_DONE))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Queues an item for offline delivery (status 0, no process time) or writes the audit row of a
    /// direct grant (status 1, processed now). Returns the new id.
    pub async fn insert_api_item(&self, char_id: u32, item_id: u32, qty: u16, status: i8) -> Result<u32> {
        let now = now_local();
        let r = sqlx::query("INSERT INTO apiitem(char_id,item_id,qty,request_time,process_time,status) VALUES ($1,$2,$3,$4,$5,$6) RETURNING apiitem_id")
            .bind(i64::from(char_id))
            .bind(i64::from(item_id))
            .bind(i32::from(qty))
            .bind(now)
            .bind((status != API_PENDING).then_some(now))
            .bind(i16::from(status))
            .fetch_one(&self.pool)
            .await?;
        int(&r, "apiitem_id")
    }

    /// Stores new item tickets for `item_id` x `qty`. Returns the codes stored: a code already taken is skipped,
    /// so the result may be shorter than `codes`.
    pub async fn create_item_tickets(&self, codes: &[String], item_id: u32, qty: u16) -> Result<Vec<String>> {
        let now = now_local();
        let mut out = Vec::with_capacity(codes.len());
        for c in codes {
            let done = sqlx::query(
                "INSERT INTO itemticket(code,item_id,qty,created) VALUES ($1,$2,$3,$4) ON CONFLICT (code) DO NOTHING",
            )
            .bind(c)
            .bind(i64::from(item_id))
            .bind(i32::from(qty))
            .bind(now)
            .execute(&self.pool)
            .await?;
            if done.rows_affected() == 1 {
                out.push(c.clone());
            }
        }
        Ok(out)
    }

    /// Marks ticket `code` used by `char_id` and returns its item and count; `None` when the code is unknown or
    /// already used. One statement, so two exchanges of the same code cannot both succeed.
    pub async fn claim_item_ticket(&self, code: &str, char_id: u32) -> Result<Option<(u32, u16)>> {
        let r = sqlx::query(
            "UPDATE itemticket SET used_by=$2,used_at=$3 WHERE code=$1 AND used_by IS NULL RETURNING item_id,qty",
        )
        .bind(code)
        .bind(i64::from(char_id))
        .bind(now_local())
        .fetch_optional(&self.pool)
        .await?;
        r.map(|r| Ok((int(&r, "item_id")?, int(&r, "qty")?))).transpose()
    }

    /// Makes a ticket claimed by `char_id` usable again (the item could not be handed over).
    pub async fn unclaim_item_ticket(&self, code: &str, char_id: u32) -> Result<()> {
        sqlx::query("UPDATE itemticket SET used_by=NULL,used_at=NULL WHERE code=$1 AND used_by=$2")
            .bind(code)
            .bind(i64::from(char_id))
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
