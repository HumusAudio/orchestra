# ADR-0054 — Projects read and written on a worker thread, automatic saving, recovery after a crash

- **Status:** Accepted (owner, 2026-11-27; recommendations 1–8 of F2.14 presented in the
  briefing, the owner approved every one; then this text, with the details added while writing
  it, approved as it stands). Precisions AP1–AP7 of F2.14a approved by the owner on
  2026-11-27; precisions AQ1–AQ7 of F2.14b1 approved by the owner on
  2026-11-29; precisions AS1–AS5 of F2.14b2a–b approved by the owner on 2026-11-30; precision
  AT1 of the sixth codebase review approved by the owner on 2026-12-01.
- **Date:** 2026-11-27
- **Implements:** SCALETTA F2.14 and decision D13 (automatic saving already in Phase 2A, closed
  2026-11-08); ADR-0050 DG5 (opening and saving "move to a worker thread in that step"; choice 5
  of F2.12a5b: "a worker thread comes with the automatic save"); ADR-0029 S13 ("autosave and crash
  recovery stay in F2.14").
- **Builds on:** ADR-0029 (the project file v1 and its safe saving), ADR-0026 (the editor, the
  revision, gestures as open transactions), ADR-0050 DG1–DG4 and DG6–DG7 (dialogs, the blocking
  layer, the settings file and its directory), ADR-0040 (the window's timed wake-ups and the
  proxy), ADR-0045 (pointer shapes, F2.09e), ADR-0010 (versions, migrations, golden files).
- **Amends:** nothing.
- **Steps:** F2.14a (the worker thread) and F2.14b (automatic saving and recovery), see
  Consequences.

## Context

A musician who loses work stops using the program: that is why D13 brought automatic saving
forward to Phase 2A. Two limits recorded in F2.12a5b belong to the same step:

- **Opening and saving run on the interface's thread.** Measured with `orchestra-io`'s benchmarks:
  about 5.5 ms to save and 11 ms to open the normal reference score, but **168 ms and 396 ms** for
  the heavy one. The window freezes for that long: no redraw, no answer to the compositor.
- **Nothing survives a crash.** The last explicit save is all there is.

What exists, verified on 2026-11-27:

- `Document` is `Clone`. A full copy of it costs about the same as `Document::to_parts` (a copy
  into plain parts, measured in `benches/parts.rs`): **1.23 M instructions** for the normal score
  and **35.7 M** for the heavy one, about 0.3 ms and 10 ms here. Encoding the copy into JSON and
  writing it is what costs most, and that can happen anywhere.
- `orchestra_io::project::to_bytes` and `from_bytes` are pure functions; `save` writes with
  `safe_write` (a temporary file in the same directory, sync, atomic rename, directory sync).
- `crates/app/src/settings/mod.rs` already runs a writer thread: a channel of copies, the latest
  one written, the failures sent back, a synchronous fallback if the system refuses a thread.
- The window has a blocking layer for the file chooser (ADR-0050 DG4, precision 4 of F2.12a5a):
  nothing reaches the widgets under it, and requests to close are ignored while it is up.
- The window wakes at the earliest of the interface's and the settings store's wake-ups
  (precision 2 of F2.12a4a).
- Rust 1.99 (the workspace's `rust-version`) has **`std::fs::File::try_lock`**, stable since
  1.89.0: `flock(LOCK_EX | LOCK_NB)` on Unix, `LockFileEx(LOCKFILE_EXCLUSIVE_LOCK |
  LOCKFILE_FAIL_IMMEDIATELY)` on Windows. The system releases such a lock when the process ends,
  however it ends (a crash, `kill -9`, the power button excepted), because the lock belongs to the
  open file handle. No `unsafe`, no crate.

### What others do (checked on 2026-11-27)

- **MuseScore**: an automatic save every **2 minutes** by default (the default in MuseScore 3's
  `preferences.cpp`; MuseScore 4 keeps the option under *Preferences → Save & publish → Auto
  save*), into a copy beside its own data, not over the score; at the next start after a crash it
  offers to restore the unsaved scores.
- **LibreOffice**: *Save AutoRecovery information every* **10 minutes** by default (15 before
  5.1), a timer that starts when the document is first modified and saves while the program is
  idle; a recovery dialog at the next start. Its separate "autosave over the original" is off by
  default.
- **Cubase / Nuendo**: *Auto Save* writes numbered backup projects in the project folder at a
  chosen interval and keeps a chosen number of them (its default interval not checked here).

Notation programs and office suites write a **recovery copy** in the program's own data, never
over the user's file, and offer it after a crash; nobody makes the automatic save overwrite the
original without being asked.

## Decision

### AR1 — One worker thread reads and writes projects (F2.14a)

- `orchestra-app` gets one **project I/O thread**, started at the first request, with the same
  shape as the settings writer: a channel of requests, executed **one at a time, in order**, and a
  channel of answers that wakes the window through its proxy (ADR-0040 W3). If the system refuses
  the thread, the request runs on the interface's thread as today: slower, nothing lost.
- **Saving** (manual): the interface's thread makes a **snapshot** (`Document::clone`, ≈ 0.3 ms
  normal, ≈ 10 ms heavy) and sends it with the path; the worker encodes it and writes it with
  `safe_write`. The revision of the snapshot is sent along, so that when the answer comes the
  project becomes "saved at revision *r*": edits made meanwhile (an automatic save, AR4) still count
  as modified.
- **Opening**: the worker reads the file and builds the document (`from_bytes`, so the full
  validation of ADR-0029 S8 too) and sends back the document or the typed error; the interface's
  thread only swaps the open project.
- While a **manual** save or an opening runs, the window shows the **blocking layer** of DG4 (the
  same layer: nothing reaches the widgets, the menu bar and the shortcuts are off) and the pointer
  takes a new shape, **`PointerShape::Wait`** (winit's `CursorIcon::Wait`). Requests to close the
  window wait: they are kept and run when the answer comes (the question about unsaved changes
  included), never dropped and never answered twice.
- What waited on a save (New, Open, closing, F2.12a5b's `Then`) runs when the save's answer says
  it succeeded, exactly as today after a synchronous save.
- **Why a snapshot and not the document itself**: the document stays editable on the interface's
  thread (and the automatic save must never stop editing, AR4); a shared document would need a
  lock on every edit, against CLAUDE.md §5's spirit. The copy is the cheapest part of the whole
  operation and is measured by a benchmark.

Rejected: a thread per request (two saves of the same file could cross); `async` with an
executor (a dependency for one thread); encoding on the interface's thread and only writing on
the worker (the encoding is the slow part).

### AR2 — Where recovery copies live: the program's own state directory

| System | Directory |
|---|---|
| Linux and other Unix | `$XDG_STATE_HOME/orchestra/recovery/`, or `$HOME/.local/state/orchestra/recovery/` when it is unset, empty or not absolute |
| Windows | `%LOCALAPPDATA%\Orchestra\Recovery\` |
| macOS | `$HOME/Library/Application Support/Orchestra/Recovery/` |

Our own code in `io`'s `platform/`, beside `config_dir` and with its rules (environment variables
only, `std::path`, testable by value, `None` when nothing is usable). Why these: XDG's *state*
directory is defined for "state data that should persist between application restarts … current
state of the application that can be reused on a restart (… open files, undo history …)" (XDG
Base Directory 0.8); on Windows the **local** application data, not the roaming one, because a
recovery copy belongs to this computer's crash and must not travel with the user's profile; on
macOS Apple's place for an application's own files, as for the settings. With no usable directory
the program runs without automatic saving, says so once (an information dialog at start-up) and
the switch in the Preferences shows it is unavailable.

Rejected: **a copy beside the project** (Word's `~$` files, Cubase's backups): it litters the
user's folders and synchronised folders, fails in read-only folders, and has no place for a
project never saved.

### AR3 — What a recovery copy is: the project file v1 and a small description

Each running process owns one **session directory**, `recovery/<session>/`, where `<session>` is
made of the start time and the process ID (unique on this computer, readable when looking at the
folder). In it:

- `session.lock` — an empty file held with an exclusive `try_lock` for the whole life of the
  process (AR5);
- `project.orchestra` — the open project's **whole document in the project format v1** of
  ADR-0029, written with `safe_write` (so a crash in the middle of an automatic save leaves the
  previous copy intact);
- `recovery.json` — a small description in a **new versioned format** (first field
  `"orchestra_recovery": 1`, then the original file's path or `null` for a project never saved,
  the project's name, the time of the copy in UTC seconds, and the program's version as
  information). It is written **after** the copy, also with `safe_write`, so a description always
  names a complete copy.

The undo history is **not** saved (ADR-0029 S7, D08): a recovered project starts with an empty
history, as an opened one does. The description follows CLAUDE.md §9 like every format: version,
migrations through the shared engine of `migration.rs`, a golden file of version 1, strict
reading (an unknown field is a damaged description, AR6).

Rejected: **a journal of commands** replayed on the last save (the history stores edits, not
commands, ADR-0026 §1; the journal would need its own serialisation of every edit, a second format
to keep in step with the model, and one bad entry would lose everything after it); **only the
description, pointing at the original** (a project never saved has nothing to point at).

### AR4 — When the automatic save runs

- A **timer starts at the first change after the last save** (manual or automatic): the revision
  differs from the revision of the last copy. When it expires, if the project is still modified
  and **no gesture is open** (ADR-0026 §4: a drag in progress is not a state to save; the save
  waits for the gesture to end), the interface's thread makes a snapshot and the worker writes
  the copy. **Editing never stops**: no blocking layer, no pointer shape, nothing on screen.
- Default **every 2 minutes** (MuseScore's default; LibreOffice's 10 minutes risk more work).
- The **Preferences** (a new group in an existing section, its place fixed in F2.14b with the
  texts) have a switch *Save automatically* (on by default) and the minutes, **1 to 60**, saved in
  the settings file (DG6). How the new entries enter the settings file (version 1's lenient
  reading, or version 2 with a migration) is checked against ADR-0050 DG6 while writing F2.14b
  and presented to the owner then.
- A manual save that succeeds **removes the recovery copy** (there is nothing left to recover) and
  resets the timer. So does closing the project with *Don't save*, and opening or creating another
  project.
- The automatic save never writes over the user's file.

### AR5 — How a crash is recognised: a lock held by the system

- At start-up the program creates its session directory and **locks** `session.lock`
  (`File::try_lock`). The lock lives as long as the process; the system drops it when the process
  ends, normally or not.
- On a **normal exit** (the loop ends after the project was closed), the program removes its
  session directory.
- At start-up, after creating its own session, the program looks at the other session
  directories. For each one it tries the lock:
  - **lock taken** → another Orchestra is running (two processes of one user are allowed,
    ADR-0050 DG6): left alone;
  - **lock obtained** → that process ended without cleaning up, so it **crashed** (or was killed):
    if the directory holds a complete copy (a description naming an existing copy), it is offered
    (AR6); if not (it crashed before its first automatic save), the directory is removed silently.
  The lock obtained is kept until the question about that copy is answered, so a second Orchestra
  starting at the same moment cannot offer the same copy twice.
- **Why a lock and not a PID file**: process IDs are reused (a PID file can name a living
  stranger), and asking whether a process is alive needs `unsafe` (`kill(pid, 0)`,
  `OpenProcess`) or a crate. The lock answers the right question, "is the owner still there?",
  with the standard library alone, on the three systems.
- Recorded limits: a recovery directory on a network file system whose locks do not work would
  make every copy look orphaned or never orphaned (the directories of AR2 are local by design);
  on Windows a lock is mandatory, on Unix advisory: only Orchestra opens these files, so both
  behave the same for us.

### AR6 — The question at start-up

When a crashed session's copy is found, after the main window opens and before anything else, the
program asks (one of our questions, DG3):

- title *Recover unsaved changes?*; message *Orchestra closed unexpectedly. Do you want to recover
  the unsaved changes to “Name”?*, with the copy's date and time as a detail;
- buttons **Recover** (default), **Discard** (destructive), **Later** (cancel role: Escape presses
  it). *Later* leaves the copy where it is, unlocked, to be offered at the next start.
- **Recover** opens the copy through the worker (AR1) as the open project, **with the original
  file's path** and **marked modified**: the title shows the mark, and the user's file is written
  only by an explicit *Save*. A project never saved comes back as *Untitled*, modified. The copy
  stays where it is (moved under the new session) until the project is saved or closed, so a
  second crash before saving loses nothing.
- **Discard** removes the copy; *Discard* is destructive and never the default, and since it
  loses work it asks no second question (the first question is already that question).
- If **several** crashed sessions hold copies, the **most recent** is offered; the others stay for
  the next start (one window holds one project).
- A copy that **cannot be read** (a damaged description or project file, a newer format): an
  error dialog naming the reason, with **Discard** and **Later**.
- If the original file was changed **after** the copy (its modification time is later), the
  question's detail says so; recovering still opens the copy, and saving it over the original is
  the user's choice.
- Nothing is ever removed automatically without the user's answer.

### AR7 — When the automatic save fails

A failed automatic save (disk full, permission refused, the directory gone) shows an **error
dialog the first time** (*Your work could not be saved automatically*, with the reason the user
can act on, as in choice 6 of F2.12a5b), and then nothing until an automatic save succeeds again;
after a success, the next failure is reported again. A dialog every two minutes would be worse
than the failure. The project stays modified; manual saving is unaffected.

### AR8 — The developers' log stays for later

The open decision S4 of F2.12a2 (where the developers' details of an error go) is **not** settled
here: the errors of this ADR show the translated reason, as every error so far. A log is a subject
of its own and gets its own step, to be placed in SCALETTA.

### AR9 — Tests and measurements

- `orchestra-io`: the recovery directory per system with made-up environments; the description's
  round trip, golden file, strict reading, truncations never panicking.
- `orchestra-app`, on real files in scratch directories, without a window: the worker's order,
  answers and fallback; the snapshot's revision (an edit during a save leaves the project
  modified); the timer (no save while a gesture is open, none when not modified, a reset by a
  manual save); the lock (a session held by a live handle is left alone, a released one is
  offered); recover, discard, later, several copies, a damaged copy; the removal on a manual save,
  on *Don't save*, on a normal exit; the first-failure-only dialog.
- **A crash for real**: a test starts a child process (the test binary itself, in a mode of its
  own) that makes a session and a copy and is then killed; the parent must find the copy offered.
  This proves AR5 on the three systems in CI.
- Benchmarks (ADR-0017): the snapshot (`Document::clone`) of the normal and heavy scores; the
  instructions spent on the interface's thread by an automatic save. Budget: the interface's part
  of an automatic save of the normal score well under one frame (16 ms); the heavy score's is
  recorded.
- Checks by hand by the owner: a heavy score opened and saved without the window freezing; a real
  crash (the process killed) and the question at the next start.

## Alternatives rejected

Listed with each choice: a thread per request, `async`, encoding on the interface's thread (AR1);
a copy beside the project (AR2); a journal of commands, a description only (AR3); a PID file
(AR5); overwriting the user's file automatically (AR4, as nobody does); a dialog at every failure
(AR7); the log now (AR8).

## Consequences

- SCALETTA: F2.14 is split in **F2.14a** — AR1: the worker thread, snapshots, opening and manual
  saving off the interface's thread, the blocking layer and `PointerShape::Wait`, the benchmark of
  the snapshot — and **F2.14b** — AR2–AR7: the recovery directory, the session and its lock, the
  description format, the timer, the Preferences' entries, the question at start-up, the failure
  dialog, the guides' part on automatic saving and recovery.
- `orchestra-io` gains a fourth file format (the recovery description) with the obligations of
  every format, and a second directory function in `platform/`.
- `orchestra-ui` gains `PointerShape::Wait`.
- New texts in the six catalogues, with terminology research (*save automatically*, *recover*,
  *discard*, *later*, *closed unexpectedly*, the failure's message).
- The limits of F2.12a5b about the interface's thread are lifted; the one about "modified after
  change and undo" (F2.22) stays.
- Recorded limits: one recovery copy per process (one window, one project); the undo history does
  not survive a crash; locks on network file systems (AR5).

## Precisions of the implementation (F2.14a, approved by the owner on 2026-11-27)

- **AP1, the snapshot costs much less than estimated.** Measured (`orchestra-core-model`'s
  `benches/parts.rs`, `snapshot`): `Document::clone` costs **0.51 M instructions** for the normal
  score and **2.24 M** for the heavy one, not the 1.2 M and 36 M of `to_parts` assumed in the
  Context. The voices' content lives in shared, copy-on-write chunks (ADR-0022 §7), so the copy
  shares them and an edit afterwards copies only the chunk it touches. The budget of AR9 is met
  with a wide margin, also for the heavy score.
- **AP2, how the window is woken: `WindowWaker`** (a precision of ADR-0040 W3). A new public type
  of `orchestra-ui`, `Clone + Send`, wrapping the event loop's proxy; the window hands it to the
  app once with a new `WindowApp::attach_waker` (default: dropped), before the first layout.
  `wake()` sends an empty event (`ShellEvent::Wake`): the batch it starts calls
  `WindowApp::advance` first, where the app takes its worker's answers, and then the window takes
  the app's requests, pointer and damage as after any event of the app. The answers stay in the
  app's own channel: carrying them in the window's event type would make `orchestra-ui` know the
  app's types.
- **AP3, the busy layer** (a precision of ADR-0045, beside the file chooser's of ADR-0050 DG4).
  `Ui::begin_busy`, `Ui::end_busy`, `Ui::is_busy`: the chooser's empty modal layer, plus the wait
  pointer over the whole window and the window's accessibility node marked **busy** (AccessKit's
  `busy`, ARIA's `aria-busy`); not listed among `Ui::dialogs` nor as a dialog for assistive
  technologies. `end_busy` finds again what is under the pointer, so the shape is right at once.
- **AP4, `PointerShape::Wait`** becomes `winit`'s `CursorIcon::Wait`; on macOS `winit` 0.30.13 gives
  AppKit's "busy but clickable" cursor, the closest the system has.
- **AP5, a job that panics** (a bug) is caught by the worker (`catch_unwind`; the workspace builds
  with unwinding) and answered `JobAnswer::Stopped`, which the flow reports as
  `ProjectError::Stopped`: the operation's title and the existing message "This is a mistake in
  Orchestra: please report it.", so no new text; the interface is never left blocked, and the
  window, whose close waits for the answer, can always close.
- **AP6, what a waiting close does after the answer**: it runs only if the job succeeded and the
  flow is idle (closing, or asking if the project changed meanwhile); after a failure the error is
  shown and the close is dropped, and the user decides again.
- **AP7, the module layout**: `crates/app/src/project.rs` became `project/mod.rs` with
  `project/worker.rs` (`ProjectWorker`); the flow's new public items are `Job`, `JobAnswer`,
  `Step::Writing`, `Step::Reading`, `ProjectEffect::Run`, `ProjectError::Stopped`,
  `ProjectFlow::finished`, `is_busy`, `close_waiting`, `OpenProject::save_job` and `saved_at`
  (`save_to` is gone).

## Precisions of the implementation (F2.14b1, approved by the owner on 2026-11-29)

The owner approved on 2026-11-29 the recommendations of the analysis of F2.14b: the check by hand
through an example that crashes on purpose, the settings file's version 2, a new Preferences
section *Saving*, the copy's age instead of its date and time, and the split of F2.14b in F2.14b1
(the engine, nothing visible) and F2.14b2 (the interface). The precisions below are how F2.14b1
wrote them.

- **AQ1, the recovery jobs on the same worker** (AR1, AR4). The copy and its removal are two new
  jobs of the project worker, `Job::Copy` (the snapshot, its revision and the description) and
  `Job::RemoveCopy`, run in order with the user's saves and openings: a removal sent after a manual
  save can never be overtaken by a copy still being written, which would leave behind, and offer
  after a crash, the copy of a project that was saved. Their answers (`JobAnswer::Copied`,
  `JobAnswer::CopyRemoved`, `JobAnswer::is_recovery`) are the timer's, never the flow's, and never
  block the interface; a panic in them answers `CopyError::Stopped`. A copy whose project is put
  away while it is written is marked stale: its answer does not count as a copy on disk, and its
  failure is not reported.
- **AQ2, the settings file's version 2** (AR4, DG6). `"autosave": { "enabled": true, "minutes": 2 }`
  is a new version, with the migration `v1 → v2` writing the defaults and golden files of both
  versions, not a field added to version 1: CLAUDE.md §9 asks it for every change of a format, and
  an older Orchestra keeps a newer file read-only instead of writing it back without the entry. A
  minute count outside 1–60, a fraction or a wrong type fall back to the default alone (DG6).
- **AQ3, two Orchestras starting at the same moment** (AR5). Creating a session's directory and
  locking its file are two steps: a scan never removes a crashed session **without a copy** whose
  lock file is younger than one minute (the shortest interval; it may be a process starting right
  now), it only releases it; and a starting session that finds its own new lock taken tries again,
  at most 20 × 5 ms, once, at start-up. A directory without a lock file is opened with one. On
  Windows every removal closes the lock's handle before removing the directory.
- **AQ4, the timer's details** (AR4). A copy that cannot run when due (a gesture open, a manual save
  or an opening out, the previous copy still out) is looked at again **one second** later, so a
  long drag wakes the window once a second, not on every frame. A change made after a batch's
  `advance` wakes the window at once, so that the timer starts from it
  (`Autosave::needs_tick`). "Put away" (the copy removed, the timer waiting) means a manual save
  that succeeded, or a new or opened project replacing this one; *Don't save* alone is not (a
  cancelled *Open* chooser keeps the project, and its copy), and closing ends the session, which
  removes everything. Turning the automatic save off forgets the timer but keeps a copy already
  on disk; a new interval restarts a running timer from the change of setting.
- **AQ5, paths that are not Unicode** (AR3). JSON cannot hold them: such an original path is not
  recorded (`original: null`), and the project comes back as *Untitled*, its content intact. A
  recorded limit.
- **AQ6, the description's form** (AR3). Fields `orchestra_recovery`, `original`, `name`,
  `copied_at` (whole seconds since the Unix epoch, UTC), `written_by`; strict reading as written;
  at most 64 KiB read. The session's directory is named `YYYYMMDDTHHMMSSZ-<pid>` in UTC (with
  `-1`, `-2` … if taken), the date computed by our own `civil_from_days` (Howard Hinnant's
  public-domain algorithm) rather than with a calendar crate.
- **AQ7, for F2.14b2** (AR4, AR6; approved as recommendations). The Preferences get a new section
  **Saving** after *Language* (none of the existing four fits), with the switch and a slider of
  1–60 minutes, unavailable with a line of explanation when there is no recovery directory; the
  question shows the copy's **age** ("5 minutes ago", Fluent plurals) instead of a date and time,
  since the standard library has no time zone and a crate would be needed for it; a recovered
  project is modified until saved (`OpenProject`'s saved revision becomes optional); the check by
  hand uses an example, `cargo run -p orchestra-app --example crash`, that makes a modified
  project, lets the real code copy it into the real recovery directory and aborts.

## Precisions of the implementation (F2.14b2a–b, approved by the owner on 2026-11-30)

The owner approved on 2026-11-30 the split of F2.14b2 in F2.14b2a (the question at start-up) and
F2.14b2b (the failure's dialog, the notice, the Saving section), and the choices of both analyses.
The precisions below are how the two steps wrote them.

- **AS1, the question at start-up** (AR6; choices B–D of F2.14b2a). The copy is opened where it
  is and moved under this session only once read (moving it first would put an unreadable copy
  where a normal exit removes it); a move that fails leaves the project recovered and the copy
  where it was, written to the standard error at exit (AR8); a *Discard* that fails says why in an
  error dialog. Only the most recent crashed session is offered; the others are released and wait
  for the next starts.
- **AS2, when a notice of the automatic save opens** (AR2, AR7; choice B of F2.14b2b). The error
  of the first failure, and the notice that automatic saving is not available, open only when
  nothing holds the user: no dialog (the Preferences included), no file chooser, no busy layer, no
  menu, no captured pointer, no gesture of the project. Until then they wait, and the input that
  ends what held the user starts the batch that shows them. Dialogs are a stack and closing one
  closes those above it: an error over a question would vanish with its answer, unread.
- **AS3, automatic saving not available** (AR2; choice C of F2.14b2b). Two cases, one notice: the
  system names no directory, or the session cannot start in it. An information dialog at every
  start, with the reason the user can act on and the folder when there is one; the Saving section
  shows the same title and reason with its controls disabled. The crashed sessions are not looked
  at then: without a session of its own the program could not take a recovered copy in.
- **AS4, the reasons** (AR7; choice 6 of F2.12a5b). A permission refused or a read-only disk:
  *Orchestra isn't allowed to write in the folder for its recovery copies*; a full disk or a quota:
  the save's sentence; anything else: a sentence of its own; a copy that could not be encoded or a
  job stopped by a mistake of the program: the save's "please report it". The error says the work
  is not lost and that the message will not come back until a copy succeeds.
- **AS5, the Saving section** (AQ7; choice D of F2.14b2b). In a vertical scroll area: an
  introduction, the switch, the interval as a sentence (*Save a copy every 2 minutes*, a plural
  formatted once per language for the sixty values) above its slider (disabled with the switch
  off), and the folder of the copies; no *Restore defaults*. `orchestra-ui` gains
  `Ui::pointer_captured`, `Toggle::is_enabled` and `Slider::is_enabled`.

## Precision of the sixth codebase review (approved by the owner on 2026-12-01)

- **AT1, when an answer of the worker thread is taken** (AR1). Right after a job is sent, the
  interface takes only the answers of jobs run on its own thread (no worker thread, or one that
  is gone): `ProjectWorker::take_ran_here`. The worker thread's answer is always taken in a
  later batch, which its waker starts at once. Until then it was taken too if it had already
  arrived, so on a fast machine the busy state (the layer, the wait pointer) could last no batch
  at all: nothing the user could notice, but the tests that look at that state, and those that
  wait for the job, failed now and then (about once in thirty runs, on macOS in CI and locally).
  For the user nothing changes: the wake-up that follows the answer is immediate.
