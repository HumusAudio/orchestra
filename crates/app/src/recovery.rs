// SPDX-License-Identifier: GPL-3.0-or-later

//! The question at start-up after a crash (ADR-0054 AR6, SCALETTA F2.14b2a): what is offered,
//! how old the copy is, and the three dialogs built from them, the question *Recover unsaved
//! changes?*, the error of a copy that cannot be read, and the error of a *Discard* that could
//! not remove the copy.
//!
//! # What lives here, and what does not
//! Plain logic and dialog descriptions, no widgets, no files: the facts come in as values (the
//! copy's description, the time now, the original file's modification time), so the tests check
//! every case without a disk or a clock. Finding the crashed session is `orchestra_io::recovery`'s
//! ([`scan`](orchestra_io::recovery::scan)); opening the copy is the project flow's
//! ([`ProjectFlow::recover`](crate::ProjectFlow::recover)); the demonstration ([`crate::Demo`])
//! ties them together.
//!
//! # The copy's age instead of a date (precision AQ7)
//! AR6 asked for the copy's date and time as the question's detail; the standard library has no
//! time zone, and a crate would be needed to write a local time, so the detail says **how long
//! ago** the copy was made: less than a minute, whole minutes under an hour, whole hours under a
//! day, whole days beyond ([`CopyAge`]). Always rounded **down**, so "5 minutes ago" never
//! overstates how much work the copy holds. A clock set back since the crash (the copy seems to
//! come from the future) counts as "less than a minute": the copy is still offered, and nothing
//! in the text is false.
//!
//! # Why these dialogs are formatted when shown
//! The demonstration's other texts are formatted once per language ([`crate::DemoTexts`]) and
//! filled with names through placeholders ([`crate::Template`]). The age **selects** a plural
//! form on its number, which a placeholder cannot stand for (the template's module explains why),
//! and its number is known only at start-up. These dialogs are shown at most a few times per run,
//! so they take a [`Localizer`] and format with the real values: the demonstration makes one for
//! its language when it needs one (a few catalogues parsed, once per question).
//!
//! # The three dialogs
//! - **The question** ([`question_dialog`]): *Recover* (the default, Enter), *Discard*
//!   (destructive, never the default: it loses the changes), *Later* (the cancel role: Escape).
//!   The detail says the copy's age and, if the user's file was changed after the copy (its
//!   modification time is later), that it was: recovering still opens the copy, and saving over
//!   the file is the user's choice (AR6).
//! - **A copy that cannot be read** ([`unreadable_dialog`]): its description is damaged or
//!   newer, or the project file in it cannot be opened. The reason the user can act on (as for
//!   *Open*'s errors, F2.12a5b choice 6), then the two ways out, *Discard* and *Later*. With no
//!   default, the focus starts on *Later* (ADR-0050 C4), so Enter and Escape both keep the copy.
//! - **A *Discard* that failed** ([`discard_error_dialog`], owner's choice D of F2.14b2a): the
//!   reason and the fact that the copy will be offered again at the next start, with *OK*.
//!   Without it the copy would come back at the next start with no explanation.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use orchestra_i18n::{FluentArgs, FluentValue, I18nError, Localizer};
use orchestra_io::recovery::{Description, DescriptionError};
use orchestra_io::{IoFailure, LoadError};
use orchestra_ui::{ButtonRole, DialogKind, DialogSpec};

use crate::project::{RecoveryFailure, file_name};
use crate::template::ISOLATION_MARKS;

/// An answer about a crashed session's copy (ADR-0054 AR6): the question's three buttons, and
/// the two of the error of a copy that cannot be read (*Discard*, *Later*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAnswer {
    /// Open the copy as the project, modified, for the user's file.
    Recover,
    /// Remove the copy: its changes are lost.
    Discard,
    /// Leave the copy where it is, to be offered at the next start.
    Later,
}

/// Seconds in a minute, an hour and a day, for [`CopyAge::between`].
const MINUTE: u64 = 60;
/// See [`MINUTE`].
const HOUR: u64 = 60 * MINUTE;
/// See [`MINUTE`].
const DAY: u64 = 24 * HOUR;

/// How long ago a recovery copy was made, as the question says it (see the module
/// documentation): every count is at least 1 and rounded down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyAge {
    /// Less than a minute (or a copy that seems to come from the future: a clock set back).
    JustNow,
    /// Whole minutes, 1–59.
    Minutes(u64),
    /// Whole hours, 1–23.
    Hours(u64),
    /// Whole days, 1 or more.
    Days(u64),
}

impl CopyAge {
    /// The age of a copy made at `copied_at` seen at `now`, both in whole seconds since the Unix
    /// epoch (the description's unit, ADR-0054 AQ6). O(1).
    #[must_use]
    pub const fn between(copied_at: u64, now: u64) -> Self {
        // `checked_sub` is `None` for a copy from the future: "just now" (module documentation).
        let Some(elapsed) = now.checked_sub(copied_at) else {
            return Self::JustNow;
        };
        if elapsed < MINUTE {
            Self::JustNow
        } else if elapsed < HOUR {
            Self::Minutes(elapsed / MINUTE)
        } else if elapsed < DAY {
            Self::Hours(elapsed / HOUR)
        } else {
            Self::Days(elapsed / DAY)
        }
    }
}

/// What the question offers (see the module documentation): built from the copy's description
/// and a few facts read at start-up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryOffer {
    /// The project's name (`None`: never saved, *Untitled*).
    pub name: Option<String>,
    /// The user's file the copy belongs to (`None`: never saved, or a path that is not Unicode,
    /// ADR-0054 AQ5).
    pub original: Option<PathBuf>,
    /// How long ago the copy was made.
    pub age: CopyAge,
    /// Whether the user's file was changed after the copy (AR6): the question then says so.
    pub original_changed: bool,
}

impl RecoveryOffer {
    /// The offer of the copy `description`, seen at `now` (seconds since the Unix epoch), the
    /// original file last modified at `original_modified` (seconds since the epoch; `None` when
    /// there is no original, or it is gone, or its time cannot be read). O(name and path length).
    ///
    /// # Why "later" compares whole seconds
    /// The description records whole seconds (AQ6), so a file saved in the same second as the
    /// copy cannot be told apart: it counts as **not** changed. The copy was made from the
    /// project after that save (an automatic save copies only a modified project, AR4), so the
    /// file of that second is older than the copy's content anyway.
    #[must_use]
    pub fn new(description: &Description, now: u64, original_modified: Option<u64>) -> Self {
        Self {
            name: description.name.clone(),
            original: description.original.clone(),
            age: CopyAge::between(description.copied_at, now),
            original_changed: original_modified
                .is_some_and(|modified| modified > description.copied_at),
        }
    }
}

/// The modification time of `path` in whole seconds since the Unix epoch, `None` when it cannot
/// be read (the file is gone, the folder is not readable, a clock before 1970). One `stat` of the
/// file system: done once, at start-up, on the interface's thread, which a single file's metadata
/// does not delay noticeably (the file itself is not read).
#[must_use]
pub fn modified_seconds(path: &Path) -> Option<u64> {
    let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
    unix_seconds(modified)
}

/// `time` in whole seconds since the Unix epoch; `None` before 1970. O(1).
#[must_use]
pub fn unix_seconds(time: SystemTime) -> Option<u64> {
    time.duration_since(UNIX_EPOCH)
        .ok()
        .map(|since| since.as_secs())
}

/// The message `key` with `args`, without Fluent's isolation marks (as every text of the
/// program: they would reach the screen readers). Shared with `crate::autosave_dialogs`.
pub(crate) fn text(
    localizer: &Localizer,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Result<String, I18nError> {
    Ok(localizer.format(key, args)?.replace(ISOLATION_MARKS, ""))
}

/// The message `key` with one string variable `name` set to `value`.
fn text_with(
    localizer: &Localizer,
    key: &str,
    name: &'static str,
    value: &str,
) -> Result<String, I18nError> {
    let mut args = FluentArgs::new();
    args.set(name, FluentValue::from(value));
    text(localizer, key, Some(&args))
}

/// The detail line of `age` (the plural forms are the catalogue's, selected on `$count`).
fn age_text(localizer: &Localizer, age: CopyAge) -> Result<String, I18nError> {
    let (key, count) = match age {
        CopyAge::JustNow => return text(localizer, "recovery-age-now", None),
        CopyAge::Minutes(count) => ("recovery-age-minutes", count),
        CopyAge::Hours(count) => ("recovery-age-hours", count),
        CopyAge::Days(count) => ("recovery-age-days", count),
    };
    let mut args = FluentArgs::new();
    args.set("count", FluentValue::from(count));
    text(localizer, key, Some(&args))
}

/// The question *Recover unsaved changes?* for `offer` (see the module documentation), sending
/// `recover`, `discard` or `later`.
///
/// # Errors
/// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
pub fn question_dialog<M>(
    localizer: &Localizer,
    offer: &RecoveryOffer,
    recover: M,
    discard: M,
    later: M,
) -> Result<DialogSpec<M>, I18nError> {
    let untitled = text(localizer, "file-untitled", None)?;
    let name = offer.name.as_deref().unwrap_or(&untitled);
    let mut spec = DialogSpec::new(
        DialogKind::Question,
        text(localizer, "recovery-title", None)?,
        text_with(localizer, "recovery-message", "name", name)?,
    )
    .detail(age_text(localizer, offer.age)?);
    if offer.original_changed
        && let Some(original) = offer.original.as_deref()
    {
        spec = spec.detail(text_with(
            localizer,
            "recovery-original-changed",
            "file",
            &file_name(original),
        )?);
    }
    Ok(spec
        .button(
            text(localizer, "dialog-recover", None)?,
            ButtonRole::Affirmative,
            recover,
        )
        .button(
            text(localizer, "dialog-discard", None)?,
            ButtonRole::Destructive,
            discard,
        )
        .button(
            text(localizer, "dialog-later", None)?,
            ButtonRole::Cancel,
            later,
        ))
}

/// Why a copy cannot be recovered, as [`unreadable_dialog`] says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unreadable {
    /// The copy's description could not be read.
    Description(DescriptionError),
    /// The copy's project file could not be opened, or its reading stopped.
    Project(RecoveryFailure),
}

/// The catalogue key of the message saying why a copy cannot be recovered: the reasons of
/// *Open*'s errors where they fit a copy the user never chose (missing, not readable), and two
/// of its own (damaged, newer), since *Open*'s speak of "the file" or "the project" the user
/// picked. The place and the cause of a damage are for developers (`Display`), not shown.
fn unreadable_key(reason: &Unreadable) -> &'static str {
    match reason {
        Unreadable::Description(DescriptionError::NewerFormat { .. })
        | Unreadable::Project(RecoveryFailure::Open(LoadError::NewerFormat { .. })) => {
            "recovery-unreadable-newer"
        }
        Unreadable::Project(RecoveryFailure::Open(LoadError::Io(failure))) => {
            match failure.kind() {
                ErrorKind::NotFound => "project-open-error-not-found",
                ErrorKind::PermissionDenied => "project-open-error-permission",
                _ => "project-open-error-read",
            }
        }
        // A reading stopped by a mistake of the program: the message that asks to report it.
        Unreadable::Project(RecoveryFailure::Stopped) => "project-new-error-message",
        Unreadable::Description(_) | Unreadable::Project(RecoveryFailure::Open(_)) => {
            "recovery-unreadable-damaged"
        }
    }
}

/// The error of a copy that cannot be recovered (see the module documentation), in the crashed
/// session's `directory` (its path is the detail, for whoever wants to look), sending `discard`
/// or `later`.
///
/// # Errors
/// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
pub fn unreadable_dialog<M>(
    localizer: &Localizer,
    reason: &Unreadable,
    directory: &Path,
    discard: M,
    later: M,
) -> Result<DialogSpec<M>, I18nError> {
    Ok(DialogSpec::new(
        DialogKind::Error,
        text(localizer, "recovery-unreadable-title", None)?,
        text(localizer, unreadable_key(reason), None)?,
    )
    .detail(text(localizer, "recovery-unreadable-choice", None)?)
    .detail(directory.display().to_string())
    .button(
        text(localizer, "dialog-discard", None)?,
        ButtonRole::Destructive,
        discard,
    )
    .button(
        text(localizer, "dialog-later", None)?,
        ButtonRole::Cancel,
        later,
    ))
}

/// The error of a *Discard* that could not remove the copy (see the module documentation), with
/// one *OK* sending `ok`.
///
/// # Errors
/// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
pub fn discard_error_dialog<M>(
    localizer: &Localizer,
    failure: &IoFailure,
    ok: M,
) -> Result<DialogSpec<M>, I18nError> {
    let reason = match failure.kind() {
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => {
            "recovery-discard-error-permission"
        }
        _ => "recovery-discard-error-other",
    };
    Ok(DialogSpec::new(
        DialogKind::Error,
        text(localizer, "recovery-discard-error-title", None)?,
        text(localizer, reason, None)?,
    )
    .detail(text(localizer, "recovery-discard-error-again", None)?)
    .detail(failure.path().display().to_string())
    .button(
        text(localizer, "dialog-ok", None)?,
        ButtonRole::Affirmative,
        ok,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages_round_down_and_never_go_negative() {
        let at = 1_000_000;
        assert_eq!(CopyAge::between(at, at), CopyAge::JustNow);
        assert_eq!(CopyAge::between(at, at + 59), CopyAge::JustNow);
        assert_eq!(CopyAge::between(at, at + 60), CopyAge::Minutes(1));
        assert_eq!(CopyAge::between(at, at + HOUR - 1), CopyAge::Minutes(59));
        assert_eq!(CopyAge::between(at, at + HOUR), CopyAge::Hours(1));
        assert_eq!(CopyAge::between(at, at + DAY - 1), CopyAge::Hours(23));
        assert_eq!(CopyAge::between(at, at + DAY), CopyAge::Days(1));
        assert_eq!(CopyAge::between(at, at + 40 * DAY + 5), CopyAge::Days(40));
        // A clock set back since the crash: the copy seems to come from the future.
        assert_eq!(CopyAge::between(at, at - 1), CopyAge::JustNow);
    }

    #[test]
    fn the_original_counts_as_changed_only_when_strictly_later() {
        let description = Description::new(
            Some(Path::new("/music/Sonata.orchestra")),
            Some("Sonata".to_owned()),
            500,
        );
        let offer = |modified| RecoveryOffer::new(&description, 800, modified);
        assert!(!offer(None).original_changed);
        assert!(!offer(Some(499)).original_changed);
        assert!(!offer(Some(500)).original_changed);
        assert!(offer(Some(501)).original_changed);
        assert_eq!(offer(None).age, CopyAge::Minutes(5));
        assert_eq!(offer(None).name.as_deref(), Some("Sonata"));
    }
}
