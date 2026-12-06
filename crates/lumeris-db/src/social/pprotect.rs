//! Party recruitment board entry, in memory only.

use super::MemberRef;
use crate::ids::CharId;

#[derive(Debug, Clone)]
pub struct PProtect {
    pub id: u32,
    /// dungeon/task id
    pub task_id: u32,
    pub name: String,
    pub leader: CharId,
    pub members: Vec<MemberRef>,
    /// overwritten from the client packet and echoed back
    pub max_member: u8,
    pub message: String,
    pub password: Option<String>,
    /// 0 = recruiting, 1 = in game (sent to the client)
    pub is_run: u8,
}

impl Default for PProtect {
    fn default() -> Self {
        Self {
            id: 0,
            task_id: 0,
            name: String::new(),
            leader: CharId(0),
            members: Vec::new(),
            max_member: 4,
            message: String::new(),
            password: None,
            is_run: 0,
        }
    }
}

impl PProtect {
    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    /// Whether a non-empty password is set.
    pub fn is_password(&self) -> bool {
        self.password.as_deref().is_some_and(|p| !p.is_empty())
    }
}
