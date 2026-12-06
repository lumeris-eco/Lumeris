//! Environment overrides for config-file values (container deployments): the XML file is the base, a set variable wins.

use std::str::FromStr;

/// A variable whose value does not parse; the value itself is left out (it may be a password).
#[derive(Debug, thiserror::Error)]
#[error("environment variable {0} has an invalid value")]
pub struct EnvError(pub &'static str);

/// The process environment; an empty variable counts as unset.
pub fn process(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// Sets `*slot` from `get(name)` when it returns a value.
pub fn set<T: FromStr>(get: &impl Fn(&str) -> Option<String>, name: &'static str, slot: &mut T) -> Result<(), EnvError> {
    if let Some(v) = get(name) {
        *slot = v.parse().map_err(|_| EnvError(name))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_overrides_only_when_present() {
        let get = |k: &str| (k == "P").then(|| "5432".to_owned());
        let (mut p, mut q) = (1u16, 2u16);
        set(&get, "P", &mut p).unwrap();
        set(&get, "Q", &mut q).unwrap();
        assert_eq!((p, q), (5432, 2));
        let bad = |_: &str| Some("x".to_owned());
        assert_eq!(set(&bad, "P", &mut p).unwrap_err().to_string(), "environment variable P has an invalid value");
    }
}
