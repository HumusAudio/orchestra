// SPDX-License-Identifier: GPL-3.0-or-later

//! **When** the open project is copied for recovery (ADR-0054 AR4, AR7; SCALETTA F2.14b1): the
//! timer of the automatic save, as plain logic with no clock, file or thread of its own.
//!
//! # The rule (AR4)
//! - The timer **starts at the first change after the last copy or save**: as soon as the project
//!   is modified and its revision differs from the revision of the copy on disk, the automatic
//!   save is due one interval later (2 minutes by default, 1–60 in the settings).
//! - When it is due and the project is still modified, the interface's thread takes a snapshot and
//!   the worker writes the copy ([`Autosave::tick`] answers [`Tick::Copy`]); **editing never
//!   stops**, nothing is shown.
//! - It is **postponed**, not dropped, while a gesture is open (ADR-0026 §4: a drag in the middle
//!   is not a state to keep), while a manual save or an opening is out (the window is blocked
//!   anyway, and the worker is busy with the user's file), or while the previous copy is still
//!   being written. A postponed save is looked at again [`RETRY`] later: a short, bounded wait,
//!   so the window does not wake on every frame while a long drag lasts.
//! - A manual save that succeeds, or another project replacing this one, **puts the copy away**
//!   ([`Autosave::put_away`]): the application removes the file through the worker, and the timer
//!   waits for the next change.
//!
//! # Failures (AR7)
//! [`Autosave::written`] answers the error to show only for the **first** failure after a
//! success (or since the start): a dialog every interval would be worse than the failure itself.
//! A failed copy leaves the timer to start again, so the next interval tries again.
//!
//! # Why the revision, and why a copy "being written" is tracked
//! The revision grows with every transaction, undo and redo (ADR-0026 §5), so "the copy holds
//! revision r" is an exact test of "nothing changed since the copy", with no comparison of
//! documents. A copy whose job is out has a snapshot of a known revision; if the project is put
//! away meanwhile (a manual save), the worker removes the copy **after** writing it (one worker,
//! jobs in order: precision AQ1), and the answer of that older copy must not make the timer
//! believe a copy is on disk: [`Autosave::put_away`] marks it stale.
//!
//! # Cost
//! Every method is O(1): [`Autosave::tick`] runs after every batch of events. The snapshot it asks
//! for is the application's ([`super::OpenProject::copy_job`]).

use std::time::{Duration, Instant};

use orchestra_io::settings::AutosaveSettings;

use super::CopyError;

/// How long a postponed automatic save waits before it is looked at again (see the module
/// documentation): one second, short enough that the copy follows the end of a drag at once for
/// a person, long enough that a long drag wakes the window only once a second for it.
pub const RETRY: Duration = Duration::from_secs(1);

/// What the project is like now, as [`Autosave::tick`] needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectState {
    /// The document's revision.
    pub revision: u64,
    /// Whether it has unsaved changes.
    pub modified: bool,
    /// Whether a gesture (a drag) is open.
    pub in_gesture: bool,
    /// Whether a manual save or an opening is out.
    pub busy: bool,
}

/// What [`Autosave::tick`] asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tick {
    /// Nothing to do now.
    Wait,
    /// Copy the project now: take a snapshot and send it to the worker, then tell the answer with
    /// [`Autosave::written`].
    Copy,
}

/// The automatic save's timer (see the module documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Autosave {
    /// The interval; `None` when the automatic save is off.
    interval: Option<Duration>,
    /// The revision of the copy on disk, `None` when there is none.
    copied: Option<u64>,
    /// When the next copy is due (or a postponed one is looked at again).
    due: Option<Instant>,
    /// The revision of the copy whose job is out, if one is.
    writing: Option<u64>,
    /// The copy whose job is out was put away meanwhile: its answer must not count as a copy on
    /// disk.
    stale: bool,
    /// A failure was reported since the last success (AR7).
    reported: bool,
}

impl Autosave {
    /// The timer with `settings` (on every 2 minutes by default), no copy yet.
    #[must_use]
    pub fn new(settings: AutosaveSettings) -> Self {
        Self {
            interval: interval(settings),
            copied: None,
            due: None,
            writing: None,
            stale: false,
            reported: false,
        }
    }

    /// The settings changed (the Preferences, F2.14b2b): a timer running starts again from `now`
    /// with the new interval; turning it off forgets it. A copy on disk stays (it is still the
    /// best there is after a crash).
    pub fn set(&mut self, settings: AutosaveSettings, now: Instant) {
        self.interval = interval(settings);
        self.due = match (self.due, self.interval) {
            (Some(_), Some(every)) => Some(now + every),
            _ => None,
        };
    }

    /// Whether the automatic save is on.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.interval.is_some()
    }

    /// Whether [`Autosave::tick`] would start the timer for `project` now: it is on, the project
    /// changed since the copy, and no timer runs. The window asks this after every batch, to wake
    /// at once for a change that came after its `tick` (`next_wakeup` cannot change the timer).
    /// O(1).
    #[must_use]
    pub fn needs_tick(&self, project: ProjectState) -> bool {
        self.interval.is_some()
            && self.due.is_none()
            && project.modified
            && self.writing.or(self.copied) != Some(project.revision)
    }

    /// When the window should wake for the automatic save, if a copy is due.
    #[must_use]
    pub const fn next_wakeup(&self) -> Option<Instant> {
        self.due
    }

    /// The revision of the copy on disk, if any (the tests).
    #[must_use]
    pub const fn copied(&self) -> Option<u64> {
        self.copied
    }

    /// Looks at the project at `now` (after every batch of events): starts the timer at the first
    /// change, postpones a save that cannot run, and answers [`Tick::Copy`] when one must run now.
    /// O(1).
    pub fn tick(&mut self, now: Instant, project: ProjectState) -> Tick {
        let Some(every) = self.interval else {
            self.due = None;
            return Tick::Wait;
        };
        // Nothing to keep: no unsaved change, or the copy on disk (or being written) is the
        // document as it is now.
        let current = self.writing.or(self.copied) == Some(project.revision);
        if !project.modified || current {
            self.due = None;
            return Tick::Wait;
        }
        let Some(due) = self.due else {
            // The first change since the last copy: the timer starts now.
            self.due = Some(now + every);
            return Tick::Wait;
        };
        if now < due {
            return Tick::Wait;
        }
        if project.in_gesture || project.busy || self.writing.is_some() {
            self.due = Some(now + RETRY);
            return Tick::Wait;
        }
        self.due = None;
        self.writing = Some(project.revision);
        self.stale = false;
        Tick::Copy
    }

    /// The answer of the copy of the last [`Tick::Copy`]: on success the copy on disk holds that
    /// revision; on failure the timer starts again at the next tick, and the error is answered to
    /// be shown if it is the first since the last success (AR7). An answer when no copy is out is
    /// ignored. O(1).
    pub fn written(&mut self, result: Result<(), CopyError>) -> Option<CopyError> {
        let revision = self.writing.take()?;
        let stale = std::mem::take(&mut self.stale);
        match result {
            Ok(()) => {
                self.reported = false;
                if !stale {
                    self.copied = Some(revision);
                }
                None
            }
            // A copy put away meanwhile does not matter any more, failed or not.
            Err(_) if stale => None,
            Err(error) => {
                if self.reported {
                    None
                } else {
                    self.reported = true;
                    Some(error)
                }
            }
        }
    }

    /// The project was saved by the user, or replaced by another one: the copy is removed (by the
    /// application, through the worker) and the timer waits for the next change. A copy still
    /// being written is marked stale (see the module documentation). O(1).
    pub fn put_away(&mut self) {
        self.copied = None;
        self.due = None;
        if self.writing.is_some() {
            self.stale = true;
        }
    }
}

/// The interval of `settings`, `None` when off; minutes outside 1–60 (the settings reader never
/// gives them) are clamped. O(1).
fn interval(settings: AutosaveSettings) -> Option<Duration> {
    settings.enabled.then(|| {
        let minutes = settings
            .minutes
            .clamp(AutosaveSettings::MIN_MINUTES, AutosaveSettings::MAX_MINUTES);
        Duration::from_mins(u64::from(minutes))
    })
}

#[cfg(test)]
mod tests {
    //! The timer's rules one by one, with made-up instants.

    use super::*;

    /// A modified project at `revision`, nothing open.
    const fn modified(revision: u64) -> ProjectState {
        ProjectState {
            revision,
            modified: true,
            in_gesture: false,
            busy: false,
        }
    }

    /// Two minutes, the default.
    const EVERY: Duration = Duration::from_mins(2);

    /// The timer starts at the first change and fires one interval later, once.
    #[test]
    fn it_starts_at_the_first_change() {
        let start = Instant::now();
        let mut autosave = Autosave::new(AutosaveSettings::default());
        let saved = ProjectState {
            modified: false,
            ..modified(0)
        };
        assert_eq!(autosave.tick(start, saved), Tick::Wait);
        assert_eq!(autosave.next_wakeup(), None);
        assert_eq!(autosave.tick(start, modified(1)), Tick::Wait);
        assert_eq!(autosave.next_wakeup(), Some(start + EVERY));
        // More changes do not move it.
        assert_eq!(autosave.tick(start + EVERY / 2, modified(5)), Tick::Wait);
        assert_eq!(autosave.tick(start + EVERY, modified(5)), Tick::Copy);
        assert_eq!(autosave.next_wakeup(), None);
        // While the copy is out, the same revision asks nothing more.
        assert_eq!(autosave.tick(start + EVERY * 2, modified(5)), Tick::Wait);
        assert_eq!(autosave.written(Ok(())), None);
        assert_eq!(autosave.copied(), Some(5));
        assert_eq!(autosave.tick(start + EVERY * 3, modified(5)), Tick::Wait);
        assert_eq!(autosave.next_wakeup(), None);
    }

    /// A gesture, a manual save or a copy still out postpone the save by one second.
    #[test]
    fn it_waits_for_gestures_and_jobs() {
        let start = Instant::now();
        let mut autosave = Autosave::new(AutosaveSettings::default());
        autosave.tick(start, modified(1));
        let due = start + EVERY;
        for blocked in [
            ProjectState {
                in_gesture: true,
                ..modified(1)
            },
            ProjectState {
                busy: true,
                ..modified(1)
            },
        ] {
            assert_eq!(autosave.tick(due, blocked), Tick::Wait);
            assert_eq!(autosave.next_wakeup(), Some(due + RETRY));
        }
        assert_eq!(autosave.tick(due + RETRY, modified(1)), Tick::Copy);
        // A change while that copy is out waits for its answer.
        autosave.tick(due + RETRY, modified(2));
        let next = due + RETRY + EVERY;
        assert_eq!(autosave.tick(next, modified(2)), Tick::Wait);
        assert_eq!(autosave.next_wakeup(), Some(next + RETRY));
        assert_eq!(autosave.written(Ok(())), None);
        assert_eq!(autosave.tick(next + RETRY, modified(2)), Tick::Copy);
    }

    /// Only the first failure after a success is reported, and the timer tries again.
    #[test]
    fn only_the_first_failure_is_reported() {
        let start = Instant::now();
        let mut autosave = Autosave::new(AutosaveSettings::default());
        let mut now = start;
        let fail = |autosave: &mut Autosave, now: &mut Instant, revision, ok: bool| {
            autosave.tick(*now, modified(revision));
            *now += EVERY;
            assert_eq!(autosave.tick(*now, modified(revision)), Tick::Copy);
            autosave.written(if ok { Ok(()) } else { Err(CopyError::Stopped) })
        };
        assert_eq!(
            fail(&mut autosave, &mut now, 1, false),
            Some(CopyError::Stopped)
        );
        assert_eq!(fail(&mut autosave, &mut now, 1, false), None);
        assert_eq!(fail(&mut autosave, &mut now, 1, true), None);
        assert_eq!(
            fail(&mut autosave, &mut now, 2, false),
            Some(CopyError::Stopped)
        );
    }

    /// A manual save puts the copy away; a copy out meanwhile does not count when it answers.
    #[test]
    fn a_manual_save_puts_the_copy_away() {
        let start = Instant::now();
        let mut autosave = Autosave::new(AutosaveSettings::default());
        autosave.tick(start, modified(3));
        assert_eq!(autosave.tick(start + EVERY, modified(3)), Tick::Copy);
        autosave.put_away();
        assert_eq!(autosave.written(Ok(())), None);
        assert_eq!(autosave.copied(), None);
        // A failure of that stale copy is not reported either.
        autosave.tick(start + EVERY, modified(4));
        assert_eq!(autosave.tick(start + EVERY * 2, modified(4)), Tick::Copy);
        autosave.put_away();
        assert_eq!(autosave.written(Err(CopyError::Stopped)), None);
        // Not modified after the save: nothing is due.
        let saved = ProjectState {
            modified: false,
            ..modified(4)
        };
        assert_eq!(autosave.tick(start + EVERY * 3, saved), Tick::Wait);
        assert_eq!(autosave.next_wakeup(), None);
    }

    /// Off: never due. A new interval restarts a running timer from now.
    #[test]
    fn the_settings_change_it() {
        let start = Instant::now();
        let off = AutosaveSettings {
            enabled: false,
            minutes: 2,
        };
        let mut autosave = Autosave::new(off);
        assert!(!autosave.is_on());
        assert_eq!(autosave.tick(start, modified(1)), Tick::Wait);
        assert_eq!(autosave.next_wakeup(), None);
        autosave.set(AutosaveSettings::default(), start);
        autosave.tick(start, modified(1));
        let later = start + Duration::from_secs(30);
        autosave.set(
            AutosaveSettings {
                enabled: true,
                minutes: 10,
            },
            later,
        );
        assert_eq!(
            autosave.next_wakeup(),
            Some(later + Duration::from_mins(10))
        );
        autosave.set(off, later);
        assert_eq!(autosave.next_wakeup(), None);
    }
}
