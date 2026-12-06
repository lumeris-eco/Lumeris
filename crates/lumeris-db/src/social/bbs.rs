//! BBS post and mail models. Queries are in `pg/social.rs`.

use chrono::NaiveDateTime;

/// Gift, shared with the login server (`model.rs`).
pub use crate::model::Gift;

/// A `bbs` row.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Post {
    pub date: NaiveDateTime,
    pub name: String,
    pub title: String,
    pub content: String,
}

/// A mail; struct only: nothing writes `mails`, so the mail list is always empty.
#[derive(Debug, Default, Clone)]
pub struct Mail {
    pub mail_id: u32,
    pub date: NaiveDateTime,
    pub name: String,
    pub title: String,
    pub content: String,
}
