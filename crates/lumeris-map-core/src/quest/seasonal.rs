//! Seasonal events: `Config/events.json` read at boot. Disabled events remove their NPCs from the NPC table before it
//! is installed; enabled events give maps a bgm, weather and sky. The crate has no JSON dependency, so a small parser
//! that keeps object order is below.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::OnceLock;

use lumeris_db::npc::NpcDb;

/// The applied result of `events.json`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SeasonalConfig {
    pub disabled_npcs: BTreeSet<u32>,
    /// map → (bgm, weather, sky)
    pub visuals: HashMap<u32, (u32, u8, u8)>,
}

static CONFIG: OnceLock<SeasonalConfig> = OnceLock::new();

/// Reads and applies the event file; a missing file only warns.
pub fn load(path: &Path) -> SeasonalConfig {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(_) => {
            tracing::warn!(
                "Event config not found at: {}. All event NPCs will be loaded.",
                path.display()
            );
            SeasonalConfig::default()
        }
    }
}

/// Installs the config read by `map_visuals`; false if one was already installed.
pub fn install(c: SeasonalConfig) -> bool {
    CONFIG.set(c).is_ok()
}

/// The seasonal (bgm, weather, sky) of `map`.
pub fn map_visuals(map: u32) -> (u32, u8, u8) {
    CONFIG
        .get()
        .and_then(|c| c.visuals.get(&map).copied())
        .unwrap_or_default()
}

impl SeasonalConfig {
    /// Removes the NPCs of disabled events; the rest of the NPC table keeps its order.
    pub fn apply_to_npcs(&self, npcs: &mut NpcDb) -> usize {
        let mut removed = 0;
        for &id in &self.disabled_npcs {
            if npcs.get(id).is_some() {
                npcs.remove(id);
                removed += 1;
            }
        }
        if removed > 0 {
            tracing::info!(
                "Seasonal Event system: removed {removed} disabled event NPCs from factory."
            );
        }
        removed
    }
}

fn weather(s: Option<&str>) -> u8 {
    match s.map(str::to_lowercase).as_deref() {
        Some("rain") => 1,
        Some("snow") => 2,
        _ => 0,
    }
}

fn sky(s: Option<&str>) -> u8 {
    match s.map(str::to_lowercase).as_deref() {
        Some("evening") => 1,
        Some("night") => 2,
        Some("cosmos") => 3,
        _ => 0,
    }
}

/// Parses the event file, then applies it. A syntax or type error applies nothing; an explicit JSON "null" NPC list
/// on a disabled event stops the apply loop there and keeps what was applied before it.
pub fn parse(text: &str) -> SeasonalConfig {
    let mut out = SeasonalConfig::default();
    let Some(entries) = Json::parse(text).and_then(|j| entries(&j)) else {
        tracing::error!("Failed to load event config");
        return out;
    };
    for (name, e) in entries {
        if !e.enabled {
            let Some(ids) = e.npc_ids else {
                tracing::error!(
                    "Failed to load event config: a required object is missing."
                );
                return out;
            };
            tracing::info!(
                "Seasonal Event [{name}] is DISABLED. {} NPCs will be hidden.",
                ids.len()
            );
            out.disabled_npcs.extend(ids);
        } else {
            tracing::info!("Seasonal Event [{name}] is ENABLED.");
            for m in e.bgm_maps.unwrap_or_default() {
                out.visuals.insert(
                    m,
                    (e.bgm, weather(e.weather.as_deref()), sky(e.sky.as_deref())),
                );
            }
        }
    }
    out
}

/// One event entry; `None` lists are explicit JSON "null" values.
struct Entry {
    enabled: bool,
    npc_ids: Option<Vec<u32>>,
    bgm: u32,
    bgm_maps: Option<Vec<u32>>,
    weather: Option<String>,
    sky: Option<String>,
}

/// Binds the event entries: keys match case-insensitively; a wrong type is an error (`None`).
fn entries(j: &Json) -> Option<Vec<(String, Entry)>> {
    let Json::Obj(root) = j else { return None };
    let events = match field(root, "events") {
        None | Some(Json::Null) => return Some(Vec::new()),
        Some(Json::Obj(e)) => e,
        Some(_) => return None,
    };
    events
        .iter()
        .map(|(name, v)| {
            let Json::Obj(o) = v else { return None };
            let list = |k: &str| -> Option<Option<Vec<u32>>> {
                match field(o, k) {
                    None => Some(Some(Vec::new())),
                    Some(Json::Null) => Some(None),
                    Some(Json::Arr(a)) => a
                        .iter()
                        .map(|x| x.as_u32())
                        .collect::<Option<Vec<_>>>()
                        .map(Some),
                    Some(_) => None,
                }
            };
            let string = |k: &str, default: &str| -> Option<Option<String>> {
                match field(o, k) {
                    None => Some(Some(default.to_owned())),
                    Some(Json::Null) => Some(None),
                    Some(Json::Str(s)) => Some(Some(s.clone())),
                    Some(_) => None,
                }
            };
            let enabled = match field(o, "enabled") {
                None => false,
                Some(Json::Bool(b)) => *b,
                Some(_) => return None,
            };
            let bgm = match field(o, "bgm") {
                None => 0,
                Some(x) => x.as_u32()?,
            };
            let e = Entry {
                enabled,
                npc_ids: list("npcIds")?,
                bgm,
                bgm_maps: list("bgmMaps")?,
                weather: string("weather", "None")?,
                sky: string("sky", "Default")?,
            };
            Some((name.clone(), e))
        })
        .collect()
}

fn field<'a>(o: &'a [(String, Json)], k: &str) -> Option<&'a Json> {
    o.iter()
        .rev()
        .find(|(n, _)| n.eq_ignore_ascii_case(k))
        .map(|(_, v)| v)
}

/// Minimal JSON value; objects keep their key order (events apply in document order).
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn as_u32(&self) -> Option<u32> {
        match self {
            Json::Num(n) if n.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(n) => {
                Some(*n as u32)
            }
            _ => None,
        }
    }

    fn parse(s: &str) -> Option<Json> {
        let mut p = Parser {
            b: s.as_bytes(),
            i: 0,
            depth: 0,
        };
        let v = p.value()?;
        p.ws();
        (p.i == p.b.len()).then_some(v)
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
    depth: u32,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.b.get(self.i).is_some_and(u8::is_ascii_whitespace) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        let hit = self.b.get(self.i) == Some(&c);
        if hit {
            self.i += 1;
        }
        hit
    }

    fn lit(&mut self, word: &str, v: Json) -> Option<Json> {
        self.b[self.i..].starts_with(word.as_bytes()).then(|| {
            self.i += word.len();
            v
        })
    }

    fn value(&mut self) -> Option<Json> {
        self.ws();
        // bounded nesting: a hostile file cannot overflow the stack
        if self.depth > 64 {
            return None;
        }
        match *self.b.get(self.i)? {
            b'n' => self.lit("null", Json::Null),
            b't' => self.lit("true", Json::Bool(true)),
            b'f' => self.lit("false", Json::Bool(false)),
            b'"' => self.string().map(Json::Str),
            b'[' => {
                self.i += 1;
                self.depth += 1;
                let mut a = Vec::new();
                if !self.eat(b']') {
                    loop {
                        a.push(self.value()?);
                        if self.eat(b']') {
                            break;
                        }
                        if !self.eat(b',') {
                            return None;
                        }
                    }
                }
                self.depth -= 1;
                Some(Json::Arr(a))
            }
            b'{' => {
                self.i += 1;
                self.depth += 1;
                let mut o = Vec::new();
                if !self.eat(b'}') {
                    loop {
                        self.ws();
                        let k = self.string()?;
                        if !self.eat(b':') {
                            return None;
                        }
                        o.push((k, self.value()?));
                        if self.eat(b'}') {
                            break;
                        }
                        if !self.eat(b',') {
                            return None;
                        }
                    }
                }
                self.depth -= 1;
                Some(Json::Obj(o))
            }
            _ => {
                let start = self.i;
                while self
                    .b
                    .get(self.i)
                    .is_some_and(|c| c.is_ascii_digit() || b"+-.eE".contains(c))
                {
                    self.i += 1;
                }
                std::str::from_utf8(&self.b[start..self.i])
                    .ok()?
                    .parse()
                    .ok()
                    .map(Json::Num)
            }
        }
    }

    fn string(&mut self) -> Option<String> {
        if self.b.get(self.i) != Some(&b'"') {
            return None;
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            let c = *self.b.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return Some(out),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'"' | b'\\' | b'/' => out.push(e as char),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.b.get(self.i..self.i + 4)?).ok()?;
                            self.i += 4;
                            out.push(
                                char::from_u32(u32::from_str_radix(hex, 16).ok()?)
                                    .unwrap_or('\u{FFFD}'),
                            );
                        }
                        _ => return None,
                    }
                }
                _ => {
                    // copy the raw UTF-8 run up to the next quote or escape
                    let start = self.i - 1;
                    while self.b.get(self.i).is_some_and(|&c| c != b'"' && c != b'\\') {
                        self.i += 1;
                    }
                    out.push_str(std::str::from_utf8(&self.b[start..self.i]).ok()?);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_in_document_order() {
        let c = parse(
            r#"{"events": {
                "xmas": {"enabled": true, "bgm": 1100, "bgmMaps": [10023000, 10024000], "weather": "SNOW", "sky": "night"},
                "halloween": {"enabled": false, "npcIds": [11000002, 11000003]},
                "late": {"enabled": true, "bgm": 7, "bgmMaps": [10024000], "weather": "storm"},
                "nokey": {"npcIds": [11000009]}
            }}"#,
        );
        assert_eq!(c.visuals.get(&10023000), Some(&(1100, 2, 2)));
        // a later event overwrites an earlier one; unknown strings map to 0
        assert_eq!(c.visuals.get(&10024000), Some(&(7, 0, 0)));
        // a missing `enabled` is false
        assert_eq!(
            c.disabled_npcs.iter().copied().collect::<Vec<_>>(),
            [11000002, 11000003, 11000009]
        );
    }

    #[test]
    fn syntax_or_type_error_applies_nothing() {
        assert_eq!(
            parse(r#"{"events": {"a": {"enabled": false, "npcIds": [1]},}"#),
            SeasonalConfig::default()
        );
        assert_eq!(
            parse(
                r#"{"events": {"a": {"enabled": false, "npcIds": [1]}, "b": {"enabled": "yes"}}}"#
            ),
            SeasonalConfig::default()
        );
    }

    #[test]
    fn null_list_stops_the_loop_after_earlier_entries() {
        let c = parse(
            r#"{"events": {"a": {"enabled": false, "npcIds": [1]}, "b": {"enabled": false, "npcIds": null}, "c": {"enabled": false, "npcIds": [3]}}}"#,
        );
        assert_eq!(c.disabled_npcs.into_iter().collect::<Vec<_>>(), [1]);
    }

    #[test]
    fn deep_nesting_is_refused() {
        let s = "[".repeat(10_000);
        assert_eq!(Json::parse(&s), None);
    }
}
