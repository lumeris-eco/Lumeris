//! One task per connection (game client or map server): handshake, dispatch by opcode, the login/char handlers
//! and the map-server INTERN handlers. Missing session state or a short packet: drop, send nothing.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{Local, NaiveDateTime, TimeDelta, Utc};
use lumeris_db::item::blob::{self, AddKind};
use lumeris_db::item::data::{ItemType, hidden_in_char_equip};
use lumeris_db::model::{Account, CharSummary, NewChar, PcGender, PcRace};
use lumeris_db::pg::DbError;
use lumeris_lib::frame::Prefix;
use lumeris_lib::net::{self, PacketReader, PacketWriter};
use tokio::net::TcpStream;
use tokio::sync::Notify;
use tokio::time::timeout;
use tracing::{debug, error, info, warn};

use crate::Server;
use crate::packets::{self as pk, intern};
use crate::social;
use crate::world::{OUTBOUND_CAP, Outbound, STATUS_OFFLINE, SessionId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Fresh,
    Game,
    Map,
}

const WRP_CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(10);
const BADPASS_DELAY: std::time::Duration = std::time::Duration::from_secs(1);

pub(crate) enum Flow {
    Continue,
    Close,
}

pub struct Session {
    pub id: SessionId,
    pub srv: Arc<Server>,
    tx: Outbound,
    peer_ip: String,
    peer_addr: std::net::IpAddr,
    front_word: u32,
    back_word: u32,
    /// Set only for a successful, non-banned login.
    pub account: Option<Account>,
    pub chars: Vec<CharSummary>,
    pub selected: Option<CharSummary>,
    kind: Kind,
    /// First REGISTER on this link carried the right password.
    map_auth: bool,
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
    let mut writer = PacketWriter::new(w, cipher, Prefix::U16);
    let kick = Arc::new(Notify::new());
    let (tx, mut rx) = Outbound::channel(OUTBOUND_CAP, kick.clone());
    // Ends when every sender is gone, after flushing what was queued; dropping it closes the socket.
    // A failed or stalled write ends the session too (any send error disconnects).
    let writer_kick = kick.clone();
    let mut writer_task = tokio::spawn(async move {
        while let Some(p) = rx.recv().await {
            let err = match timeout(net::IO_TIMEOUT, writer.send(&p)).await {
                Ok(Ok(())) => continue,
                Ok(Err(e)) => e.to_string(),
                Err(_) => "timed out".to_string(),
            };
            writer_kick.notify_one();
            return debug!("{peer}: write failed: {err}");
        }
    });
    let id = srv
        .world
        .lock()
        .unwrap()
        .add_session(tx.clone(), kick.clone());
    let mut s = Session {
        id,
        srv,
        tx,
        peer_ip: peer.ip().to_string(),
        peer_addr: peer.ip(),
        // security: random from the start, so a LOGIN sent without send-version never reuses one fixed
        // (replayable) challenge.
        // Real clients always send VERSION first, which re-rolls these.
        front_word: rand::random::<u32>() >> 1,
        back_word: rand::random::<u32>() >> 1,
        account: None,
        chars: Vec::new(),
        selected: None,
        kind: Kind::Fresh,
        map_auth: false,
        signed_handshake: false,
        handshake_tries: 0,
    };
    loop {
        let data = tokio::select! {
            biased;
            _ = kick.notified() => break,
            r = reader.next() => match r {
                Ok(Some(d)) => d,
                Ok(None) => break,
                Err(e) => { debug!("{peer}: read failed: {e}"); break }
            },
        };
        if let Flow::Close = s.dispatch(&data).await {
            break;
        }
    }
    s.on_disconnect().await;
    drop(s);
    if timeout(net::IO_TIMEOUT, &mut writer_task).await.is_err() {
        writer_task.abort();
    }
}

/// Current UTC time as 100 ns ticks since 0001-01-01, the timestamp unit of the inventory blob.
fn now_ticks_utc() -> i64 {
    Utc::now().timestamp_micros() * 10 + 621_355_968_000_000_000
}

fn now_local() -> NaiveDateTime {
    Local::now().naive_local()
}

/// Display-only quest adjustment at login. The max reset time is taken before adjusting and then written to
/// every char. One `now` is used for every comparison.
/// `QuestPointsMax` of the map config (`LumerisMap.xml`).
const QUEST_POINTS_MAX: u16 = 15;
/// `QuestUpdateAmount` of the map config: points added per day.
const QUEST_POINTS_PER_DAY: u16 = 3;
/// Quest points of a new character.
const NEW_CHAR_QUEST_POINTS: u16 = 9;

pub(crate) fn quest_fixup(chars: &mut [CharSummary], now: NaiveDateTime) {
    let mut max = now;
    for c in chars.iter_mut() {
        let Some(t) = c.quest_reset_time else {
            continue;
        };
        max = max.max(t);
        if t < now {
            let days = (now - t).num_milliseconds() as f64 / 86_400_000.0;
            if days > 1000.0 {
                c.quest_reset_time = Some(now + TimeDelta::days(1));
            } else {
                // same rule as the map server's quest point reset, so the select screen shows what the game gives
                c.quest_remaining = c
                    .quest_remaining
                    .saturating_add((days as u16 + 1) * QUEST_POINTS_PER_DAY)
                    .min(QUEST_POINTS_MAX);
            }
        }
    }
    for c in chars {
        c.quest_reset_time = Some(max);
    }
}

/// Hair anti-cheat: the style and colour must be valid for the race and gender; DEM is exempt.
pub(crate) fn hair_ok(race: u8, gender: u8, style: u8, color: u8) -> bool {
    let style_ok = style <= 9 || (gender == PcGender::Female as u8 && style == 14);
    let color_ok = match PcRace::from_u8(race) {
        Some(PcRace::Dominion) => (70..=72).contains(&color),
        Some(PcRace::Emil) => (50..=52).contains(&color),
        Some(PcRace::Titania) => matches!(color, 7 | 60 | 61 | 62),
        _ => true,
    };
    race == PcRace::Dem as u8 || (style_ok && color_ok)
}

/// Char names: 1..=30 chars, no control chars (NULs are already stripped by the parser).
pub(crate) fn name_ok(name: &str) -> bool {
    (1..=30).contains(&name.chars().count()) && !name.chars().any(char::is_control)
}

impl Session {
    pub fn send(&self, p: Vec<u8>) {
        self.tx.send(p);
    }

    async fn dispatch(&mut self, data: &[u8]) -> Flow {
        use pk::*;
        let op = u16::from_be_bytes([data[0], data[1]]);
        match op {
            intern::INTERN_LOGIN_REGISTER => return self.on_intern_register(data),
            intern::INTERN_LOGIN_REQUEST_CONFIG => return self.on_intern_request_config(data),
            intern::INTERN_PARTNER_WHISPER_REPLY => {
                // security: only an authenticated map-server link may send this; any other link is closed, so no
                // client can spoof a whisper.
                if !self.map_auth {
                    warn!("session {}: 0xFFF4 from a non-map connection", self.id);
                    return Flow::Close;
                }
                social::on_partner_whisper_reply(self, data).await;
                return Flow::Continue;
            }
            _ => {}
        }
        if self.kind == Kind::Map {
            warn!(
                "session {}: game opcode {op:#06x} on a map-server link",
                self.id
            );
            return Flow::Close;
        }
        self.kind = Kind::Game;
        match op {
            C_SIGNED_HANDSHAKE => self.on_signed_handshake(data),
            C_SEND_VERSION => self.on_send_version(data),
            C_PING => self.send(pong()),
            C_LOGIN => return self.on_login(data).await,
            C_CHAR_STATUS => self.on_char_status().await,
            C_REQUEST_MAP_SERVER => self.on_request_map_server(),
            C_CHAR_CREATE => return self.on_char_create(data).await,
            C_CHAR_DELETE => self.on_char_delete(data).await,
            C_CHAR_SELECT => self.on_char_select(data),
            C_NYASHIELD_VERSION => {} // accepted and ignored
            C_WRP_REQUEST => self.on_wrp_request().await,
            C_CHAT_WHISPER => social::on_chat_whisper(self, data).await,
            C_FRIEND_ADD => social::on_friend_add(self, data).await,
            C_FRIEND_ADD_REPLY => social::on_friend_add_reply(self, data).await,
            C_FRIEND_DELETE => social::on_friend_delete(self, data).await,
            C_FRIEND_DETAIL_UPDATE => social::on_friend_detail_update(self, data).await,
            C_FRIEND_MAP_UPDATE => social::on_friend_map_update(self, data).await,
            C_RING_EMBLEM_NEW => social::on_ring_emblem_new(self, data).await,
            C_RING_EMBLEM => social::on_ring_emblem(self, data).await,
            C_TAMAIRE_LIST_REQUEST => social::on_tamaire_list_request(self, data).await,
            TOOL_GIFTS => social::on_tool_gifts(self, data).await,
            _ => debug!("session {}: unknown packet {op:#06x}", self.id),
        }
        Flow::Continue
    }

    /// 0xF101: answer the client's challenge with its echo and a signature, when a key is configured.
    fn on_signed_handshake(&mut self, data: &[u8]) {
        let Some(key) = &self.srv.handshake_key else {
            return;
        };
        // One signature per connection: the RSA op is costly, so never let a client repeat it.
        if self.signed_handshake || self.handshake_tries >= 3 || data.len() < 2 + lumeris_lib::handshake::HANDSHAKE_CHALLENGE_LEN {
            return;
        }
        // past the signature budget nothing is sent; the client may ask again on this connection, up to 3 times
        self.handshake_tries += 1;
        if let Some(reply) = pk::signed_handshake_reply(key, &data[2..]) {
            self.signed_handshake = true;
            self.send(reply);
        }
    }

    /// C_SEND_VERSION (0x0001).
    fn on_send_version(&mut self, data: &[u8]) {
        let Some(v) = pk::parse_send_version(data) else {
            return;
        };
        if !self.signed_handshake {
            self.send(pk::preamble());
        }
        self.send(pk::version_ack(&v.version));
        // random in 0..2^31-1
        self.front_word = rand::random::<u32>() >> 1;
        self.back_word = rand::random::<u32>() >> 1;
        self.send(pk::login_allowed(self.front_word, self.back_word));
        self.send(pk::request_nya());
    }

    /// C_LOGIN (0x001F).
    async fn on_login(&mut self, data: &[u8]) -> Flow {
        let Some(p) = pk::parse_login(data) else {
            return Flow::Continue;
        };
        let srv = self.srv.clone();
        if srv.world.lock().unwrap().maps.is_empty() {
            self.send(pk::login_ack(pk::LOGIN_ERR_IPBLOCK));
            return Flow::Continue;
        }
        let found = if lumeris_lib::login::plausible_username(&p.username) {
            srv.db.get_account(&p.username).await.unwrap_or_else(|e| {
                error!("get_account: {e}");
                None // a query error counts as a wrong password
            })
        } else {
            None
        };
        // The per-account limit keys on the row the DB matched, so case variants of a name
        // (case-insensitive lookup, ci() in the schema) share one counter.
        let keys =
            lumeris_lib::limiter::login_keys(self.peer_addr, found.as_ref().map(|a| a.account_id));
        let reserved = srv.login_failures.lock().unwrap().try_reserve(&keys);
        let account = found.filter(|a| {
            reserved
                && p.password
                    == lumeris_db::pg::password_challenge(
                        &a.password,
                        self.front_word,
                        self.back_word,
                    )
        });
        let Some(mut account) = account else {
            // Slows password guessing on one connection; the reply bytes are unchanged.
            tokio::time::sleep(BADPASS_DELAY).await;
            self.send(pk::login_ack(pk::LOGIN_ERR_BADPASS));
            return Flow::Continue;
        };
        srv.login_failures.lock().unwrap().release(&keys);
        let other = {
            let mut w = srv.world.lock().unwrap();
            match w.find_by_account_name(&account.username) {
                Some(o) if account.gm_level == 0 => {
                    w.sessions[&o].kick.notify_one();
                    Some(o)
                }
                _ => {
                    // A banned account is never attached to the session, so it cannot create or select chars.
                    if !account.banned {
                        let h = w.session(self.id).unwrap();
                        h.account = Some((account.account_id, account.username.clone()));
                        h.ip = self.peer_ip.clone();
                    }
                    None
                }
            }
        };
        match other {
            // the duplicate login is this very session: close it, no ALREADY ack
            Some(o) if o == self.id => return Flow::Close,
            Some(_) => {
                self.send(pk::login_ack(pk::LOGIN_ERR_ALREADY));
                return Flow::Continue;
            }
            None => {}
        }
        if account.banned {
            self.send(pk::login_ack(pk::LOGIN_ERR_BFALOCK));
            return Flow::Continue;
        }
        self.send(pk::login_ack(pk::LOGIN_OK));
        info!("{} logged in from {}", account.username, self.peer_ip);
        account.last_ip = Some(self.peer_ip.clone());
        account.mac_address = Some(p.mac);
        let rows = match srv.db.get_chars(account.account_id).await {
            Ok(r) => r,
            Err(e) => {
                // login-ack OK is already sent; no char list and no `write_account_login`
                error!("get_chars: {e}");
                self.account = Some(account);
                return Flow::Continue;
            }
        };
        let mut chars: Vec<CharSummary> = rows
            .into_iter()
            .map(|(mut c, inv)| {
                if let Some(inv) = inv {
                    c.equip_display = self.equip_of(&inv);
                }
                c
            })
            .collect();
        quest_fixup(&mut chars, now_local());
        account.player_names = Some(chars.iter().map(|c| format!("{},", c.name)).collect());
        if let Err(e) = srv.db.write_account_login(&account).await {
            error!("write_account_login: {e}");
        }
        self.account = Some(account);
        self.chars = chars;
        self.send_char_data();
        Flow::Continue
    }

    fn equip_of(&self, inventory: &[u8]) -> [u32; 14] {
        let items = &self.srv.items;
        // An unknown item id counts as an empty item (type NONE), not the dummy item.
        let hidden = |id| {
            items
                .get(id)
                .is_some_and(|d| hidden_in_char_equip(d.item_type))
        };
        blob::equip_display(inventory, now_ticks_utc(), hidden).unwrap_or_else(|e| {
            warn!("inventory blob: {e}");
            [0; 14]
        })
    }

    /// Sends the char list and the equipment shown on each char.
    fn send_char_data(&self) {
        self.send(pk::char_data(&self.chars));
        self.send(pk::char_equip(&self.chars));
    }

    /// C_CHAR_CREATE (0x00A0).
    async fn on_char_create(&mut self, data: &[u8]) -> Flow {
        let Some(p) = pk::parse_char_create(data) else {
            return Flow::Continue;
        };
        let Some(account_id) = self.account.as_ref().map(|a| a.account_id) else {
            return Flow::Continue;
        };
        let srv = self.srv.clone();
        if !hair_ok(p.race, p.gender, p.hair_style, p.hair_color) {
            let account = self.account.as_mut().unwrap();
            warn!("{}: invalid hair on char create, banning", account.username);
            account.banned = true;
            if let Err(e) = srv.db.write_account_login(account).await {
                error!("write_account_login (ban): {e}");
            }
            return Flow::Close;
        }
        // Only slots 0..=3 are accepted: the client neither shows nor deletes a char in slot 4 or above.
        if p.slot >= 4 {
            return Flow::Continue;
        }
        let result = if !name_ok(&p.name) {
            pk::CREATE_NAME_BADCHAR
        } else {
            match srv.db.char_name_exists(&p.name).await {
                Err(e) => {
                    error!("char_name_exists: {e}");
                    return Flow::Continue;
                }
                Ok(true) => pk::CREATE_NAME_CONFLICT,
                Ok(false) if self.chars.iter().any(|c| c.slot == p.slot) => pk::CREATE_ALREADY_SLOT,
                Ok(false) => {
                    // Unknown race/gender is rejected only here, after the name/slot checks; no reply.
                    let (Some(race), Some(gender)) =
                        (PcRace::from_u8(p.race), PcGender::from_u8(p.gender))
                    else {
                        return Flow::Continue;
                    };
                    let Some(start) = srv.cfg.start_status.get(&race) else {
                        return Flow::Continue;
                    };
                    let nc = NewChar {
                        account_id,
                        name: p.name.clone(),
                        slot: p.slot,
                        race: p.race,
                        gender: p.gender,
                        hair_style: p.hair_style as u16,
                        hair_color: p.hair_color,
                        face: p.face,
                        map_id: start.start_map,
                        x: start.x,
                        y: start.y,
                        str_: start.str_,
                        dex: start.dex,
                        int: start.int,
                        vit: start.vit,
                        agi: start.agi,
                        mag: start.mag,
                        start_items: Vec::new(),
                    };
                    let Some(inv) = self.start_inventory(race, gender) else {
                        return Flow::Continue;
                    };
                    match srv
                        .db
                        .create_char(&nc, &inv, &blob::encode_new_warehouse())
                        .await
                    {
                        Ok(char_id) => {
                            self.chars.push(CharSummary {
                                char_id,
                                account_id: nc.account_id,
                                name: nc.name,
                                slot: nc.slot,
                                race: nc.race,
                                gender: nc.gender,
                                hair_style: nc.hair_style,
                                hair_color: nc.hair_color,
                                wig: 0xFF,
                                face: nc.face,
                                map_id: nc.map_id,
                                level: 1,
                                job_level1: 1,
                                job_level2x: 1,
                                job_level2t: 1,
                                quest_remaining: NEW_CHAR_QUEST_POINTS,
                                equip_display: self.equip_of(&inv),
                                ..CharSummary::default()
                            });
                            pk::CREATE_OK
                        }
                        // UNIQUE(char.name) caught a concurrent create of the same name
                        Err(DbError::Sql(sqlx::Error::Database(e))) if e.is_unique_violation() => {
                            pk::CREATE_NAME_CONFLICT
                        }
                        Err(e) => {
                            error!("create_char: {e}");
                            return Flow::Continue;
                        }
                    }
                }
            }
        };
        self.send(pk::char_create_ack(result));
        self.send_char_data();
        Flow::Continue
    }

    /// Inventory blob of the configured start items.
    fn start_inventory(&self, race: PcRace, gender: PcGender) -> Option<Vec<u8>> {
        let items = &self.srv.items;
        let adds = self
            .srv
            .cfg
            .start_items
            .get(&(race, gender))
            .into_iter()
            .flatten()
            .map(|si| {
                let d = items.get_or_dummy(si.item_id);
                (si.slot, blob::new_item(d.id, d.durability, si.count as u16))
            });
        let kind = |id| match items.get(id).map(|d| d.item_type) {
            Some(ItemType::BULLET | ItemType::ARROW) => AddKind::BulletArrow,
            Some(ItemType::CARD | ItemType::THROW) => AddKind::CardThrow,
            _ => AddKind::Normal,
        };
        match blob::add_items(adds, kind) {
            Ok(list) => Some(blob::encode_inventory(&list)),
            Err(e) => {
                error!("start items for {race:?}/{gender:?}: {e}");
                None
            }
        }
    }

    /// C_CHAR_DELETE (0x00A5).
    async fn on_char_delete(&mut self, data: &[u8]) {
        let Some(p) = pk::parse_char_delete(data) else {
            return;
        };
        let Some(account) = &self.account else { return };
        let Some(i) = self.chars.iter().position(|c| c.slot == p.slot) else {
            return;
        };
        let result = if account.delete_password.to_lowercase() == p.delete_password.to_lowercase() {
            match self.srv.db.delete_char(self.chars[i].char_id).await {
                Ok(true) => {
                    self.chars.remove(i);
                    pk::DELETE_OK
                }
                // the row is already gone: no ack, the char stays listed
                Ok(false) => return,
                Err(e) => return error!("delete_char: {e}"),
            }
        } else {
            pk::DELETE_WRONG_PASSWORD
        };
        self.send(pk::char_delete_ack(result));
        self.send_char_data();
    }

    /// C_CHAR_SELECT (0x00A7).
    fn on_char_select(&mut self, data: &[u8]) {
        let Some(slot) = pk::parse_char_select(data) else {
            return;
        };
        if self.account.is_none() {
            return;
        }
        let Some(c) = self.chars.iter().find(|c| c.slot == slot).cloned() else {
            return;
        };
        self.send(pk::char_select_ack(c.map_id));
        self.srv
            .world
            .lock()
            .unwrap()
            .session(self.id)
            .unwrap()
            .selected = Some(c.clone());
        self.selected = Some(c);
    }

    /// C_REQUEST_MAP_SERVER (0x0032).
    fn on_request_map_server(&self) {
        let Some(c) = &self.selected else { return };
        let target = self
            .srv
            .world
            .lock()
            .unwrap()
            .map_server_for(c.map_id)
            .map(|s| (s.ip.clone(), s.port));
        match target {
            Some((ip, port)) => self.send(pk::send_to_map_server(1, &ip, port)),
            None => {
                warn!("no map server hosts map {}", c.map_id);
                self.send(pk::send_to_map_server(255, "127.0.0.001", 10000));
            }
        }
    }

    /// C_CHAR_STATUS (0x002A). The login server has no mail to send, so the mail list is omitted.
    async fn on_char_status(&mut self) {
        self.send(pk::id_only(pk::S_CHAR_STATUS_PRE));
        self.send(pk::char_status());
        social::send_friend_list(self).await;
        social::send_status_to_friends(self).await;
        self.send(pk::id_only(pk::S_FRIEND_LIST_END));
        social::send_gifts(self).await;
    }

    /// C_WRP_REQUEST (0x0172).
    /// The list is cached for WRP_CACHE_TTL, since the request needs no login.
    async fn on_wrp_request(&self) {
        let cached = self
            .srv
            .wrp_cache
            .lock()
            .unwrap()
            .as_ref()
            .filter(|(t, _)| t.elapsed() < WRP_CACHE_TTL)
            .map(|(_, p)| p.clone());
        if let Some(p) = cached {
            return self.send(p);
        }
        match self.srv.db.get_wrp_ranking().await {
            Ok(list) => {
                let p = pk::wrp_list(&list);
                *self.srv.wrp_cache.lock().unwrap() = Some((std::time::Instant::now(), p.clone()));
                self.send(p);
            }
            Err(e) => error!("get_wrp_ranking: {e}"),
        }
    }

    /// INTERN_LOGIN_REGISTER (0xFFF0) from a map server.
    fn on_intern_register(&mut self, data: &[u8]) -> Flow {
        if self.kind == Kind::Game {
            warn!("session {}: 0xFFF0 on a game connection", self.id);
            return Flow::Close;
        }
        let Some(r) = intern::parse_register(data) else {
            warn!("session {}: malformed 0xFFF0", self.id);
            return Flow::Close;
        };
        self.kind = Kind::Map;
        if r.password != self.srv.cfg.password {
            // security: a wrong password gets a refusal and the link closes. It is never registered, so its
            // disconnect cannot evict the maps of the real server.
            warn!("map server {}:{} sent a wrong password", r.host, r.port);
            self.send(intern::build_config_answer(false, &Default::default()));
            return Flow::Close;
        }
        self.map_auth = true;
        let n = self
            .srv
            .world
            .lock()
            .unwrap()
            .register_maps(self.id, &r.host, r.port, &r.maps);
        info!("{n} maps registered for MapServer:{}:{}", r.host, r.port);
        Flow::Continue
    }

    /// INTERN_LOGIN_REQUEST_CONFIG (0xFFF1).
    fn on_intern_request_config(&mut self, data: &[u8]) -> Flow {
        let Some(version) = intern::parse_request_config(data) else {
            warn!("session {}: malformed 0xFFF1", self.id);
            return Flow::Close;
        };
        if self.kind == Kind::Game {
            // not a map-server link: nothing sent, disconnect
            warn!("session {}: 0xFFF1 on a game connection", self.id);
            return Flow::Close;
        }
        if !self.map_auth {
            // no successful REGISTER: refuse and close, so the map server never waits for an answer
            self.send(intern::build_config_answer(false, &Default::default()));
            return Flow::Close;
        }
        if version != intern::VERSION_18 {
            // A different version is only logged; the login server's own protocol version never changes.
            warn!(
                "map server reports protocol version {version}, login is ECO18 ({})",
                intern::VERSION_18
            );
        }
        let stats = self
            .srv
            .cfg
            .start_status
            .iter()
            .map(|(race, s)| (*race as u8, *s))
            .collect();
        self.send(intern::build_config_answer(true, &stats));
        info!(
            "map server (session {}) is requesting configuration",
            self.id
        );
        Flow::Continue
    }

    /// Marks the session offline, tells friends (game clients only) and unregisters it.
    async fn on_disconnect(&mut self) {
        let is_map = {
            let mut w = self.srv.world.lock().unwrap();
            let h = w.session(self.id).unwrap();
            h.status = STATUS_OFFLINE;
            h.current_map = 0;
            h.is_map_server
        };
        if is_map {
            warn!("a map server has just disconnected (session {})", self.id);
        } else {
            social::send_status_to_friends(self).await;
            if let Some(a) = &self.account {
                info!("{} logged out", a.username);
            }
        }
        self.srv.world.lock().unwrap().remove_session(self.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn at(d: u32, h: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 1, d)
            .unwrap()
            .and_hms_opt(h, 0, 0)
            .unwrap()
    }

    #[test]
    fn quest_fixup_matches_expected() {
        let now = at(10, 12);
        let c = |t, q| CharSummary {
            quest_reset_time: Some(t),
            quest_remaining: q,
            ..Default::default()
        };
        let mut chars = vec![c(at(8, 0), 3), c(at(20, 0), 3), c(at(10, 11), 498)];
        quest_fixup(&mut chars, now);
        // 2.5 days late -> 3 + (2+1)*3 = 12; future -> unchanged; 1h late -> capped at 15
        assert_eq!(
            chars.iter().map(|c| c.quest_remaining).collect::<Vec<_>>(),
            [12, 3, 15]
        );
        assert!(chars.iter().all(|c| c.quest_reset_time == Some(at(20, 0))));
    }

    #[test]
    fn hair_and_name_rules() {
        assert!(hair_ok(0, 0, 9, 50));
        assert!(!hair_ok(0, 0, 14, 50));
        assert!(hair_ok(0, 1, 14, 52));
        assert!(!hair_ok(1, 0, 1, 8));
        assert!(hair_ok(1, 0, 1, 61));
        assert!(!hair_ok(2, 0, 1, 50));
        assert!(hair_ok(3, 0, 99, 99));
        assert!(hair_ok(7, 0, 1, 99)); // unknown race: any colour
        assert!(name_ok("Hero"));
        assert!(!name_ok(""));
        assert!(!name_ok(&"a".repeat(31)));
        assert!(!name_ok("a\tb"));
    }
}
