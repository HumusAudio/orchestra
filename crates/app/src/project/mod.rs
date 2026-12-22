// SPDX-License-Identifier: GPL-3.0-or-later

//! The open project (ADR-0050 DG5, SCALETTA F2.12a5b): the one document the program holds, the
//! file it came from, whether it has unsaved changes, and the small state machine of *New*,
//! *Open*, *Save*, *Save as* and closing, with the question "Save the changes?" in between.
//!
//! # What lives here, and what does not
//! This module knows nothing of widgets or windows: it is plain logic, so the tests drive every
//! path of it without an interface. It answers each step with a [`ProjectEffect`], what the
//! interface has to show or ask next (a question, a file chooser, an error, a file to read or
//! write, closing the window); the main window ([`crate::MainWindow`]) turns effects into dialogs,
//! jobs for the worker thread and window requests, and hands the answers back. The files are read
//! and written by a [`Job`], with `orchestra-io` (ADR-0029), on the worker thread of the module
//! `worker` (ADR-0054 AR1).
//!
//! # The open document (DG5)
//! [`OpenProject`] holds the [`Editor`] (ADR-0026: one history for every view) and the path of
//! its file, `None` for a project never saved. **Modified** means the editor's **history state**
//! (`Editor::history_state`) differs from the state it had when the project was last opened or
//! saved. Each transaction gives a new state, and undo and redo give back the states they return
//! to, so a change undone back to the saved point is no longer modified, and redoing it is again
//! (F2.22c1, precision L6 of ADR-0066, which completes DG5: until then the revision was
//! compared, and any undo still counted as a change).
//!
//! # A new document (choice 1 of F2.12a5b)
//! The model deliberately has no default meter, tempo or key (`DocumentBuilder::new`): they are
//! the caller's. Until the "new score" dialog exists, *New* makes a small valid document: 4/4,
//! ♩ = 120 (not printed), C major, **one empty bar** and no tracks ([`new_document`]). One bar,
//! not none (owner's choice of 2026-11-25): the model keeps at least one bar everywhere else
//! (deleting bars always leaves one, ADR-0026 §6), and inserting bars into a document without
//! any was the one path that broke validation rule 13, fixed in `orchestra-core-model` in the
//! same step.
//!
//! # The flow, step by step
//! [`ProjectFlow`] is in one of eight steps ([`Step`]):
//! - **idle**: nothing open; every command may start;
//! - **asking**: the question "Save the changes to «Name»?" is open, with what waits for the
//!   answer (*New*, *Open* or closing: a [`Then`]);
//! - **saving**: the *Save as* chooser is open, maybe with something waiting after the save;
//! - **replacing**: the question "«Name.orchestra» already exists. Replace it?" is open (the
//!   extension was added to the chosen name, so the chooser never confirmed that file);
//! - **opening**: the *Open* chooser is open;
//! - **writing**: a [`Job::Write`] is out, maybe with something waiting after the save;
//! - **reading**: a [`Job::Read`] is out;
//! - **recovering**: a [`Job::Read`] of a recovery copy is out (see below).
//!
//! While a step other than idle is open, a new command is ignored (the interface's modal layers
//! keep it from coming anyway). A request to close the window is refused without a second
//! question while a question or a chooser is open; while a file is being **written or read** it is
//! **kept** instead, and runs when the job's answer has come (ADR-0054 AR1): the user who presses
//! the close button during a long save sees the window close once the save is done (or the
//! question, if the project is still modified), never a refusal they could not understand. It is
//! dropped if the job failed (the error is shown, and the user decides again) or if the flow is
//! not idle afterwards (*Open* waiting on the save opened its chooser).
//!
//! What waits for the answer runs only if the project was really put away: *Don't save*, or a
//! save that succeeded. Cancelling the question, the chooser or the replacement, or a save that
//! failed, drops it, and the document stays as it was.
//!
//! # The extension (choice 3 of F2.12a5b)
//! Not every system adds `.orchestra` to a name typed in the *Save as* chooser (GTK's portal does
//! not). [`with_project_extension`] adds it when the name does not already end with it (in any
//! case: `Song.ORCHESTRA` is kept). If the name so made is an existing file other than the one
//! chosen, we ask before replacing it.
//!
//! # Reading and writing on a worker thread (ADR-0054 AR1, F2.14a)
//! Until F2.12a5b opening and saving ran here, on the interface's thread: `orchestra-io`'s
//! benchmarks measured natively about 5.5 ms to save and 11 ms to load the normal reference score
//! (a 0.84 MB file), but 168 ms and 396 ms for the heavy one (25.4 MB), a pause in which the window
//! neither redraws nor answers the compositor. Now the flow only **describes** the work as a
//! [`Job`] in a [`ProjectEffect::Run`], and the interface hands it to the worker thread (the module
//! `worker`), whose answer comes back with [`ProjectFlow::finished`].
//!
//! - **Saving** starts from a **snapshot**: a copy of the document (`Document::clone`, cheap
//!   because the voices' content is shared copy-on-write, ADR-0022 §7; measured in
//!   `orchestra-core-model`'s `benches/parts.rs`) taken with its **history state**. The worker
//!   encodes and writes the copy; the document itself stays on the interface's thread, never
//!   shared, so no edit ever waits for a lock (CLAUDE.md §5). When the answer comes, the project
//!   is "saved at that state": anything changed meanwhile still counts as modified (DG5).
//! - **Opening** is entirely the worker's: reading, parsing and the full validation (ADR-0029 S8)
//!   build the document there, and the flow only swaps it in.
//! - [`Job::run`] is an ordinary function, so the tests run a job where they are, and the worker
//!   falls back on running it on the interface's thread if the system refuses a thread.
//!
//! The writes are safe as before (a temporary file renamed over the target, ADR-0029 S13).
//!
//! # Recovery copies on the same worker (ADR-0054 AR3–AR4, F2.14b1)
//! The automatic save ([`Autosave`], module `autosave`) copies the project into this process's
//! recovery session with a [`Job::Copy`], and the copy is removed with a [`Job::RemoveCopy`] when
//! the project is put away (saved by the user, or replaced by another one; [`ProjectFlow::take_put_away`]).
//! Both go to **the same worker** as the user's saves and openings (precision AQ1): jobs run in
//! the order sent, so a removal sent after a manual save can never be overtaken by a copy still
//! being written, which would leave behind, and offer after a crash, the copy of a project that
//! was saved. Their answers ([`JobAnswer::Copied`], [`JobAnswer::CopyRemoved`]) are not the
//! flow's: the flow ignores them, and the interface hands them to the timer. They never block the
//! interface.
//!
//! # Recovering after a crash (ADR-0054 AR6, F2.14b2a)
//! When the user answers *Recover* to the question at start-up, [`ProjectFlow::recover`] reads
//! the crashed session's copy with an ordinary [`Job::Read`] (the interface is blocked as for an
//! opening). The document read becomes the project through [`OpenProject::recovered`]: it
//! belongs to the user's **original** file (the copy's description names it), and it is
//! **modified** until saved, since the file on disk lacks the changes (precision AQ7: the saved
//! state is `None`, which no state equals). The user's file is written only by an explicit
//! *Save*.
//!
//! The copy is opened **where it is**, in the crashed session's directory still locked by this
//! process, and moved under this process's session only **after** it was read (owner's choice B
//! of F2.14b2a): [`ProjectFlow::take_recovered`] tells the interface to move it. Moving it first
//! would put a copy that turns out to be unreadable into this session, whose directory a normal
//! exit removes: the copy would be lost without the user's answer, against AR6. A copy that
//! cannot be read answers [`ProjectEffect::RecoveryFailed`], and the interface asks whether to
//! discard it or leave it for the next start. Recovering is not a putting away (nothing is
//! removed): the automatic save then copies the recovered project into this session as usual.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use orchestra_core_model::{
    Document, DocumentBuilder, DocumentError, Editor, Key, Metronome, Mode, PitchError, TempoMark,
};
use orchestra_core_time::{
    Duration, Meter, MeterChange, MeterError, MeterMap, MeterMapError, Rational, RationalError,
    Tempo, TempoError,
};
use orchestra_io::recovery::Description;
use orchestra_io::{IoFailure, LoadError, PROJECT_EXTENSION, SaveError};

mod autosave;
mod worker;

pub use autosave::{Autosave, ProjectState, RETRY, Tick};
pub use worker::ProjectWorker;

/// The beats per minute of a new document (choice 1 of F2.12a5b): the usual default of notation
/// programs and DAWs alike, in quarter notes.
const NEW_BPM: i64 = 120;

/// Why a new document could not be made. Every value [`new_document`] uses is a valid constant,
/// so none of these can happen; they are reported instead of a panic (CLAUDE.md §4), and the
/// interface shows them as a mistake of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewDocumentError {
    /// The beat unit or the tempo as a fraction.
    Rational(RationalError),
    /// The meter 4/4.
    Meter(MeterError),
    /// The meter map made from it.
    MeterMap(MeterMapError),
    /// The tempo ♩ = 120.
    Tempo(TempoError),
    /// The key of C major.
    Key(PitchError),
    /// The document itself (the tempo mark, the builder, its one bar).
    Document(DocumentError),
}

impl std::fmt::Display for NewDocumentError {
    /// A short English description, for developers (the interface shows a translated text).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rational(e) => write!(f, "cannot make a new document: {e}"),
            Self::Meter(e) => write!(f, "cannot make a new document: {e}"),
            Self::MeterMap(e) => write!(f, "cannot make a new document: {e}"),
            Self::Tempo(e) => write!(f, "cannot make a new document: {e}"),
            Self::Key(e) => write!(f, "cannot make a new document: {e}"),
            Self::Document(e) => write!(f, "cannot make a new document: {e}"),
        }
    }
}

impl std::error::Error for NewDocumentError {}

/// The document *New* makes (see the module documentation): 4/4, ♩ = 120 not printed, C major,
/// one empty bar, no tracks. O(1) plus the builder's few small allocations.
///
/// # Errors
/// [`NewDocumentError`], which the constants above never cause.
pub fn new_document() -> Result<Document, NewDocumentError> {
    let meter = Meter::new(&[4], 4).map_err(NewDocumentError::Meter)?;
    let meters = MeterMap::new(MeterChange::new(meter)).map_err(NewDocumentError::MeterMap)?;
    let quarter = Duration::from_rational(Rational::new(1, 4).map_err(NewDocumentError::Rational)?);
    let bpm = Rational::from_integer(NEW_BPM).map_err(NewDocumentError::Rational)?;
    let tempo = Tempo::new(quarter, bpm).map_err(NewDocumentError::Tempo)?;
    // Not printed: a new score shows no "♩ = 120" until the user writes one.
    let mark = TempoMark::immediate(
        None,
        Metronome {
            tempo,
            shown: false,
        },
    )
    .map_err(NewDocumentError::Document)?;
    let key = Key::traditional(0, Mode::Major).map_err(NewDocumentError::Key)?;
    let mut builder =
        DocumentBuilder::new(meters, mark, key).map_err(NewDocumentError::Document)?;
    let _first_bar = builder.add_bar().map_err(NewDocumentError::Document)?;
    builder.build().map_err(NewDocumentError::Document)
}

/// `path` with `.orchestra` at its end (see the module documentation): unchanged when its
/// extension already is `orchestra` in any case, otherwise with `.orchestra` appended to the
/// whole name, so `Song.txt` becomes `Song.txt.orchestra` (the user's own dots are never taken
/// for an extension to replace). A name ending with a dot gets only `orchestra`, so `Song.` gives
/// `Song.orchestra`, not `Song..orchestra`.
///
/// Works on the `OsStr` of the path, never on a lossy string, so names that are not valid UTF-8
/// (possible on Linux) are kept byte for byte. O(path length).
#[must_use]
pub fn with_project_extension(path: PathBuf) -> PathBuf {
    with_extension_added(path, PROJECT_EXTENSION)
}

/// `path` with `.extension` at its end, by [`with_project_extension`]'s rules for any extension
/// (F2.12c2: the shortcut files' `orchestra-shortcuts`, ADR-0051 SF5). O(path length).
#[must_use]
pub fn with_extension_added(path: PathBuf, extension: &str) -> PathBuf {
    let has_it = path
        .extension()
        .is_some_and(|own| own.eq_ignore_ascii_case(extension));
    if has_it {
        return path;
    }
    // `Path::extension` answers `Some("")` for a name ending with a dot: the dot is already there.
    let ends_with_dot = path.extension().is_some_and(std::ffi::OsStr::is_empty);
    let mut name: OsString = path.into_os_string();
    if !ends_with_dot {
        name.push(".");
    }
    name.push(extension);
    PathBuf::from(name)
}

/// The name of a project saved at `path`: the file's name without its extension, as the window
/// title and the question show it (`Song` for `…/Song.orchestra`). Lossy only for a name that is
/// not valid UTF-8, which is shown with replacement characters (it is never used to find the
/// file again). `None` for a path without a file name (never chosen by a chooser).
#[must_use]
pub fn project_name(path: &Path) -> Option<String> {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
}

/// The whole name of the file at `path` (`Song.orchestra`), for the error messages and the
/// replacement question; the whole path if it has no file name. Lossy as [`project_name`].
#[must_use]
pub fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// The open project (see the module documentation).
#[derive(Debug)]
pub struct OpenProject {
    /// The document and its history.
    editor: Editor,
    /// Where it was opened from or last saved to; `None` for a project never saved.
    path: Option<PathBuf>,
    /// The editor's history state when the project was opened or last saved (DG5, precision L6
    /// of ADR-0066); `None` for a project **recovered** after a crash (ADR-0054 AR6, precision
    /// AQ7), which matches no state: it stays modified, whatever is done or undone, until it is
    /// saved.
    saved: Option<u64>,
}

impl OpenProject {
    /// A new project ([`new_document`]), never saved, not modified.
    ///
    /// # Errors
    /// [`NewDocumentError`], as [`new_document`].
    pub fn new() -> Result<Self, NewDocumentError> {
        Ok(Self::with_document(new_document()?, None))
    }

    /// The project holding `document`, which came from `path` (`None`: never saved); not
    /// modified. O(1).
    #[must_use]
    pub fn with_document(document: Document, path: Option<PathBuf>) -> Self {
        let editor = Editor::new(document);
        let saved = Some(editor.history_state());
        Self {
            editor,
            path,
            saved,
        }
    }

    /// The project recovered after a crash (ADR-0054 AR6): `document` read from the recovery
    /// copy, belonging to the user's file `original` (`None`: a project never saved, which comes
    /// back as *Untitled*), and **modified** until it is saved (precision AQ7). Its file is
    /// written only by an explicit *Save*, never here. O(1).
    ///
    /// # Why no saved state
    /// The copy holds changes the user's file does not have, so no state of this document
    /// matches what is on disk: [`OpenProject::is_modified`] compares with `None` and answers
    /// `true` even right after recovering, and the title shows the mark, as AR6 asks.
    #[must_use]
    pub fn recovered(document: Document, original: Option<PathBuf>) -> Self {
        Self {
            editor: Editor::new(document),
            path: original,
            saved: None,
        }
    }

    /// The editor: every change to the document goes through it (ADR-0026).
    #[must_use]
    pub const fn editor(&self) -> &Editor {
        &self.editor
    }

    /// The editor, to change the document (the tests; the views from F2.21).
    pub const fn editor_mut(&mut self) -> &mut Editor {
        &mut self.editor
    }

    /// Where the project was opened from or last saved to.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// The project's name ([`project_name`] of its path), `None` while it was never saved (the
    /// interface writes *Untitled*).
    #[must_use]
    pub fn name(&self) -> Option<String> {
        self.path.as_deref().and_then(project_name)
    }

    /// Whether the document changed since it was opened or last saved (DG5; see the module
    /// documentation for undo). O(1).
    #[must_use]
    pub fn is_modified(&self) -> bool {
        // `None` (a recovered project, never saved since) equals no state: always modified. A
        // gesture still open (a drag) has changed the document before it is a step of the
        // history, so its state is not new yet: the document counts as modified meanwhile.
        self.saved != Some(self.editor.history_state()) || self.editor.in_gesture()
    }

    /// A job that saves a snapshot of the document to `path` (see the module documentation):
    /// the copy and the editor's history state. Nothing changes here until the answer comes
    /// ([`OpenProject::saved_at`]).
    ///
    /// # Complexity
    /// A copy that **shares** the voices' content (copy-on-write chunks, ADR-0022 §7) and
    /// duplicates the rest: measured about 0.51 M instructions for the normal reference score and
    /// 2.24 M for the heavy one (`orchestra-core-model`'s `benches/parts.rs`, `snapshot`), well
    /// within a frame. An edit made while the job is out copies only the chunk it touches. The
    /// encoding and the write are the worker's.
    #[must_use]
    pub fn save_job(&self, path: PathBuf) -> Job {
        let document = self.editor.document();
        Job::Write {
            path,
            state: self.editor.history_state(),
            document: Box::new(document.clone()),
        }
    }

    /// A job that writes a recovery copy of the document into the session directory `directory`
    /// (ADR-0054 AR3), described as made at `copied_at` seconds since the Unix epoch: the
    /// snapshot as for [`OpenProject::save_job`], with the project's file and name for the
    /// description.
    ///
    /// # Complexity
    /// The snapshot's (about 0.51 M instructions for the normal reference score, 2.24 M for the
    /// heavy one), plus the description's path and name, O(their length): the interface's part of
    /// an automatic save, measured by the benchmark `autosave`.
    #[must_use]
    pub fn copy_job(&self, directory: PathBuf, copied_at: u64) -> Job {
        let document = self.editor.document();
        Job::Copy {
            directory,
            revision: document.revision(),
            document: Box::new(document.clone()),
            description: Description::new(self.path(), self.name(), copied_at),
        }
    }

    /// A save of the snapshot taken at history state `state` succeeded: the project belongs to
    /// `path` from now on, and is no longer modified unless it changed since that snapshot. O(1).
    pub fn saved_at(&mut self, path: PathBuf, state: u64) {
        self.saved = Some(state);
        self.path = Some(path);
    }
}

/// Work on a project file that the interface hands to the worker thread (see the module
/// documentation), from a [`ProjectEffect::Run`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    /// Write `document` to `path` (ADR-0029 S13: a failure leaves the file there as it was).
    Write {
        /// The file.
        path: PathBuf,
        /// The editor's history state when the snapshot was taken.
        state: u64,
        /// The snapshot. Boxed: the jobs travel through a channel, and the other variant is a
        /// path.
        document: Box<Document>,
    },
    /// Read the project at `path`, with the full validation of ADR-0029 S8.
    Read {
        /// The file.
        path: PathBuf,
    },
    /// Write a recovery copy of `document` and its `description` into the session directory
    /// `directory` (ADR-0054 AR3, `orchestra_io::recovery::write_copy`).
    Copy {
        /// The session directory.
        directory: PathBuf,
        /// The document's revision when the snapshot was taken.
        revision: u64,
        /// The snapshot (boxed, as in [`Job::Write`]).
        document: Box<Document>,
        /// What the copy is.
        description: Description,
    },
    /// Remove the recovery copy from the session directory `directory` (ADR-0054 AR4,
    /// `orchestra_io::recovery::remove_copy`).
    RemoveCopy {
        /// The session directory.
        directory: PathBuf,
    },
}

impl JobAnswer {
    /// Whether this answers a recovery job ([`Job::Copy`], [`Job::RemoveCopy`]), which is the
    /// timer's, not the flow's. O(1).
    #[must_use]
    pub const fn is_recovery(&self) -> bool {
        matches!(self, Self::Copied { .. } | Self::CopyRemoved { .. })
    }
}

impl Job {
    /// Does the work, on the calling thread: the worker's, or the interface's in the tests and
    /// when no thread could be started.
    ///
    /// # Complexity
    /// O(size of the document) to encode, or to parse and validate, plus the file's reading or
    /// writing: for the heavy reference score natively about 168 ms to save and 396 ms to open.
    #[must_use]
    pub fn run(self) -> JobAnswer {
        match self {
            Self::Write {
                path,
                state,
                document,
            } => {
                let result = orchestra_io::save(&document, &path);
                JobAnswer::Written {
                    path,
                    state,
                    result,
                }
            }
            Self::Read { path } => {
                let result = orchestra_io::load(&path).map(Box::new);
                JobAnswer::Read { path, result }
            }
            Self::Copy {
                directory,
                revision,
                document,
                description,
            } => {
                let result =
                    orchestra_io::recovery::write_copy(&directory, &document, &description)
                        .map_err(CopyError::Save);
                JobAnswer::Copied { revision, result }
            }
            Self::RemoveCopy { directory } => {
                let result =
                    orchestra_io::recovery::remove_copy(&directory).map_err(CopyError::Remove);
                JobAnswer::CopyRemoved { result }
            }
        }
    }
}

/// Why a recovery copy could not be written or removed (ADR-0054 AR7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyError {
    /// The copy or its description could not be written (disk full, permission refused, the
    /// session directory gone); the previous copy, if any, is intact.
    Save(SaveError),
    /// The copy could not be removed.
    Remove(IoFailure),
    /// The job stopped in the middle, by a mistake of the program (a panic the worker caught).
    Stopped,
}

/// What a [`Job`] answered, for [`ProjectFlow::finished`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobAnswer {
    /// The answer of a [`Job::Write`].
    Written {
        /// The file.
        path: PathBuf,
        /// The history state of the snapshot written.
        state: u64,
        /// Whether it was written.
        result: Result<(), SaveError>,
    },
    /// The answer of a [`Job::Read`].
    Read {
        /// The file.
        path: PathBuf,
        /// The document read (boxed as in [`Job::Write`]), or why it could not be.
        result: Result<Box<Document>, LoadError>,
    },
    /// The answer of a [`Job::Copy`]: not the flow's, but the timer's ([`Autosave::written`]).
    Copied {
        /// The revision of the snapshot copied.
        revision: u64,
        /// Whether it was written ([`CopyError::Stopped`] if the job panicked).
        result: Result<(), CopyError>,
    },
    /// The answer of a [`Job::RemoveCopy`].
    CopyRemoved {
        /// Whether it was removed ([`CopyError::Stopped`] if the job panicked).
        result: Result<(), CopyError>,
    },
    /// A [`Job::Write`] or [`Job::Read`] stopped in the middle, by a mistake of the program (a
    /// panic the worker caught, module `worker`): nothing is known of its result.
    Stopped {
        /// The job's file.
        path: PathBuf,
        /// `true` for a [`Job::Write`], `false` for a [`Job::Read`].
        writing: bool,
    },
}

/// Why a step of the flow failed, for the interface to say in the user's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectError {
    /// *New* could not make a document (never happens, see [`NewDocumentError`]).
    New(NewDocumentError),
    /// The file at `path` could not be opened.
    Open {
        /// The file.
        path: PathBuf,
        /// Why.
        error: LoadError,
    },
    /// The project could not be saved to `path`; the file there, if any, is as it was.
    Save {
        /// The file.
        path: PathBuf,
        /// Why.
        error: SaveError,
    },
    /// Opening or saving `path` stopped in the middle by a mistake of the program
    /// ([`JobAnswer::Stopped`]). A save leaves the file there, if any, as it was (ADR-0029 S13:
    /// the new file only replaces it by a rename, at the very end).
    Stopped {
        /// The file.
        path: PathBuf,
        /// Whether it was a save (`false`: an opening).
        writing: bool,
    },
}

/// Why a recovery copy could not be opened (ADR-0054 AR6), for the interface to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryFailure {
    /// The copy could not be read as a project (missing, unreadable, damaged, newer).
    Open(LoadError),
    /// The reading stopped in the middle, by a mistake of the program ([`JobAnswer::Stopped`]).
    Stopped,
}

/// What waits for the project to be put away (saved, or its changes discarded).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Then {
    /// Make a new project.
    New,
    /// Ask for a project to open.
    Open,
    /// Close the window.
    Close,
}

/// The answer to "Save the changes?".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveAnswer {
    /// Save, then go on.
    Save,
    /// Throw the changes away and go on.
    Discard,
    /// Go back: nothing happens.
    Cancel,
}

/// The step the flow is in (see the module documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Nothing open.
    Idle,
    /// "Save the changes?" is open; the answer decides about the [`Then`].
    Asking(Then),
    /// The *Save as* chooser is open; after a save that succeeds, the [`Then`] if any.
    Saving(Option<Then>),
    /// "Replace it?" is open for `path`; after a save that succeeds, the [`Then`] if any.
    Replacing {
        /// The file that would be replaced (the chosen name with the extension added).
        path: PathBuf,
        /// What waits for the save.
        then: Option<Then>,
    },
    /// The *Open* chooser is open.
    Opening,
    /// A [`Job::Write`] is out; after an answer that says it succeeded, the [`Then`] if any.
    Writing(Option<Then>),
    /// A [`Job::Read`] is out.
    Reading,
    /// A [`Job::Read`] of a recovery copy is out (ADR-0054 AR6, [`ProjectFlow::recover`]): its
    /// document becomes the project recovered for the user's file `original`.
    Recovering {
        /// The user's file the copy belongs to (`None`: a project never saved).
        original: Option<PathBuf>,
    },
}

/// What the interface has to do next (see the module documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectEffect {
    /// Ask "Save the changes to «`name`»?" (`None`: the project was never saved, *Untitled*),
    /// and answer with [`ProjectFlow::save_answer`].
    AskToSave {
        /// The project's name.
        name: Option<String>,
    },
    /// Open the *Open* chooser, and answer with [`ProjectFlow::chosen`].
    ChooseOpen,
    /// Open the *Save as* chooser proposing `name` (`None`: *Untitled*), and answer with
    /// [`ProjectFlow::chosen`].
    ChooseSave {
        /// The name proposed, without the extension.
        name: Option<String>,
    },
    /// Ask "«file» already exists. Replace it?" for `path`, and answer with
    /// [`ProjectFlow::replace_answer`].
    ConfirmReplace {
        /// The file that would be replaced.
        path: PathBuf,
    },
    /// Hand this job to the worker thread, block the interface while it runs (ADR-0054 AR1), and
    /// answer with [`ProjectFlow::finished`].
    Run(Job),
    /// Say that something failed.
    Failed(ProjectError),
    /// The recovery copy could not be opened (ADR-0054 AR6): ask whether to discard it or leave
    /// it for later. The project is as it was.
    RecoveryFailed(RecoveryFailure),
    /// Close the window: the project was put away.
    Close,
}

/// The open project and the step it is in (see the module documentation).
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one pending request (close_waiting) and three one-shot signals the window takes \
              (put_away, recovered, replaced), each read and reset on its own"
)]
pub struct ProjectFlow {
    /// The project.
    project: OpenProject,
    /// The step.
    step: Step,
    /// A request to close the window that came while a job was out (see the module
    /// documentation): it runs after the answer.
    close_waiting: bool,
    /// The project was put away since the last [`ProjectFlow::take_put_away`]: saved by the user,
    /// or replaced by a new or opened one (its recovery copy is to be removed, ADR-0054 AR4).
    put_away: bool,
    /// A recovery copy became the project since the last [`ProjectFlow::take_recovered`]
    /// (ADR-0054 AR6): the interface moves the copy under its own session.
    recovered: bool,
    /// The project's document was replaced since the last [`ProjectFlow::take_replaced`]: a new,
    /// opened or recovered project took the place of the one before (F2.21a2, ADR-0061 NV1). The
    /// notation view then builds itself again from the new document; an edit of the same
    /// document is not a replacement (the view follows it through its change set).
    replaced: bool,
}

impl ProjectFlow {
    /// The flow holding `project`, idle.
    #[must_use]
    pub const fn new(project: OpenProject) -> Self {
        Self {
            project,
            step: Step::Idle,
            close_waiting: false,
            put_away: false,
            recovered: false,
            replaced: false,
        }
    }

    /// The open project.
    #[must_use]
    pub const fn project(&self) -> &OpenProject {
        &self.project
    }

    /// The open project, to change its document (the tests; the views from F2.21).
    pub const fn project_mut(&mut self) -> &mut OpenProject {
        &mut self.project
    }

    /// The step the flow is in.
    #[must_use]
    pub const fn step(&self) -> &Step {
        &self.step
    }

    /// *New*: asks about the changes first, if any; otherwise a new project replaces this one
    /// (or the error, if it could not be made). Ignored unless idle.
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn new_project(&mut self) -> Option<ProjectEffect> {
        self.start(Then::New)
    }

    /// *Open*: asks about the changes first, if any; otherwise asks for a file. Ignored unless
    /// idle.
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn open(&mut self) -> Option<ProjectEffect> {
        self.start(Then::Open)
    }

    /// Closing the window (Quit, the system's close button): asks about the changes first, if
    /// any; otherwise [`ProjectEffect::Close`]. Ignored while a question or a chooser is open (the
    /// window stays); **kept** while a job is out, and run after its answer (see the module
    /// documentation).
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn close(&mut self) -> Option<ProjectEffect> {
        if self.is_busy() {
            self.close_waiting = true;
            return None;
        }
        self.start(Then::Close)
    }

    /// Whether the project was put away since the last call, and forgets it: saved by the user
    /// (*Save*, *Save as*, or the save before *New*, *Open* or closing), or replaced by a new or
    /// opened project (ADR-0054 AR4: the recovery copy is then removed, and the timer waits for the
    /// next change). Throwing the changes away with *Don't save* is not a putting away by itself:
    /// the project stays until it is really replaced (a *Open* chooser cancelled afterwards keeps
    /// it, with its copy), and closing the window ends the session, which removes everything. O(1).
    #[must_use = "the answer is given only once: dropping it loses it"]
    pub fn take_put_away(&mut self) -> bool {
        std::mem::take(&mut self.put_away)
    }

    /// Whether a recovery copy became the project since the last call, and forgets it
    /// (ADR-0054 AR6): the interface then moves the copy under its own session, so that a second
    /// crash before saving loses nothing. Not a putting away: the copy is kept, not removed. O(1).
    #[must_use = "the answer is given only once: dropping it loses it"]
    pub fn take_recovered(&mut self) -> bool {
        std::mem::take(&mut self.recovered)
    }

    /// Whether the project's document was replaced since the last call, and forgets it (F2.21a2,
    /// ADR-0061 NV1): `true` after *New*, an opening or a recovery that put a new document in
    /// place, whatever the step that did it; `false` after a save (same document) or a step that
    /// was cancelled or failed (the document stays). The notation view builds itself again when
    /// it answers `true`. O(1).
    #[must_use = "the answer is given only once: dropping it loses it"]
    pub fn take_replaced(&mut self) -> bool {
        std::mem::take(&mut self.replaced)
    }

    /// *Recover* (ADR-0054 AR6): reads the recovery copy at `copy` on the worker, as an opening
    /// does; its document then becomes the project, belonging to the user's file `original`
    /// (`None`: never saved) and modified ([`OpenProject::recovered`]), and
    /// [`ProjectFlow::take_recovered`] answers `true` once. If the copy cannot be read, the
    /// answer is [`ProjectEffect::RecoveryFailed`] and the project stays. Ignored unless idle
    /// (the question is asked at start-up, before anything else).
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn recover(&mut self, copy: PathBuf, original: Option<PathBuf>) -> Option<ProjectEffect> {
        if self.step != Step::Idle {
            return None;
        }
        self.step = Step::Recovering { original };
        Some(ProjectEffect::Run(Job::Read { path: copy }))
    }

    /// Whether a job is out (writing or reading): the interface is blocked until its answer.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        matches!(
            self.step,
            Step::Writing(_) | Step::Reading | Step::Recovering { .. }
        )
    }

    /// Whether a request to close the window is waiting for the job's answer.
    #[must_use]
    pub const fn close_waiting(&self) -> bool {
        self.close_waiting
    }

    /// The answer of the job of the last [`ProjectEffect::Run`]: a save that succeeded makes the
    /// project saved at its snapshot's history state and goes on with what waited; a document read
    /// replaces the project; a failure is said, and what waited is dropped. Then a close that
    /// waited runs, if the flow is idle and nothing failed. Ignored unless that job is out (an
    /// answer that does not match the step changes nothing).
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn finished(&mut self, answer: JobAnswer) -> Option<ProjectEffect> {
        let effect = match (std::mem::replace(&mut self.step, Step::Idle), answer) {
            (
                Step::Writing(then),
                JobAnswer::Written {
                    path,
                    state,
                    result,
                },
            ) => match result {
                Ok(()) => {
                    self.project.saved_at(path, state);
                    self.put_away = true;
                    then.and_then(|then| self.proceed(then))
                }
                Err(error) => Some(ProjectEffect::Failed(ProjectError::Save { path, error })),
            },
            // A mistake of the program stopped the job that is out: said like any failure, and
            // nothing changed (what waited on a save is dropped, as after a failed save).
            (step @ (Step::Writing(_) | Step::Reading), JobAnswer::Stopped { path, writing })
                if writing == matches!(step, Step::Writing(_)) =>
            {
                Some(ProjectEffect::Failed(ProjectError::Stopped {
                    path,
                    writing,
                }))
            }
            // The recovery copy (ADR-0054 AR6): it becomes the project, modified, for the user's
            // file; not a putting away (the copy stays, moved by the interface).
            (Step::Recovering { original }, JobAnswer::Read { result, .. }) => match result {
                Ok(document) => {
                    self.project = OpenProject::recovered(*document, original);
                    self.recovered = true;
                    self.replaced = true;
                    None
                }
                Err(error) => Some(ProjectEffect::RecoveryFailed(RecoveryFailure::Open(error))),
            },
            (Step::Recovering { .. }, JobAnswer::Stopped { writing: false, .. }) => {
                Some(ProjectEffect::RecoveryFailed(RecoveryFailure::Stopped))
            }
            (Step::Reading, JobAnswer::Read { path, result }) => match result {
                Ok(document) => {
                    self.project = OpenProject::with_document(*document, Some(path));
                    self.put_away = true;
                    self.replaced = true;
                    None
                }
                Err(error) => Some(ProjectEffect::Failed(ProjectError::Open { path, error })),
            },
            // Not the job that is out (or a recovery job's answer, which is the timer's): the step is
            // put back as it was.
            (other, _) => {
                self.step = other;
                return None;
            }
        };
        let close = std::mem::take(&mut self.close_waiting);
        match effect {
            // Nothing else to show and nothing open: the close that waited goes on now.
            None if close && self.step == Step::Idle => self.close(),
            // A failure, a chooser, the window closing anyway: the waiting close is dropped.
            effect => effect,
        }
    }

    /// *Save*: writes over the project's file, or asks for one like *Save as* when it was never
    /// saved. Ignored unless idle.
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn save(&mut self) -> Option<ProjectEffect> {
        if self.step != Step::Idle {
            return None;
        }
        Some(self.save_then(None))
    }

    /// *Save as*: asks for a file, proposing the project's name. Ignored unless idle.
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn save_as(&mut self) -> Option<ProjectEffect> {
        if self.step != Step::Idle {
            return None;
        }
        self.step = Step::Saving(None);
        Some(ProjectEffect::ChooseSave {
            name: self.project.name(),
        })
    }

    /// The answer to "Save the changes?" (only while asking; ignored otherwise).
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn save_answer(&mut self, answer: SaveAnswer) -> Option<ProjectEffect> {
        let Step::Asking(then) = self.step else {
            return None;
        };
        self.step = Step::Idle;
        match answer {
            SaveAnswer::Save => Some(self.save_then(Some(then))),
            SaveAnswer::Discard => self.proceed(then),
            SaveAnswer::Cancel => None,
        }
    }

    /// A chooser's answer: the chosen path, or `None` when it was cancelled or could not open
    /// (the interface has already said why). Ignored unless a chooser was open.
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn chosen(&mut self, path: Option<PathBuf>) -> Option<ProjectEffect> {
        match std::mem::replace(&mut self.step, Step::Idle) {
            Step::Opening => path.map(|path| self.open_from(path)),
            Step::Saving(then) => {
                let path = path?;
                let with_extension = with_project_extension(path.clone());
                // The chooser confirmed `path` only: a different file that exists is asked
                // about. `try_exists` answers `false` when it cannot tell (no permission to look
                // in the folder): the save then fails with the system's own reason.
                if with_extension != path && with_extension.try_exists().unwrap_or(false) {
                    self.step = Step::Replacing {
                        path: with_extension.clone(),
                        then,
                    };
                    return Some(ProjectEffect::ConfirmReplace {
                        path: with_extension,
                    });
                }
                Some(self.write(with_extension, then))
            }
            // Not waiting for a chooser: the step is put back as it was.
            other => {
                self.step = other;
                None
            }
        }
    }

    /// The answer to "Replace it?": `true` saves over that file (then goes on), `false` drops the
    /// save and what waited for it. Ignored unless that question was open.
    #[must_use = "the effect must be carried out: a job to run, a question or a chooser to show, the window to close"]
    pub fn replace_answer(&mut self, replace: bool) -> Option<ProjectEffect> {
        match std::mem::replace(&mut self.step, Step::Idle) {
            Step::Replacing { path, then } => {
                if replace {
                    Some(self.write(path, then))
                } else {
                    None
                }
            }
            other => {
                self.step = other;
                None
            }
        }
    }

    /// Starts *New*, *Open* or closing from idle: the question first when there are changes.
    fn start(&mut self, then: Then) -> Option<ProjectEffect> {
        if self.step != Step::Idle {
            return None;
        }
        if self.project.is_modified() {
            self.step = Step::Asking(then);
            return Some(ProjectEffect::AskToSave {
                name: self.project.name(),
            });
        }
        self.proceed(then)
    }

    /// Saves to the project's own file (then goes on), or asks for one when it has none.
    fn save_then(&mut self, then: Option<Then>) -> ProjectEffect {
        if let Some(path) = self.project.path().map(Path::to_path_buf) {
            self.write(path, then)
        } else {
            self.step = Step::Saving(then);
            ProjectEffect::ChooseSave { name: None }
        }
    }

    /// Sends the job that writes the project to `path`; `then` waits for its answer
    /// ([`ProjectFlow::finished`]).
    fn write(&mut self, path: PathBuf, then: Option<Then>) -> ProjectEffect {
        self.step = Step::Writing(then);
        ProjectEffect::Run(self.project.save_job(path))
    }

    /// Does what waited, the project now being put away.
    fn proceed(&mut self, then: Then) -> Option<ProjectEffect> {
        match then {
            Then::New => match OpenProject::new() {
                Ok(project) => {
                    self.project = project;
                    self.put_away = true;
                    self.replaced = true;
                    None
                }
                Err(error) => Some(ProjectEffect::Failed(ProjectError::New(error))),
            },
            Then::Open => {
                self.step = Step::Opening;
                Some(ProjectEffect::ChooseOpen)
            }
            Then::Close => Some(ProjectEffect::Close),
        }
    }

    /// Sends the job that reads the file at `path`; its answer replaces the project, or says why
    /// it could not ([`ProjectFlow::finished`]): until then the project stays.
    fn open_from(&mut self, path: PathBuf) -> ProjectEffect {
        self.step = Step::Reading;
        ProjectEffect::Run(Job::Read { path })
    }
}
