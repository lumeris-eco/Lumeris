//! The validation server's XML config file. Any error is fatal, as in the login server, instead of silently skipping
//! the rest of the file.

use std::path::Path;
use std::str::FromStr;

use anyhow::{Context, Result, anyhow, bail};
use roxmltree::Node;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub db_host: String,
    /// PostgreSQL port. A config that says 3306 is used as written; set it to 5432.
    pub db_port: u16,
    pub db_user: String,
    pub db_pass: String,
    pub db_name: String,
    pub log_level: i32,
    pub server_name: String,
    /// `host:port` of the login server, sent four times in the server list.
    pub server_ip: String,
    pub client_version_lock: bool,
    /// Upper-case 12-hex-char client fingerprints; empty = any version.
    pub client_version_whitelist: Vec<String>,
    pub server_close: bool,
    pub map_server_host: String,
    pub map_server_port: u16,
    pub map_server_check: bool,
}

impl Default for Config {
    /// Default of every field.
    fn default() -> Self {
        Config {
            port: 0,
            db_host: String::new(),
            db_port: 5432, // PostgreSQL's port when <dbport> is absent
            db_user: String::new(),
            db_pass: String::new(),
            db_name: String::new(),
            log_level: 0,
            server_name: String::new(),
            server_ip: String::new(),
            client_version_lock: false,
            client_version_whitelist: Vec::new(),
            server_close: false,
            map_server_host: "127.0.0.1".into(),
            map_server_port: 12002,
            map_server_check: true,
        }
    }
}

impl Config {
    /// True when the version lock is off, the whitelist is empty or `version` is listed. `None` = the client never
    /// sent send-version.
    pub fn is_client_version_allowed(&self, version: Option<&str>) -> bool {
        if !self.client_version_lock || self.client_version_whitelist.is_empty() {
            return true;
        }
        version.is_some_and(|v| self.client_version_whitelist.contains(&v.trim().to_uppercase()))
    }

    /// The IP string of the server list: "T" and four comma-separated copies of `server_ip`.
    pub fn server_list_ip(&self) -> String {
        let ip = &self.server_ip;
        format!("T{ip},{ip},{ip},{ip}")
    }
}

impl Config {
    /// Container overrides (XML stays the base): `LUMERIS_DB_*`, and `LUMERIS_PUBLIC_HOST` replaces the host part of
    /// `<ServerIP>` (the address the client is sent to; its port is kept).
    pub fn apply_env(&mut self, get: impl Fn(&str) -> Option<String>) -> Result<()> {
        use lumeris_lib::env::set;
        set(&get, "LUMERIS_DB_HOST", &mut self.db_host)?;
        set(&get, "LUMERIS_DB_PORT", &mut self.db_port)?;
        set(&get, "LUMERIS_DB_NAME", &mut self.db_name)?;
        set(&get, "LUMERIS_DB_USER", &mut self.db_user)?;
        set(&get, "LUMERIS_DB_PASSWORD", &mut self.db_pass)?;
        set(&get, "LUMERIS_MAP_HOST", &mut self.map_server_host)?;
        if let Some(host) = get("LUMERIS_PUBLIC_HOST") {
            self.server_ip = match self.server_ip.rsplit_once(':') {
                Some((_, port)) => format!("{host}:{port}"),
                None => host,
            };
        }
        check_lengths(self)
    }
}

pub fn load(path: impl AsRef<Path>) -> Result<Config> {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    parse(&text).with_context(|| format!("parsing {}", path.display()))
}

pub fn parse(text: &str) -> Result<Config> {
    let doc = roxmltree::Document::parse(text.trim_start_matches('\u{feff}'))?;
    let root = doc.root_element();
    // the root element name is matched case-sensitively
    if root.tag_name().name() != "LumerisValidation" {
        bail!("root element is <{}>, expected <LumerisValidation>", root.tag_name().name());
    }
    let mut c = Config::default();
    let mut db_type = 0;
    // <Password>, <Version> and <dbEncoding> are accepted but this server never uses them.
    for e in root.children().filter(Node::is_element) {
        let ctx = || format!("<{}>", e.tag_name().name());
        match e.tag_name().name().to_lowercase().as_str() {
            "dbtype" => db_type = num(e).with_context(ctx)?,
            "port" => c.port = num(e).with_context(ctx)?,
            "dbhost" => c.db_host = inner_text(e),
            "dbport" => c.db_port = num(e).with_context(ctx)?,
            "dbuser" => c.db_user = inner_text(e),
            "dbpass" => c.db_pass = inner_text(e),
            "dbname" => c.db_name = inner_text(e),
            "loglevel" => c.log_level = num(e).with_context(ctx)?,
            // "All" or blank = accept all; else a comma list, trimmed and upper-cased.
            "clientgameversion" => {
                let t = inner_text(e);
                c.client_version_whitelist = if t == "All" || t.trim().is_empty() {
                    Vec::new()
                } else {
                    t.split(',').map(|v| v.trim().to_uppercase()).filter(|v| !v.is_empty()).collect()
                };
            }
            // security: a typo in the version-lock switch is fatal instead of silently leaving the lock off.
            "clientversionlock" => c.client_version_lock = boolean(e).with_context(ctx)?,
            "servername" => c.server_name = inner_text(e),
            "serverip" => c.server_ip = inner_text(e),
            "serverclose" => c.server_close = boolean(e).with_context(ctx)?,
            "mapserverhost" => c.map_server_host = inner_text(e),
            "mapserverport" => c.map_server_port = num(e).with_context(ctx)?,
            "mapservercheck" => c.map_server_check = boolean(e).with_context(ctx)?,
            _ => {}
        }
    }
    // only DBType 0 is supported, served by PostgreSQL.
    if db_type != 0 {
        bail!("<DBType> {db_type} not supported, only 0 (PostgreSQL)");
    }
    check_lengths(&c)?;
    Ok(c)
}

/// S_SERVER_LST_SEND stores each length in one byte; a longer string would desync the packet.
fn check_lengths(c: &Config) -> Result<()> {
    if c.server_name.len() + 1 > 255 {
        bail!("<ServerName> is longer than 254 bytes");
    }
    if c.server_list_ip().len() + 1 > 255 {
        bail!("<ServerIP> is too long: \"T\" + 4 copies + 3 commas must fit in 254 bytes");
    }
    Ok(())
}

/// Text of the element and its descendants; whitespace-only text nodes are dropped.
fn inner_text(e: Node) -> String {
    e.descendants()
        .filter(Node::is_text)
        .filter_map(|n| n.text())
        .filter(|t| !t.chars().all(|c| matches!(c, ' ' | '\t' | '\r' | '\n')))
        .collect()
}

/// Parses a number; surrounding whitespace is allowed.
fn num<T: FromStr>(e: Node) -> Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let t = inner_text(e);
    t.trim().parse().with_context(|| format!("bad number {t:?}"))
}

/// "true"/"false", any case, surrounding whitespace allowed.
fn boolean(e: Node) -> Result<bool> {
    let t = inner_text(e);
    match t.trim().to_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(anyhow!("bad boolean {t:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// The shipped data directory is not checked in, so look for it from the crate upward; `None` = skip.
    fn real_xml_path() -> Option<PathBuf> {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .map(|d| d.join("run/Config/LumerisValidation.xml"))
            .find(|p| p.exists())
    }

    fn doc(body: &str) -> String {
        format!("<LumerisValidation>{body}</LumerisValidation>")
    }

    #[test]
    fn real_file() {
        let Some(path) = real_xml_path() else { return eprintln!("run/ missing: skipped") };
        let c = parse(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(c.port, 12000);
        assert_eq!((c.db_host.as_str(), c.db_port, c.db_name.as_str()), ("127.0.0.1", 3306, "lumeris"));
        assert_eq!(c.log_level, 31);
        assert_eq!((c.server_name.is_empty(), c.server_ip.as_str()), (false, "127.0.0.1:12001"));
        assert!(!c.server_close && c.map_server_check && !c.client_version_lock);
        assert_eq!((c.map_server_host.as_str(), c.map_server_port), ("127.0.0.1", 12002));
        assert!(c.client_version_whitelist.is_empty());
        assert_eq!(c.server_list_ip(), "T127.0.0.1:12001,127.0.0.1:12001,127.0.0.1:12001,127.0.0.1:12001");
    }

    #[test]
    fn env_overrides() {
        let base = || parse(&doc("<dbhost>127.0.0.1</dbhost><dbport>5440</dbport><ServerIP>127.0.0.1:12001</ServerIP>")).unwrap();
        let mut c = base();
        let env = |k: &str| {
            Some(match k {
                "LUMERIS_DB_HOST" => "postgres",
                "LUMERIS_DB_PORT" => "5432",
                "LUMERIS_DB_NAME" => "game",
                "LUMERIS_DB_USER" => "lumeris",
                "LUMERIS_DB_PASSWORD" => "dbsecret",
                "LUMERIS_PUBLIC_HOST" => "10.211.55.2",
                "LUMERIS_MAP_HOST" => "127.0.0.1",
                _ => return None,
            }
            .to_owned())
        };
        c.apply_env(env).unwrap();
        assert_eq!((c.db_host.as_str(), c.db_port, c.db_name.as_str()), ("postgres", 5432, "game"));
        assert_eq!((c.db_user.as_str(), c.db_pass.as_str()), ("lumeris", "dbsecret"));
        assert_eq!(c.server_ip, "10.211.55.2:12001");
        assert_eq!(c.map_server_host, "127.0.0.1");
        // unset variables keep the XML value
        let mut c = base();
        c.apply_env(|_| None).unwrap();
        assert_eq!((c.db_host.as_str(), c.db_port, c.server_ip.as_str()), ("127.0.0.1", 5440, "127.0.0.1:12001"));
        // the length limit still holds after the override
        assert!(base().apply_env(|k| (k == "LUMERIS_PUBLIC_HOST").then(|| "1".repeat(60))).is_err());
        assert!(base().apply_env(|k| (k == "LUMERIS_DB_PORT").then(|| "x".into())).is_err());
    }

    /// The compose deployment's config file parses.
    #[test]
    fn docker_config() {
        let c = load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docker/config/LumerisValidation.xml")).unwrap();
        assert_eq!((c.port, c.db_port, c.map_server_host.as_str()), (12000, 5432, "map"));
    }

    #[test]
    fn defaults_and_whitelist() {
        let c = parse(&doc("")).unwrap();
        assert_eq!((c.db_port, c.map_server_port, c.map_server_check), (5432, 12002, true));
        assert!(c.is_client_version_allowed(None));

        let c = parse(&doc("<ClientVersionLock> TRUE </ClientVersionLock><clientgameversion>03e8015f3771, 042109AA1B31,</clientgameversion>")).unwrap();
        assert_eq!(c.client_version_whitelist, ["03E8015F3771", "042109AA1B31"]);
        assert!(c.is_client_version_allowed(Some("03e8015f3771")));
        assert!(!c.is_client_version_allowed(Some("000000000000")));
        assert!(!c.is_client_version_allowed(None));
        // lock on, empty whitelist: anything goes
        let c = parse(&doc("<clientversionlock>True</clientversionlock><clientgameversion>All</clientgameversion>")).unwrap();
        assert!(c.is_client_version_allowed(None));
        // lock off: whitelist kept but ignored
        let c = parse(&doc("<clientversionlock>False</clientversionlock><clientgameversion>AA</clientgameversion>")).unwrap();
        assert!(c.is_client_version_allowed(Some("BB")));
    }

    #[test]
    fn errors() {
        for (body, want) in [
            ("<Port>x</Port>", "<Port>"),
            ("<ServerClose>yes</ServerClose>", "<ServerClose>"),
            ("<clientversionlock>on</clientversionlock>", "clientversionlock"),
            ("<DBType>1</DBType>", "DBType"),
        ] {
            let e = format!("{:#}", parse(&doc(body)).unwrap_err());
            assert!(e.contains(want), "{want:?} not in {e:?}");
        }
        assert!(parse(&doc(&format!("<ServerName>{}</ServerName>", "a".repeat(255)))).is_err());
        assert!(parse(&doc(&format!("<ServerName>{}</ServerName>", "a".repeat(254)))).is_ok());
        // "T" + 4 * 63 + 3 commas = 256 bytes; 62 fits
        assert!(parse(&doc(&format!("<ServerIP>{}</ServerIP>", "1".repeat(63)))).is_err());
        assert!(parse(&doc(&format!("<ServerIP>{}</ServerIP>", "1".repeat(62)))).is_ok());
        assert!(parse("<lumerisvalidation/>").is_err());
    }
}
