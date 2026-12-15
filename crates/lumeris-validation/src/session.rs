//! One task per client connection. A packet too short for its fields is dropped without a reply.

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use lumeris_db::model::Account;
use lumeris_db::pg::password_challenge;
use lumeris_lib::frame::Prefix;
use lumeris_lib::limiter::{Failures, login_keys};
use lumeris_lib::login::{parse_credentials, plausible_username};
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use tokio::net::TcpStream;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::time::timeout;
use tracing::{debug, error, info, warn};

use crate::Server;
use crate::packets as pk;

/// Slows password guessing on one connection; the reply bytes are unchanged.
const BADPASS_DELAY: Duration = Duration::from_secs(1);
/// `send_then_close` closes 250 ms after the last packet so it reaches the client first.
const CLOSE_DELAY: Duration = Duration::from_millis(250);
const MAP_PROBE_TTL: Duration = Duration::from_secs(5);
const MAP_PROBE_TIMEOUT: Duration = Duration::from_millis(500);
/// GMs at or above this level bypass the version lock and the map-server check.
const GM_BYPASS: u8 = 50;
/// With `<ServerClose>` set, a login needs a GM level above this.
const GM_SERVER_CLOSE: u8 = 200;

enum Flow {
    Continue,
    Close,
}

struct Session {
    srv: Arc<Server>,
    ip: IpAddr,
    writer: PacketWriter<OwnedWriteHalf>,
    front_word: u32,
    back_word: u32,
    /// Hex of the 6 send-version bytes; `None` until the client sends it.
    client_version: Option<String>,
    server_list_count: u32,
    /// Set once the client sends a signed 0xF101 challenge; that client expects no 0xFFFF preamble.
    signed_handshake: bool,
    /// 0xF101 requests turned away by the signature budget (a few are allowed, then the challenge is ignored).
    handshake_tries: u8,
}

pub async fn run(srv: Arc<Server>, mut sock: TcpStream, peer: SocketAddr) {
    let cipher = match net::accept(&mut sock).await {
        Ok(c) => c,
        Err(e) => return debug!("{peer}: handshake failed: {e}"),
    };
    let (r, w) = sock.into_split();
    let mut reader = PacketReader::new(r, cipher.clone(), Prefix::U16);
    let mut s = Session {
        srv,
        ip: peer.ip(),
        writer: PacketWriter::new(w, cipher, Prefix::U16),
        // security: random from the start, so a LOGIN sent without send-version never reuses a fixed (replayable)
        // challenge.
        front_word: rand::random::<u32>() >> 1,
        back_word: rand::random::<u32>() >> 1,
        client_version: None,
        server_list_count: 0,
        signed_handshake: false,
        handshake_tries: 0,
    };
    loop {
        let data = match reader.next().await {
            Ok(Some(d)) => d,
            Ok(None) => break,
            Err(e) => {
                debug!("{peer}: read failed: {e}");
                break;
            }
        };
        match s.dispatch(&data).await {
            Ok(Flow::Continue) => {}
            Ok(Flow::Close) => break,
            Err(e) => {
                debug!("{peer}: write failed: {e}");
                break;
            }
        }
    }
}

/// Password check behind the shared brute-force limiter, used the same way as in the login server: the attempt is
/// reserved before the comparison and released only on success. Unknown accounts count against the network.
pub(crate) fn password_ok(
    failures: &Mutex<Failures>,
    ip: IpAddr,
    account: Option<&Account>,
    password: &str,
    front: u32,
    back: u32,
) -> bool {
    let keys = login_keys(ip, account.map(|a| a.account_id));
    if !failures.lock().unwrap().try_reserve(&keys) {
        return false;
    }
    let ok = account.is_some_and(|a| password == password_challenge(&a.password, front, back));
    if ok {
        failures.lock().unwrap().release(&keys);
    }
    ok
}

impl Server {
    /// Whether the map server accepts a TCP connect within 500 ms; the answer is cached for 5 s.
    async fn map_server_online(&self) -> bool {
        let mut cache = self.map_probe.lock().await;
        if let Some((at, online)) = *cache
            && at.elapsed() < MAP_PROBE_TTL
        {
            return online;
        }
        let addr = (self.cfg.map_server_host.as_str(), self.cfg.map_server_port);
        let online = matches!(
            timeout(MAP_PROBE_TIMEOUT, TcpStream::connect(addr)).await,
            Ok(Ok(_))
        );
        *cache = Some((Instant::now(), online));
        online
    }
}

impl Session {
    async fn send(&mut self, p: Vec<u8>) -> io::Result<()> {
        // any send error ends the session; a stalled client is bounded by the timeout too.
        timeout(net::IO_TIMEOUT, self.writer.send(&p))
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
    }

    /// Sends `p`, waits `CLOSE_DELAY`, then closes.
    async fn send_then_close(&mut self, p: Vec<u8>) -> io::Result<Flow> {
        self.send(p).await?;
        tokio::time::sleep(CLOSE_DELAY).await;
        Ok(Flow::Close)
    }

    async fn dispatch(&mut self, data: &[u8]) -> io::Result<Flow> {
        let op = u16::from_be_bytes([data[0], data[1]]);
        debug!("{}: <- opcode {op:#06x} ({} bytes)", self.ip, data.len());
        match op {
            pk::C_SIGNED_HANDSHAKE => self.on_signed_handshake(data).await?,
            pk::C_SEND_VERSION => self.on_send_version(data).await?,
            pk::C_LOGIN => return self.on_login(data).await,
            pk::C_SERVERLET_ASK => return self.on_server_list().await,
            pk::C_UNKNOWN_LIST => self.send(pk::unknown_return()).await?,
            pk::C_PING => self.send(pk::pong()).await?,
            _ => debug!(
                "{}: unknown packet {op:#06x} {}",
                self.ip,
                hex::encode(data)
            ),
        }
        Ok(Flow::Continue)
    }

    /// 0xF101: answer the client's challenge with its echo and a signature, when a key is configured.
    async fn on_signed_handshake(&mut self, data: &[u8]) -> io::Result<()> {
        let Some(key) = &self.srv.handshake_key else {
            return Ok(());
        };
        // One signature per connection: the RSA op is costly, so never let a client repeat it.
        if self.signed_handshake || self.handshake_tries >= 3 || data.len() < 2 + lumeris_lib::handshake::HANDSHAKE_CHALLENGE_LEN {
            return Ok(());
        }
        // past the signature budget nothing is sent; the client may ask again on this connection, up to 3 times
        self.handshake_tries += 1;
        match pk::signed_handshake_reply(key, &data[2..]) {
            Some(reply) => {
                self.signed_handshake = true;
                self.send(reply).await
            }
            None => Ok(()),
        }
    }

    /// 0x0001 (C_SEND_VERSION). Unlike the login server, no request-nya follows.
    async fn on_send_version(&mut self, data: &[u8]) -> io::Result<()> {
        let Some(v) = pk::parse_send_version(data) else {
            return Ok(());
        };
        let version = hex::encode_upper(v.version);
        debug!("{}: SEND_VERSION raw {}", self.ip, hex::encode(data));
        info!(
            "client (version {version}) from {} is trying to connect",
            self.ip
        );
        self.client_version = Some(version);
        if !self.signed_handshake {
            self.send(pk::preamble()).await?;
        }
        self.send(pk::version_ack(&v.version)).await?;
        // 31-bit random words: 0..2^31-1
        self.front_word = rand::random::<u32>() >> 1;
        self.back_word = rand::random::<u32>() >> 1;
        self.send(pk::login_allowed(self.front_word, self.back_word))
            .await
    }

    /// 0x001F (C_LOGIN): login-ack OK goes out first, then any refusal is a second login-ack followed by a
    /// disconnect. Success sends nothing more.
    async fn on_login(&mut self, data: &[u8]) -> io::Result<Flow> {
        let Some((username, password)) = parse_credentials(data) else {
            return Ok(Flow::Continue);
        };
        self.send(pk::login_ack(pk::LOGIN_OK)).await?;
        let srv = self.srv.clone();
        // the database layer binds parameters, so the name needs no escaping.
        let account = if plausible_username(&username) {
            srv.db.get_account(&username).await.unwrap_or_else(|e| {
                error!("get_account: {e}");
                None
            })
        } else {
            None
        };
        // an unknown name counts as a non-GM (for the server-close check too) and fails the password check.
        let gm = account.as_ref().map_or(0, |a| a.gm_level);
        if gm < GM_BYPASS
            && !srv
                .cfg
                .is_client_version_allowed(self.client_version.as_deref())
        {
            let v = self.client_version.as_deref().unwrap_or("(none)");
            warn!("rejected login {username:?}: client version {v} not in whitelist");
            return self
                .send_then_close(pk::login_ack(pk::GHLOGIN_ERR_101))
                .await;
        }
        if srv.cfg.server_close && gm <= GM_SERVER_CLOSE {
            return self
                .send_then_close(pk::login_ack(pk::LOGIN_ERR_IPBLOCK))
                .await;
        }
        if srv.cfg.map_server_check && gm < GM_BYPASS && !srv.map_server_online().await {
            return self
                .send_then_close(pk::login_ack(pk::LOGIN_ERR_IPBLOCK))
                .await;
        }
        let ok = password_ok(
            &srv.login_failures,
            self.ip,
            account.as_ref(),
            &password,
            self.front_word,
            self.back_word,
        );
        let Some(account) = account.filter(|_| ok) else {
            tokio::time::sleep(BADPASS_DELAY).await;
            return self
                .send_then_close(pk::login_ack(pk::LOGIN_ERR_BADPASS))
                .await;
        };
        if account.banned {
            return self
                .send_then_close(pk::login_ack(pk::LOGIN_ERR_BFALOCK))
                .await;
        }
        info!("{} passed validation from {}", account.username, self.ip);
        Ok(Flow::Continue)
    }

    /// 0x0031 (C_SERVERLET_ASK). A second request on one connection disconnects so the client redoes the full
    /// handshake; answering it again would show an empty list.
    async fn on_server_list(&mut self) -> io::Result<Flow> {
        self.server_list_count += 1;
        if self.server_list_count > 1 {
            return Ok(Flow::Close);
        }
        let cfg = &self.srv.cfg;
        let entry = pk::server_list_send(&cfg.server_name, &cfg.server_list_ip());
        debug!(
            "{}: sending server list, ip={:?}",
            self.ip,
            cfg.server_list_ip()
        );
        self.send(pk::server_list_start()).await?;
        self.send(entry).await?;
        self.send(pk::server_list_end()).await?;
        Ok(Flow::Continue)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumeris_db::pg::md5_hex;
    use lumeris_lib::limiter::LOGIN_LOCKOUT;

    #[test]
    fn password_ok_uses_the_limiter() {
        let failures = Mutex::default();
        let ip: IpAddr = "10.0.0.1".parse().unwrap();
        let acct = Account {
            account_id: 7,
            password: md5_hex("pw"),
            ..Default::default()
        };
        let good = password_challenge(&acct.password, 1, 2);
        // success releases its reservation: never locks out
        for _ in 0..LOGIN_LOCKOUT * 2 {
            assert!(password_ok(&failures, ip, Some(&acct), &good, 1, 2));
        }
        // wrong challenge words = wrong password
        assert!(!password_ok(&failures, ip, Some(&acct), &good, 2, 1));
        // unknown accounts count against the network
        for _ in 1..LOGIN_LOCKOUT {
            assert!(!password_ok(&failures, ip, None, "x", 1, 2));
        }
        // network locked: even the right password is refused
        assert!(!password_ok(&failures, ip, Some(&acct), &good, 1, 2));
        // another network is unaffected
        assert!(password_ok(
            &failures,
            "10.0.0.2".parse().unwrap(),
            Some(&acct),
            &good,
            1,
            2
        ));
    }
}
