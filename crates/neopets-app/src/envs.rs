//! The environment variables (this build's test switches, NEOPETS_* and others), read from the
//! system once, at the first look-up: after that a look-up searches a table instead of asking
//! Windows (about 155 ns a look-up on the user's PC, measured 2026-12-13, and some systems looked
//! up a switch for every world part every frame). Nothing in the game sets a variable, so the
//! environment cannot change while it runs. Same signatures as `std::env::var` and `var_os`.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::sync::OnceLock;

fn table() -> &'static HashMap<OsString, OsString> {
    static TABLE: OnceLock<HashMap<OsString, OsString>> = OnceLock::new();
    TABLE.get_or_init(|| std::env::vars_os().map(|(k, v)| (upper(&k), v)).collect())
}

/// Windows compares variable names without case, so the table keeps them in capitals.
fn upper(k: &OsStr) -> OsString {
    if cfg!(windows) { k.to_string_lossy().to_ascii_uppercase().into() } else { k.to_os_string() }
}

/// `std::env::var_os`, from the table.
pub fn var_os<K: AsRef<OsStr>>(key: K) -> Option<OsString> {
    let k = key.as_ref();
    if let Some(v) = table().get(k) {
        return Some(v.clone());
    }
    // A name written with small letters (never in this code) is looked up in capitals.
    if cfg!(windows) && k.to_string_lossy().bytes().any(|b| b.is_ascii_lowercase()) {
        return table().get(&upper(k)).cloned();
    }
    None
}

/// `std::env::var`, from the table.
pub fn var<K: AsRef<OsStr>>(key: K) -> Result<String, std::env::VarError> {
    match var_os(key) {
        Some(v) => v.into_string().map_err(std::env::VarError::NotUnicode),
        None => Err(std::env::VarError::NotPresent),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_table_answers_as_the_system_does() {
        for (k, v) in std::env::vars_os() {
            assert_eq!(super::var_os(&k), Some(v), "{k:?}");
        }
        assert_eq!(super::var_os("NEOPETS_NO_SUCH_SWITCH_EVER"), None);
        assert!(matches!(super::var("NEOPETS_NO_SUCH_SWITCH_EVER"), Err(std::env::VarError::NotPresent)));
        if let Some((k, v)) = std::env::vars().find(|(k, _)| k.bytes().any(|b| b.is_ascii_uppercase())) {
            assert_eq!(super::var(k.to_ascii_lowercase()).ok(), if cfg!(windows) { Some(v) } else { None });
        }
    }
}
