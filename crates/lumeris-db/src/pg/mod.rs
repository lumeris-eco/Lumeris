//! PostgreSQL persistence (sqlx). All SQL is parameterised; create/delete char run in one transaction.
//!
//! PostgreSQL has no unsigned integers: the schema stores u8/u16/u32 in smallint/integer/bigint domains
//! with range CHECK constraints (migrations/0001_init.sql). Values are bound as the matching signed type and
//! read back through [`opt_int`] and its NOT NULL counterpart, which reject anything outside the Rust type
//! instead of truncating.
//! Usernames and char names compare case-insensitively through the schema's `ci()` function.

use chrono::{Local, NaiveDate, NaiveDateTime, SubsecRound, Utc};
use md5::{Digest, Md5};
use sha1::Sha1;
use sqlx::migrate::Migrator;
use sqlx::postgres::{PgArguments, PgConnectOptions, PgPool, PgRow, Postgres};
use sqlx::{Column, Row, TypeInfo};

use crate::model::{Account, CharSummary, FriendInfo, Gift, NewChar, RingEmblem, TamaireLending, WrpEntry};

pub mod char;
pub mod garden;
mod login;
pub mod map;
pub mod partner;
pub mod server_var;
pub mod side;
pub mod social;

pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Sql(#[from] sqlx::Error),
    #[error(transparent)]
    Migrate(#[from] sqlx::migrate::MigrateError),
    /// A gift holds at most 10 items; an 11th is rejected and nothing is inserted.
    #[error("gift has {0} items, max 10")]
    TooManyGiftItems(usize),
    /// A row that cannot be read (the caller then sends nothing for it), or a value that does
    /// not fit its Rust type.
    #[error("bad row: {0}")]
    BadRow(String),
    /// A var/skill blob that does not decode; the load is refused.
    #[error("bad blob in {table} {key}: {err}")]
    BadBlob { table: &'static str, key: String, err: crate::persist::BadBlob },
}

pub type Result<T> = std::result::Result<T, DbError>;

/// md5 hex of the password as ASCII bytes, the encoding stored account hashes use: every non-ASCII
/// char becomes one `?`, and a char outside the BMP (a surrogate pair in UTF-16) is also a single `?`.
pub fn md5_hex(plain: &str) -> String {
    let bytes: Vec<u8> = plain.chars().map(|c| if c.is_ascii() { c as u8 } else { b'?' }).collect();
    hex::encode(Md5::digest(&bytes))
}

/// Expected client hash: `sha1_hex(dec(front) + lower(stored) + dec(back))`.
/// `stored` is md5 hex, so ASCII encoding is the identity.
pub fn password_challenge(stored: &str, front: u32, back: u32) -> String {
    let s = format!("{front}{}{back}", stored.to_lowercase());
    hex::encode(Sha1::digest(s.as_bytes()))
}

/// Whether a login row's job byte is a rebirth job.
pub fn is_rebirth(job: u8) -> bool {
    crate::actor::job::is_rebirth(crate::global::PcJob(u16::from(job)))
}

/// Cut to the varchar width so PostgreSQL does not reject the UPDATE
/// (over-long values such as `playernames` are truncated, not refused).
fn clip(s: &Option<String>, width: usize) -> Option<String> {
    s.as_ref().map(|s| s.chars().take(width).collect())
}

fn now_local() -> NaiveDateTime {
    Local::now().naive_local().trunc_subsecs(0)
}

fn conv<T: TryFrom<i64>>(v: i64, col: &str) -> Result<T> {
    T::try_from(v).map_err(|_| DbError::BadRow(format!("{col}={v} out of range")))
}

/// A nullable smallint/integer/bigint column as `T`, range-checked.
fn opt_int<T: TryFrom<i64>>(r: &PgRow, col: &str) -> Result<Option<T>> {
    // Domains are reported with their base type, so this sees INT2/INT4/INT8.
    let v: Option<i64> = match r.try_column(col)?.type_info().name() {
        "INT2" => r.try_get::<Option<i16>, _>(col)?.map(i64::from),
        "INT4" => r.try_get::<Option<i32>, _>(col)?.map(i64::from),
        _ => r.try_get(col)?,
    };
    v.map(|v| conv(v, col)).transpose()
}

/// A NOT NULL smallint/integer/bigint column as `T`, range-checked.
fn int<T: TryFrom<i64>>(r: &PgRow, col: &str) -> Result<T> {
    opt_int(r, col)?.ok_or_else(|| DbError::BadRow(format!("{col} is NULL")))
}

pub(crate) type PgQuery<'q> = sqlx::query::Query<'q, Postgres, PgArguments>;

/// A Rust field stored in one column: how it is bound, read and cast. u8/u16/u32 go through the
/// signed type of their domain; u64 (`numeric(20,0)`) through text, since sqlx has no numeric
/// support without an extra dependency; bool as 0/1.
pub(crate) trait Col: Sized {
    /// SQL cast after the `$n` placeholder
    const CAST: &'static str = "";
    /// SQL cast after the column in a SELECT list
    const SEL: &'static str = "";
    fn bind<'q>(&self, q: PgQuery<'q>) -> PgQuery<'q>;
    fn get(r: &PgRow, col: &str) -> Result<Self>;
}

macro_rules! col_uint {
    ($($t:ty => $b:ty),*) => {$(
        impl Col for $t {
            fn bind<'q>(&self, q: PgQuery<'q>) -> PgQuery<'q> { q.bind(<$b>::from(*self)) }
            fn get(r: &PgRow, col: &str) -> Result<Self> { int(r, col) }
        }
    )*};
}
col_uint!(u8 => i16, u16 => i32, u32 => i64);

macro_rules! col_plain {
    ($($t:ty),*) => {$(
        impl Col for $t {
            fn bind<'q>(&self, q: PgQuery<'q>) -> PgQuery<'q> { q.bind(self.clone()) }
            fn get(r: &PgRow, col: &str) -> Result<Self> { Ok(r.try_get(col)?) }
        }
    )*};
}
col_plain!(i16, i32, i64, String, NaiveDateTime, Option<NaiveDateTime>);

impl Col for u64 {
    const CAST: &'static str = "::numeric";
    const SEL: &'static str = "::text";
    fn bind<'q>(&self, q: PgQuery<'q>) -> PgQuery<'q> {
        q.bind(self.to_string())
    }
    fn get(r: &PgRow, col: &str) -> Result<Self> {
        let s: String = r.try_get(col)?;
        s.parse().map_err(|_| DbError::BadRow(format!("{col}={s} out of range")))
    }
}

impl Col for bool {
    fn bind<'q>(&self, q: PgQuery<'q>) -> PgQuery<'q> {
        q.bind(i16::from(*self))
    }
    fn get(r: &PgRow, col: &str) -> Result<Self> {
        Ok(int::<u8>(r, col)? != 0)
    }
}

/// Column lists, binds and reader for a row struct whose field names are its columns (invoked
/// through the `persist::rows::*_cols!` macros). `skip` leaves out the leading key fields.
macro_rules! pg_row {
    ($(#[$m:meta])* $ty:ident { $($f:ident: $t:ty),* $(,)? }) => {
        impl crate::persist::$ty {
            const FIELDS: &[(&str, &str)] = &[$((stringify!($f), <$t as Col>::CAST)),*];

            /// `a,b::text AS b,…`
            pub(crate) fn select_list() -> String {
                [$(format!("{0}{1} AS {0}", stringify!($f), <$t as Col>::SEL)),*].join(",")
            }

            /// (`a,b`, `$n,$n+1::numeric`) for the fields after `skip`, numbered from `first`
            #[allow(dead_code)]
            pub(crate) fn insert_lists(skip: usize, first: usize) -> (String, String) {
                let f = &Self::FIELDS[skip..];
                let vals: Vec<_> = f.iter().enumerate().map(|(i, c)| format!("${}{}", i + first, c.1)).collect();
                (f.iter().map(|c| c.0).collect::<Vec<_>>().join(","), vals.join(","))
            }

            /// `c=$n::cast,…` for the fields after `skip`, numbered as if every field were bound
            #[allow(dead_code)]
            pub(crate) fn set_list(skip: usize) -> String {
                let v: Vec<_> = Self::FIELDS.iter().enumerate().skip(skip).map(|(i, c)| format!("{}=${}{}", c.0, i + 1, c.1)).collect();
                v.join(",")
            }

            pub(crate) fn bind_into<'q>(&self, skip: usize, mut q: PgQuery<'q>) -> PgQuery<'q> {
                let mut i = 0;
                $(
                    if i >= skip {
                        q = Col::bind(&self.$f, q);
                    }
                    i += 1;
                )*
                let _ = i;
                q
            }

            pub(crate) fn from_pg(r: &PgRow) -> Result<Self> {
                Ok(Self { $($f: Col::get(r, stringify!($f))?),* })
            }
        }
    };
}

crate::persist::rows::char_cols!(pg_row);
crate::persist::rows::partner_cols!(pg_row);
crate::persist::rows::ff_cols!(pg_row);
crate::persist::rows::crop_cols!(pg_row);
crate::persist::rows::furniture_cols!(pg_row);
crate::persist::rows::rental_cols!(pg_row);

#[derive(Clone)]
pub struct Db {
    pool: PgPool,
}

impl Db {
    pub async fn connect(url: &str) -> Result<Self> {
        Ok(Self { pool: PgPool::connect(url).await? })
    }

    pub async fn connect_with(opts: PgConnectOptions) -> Result<Self> {
        Ok(Self { pool: PgPool::connect_with(opts).await? })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn migrate(&self) -> Result<()> {
        Ok(MIGRATOR.run(&self.pool).await?)
    }
}

/// Drops database `name`, ending its connections. A role without the right to signal server processes cannot end an autovacuum
/// worker (42501), so that refusal is retried until the worker leaves (at most ~10 s). For test databases.
pub async fn drop_database(admin: &PgPool, name: &str) -> std::result::Result<(), sqlx::Error> {
    let sql = format!("DROP DATABASE \"{name}\" WITH (FORCE)");
    let mut tries = 0;
    loop {
        match sqlx::query(sqlx::AssertSqlSafe(sql.clone())).execute(admin).await {
            Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501") && tries < 100 => {
                tries += 1;
                sqlx::query("SELECT pg_sleep(0.1)").execute(admin).await?;
            }
            r => return r.map(|_| ()),
        }
    }
}
