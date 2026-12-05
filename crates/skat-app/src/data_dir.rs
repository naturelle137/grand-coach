// SPDX-License-Identifier: EUPL-1.2

//! The default local data directory shared by all frontends, so that
//! recordings and the learning history written by one frontend are found
//! by the other without conversion.

use std::path::PathBuf;

/// File name of the learning history inside the data directory.
pub const HISTORY_FILE: &str = "learning-history.json";

/// The default data directory: `GRAND_COACH_DATA` if set; on Windows
/// `%APPDATA%\Grand-Coach`; elsewhere `$XDG_DATA_HOME/grand-coach` or
/// `~/.local/share/grand-coach`. `None` if none can be determined; the
/// history then stays in memory.
pub fn data_dir() -> Option<PathBuf> {
    resolve(
        |name| std::env::var_os(name).filter(|v| !v.is_empty()),
        cfg!(windows),
    )
}

fn resolve(var: impl Fn(&str) -> Option<std::ffi::OsString>, windows: bool) -> Option<PathBuf> {
    if let Some(dir) = var("GRAND_COACH_DATA") {
        return Some(dir.into());
    }
    if windows {
        return var("APPDATA").map(|d| PathBuf::from(d).join("Grand-Coach"));
    }
    var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|d| d.is_absolute())
        .or_else(|| var("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
        .map(|d| d.join("grand-coach"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(
        pairs: &'a [(&'a str, &'a str)],
    ) -> impl Fn(&str) -> Option<std::ffi::OsString> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).into())
        }
    }

    #[test]
    fn locations_per_platform() {
        let p = |s: &str| Some(PathBuf::from(s));
        assert_eq!(resolve(env(&[("GRAND_COACH_DATA", "/x")]), false), p("/x"));
        assert_eq!(
            resolve(env(&[("HOME", "/h")]), false),
            p("/h/.local/share/grand-coach")
        );
        // "/d" lacks a drive, so Windows does not consider it absolute.
        let absolute = if cfg!(windows) { "C:/d" } else { "/d" };
        assert_eq!(
            resolve(env(&[("XDG_DATA_HOME", absolute), ("HOME", "/h")]), false),
            p(&format!("{absolute}/grand-coach"))
        );
        assert_eq!(
            resolve(env(&[("XDG_DATA_HOME", "rel"), ("HOME", "/h")]), false),
            p("/h/.local/share/grand-coach")
        );
        assert_eq!(
            resolve(env(&[("APPDATA", "C:/A")]), true),
            p("C:/A/Grand-Coach")
        );
        assert_eq!(resolve(env(&[]), false), None);
    }
}
