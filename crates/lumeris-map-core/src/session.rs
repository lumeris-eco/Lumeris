//! One client connection's game state. The connection fields sit at the top; each game area keeps its own fields in
//! a `Default` sub-struct defined in that area's module.

use std::net::SocketAddr;
use std::sync::Arc;

use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::model::Account;
use lumeris_lib::outbound::Outbound;
use tokio::sync::Notify;
use tokio::time::Instant;

/// Connection state. Value 2 (redirecting) is never assigned, so it has no variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum SessionState {
    #[default]
    Login = 0,
    Authenticated = 1,
    Disconnected = 3,
    Loading = 4,
    Loaded = 5,
}

/// Session gate of a dispatch row: a packet whose gate the session does not pass is dropped with nothing sent, so
/// no handler runs without the state it needs. The check is `Gate::allows` (`net/gate.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// Every state (version, ping, SSO logout, no-op rows).
    Any,
    /// Only before authentication (LOGIN).
    Login,
    /// Authenticated, no character selected yet (char-slot).
    Authed,
    /// A character is selected (LOADING or LOADED).
    InWorld,
    /// The client finished loading the map.
    Loaded,
}

pub struct Session {
    /// The connection state.
    pub state: SessionState,
    /// Bounded outbound queue and the kick signal of the connection task.
    pub out: Outbound,
    pub kick: Arc<Notify>,
    pub peer: Option<SocketAddr>,
    /// The client version, upper-case hex.
    pub client_version: Option<String>,
    /// The front and back words of the login handshake, 0 until 0x000A.
    pub front_word: u32,
    pub back_word: u32,
    /// Set by a successful password check.
    pub account: Option<Account>,
    /// The PC in the world's `actors`, set by char-slot.
    pub pc: Option<ActorKey>,
    pub char_id: Option<CharId>,
    /// The last ping, set by 0x0032.
    pub last_ping: Instant,
    /// Logout into golem mode, set by 0x001F.
    pub golem_logout: bool,
    /// The pending API items were claimed for this map load (`check_api_item`).
    pub api_items_checked: bool,

    pub core: crate::core::CoreSession,
    pub world: crate::world::WorldSession,
    pub player: crate::pc::PcSession,
    pub script: crate::script::ScriptSession,
    pub item: crate::item::ItemSession,
    pub item_window: crate::item::window::ItemWindowSession,
    pub social: crate::social::SocialSession,
    pub quest: crate::quest::QuestSession,
    pub combat: crate::combat::CombatSession,
    pub partner: crate::partner::PartnerSession,
    pub housing: crate::housing::HousingSession,
    pub content: crate::content::ContentSession,
    pub timed: crate::timed::TimedSession,
}

impl Session {
    pub fn new(out: Outbound, kick: Arc<Notify>, peer: Option<SocketAddr>) -> Self {
        Self {
            state: SessionState::Login,
            out,
            kick,
            peer,
            client_version: None,
            front_word: 0,
            back_word: 0,
            account: None,
            pc: None,
            char_id: None,
            last_ping: Instant::now(),
            golem_logout: false,
            api_items_checked: false,
            core: Default::default(),
            world: Default::default(),
            player: Default::default(),
            script: Default::default(),
            item: Default::default(),
            item_window: Default::default(),
            social: Default::default(),
            quest: Default::default(),
            combat: Default::default(),
            partner: Default::default(),
            housing: Default::default(),
            content: Default::default(),
            timed: Default::default(),
        }
    }
}
