//! Login brute-force limiter shared by the login and map servers.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::time::{Duration, Instant};

/// After this many failed logins from one network (IPv4 address / IPv6 /64, plus 3x per /56 and 10x per /48) inside
/// `LOGIN_WINDOW`, logins from it are answered BADPASS without checking the password until the window passes
/// (parallel connections would otherwise sidestep the per-connection delay).
pub const LOGIN_LOCKOUT: u32 = 20;
/// Same per account, across all networks. Higher than the network limit because it also lets a griefer lock a
/// player out for `LOGIN_WINDOW`; tradeoff accepted against distributed guessing.
/// Every limit is per process (the login server and each map server check passwords with their own counts), so
/// the real cap is this times the process count; a global cap needs the counts in the DB.
pub const LOGIN_LOCKOUT_USER: u32 = 30;
pub const LOGIN_WINDOW: Duration = Duration::from_secs(15 * 60);
const MAX_NET_KEYS: usize = 65_536;

/// What a login-failure counter is keyed on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LimitKey {
    /// network prefix and its length (a /48 and a /56 can share the same address)
    Net(IpAddr, u8),
    /// `login.account_id` of the account the DB matched
    Account(u32),
}

/// Network and account counters live in separate maps: network keys are attacker-mintable (IPv6) and
/// get a hard cap with eviction; account keys only exist for real `login` rows, so they are naturally
/// bounded and are never evicted by network churn.
#[derive(Debug, Default)]
pub struct Failures {
    subnet: HashMap<(IpAddr, u8), (u32, Instant)>,
    account: HashMap<u32, (u32, Instant)>,
}

impl Failures {
    fn get(&self, k: &LimitKey) -> Option<&(u32, Instant)> {
        match k {
            LimitKey::Net(ip, bits) => self.subnet.get(&(*ip, *bits)),
            LimitKey::Account(id) => self.account.get(id),
        }
    }

    fn entry(&mut self, k: &LimitKey, now: Instant) -> &mut (u32, Instant) {
        match k {
            LimitKey::Net(ip, bits) => self.subnet.entry((*ip, *bits)).or_insert((0, now)),
            LimitKey::Account(id) => self.account.entry(*id).or_insert((0, now)),
        }
    }

    fn make_room_for_net(&mut self) {
        if self.subnet.len() < MAX_NET_KEYS {
            return;
        }
        self.subnet.retain(|_, (_, last)| last.elapsed() < LOGIN_WINDOW);
        self.account.retain(|_, (_, last)| last.elapsed() < LOGIN_WINDOW);
        // Still full of recent networks: evict the least useful entry - unlocked before locked, then
        // fewest failures, then oldest - so a locked-out network is only forgotten once every other
        // entry is locked too (which takes >65k distinct /56s). Account limits are never evicted.
        while self.subnet.len() >= MAX_NET_KEYS {
            let victim = *self.subnet.iter().min_by_key(|(_, (n, last))| (*n >= LOGIN_LOCKOUT, *n, *last)).unwrap().0;
            self.subnet.remove(&victim);
        }
    }

    /// Atomically reserve one login attempt against every `(key, limit)`: refused if any key already
    /// has `limit` recent failures, otherwise every counter is incremented *before* the password check,
    /// so parallel attempts cannot all slip under the limit. Success calls `release` to undo the
    /// reservation; a failure keeps it.
    pub fn try_reserve(&mut self, keys: &[(LimitKey, u32)]) -> bool {
        if keys.iter().any(|(k, _)| matches!(k, LimitKey::Net(ip, bits) if !self.subnet.contains_key(&(*ip, *bits)))) {
            self.make_room_for_net();
        }
        let now = Instant::now();
        for (k, limit) in keys {
            if let Some((n, last)) = self.get(k)
                && *n >= *limit
                && last.elapsed() < LOGIN_WINDOW
            {
                return false;
            }
        }
        for (k, _) in keys {
            let e = self.entry(k, now);
            if e.1.elapsed() >= LOGIN_WINDOW {
                e.0 = 0;
            }
            e.0 += 1;
            e.1 = now;
        }
        true
    }

    pub fn release(&mut self, keys: &[(LimitKey, u32)]) {
        let now = Instant::now();
        for (k, _) in keys {
            let e = self.entry(k, now);
            e.0 = e.0.saturating_sub(1);
        }
    }
}

/// IPv4-mapped IPv6 -> IPv4, native IPv6 -> its /64 (the smallest unit one subscriber controls).
pub fn net_key(ip: IpAddr) -> IpAddr {
    prefix(ip, 64)
}

/// Like `net_key` but keeps only `bits` of a native IPv6 address; IPv4 is returned whole.
pub fn prefix(ip: IpAddr, bits: u32) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => v4.into(),
            None => Ipv6Addr::from(u128::from(v6) & !(u128::MAX >> bits)).into(),
        },
        v4 => v4,
    }
}

/// Unknown usernames only count against the network. IPv6 is limited per /64, per /56 (3x) and per
/// /48 (10x): rotating /64s inside one allocation is caught quickly, while one neighbour in a shared
/// /56 (mobile carriers) needs 3x the failures before anyone else is affected.
pub fn login_keys(ip: IpAddr, account_id: Option<u32>) -> Vec<(LimitKey, u32)> {
    let mut keys = vec![(LimitKey::Net(net_key(ip), 64), LOGIN_LOCKOUT)];
    for (bits, mult) in [(56, 3), (48, 10)] {
        if net_key(ip).is_ipv6() {
            keys.push((LimitKey::Net(prefix(ip, bits), bits as u8), LOGIN_LOCKOUT * mult));
        }
    }
    if let Some(id) = account_id {
        keys.push((LimitKey::Account(id), LOGIN_LOCKOUT_USER));
    }
    keys
}

/// Concurrent connections per network, so one host cannot take every slot of a server. Generous because
/// players behind one NAT (internet cafes) share an IP.
pub const MAX_CONNECTIONS_PER_IP: u32 = 64;
/// Extra connection cap per IPv6 /56 so rotating /64s cannot multiply the per-IP cap.
pub const MAX_CONNECTIONS_PER_56: u32 = 256;

/// Connection-cap keys: the address (/64 for IPv6) and, for IPv6, its /56 with a wider cap.
pub fn conn_keys(ip: IpAddr) -> Vec<((IpAddr, u8), u32)> {
    let mut keys = vec![((net_key(ip), 64), MAX_CONNECTIONS_PER_IP)];
    if net_key(ip).is_ipv6() {
        keys.push(((prefix(ip, 56), 56), MAX_CONNECTIONS_PER_56));
    }
    keys
}

/// Open connections per `conn_keys` key.
#[derive(Debug, Default)]
pub struct ConnCounts(HashMap<(IpAddr, u8), u32>);

impl ConnCounts {
    /// Counts the connection under every key, or refuses it if any key is at its cap.
    pub fn try_add(&mut self, keys: &[((IpAddr, u8), u32)]) -> bool {
        if keys.iter().any(|(k, cap)| self.0.get(k).is_some_and(|n| n >= cap)) {
            return false;
        }
        for (k, _) in keys {
            *self.0.entry(*k).or_insert(0) += 1;
        }
        true
    }

    pub fn remove(&mut self, keys: &[((IpAddr, u8), u32)]) {
        for (k, _) in keys {
            if let Some(n) = self.0.get_mut(k) {
                *n -= 1;
                if *n == 0 {
                    self.0.remove(k);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(ip: &str, account: u32) -> Vec<(LimitKey, u32)> {
        login_keys(ip.parse().unwrap(), Some(account))
    }

    #[test]
    fn reservation_limits_parallel_attempts() {
        let mut map = Failures::default();
        let k = keys("10.0.0.1", 1);
        // all reservations taken up front (as parallel attempts would) - only LOGIN_LOCKOUT get through
        let granted = (0..50).filter(|_| map.try_reserve(&k)).count();
        assert_eq!(granted as u32, LOGIN_LOCKOUT);
        // other IP, other user: unaffected
        assert!(map.try_reserve(&keys("10.0.0.2", 2)));
    }

    #[test]
    fn success_only_undoes_its_own_reservation() {
        let mut map = Failures::default();
        let attacker = keys("10.0.0.1", 7);
        for _ in 0..LOGIN_LOCKOUT - 1 {
            assert!(map.try_reserve(&attacker)); // failures: kept
        }
        // attacker logs into their own account from the same IP: reserve + release
        let own = keys("10.0.0.1", 8);
        assert!(map.try_reserve(&own));
        map.release(&own);
        // the IP is still one failure from the limit, not reset
        assert!(map.try_reserve(&attacker));
        assert!(!map.try_reserve(&attacker));
    }

    #[test]
    fn per_user_limit_across_ips() {
        let mut map = Failures::default();
        let mut ok = 0;
        for i in 0..200u32 {
            if map.try_reserve(&keys(&format!("10.1.{}.{}", i / 250, i % 250), 7)) {
                ok += 1;
            }
        }
        assert_eq!(ok, LOGIN_LOCKOUT_USER);
        assert!(!map.try_reserve(&keys("10.9.9.9", 7)));
        // unknown usernames only count per network
        assert!(map.try_reserve(&login_keys("10.9.9.9".parse().unwrap(), None)));
    }

    #[test]
    fn ipv6_bucketed_by_64_and_mapped_v4() {
        assert_eq!(net_key("2001:db8:1:2:aaaa::1".parse().unwrap()), net_key("2001:db8:1:2:bbbb::9".parse().unwrap()));
        assert_ne!(net_key("2001:db8:1:2::1".parse().unwrap()), net_key("2001:db8:1:3::1".parse().unwrap()));
        assert_eq!(prefix("2001:db8:1:200::1".parse().unwrap(), 56), prefix("2001:db8:1:2ff::9".parse().unwrap(), 56));
        assert_eq!(net_key("::ffff:10.0.0.1".parse().unwrap()), "10.0.0.1".parse::<IpAddr>().unwrap());
    }

    #[test]
    fn network_churn_cannot_evict_account_lockout() {
        let mut map = Failures::default();
        // lock the account from many networks (each stays under its own IP limit)
        for i in 0..LOGIN_LOCKOUT_USER {
            assert!(map.try_reserve(&keys(&format!("10.2.0.{i}"), 7)));
        }
        // flood with more fresh /64 networks than the cap
        for i in 0..MAX_NET_KEYS as u128 + 10 {
            let ip = Ipv6Addr::from((0x2001_0db8u128 << 96) | (i << 64));
            map.try_reserve(&[(LimitKey::Net(ip.into(), 64), LOGIN_LOCKOUT)]);
        }
        assert!(map.subnet.len() <= MAX_NET_KEYS);
        // the account is still locked from a brand-new network
        assert!(!map.try_reserve(&login_keys("192.0.2.1".parse().unwrap(), Some(7))));
    }

    #[test]
    fn shared_56_neighbour_does_not_lock_others_but_rotation_is_caught() {
        let mut map = Failures::default();
        let griefer = "2001:db8:1:201::1";
        while map.try_reserve(&login_keys(griefer.parse().unwrap(), None)) {}
        // a neighbour /64 in the same /56 still gets in
        assert!(map.try_reserve(&login_keys("2001:db8:1:202::1".parse().unwrap(), None)));
        // rotating through /64s of one /56 stops at the wide limit
        let mut ok = 0;
        for i in 0..256u32 {
            let ip = format!("2001:db8:2:{i:x}::1");
            while map.try_reserve(&login_keys(ip.parse().unwrap(), None)) {
                ok += 1;
            }
        }
        assert_eq!(ok, LOGIN_LOCKOUT * 3);
    }

    #[test]
    fn rotation_across_56s_stops_at_48() {
        let mut map = Failures::default();
        let mut ok = 0;
        for i in 0..256u32 {
            let ip = format!("2001:db8:3:{:x}::1", i << 8); // a different /56 each time, same /48
            while map.try_reserve(&login_keys(ip.parse().unwrap(), None)) {
                ok += 1;
            }
        }
        assert_eq!(ok, LOGIN_LOCKOUT * 10);
    }

    #[test]
    fn locked_networks_survive_eviction() {
        let mut map = Failures::default();
        let attacker: IpAddr = "203.0.113.5".parse().unwrap();
        let net = [(LimitKey::Net(net_key(attacker), 64), LOGIN_LOCKOUT)];
        while map.try_reserve(&net) {}
        for i in 0..MAX_NET_KEYS as u128 + 10 {
            let ip = Ipv6Addr::from((0x2001_0db8u128 << 96) | (i << 64));
            map.try_reserve(&[(LimitKey::Net(ip.into(), 64), LOGIN_LOCKOUT)]);
        }
        assert!(map.subnet.len() <= MAX_NET_KEYS);
        assert!(!map.try_reserve(&net), "locked network was evicted");
    }

    #[test]
    fn conn_keys_two_tiers() {
        assert_eq!(conn_keys("10.0.0.1".parse().unwrap()).len(), 1);
        assert_eq!(conn_keys("::ffff:10.0.0.1".parse().unwrap()).len(), 1);
        assert_eq!(conn_keys("2001:db8:1:200::1".parse().unwrap()).len(), 2); // /64 at the start of its /56
        let k = conn_keys("2001:db8:1:201::1".parse().unwrap());
        assert_eq!(k.len(), 2);
        assert_eq!(k[1].0, conn_keys("2001:db8:1:2ff::7".parse().unwrap())[1].0);
    }

    #[test]
    fn conn_counts_cap_and_release() {
        let mut c = ConnCounts::default();
        let k = conn_keys("10.0.0.1".parse().unwrap());
        for _ in 0..MAX_CONNECTIONS_PER_IP {
            assert!(c.try_add(&k));
        }
        assert!(!c.try_add(&k));
        assert!(c.try_add(&conn_keys("10.0.0.2".parse().unwrap())));
        c.remove(&k);
        assert!(c.try_add(&k));
        for _ in 0..MAX_CONNECTIONS_PER_IP {
            c.remove(&k);
        }
        assert!(!c.0.contains_key(&k[0].0));
    }

    #[test]
    fn window_expiry_resets() {
        let mut map = Failures::default();
        let k = keys("10.0.0.1", 3);
        while map.try_reserve(&k) {}
        for v in map.subnet.values_mut().chain(map.account.values_mut()) {
            v.1 = Instant::now() - LOGIN_WINDOW;
        }
        assert!(map.try_reserve(&k));
    }
}
