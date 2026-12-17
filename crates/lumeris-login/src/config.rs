//! The login server's XML config file under `Config/`.
//! Any error is fatal at startup; nothing in the file is silently skipped.
#![allow(dead_code)]

use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;

use anyhow::{Context, Result, anyhow, bail};
use encoding_rs::Encoding;
use roxmltree::Node;
use lumeris_db::model::{ContainerType, PcGender, PcRace};
pub use lumeris_lib::startup::StartupSetting;

const RACES: [PcRace; 4] = [PcRace::Emil, PcRace::Titania, PcRace::Dominion, PcRace::Dem];

/// One starting item of a new character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartItem {
    pub item_id: u32,
    pub slot: ContainerType,
    pub count: u8,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub db_host: String,
    /// PostgreSQL port. A config that says 3306 is used as written; set it to 5432.
    pub db_port: u16,
    pub db_user: String,
    pub db_pass: String,
    pub db_name: String,
    pub db_encoding: &'static Encoding,
    /// Shared secret map servers send in INTERN_LOGIN_REGISTER / request-config.
    pub password: String,
    pub log_level: i32,
    pub db_type: i32,
    /// Read but unused: no welcome message is sent at login.
    pub motd: Vec<String>,
    pub start_status: HashMap<PcRace, StartupSetting>,
    pub start_items: HashMap<(PcRace, PcGender), Vec<StartItem>>,
}

impl Default for Config {
    /// Defaults for absent tags; the DB encoding falls back to GBK.
    fn default() -> Self {
        Config {
            port: 0,
            db_host: String::new(),
            db_port: 5432, // PostgreSQL's port when <dbport> is absent
            db_user: String::new(),
            db_pass: String::new(),
            db_name: String::new(),
            db_encoding: encoding_rs::GBK,
            password: "lumeris".into(),
            log_level: 0,
            db_type: 0,
            motd: Vec::new(),
            start_status: HashMap::new(),
            start_items: HashMap::new(),
        }
    }
}

impl Config {
    /// Container overrides (XML stays the base): `LUMERIS_DB_*` and the map-link secret `LUMERIS_LINK_PASSWORD`.
    pub fn apply_env(&mut self, get: impl Fn(&str) -> Option<String>) -> Result<()> {
        use lumeris_lib::env::set;
        set(&get, "LUMERIS_DB_HOST", &mut self.db_host)?;
        set(&get, "LUMERIS_DB_PORT", &mut self.db_port)?;
        set(&get, "LUMERIS_DB_NAME", &mut self.db_name)?;
        set(&get, "LUMERIS_DB_USER", &mut self.db_user)?;
        set(&get, "LUMERIS_DB_PASSWORD", &mut self.db_pass)?;
        set(&get, "LUMERIS_LINK_PASSWORD", &mut self.password)?;
        Ok(())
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
    // The root element name is matched case-sensitively.
    if root.tag_name().name() != "LumerisLogin" {
        bail!("root element is <{}>, expected <LumerisLogin>", root.tag_name().name());
    }
    let mut c = Config::default();
    let mut version = None;
    for e in root.children().filter(Node::is_element) {
        let tag = e.tag_name().name().to_lowercase();
        let ctx = || format!("<{}>", e.tag_name().name());
        // Later duplicates of scalar tags overwrite earlier ones.
        match tag.as_str() {
            "dbtype" => c.db_type = num(e).with_context(ctx)?,
            "port" => c.port = num(e).with_context(ctx)?,
            "dbhost" => c.db_host = inner_text(e),
            "dbport" => c.db_port = num(e).with_context(ctx)?,
            "dbuser" => c.db_user = inner_text(e),
            "dbpass" => c.db_pass = inner_text(e),
            "dbname" => c.db_name = inner_text(e),
            "dbencoding" => {
                let label = inner_text(e);
                // WHATWG maps labels like "hz-gb-2312"/"iso-2022-kr" to the replacement encoding,
                // which would decode every DB/item*.csv to U+FFFD, so they are rejected.
                c.db_encoding = Encoding::for_label_no_replacement(label.trim().as_bytes())
                    .ok_or_else(|| anyhow!("unknown dbEncoding {label:?}"))?;
            }
            "password" => c.password = inner_text(e),
            "loglevel" => c.log_level = num(e).with_context(ctx)?,
            // every '\r' and ' ' removed, empty lines dropped.
            "motd" => c.motd.extend(
                inner_text(e).split('\n').map(|l| l.replace(['\r', ' '], "")).filter(|l| !l.is_empty()),
            ),
            "version" => version = Some(inner_text(e)),
            "startstatus" => {
                let race = race(e)?;
                let s = startup_setting(e).with_context(ctx)?;
                // A duplicate race is an error.
                if c.start_status.insert(race, s).is_some() {
                    bail!("duplicate <StartStatus race={race:?}>");
                }
            }
            "startitem" => {
                let key = (race(e)?, gender(e)?);
                let items = e
                    .children()
                    .filter(Node::is_element)
                    .map(start_item)
                    .collect::<Result<Vec<_>>>()
                    .with_context(ctx)?;
                // A duplicate race+gender is an error.
                if c.start_items.insert(key, items).is_some() {
                    bail!("duplicate <StartItem> for {key:?}");
                }
            }
            _ => {}
        }
    }
    // Only the one supported protocol version is accepted; a missing or unknown value is an error.
    // Surrounding whitespace is trimmed before matching.
    match version.as_deref().map(str::trim) {
        Some("ECO18") => {}
        v => bail!("<Version> must be ECO18, got {v:?}"),
    }
    // Only DBType 0 is accepted, and it is served by PostgreSQL; any other database type is rejected.
    if c.db_type != 0 {
        bail!("<DBType> {} not supported, only 0 (PostgreSQL)", c.db_type);
    }
    // Every race needs its start entries: a gap is a startup error instead of a failure at char create.
    for r in RACES {
        if !c.start_status.contains_key(&r) {
            bail!("missing <StartStatus> for {r:?}");
        }
        for g in [PcGender::Male, PcGender::Female] {
            if !c.start_items.contains_key(&(r, g)) {
                bail!("missing <StartItem> for {r:?} {g:?}");
            }
        }
    }
    Ok(c)
}

/// All descendant text concatenated. Whitespace-only text nodes are dropped, so `<Password> </Password>` is "".
fn inner_text(e: Node) -> String {
    e.descendants()
        .filter(Node::is_text)
        .filter_map(|n| n.text())
        .filter(|t| !t.chars().all(|c| matches!(c, ' ' | '\t' | '\r' | '\n')))
        .collect()
}

/// Numbers tolerate surrounding whitespace.
fn num<T: FromStr>(e: Node) -> Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let t = inner_text(e);
    t.trim().parse().with_context(|| format!("bad number {t:?}"))
}

fn attr<'a>(e: Node<'a, '_>, name: &str) -> Result<&'a str> {
    e.attribute(name).ok_or_else(|| anyhow!("<{}> missing {name} attribute", e.tag_name().name()))
}

// An unknown race, in `<StartStatus>` or `<StartItem>`, is a startup error.
fn race(e: Node) -> Result<PcRace> {
    let v = attr(e, "race")?;
    Ok(match v.to_uppercase().as_str() {
        "EMIL" => PcRace::Emil,
        "TITANIA" => PcRace::Titania,
        "DOMINION" => PcRace::Dominion,
        "DEM" => PcRace::Dem,
        _ => bail!("unknown race {v:?}"),
    })
}

// An unknown gender is a startup error.
fn gender(e: Node) -> Result<PcGender> {
    let v = attr(e, "gender")?;
    Ok(match v.to_uppercase().as_str() {
        "MALE" => PcGender::Male,
        "FEMALE" => PcGender::Female,
        _ => bail!("unknown gender {v:?}"),
    })
}

/// One `<StartStatus>` entry. Unknown child tags are ignored.
fn startup_setting(e: Node) -> Result<StartupSetting> {
    let mut s = StartupSetting::default();
    for k in e.children().filter(Node::is_element) {
        match k.tag_name().name().to_lowercase().as_str() {
            "str" => s.str_ = num(k)?,
            "dex" => s.dex = num(k)?,
            "int" => s.int = num(k)?,
            "vit" => s.vit = num(k)?,
            "agi" => s.agi = num(k)?,
            "mag" => s.mag = num(k)?,
            "startmap" => s.start_map = num(k)?,
            "startx" => s.x = num(k)?,
            "starty" => s.y = num(k)?,
            _ => {}
        }
    }
    Ok(s)
}

/// Every child element (whatever its name) is one item. Missing sub-tags
/// keep the defaults: item 0, slot OTHER_WAREHOUSE (enum value 0), count 0.
fn start_item(p: Node) -> Result<StartItem> {
    let mut it = StartItem { item_id: 0, slot: ContainerType::OtherWarehouse, count: 0 };
    for m in p.children().filter(Node::is_element) {
        match m.tag_name().name().to_lowercase().as_str() {
            "itemid" => it.item_id = num(m)?,
            "slot" => {
                // Slot names only; a numeric slot value is rejected.
                let t = inner_text(m);
                it.slot = ContainerType::from_name(&t.trim().to_uppercase())
                    .ok_or_else(|| anyhow!("unknown Slot {t:?}"))?;
            }
            "count" => it.count = num(m)?,
            _ => {}
        }
    }
    Ok(it)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// The game data directory is not tracked, so walk up from the crate to find it.
    fn real_xml_path() -> Option<PathBuf> {
        Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|d| d.join("run/Config/LumerisLogin.xml")).find(|p| p.exists())
    }

    /// The data directory's config file; `None` (test skipped) without the data.
    fn real_text() -> Option<String> {
        let Some(p) = real_xml_path() else {
            eprintln!("run/ missing: skipped");
            return None;
        };
        Some(std::fs::read_to_string(p).unwrap())
    }

    fn err(text: &str) -> String {
        format!("{:#}", parse(text).unwrap_err())
    }

    #[test]
    fn env_overrides() {
        let Some(real) = real_text() else { return };
        let mut c = parse(&real).unwrap();
        let env = |k: &str| {
            Some(match k {
                "LUMERIS_DB_HOST" => "postgres",
                "LUMERIS_DB_PORT" => "5432",
                "LUMERIS_DB_NAME" => "game",
                "LUMERIS_DB_USER" => "lumeris",
                "LUMERIS_DB_PASSWORD" => "dbsecret",
                "LUMERIS_LINK_PASSWORD" => "linksecret",
                _ => return None,
            }
            .to_owned())
        };
        c.apply_env(env).unwrap();
        assert_eq!((c.db_host.as_str(), c.db_port, c.db_name.as_str()), ("postgres", 5432, "game"));
        assert_eq!((c.db_user.as_str(), c.db_pass.as_str(), c.password.as_str()), ("lumeris", "dbsecret", "linksecret"));
        // unset variables keep the XML value
        let mut c = parse(&real).unwrap();
        c.apply_env(|_| None).unwrap();
        assert_eq!((c.db_host.as_str(), c.db_port, c.password.as_str()), ("127.0.0.1", 3306, "lumeris"));
        assert!(c.apply_env(|k| (k == "LUMERIS_DB_PORT").then(|| "x".into())).is_err());
    }

    /// The compose deployment's config file parses.
    #[test]
    fn docker_config() {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docker/config/LumerisLogin.xml");
        let c = load(p).unwrap();
        assert_eq!((c.port, c.db_port), (12001, 5432));

        // The 2014 starting kit: race tops, bottom and shoes, no gift box or sword.
        let ids = |r, g| c.start_items[&(r, g)].iter().map(|i| (i.slot, i.item_id)).collect::<Vec<_>>();
        use ContainerType::*;
        for (r, top, bottom) in
            [(PcRace::Emil, 60156400, 50240500), (PcRace::Titania, 60156401, 50240501), (PcRace::Dominion, 60156402, 50240502)]
        {
            for g in [PcGender::Male, PcGender::Female] {
                assert_eq!(ids(r, g), [(UpperBody, top), (LowerBody, bottom), (Shoes, 50240600)]);
            }
        }
        assert_eq!(
            ids(PcRace::Dem, PcGender::Male),
            [(FaceAcce, 50111700), (UpperBody, 50000900), (LowerBody, 50068500), (Shoes, 50060300)]
        );
        assert_eq!(
            ids(PcRace::Dem, PcGender::Female),
            [(FaceAcce, 50111700), (UpperBody, 50000950), (LowerBody, 50068550), (Shoes, 50060350)]
        );
    }

    #[test]
    fn real_file() {
        let Some(real) = real_text() else { return };
        let c = parse(&real).unwrap();
        assert_eq!(c.port, 12001);
        assert_eq!(c.db_host, "127.0.0.1");
        assert_eq!(c.db_port, 3306);
        assert_eq!(c.db_name, "lumeris");
        assert_eq!(c.db_user, "root");
        assert!(!c.db_pass.is_empty());
        assert_eq!(c.password, "lumeris");
        assert_eq!(c.log_level, 31);
        assert_eq!(c.db_type, 0);
        assert_eq!(c.db_encoding, encoding_rs::UTF_8);
        assert!(c.motd.is_empty());

        assert_eq!(c.start_status.len(), 4);
        assert_eq!(
            c.start_status[&PcRace::Emil],
            StartupSetting { str_: 8, dex: 3, int: 3, vit: 10, agi: 4, mag: 3, start_map: 30204000, x: 15, y: 16 }
        );
        assert_eq!(
            c.start_status[&PcRace::Dem],
            StartupSetting { str_: 5, dex: 5, int: 5, vit: 5, agi: 5, mag: 5, start_map: 30203003, x: 13, y: 15 }
        );
        assert_eq!(c.start_status[&PcRace::Titania].mag, 10);
        assert_eq!(c.start_status[&PcRace::Dominion].str_, 10);

        assert_eq!(c.start_items.len(), 8);
        let ids = |r, g| c.start_items[&(r, g)].iter().map(|i| (i.slot, i.item_id)).collect::<Vec<_>>();
        use ContainerType::*;
        assert_eq!(
            ids(PcRace::Emil, PcGender::Female),
            [(UpperBody, 50000055), (LowerBody, 50010300), (Shoes, 50060100), (Body, 10020114), (Body, 60010082)]
        );
        assert_eq!(
            ids(PcRace::Dem, PcGender::Male),
            [(FaceAcce, 50111700), (UpperBody, 50000950), (LowerBody, 50068550), (Shoes, 50060350)]
        );
        assert!(c.start_items.values().flatten().all(|i| i.count == 1));
    }

    const MIN: &str = r#"<LumerisLogin><Version>ECO18</Version>
      <StartStatus race="emil"><str>1</str></StartStatus>
      <StartStatus race="TITANIA"/><StartStatus race="Dominion"/><StartStatus race="Dem"/>
      <StartItem race="Emil" gender="male"><x><ItemID>5</ItemID><Slot>upper_body</Slot><Count>2</Count></x><Item/></StartItem>
      <StartItem race="Emil" gender="Female"/><StartItem race="Titania" gender="Male"/>
      <StartItem race="Titania" gender="Female"/><StartItem race="Dominion" gender="Male"/>
      <StartItem race="Dominion" gender="Female"/><StartItem race="DEM" gender="Male"/>
      <StartItem race="DEM" gender="Female"/>"#;

    fn min(extra: &str) -> String {
        format!("{MIN}{extra}</LumerisLogin>")
    }

    #[test]
    fn defaults_case_insensitivity_and_quirks() {
        let c = parse(&min("<DBPORT> 7 </DBPORT><Port>1</Port><port>2</port><motd>a b\r\n\n c</motd>")).unwrap();
        assert_eq!(c.password, "lumeris");
        assert_eq!(c.db_encoding, encoding_rs::GBK); // absent -> GBK
        assert_eq!(c.db_port, 7);
        assert_eq!(parse(&min("")).unwrap().db_port, 5432); // absent -> PostgreSQL default
        assert_eq!(c.port, 2); // later duplicate scalar wins
        assert_eq!(c.motd, ["ab", "c"]);
        assert_eq!(c.start_status[&PcRace::Emil].str_, 1);
        assert_eq!(
            c.start_items[&(PcRace::Emil, PcGender::Male)],
            [
                StartItem { item_id: 5, slot: ContainerType::UpperBody, count: 2 },
                StartItem { item_id: 0, slot: ContainerType::OtherWarehouse, count: 0 },
            ]
        );
        assert_eq!(parse(&min("<dbEncoding>Shift_JIS</dbEncoding>")).unwrap().db_encoding, encoding_rs::SHIFT_JIS);
        let c = parse(&min("<Password> \r\n </Password><dbpass> a <b/>b</dbpass>")).unwrap();
        assert_eq!(c.password, ""); // whitespace-only text node dropped
        assert_eq!(c.db_pass, " a b"); // inner whitespace in a non-blank node is kept
        assert!(parse(&min("").replace("<Version>ECO18</Version>", "<Version> ECO18\n</Version>")).is_ok());
    }

    #[test]
    fn errors() {
        assert!(err(&min("").replace("<StartStatus race=\"Dem\"/>", "")).contains("missing <StartStatus> for Dem"));
        assert!(err(&min("").replace("<StartItem race=\"DEM\" gender=\"Female\"/>", "")).contains("missing <StartItem>"));
        assert!(load("/nonexistent/LumerisLogin.xml").is_err());
        let Some(real) = real_text() else { return };
        let cases: &[(String, &str)] = &[
            (real.replace("ECO18", "ECO17"), "ECO18"),
            (real.replace("<Version>ECO18</Version>", ""), "ECO18"),
            (real.replace("<Port>12001</Port>", "<Port>x</Port>"), "<Port>"),
            (real.replace("<Port>12001</Port>", "<Port>70000</Port>"), "<Port>"),
            (real.replace("<StartX>13</StartX>", "<StartX>256</StartX>"), "bad number"),
            (real.replace("utf-8", "nope"), "dbEncoding"),
            (real.replace("utf-8", "hz-gb-2312"), "dbEncoding"),
            (real.replace("<DBType>0</DBType>", "<DBType>1</DBType>"), "DBType"),
            (real.replace("FACE_ACCE", "HAT"), "unknown Slot"),
            (real.replace("race=\"DEM\">", "race=\"Emil\">"), "duplicate <StartStatus"),
            (real.replace("race=\"Emil\" gender=\"Male\"", "race=\"Emil\" gender=\"Female\""), "duplicate <StartItem"),
            (real.replace("race=\"Titania\" gender=\"Male\"", "race=\"Elf\" gender=\"Male\""), "unknown race"),
            (real.replace("gender=\"Male\"", "gender=\"X\""), "unknown gender"),
            (real.replace("<StartStatus race=\"Emil\">", "<StartStatus>"), "missing race"),
            (real.replace("race=\"DEM\" gender=\"Female\"", "race=\"DEM\" gender=\"Male\""), "duplicate"),
            (real.replace("LumerisLogin>", "lumerislogin>"), "expected <LumerisLogin>"),
            (real.replace("</LumerisLogin>", ""), ""),
        ];
        for (text, want) in cases {
            let e = err(text);
            assert!(e.contains(want), "{want:?} not in {e:?}");
        }
    }
}
