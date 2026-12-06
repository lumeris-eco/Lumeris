//! Localization: the server message tables of each language and the selected language. A message a language does
//! not assign is `None`; callers that format it treat `None` as an error that aborts the handler, callers that pass
//! it unformatted use `.unwrap_or("")`.

use std::fmt::Display;
use std::sync::OnceLock;

mod strings;

pub use strings::{CHINESE, ENGLISH, JAPANESE, Strings, TCHINESE};

static CURRENT: OnceLock<&'static Strings> = OnceLock::new();

/// Looks up a language by its exact, case-sensitive name. Unknown names are fatal at startup.
pub fn by_name(name: &str) -> Option<&'static Strings> {
    match name {
        "English" => Some(&ENGLISH),
        "Japanese" => Some(&JAPANESE),
        "Chinese" => Some(&CHINESE),
        "TChinese" => Some(&TCHINESE),
        _ => None,
    }
}

/// Sets the process language once; false if a language was already set.
pub fn set_language(s: &'static Strings) -> bool {
    CURRENT.set(s).is_ok()
}

/// The message table of the current language (English until `set_language`).
pub fn strings() -> &'static Strings {
    CURRENT.get().copied().unwrap_or(&ENGLISH)
}

/// Formats a language as `local_name(english_name)`.
pub fn describe(s: &Strings) -> String {
    format!("{}({})", s.local_name, s.english_name)
}

/// Fills the `{n}` placeholders of these tables: `{{`/`}}` escape a brace; an index past `args`, a malformed index or
/// a lone `}` gives `None`. Format specs after `:` or `,` are not used by the tables and are ignored.
pub fn fmt_net(tpl: &str, args: &[&dyn Display]) -> Option<String> {
    let mut out = String::with_capacity(tpl.len() + 16);
    let mut it = tpl.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '{' if it.peek() == Some(&'{') => {
                it.next();
                out.push('{');
            }
            '}' if it.peek() == Some(&'}') => {
                it.next();
                out.push('}');
            }
            '{' => {
                let mut spec = String::new();
                for d in it.by_ref() {
                    if d == '}' {
                        break;
                    }
                    spec.push(d);
                }
                let idx = spec.split([':', ',']).next()?.trim().parse::<usize>().ok()?;
                out.push_str(&args.get(idx)?.to_string());
            }
            '}' => return None,
            _ => out.push(c),
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unassigned_fields_match_server_core_7() {
        assert_eq!(ENGLISH.shop_open, None);
        assert!(ENGLISH.partner_recovered.is_some());
        assert_eq!(JAPANESE.partner_recovered, None);
        assert!(CHINESE.shop_open.is_some());
        assert_eq!(ENGLISH.new_client, Some("New client from: {0}"));
        assert_eq!(ENGLISH.atcommand_online_player_info, Some("Online Player:"));
        assert!(by_name("english").is_none());
        assert_eq!(describe(&ENGLISH), "English(English)");
    }

    #[test]
    fn net_format() {
        assert_eq!(fmt_net("a{0}b{1}{{x}}", &[&1, &"z"]).as_deref(), Some("a1bz{x}"));
        assert_eq!(fmt_net("{1}", &[&1]), None);
    }
}
