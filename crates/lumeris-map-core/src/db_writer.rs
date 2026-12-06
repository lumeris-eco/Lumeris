//! One `DbWriter` task, strict FIFO. Captures happen under the world lock; writes happen only here.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::future::BoxFuture;
use lumeris_db::ids::CharId;
use lumeris_db::persist::{AccountWrite, CharSave, ServerVars};
use lumeris_db::pg::Db;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;

/// A re-runnable write (retried up to `MAX_RETRIES` times).
pub type DbWrite = Box<dyn Fn(Db) -> BoxFuture<'static, lumeris_db::pg::Result<()>> + Send + Sync>;

/// One queued write; one variant per partial save kind, plus `Write` for the rest.
pub enum DbJob {
    SaveChar(Box<CharSave>, Option<Box<AccountWrite>>),
    SaveServerVars(Box<ServerVars>),
    /// Online flag of a character in the SQL log.
    SetOnline(CharId, bool),
    /// Web API item grant: audit / offline queue row.
    ApiItemInsert { char_id: CharId, item_id: u32, qty: u16, status: u8 },
    /// Any other partial save (partner, party, ring, wrp, stamp, papers, skills, garden, …), named for the log.
    Write { name: &'static str, run: DbWrite },
    /// Resolves when every earlier job finished.
    Barrier(oneshot::Sender<()>),
}

impl std::fmt::Debug for DbJob {
    /// The full job for the give-up log; account secrets are left out.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbJob::SaveChar(s, a) => write!(f, "SaveChar({:?}, account {:?})", s, a.as_ref().map(|a| a.account_id)),
            DbJob::SaveServerVars(v) => write!(f, "SaveServerVars({v:?})"),
            DbJob::SetOnline(c, on) => write!(f, "SetOnline({c:?}, {on})"),
            DbJob::ApiItemInsert { char_id, item_id, qty, status } => {
                write!(f, "ApiItemInsert({char_id:?}, item {item_id}, qty {qty}, status {status})")
            }
            DbJob::Write { name, .. } => write!(f, "Write({name})"),
            DbJob::Barrier(_) => write!(f, "Barrier"),
        }
    }
}

/// The latest body of each keyed write whose job has not started yet.
type Pending = Arc<Mutex<HashMap<(&'static str, u64), Arc<Mutex<Option<DbWrite>>>>>>;

/// `w.db`: unbounded, never blocks, callable under the world lock.
#[derive(Default, Clone)]
pub struct DbQueue {
    tx: Option<UnboundedSender<DbJob>>,
    /// Set after the shutdown drain: a job pushed then is lost and logged as an error (a test queue without a
    /// writer only logs at debug).
    closed: bool,
    pending: Pending,
}

impl DbQueue {
    pub fn new(tx: UnboundedSender<DbJob>) -> Self {
        Self { tx: Some(tx), closed: false, pending: Pending::default() }
    }

    /// The queue after shutdown dropped the writer's sender.
    pub fn closed() -> Self {
        Self { tx: None, closed: true, pending: Pending::default() }
    }

    /// A full-state write of entity `id`: while an earlier one for the same `(name, id)` still waits in the queue,
    /// its body is replaced instead of queueing another job. security: a flood of client packets (party name,
    /// partner AI, castle furniture, ring emblem, ...) cannot grow the queue and delay every save.
    pub fn push_latest(&self, name: &'static str, id: u64, run: DbWrite) {
        let mut pending = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(slot) = pending.get(&(name, id)) {
            *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(run);
            return;
        }
        let slot = Arc::new(Mutex::new(Some(run)));
        pending.insert((name, id), slot.clone());
        drop(pending);
        let (all, taken) = (self.pending.clone(), Mutex::new(None::<DbWrite>));
        self.push(DbJob::Write {
            name,
            run: Box::new(move |db| {
                let mut body = taken.lock().unwrap_or_else(|e| e.into_inner());
                if body.is_none() {
                    // the first try takes the body; a later push_latest queues a new job (retries reuse this one)
                    all.lock().unwrap_or_else(|e| e.into_inner()).remove(&(name, id));
                    *body = slot.lock().unwrap_or_else(|e| e.into_inner()).take();
                }
                match body.as_ref() {
                    Some(f) => f(db),
                    None => Box::pin(async { Ok(()) }),
                }
            }),
        });
    }

    /// A queue whose jobs the caller reads itself (tests).
    pub fn channel() -> (Self, UnboundedReceiver<DbJob>) {
        let (tx, rx) = unbounded_channel();
        (Self::new(tx), rx)
    }

    pub fn push(&self, job: DbJob) {
        match &self.tx {
            Some(tx) => {
                if let Err(e) = tx.send(job) {
                    tracing::error!("DB writer gone, job lost: {:?}", e.0);
                }
            }
            None if self.closed => tracing::error!("DB write after shutdown, job lost: {job:?}"),
            None => tracing::debug!("no DB writer, job dropped: {job:?}"),
        }
    }

    /// Waits until every job queued before this call was written (read-after-write). Returns at once when
    /// there is no writer.
    pub async fn barrier(&self) {
        let (tx, rx) = oneshot::channel();
        self.push(DbJob::Barrier(tx));
        let _ = rx.await;
    }
}

/// The writer task handle.
pub struct DbWriter {
    task: tokio::task::JoinHandle<()>,
}

/// A write is dropped after its 11th failure (the first try plus 10 retries).
pub const MAX_RETRIES: u32 = 10;
const BACKOFF_FIRST: Duration = Duration::from_millis(100);
const BACKOFF_MAX: Duration = Duration::from_secs(2);

/// Runs `attempt` until it succeeds, retrying up to `MAX_RETRIES` times with backoff 100 ms doubling to 2 s.
/// Returns the last error if every attempt failed.
pub async fn with_retries<F, Fut, E>(mut attempt: F) -> Result<(), E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), E>>,
    E: std::fmt::Display,
{
    let mut wait = BACKOFF_FIRST;
    let mut tries = 0;
    loop {
        match attempt().await {
            Ok(()) => return Ok(()),
            Err(e) if tries >= MAX_RETRIES => return Err(e),
            Err(e) => {
                tracing::warn!("DB write failed (try {}): {e}", tries + 1);
                tries += 1;
                tokio::time::sleep(wait).await;
                wait = (wait * 2).min(BACKOFF_MAX);
            }
        }
    }
}

async fn exec(db: &Db, job: &DbJob) -> lumeris_db::pg::Result<()> {
    match job {
        DbJob::SaveChar(s, a) => db.save_char(s, a.as_deref()).await.map(drop),
        DbJob::SaveServerVars(v) => db.save_server_vars(v).await,
        DbJob::SetOnline(c, on) => db.set_char_online(c.0, *on).await,
        DbJob::ApiItemInsert { char_id, item_id, qty, status } => {
            db.insert_api_item(char_id.0, *item_id, *qty, *status as i8).await.map(drop)
        }
        DbJob::Write { run, .. } => run(db.clone()).await,
        DbJob::Barrier(_) => Ok(()),
    }
}

impl DbWriter {
    /// Starts the writer on `db`.
    pub fn start(db: Db) -> (DbQueue, DbWriter) {
        let (q, mut rx) = DbQueue::channel();
        let task = tokio::spawn(async move {
            while let Some(job) = rx.recv().await {
                if let DbJob::Barrier(done) = job {
                    let _ = done.send(());
                    continue;
                }
                if let Err(e) = with_retries(|| exec(&db, &job)).await {
                    // a dropped write is logged as an error with the whole job
                    tracing::error!("DB write dropped after {} retries: {e}; job {job:?}", MAX_RETRIES);
                }
            }
        });
        (q, DbWriter { task })
    }

    /// Drains every queued job, then ends (last shutdown step). Every `DbQueue` clone must be
    /// dropped first (the world's included), else this waits for them.
    pub async fn shutdown(self) {
        let _ = self.task.await;
    }
}
