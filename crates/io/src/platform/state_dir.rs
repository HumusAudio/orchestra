// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the **recovery copies** live on each system (ADR-0054 AR2, SCALETTA F2.14b1).
//!
//! | System | Directory |
//! |---|---|
//! | Linux and the other Unix systems | `$XDG_STATE_HOME/orchestra/recovery/`, or `$HOME/.local/state/orchestra/recovery/` |
//! | Windows | `%LOCALAPPDATA%\Orchestra\Recovery\` |
//! | macOS | `$HOME/Library/Application Support/Orchestra/Recovery/` |
//!
//! # Why these directories
//! - **Linux**: the XDG Base Directory specification (version 0.8) defines `XDG_STATE_HOME` for
//!   "state data that should persist between (application) restarts, but that is not important
//!   or portable enough to the user that it should be stored in `$XDG_DATA_HOME`", and lists
//!   among its examples the "current state of the application that can be reused on a restart
//!   (view, layout, open files, undo history, …)". A recovery copy is exactly that. Its fallback
//!   is `$HOME/.local/state`.
//! - **Windows**: the **local** application data (`LOCALAPPDATA`, the folder
//!   `FOLDERID_LocalAppData` names), not the roaming one the settings use: a recovery copy
//!   belongs to this computer's crash, and a roaming profile would carry megabytes of copies to
//!   every computer the user logs into.
//! - **macOS**: Apple's place for an application's own files, the same as the settings
//!   (`crate::platform::config_dir`), in a folder of its own.
//!
//! # Same rules as the settings' directory
//! Environment variables only (no `unsafe`, no crate), chosen **by value** so that every system's
//! answer is tested on any system, a variable set but **empty or relative** ignored, and `None`
//! when nothing usable is set: the program then runs without automatic saving (AR2). The logic
//! is the one of `config_dir`, with other variables and other names; it is kept separate rather
//! than parameterised because the two tables are each one line per system, and a shared helper
//! would hide which variable each system reads.

use std::ffi::OsString;
use std::path::PathBuf;

use super::config_dir::System;

/// The directory of Orchestra's recovery copies on `system`, with the environment read through
/// `var` (see the module documentation). O(1): at most two variables are read.
pub(crate) fn recovery_directory(
    system: System,
    var: impl Fn(&str) -> Option<OsString>,
) -> Option<PathBuf> {
    // A variable's value as an absolute path, or nothing when it is unset, empty or relative (an
    // empty `OsString` makes an empty path, which is not absolute either).
    let absolute = |name: &str| {
        var(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    match system {
        System::Unix => absolute("XDG_STATE_HOME")
            .or_else(|| absolute("HOME").map(|home| home.join(".local").join("state")))
            .map(|base| base.join("orchestra").join("recovery")),
        System::Windows => {
            absolute("LOCALAPPDATA").map(|base| base.join("Orchestra").join("Recovery"))
        }
        System::MacOs => absolute("HOME").map(|home| {
            home.join("Library")
                .join("Application Support")
                .join("Orchestra")
                .join("Recovery")
        }),
    }
}

#[cfg(test)]
mod tests {
    //! The three systems' answers with made-up environments, and the variables that are ignored.

    use std::path::Path;

    use super::*;

    /// An environment made of `pairs` (name, value).
    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + use<> {
        let pairs: Vec<(String, OsString)> = pairs
            .iter()
            .map(|&(name, value)| (name.to_owned(), OsString::from(value)))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        }
    }

    /// An absolute path on the system the test runs on (Windows needs a drive to be absolute).
    fn abs(unix: &'static str, windows: &'static str) -> &'static str {
        if cfg!(windows) { windows } else { unix }
    }

    /// Linux: `XDG_STATE_HOME` first, then `HOME/.local/state`, ignoring empty and relative
    /// values; nothing without either.
    #[test]
    fn unix_follows_xdg_state() {
        let xdg = abs("/x/state", r"C:\x\state");
        let home = abs("/home/u", r"C:\home\u");
        let in_home = Path::new(home)
            .join(".local")
            .join("state")
            .join("orchestra")
            .join("recovery");
        assert_eq!(
            recovery_directory(
                System::Unix,
                env(&[("XDG_STATE_HOME", xdg), ("HOME", home)])
            ),
            Some(Path::new(xdg).join("orchestra").join("recovery"))
        );
        for ignored in ["relative", ""] {
            assert_eq!(
                recovery_directory(
                    System::Unix,
                    env(&[("XDG_STATE_HOME", ignored), ("HOME", home)])
                ),
                Some(in_home.clone()),
                "{ignored:?}"
            );
        }
        assert_eq!(recovery_directory(System::Unix, env(&[])), None);
        // The settings' variable is not the state's: it is never read here.
        assert_eq!(
            recovery_directory(System::Unix, env(&[("XDG_CONFIG_HOME", xdg)])),
            None
        );
    }

    /// Windows: the local application data, never the roaming one.
    #[test]
    fn windows_uses_local_appdata() {
        let local = abs("/local", r"C:\Users\u\AppData\Local");
        assert_eq!(
            recovery_directory(System::Windows, env(&[("LOCALAPPDATA", local)])),
            Some(Path::new(local).join("Orchestra").join("Recovery"))
        );
        let roaming = abs("/roaming", r"C:\Users\u\AppData\Roaming");
        assert_eq!(
            recovery_directory(System::Windows, env(&[("APPDATA", roaming)])),
            None
        );
    }

    /// macOS: under `Library/Application Support/Orchestra`, never the XDG variables.
    #[test]
    fn macos_uses_application_support() {
        let home = abs("/Users/u", r"C:\Users\u");
        let vars = env(&[("HOME", home), ("XDG_STATE_HOME", abs("/x", r"C:\x"))]);
        assert_eq!(
            recovery_directory(System::MacOs, vars),
            Some(
                Path::new(home)
                    .join("Library")
                    .join("Application Support")
                    .join("Orchestra")
                    .join("Recovery")
            )
        );
        assert_eq!(recovery_directory(System::MacOs, env(&[])), None);
    }
}
