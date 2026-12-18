//! Cryolite3D's environment variables, read in one place.
//!
//! Every variable is `CRYOLITE3D_<NAME>`.

use std::ffi::OsString;

/// The prefix.
pub const PREFIX: &str = "CRYOLITE3D_";

/// `CRYOLITE3D_<name>`. `name` is the part after the prefix, e.g. `"RECOVERY_DIR"`.
pub fn var_os(name: &str) -> Option<OsString> {
    lookup(name, |k| std::env::var_os(k))
}

/// [`var_os`] as UTF-8; a value that is not valid UTF-8 counts as unset.
pub fn var(name: &str) -> Option<String> {
    var_os(name).and_then(|v| v.into_string().ok())
}

fn lookup(name: &str, get: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    get(&format!("{PREFIX}{name}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let m: HashMap<String, OsString> = pairs.iter().map(|(k, v)| ((*k).to_string(), OsString::from(*v))).collect();
        move |k| m.get(k).cloned()
    }

    #[test]
    fn the_prefixed_variable_is_read() {
        let get = env(&[("CRYOLITE3D_RECOVERY_DIR", "/new")]);
        assert_eq!(lookup("RECOVERY_DIR", get), Some(OsString::from("/new")));
    }

    #[test]
    fn the_pre_rename_prefix_is_not_read() {
        let get = env(&[("SOLVECRAFT_CONTROL_PORT", "4000")]);
        assert_eq!(lookup("CONTROL_PORT", get), None);
    }

    /// Cryolite3D does not read SolidCraft's environment. A SolidCraft install can keep
    /// `SOLIDCRAFT_CONFIG_DIR` and `SOLIDCRAFT_RECOVERY_DIR` set; this process ignores them.
    #[test]
    fn solidcraft_environment_is_not_read() {
        let get = env(&[("SOLIDCRAFT_CONFIG_DIR", "/sentinel"), ("SOLIDCRAFT_SETTINGS_DIR", "/sentinel"), ("SOLIDCRAFT_RECOVERY_DIR", "/old")]);
        assert_eq!(lookup("CONFIG_DIR", &get), None);
        assert_eq!(lookup("SETTINGS_DIR", &get), None);
        assert_eq!(lookup("RECOVERY_DIR", &get), None);
        let own = env(&[("CRYOLITE3D_CONFIG_DIR", "/cryolite"), ("SOLIDCRAFT_CONFIG_DIR", "/sentinel")]);
        assert_eq!(lookup("CONFIG_DIR", own), Some(OsString::from("/cryolite")));
    }

    #[test]
    fn unset_is_none() {
        assert_eq!(lookup("WAYLAND", env(&[("OTHER", "1")])), None);
    }
}
