//! Server-wide script variables: load at startup, save as a whole.

use tracing::warn;

use super::*;
use crate::persist::ServerVars;

/// `svar.type`: string 0, int 1, mask 2.
const STR: i16 = 0;
const INT: i16 = 1;
const MASK: i16 = 2;

impl Db {
    /// A row whose content does not parse is logged and skipped; startup goes on.
    pub async fn load_server_vars(&self) -> Result<ServerVars> {
        let mut v = ServerVars::default();
        let rows: Vec<(String, i16, String)> = sqlx::query_as("SELECT name,type,content FROM svar ORDER BY type,name").fetch_all(&self.pool).await?;
        for (name, kind, content) in rows {
            let parsed = content.parse::<i32>();
            match (kind, parsed) {
                (STR, _) => {
                    v.strs.insert(name, content);
                }
                (INT, Ok(n)) => {
                    v.ints.insert(name, n);
                }
                (MASK, Ok(n)) => {
                    v.masks.insert(name, n);
                }
                _ => warn!(name, kind, content, "bad svar row, skipped"),
            }
        }
        let rows: Vec<(String, String, i32)> = sqlx::query_as("SELECT name,key,content FROM slist ORDER BY name,key").fetch_all(&self.pool).await?;
        for (name, key, n) in rows {
            v.dicts.entry(name).or_default().insert(key, n);
        }
        Ok(v)
    }

    /// Replaces every server variable in one transaction. Values are bound, so quotes are safe, and a
    /// failing insert rolls back the delete: the stored variables are never lost.
    pub async fn save_server_vars(&self, v: &ServerVars) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM svar").execute(&mut *tx).await?;
        sqlx::query("DELETE FROM slist").execute(&mut *tx).await?;
        let rows = v
            .strs
            .iter()
            .map(|(k, s)| (k, STR, s.clone()))
            .chain(v.ints.iter().map(|(k, n)| (k, INT, n.to_string())))
            .chain(v.masks.iter().map(|(k, n)| (k, MASK, n.to_string())));
        for (name, kind, content) in rows {
            sqlx::query("INSERT INTO svar(name,type,content) VALUES ($1,$2,$3)").bind(name).bind(kind).bind(content).execute(&mut *tx).await?;
        }
        for (name, d) in &v.dicts {
            for (key, n) in d {
                sqlx::query("INSERT INTO slist(name,key,content) VALUES ($1,$2,$3)").bind(name).bind(key).bind(n).execute(&mut *tx).await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}
