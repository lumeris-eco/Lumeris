//! Shared registry of sessions and map servers, with the session lookups by char, name and account.
//! Lives behind a `std::sync::Mutex` that is never held across `.await`.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use lumeris_db::model::CharSummary;
pub use lumeris_lib::outbound::Outbound;
use tokio::sync::Notify;

pub type SessionId = u64;

/// Packets a session may have queued before it is treated as not reading and kicked.
pub const OUTBOUND_CAP: usize = 1024;

/// Friend status values the login server sends.
pub const STATUS_OFFLINE: u8 = 0;
pub const STATUS_ONLINE: u8 = 1;

pub struct SessionHandle {
    pub tx: Outbound,
    /// Wakes the session task so it disconnects itself (dup-login kick).
    pub kick: Arc<Notify>,
    /// (account id, username) after login.
    pub account: Option<(u32, String)>,
    pub selected: Option<CharSummary>,
    pub current_map: u32,
    pub status: u8,
    pub is_map_server: bool,
    /// The peer IP stored as the account's last IP at login; GM gift type 12 groups by it.
    pub ip: String,
    /// Pending friend invite: (inviter session, inviter char id). Kept on the invitee only.
    pub friend_invite: Option<(SessionId, u32)>,
}

pub struct MapServer {
    pub ip: String,
    pub port: i32,
    pub hosted: Vec<u32>,
    pub tx: Outbound,
}

#[derive(Default)]
pub struct World {
    next_id: SessionId,
    /// BTreeMap: every lookup returns the first match in connection order.
    pub sessions: BTreeMap<SessionId, SessionHandle>,
    /// map id -> owning map-server session
    pub maps: HashMap<u32, SessionId>,
    pub map_servers: HashMap<SessionId, MapServer>,
}

impl World {
    pub fn add_session(&mut self, tx: Outbound, kick: Arc<Notify>) -> SessionId {
        self.next_id += 1;
        let h = SessionHandle {
            tx,
            kick,
            account: None,
            selected: None,
            current_map: 0,
            status: STATUS_ONLINE,
            is_map_server: false,
            ip: String::new(),
            friend_invite: None,
        };
        self.sessions.insert(self.next_id, h);
        self.next_id
    }

    pub fn session(&mut self, id: SessionId) -> Option<&mut SessionHandle> {
        self.sessions.get_mut(&id)
    }

    fn players(&self) -> impl Iterator<Item = (SessionId, &SessionHandle)> {
        self.sessions.iter().filter(|(_, h)| !h.is_map_server).map(|(&id, h)| (id, h))
    }

    /// The player session whose selected char has `char_id`.
    pub fn find_by_char_id(&self, char_id: u32) -> Option<SessionId> {
        self.players().find(|(_, h)| h.selected.as_ref().is_some_and(|c| c.char_id == char_id)).map(|(id, _)| id)
    }

    /// The player session whose selected char is named `name`: exact, case-sensitive compare.
    pub fn find_by_char_name(&self, name: &str) -> Option<SessionId> {
        self.players().find(|(_, h)| h.selected.as_ref().is_some_and(|c| c.name == name)).map(|(id, _)| id)
    }

    /// The player session logged in to `account_id`.
    pub fn find_by_account_id(&self, account_id: u32) -> Option<SessionId> {
        self.players().find(|(_, h)| h.account.as_ref().is_some_and(|a| a.0 == account_id)).map(|(id, _)| id)
    }

    /// The player session logged in as `name`. ASCII case is ignored, so `Foo` and `foo` (one row under the
    /// case-insensitive collation) cannot log in twice.
    pub fn find_by_account_name(&self, name: &str) -> Option<SessionId> {
        self.players()
            .find(|(_, h)| h.account.as_ref().is_some_and(|a| a.1.eq_ignore_ascii_case(name)))
            .map(|(id, _)| id)
    }

    /// Every logged-in player session (empty when there is none).
    pub fn online_accounts(&self) -> Vec<SessionId> {
        self.players().filter(|(_, h)| h.account.is_some()).map(|(id, _)| id).collect()
    }

    /// Map lookup with the `map_id / 1000 * 1000` fallback.
    pub fn map_server_for(&self, map_id: u32) -> Option<&MapServer> {
        let id = self.maps.get(&map_id).or_else(|| self.maps.get(&(map_id / 1000 * 1000)))?;
        self.map_servers.get(id)
    }

    /// Adds the unclaimed maps of one REGISTER to `server` (first registrant wins). Returns how many were newly
    /// registered.
    pub fn register_maps(&mut self, server: SessionId, ip: &str, port: i32, maps: &[u32]) -> usize {
        let tx = self.sessions[&server].tx.clone();
        self.sessions.get_mut(&server).unwrap().is_map_server = true;
        let srv = self.map_servers.entry(server).or_insert_with(|| MapServer {
            ip: ip.to_string(),
            port,
            hosted: Vec::new(),
            tx,
        });
        let (ip, port) = (srv.ip.clone(), srv.port);
        let mut count = 0;
        for &m in maps {
            if !srv.hosted.contains(&m) {
                srv.hosted.push(m);
            }
        }
        for &m in maps {
            match self.maps.get(&m) {
                None => {}
                // A restarted map server takes its maps over from its own stale (half-open) link on the same
                // host:port, so that link cannot unregister them when it finally dies.
                Some(&old) if old != server && self.map_servers.get(&old).is_some_and(|o| o.ip == ip && o.port == port) => {}
                Some(_) => continue,
            }
            self.maps.insert(m, server);
            count += 1;
        }
        count
    }

    pub fn remove_session(&mut self, id: SessionId) {
        self.sessions.remove(&id);
        if let Some(srv) = self.map_servers.remove(&id) {
            // Only the maps this server still owns are released; another server's maps stay.
            for m in srv.hosted {
                if self.maps.get(&m) != Some(&id) {
                    continue;
                }
                // hand the map to another server that also registered it (lowest session id)
                match self.map_servers.iter().filter(|(_, s)| s.hosted.contains(&m)).map(|(&k, _)| k).min() {
                    Some(other) => self.maps.insert(m, other),
                    None => self.maps.remove(&m),
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc;

    #[test]
    fn relay_full_does_not_kick() {
        let (tx, _rx) = mpsc::channel(1);
        let kick = Arc::new(Notify::new());
        let o = Outbound::new(tx, kick.clone());
        assert!(o.send_relay(vec![1]));
        assert!(!o.send_relay(vec![2]));
        // no stored permit: a kick would make this resolve immediately
        let woke = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
            tokio::time::timeout(std::time::Duration::from_millis(20), kick.notified()).await.is_ok()
        });
        assert!(!woke);
    }

    use super::*;

    fn add(w: &mut World) -> SessionId {
        let kick = Arc::new(Notify::new());
        w.add_session(Outbound::new(mpsc::channel(1).0, kick.clone()), kick)
    }

    #[test]
    fn maps_first_wins_fallback_and_owner_checked_removal() {
        let mut w = World::default();
        let (a, b) = (add(&mut w), add(&mut w));
        assert_eq!(w.register_maps(a, "10.0.0.1", 1, &[30204000, 10000000]), 2);
        assert_eq!(w.register_maps(b, "10.0.0.2", 2, &[30204000, 20000000]), 1);
        assert_eq!(w.map_server_for(30204000).unwrap().port, 1);
        assert_eq!(w.map_server_for(30204999).unwrap().port, 1); // /1000*1000 fallback
        assert_eq!(w.map_server_for(20000123).unwrap().port, 2);
        assert!(w.map_server_for(30205000).is_none());
        w.remove_session(b);
        assert_eq!(w.map_server_for(30204000).unwrap().port, 1);
        assert!(w.map_server_for(20000000).is_none());
        assert!(w.find_by_account_name("x").is_none());
    }

    #[test]
    fn restarted_map_server_takes_over_and_losers_inherit() {
        let mut w = World::default();
        let (old, new, other) = (add(&mut w), add(&mut w), add(&mut w));
        assert_eq!(w.register_maps(old, "10.0.0.1", 1, &[10000000]), 1);
        assert_eq!(w.register_maps(other, "10.0.0.2", 2, &[10000000, 20000000]), 1);
        // REGISTER(new, same host:port) -> disconnect(old): the new link keeps the map
        assert_eq!(w.register_maps(new, "10.0.0.1", 1, &[10000000]), 1);
        w.remove_session(old);
        assert_eq!(w.maps[&10000000], new);
        // the owner goes away: another server that registered the map inherits it
        w.remove_session(new);
        assert_eq!(w.map_server_for(10000000).unwrap().port, 2);
    }

    #[tokio::test]
    async fn full_outbound_kicks() {
        let kick = Arc::new(Notify::new());
        let (tx, _rx) = mpsc::channel(1);
        let o = Outbound::new(tx, kick.clone());
        assert!(o.send(vec![1]));
        assert!(!o.send(vec![2]));
        // the stored permit makes this resolve immediately
        tokio::time::timeout(std::time::Duration::from_millis(100), kick.notified()).await.unwrap();
    }

    #[test]
    fn account_lookup_is_case_insensitive_and_skips_map_servers() {
        let mut w = World::default();
        let (a, m) = (add(&mut w), add(&mut w));
        w.session(a).unwrap().account = Some((7, "Foo".into()));
        w.session(m).unwrap().account = Some((8, "bar".into()));
        w.register_maps(m, "ip", 1, &[]);
        assert_eq!(w.find_by_account_name("fOO"), Some(a));
        assert_eq!(w.find_by_account_name("bar"), None);
        assert_eq!(w.find_by_account_id(7), Some(a));
        assert_eq!(w.online_accounts(), vec![a]);
    }
}
