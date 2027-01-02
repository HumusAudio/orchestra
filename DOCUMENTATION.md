# Orchestra — developer documentation

This is the developer documentation of Orchestra, written in American English. Its Italian twin is
`DOCUMENTAZIONE.md`: the two files say the same things with **the same structure** (same headings
at the same levels, same code blocks, byte for byte); only the language of the prose changes. A
Claude Code hook and `cargo xtask check` both verify this, so the two can never drift apart.

The *why* behind each big decision is in the ADRs (`docs/adr/`); the crate map is in
`docs/ARCHITECTURE.md`; the state of the work is in `ROADMAP.md`. This document explains *what is
in each file and how it works*, in a conversational way, with real snippets. It grows with the
code: whoever changes a source file updates the matching section here, in both languages, in the
same step.

## Where things are

The repository after Phase 0 looks like this:

```text
orchestra/
├── Cargo.toml              workspace manifest: members, shared metadata, lints, dependencies
├── Cargo.lock              exact dependency versions (committed: we build an application)
├── rustfmt.toml            formatter settings (edition repeated for single-file rustfmt)
├── clippy.toml             clippy settings (test exemptions, domain words for doc lints)
├── deny.toml               cargo-deny policy: licenses, sources, duplicates, advisories
├── .cargo/config.toml      the `cargo xtask` alias
├── .gitattributes          LF line endings everywhere, binary assets untouched
├── .gitignore              build output, generated PDFs, editor files, secrets
├── .github/workflows/      CI: cargo xtask check on 3 OS, guides as artifacts
├── .githooks/commit-msg    enforces the `User-visible: yes|no` trailer
├── .claude/settings.json   Claude Code: sandbox network, rustfmt and documentation hooks
├── scripts/                helper scripts used by the hooks
├── crates/                 the program, one crate per responsibility
├── xtask/                  project automation (`cargo xtask …`)
├── assets/fonts/           bundled OFL fonts (text, code, SMuFL music font)
├── assets/logo/            the only Orchestra logo (outlined SVG, single colour)
├── docs/                   ADRs, architecture, i18n process, user guide sources
├── spikes/                 Phase 0 evaluation prototypes (separate workspace, never shipped)
├── CLAUDE.md               permanent rules for every development session
├── ROADMAP.md              status, next steps, open decisions
├── DOCUMENTAZIONE.md       this document, in Italian
└── DOCUMENTATION.md        this document, in English
```

## The Cargo workspace

### The root manifest

`Cargo.toml` declares the workspace. A few choices deserve an explanation.

**Directories and package names.** Each crate lives in `crates/<responsibility>/` (the automation
tool in `xtask/`, as the cargo-xtask convention wants). Package names carry an `orchestra-`
prefix: `crates/io` is the package `orchestra-io`, imported in Rust as `orchestra_io`. Bare names
like `io` or `ui` would be confusing next to `std::io` and would clash with crates.io if we ever
published something.

**Shared metadata.** Version, edition, minimum Rust version, license and repository are written
once in `[workspace.package]` and inherited by every crate:

```toml
[workspace.package]
version = "0.0.0"
edition = "2024"
rust-version = "1.99"
license = "GPL-3.0-or-later"
repository = "https://github.com/HumusAudio/orchestra"
publish = false
```

Edition 2024 is the newest stable edition (rustc 1.99.1 rejects `2027`, checked on 2026-10-28).
`rust-version` is the toolchain we develop with; it is bumped deliberately, together with the CI
toolchain, instead of drifting. `publish = false` prevents an accidental `cargo publish`.

**Internal dependencies.** Every crate is listed in `[workspace.dependencies]` with its path, and
members refer to it with `orchestra-core-time.workspace = true`. Moving a crate then means
changing one line. External dependencies are listed in the same table, each with a comment saying
who checked it and where it is justified.

**Resolver 3.** It is already the default for edition 2024, but we write it explicitly: it makes
dependency resolution aware of `rust-version`, preferring versions that compile with our minimum
toolchain.

**Release profile (ADR-0035).** Optimised builds (`cargo build --release`, and the benchmarks,
whose `bench` profile inherits from `release`) use **one codegen unit per crate** instead of
Cargo's default 16:

```toml
[profile.release]
codegen-units = 1
```

Why: with 16 units LLVM optimises each crate in 16 separate pieces, and a non-generic function is
inlined into another piece only if it is marked `#[inline]`. Which function ends up in which piece
depends on how the source files are split, so a pure refactoring can change the generated code:
splitting `document.rs` into a directory made `to_parts` 6% slower without touching the code.
With one unit the optimiser sees the whole crate and the file layout stops mattering. The
measurements in ADR-0035 (all 97 benchmarks): 2.6% fewer instructions on average, no benchmark
worse by more than 2.0%, a binary 30% smaller, benchmark builds no slower. The price is that a
single release binary takes about twice as long to build. Thin and fat LTO were measured too and
rejected: thin LTO triples the build time for a similar gain, and fat LTO makes three benchmarks
slower by more than the 5% gate. Everyday builds (`dev`, `test`, `cargo xtask check`) are not
affected.

### Lints: the rules the compiler enforces

The `[workspace.lints]` tables turn the code-style rules of `CLAUDE.md` into compiler errors, so
they do not depend on anybody's memory:

```toml
[workspace.lints.rust]
missing_docs = "deny"
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
missing_docs_in_private_items = "deny"
undocumented_unsafe_blocks = "deny"
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
```

- `missing_docs` (rustc) covers the public API; `missing_docs_in_private_items` (clippy) covers
  everything else: every function, struct, field and constant, even private, needs a doc comment.
- `undocumented_unsafe_blocks` requires a `// SAFETY:` comment on every `unsafe` block.
- `unwrap_used`, `expect_used` and `panic` forbid panicking shortcuts in library code: errors are
  typed and returned. `clippy.toml` lifts these three inside `#[test]` functions, where a failed
  assertion *is* the way to report an error.
- `dbg_macro`, `todo` and `unimplemented` are warnings locally, but `cargo xtask check` runs clippy
  with `-D warnings`, so in CI they are errors too.

The **pedantic** group is enabled, with three lints silenced (`module_name_repetitions`,
`must_use_candidate`, `similar_names`) and a comment in `Cargo.toml` explaining each choice; the
owner approved this selection on 2026-10-30 (SCALETTA step F0.16, decision D01). The cast lints
stay on deliberately: audio and time code converts between sample counts, frames and floats, and
every lossy conversion must be visible.

On top of pedantic, a few lints are picked one by one from clippy's `restriction` group (never
enabled as a whole: its lints contradict each other by design) and from rustc:

```toml
string_slice = "deny"                     # slicing a str off a char boundary panics
get_unwrap = "deny"                       # v.get(i).unwrap() is an unwrap in disguise
unreachable = "deny"                      # unreachable!() is a panic with another name
allow_attributes_without_reason = "warn"  # every silenced lint says why
allow_attributes = "deny"                 # silence with #[expect], never #[allow] (ADR-0055)
print_stdout = "warn"                     # libraries never print
print_stderr = "warn"
exit = "warn"                             # libraries never end the process
mem_forget = "warn"                       # nor leak on purpose
```

- The first three complete the "no panics in library code" rule, so they are `deny` like it.
- `allow_attributes_without_reason` means a silenced lint must carry its explanation:
  `#[expect(clippy::panic, reason = "...")]`. It is our "comment every choice" rule, checked.
- `allow_attributes` (ADR-0055, 2026-12-01) forbids `#[allow]`: a lint is silenced with
  `#[expect]`, which fails the build when the lint no longer fires, so a silencing that has
  become useless is removed in the commit that made it useless. The fifth codebase review found
  128 of the 352 `allow` of the time silencing nothing. Code compiled differently per platform or
  for tests writes `#[cfg_attr(<where the lint fires>, expect(...))]`; the shared `tests/common`
  modules alone keep `#![allow(dead_code)]`, because each test file that includes them uses only
  some helpers (clippy does not report inner attributes).
- Libraries do not print: output belongs to whoever calls them. The `app` crate lifts the two
  print lints in its root (with a reason), because the executable is where terminal output
  belongs. This will matter for plugin bridges too, whose stdout must stay clean (ADR-0011).
- On the rustc side: `unreachable_pub` (an item marked `pub` that nobody outside the crate can
  reach looks like public API but is not: use `pub(crate)`), `unused_qualifications` and
  `missing_debug_implementations` (every public type implements `Debug`, for error messages and
  test failures).

Two stricter lints are attributes at the top of crate roots, because a crate that says
`[lints] workspace = true` cannot add its own table:

```rust
// crates/core-time/src/lib.rs
#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]
// every other library crate (core-model since F0.16, the rest since the sixth codebase review)
#![deny(clippy::indexing_slicing)]
```

`indexing_slicing` forbids `v[i]` (it panics when `i` is out of range: use `get` or iterate);
`arithmetic_side_effects` forbids plain `+ - *` on integers in `core-time`, so every operation on
the rational type goes through checked arithmetic and the overflow policy of ADR-0005, designed in
step F1.01. `clippy.toml` exempts tests from `indexing_slicing` and from the print lints.

`indexing_slicing` covered only `core-time` and `core-model` until the sixth codebase review
(P1.3, owner's decision): turned on everywhere, it found 24 indexes that could panic in library
code (12 in the MIDI writer, 9 in the playback's tuning table, 2 in the MIDI byte writer, 1 in the
renderer). They now use `get` and iterators; the one index left is in a constant's initializer,
which the compiler evaluates (an index out of range there is a compile error, not a panic), with
an `expect` saying so.

Rejected, with reasons in `Cargo.toml`: the `nursery` group (lints still in development, which
would break CI on toolchain updates) and `as_conversions` (the pedantic cast lints already flag
the dangerous conversions).

`unsafe_code` is not in the workspace table. Each crate's root starts with
`#![forbid(unsafe_code)]`, except `audio-engine`, `plugin-host` and `io`, the three crates that will
talk to C APIs. A workspace-level `forbid` could not be relaxed for just those three, and the
attribute makes the exception visible right at the top of the crate. Those three start with
`#![deny(unsafe_code)]` instead: `unsafe` is still an error there until the item that needs it says
`#[expect(unsafe_code, reason = "...")]` next to its `// SAFETY:` comment, so it cannot slip in
unnoticed and a search for that `allow` lists every place that uses it.

`xtask` does not inherit this table: it is a developer tool that prints and exits with error codes,
so it declares its own (documentation required, pedantic on, `unreachable_pub` and
`unused_qualifications` on, `unsafe` forbidden).

### Formatter, clippy and the cargo alias

`rustfmt.toml` repeats the edition. That looks redundant, but the PostToolUse hook runs `rustfmt`
on single files, outside of cargo, and without that line rustfmt would assume edition 2015.

`clippy.toml` holds the test exemptions described above and the list of domain words the
`doc_markdown` lint must not ask to put in backticks (SMuFL, MusicXML, PipeWire, CoreAudio…).

`.cargo/config.toml` defines the alias that makes `cargo xtask` work without installing anything:

```toml
[alias]
xtask = "run --quiet --package xtask --"
```

**The toolchain, pinned (sixth codebase review, P3.2).** `rust-toolchain.toml` at the root tells
rustup to use exactly Rust 1.99.1 (with clippy and rustfmt) for every `cargo` command in the
repository, the same compiler as the CI. Until then the version was written in the CI
(`RUST_TOOLCHAIN`) and in `rust-version`, and matched on a developer's machine only by chance.
The three are bumped together. On a machine that has only `stable`, rustup asks to install the
pinned version once: `rustup toolchain install 1.99.1 --profile minimal -c clippy,rustfmt`.

### cargo-deny: licenses, sources, duplicates, vulnerabilities

`deny.toml` (schema of cargo-deny 0.20) is the dependency policy of ADR-0002:

- **licenses**: only licenses compatible with distributing Orchestra under GPL-3.0-or-later
  (MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0, LGPL, GPL-3.0, GPL-2.0-*or-later*, Unicode-3.0…).
  GPL-2.0-*only* is not compatible and is therefore absent;
- **bans**: two versions of the same crate are an error (`multiple-versions = "deny"`), because
  they cost compile time and binary size; wildcard versions are forbidden;
- **sources**: only crates.io;
- **advisories**: known vulnerabilities and unmaintained crates from the RustSec database.

The graph is checked for all six targets we will ship (Linux, Windows, macOS on x86_64 and
aarch64), so a Windows-only dependency with a bad license is caught on Linux too. The RustSec
database is kept in `target/advisory-dbs` instead of `~/.cargo`, which is read-only inside the
Claude Code sandbox.

**The exceptions**, each with its reason and the event that removes it (the `reason` field):

- `[bans] skip`: `syn` 2, a build-time duplicate next to `syn` 3. It comes from two proc macros of
  `zbus` 5 (`enumflags2_derive`, `tracing-attributes`), as ADR-0036 B7 foresaw. Exit: those macros
  moving to syn 3, or zbus 6.
- `[bans] skip`: `miniz_oxide` 0.8, next to 0.9. `png` 0.18 (brought by `tiny-skia`'s
  `png-format` feature for the screenshots, ADR-0041) uses 0.8 directly and 0.9 through `flate2`,
  as ADR-0036 B7 foresaw. Exit: a new `png`.
- `[advisories] ignore`: RUSTSEC-2026-0370, -0371 and -0372, the "unmaintained" notices of
  `zvariant`, `zbus_names` and `zvariant_derive`. zbus 6 merged them into `zbus` itself. They are
  not vulnerabilities, and an ignored ID covers itself alone, so a new security advisory on the
  same crates still fails the check. We stay on zbus 5.19 because AccessKit does (ADR-0038 S7).
  Exit: AccessKit moving to zbus 6, and us with it in the same step.
- `[advisories] ignore`: RUSTSEC-2026-0724, a real vulnerability of `zbus` before 6.9.0, accepted by
  the owner (ADR-0038 S8): a program on the same computer can cut Orchestra off from D-Bus; no file
  and no data is exposed. No zbus 5 has the fix. Same exit, with zbus 6.9.0 or later.
- When a fix exists in the versions we can use, we update instead of ignoring: RUSTSEC-2026-0740 and
  -0741 (one message that ends the connection to D-Bus, uses up memory or causes a panic) are gone
  with `zbus` 5.19.2 and `zvariant` 5.15.2 (ADR-0038 S9), and RUSTSEC-2026-0752 (a deadlock that stops a D-Bus service
  from answering) with `zbus` 5.19.3 (S10). `zbus` is pinned exactly in `Cargo.toml`, so
  such an update is always a deliberate change.

### Line endings and ignored files

`.gitattributes` stores every text file with LF and checks it out with LF on every system,
Windows included. Shell scripts must be LF or bash refuses them, and the documentation parity
hash must be identical everywhere. Fonts, images, PDFs and audio files are marked binary.

`.gitignore` excludes `target/`, `dist/` (the generated PDFs are never committed), editor folders
and `.env` files.

### Comments: references to decisions

Comments explain the code **as it is**: why it is written this way, never how it used to be (that
history belongs to git and to the pull requests). When a comment points to a decision, it names
the document that holds it. The ADRs label their decisions with short codes (`V2`, `T1`, `P3`), and
the same code means different things in different ADRs (`T1` is an option of ADR-0024 and a
decision of ADR-0028; `U1`–`U9` exist in both ADR-0026 and ADR-0028), so a bare code is written
with its ADR: `(ADR-0026 V2)`. Inside a parenthesis that already names the ADR (`(ADR-0028 §10,
T1)`) or under a heading that does (the lists of decisions at the top of `command.rs`,
`mark_command.rs` and `meter_command.rs`), the code stays bare. Decisions of the work plan are
written `SCALETTA D04`.

### The public API of the library crates (ADR-0034)

The library crates (`core-time`, `core-model`, `playback`, `io`) keep their **modules private**:
their API is what the crate root re-exports with `pub use`, one path per item
(`orchestra_core_model::Pitch`, never `orchestra_core_model::pitch::Pitch`). So the files can be
split or moved without breaking any caller, and an item that is `pub` only for a sibling module
is reported by `unreachable_pub`. A module stays public only as a named namespace, with the
reason next to its `pub mod`: `orchestra_core_time::invariant` (`convert_or` says nothing without
it) and `orchestra_io::midi` (`midi::save` next to the project file's `save`).

Error and warning enums are **exhaustive** (no `#[non_exhaustive]`): the interface will map every
variant to a Fluent key, and a new variant must break that `match` until it has its key in six
languages. `#[non_exhaustive]` stays only where a consumer should have a generic case, with the
reason next to it: `ChangeSet` (ADR-0026), and the command enums that callers build rather than
match (`Command`, `EventChange`, `MarkSpec`, `MeterMode`).

Long functions are split into their natural steps, each with a name and a doc comment:
`Document::place_object` dispatches to one `place_<kind>` per kind of object, `change_event` to
`move_event`, `change_value`, `add_note` and `remove_note`, `enter_event` uses `entry_kind` and
`barline_parts`, the unrolling walks with `Walk` (`skipped_volta`, `play`, `next_after`, the rules
of ADR-0025 §5 in order). A `#[expect(clippy::too_many_lines)]` remains only where the length is a
flat list that splitting would scatter: a `Display` with one line per error, the field-by-field
mappings of the file schema, the constructors of `mark_command::object_of`, and test tables.

The benchmark gate checked the split. It first measured `add_dynamic` 11% slower: once
`place_dynamic` was a method of its own, LLVM no longer inlined the bar lookup of its duplicate
check, which scanned every dynamic of the instrument. The check now binary-searches the sorted
list for the point and compares only the dynamics there, O(log n + d) instead of O(n) lookups, and
`add_dynamic` is 12.6% faster than before the split. `BarList::key` and `index_of` are
`#[inline]`, since `structure.rs` is its own codegen unit (across codegen units LLVM inlines a
non-generic function only when it is marked).

### Results that must not be dropped (`#[must_use]`)

The pedantic lint `must_use_candidate` is off (it would ask for `#[must_use]` on every getter),
so `#[must_use]` is written by hand where ignoring a result is a bug. The seventh codebase review
(R1.2, approved by the owner) found 48 methods that change state and return something to act on
without it, and marked the 28 where dropping the result is a bug, each with its reason:

- the project flow's actions (`new_project`, `open`, `close`, `recover`, `finished`, `save`,
  `save_as`, `save_answer`, `chosen`, `replace_answer`) return the `ProjectEffect` to carry out:
  a caller that forgot it would silently not save;
- the worker's answers (`take_ran_here`, `try_take`, `wait`) and the requests taken once
  (`take_window_request`, `take_file_request`, `take_put_away`, `take_recovered`): dropped, they
  are lost;
- the widgets' "it changed, record it again" answers (`set_title`, the menu titles' and items'
  setters, the theme's `set_choice` and `set_system`) and the `Refresh` type itself;
- the text field's local undo and redo (the selection to restore) and `IdRefs::remove` (an
  empty entry must leave the index).

Accessors such as `project_mut` or `slot_mut` are not marked. Turning the attributes on found one
place that ignored a result, the theme's first answer at start-up, where it is right (the first
frame draws everything): it now says so with `let _ =` and a comment.

### Cleanup of the fourth codebase review

The fourth codebase review (2026-12-01, approved by the owner) removed what had become obsolete.
Nothing changes for the user.

- **Internal dependencies declared only when used (C6).** `orchestra-ui` declared `core-time`,
  `core-model`, `playback`, `notation-layout` and `video` without using any of them; `app`
  declared `notation-layout`, `audio-engine`, `plugin-host` and `video`; the empty crates
  (`audio-engine`, `notation-layout`, `plugin-host`, `video`) declared the crates they will use.
  An unused dependency still makes cargo rebuild the crate whenever the dependency changes: every
  edit of `core-model` recompiled the 35 000 lines of `orchestra-ui`. The `[dependencies]` sections
  now list only what the code uses, each with a note saying so, and `docs/ARCHITECTURE.md`'s table
  says what each crate **may** depend on; a crate gains the next dependency in the step that first
  uses it.
- **Comments that spoke of finished steps in the future (C1).** About ten comments still said
  "until F2.13", "comes with F2.11d2b", "none yet: it comes with F2.12", "the form arrives in
  F1.10" and the like; they now describe the code as it is (the system's language is followed,
  letters choose menu items, About is in the macOS application menu, the document holds the form).
- **A promise not kept (C2).** The splitter's documentation said its share would be saved with
  the settings in F2.12; it is not. The comment now says so, and the window's layout (which panes,
  their sizes) is an open item for the real views of F2.21 in the ROADMAP.
- **Dead code (C3).** `Damage::add_damage` of `orchestra-ui` had no caller and is removed.
- **Unused texts (C4).** The keys `menu-view-score`, `menu-view-tracks` and `menu-view-mixer`, in
  the catalogues since Phase 0 for views that do not exist yet, are removed from the six
  languages. Their terms stay in `crates/i18n/glossary.toml`, whose research serves the views
  when they come.

## The crates

In Phase 0 every crate contained only its crate-level documentation (purpose, responsibilities,
what it must *not* do, allowed dependencies), except `orchestra-i18n`, which already works. Phase
1 is filling them from the bottom: `orchestra-test-support`, `orchestra-test-scores` and, in `orchestra-core-time`, the
rational type, the position and duration types, the meter map and the units of real time exist
so far. The
dependency rules are summarised in `docs/ARCHITECTURE.md`; here is what each crate is for.

### orchestra-invariant

The bottom crate of the workspace, with no dependency (sixth codebase review, P1.2, owner's
choice (a)). It holds the three rules for what **cannot fail while the program is correct**:
library code never panics (CLAUDE.md §4), so the impossible case still gets an answer, but never a
silent one.

- `convert_or(value, fallback)`: a `TryFrom` conversion; on failure, the fallback in release
  builds and a failed `debug_assert!` in debug builds (and so in every test run), at the caller's
  line (`#[track_caller]`).
- `some_or(option, fallback)`: the same for an `Option` that is always `Some`.
- `ok_or_bug(result)`: the same for a `Result` whose only errors are bugs of ours, giving
  `Option`: `None` in release builds, a failed `debug_assert!` in debug builds.

They lived in `orchestra-core-time` (`core-time::invariant`, second codebase review) and served
only the crates that depend on it; the interface, the text crate and the application had the same
"impossible" fallbacks written as plain `unwrap_or`. Moved here, every crate can use them: the
renderer's pixel offsets, the glyph cache's stride, the text layout's byte offsets, the colour
blends and the field's character lengths now stop debug builds at the line that broke instead of
drawing or measuring something plausible and wrong. Where a fallback is a legitimate outcome (a
value that saturates on purpose, a capacity hint), the plain `unwrap_or` stays, with a comment.

**The method form, `SomeOr` (seventh codebase review, R1.3).** The ban on panicking indexes turned
many `v[a..b]` into `v.get(a..b).unwrap_or(&[])`; where the range is an invariant of ours, a broken
one became an empty slice without a word. The trait `SomeOr` gives `some_or` and
`some_or_default` as methods of `Option`, so the end of a chain changes and nothing else:

```rust
let stops = self.carets.get(line.carets.clone()).some_or_default();
```

29 such slices now use it: the text layout's line and caret ranges, the wrapping's glyph runs, the
elision's cut, the display list's element and glyph ranges, the glyph cache's inked row, the
damage list, the accessibility runs, the text field's selection and undo arena, the volta groups
of the form, the meter's groups, a rewrite's bars and a played bar range. About 25 others stay
plain: their bounds come from `partition_point` or a check made just before (they cannot fail
even with a bug), or the absence is legitimate (a key not in a map, a missing template value).

### orchestra-core-time

Exact musical time: positions and durations as fractions of a whole note, the single tempo map,
conversions to seconds, samples and video frames (ADR-0005). The conversion functions will be
called by the audio thread, so they must not allocate. No dependencies inside the workspace (in
`[dev-dependencies]` only `orchestra-test-support` and `proptest`, for the tests). So far it
contains the rational type (step F1.03), the position and duration types (F1.04) and the meter
map with beat groupings (F1.04b), the units of real time (F1.05: tempo, seconds, samples,
frames) and the tempo map with gradual changes and exact sample and frame indices (F1.05b).

#### Invariants and rational constants

Two small tools, used by every crate, for values that **cannot be wrong** while the program is
correct. Library code never panics (CLAUDE.md §4), so the "impossible" case still needs an
answer; the danger is answering it *silently*. A `u32::try_from(index).unwrap_or(0)` turns a
broken invariant into a plausible wrong value (an octave 0, a tick 0) that flows on unnoticed.

- `convert_or(value, fallback)` (in its own crate, `orchestra-invariant`, since the sixth
  codebase review; see that crate's section) converts with `TryFrom`; on
  failure it returns the fallback in release builds and fails a `debug_assert!` in debug builds,
  so every test run stops at the broken conversion, with the caller's line (`#[track_caller]`).
  `some_or(option, fallback)` is the same for an `Option`. Where a failure is a
  legitimate input (a capacity hint, a value that saturates on purpose, a lookup that fails with
  `None` on its own), the plain `unwrap_or` stays, with a comment saying why.
- `rational!(n, d)` and `rational!(n)` (defined in `src/lib.rs`, exported) write a rational
  constant. The expansion is an inline `const` block, always evaluated by the compiler: an invalid
  literal such as `rational!(1, 0)` is a **compile error** (a `compile_fail` doctest checks it),
  never a run-time panic, and never a silent `Rational::ZERO`.

```rust
// An index that always fits a `u32` while the program is correct: release builds fall back to
// `u32::MAX`, debug builds (and every test) stop right here if it ever does not.
let from = orchestra_invariant::convert_or(p, u32::MAX);

// A constant checked by the compiler: `rational!(1, 0)` would not compile.
const GRID: Rational = orchestra_core_time::rational!(1, 32);
```

#### The rational type

`Rational` (in `src/rational.rs`, re-exported at the crate root together with `RationalError`)
is the number every other crate will use for "when" and "how long": a fraction of two `i64`,
measured in whole notes. A quarter note is `1/4`, an eighth-note triplet `1/12`, bar 3 of a 4/4
piece starts at `2/1`. It was designed in ADR-0015; here is how it works in practice.

```rust
use orchestra_core_time::{Rational, RationalError};

let triplet_eighth = Rational::new(1, 12)?;
let three = triplet_eighth.checked_add(triplet_eighth)?.checked_add(triplet_eighth)?;
assert_eq!(three, Rational::new(1, 4)?); // exactly a quarter note
assert_eq!(Rational::new(6, -8)?.numerator(), -3); // always reduced: -3/4
assert_eq!(Rational::new(1, 0), Err(RationalError::DivisionByZero));
```

**Always in lowest terms.** The two fields are private, and every constructor and every
operation leaves the value with three properties (the *invariants*): the denominator is at least
1 (the sign lives in the numerator), numerator and denominator have no common factor (so zero is
always `0/1`), and the numerator is never `i64::MIN`. Since every value has exactly one way of
being written, equality and hashing are just "same fields", and the third rule means that `-x`
and `abs` can never overflow: `Neg` is the only operator the type implements.

**Why no `+`, `-`, `*`, `/`.** An operator must return a value, so on overflow it could only
crash, wrap around or saturate, and a wrapped or saturated position is a wrong note in the
wrong place, silently. So the operations that can fail are methods (`checked_add`,
`checked_sub`, `checked_mul`, `checked_div`, `checked_recip`) returning
`Result<Rational, RationalError>`, with two errors: `Overflow` and `DivisionByZero`. The error
texts (`Display`) are English for developers; the interface will translate each variant through
a Fluent key, as for every user-visible text.

**Exact even with huge numbers.** Each operation widens to `i128`, computes there, reduces, and
only at the end checks that the result fits back into `i64`. So it fails only when the *reduced*
result does not fit: `(i64::MAX/3) · (3/i64::MAX)` gives `1`, although the plain product of the
numerators would be enormous. This is what an existing crate such as `num-rational` does not do
(it fails as soon as an intermediate step overflows). The sum, for example:

```rust
pub const fn checked_add(self, rhs: Self) -> Result<Self, RationalError> {
    // Fast path: equal denominators (very common: notes in the same tuplet, integer bars).
    if self.den == rhs.den {
        let num = or_overflow!(wide(self.num).checked_add(wide(rhs.num)));
        return Self::from_wide(num, wide(self.den));
    }
    // ... otherwise (a·(d/g) + c·(b/g)) / ((b/g)·d) in i128, then reduce and narrow.
}
```

The products of two `i64` are below 2¹²⁶ and their sum below 2¹²⁷, so nothing can overflow in
`i128`; the code uses `checked_*` all the same, so that a mistake in that reasoning would become an
error instead of a wrong value. The same bound makes the comparison (`Ord`) exact and infallible:
`a/b < c/d` is `a·d < c·b` computed in `i128`, with a shortcut when the denominators are equal.

**Greatest common divisor.** Reduction uses the binary (Stein) algorithm, which only needs
shifts and subtractions instead of the slow integer division of Euclid's algorithm, and a 64-bit
version when both numbers fit in 64 bits (almost always: musical denominators are small).
Multiplication reduces *crosswise* before multiplying (`a` with `d`, `c` with `b`), so it needs
no final reduction. Cost: O(log n) for the arithmetic, O(1) for comparisons, and **no
allocation** anywhere. The instruction-count benchmarks are step F1.03b.

**`const fn`.** Constructors and arithmetic can run at compile time, so a fixed value is checked
when the program is built:

```rust
const QUARTER: Rational = match Rational::new(1, 4) {
    Ok(r) => r,
    Err(_) => panic!("1/4 is a valid rational"),
};
```

Being `const` has a price in verbosity: `?` and `TryFrom` cannot be used inside a `const fn` yet,
so the crate has two small macros that do the job of `?`: `const_try!`, defined once at the crate
root (`lib.rs`, before the `mod` lines, so every module sees it: it used to be copied into three
files), and `or_overflow!` in this file; and a few `as` casts each with its reason. The binary
GCD is written once too, as the macro `stein_gcd!` expanded by `gcd_u64` and `gcd_u128` (a
generic function cannot call integer methods in a `const fn`). The `Debug` forms of `Position`,
`Duration` and `Seconds` print the inner rational with its `Display` (`Position(3/8)`). The other methods are `abs`, `signum`, `is_zero`,
`is_positive`, `is_negative`, `is_integer`, `floor`/`ceil`/`trunc` (towards `i64`, they cannot
fail) and `to_f64`, an approximation for display only that must never flow back into the model.
`Debug` prints `Rational(3/8)`; the canonical text form of the project file is `Display` and
`FromStr`, described below.

Because `core-time` forbids plain `+ - *` on integers (`clippy::arithmetic_side_effects`), every
integer operation in the file is either `checked_*` or `wrapping_*` with a comment that proves it
cannot wrap. One curiosity: clippy rejects `wrapping_div` too (it could panic on a zero divisor),
so `trunc` is written as `floor` or `ceil` depending on the sign.

#### How it is tested

Three test files in `crates/core-time/tests/`, each its own binary:

- `rational_oracle.rs`: **property tests** with proptest against an **oracle**, an independent
  exact calculation written in the test itself in `i128`. The oracle uses the textbook formulas
  (`a/b + c/d = (a·d + c·b)/(b·d)`) and Euclid's gcd, while the library uses other algorithms
  (division by the gcd first, cross-reduction, Stein): if one of the two is wrong, they disagree.

  ```rust
  /// Oracle sum: `(a·d + c·b) / (b·d)`.
  fn oracle_add(x: Rational, y: Rational) -> Result<(i64, i64), RationalError> {
      let ((a, b), (c, d)) = (wide(x), wide(y));
      expected(a * d + c * b, b * d)
  }
  ```

  Uniformly random `i64` almost never land on the interesting cases, so the inputs come from a
  mix of generators: values near `i64::MAX` and `i64::MIN`, powers of two, products of small
  primes (like tuplets of tuplets), and *related* pairs (equal, opposite, reciprocal, same large
  denominator) where intermediate values are huge but the result fits. Each property runs 2048
  cases. To be sure that the tests really catch mistakes, two bugs were introduced on purpose
  during development (a `<` instead of `<=` in the range check, a wrong sign rule): both were
  found at once, with a minimal counter-example.
- `rational_cases.rs`: the edge cases written by hand, checkable on paper: `i64::MIN` as input,
  results that fit only after reduction, the overflows that must be reported (`-i64::MAX − 1`
  would be exactly `i64::MIN`), rounding on both sides of zero, the `Debug` form, a `const`
  dotted quarter.
- `rational_no_alloc.rs`: installs the counting allocator of `orchestra-test-support` and checks
  that no operation touches the heap, on the success paths and on the error paths.

Inside `src/rational.rs` a small `#[cfg(test)]` module checks the private helpers (Stein against
Euclid, the range check).

The benchmarks (`benches/rational.rs`, step F1.03b) and their first numbers are described in
"Benchmarks and property tests" below.

#### The canonical text form

The project file writes every rational as text (ADR-0029 S6), and that text is decided here:
`Display` writes `3/16`, `-1/8`, and integers without a denominator (`0`, `2`, `-5`). Because the
type is always reduced with the sign on the numerator, **one value has exactly one text**, so a
saved file changes only where a value really changed, and saving twice gives the same bytes.

`FromStr` reads exactly that form and refuses everything else, with a typed
`ParseRationalError`:

```rust
let x: Rational = "-3/16".parse()?;
assert_eq!(x.to_string(), "-3/16");
assert_eq!("2/4".parse::<Rational>(), Err(ParseRationalError::NotCanonical)); // not reduced
assert_eq!("3/1".parse::<Rational>(), Err(ParseRationalError::NotCanonical)); // write "3"
assert_eq!(" 1/2".parse::<Rational>(), Err(ParseRationalError::Malformed));   // no spaces
assert_eq!("3/0".parse::<Rational>(), Err(ParseRationalError::DivisionByZero));
```

The variants are `Empty`, `Malformed` (not `[-]digits[/digits]` with ASCII digits: spaces, `+`,
decimal points, other scripts' digits), `NotCanonical` (leading zeros, `-0`, `/1`, not reduced),
`DivisionByZero` and `Overflow` (a part beyond `i64::MAX`, or the numerator `i64::MIN`). When a
text has several problems the first in that order wins: the shape of **both** parts is checked
before their size, the size before the zero denominator, and that before the canonical form. The
reader looks at each part in two passes: first that it is made of digits only, then its value with
checked arithmetic, reporting overflow and leading zeros to the caller instead of failing at once.
That order was found by the oracle test: a first version reported `01/0/2` as "not canonical"
because it judged the numerator's leading zero before seeing the second slash.

The text is for files and developers, never for the user: the interface shows durations its own
way (note values, bars and beats), through Fluent.

**Tests** (`tests/rational_text.rs`): hand-written cases for every accepted shape and every error
variant (including `i64::MAX`, `-i64::MAX` and the overflow of `i64::MIN`); 20 000 random values
written and read back; and an oracle that classifies 20 000 random texts built from the grammar's
pieces (signs, digits with and without leading zeros, slashes, stray characters), in `u128` and
with Euclid's gcd, sharing no code with the reader. Three injected bugs (accepting `-0`, accepting
unreduced fractions, accepting `/1`) were caught.

#### Positions and durations

`src/position.rs` adds the two **domain types** of ADR-0018 §1, re-exported at the crate root:
`Position` (a point on the written timeline, in whole notes from the start of bar 0, which is the
pickup bar when there is one) and `Duration` (the signed distance between two positions). Both
are a `Rational` in disguise: same 16 bytes (`#[repr(transparent)]`), same cost. What they add is
**which operations make sense**:

```rust
use orchestra_core_time::{Duration, Position, Rational};

let quarter = Duration::from_rational(Rational::new(1, 4)?);
let beat_two = Position::ZERO.checked_add(quarter)?; // position + duration = position
let gap = beat_two.checked_duration_since(Position::ZERO)?; // position − position = duration
let dotted = quarter.checked_mul(Rational::new(3, 2)?)?; // duration × number = duration
let per_bar = Duration::from_rational(Rational::new(6, 8)?).checked_ratio(dotted)?; // 2
```

Adding two positions or multiplying a position does not compile: the module documentation has
two `compile_fail` doctests that prove it. With plain `Rational` everywhere, "bar start + note
position" by mistake would compile and land one bar too late; here the compiler stops it.

Some details:

- **Signs.** Both types accept negative values. A position before zero is a point before the
  score (the meter map will reject it, but a first note played early by a microtiming offset
  sounds there); a duration is negative when measured backwards. "A note lasts more than zero" is
  a rule of the model, not of the type.
- **The name `checked_duration_since`** follows `std::time::Instant::duration_since`: the
  receiver is the later position, the argument the earlier one.
- **`Duration::checked_ratio`** answers "how many times does this fit in that": the units
  cancel, so it returns a plain `Rational`. Its `floor` will tell the meter map which bar of a
  run of equal bars contains a position, so no remainder operation is needed on `Rational`.
- **Ways in and out:** `from_rational` and `as_rational` are explicit on purpose. The tempo map
  and the file format will use them, and seeing them in a diff means "a value is leaving (or
  entering) the type safety here".
- Every method is a `const fn` forwarding to the `Rational` operation, with the same errors.
  Negation calls `Rational`'s crate-private `negated` instead of the `-` operator, because
  clippy's `arithmetic_side_effects` cannot tell `-rational` (infallible) from an integer
  negation that might overflow.
- `Debug` prints `Position(3/8)` and `Duration(-1/4)`; no `Display` until F1.15.

The tests are in two files. `tests/position.rs` checks with proptest that each method returns
exactly what its `Rational` operation returns (errors included), then the algebra the types
exist for (`(p + d) − p = d`, `a − b = −(b − a)`, ratio × unit = duration), then hand-written
musical cases. A bug injected on purpose (`checked_sub` adding instead of subtracting) was caught
by two properties at once. `tests/position_no_alloc.rs` checks with the counting allocator that
nothing allocates, on success and error paths.

#### Meters and beat groupings

`src/meter.rs` holds two small types that answer two different questions about a bar
(ADR-0018 §2, ADR-0019):

- **`Meter`**: how the bar is *written*, the time signature printed in the score. From 1 to 8
  numerator groups and a denominator: 4/4 is `[4]/4`, the additive 3+2+2/8 is `[3, 2, 2]/8`. Any
  denominator from 1 to 65535 is accepted, not only powers of two (decision D04): 4/3 lasts
  four triplet half notes.
- **`BeatGrouping`**: how the bar is *counted*, if the default rule is not what the user wants.
  From 1 to 16 beats, each of `group/unit` whole notes, with a unit of its own:

```rust
use orchestra_core_time::{BeatGrouping, Meter, MeterChange, MeterMap};

let nine_eight = Meter::new(&[9], 8)?; // written "9/8"
let mixed = Meter::new(&[3, 2, 2], 8)?; // written "3+2+2/8"
// 9/8 still written "9/8", but counted 3+2+2+2 for the whole section:
let counted = BeatGrouping::new(&[3, 2, 2, 2], 8)?;
let map = MeterMap::new(MeterChange::with_grouping(nine_eight, counted))?;
// A 3/4 bar counted as two dotted quarters (hemiola): the grouping has its own unit.
let hemiola = BeatGrouping::new(&[3, 3], 8)?;
```

Both keep their groups in a fixed array (8 or 16 slots) plus a length, so they are `Copy` and
never allocate. The unused slots are always zero: that is what makes the derived equality and
hash correct. Invalid inputs (no groups, too many, a zero group, a zero denominator) are a
`MeterError`. `Debug` writes `Meter(3+2+2/8)` and `BeatGrouping(3+2+2+2/8)`.

The **default counting**, used when no grouping is given, lives in the meter map: an additive
meter has one beat per written group; a single numerator that is a multiple of 3 greater than 3
is compound (6/8 in two dotted quarters, 12/8 in four); anything else is simple, one beat per
unit. So 7/8 counts seven eighths: the owner chose not to guess 2+2+3 or 3+2+2, and the
interface will ask which grouping to use when a mixed meter is entered (ADR-0019, Consequences).

#### The meter map

`src/meter_map.rs` turns bars and beats into positions and back. It keeps the **source data**
that the document stores and the commands edit, in lists sorted by bar:

- meter changes (`MeterChange`: a meter, an optional grouping for its section and the sign it is drawn with), the
  first always at bar 0. The sign, `MeterSymbol`, is the numbers, C (only with 4/4) or the cut C (only with 2/2);
  `change.drawn(MeterSymbol::Common)` sets it, and it changes nothing but the drawing (F2.22b4, ADR-0018 §7);
- irregular bars (`IrregularBar`: an explicit length and a `BarKind`): `AlignStart` (the start of
  a nominal bar, e.g. the incomplete bar before a repeat, or a bar longer than its meter),
  `AlignEnd` (the end of a nominal bar: the pickup), `Free` (meter suspended: a free cadenza);
- per-bar groupings, which win over the section's;
- the numbering rules: uncounted bars and restarts.

From these it derives **segments**, runs of bars with the same meter, length and counting, each
with its first bar and its start position already summed up:

```text
bars:      0      1    2    3    4    5   …      (bar 0 a 1/4 pickup, 3/4 from bar 3)
segments: [pickup][ 4/4 × 2 ][ 3/4 forever  …
starts:    0      1/4        9/4
```

So every lookup is a binary search (`partition_point`) followed by one or two exact divisions:
`locate` (position → bar and offset), `bar_start`, `position_of`, `beat_of` (point → beat, or
`None` in a free bar), `beat_length` (the length of one beat of a bar, F2.21c2b2a), `beat_position` (the inverse), `beat_range` (the beats that start inside a
bar, for the metronome), `display_number`, `beat_counting` (an opaque, comparable value of where
a bar's beats fall: written meter, beat counting, the shift of an end-aligned pickup; the
engraving engine keeps one per bar and compares them after a meter edit, F2.18b2b), and on the
source data `meter_change_at` (the entry
written at a bar) and `meter_change_in_force` (the last one at or before it), which the model's
commands used to find by scanning the list. `BarSpan` answers the same two questions on its own
data; both go through one implementation on the source data they share (`Sources`). None of them
allocates (`tests/meter_map_no_alloc.rs`).
The last segment continues forever: where the score ends is the model's business.

Some rules worth knowing:

- **Beat numbers are 0-based** and counted from the virtual start of the nominal bar. A
  quarter-note pickup in 4/4 is beat 3 (the musician's "beat 4"), and `beat_range` gives `3..4`;
  an eighth pickup gives the empty range `4..4`, because the only beat it touches began before it.
- **A bar longer than its meter** repeats the pattern and keeps counting (owner's option "a"):
  5/4 in 4/4 has beats `0..5`; 3+2+2/8 stretched to 9/8 has a fourth beat of 3/8 cut to 2/8 by the
  barline.
- **Free bars** have no beats, but the meter stays recorded and resumes at the next regular bar;
  a meter change placed on a free bar is "the meter after the cadenza". They are counted in the
  numbering unless marked uncounted.
- **Numbering:** bar 0 is number 0 if it is a pickup, otherwise 1; uncounted bars have no number
  and do not advance the count; a restart sets the number of its bar.

**Editing is all or nothing.** Each edit (`set_meter_change`, `set_irregular_bar`,
`set_bar_grouping` and their `remove_*`) works on a copy of the source data, rebuilds the
segments and validates everything; only then does it replace the map:

```rust
fn edit<T>(&mut self, change: impl FnOnce(&mut Sources) -> T) -> Result<T, MeterMapError> {
    let mut sources = self.sources.clone();
    let result = change(&mut sources);
    let segments = build_segments(&sources)?;
    self.sources = sources;
    self.segments = segments;
    Ok(result)
}
```

So an edit that would leave some bar inconsistent (a pickup now longer than a new meter, a
per-bar grouping that no longer adds up) returns a typed `MeterMapError` and the map is exactly
as before, as the commands of ADR-0003 need. Every edit returns the previous value, which is what
an undo will store. The rebuild costs O(n log n) in the number of source entries and allocates,
which is fine on the editing path.

**Tests.** `tests/meter_map_cases.rs` has 20 hand-written cases, one per item of the SCALETTA
list (pickup, meter changes, compound, additive, 4/3, free cadenza over one and several bars,
hemiola, groupings that do not add up, numbering, errors). `tests/meter_map_oracle.rs` builds maps
from random sequences of edits and compares every bar and random points with a **naive oracle**
that walks bar by bar from the source data, with linear scans and explicit beat lists, and checks
that failed edits leave the map unchanged. Two bugs injected on purpose (compound from 3 instead
of from 6; summing one bar per segment instead of all of them) were caught by both files.

**Benchmarks** (`benches/meter_map.rs`) use a reference map of 256 bars with about 150 segments,
far more than a real score, and batches of 64 lookups; the map is built in Gungraun setup
functions, which are not measured. First numbers (development machine, 2026-10-31):

```text
locate            61609 instructions / 64 lookups ≈  960 each
bar_start         29850                            ≈  470
beat_of           59567                            ≈  930
beat_position     72693                            ≈ 1140
display_number     6557                            ≈  100
edit_meter_change 97488 for one edit (clone, rebuild, validation)
```

Most of the cost is the exact rational arithmetic (the gcds), not the search. A lookup of about a
thousand instructions is well under a microsecond on the reference hardware.

#### Inserting and deleting bars

The commands of F1.11b insert and delete bars (ADR-0022 §8, ADR-0026 §1), so the meter map has
two operations that are **exact inverses** of each other. `insert_bars(at, &span)` inserts the
bars of a `BarSpan` before bar `at` and moves every source entry from `at` on later by that many
bars; `remove_bars(at, count)` takes `count` bars out, returns what they carried (meter changes,
pickups, groupings, uncounted bars, numbering restarts, at indices relative to the span) and
moves the later entries back. Inserting the returned span gives back the very same map, which is
what an undo needs.

```rust
let mut map = MeterMap::new(MeterChange::new(Meter::new(&[4], 4)?))?;
map.set_meter_change(BarIndex::new(4), MeterChange::new(Meter::new(&[3], 4)?))?;
// Two empty 4/4 bars before bar 2: the 3/4 moves to bar 6, still on the same written bar.
map.insert_bars(BarIndex::new(2), &BarSpan::empty(2))?;
// Taking them out again returns what they carried (nothing) and gives back the same map.
let span = map.remove_bars(BarIndex::new(2), 2)?;
assert!(span.has_no_entries());
```

The new bars are exactly what the span says: with `BarSpan::empty(n)` they follow the meter in force
just before `at`, and an entry that was at `at` moves with its bar. Inserting at bar 0 moves the meter
change of bar 0 as well, so the span must then bring its own (the map always needs one at bar 0);
removing bars may drop the meter change that was in force after them. Deciding what the remaining
music should keep is the document command's job (ADR-0026 §6), not the map's. Both operations are
all or nothing and cost O(n log n) in the source entries, whatever the number of bars.

**Tests** (`tests/meter_map_bars.rs`): eight hand-written cases (new bars follow the meter in
force, an entry at the insertion point moves with its bar, inserting at the start needs a meter,
an entry outside its span is refused, removed entries leave with their bars, removing the start
needs a meter after it, past the last bar, zero bars) and two property tests against an oracle that
moves the entries one by one in `BTreeMap`s, checking that the bars before the edit point do not
move and that each operation undoes the other. Two injected bugs (an entry at the insertion point
left behind; the entries after a removal not moved back) were caught. **Benchmarks** (same file as
the lookups): inserting four bars in the middle of the reference map ≈ 95 000 instructions, removing
four ≈ 94 700, about one meter change.

#### Replacing a run of bars at once

The meter change that rewrites the music (F1.11c part 2, `Rewrite`) changes the lengths, kinds and
groupings of many bars together. One edit per bar would rebuild the map once per bar and could pass
through states the map refuses (a pickup briefly longer than a meter about to change). Since F1.11c
part 2a (ADR-0026 §11 Z1) `replace_span(at, &span)` replaces the source data of the `span.count()`
bars from `at` on with the span's, all at once, and returns the data they had: putting that back is
the exact inverse. The number of bars does not change. `BarSpan` gained the setters it lacked
(`set_irregular_bar`, `set_bar_grouping`, `set_numbering`, `set_numbering_restart`), so a command
can build the new data of a run. `set_numbering(bar, BarCounting::Uncounted)` (on `BarSpan` and on
`MeterMap`) takes and returns a `BarCounting` (`Counted` or `Uncounted`) rather than a `bool`, so
that a call says what it does and the returned previous state cannot be read the wrong way round;
`BarCounting::uncounted_if` and `is_uncounted` convert for the data that stores the flag as a
`bool` (the edits, the project file).

```rust
// 60 bars from bar 100 rewritten at once: a 3/4 on the first, a bar of a half as the last.
let mut span = BarSpan::empty(60);
span.set_meter_change(BarIndex::new(0), MeterChange::new(Meter::new(&[3], 4)?));
span.set_irregular_bar(
    BarIndex::new(59),
    IrregularBar { length: half, kind: BarKind::AlignStart },
);
let old = map.replace_span(BarIndex::new(100), &span)?;
// Putting the old data back is the exact inverse.
map.replace_span(BarIndex::new(100), &old)?;
```

There is no such operation for the tempo map (Z2): it is derived from the tempo marks once, at the
end of every transaction (ADR-0024 §11), which is already "all at once".

**Tests** (same file): two hand-written cases (a run replaced and put back; entries outside the span
and a run at bar 0 without a meter refused) and a property test against the oracle, with the span
taken from another random map; an injected bug (span entries moved to the wrong bar) was caught.
**Benchmark:** replacing 60 bars in the middle of the reference map ≈ 77 000 instructions, less than
one meter change, whatever the length of the run.

#### Tempo, seconds, samples and frames

`src/tempo.rs` and `src/clock.rs` hold the units of real time that the tempo map (step F1.05b)
uses (ADR-0020 §2, §5, §7):

- **`Tempo`**: a beat unit (a `Duration`: ♩ = 1/4, ♩. = 3/8) and a rational number of beats per
  minute (120, or `185/2` for 92.5). What matters for the sound is its **speed**,
  `unit × bpm / 60` whole notes per second, so ♩ = 120 and ♩. = 80 differ as written but go
  equally fast. At a constant tempo `seconds_for` and `duration_in` convert exactly in both
  directions.
- **`Seconds`**: an exact time, a newtype over `Rational`; `to_f64` exists for display only.
- **`SampleRate`**: a whole number of Hz, never zero. `sample_at(t)` gives the **nearest**
  sample, `⌊t·rate + 1/2⌋`, ties to the later one; `time_of_sample(n)` is exactly `n/rate`.
- **`FrameRate`**: a positive rational (24, 25, 30000/1001). `frame_at(t)` gives the frame that
  **contains** `t`, `⌊t·fps⌋`; `frame_start(k)` is exactly `k/fps`.

```rust
use orchestra_core_time::{Duration, FrameRate, Rational, SampleRate, Seconds, Tempo};

let rate = SampleRate::new(48_000)?;
let half_sample = Seconds::from_rational(Rational::new(1, 96_000)?);
assert_eq!(rate.sample_at(half_sample)?, 1); // a tie goes to the later sample
let ntsc = FrameRate::new(Rational::new(30_000, 1001)?)?;
assert_eq!(ntsc.frame_at(Seconds::from_rational(Rational::ONE))?, 29); // the frame containing 1 s
let quarter_120 = Tempo::new(Duration::from_rational(Rational::new(1, 4)?), Rational::from_integer(120)?)?;
let dotted_80 = Tempo::new(Duration::from_rational(Rational::new(3, 8)?), Rational::from_integer(80)?)?;
assert_eq!(quarter_120.speed()?, dotted_80.speed()?); // both 1/2 whole note per second
```

Why two different rules: a sample is an instant, so the nearest one is the right answer and the
error is at most half a sample; a frame is an interval of time shown on screen, so a time belongs
to the frame that contains it. Everything is exact rational arithmetic, so every platform gives
the same index. Indices are `i64` and may be negative (pre-roll).

Tests: `tests/clock.rs` checks the rounding rules **by their definition** with proptest (for
instance `(n − 1/2)/rate ≤ t < (n + 1/2)/rate` whenever `sample_at(t) = n`), that the inverses
land on their own index, that constant-tempo conversions round-trip and that ♩ = x has the speed
of ♩. = 2x/3; plus hand-written ties, negative times, one hour of NTSC and the errors. A bug
injected on purpose (rounding down instead of to the nearest sample) failed two tests.
`tests/clock_no_alloc.rs` checks that no conversion allocates.

#### The tempo map

`src/tempo_map.rs` turns written positions into seconds and back (ADR-0020, amended by
ADR-0021). Its **source data** is a list of `TempoChange`s sorted by position, at most one per
position, the first always an immediate change at position 0 (the initial tempo):

- `TempoChange::Immediate(tempo)`: from here on, this tempo;
- `TempoChange::Gradual(GradualChange { from, to, end })`: from here to `end` the speed moves
  linearly **in time** (constant acceleration, ADR-0020 §1) to `to`, which then holds. `from` is
  an optional starting tempo for "Meno mosso, poco a poco accel." (jump, then change); without it
  the change starts from the tempo in force.

A change strictly inside a gradual change is an error, but an immediate change exactly at its end
("rit. … a tempo") and two gradual changes back to back are fine. From the source data the map
derives **segments**, constant or gradual; after a gradual change that is not followed at once by
another change, an implicit constant segment holds its target tempo:

```text
changes:   0: ♩=120        8: rit. to ♩=60 until 12        16: ♩=96
segments: [ constant 120 ][ gradual 120 → 60 ][ constant 60 ][ constant 96 … forever
positions: 0               8                   12             16
```

The first segment also covers negative positions and times (the first tempo extended backwards);
the last continues forever.

**Start times on a grid.** Exact cumulated times would overflow any fixed-width fraction after
a few dozen gradual changes (the measurements are in ADR-0021). So each segment starts at the
previous start plus the **exact** duration of the previous segment, rounded to the nearest tick
of `TIME_GRID` = 705 600 000 ticks per second (the "flick", which every common sample rate and
frame rate divides). Since the previous start is already on the grid, only the duration needs
rounding, and start times are kept as plain integer ticks:

```rust
// `t_k` is on the grid, so `round(t_k + D) = t_k + round(D)`: integers only.
ticks = ticks
    .checked_add(rational_ticks(duration)?)
    .ok_or(OVERFLOW)?;
```

The error is at most half a tick (≈ 0.7 ns) per boundary and the same on every platform. Since a
segment then spans `[t_k, t_{k+1})`, which may differ from its exact duration by half a tick,
both conversions **clamp** to the segment, so that they never go backwards across a boundary.

**The two conversions** are a binary search on the segment starts (positions or times) followed
by O(1) arithmetic, without allocating:

- `time_at(position)` returns a `TimeAt`: `Exact(Seconds)` in constant segments and at the start
  of every segment, `Approximate(f64)` inside a gradual change, where the time is irrational. It
  is computed there as `τ(x) = 2x / (s₀ + √(s₀² + 4h·x))`, with `h = (s₁² − s₀²)/(4L)` half the
  acceleration: this form avoids the cancellation of the textbook one when `h` is small.
- `position_at(seconds)` is exact in constant segments; inside a gradual change it computes
  `s₀·τ + h·τ²` exactly with `i128` intermediates (the exact value rarely fits in an `i64`
  fraction) and rounds it to the nearest `1/TIME_GRID` of a whole note, about 2.8 ns at ♩ = 120.

```rust
let mut map = TempoMap::new(tempo(120)?)?;
let rit = GradualChange { from: None, to: tempo(60)?, end: at(6, 1)? };
map.set_change(at(2, 1)?, TempoChange::Gradual(rit))?;
assert_eq!(map.time_at(at(6, 1)?)?, TimeAt::Exact(secs(44, 3)?)); // 4 s + 32/3 s
assert!(matches!(map.time_at(at(4, 1)?)?, TimeAt::Approximate(_)));
```

The rounding to the grid splits off the integer part first, so that the product with the grid
stays small; for a time whose denominator does not divide the grid (say `n/3001` s) that product
can still overflow, and the fraction is then reduced by its greatest common divisor and the
product retried once. What remains is a typed overflow error: in the tests it happened for 1.3%
of such artificial times and never for sample, frame or decimal times.

**Editing** works as in the meter map: `set_change` and `remove_change` change a copy of the
source data, rebuild the segments and validate everything, replace the map only on success
(`TempoMapError`: `BeforeStart`, `NoTempoAtStart`, `GradualAtStart`, `NonPositiveGradual`,
`ChangeInsideGradual`, `Arithmetic`) and return the previous value for undo.

**Building in one go** (F1.09c, the bulk edit of ADR-0022 §8). Since the document derives its tempo
map from the tempo marks after every edit that touches them, `TempoMap::from_changes` builds a map
from the whole list of changes at once: it checks that the positions strictly increase
(`TempoMapError::Unsorted` otherwise), then applies exactly the rules of the edits. A property test
rebuilds every randomly edited map from its own list of changes and finds it identical.

```rust
// The document rebuilds its tempo map in one go from the changes derived from the tempo marks:
// the same map as one `set_change` per change, in O(t) instead of O(t²).
let map = TempoMap::from_changes(vec![
    (Position::ZERO, TempoChange::Immediate(andante)),
    (at(4, 1)?, TempoChange::Gradual(GradualChange { from: None, to: lento, end: at(5, 1)? })),
])?;
```

**Tests.** `tests/tempo_map_cases.rs` has 12 hand-computed cases: the ritardando of ADR-0020's
table (32/3 s), positions inside a change on and off the grid, boundaries rounded down (♩ = 77)
and up (♩ = 71) with their clamping, the optional starting tempo, back-to-back changes, the
errors with the map left unchanged, previous values, negative positions, monotonicity.
`tests/tempo_map_oracle.rs` compares random maps with an **oracle** that shares no code with the
library: its own `i128` fractions, its own segments rebuilt by a linear walk, linear scans, the
trapezoid form `τ·(s₀ + s(τ))/2` and another integral for the approximate times; it also checks
that every boundary is within half a tick per earlier boundary of the exact cumulated time.
Three bugs injected on purpose (no clamping, a wrong `h`, ties rounded down) were all caught; the
oracle also found the overflow on foreign denominators that the gcd fallback now handles.
`tests/tempo_map_no_alloc.rs` checks that no lookup allocates, the slow path included.

**Sample and frame indices.** `sample_at(position, rate)` gives the nearest sample and
`frame_at(position, fps)` the frame that contains the time, as an `IndexAt`: `Exact(n)` or, only if
the exact check overflows, `Estimated(n)` (the same idea as `TimeAt`: an approximation is never
hidden; the audio thread just calls `.value()`). In constant segments they round the exact time.
Inside a gradual change the time is irrational, but the index is not: index `n` covers a time
interval with rational ends, and the **position** reached at a rational time is exact. Since the
position grows with time, "the point sounds during index `n`" is the same as "the point lies
between the positions reached when index `n` begins and when it ends": two exact comparisons in
`i128`. The `f64` time gives the first guess, which the comparisons confirm or move by one, at
most four times (a fixed bound, for the audio thread):

```rust
for _ in 0..=MAX_CORRECTIONS {
    match segment.locate_in_index(x, n, grid, values) {
        Some(Ordering::Equal) => return Ok(IndexAt::Exact(n.min(cap))),
        Some(Ordering::Less) => n = n.checked_sub(1).ok_or(OVERFLOW)?,
        Some(Ordering::Greater) => n = n.checked_add(1).ok_or(OVERFLOW)?,
        None => break,
    }
}
Ok(IndexAt::Estimated(estimate.min(cap)))
```

`cap` is the index of the next segment's start: `time_at` clamps there, and the index has to agree
with it. Samples and frames share the code through a small `IndexGrid` (index `n` covers
`[(n − offset)/rate, (n + 1 − offset)/rate)`, with `offset` 1/2 for samples and 0 for frames).
Outside the change the comparison uses the start or end position, never the polynomial, which
for a slowing change would turn back. `position_of_sample(n, rate)` and `position_of_frame(k, fps)`
go back, through `position_at`.

**How often is the estimate needed?** `tests/tempo_map_fallback.rs` builds an unfriendly score of
2 h 16 min with 750 changes, 500 of them gradual, metronome marks with large prime factors and
several beat units, and asks for 12 834 points at 44.1, 48, 96, 192 and 384 kHz (384 kHz does not
divide the grid) and at 24, 25 and 30000/1001 fps: **no estimate at all**. The test fails if any
rate that divides the grid ever needs one.

The index tests: 5 more hand-computed cases (constant tempo, ties, a ritardando against a
hand-computed time, every sample of a change mapping back to itself, the clamping), a property
test that checks every index **by its definition** with the oracle's own fractions, plus
monotonicity and the round trip through `position_of_sample`. Five bugs injected on purpose into
the index code were caught; two of them only after adding two targeted cases (an index that
crosses the clamp, visible only with intervals shorter than a tick; a change shorter than a video
frame, where the polynomial turns back).

**Benchmarks** (`benches/tempo_map.rs`) use a reference map of 150 changes, two thirds gradual,
about 250 segments, with batches of 64 lookups. First numbers (development machine, 2026-11-01):

```text
time_at              57893 instructions / 64 lookups ≈  900 each
position_at         129175                            ≈ 2020
sample_at_constant  148272                            ≈ 2320
sample_at_gradual   288218                            ≈ 4500
frame_at            215446                            ≈ 3370
edit_tempo_change   572602 for one edit (clone, rebuild of every segment)
```

As in the meter map, most of the cost is the exact rational arithmetic (the gcds of large
denominators, since most boundaries are off the grid), not the search. 4500 instructions are
about 1.5 µs on the reference hardware; one edit is about 0.2 ms, far within the 16 ms of an
interface update.

### orchestra-core-model

The one project document (ADR-0003): tracks, notes with their two layers (written intent and
performance offsets, ADR-0004), the form of the piece, commands and the single undo/redo history.
It knows nothing about views, layout, audio or files. Its architecture (stable IDs, events as
bar-relative offsets in per-bar chunks, voices per instrument) is fixed by ADR-0022; the first
parts implemented are the pitch module, the skeleton of the document, the content of
the voices (events, tuplets, ties, clefs and key signatures) and the markings on the events with
the slurs.

The tests share one shorthand, `d(n, den)` for a duration of `n/den` whole notes: the unit tests
take it from `src/test_util.rs` (compiled only for tests), the integration tests and the
benchmarks from `tests/common/duration.rs`, included with `#[path]` because each test target is
a crate of its own. Helpers with the same name but another meaning in one file stay in that file.

#### Pitch, intervals and keys

`src/pitch.rs` (step F1.07, ADR-0023) holds the pure types every note's pitch is made of. A
`Pitch` is what a musician writes: a letter (`Step`, C to B), an `Alteration` and an octave. Two
pitches are equal only if they are **spelled** the same, because ADR-0004 keeps the written intent:
F♯4 and G♭4 are different notes that happen to sound alike, and `sounds_like` is the separate
question.

```rust
let b_sharp_3 = Pitch::new(Step::B, Alteration::SHARP, 3);
let c_4 = Pitch::new(Step::C, Alteration::NATURAL, 4);
assert_ne!(b_sharp_3, c_4); // spelled differently…
assert!(b_sharp_3.sounds_like(c_4)?); // …same sound
assert_eq!(c_4.midi()?.key, 60);
```

**The alteration is a rational number of semitones** (decision D07): 1 is a sharp, −1 a flat, 1/2
a quarter-tone sharp, 1/3 a sixth-tone sharp, up to a triple sharp or flat. That is how MusicXML
writes `<alter>`, so import and export are direct, and it fits the rest of the project, where
nothing is a float. Which glyph draws a quarter tone is the engraver's business (F2B); comma
accidentals of just intonation are not numbers of semitones and wait for tuning, which is a later
rule of `playback`.

**Octaves are scientific** (C4 is middle C) and change at C: B♯3 sounds like C4, C♭4 like B3. The
**sounding pitch** is exact, `12 × (octave + 1) + natural semitones + alteration` on the MIDI scale,
and `midi()` turns it into a `MidiNote`: the nearest key and a bend in semitones. A quarter tone
lies exactly between two keys; the rule takes the **lower** key and bends up by a half, so the
result is deterministic. A key outside 0–127 is a `PitchError::MidiOutOfRange`, never clipped.
Chromatic pitches take a fast path with plain integer sums. The rule itself lives in
`MidiNote::nearest(sounding)`, which takes any exact sounding pitch: `midi()` calls it for
microtonal spellings, and the MIDI file export calls it for the played notes, so the model and the
file always give a note the same key (ADR-0033). It has the same integer fast path as `midi()`, so
the export's chromatic notes cost no rational arithmetic.

An **`Interval`** is a pair (diatonic steps, semitones), both signed, the same pair MusicXML uses for
transposing instruments. Its **quality** is derived from the difference between its semitones and
those of the major or perfect interval with the same number: for unisons, fourths and fifths 0 is
perfect and ±n is n-times augmented or diminished; for the others 0 is major, −1 minor, +n
augmented, −(n+1) diminished. A microtonal interval has no standard quality and answers `None`.

```rust
let c4 = Pitch::new(Step::C, Alteration::NATURAL, 4);
let third = Interval::from_quality(Quality::Major, 3, false)?;
assert_eq!(c4.transposed(third)?, Pitch::new(Step::E, Alteration::NATURAL, 4));
// The B♭ clarinet sounds a major second lower than written:
let clarinet = Interval::from_quality(Quality::Major, 2, true)?;
let written = c4.transposed(clarinet.reversed())?; // D4
```

**Transposition** adds the steps to the pitch's place in the sequence of letters (which gives the
new letter and octave), then chooses the alteration that moves the sound by exactly the interval:
F♯4 up an augmented sixth is D𝄪5, never E5. A result beyond a triple sharp is an error.

**Keys** (`Key`, `TraditionalKey`, `Mode`) count sharps or flats in fifths, from −14 to +14 (keys
beyond seven, like D♯ major for a B♭ clarinet playing in C♯ major, come out of transposition), with
seven modes and "none". `Key` is an enum with one variant on purpose: free signatures (Bartók,
maqam…) were deferred by the owner and will be a second variant, at the MusicXML import (after
F2B) or at the first concrete need. The computations use the **line
of fifths** (… B♭ −2, F −1, C 0, G 1, D 2 …): a key of k fifths holds the seven places
`[k − 1, k + 5]`, so the alteration of each letter, the tonic of each mode and the transposition of a
key are one addition each. `Pitch::spell_midi` picks the spelling of a MIDI key inside a window of
twelve fifths, `[k − 4, k + 7]` (C major: C♯ E♭ F♯ A♭ B♭), shifted by one in minor so that the
leading tone is a sharp (A minor: G♯).

**Tests.** `tests/pitch_cases.rs` has 14 groups of hand-written cases a musician can check (B♯3 and
C♭4, quarter tones in MIDI, qualities from doubly diminished to doubly augmented, B♭ clarinet, horn
in F, piccolo, double bass, theoretical keys). `tests/pitch_oracle.rs` compares the library with an
oracle that shares no formula with it: natural notes by walking the major scale, keys by applying
one accidental at a time in the order of sharps, qualities from a textbook table, tonics as degrees
of the major scale; it also checks every MIDI key in every key and mode exhaustively. Five injected
bugs were caught; one of them (a wrong Lydian tonic) only after the tonic oracle was added.
`tests/pitch_no_alloc.rs` checks that nothing allocates.

**Benchmarks** (`benches/pitch.rs`, batches of 64, instructions per call): MIDI conversion ≈ 155 on a
mix with one quarter tone in eight (≈ 650 before the chromatic fast path), transposition ≈ 560,
interval and quality ≈ 800, spelling a MIDI key ≈ 100.

#### The document skeleton

`src/id.rs` and `src/document/` (step F1.08, ADR-0022 §1–3) hold the **structure** of the
document. `document/` is one module split into files only to keep each readable: `mod.rs` holds
`Document` itself, its derived indices and its tests, `error.rs` the `DocumentError`,
`structure.rs` the tracks, instruments, staves, voices and the `BarList`, `builder.rs` the
`DocumentBuilder`; `mod.rs` re-exports them, so the paths do not change; the events inside the voices are described in the next section, the form arrives in
F1.10.

**IDs.** Every object that something else can point to has an ID: `TrackId`, `InstrumentId`,
`StaffId`, `VoiceId`, `BarId` (later steps add events, noteheads and spanners). They are distinct
types, so the compiler rejects a staff where a voice is expected, but underneath they are all
`u64` values from **one counter per document** that starts at 1 and only grows. An ID is never
handed out twice, not even after an undo, so selections, caches and redo steps can never confuse
two objects. The value is a `NonZeroU64`: 0 is never an ID, so an `Option<BarId>` takes 8 bytes
and not 16. Running out of IDs (impossible in practice: a billion objects per second for 584
years) is a typed error, never a wrap-around.

**Structure.** Document → tracks (only instrument tracks for now) → one `Instrument` per track,
with the name the user gave it (their own text, not a translation key), its transposition (the
written-to-sounding interval of ADR-0023 §7) and its **staves** (a staff is the whole set of lines
the notes are written on) and **voices**. A voice belongs to the instrument, not to a staff: it
has a *home staff*, and from F1.09 each note records the staff it is drawn on, so a melody moving
from the right hand to the left hand of a piano stays one voice.

**Bars.** The `BarList` is the ordered list of `BarId`s: it says which bar is which and how many
there are, and nothing else. Bar lengths, meters and numbers stay in the meter map, which the
document holds next to the tempo map: repeating them here would be the duplication ADR-0003
forbids. What is attached to a bar (from F1.09 the notes) is keyed by `BarId`, so inserting a bar
will move nothing else. An inverse index (`BarId` → position) answers in O(1) on average, with our
own hasher: one multiplication by 2⁶⁴/φ instead of the standard `SipHash`, which defends against
keys chosen by an attacker, while our keys come from our own counter. The hasher and the two maps
built on it, `IdMap` and `IdSet`, are public: `playback` and `io` use them for their own maps keyed
by IDs (tie chains, arpeggios, the bars of a file being loaded), so every such map in the workspace
hashes the same way. Inside the model, `BarList::key(bar)` is the bar's index as a sort key
(`u32::MAX` for an unknown bar), the one place of a rule once written out nine times.

**How a document is created.** With a `DocumentBuilder` (owner's decision, 2026-11-02): it is for
documents that do not exist yet (the file being opened, the reference score generator, tests and
benchmarks), while an existing document will change only through the commands of F1.11
(ADR-0003 §4). A new instrument gets **one voice per staff**, each at home on its own staff;
`add_voice` adds more on any staff of the same instrument. There is no default meter, tempo or key:
they are the caller's choice. Since F1.09b the builder takes the initial key (at concert pitch)
and one clef per staff instead of a number of staves, so a staff without clef or a score without
key cannot be built (owner's decision, 2026-11-02), and `build` returns a `Result`. Since F1.09c it
takes the initial **tempo mark** instead of a ready-made tempo map, and `new` returns a `Result`
too: the tempo map is derived from the marks (next sections).

```rust
let c_major = Key::traditional(0, Mode::Major)?;
let mut builder = DocumentBuilder::new(meter_map, initial_tempo_mark, c_major)?;
for _ in 0..8 {
    builder.add_bar()?;
}
// A piano: two staves with their clefs, so two voices, one at home on each staff.
let unison = Interval::new(0, Rational::ZERO);
let piano = builder.add_instrument_track("Piano", unison, &[Clef::TREBLE, Clef::BASS])?;
let upper = builder.document().track(piano).unwrap().instrument().staves()[0].id();
builder.add_voice(upper)?; // a second line in the right hand
let document = builder.build()?; // build() validates the document (next section)
assert_eq!(document.bars().len(), 8);
```

The builder takes the IDs in a documented order (a bar one; an instrument track the track's, the
instrument's, one per staff, one per voice), so the same calls always give the same document, IDs
included. An error leaves the builder as it was and consumes no ID. The objects that commands can also
create (events, tuplets, slurs, marks, dynamics, hairpins, the form, bar repeats, pass rules) are
put in place by the **edit layer**, `Document::place_object`, the very code an `Edit::Insert` runs:
the builder takes the IDs, makes the object, and gives the IDs back (`IdCounter::give_back`) if
the edit layer refuses it. So the rules of where an object may go, which duplicates are refused and
how each list is kept sorted exist once, shared by the builder and the commands (review point A1:
they used to be written twice, three times for events). Bars, tracks and voices, which no edit
creates one by one, stay the builder's own.

**Limits** (owner's decision, 2026-11-02): at most **16 staves** and **256 voices** per instrument.
They are not musical limits (the interface may still offer four voices per staff, or any other
number) but technical ones: no real score gets close, and they stop a corrupt or malicious file
from asking for millions of voices when it is opened. Raising them changes a constant, not the file
format.

**Lookups.** Bars are many, so they have the hash index; tracks and staves are few (a few hundred
in a large orchestral score) and are found by a linear scan. **Voices** have an index too
(`voice_index`, voice → its track and its place among the instrument's voices), although they are
as few: every event placed, looked up or edited needs its voice, and the scan measured ≈ 70 M
instructions out of the ≈ 890 M of loading the heavy reference score (review, 2026-11-08). Voices
and tracks are only ever appended, by the builder, so the index never has to move an entry. The
index from ID to location that ADR-0022 §1 describes is for events, which are hundreds of
thousands (F1.09).

**Tests.** `tests/document_cases.rs` has 12 hand-written cases (IDs in sequence across kinds, one
voice per staff, extra voices, transposing instruments, bar starts after a pickup, the limits at 16
and 256 with nothing consumed on refusal, unknown staves and bars, determinism, error texts);
`src/id.rs` and `src/document/` test the exhaustion of the counter from the inside.
`tests/document_oracle.rs` applies random sequences of builder calls to the library and to a naive
oracle written in the test (a plain counter and vectors of numbers), comparing the whole document
after every call, and checks that every ID is distinct and the bar index is the exact inverse of the
list. Four injected bugs (voices on the wrong staff, the voice limit off by one, the counter room
check removed, a wrong bar index) were all caught. `tests/document_no_alloc.rs` checks that no
lookup allocates.

**Benchmarks** (`benches/document.rs`, a skeleton the size of ADR-0022's heavy score: 1 000 bars,
20 instruments, 30 staves, 40 voices; batches of 64, instructions per call): `BarId` → index ≈ 42,
bar start ≈ 510 (index plus meter map search among 20 segments), voice by ID with its instrument ≈
280.

#### The content of the voices

`src/event.rs`, `src/content.rs`, `src/marks.rs` and `src/validate.rs` (step F1.09b, ADR-0024
§1–§4 and §9) fill the voices with music. The markings on the events, the performance offsets and
the slurs are in the next section, dynamics, hairpins and tempo marks in the one after it.

**Events.** A voice holds one **chunk** per bar, aligned with the bar list: a chunk is empty
(`None`, no memory used) or an `Arc` of a vector of events sorted by their **offset** from the
start of the bar (events at the same offset keep the order they were entered in). The `Arc` is for
snapshots (ADR-0022 §7): a background reader shares the chunks, and an edit copies only the chunk
it touches. An event is a `Chord` or a `Rest`, with its own `EventId` and the staff it is drawn on
(by default the voice's home staff, any staff of the same instrument for cross-staff notes; the
builder resolves it in one place, `DocumentBuilder::staff_of`). A
chord has one or more `Note`s, each with its own `NoteId`, its spelled pitch at concert pitch and
its tie; the noteheads are kept sorted by sound (F♯4 before G♭4 by letter), and a single note
costs no allocation of its own.

**Note values.** What is stored is the written value: a `BaseValue` (maxima to 1024th) and up to
four dots. The length in whole notes is **derived**, never stored: `NoteValue::length` builds it
with shifts, `Voice::metric_duration` multiplies the ratio of each tuplet that contains the event.
Storing the number too would be two copies of one fact (ADR-0003). A **whole-bar rest**
(`RestValue::WholeBar`) lasts whatever its bar lasts in the meter map, pickup bars included, so a
meter change cannot make it wrong.

**Tuplets.** `Tuplet::new(3, 2, eighth)` is "three eighths in the time of two". Tuplets live in a
table of their voice, and each event records the innermost tuplet that contains it; `parent` makes
the nesting a chain of at most four (with terms up to 255 nothing can overflow). A tuplet may cross a
barline: the note that would straddle it becomes two tied notes, both members of the same tuplet.
An incomplete tuplet is a valid state (it happens while typing).

**Ties.** A tie is a link stored on the notehead it starts from: `Tie::To(note)`, or
`Tie::LetRing` for a laissez-vibrer. The target may be in another voice of the same instrument
and spelled differently, as long as it sounds the same and comes later in score order (see
"Score order" below).

**Clefs and key signatures.** They cannot be events of a voice: a staff carries several voices,
and a voice may move between staves. Each staff has its initial clef and a list of clef changes at
(bar, offset); the document has its initial key (at concert pitch) and a list of key changes; an
instrument may override the key from a point on (`KeyOverride`: another signature, "no signature"
for horns written without one, or back to the score's key). `clef_at`, `key_at`,
`instrument_key_at` and `written_key_at` answer with a binary search; the written key of a
transposing instrument is derived from its transposition (a B♭ clarinet in C major shows D major).

```rust
// A triplet of eighths on beat 1, then a dotted quarter from 5/8 to the barline, tied to an
// eighth at the start of the next bar.
let eighth = NoteValue::plain(BaseValue::Eighth);
let triplet = builder.add_tuplet(voice, Tuplet::new(3, 2, eighth)?, None)?;
let g4 = Pitch::new(Step::G, Alteration::NATURAL, 4);
for i in 0..3 {
    // Offsets 0, 1/12 and 2/12 of a whole note.
    let offset = Duration::from_rational(Rational::new(i, 12)?);
    builder.add_chord(Placement::new(voice, bar0, offset).in_tuplet(triplet), eighth, &[g4])?;
}
let dotted_quarter = NoteValue::new(BaseValue::Quarter, 1)?;
let five_eighths = Duration::from_rational(Rational::new(5, 8)?);
let long = builder.add_chord(Placement::new(voice, bar0, five_eighths), dotted_quarter, &[g4])?;
let next = builder.add_chord(Placement::new(voice, bar1, Duration::ZERO), eighth, &[g4])?;
builder.set_tie(long.notes[0], Tie::To(next.notes[0]))?;
let document = builder.build()?;
// Derived, never stored: a dotted quarter lasts 3/8.
assert_eq!(document.metric_duration(long.event)?, Duration::from_rational(Rational::new(3, 8)?));
```

**What `build` checks.** Each builder method checks what it can see locally before creating
anything (the bar, voice, staff and tuplet exist and belong together, offsets are not negative,
nesting is at most four deep). `Document::validate`, which `build` runs, checks the rules that need
more: no two events of a voice overlap within a bar (gaps are fine, and an **overfull** bar is still
valid: its last notes simply reach past the barline), a whole-bar rest is alone, and every tie goes
to the same sound, later, in the same instrument. The first violation comes back as a typed
`Violation` naming the event or notehead.

**Lookups.** A derived index from `EventId` and `NoteId` to (voice, bar) finds any event or
notehead: one hash lookup, the voice scan, a scan of one chunk. `events(voice, bar)` gives a
chunk, `metric_duration` and `event_position` the derived time of an event, and `point_position`
the written position of any `ScorePoint` (bar start plus offset), which `playback` uses for pass
rules, dynamics and hairpins. None of these allocates.

**Tests.** `tests/voice_cases.rs` has 16 hand-written cases, one per case of ADR-0024 §13 in this
step (enharmonic chord, nested tuplets with 1/12 and 1/30, incomplete tuplet, tuplet across a
barline with a tied split, overfull bar, whole-bar rest after a pickup and a meter change, legal and
illegal ties, clef changes mid-bar, keys of a B♭ clarinet, a horn without signature and a violin
with an override, cross-staff notes, placement errors). `tests/voice_oracle.rs` compares random
voices with random nested tuplets against an oracle with its own `i128` fractions: every duration,
and whether `build` succeeds or which violation it reports; another property compares `clef_at`
with a linear scan. Six injected bugs (a wrong length for double dots, the parent tuplet ignored,
overlap at `<=`, the clef lookup off by one point, events at the same offset inserted in the wrong
order, the whole-bar rule loosened) were all caught; the insertion order only by the oracle.
`tests/voice_no_alloc.rs` checks that no lookup allocates and that `validate` makes a single
allocation.

**Benchmarks** (`benches/voice.rs`, 200 bars × 10 voices, 10 000 events with triplets and
two-note chords; instructions per call): duration while walking a system ≈ 320, duration by event
ID ≈ 625, event by ID ≈ 200, `clef_at` ≈ 470, `written_key_at` ≈ 555; `validate` of the whole
score ≈ 5.5 million (≈ 550 per event, about 2 ms).

#### Markings on the events and slurs

`src/marking.rs` and `src/slur.rs` (first part of step F1.09c, ADR-0024 §5–§7 and §10) add what is
written **on** the events, and the slurs. Dynamics, hairpins and tempo marks are in the next
section.

**Grace notes.** A grace chord is a chord with a `Grace`: an acciaccatura or an appoggiatura,
placed **before** the event it ornaments (at that event's offset) or **after** the event it
follows (at the offset where that event ends: the *Nachschlag*, or the closing notes of a trill).
It keeps its written value (the eighth that is drawn) but its metric duration is **zero**, so it
never moves the following events; how much time it takes from its neighbours when played is a
playback rule (F1.13). Since several events can now sit at one offset, a chunk is sorted by
(offset, **slot**): first the `After` graces of the event that ends there, then the `Before` graces
of the event that starts there, then that event. The slot is derived from the grace, never stored.
Graces cannot be in a tuplet (`DocumentError::GraceInTuplet`).

**Articulations, ornaments, fermatas, arpeggios.** They belong to the chord, drawn once per stem:
an `ArticulationSet` (a bit set in a `u16`: accent, marcato, staccato, staccatissimo, spiccato,
tenuto, portato, stress, unstress, soft accent; portato is its own mark, not staccato + tenuto), at
most one `Ornament` (trill with the optional accidental of its auxiliary note, turn, inverted
turn, mordent and upper mordent named after SMuFL because MusicXML's names are often swapped,
single-note tremolo with 1 to 4 strokes), a `Fermata` (short, normal, long, very long; also on a
rest, so a general pause is a whole-bar rest with a fermata) and an `Arpeggio` (plain, up, down, or
the non-arpeggio bracket). Setting one of the chord-only markings on a rest is
`DocumentError::NotAChord`.

**Performance offsets.** Every notehead carries its `PerformanceOffsets` inline: `onset` and
`length` as signed durations in **musical time** (a note a 64th early has `onset = −1/64`, so the
feel follows any tempo change) and `velocity` as a signed delta on the 16-bit scale of MIDI 2.0.
They are zero by default and stored exactly as given: clamping (a note before 0, a negative length,
a velocity off the scale) is done by playback on the result, so that nothing is lost when the
written dynamics change later.

**Slurs.** A `Slur` joins a start event and an end event and is kept in its **instrument**'s table,
sorted by ID, because it may join two voices of the instrument (a phrase passing between the hands
of a piano). Slurs may nest and share ends. A derived index answers "which slurs start or end on
this event" (`slurs_at`) with one hash lookup; up to two slurs per event it stores the IDs inline,
so it costs no allocation per entry.

**Score order.** With graces, "later" is no longer only "a later position": an acciaccatura and
its main note start at the same point. `Document::comes_before` compares events by position, then
by slot, then (inside one chunk) by their place in it; two events of different voices at the same
position and slot are simultaneous. Ties and slurs must go forwards in this order (owner's decision
of 2026-11-02), so an acciaccatura can be slurred or tied to its main note; for events without
graces the rule is the same as before.

```rust
// An acciaccatura slurred to an accented quarter with a trill; the quarter played a 64th early.
let quarter = NoteValue::plain(BaseValue::Quarter);
let main = builder.add_chord(Placement::new(voice, bar, Duration::ZERO), quarter, &[g4])?;
let grace = Grace { kind: GraceKind::Acciaccatura, attach: GraceAttach::Before };
let eighth = NoteValue::plain(BaseValue::Eighth);
let a4 = Pitch::new(Step::A, Alteration::NATURAL, 4);
let small = builder.add_grace_chord(Placement::new(voice, bar, Duration::ZERO), grace, eighth, &[a4])?;
builder.set_articulations(main.event, ArticulationSet::EMPTY.with(Articulation::Accent))?;
builder.set_ornament(main.event, Some(Ornament::Trill { auxiliary: None }))?;
let early = PerformanceOffsets { onset: Duration::from_rational(Rational::new(-1, 64)?), ..PerformanceOffsets::NONE };
builder.set_offsets(main.notes[0], early)?;
let slur = builder.add_slur(small.event, main.event, SlurPlacement::Auto)?;
let document = builder.build()?;
// The grace lasts zero and comes first in score order, although both start at the same point.
assert_eq!(document.metric_duration(small.event)?, Duration::ZERO);
assert!(document.comes_before(small.event, main.event)?);
assert_eq!(document.slurs_at(main.event), [slur]);
```

**What `validate` adds.** Rule 4: a `Before` grace has a main event at its offset in its voice
and bar, an `After` grace sits exactly where the previous main event of its chunk ends (several in
a row are fine); a grace inside a main event is reported as an overlap. Rule 5: both ends of a slur
exist and belong to its instrument, and the end comes after the start in score order. Both rules
run in the same single pass over the chunks and add no allocation.

**Tests.** `tests/marking_cases.rs` has 9 hand-written cases (articulation round trips and portato,
graces with zero duration and their slot order, a grace refused in a tuplet, graces without their
main event, ornaments with tremolo bounds and fermatas on rests, offsets per notehead, slurs that
nest and cross voices with the index, score order with graces and simultaneous voices, slur
errors that consume no ID). `tests/marking_oracle.rs` builds random bars of main notes and graces
with random slurs and compares them with an oracle that counts in sixteenths as plain integers: the
chunk order, whether `build` succeeds, `comes_before` on every pair, `slurs_at` on every event and
the zero duration of graces. Four injected bugs (slots swapped, the `After` rule switched off, the
chunk tie-break of the score order reversed, the index losing a third slur) were all caught by the
oracle. `tests/marking_no_alloc.rs` checks that no lookup allocates and that `validate` still makes
a single allocation.

**Benchmarks** (`benches/marking.rs`, 200 bars × 10 voices, 12 000 events with a grace before and
after each bar, 4 500 slurs; instructions per call): `slurs_at` ≈ 48, slur by ID ≈ 640,
`comes_before` ≈ 1 670; `validate` of the whole score ≈ 13.8 million (≈ 1 150 per event, about
4.5 ms). Rule 4 runs inside the pass of rule 1 and reuses the durations it computes: a separate
pass had doubled the cost of `validate`. On the score of `benches/voice.rs`, which has no graces or
slurs, `validate` went from ≈ 5.49 to ≈ 5.76 million (+5%, about 27 instructions per event for the
new checks); every lookup stayed within ±0.5%.

#### Dynamics, hairpins and tempo marks

`src/dynamic.rs` and `src/tempo_mark.rs` (second part of step F1.09c, ADR-0024 §8 and §11) add how
loud and how fast the music is written to be. Both are **position-anchored**: they sit at a
`ScorePoint` (a bar and an offset, new in `src/marks.rs`), not on a note, so a *p* under a rest or a
tempo change in the middle of a held chord is ordinary writing, and they follow their bar when bars
are inserted before it.

**Dynamics.** A `Dynamic` says a `DynamicMark`: a level of the scale (`DynamicLevel`, *pppppp* to
*ffffff*, ordered soft to loud so that `Ord` answers "is this louder?"), one of the accents and
combinations (*sf*, *sfz*, *sffz*, *fz*, *rf*, *rfz*, *fp*, *sfp*, *sfpp*, *pf*, *n*), or free text
(`OtherDynamic`, "subito p", with an optional level for playback). The standard names are Italian
in every language and are drawn, not translated; free text is the user's own and never empty
(`DocumentError::EmptyText`). Each instrument keeps its dynamics in one list sorted in score order.
A `DynamicPlacement` holds two separate things: the **scope** (the whole instrument, the usual case
including a piano's dynamic between its staves, or one voice, for divisi) and the **staff** it is
drawn on, which changes nothing in playback. There is at most one dynamic per scope at a point
(`DuplicateMark`); an instrument dynamic and a voice dynamic may share one. Nothing here is a
velocity: playback (F1.13) derives velocities from the dynamics, and the notes' velocity offsets are
deltas on top, so a test checks that adding dynamics never touches a note.

**Hairpins.** A `Hairpin` runs from a start point to an **excluded** end point, with a
`HairpinShape` (crescendo or diminuendo, wedge or text, *al niente*). The builder refuses one that
does not go forwards (`HairpinNotForward`); `validate` (rule 6) refuses two hairpins of the same
scope that overlap, in one pass over the instrument's list sorted by start, remembering the last end
per scope. Touching is fine ("cresc. up to here, dim. from here"), and so is a dynamic inside a
hairpin.

**Tempo marks** (choice C5 = T2 of ADR-0024). A `TempoMark` is what is printed, text and/or a
change: `TempoMarkChange::Immediate(Metronome)` (a tempo, printed or hidden: a hidden one is a DAW
user's tempo automation) or `Gradual(GradualMark)` (to a tempo, up to an explicit end point,
optionally jumping first to a starting tempo). The **tempo map is derived from the marks** and never
edited directly, so the score cannot say 120 and play 90. The rules approved by the owner (E1–E3):
the initial mark is a field of the document with its own `TempoMarkId`, takes the document's first
ID and must set a tempo at once (`InitialTempoNotImmediate`); a text-only mark changes nothing in
the map; a gradual change ends at its own point.

How the map is derived (`Document::walk_tempo_marks`, then `TempoMap::from_changes`): the marks are
read in score order; a gradual change must end after it starts and no other change may start inside
it, both judged in score order, on what the user sees (`Violation::GradualTempoNotForward`,
`Violation::TempoChangeInsideGradual`). Each point becomes the start of its bar plus its offset,
**clamped to the barline** (owner's decision of 2026-11-03): an overfull bar is a valid state, and
without the clamp a mark at offset 5/4 of a 4/4 bar would land after a mark at the start of the
next bar. Clamping keeps the order; two marks may then land on the same position, and the later
one in score order wins (the other stays written); a gradual change shrunk to nothing acts as an
immediate change to its target. `add_tempo_mark` puts the mark in place, derives the map, and on
failure takes the mark out again and gives its ID back: all or nothing, no ID consumed. `validate` (rule 7) runs the same walk without building the map, so it
allocates nothing more.

```rust
// "Andante ♩ = 60" at the start, a ritardando over bar 4 and "a tempo" at bar 5.
let quarter = Duration::from_rational(Rational::new(1, 4)?);
let andante_tempo = Tempo::new(quarter, Rational::from_integer(60)?)?;
let andante = TempoMark::immediate(Some("Andante"), Metronome::shown(andante_tempo))?;
let mut builder = DocumentBuilder::new(meter_map, andante, c_major)?;
let bars: Vec<BarId> = (0..8).map(|_| builder.add_bar()).collect::<Result<_, _>>()?;
let rit = GradualMark { from: None, to: Tempo::new(quarter, Rational::from_integer(40)?)?, end: ScorePoint::start_of(bars[5]) };
builder.add_tempo_mark(ScorePoint::start_of(bars[4]), TempoMark::new(Some("rit."), Some(TempoMarkChange::Gradual(rit)))?)?;
builder.add_tempo_mark(ScorePoint::start_of(bars[5]), TempoMark::immediate(Some("a tempo"), Metronome::hidden(andante_tempo))?)?;
// A p for the whole piano under the upper staff, and a crescendo over bar 2.
builder.add_dynamic(piano, ScorePoint::start_of(bars[0]), DynamicPlacement::instrument(upper), DynamicMark::Level(DynamicLevel::P))?;
builder.add_hairpin(piano, ScorePoint::start_of(bars[2]), ScorePoint::start_of(bars[3]), DynamicPlacement::instrument(upper), HairpinShape::CRESCENDO)?;
let document = builder.build()?;
// The tempo map is derived: 0 → ♩ = 60, 4 → rit. to ♩ = 40 until 5, 5 → ♩ = 60.
assert_eq!(document.tempo_map().changes().len(), 3);
```

**Tests.** `tests/dynamic_cases.rs` (7 cases: the order of the levels, sorting and one dynamic per
scope, the placement checks with no ID consumed, free text, ADR-0024 §13's "a dynamic never touches
a note's offsets", hairpins that touch, overlap only within a scope) and `tests/tempo_mark_cases.rs`
(11 cases computed by hand: the initial mark, empty marks, text-only and hidden marks, a ritardando
with "a tempo", a starting tempo, a change inside a gradual one refused all or nothing, gradual
changes that do not go forwards, the points, meters, the clamping with "the later one wins", a
gradual change shrunk to nothing). `tests/tempo_mark_oracle.rs` compares random marks and hairpins
on random meters with an oracle that counts in eighths: whether each mark is accepted and with which
error, the builder unchanged after a refusal, the derived map, and the first hairpin overlap that
`build` reports. Seven injected bugs (no clamping, the earlier mark winning, a shrunk gradual change
kept, "inside" with `<=`, touching hairpins as an overlap, scopes merged, duplicate dynamics
allowed) were all caught, the first six by the oracle too. `tests/dynamic_no_alloc.rs` checks that
reading the lists, the mark in force at a point and the derived map never allocate, and that
`validate` makes at most two allocations.

**Memory per note** (owner's choice E7). `tests/memory.rs` builds a score shaped like the heavy one
of `spikes/model/` (1 000 bars, 30 staves, 41 voices, 221 169 noteheads; no tuplets) with the real
builder and measures what the document keeps with the new `net_bytes` of `orchestra-test-support`:
**257 bytes per note** (56.9 MB), events, derived indices and inline offsets included. The test fails
above **285** (the measure plus about 10%), so that a structure that grows is a deliberate decision.
Since F1.11b part 2b the score comes from the generator shared with the editor's benchmarks;
since F1.16 that generator is the plain preset of `orchestra-test-scores` (ADR-0031), same output.

**Benchmarks** (`benches/dynamic.rs`; instructions): adding a tempo mark near the start of 1 000 bars
with 250 marks, half of them gradual, which derives the whole map again, ≈ 985 000 (about 0.3 ms,
within ADR-0024's estimate of 0.6 ms); the tempo mark in force at a point ≈ 620; `validate` of 200
bars × 10 instruments with 8 000 events, 2 000 dynamics and 2 000 hairpins ≈ 3.3 million. Against
the first part of F1.09c every existing benchmark of the program stayed within ±0.9%.

#### The form: repeats and voltas

`src/form.rs` (first part of step F1.10b, ADR-0025 §2–§3) adds the form of the piece: what is
written once and **unrolled** later by `orchestra-playback` (F1.12) into what is played. Markers,
jumps, bar repeats and pass rules are in the next section.

**On barlines, in the document.** A `RepeatStart` (‖:) belongs to the start of a bar, a
`RepeatEnd` (:‖) to its end, a `Volta` to a run of whole bars (ADR-0025 F1): nothing has an offset,
so a played pass is always a run of whole bars. A repeat in the middle of a written bar is written
by splitting the bar into two irregular bars, as ADR-0018 already allows. The form belongs to the
**document** (`Document::form`), not to an instrument: a repeat barline crosses the whole system.

**Passes.** A `PassSet` is a set of passes 1–64 in one `u64` (bit `k − 1` for pass `k`):
membership, union, disjointness and "is it exactly 1..=n?" are single bit operations. 64 is
`MAX_PLAYS`, the most times a section can be played (F10).

**Repeats.** An end repeat carries `times`, the total number of plays (2 by default, 2–64). An end
without a start goes back to the start of the score (F2); repeated sections never nest or overlap
(F3). **Voltas** form groups: a group starts at the volta holding pass 1, the following voltas come
right after it with higher passes, together they hold exactly 1..=n, there are at least two, and
**every volta but the last ends with an end repeat** of the section ("1. :‖ 2. :‖ 3."; the owner
corrected ADR-0025 on this point while it was being implemented). With voltas, `times` must be 2
or n: a contradiction is refused, not ignored (owner's decision of 2026-11-03).

**What `validate` adds.** Rule 8 merges the start and end repeats in score order and pairs them:
a start must not find another one open; an end without an open start is fine only as the first end
of the score, or as a further end of a volta group. Rule 9 reads the voltas once, splits them into
groups and checks each one. Neither allocates.

**Bar numbers** (`Document::bar_label`, ADR-0025 F9). One `BarNumbering` style per document:
`Continue` (the default: the number is the written bar), `SameAsFirstLettered` ("8a", "8b") and
`SameAsFirst` ("8", "8"). The plain number comes from the meter map with its uncounted bars and
restarts; the two other styles change it on top: the bars of a later volta take the numbers of the
first volta's counted bars (continuing if the later volta is longer: 8a | 8b 9b), the bars after a
group go back by what the group adds beyond its longest volta, and a numbering restart inside a
group wins over the style. The counted bars of a volta are counted with two binary searches in the
list of uncounted bars, so a label costs O(v log u) for the v voltas before it.

```rust
// ‖: bars 1–7 [1. bar 8 :‖] [2. bar 9]: the first example of ADR-0025 §3.
builder.add_repeat_start(bars[0])?;
builder.add_volta(bars[7], bars[7], PassSet::range(1, 1)?, true, None)?;
builder.add_repeat_end(bars[7], 2)?;
builder.add_volta(bars[8], bars[8], PassSet::range(2, 2)?, false, None)?;
builder.set_bar_numbering(BarNumbering::SameAsFirstLettered);
let document = builder.build()?;
// The second volta is "8b", and the bar after it is 9 again.
let label = document.bar_label(bars[8])?.unwrap();
assert_eq!((label.number, label.letter()), (8, Some('b')));
assert_eq!(document.bar_label(bars[9])?.unwrap().number, 9);
```

**Tests.** `tests/form_cases.rs` has 12 hand-written cases: pass sets, simple repeats, nesting
refused, voltas and "1.–3.", "1. :‖ 2. :‖ 3.", every volta rule, the builder's checks, and the bar
numbers of ADR-0025's examples in the three styles, with longer later voltas, several groups,
uncounted bars and restarts. `tests/form_oracle.rs` generates random sections, voltas and
mutations (half of the cases valid, half not) and compares them with an oracle that states the
rules again and numbers the bars **one by one** with a counter, as a copyist would, while the
library computes each number on its own with shifts. The oracle found a real case: a first volta
whose bars are all uncounted, where the library used the bar's own number; the voltas now start
from the first counted bar of the group. Nine injected bugs were all caught, seven by the oracle
from the start and the other two after adding the mutations that produce them (a group of one
volta, a contradicting `times`). `tests/form_no_alloc.rs` checks that labels and the form lists
never allocate and that rules 8 and 9 add no allocation to `validate`.

**Benchmarks** (`benches/form.rs`, 400 bars in 50 sections with 150 voltas, far more than a real
score; instructions per call): `bar_label` with `Continue` ≈ 112, with the lettered style ≈ 13 800
for bars after 25–50 volta groups (about 275 per group: a real score has a handful), from ≈ 18 800
before the counting with binary searches; `validate` of the form ≈ 178 000. Every existing benchmark
stayed within ±0.01% of `main`.

#### Markers, jumps, bar repeats and pass rules

`src/jump.rs` and `src/bar_repeat.rs` (second part of step F1.10b, ADR-0025 §4 and §6–§7)
complete the form.

**Markers and jumps.** A `Marker` is a segno or a coda at the start of its bar, or a Fine or a
"To Coda" at its end (`MarkerKind::at_start`). A `Jump`, at the end of its bar, is the triple that
every notation program uses, "go to / play until / continue at", as a `JumpSpec`: `to` (the start
of the score or a segno), `until` (a Fine or a "To Coda"), `then` (the coda after a "To Coda"),
plus the two choices of ADR-0025: `RepeatsAfterJump` (`Skip` by default: every repeated section
once, only its last volta; `Play`) and `JumpFires` (`AfterRepeats` by default: on the last pass
of the section containing the jump; `OnPass(n)`). Markers are referenced by **ID**, never by a
label, so a D.S.S. cannot point at the wrong segno. `JumpSpec::da_capo()`, `dal_segno(segno)`,
`.al_fine(fine)` and `.al_coda(to_coda, coda)` build the usual ones; a `text` replaces the derived
words for the jumps written as free text ("D.C. senza ritornelli"), and markers and voltas have
one too. At most one start marker, one end marker and one jump per bar.

**Bar repeats** (`BarRepeat`): `count` bars from `first`, on one **staff**, repeat the `span`
bars before them (`BarRepeatSpan::One`, `Two`, `Four`); `count` is a positive multiple of the
span. The repeated bars **store no events** on that staff: F1.12 will play the source bars, and an
edit of the source reaches every repetition, because there is no copy. **Pass rules** (`PassRule`):
a range of an instrument or a voice played only on the passes of a `PassSet` of the repeated
section containing it ("1st time tacet" = {2}).

**What `validate` adds.** Rule 10: the targets have the right kinds, the "until" marker lies
between the target and the jump in score order (otherwise the jump never stops there), and
`OnPass(n)` is only for a jump inside a repeated section with at least n plays. Rule 11: a bar
repeat has its source bars, its bars hold no event on its staff, two of one staff do not overlap,
and no form marking lies between its first source bar and its last repeated bar (otherwise "the
previous bars" would depend on the path taken); a pass rule lies inside one repeated section, its
passes are within the section's plays, and two of one scope do not overlap. Both need "the
repeated section containing this bar": `Document::form_sections` reads the form once into a
`FormSections` (the repeat barlines merged like rule 8, a section extended to the further ends of
its voltas, the voltas grouped and attached to their section, which takes its plays from them),
and `FormSections::repeated_at` finds the section whose repeated part (up to its last end repeat,
`last_end`) contains the bar. The same structure is what `playback` walks (it uses `last`, which
also covers the last volta), so the rules and the player always agree on the sections; they used
to compute them with two different algorithms. The checks read it only when there is something to
check (a pass rule, a jump on a given pass), so most documents allocate nothing for it.

```rust
// Segno at bar 2, a repeated chorus 2–4 with "To Coda" at the end of bar 3, D.S. al Coda at the
// end of bar 5, coda at bar 6: the jump is taken after the chorus's last pass, and the repeat is
// skipped after it (the classical convention, ADR-0025 F4).
let segno = builder.add_marker(bars[2], MarkerKind::Segno, None)?;
builder.add_repeat_start(bars[2])?;
let to_coda = builder.add_marker(bars[3], MarkerKind::ToCoda, None)?;
builder.add_repeat_end(bars[4], 2)?;
let coda = builder.add_marker(bars[6], MarkerKind::Coda, None)?;
builder.add_jump(bars[5], JumpSpec::dal_segno(segno).al_coda(to_coda, coda), None)?;
// Two bars of the piano's left hand repeated with the two-bar sign; the trumpet tacet the first
// time through the chorus.
builder.add_bar_repeat(lower_staff, bars[7], 2, BarRepeatSpan::Two)?;
builder.add_pass_rule(trumpet, ScorePoint::start_of(bars[2]), ScorePoint::start_of(bars[5]),
    DynamicScope::Instrument, PassSet::range(2, 2)?, Some("1st time tacet"))?;
let document = builder.build()?;
```

**Tests.** `tests/jump_cases.rs` has 11 hand-written cases: a D.S. al Coda around a repeat, a D.C.
al Fine with the repeats played and a free text, a jump on a chosen pass, two segni, the kinds of
the targets, the "until" between target and jump, `OnPass` outside a section or beyond its plays,
the builder's checks, bar repeats on the piano's lower staff with an overlap and a staff that is
not empty, the source and the form markings of a bar repeat, pass rules with their violations, and
a section with "1. :‖ 2. :‖ 3." that reaches its second volta. `tests/jump_oracle.rs` builds a
valid form with random markers, jumps, bar repeats, pass rules and left-hand notes (each case with
only some of them, about a third of the cases valid) and compares `build` with an oracle that
states rules 10 and 11 on plain integers. Ten injected bugs were all caught, eight by the oracle;
the generator first produced almost only invalid cases (109 valid out of 1 024, very few with
jumps), and was made to lean towards valid objects. `tests/form_no_alloc.rs` now has markers, a
jump and a bar repeat too: reading them never allocates, and `validate` still makes one allocation
(the pass-rule check allocates a small list of scopes only when an instrument has pass rules).

**Benchmarks** (`benches/form.rs`, same score): `validate` with a segno, a Fine and a D.S. al Fine
on pass 2 in each of the 50 sections ≈ 933 000 instructions, about 15 000 per jump for the section
lookup on a score far beyond real ones; it was ≈ 1.96 million before the lookup stopped at the
first section after the bar and computed the plays only once.

#### Edits, transactions and undo

Since F1.11b part 1 an existing document changes only through an **`Editor`** (ADR-0003 §4,
ADR-0026): the document, its one undo history and the transaction in progress. Four new modules:

- `edit`: the **primitive edits**, three verbs over one enum of object kinds plus the bar and meter
  operations and the values the document has once:

  ```text
  Edit = Insert(Object) | Remove(ObjectRef) | Replace(Object)
       | InsertBars { at, ids, meter } | RemoveBars { at, count }
       | Meter(MeterEdit) | SetInitial(Initial)
  ```

  Applying an edit (`Document::apply_edit`, crate-private) returns its **exact inverse**: an
  `Insert` gives the `Remove` of the same ID, a `Remove` the `Insert` of the whole object with its
  exact place, a `Replace` a `Replace` with the old content, `InsertBars` gives `RemoveBars` and
  back. Undo applies the inverses in reverse order, and what it returns is exactly the redo.
- `change`: the **`ChangeSet`** every transaction, undo and redo returns: the (voice, bar) cells
  whose events changed, the objects inserted, removed and replaced (bars included), the first bar
  from which the meter map may answer differently, the first position from which the tempo map
  differs, whether the form changed, and (since F1.13c, ADR-0027 §14 H11) the instruments whose
  dynamics or hairpins changed. Each edit records its own entries, so no notification can be
  forgotten; the lists are sorted and deduplicated once at the end. "The form changed" means
  that the unrolled path must be recomputed: a form marking (`ObjectRef::is_form_marking`, the
  one list of them, which the local check reads too) or a bar or the numbering style, which
  change the played bars without being markings whose rules the local check looks at.
- `editor`: `Editor::transact` runs a closure as **one transaction = one step of undo**; if the
  closure returns an error, every edit it applied is reverted. The tempo map is derived again once,
  at the end, and only if a tempo mark or a bar start changed; if it fails, the transaction is
  reverted too. The history is **linear** and bounded by **memory** (`DEFAULT_HISTORY_LIMIT`,
  128 MB, the most recent step always kept), and the document gains a **revision** number.
  Since F2.22c1 the editor also keeps a **history state** (`Editor::history_state`): each
  committed transaction gets a new number, never used before, and every stored step remembers the
  state it leads to (`Step::target`), so an undo gives back the state from before the step and a
  redo the state after it. Equal states mean the same content reached through the history; the
  project compares them to know whether there are unsaved changes (ADR-0050, precision of DG5).
- `editor_tests` (tests only, see below).

```rust
let mut editor = Editor::new(document);
// One transaction = one step of undo. `?` on a refused edit reverts the whole transaction.
let changes = editor.transact(|tx| {
    tx.apply(Edit::Remove(ObjectRef::Event(grace)))?;
    tx.apply(Edit::Remove(ObjectRef::Slur(slur)))
})?;
assert_eq!(changes.removed().len(), 2);
editor.undo()?;   // both come back, with the same IDs and in the same places
editor.redo()?;   // and go again
```

**What an edit checks.** The structure: the right container, sorted lists, derived indices in
step, IDs unique and already handed out by the counter (an ID not handed out yet would collide with
a later object). The musical invariants (no overlaps in a voice, ties to the same pitch, a valid
form) are the commands' job, in part 2. One rule follows: **an insertion checks only what no other
edit can take away**. Bars can only be removed when nothing refers to them (`BarsNotEmpty`),
tuplets only when no event uses them (`TupletInUse`); a slur, on the other hand, does not check
that its events exist, nor a jump that its markers do, because a later edit of the same
transaction may have removed them, and then undo would fail.

**A document without bars** (F2.12a5b). The meter map shifts its entries when bars are inserted,
so an insertion into a document without bars would push the initial meter past the new last bar
(validation rule 13 forbids it). `InsertBars` into such a document therefore keeps the span's
entries and the initial meter only, refusing a span whose first bar has another meter
(`BarSpanMismatch`), and `RemoveBars` of every bar (only undo does it) gives the first bar's meter
back as the initial one: the two stay exact inverses.

**Orders that do not depend on history.** Where a list may hold several objects at one point
(dynamics, hairpins, voltas, bar repeats, pass rules) they are sorted by (point, ID), and the
"slurs at an event" index by ID: removing an object and inserting it back gives an identical list.
Events are the exception, because at one (offset, slot) their order is musical (grace notes in a
row): a removed event remembers its place in the chunk (`Chunk::remove` and `Chunk::insert_at`).
An emptied chunk goes back to "no allocation", so it compares equal to a chunk that never held
anything. `Document::same_content` compares two documents ignoring the ID counter and the revision,
which only grow; `Document::indices_are_consistent` rebuilds every derived index and compares.

**Tests** (`src/editor_tests.rs`, inside the crate because the objects' constructors are
crate-private): nine hand-written cases (grace notes back in their order after an undo, a failed
transaction, an empty transaction, the change sets of the two maps, busy bars, IDs never handed
out, the bounded and linear history, structural refusals) and a property test: a rich document (every
kind of object) receives random transactions of random edits, many of them refused, interleaved with
undos and redos, against a model made of one snapshot per step of the history; after every step
the indices must agree with a rebuild from scratch and the tempo map with the marks. The test found
at once that a transaction may also fail at the end, when a moved tempo mark lands inside a gradual
change: the model now expects that. Five injected bugs (undo in the wrong order, notehead index left
behind by a replacement, slur index entry left behind, no chunks for new bars, a removed event
forgetting its place) were all caught; the second one only after the generator learned to change
the noteheads of a chord. The benchmarks of the editor came with part 2b (see below).

#### Commands, gestures and the local check

Since F1.11b part 2a the document is changed with **commands** (module `command`, ADR-0026 §1, §4,
§6 and the precisions of §11): a `Command` says *what* the user wants, as data, and expands into
primitive edits inside a transaction. The history keeps the edits' inverses, never the command, so
redo never runs a command again and never hands out new IDs.

```rust
let mut editor = Editor::new(document);
// One command = one step of undo.
let changes = editor.execute(&Command::EnterEvent(NewEvent {
    at: Placement::new(flute, bar_4, quarter * 3),
    body: NewBody::Chord { value: dotted_half, pitches: vec![g4], grace: None },
}))?;
// A dotted half from the last beat of a 4/4 bar: a quarter tied to a half in the next bar.
// Several commands in one step (a paste):
editor.transact(|tx| {
    tx.execute(&Command::DeleteEvent(a))?;
    tx.execute(&Command::DeleteEvent(b))
})?;
```

The commands of part 2a:

- `EnterEvent(NewEvent)`: a chord, a grace chord or a rest, **only into free space** (V2: over
  another event it is refused). Across a barline it becomes a **tie chain** (V3): cut at every
  barline, each part written with the longest values first (at most two dots: five eighths are a
  half and an eighth), the noteheads of a chord tied pitch by pitch; a rest becomes several rests.
  Past the end of a **free** bar the bar grows instead (V5). A tuplet note across a barline
  was refused (V4) until F1.11c part 2a, which splits it inside its tuplet (see below). Refused:
  past the last bar (W3), a length no value can write (`NotWritable`).
- `DeleteEvent(EventId)`: leaves a **gap** (V6: no rest is written, engraving fills it, like
  Dorico's implicit rests), and takes along the grace notes ornamenting the event, the slurs on it
  and the tuplets left empty; the ties leading into it become `Tie::None`.
- `ChangeEvent { event, change }`: one aspect per `EventChange` variant (move, value, pitch, add or
  remove a notehead, tie, articulations, ornament, fermata, arpeggio, performance offsets, staff).
  A move takes the grace notes along and **never splits** (W1: past the barline the bar becomes
  overfull, a valid state); a new pitch changes the **whole tie chain** (W2); removing the last
  notehead deletes the event.
- `InsertBars { at, count }`: empty bars with the meter, clef, key and tempo in force before them;
  ranges spanning the point grow; between two voltas of a group the new bars join the earlier one
  (X11, part 2b). Refused from the first bar of a bar repeat's source to its end (W6).
- `DeleteBars { at, count }`: the events go (as `DeleteEvent`), the dynamics too; the meter, clef,
  key and tempo last in force inside the run move to the first bar after it (at the start of the
  score they become the initial values); hairpins, pass rules, voltas, bar repeats and gradual
  tempo changes are **clipped** (W4: if the run starts the score in the middle of a gradual change,
  the score starts at the tempo the change arrives at, because a gradual change cannot open the
  score); then a **cascade** (W5) runs the form checks of `validate`
  again and deletes the marking each one reports, until the form is valid. At least one bar stays.

**Atomic commands.** A command that fails is reverted at once, even inside a larger transaction:
the editor remembers where its edits began and applies their inverses (`Editor::execute_open`).

**The local check** (`Document::check_cells`, in `validate.rs`). The event commands do not check
the musical rules one by one: they emit their edits and then the editor runs, **only on the cells
(voice, bar) the command touched**, the rules of `validate` a change of events can break: no
overlap, a whole-bar rest alone, grace notes with their main event, the ties starting there and
those **arriving** there, the slurs on those events, no event under a bar repeat. That is why
entering a note over another one fails with `Violation::Overlap`. To find the arriving ties
without scanning the instrument, the document gains a derived **backward tie index**
(`tie_index`, target → sources, with `Document::ties_into`), kept up to date by every edit like
the slur index. Its entries are an `IdRefs<T>`, the small sorted set (two IDs inline) that the
slur index already used, now generic in `id.rs`. To check the per-chunk rules, `validate` was split:
`check_chunk` checks one cell, and `validate` calls it for every cell.

**Gestures** (a drag, ADR-0026 §4):

```rust
editor.begin_gesture()?;
for offset in mouse_positions {
    // Each update is applied live and returns its own change set, for the views.
    let live = editor.update_gesture(&Command::ChangeEvent {
        event: note,
        change: EventChange::Move { bar, offset },
    })?;
}
editor.end_gesture()?;     // the whole drag is one step of undo
// or: editor.cancel_gesture()?;  (Esc) back to the state before the drag
```

While a gesture is open `transact`, `execute`, `undo` and `redo` are refused with
`CommandError::GestureOpen`. **Compaction:** the inverse of a `Replace` of an object already
replaced in the same gesture is dropped, so a 200-update drag keeps one old value (measured: under
1 KB of history). A refused update is reverted alone and the gesture stays open; the tempo map is
derived again after every update that moves it.

**Tests** (`src/command_tests.rs`): nineteen hand-written cases, one per rule above, and a property
test: random sequences of random commands on the rich document of `editor_tests`, with undos and
redos; after **every** command the full `validate` must pass and the indices agree with a rebuild,
a refused command must change nothing, and undoing everything must give back the original. In
one run (proptest picks new cases each time): 892 commands carried out and 332 refused, with 13
different kinds of refusal. Seven injected bugs (ties into a deleted note not cleared, no compaction, clef not carried,
no cascade, the local check skipping slurs or arriving ties, grace notes not deleted, the wrong tempo at
the start after a cut accelerando) were all caught.

#### Commands on marks, the form and tuplets

F1.11b part 2b completes the commands of ADR-0026 §9 (module `mark_command`, with the precisions
X1–X11 of ADR-0026 §11, approved by the owner on 2026-11-05). A mark is described by a
**`MarkSpec`**: what it is and where it sits, **without an ID**. The ID of a new mark comes from
the document's counter, and a changed mark keeps its own, so the same description serves both
adding and changing, and nobody builds an object with an ID of their own choosing.

```rust
// A dynamic: described without an ID; the ID comes from the counter.
let changes = editor.execute(&Command::AddMark(MarkSpec::Dynamic {
    instrument: piano,
    at: ScorePoint::start_of(bar_3),
    placement: DynamicPlacement::instrument(lower_staff),
    mark: DynamicMark::Level(DynamicLevel::F),
}))?;
let dynamic = changes.inserted()[0];
// Moved to bar 4: same ID, same kind, the whole new description (X5).
editor.execute(&Command::ChangeMark { mark: dynamic, to: forte_at_bar_4 })?;
// Removed; the form markings it leaves invalid would go in cascade (X2).
editor.execute(&Command::RemoveMark(dynamic))?;
// A first and a second ending, with the end repeat the first one lacks (X1).
editor.execute(&Command::AddVoltas(vec![first_ending, second_ending]))?;
```

The new commands:

- `AddMark(MarkSpec)`, `ChangeMark { mark, to }`, `RemoveMark(ObjectRef)`: every mark (slurs,
  dynamics, hairpins, tempo marks, clef and key changes, key overrides) and every form marking
  (repeat barlines, voltas, markers, jumps, bar repeats, pass rules). **Adding, moving and
  changing never delete anything** (X3): a result that breaks a rule is refused with the typed
  violation (a hairpin overlapping another one of the same scope, a tempo mark inside a gradual
  change, a jump whose marker is missing, a bar repeat over bars that hold music, X4). A change
  keeps the ID and the **kind** (X5: a dynamic cannot become a hairpin, `MarkKindMismatch`); a drag
  sends it inside a gesture, and the compaction keeps one old value. **Removing** deletes in
  **cascade** the form markings it left invalid (X2, like deleting bars): removing the segno takes
  the D.S. along, in the same step. Events, tuplets, bars and the initial values are not marks
  (`NotAMark`): they have commands of their own.
- `AddRepeat { start, end, times }` and `AddVoltas(Vec<NewVolta>)` (X1): a volta alone is never
  valid (a group has at least two, with the end repeat of the section), so voltas are added **a
  whole group at a time**, together with the end repeats the group lacks (with the group's number
  of plays), and a repeated section with its two barlines.
- `AddTuplet`, `ChangeTuplet`, `RemoveTuplet` (X7): a tuplet is added **empty** (an incomplete
  tuplet is a valid state) and filled with `EnterEvent`; changing its ratio or look replaces it
  **in place** (the new `Document::replace_tuplet_in_place` edit path, which names the cells of
  its events because their durations change, so the local check refuses a ratio that makes them
  overlap); removing it takes along the events it contains and the tuplets nested in it.
- `SetInitial(Initial)` (X8): the initial tempo (immediate), key, a staff's clef, the numbering
  style; set, never removed. A new key or clef **changes no pitch** (X6): pitches are stored as
  spelled at concert pitch, and respelling will be a command of its own.
- `SetBarGrouping`, `SetUncounted`, `SetNumberingRestart` (X9): the per-bar data that does not move
  a barline. Irregular and free bars and meter changes, which do, come with F1.11c.

**Between two voltas (X11).** The property test found that `InsertBars` (part 2a) put new bars
between a first and a second ending, outside both, leaving the group invalid: no range spans that
point. The owner chose that the new bars **join the earlier volta**, and the end repeat that closed
it moves to the end of the last new bar.

**The local check, second half** (`Document::check_objects`, X10). After every command except the
bar commands and `RemoveMark` (which keep the rules by construction or with the cascade),
`command::check` runs `check_cells` on the cells and `check_objects` on the marks the command
inserted or replaced: the ends of a slur, the hairpins of its instrument, the walk over the tempo
marks once if a tempo mark changed, the form checks once if a form marking changed. Without it a
tempo mark inside a gradual change would only fail when the transaction derives the tempo map at
its end, taking the good commands of the same transaction down with it.

**Tests** (`src/mark_command_tests.rs`): sixteen hand-written cases, one per decision X1–X11, and
the property test of `command_tests`, which now draws from 21 kinds of command (12 new ones: marks
added, moved and removed, slurs, tempo marks, repeats, volta groups, markers, jumps, bar repeats,
tuplets, clefs, keys, per-bar data). 12 000 random sequences passed after the fix of X11. Seven
injected bugs (no hairpin check, no cascade on removal, the tuplet cells not named, the end repeat
of a volta group not added, the end repeat not moved by X11, no form check, no tempo check) were
all caught; the last one only after a test of a refused tempo mark inside a larger transaction was
added.

#### Benchmarks of the editor and memory of the history

The normal and heavy scores (100 bars × 10 staves, 1 000 bars × 30 staves) are generated by
the plain preset of `orchestra-test-scores` (ADR-0031; until F1.16 `tests/common/score.rs`,
included with `#[path]`), used by `tests/memory.rs` (which measures the same 257
bytes per note as before), `tests/history_memory.rs` and `benches/editor.rs`; an optional empty
**editing instrument** at the end receives the notes the benchmarks enter. `benches/editor.rs`
counts instructions on both scores (heavy score; batches of 64 divided by 64): entering a note
end to end ≈ 8 700, adding a dynamic ≈ 5 200, undoing a 200-note paste ≈ 385 000, inserting a
bar ≈ 132 000, deleting one ≈ 978 000 (with clipping, carrying and cascade), one update of a
1 000-update gesture ≈ 14 500. The setup checks that every command of a batch succeeds, so that
no refusal is measured by mistake. Everything is far under the 1 ms of a note and the 16 ms of
ADR-0007.

`tests/history_memory.rs` measures the heap one step of the history really holds: an editor with a
limit of 0 keeps only the last step, and turning it back into its document frees exactly the
history. Its first run found that the steps kept the spare capacity of their vectors (a 200-note
paste held 53 kB for an estimate of 42 kB): `Step::undoing` now shrinks them, and the estimate is
exact but for the texts it does not count:

```text
step                                         estimate     measured
one small edit (overhead)                         208          336
one note entered                                  208          336
200 notes pasted                                41600        41728
1 000-update gesture                              208          336
100 bars of the heavy score deleted           4567688      4567896
```

The difference of 128 bytes is the deque of the history itself. The test fails if the estimate
falls below 90% of the measure, so the 128 MB limit stays honest.

#### Meter changes and irregular bars (KeepBars)

F1.11c part 1 adds the commands that change how long bars are (module `meter_command`,
ADR-0026 §7 with the precisions Y1–Y7 of §11, approved by the owner on 2026-11-05):
`ChangeMeter { bar, change, mode }` sets a meter change, or removes it with `None` (never at bar
0), and `SetIrregularBar { bar, irregular, mode }` makes one bar longer or shorter, a pickup or a
free bar, or regular again. Both take a **`MeterMode`**, which says what happens to the music
already written. This part implements **`KeepBars`**: every bar keeps its events, marks and form
markings at their offsets, only the lengths change, and the music after the change moves in time.
`Rewrite`, the default the interface will offer (the music stays where it sounds and the barlines
move), comes in part 2; `MeterMode` is `#[non_exhaustive]` for that.

```rust
// A 3/4 from bar 9: the bars keep their music, the bars after them move in time.
editor.execute(&Command::ChangeMeter {
    bar: bar_9,
    change: Some(MeterChange::new(Meter::new(&[3], 4)?)),
    mode: MeterMode::KeepBars,
})?;
// The first bar becomes a pickup of one quarter.
editor.execute(&Command::SetIrregularBar {
    bar: first_bar,
    irregular: Some(IrregularBar { length: quarter, kind: BarKind::AlignEnd }),
    mode: MeterMode::KeepBars,
})?;
```

What the command does beyond the meter map edit:

- **Y3**: the per-bar groupings of the section that no longer add up to the new meter are removed
  in the same step (they described how the old meter was counted); a free bar loses its grouping.
- **Y4**: a pickup longer than the new meter, or a section grouping that does not add up, is
  refused with the meter map's error (`PickupLongerThanMeter`, `GroupingLengthMismatch`).
- **Y5**: inside a bar repeat the change is refused (`InsideBarRepeat`), because a repeated bar
  would differ in length from its source; a meter change exactly at the first source bar changes
  every bar of the range alike and is accepted.
- **Y7**: a shortened bar may become overfull (valid, ADR-0022 §4), but if a note past the new
  barline is tied or slurred into the next bar, its tie or slur no longer goes forward in score
  order, which is by position (ADR-0024): the change is refused with `TieNotForward` or
  `SlurNotForward`. The property test found the case; the owner chose the refusal. The check
  (`check_overfull`) looks at the last event of each chunk of the changed bars and runs the local
  check only on the overfull cells.

Tempo marks past a shortened barline need nothing: the tempo map already clamps them to their
barline (F1.09c).

**Y8, a correction of `InsertBars`.** The property test also found that a pass rule ending
exactly at the start of bar *i* (its end is exclusive) grew over bars inserted before *i*, and
could reach out of its repeated section. The owner chose that an end lying exactly at the
insertion point does not span it: hairpins, pass rules and gradual tempo changes ending there keep
ending before the new bars, anchored to the start of the first one.

**Tests** (`src/meter_command_tests.rs`): eight hand-written cases (the music moving, a removed
change, the stale groupings, the contradictions, the bar repeat, irregular and free bars, the tie
of Y7, the ends of Y8) and two new kinds of command in the property test (23 in all; 12 000 sequences passed).
Six injected bugs (no Y7 check, stale groupings kept, no bar-repeat check, the first source bar
refused, a free bar keeping its grouping, no Y8) were all caught. **Benchmarks** (`benches/editor.rs`,
heavy score): a 3/4 at the middle bar ≈ 5.7 million instructions (its section of 60 bars becomes
overfull in every voice and is checked), a bar of two quarters ≈ 122 000: a few milliseconds at
most, under the 16 ms of ADR-0007.

#### Tuplet notes across a barline

Since F1.11c part 2a (ADR-0026 §11 Z3–Z5) a note of a tuplet that crosses a barline is no longer
refused (V4 is lifted): it is split into tied notes that **stay in the same tuplet**, as ADR-0024
(C4) prescribes and Dorico does ("spans barline"). The part left in each bar is brought back to the
tuplet's own written values, dividing it by the product of the ratios of its tuplet chain (nested
tuplets included), and written with the longest values first, as outside a tuplet (V3). A part no
value with at most two dots can write is refused (`NotWritable`); the error `TupletAcrossBarline`
is gone.

```rust
// A triplet eighth (1/12 in the bar) entered 1/24 before the barline:
editor.execute(&Command::EnterEvent(NewEvent {
    at: Placement::new(voice, bar_1, Duration::from_rational(Rational::new(23, 24)?))
        .in_tuplet(triplet),
    body: NewBody::Rest(RestValue::Value(NoteValue::plain(BaseValue::Eighth))),
}))?;
// Now two triplet sixteenths: 1/24 before the barline, 1/24 after it, both in the triplet.
```

One function does it (`command::split_values`, with `tuplet_ratio`), shared by `EnterEvent` now and
by the meter change that rewrites the music in part 2b (Z5). **Tests** (`src/command_tests.rs`): three
hand-written cases (a triplet note across a barline, a part of two values spaced by the ratio, a
triplet nested in a quintuplet), the old refusal case turned into a `NotWritable` case, and the
property test now entering notes inside tuplets. Two injected bugs (the part not divided by the
ratio, the values of a part not spaced by it) were caught, the second only by the case written for
it: a gap between two values is a valid state, so `validate` cannot see it.

**Tie chains, in one module** (`src/chain.rs`). Three commands write a duration as a chain of tied
events: entering a note across a barline, rewriting the bars of a meter change, and a DAW move or
resize beyond the threshold. They share three small functions instead of three copies of the same
loops: `push_parts` writes one stretch of a bar with the longest values first, scaled by the tuplet
ratio; `chain_ids` hands out the IDs of every part, keeping the ones the caller already has (none
for a new note, the event's own for the first part of a rewritten event, the old chain's for a
DAW move) and taking new ones in a fixed order, so the same command always makes the same IDs;
`tie_to_next` ties the `k`-th notehead of a part to the `k`-th of the next, or gives the last part
the tie the chain ended with. The objects that commands move or clip (hairpins, pass rules,
voltas, repeats, markers, jumps, bar repeats, slurs, marks, gradual tempo marks) have small
`with_…` methods (`with_points`, `with_bars`, `with_bar`, `with_end`, `moved_to`,
`with_gradual_end`) that change one or two fields and keep the rest.

#### Rewrite: the music stays where it sounds

F1.11c part 2b adds the meter change that rewrites the music (module `rewrite`, ADR-0026 §7 with
the precisions R1–R11 of §11, approved by the owner on 2026-11-05): `MeterMode::Rewrite`, the mode
the interface will offer by default, as Dorico, MuseScore and Sibelius do. The music keeps its
place in time and the barlines move, from the bar of the change up to the next meter change, the
next free bar or the end of the score (the **region**, R1).

```rust
// 8 bars of 4/4; a 3/4 at bar 3 rewrites bars 3–7 (20 quarters) into new bars.
editor.execute(&Command::ChangeMeter {
    bar: bar_3,
    change: Some(MeterChange::new(Meter::new(&[3], 4)?)),
    mode: MeterMode::Rewrite,
})?;
// A whole note of old bar 3 is now a dotted half tied to a quarter of bar 4; the Fine at the end
// of old bar 4 split a bar of 3/4 into 2/4 + 1/4 (the second uncounted), so the form plays as it did.
```

How it works, in order (`rewrite::rewrite`):

1. **The region and the new grid** (R1–R4): bars of the meter from the start of the region, an
   irregular last bar with what is left so that nothing after the region moves (at the end of the
   score the last bar stays full), a pickup or free bar at the change kept as the first bar. The
   same algorithm serves `SetIrregularBar` in `Rewrite` mode (adding a pickup to music already
   written shifts every barline) and removing a change.
2. **The splits of the form** (R9): an old barline that carries a repeat, a volta, a marker or a
   jump and is no barline of the grid splits the new bar holding it into two irregular bars, the
   second uncounted, as ADR-0025 §1 writes a mid-bar repeat.
3. **New bars** at the end of the region if the grid has more bars.
4. **The events** (R5, R6, R8), all read before anything moves (the new bars reuse the region's
   bar IDs, so reading an old bar after moves into it began would read moved events again: the
   first version did, and every test failed): each moves with one `Replace`; one that now crosses
   a barline becomes a tie chain inside its tuplet (`split_values`, Z5), its first part keeping
   its IDs and markings; its ties go on from the last part, and so do the slurs that ended on it;
   `After` graces stay at the end of their bar; whole-bar rests become written rests, except in a bar that
   only rests fill (F2.22b2, ADR-0066 AH8).
5. **The marks and the form markings** (R7, R9): removed, then inserted again at their new places
   (two phases, so that a mark never lands where another has not left yet).
6. **The meter map** of the region in one bulk edit (`MeterEdit::Span`, Z1), then the bars the grid
   no longer needs removed.
7. **The meter after a free bar** (R12, owner's choice of 2026-11-06): when the region ends at a
   free bar, the old meter is set again, with an explicit meter change, at the first bar after the
   free bars (unless that bar already has a meter change, or the free bars reach the end). A free
   bar suspends the meter without ending it, so without this step the new meter would reach the
   bars after the free bar while their music stayed as it was, as under `KeepBars`. The command
   property test found it: those bars became overfull and a tie across one of their barlines
   pointed backwards (`TieNotForward`), the only visible symptom, since overfull bars are a valid
   state. `meter_after_free_bars` reads the bar and its meter **before** the rewrite (by bar ID,
   because the rewrite adds or removes bars), and the last step compares it with the meter in force
   afterwards.

A bar repeat that meets the region refuses the rewrite (R10). Then the local check verifies every
cell and mark touched.

**Cost** (R11, `benches/editor.rs`):

```text
operation (heavy score)                       instructions
rewrite of 60 bars × 41 voices (≈ 14 000 events)   ≈ 118 000 000
the same before the fixes found by the profile     ≈ 200 000 000
rewrite of 10 bars of the normal score             ≈   5 300 000
```

The profile showed two waste sources, now gone: the cells of the change set (every moved event
recorded its two cells, and the list was sorted with thousands of duplicates: `ChangeSet::cell` now
drops a cell equal to one of the last two, and the editor deduplicates the cells before the local
check), and a scan of every new bar per event (now two binary searches). What remains is about 8 000
instructions per event moved. The owner accepted it for now: a rewrite of a long section of the
heavy score may take more than 16 ms; it will be measured in real time with the interface (F2.23).
The history holds 2.9 MB for the 60 bars (`tests/history_memory.rs`, estimate exact).

**Tests** (`src/meter_command_tests.rs`): nine hand-written cases (the reference case with the Fine
split and the D.S. at the end, the stop at the next meter change with an irregular last bar, whole-
bar rests cut and aligned, a slur end moved, a tie and an `After` grace kept, a pickup added and
kept, the bar repeat refusal), and `Rewrite` in the property test, half of whose cases now start
without the bar repeat of the rich document so that rewrites are carried out (12 000 sequences
passed). Seven injected bugs were caught, five of them only after a case was written for them (the
property test's documents had no tied split note, no `After` grace, no numbering restart, no aligned
whole-bar rest, no section ending before the next meter change). For R12, two more cases: the
sequence the property test found (with a check that every event after the region sounds where it
did, which fails without the fix), and a free bar followed by a bar that already sets its own meter
(nothing added); the property test's seed is kept in `proptest-regressions/command_tests.txt`.

#### The DAW move and the tolerance threshold

F1.14b (ADR-0028, with the precisions T1–T7 approved by the owner on 2026-11-06) turns ADR-0004's
rule into code. A note dragged in the DAW view either stays a **performance offset** (the score
does not change) or **moves in the score**, depending on the **tolerance threshold** of its track.

```rust
// The DAW view computes the onset the user wants, from the note's current written start.
editor.execute(&Command::MovePlayed(MovePlayed {
    note,                         // the played note's first notehead (PlayedNote::note)
    pass: None,                   // Some(p): only pass p, always an offset of that pass
    onset: target.checked_duration_since(written_start)?,
    grid: sixteenth,              // the DAW's active grid, from the start of each bar
    mode: MoveMode::ByThreshold,  // or MoveMode::PerformanceOnly: never touch the score
}))?;
// Played start = written start + inline onset (+ the pass entry): always exactly the target.
```

- **The threshold** (module `tolerance`): `Tolerance::Musical(Duration)`, by default a 1/32 note,
  or `Tolerance::Millis(u32)`, converted at the note's written start through the one tempo map
  (exact in constant segments, in `f64` inside a gradual change, T6). `ToleranceSettings` is part
  of the document: one project value and per-track overrides sorted by track ID, changed by the
  undoable `Command::SetTolerance` (the project value cannot be removed; `ChangeSet::tolerance_changed`).
- **The rule** (module `daw_command`): within the threshold (inclusive) the onset becomes the
  notehead's onset offset. Beyond it the note goes to the grid point nearest to `written + onset`,
  counted from the start of the bar it falls in, with the barline as a grid point too; a tie goes to
  the point farther from the written place, so rounding never undoes a move. The rest becomes the
  new offset, so the played start is always exactly the target. A grid that brings the note back
  stores only the offset.
- **Never the score**: `MoveMode::PerformanceOnly` (the user's conscious choice: offsets of any
  size), a move of one pass, a notehead of a chord with other noteheads.
- **Refused** beyond the threshold, with a typed error and nothing changed: a grace note, a
  notehead a tie leads into (T1), a tuplet note (T2), a piece crossing a barline or past the last
  bar, an occupied destination (the local check's `Overlap`). The interface will offer the
  performance-only mode instead.
- **Tie chains** move as a whole, every event by the same amount with its grace notes.
- **Pass-specific offsets** (module `pass_offsets`): one table per instrument, sorted by (note,
  pass), never holding a zero entry, written by `Edit::SetPassOffsets`. A per-pass move stores the
  difference from the inline offset. When a command takes noteheads out of the document, the editor
  clears their entries in the same command (T5), between the command and its local check, so no
  command can forget it; the undo puts them back. A gesture keeps one old value per entry. Setting
  an entry records the note's cell, so playback recomputes it through the cells it already follows
  (T7). `validate` gained rule 12: entries name a notehead of their instrument, overrides an existing
  track.

**Cost** (`benches/editor.rs`, `daw_drag`):

```text
operation (heavy score)                               instructions
drag from the DAW: 1 000 MovePlayed in one gesture    ≈ 23 300 000  (≈ 23 000 per update)
drag of the same note with ChangeEvent::Move          ≈ 13 700 000
```

The extra 10 000 instructions per update are the threshold, the quantisation and the second
replacement (the residual offset). Every command now also asks whether any instrument has pass
offsets before clearing them: +2.4% on the plain gesture, under the 5% gate.

**Tests** (`src/daw_command_tests.rs`): twelve hand-written cases (within and beyond the threshold
and its edge, the residual, the grid bringing the note back, chords and the performance-only mode,
every refusal, a tie chain moved as a whole, milliseconds, the tolerance command, a pass move and
the removal of its entry with the note, a drag across the threshold in one gesture, the shared
inline offsets) and a property test (256 sequences of random moves and deletions on the rich
document: after each, `validate`, the indices, the played start exactly where asked, the score
unchanged when it must be; undoing everything gives the original). Seven injected bugs were caught
(one only by the unit test of `tolerance`), one mutation was equivalent.

#### Durations from the DAW and "move anyway"

F1.14c (ADR-0028 §11, precisions U1–U9 approved by the owner on 2026-11-06) applies the same rule
to the end of a note, and lets a move cross a barline when the user asks for it.

```rust
// The DAW view drags the end of a note: the length offset it wants from what the rules give,
// and the factor the rules scale the written length by (a staccato: 1/2).
editor.execute(&Command::ResizePlayed(ResizePlayed {
    note,
    pass: None,
    length: target_length.checked_sub(rules_length)?,
    scale: Rational::new(1, 2)?,
    grid: sixteenth,
    mode: MoveMode::ByThreshold,
}))?;
// "Move anyway": a move that would cross a barline is rewritten as tied notes.
editor.execute(&Command::MovePlayed(MovePlayed { mode: MoveMode::SplitAtBarlines, ..order }))?;
```

- **The rule** (`ResizePlayed`): within the threshold the wanted length offset goes to the
  chain's noteheads (the first takes what the others do not already give, N8). Beyond it the
  written end goes to the nearest grid point (at least one grid step after the start) and the rest,
  `length − Δ × scale`, stays as the offset: since the rules scale the written length (`scale`, U1),
  the played end still lands exactly where the user dropped it.
- **Rewriting the chain** (`rewrite_chain`, U3, U4, U9): from a start and a total length, cut at
  every barline and written with the longest values first. The existing pieces' IDs are reused in
  order, new IDs only for extra pieces, surplus pieces deleted (their pass entries with them). The
  first piece keeps its markings and offsets, the others are plain. Slurs ending on the old last
  piece end on the new one, `After` grace notes follow the new end. A length past a barline is
  allowed; an occupied space is refused by the local check. The function reads as the five steps
  of its documentation, each a function of its own (`ChainShape::read`, `ChainGraces::read`,
  `retarget_slurs`, `write_pieces`, `move_kept_graces`).
- **"Move anyway"** (`MoveMode::SplitAtBarlines`, U5): a move beyond the threshold whose piece
  would cross a barline rewrites the chain at the new start instead of being refused.
- **Never written** (U6): grace notes, chords with several noteheads, `PerformanceOnly`, one pass
  (an entry of that pass). Tuplet notes are refused beyond the threshold (T2 confirmed). A
  notehead a tie leads into may be resized (U7): only the chain from it forward is rewritten.

**Cost** (`benches/editor.rs`, `daw_resize`):

```text
operation (heavy score)                                   instructions
end of a note dragged: 1 000 ResizePlayed in one gesture  ≈ 73 800 000  (≈ 74 000 per update)
```

**Tests** (`src/daw_command_tests.rs`): seven more cases (the written value on the grid, the
staccato's scale with an exact residual, a chain lengthened and shortened with its pieces reused,
the slur and the `After` grace following, the refusals, "move anyway", a pass resize, "let ring",
the shortest length, the shared length offsets) and resizes and moves split at barlines in the
property test, whose invariant is the played length (`written × scale + offsets`); resizes and
splits also among the random commands of the playback's update test. Nine injected bugs were
caught, three only after cases written for them.

#### Saved documents: the description and the loader

The project file (crate `orchestra-io`) has its own schema, so that a refactoring of the model
never changes the file by accident (ADR-0029 S4). `core-model` meets it halfway with
`src/parts.rs`: **`DocumentParts`**, a plain public description of everything a document saves
(ADR-0029 S7), in the model's own value types with their IDs, and the two ways between it and a
`Document`. `core-model` has no serialisation dependency at all.

```rust
let parts: DocumentParts = doc.to_parts();       // a copy of the saved data
let back = Document::from_parts(&parts)?;         // checked as the builder checks
assert!(back.same_content(&doc));                 // same music, same IDs, same counter
```

**What the description holds.** The ID counter's next value (`next_id`, `None` once exhausted),
the meter map, the bar list, the initial tempo mark with its ID and the tempo marks, the initial
key and the key changes, the form lists and the numbering style, the tolerance settings, and one
`TrackParts` per track: the instrument's ID, name and transposition, its staves (`StaffParts`:
initial clef, clef changes), its voices (`VoiceParts`: home staff, tuplets sorted by ID, the
**non-empty** cells as `CellParts { bar, events }`), key overrides, slurs, dynamics, hairpins,
bar repeats, pass rules and pass-specific offsets. Every list is in the order the document keeps
it. Derived data (tempo map, indices) and the revision are not in it; the undo history never is.

**Building the leaf values.** A file reader must create notes, chords, marks… with their saved
IDs, which until now only the crate could do. Owner's choice L1 (2026-11-06): every ID type has
`from_raw(u64) -> Option<Self>` (`None` for 0), and the value types have public constructors that
take their ID (`Note::new(id, pitch).with_tie(..).with_offsets(..)`, `Chord::new(value, tuplet,
grace, notes)` with `with_articulations`, `with_ornament`, `with_fermata`, `with_arpeggio`,
`Rest::new(..).with_fermata(..)`, `Tuplet::with_parent`, `Event::new`, `PlacedEvent::new`,
`Mark::new`, `Slur::new`, `Dynamic::new`, `Hairpin::new`, `RepeatStart::new`, `RepeatEnd::new`,
`Volta::new`, `Marker::new`, `Jump::new`, `BarRepeat::new`, `PassRule::new`). They only
**describe** objects: a document is still created only by the builder, by `from_parts` or by the
commands, which all check. `Chord::new` keeps the given order of the noteheads on purpose: a chord
out of order is refused by the loader, not silently sorted.

**How `from_parts` checks: a replay through the builder.** Rather than a second set of rules for
loading, which could drift from the builder's, the description is replayed through the
`DocumentBuilder` methods in the saved order: `add_bar` per bar, an instrument track without
voices then `add_voice` per voice (saved voices need not be one per staff), `add_tuplet`,
`add_chord` / `add_grace_chord` / `add_rest` and the `set_*` of the markings per event, then ties,
offsets, slurs, dynamics, hairpins, pass offsets, tolerance, the form markings, and finally
`build()` with the full `validate`. The builder takes its IDs from the counter; for loading the
counter is put in **script mode** (`IdCounter::restored`, `set_script`): before each call the
loader hands it exactly the saved IDs that call takes, in the builder's documented order (a chord:
its event, then its noteheads). A method that wants more IDs finds the script spent, one that
takes fewer leaves some behind; both are a bug of the loader and give `DocumentError::Inconsistent`.
Outside loading the script is `None` and costs one branch per ID.

`DocumentError::Inconsistent` is the model's "this is a bug" error, used instead of a panic in
about sixty checks. To make a bug report useful it carries **where** it was detected,
`Inconsistent { at }` with `at: &'static std::panic::Location`, which its `Display` prints as
`file:line`. It is always built with `DocumentError::inconsistent()`, a `#[track_caller]`
constructor, so the location is the line of the check itself: write
`.ok_or(DocumentError::inconsistent())`, not `.ok_or_else(DocumentError::inconsistent)`, because
through a function pointer the location would be the standard library's. Building it eagerly
costs one pointer to static data.

```rust
// The loader's single entry to the builder: claim the saved IDs, script them, run the method,
// check that it took them all.
self.call(&ids, |b| match chord.grace() {
    Some(grace) => b.add_grace_chord(at, grace, chord.value(), &pitches),
    None => b.add_chord(at, chord.value(), &pitches),
})?;
```

What the builder cannot see, the loader checks itself (L4): every saved ID is **unique across all
kinds** (`DocumentError::DuplicateId`) and **below the saved next value** of the counter
(`IdNotIssued`), so no later object can receive it again; and the rebuilt document's description
must equal the given one, so a list out of order (events in a chunk, noteheads in a chord, marks
by point) is refused (`NotCanonical`) instead of being silently reordered, which would make a
re-save differ from the file. `ZeroId` is for the file reader, which meets raw numbers.

**A limit on bars (seventh codebase review, ADR-0022 precision).** `MAX_BARS = 100 000`: the bar
list refuses an insertion past it with `DocumentError::TooManyBars`, from a command, a meter
rewrite or a file, and `InsertBars` and the meter rewrite check it before reserving memory for the
new bars. Until then a command asking for four billion bars ended the program for lack of memory
instead of being refused; the test `inserting_past_the_bar_limit_is_refused_at_once` checks it.

**Two new rules** (L6). `MAX_TRACKS = 1024` (ADR-0029 S9): the builder refuses one more track
(`TooManyTracks`), so no document can exist that a file could not hold. **Rule 13** of `validate`
(ADR-0029 S10): no meter-map entry (meter change, irregular bar, beat grouping, uncounted bar,
numbering restart) at a bar index the document does not have, the initial meter at index 0
excepted (`Violation::MeterChangePastLastBar`). The command property tests, which run the full
`validate` after every command, show that no command creates such an entry.

**Tests.** `editor_tests::assert_consistent`, called after every step of every property test of
the edits and commands, now also checks the round trip: a valid document comes back with the same
content, the same indices, an identical description and revision 0; an invalid one (the raw edits
of the snapshot test can make one) is refused. `src/parts_tests.rs` adds a document with what
random commands never make (every ornament, fermatas on a chord and on a whole-bar rest, an
arpeggio, articulations, a let-ring tie, offsets, a nested tuplet, an extra voice, a key override,
a per-track tolerance, numbering exceptions and style) and one case per refusal: duplicate IDs of
one kind and across kinds, an unissued ID, an exhausted counter (accepted), an unknown bar, events
and noteheads out of order, an overlap, a meter change past the last bar (and one on the last bar,
accepted), the 1 025th track. Fourteen injected bugs in the loader and in rule 13 were caught,
three (a lost ornament, a lost rest fermata, no final comparison) only after the cases written for
them.

**Cost** (`benches/parts.rs`):

```text
operation                         normal score     heavy score
to_parts (a copy of the document)    1 230 000      35 670 000 instructions
from_parts (replay, validate,       29 320 000     882 330 000 instructions
            comparison)
snapshot (Document::clone, F2.14a)     512 694       2 239 626 instructions
```

The normal score (100 bars) is rebuilt in a few milliseconds, far below the 1 s of ADR-0007 for
opening it, which also includes parsing the file (F1.15b part 2).

#### Ottava lines

`src/ottava.rs` (step F2.19c2a, ADR-0024 §14, the owner's choices O1–O8 of 2026-12-06) adds the
lines "8va", "8vb", "15ma"… to the model. The first thing to know is what they do **not** do: they
never change the sound. Orchestra stores every pitch as it **sounds** (ADR-0004), so a C6 under an
"8va" is still a C6; the line only says that it is **written** an octave lower, to spare ledger
lines. Adding, moving or removing a line therefore leaves playback and the MIDI export untouched,
and no note keeps a copy of the line it is under: engraving (F2.19c2b) will ask which line is in
force at a note and draw its head an octave away. Sibelius does the opposite (the stored pitch is
the written one and the line transposes the sound); ADR-0024 C1 had already ruled that out,
because the DAW view, which shows the sound, would have to apply every line backwards.

A line is a small value:

```rust
pub struct Ottava {
    id: OttavaId,       // from the document's one counter
    start: ScorePoint,  // (bar, offset), included
    end: ScorePoint,    // (bar, offset), excluded, as for hairpins
    staff: StaffId,     // the staff it belongs to; it also names the instrument
    kind: OttavaKind,   // OttavaAlta, OttavaBassa, Quindicesima…, Ventiduesima…
}
```

`OttavaKind::octaves()` gives +1 for "8va", −1 for "8vb", ±2 and ±3 for the others: how far the
notes **sound** from where they are written, the one number engraving will read. A line belongs to
**one staff** and applies to every voice drawn there (an "8vb" under a piano's left hand leaves the
right hand alone, as in MusicXML and Dorico). The lines of all the staves of an instrument live in
one list, `Instrument::ottavas()`, sorted by (start point, ID), next to the hairpins: a handful per
score, so one list costs less than one per staff. The builder has `add_ottava(staff, start, end,
kind)`, and a saved document carries them in `TrackParts::ottavas`.

**The rules.** A line must end after it starts (the edit refuses it with
`DocumentError::OttavaNotForward`), and two lines of one staff never overlap: rule **6b** of
`validate` (`Violation::OttavaOverlap`), checked in one pass over the sorted list remembering the
last end per staff, exactly as rule 6 does for hairpins per scope. Lines that touch (one ends
where the next starts) are fine, and so are lines of different staves at the same time.

**The commands.** No new verb: a line is one more kind of mark, `MarkSpec::Ottava { staff, start,
end, kind }`, added with `Command::AddMark`, changed with `ChangeMark` (it keeps its ID and stays a
line) and removed with `RemoveMark`, all with undo. A command that would overlap another line of the
staff is refused by the local check; nothing is shortened behind the user's back (that is a choice
for the interface). The bar commands treat a line like a hairpin: deleting bars clips it (or
removes it when nothing is left), inserting bars inside it lengthens it, and bars inserted exactly
at its exclusive end leave it before them (ADR-0026 Y8), so that it never grows into a line of its
staff that starts there; rewriting bars after a meter change moves its ends with the music.

**What the change set says.** Engraving must draw again the notes under a line that came, went or
moved, but a removed line is no longer in the document to say where it was. So every edit that
inserts, removes or replaces a line records an `OttavaReach { staff, first, last }`, read from the
line itself (the bar of its start and the bar of its end), before and after a move;
`ChangeSet::ottavas_changed()` lists them, sorted. The end's bar is included even when the end
lies at its very start: one cell more to look at, in exchange for never asking the document.
Playback reads nothing there, and reports nothing either: `dynamics_changed()` stays empty.

**Tests.** `src/ottava_tests.rs` (5 cases: overlaps refused on one staff for every kind, touching
and other staves accepted, a stretch into an overlap refused; a line going backwards, into another
kind of mark or on an unknown staff refused; the passages of an addition, a move, a removal and its
undo; bars deleted clipping and then removing a line; bars inserted inside a line and at its end).
Two injected bugs (no overlap check, no anchoring at the end) were both caught. The rich document of
the command tests now holds an "8vb", and the property test of the commands draws a 24th kind of
command, adding, moving or removing random lines (3 000 cases run once by hand, no failure). In
`orchestra-playback`, `tests/ottava_cases.rs` holds playback to "no sound": on 24 random scores
with every extra, every addition, move and removal of lines of all six kinds, and every undo and
redo, leaves the performance computed from scratch identical; and the incremental update from an
ottava command's change set rebuilds nothing and changes nothing.

**Cost.** `add_ottava` in `benches/editor.rs` adds 64 lines one per transaction: about 7 800
instructions per command on the heavy score (the sorted insertion, rule 6b over the instrument's
lines, the change set).

#### Instrument groups

`src/group.rs` (step F2.20a2b1, ADR-0058, the owner's choices G1–G4 and G6 of 2026-12-08) adds the
**brackets** and **sub-brackets** of a score to the model. In an orchestral score the woodwinds,
the brass and the strings each stand inside a thick bracket at the left of every system, and the
barlines run through the whole family; inside a bracket a thin sub-bracket joins a smaller set
(Violin I and II, the four horns). That is a fact of the score, not of a view, so it lives in the
document, is saved in the file and changes only through commands, with undo. This step puts it in
the model; drawing it is F2.20a2b2.

A group is a small value, and the document keeps one list of them, `Document::groups()`, sorted by
ID:

```rust
pub struct Group {
    id: GroupId,      // from the document's one counter
    kind: GroupKind,  // Bracket { barlines_joined } or SubBracket
    first: TrackId,   // the highest track it covers
    last: TrackId,    // the lowest; `first` itself for a group of one track
}
```

A group names **the first and the last track**, so it always covers tracks that stand next to each
other: a bracket cannot be drawn over a hole. Two alternatives were rejected: a "group" field on
every track (the same fact written once per track, which a bug or a hand-edited file could make
contradictory) and a tree of groups of any depth (scores use two levels). A group joins whole
tracks, never single staves: a piano inside a bracket comes with both its staves.

**The barlines** (G2) are a choice of the bracket: `barlines_joined: true`, the default
(`GroupKind::BRACKET`), runs them through the whole group as in an orchestra; `false` stops them at
each instrument, as in a choir, whose lyrics need the space between the staves. A sub-bracket has no
choice of its own and follows its bracket, so the two never contradict each other. Nothing is
grouped automatically by family (G3): the model does not know an instrument's family yet; that will
come with the library of instruments, as a command that adds these same groups.

**The rules** are rule **14** of `validate` (`Document::check_groups`): the first track does not
come after the last (`Violation::GroupTracksReversed`); two brackets never share a track, nor do
two sub-brackets (`Violation::GroupOverlap`); every sub-bracket lies inside a bracket
(`Violation::SubBracketOutside`). The check turns each group into a span of track positions, sorts
the brackets and the sub-brackets by their first position, so that "no shared track" is a check of
neighbours, and finds the bracket around a sub-bracket with a binary search (the last bracket
starting at or before it must also end at or after it): O(t + g log g) for t tracks and g groups,
and nothing allocated for a document without groups.

**The commands** are three: `Command::AddGroup(GroupSpec)` (a new ID; the tracks are checked before
the ID is taken, so an unknown track spends none), `Command::ChangeGroup { group, to }` (same ID,
new kind and tracks) and `Command::RemoveGroup(group)`, which for a bracket first removes the
sub-brackets inside it, all in one step that undo reverses whole. A result that breaks rule 14 is
**refused**, never repaired: shrinking a bracket so that a sub-bracket sticks out is refused, not
followed by a shrunk sub-bracket, as for the marks. The primitive edit (`Object::Group`) checks only
that both tracks exist (a track a group names cannot be removed, so undo can always put the
group back); the
rest is the local check after the command, which looks at every group whenever one changed,
removals included. The builder has `add_group(kind, first, last)`, and checks the rules when it
builds, so a sub-bracket may be added before its bracket.

**What the change set says.** `ChangeSet::groups_changed()` is true when a group was inserted,
removed or replaced: engraving will place every row again. A group changes no sound, no cell and no
form, so playback reads nothing there. `ChangeSet` now has four independent flags (form, groups,
tolerance, the tempo map); clippy's `struct_excessive_bools` is silenced with `#[expect]` and that
reason, since any combination is possible.

**When tracks come and go.** ADR-0058 GR7 says what happens to the groups, and since F2.22e1 the
commands on instruments do it (see `instrument` below): a removed first or last track shrinks its
group, an empty group disappears, a track inserted inside a group joins it. No command reorders
tracks yet; a move that would split a group will have to say what happens to it.

**Tests.** `src/group_tests.rs` (7 cases, on a small orchestra of seven tracks with a piano in the
middle): an orchestral layout built step by step, with change sets that name the group and report
nothing else; brackets sharing a track refused in four ways, touching ones accepted; sub-brackets
outside, sticking out or across two brackets refused, overlapping sub-brackets refused; tracks in
the wrong order and an unknown track refused, the latter spending no ID; changes that keep the ID
and refuse a sub-bracket left outside; the removal cascade and its undo; the builder and the loader
checking the same rules. The property test of the commands draws a 25th kind of command (`op` 24):
random brackets and sub-brackets added, changed and removed among all the other commands, with
`validate`, the indices and the save–load round trip checked after every step. No benchmark: a
group command is a rare user action, not a hot path.

#### Forced breaks

`src/breaks.rs` (step F2.20a3b, ADR-0059, the owner's choices B1–B10 of 2026-12-09) adds the first
**engraving choice** of the document (ADR-0056 EG11): a forced **system break** ("a new line of
music starts at this bar") or **page break** ("a new page starts here", which implies the system
break). Like the groups, it is a fact of the score that the user decides, so it lives in the
document, is saved and undone; unlike the written intent, it changes neither what is written nor
what is played. The document keeps one list, `Document::breaks()`, sorted by ID, and
`Document::break_at(bar)` finds the break of a bar:

```rust
pub struct SystemBreak {
    id: BreakId,     // from the document's one counter
    bar: BarId,      // the bar that opens the new system (or page)
    kind: BreakKind, // System or Page
}

editor.execute(&Command::SetBreak { bar, kind: Some(BreakKind::Page) })?; // set or change
editor.execute(&Command::SetBreak { bar, kind: None })?;                  // remove
```

A break stands **before the bar that opens the new system**, named by its ID (B2): inserting or
deleting bars before it leaves it with the music it was put before. **Rule 15** of `validate`
(`Document::check_breaks`): never on the first bar (`Violation::BreakOnFirstBar`), at most one per
bar (`Violation::TwoBreaksOnBar`). **One command**, `SetBreak` (B4), puts, changes (same ID) or
removes the break of a bar; asking for what is already there records no step, and a break on the
first bar is refused before an ID is taken.

**A break goes with its bar** (B5). `DeleteBars` removes the breaks on the deleted run, and the
break on the bar that becomes the first one when the run starts the score; a meter rewrite that
needs fewer bars removes the breaks of the bars it drops. Both go through
`breaks::remove_breaks_on`. The primitive edit `RemoveBars` refuses bars that still carry a break,
so no transaction can leave a break dangling.

**What the change set says.** `ChangeSet::breaks_changed()` lists the bars whose break was set,
changed or removed, read from the break while the edit applies it (a removed break no longer says
where it was). The line breaking re-breaks from there (see "Systems and pages"); the cells and
columns ignore it; playback reads nothing there.

**Tests.** `src/breaks_tests.rs` (6 cases): set, changed and removed with their change sets;
refused on the first bar and on an unknown bar; kept on its bar when bars are inserted; deleted with
its bars and when its bar becomes the first one; dropped by a meter rewrite; the builder and the
loader checking the same rules. The property test of the commands draws a 26th kind of command
(`op` 25). `crates/playback/tests/break_cases.rs` holds playback to "no sound" (B9): on 16 random
scores, a break before every bar, half of them turned into page breaks, then all removed, with
every undo and redo, leave the performance identical, computed from scratch and updated from the
change set.

#### The spacing

`src/spacing.rs` (step F2.20b1, ADR-0060, the owner's choices S1–S9 and option 1 of 2026-12-10)
adds the second **engraving choice** of the document: how tight or loose the music is. The engraver
gives each note an ideal space that grows with its duration, `s₀ · (1 + a · log₂(d / d₀))`, and
keeps a minimum gap between neighbouring notes; the values tuned by eye in F2.18c1 become the
document's defaults, which the user can change at three levels:

```rust
pub struct Spacing {
    density: SpacingFactor, // a factor on every ideal space (the same as changing s₀), 50–200
    contrast: u16,          // Gourlay's a in hundredths, 30–100 (70 = 0.7)
    padding: u16,           // the minimum gap, hundredths of a staff space, 20–100 (45 = 0.45)
}

editor.execute(&Command::SetSpacing(Spacing::new(120, 70, 45)?))?;  // the whole score
editor.execute(&Command::SetBarSpacing {                            // one bar, or a passage
    bars: vec![bar_10, bar_11, bar_12],
    factor: Some(SpacingFactor::new(80)?),                          // None takes them away
})?;
```

**Why three values, not four.** A factor on every ideal space is exactly a new s₀, so the density
replaces s₀ as a setting instead of standing next to it (S1). **Why whole numbers.** Every value is
a `u16` of hundredths: two documents with the same choices are exactly equal (undo and the file's
canonical check compare documents), the file never holds a decimal. A value outside its range
cannot be built: `Spacing::new` and `SpacingFactor::new` refuse it with
`Violation::SpacingOutOfRange`, so neither a command nor a file can bring one in.

**A bar's factor is a property of the bar** (option 1). The document keeps
`bar_spacing: IdMap<BarId, SpacingFactor>`: at most one factor per bar by construction, found in
O(1) (`Document::bar_spacing(bar)`), no ID spent on it. A passage of 300 bars sets 300 factors, so
an object with an ID per bar, as for the forced breaks, would have cost an ID each and a linear
search per bar. `Document::bar_spacings()` lists them in score order (it walks the bars, so the
order never depends on the hash map). The change set names a factor by its bar,
`ObjectRef::BarSpacing(bar)`, and the global spacing as `ObjectRef::Spacing` (an
`Edit::SetInitial` with `Initial::Spacing`, like the other values the document has once).
`check_new` treats a bar's factor as new when the bar has none, since it has no ID to check.

**The commands.** `SetSpacing` records nothing when the spacing is already the document's.
`SetBarSpacing` makes one edit per bar at most (insert, replace or remove), skips bars that already
have what is asked and bars named twice, and checks every bar before any edit: one unknown bar
refuses the whole passage. All its edits are one undo step.

**Bars that come and go.** Bars inserted **inside** a passage (the bars before and after them have
the same factor) take it too (`spacing::extend_passage`, called by `InsertBars`); at the end of a
passage, between two different factors or at either end of the score they take none, so appending
bars never stretches a passage. Deleting bars removes their factors first
(`spacing::remove_bar_spacings_on`, from `DeleteBars` and from a meter rewrite that drops bars),
and the primitive `RemoveBars` refuses a bar that still carries one. **Rule 16** of `validate`:
every bar with a factor is a bar of the document.

Since F2.20b2 the engraver reads the spacing (see "The document's spacing in the engraving"
below): the density and the factors multiply the springs' length per unit of force, never their
minimum lengths. Playback never reads it.

**Tests.** `src/spacing_tests.rs` (8 cases): the ranges at both ends; the global spacing set once;
a passage set, changed in part (a bar named twice) and removed; an unknown bar refusing the
passage; bars inserted inside a passage joining it and elsewhere not; a factor deleted with its
bar and dropped by a meter rewrite; the builder and the loader keeping score order and refusing a
description out of order or naming an unknown bar. Every command goes through `execute_checked`
(valid, consistent, saved and loaded back, undo and redo exact). The property test of the commands
draws a 27th kind of command (`op` 26): factors on runs of one to four bars, some out of range,
and new global spacings.

### orchestra-playback

Derives what is played from what is written: unrolled repeats and jumps, merged ties, dynamics
turned into velocity and curves, the inline and pass-specific offsets added. Its output is a cache,
never a second editable copy. The tolerance threshold that decides whether a DAW move is
microtiming or a new written position is a command of the model (`core-model`, F1.14b), since it
changes the document.

#### Unrolling the form

Since F1.12 (ADR-0025 §5 for the rules, §12 P1–P8 for the choices, approved by the owner on
2026-11-05) the module `unroll` turns the form into the **path**: the bars in the order they are
played. A score of 8 bars with bars 1–2 repeated, a segno at bar 3, a Fine at the end of bar 4 and
a D.S. al Fine at the end of bar 7 plays 0, 1, 2, 1, 2, 3, 4, 5, 6, 7, 3, 4.

```rust
let unrolled = Unrolled::new(&document)?;
for (k, played) in unrolled.played().iter().enumerate() {
    // The written bar, its pass index, its section's play, where it starts.
    let (bar, pass, play, start) = (played.bar, played.pass, played.section_play, played.start);
    // The time of its first beat in the performance, exact wherever the tempo map is.
    let seconds = unrolled.time_at(&document, k, Duration::ZERO)?;
    // Whether the flute plays there (a "tacet 1st time" says no on play 1).
    let plays = unrolled.plays(&document, flute, k, Duration::ZERO)?;
}
// After an edit: rebuilt only if the form, the bars or the maps changed.
unrolled.update(editor.document(), &changes)?;
```

Each `PlayedBar` knows its written bar, its **pass index** (how many times that written bar was
played before, from 0: the key of the pass-specific offsets that F1.14 will add, P6), the play of
its repeated section (1, 2, … for the "tacet 1st time" rules), the written start of its bar (since
F1.13c), its start on the unrolled timeline in exact whole notes, and a **shift** in seconds. Inside a gradual tempo change the time of a
barline is irrational (ADR-0021), so instead of an absolute time each played bar stores how far
its time in the performance is from the tempo map's time of its written start; the shift changes
only where the path jumps, so it stays exact unless a jump leaves or lands inside a gradual change.
Around the path: `plays_of(bar)` lists where a written bar is played (P5), `content(played,
staff)` gives the written bar a staff with bar repeats takes its notes from, with their own pass
(P3), and `plays(voice, played, offset)` applies the pass rules (P4).

**The walk** (`Unrolled::new`) reads the form once into indices (sections and volta groups from
`Document::form_sections`, the same reading validation uses, jumps with their markers' bars), then walks the bars: skip the voltas this play does not enter, play the bar, then at its end
the active jump's Fine or To Coda, a jump that fires now (after the section's last play, or on
`OnPass(n)`), an end repeat with plays left. A section entered from outside starts at play 1; after
a jump that skips the repeats every section plays once, as play 1. Every jump is taken once, so the
path is finite (P8). `update` rebuilds the whole path when the change set reports a change of the
form, the bars or the maps (P7).

**Tests:** `tests/unroll_cases.rs`, sixteen cases (the hard cases of ADR-0025 §10: a repeat ×3, an
end without start, first and second endings, "1.–3." and "4.", "1. :‖ 2. :‖ 3.", D.C. al Fine,
D.S. al Coda with a repeat inside, D.C. with the repeats played again, two segni, a jump inside a
repeat on the last pass and on pass 1, one- and two-bar repeat signs, a tacet, exact shifts beside
a gradual change, the update); `tests/unroll_props.rs`, a property test on 4 096 random forms built
with the real builder (about 70% are refused by `validate`, leaving about a thousand with repeats,
voltas, jumps or bar repeats), checking that pass indices are counts, the bars follow each other
without gaps, the times never go back, the reverse lists agree, and a score without form is played
bar by bar; 40 000 cases passed. Eight injected bugs were caught, one only after a case with a
two-bar sign written twice was added. **Benchmark** (`benches/unroll.rs`, the 400-bar score of the
form benchmarks): ≈ 2.5 million instructions for 900 played bars, ≈ 3.9 million with a D.S. in
every section (1 450 played bars); the setup checks both lengths.

#### The played notes

Since F1.13b (ADR-0027 §1–§8, with the precisions N1–N10 of §13 approved by the owner on
2026-11-05) the module `perform` turns the written notes along the path into the notes that sound:
a `Performance` with, for every instrument, its `PlayedNote`s sorted by start then pitch. A played
note has an exact start and end on the unrolled timeline (musical time only: the seconds come from
the path, so a tempo edit recomputes nothing here), its exact sounding pitch (`Pitch::sounding`,
60 = C4, quarter tones kept), an attack profile on the 16-bit scale, and its way back to the score.

```rust
let path = Unrolled::new(&document)?;
let performance = Performance::new(&document, &path)?;
for note in performance.notes(piano) {
    // Exact start and end on the unrolled timeline, exact sounding pitch (60 = C4), 16-bit velocity,
    // and the way back to the score: the first notehead of its tie chain, the played bar, the pass.
    let seconds = path.time_at(&document, note.played as usize, note.start - bar_start)?;
}
```

The steps, voice by voice:

1. **The items**: the voice's events bar by bar along the path; on a staff with bar repeats, from
   the source bar with its pass; those the pass rules silence left out. An item borrows its event
   from the document rather than copying it, so playing a chord once per pass allocates nothing.
2. **Tie chains** (N1, N2): a notehead is followed along its tie only if its target sounds right
   after it on the path, so a tie at the end of a first ending stops at the barline when the
   music goes back, and goes on the time it leads into the next bar. A chain is one note.
3. **Articulations** (N3, N4): staccato 1/2, staccatissimo and spiccato 1/4, portato and marcato
   3/4 on the **last** notehead of the chain; the accents on the **first** (see Loudness below); tenuto
   with staccato plays as a portato.
4. **Grace notes** (N5, N6): acciaccaturas **before the beat**, 1/32 each, taken from the previous
   note of the voice (in the silence after a rest; before time 0 before the first note), so the
   main note starts when it is written; appoggiaturas on the beat, half the main note (2/3 of a
   dotted one); `After` graces at the end of the note they follow, before the next note's
   acciaccaturas. The previous note is the voice's note with the latest end at or before the beat
   **among those that start before it** (`previous_end`): the notes are not bounded yet at this
   point (step 6), so a note with a large negative length offset can end before it starts, and
   without that test it was taken as the previous note of an acciaccatura bars earlier (a case
   the update's property test found on macOS CI on 2026-11-23, now a fixed test,
   `a_note_starting_later_is_never_the_previous_note`).
5. **Arpeggios** (N7): 1/64 between notes, upwards or downwards, all ending together.
6. **Offsets and bounds** (N8): onset and velocity of the first notehead, the length offsets of
   all; then at least 1/1024 long.
7. **Loudness** (F1.13c): the attack profile, below.

**Tests:** `tests/perform_cases.rs`, fourteen cases (plain notes, a tie chain, a tie followed only
on the pass that plays its target next, staccato on the last note of a chain, portato and accent,
acciaccaturas after a note, after a rest and at the very start, a dotted appoggiatura, an `After`
grace, an `After` grace followed by an acciaccatura, a downward arpeggio, offsets and bounds, a
tacet, a bar repeat); `tests/perform_props.rs`, a property test on random scores with a repeat and
random notes, rests, ties, articulations, grace notes, arpeggios and offsets (sorted notes, bounds,
pitches as written, and without the extras one note per written note per play, where it is
written). Ten injected bugs were caught, nine of them by the cases, each on its own rule.

#### The notes a grace takes its time from (`perform/voice_notes.rs`, F2.23b)

An acciaccatura shortens the note before it, an appoggiatura delays the note after it. Each grace used to look for that note
among all those of the instrument; now the voice has an index, made only if it has graces:

```rust
pub(super) struct VoiceNotes {
    by_end: BTreeSet<(Position, Reverse<usize>)>,
    by_item: Vec<(usize, usize)>,
}
```

`by_end` answers "which note ends last, at or before this point?" and `by_item` "which notes start from this item?". A
cursor moving forward with the graces would be simpler but wrong: a note moved by hand (a performance offset) can come before
or after its neighbours, so the notes are not in the order they are written. The place in the list is reversed
(`Reverse`) for the noteheads of a chord, which end together but may start apart: walking backwards, the first of the list is
met first, as the old search did.

**Nothing played changes.** The old searches are kept in the tests, and in a test build every question is asked to both: a
different answer fails. A property test asks them on random scores with two voices, chords, ties, a repeat, the three kinds
of grace and offsets up to six beats either way. Five errors put in on purpose were all caught.

#### Loudness: dynamics, hairpins, accents

Since F1.13c (ADR-0027 §4 and §14, precisions H1–H13 and the amendment H14–H17 approved by the
owner on 2026-11-05) the internal module `loudness` decides how loud every note is. The rules are
written on the familiar 0–127 scale (*pppp* 10, *ppp* 23, *pp* 36, *p* 49, *mp* 62, *mf* 75,
*f* 88, *ff* 101, *fff* 114, *ffff* 127: one level every 13; more *p*s or *f*s play as the
extremes) and computed there with exact fractions; only at the end is the value up-scaled to the
16-bit scale (an integer by bit replication, a fraction between its two neighbours, rounded to the
nearest).

- **Along the path** (H1, H2): the dynamic in force is the last one *played* before the note,
  read at the note's written point, as a player remembers it: after a repeat back to a bar with no
  dynamic, the *f* of the end of the repeat stays. Before any dynamic, *mf*.
- **The timeline of a voice**: built once by walking the path, it lists from which path point
  (played bar, offset) the level is a constant or a hairpin's ramp, and where the dynamic accents
  are. A note asks it in O(log n). Only the instrument's dynamics and the voice's own are read; at
  one point the voice's win (G5, H9).
- **Hairpins** (H5–H8): linear in the written position, from the level heard at their start to
  their target: the first dynamic at or after the end within the bar holding the end, if it goes
  the right way, else one level up or down (*al niente*: to nothing). A dynamic inside splits the
  ramp; after the hairpin the target stays; a hairpin played twice starts each time from the level
  in force then.
- **Dynamic accents** act only on the notes starting exactly at their point (H3, H16, as tuned
  by ear in §15, rounds 1–2): *rf*/*rfz* one level up, back to the level in 0.4 s;
  *sf*/*sfz*/*fz* two levels, 0.6 s; *sffz* three, 0.8 s; *fp* is *f* held 0.6 s then *p* in
  0.1 s; *sfp*/*sfpp* *fff* held 0.2 s then *p*/*pp* in 0.2 s; *pf* *p* held 0.6 s then *f* in
  0.1 s; *n* is velocity 1. Grace notes take the level of their main
  note without its accent (H10).
- **Articulation accents** are fixed steps (H15, amending the percentages of §3): stress and soft
  accent +7 back in 0.2 s, accent +22 in 0.25 s, marcato +30 in 0.3 s (§15); unstress −7 on the whole
  note. With a dynamic accent the attacks add up and the longer time wins (H17); the velocity
  offset moves both the attack and the settling level.

The **attack profile** (H14) is the owner's request: an accent is louder at the attack only, and
the sound then goes back to the dynamic at a fixed speed, whatever the note's length (barely
audible on a short note, essential on a long one). The times are in seconds, so a tempo edit still
recomputes nothing. Every time and level here is provisional, to be tuned by ear at F1.18 and F3.

```rust
// The attack profile of a played note (ADR-0027 §14, H14): the sound starts at `velocity`, stays
// there for `hold`, then goes linearly to `settle_to` in `settle_in` and keeps it.
let note = performance.notes(violin)[0];
let accented = note.velocity != note.settle_to; // false: no profile, hold and settle_in are zero
let fades_in: Seconds = note.settle_in;        // seconds: a fixed speed, whatever the tempo
```

**Tests:** `tests/loudness_cases.rs`, sixteen cases (the table and the extremes, the level along
the path after a repeat, *sf* and the like, *fp*/*pf*/*sfpp*, *niente*, a crescendo to its written
target, targets that do not fit, the window of the target, a dynamic inside a hairpin, *al
niente*, a hairpin played twice, voice against instrument, grace notes, articulation steps,
rounding); `tests/perform_props.rs` now adds random dynamics, dynamic accents and hairpins, checks
that every profile is well formed and, on the plain scores, compares every velocity with an oracle
that walks the path backwards from the note. Nine injected bugs were caught (two only after a case
written for them; one only by the oracle).

#### The incremental update

Since F1.13c part 2 (ADR-0027 §9 and §14, H11–H13) `Performance::update(doc, path, changes)` brings
the played notes up to date after a transaction, given the path already updated with
`Unrolled::update`. The result is **identical** to `Performance::new` on the new document; only the
cost differs.

```rust
// After every transaction: first the path, then the played notes, with the same change set.
let changes = editor.execute(&command)?;
path.update(editor.document(), &changes)?;
performance.update(editor.document(), &path, &changes)?; // == Performance::new(...), only cheaper
```

- **What recomputes what**: a change of the form or of the bars recomputes everything; a change of
  the tempo nothing (musical time, profiles in seconds); a change of the dynamics of an instrument
  (the new list `ChangeSet::dynamics_changed`, which also names a removed dynamic's instrument)
  rebuilds its timelines and reads again only the velocities of the notes in the stretch where a
  timeline really differs (`Timeline::changed` compares the old and the new one from both ends);
  a changed cell recomputes a **window** of played bars around every play of the bar.
- **The window** (module `perform::update`): the same code as the full computation
  (`perform_range` on a range of played bars) runs on a computed range `[c, e]` and the notes of the
  kept range `[a, b]` replace the old ones. It is as wide as the links between notes require: the
  bar before (its last note gives time to the acciaccaturas of the changed bar), every tie chain
  touching it whole, the bar after the end of every chain (its graces are bounded by the chain), the
  notes before as context. Every note keeps how far along the path it **reaches**; one pass over the
  old notes gathers, per played bar, how far they reach and where they start, so the window is
  settled bar by bar; it only ever grows, so its loop ends.
- **Splicing**: the notes of the instrument stay sorted in a total order (start, pitch, voice,
  notehead, played bar); only the stretch between the earliest and the latest start touched is
  rebuilt and put back with `Vec::splice`, without allocating a new list of the instrument.
- The path gained `PlayedBar::written_start`, the written position of the start of its bar, which
  the walk computed anyway and the loudness reads for every note.

**Measures** (heavy score, instructions): the whole performance ≈ 1.67 billion (≈ 0.45–0.65 s here,
once at opening); the update after a note ≈ 1.24 million (natively ≈ 0.6 ms on average here, worst
≈ 0.96 ms); after a dynamic ≈ 2.11 million. Three fixes found with the profile: an integer
up-scaling instead of rational arithmetic (−66% on the dynamics), the per-bar summary (−27% on a
note), the splice in place (−55% on a note, and half the real time).

**Tests:** `tests/update_cases.rs`, six cases with the real editor (a tie removed at the start of a
chain, whose graces after it change bound; a tie added that lengthens a chain; acciaccaturas
entered after a chain from two bars before; the graces of the first kept bar; dynamics and *sfz*;
a tempo change that recomputes nothing), each compared with a full computation also after undo and
redo; `tests/update_props.rs`, random scores and random sequences of eleven kinds of commands with
undos and redos, the updated performance compared with a full one after every step. The random
scores are now shared in `tests/common/mod.rs`. Thirteen mutations: ten real bugs caught (three only
after cases written for them), three equivalent; one of them made the loop never end, which showed
that settling a window could pull back a bound grown on the new notes: the bounds now only move
outwards.

#### Pass-specific offsets in the played notes

Since F1.14b (ADR-0028 §5, T3, T4) a played note adds the entries of its instrument's pass-offset
table to the inline offsets, before the bounds of ADR-0027 §8:

```rust
// Inline offsets + the entry of the pass being played (onset and velocity of the first notehead,
// the lengths of every notehead of the chain in its own pass).
let offsets = with_pass(first_note.offsets(), passes.get(first_note.id(), first.pass))?;
```

- The pass is the one the path gives the notes (`StaffContent::pass`): on a staff with bar repeats
  it counts the copies too, so the original and each % copy have their own entries (T4).
- Along a tie chain the onset and the velocity come from the first notehead's entry, the lengths
  from every notehead's entry in its own pass (T3, like N8); grace notes add their own entry.
- Without an entry the inline offsets are used as they are: adding zero rationals for every note
  cost +7% on the whole heavy performance; with the shortcut the cost is +1.0% (full) and +1.9%
  (one note's update).
- The incremental update needs nothing new: a changed entry marks its note's cell (T7).

**Tests:** three cases in `tests/perform_cases.rs` (an entry of the second pass of a repeat, a
bar repeat told from its source, a tie chain) and DAW moves of every pass and of one pass among the
random commands of `tests/update_props.rs`. Four injected bugs were caught.

#### The selection (`selection`, F2.21c2a)

**What it is** (ADR-0063 SL3). What the user has picked in a window: nothing, some **objects**, or
a **range** of bars across staves. It is a plain value, `Selection`, that lives **next to** the
document and never inside it: it is not saved, selecting is not an edit, and the undo history never
sees it (ADR-0003 §2, ADR-0026 §3). It sits in `orchestra-core-model` only because every view and
every command already depends on this crate: the notation view selects today, the DAW view will
select the same notes in F3, and the commands of F2.22 will act on it. Each window keeps exactly
one.

**Its shape.** Objects and ranges never mix, so the type is an enum:

```rust
pub enum Selection {
    #[default]
    None,
    Objects(Vec<Selected>),
    Range(BarRange),
}
```

`Selected` tells notes and events apart from everything else (`Note(NoteId)`, `Event(EventId)`,
`Object(NonZeroU64)`): an event is drawn through its noteheads too, which carry their notes' IDs,
and the document can tell at once whether a note or an event still exists. Any other object (a
slur, a dynamic, a clef change…) is held by its raw ID: the engraving hands the view raw IDs only,
and since one counter gives every ID of the document (ADR-0022 §1), the raw value is enough to
name it. `Document::selectable(raw)` turns the raw ID of a clicked item into a `Selected` with two
hash lookups, building the typed IDs with `from_counter` (inside the crate; `from_raw` stays for
loading files). A `BarRange` is an `anchor` and a `focus`, each a `BarCell` (a staff and a bar):
the rectangle between them, whichever comes first.

**The operations** follow the clicks of ADR-0063 SL2: `select_only` (a plain click on an object),
`toggle` (Primary+click: adds or removes; removing the last one leaves `None`; a range is
replaced), `select_bar` (a plain click on a bar), `extend_to` (Shift+click: moves the focus and
keeps the anchor; without a range it selects the cell), `clear`. Toggling is a linear scan of a
small vector, which also keeps the order in which the objects were picked.

**After an edit** the window calls `prune(&document, &change)`: a note or an event the document no
longer has goes, another object goes if the change set lists it among the removed (its raw IDs are
gathered and sorted once, then each selected object is a binary search), a range goes if its
anchor or focus names a bar or a staff that is gone. An object that was only **replaced** keeps its
ID and stays selected, so a user can change a selected note and go on with it.

**Tests** (in the module): toggling, the two kinds replacing each other, extending, the pruning of
a slur removed through a real transaction of the editor, of IDs the document never had and of a
range on a missing bar, and `selectable` telling a note, an event and a slur apart.

#### Moving the selection from the keyboard (`navigate`, F2.21c2b1)

**What it is** (ADR-0064 KS3–KS5). The rules that move a `Selection` when the user presses an arrow
in the score: `Selection::navigate(&document, step, in_sight)`, with `step` a `Move` and
`in_sight` the first bar the view shows. They live next to the selection, in
`orchestra-core-model`, because they read only the document: the DAW view (F3) can use them too,
and the tests need no window.

```rust
pub enum Move {
    Event(Direction),        // ← →
    ExtendEvent(Direction),  // Shift+← →
    Bar(Direction),          // Primary+← →
    ExtendBar(Direction),    // Primary+Shift+← →
    Vertical(Direction),     // Alt+↑ ↓
    ExtendStaff(Direction),  // Shift+↑ ↓
    First,                   // Primary+Home
    Last,                    // Primary+End
}
```

`Direction` is `Previous` or `Next`; for a vertical move `Previous` means **up** (staves are listed
top to bottom). `navigate` answers whether the selection changed: a move past either end of the
voice, or from something that cannot move, leaves it alone, and the window then does nothing.

**The cursor.** Every move starts from one place: the last object of an object selection (the one
picked last, so a run of Shift+→ goes on from its end), its chord when it is a note, a range's cell
for a range. A slur or a dynamic has no cursor: → from it starts again as from nothing, Alt+↓ does
nothing. From nothing, ← and → select the first event of the bar in sight on the first staff.

**The order.** Staves in score order (tracks, then each instrument's staves, the engraver's
order); on a staff, the instrument's first voice whose home staff it is; events by bar, then in the
order of the bar's chunk (grace chords before their main event); empty bars skipped. Primary+← goes
first to the start of the current bar, then to the previous bar, like Ctrl+← in a text. Alt+↑ and
Alt+↓ walk the chord's notes (from the whole chord: its highest going up, its lowest going down),
then jump to the staff above or below with an event in the same bar, the one sounding at the
cursor's offset, entering a chord by its nearest note.

**Extending.** Shift+→ adds the event beside the cursor and makes it the new cursor; if that event
is already selected (the user turned back) the cursor leaves the selection instead, as a text
selection shrinks. Shift+↑/↓ and Primary+Shift+←/→ make a range of ADR-0063, starting at the
cursor's cell. ← or → on a range collapses it to its first or last event on the anchor's staff.

**Cost.** O(staves) to list the staves (the only allocation), plus the bars skipped and the events
of one bar: once per key press, far from a frame's budget.

**Tests** (in the module, on the editor tests' document with a piano and a flute): the arrows across
bars and grace notes and at the ends, bars and empty bars, Primary+Home and End, the chord's notes
then the staff below, the extensions by events, staves and bars, a range collapsing, an object
without a cursor.

**The notes of a selection** (`Selection::notes`, `Selection::has_notes`, F2.22a2b). The commands
that act on notes (↑ and ↓, ADR-0066 SI4) need the notes a selection names: a selected note; every
note of a selected chord; and in a range, every note of every chord (grace chords included) drawn
on its staves, in every voice, in its bars. Rests and the other objects name none. `notes`
collects them; `has_notes` stops at the first one, so the view can ask cheaply whether ↑ moves
notes or scrolls. Both walk the selection once through a private `visit_notes` that calls a
closure and stops when it returns `ControlFlow::Break`:

```rust
for object in self.objects() {
    match *object {
        Selected::Note(id) => if doc.note(id).is_some() { f(id)?; },
        Selected::Event(id) => chord_notes(id, f)?,
        _ => {}
    }
}
```

A note named twice (a note and its own chord) appears twice: `Command::ShiftPitch` moves each tie
chain once anyway. Cost: O(selected objects × notes of a chord), or for a range O(staves) plus the
events of its bars.

#### Step input in the model (`step_input`, F2.22a1)

**What it is** (ADR-0066). Everything step input needs that can be decided without a window: where
the next note goes (the **caret**), which pitch a letter means, which rests fill a bar, and the two
commands the keys will send. The keys themselves, the caret drawn on the page and Undo/Redo in the
menu come with F2.22a2; this part is the model, tested on its own.

```rust
// Where the next event goes (view state, never saved).
pub struct Caret { pub voice: VoiceId, pub bar: BarId, pub offset: Duration }

let caret = Caret::start(&doc, &selection, in_sight)?;          // from the selection
let pitch = caret.letter(&doc, Step::E)?;                         // the key E, at concert pitch
editor.execute(&Command::Overwrite(NewEvent { at: caret.placement(), body }))?;
let caret = caret.after(editor.document(), value)?;              // past what was entered
editor.execute(&Command::ShiftPitch { notes, shift: PitchShift::SemitoneUp })?; // ↑
```

**The caret** (SI1). A plain value, like the selection: it lives in the view, never in the
document or the history. `Caret::start` puts it at the selection's cursor (a selected note's chord,
a range's first bar on its anchor's staff, or the first bar in sight on the first staff with nothing
selected). It only stands on **stops**: the start of an event of its voice, the start of a gap, the
start of an empty bar, and the end of the score. `step` moves to the previous or next stop (every
bar has one, so one bar is always enough), `after` moves past an entry (into the next bar on a
barline), `is_valid` tells the view that an undo took its bar away.

**Overwriting** (`Command::Overwrite`, SI2). The command ADR-0026 V2 left for this step: "delete
the range, then enter". It refuses a caret inside an event (`InsideEvent`) and a span that would cut a
tuplet (`OverwritesTuplet`; since F2.22c2c1 a caret inside a tuplet writes into it, see "Tuplets in
step input"); adds bars at the end of the score when the note needs them,
each with a whole-bar rest in the first voice of every staff; deletes the events of the voice that
start under the new one (an event that starts under it and lasts longer goes whole, the music after
it does not move); enters the note (a tie chain across barlines, as `EnterEvent`); and fills the
rest of its last bar with rests. A grace chord, or an event inside a tuplet, is entered into free
space as `EnterEvent` does. One command, one step of undo.

**The rests** (SI3). Written out as events, so they can be selected, read aloud and deleted like
any other: a whole bar is one whole-bar rest; a free bar takes the longest values first; otherwise
the gap is cut by the beats of `MeterMap` (ADR-0019). A part of a beat takes plain values that
start on a multiple of themselves (a sixteenth, then an eighth, after a sixteenth note); one whole
beat is one rest (a dotted quarter in 6/8); several whole beats are joined only when the joined rest
starts on a multiple of its own length, counted from the bar's start: a half rest on beat 3 of 4/4,
never on beat 2 (Gould). The private function `rest_values` does the arithmetic, `fill_rests` writes
the events.

**A letter's pitch** (SI5). `Caret::letter` answers the pitch a key A–G enters, at concert pitch:
the alteration of the key signature the part shows (F is F♯ in G major), the octave nearest the
previous note of the voice (within a fourth), or the clef's middle line for a first note, and the
instrument's transposition (a B♭ clarinet's written D is a concert C). `note_above` (Shift+letter)
and `interval_above` (Alt+2…9) add to a chord above its highest note. The clef's middle line comes
from `Clef::bottom_line_index`, which used to be copied twice in the engraver
(`notation-layout`'s `cell` and `primitive`): there is now one function, in the model.

**A semitone, an octave** (`Command::ShiftPitch`, SI6). ↑ and ↓ will send it. On the written
pitch: the note of the key that sounds the target if there is one (A up in F major is B♭),
otherwise up raises the key's note below (C up is C♯) and down lowers the key's note above (D down
is D♭); an octave keeps the spelling. A tie chain moves whole, once even when several of its notes
are listed.

**Cost.** Each command touches the cells under the note and the gap after it. The benchmark
`overwrite_note` (in `benches/editor.rs`, 64 quarter notes written over music at the start of bars)
measures about 1.5 million instructions for the batch on the heavy score: about 24 000 for one key
press, some 0.02 ms, against the budget of 1 ms.

**Tests** (`step_input_tests.rs`): the rests in 4/4, 3/4, 6/8, 12/8, 5/8 (2+3), a pickup and a free
bar; overwriting shorter and longer events, across a barline, at the end of the score (bars added,
undone in one step), the refusals and the tuplet case; the caret's start, stops and moves; letters
near the previous note and the clef, in a key, on a B♭ clarinet; notes and intervals added to a
chord; semitones in C and F major, octaves, a tie chain moved once; and a property test that mixes
random overwrites and shifts with the random commands of `command_tests` on the rich document
(valid after each command, unchanged after a refusal, do–undo–redo exact, the original back after
undoing everything). To share them, `random_command`, `OPS` and `expected_refusal` of
`command_tests.rs` are now `pub(crate)`: both property tests draw from the same random commands.

**For the interface** (F2.22a2a). `Caret::event` names the non-grace event that starts at a caret,
so the window can select what the caret stands on; at the end of a bar it looks at the next bar's
start, where an entry at the end of the score puts its event. Its test is in
`the_caret_walks_its_stops`.

#### Editing commands of step input (`step_input`, F2.22c1)

**What it is** (ADR-0066 precisions L2 and L4). Two commands that change what was written without
writing it again, so the edited events keep their IDs (the selection, the screen reader and the
DAW view keep following them):

- `Command::ChangeDuration { event, value }` gives an event a new written value where it stands
  (a digit or the dot with the event selected). `step_input::change_duration` handles three cases.
  A grace chord or an event of a free bar only takes the value (`EventChange::Value`); a tuplet
  member changes inside its tuplet, in its time (F2.22c2c1, see "Tuplets in step input"). **Shorter**: the value
  changes, then `fill_rests` writes rests over the space it freed, grouped by the beats (SI3).
  **Longer**: as `Overwrite`, bars are added at the end of the score (`add_bars_until`), the
  other events of the voice that start inside the new span are deleted (`overwritten`), then the
  event is written again; inside its bar that is just the new value, across barlines it is a tie
  chain whose first part keeps the event's IDs, noteheads and markings. Finally `fill_after`
  writes the rests up to the voice's next event.

```rust
// Longer across the barline: one bar of parts after another, the first keeping the IDs.
loop {
    let to = if at == last.bar { last.offset } else { length_here };
    push_parts(&mut parts, id_here, from, to.checked_sub(from)?, Rational::ONE)?;
    // … next bar, from its start
}
write_parts(tx, voice, &event, &parts)?;
```

- `Command::TieForward { notes }` is the `+` key. `tie_target` finds, for a notehead, the
  notehead of exactly the same pitch in the non-grace chord of its voice that starts where its
  chord ends (in the next bar when it ends on the barline). Every listed notehead that can gain a
  tie gets one (`EventChange::Tie`); when none can, those already tied there are untied, so `+`
  toggles; when nothing changes at all the command is refused with the new
  `DocumentError::NothingToTie`.

**Two pieces shared, not copied.** `rewrite::write_parts`, the meter change's writing of a split
event (the first part keeps the event's IDs, each notehead tied to the next part), now takes its
parts with real `BarId`s instead of a grid index, so the new command calls it directly.
`fill_after` is step 7 of `overwrite` (step 6 before F2.22c2a), taken out so both commands fill the end of the last bar the
same way.

**Tests** (`step_input_tests.rs`): shorter and longer in one bar with the ID kept, a whole-bar
rest given a value, across the barline with bars added and one undo, a tuplet member's new value that does not fit (`DoesNotFitTuplet` since F2.22c2c1),
`+` tying across the barline, untying, and refusing without a neighbour of that pitch. The
property test now mixes both commands with the random commands of `command_tests`.

#### Voices in step input (`step_input`, `edit`, F2.22c2a)

**What it is** (ADR-0066 precisions M1–M4, ADR-0026 §16). Until now a document's voices were made
only by the builder, and nothing could add one later. Note input needs a second voice on a staff
the moment the user writes into it, so the voice became an object of the edit layer, and
`step_input` gained the functions that name, create and enter voices.

**A voice as an object.** `Object::Voice { id, home_staff }` and `ObjectRef::Voice(id)`. Inserting
one (`Document::place_voice`) **appends** an empty voice, one empty chunk per bar, to the
instrument that owns `home_staff`, and records it in the voice index. Appending matters: the voice
index stores each voice's position in its instrument, and the engraver orders the voices of a
staff by that position (stems up for the first), so a voice put anywhere else would move the
others. Removing one (`take_voice`) is refused with the new `DocumentError::VoiceNotRemovable`
unless the voice is the **last** of its instrument and **empty**: no event, no tuplet, no dynamic,
hairpin or pass rule that names it. Only an undo removes a voice, and it always meets it in that
state, because the edits that filled it are undone first.

```rust
let last = v.checked_add(1) == Some(instrument.voices.len());
let empty = voice.content.tuplets.is_empty()
    && voice.content.chunks.iter().all(|c| c.events().is_empty());
if !(last && empty && unnamed) {
    return Err(DocumentError::VoiceNotRemovable(id));
}
```

**Naming a voice.** `staff_voice(doc, staff, rank)` is "voice `rank + 1`" of a staff: the
`rank`-th voice of its instrument whose home staff it is. `voice_rank` is the inverse. Voice 1 is
the one drawn with stems up, as in MuseScore and Dorico.

**Creating it with the first note.** `staff_voice_for_entry(tx, staff, rank)` runs inside the
entry's transaction: it adds empty voices to the staff until voice `rank` exists and returns its
ID. There is no `Command` for it, because a command could not hand the new ID back to the window.
One undo then takes away the note, its rests and the voice together.

**The caret in another voice.** `Caret::in_voice(doc, voice)` keeps the caret's bar and offset in
the new voice; when that place falls inside one of its events, the caret goes back to the event's
start, so the next entry overwrites the event instead of being refused.

**Rests before the note** (precision M4). `overwrite` has a new step 5, `fill_before`: the gap of
the voice that ends at the caret, inside its bar, is written with rests by the beats (SI3). Voice 2
entered on beat 3 of a 4/4 bar starts with a half rest. In voice 1 the caret's stops make this
rare: an entry in a bar left empty by *Insert bars*, away from its start. Three existing tests
that entered in the middle of an empty bar now expect those rests.

**Who follows it.** The change set lists the voice in `inserted()` or `removed()`. It draws
nothing, so the page placement leaves it out of the objects that place every system again. An
undo that removes a voice also reports cells whose voice no longer exists. The engraver
(`mark_cells`) can no longer name their instrument, so it engraves those bars, and the bars on
each side, again on every staff. Playback rebuilds its performance, as it already did for an
unknown voice.

**Tests** (`step_input_tests.rs`): the first note of voice 2 creates it (rests before and after,
one undo, redo), voice 3 creates voices 2 and 3 (voice 2 left empty, without rests), the caret keeps its place in another voice, a
voice with events or not last is refused (and a duplicate insert), an entry inside a gap writes
the rests before it. The property test now also draws entries into voices 2–4 of random staves
(`voice_entry`), with undo and redo: in a run, 97 of 99 succeeded, so it is not vacuous.

#### Tuplets in step input (`tuplet_input`, F2.22c2c1)

`src/tuplet_input.rs` (step F2.22c2c1, ADR-0066 M11–M12 and the owner's precisions P1–P10 of
2026-12-24, ADR-0026 §18) teaches step input about tuplets: making one at the caret, writing inside
one, writing over one, and unmaking a tuplet of rests.

```rust
// A triplet of eighths on beat 1: three triplet rests, then the bar's rests by the beats.
editor.execute(&Command::OverwriteTuplet {
    at: Placement::new(voice, bar, Duration::ZERO),
    tuplet: Tuplet::new(3, 2, NoteValue::plain(BaseValue::Eighth))?,
})?;
// A C at the same caret now goes INTO the triplet, as its first eighth.
editor.execute(&Command::Overwrite(NewEvent { at, body: c5_eighth }))?;
// A tuplet of rests alone becomes plain rests again (the second Delete).
editor.execute(&Command::ClearTuplet(triplet))?;
```

**A tuplet's span is derived.** The document stores a tuplet as a ratio, a unit and a parent; its
members name it. `span_of` finds where it stands: from its earliest member, for `normal × unit`
scaled by the tuplets around it. No start is stored, so nothing can go stale (ADR-0003). A
`Span` also carries the members' factor (2/3 for a triplet) and the unit.

**Which tuplet the caret writes into** (P3). The caret is still only a voice, a bar and an offset.
`containing` looks at the tuplets with a member in the caret's bar and picks the **deepest** whose
span holds the caret: at a tuplet's first member that is the tuplet itself, so typing at the start
of a triplet writes into it, as in MuseScore. `Overwrite` asks this right after its "not inside an
event" check, and hands a caret inside a tuplet to `overwrite_in_tuplet`.

**Covered or cut** (P6). `overwritten_in` replaces the old `overwritten`: for an entry written in a
*container* tuplet (`None` outside tuplets) the container's own members go, a tuplet nested in it
goes **whole** when the entry covers all of it, and one covered in part refuses with
`OverwritesTuplet`, which now means "that would cut a tuplet". `delete_doomed` deletes the events,
then removes each covered tuplet with `RemoveTuplet`. The same function serves `Overwrite`, the
whole-bar rest and `ChangeDuration`, so a half note written from beat 1 over a triplet on beat 2
removes the triplet with its rests.

**Inside a tuplet** an entry is measured in the tuplet's time and must end by its end, otherwise
`DoesNotFitTuplet` ("It does not fit in the tuplet"). The new event is written **before** what it
covers is deleted: deleting every member first would let `delete_events` remove the emptied tuplet
(ADR-0026 V6) and leave the entry nowhere to go; the local check sees only the final state. The
gap after it is filled by `tuplet_rests`: plain values aligned to the **unit** up to its next
multiple, then rests of the unit. A sixteenth at the start of a triplet of eighths leaves a
sixteenth rest, then the other two eighths stay.

**Making a tuplet** (`overwrite_tuplet`, P2, P4). Refused inside an event; nested in the tuplet the
caret stands in (its length scaled by the parent's factor, refused with `DoesNotFitTuplet` past the
parent's end; the edit refuses depth > 4 with `TupletTooDeep`); at the top level bars are added at
the end of the score and a caret at the end moves into the new bar (`room_at_the_top`), and a
tuplet that would cross the barline is refused (`TupletCrossesBarline`). Then what it covers is
overwritten, the gap before it gets rests (M4), `write_tuplet` adds the tuplet and its `actual`
rests of the unit, and the rest of the gap after it gets rests: by the beats at the top level,
aligned to the parent's unit inside one.

**A new duration inside a tuplet** (`change_duration_in_tuplet`, P8): shorter, the value changes and
the freed space gets `tuplet_rests`; longer, the next members are overwritten as above, within the
tuplet.

**Unmaking a tuplet of rests** (`clear_tuplet`, P7): refused with `TupletHasNotes` if any member is
a chord; the replacement rests are written first (in the parent's unit when nested, by the beats at
the top level, a whole-bar rest when the tuplet filled the bar alone), then the tuplet goes with
`RemoveTuplet`. The file format does not change: tuplets were already saved.

**Tests.** `src/tuplet_input_tests.rs` (8 cases): a triplet written with its rests and undone; entries
inside a triplet (into it at its start, a quarter taking two eighths, a sixteenth leaving a sixteenth
rest, a quarter that does not fit); a tuplet removed whole or refused when cut, and by a whole-bar
rest; the barline and the end of the score; a nested triplet, and one that does not fit its parent;
a new duration inside; a tuplet of rests made plain (by the beats, whole bar, nested) and refused with
a note; a rest entered inside and the "inside an event" refusal. The property test of step input
draws two more steps (6: a tuplet with MuseScore's ratios at a random caret; 7: a tuplet of the voice
cleared); on the rich document about three in four of each succeed, the rest are expected refusals.
F2.22c2c2 adds four cases (a kept chord with its stem choice, a kept rest nesting and the refusals of
`keep`, `holds_only_rests`, the caret walking a triplet), and step 6 of the property test keeps the
event at the caret every other time.

**Keeping the selected event** (F2.22c2c2, ADR-0066 T1). `OverwriteTuplet` has a third field,
`keep: Option<EventId>`. With `Some(event)` the event starting at `at` is not overwritten: it is
taken out of the list of what goes, and `write_tuplet` moves it into the new tuplet in place of the
first rest, with an `Edit::Replace` that only changes its tuplet (`Event::set_tuplet`). Its ID
stays, so everything the document hangs on that ID survives: the stem choice, the noteheads' ties
and offsets, the grace notes. `check_keep` first refuses, with the new `NotTupletStart`, an event
that does not start exactly at `at` in the voice, a grace chord, or one whose value is not the
tuplet's unit (a whole-bar rest never qualifies: it has no value).

```rust
// Ctrl+3 on a selected quarter D: D stays, a triplet of quarters is built around it.
editor.execute(&Command::OverwriteTuplet {
    at: Placement::new(voice, bar, d_offset),
    tuplet: Tuplet::new(3, 2, NoteValue::plain(BaseValue::Quarter))?,
    keep: Some(d),
})?;
```

**Is it a tuplet of rests?** `holds_only_rests(doc, tuplet)` (public) answers whether every member,
nested tuplets included, is a rest: what Delete asks before sending `ClearTuplet` (T6).

**The caret inside a tuplet** (a bug fixed in F2.22c2c2). `Caret::after` used to move the caret by
the written length of the entry; inside a triplet of quarters that is a quarter instead of a sixth,
so the caret fell inside the next member and the second letter was refused. It now finds the
entered event at the caret and multiplies the value by its tuplet chain's ratio (`chain_ratio`).
The `score-window-tuplet` screenshot showed the bug: only the first of three letters went in.

#### Moving notes to another voice, emptying bars (`voice_move`, `clear_bars`, F2.22d1)

Two composed commands of step F2.22d1 (ADR-0066 M7, the owner's precisions U1–U6 of 2026-12-26) and
a question about the selection.

```rust
// The window: one command per unit, in one transaction; a refused unit stays where it is.
for unit in voice_move_units(document, &notes, rank) {
    let moved = tx.execute(&Command::MoveToVoice { notes: unit, rank });
}
// Delete on a range.
editor.execute(&Command::ClearBars(range))?;
```

**`src/voice_move.rs`.** `voice_move_units` splits the selected notes into **units** that move
together or not at all: the notes of a chord, a whole tie chain, a whole top-level tuplet. Notes
already in the target voice, and grace notes alone, are left out. `MoveToVoice` finds the target
voice on the chord's home staff, or creates it with those before it, then for each chord:

- **All its notes move:** the event itself moves with its ID (`Edit::Replace` with another voice),
  so slurs, articulations, the forced stem and performance offsets follow without a copy; its grace
  notes come along (`move_graces`).
- **Some of its notes move:** they become a new chord of the same value; noteheads keep their IDs, so
  ties and the selection stay valid.
- **The target already has a chord there:** same start and same value, the notes join it
  (`join_slurs` retargets the slurs); anything else is `VoiceOccupied`. `make_room` replaces rests
  and writes what is left of the gap with rests by the beats.
- **Behind:** a rest of the same value; `drop_lone_rests` clears a voice 2–4 that has only rests
  left in the bar.

A tuplet goes through `move_tuplet`: every chord of it must be named whole, otherwise
`OverwritesTuplet`; it is written again in the target voice with the same IDs.

**`src/clear_bars.rs`.** `ClearBars(range)` deletes the events of the voices whose **home staff** is
in the range, the dynamics there and the hairpins wholly inside, then writes a whole-bar rest in the
first voice of each staff. A cell that already holds only that rest is not touched, so emptying empty
bars records no undo step. Clefs, keys, tempos, ottavas, repeats and breaks stay.

**`Selection::break_bars`** (`navigate.rs`, U8) answers the bars *before which* a break acts: the bar
after the last selected one, and for a range of several bars its first bar too; never the first bar
of the score, nor one past the last. The document keeps "before bar X" (ADR-0059 BR2).

**Tests.** `voice_move_tests.rs` (6) and `clear_bars_tests.rs` (3); the property test of step input
draws both commands too, with undo, redo and `validate` after each.

#### Dynamics and hairpins from a selection (`dynamic_input`, F2.22f1)

The window does not know where a dynamic goes: the model decides, by the rules AB1–AB6 of ADR-0066.
`DynamicMark::from_text` reads what the user types: the twenty-five named signs, in capitals or not, and
anything else as free text without a playback level; `text` does the reverse. The two lists of commands are
planned without touching the document:

```rust
let commands = dynamic_commands(doc, &selection, &DynamicMark::from_text("mf")?)?;
// One transaction: AddMark for each instrument, ChangeMark where a sign is already there.
```

**Where.** `spans` starts from `Selection::ottava_spans`, which gives one span per staff, and joins those of one
instrument: a single sign, on the uppermost staff touched, which the engraving draws between the two staves of
a piano. The dynamic goes at the start of the span; the hairpin reaches its end, which is the start of the next
note. If the end is the barline, `at_barline` writes it as the start of the next bar (ADR-0024 §8): it is the
same moment, but only so does it touch the dynamic that stands there, and the two are on one line.

**What they replace.** A dynamic already at the point, or selected, changes with `ChangeMark` and keeps its ID;
so does a selected hairpin. A hairpin over another is refused by the model's check (`HairpinOverlap`). An empty
list means there is nothing to change.

**Tests.** `dynamic_input_tests` and step 14 of the property test of `step_input_tests`, with undo and redo.

#### Slurs and the spelling of one note (`slur_input`, `key_input`, F2.22f2)

The rules AB7–AB10 of ADR-0066 are in the model, which plans commands that exist already:

```rust
let commands = slur_commands(doc, &selection)?;       // S on a selection
let command = slur_between(doc, first, last)?;        // S twice in note input
let commands = next_spelling_commands(doc, &notes)?;  // J
```

**Which notes S joins.** `slur_commands` keeps, for each instrument, the first and the last selected chord in
score order (`comes_before`): a slur never leaves its instrument. With a single chord, `next_chord` looks for the
next one in its voice, over the rests and the grace notes. In a range of bars `range_pairs` does the same for each
voice. Without two notes to join there is the error `NoNoteToSlur`; a slur with the same ends is not doubled.

**The side** stays automatic until `slur_side_command` fixes it: the ends and the ID do not change.

**The tour of the spellings.** On the line of fifths the names of one sound are twelve places apart, and those
with at most two signs go from −15 to 19: three names for each sound, two for G♯/A♭. `next_spellings` orders them
by the number of signs, then sharps before flats, and starts from the one after the name of now. There is nothing
to remember between one press and the next: the written name already says where we are. The change is a
transposition by some steps and zero semitones, so the sound cannot change.

**Tests.** `slur_input_tests` (7) and step 15 of the property test of `step_input_tests`.

#### Ottava lines and plain values (`ottava_input`, `plain_values`, F2.22d2a)

What the window's *Add* menu does to the document (step F2.22d2a, ADR-0066 V3–V8).

```rust
// The window: one line per staff the selection touches, everything in one transaction.
for (staff, start, end) in selection.ottava_spans(document)? {
    commands.extend(add_ottava_commands(document, staff, start, end, kind)?);
}
// One command per run of tuplets that follow one another.
for run in plain_value_runs(document, &events) {
    tx.execute(&Command::PlainValues(run))?;
}
```

**`src/ottava_input.rs`.** In the model an ottava line is **display only**: pitches are stored as they
sound, and under an 8va the notes are drawn an octave lower (ADR-0024 §14). Whoever puts an 8va over
notes already written wants the opposite: the notes stay where they are on the staff and sound an
octave higher. So there is no new command, but a list of existing ones for one transaction:

- `Selection::ottava_spans` says where the line goes: on each staff, from the start of the first
  selected event to the end of the last one, or the whole bars of a range. An end on a barline is
  given as the end of the bar before it, so the line stays with its own bars.
- `add_ottava_commands` answers `AddMark` and then one `ShiftPitch` per octave, for **every** note
  under the line, in every voice drawn on that staff. The line comes first: if another one is there,
  the refusal comes before anything moves.
- `remove_ottava_commands` is the exact reverse, for Delete.

Tied notes have one pitch, so they move together. A line that would cover a note but not one tied to
it is refused (`DocumentError::TieLeavesOttava`); removing such a line (a file may have one) leaves the
sound of those notes alone, so a line can always be removed.

**`src/plain_values.rs`.** `PlainValues(tuplets)` takes tuplets away and keeps the **written** value of
their notes: three triplet eighths become three plain eighths. It takes the members out with their
grace notes, removes the tuplets (nested ones first), then puts the members back one after the
other with the same IDs, so slurs, ties, stems and the selection stay. A member that crosses a barline
is split into tied parts (`write_parts`, shared with the change of duration). What the notes now cover
is overwritten as by a lengthened note; what a duplet frees becomes rests.

`plain_value_runs` groups the selected tuplets into **runs**: tuplets that follow one another without a
gap are one command, because the first one alone would grow over the second and be refused. It always
takes the outermost tuplet. `Selection::has_tuplet` tells the window whether there is anything to do.

**Tests.** `ottava_input_tests.rs` (5) and `plain_values_tests.rs` (8); the property test of step input
draws both, with undo, redo and `validate` after each.

#### Key signatures and respelling (`key_input`, F2.22d2b)

What *Key signature…* and *Respell by key signature* do to the document (step F2.22d2b, ADR-0066 V9–V10,
Q1–Q9). As for the ottava lines there is no new command: two functions plan existing ones, and the
window runs them in one transaction.

```rust
// The key from the start of `bar` to the next change: no command, or one.
let commands = key_commands(document, bar, key)?;
// One pitch change per note foreign to its key.
let commands = respell_commands(document, &selection.notes(document))?;
```

**A new key.** `Selection::key_bar` answers the first selected bar. `key_commands` answers nothing if the
key is already in force there; on the first bar, `SetInitial`; elsewhere `AddMark`, or `ChangeMark` when a
change is already at that point, or `RemoveMark` when the new key is the one in force just before, since
the change would say nothing.

**Respelling.** Every spelling has a place on the **line of fifths** (… B♭, F, C, G, D …, then the sharps).
A key's seven notes are seven places in a row; around them are the two ordinary spellings of the five
other sounds, six places down and five up. A note inside those seventeen places stays as the user wrote
it: in C major both C♯ and D♭.

```rust
// The ordinary spellings of a key of `fifths`, on the line of fifths.
if (fifths - 6..=fifths + 10).contains(&place) {
    return 0;
}
```

A note outside (E♯, C♭, a double sharp) takes the spelling MIDI input would give its sound (ADR-0023 §6).
Two spellings of a sound are twelve fifths apart, and twelve fifths down are one step up the staff:
respelling is a transposition by some **steps** and **zero semitones**, so it cannot change the sound,
and B♯3 becomes C4 by itself. The key and the spelling are the ones the player reads, so a clarinet is
respelled in its own key. A tie chain is one note, looked at where it starts (`chain_start`); microtonal
notes are left alone.

**Tests.** `key_input_tests.rs` (8): among them all 49 spellings up to a triple alteration in the thirty
keys, whose sound must not change and of which exactly 32 are respelled. The property test of step input
draws both, with undo, redo and `validate` after each.

#### The bar repeat (`repeat_input`, F2.22d3)

The model has known bar repeats since F1.10b (ADR-0025 §6); this step lets the user put them (ADR-0066
R1–R10).

```rust
editor.execute(&Command::RepeatBars { range, span: BarRepeatSpan::One })?; // a sign in every bar
document.repeated_bar(staff, bar);               // the bar whose music is played there
```

**One run.** A `BarRepeat` covers several bars, and all repeat the one written bar before it. Two repeats
side by side would be wrong: the second would repeat a bar under a sign, which holds no events, and play
silence. `plan` therefore joins the runs that the new signs touch, on both sides, and only then checks
that a bar comes before and that every bar is as long as it. The music goes through `clear_bars::empty`,
shared with `ClearBars`, which can now leave nothing at all instead of a whole-bar rest (`Leave`).

**Taking signs away.** `ClearBars` cuts each run at the first sign in its range (`cuts`): the signs after it
go too, since they would repeat the rest that is left. `BarRange::bar_repeats_cleared` counts them for the
screen reader.

**Selecting a sign.** Its ID would name the whole run, so a sign is selected as its bar on its staff
(`Selection::bar_repeat_sign`). In `navigate.rs`, `first_stop`, `last_stop` and `beyond` stop at a sign as at
an event.

**Refusals**: `NothingToRepeat`, `BarRepeatLength`, `NotesOfAnotherStaff`, `InsideBarRepeat`, and the
violations `BarRepeatAcrossForm` and, for a note written under a sign, `BarRepeatNotEmpty`.

**Tests.** `repeat_input_tests.rs` (6): the music replaced and undone, signs put in three orders, a run cut,
every refusal, the arrows, picked notes. The property test of step input puts signs over random bars.

#### Two- and four-bar signs (`repeat_input`, F2.22g)

The same command puts the signs that repeat two or four bars (ADR-0066 AG1–AG10): `span` says how many.
A "sign" is now a group of `span` bars, and a run is a row of groups that all repeat the same written bars.

```rust
let range = range.for_bar_repeats(document, BarRepeatSpan::Two)?; // whole groups, or why not
editor.execute(&Command::RepeatBars { range, span: BarRepeatSpan::Two })?;
document.bar_repeat_sign(staff, bar);                             // the first and last bar of a sign
```

**Which bars.** `for_bar_repeats` accepts a range made of whole groups. A single bar grows to its group when
the bars after it hold no notes (`has_notes`); otherwise, or past the end of the score, it answers
`BarRepeatGroup(span)`. The window calls it as well, to know what to select afterwards.

**Joining runs.** `plan` joins a neighbouring run only if it has the same span and is in step with the new
groups; any other sign gives `InsideBarRepeat`. Each bar is then compared with the one it repeats, so the two
bars of a group may have different lengths.

**Breaks.** A forced break cannot fall inside a group. `RepeatBars` refuses a group over one, and `set_break`
refuses a new one there: `BreakInBarRepeat`. A file may hold it, so changing or removing it stays allowed.
`bars_inside_repeat_signs` lists the bars held to the one before them, for the line breaking.

**One stop.** `select_bar_or_sign` turns a click on any bar into the whole sign, and in `navigate.rs` the
arrows cross a sign in one step.

**Tests.** Five more in `repeat_input_tests.rs`: groups of two and four, one bar standing for its group,
lengths, breaks, one stop. The property test draws the three spans.

#### Copying and pasting music (`fragment`, `paste`, F2C.01a)

The model's half of cut, copy and paste (ADR-0070): a value that holds a piece of music, and the command that
writes it. The menus and the keys are the window's (F2C.01b, "Cut, copy, paste and repeat in the window"), the
system's clipboard is F2C.01c's ("Music on the system's clipboard").

```rust
let fragment = Fragment::copy(document, &selection)?;       // a value, without any ID
let at = PastePlace::at_caret(document, &caret);            // staff, rank of the voice, bar, offset
editor.execute(&Command::Paste { at, fragment: Arc::new(fragment) })?; // one step of undo
```

**A value without IDs.** A `Fragment` names nothing of the document it came from: its events, tuplets and
staves are told by their **place** inside it (`EventPlace`, `NotePlace`, `VoicePlace`), its times are counted from
its start. So it stays valid whatever happens to that document, and everything pasted is new. There are two
kinds (`FragmentKind`): a **passage**, a run of events of one voice, and a **range**, whole bars of one or more
staves with every voice living on them.

**`src/fragment.rs`.** `copy` reads the selection. `Copier` copies each voice, remembers the place of every
event and notehead, and only at the end resolves ties and slurs (`links`): one with an end outside is dropped.
Graces follow the note they ornament. Refused: `NothingToCopy`, `NotAPassage` (several voices, or a hole between
the notes), `CopyOverfullBar`, `CopyPartOfTuplet`, `CopyPartOfBarRepeat`. The fields are public because a
fragment will be read from a text that may come from anywhere: `check` verifies its structure before a paste
changes anything (`BrokenFragment`).

**`src/paste.rs`.** The work goes in this order:

1. **Room** (`room_for_passage`, `room_for_range`): missing voices are created, bars are added at the end, a free
   bar is lengthened by a passage. A passage deletes what starts inside it in its own voice, as typing does; a
   range starts at a barline and empties every voice of its staves, with the dynamics, the hairpins wholly inside
   and the bar repeats.
2. **Plan** (`plan`): where each event falls, cut at the barlines (`barline_parts`), and the IDs of all its parts.
   A tie names the notehead it goes to, which may come later or be in another voice, so every ID must exist
   before the first event is written.
3. **Write** (`write_parts`): the first part keeps the markings, the offsets and the stem; the event's own tie goes
   on from the last (ADR-0026 R5). A whole-bar rest becomes what the new bars ask for (`write_bar_rest`).
4. **The rest**: the gaps of the first voices, the slurs, the signs, the bar repeats (`put_signs`, shared with
   `RepeatBars`).

**Signs that meet others.** A dynamic, a hairpin or an ottava line that is already there gives way to the pasted
one if it lies wholly inside the destination. If it reaches outside, it stays and the pasted one is left out: a
paste never changes the music around it. `Fragment::left_out` counts them from the `ChangeSet`.

**Between instruments.** Pitches are concert pitches, so the sound stays. A tie or a slur between two staves of a
piano is dropped when they are pasted on two different instruments.

**Refusals** of a paste: `NotEnoughStaves`, `PasteInFreeBar` (a range only), `InsideEvent`, `OverwritesTuplet`,
`TupletCrossesBarline`, `BarRepeatLength`, those of `RepeatBars`, `NotWritable` for a silence that no rest can
write, `BrokenFragment`.

**Tests.** `paste_tests.rs` (18): a case for each rule, thirteen broken fragments, and a property test: a random
range pasted over itself leaves the same music, pasted in a score of another meter it is valid or refused. The
property test of note input has two more steps, the 19th (bar properties, written in F2.22b3 but never drawn until
now) and the 20th, a random copy and paste.

#### Bars put in and deleted (`bar_input`, F2.22b1)

`Command::InsertBars` puts in bars with nothing in them, which is right for whoever imports a file. Someone who
inserts a bar from the window expects a whole-bar rest on every staff instead. `src/bar_input.rs`
(ADR-0066 AH1–AH4) adds the composed command, `Command::AddBars`:

```rust
pub(crate) fn add_bars(tx: &mut Transaction<'_>, at: BarIndex, count: u32) -> Result<(), CommandError> {
    insert_bars(tx, at, count)?; // the refusal inside a bar repeat gets a name of its own
    rest_bars(tx, at, count)
}
```

`rest_bars` writes the rests in the first voice of every staff. Note input uses it too when it writes past the
end of the score (`add_bars_until`), so there is one way only of making a new bar. One command means one undo
step.

**Inside a bar repeat** the insertion is refused with `DocumentError::InsertInBarRepeat`, apart from
`InsideBarRepeat` because the sentence shown to the user is another one.

**Which bars a selection names.** `Selection::bar_span` gives the first and the last; `key_bar` uses it now.
`delete_bars_commands` prepares the `DeleteBars` for the selection: only the bars that hold something selected,
one command for each run of neighbouring bars, from the last to the first, so that every index stays right.

**One time signature.** Bars put in at the start take the meter of the old first bar, which used to keep it too: 4/4
was printed twice. `AddBars` takes the second away (F2.22b3).

**Tests.** `bar_input_tests.rs` (6): the rests on every staff at the start, in the middle and at the end, bars
before a pickup, the refusal in the repeat, the limit of bars, the bars of a selection, the deletion. The
property test of note input has one more step, the 16th.

#### Meters and beats from the window (`meter_input`, `rewrite`, F2.22b2)

The commands on meters were there since F1.11c. `src/meter_input.rs` (ADR-0066 AH5–AH10) is what the window needs
around them: texts read and written, the choices to offer, the commands planned for a selection.

```rust
let (meter, symbol) = parse_meter("7/8")?; // "C" gives 4/4 and MeterSymbol::Common
let change = MeterChange { meter, grouping: parse_grouping("2+2+3", &meter)?, symbol };
let command = set_meter_command(doc, bar, change, false)?; // None: it is there already
```

**Texts.** `parse_meter` reads `7/8` and `3+2+2/8`, spaces allowed; `meter_text` writes it back. Since F2.22b4 it also
reads `C` and `C|` (or `c`, `c|`, `¢`), and answers the sign beside the meter; `meter_sign_text` writes what the
field shows, sign included, while `meter_text` always gives the numbers, for the messages about lengths.
`parse_grouping` answers two things at once: the outer `Option` says whether the text is valid, the inner one is
the model's own value, where `None` is the usual counting. `is_mixed` says for which meters nothing is usual
(5/8, 7/8, 11/8…), and `grouping_choices` lists the ways of counting to offer.

**Commands.** `set_meter_command` chooses `Rewrite`, or `KeepBars` when the contents of the bars must stay. The
same meter with another grouping or another sign is always `KeepBars`: no barline moves. From 4/4 to C the bars' own groupings stay, and a bar
repeat does not refuse it, as it does another meter (AI4). `remove_meter_command` answers nothing
for the first bar. `beats_of` gives the meter the selected bars share and the first one's own grouping;
`group_beats_commands` changes only the bars that need it.

**An empty bar stays an empty bar** (AH8, a precision of ADR-0026 R6). Before, a rewrite turned every whole-bar
rest into quarter and half rests, so an empty score from 4/4 to 3/4 filled with them. Now `silent_bars` looks at
the events of a voice before they move:

```rust
enum Silence { No, Wanted, Written } // for each new bar, what one voice leaves in it
```

A new bar that plain rests fill gets one whole-bar rest. The old rest keeps its ID in the first of them. A rest with
a fermata, in a tuplet or on another staff says something of its own and stays as written. Only the rests are measured:
measuring every note too made the whole rewrite 20 % dearer, and the CI refused it. The music of an overfull bar that
lies over rests is written all the same (`Silent::keep`), so nothing is lost and the overlap is refused as before. When the last bar of the
score comes out longer than the music left for it, `short_voices` finds the voices that reached the end, and rests
fill the remainder.

**A time signature can be selected.** `Selected::Meter(BarId)`: a time signature has no ID, and its bar's number
already names the barline. `BarId::meter_target` sets the highest bit of that number, the layout writes it in the
drawn digits, and `Document::selectable` reads it back.

**A refusal of its own.** A meter change over a bar repeat is now `DocumentError::MeterInBarRepeat`: the sentence
of `InsideBarRepeat` spoke of signs beside each other.

**Tests.** `meter_input_tests.rs`: texts there and back, the choices, the commands, the silent bars, the tail of the
score. The property test of note input has a 17th step.

#### The properties of a bar (`bar_properties`, F2.22b3)

`src/bar_properties.rs` (ADR-0066 AH11, AH12, AH14) is what the *Measure properties…* dialog needs: what a bar is
(`bar_properties`), its length as text (`parse_length`, `length_text`), and the commands that make it something
else.

```rust
let new = BarProperties { irregular: Some(IrregularBar { length, kind: BarKind::AlignEnd }), uncounted: true, restart: None };
let commands = bar_properties_commands(doc, bar, new)?; // only what differs: ResizeBar, SetUncounted…
```

**The rests follow the length.** `Command::ResizeBar` is `SetIrregularBar` with the bars kept, then the rests: a
longer bar is filled up, a shorter one loses the rests that no longer fit, and the rest across its new end is cut. A
bar of rests alone gets one whole-bar rest. Notes are never removed: the bar is then overfull, a valid state. A voice
that ended before the bar did is left as it is. Over a bar repeat the refusal is `LengthInBarRepeat`.

**A pickup grows at its start.** It is the end of a bar, so when it becomes longer its notes stay before the next
barline and the rests come first (`grow_at_start`): from a pickup of 1/4 to a normal 4/4, three beats of rests and then
the same notes. All the voices move together, with the dynamics, hairpins and ottava lines; what stands on the barline
(a clef, a key, a tempo) does not. The marks are moved by `rewrite::move_marks`, shared with the meter change. A bar
that held too much music moves only as far as the barline.

**A bar made a pickup loses its beginning** (F2.22b5, `shrink_at_start`). It is the way back: in a 4/4 with three beats
of rests and a C, a pickup of 1/4 holds the C alone. First goes the silence at the start common to all the voices with
notes, then, if that is not enough, the rests at the end. So a pickup made normal and then a pickup again is as it was,
even if it ends with rests. The voices all move by the same amount: if one plays from the first beat, none moves. A
dynamic, or the start of a hairpin or of an ottava line, that stood on the silence taken away goes to the start of the
pickup. `marks_fit` checks first that every mark finds a place: if two dynamics would end up at one point, if a line
would have no length left, or if a clef, a key or a tempo would fall on the opening barline, nothing moves. No mark is
lost, and the + says that the bar is too full. Both ways, the voices without notes do not move: `resize_bar` measures
their rests against the end the bar had before, so they get their whole-bar rest back.

**A silent pickup** has rests of its own length, a quarter rest for a quarter, and not the whole-bar sign:
`step_input::empty_bar_rests` decides it for every command that empties a bar, and a meter change leaves those rests as
they are.

**Fuller or shorter.** `bar_fullness` answers `More` for a bar longer than its meter or with music past its end,
`Less` for a shorter one, nothing for a free one.

**Bar 1 after a pickup.** `MeterMap::display_number` (`core-time`) started from 0 whenever the first bar was a
pickup. When that pickup was not counted, the bar after it became 0. Now only a counted pickup is 0, and the first
full bar is 1 either way.

**Tests.** `bar_properties_tests.rs` (16), one case more in `meter_map_cases.rs`; the property test of note input has
one more step, the 18th.

#### Stem directions chosen by the user (`stem`, `editor`, F2.22c2b)

`src/stem.rs` (step F2.22c2b, ADR-0067, ADR-0066 M8–M10, the owner's choices N1–N7 of 2026-12-24)
adds the third **engraving choice** of the document: a chord's stem forced up or down. The engraver
still decides by itself when there is no choice (the notes' position, the voice, the beam group);
a choice overrides all of that.

```rust
pub enum StemDirection { Up, Down }

editor.execute(&Command::SetStem {
    events: vec![chord_a, chord_b],
    direction: Some(StemDirection::Down), // None: automatic again
})?;
assert_eq!(editor.document().stem(chord_a), Some(StemDirection::Down));
```

**Where it lives.** The document keeps `stems: IdMap<EventId, StemDirection>`, keyed by the
chord's event, like the bars' spacing factors: no ID of its own, found in O(1). No entry means
automatic. `Document::stems()` lists the choices sorted by event ID (for the file and for
comparisons, never in the hash map's order). The change set names a choice as
`ObjectRef::Stem(event)`; the edit marks the chord's cell `(voice, bar)`, so the engraver
re-engraves just that cell, and playback ignores it (a stem's direction plays nothing).

**Only chords.** A grace chord counts; a rest does not: `stem::check_chord` answers
`UnknownEvent` or `Violation::StemOnRest`. `SetStem` checks every event first, so one bad event
refuses the whole command; an event named twice or already in the asked state makes no edit.

**The choice goes with its chord, in one place.** Many commands remove events: Delete, the
overwrite of note input, `DeleteBars`, a meter rewrite, removing a chord's last notehead (the
chord becomes a rest), a grace chord removed with its main chord. Instead of teaching each of them,
the editor runs `clear_stems_of_gone_events` after **every** command, inside the same transaction,
right after the clearing of pass offsets that works the same way:

```rust
// For every event the command removed or replaced: if it had a choice and is now gone,
// or is now a rest, the choice goes too (Edit::Remove(ObjectRef::Stem(event))).
```

Without choices it returns at once (the map is empty); otherwise it costs one lookup per removed
or replaced event. Undo is the subtle part: it replays the inverse edits in reverse order, so the
choice comes back **before** its event. The edit layer therefore accepts a stem whose event is
missing at that moment, and the guarantees sit where the whole transaction is known: the local
check (`check_objects`) and **rule 17** of `validate` (every choice names a chord of the document).

**Saved documents.** `DocumentParts::stems` and `DocumentBuilder::set_stem` (the same check as the
command; the list must be sorted by event ID, else `NotCanonical`).

**Tests.** `src/stem_tests.rs` (10 cases): set, change and remove in one step; the refusals; the
cell in the change set; the choice deleted with its chord (Delete, last notehead, grace with its
main chord, overwrite, `DeleteBars`) and kept when the chord moves or changes pitch; the builder
and the loader; the direction helpers. The property test of the commands draws a 28th kind of
command (`op` 27): one to three events, up, down or automatic.

#### Instruments: kind, adding and removing (`instrument`, `edit`, F2.22e1)

`src/instrument.rs` (step F2.22e1, ADR-0068, the owner's choices Z1–Z7 of 2026-12-27) says **what**
an instrument is and holds the two commands that add and remove one. Before it only the builder
made instruments, and the model knew nothing of them but their name.

```rust
let kind = InstrumentKind::Violin;
let instrument = NewInstrument::of_kind(kind, "Violino")?;
let at = kind.score_position(editor.document());
editor.execute(&Command::AddInstrument { instrument, at })?;
editor.execute(&Command::RemoveInstrument(track))?;
```

**The kind.** The name is the user's text ("Vl. 1"); `Instrument::kind()` is an
`Option<InstrumentKind>` saying that it is a violin, whatever it is called and in any language.
There are 30 kinds, in score order (the order of the variants, hence that of `Ord`), in five
families: woodwinds, brass, keyboards and plucked strings, voices, strings. `None` means "unknown"
and is as valid as the others: every instrument of an older file has it. The kind **describes, it
does not rule**: it gives a *new* instrument its first staves, clefs and transposition; afterwards
those belong to the instrument and nothing compares them with the kind. So the table is not a
second copy of anything. Guitar and tenor have the treble clef with an 8 below, which already holds
the octave, so they do not transpose; piccolo and double bass have plain clefs and transpose by an
octave.

**The place in the score.** `score_position` answers: after the last track whose kind comes no later
(so a second violin goes under the first); failing that, before the first track of a known kind;
with no known kind, at the end. Tracks without a kind are neither compared nor moved. The command
takes any position: the order is a proposal, not a rule of the document.

**Adding.** `AddInstrument` checks the position and the staves before taking any ID, builds the
whole track with `Track::empty` (the function the builder uses too, so the two cannot drift apart),
writes a whole-bar rest in every bar of every staff and inserts it with **one edit**.

**Removing.** `RemoveInstrument` first removes what names the track from outside: groups that start
or end there shrink (or go, if they were that track alone), its tolerance, the stem directions of
its chords; then the track. The last one may go too. Undo applies the inverse edits in reverse
order, so the track comes back before what needs it, with the same IDs.

**Underneath: `Object::Track { at, track }`.** The edit layer takes the whole track, in a `Box` so
that the other edits stay small. The history holds the track itself, moved and never copied, and
`Track::heap_bytes` counts its music in the memory limit. The voice index holds the **position** of
the track, so `place_track` and `take_track` index the voices of the tracks below again; events,
notes, ties and slurs enter and leave their indices. `take_track` refuses (`TrackInUse`) a track
that a group or a tolerance still names: putting those back would rely on a track that is not
there.

**Who listens.** `ChangeSet::tracks_changed()` is true when a track came or went. Playback used to
compare the **number** of tracks, so it would have missed one instrument removed and one added in
the same step: it now reads this flag and recomputes everything. The engraver already compares the
list of staves. If the track has bar repeats or pass rules the form is reported as changed too,
because the unrolled path reads them.

**Cost** (`benches/editor.rs`, instructions, normal / heavy score): `add_instrument`, a piano in the
middle, 0.47 / 1.66 million; `remove_instrument`, the first instrument with its music, 0.34 / 3.57
million. Engraving the whole score again afterwards will be measured in F2.23.

**Tests.** `src/instrument_tests.rs` (13 cases): the table in order and with its intervals called by
name; every kind in its place whatever the order of adding; tracks of unknown kind; the rests;
refusals that spend no ID; the groups around and those that shrink; every instrument of the rich
document removed and put back; the primitive edit refusing a track in use or there twice. The
property test of the commands draws a 29th kind of command (`op` 28), down to a score without
instruments; so do the engraving oracle (op 32) and playback's `tests/update_props.rs`, which also
has the fixed case of the replaced instrument.

**The short name and the renaming (F2.22e3a, AC1, AC8, AC9).** An instrument also has an
`abbreviation()`, the user's text like the name, empty when there is none; `NewInstrument` has the same
field. `Command::RenameInstrument { track, name, abbreviation }` changes both with one edit
(`Edit::SetNames`) and one step of undo; asking for what is already there does nothing. A name without a
visible character is refused (`BlankInstrumentName`): the lists and the screen reader need something to
say. An older file with a blank name still opens. `ChangeSet::names_changed()` tells the engraver;
playback ignores it.

### orchestra-text

The crate every other crate goes through to put letters and musical symbols on the screen
(ADR-0044). It sits at the very bottom of the workspace, next to `orchestra-core-time`, with no
internal dependency, so that both the interface (`orchestra-ui`) and the engraving
(`orchestra-notation-layout`, phase F2B) can use the same fonts and the same measurements. It
does **not** turn glyphs into pixels: rasterising and the glyph cache belong to `orchestra-ui`,
the only crate that knows `tiny-skia` (ADR-0044 TX2, TX8; step F2.07b part 2). Its external
dependencies are `skrifa` 0.50 (reading fonts, outlines), `harfrust` 0.16 (shaping, a port of
HarfBuzz) and `icu_segmenter` 2.4 (the Unicode line breaking rules); the first two are always
updated together, because they share `read-fonts`.

This is how a caller uses it:

```rust
use orchestra_text::{FaceId, Faces, Shaper, TextLayout, TextStyle};

let faces = Faces::bundled()?;
let mut shaper = Shaper::new();
let mut layout = TextLayout::new();
let style = TextStyle::new(FaceId::InterRegular, 13.0);
shaper.layout(&faces, "Quarter note · Crotchet · Viertelnote", style, Some(120.0), &mut layout)?;
assert!(layout.lines().len() > 1);
```

Three objects, three roles: `Faces` holds the fonts, `Shaper` holds the working memory of shaping,
`TextLayout` holds the result. The caller keeps all three and reuses them, which is what makes a
second layout of the same size free of allocations.

#### The bundled faces

`src/face.rs`. Six faces are inside the program, embedded with `include_bytes!` straight from
`assets/fonts/`, never modified (the OFL forbids modified copies under the fonts' names): Inter
Regular, SemiBold and Bold for the interface, Bravura for musical symbols, JetBrains Mono Regular
for code-like text and, since F2.19d1, Source Serif 4 Italic for the words printed in the score
(*cresc.*, "dolce": ADR-0057, which replaces ADR-0044 TX3's list of faces). About 3.2 MB of the
binary. Inter Italic, Bravura Text and the other Source Serif styles stay for the guides only.

A face is a closed enum, `FaceId`, one byte, `Copy`: it will sit in every glyph run and every cache
key. `Faces::bundled()` parses all six once; parsing reads only each file's table directory
(tables are read lazily), so it costs microseconds. There is no global state: the application owns
the `Faces` and lends it (owner's choice TB2). Even the lookup of a parsed font avoids any index
that could panic, by destructuring the array:

```rust
let [inter_regular, inter_semibold, inter_bold, bravura, mono, serif_italic] = &self.fonts;
match face {
    FaceId::InterRegular => inter_regular,
    FaceId::InterSemiBold => inter_semibold,
    FaceId::InterBold => inter_bold,
    FaceId::Bravura => bravura,
    FaceId::JetBrainsMono => mono,
    FaceId::SourceSerifItalic => serif_italic,
}
```

`Faces::glyph_for_char` is a plain `cmap` lookup, without shaping: it is how SMuFL symbols are found
in Bravura by their code points (a black notehead is U+E0A4). A finding of the tests: Inter maps
some Private Use Area code points to glyphs of its own, so a SMuFL code point means a musical
symbol **only** in Bravura, and symbols are always looked up there.

#### Shaping and the layout

`src/shape.rs`, `src/layout.rs`, `src/style.rs`. A `TextStyle` is a face, a size in logical pixels
per em and the optional features (today only tabular figures, `tnum`, for counters and bar
numbers). `Shaper::layout` checks its inputs first (a size that is not finite and positive, a
negative width, a text over 4 GiB are typed errors, never NaN positions travelling to the
renderer), then shapes the whole text once with `harfrust`, as one run, left to right. The
direction is set **before** the shaper guesses the other properties, because the guess only fills
what is unset: a Hebrew text would otherwise turn right to left, and ADR-0044 TX5 keeps everything
left to right for now.

```rust
self.buffer.clear();
self.buffer.push_str(text);
self.buffer.set_direction(Direction::LeftToRight);
self.buffer.guess_segment_properties();
```

The compiled shape plans are kept, up to 32, replaced in turn when full (compiling one again
costs microseconds). `harfrust` gives advances in font units; they are scaled to logical pixels
(`size / units_per_em`) as they are copied into our own glyph list. Fluent's isolation marks
U+2068 and U+2069 come out as invisible glyphs with no advance, as HarfBuzz does with every
default-ignorable character; control characters (a tab, a line feed) are hidden by us, because
fonts have no glyph for them and would draw `.notdef` boxes.

The result, a `TextLayout`, has the positioned glyphs (`PositionedGlyph`: glyph, x and y in logical
pixels from the layout's top left, and the byte offset of its **cluster** in the text), the lines
(`Line`: the range of glyphs, the range of text, the baseline, the content width, whether a hyphen
was added) and the extent. Positions are not rounded: drawing will round to a quarter of a device
pixel across and a whole pixel down (TX7). An empty text still has one empty line, so a caret can
stand there (F2.10).

#### Line breaking

`src/wrap.rs`. The break opportunities come from `icu_segmenter`, configured without dictionaries
(chosen by the owner after the measurement: +52 KB, +14 crates, +2.6 s of clean build), and are
the ones of the Unicode standard, UAX #14: no break before a French `?` written after a no-break
space, a break after `pre-`, one at each soft hyphen of `Takt­art­wechsel`, one between two Chinese
characters. Which breaks are **mandatory** (after a line feed) is not in the stable API of
`icu_segmenter`, so we derive it from the standard's own rule: a mandatory break comes right after
a hard line break character.

```rust
mandatory: before.chars().next_back().is_some_and(is_hard_break),
soft_hyphen: before.ends_with('\u{AD}'),
```

The lines are filled greedily, as browsers do for interface text: at every opportunity the line so
far is a candidate; when a candidate no longer fits, the line is cut at the previous one. Spaces at
the end of a line hang past the width and are not counted. A soft hyphen becomes a visible hyphen
(U+2010, from the same face) only where the line breaks, and its width counts. A word wider than the
line is cut at the last cluster that fits, never between a letter and its accent; a run of spaces
inside it (a no-break space) always fits, because at the end of the piece it hangs too:

```rust
let hangs = cluster.iter().all(|glyph| glyph.space);
```

That last rule was found by the property test, like the hanging of spaces in an emergency cut. A
text ending with a line feed gets an empty last line, as a text editor shows it.

#### Metrics and outlines

`src/metrics.rs`, `src/outline.rs`. `Faces::line_metrics` takes the `OS/2` typographic metrics when
the face asks for them (`USE_TYPO_METRICS`, set in Inter and JetBrains Mono), otherwise `hhea`: a
line of Inter is 1.21 em, as in a web page. All values are turned to y down: an ascent is a positive
distance above the baseline, a bounding box has a negative top. `Faces::bounds` is the face's
bounding box (a `GlyphBox`), which widens the bounds of a glyph run so that a partial redraw never
cuts an overhanging glyph; `TextLayout::bounds` is the same kind of box for a whole layout (its
glyph origins widened by the face's box), computed once when the layout is built. For symbols
placed one by one, `Faces::glyph_box` gives a glyph's own box from its outline (computed once per
glyph and size): Bravura's face box is 2.75 em wide, too large to record noteheads with (F2.07c). `Faces::draw_outline` delivers a glyph's unhinted outline,
scaled to the size and flipped to y down, to our own `OutlineSink` trait, so that neither `skrifa`
leaks into `ui` nor `tiny-skia` into this crate.

#### How it is tested

- `tests/shaping.rs`: the five faces parse; **every character of every catalogue** of the six
  languages exists in the three Inter faces (the catalogues are read as files, since this crate
  must not depend on `orchestra-i18n`); a sentence per language without `.notdef`; kerning (AV);
  tabular figures; isolation marks invisible and without width; a missing character as `.notdef`;
  hidden tabs; clusters in order, with a combining accent kept in its letter's cluster; Hebrew
  laid out left to right; SMuFL lookups (a black notehead is 0.295 em wide, 1.18 staff spaces as in
  Bravura's metadata); refused sizes and widths; the empty text.
- `tests/metrics.rs`: Inter's and JetBrains Mono's line metrics against the values read from the
  files; outlines (a capital A of Inter above the baseline, cubic, closed; JetBrains Mono quadratic;
  a space empty; a Bravura notehead centred on the baseline).
- `tests/wrap_cases.rs`: every row of the table of ADR-0044 TX10, mandatory breaks, hanging spaces,
  the distance between baselines.
- `tests/wrap_props.rs`: random texts and widths against an oracle that does not re-implement the
  algorithm but checks what a correct greedy wrapping must satisfy (the lines cover the text, fit or
  hold one cluster, end at a UAX #14 opportunity asked from `icu_segmenter` directly or else at an
  emergency cut with no opportunity inside, and could not have taken the next piece). Passed with
  5 000 cases.
- `tests/no_alloc.rs`: a second round of layouts (five texts, three styles, with and without a
  width) and every measurement allocate nothing.
- `tests/elide.rs` and the eliding round of `tests/no_alloc.rs` (step F2.09f): see "Texts shortened
  with an ellipsis" under `orchestra-ui`, where the rule (`Shaper::elide`) is explained with the
  widgets that use it.

Twelve bugs were injected on purpose: eleven were caught (two only after strengthening a test: the
Hebrew text now comes first, and the accent is on a `q`, which has no precomposed form, so it stays
a separate glyph); the twelfth, reading `hhea` before the typographic metrics, is equivalent, since
the two tables hold the same values in all five faces.

**Benchmarks** (`benches/text.rs`, instruction counts): one 40-character line ≈ 89 400, a
400-character paragraph wrapped at 300 px ≈ 731 000, the outlines of 26 letters and a G clef
≈ 359 000 (≈ 13 000 a glyph). With the rule of 1 instruction per nanosecond, a line costs about
0.09 ms and a paragraph about 0.7 ms. **Size:** the crate adds 4.64 MB to a stripped release binary,
3.03 MB of which are the fonts; a clean release build of it takes 69 s on four cores.

### orchestra-notation-layout

Incremental engraving into positioned glyphs: plain geometry, no drawing, so it can be tested
headless. Editing one note re-lays out only what is affected. The architecture is ADR-0056: four
cached stages (cells per staff and bar, columns, line breaking, systems), driven by the model's
`ChangeSet`.

#### The SMuFL metadata of Bravura (`smufl`)

The first piece of real code (step F2.17a). To place a symbol the engraver needs three things the
font tables do not give cheaply: where the glyph's ink is (its box), where other things attach
(a stem to a notehead, a flag to a stem: the *anchors*) and how thick the lines should be (staff
lines, stems, barlines: the *engraving defaults*). Steinberg publishes all of them with Bravura,
in `Bravura.json` (same release 1.482, same OFL license), which now sits next to the font in
`assets/fonts/bravura/`. Everything is in **staff spaces** (one em of a SMuFL font is four staff
spaces) and in SMuFL's axes: x to the right, **y upwards**.

The engraver uses a few dozen of the 3 434 glyphs, so the JSON file is **not** read when the
program starts (1.26 MB to parse and to carry in the binary, and a JSON parser in this crate).
Its numbers for our glyphs are compiled in, as a table generated into
`src/smufl/table.rs`. Reading one is a single array access:

```rust
use orchestra_notation_layout::smufl::{Anchor, ENGRAVING_DEFAULTS, Glyph};

let head = Glyph::NoteheadBlack.metrics();
let stem = head.anchor(Anchor::StemUpSe);       // Some(Point { x: 1.18, y: 0.168 })
let width = head.bbox.ne.x - head.bbox.sw.x;    // staff spaces
let line = ENGRAVING_DEFAULTS.staff_line_thickness; // 0.13
```

`Glyph` lists our glyphs with their SMuFL name and code point; one macro generates the enum, the
names, the code points and `Glyph::ALL` from a single list, so they cannot disagree:

```rust
glyphs! {
    GClef = "gClef", '\u{E050}', "G clef (treble clef on line 2).";
    // ...
}
```

The names and code points are written by us on purpose: SMuFL's own `glyphnames.json`, which links
them, is published without a licence of its own, so we do not redistribute it. Two tests keep the
table honest:

- `tests/smufl_table.rs` regenerates the table from `Bravura.json` (with `serde_json`, a
  development dependency only), passes it through `rustfmt` and compares it with the committed
  file: a new Bravura, a glyph added to the list or a hand edit all fail until the table is
  rewritten with `cargo test -p orchestra-notation-layout --test smufl_table -- --ignored`.
- `tests/smufl_font.rs` asks the real font (through `orchestra-text`, also a development
  dependency) for the outline at each code point and checks that its box equals, within 0.01
  staff spaces, the box the metadata gives for the name. Swapping the code points of the eighth
  flags up and down makes it fail, as it should.

The generated numbers keep the JSON's spelling (`3.248026`), so the file carries one
`#[expect(clippy::unreadable_literal)]` on its `mod` line.

#### Engraved items (`item`) and the primitives (`primitive`)

Step F2.17b. Everything the engraver produces is a list of `Item`s: a SMuFL glyph at a point, or a
straight line of a known kind (staff line, ledger line, stem, thin or thick barline). An item is
**16 bytes** (a test checks it), because a heavy score has hundreds of thousands and the
prototype's 40-byte items made its caches 107 MB (ADR-0056 EG9):

```rust
pub struct Item {
    target: Option<NonZeroU64>, // the model object it stands for, for hit testing (8 bytes)
    x: i16,                     // 1/256 of a staff space, local coordinates
    y: i16,                     // downwards, 0 on the top staff line
    extent: u16,                // the glyph's index, or the line's length
    kind: ItemKind,             // glyph, staff line, stem, barline…
}
```

Positions are rounded to 1/256 of a staff space (0.03 px at a usual size): integers are identical
on every platform by construction (EG8) and compare exactly. y grows **downwards**, as on screen,
with the five staff lines at y = 0…4; SMuFL's upward y is converted only where a glyph is placed.
A line has no thickness field: its kind decides it, from Bravura's engraving defaults
(`ItemKind::thickness`).

`primitive` draws the pieces every bar is built from, each appending items at a given x and
returning the width it took: `staff`, `clef`, `key_signature`, `time_signature`, `barline`. The
caller adds the spaces between them (F2.18's spacing). `time_signature` takes the whole `MeterChange`: for C and the
cut C it draws one glyph on the middle line (F2.22b4). Three rules are worth knowing:

- **Key signature positions.** The treble patterns (sharps F5 C5 G5 D5 A4 E5 B4, flats B4 E5 A4 D5
  G4 C5 F4) are moved by the clef, `(30 − bottom line) mod 7` positions, tried also an octave lower;
  sharps try a second pattern that starts low, the tenor clef's (F3 C4 G3 D4 A3 E4 B3); the first
  candidate that stays between the space below and the space above the staff wins. A test pins
  treble, bass, alto and tenor to the engraving guides' positions; every other clef keeps off
  ledger lines.
- **Keys beyond seven** (up to ±14 fifths, ADR-0023): single accidentals first in the order of
  fifths, then the doubles, LilyPond's default; G♯ major is C♯ G♯ D♯ A♯ E♯ B♯ F𝄪.
- **Time signatures**: numerator centred on the second line, denominator on the fourth, rows
  centred on each other; additive meters joined by plus signs (3+2+2 over 8). No allocation:
  the groups are copied into a fixed array.

The crate denies panicking indices like every library crate (sixth codebase review): the
primitives iterate and use `get`; the one `#[expect]` is on the `const fn` that builds the SMuFL
table at compile time, where an index out of range is a build error, not a panic.

#### The cell: one staff in one bar (`cell`)

Step F2.18a, stage S1 of ADR-0056. `cell::engrave(doc, staff, bar, context, options)` engraves
everything that does not depend on the bar's final width: noteheads, accidentals, ledger lines,
dots, stems, flags and rests, grouped by **rhythmic column** (what starts at one offset). Each
`Column` keeps its offset, the shortest duration starting there (what S2's springs need), the
room it needs left and right of its x, and the range of its items; item x positions are relative
to the column, because the column's x is chosen only in S2 (F2.18b). A whole-bar rest marks its
column `centred`.

```rust
let ctx = cell::context(&doc, staff, bar, previous_cell, options)?; // clef, key, length, carried
let cell = cell::engrave(&doc, staff, bar, ctx, options);
```

`context` is what the cell read from before it (clef, key, bar length, accidentals carried in by
ties): when an edit leaves it unchanged, the incremental update stops walking (EG2). The rules
are ADR-0056's "engraving rules v0": stems away from the middle line and **down on it**, 3.5 staff
spaces long and at least to the middle line, chords and beam groups ruled by their farthest note;
beam groups by beat of the bar's grouping (ADR-0019), half bars of eighths in 4/4; accidentals by
the bar's state (key, earlier in the bar, carried by ties); seconds on both sides of the stem and
accidentals stacked in columns; rests on their lines, dots in spaces; written pitches unless
`Options::concert_pitch`. Rhythm and pitch decisions are taken on **integer staff positions**
(half spaces above the bottom line), so no floating-point comparison decides a musical question.
The beams themselves are drawn in S4 (F2.18c): the cell records each `BeamGroup` (its stems,
their beam counts, the direction).

`tests/cell.rs` builds a small document for each rule and writes its expectation by hand; three
injected rule changes (stems up on the middle line, no tie carry, no half-bar beams) each fail one
test. The tests compare positions **exactly** (`assert_eq!` on `f32`, with an `#[expect(clippy::float_cmp)]`
that says why): item coordinates are whole multiples of 1/256 staff space, so a position off by a
single unit must fail, not pass within a tolerance.

#### Marks on chords and changes inside a bar (`cell::marks`)

Step F2.19a1, with the owner's choices: every mark the model keeps on a chord is drawn
(articulations, ornaments, fermatas, single-note tremolos, arpeggios), placed by Gould's rules
(*Behind Bars*), and clef and key changes inside a bar are drawn where they happen. The rules are
written down in ADR-0056, precision "Chord marks"; the distances are provisional, tuned by eye on
the continuous view like the spacing's.

**Where each mark goes.** The *notehead side* is the side opposite the stem.

| Mark | Place |
|---|---|
| staccato, staccatissimo, spiccato, tenuto, portato | notehead side, nearest the note, in the first **space** the notehead leaves free (one staff space beyond a note in a space, one and a half beyond a note on a line, whose adjacent space is half covered); outside the staff they stack beyond the staff and the noteheads |
| accent, soft accent, stress, unstress | notehead side, outside the staff, after the close marks |
| marcato, ornaments (with a trill's small auxiliary accidental: flat, natural or sharp; a double or microtonal one is not drawn yet, Bravura's small glyphs stop there), fermata | always above the staff, in that order outwards: the fermata outermost |
| tremolo strokes | across the stem, between the noteheads and the stem's end |
| arpeggio | a wavy line left of the chord and its accidentals, with its arrow at the top (up) or the bottom (down); the non-arpeggio sign is a thin square bracket |

The rule for the close marks came from looking at the picture: the first version put a staccato
in the space next to a note on a line, where it touched the notehead; a test now pins a G4 and a
D5 to the right place.

```rust
let mut space = if extreme.rem_euclid(2) == 1 {
    extreme + step                // a note in a space: the next space
} else {
    extreme + step + step / 2     // a note on a line: skip the half-covered space
};
```

**Marks above a beam.** A mark above an up stem must clear the beam, but the beam's height is
known only in the row (S4). The cell places it beyond the default stem and records it in the
chord's `BeamGroup::marks`; `line::place` takes those items aside, draws the beam (`beam::draw`
now writes the beam's outer edge at each stem into a vector the row reuses, only for a group
with marks) and `clear_beam` moves the stem's marks up
together if the beam ends higher, never down. A test with C5 E4 E4 C5 (a level beam high above
the E4s' default stems) fails when the move is turned off.

**Arpeggios without rotation.** SMuFL draws an arpeggio's segments horizontally, for the engraver
to turn; our drawing layer has no rotation (ADR-0039). A new item kind, `ItemKind::GlyphUpwards`,
says "this glyph turned a quarter turn anticlockwise", and `ui::record_items` draws it as a filled
path: it asks `orchestra-text` for the glyph's outline and turns every point, (x, y) → (origin.x +
y, origin.y − x). The segments are chained at their `repeatOffset` anchor, newly listed in
`Anchor`. Two thin line kinds, `BracketHorizontal` and `BracketVertical` (Bravura's tuplet bracket
thickness), draw the non-arpeggio bracket and will draw tuplet brackets in F2.19a2.

**Changes inside a bar.** A clef change at an offset other than 0 is drawn left of that offset's
column with SMuFL's smaller change clef (`primitive::clef_change`; the octave clefs keep their full
size, SMuFL has no change form for them). A key change there draws the new signature, and from that
offset the accidentals follow the new key with the bar's state cleared. `primitive::key_change`
holds the owner's rule, also used now in a bar's prefix: **naturals only when the new signature
shows no accidental** (a change to C major or A minor), otherwise the new signature alone. For the
prefix, `line::place` takes the cells' `Options` (written or concert pitch), to read the key in
force before the bar the same way.

**The engine.** A key change's own bar is now engraved again (it may draw the change in its
middle), and inside a key change's reach the bars holding a key change in their middle are
engraved again outright: what they draw depends on the key before them, which the bar's context
(read at its start) does not show. The property-based oracle found this case at once, with an
instrument's own key returning to the score's in the middle of a bar; it now also changes events'
marks at random (op 17).

**Glyphs.** 42 glyphs more (articulations above and below, fermatas, ornaments, tremolos, the three
change clefs, Bravura's small flat, natural and sharp, the arpeggio segments). Their code points
were found by comparing each glyph's outline box in the font with `Bravura.json`'s box for the
name, as `tests/smufl_font.rs` does. The generated table is now a `static` (one copy in the
binary): at a hundred glyphs a `const` array is large enough for clippy's `large_const_arrays`.

**Tests and measures.** `tests/marks.rs` checks every rule on one-bar documents (15 tests); the
golden row gains one line (the fixed document's clef change in the middle of a bar is now drawn,
nothing moves); the memory per cell is 1 226 bytes on the normal score and 1 168 on the heavy one
(the empty `marks` vector of each beam group: 24 bytes, no allocation); `cells` and `full` are also
measured on the **full** reference score, which has marks, and `tests/engine.rs` engraves that
whole score in a debug build and follows an edit of a note's marks (the engine's ten tests take
about 3 seconds in debug). On the plain scores, which
have no marks, a cell costs 2.9 % more instructions than before: the first version cost 4.5 %,
halved by two changes, a flat list of stem-side marks that stays empty without allocating
(instead of one vector per event) and an early exit from `changes_in_bar` when the bar holds no
change (three scans that stop at the first hit). The row of ten bars first measured +9.3 %,
beyond ADR-0017's 5 % gate: the prefix read the key before every bar even when no key was shown,
and `beam::draw` returned a new vector of edges for every group. Now the key is read only for a
shown key, and the edges go into one vector reused by the row and filled only for a group with
marks: +0.3 %. Against `main` (2026-12-04): cells +2.9 %, the heavy score opened +3.3 %, updates
−0.1 % to +1.7 %, the row +0.3 %; the full normal score opens in 21.2 million instructions. The
continuous screenshot shows one of each rule.

#### Several voices on one staff (`cell`, F2.20a1)

Until F2.20a1 every voice drawn on a staff was engraved as if it were alone: two voices in one
bar crossed their stems, stacked their rests on the middle line and drew their noteheads on top of
each other. Step F2.20a1 applies the owner's choices V1–V7 (ADR-0056 R44–R48, after Gould's
*Behind Bars* and LilyPond), and all of it happens **inside the cell**: a cell still depends only
on its own bar, so neither the incremental engine nor the file format changes.

**When a cell is "voiced" (V1, V2).** `shared_voices` looks at the cell's events (grace notes left
out): if they all belong to one voice, or are all whole-bar rests, it returns an empty list
without allocating, and nothing changes from before. Otherwise it returns the voices present,
sorted in the instrument's order; the first one has its stems up, the second down, the third up,
the fourth down (`voice_up`). The decision is per bar, so stems never change direction inside a
bar, and a bar where only one voice plays goes back to the usual rule. A beam group always belongs
to one voice, so it takes its voice's direction. A voiced stem keeps its normal length (3.5 staff
spaces) and does not reach for the middle line, which would drive it through the other voice.

```rust
// In `engrave`: empty, without allocating, in the usual cell with one voice.
let voices = shared_voices(&events);
let (up, group_of) = directions(&events, &groups, &clef_at, &voices);
```

**Column by column.** The main loop of `engrave` now walks **columns**, not events: the events at
one offset are consecutive (`gather` sorts them), and a column holds more than one event only in a
voiced cell, because a voice never has two events at one offset. A lone event goes through
`Walk::one`, the same path as before (with the voiced rules for rests, ties, dots and marks); a
shared column goes through `Walk::shared`. `Walk` carries what used to be loose variables of the
loop (each event's stem, its stem-side marks, its first item for the tuplets).

**Noteheads in one column (V4).** `shifts` decides where each chord of a shared column stands:
down-stem chords first, then up-stem ones, each at the leftmost place (0, or just right of a chord
already placed) where it overlaps horizontally no chord it `collides` with. Two chords stemmed
the same way always collide (their stems would meet), so a third voice moves right of the first.
Opposite stems collide when the up-stem chord's lowest notehead is less than a third above the
down-stem chord's highest: a second, or crossed voices. The exception is a unison of the same
notehead with the same dots and a stem (`shares_unison`): the two heads are drawn on top of each
other, each with its own target, so selecting either note still works. With two voices this is
exactly Gould's rule: the up-stem voice moves right by a notehead.

**Accidentals and dots (V5, V6).** The accidentals of every chord of a shared column are stacked
together, top to bottom, left of the leftmost notehead (`draw_accidentals` is the same function,
given all the column's noteheads). The bar's accidental state is shared by every voice of the
staff, so a unison of two F♯ shows one sharp. Every voice's dots stand in one column right of all
the noteheads (`draw_shared_dots`); a down-stem voice puts the dot of a note on a line in the space
**below** (`dot_positions`).

**Rests (V3).** A voiced rest moves `REST_VOICE_SHIFT` (2 staff spaces) towards its voice's side,
then whole spaces further while it comes within `REST_PADDING` of another voice's notehead in its
column (`rest_shift`): whole spaces, so a rest still hangs from or sits on a line. A whole or half
rest outside the staff gets a short ledger line. Whole-bar rests in every voice merge into one,
centred; a whole-bar rest beside another voice's notes is drawn as a whole rest at the bar's
start, not centred, because its column also holds the other voice's first notes.

**The stem side (V7).** In a voiced cell ties curve on the stem side (`record_ties`), and every
mark of a chord goes beyond the stem's end, outside the staff: above an up-stem voice, below a
down-stem one (`marks::stem_side_voiced`, with SMuFL's four *fermata below* glyphs added to the
table). A beamed chord's marks wait for the beam: the row's `clear_beam` now moves them beyond a
beam below the notes as well as above. A lower voice's rest carries its fermata below.

**Found by the tests.** In 4/4 two groups of two eighths filling a half bar merge into one beam
(F2.18a). `merge_half_bars` compared each group with the last group of the list; with two voices
the groups interleave (sorted by first event), so the merge never happened. It now compares with
the last group **of the same voice**.

**What it costs.** A shared column of two voices with opposite stems, by far the most common,
is placed by `place_chords` without allocating: the down-stem chord stays at 0 and the up-stem one
moves just right of it when the two collide; only three or four chords, or two stemmed the same
way, take `shifts`' general path. The rests' obstacles are gathered only when the column holds a
rest, a chord without dots collects no dot positions, and a chord without marks skips them. The
loop by columns itself costs about 7 % of a cell (the chord's helpers, now called from two paths,
are no longer inlined into `engrave`), so the owner asked to look for savings (option B): the
profile line by line found two costs older than this step. `gather` transposed every note to its
written pitch even for an instrument that sounds as written (a transposition by a unison, about
13 % of the cells); it now skips them. `close_column` added every event's end in exact arithmetic
to find the ties carried into the next bar (about 4 %); it now adds only for a note tied onward.
Measured against `main` (instructions): cells −11 %, a full engraving −7 %, the updates −1 to
−7 %, rows and columns unchanged.

`tests/voices.rs` has 23 tests, one or more per rule, with positions worked out by hand.
The continuous screenshot shows a second violin voice in bar 6, under the first voice's whole-bar
rest (moved up, with its ledger line), with a staccato below a stem and a rest moved down, and in
bar 10, where the dotted half moves right of the second voice's C♯ a second below it. **Not
done:** collisions between the beams of two voices, grace notes of a lower voice (their stems stay
up), stem directions chosen by the user (an engraving choice, with editing in F2.22).

#### Tuplets (`cell::tuplets`, `tuplet`)

Step F2.19a2, with the owner's choices. A tuplet's number and bracket span several columns, so,
like a beam, they are drawn in the row (S4) where the columns' x are final; the cell (S1) finds
each tuplet's notes on its staff in its bar and records a `TupletGroup` (its first and last notes'
anchor items, actual and normal, what the number says, whether the bracket shows, its side, its
depth). The rules are ADR-0056's precision "Tuplets":

| Question | Rule |
|---|---|
| Side | where most of its chords' stems point (Gould, LilyPond); above on a tie or with rests only |
| Bracket | `Shown` always, `Hidden` never, `Auto` hidden when one beam joins exactly its notes |
| Height | beyond the staff and every item of the staff across the group (noteheads, stems, beams, marks, an inner tuplet), 0.4 staff spaces clear |
| Number | Bravura's tuplet digits ("3") or the ratio with its colon ("3:2"), centred on the group and on the bracket's line |
| Nesting | the deepest first, so an outer tuplet clears the inner one |
| Across a barline | the number alone in each bar, until F2.19b draws one bracket across (with the slurs, as a spanner) |

The number is placed by its real box: Bravura's digits stand 1.5 staff spaces tall and dip a
little below their baseline, so placing them by half their height left them 0.37 staff spaces
from the beam instead of 0.4 (a test caught it). Without a number, the bracket is one piece.

```rust
let line = if group.up {
    // Near edge = the number's bottom = baseline − low; baseline = line + centre.
    let by_number = edge - TUPLET_PADDING + low - centre;
    let by_hooks = edge - TUPLET_PADDING - TUPLET_HOOK;
    // ...
```

`Item::bounds` (new) gives any item's ink box, turned glyphs and beams included: the tuplet
uses it to clear what is already placed on its staff. The cell finds tuplets only when an event
belongs to one, and allocates the anchors only then: the usual cell does no extra work.

**Tests.** `tests/tuplets.rs` (6 tests: the number alone under a beam, the bracket with a rest,
both sides, the ratio and the hidden number, nesting, a tuplet across a barline);
`tests/engine.rs` changes a tuplet's look on the full reference score and checks the engine.
The oracle gains four ops: a new tuplet (sometimes nested), a note entered into a tuplet at a
free twelfth (the starting document's last bar is now empty, so there is room), a tuplet's ratio
or look changed, a tuplet removed; the tuplets it creates are tracked from the `ChangeSet`s,
since the model lists a voice's tuplets only by ID. With 5 000 cases about 200 notes enter
tuplets, and every case passes. The continuous screenshot shows two triplets in the cello's bar
5 (one under a beam, one with a rest) and a "3:2" in the violin's bar 7. Memory per cell: 1 250
bytes normal, 1 192 heavy (the empty `tuplets` vector: 24 bytes). Instructions against F2.19a1:
cells +0.1 % to +1.1 %, the row +1.7 %, whole scores +0.5 % to +0.7 %.

#### Grace notes (`cell::grace`)

Step F2.19a3, with the owner's choices. A grace chord has no metric duration: it stands
`Before` the event it ornaments or `After` the one it follows (the *Nachschlag*). Consecutive
graces of one voice at one offset and side form a group, drawn next to a column, never as a
column of its own: every grace of a group stands in that column, so even its beam is drawn in the
cell (S1), not in the row. The rules are ADR-0056's precision "Grace notes":

| Question | Rule |
|---|---|
| Size | 70 % (`SMALL_SCALE`, LilyPond's and MuseScore's): noteheads, accidentals, flags, slash, beams |
| Stems | always up in one voice (Gould), 3.5 × 0.7 staff spaces |
| Beam | a group of two or more graces with flags shares one small beam (`ItemKind::SmallBeam`, `BeamGroup::small`); a lone grace gets a small flag |
| Slash | Bravura's `graceNoteSlashStemUp`, small, at the `graceNoteSlash` anchors of an eighth flag on the (first) stem |
| Accidentals | by the bar's state, which they update (graces are notes in time) |
| Place | `Before` left of its event's column; `After` left of the next column, or right of the last one when it ends the bar |

A small glyph is a normal glyph item with its free byte set to 1 (`Item::small_glyph`); items
stay 16 bytes. `ui::record_items` draws small glyphs as a second glyph run at 70 % of the size,
and each beam with its kind's thickness. `Item::bounds` scales a small glyph's box.

**Time order.** Graces come before their note in time, so their accidentals must enter the bar's
state first; but where they stand depends on the column's room, known only after its notes. The
cell therefore draws each group at x = 0 before the column's events (`Extras::prepare`, which also
applies the key changes up to there) and moves it into place when the column is complete
(`place_left`): `Before` groups nearest the notes, `After` groups beyond them, then the key and
clef changes outermost (so a clef change at that point applies to the graces too).

```rust
if !plain && (i == 0 || events.get(i - 1).is_some_and(|p| p.offset != e.offset)) {
    extras.alone_before(&mut cell, e.offset); // changes and graces with no event of their own
    pending = extras.prepare(e.offset);       // this offset's graces, before its notes
}
```

**Cost.** The first version cost 5.9 % more instructions on cells without graces (the
bookkeeping ran at every column), beyond ADR-0017's 5 %: found in the Callgrind profile
(`place_left`, `prepare`, `alone_before`). A bar with neither changes nor graces (`plain`) now skips
it: +0.2 %. The full reference score, which has graces to draw, +1.4 %.

**A bug of F2.19a2 found here.** The oracle, now also entering graces, hit a case of the tuplets:
a cell's bracket depends on the bars beside it (a tuplet across a barline shows its number alone),
so a tuplet note entered in the next bar must engrave this bar again. The engine now engraves the
neighbouring bars when the edited bar holds tuplets, before or after the edit; a plain note edit
stays one bar. A fixed test in `tests/engine.rs` fails without it.

**Tests.** `tests/grace.rs` (5 tests: the lone acciaccatura with flag, slash and stem up on a high
note; the small beam of a group; the `Before` place; the *Nachschlag* mid-bar and at the bar's
end; an accidental updating the bar's state, which fails when the update is removed). The oracle
gains op 24 (a grace before or after an event): about 1 700 accepted in 5 000 cases. The
continuous screenshot shows an acciaccatura, two beamed appoggiaturas and two *Nachschläge*.
Not drawn yet: marks on graces (owner's choice), dots and ties on graces, seconds in grace chords.

#### Slurs (`slur`) and tuplets across barlines

Step F2.19b2, with the owner's choices. A slur joins two events of one instrument and arches over
everything between them, so the row (S4) draws it once its bars are placed. The slurs are read
from the instruments once per row: the cells keep nothing for them (no memory per cell).

| Question | Rule (ADR-0056 precision "Slurs") |
|---|---|
| Side (`Auto`, Gould) | the noteheads' side when every stem under it points one way (below up stems, above down stems), above when they are mixed; `Above` and `Below` by hand |
| Ends | at the notehead's centre on its notehead side, at the stem's tip on its stem side, 0.3 staff spaces away and outside its own note's marks (staccatos and tenutos inside the slur) |
| Height | at least the default curve (`slur_height`, LilyPond's rule with its slur values, limit 2.0 and ratio 0.25), as high as needed to clear every item of its staff between its ends by 0.35; beyond 2.5 staff spaces the ends move out instead |
| Rows | two halves, like ties: to the row's end, then from the next row's prefix |

A slur is **two items** (owner's choice): its ends (`ItemKind::SlurAbove`/`SlurBelow`, like a
tie) and its **peak** (`ItemKind::SlurPeak`), the middle of its centre line. The peak is a point,
so each item's ink box stands alone; `ui` reads the height as the peak's distance from the chord
and fills the same crescent as a tie (`record_curve`, shared). The curve is a cubic whose inner
control points stand a third and two thirds along, raised by 4/3 of the height: its centre line
is then exactly `4·h·u·(1 − u)` above the chord at the fraction `u`, so the height clearing an
obstacle that reaches `d` beyond the chord is `d / (4·u·(1 − u))`:

```rust
.map(|(u, reach)| (reach - lift) / (4.0 * u * (1.0 - u)))
.fold(slur_height(length), f32::max)
```

Found by eye on the continuous view: the first ends sat on the end notes' staccatos; an end now
clears every glyph of its own note on its side.

**Tuplets across a barline** (ADR-0056 R22). The cell records whether a tuplet goes on into the
bar before or after (`TupletGroup::across`); `Auto` then shows the bracket (no single beam can
join the whole tuplet). The row joins the parts of one tuplet into one bracket with one number,
clearing the staff over every bar it spans; a tuplet going on beyond the row is open there (no
hook) and runs to the row's edge, and only the piece holding its start shows the number.

**Tests and cost.** `tests/slurs.rs` (6 tests: the default height, `Auto`'s three cases, an end
at a stem's tip, a slur clearing a high note — it fails when the clearance is removed —, two
halves across rows, the two items moving together); `tests/tuplets.rs` gains the bracket across a
barline and the split at a row's end. The `row` benchmark now also runs on the full reference
score (3.06 million instructions for ten bars; the slurs about 7 % of it). Memory per cell
unchanged. Not drawn yet: a slur crossing a whole row, slurs between voices or with grace notes.

#### Dynamics and hairpins (`dynamics`)

Step F2.19c1, with the owner's choices. A dynamic sits at a point of the score (a bar and an
offset), a hairpin runs between two points; both belong to an instrument and are shown on the
staff its `DynamicPlacement` names. Like slurs, the row (S4) reads them from the instruments once
per row and draws them last, after ties and slurs: the cells keep nothing for them. The dynamics
of a row are found with a binary search (the model keeps them in score order); the hairpins are
sorted only by their start, so those started before the row's end are scanned (one that started
long before may still reach this row).

| Question | Rule (ADR-0056 precision "Dynamics and hairpins") |
|---|---|
| Side | always below the staff the model names (above for sung staves once lyrics exist, between a piano's staves with F2.20) |
| Glyph | every named dynamic is one precomposed SMuFL glyph (`dynamicMF`, `dynamicSforzato`…); free text made only of the letters p m f r s z n is composed letter by letter; any other text (and *cresc.*/*dim.* hairpins) waits for an italic text face |
| Horizontal place | the glyph's **optical centre** (Bravura's `opticalCenter` anchor: the bowl of a p, not the middle of an mp's box) on the noteheads or rest of its staff at its point; between columns, by time |
| Hairpin ends | 0.5 staff spaces after the dynamic at its start (or from the first notehead); 0.5 before the barline when it ends at a bar's start, even with a dynamic there (LilyPond's `to-barline`), else 0.5 before the dynamic or the notehead at its end; *niente*: Bravura's circle at the closed end |
| Vertical place | **chains**: a dynamic and the hairpins touching its point share one line, the hairpins' centre at half an *m*'s height; the chain's ink at least 1.0 staff space below the bottom line and 0.5 below everything of its staff under it (noteheads, ledger lines, stems, beams, marks, ties, slurs counted by their curve) |
| Rows | a hairpin crossing a row's end is half open at the break and starts again half open after the next row's prefix; one crossing a whole row goes from 0.35 to 0.65 of its opening |

Chains are found with a small union–find over the objects of one staff: two objects sharing a
point (a dynamic and a hairpin's end, two hairpins meeting) join. Each chain then goes as high as
it can:

```rust
let floor = (staff_top + STAFF_BOTTOM + STAFF_GAP).max(reach + PADDING);
let centre = floor - top;
```

where `reach` is the lowest ink of the staff under the chain's whole extent and `top` how far the
chain's own ink rises above its centre line (the tallest letter, half the hairpin's opening). The
staff's ink is collected once per row for **all** staves in one pass, each item going to the staff
whose middle line is nearest (`nearest_staff`, a binary search): the first version collected it
once per staff with dynamics, which on the full reference score cost more than the whole row
(7.8 instead of 3.1 million instructions in the `row` benchmark). It now reads only the bars some
dynamic or hairpin reaches, keeps only the staves that have some, sorts items by their kind
(read directly) rather than their decoded shape, remembers the last staff's band (`Band`: a bar's
items come staff by staff), and moves an item's box into row coordinates as plain numbers
instead of moving the item, which rounds two coordinates.

**Slurs made cheaper on the way.** The CI's benchmark gate (ADR-0017, 5 %) stopped the first
version at +16 %; looking for the cost showed that the slurs' `staff_items` moved every item of
every staff of the bars a slur spans into row coordinates (two roundings each) before keeping
only its own staff's, and found each item's staff by scanning every staff. It now sorts them out
bar-local first, with `nearest_staff`, and moves only its own staff's items: the rows of the full
score are identical item for item (18 392 items compared, 648 of them slurs), and the whole row
costs less than before the dynamics.

A hairpin is drawn with a new item kind, `ItemKind::HairpinLine`: a thin straight line stored and
drawn like a beam (a parallelogram, Bravura's hairpin thickness 0.16), so `ui` needed no new code.
A hairpin is **two lines per bar it crosses**, each in its own bar: an item's x is an `i16` of
1/256 staff space, so one item for a hairpin over many bars could leave its range. Each bar's line
starts exactly where the stored (rounded) rise of the previous one ended:

```rust
upper += Item::stored_rise(-grow);
lower += Item::stored_rise(grow);
```

The SMuFL table gained the 30 dynamic glyphs (code points checked against the font by
`tests/smufl_font.rs`) and the `opticalCenter` anchor. Found while writing the tests: a diminuendo
started closed (its openings were swapped instead of mirrored); found by eye on the continuous
view: a hairpin ending on a bar's first note crossed the barline to reach the dynamic there.

**Tests and cost.** `tests/dynamics.rs` (10 tests: the optical centre and the staff gap, a low note
cleared, a chain sharing one line between p and f, the barline rule with and without a dynamic,
two lines per bar meeting end to end, the openings across rows and through a whole row, the
*niente* circle, letters composed and text left out, a point placed by time, a slur below cleared
by its curve); six mutations of the rules (padding, slur curve, optical centre, barline,
rounding carried, opening at the break) are each caught. The `row` benchmark on the full score:
3.06 → 2.12 million instructions (−31 %, dynamics and hairpins included, thanks to the slurs'
fix). No memory per cell. The continuous screenshot shows p <
f, a diminuendo to mp, a crescendo across the strips to ff, and the cello's mf, fp and a diminuendo
to *niente*. Not drawn in F2.19c1: free text and *cresc.*/*dim.* (they came with an italic face in F2.19d1, see *Words in the score* below), dynamics
widening the spacing (two dynamics on close notes may touch).

#### Words in the score (`text`)

Step F2.19d1 gives the score its first **words**: *cresc.* and *dim.* before their dashes, and the
words of a dynamic written as free text ("più f", "subito p", "dolce"), with the owner's choices
T1–T7 and **ADR-0057**. Until now everything the score drew came from Bravura.

**The face.** Scores print these words in an italic serif. The program now carries Source Serif 4
Italic (`FaceId::SourceSerifItalic`), which was already in the repository for the guides, with its
license verified: about 169 KB more. Academico, Bravura's own text companion, has no official
public source; MuseScore's Edwin was the alternative (its license still to be verified). The words
are notation, like *pp* or "8va", so they are never translated and live in no Fluent catalogue
(ADR-0057 ST4).

**Shaped by the engraver.** `src/text.rs` shapes a word with `orchestra-text` (kerning, ligatures)
at an em of `TEXT_EM` = 2.2 staff spaces, so the row knows the real width of what it places. An
engraved item still has 16 bytes and holds no string, so each glyph becomes one item of a new kind,
`ItemKind::TextGlyph`: its glyph ID in the `extent` field (16 bits, exactly a font's range) and
its advance in the `rise` byte, in sixteenths of a staff space. Its box needs no font: the advance
across, and the face's ascent and descent (`TEXT_ASCENT` 0.88 em, `TEXT_DESCENT` 0.25 em, which
`tests/text.rs` checks against every glyph of the words the score prints). `ui` draws these items
as one glyph run of the text face (`score::record_text`). `line::place` therefore takes a
`&mut Words`, the shaper the caller creates once and lends to every row, and groups the staves with
their heights, `(&[StaffId], &[f32])`, to stay at seven arguments; every caller changed in the same
commit. `Words` keeps a **cache** of the words it has shaped: the first version made a shaper per
row, and the benchmark gate stopped it at +21 % on a row of the full score, whose "dolce" and
*cresc.* were shaped again at every row (with harfrust's plans rebuilt each time). Now each distinct
word is shaped once, a redraw pays one lookup per word, and a row without words never touches the
shaper (owner's option A, a precision of ADR-0057 ST2).

**Dynamics as words (T5).** A free-text dynamic is split into words: a word of dynamic letters is
composed from Bravura's letters as before, any other word is shaped in the text face, on the same
baseline, a space of the face apart. The first word of letters keeps its optical centre on the
noteheads ("più **f**": the *f* stands where a plain *f* would); a text without one starts at the
noteheads' left edge:

```rust
let x = match letters.and_then(|range| origins.get(range)) {
    Some([(Piece::Symbol(glyph), dx)]) => centre - (dx + anchor),
    Some(word) => centre - f32::midpoint(wl, wr),
    None => left - l,
};
```

**Hairpins as words (T4).** A hairpin whose style is `Text` keeps the wedge's ends, but draws
"cresc." or "dim." where the wedge would start, then dashes (`ItemKind::HairpinDash`, 0.5 every
1.5, Bravura's hairpin thickness) on the chain's centre line, 0.4 after the word, to where the wedge
would end. Where a row break cuts it, the next row draws the dashes only. It belongs to its chain
like a wedge, so it shares the dynamics' line.

**Expressions (F2.19d2).** *dolce*, *espress.*, *sempre*, "p dolce" are not a separate object:
they are free-text dynamics (ADR-0024 §15, the owner's option B). A second object for the same
words would have given two ways to write "dolce", the duplication the project forbids; Dorico takes
the same view, and MusicXML writes both as `<words>`. Without a level, an expression leaves the
level in force (`tests/loudness_cases.rs`, `expressions_keep_or_set_the_level`: "dolce" after a *p*
keeps it, "più f" with level *f* plays *f*); its engraving is the dynamics' (`tests/dynamics.rs`,
`expressions_are_free_text_dynamics`). Texts that change how an instrument plays (*pizz.*,
*arco*), above the staff, come with the playing techniques and their playback.

**Tests and cost.** `tests/text.rs` (3: the face's boxes against the constants, a space narrower
than a word, a word shaped once and then served from the cache); `tests/dynamics.rs` gains three (words and letters on one baseline with the letter's
optical centre on the note, words alone at the notehead's edge, cresc. and dim. with their dashes
across a row break) instead of the old "text waits for a face"; two mutations (text centred instead
of starting at the notehead, the letter's box instead of its optical centre) are caught. Against `main`, the full score's `row` costs +10.3 % (2.12 → 2.34 million
instructions): its ten bars now draw a "dolce" and a *cresc.* that were skipped before, two more
objects in their chains and two more staves whose ink is read (`Item::bounds` alone 0.32 → 0.46
million); the words themselves come from the cache. Accepted by the owner with the trailer
`Bench-regression: accepted` (ADR-0017 §6); a faster ink reading of the dynamics is noted for
F2.23. Everything else stays within 0.6 %. The continuous screenshot shows "dolce" in the violin, "subito p" and a *cresc.* across the strips
in the cello. Not done: *niente* in the text style, words widening the spacing.

#### Ottava lines (`ottava`)

Step F2.19c2b draws the ottava lines that F2.19c2a put in the model (ADR-0024 §14), with the
owner's choices P1–P9 (ADR-0056 R37–R40). The work has two halves, and only the second is a new
module.

**The notes under a line, in the cell.** A C6 under an "8va" must be drawn where a C5 would be.
The cell chooses the pitch it shows in one place, `gather` in `src/cell.rs`: the concert pitch,
or the written pitch of a transposing instrument. The octaves are subtracted there, right after
that choice, so everything downstream (stems, ledger lines, beams, dots, grace notes, and the bar's
accidental state, which by choice P7 follows the written pitches) simply sees a lower note:

```rust
(n.id().get(), octaves_down(shown, octaves), n.tie())
```

Which line is in force is found by the engraver, not the model (P8). `ottava_stretches` gives the
lines of the staff that reach the bar, as bar-local stretches `(from, to, octaves)`, and is empty
(no allocation) in the usual bar. The instrument keeps its lines sorted by start, every staff
mixed: a binary search finds the lines starting at or before the bar, then a walk back stops at
the first line of this staff that ends before the bar, because lines of one staff never overlap
and so end in the same order as they start. `ottava_at` then answers for each event by its offset.

**The line, in the row.** `src/ottava.rs` draws the line after everything else of the row, dynamics
included, as `dynamics` does for its objects (it borrows that module's `Row`, which knows where
every column of the row stands). For each line reaching the row:

- the **sign** (P1) is Bravura's 8va, 15ma, 22ma above the staff, 8vb, 15mb, 22mb below it;
  where a line comes from the previous row it is the number between parentheses, "(8)" (P5),
  after the row's prefix. It starts at the left edge of the first notehead under the line, grace
  notes included: the continuous view showed the sign starting at the main note, right of its
  graces, so `Row::heads_with` can now count the small noteheads too;
- the **dashes** (P6) are 0.5 long every 1.0 staff space, from 0.25 after the sign to the right
  edge of the last notehead under the line (`last_head_right`, walking back from the line's end
  over the columns of its staff), or to 0.3 before the row's end when the line goes on;
- the **hook** (P4), 1.0 long, turns towards the staff at the line's end, and only there;
- the **height** (P3): sign and dashes share one line per row, half way up the number, at least
  1.0 from the staff and 0.5 from everything of the staff under the line's extent (`staff_ink`
  collects each item's box, a slur with its peak).

Our drawing layer has no dashed stroke, so each dash is its own item, of a new kind
`ItemKind::OttavaDash`, and the hook is an `ItemKind::OttavaHook`: both are plain lines with
Bravura's octave line thickness (0.16), so `ui` draws them with the code it already had. The
pattern stays regular across barlines, since the row places every dash itself.

The engine (`engraver.rs`) reads `ChangeSet::ottavas_changed()`: for each passage (before and
after a move) it engraves again the cells of its staff from the bar of its start to the bar of its
end. The row is drawn again by whoever places it, as for the dynamics.

**Tests and cost.** `tests/ottavas.rs` (12 tests: every kind moving the noteheads by its octaves, a
line inside a bar, grace notes, the accidental state of written pitches, the 8va's sign, dashes and
hook, the three bassa kinds below, the alta signs, the row break with "(8)", the line cleared of
high notes, the 8vb outside a dynamic, the sign at the grace notes, nothing drawn without lines);
four mutations (no octave shift, the ink ignored, the line drawn before the dynamics, graces left
out of the sign's start) are each caught. The property-based oracle gains op 26 (lines added,
moved, removed; 2 000 cases by hand, 12 264 of 14 036 commands accepted, no difference), and
leaving out the engine's handling makes it fail at once. The SMuFL table gains the eleven octave
glyphs. Against `main` (`cargo xtask bench --compare main`) the scores without lines pay one
empty lookup per cell: `cells` +0.44 % (normal), +0.42 % (heavy), +0.37 % (full score); `row`
−2.5 % on the plain score and −0.25 % on the full one; nothing else moves by more than 0.5 %. The
continuous screenshot shows an 8va over the violin across the strips, going on
with "(8)", and an 8vb under the cello. Not done: lines widening the spacing or the distance
between staves (F2.20), and a tie into or out of a line joins two different written heights.

#### Ties (`tie`)

Step F2.19b1, with the owner's choices. A tie joins two noteheads, often across a barline, so
the row (S4) draws it once all its bars are placed: the cell (S1) records each tie's start
(`TieStart`: the notehead, the target note's ID, the side), and `tie::draw_row` finds the target
notehead among the row's placed items by that ID (every notehead item's target is its note).
The rules are ADR-0056's precision "Ties":

| Question | Rule |
|---|---|
| Side | a single note opposite its stem; in a chord the notes above its middle above, those below below, the middle one opposite the stem (Gould, LilyPond) |
| Ends | just right of the first notehead and just left of the second, 0.3 staff spaces off their centres |
| Height | not stored: `item::tie_height(length)`, LilyPond's `limit · 2/π · atan(π/2 · ratio/limit · length)` with limit 1.0 and ratio 0.333 |
| Laissez vibrer | a tie of 2 staff spaces to the right, tied to nothing |
| A row's end (Gould) | a tie whose target is in a later row runs to the row's end; the row holding the target starts with a half tie after its prefix (`PlacedBar::prefix_end`) |

A tie is one 16-byte item (`ItemKind::TieAbove`/`TieBelow`), stored like a beam: its start, its
length, its rise; the height follows from the length, so nothing more is needed. `ui` fills it as
a crescent between two cubic curves, with Bravura's tie thickness at its ends (0.1) and middle
(0.22):

```rust
// A cubic's middle reaches 3/4 of its control points' offset.
let controls = |extra: f32| 4.0 / 3.0 * (height + extra);
```

Systems arrive in F2.20; until then the rows are the continuous view's strips, and the index of
drawn objects of ADR-0056 EG3 moves to F2.20 too (owner's choice: today S4 is not cached, so there
is nothing to invalidate). An incoming half tie takes its side from the target notehead (above on
or above its staff's middle line), a simplification for chords; a tie from a dotted note does not
yet start after its dot.

**Tests.** `tests/ties.rs` (6 tests: the height rule, a single note on each side, a chord split
in two, a tie across a barline drawn in its first bar, a laissez-vibrer tie, two half ties across
rows). The golden row gains its first tie. The continuous screenshot shows the violin's tie across
bars 4–5, the cello's G across the end of the first strip and laissez-vibrer ties on its last
chord. Memory per cell 1 173 / 1 121 bytes (the empty `ties` slice: 16 bytes); instructions within
±1.5 %.

#### Compacting the cell (`Cell`, F2.19a2b)

A cell never grows once engraved: an edit engraves it again from scratch. So every vector of a
`Cell` (`items`, `columns`, `spans`, `beams`, `tuplets`, `carried_out`, and `Context::carried`)
and the three of each `BeamGroup` (`stems`, `beams`, `marks`) are now **boxed slices**
(`Box<[T]>`: a pointer and a length, 16 bytes, instead of a vector's 24 with its capacity).
Engraving works on a private `Draft` with vectors, and `Draft::finish` turns them into slices at
the end, in place of F2.18c2's `shrink_to_fit`. Readers were already using slices and iterators,
so nothing else changed.

```rust
fn finish(self) -> Cell {
    Cell {
        items: self.items.into_boxed_slice(),
        // ...
    }
}
```

Memory per cell went from 1 250 to **1 157 bytes** on the normal score and from 1 192 to 1 105 on
the heavy one (about 33 MB); the cell itself from 200 to 144 bytes. The test's ceiling is now 1 250
bytes (approved by the owner). The first version cost 1 % more instructions per cell: a beam
group's vectors are collected from a `filter_map`, which grows by doubling, and the conversion
then reallocated to drop the spare room that used to stay. `exact` builds them at their known
size instead: about +0.6 % per cell remains, for about 8 % less memory.

#### The columns of a bar (`column`) and a row of bars (`line`)

Step F2.18b1, stage S2 of ADR-0056. `BarColumns::build(cells, bar_length)` merges the cells of a
bar's staves into one row of rhythmic columns and puts a **spring** after each (rules R1–R2):
Gourlay's natural length `ds / d · space(d)`, where `ds` is the time to the next column and `d` the
**shortest duration sounding** there on any staff, held notes included (each cell records its
events' time spans for this), and `space(d) = 2.0 · (1 + 0.7 · log₂(d / ⅛))`: an eighth 2.0 staff spaces, a quarter 3.4, a half
4.8, a whole note 6.2. These values were tuned by the owner's eye on the continuous view (F2.18c1),
from LilyPond's 2.4 and 0.6: notes closer, and longer notes more apart than shorter ones. **Rods** keep each
staff's columns apart by their ink and a padding of 0.45 staff spaces (0.3 before the owner's
look); a staff with nothing in
between gives a rod over several springs, met the way Haken and Blostein describe it: the force
that stretches the chain to the rod gives each spring of the chain its minimum length. So every
spring is `max(min, force · inv)`, and the bar's width under a force is piecewise linear:

```rust
let columns = BarColumns::build(&cells_of_the_bar, bar_length, SpacingRule::default());
let width = columns.width(1.0);            // O(log s): sorted thresholds + prefix sums
columns.column_x(1.0, &mut xs);            // the x of every column
```

The logarithm is `numeric::log2`, written with basic operations only, so the spacing is the same
bits on every platform (ADR-0056 EG8); a unit test checks it against the platform's within 2·10⁻⁶,
and exactly on powers of two (`log2(0.125) == -3`), where only the exponent counts: the ratios of
note values to the eighth are mostly powers of two, so their spacing is exact.

`line::place(doc, words, staves, bars, force, gaps, options)` is the seed of S4: it lays out
consecutive bars at one force, with each bar's **prefix** (clef, key and time signature at the
line's start, and where they change inside the line, aligned across staves), the staff lines, the
cells' items at their columns, and the **barline** it deduces (repeat signs from the form, final
at the end, double before a key or meter change, single otherwise). A staff holding only a
whole-bar rest gets it centred. Each `PlacedBar` has its x in the row and its items **one list
per staff**, each in that staff's own coordinates: x from the bar's left edge, y from the staff's
top line. Beams come with F2.18c.

**Why one list per staff (F2.20a2a1).** Until F2.20a2a1 a bar's items were one list, with y
measured from the first staff's top line, and the caller gave every staff's height. Item
coordinates are 16-bit integers of 1/256 staff space, so ±128 staff spaces (EG9): enough for a
bar, not for a system of thirty staves about ten staff spaces apart, whose last staff would stand
300 staff spaces down. And to space the staves by their real ink (F2.20a2a2) each item's staff must
be known, which one mixed list loses: the slurs, dynamics, ottava lines and tuplets across
barlines guessed it from the item's height (the staff whose middle line was nearest). The owner
chose option A: each staff keeps its own list in its own coordinates, and whoever draws the row
adds the staff's height, one number per staff:

```rust
pub struct PlacedBar {
    pub bar: BarId,
    pub x: f32,
    pub width: f32,
    pub prefix_end: f32,
    pub staves: Vec<Vec<Item>>,   // one list per staff, each in its staff's coordinates
}
let items = bar.staff(1);         // the second staff's items, its top line at y = 0
```

Every stage after the bars now works on one staff's list: `tie::Placed` and `tuplet::Part` carry
their staff's index, `slur::staff_items` and the dynamics' and ottavas' `staff_ink` read only that
staff's items (so `nearest_staff` and its `Band` are gone), and each draws into
`PlacedBar::staff_mut`. Each staff also gets its own barline (`line::close_bar` draws it on every
staff, then the staff lines), from its top line to its bottom line: the lines joining a piano's staves came in F2.20a2a2 (below) and those of a group of instruments
come in F2.20a2b (choice D4). The continuous view's scene adds each staff's top line when it draws,
since F2.20a2a2 the one the row computed. `PlacedBar::items()` walks every
staff's items in turn, for a single staff simply its items: the golden test is unchanged.

The screenshot scene `engraving-continuous` (`crates/app/src/specimen.rs`, not in the guides)
builds a ten-bar demonstration for violin, cello and piano (since F2.20a2a2) in the program itself (the reference scores
are for tests only, ADR-0031) and draws it in two strips at the natural force: it is the picture on
which the provisional distances are tuned by eye. `tests/columns.rs` checks the springs, the
held-note rule, the rods across springs and that width and column positions agree at every force.

#### The vertical spacing of a row (`vertical`, F2.20a2a2)

Until F2.20a2a2 the continuous scene put its two staves twelve staff spaces apart, a number chosen
by eye. Now the row itself decides how far apart its staves stand, from their ink, and joins what
must be joined. `place` returns a `PlacedRow` instead of a `Vec<PlacedBar>`:

```rust
pub struct PlacedRow {
    pub bars: Vec<PlacedBar>,   // as before: one list of items per staff, in its coordinates
    pub staff_tops: Vec<f32>,   // each staff's top line, from the first staff's (0 for the first)
}
let row = place(&doc, &mut words, &staves, &inputs, 1.0, PrefixGaps::default(), options);
let (ink_top, ink_bottom) = row.ink_extent();   // how far the row's ink reaches, up and down
```

`PlacedRow` reads as the slice of its bars (`Deref<Target = [PlacedBar]>`), so the callers that
wrote `row[0]` or `for bar in &row` did not change.

**The distance between two staves (owner's choices D1–D3).** `vertical::gaps` cuts the row's width
into columns a quarter of a staff space wide (`STEP`). For each staff, `vertical::profile` keeps
per column the highest point of its ink (never below the top line) and the lowest (never above the
bottom line); staff lines and barlines are skipped, and a slur counts with its peak's height over
its whole length. In each column, two neighbouring staves need the upper one's ink below its bottom
line, plus the lower one's ink above its top line, plus `INK_MARGIN` (1.5 staff spaces); the
distance is the largest need over the columns, never less than `MIN_BETWEEN_INSTRUMENTS` (6) or,
between two staves of one instrument, `MIN_INSIDE_INSTRUMENT` (5). A single box per staff would push
two staves apart as soon as one note anywhere left its staff: the profile lets the high notes of the
lower staff stand under a quiet stretch of the upper one (LilyPond calls these profiles skylines and
keeps them as exact piecewise lines; columns are simpler, and at most a quarter of a staff space
more cautious sideways). The distance holds for the whole row (D3), so the staves do not waver from
bar to bar. Cost: one pass over the items, one over the columns per pair of staves, four column
vectors per row whatever its number of staves.

**What joins the staves (D4, E1, E2).** `vertical::join` runs after the distances are known:

- every barline of a staff whose next staff belongs to the same instrument goes on down to that
  staff's top line (a piano's barlines cross the space between its staves; different instruments
  keep separate barlines unless a bracket joins them, F2.20a2b2, below);
- in the row's first bar, a thin line at the left edge joins all the staves (E2: the "systemic
  barline" every engraver draws);
- an instrument with several staves gets a brace left of that line (E1): Bravura's `brace` glyph
  (U+E000, added to `smufl`) scaled to the height from its first staff's top line to its last
  staff's bottom line. It is a new item kind, `ItemKind::Brace`, whose `extent` holds that height;
  `Item::brace_scale` gives the scale and `orchestra-ui` draws the outline at that size.

Every line that crosses the space between two staves is stored in the **upper** staff's list, from
its top line down to the next staff's top line: a few dozen staff spaces at most, so even a system
of many staves never needs one item longer than the 256 staff spaces an item can hold.

**Dynamics between a piano's staves (E3).** The dynamics and hairpins written on a staff whose
instrument has another staff below it stand between the two. `dynamics::draw_row` no longer draws
them: it returns them as `Deferred` (the staff and its objects). Once the distances are known,
`dynamics::draw_between` takes, for each chain of dynamics and hairpins, the lowest ink of the upper
staff over the chain's columns and the highest of the lower one; the chain is centred in the free
band between them (`PADDING` from the notes, `STAFF_GAP` from the lines), and if it does not fit the
distance grows until it does. Each object now also records its `bottom`, for that measure. The
grouping into chains (`dynamics::chains`, the same union-find as before) is shared by both paths.
The two profiles facing each other across that space are the ones `vertical::gaps` has just
measured: `gaps` keeps them for the staves listed as deferred (`vertical::Between`), and
`draw_between` reads them instead of building them again.

**What it costs.** The first version doubled the instructions of placing a row (benchmark `row`:
+126 % on the normal reference score, +67 % on the full one). Three changes that keep the result
identical brought that down: an item lying between its staff's top and bottom lines (most
noteheads, stems and accidentals) is skipped before its columns are computed, since it cannot
change the profile; an item leaving the staff on one side only updates that side; the column of an
x is a cast of the clamped value instead of a call to `floorf`; and the profiles are measured once,
shared with `draw_between`. What remains, +68 % and +26 % (1.49 and 1.76 million instructions,
about half a millisecond on the reference laptop against the 16 ms budget of a re-layout), is the
pass itself: every item of the row read once, with its box. Cells, columns, the full engraving and
the updates are unchanged (within 0.1 %).

**Who uses it.** The continuous scene now adds a piano (treble and bass staves, its dynamics on the
upper staff) under the violin and cello, draws each staff at `row.staff_tops[s]`, and starts the
second strip `STRIP_GAP` (4 staff spaces) below the first strip's lowest ink, read with
`ink_extent` (E4); the fixed `STAFF_TOPS` are gone, and the scene is 700 pixels tall instead of 430.

**Tests.** `tests/vertical.rs` (7 tests): quiet staves at their two minimums, a lone staff with
nothing joined, ink in the same columns pushing the staves apart (and the margin kept between the
nearest pieces of ink), the same ink in different bars leaving the minimum alone (the profile at
work), the barlines joined only within the piano with the start line and one brace of the right
height, a piano dynamic centred between its staves, and one that does not fit widening the gap and
clearing both staves' notes by `PADDING`. Ignoring the ink in `gaps`, or not extending the
barlines, each fails a test. `tests/staves.rs` now leaves the start line out of its checks that
every barline stays on its own staff. `tests/smufl_font.rs` allows the brace 0.02 staff spaces
between its outline's box and the metadata's (0.01 for every other glyph): its curves end in control
points 0.012 staff spaces beyond the ink, as fontTools also measures.

**A bug of the engine found on the way.** A new run of the oracle found a case where `walk`
stopped too early: deleting a bar also removes a tie leading into it, so the bar before it is
engraved again; the walk then started there, saw the next context unchanged and stopped, before
reaching the bar after the deleted one, which kept the accidentals carried out of the deleted bar.
`walk` now never stops before the bar its plan said to check from (`walk_from`), and jumps there
when nothing pending comes first. The case is in `oracle.proptest-regressions`, replayed on every
run.

#### Instrument groups drawn (`vertical`, F2.20a2b2)

The groups of ADR-0058 (brackets and sub-brackets over consecutive tracks, in the document since
F2.20a2b1) are now drawn when a row is placed, following the owner's choices G5 (option A) and
H1–H4 after reading Dorico's manual and LilyPond's documentation (ADR-0056 R55–R57).

**How the staves are linked.** `line::links` replaces `joined_staves`: one pass over the document's
tracks gives the track position of every staff (a hash map, instead of a search of the instruments
for each staff of the row), and from it `vertical::Links`:

```rust
pub(crate) struct Links {
    pub(crate) instrument: Vec<bool>, // staves k and k + 1 belong to one instrument
    pub(crate) barlines: Vec<bool>,   // the barlines of staff k run on down to staff k + 1
    pub(crate) groups: Vec<Span>,     // the groups as ranges of the row's staves
}
let bracket_left = -(BRACKET_GAP + ItemKind::Bracket.thickness());                  // -0.75
let sub_left = bracket_left - SUB_BRACKET_GAP - ItemKind::SubBracket.thickness();   // -1.16
```

Two staves belong to one instrument exactly when they belong to one track (a track plays one
instrument). A bracket whose barlines are joined sets `barlines` through all its staves; with
separate barlines (a choir) only each instrument's own staves are joined; a sub-bracket follows its
bracket; staves in no group keep their own barlines. `gaps` and the dynamics still read
`instrument` alone, so the distances do not change.

**The columns left of the staves (H1, H2, G5).** In the row's first bar, right to left from the
start line:

- each **bracket**: a thick line (`ItemKind::Bracket`, Bravura's 0.5) 0.25 left of the start line
  (`BRACKET_GAP`), from its first staff's top line to its last staff's bottom line, with Bravura's
  `bracketTop` and `bracketBottom` glyphs (U+E003, U+E004, added to `smufl`) on its ends: their
  baseline lies across the line's end, and the hooks curl over the start of the staves;
- each **sub-bracket** 0.25 further left (`SUB_BRACKET_GAP`): a thin line (`ItemKind::SubBracket`,
  0.16) and two square hooks (`ItemKind::SubBracketHook`) running right to the start line, across
  the bracket, as Dorico draws them by default; the line reaches half its thickness beyond the
  hooks, so the corners are square;
- the **brace** of an instrument inside a bracket stands `BRACE_GAP` left of the outermost column
  the row uses (the sub-brackets', if the row has any, else the brackets'): brackets stay against
  the staves, every bracket of a system at one x, and the brace moves out (G5 = A). An instrument
  outside every bracket keeps its brace next to the start line.

Like the joined barlines, each line is one item per staff, in that staff's list, so no item is
ever as tall as a system; the three new line kinds take their thickness from Bravura and
`orchestra-ui` draws them like any other line (no change there). They are drawn after the
distances, so a group never moves a staff. Their target is the group's ID, for selection later. A
change of the groups changes nothing in the cells and columns (the engraver's table says so): the
row reads the groups when it is placed.

**A bug fixed on the way.** The line at the row's start had one piece per space between staves,
so it stopped at the last staff's top line instead of crossing it (visible on the screenshot since
F2.20a2a2). The last staff now has its piece, down to its own bottom line.

**What it costs.** Benchmark `row` against `main`: +1.0 % on the normal reference score (1.51
million instructions) and +1.2 % on the full one (1.77 million, with its four groups), the rest
within the usual noise: the groups add a few items per row, and the hash map of `links` costs
about what the instrument search it replaces did.

**Who uses it.** The continuous scene puts its three instruments in a bracket (barlines joined)
and the violin and cello in a sub-bracket: the piano's brace stands left of both. It reads the
three tracks' IDs from the built document (`tracks()`, in score order) and adds the two groups
with the builder's `add_group`, so the scene goes through the same rules as a loaded file.

**Tests.** `tests/vertical.rs` gains six tests: a bracket's barlines, line and hooks (one piece per
staff, first bar only, the group as target); separate barlines joining only the piano, whose brace
moves left of the bracket; a sub-bracket left of its bracket, its square hooks, the brace left of
it; a brace outside every bracket staying next to the start line; the same distances with and
without groups; a one-staff score still showing its bracket. Never moving a grouped brace, or not
running the barlines through a bracket, each fails two of them.

#### The ink of a cell's columns (`cell`, `vertical`, F2.20a3c)

Since F2.20a2a2 the row measures how far apart its staves stand from a profile of their ink
(`vertical::profile`, above). Until F2.20a3c that profile read every item of the row, one by one,
with `Item::bounds`: profiled on 2026-12-10, it was about a fifth of placing a row, half of it in
`bounds` alone. Yet most of those items come from the cells, which S1 engraves once and the cache
keeps, while the row is placed again after every change and for every system the line breaking
tries. So now the cell sums its ink up once, and the row reads the sums (owner's choice A of
F2.20a3c; ADR-0056 R64).

**What the cell keeps.** Each rhythmic column (`cell::Column`) has a new field `ink: ColumnInk`:
one box above the top line and one below the bottom line, each an `Overhang` of three `i16` in item
units (1/256 of a staff space), relative to the column's x:

```rust
pub struct Overhang {
    pub left: i16,   // the box's left edge, from the column's x
    pub right: i16,  // its right edge
    pub reach: i16,  // above: the highest point (negative); below: the lowest (beyond 1 024)
}
pub struct ColumnInk {
    pub above: Overhang,
    pub below: Overhang,
}
```

`ColumnInk::NONE` is a column with nothing outside the staff (empty boxes reaching the staff's own
lines, so they change nothing); `ColumnInk::from_boxes` takes the boxes of a column's items and
follows the profile's own rule: an item between the two outer lines adds nothing, one leaving the
staff on one side widens that side's box only. `Draft::finish` calls `sum_up_ink` once the cell's
items are final.

Summing up costs S1 a pass over its items with `Item::bounds`, and a cell is cheap (about 2 600
instructions): the first version made the `cells` benchmark 18 % dearer. Three changes, with the
same result, brought that down (owner's option 3): the edges are kept in `f32` and rounded outwards
once per column instead of once per item; the roundings (`units_floor`, `units_ceil`) cast to an
integer and correct by one step instead of calling `f32::floor` and `f32::ceil`, which are calls
into the C library; and the beamed stems need no list of their own, since they are stems (only the
marks on their stem side do, a list empty and unallocated for most cells). A fourth try, rounding
`item::to_units` without `roundf`, gained nothing and was left out. Summing the ink while S1 draws
the items was weighed too: S1 keeps only a rough vertical extent there, so it would still need each
item's full box, and it would touch every drawing function for little. A column grows from 40 to 48 bytes (7 of the 40 were padding): the
memory test now measures 1 215 bytes per cell on the normal score and 1 166 on the heavy one, under
the ceiling of 1 250.

**What the cell leaves out.** Three kinds of items are not in the boxes, because the row handles
them itself:

- the marks on the stem side of beamed stems, which the row draws again once the beam's slope is
  known (the list comes from `beam::stem_mark_items`, moved out of `line` and now shared by the row
  and the cell, so the two can never disagree); the beamed stems themselves are stems, below;
- **stems and flags** (`cell::stands_alone`, with the new `Glyph::is_flag`). A first version put
  them in the boxes, and on the plain test score some staves stood up to 3 staff spaces farther
  apart than before: the far end of a stem is an eighth of a staff space wide, but inside a box its
  depth spread over the whole column (noteheads, ledger lines, accidentals, about 2 staff spaces).
  The row now counts each stem and flag on its own while it copies it, recognised by its kind:
  no lookup is kept in the cell, and the test costs almost nothing.

**What the row does.** `line::place_row` fills a `vertical::CellInk` while it copies the cells:
for each copied column, `add_column` moves its two boxes to the row's x; for each stem or flag,
`add_item` adds its exact box; and for each bar and staff, `set_copied` records which part of the
staff's list holds the items copied from the cell (everything the row adds afterwards is appended,
never put in between). `vertical::profile` then reads, for each staff, the boxes, and only the
items outside the copied ranges, one by one, as before (prefixes, beams, redrawn stems, tuplets,
ties, slurs with their peaks, dynamics, ottava lines, words).

```rust
// In place_row, for every column of every cell:
let base = column_base(cell, column, (columns, &column_x), (start, spacing_width));
cell_ink.add_column(s, x + to_spaces(to_units(base)), &column.ink);
```

The box moves by the column's x **rounded to a unit**: `Item::moved` rounds each item's x to a
unit, and since an item's x already is a whole number of units, every item of the column moves by
exactly that amount. A first version widened each box by one unit instead, for safety, and that
alone was enough to cross a profile column's edge now and then.

**What changes on the page.** A box is a little more cautious sideways than the items it stands
for, never less: a ledger line sticks out about 0.4 staff spaces beyond its notehead, and the box
carries the notehead's depth that far. Measured on the reference scores, cut into rows of six bars:
on the plain score 4 distances of 153 grew, by 0.4 to 1.0 staff spaces; on the full score 1, by
0.2; the others changed by less than 0.02 staff spaces.

**What it costs, what it saves.** Benchmarks against `main` (instructions): `row` −12.7 % on the
normal reference score and −1.9 % on the full one (where slurs and dynamics weigh most), `pages`
−8.1 %; `cells` +11.4 % (normal), +11.2 % (heavy), +8.0 % (full), so the full engraving +6–7.5 %
and the updates that engrave many cells again (a key or meter change) +6.5–7 %; one note's update
+1.2 %; breaking, re-breaking and columns unchanged. What a cell pays is about 16 instructions per
item, the price of looking at each item once in S1. An edit of one note gains (about +1 600
instructions on its cell, about −190 000 for each row placed again); opening a score pays (on the
normal score +3 million instructions in the cells, −1.7 million in the pages). The owner accepted
the regression (`Bench-regression: accepted`).

To make `place_row` fit clippy's hundred lines again, two of its pieces became functions of their
own: `column_base` (where a cell's column stands in its bar, a whole-bar rest centred) and
`draw_beams` (a cell's beams with their stems and stem-side marks).

**Tests.** `tests/cell_ink.rs` (2 tests): on every cell of the plain and full test scores, every
column's boxes hold the ink of every item they stand for, on the right side, and a column with no
ink outside the staff has no box (more than a thousand items leave the staff in each score, so the
check is not empty); and `ColumnInk::from_boxes` ignores an item inside the staff and opens only
the side an item leaves it on. Every earlier test passes unchanged, among them the distances of
`tests/vertical.rs` and the golden numbers.

#### Beams (`beam`)

Step F2.18c1. A beam's slope and every stem's length depend on where the stems finally stand, so
beams are drawn in the placement of a row of bars (`line`), not in the cell: the cell gives the
groups and default stems, `beam::draw` replaces those stems by stems that meet the beam. The rules
are ADR-0056 R10–R13: the beam follows the first-to-last direction with half the interval, at most
one staff space, and stays horizontal for a concave group; it is moved until every stem keeps
LilyPond's beamed length (3.26 / 3.5 / 3.6 staff spaces); secondary beams lie 0.75 staff spaces
apart (Bravura's thickness and gap); a lone stem at a level gets a beamlet pointing back, except on
the group's first stem.

A beam is one more `Item` kind, still 16 bytes: the item's last free byte holds the rise in 1/16
staff space, and the stems are computed from that **stored** rise, so they meet the drawn beam
exactly. Every stem
ends on the primary beam's **centre line**, inside the beam: ending it exactly on the outer edge
left a corner of the stem visible past a sloped beam once both were rounded to pixels (the owner
saw it on the continuous view). `ui::record_items` draws it as a filled parallelogram around its centre line, a path so
its sloped edges are anti-aliased:

```rust
Shape::Beam { length, rise } => { /* four corners, half the thickness above and below */ }
```

`tests/beams.rs` checks the rise and its cap, the concave rule, that every stem touches the beam
and keeps its minimum length, the second beam of sixteenths and the beamlet of a dotted rhythm;
two injected rule changes (no concave rule, beamlets pointing the other way) each fail a test.

#### The incremental engine (`engraver`)

Step F2.18b2a. An `Engraver` holds the engraving caches of one document (ADR-0056 EG1–EG3): every
cell keyed by (`StaffId`, `BarId`), every bar's columns keyed by `BarId`, in ID-keyed hash maps,
so inserting a bar shifts nothing. `Engraver::new` engraves everything once; after each command,
undo or redo, `apply` takes the editor's `ChangeSet` and recomputes only what the change reaches:

```rust
let mut engraver = Engraver::new(editor.document(), Options::default());
let change = editor.execute(&command)?;
let update = engraver.apply(editor.document(), &change);
// update.cells, update.columns: the work done; update.changed_bars: what S4 must draw again;
// update.widths_from: where line breaking must start again (F2.20).
```

A changed (voice, bar) cell recomputes that bar's cells on every staff of the voice's instrument,
then its columns. A clef or key change walks forward from its bar and stops as soon as the next
cell's context is unchanged (the early cutoff): a clef at bar 10 with another one at bar 60
recomputes exactly 50 cells of one staff. Since F2.18b2b the early cutoff only applies **after the
change's reach** (the bars up to the next change of the same kind; see the oracle below for why),
and a meter change compares the beat layout kept per bar instead of walking. Bars inserted or removed are engraved or dropped and
contexts are checked after them. A removed or moved clef or key change is named by ID alone in
the `ChangeSet`, so the engraver keeps an **index of what it drew** (the bar of every clef and
key change) to find the old place; without it a removed key change would force a walk from the
first bar. A change of the staves or of the options engraves everything again.

The work is split into small steps over a `Plan` (per staff: the bars to engrave again and the
first bar to check): `follow_bars`, `mark_cells`, `mark_marks`, `walk`, `update_columns`.
`update.contexts` counts the contexts compared by the early cutoff: the tests use it to prove that
a walk really stops (one note: at most one comparison, for the bar after it).
`tests/engine.rs` runs a note, a clef walk, a key change and bars inserted and deleted through the
real editor, each followed by undo and redo, and after every step compares the caches with a fresh
engraving, cell by cell; three injected bugs (clef changes ignored, no early cutoff, the index not
used) each fail a test. The continuous screenshot now uses the engine and is identical, bit for
bit, to the image built cell by cell.

**Compaction (decision E1).** A `Column` is 40 bytes (was 64: the shortest duration is derived from
the spans, the item range is `Range<u32>`), a `Span` 24 bytes (was 32: it holds its column's index
instead of repeating the offset). Memory per cell fell from about 1 340–1 400 to **1 148–1 203
bytes** (about 34 MB for the heavy score), and the memory test's ceiling to 1 300 bytes.

#### The property-based oracle (`tests/oracle.rs`)

Step F2.18b2b (ADR-0056 EG13). For **any** sequence of commands, undos and redos, the engine's
caches updated from the editor's `ChangeSet`s must equal a fresh engraving, cell by cell and bar
by bar. Each step is three random numbers `(op, a, b)` turned into a command built on the
document as it is now, or an undo or a redo:

| Ops | What they exercise |
|---|---|
| enter, delete, pitch, value, staff, tie | the cells of one bar, cross-staff notes, accidentals carried by ties |
| clef added or removed, a staff's initial clef | a staff's walk |
| key added (at the start or in the middle of a bar) or removed, an instrument's own key, the initial key | every staff's walk, keys hidden by an override |
| meter changed in both modes (simple, compound, additive, a section regrouped), one bar regrouped, irregular bars (pickups aligned at either end, longer bars, free bars) | the beat layout |
| bars inserted and deleted | the caches following IDs |

Refused commands are skipped, and the test fails if fewer than half of all the commands were
accepted, so a generator of refusals cannot pass (about 84% are accepted). The starting document
is small (eight bars, a piano and a B♭ clarinet, so that the written key differs from the concert
key) so that the full comparison after every step stays cheap; every case also picks written or
concert pitch. `proptest` runs 64 cases of up to 19 steps (`PROPTEST_CASES=5000` runs more by
hand: about 7 seconds in release), shrinks a failure and saves its seed in
`tests/oracle.proptest-regressions`. A seed only replays the same case while the generator stays
the same, so every bug found is **also** a fixed test at the end of `tests/engine.rs`.

It found three real bugs, each shrunk to a few commands and fixed with the owner's choices:

1. **The meter changed from 3/4 to 6/8 in "rewrite" mode.** The bar keeps its length, so no note
   moves and no cell is reported; every context (clef, key, bar length, carried accidentals) was
   equal, so the engine stopped, but the beams follow the beats, which had moved. The fix: the
   engine keeps, **once per bar** (the owner chose this over a copy in every cell: 72 bytes a bar
   instead of 56 more per cell), the bar's length and its `BeatCounting` (a new reading of
   `core-time`'s meter map); after a meter edit it compares every bar from there and engraves
   again the bars that differ, on every staff. Every bar, with no early stop: a bar's own
   grouping can hide a section's change in that bar and not in the next.
2. **A staff's initial clef** (`SetInitial(Clef)`) was not followed at all: one missing case in
   `mark_marks`.
3. **The early cutoff stopped too soon.** It assumed that an unchanged context means nothing
   further on changes. Not so: an instrument showing its own key (an override) hides a new
   initial key until it follows the score's key again, and a key change in the middle of a bar
   leaves that bar's context (read at its start) unchanged while changing the next one. The fix
   (the owner's choice, a precision of ADR-0056 EG2): every clef and key change has a **reach**,
   the bars where it can be in force, up to the next change of the same kind on the same staff,
   instrument or score (one bar more, for a change in the middle of a bar). Inside the reach every
   context is compared; after it, the early cutoff works as before. The extra work is one
   comparison per hidden bar:

```rust
} else if b + 1 < reach {
    // Inside a change's reach: an unchanged context here proves nothing about the
    // next bar (the change may be hidden here only), so compare that one too.
    b += 1;
} else if b >= last_pending {
    // Early cutoff: the context is unchanged, past every reach, and nothing later
    // is pending.
    break;
}
```

Turning the reach off makes the two fixed tests of bug 3 and the oracle fail, which shows that
they really guard it.

Since F2.19c1 the oracle also adds and removes dynamics and hairpins (op 25), and the check places
every bar in rows of three from both engines and compares the rows item for item: what the row
draws (beams, ties, slurs, tuplets, dynamics, hairpins) is now covered too. 2 000 cases in
release: 12 571 commands accepted out of 14 413, no difference.

#### Measures: memory, numbers on three platforms, benchmarks

Step F2.18c2. Three checks keep the engraving honest as it grows:

- **Memory per cell** (`tests/memory.rs`): the plain reference scores are engraved from scratch
  and the live heap their caches hold is measured with `orchestra-test-support`'s counter.
  Measured: about **1.4 KB per cell** (1 397 bytes on the normal score, 1 340 on the heavy one,
  about 40 MB for its 30 000 cells; the prototype held 3.5 KB). Items take 352 bytes, columns
  365, event spans 221, the cell itself 176. `cell::engrave` gives back the room its vectors kept
  while growing (`shrink_to_fit`), which saved about 250 bytes per cell. The test fails above a
  ceiling per cell.
- **The same numbers everywhere** (`tests/golden.rs`): a fixed four-bar document (accidentals, a
  chord with a second, a rest, a dotted rhythm, beamed eighths and sixteenths, a tie, a clef
  change) is engraved through cells, columns and the row with its beams, and every item is
  written as one line of text, compared byte for byte with `tests/golden/row.txt`. CI runs it on
  Linux, Windows and macOS (ADR-0056 EG8). After an intended change of a rule the file is
  rewritten with `cargo test -p orchestra-notation-layout --test golden -- --ignored`, and the
  pull request's diff shows every item that moved:

```text
bar x 0.0 width 22.678001
  glyph gClef at 0.5 3.0 target 0
  glyph noteheadBlack at 10.7578125 1.5 target 11
  Stem length 3.3320313 at 10.816406 1.6679688 target 10
```

- **Instruction counts** (`benches/layout.rs`, Gungraun): ten bars of cells on the normal and the
  heavy score, a hundred columns, a row of ten bars with its beams, the whole score engraved
  from scratch, and (F2.18b2b) the engine's `apply` after one command (`update`: a note, a clef,
  a key change, a meter change; see below); `cargo xtask bench` compares them with `main`
  (ADR-0017). The shared helper
  `tests/common/engrave.rs` (engrave every cell and column of a document) is included by the
  tests and the benchmark with `#[path]`. Every case **returns its inputs** with its result, so
  that dropping them happens outside the measured region: a first run dropped the document and
  the cells of the whole score inside it, which was 70 % of the heavy score's count (found in its
  Callgrind profile). Measured on 2026-12-03 (about one instruction per nanosecond, the rule of
  F1.16c): a cell 27 000 instructions on the normal score and 31 000 on the heavy one (≈ 0.03 ms),
  a column 150 000 (≈ 0.15 ms, the comparisons of exact durations dominate), a row of ten bars
  with beams 0.79 million (≈ 0.8 ms), the whole normal score 41 million (≈ 41 ms against the 1 s
  opening budget), the whole heavy score 1.3 billion (≈ 1.3 s, the stress case). Re-engraving after
  one note (a cell, a column, the bars in view) stays around a millisecond, far under 16 ms.
  The engine's `update`, measured on 2026-12-04: one note 0.13 million instructions on the normal
  score and 0.71 million on the heavy one (≈ 0.1–0.7 ms; on the heavy score the bar's column
  holds 30 staves, and `apply` rebuilds a map of the bar positions, O(bars)); a clef from bar 40
  of one staff 11.4 million (60 cells and 60 columns, ≈ 11 ms); a key change ten bars from the
  end 5.9 million normal, 12.1 million heavy (300 cells and 10 columns of 30 staves); 8/8 from
  bar 40 up to the next meter change 7.9 million (200 cells, 20 columns). Columns dominate the
  bigger edits (≈ 150 000 instructions each): the optimisation noted for F2.23.

#### Systems and pages (`breaking`, `page`, F2.20a3a)

Step F2.20a3a brings the **page view** of ADR-0056 EG10: the bars broken into systems (S3), each
system placed at its own force so that it is exactly as wide as the line, the systems stacked on
pages. Decisions P1–P9 were approved by the owner on 2026-12-09; the rules are ADR-0056 R58–R63.

**A bar's measures.** A system of bars `i..=j` is as wide as the sum of each bar's spacing width
under the system's force (`BarColumns::width`, piecewise linear) plus parts that do not depend on
the force. `line::bar_metrics` measures those once per bar, by drawing into scratch lists with the
same functions the row uses, so the breaking and the placed systems agree by construction:

```rust
pub struct BarMetrics {
    pub line_start: f32, // spacing start when the bar starts a system (full prefix)
    pub inside: f32,     // spacing start inside a system (its own changes, or the lead)
    pub barline: f32,    // width after the spacing inside a system
    pub at_break: f32,   // width after the spacing before a line break (courtesy signs)
}
```

Measuring was 97 % of breaking the heavy score at first: two shortcuts (a bar without changes at
its start has no prefix inside a system, and announces nothing before a break; a barline is as
wide on every staff) took the opening of the heavy score from 177 to 73 million instructions.

**The force, solved exactly.** The width of a system is convex and piecewise linear in the force.
`breaking::solve` starts at the highest threshold of its bars, where every spring stretches and the
width is a straight line, and if the root is lower it follows Newton's method **from the right
with the left derivative** (`BarColumns::stretch_below`): the tangent of a convex function lies
under it, so each step lands at or right of the root and either reaches the root's piece or
crosses a threshold. Two or three steps, only `+ − × ÷` (EG8); the prototype's bisection is gone. `solve` and
`line::close_at_break` are private: the public documentation names them in plain code, never as
links, so `cargo doc` raises no warning for them.

**The best breaks (P1, P2, P3).** Each system costs the square of its force's distance from 1
(compression weighted twice), plus a penalty of 0.1 per system; a run that does not fit at its
minimum widths is not allowed unless it is one bar. The last system is stretched only when it is
more than half full (Dorico's default). The breaks minimise the total, like LilyPond's optimal
breaker: a dynamic programme **from the end**, each entry the least cost from a bar to the end
and the number of bars of its first system:

```rust
let breaker = Breaker::new(&doc, &engraver, BreakSetting { line_width, gaps });
for system in breaker.systems() {
    // system.first, system.bars, system.force, system.ends_at_break
}
```

**After an edit (EG5).** An entry depends only on the bars after it. When bars `e₀..=e₁` change,
every entry after `e₁` is still right and the systems before the one holding `e₀` stay; so
`Breaker::apply` solves again only from `e₁` down to the first bar of that system, then follows
the kept entries, which meet the old breaks again by themselves. The entries before that bar may
be stale: the breaker keeps `valid_from` and computes them only when a later edit needs them, or
in `Breaker::reoptimise`, the explicit full re-optimisation. Entries store a **count** of bars,
not an index, so bars inserted before an entry move it without recomputing it. What is measured
again: the changed bars and the bar before each (its barline and courtesy signs read the next
bar), the inserted run, every bar from `meter_from`, everything after a change of the form, and
around clef and key marks touched, where they were and where they are. The engraver's `Update`
gives the positions (`changed_at`) and the bars whose columns really changed (`widths_changed`):
a pitch moved within the same rhythm moves no break.

**Courtesy signs and system starts (P4).** `line::place_row` takes a `RowSetting` whose
`ends_system` makes the row a system ending at a break: the barline a break shows (a start repeat
moves to the next system), a small change clef before it, the key (with its naturals) and the time
signature after it (Gould). The time signature no longer repeats at every system's start, only at
the first bar and at changes; `place` is `place_row` without a break, as before.

**Pages (P5, P6).** `page::PageGeometry` holds the page in millimetres (default A4, 15 mm margins,
7 mm staves) and converts to staff spaces. `PageView` holds the breaker, every system placed and
the pages: systems fill each page from the top margin, 4 staff spaces of ink apart; a full enough
page (60 %) that is not the last shares the room left between its systems; a system taller than
the page stands alone, marked `overflow`. After an edit a placed system is reused when its bars,
force and ending are the same and the edit did not touch it (its bars or their neighbours, every
system from a meter change on; since F2.20a4 the systems an S4 object such as a slur covers, read
from the index of drawn objects below).

**Tests and measures.** `tests/systems.rs` checks exact widths, optimality against an independent
forward programme, local updates against a fresh breaking, courtesy signs and pages. The oracle
(`tests/oracle.rs`) keeps a page view on a narrow page and compares, after every step, the
measures, the kept optima, the systems and every placed system with fresh ones: on 6 000 cases it
found three gaps of the first version (a key equal to the key in force changes no cell but the
barline before it; a key mark changes the naturals of every later key change; a meter change
touches placed systems) and a bug of the engine already on `main` (bars inserted next to a tuplet
across a barline: the neighbour's tuplet is now engraved again). Benchmarks: breaking the normal
score 2.8 million instructions, the heavy one 73 million; **one note re-broken 0.05 million on the
normal score and 0.15 million on the heavy one** (≈ 0.15 ms, EG5's target is 1 ms); the page view of
the normal score opened, every system placed, 23 million. The screenshot `engraving-pages` shows
the demonstration document on its first page.

**Forced breaks (F2.20a3b, ADR-0059 BR7).** A forced break of the document before bar `f` is a
fixed point: no system holds both `f − 1` and `f`. The programme is the same; the runs tried from a
bar stop before the first forced break after it (`segment_end`, a binary search in the sorted
positions the breaker reads from the document at every update). The system before a forced break
is justified like any other; `System::starts_page` marks a system after a page break, and the page
view starts a new page with it. After an edit, a break set, changed or removed before `f` counts as
a change of the widths of `f − 1` and `f`, so the update runs from the system holding `f − 1` and
the systems before it stay (EG5); a break changes no drawing inside a system, so it does not make
every placed system "touched". `tests/systems.rs` checks that a system starts at every forced
break, that the breaks between them are still optimal (the forward programme skips the runs that
cross a forced break; the optimality test on the full score, which now has forced breaks, does the
same), that the systems before the breaks are as wide as the line, that page breaks
open pages, and that breaks set, moved and removed follow a fresh breaking; the oracle draws break
commands too (`op` 27). Setting a break before bar 500 of the heavy score costs 32 000
instructions (`rebreaking/break_heavy`, ≈ 0.03 ms). The demonstration document has a forced break
before bar 9, so `engraving-pages` shows a system ending with the courtesy key of D major and the
cello's courtesy tenor clef.

#### The index of drawn objects (`drawn`, F2.20a4)

Step F2.20a4 (ADR-0056 EG3 and R65). Slurs, dynamics, hairpins, ottava lines and tempo marks live
in the document, outside every cell: S4 draws them when it places a row. When one of them is
added, changed or removed, the page view must place again the systems that show it, where it was
and where it is now. But the `ChangeSet` names a removed object by its ID alone, and the document
no longer knows where it was. Until F2.20a4 the page view played safe and placed **every** system
again: one dynamic cost all 29 systems of the normal score (about 7 ms) and all 343 of the heavy
one (about a quarter of a second).

The `Engraver` now owns a `DrawnIndex` (`src/drawn.rs`), built with the caches and kept in step by
`Engraver::apply` (the table at the top of `engraver.rs` lists it next to the other `ChangeSet`
entries):

```rust
pub struct DrawnIndex {
    slurs: IdMap<SlurId, SlurPlace>,            // instrument + bars of the two events
    slurs_at: IdMap<BarId, Vec<SlurId>>,        // per bar: the slurs starting or ending there
    dynamics: IdMap<DynamicId, BarId>,
    hairpins: IdMap<HairpinId, (BarId, BarId)>,
    ottavas: IdMap<OttavaId, (BarId, BarId)>,
    tempo_marks: IdMap<TempoMarkId, BarId>,
}
```

How it follows an edit (`DrawnIndex::apply`):

- a slur named by the `ChangeSet` is looked up in the model by ID (`Document::slur`) and updated
  alone: the old place comes out of the index, the new one out of the document;
- an event inserted or replaced may have **moved to another bar keeping its ID**
  (`EventChange::Move`): the slurs on it change bars without being named, so they are checked too
  (`Document::slurs_at`, one hash lookup per event);
- dynamics, hairpins, ottava lines and tempo marks have no lookup by ID in the model (their lists
  are sorted by position): a kind with a change is read again whole, a few instructions per
  object; a kind without changes costs nothing, so an ordinary note pays nothing (a small `Kinds`
  struct records, while the `ChangeSet` is read once, which of the four kinds changed).

`apply` returns the spans (first bar, last bar) of every changed object, before and after. The
engraver turns them into positions in the new bar order, `Update::drawn_spans`; a bar removed by
the same change stands at the first moved position. In the page view, `Touched` places again every
system overlapping a span, **the whole span**: a slur crossing a whole system is part of it too.
The form, the instrument groups and a staff's first clef still touch everything (rare edits that
change the look of the whole score).

The same index answers a row's question about slurs (D10 of F2.19c1). `RowSetting` has a new field
`drawn: Option<&DrawnIndex>`: the page view passes `Some(engraver.drawn())`, and `slur::draw_row`
reads only the slurs listed under the row's bars (`DrawnIndex::slurs_in`), each found in its
instrument's list by binary search. With `None` (a row placed alone, as `line::place` does) it
reads every slur as before. The two ways draw the same slurs in the same order.

**Tests.** The oracle gained two kinds of step: slurs (added from an event to one of the next six
of its voice, removed, or the event under one moved to another bar: op 28) and tempo marks (added
or removed: op 29). After every step it checks that the kept index equals one built afresh, and it
compares every placed system with a fresh placement that reads **every** slur (`drawn: None`).
Three injected bugs each fail it quickly: spans ignored by `Touched`, moved events not followed,
the slurs of the index dropped from the row. `tests/systems.rs` checks that adding a dynamic in bar
30 of the normal score, then undoing it, places exactly one system each time.

**Measures.** The new benchmark `layout/repaging` adds a dynamic and updates the page view:
**0.68 million instructions on the normal score** (bar 50) and **2.0 million on the heavy one**
(bar 500), one system placed again each time; before, the same edit placed again 29 and 343
systems (about 6.9 ms and 253 ms on the development machine). Nothing else moved by more than
0.7 % (`row` +0.7 % and +0.4 %, `pages` +0.5 %: the `Option` passed down and, in the page view,
the slurs looked up per row).

#### The document's spacing in the engraving (`column`, `engraver`, F2.20b2)

Step F2.20b2 makes the engraver read the spacing that F2.20b1 put in the document (ADR-0060 and
its precision of SP8, the owner's choices Z1–Z4). The three global values and the bars' factors
reach the columns in two different ways, because they do different things to the springs.

**The density and a bar's factor are a force.** Both multiply every spring's length per unit of
force (`inv`) by the same number `k`, their product (`column::scale_of`: 100 × 100 hundredths
give exactly 1.0, the extremes 0.25 and 4.0). Scaling every `inv` of a bar by `k` changes none of
its minimum lengths: a rod over one spring does not read `inv`, and a rod over a chain is met by
the force `rod / Σ k·inv`, which gives each spring `k·inv · rod / Σ k·inv`, the same as before. So
the scaled bar under force F is *exactly* the unscaled bar under force k·F. `BarColumns` keeps its
springs as they were built and one more number, its `scale`, which every reading applies to the
force:

```rust
pub fn width(&self, force: f32) -> f32 {
    // The scaled bar under `force` is the unscaled bar under `force · scale`.
    let force = force * self.scale;
    let m = self.thresholds.partition_point(|t| *t <= force);
    // ... lead + force · (inv of the stretched springs) + (min of the others), as before
}
```

`stretch_below` and `stretch_total` multiply their slope by the scale, `last_threshold` divides
by it, `column_x` scales the force. `set_scale` changes nothing else and refuses a scale that is
not positive and finite (the readings divide by it). The alternative (option A) was to multiply
the springs when the columns are built: the same widths, but a passage of 300 bars would build
300 columns again from their cells, and a factor set and taken away would leave rounding behind.
With the scale, a factor costs O(1) per bar and touches no cell.

**The contrast and the padding change the shape.** The contrast is Gourlay's `a` inside
`space(d)`, the padding is in every rod: neither is a force. They travel as a small
`SpacingRule { contrast, padding }`, built from the document's `Spacing` with `SpacingRule::of`,
and `BarColumns::build` takes it:

```rust
let rule = SpacingRule::of(doc.spacing());          // 70 → 0.7, 45 → 0.45
let mut columns = BarColumns::build(&cells, bar_length, rule);
let _ = columns.set_scale(scale_of(doc.spacing().density(), factor_of_the_bar));
```

The constants `SPACING_A` and `PADDING` are gone: the defaults live once, in `Spacing::DEFAULT`.
Each value is a whole number of hundredths divided by 100, a correctly rounded division of two
exact numbers, so the default gives exactly the bits of the old 0.7 and 0.45 on every platform
and the golden numbers of F2.18c2 did not move.

**What the engine recomputes.** `Engraver` now keeps the spacing it last saw and its rule.
After every change, `follow_spacing` compares the document's spacing with it (one comparison,
no search of the `ChangeSet`) and reads the `ObjectRef::BarSpacing(bar)` entries of the change:

| Change | Work |
|---|---|
| a bar's factor (one bar or a passage, its undo and redo) | those bars rescaled, if still there |
| the density | every bar rescaled |
| the contrast or the padding | every bar's columns built again from the cached cells, no cell engraved |

`update_columns` merges the bars to build again (from the cells, or all of them after a new rule)
with the bars to rescale, in order. A rescaled bar whose scale really changed counts in the new
`Update::rescaled` and goes into `changed_bars`, `changed_at` and `widths_changed` like a bar
whose cells changed. The breaking then solves again from the first of them, and the page view
places again only their systems and those the breaking moved: `ObjectRef::Spacing` and
`ObjectRef::BarSpacing` left the list of edits that placed every system again. Force 1 stays the
natural spacing **at the chosen density** (Z4): the breaking's cost and the last system's natural
spacing read the scaled widths, so a looser density simply needs more systems.

**Tests.** `tests/spacing.rs` (6 cases): the defaults give exactly the old bits; on 24 bars of
the normal score, every scale from 0.25 to 4 gives the unscaled width, column positions and
slopes at the scaled force, and the same minimum width (a tighter bar never lets notes collide);
a factor on four bars rescales exactly those four, engraves no cell and builds no column, and
undo and redo do the same; the density rescales every bar, the contrast and the padding build
every bar's columns, and after each step the caches equal a fresh engraving; densities from 60 to
200 need a growing number of systems; a factor on two bars of the page view places again fewer
than half the systems, each equal to a fresh placement, every justified system as wide as the
line. The oracle (`tests/oracle.rs`) draws the spacing too (op 30): the global spacing among
three values of each, and a factor or none on a passage of one to four bars; 15 000 cases passed
by hand.

**Measures.** The new cases of `layout/update`, `layout/rebreaking` and `layout/repaging`
(instructions, about one per nanosecond on the reference laptop):

| Edit | Engine (`update`) | Breaking (`rebreaking`) | Page view (`repaging`) |
|---|---|---|---|
| factor 0.60 on 16 bars, normal score (bar 40) | 0.020 million | | 3.8 million |
| factor 0.60 on 16 bars, heavy score (bar 500) | 0.080 million | 1.2 million | 11.7 million |
| density 1.50, heavy score | 0.25 million | 73 million (the whole score broken again) | |
| contrast 0.90, normal score | 15.9 million | | |
| contrast 0.90, heavy score | 543 million | | |

A passage's factor costs the engine almost nothing (16 bars rescaled); the time goes to the
breaking, which solves again from the passage's system, and to the systems placed again. A new
density rescales every bar for a quarter of a million instructions, then breaks the whole score
again, as much as opening it (`breaking heavy`, 72 million). The contrast and the padding build
every column of the score again: about half a second on the heavy score, the price of a rare
global edit (noted for F2.23). No existing benchmark moved by more than 1 % (`breaking normal`
+0.5 %: one multiplication more in every width).

#### Lazy systems (`page`, `line`, `vertical`, F2.21b)

Step F2.21b writes out ADR-0056 EG6 (rules R66–R69, the owner's choices L1–L7 of 2026-12-13): the
page view can **place a system only when it is asked to**. Until now `PageView` placed every
system when it opened and every touched system after an edit, so opening the heavy reference score
in the window cost almost two billion instructions, about a third of them in placing 343 systems
nobody was looking at.

**Two constructors.** `PageView::new` is the eager view of F2.20a3a, kept for the tests, the
benchmarks and the specimen. `PageView::new_lazy` breaks the score and stacks the pages without
placing anything: every `PlacedSystem` **waits**, with `row: None` and an **estimated** `ink`. A
lazy view places on request:

```rust
let mut view = PageView::new_lazy(&doc, &engraver, &mut words, geometry, gaps);
let placed = view.place(&doc, &engraver, &mut words, 3..7);       // these, if they wait
let more = view.place_pending(&doc, &engraver, &mut words, 5, 300); // near 5, up to 300 cells
assert!(view.systems()[5].is_placed());
```

`place_pending` walks outwards from the system it is given (5, 6, 4, 7, 3…) and stops once the
systems it placed show the budget's number of cells (bars times staves), at least one system. Both
calls stack the pages again once at the end. After an edit, `apply` leaves every touched system
waiting (`PageUpdate::waiting`) instead of placing it; a touched system whose bars are the same
**keeps the height it had**, so an edit out of sight moves nothing until the system is placed
again (R68).

**The estimate (R67).** `line::estimate_row` gathers what the real row's vertical profile reads
from the cells and nothing more: the box of ink above and below each rhythmic column (F2.20a3c's
`ColumnInk`) at its x under the system's force, and the stems and flags one by one. The bars are
laid end to end at their spacing widths: the prefixes are left out, but every staff of a bar moves
alike, so two staves still face each other column by column. `vertical::estimate` then spaces the
staves by the very rule of the real row and returns the extent:

```rust
let facing = |low: f32, high: f32| (low - STAFF_HEIGHT) - high + INK_MARGIN;
// `need`: the greatest of facing(lowest_previous, 0.0) and, for each box above this staff,
// facing(the lowest ink of the previous staff over the box's columns, the box's reach).
top += STAFF_HEIGHT + need.max(least);
```

The real row compares the two staves column by column. The estimate reaches the same number from the
boxes (since F2.22e3a): the greatest distance is needed either where the previous staff hangs lowest,
or under one of this staff's boxes, so one profile per staff is enough instead of two and a
comparison of every column. A property test in `vertical.rs` checks it against the comparison by
columns, to the last bit.

What the row draws itself (beams, slurs, ties, dynamics, hairpins, ottava lines, words, tuplet
brackets) is not there, so the estimate is a little short in almost every system. Measured on the
reference scores: 2–3 % on average on the plain ones, 4–7 % on the full ones, 15 % at worst.

**Tests and measures.** `tests/lazy.rs`: a lazy view places nothing and its estimates stay within
20 % of every real height (10 % on average); placed in full it equals the eager view, systems and
pages; `place` places only the waiting systems it is given; `place_pending` goes outwards and keeps
to its budget; an edit out of sight leaves its system waiting with its old height, and once placed
it equals the eager view's. The oracle (`tests/oracle.rs`) now follows a lazy view through the same
random edits, places one system after each step, and checks that a fully placed copy equals the
eager view (1 500 cases passed by hand). The new benchmark `layout/lazy_pages` opens the lazy view:
7.7 million instructions on the normal score, **215 million on the heavy one**, against 566
million for `pages`, which places every system (the estimates cost about 144 million of the 215,
the breaking 73). Reserving the boxes' vectors at once and reading each staff's extremes from its
boxes took the estimate from 175 to 144 million.

#### The names of the instruments (`names`, `page`, `breaking`, F2.22e3a)

`src/names.rs` (step F2.22e3a, ADR-0068, the owner's choices AC1–AC7 of 2026-12-29) prints the names
of the instruments left of the systems: the **full name** before the first, the **abbreviation** before
the others. Both are texts of the document (`Instrument::name()`, `Instrument::abbreviation()`);
nothing is derived from the instrument's kind, because it would change with the interface's language.

```rust
let names = Names::new(doc, engraver.staves(), words, geometry.line_width());
names.first().indent();                       // how far the first system moves right
names.of_system(system.first).draw(&mut row); // adds the letters, moves the bars
```

**The rules.** One instrument shows no name. A set of names (the full ones, the short ones) indents its
systems by its widest name plus the gap (`NAME_GAP`), the brackets and the braces; a set without text
does not indent at all, and the brackets hang in the margin as before. A name wider than a quarter of
the line (`NAME_LIMIT`) goes on in further lines, broken between words; a single word wider than that is
cut between two letters, so a pasted text can never push the music off the page. The names are aligned
on the right and centred on the height of the instrument's staves.

**The letters.** They are items of the row's first bar, of a kind of their own (`ItemKind::NameGlyph`):
like the score's words, but in the upright face, `FaceId::SourceSerifRegular`, which the program now
carries. That face has no ♭, ♮ or ♯, and "Clarinet in B♭" is an ordinary name: those three characters
are drawn with Bravura's small accidentals, placed on the line as letters are.

**Why the bars move, and nothing else.** `RowNames::draw` adds the indentation to the `x` of every bar
of the placed row. Everything that reads a row (drawing, clicks, the selection, the caret) already
goes through that `x`, so none of it had to change.

**Two widths for the breaking.** `BreakSetting` has `line_width` and `first_width`. Only the system that
starts at bar 0 is the first, so only the optimum kept for bar 0 depends on `first_width`: changing a
full name solves that one entry again, changing the widest short name all of them. One trap: when
bars are inserted or removed at the very start, the entry of the old or new bar 0 was solved with the
other width, so `follow_bars` marks it stale.

**After a change.** `ChangeSet::names_changed()` says that a name changed; the page view lays the names
out again for that, for a track that came or went and for a group (whose brackets push the names). It
then compares the new sets with the old ones: another full name places the first system again, another
short one every system, and only another width breaks lines again. A brace is wider the taller it is, and its
height is known only once the row is placed: 1 staff space is kept for it, and a wider one moves the names
of its own system left by the difference.

**What it costs the other edits.** The names first made every frame and many edits dearer, for two
reasons. `score::record_text` read every item twice, once per face: now one pass, looking at each
item's kind alone, finds which faces a list has, and a face without letters costs nothing more. And a
narrower first system moves the other breaks more often: in the heavy score, emptying two bars near
the start changes 29 systems instead of 1. Those breaks are right (the same as breaking the score
from nothing), so it is the estimate of a system out of sight that became cheaper (R67 above).

**Cost** (`benches/layout.rs`, `renaming`: the worst case, a wider short name that breaks the whole score
again, lazy view, instructions, normal / heavy): 4.0 / 108 million. Laying out the names when a score opens costs
about 0.25 million, mostly the first use of the face; each word is shaped once.

**Tests.** `tests/names.rs` (8 cases): which name before which system, right alignment and margins; one
instrument, no text; the centre of one and two staves; long names and an endless word; the flat; the
bracket; what a renaming places again, and undo like a fresh view; the constants against the font. The
oracle renames too (op 32) and compares names, widths and systems with fresh ones after every step.

#### The bar numbers (`numbers`, `page`, F2.22b3)

`src/numbers.rs` (ADR-0066 AH13) draws, above the first staff at the left end of each system, the number of its first
bar: the document's own (`Document::bar_label`), "8a" in a lettered volta included. The first system shows none unless
the numbering restarts there; neither does a system whose first bar is not counted. The number is drawn after
everything else, above whatever stands there: the clef, an ottava's line, a high note.

**Bars put in or deleted** change the numbers after them and nothing else. Placing all those systems again for a digit
would cost as much as opening the page, so a kept system only gets its number written again:

```rust
if touched.numbers && kept.renumber(numbers::of_system(doc, system.first, *bar), words) {
    out.renumbered.push(placed.len()); // recorded again, not placed again
}
```

A system waiting to be placed leaves room for a number over a treble clef. `PlacedSystem::fullness` lists the bars that
are fuller or shorter than their meter, for the view to mark.

**Tests.** The oracle, `systems.rs` and `spacing.rs` compare every system with a fresh one, number and marks included.

#### Stem directions chosen by the user (`cell`, `cell::grace`, `engraver`, F2.22c2b)

The cell reads the document's choice for every chord while it gathers its events
(`Gathered::forced`, `Some(true)` for up). `directions()` applies it before everything else: a
chord with a choice takes it, whatever its voice says; a **beam group** takes the direction of its
first member with a choice (`first_forced`), so forcing the first eighth of four turns the whole
group and its beam. A **grace group** does the same (its first forced grace chord, else up as
before). Grace stems down are new: the stem hangs from the highest note at the `stemDownNW` anchor,
the flag is `flag8thDown` at `stemDownSW`, and the slash of an acciaccatura is the new glyph
`graceNoteSlashStemDown` (added to the SMuFL table, regenerated by the ignored test).

**What X needs: the direction drawn.** The window flips what the user sees, which only the engraver
knows. `Engraver::drawn_stems(doc, events)` answers for chords (rests and unknown events left out),
in the order asked, deduplicated:

```rust
let drawn: Vec<(EventId, StemDirection)> = engraver.drawn_stems(doc, &[chord]);
```

It does not keep directions in the cells: for each `(staff, bar)` asked it calls
`cell::drawn_stems`, which gathers the cell's events again and runs the same `directions()` and the
grace rule (O(events of the cell)). X is rare and the cells are many; memory in every cell for it
would be a bad trade (ADR-0067 ST5).

**Incremental.** A stem edit marks one cell; `page.rs` lists `ObjectRef::Stem` with the other edits
that the cells already cover, so the systems are not placed again from scratch.
`tests/stems.rs` (6 cases): a forced chord, a beam group decided by its first forced member, a
voice's direction overridden, a grace stem down with its glyphs, `drawn_stems` with rests, unknown
events and duplicates, and the incremental engraver equal to a new one after a choice and its undo.

#### What a point of a system touches (`hit`, F2.21c2a)

**What it is** (ADR-0063 SL1). The notation view turns a click into a point of a placed row, in
staff spaces from the row's start and from its first staff's top line, and asks
`hit::hit(row, x, y, tolerance)` what is there. The answer, `RowHit`, has three parts:

- **the bar**: the first bar whose right edge is right of the point, found with `partition_point`
  (bars are sorted by x); left of the row it is the first, right of it the last;
- **the staff**: the nearest one. The boundary after a staff is half way between its bottom line
  (`top + 4`) and the next staff's top line, so every point of the system belongs to exactly one
  staff, the space above the first and below the last included;
- **the object** (`target`): the model ID of the item nearest to the point, within `tolerance`.

**Choosing the object.** Every item that carries an ID is measured with its ink box
(`Item::bounds`, moved into the row by its bar's x and its staff's top). The distance is the
Chebyshev distance from the point to the box, zero inside, so the box grown by the tolerance is
exactly what counts as hit. Several items are often at the same distance (a notehead inside the box
of the slur over it), so the comparison goes on with two more keys:

```rust
let better = best.is_none_or(|(d, k, a, _)| (distance, rank, area) <= (d, k, a));
```

The **rank** is 0 for a symbol (a glyph, upright or turned, or a glyph of the score's words) and 1
for a line or a curve: the user aims at the symbol, while stems, ledger lines, beams, slurs and
hairpins run through and around symbols. The rule came from a failing test: a ledger line is
thinner than its notehead, so with the area alone it won at the notehead's centre. Then the
smaller **area** wins (the more specific object), then, through `<=`, the item drawn last. A slur
is two items, its ends and its peak: its box is stretched to the peak's height, so the whole arc
can be clicked. Items without an ID (staff lines, the clef at a system's start, a brace) are
skipped: a click there selects the bar.

**Cost.** Two binary searches for the bar and the staff, then a scan of the row's items, one box
each: a click is not a hot path, and scanning the whole row finds a slur or a hairpin drawn in an
earlier bar's list where it actually lies.

**Tests** (`tests/hit.rs`, on the plain reference score): a point at the centre of every notehead
of the first systems finds that note (or the identical notehead of another voice in a unison, which
is drawn twice at the same place); a point at the centre of every other item with an ID finds
something; points between two staves go to the nearer one, points beyond the row to its first or
last bar and staff; an empty row hits nothing.

#### Engraved items into the display list (`record_items`)

`crates/ui/src/score.rs` is the one bridge between engraving and drawing (F2.17b, ADR-0056 EG7):
it records a list of `Item`s into a display-list segment at an origin and a staff size. Each line
becomes a line command with butt caps (its kind's thickness as the stroke width, centred on its
coordinate): the renderer rounds that width once to device pixels (ADR-0039 D7), so every stem
and barline has the same thickness on screen (filled rectangles, snapped edge by edge, made some
stems 1 and others 2 device pixels wide; the owner saw it on the continuous view); all the glyphs
become **one** glyph run of Bravura at four staff spaces per em. The run's bounds, which damage and
culling use, are the union of the **SMuFL boxes** of the glyphs drawn, not Bravura's face box
(2.75 em × 3.9 em). The colour is the caller's until the notation view brings the score's own
tokens (ADR-0014 §4). The specimen screenshot uses it today:

```rust
list.record(SegmentId(1), |rec| {
    rec.fill_rect(bounds, ColorToken::Surface);
    record_items(rec, &context.faces, &items, origin, STAFF_SPACE, ColorToken::Text);
});
```

Since F2.21c2a `record_items` is a thin wrapper: it calls `record_items_where` with a filter that
keeps every item (`&|_| true`), so the two can never drift apart; the filtered form, used to draw
the selection on top of the rest, is explained in *The selection in the notation view*.

**The engraving specimen.** The scene `engraving-specimen` (`crates/app/src/specimen.rs`) draws
every primitive on one sheet: all the clefs, the key signatures from −7 to +7 on treble, bass,
alto and tenor, the theoretical keys ±8 and ±14, nine time signatures and every barline across two
staves. `cargo xtask screenshots` renders it with the others, but the guides do not show it: it
exists to check the engraving by eye, which numbers cannot do.

### orchestra-plugin-host and orchestra-audio-engine

The plugin host exposes our own `PluginHost` interface over CLAP, VST3, LV2 (and AU), with every
plugin in its own process and a host layer of our own for each format (ADR-0011). The audio engine runs the real-time graph
under the strict rules of ADR-0007 and offers a null/offline backend for tests. Both may contain
`unsafe` code, always with a `// SAFETY:` comment.

### orchestra-io, orchestra-ui, orchestra-video, orchestra-app

`io` handles the versioned project file with migrations (ADR-0010), MIDI and MusicXML. `ui` draws
the views and turns input into commands (no GUI toolkit: widgets and drawing are ours, ADR-0012). `video` is intentionally empty until
the last phase. `app` builds the `orchestra` executable and only wires the others together; since F2.05 it is a
library plus two binaries, `orchestra` and the developer tool `orchestra-screenshots` (ADR-0041),
so both draw the same views.

#### The project file

`crates/io/src/project/` implements the project file, today in **version 9** (ADR-0029, with the
owner's choices I1–I10 of 2026-11-06; version 2 added the ottava lines in F2.19c2a, version 3 the
instrument groups in F2.20a2b1, version 4 the `layout` section with the forced breaks in F2.20a3b,
version 5 the spacing in that section in F2.20b1, version 6 the stem directions there in F2.22c2b, version 7 the instruments' kinds in F2.22e1, version 8 their short names in F2.22e3a, version 9 the sign of a time signature in F2.22b4): one plain UTF-8 JSON file, `.orchestra`, written with `serde` and
`serde_json`, which only this crate uses (the model has no serialisation dependency, S4). The
public API is four functions:

```rust
pub fn save(doc: &Document, path: &Path) -> Result<(), SaveError>;   // safe save
pub fn load(path: &Path) -> Result<Document, LoadError>;
pub fn to_bytes(doc: &Document) -> Result<Vec<u8>, SaveError>;
pub fn from_bytes(bytes: &[u8]) -> Result<Document, LoadError>;
```

`to_bytes` returns a `Result` although a valid document always encodes: library code may not
unwrap, and `SaveError::Encode` reports, instead of a panic, the impossible case of a broken model
invariant.

**What the file looks like** (an excerpt of the test document `tests/common/everything.rs`): the
structure is indented, and every **record** (an event, a mark, a slur, a tuplet…) sits on one line,
so that editing a note changes one line of a diff. Bars, events and notes are named by their saved
IDs, also in the meter map (I6: inserting a bar changes one line, not every later entry). What
occurs per note is a compact string (I2): rationals `"3/16"`, pitches `"F#5"` and `"E[-1/2]4"`,
note values `"4"`, `"8."`, `"breve"`, ornaments `"trill[1]"`, `"tremolo[3]"`; everything rare is an
object with full names.

```json
{
  "orchestra_format": 4,
  "written_by": "Orchestra 0.0.0",
  "next_id": 94,
  "document": {
    "meter": {
      "initial": {
        "meter": "4/4"
      },
      "changes": [
        {"bar":9,"meter":"6/8","grouping":"3+3/8"}
      ]
    },
    "bars": [
      2,
      3
    ],
    …
  },
  "tracks": [
    {
      "id": 14,
      "instrument": 15,
      "name": "Piano",
      …
      "voices": [
        {
          "id": 18,
          "home_staff": 16,
          "cells": [
            {
              "bar": 3,
              "events": [
                {"id":47,"at":"0","staff":16,"value":"4","articulations":["accent","staccato"],"arpeggio":"up","notes":[{"id":48,"pitch":"C4"},{"id":49,"pitch":"E4"}]},
                {"id":53,"at":"1/4","staff":16,"value":"4","notes":[{"id":54,"pitch":"E4","tie":"let_ring"}]}
              ]
            }
          ]
        }
      ]
    }
  ],
  "settings": {
    "tolerance": "1/32"
  }
}
```

**The modules.**
- `codec.rs`: the text forms, each a newtype with a strict reader (one value, one spelling), and
  the named enumerations (`named!`), each name spelled out so that renaming a Rust variant never
  changes the file.
- `schema.rs`: the serde structs of the current version, all with `deny_unknown_fields`. A
  record's suffix is the version in which **its own fields** last changed: version 2 added the
  `ottavas` list to a track, so the track's record (then `TrackV2`) and the new `OttavaV2` (`{"id", "bar", "at",
  "end_bar", "end_at", "staff", "kind"}`, the kind written as the printed sign, `"8va"` to
  `"22mb"`) carry a 2; version 3 added the `groups` list to the document, so `DocumentV3` and the
  new `GroupV3` carry a 3 (`{"id", "kind", "first", "last", "barlines"}`: `kind` is `"bracket"`
  or `"sub_bracket"`, `first` and `last` are track IDs, `barlines` is `"joined"` or `"separate"`,
  written for every bracket and never for a sub-bracket, and `convert.rs` refuses either
  mismatch); version 4 added a section to the file, `layout`, between the tracks and the
  settings, for the engraving choices of EG11, so `FileV4` and the new `LayoutV4` and `BreakV4`
  carry a 4 (`"layout": {"breaks": [{"id", "bar", "kind"}]}`, `kind` `"system"` or `"page"`, the
  section omitted when empty); version 5 added the spacing to that section (ADR-0060), so
  `LayoutV5` and the new `SpacingV5` and `BarSpacingV5` carry a 5 (`"spacing": {"density",
  "contrast", "padding"}`, whole hundredths, all three required, omitted when it is the default;
  `"bar_spacing": [{"bar", "factor"}]`, one record per bar in score order, omitted when empty;
  `FileV4` keeps its name, its own fields did not change). The migration `v4 → v5` only raises the
  version number, and `tests/golden/v5/` holds `spacing` and the `everything` of that version; version 6 added the stem directions to that section (ADR-0067), so `LayoutV6` and the new `StemV6` carry a 6 (`"stems": [{"event", "stem"}]`, `stem` `"up"` or `"down"`, one record per chord sorted by event ID, omitted when empty). The migration `v5 → v6` only raises the version number, and `tests/golden/v6/` holds `stems` and the `everything` of that version; version 7
  added to a track what its instrument is (ADR-0068), so `TrackV2` became `TrackV7` (today `TrackV8`) (`"kind":
  "violin"`, one of 30 English names, omitted when unknown; another name is a schema error). The
  migration `v6 → v7` only raises the version number, and `tests/golden/v7/` holds
  `instrument_kinds`, with one instrument of every kind, and the
  `everything` of that version; version 8 added the short name (ADR-0068 AC1: `"abbreviation": "Vl. 1"`, omitted when empty).
  The migration `v7 → v8` only raises the version number, and `tests/golden/v8/` holds
  `short_names` and the `everything` of that version; version 9 added the sign of a time signature (ADR-0018 §7), so
  `MeterMapV1`, `MeterV1` and `MeterChangeV1` became `…V9` (`"symbol": "common"` or `"cut"`, omitted for numbers; on
  another meter it is an error). The migration `v8 → v9` only raises the version number, and `tests/golden/v9/` holds
  `meter_symbols` and today's `everything`. Every other record keeps its `V1` name; structural absences
  (no dots, no tie, zero offsets, empty lists) are omitted, settings (the tolerance, the numbering
  style, a tuplet's bracket and number, a hairpin's style) always written (S6). The counter's
  `next_id` is a newtype, so that a missing field is an error and `null` means "exhausted".
- `convert.rs`: between the schema and the model's `DocumentParts`. Loading checks what only the
  text can get wrong (a zero ID, a bar ID that is not a bar, an event both chord and rest, two
  meter-map entries at one bar, articulations or passes out of order, offsets written as zero);
  everything musical is then checked by `Document::from_parts`. Its errors name the object by its
  ID (`event 144: …`): with one record per line, that finds the place as surely as a line number.
  The four kinds of marks (tempo marks, key changes, clef changes, key overrides) are read by one
  helper, `mark_from_file`, which checks both IDs before converting the value.
- `writer.rs`: the `serde_json` formatter of the layout. An object inside a list is a record,
  written compact, unless the list is structural (`tracks`, `staves`, `voices`, `cells`); everything
  else is indented by two spaces. The formatter copies each key as it is written, so that a list
  knows its own name.
- `header.rs`: reads `"orchestra_format": N` from the first bytes before any parsing (S5); a zip or
  gzip signature is "made with a newer Orchestra" (a later version may compress), anything else
  that does not start like a project is "not a project". The scanner itself,
  `migration::leading_version`, is shared with the settings file (F2.12a2).
- `mod.rs`: the API and the errors. `LoadError` has `Io`, `TooLarge` (over 1 GiB, checked on the
  file's size before reading it), `NotAProject`, `NewerFormat`, `Syntax` and `Schema` with the line
  and column from `serde_json` (I8; `Schema` has no line for the conversion's errors, which name
  the object instead), `Migration` for an older file that cannot be migrated, and `Document` for
  the model's refusals. `Document` and `Migration` give their cause through `Error::source`, so the
  chain of causes is not cut. The `Io` variants (here and in `SaveError` and `MidiError`) all hold
  one public type, `IoFailure`, which keeps the error as plain data because these types are
  `Clone + Eq` and `io::Error` is not: the `kind`, the operating system's own code, `os_code`
  (`errno`, `GetLastError`), and the `path`. Its `Display` turns the code back into the system's
  message (`<path>: No space left on device (os error 28)`), and it is the `source()` of the
  error that holds it; `safe_write` builds it for every failure of a save. `load` opens the file **once**: the size comes from the open handle and
  the read is capped at one byte more than the limit (`Read::take`), so a file that grows between
  the check and the read is still refused as `TooLarge`.

**Golden files and migrations** (F1.15c, ADR-0010 §3, ADR-0029 S11–S12). `tests/golden/v1/`
holds fifteen files of version 1, written **once** and never regenerated: one small file per kind
of saved object (`minimal`, `meter`, `instruments`, `events`, `tuplets`, `graces`, `markings`,
`ties_and_offsets`, `slurs`, `dynamics`, `tempo_and_keys`, `form`, `bar_repeats_and_pass_rules`,
`settings_and_counter`, the last with an exhausted counter, `"next_id": null`) and `everything`.
`tests/common/golden_docs.rs` builds the document of each by code; `tests/golden.rs` loads every
file and compares it with its document, IDs and counter included, and, for the current version,
checks that saving the document gives the file's very bytes. Since F2.19c2a `tests/golden/v2/`
holds two more: `ottavas` (the six kinds on one staff, two lines that touch, a line on each staff
of a piano at once) and today's `everything`, whose code adds three lines at the very end, so
that the version-1 `everything` is the same document without them and shares every ID. Since
F2.20a2b1 `tests/golden/v3/` holds `groups` (two brackets, one with joined and one with separate
barlines, and two sub-brackets, created out of top-to-bottom order so that the file shows the list
sorted by ID) and the `everything` of version 3, which ends with three groups. Since F2.20a3b
`tests/golden/v4/` holds `breaks` (a system break and a page break, the page break created first so
that the file shows the list sorted by ID) and today's `everything`, which ends with two breaks.
`build(n)` builds `everything` as format version `n` knew it: `build(1)` without lines, groups and
breaks, `build(2)` without groups and breaks, `build(3)` without breaks. The table `GOLDEN` gives each version its documents, and the test walks all of them. It also checks that
every file of every `vN/` directory loads, that every truncation of every golden file is refused,
and that random JSON values put anywhere in the `everything` file never panic. The files are
written by an ignored test that never overwrites an existing file:

```sh
cargo test -p orchestra-io --test golden -- --ignored   # writes only the missing files
```

A file of an older version takes a slower path when it is loaded: the generic JSON tree, the
chain of migrations of `src/project/migrate.rs` (`MIGRATIONS[k]` migrates version `k + 1` to
`k + 2`, each a pure function on the tree; the engine, `src/migration.rs`, shared with the settings
file since F2.12a2, sets `orchestra_format` after each step),
then the current schema. The chain has eight steps, `v1 → v2` to `v8 → v9`, all of
which change nothing but the version number (every version only added optional lists or fields, so
each tree is already a valid tree of the next version); each is still a function, so that the chain's length is checked against `FORMAT_VERSION` and a forgotten
step is an error. Why a new version for an optional list at all: a version-1 reader refuses
unknown fields (S8), so an older Orchestra would call the file damaged; with the bump it says the
file was made with a newer version. The machinery is also
tested with a test-only chain of two steps (a renamed field, an added one), and a failing or
missing step is `LoadError::Migration { from, reason }`, with `reason` a typed `MigrationError`
(`MissingStep`, `NotAnObject`, `MissingField(path)`, `WrongType(path)`, the paths being
`&'static str` written by the migration), as ADR-0029 S11 prescribes, so that the interface can
map each case to a Fluent key. Each format change adds its
function to the chain and a `tests/golden/vN/` directory; the files of the older versions stay as
they are and must keep loading into the same documents, as those of `v1/` and `v2/` do through the
chain.
`tests/project_cases.rs` reads the ottava lines strictly: an unknown sign or a missing staff is a
schema error with its line, a line going backwards or overlapping another of its staff is the
model's error, and a line listed under the wrong track is not the description the model would
write (`NotCanonical`). The groups are read strictly too (`groups_are_read_strictly`): an unknown
level or barline name, a missing field, a bracket without `barlines` and a sub-bracket with them
are schema errors; a group naming no track is `UnknownTrack`; a sub-bracket across two brackets
and a bracket stretched over another are the model's rule-14 violations.

**Saving safely** (S13; the steps live in `src/safe_write.rs`, shared with the MIDI export). `save` writes a temporary file `.<name>.<process id>.<serial>.tmp` in the
target's directory, syncs it, renames it over the target, then syncs the directory where the platform needs
it; on error the temporary file is removed and the previous file is intact. The directory sync is
the crate's first platform-specific code, in `src/platform/` behind the `FileSystem` trait (CLAUDE.md
§2): on Unix the directory is opened and synced, elsewhere (Windows) there is nothing to do.
The temporary file is opened with `create_new` (never someone else's file), so its name must be
unique: the process id separates programs, a process-wide atomic serial number separates the
threads of one program (an automatic save next to a manual one), and a name already taken, for
example a leftover of a crashed process whose id came back, is skipped by trying the next serial,
at most 64 times. A leftover is never deleted: it might be another program's save in progress.
A symbolic link is saved **through**: the file it points to is replaced, in its own directory, and
the link stays a link (`resolve_link`; a dangling link creates the file it names). The permission
bits of the file replaced are copied onto the temporary file before the rename
(`platform::copy_permissions`: the mode on Unix; nothing on Windows, where a new file inherits the
directory's access rules and copying the read-only flag would only make the next save fail), so a
project made private stays private.

**Tests.** `tests/project_cases.rs`: round trips of the test document, the normal and the heavy
score (same bytes after a second save, same content, IDs and counter); the layout; a BOM and CRLF
accepted; every kind of refusal with its place; saving over an existing file with a name with
spaces and an accented letter, no temporary file left (it runs on Linux, Windows and macOS in CI).
`tests/project_props.rs`: every truncation of the test file refused; random corrupted bytes never
panic, and what still loads is valid and round-trips; random commands on the test document keep the
round trip exact after every command. Unit tests of every text form and of the header. Seven
injected bugs were caught, three only after the cases written for them (an unknown field in an
event, cells written on one line, two meter changes at one bar).

**Cost** (`benches/project.rs`, without the disk):

```text
operation                      normal score     heavy score
to_bytes (save, without disk)    42 050 000   1 234 700 000 instructions
from_bytes (load, without disk)  74 260 000   2 203 250 000 instructions
```

Natively on the development machine (best of five): the normal score's file has 0.84 MB and
saves in 5.5 ms, loads in 11 ms; the heavy score's has 25.4 MB, 168 ms and 396 ms. On the reference
laptop (2–3× slower) the 100 bars open in a few tens of milliseconds, far below the 1 s of
ADR-0007; the heavy score in about a second, to be measured there (F2.23).

The release binary grows by about 0.6 MB (stripped) with the project file: 1.18 MB for a probe that
loads and saves a project against 0.55 MB for one that only uses the model.

#### The MIDI export

`crates/io/src/midi/` writes the **played notes** of ADR-0027 as a Standard MIDI File 1.0
(ADR-0032, SCALETTA F1.18): the first way to *listen* to the model, with any player, long before
the audio engine. MIDI 1.0 appears **only** here: the played notes keep 16-bit velocities, exact
microtones and a per-note volume profile, and every reduction to 7 bits or to a key plus a bend
happens in this encoder (E1). Inside the finished program the default will be MIDI 2.0 (the owner's
requirement, recorded in SCALETTA F3.01). For this, `io` now depends on `playback` (going
downwards, no cycle; `docs/ARCHITECTURE.md`). The API:

```rust
pub fn export(
    doc: &Document,
    path: &Unrolled,
    performance: &Performance,
    options: &MidiOptions,
) -> Result<MidiExport, MidiError>;                       // bytes + warnings
pub fn save(export: &MidiExport, path: &Path) -> Result<(), MidiError>; // safe save
```

The export never fails for a musical reason: what the file cannot say exactly comes back as a
`MidiWarning` next to the bytes (a lead-in, a shared channel, a rounded bend, a key out of range,
a meter that cannot be written, a clamped tempo), each naming the note, the instrument or the
played bar. `MidiOptions` holds the optional General MIDI program of each instrument (E7: the model
has no sound settings yet, F3 brings them) and the text of the lead-in marker, which the caller
provides, because the library writes no text of its own in any language (CLAUDE.md §7).

**The file** is format 1 at 960 ticks per quarter note (E3: binary values, triplets and quintuplets
fall on exact ticks; positions are rounded, never durations, so a septuplet never drifts). Track 0,
the conductor, holds the tempo, the time signatures and the markers; then one track per instrument,
in score order, named with the instrument's name.

**The modules.**
- `smf.rs`: the bytes. Variable-length quantities, channel and meta events, track chunks with
  their "end of track", the header. No running status (E2): every event writes its status byte,
  simpler and read by everything. It knows nothing about music; its unit tests check it against
  the examples of the specification.
- `timing.rs`: positions to ticks and the **tempo rebuilt from the seconds** (E4). MIDI time changes
  in steps; ours changes continuously in an accelerando and jumps at a repeat (the shift of F1.12).
  So the export takes breakpoints (tempo changes as played, shifts, a 32nd-note grid and the note
  starts inside gradual changes), asks the path for their time, and gives each stretch the tempo
  that makes it last exactly what it lasts. Counting time in units of 1/960 µs, one tick at `T`
  µs per quarter lasts exactly `T` units, so two tempo steps per stretch hit the target exactly:

```text
a stretch of Δ ticks that must last N units (1 unit = 1/960 µs):
  T = N div Δ,  k = N mod Δ
  first Δ − k ticks at T µs per quarter, last k ticks at T + 1
  (Δ − k)·T + k·(T + 1) = N   exactly
```

  Every breakpoint then falls on its time to within half a unit, and nothing accumulates (each
  stretch is measured from where the reader really is). Inside a long constant stretch whose
  microseconds per quarter are not an integer (♩ = 72 is 833 333.3 µs), a note between two
  breakpoints can be off by at most Δ/4 units: 21 µs on the whole full preset, far below anything
  audible. The module also keeps the reader's clock (`units_at`, `tick_at`) to place the CC 11
  curves in seconds.
- `meters.rs`: a time signature for every played bar with **its real length** (E5): the meter as
  written for a regular bar (6/8 stays 6/8), otherwise a fraction with a power-of-two denominator
  (an anacrusis of 1/4, a 5/8 irregular bar, a free bar of 8/4); written only where it changes, so
  a sequencer's bar lines follow ours through repeats and jumps. A length the format cannot write
  (4/3) gets a marker with the meter as text and a warning.
- `notes.rs`: channels, notes and controllers (E6–E10). Instrument *i* plays on the *i*-th of the
  15 channels without the drums' channel 10, shared beyond 15 with a warning; each channel is set up
  once (bend range ±2 semitones by RPN 0, CC 11 at 127, bend at the centre). A note's key and bend
  come from `MidiNote::nearest`, the model's own rule (exactly half way: the **lower** key bent up
  by a half, ADR-0033); the encoder only turns the bend into 14 bits; the note-on velocity is `max(v, s) >> 9`, **at least 1**
  (a 0 would be a note-off: *niente* is 1). The **latest attack owns the channel's CC 11**: from its
  start to the next note-on or its own end it writes `127 × level / max(v, s)` in 10 ms steps,
  `level` following the attack profile (hold, then linear to the settling level). A note-on finding
  nothing sounding sets the bend it needs; finding another bend sounding, it is played on the
  nearest key under it, the lower one on a tie (`BendRounded`). A unison on one channel attacks again and only the last
  note on the key turns it off, in the track that holds it, so every track closes its own notes;
  two attacks of one key **at the same tick** are a single attack (a note-off there would be sorted
  before the note-on it should close).
- `mod.rs`: the API, the options, the warnings, the errors, and the assembly of the tracks.

**Saving** goes through `src/safe_write.rs`, the same safe write as the project file, moved there
from `project` so that both share it (see "Saving safely" above).

**To listen** there is an example, a developer tool (the test command of milestone M1 is the next
section):

```sh
cargo run -p orchestra-io --example export_midi -- full normal out.mid
cargo run -p orchestra-io --example export_midi -- listening listening.mid
```

`full`/`plain` with `normal`/`heavy` export a reference score, each instrument given a General MIDI
program from its English name; `listening` writes the file for tuning the attack profiles by ear
(E12, ADR-0027 §14): one bar per mark (none, stress, accent, marcato, *rf*, *sf*, *sffz*, *fp*,
*sfp*, *pf*), each on a long and a short note, on a string ensemble, at ♩ = 60 and then at ♩ = 120.

**Tests.** `tests/midi_cases.rs`: one quarter note checked **byte by byte** against bytes written
out by hand; then, every file read back with **`midly`** (a dev-dependency only, the independent
oracle of E2: our encoder is never checked by our own reader), a chord sorted by key and
deterministic, a tempo change, an accelerando (stepped, every note start within 1 µs), time
signatures of irregular bars and a marker for 4/3, a microtone's bend, rounded conflicting bends, a
unison, an accent's falling CC 11 curve, *pf* rising and *niente* never silent, a lead-in for an
early acciaccatura, seventeen instruments (channel 10 unused, two shared) and a program change,
saving, and the full preset (every note-on closed, every attack written once, the times kept).
`tests/midi_props.rs`: random scores (integer and non-integer tempi, an optional accelerando or
ritardando, two voices, quarter tones) keep every note closed, no velocity 0, the same bytes twice,
and every note's time within its bound. An injected bug (the second tempo step removed) was caught
by the property test. The helpers are in `tests/common/midi.rs`.

**Cost** (`benches/midi.rs`, the full preset, path and performance computed outside the measured
region):

```text
operation                      normal score     heavy score
midi::export (full preset)       18 390 000     442 690 000 instructions
```

About 18 ms and 0.44 s by the rule of F1.16c (1 instruction per nanosecond on the reference
laptop), within the budgets proposed by ADR-0032 (100 M and 2 G). The heavy score's file has about
0.9 MB.

#### The settings file

**What it is** (ADR-0050 DG6–DG7, SCALETTA F2.12a2). The program's own choices, the ones that
belong to the user and not to a project, live in one file, `settings.json`: the theme (the pair
or custom theme in use, the mode, the custom themes), the interface language, the caret's blink,
the fine-adjustment modifier, the user's shortcuts and the playback values. Like the project file
it is plain JSON, indented by two spaces and always written in the same order, so it can be read
and even changed by hand; its first field is its own format version, `orchestra_settings`:

```json
{
  "orchestra_settings": 3,
  "theme": {
    "use": "custom:Night desk",
    "mode": "dark",
    "paper": "light",
    "custom": [
      { "name": "Night desk", "base": "slate",
        "light": [ { "color": "accent", "value": "#3366ccff" } ],
        "dark": [ { "density": "compact" } ] }
    ]
  },
  "language": "it",
  "caret_blink": false,
  "fine_modifier": "shift",
  "shortcuts": [ { "action": "file.save", "keys": ["Primary+s", "F2"] } ],
  "playback": { "accent-step": 2 },
  "autosave": { "enabled": true, "minutes": 2 }
}
```

**Two versions** (F2.14b1). Version 1 is the file of F2.12a2; version 2 adds `autosave`, the
automatic save's switch and interval (ADR-0054 AR4: on, every 2 minutes, from 1 to 60). The new
entry is a new version, not a field slipped into version 1, for two reasons: CLAUDE.md §9 asks a
migration and golden files for every change of a format, and an older Orchestra that meets a
version-2 file treats it as newer and **never writes over it**, while a version-1 reader would
warn about an unknown field and write the file back without it, losing the user's choice. The
migration `v1 → v2` (`migrate.rs`) writes the defaults into the tree, so the reader always sees a
complete version-2 file; a version-1 file is otherwise unchanged in meaning.

**Version 3** (F2.21c1, ADR-0062). `theme.paper`, the score's paper chosen apart from the mode:
`"light"` (the default), `"dark"` or `"theme"`. The migration `v2 → v3` adds `"light"` to the theme's
object (creating the object when it is missing, keeping a `paper` written by hand, leaving a theme
of the wrong type to the reader); see *The score's paper* below.

**Where it lives** (`crates/io/src/platform/config_dir.rs`, DG7). On Linux in
`$XDG_CONFIG_HOME/orchestra/` (or `~/.config/orchestra/` when the variable is unset, empty or
relative, as the XDG specification asks), on Windows in `%APPDATA%\Orchestra\`, on macOS in
`~/Library/Application Support/Orchestra/`. The directory is computed from environment variables
only, so `orchestra-io` still needs no `unsafe` and no new crate; the system is a value
(`System::Unix`, `Windows`, `MacOs`) and the variables are read through a function passed in, so
the tests on Linux check all three systems with made-up environments. Without any usable variable
`settings::directory()` answers `None`, and the program runs with the defaults without saving.

**The module** (`crates/io/src/settings/`, public as `orchestra_io::settings`, like `midi`,
because its `load` and `save` would clash with the project file's at the root):
- `mod.rs`: the plain types (`Settings`, `ThemeSettings`, `ThemeChoice`, `Mode`, `CustomTheme`,
  `ThemeOverride`, `Language`, `FineModifier`, `ShortcutEntry`), the warnings and the API
  (`load`, `save`, `from_bytes`, `to_bytes`, `directory`, `default_path`). The types are made of
  identifiers and texts, never of the interface's types: `orchestra-io` and `orchestra-ui` do not
  depend on each other, and the application translates (below).
- `read.rs`: the **lenient** reader. It walks the `serde_json::Value` tree by hand instead of
  deriving `Deserialize`, because a derived reader fails the whole value at the first wrong
  field, while here every field must fail alone: a wrong type, an unknown word, a malformed
  colour or a number out of range gives that entry's default and a `Warning` with the place's
  path (`theme.custom[0].light[2]`), and the rest is kept. The path is built only when a warning
  is made.
- `write.rs`: the writer, with `serde` structs that borrow from `Settings`: a `Value` object would
  sort its keys and put `caret_blink` before the version.
- `migrate.rs`: the settings' chain of migrations, one step today (`v1_to_v2`, which adds
  `autosave` with its defaults and keeps one written by hand); the engine is also tested with a
  test-only chain of two steps.

**Never a reason not to start** (DG6). `load` never fails. A missing file gives the defaults. A
file that is not settings at all (not JSON, no version, over 1 MiB, an old version whose migration
fails) is renamed `settings.json.broken`, replacing an earlier one (choice S6), and the defaults
are used. A file written by a **newer** Orchestra is read for what this version understands and
`Loaded::writable` is `false`: it is never written over, so a newer version's choices are not
lost. A file that cannot be read (permissions, a disk error) is also not written over for the
session. Every problem is a typed `Warning`; the program writes them to the standard error until
a real log exists (choice S4).

**Order and duplicates.** The shortcuts are a **list** of `{ "action", "keys" }` entries, not an
object: `serde_json` reads an object into a sorted map and keeps only the last of two equal keys,
so the rule of ADR-0048 AM7, "the later entry wins a conflict", would lose its "later". The
overrides of a custom theme are a list for the same reason (the later override of a token wins,
ADR-0037 T7); a repeated custom theme name keeps the first. The playback values (choice S2) are a
map from a name to an integer whose names are fixed in F2.12a4: an unknown one is kept and written
back, so version 1 does not change when they arrive.

**Shared with the project file.** The engine of the migrations and the scanner of the version in
the first bytes are now in `crates/io/src/migration.rs`, used by both files with their own key
(`orchestra_format`, `orchestra_settings`); `MigrationError` lives there and keeps its public
path. Saving goes through the same `safe_write` as projects, after creating the directory.

**In the application** (`crates/app/src/settings/`). `convert.rs` translates in both directions:
`theme_from_settings` gives the resolved pair and the mode (a custom theme from its base and
overrides), `language_from_settings` the `Locale` or the system's, `apply_settings_shortcuts`
reads each text with `Shortcut::from_settings_text` and hands the lists to the action registry's
`load_overrides`, and the `*_to_settings` functions are the inverses. What the interface does not
know (an unknown pair, token, language, action or shortcut text) is a `SettingsProblem`, with the
default in its place. `SettingsStore` holds the session's settings: `update` changes them and,
when they really changed, makes a write due half a second later (restarted by every change, so a
slider's drag is one write); `next_wakeup` and `advance` are meant for the window's timed wake-up
(hooked when the Preferences make the first change, F2.12a4); the write happens on a **thread of
its own**, `orchestra-settings`, which receives copies of the settings through a channel, writes
only the latest one waiting and sends failures back (`take_failures`), so the interface thread
never waits for `fsync`; `close` writes what is waiting and joins the thread. `main.rs` opens the
store before the window and takes the theme's pair and mode from it.

**The settings text of a shortcut** (`crates/ui/src/action/text.rs`). `Shortcut::settings_text`
writes `Primary+Shift+z`: the abstract modifiers in the order Primary, Secondary, Alt, Shift, then
the key (a character, the digit row's digit, `Numpad7`, `F1`–`F24`, or a name such as `Delete`,
`ArrowUp`, `Menu`). `Shortcut::from_settings_text` reads it back with the modifiers in any order,
each once; a modifier word counts only when a `+` follows it, so `Primary++` is the plus key. They
are methods named after the settings, not `Display`, because the screen shows each platform's own
spelling (the labels of F2.11d2a), never this one.

**Tests and benchmarks.** `crates/io/tests/settings_cases.rs`: the golden files of
`tests/golden/settings-v1/` (`defaults.json`, `everything.json`) read through the migration to
their settings with the automatic save's defaults and no warning; those of
`tests/golden/settings-v2/` read through the migration `v2 → v3` with the light paper; those of
`tests/golden/settings-v3/` read to their settings and are written back byte for byte; the
automatic save's fields read leniently one by one (an interval of 0 or 61, a fraction, a switch
that is not a boolean, an unknown field); a property test of the round trip; one wrong field
after another keeping the others; custom themes and overrides checked one by one; a newer
version; files that are not settings; and, on real files, a missing file, a broken one moved
aside, a newer one left untouched, a save into directories that do not exist yet.
`crates/app/tests/settings.rs` checks that the file's default pair is the interface's, that every
name of `everything.json` is known to the interface, the problems, and the round trip of the
shortcuts through the registry; the store's tests check the delay, a closing write, a newer file
kept and a failed write reported. The text form has its own unit and property tests. The
benchmark `crates/io/benches/settings.rs` encodes and reads a large settings file (ten custom
themes of 20 overrides per half, 60 changed actions, 20 playback values) a hundred times:

```text
operation                      large settings (≈ 42 KB)
settings_write (100 ×)          71 659 221 instructions
settings_read  (100 ×)         314 763 376 instructions
```

About 0.7 M instructions per write and 3.1 M per read: by the rule of F1.16c about 0.7 ms on the
writer thread and 3 ms once at start-up (budget 3 s); ordinary files are a small fraction of that.

#### What the versioned files share

Fourth codebase review (2026-12-01, points A5 and A6, approved by the owner), in `orchestra-io`:
`src/versioned.rs` (new), the readers of the five versioned files and `src/platform/`. Nothing
changes for the user or in the files.

**Reading with a limit.** The project file, the settings, the shortcut and theme files and the
recovery description each opened the file once, checked its size on the open handle, and read at
most one byte more than their limit, each with its own copy of the same lines. They now call

```rust
pub(crate) fn read_bounded(path: &Path, max_bytes: u64) -> Result<Vec<u8>, ReadFailure>
```

and turn `ReadFailure::Io` or `ReadFailure::TooLarge` into their own public error, which stays
exactly what it was (ADR-0034: the public errors are each file's, exhaustive). The function also
checks what was actually read, so a file that grew between the check and the read ends as
`TooLarge` in every reader. The recovery description used to read without checking the handle's
size first; it now does, and reports a description that is too large as `TooLarge` straight away
rather than after reading it.

**The small JSON formats.** The shortcut file, the theme file and the recovery description shared
every step before their own fields: the size, the version written first, a newer version, the
byte order mark, the JSON syntax, the migration chain. A `Format` now names each file's constants

```rust
const FORMAT: Format = Format {
    key: KEY,
    key_quoted: b"\"orchestra_shortcuts\"",
    version: FORMAT_VERSION,
    max_bytes: MAX_FILE_BYTES,
    migrations: &MIGRATIONS,
};
```

and `versioned::parse(bytes, &FORMAT)` returns the JSON tree of the current version, or a
`ParseFailure` naming the step that refused the bytes; each file converts it with a `From`
implementation into its own error (`WrongKind` of `ExchangeFileError` for the shortcut and theme
files, `NotDescription` for the description, when the file is of another format). The project file keeps its typed fast path (ADR-0029) and the settings file its
lenient reading (ADR-0050 DG6): after the version they read differently, so only the bounded read
is shared with them.

**One error for the imported and exported files, one for saving (fifth codebase review, A1–A2).**
The shortcut and theme files each had their own error type with the same seven variants and the
same `Display`, `source` and `From<ParseFailure>`; they now share the public
`orchestra_io::ExchangeFileError` (`src/exchange.rs`), whose `WrongKind` replaces `NotShortcuts`
and `NotTheme`: the application already knows which kind of file it asked for and picks the
sentence. Likewise the settings had a `SaveError` of their own, identical to the project's: the
one `orchestra_io::SaveError` now serves the project, the settings and the recovery copies (its
`Display` speaks of "the content" rather than "the document"). Both types stay exhaustive
(ADR-0034), so the interface's `match` on them is checked by the compiler.

**The two directory tables.** The settings' directory (`config_dir`) and the recovery copies'
(`state_dir`) each keep their table, one line per system, so which variable each system reads
stays in plain sight (the reason written in `state_dir` since F2.14b1). They now share the rule
for one variable, `absolute_var` (unset, empty or relative values are ignored), and their tests
share the made-up environments (`config_dir::test_env`).

Tests: three new unit tests in `versioned.rs` (each step's refusal, the current version read as is
and an older one migrated, the bounded read at its limit), and every existing test of the five
files and their golden files, unchanged.

#### The test command of milestone M1

Milestone M1 of SCALETTA ("the musical engine without an interface", F1.17) is checked by hand with
one command, another example of the crate, a developer tool:

```sh
cargo run -p orchestra-io --example m1 -- OUT_DIR
cargo run -p orchestra-io --example m1 -- OUT_DIR --heavy --notes
```

It runs the five steps of the milestone, in order, and stops with an error at the first one that
fails:

1. it **creates** the reference score, the "full" preset of `orchestra-test-scores` (repeats,
   voltas, jumps, gradual tempo changes, dynamics, a real orchestra); `--heavy` takes the heavy
   size (1 000 bars, 28 instruments) instead of the normal one (100 bars, 9 instruments);
2. it **saves** it as `OUT_DIR/m1.orchestra`, with the safe write of the project file;
3. it **reopens** it and checks that it is identical in three ways, the same as the round-trip
   tests: the same music (`same_content`), the same description with IDs and counters
   (`to_parts`), the same bytes when saved again;
4. it **prints the unrolled performance** of the *reopened* document, so that what plays really is
   the file: one line per played bar (played and written bar number, pass, play of its section,
   start in seconds, followed by `~` inside a gradual tempo change, where the time is an
   approximation), then the played notes per instrument; with `--notes` every note too (bar,
   exact start and end in whole notes, seconds, sounding pitch with C4 = 60, 7-bit velocity);
5. it **exports** `OUT_DIR/m1.mid`, every instrument with a General MIDI program from its name, to
   be listened to with any player (FluidSynth with a General MIDI soundfont works well).

The table of General MIDI programs is shared with `export_midi` in `examples/common/gm.rs`,
included by both with `#[path]`: Cargo builds every file directly in `examples/` as an example of
its own, so a shared file goes in a subdirectory.

#### The themes of the interface

`orchestra-ui` has its first module, `theme` (step F2.02a, ADR-0014 and ADR-0037). It is the
theme system the interface will draw with, and it comes before the first widget on purpose: if a
widget ever wrote a literal colour, turning it into a theme later would mean hunting through the
whole code base. There is no window yet, no dependency and no platform code: just data, a
formula and their tests.

**Tokens, not colours.** A widget never says "grey"; it says "muted text" or "the edge of a
control", and asks the active theme what colour that is. These roles are the *tokens*: 26 colour
tokens (surfaces, lines, text, accent, controls, selection and focus, error/warning/success, the
shadow, and since F2.21a1 the score's `paper` and `ink`) and 6 shape tokens in logical pixels (corner radius, line width, focus-ring width, shadow
blur and offset, and since F2.12a3a the width of a dialog's frame, `dialog-frame`). The colour tokens are listed **once**, in a macro in `token.rs`, which generates
the public enum `ColorToken`, the stable names (`surface-raised`, `on-accent`…) and a private
struct with one field per token. The built-in themes fill that struct with a literal, so a theme
that forgets a token does not compile. Reading a token is a `match` turned into a jump table:
O(1), no allocation, no possible panic.

```rust
let appearance = ThemeMode::System.resolve(system_preference); // None → dark (ADR-0037 T9)
let theme = BuiltInTheme::Studio.pair().instance(appearance);
let background = theme.color(ColorToken::Surface);
let corners = theme.shape().corner_radius; // logical pixels
```

**Colours.** `Color` is four bytes, sRGB with straight (not premultiplied) alpha, the format of
`tiny-skia` and `softbuffer` and the `#rrggbbaa` a person types. `Color::rgb(0x1c1c1e)` reads like
the CSS `#1c1c1e`; `Color::over` composites a translucent colour over an opaque one in integer
arithmetic, blending the sRGB values directly as renderers do, because the contrast check must
judge what the screen really shows.

**Ten pairs.** Every theme is a `ThemePair`, a light and a dark `Theme`. The ten built-in pairs
(`BuiltInTheme`: `absolute`, `graphite`, `signal`, `parchment`, `slate`, `studio`, `forest`,
`lagoon`, `nocturne`, `snow`) come from the comparison page the owner approved on 2026-11-10 and
live as constants in `builtin.rs`, their only source; Studio is the default. The user's setting is
a pair plus a `ThemeMode` (*System*, the default, *Light*, *Dark*); when the system says nothing,
*System* gives dark, because Studio is designed dark first. The identifiers are stable keys for
the settings file (F2.12), never shown: the visible names will be Fluent strings.

**Custom themes.** A `CustomTheme` is a base pair plus a list of `Override`s per half (a colour
token or a shape token with a new value), applied in order, so the later one wins. Storing the
differences instead of a copy means that tokens added in later versions come from the base, with
no migration: the same idea as the performance offsets of a note. `resolve()` gives the full pair.

**Contrast.** `contrast_ratio` is the WCAG 2.x formula (relative luminance of the linearised
channels, `(L1 + 0.05) / (L2 + 0.05)`), in `f64` because this is interface code and the power 2.4
has no exact form. `CONTRAST_PAIRS` lists the 32 pairs that must contrast: text pairs need 4.5:1,
graphic pairs (control edges, the accent as a state, the focus ring) 3:1, and since F2.21a1 the
score's ink on its paper 7:1 (`ContrastKind::Notation`, WCAG's enhanced level: staff lines and
small symbols are thinner than text); `border`,
`text-disabled` and `shadow` are exempt, as WCAG allows. `Theme::contrast_failures()` returns
lazily every pair an instance fails, without allocating: the tests use it for the built-in themes,
and the theme editor (F2.12b) will use it to warn, never to refuse, when a user goes below the
thresholds.

```rust
for failure in custom.resolve().light.contrast_failures() {
    // e.g. text on surface = 2.31, needs 4.5
    println!("{} on {} = {:.2}", failure.pair.foreground.name(),
             failure.pair.background.name(), failure.ratio);
}
```

**Paper and ink** (F2.21a1, choice V6 of F2.21a). In every light half the paper is white
(Parchment's is warm, `#fdfbf6`) and the ink is the half's `text`; in every dark half the paper is
the half's `surface-raised` (black in Absolute and Signal, which have no grey) and the ink its
`text`, as ADR-0014 §4 wants for the dark mode. The theme editor shows them as its last two rows,
*Score paper* and *Score ink*; its readability warnings tell the ink's problems with the text
sentences, since from 4.5:1 to 7:1 the ink is "readable, but not well enough for people who don't
see well".

**Tests.** `tests/theme.rs`: all twenty instances pass all 32 pairs (every failure printed at
once); every token is in a pair or exempt, never both; pairs are distinct; built-in colours are
opaque except the shadow; shapes, names, identifiers, defaults and the mode resolution match the
ADR; custom themes resolve correctly; the check is exact at the threshold (`#767676` on white
passes, `#777777` fails); the ratio agrees with an oracle written from the WCAG text (the 0.03928
threshold of WCAG 2.0, compositing in floating point) on random colours. `tests/theme_no_alloc.rs`
proves that reading tokens, checking the contrast and resolving a custom theme never allocate.
Eight bugs were injected: seven were caught, one only after adding the threshold test; the eighth
(`<=` instead of `<`) is equivalent, because no 8-bit pair gives exactly 4.5.

No benchmark: there is no hot path yet. A token read is one field access, and a custom theme is
resolved once, when it is chosen.

#### The text tokens

Step F2.07c (ADR-0044 TX11, choice TD1), in `src/theme/text.rs`. A theme instance now has, next
to its colours and shapes, a **typography**: which bundled family each role of text uses, and the
scale of sizes. Two kinds of tokens are the theme's, one choice is the widget's:

- **Families** (`FamilyToken`): `Ui` (Inter), `Numeric` (Inter with tabular figures, so counters
  and bar numbers do not shift), `Code` (JetBrains Mono), `Music` (Bravura). A custom theme can
  change them, but only among the bundled `Family` values (ADR-0006).
- **Sizes** (`SizeToken`): caption 11, small 12, body 13, subheading 15, heading 18, title 22
  logical pixels, kept between `MIN_TEXT_SIZE` (6) and `MAX_TEXT_SIZE` (96).
- **Weights** (`Weight`): regular, semibold, bold, chosen by the widget (a heading is bold whatever
  the theme). A family without that weight uses its regular face.

```rust
let style = theme.text_style(FamilyToken::Ui, SizeToken::Heading, Weight::Bold);
shaper.layout(&faces, &title, style, None, &mut layout)?;
```

All ten built-in pairs share `Typography::DEFAULT`: they differ in colour and shape, not in
letters. A custom theme overrides with `Override::Family` and `Override::TextSize`, whose stable
names (`family-ui`, `size-body`…) are what the settings file of F2.12 will save. Unlike a colour, a
text token changes glyphs and positions, so changing it means laying the texts out again and
re-recording their segments (ADR-0044 TX9); nothing does that at run time yet, the theme editor of
F2.12b will. Tests in `tests/typography.rs`: the defaults of every pair, the faces and features
each style resolves to, the weight fallback, overrides (the later wins), the size range, each
token in its own slot, the stable names.

#### The density

Step F2.09a (ADR-0037, choice WB10), in `src/theme/density.rs`. A theme has a `Density`,
**comfortable** (the default of every built-in theme) or **compact**, which gives the `Spacing`
values the layout and the widgets read: the padding inside a control (10 / 6), four gaps (4, 8,
12, 16 / 2, 4, 8, 12) and the height of a control (28 / 22), in logical pixels. A custom theme
changes it with `Override::Density`. Like the text tokens, changing it re-lays out
(`Ui::set_theme`), it does not only redraw. The values are a first approval, to be tuned on real
panels.

#### The system's light/dark preference

When the user leaves the mode on *System* (the default), the interface must know whether the
operating system prefers light or dark, and follow it while the program runs (ADR-0014 §5). Step
F2.02b put this in `orchestra-ui`'s first platform module, `platform/appearance` (ADR-0038). The
theme system already had the other half: `ThemeMode::resolve` takes an `Option<Appearance>`,
where `None` means "the system said nothing" and gives dark. This module produces that `Option`
and its changes.

**One trait, one function.** `SystemAppearanceSource` is the only door; the crate-private
`observe_system()` starts the implementation of the platform the program was built for. Its only
caller is the window's event loop (F2.04b): on Windows and macOS the source works only inside a
running loop, so a public "give me the system's source" would always answer "nothing" there.
`observe` takes a callback and returns an `AppearanceWatch`:

```rust
// In the window's event loop (`window/shell.rs`), the first time it resumes:
let SystemObservation { watch, feed } = observe_system(
    event_loop.system_theme().map(appearance_from_winit), // always None on Linux
    Box::new(move |value| {
        // At each real change, on any thread: hand it to the event loop.
        let _closed = proxy.send_event(ShellEvent::SystemAppearance(value));
    }),
);
self.theme.set_system(watch.current()); // None → dark (ADR-0037 T9)
```

`current()` is the latest answer the caller has seen; `last_error()` says why the system did not
answer, for diagnostics (`SystemAppearanceError`: bus unreachable, read failed, unexpected type,
unknown number, observation broken, timeout, thread not started). None of these errors is ever a
failure for the user: each one simply means "no answer", so dark.

**Linux: the desktop portal.** The XDG desktop portal is a D-Bus service on the session bus, also
inside Flatpak. The file `portal.rs` talks to it with `zbus` 5.19, the same version and features
AccessKit uses, so the two will share one copy and one async stack (`async-io`, no `tokio`). The
order matters: first subscribe to the `SettingChanged` signal, then read the value with `ReadOne`
(or with the old `Read` on portals from before 2023, whose value is wrapped in one more variant).
Subscribed first, a change between the two steps cannot be lost: at worst it arrives twice. The
portal answers with a number: 1 is dark, 2 is light, and **0** ("no preference") is **light**,
because GNOME reports its default light style as 0 (owner's choice, ADR-0038 S4); any other
number counts as no answer. Everything runs on one thread, `orchestra-appearance`, which sleeps on
the D-Bus socket between changes: no polling, no CPU.

**Windows and macOS: winit, fed by the event loop.** On those systems `winit` already reads the
preference (the registry on Windows, `effectiveAppearance` on macOS) and reports its changes, with
no extra dependency and no polling (ADR-0038 S3, step F2.04b). But it answers only inside a
running event loop, and `winit` lives only in the `window` module (ADR-0040 W1). So `fed.rs` holds
a source that asks nothing itself: `FedSource::new(initial)` returns the source and the same
`Reporter` the portal's thread uses, and the event loop feeds it: `system_theme()` as the initial
value, then every `WindowEvent::ThemeChanged`. The rules below (repeats dropped, nothing after the
drop) therefore hold on all three platforms with one piece of code. On other systems (the BSDs)
`winit` says `None` and never changes it, so the fed source simply says "no answer" all session,
with no error. The program never calls `Window::set_theme` with a fixed value, because on Windows
and macOS that would stop `ThemeChanged`.

**The rules, in one place.** The thread-based machinery in `mod.rs` (`AppearanceWatch::spawn`
and the `Reporter` the source thread receives) applies four rules, so the platform code only
translates the system's messages:

1. startup never waits more than **250 ms** for the first answer (`FIRST_READ_TIMEOUT`; the
   startup budget is 3 s, and a missing portal can make D-Bus wait 25 s). A late answer arrives
   later through the callback, like a change;
2. only **real transitions** reach the callback: on the owner's desktop the portal sent each
   change three times, and the repeats are dropped;
3. an error becomes "no answer" and is kept in `last_error`;
4. after the watch is dropped the callback is never called again, not even once: it lives behind
   the same lock the reporter takes to call it. A lock is allowed here, because this is not the
   audio thread.

```rust
pub(crate) fn answer(&self, value: Option<Appearance>) {
    let mut state = self.shared.lock();
    if state.waiting {
        // The first answer, in time: it becomes the watch's initial value.
        state.waiting = false;
        state.delivered = value;
        self.shared.first_answer.notify_all();
    } else if state.delivered != value {
        // A real transition: repeats never reach the callback.
        state.delivered = value;
        if let Some(callback) = state.callback.as_mut() {
            callback(value);
        }
    }
}
```

**Tests.** `platform/appearance/tests.rs` checks the four rules on every platform with
*scripted* fake sources: the test sends commands to the source thread over a channel and waits
for each one to be done, so the order of events is exact and no test depends on timing. A first
answer in time, repeats, a late answer, a late `None`, a failure before the first answer (which
releases the caller at once), a failure while observing, the drop, a callback that panics. On
Linux, the decoding is tested on hand-built D-Bus values (the three numbers, unknown numbers, the
old `Read`'s extra variant, too many layers, wrong types). The fed source of Windows and macOS is
tested everywhere with a hand-fed reporter: the initial value is not a callback, repeats are
dropped, an answer before `observe` only updates the value, and nothing arrives after the drop. A
last test opens the real source and checks that it never hangs or panics, and that a feed exists
exactly where `winit` is the source: on CI there is no session bus, so on Linux the answer is
`None` with a reason. The real reading needs a desktop with a portal: the owner checked it by hand on
2026-11-10 (initial value and every change read correctly). No benchmark: there is no hot path,
just one read at startup and a message when the user flips a switch.

#### The drawing abstraction

Everything the interface will show, from a button to a page of score, is first described as a
list of **commands**, and only then turned into pixels by a **backend** (step F2.03, ADR-0039).
The module is `draw` in `orchestra-ui`; the only file that knows the drawing library is
`draw/skia.rs`.

**Segments.** A `DisplayList` is a sequence of segments, drawn in order (later ones on top). Each
piece of the interface records its own segment under an id of its choice (`SegmentId`); when it
changes, it records that segment again, and only the area the segment covered before and covers
now is damaged. The other segments are neither recorded again nor redrawn outside the damage.

```rust
let mut list = DisplayList::new();
list.record(SegmentId(1), |r| {
    let button = RoundedRect::new(Rect::new(10.0, 10.0, 110.0, 40.0), 6.0);
    r.fill_rounded_rect(button, ColorToken::Control);
    r.stroke_rounded_rect(button, StrokeStyle::new(1.0), ColorToken::ControlBorder);
});
let theme = BuiltInTheme::Studio.pair().instance(Appearance::Light);
let faces = orchestra_text::Faces::bundled()?;
let image = CpuRenderer::new(faces).render_to_image(&list, &theme, 120, 50, 1.0)?;
```

**Tokens, not colours.** Every paint is a theme token (`ColorToken`), with an optional extra
opacity. The backend looks the colour up in the theme when it draws, so the same list shows in
every theme, a theme change only redraws, and a literal colour cannot get into a drawing at all.
The only pixels that do not come from the theme are images.

**The commands.** Rectangles and rounded rectangles, filled or stroked; straight lines; paths
(lines, quadratic and cubic Béziers) filled with the non-zero or even-odd rule, or stroked with
caps and joins; a **shadow** (a blurred rounded rectangle); an **image** from the list's store
stretched into a rectangle; clips (rectangle or rounded rectangle) and transforms (translate and
uniform scale), pushed and popped. Text comes in F2.07. Coordinates are logical pixels; the
backend multiplies by the scale factor of the screen.

**Bounds and damage.** The recorder computes each command's bounds itself, including how far a
stroke or a shadow reaches, after the transforms and clips in effect; a shape that is clipped away
is not even recorded. The damage (`Damage`) is at most eight rectangles: a rectangle that touches
another is merged with it, and when a ninth would be needed the two whose union adds the least
area are merged. It lives in a fixed-size array, so adding damage never allocates. Every segment
keeps its own vectors, and the list keeps the recorder's stacks, so recording a segment again
with the same size does not allocate either.

**The backend.** `CpuRenderer` implements the `Renderer` trait with `tiny-skia`. For each damaged
rectangle (in device pixels, rounded outwards, plus one pixel for anti-aliasing) it draws into a
scratch buffer of that size, clears it with the theme's `surface`, replays only the segments and
the commands whose bounds meet it, and copies the result into the image. When the damage covers
more than half the frame, it draws the whole frame directly. The scratch buffer is not just the
damaged rectangle: it is grown to contain every command and clip that touches it (clamped to the
frame), and only the damaged rectangle is copied back. The reason was found by the owner in
F2.04a: `tiny-skia` anti-aliases a path differently when the path is cut by the edge of the pixmap
it draws into, so a notehead cut by a small scratch buffer got edge pixels up to 28 of 255 off.
Grown this way, every path is drawn exactly as in the full frame, shifted by whole pixels; a test
moves a disc over noteheads, a rounded clip and a large panel, and checks after every step that
the partial redraw equals a full drawing. Only the commands whose pixels depend on the pixmap grow
the area: anti-aliased paths (rounded rectangles, paths, slanted or round-capped lines), images
and clips. Snapped rectangles and lines, and shadows, give the same pixels in any pixmap, and a
shadow only computes the pixels that are copied back. The first version grew the area for
everything, and the demonstration's panel shadow made every pointer move cost 68 ms (seen by the
owner as a sluggish pointer); now a pointer move costs about 0.5 ms. Straight edges are **snapped** to
device pixels: a 1 px staff line or a widget border falls on exactly one row of pixels, never on
two half-transparent ones. Paths and rounded corners keep their anti-aliasing.

**Shadow cache (F2.06b, ADR-0043).** Step F2.06b tried a `vello_cpu` backend (ADR-0042) and
found that the spike's comparison had been unfair: our renderer recomputed every shadow pixel by
pixel at every frame, which was most of a full frame's cost (25.8 ms against 11.1 ms without the
shadow at 1080p, 83.5 against 23.8 ms at 4K). Without it `tiny-skia` was as fast as `vello_cpu`
at the curve accuracy the owner wanted, so ADR-0043 keeps `tiny-skia` and caches the shadow's
**coverage**: it depends only on the shape, radius and blur in the frame's device pixels, so
`compute_shadow` evaluates it once (up to 32 shadows are kept, the least recently used is evicted)
and each frame only blends it, row by row, with the same single rounding as before. The snapping
rules moved to `draw/snap.rs` on the way, ready for any future backend. The code follows K2 as
written: `CachedShadow::coverage` is a `Vec<f32>` with no colour in it, mixed into the pixmap
(scaled by the clip mask in effect) with one rounding to a byte.

Blending every pixel of the cached area turned out to be slow: on the development machine a full
1080p frame with a 1400 × 800 dialog took 31.6 ms against 3.8 ms without its shadow. Most of those
pixels are the shadow's **inside**, fully covered and hidden under the panel. So the cache also
keeps `full`, the rectangle where the coverage is full: `full_rect` takes the shape shrunk by
`3σ + radius` (there the ±3σ window never leaves the shape nor touches a rounded corner) and
checks every pixel of it against `FULL_COVERAGE` (1 − 0.25/255, so treating it as 1 moves a
channel by at most a quarter of a step). At full coverage the blend of a channel depends only on
the pixel's old value, so the frame fills that rectangle from a 256-entry table per channel
(`full_cover_table`, `fill_full_cover`) and blends only the soft band around it (`blend_span`):

```rust
for (from, to, full_cover) in [
    (col0, inner0, false),
    (inner0, inner1, true),
    (inner1, col1, false),
] {
```

`blend_over` also rounds with `(x + 0.5) as u8` instead of `round()`: on the baseline x86-64
target `round()` is a library call, four per pixel, and the saturating cast doubles as the clamp.
Measured afterwards: 7.3 ms for the dialog frame and 3.8 ms for a 240 × 320 menu (3.3 ms
without its shadow); the `draw_shadowed_panel_frame` benchmark went from 92.3 M to 17.7 M
instructions. The alternative of storing the shadow already coloured and letting
`tiny-skia` composite it (13.0 ms for the dialog, 1.57 steps from the formula because it rounds
twice) was dropped. The test `large_shadows_fill_their_full_part_exactly` checks a large
translucent shadow, with and without a clip cutting through it, against the formula, and that
the full rectangle is really used; it catches both a too-large full rectangle and a wrong
table.

**Shadows.** `tiny-skia` cannot blur, so `draw/shadow.rs` computes the coverage of a blurred
rounded rectangle for each pixel. Along x the integral is exact (two `erf` over the row, shortened
by the corner's circle); along y it uses twelve samples over ±3σ, divided by the share of the
Gaussian inside ±3σ so the inside of a shadow is fully covered. A plain rectangle is exact in both
directions (a product of two `erf` differences), and so is every point of a rounded rectangle whose
±3σ window does not reach a rounded corner: only four corner squares are sampled, so a large
shadow costs four `erf` per pixel almost everywhere (the demonstration's 960 × 600 frame went from
about 65 ms to 16 ms). Twelve samples were chosen by measuring against a brute-force integration:
four gave errors of 3.5 steps of 8-bit colour near the corners, twelve give at most 0.84.

**Headless.** `CpuRenderer::render_to_image` draws a list into an in-memory RGBA image (the
`Image` type, premultiplied alpha), with no window and no display. `Image::encode_png` turns it
into a PNG file in memory (F2.05, ADR-0041): `tiny-skia`'s own encoder, with the `png-format`
feature, divides each colour by alpha (PNG wants straight alpha) and compresses the rows. An
opaque image comes back byte for byte when decoded; a translucent pixel may be one unit off,
which no screenshot has (they are all opaque). A failure is the new `DrawError::PngEncoding`.

**Tests.** `tests/draw.rs` (28 tests) checks pixels exactly where the result is exact by design:
snapped rectangles and lines (odd and even widths, butt and square caps), hairlines that never
vanish, the scale factor, the tokens of two themes, opacity, the order of segments, damage after
re-recording and removing, redrawing only the damage (a marker pixel outside it survives), the
half-frame rule, nested clips, transforms closed automatically, bounds with stroke and shadow
reach, shadows (shaded inside, symmetric, fading), images, errors, the PNG round trip, a busy scene redrawn partially and repeatedly, the area of small
noteheads. A unit test in `skia.rs` keeps shadows within one step of the formula, computed and
cached. Two checks are independent of
the code's own logic: the area of an anti-aliased circle equals π·r² within 0.5 %, and drawing a
scene with every command only through its damage gives the same picture as drawing it whole.
`tests/draw_no_alloc.rs` proves that recording again and computing damage never allocate. Six
injected bugs were caught (one only after strengthening the snapping test).

**Benchmark** (`benches/draw.rs`, instruction counts): the Phase 0 reference scene, 10 staves ×
20 measures at 1920 × 1080, one segment per measure, with the 2000 symbols as filled paths since
glyphs come in F2.07.

| Case | Instructions | By the rule of F1.16c | Budget |
|---|---|---|---|
| `record_scene` | 2.7 M | ~2.7 ms | — |
| `draw_full_frame` | 84.6 M | ~85 ms | ≤ 33 M (30 fps in software) |
| `edit_one_note` | 0.61 M | ~0.6 ms | a small part of 50 ms |

Editing is cheap, as the segments intend. It cost 0.55 M before the fix of F2.04a: growing the
scratch buffer to the whole noteheads it cuts adds about 10 %, the price of exact pixels. A full frame is over its budget: 86 % of it is filling
the 2000 noteheads as anti-aliased paths, about 36 000 instructions each. Glyphs drawn from a
cache in F2.07 replace exactly that part (ADR-0012's spike measured 243 ms without a glyph cache
and 28.8 ms with one), so the full-frame budget is measured again there and in F2.23.

**Since F2.07c** the reference scene has its noteheads as Bravura glyphs from the cache (one
glyph run per measure, with the notehead's own box, `Faces::glyph_box`), the ten instrument names
and the bar numbers, and the cases are named `*_glyphs`:

| Case | Instructions | By the rule of F1.16c | Budget |
|---|---|---|---|
| `record_scene_glyphs` | 1.21 M | ~1.2 ms | — |
| `draw_full_frame_glyphs` | 17.13 M | ~17 ms | ≤ 33 M with the recording: 18.3 M |
| `edit_one_note_glyphs` | 0.25 M | ~0.25 ms | a small part of 50 ms |

The budget of ADR-0039 D10 holds with room to spare. With the face's box instead of the
notehead's own, an edit cost 1.77 M: Bravura's box is 2.75 em wide and 3.9 em tall, so every
measure's bounds covered its neighbours and the staves above and below.

#### Text in the display list: glyph runs and the glyph cache

Step F2.07b, part 2 (ADR-0044 TX6–TX9, choices TC1–TC10). Text reaches the screen in two steps:
`orchestra-text` shapes it into a `TextLayout` once (see that crate), and the recorder copies the
layout's glyphs into the segment as a **glyph run**, a new command of the list. Symbols placed one
by one (the noteheads of a measure) take the same road without shaping:

```rust
list.record(SegmentId(1), |r| {
    r.text(&layout, Point::new(20.0, 30.0), ColorToken::Text);
    r.glyphs(
        FaceId::Bravura,
        32.0,
        faces.bounds(FaceId::Bravura, 32.0)?,
        [(notehead, Point::new(40.0, 90.0))],
        ColorToken::Text,
    );
});
```

**Recording** (`draw/list.rs`, `draw/command.rs`). Every segment has a glyph arena next to its
path arena: one vector of glyph and position for all its runs, emptied and refilled at each
recording, so recording text does not allocate once it has grown (tested). A run's bounds come from
the layout (`TextLayout::bounds`: the glyph origins widened by the face's box) or, for `glyphs`,
from the box the caller passes, because the recorder has no fonts. An empty layout, a size that is
not finite and positive, or no glyph records nothing.

**Drawing** (`draw/skia.rs`, `draw/glyph_cache.rs`). The renderer now owns a copy of the faces,
`CpuRenderer::new(faces)` (the copy is a reference count), and reads the outline of a glyph it has
not seen yet. For each glyph it computes the origin in the frame's device pixels, rounds it to a
quarter of a pixel across and to a whole pixel down (TX7), and asks the cache for the mask of
(face, glyph, size in 1/64 px, quarter). A miss turns the outline, shifted by the quarter, into a
`tiny-skia` path filled with anti-aliasing into a mask just large enough; a hit is a hash lookup
with a small hasher of our own. The mask is then blended pixel by pixel with the paint's colour and
the clip in effect, rounded once per channel like the shadows; fully covered pixels of an opaque
colour are copied directly, with the same bytes. The rounding is done in the **frame's**
coordinates: a partial region starts at a whole pixel, so a glyph has the same pixels in a partial
redraw as in a full frame (tested byte for byte).

The cache holds at most 8 MB. When a new mask would exceed it, the least recently used masks go in
one batch, down to three quarters of the bound, so eviction (a sort) stays rare. A glyph whose mask
would be larger than 256 × 256 device pixels (a strong zoom) is not cached but filled as a path
every time; whether that happens depends on the scale, unknown at recording, so a glyph run always
counts as a shape to redraw whole in a partial region (`needs_whole_shape`), which is exact and,
for text, cheap. `glyph_cache.rs` knows nothing of `tiny-skia`: the renderer passes it the function
that rasterises, so `skia.rs` stays the only file that knows the library.

**The window** receives the faces through `WindowOptions::faces`: the application parses them once
and keeps its own copy to lay out its texts with the same fonts.

**Text contrast (TX6).** A table of 256 entries turns a glyph pixel's coverage into the cover the
blend uses, `c^(1/γ)` with γ = `TEXT_CONTRAST` = 1.45, chosen by the owner by eye among three
variants (1, 1.2, 1.45): a pixel half covered by a stroke is blended at 62 % instead of 50 %, which
keeps small text firm on dark surfaces.

**Tests** (`tests/text.rs`, `tests/draw_no_alloc.rs`, the unit tests of `glyph_cache.rs`): ink only
inside the run's bounds and the text colour at the darkest pixel; 200 labels drawn again from the
cache with the same bytes as a fresh renderer; a quarter pixel across changes the mask, half a
pixel down does not move the baseline; partial redraws equal to full frames, with glyphs from the
cache and with G clefs too large for it (a disc moving over them at 4× scale); clips; a theme change
that recolours the same coverage; the scale factor and scaling transforms; free glyphs drawn like
text; a glyph's ink where its outline is; the recorded bounds; no allocation when re-recording and
drawing from a warm cache; the cache's bound and eviction order. Twelve bugs were injected: eleven
were caught at first (three after the tests written for them); the twelfth, ignoring the contrast
table, was equivalent while γ was 1 and is caught, since γ is 1.45, by a unit test of the blend.

**Benchmarks** (`benches/draw.rs`): a 1920 × 1080 frame with 200 labels (about 6 600 glyphs) costs
≈ 15.5 M instructions with the cache warm and ≈ 20.2 M when the first frame fills it; most of it is
the blend, about 25 instructions a glyph pixel. The budget is checked on the reference scene in
F2.07c.

#### The widgets' core

Step F2.09a (ADR-0045, choices WB1–WB11), in `src/widget/`. The interface is a **retained tree of
widgets**: objects that live between frames with their state, their rectangle and their segment of
the display list. The application keeps one `Ui<M>` per window, where `M` is its own message type:

```rust
let mut ui = Ui::new(Flex::column(Space::M, Space::L), &theme, faces.clone());
let row = ui.add(ui.root(), Flex::row(Space::S, Space::None), LayoutProps::default())?;
let ok = ui.add(row, my_button, LayoutProps::default().width(Length::Fill(1.0)))?;
ui.layout(window_bounds, &mut list);      // on every size change
ui.input(&event, &mut list);              // for every input event
for message in ui.take_messages() { /* turn it into commands on the model */ }
```

**The arena** (`tree.rs`). Widgets live in a vector of slots: the boxed widget, its parent and
children, its layout props, its rectangle, the cache of its last measure, and two flags ("lay me
out again", "record me again"). A `WidgetId` comes from a counter and is never reused, so a stale ID
cannot reach another widget; it is also the widget's `SegmentId`. To measure a container, which
must measure its children in the same arena, the tree takes the widget out of its slot, calls it
with a context borrowing the arena, and puts it back: no reference counting, no interior
mutability. A widget implements `Widget<M>`: `measure`, `arrange`, `record`, `event`, `focusable`.

**Layout** (`layout.rs`). Two passes: measure (constraints down, sizes up) and arrange (rectangles
down). Each child has a width and a height rule, `Fixed`, `Content` or `Fill(weight)`, and an
alignment. Containers: `Flex` (a row or a column, with spacing and padding), `Stack` (children on
top of each other) and `Grid` (fixed, content and fill tracks, each child in its cell). Spacings
are `Space` values that follow the theme's density. Layout is **incremental**: a change marks the
widget and its ancestors; the next frame re-measures only those paths, the others answer from
their cache when their constraints are the same (a row's later siblings are measured again when
the space left for them changed), and arranging skips subtrees whose rectangle did not change.

**Routing** (`ui.rs`). Pointer events go to the topmost widget under the pointer and **bubble** to
its ancestors until one handles them (owner's precision WB7: pointer events bubble like keys and
the wheel). A widget that handles a press **captures** the pointer until the release. Entering
and leaving are generated when the widget under the pointer changes. Keys go to the focused widget
and bubble; an unhandled Tab moves the focus in tree order (Shift+Tab backwards, wrapping); a press
focuses the first focusable widget from the target up. A **modal layer** (`open_modal`) keeps the
focus inside and blocks pointer events outside it (precision WB9); closing it gives the focus back.
Routing allocates nothing. A frame lays out what needs it and re-records, in tree order, the
widgets marked for it, so a later sibling is drawn above an earlier one.

**Tests** (`tests/widgets.rs`, `tests/widgets_no_alloc.rs`): every container and size rule, the
incremental layout counted measure by measure, segments and damage, the topmost hit, bubbling to a
handling parent, capture during a drag, hover, focus by click and Tab, a handled Tab, the modal
trap and the focus given back, removal of a subtree, density, the wheel, the drawing order, and no
allocation while routing. Fourteen bugs were injected: all caught, one after a test written for
it (the drawing order). **Benchmarks** (`benches/widgets.rs`, 200 leaves in 40 rows, drawing
included): first frame 3.4 M instructions, a click **63 000**, a leaf that grows 116 000, a density
change laying everything out again 0.86 M. The target of ADR-0045 is 0.5 M per event.

#### Accessibility, labels and buttons

Step F2.09b (ADR-0045 WA5, choices WC1–WC10), in `src/widget/access.rs`, `label.rs`, `button.rs`
and the window. **AccessKit** (`accesskit` 0.25.2, `accesskit_winit` 0.34.2) enters the workspace
here, only in `orchestra-ui`.

**Widgets describe themselves in our own types.** A widget answers an `AccessRole` (group, label,
button, checkbox, switch, slider) and fills an `AccessInfo` (name, on/off, value, disabled,
clickable); `access.rs` is the only file that builds AccessKit's nodes, as `orchestra-text` keeps
`skrifa` out of the interface, so an AccessKit update touches one file. The tree has a window node
(ID 0, named after the window's title, `Ui::set_title`) whose child is the root widget, then one
node per widget with its role, bounds and children.

**Incremental updates.** `Ui::take_access_update()` gives the whole tree the first time (or after
`Ui::reset_access`, when an assistive technology connects), then only the nodes of widgets that
were re-recorded or moved, and of parents whose children changed, always with the focus. Actions
come back through `Ui::access_action`: a click becomes `WidgetEvent::Activate` for the target, a
focus request moves the focus.

**The window.** `WindowApp` gains `access_update(full)` and `access_action(action, list)`, with
defaults (a window-only tree, nothing done). The shell creates the adapter in the preparation hook
of ADR-0040 W7 (it panics if the window was ever shown), with its requests arriving through our
`EventLoopProxy` (`ShellEvent::Access`); it passes every window event to the adapter, sends the
whole tree when asked, and after every damaging event sends the changes, only while an assistive
technology listens. This part cannot be tried in the sandbox (no display): the owner checks it
with Orca once real widgets are in the window (F2.09c).

**Label.** Text already localised by the application, in the theme's text tokens (family, size,
weight), `text` or `text-muted`, optionally wrapping at its parent's width. It is laid out again
only when its text, its wrapping width or the theme's text tokens change (a text generation counter
that `Ui::set_theme` advances). The interface owns the faces and one shaper (`Ui::new(root, &theme,
faces)`), reached by widgets through `LayoutCx::lay_out_text`.

**Button.** `Button::new(text, message)`, plain or primary (accent). Height `control-height`,
padding `control-padding`, radius and focus ring from the shape tokens (now in `RecordCx`). A press
captures the pointer and shows it pressed; the release activates it only over the button; Enter or
Space activate it when focused; AccessKit's click too. Disabled, it handles nothing, takes no focus
and uses `text-disabled`.

```rust
let ok = ui.add(row, Button::new(localizer.format("dialog-ok", None)?, Msg::Ok)
    .kind(ButtonKind::Primary), LayoutProps::default())?;
```

**Tests** (`tests/controls.rs`, 12 cases): label size, wrapping, new text, new text tokens; button
size, click, cancel by dragging out, Enter and Space, disabled, the looks of normal, pressed and
primary, the focus ring; the whole accessibility tree, incremental updates (nothing, a focus, a
disabled button, a reset), children in order and an addition resending the parent, AccessKit's
click and focus. Fourteen injected bugs, all caught (two after the test written for them).

**Benchmarks** (`benches/widgets.rs`, group `controls`: 40 rows of a label and four buttons): first
frame with the whole accessibility tree 63.3 M instructions; the whole tree again 0.34 M; a click on
a button (the pointer entering, the press, the release, three redraws of the button, and the
accessibility update) **2.7 M**, about 0.9 M per redraw, almost all of it `tiny-skia` filling and
stroking the anti-aliased rounded rectangle. That is above ADR-0045's target of 0.5 M per event;
the owner chose to cache shapes (below).

**The shape cache** (F2.09b2, owner's choice after the measurement). Anti-aliased rounded
rectangles, filled or stroked, are drawn from a second mask cache (`MaskCache<ShapeKey>`, 4 MB, the
same code as the glyph cache made generic over its key): the key is the size, radius and stroke
width in device pixels, the stroke's join and the sub-pixel phase of the corner, as exact `f32`
bits, and the mask is rasterised from those numbers only (a stroke turned into a fillable outline
by `tiny-skia`), so two shapes with the same key always get the same pixels. Shapes wider or taller
than 512 device pixels (a large panel at a high scale) are still filled as paths. Every control is
a rounded rectangle, and filling it as a path was most of a redraw: a click on a real button went
from 2.7 M to **1.12 M instructions** for its three redraws, about 0.37 M each, within ADR-0045's
0.5 M; the shadowed panel frame improved by 2%. `tests/draw.rs` compares cached shapes with
`tiny-skia` drawing them directly at fractional positions and three scales (within 3 steps of 255,
but for a few corner pixels of curved strokes whose outline `tiny-skia` subdivides slightly
differently at other absolute coordinates) and checks the clip; seven injected bugs, all caught
(one after the clip test written for it).

#### What the controls share: hit tests, inner borders, clicks

Fourth codebase review (2026-12-01, points A1–A4, approved by the owner), in `orchestra-ui`:
`src/draw/geometry.rs`, `src/widget/look.rs`, `src/widget/click.rs` (new) and the widgets that
used their own copies. Nothing changes on screen; four pieces of code that every control repeated
now live in one place each.

**One hit test: `Rect::contains`.** Seven widgets (button, drop-down, window buttons, text field,
scroll area, splitter, and the interface's own hit test in `ui.rs`) had a private function with
the same line, and the switch wrote it inline. It is now a method of the rectangle: the left and
top edges are in, the right and bottom ones out, so two rectangles that touch never both contain
a point. The colour picker keeps its own test with every edge included, on purpose (a press on the
square's last pixel still picks it). The theme editor's swatch buttons used edges included for
their clicks; they now follow the rule of every other button.

**One inner border: `look::inner_border`.** Nine controls and panels (buttons, fields, drop-downs,
the shortcut capture, swatches, menus, tooltips, dialogs) drew their frame with the same formula:
a rounded rectangle shrunk by half the line's width, its radius shrunk too, so the line's outer
side lies exactly on the edge. Each now calls

```rust
pub(crate) fn inner_border(
    recorder: &mut Recorder<'_>,
    rect: Rect,
    radius: f32,
    width: f32,
    token: ColorToken,
)
```

next to `look::focus_ring`, with its own width (the line width, or the dialog frame's) and token.

**One click rule: `Clickable`.** Buttons, the title bar's window buttons, check boxes and switches,
and the swatch buttons all repeated the same `match` arms: the hover on entering and leaving, the
press that arms, the release that clicks only on the control (dragging off cancels). The new
module `click.rs` keeps that state machine in a small value, `Clickable` (two flags, no
allocation), which each widget asks first:

```rust
let looks = Looks { hover: true, press: true };
match self.click.pointer(cx, event, looks) {
    Click::Clicked => {
        self.activate(cx);
        return Handled::Yes;
    }
    Click::Handled => return Handled::Yes,
    Click::NotMine => {}
}
```

`Looks` says which states are drawn, so only those ask for a new picture: a switch looks the same
pressed and hovered, so its press records nothing, as before; a swatch draws neither. What a click
does (send a message, ask the window, flip the switch) and the keys stay in each widget. The drop-
down is not one of them: it opens on the press, as menus do. A wrapper widget was rejected: it
would add a level to the widget tree and to the accessibility tree for every button.

**Swatches.** `Swatch` and `SwatchButton` share `measure_square` and `draw_square` instead of two
copies of their size and their picture.

Tests: the whole `orchestra-ui` and `orchestra-app` suites, unchanged (pixels, clicks, keys,
accessibility); the benchmark gate of the pull request compares the instruction counts with
`main`.

#### Check boxes, switches and sliders; the Playback preview

Step F2.09c (choices WD1–WD8), in `src/widget/toggle.rs`, `slider.rs`, `look.rs` and the
application's `demo.rs`.

**Check box and switch** are one type, `Toggle` (`Toggle::checkbox`, `Toggle::switch`), with their
label inside the control: a click anywhere on it toggles, a release outside cancels, Space and
AccessKit's click toggle when focused. Each change sends the message the application builds from
the new state (`fn(bool) -> M`); the application owns the setting and can show another state with
`set_on`. A check box is a box of 4/7 of the control height (`accent` with an `on-accent` check mark
when on); a switch is a pill twice as wide with a knob (on: `accent`, knob on the right). The focus
ring (`look.rs`, shared with buttons) surrounds the box or the track.

**Slider**: a value from a minimum to a maximum by a step, always on the grid and in the range.
A press moves the value under the pointer and captures it; the drag follows the pointer also
outside the slider; the arrows move one step (the coarse step since F2.09c2, below), Page Up/Down ten, Home/End to the ends; AccessKit's
increase, decrease and set value work too (new `WidgetEvent::Increment`, `Decrement`, `SetValue`,
and `AccessInfo::range`). A slider has no text of its own, so `labelled(name)` gives it the name of
the label shown next to it, which a screen reader announces. Each change sends `fn(f64) -> M`.
Two details keep a drag cheap: the coloured part of the track is a fixed rounded cap plus a plain
rectangle (a rounded rectangle of varying width would be a new shape for the cache at every move),
and the thumb sits on quarter pixels (its few positions stay cached): a drag move costs **0.22 M
instructions** with drawing and the accessibility update (0.55 M before).

**The Playback preview.** The demonstration window is now built with real widgets: the title
*Playback*, the check box *Metronome*, the switch *Count-in*, the slider *Metronome volume* (named
for assistive technologies), the buttons *Restore defaults* and *OK*, and the staff with Bravura
noteheads as a widget of its own (`StaffPreview`). Every text comes from the catalogues
(`DemoTexts`): the six new messages and their glossary entries (playback, metronome, count-in,
volume, restore defaults, OK) were researched in MuseScore's and Ardour's UI catalogues and in
Logic's and Cubase's manuals and approved by the owner; count-in is marked for review by
native-speaking musicians (sources disagree in German and Spanish). *Restore defaults* sets the
controls back, the application changing widgets through `widget_mut` and `request_record`.

```rust
let volume = ui.add(
    volume_row,
    Slider::new(0.0, 100.0, 1.0, DEFAULT_VOLUME, DemoMessage::Volume).labelled(texts.volume.clone()),
    content.width(Length::Fill(1.0)),
)?;
```

**Tests**: `tests/controls.rs` (check box by label, Space and AccessKit; switch looks; disabled;
cancel by dragging out; slider drag, snap and clamp; keyboard and AccessKit value actions; the
nodes' roles, names, values and ranges) and `crates/app/tests/demo.rs` (every control named in the
accessibility tree; *Restore defaults*). Fourteen injected bugs, all caught (one after the cancel
test written for it). The window side of AccessKit is checked by the owner with Orca.

#### Value-control conventions: wheel, double click, fine adjustment

Step F2.09c2 (ADR-0046, choices WE1–WE7), asked by the owner for **every** slider and knob of the
program: in `src/widget/slider.rs`, `src/widget/ui.rs`, `src/widget/tree.rs` and
`src/window/input.rs`.

- **Wheel** (V2): with the pointer over a slider, without the focus, each notch moves the *coarse
  step*, 2% of the range rounded to whole steps (at least one). A touchpad's pixels count 40 to a
  notch and the remainder is kept; turning the other way drops it. The slider keeps the wheel even
  at its ends, so the area around never scrolls under it, except with **Shift**: Shift+wheel
  bubbles to the scroll area (V5).
- **Fine adjustment** (V3): with the primary modifier (Ctrl, ⌘ on macOS) a notch or an arrow
  moves one step, and a drag moves a tenth as fast without jumping to the pointer on the press. The
  drag is relative to an anchor; pressing or releasing the modifier mid-drag re-anchors it at the
  last position and the value reached, so the value never jumps.
- **Double click** (V4): back to the default value, the initial one or the one given with
  `default_value`. The second press starts no drag.
- **Keyboard** (V6): the arrows now move the coarse step (one step with the modifier); Page Up/Down
  ten steps, Home/End to the ends, as before.

Two pieces of the toolkit make it possible. The window counts clicks with a `ClickCounter` (same
button, within 400 ms and 4 logical pixels) and every `PointerButton` event carries `clicks` (a
release carries its press's count). The interface keeps the modifiers held, from the window's
modifier and key events, and hands them to every event's context, pointer events included; it
forgets them when the window loses the focus, so a Ctrl held during an Alt+Tab does not stay
"stuck":

```rust
WidgetEvent::Wheel { delta, .. } => self.wheel(cx, delta),
// ...
fn wheel(&mut self, cx: &mut EventCx<'_, M>, delta: WheelDelta) -> Handled {
    let modifiers = cx.modifiers();
    if modifiers.shift {
        return Handled::No;
    }
    let notches = self.notches(delta);
    if notches != 0.0 {
        let target = self.value + f64::from(notches) * self.notch(modifiers.primary);
        self.change(cx, target);
    }
    Handled::Yes
}
```

**Tests**: `tests/controls.rs` (wheel by notches and pixels, remainder and reversal, the modifier,
Shift; the coarse step's rounding; double click with and without `default_value`; fine drag speed
and re-anchoring both ways; modifiers forgotten on focus loss) and the click counter's unit test.
Twenty-five injected bugs: twenty-four caught (three after the tests written for them), one equivalent (a redundant line, removed). The benchmark `slider_wheel_notch` measures one notch: **0.36 M instructions** with drawing and the accessibility update (the slider is focused by its earlier press, so its focus ring is drawn again too), within the 0.5 M of ADR-0045; a drag move stays at 0.22 M.

#### The colour picker and the widgets' pictures

**Why pictures** (SCALETTA F2.12b3a, precisions of ADR-0039 D4 and ADR-0045 approved by the owner on
2026-11-26). The drawing carries theme tokens only (ADR-0039 D3), so no widget can paint a colour of
its own; the only other pixels are pictures, kept in the display list's store. A colour picker must
show any colour, so it makes its gradients as pictures. Until now no widget could hand a picture to
the list: now a widget answers `Widget::take_images` with its pictures when they changed, and asks to
be recorded again when they change:

```rust
fn take_images(&mut self) -> Option<Vec<Image>> {
    if !self.pictures_changed {
        return None;
    }
    self.pictures_changed = false;
    // … the square (reused while the hue is the same), the hue strip, the transparency strip,
    // the swatches: four pictures 64 pixels across
}
```

Just before recording the widget, the interface takes them (`ui.rs`, the recording walk and
`store_images`): each goes in place of the widget's earlier picture of the same index with the new
`DisplayList::replace_image` (same id, new pixels, so the store does not grow while the user drags),
or as a new one; the extra ones are freed, and all of them when the widget is removed. Their ids reach
`record` in `RecordCx::images` (at most `MAX_WIDGET_IMAGES`, 4), and the widget draws them with
`Recorder::image`; the renderer stretches them with bilinear filtering.

**The picker** (`crates/ui/src/widget/color_picker.rs`, `ColorPicker`). One widget, from top to
bottom: the square (brightness upwards, intensity to the right), the hue strip, the transparency
strip only when the application asks (`with_alpha`), and the two swatches, before and now. It keeps
its own hue, saturation and value (`Hsv`), not only the colour, so a grey does not lose the hue the
user was on. The pictures are 64 pixels across: the square (64 × 64) is rebuilt only when the hue
changes, the strips and the swatches are 64 × 1; the checkerboard behind transparency, the outlines
and the markers are drawn with tokens. A press jumps to the pointer and captures it, a drag follows,
the modifier of fine adjustment makes it a tenth as fast (ADR-0046 V3). From the keyboard the widget
has parts: Tab and Shift+Tab move between them before leaving the widget; the arrows move the
intensity and the brightness in the square, the value on a strip, by 4% (6° of hue), 1% (1°) with
the fine modifier; Home and End go to the ends. Assistive technologies hear the part with the focus
as a slider (its name, its value and range) with the colour's code as the description. Each change
emits the application's message with the new colour.

**Tests and measures.** `crates/ui/tests/color_picker.rs` (7): HSV there and back for a grid of the
colour cube, a press and a drag (captured outside the widget, the hue kept through black), a fine
drag a tenth as fast, the keyboard and Tab through the parts and out, no transparency strip unless
asked, the pictures drawn (the square's corner really red), replaced without growing the store and
freed with the widget, what assistive technologies hear. Five injected bugs were caught. The
benchmarks `picker_square_drag_move` and `picker_hue_drag_move` (`benches/widgets.rs`) measure one
move of a drag, pictures, drawing and accessibility included: about 8.9 and 10.4 million
instructions (the hue strip rebuilds the square).

#### Scroll areas and splitters

Step F2.09d (choices WF1–WF8 and their precisions, in ADR-0045, ADR-0043 and ADR-0046), in
`src/widget/scroll.rs`, `src/widget/splitter.rs`, `src/widget/ui.rs`, `src/widget/tree.rs`,
`src/widget/access.rs`, `src/draw/list.rs`, `src/draw/skia.rs` and the application's `demo.rs`.

**How a scroll area scrolls (WF1).** Widget rectangles stay in logical pixels of the window. A
`ScrollArea` (`vertical()`, `horizontal()`, `both()`) has one child, its content, and keeps an
*offset*; scrolling changes the offset and asks to be **arranged again** in the rectangle it already
has (`EventCx::request_arrange`, new): the content is placed at `viewport − offset`, its descendants
get their new rectangles and are recorded again. Nothing above the area is measured again. The
alternative (content in coordinates of its own, with an offset in the display list) was set aside:
it makes the list no longer flat, and both ways redraw the whole viewport at every step, which is
the real cost.

**Clipping.** Two new hooks of the `Widget` trait: `child_clip` (the rectangle a widget's children
can be seen in; the area answers its viewport) and `scroll_into_view` (below). The recording walk of
`Ui::frame` carries each widget's **clip**, the intersection of its ancestors' `child_clip`, and
keeps it in its slot:
- a widget whose rectangle is entirely inside its clip (focus ring included) is recorded without
  the clip, unless what it **drew** reaches outside it (`DisplayList::record_inside`, below);
- one crossing the clip's edge is recorded inside a clip command;
- one entirely outside records an empty segment (its old pixels are damaged and cleared);
- one whose clip changed (the area grew, for instance) is recorded again even if it did not move;
- hit testing ignores a widget where it cannot be seen, so the content under a scroll bar is not
  reachable.

```rust
match clip {
    None => list.record(segment, |recorder| widget.record(&cx, recorder)),
    Some(clip) if encloses(clip, reach) => {
        list.record(segment, |recorder| widget.record(&cx, recorder));
    }
    Some(clip) if !reach.intersects(&clip) => {
        list.record(segment, |_| {});
    }
    Some(clip) => list.record(segment, |recorder| {
        recorder.push_clip_rect(clip);
        widget.record(&cx, recorder);
        recorder.pop_clip();
    }),
}
```

**Drawing wider than its rectangle (fix after F2.10b2).** The rectangle is only a guess of where a
widget draws: a label given less width than its text (the options' pane narrowed by the splitter)
still draws the whole text. Deciding from the rectangle alone let that text cross the divider into
the staff's pane, as the owner saw on screen. So a widget whose rectangle is inside goes through
`DisplayList::record_inside`, which records it without the clip, looks at the **bounds of the
commands** it recorded (exact, computed anyway for the damage) and, only when they leave the clip,
records it again inside it. Only the old area and the final one are damaged: the unclipped attempt
leaves no trace. The common case costs one comparison of rectangles; the rare widget that spills
over is recorded twice. `record` and `record_inside` share three small helpers (`slot`, `bounds_at`,
`fill`), marked `#[inline]` so that splitting `record` does not cost the plain recording path
anything. The test `drawing_wider_than_its_rectangle_stays_inside_its_pane`
(`tests/scrolling.rs`) checks the pixels beyond the pane and the damage. One case stays decided by
the rectangle: a widget entirely outside its clip records nothing, even if its drawing would
reach back in (it has been scrolled away).

```rust
let mut new_bounds = self.fill(index, &draw);
let inside = new_bounds.is_empty()
    || (new_bounds.x0 >= clip.x0
        && new_bounds.y0 >= clip.y0
        && new_bounds.x1 <= clip.x1
        && new_bounds.y1 <= clip.y1);
if !inside {
    new_bounds = self.fill(index, |recorder| {
        recorder.push_clip_rect(clip);
        draw(recorder);
        recorder.pop_clip();
    });
}
```

In the demonstration the options' pane also keeps at least 160 logical pixels
(`OPTIONS_MIN_WIDTH`, `Splitter::minimum_sizes`): with the default 48 every label was cut to a
few letters. Since step F2.09f the labels are shortened with an ellipsis (see "Texts shortened
with an ellipsis" below); the minimum stays, to keep enough of each label readable.

**What the measures taught (WF2).** The first version clipped every widget of the area: one wheel
notch on 200 real widgets cost **397 M instructions**, against a budget of 33 M (a frame at 30 fps
in software). The cause: the renderer builds a clip mask **the size of the frame** for every clip it
replays. Three changes brought it to **17.7 M**:
1. only the widgets crossing the viewport's edge are clipped (38.3 M);
2. the recorder drops a clip in which nothing was drawn (a container records nothing);
3. the renderer keeps the mask of the last outermost rectangular clip of the region it is drawing
   and reuses it for the next segment with the same rectangle (`clip_cache`, a precision of
   ADR-0043 chosen by the owner): the ten segments crossing the edge share one mask.

Since F2.21a2 a mask is not even read for the simplest shapes: when the only clip in effect is that
outermost rectangle, a filled rectangle, a rectangle's outline and a straight line are intersected
with it and filled without a mask (`fill_device_rect`, `rect_clip`). The pixels are the same (the
mask is 255 inside the snapped rectangle, 0 outside), but tiny-skia fills a rectangle with a mask
through its general pipeline, pixel by pixel, over the whole rectangle: a page of the notation view
cost 19 M instructions that way. Nested and rounded clips keep the mask. The test
`a_single_rectangular_clip_cuts_fills_outlines_and_lines_exactly` (`tests/draw.rs`) checks the
pixels inside and outside such a clip for a fill, an outline and a line.

Without any mask the same notch costs 14.4 M: what remains is redrawing the viewport. Carrying
the clip costs every frame a little: the core benchmark's click (241 widgets, no scroll area)
went from 63 500 to 70 100 instructions, accepted as the price of clipping (ADR-0017's trailer);
leaves are not asked for a clip, which had cost 18 000.

**Sizes and bars (WF4).** The area measures its content by the content's own size rules (`Fixed`
exact, `Fill` at least the viewport, `Content` free in the directions that scroll and up to the
viewport in the others) and shows a bar only in a direction where the content is larger; a bar takes
room from the viewport, which can make the other bar necessary (the fitting loop runs at most three
rounds, bars are only added). Bars are classic and always visible when needed, as thick as the
medium gap of the density (12 px comfortable, 8 compact): a `surface-sunken` track and a rounded
`control-border` thumb, `text-muted` under the pointer or dragged. Content whose controls touch its
edges needs a padding at least as wide as the focus ring, which the viewport would otherwise cut.

**Input (WF3, WF5).**
- Wheel: a notch is three lines (a line is the control height), touchpad pixels are used as they
  come; with Shift the movement becomes horizontal **only in an area that scrolls horizontally**
  (in a vertical one it stays vertical, so Shift+wheel over a slider always scrolls the panel,
  ADR-0046 V5). An area that cannot move lets the wheel bubble: at its end, the area around it
  scrolls.
- Bars: drag the thumb (proportionally, with capture), press on the track to move one page.
- Keyboard: arrows (a line), Page Up/Down (the viewport less a line), Home/End. They work when a key
  pressed on a widget inside is not handled there and bubbles up, and when the area itself is
  focused (`focusable()`, for content with nothing focusable).
- Focus: when Tab (or the application, or a screen reader) moves the focus to a hidden widget, the
  interface asks the areas around it, innermost first, to bring it into view; a widget taller than
  the viewport is shown from its top.

**Accessibility (WF7).** A `ScrollView` node that clips its children, with the offsets and their
limits; the actions to scroll up, down, left and right (by a line, or a page when the screen
reader asks), offered only where there is somewhere to go; every widget accepts "scroll into view".

**The splitter (WF6).** `Splitter::new(axis, fraction)` with two panes as children: the value is
the first pane's share of the space (0–1, announced as a percentage), so both panes follow a resize;
each pane keeps a minimum (48 px by default, `minimum_sizes`). It follows the value-control
conventions: drag with capture and fine drag with the primary modifier, double click to the default
(`default_fraction`), arrows when focused (2%, 0.5% with the modifier), Page Up/Down, Home/End,
AccessKit's increase, decrease and set value; `on_change` sends the new share. Two exceptions, each
written in its documentation: a drag is not snapped to the step (the divider stays under the
pointer), and **the wheel does not move it** (ADR-0046 V1 exception: the band is a few pixels wide,
the first notch would move it from under the pointer and the next would scroll the pane below).
In Tab order it sits **between** its panes, thanks to the new hook `tab_after_child`. Looks: a
`border` line in the middle of a band as wide as the small gap (at least 6 px); since F2.09e a
neutral `control-border` line under the pointer and two pixels of `accent` while dragged (next
section).

**The Playback preview (WF8)** now has the title above a splitter: the options on the left in a
vertical scroll area, the staff on the right in an area scrolling both ways (in a small window the
staff is wider than its pane).

**Tests**: `tests/scrolling.rs` (bars and sizes, wheel, Shift, bubbling between nested areas,
clipping of drawing and pointer, growing area, thumb drag, track paging, keys, a focusable area,
Tab and a tall widget brought into view, a slider inside, the accessibility node and its actions;
the splitter's shares and minimums, drag and fine drag, double click, wheel left to the area, keys
only when focused, Tab order, node and actions, looks; the renderer's clip cache), a unit test of
AccessKit's scroll requests, `tests/widgets_no_alloc.rs` (scrolling and moving the divider do not
allocate) and `crates/app/tests/demo.rs` (the two panes). Twenty-three injected bugs: twenty-one
caught (six after the tests written for them), two without a visible effect (the fitting loop's
"bars only grow" guard, and the clip cache in a nested case, which only costs speed). Benchmarks:
`scroll_wheel_notch` **17.7 M** and `splitter_drag_move` **19.1 M** instructions (moving the divider
moves every widget of the pane).

**The pointer's shape** came in the next step, F2.09e (next section): over the band the pointer
becomes a double arrow.

#### The pointer's shape

Step F2.09e (a precision of ADR-0045 WA3 and of ADR-0040 W1), in `src/window/pointer.rs` (new),
`src/widget/tree.rs`, `src/widget/ui.rs`, `src/widget/splitter.rs`, `src/window/mod.rs`,
`src/window/shell.rs` and the application's `demo.rs`. Before it, the divider of a splitter showed
the ordinary arrow and was hard to find.

**Our own type.** `PointerShape` is an enum of ours, as the input events and the accessibility
roles are: widgets never see `winit`, and one function (`pointer::to_winit`) translates it. Only
the shapes in use exist: `Default` (the arrow), `ResizeColumn` and `ResizeRow`. They become
`winit`'s `ColResize` and `RowResize`, the CSS names of a divider between columns or rows, which
`winit` turns into the native shape everywhere (the west-east and north-south arrows on Windows,
`resizeLeftRight` and `resizeUpDown` on macOS, the cursor theme's `col-resize` and `row-resize`
on X11 and Wayland). The text beam will come with the text field (F2.10), the window's edges and
corners with our own title bar (F2.11b), the wait shape `Wait` with the project worker thread
(F2.14a, see *The project worker thread*). Buttons keep the arrow, as on every desktop: the
pointing hand belongs to links (owner's choice).

**Who decides.** A new hook of the `Widget` trait, `pointer_shape(point)`, answers a shape or
`None` ("my parent decides", the default). The answer depends on the point, because the divider
is a band inside the splitter, not a child of its own:

```rust
fn pointer_shape(&self, point: Point) -> Option<PointerShape> {
    if self.drag.is_none() && !inside(self.handle, point) {
        return None;
    }
    Some(match self.axis {
        Axis::Horizontal => PointerShape::ResizeColumn,
        Axis::Vertical => PointerShape::ResizeRow,
    })
}
```

`Ui::pointer_shape` asks at the moment, with the current rectangles:
- during a capture (a drag), **only the capturing widget**, wherever the pointer is: dragging the
  divider past its limit, or out of the window, keeps the double arrow until the release; a widget
  that captured the pointer and answers nothing gives the arrow, even over a divider, because the
  divider will not get the release;
- otherwise the **hovered widget, then its ancestors**, until one answers (the bubbling of the
  pointer's events, WB7): the innermost answer wins, and the walk stops at the root of the open
  modal layer, so what lies behind a dialog has no say; over what the dialog blocks, and outside
  the window, nothing is hovered: the arrow;
- a disabled widget answers `None`: a shape promises an action.

**The window.** `WindowApp` has a new method, `pointer_shape`, with the arrow as its default; an
app built on `Ui` answers `self.ui.pointer_shape()`. The window asks after every input event,
after every layout and after every assistive-technology action, and calls `Window::set_cursor`
**only when the answer changed**: pointer moves arrive by the hundred per second, and every call
goes to the display server. Nothing special happens when the pointer leaves the window and
comes back: the shape belongs to the window, and the system shows it again on re-entry.

**A quieter divider.** Trying the step, the owner found the hover's three pixels of `accent` too
loud now that the pointer itself changes. By the owner's choice the line stays one pixel under the
pointer and only turns `control-border` (a neutral shade a little stronger than `border`); the
accent, two pixels, is kept for the drag, the action in progress. The look test of
`tests/scrolling.rs` checks the three states pixel by pixel.

**The focus ring inside the band (fix after F2.15).** Checking milestone M2A, the owner saw the
divider's focus ring touch the content beside it, on Linux and on Windows. The cause: `record`
handed `look::focus_ring` the band pulled in by one pixel, but that helper strokes its ring
`1 + width / 2` pixels *outside* the rectangle it is given, so with the 2 px focus width of every
built-in theme the ring fell entirely outside the band, two pixels into each pane. The band was
also too thin to hold it (the small gap, 8 px in comfortable density). The owner chose to keep the
ring and widen the band just enough (option A; rejected: a different focus sign for the divider
alone, which would look like the drag, and a margin inside the panes):

```rust
fn handle_for(gap: f32, focus_width: u8) -> f32 {
    let ring = f32::from(focus_width.max(1));
    let room = 2.0 * (RING_MARGIN + ring + RING_GAP) + LINE_ROOM;
    gap.max(MIN_HANDLE).max(room)
}
```

On each side of the line: one pixel of margin from the pane, the ring, one pixel of room; the
line's room is two pixels, the drag's width, because a press gives the splitter the focus and the
drag's line and the ring are seen together. With the built-in themes that is 10 logical pixels
(18 with the largest focus width a custom theme may choose, 6). `ring_rect` pulls the band in by
`1 + 1 + width`, so the ring's outer edge lands one pixel inside the band, on whole pixels. The
band is the same with and without the focus, so taking the focus never moves the panes.

The band's width now depends on a shape token, which until now only recording read. So the shape
tokens moved from `Ui` into the widget tree (one copy, read by layout and recording alike),
`LayoutCx::shape()` gives them to a widget's `measure` and `arrange`, and `Ui::set_theme` lays
everything out again when the focus width changes (any other shape change still only records
again). Tests in `tests/scrolling.rs`: the ring inside the band pixel by pixel, at rest and while
dragged, with the panes' edges untouched and the panes not moving when the focus leaves; a
6 px focus width applied with `set_theme` widening the band to 18 px at once and back; the same
rule for panes one above the other. The splitter tests, `tests/pointer.rs` and
`crates/app/tests/demo.rs` now count a 10 px band. The old placement and a `set_theme` that does not lay out again, injected, were
caught.

**Tests and cost.** `tests/pointer.rs` (seven cases: a new interface shows the arrow; the band of
panes side by side, edges included, and of panes one above the other; out of the window; a drag
that keeps its shape past the limits and loses it at the release; a capture by a pane over the
band; the innermost answer winning over an ancestor's; a modal layer as the top of the walk and a
block for the rest), a unit test of the translation to `winit`, the question asked after every
event in `tests/widgets_no_alloc.rs` (no allocation), and `crates/app/tests/demo.rs` (sweeping
the Playback preview, exactly the 8 pixels of the divider's band give the double arrow; 10 since
the fix of the focus ring below). Two injected bugs (the drag rule removed, the
walk not stopping at the modal layer) were both caught. The benchmark
`pointer_shape_over_a_widget` asks once with the pointer over a widget of the scrolled content,
the longest walk of that window (six widgets, nobody answering): **621 instructions**, far below
the 0.5 M of an event. What the system then draws cannot be tested without a display: the owner
checks it by hand.

#### The text field's editing core

Step F2.10b1 (ADR-0047, the text field), in `orchestra-text` (`src/boundary.rs` new,
`src/layout.rs`, `src/wrap.rs`) and `orchestra-ui` (`src/widget/edit/` new: `mod.rs`, `keys.rs`,
`history.rs`; `src/window/input.rs`, `src/window/shell.rs`, `src/widget/tree.rs`,
`src/widget/ui.rs`). Everything here works without a window: the widget that draws it comes in
F2.10b2.

**Where a caret may stand (TF1).** Every offset is a UTF-8 byte offset, always on a **grapheme**
boundary: `é` written as `e` plus an accent, or a flag made of two regional indicators, is one
step for the arrows and for Backspace. `orchestra-text` answers with free functions on the text:
`next_grapheme`, `prev_grapheme`, `floor_grapheme`, `ceil_grapheme`, `grapheme_boundaries`, and for
words `prev_word_start`, `next_word_end`, `next_word_start`, `word_at`. They use `icu_segmenter`
(already in the workspace) without dictionaries; each walks the text from its start, O(n) and
without allocating, which is right for a one-line field.

**Where the caret is drawn.** The layout now records **caret stops**: for each cluster, the pen's
position at its start, plus one at the end of each line (`TextLayout::caret_stops`,
`Line::carets`). The pen, not the glyph's x, because a mark's offset would move the boundary.
`caret_x(text, offset)` is a binary search on them (252 instructions on a 40-character line); inside
a ligature, the cluster's advance is split evenly among its graphemes. `hit_test(text, x, y)` gives
a click's offset: the nearest grapheme boundary of the line, found in one walk of the boundaries
together with the stops (6 977 instructions). The first version asked the boundaries once per
cluster, O(n²), and cost 225 585: rewritten before going further. The candidates are UAX #29
boundaries, not the stops, because the shaper's clusters can split what UAX #29 keeps together (the
halves of a flag). Recording the stops costs shaping 1.7% more.

**Typed text (TF5).** A new input event, `InputEvent::Text`, carries what a key press typed, taken
from `winit`'s `KeyEvent::text` (so dead keys and compose sequences give their result), right after
the key's own event; `WidgetEvent::Text` brings it to the focused widget. The pure function
`typed_text` drops control characters (Ctrl+A reports U+0001) and the text of keys pressed with the
primary modifier alone (⌘A reports `"a"` on macOS); with Alt it lets text through, because AltGr is
Ctrl+Alt on Windows.

**The keys of each platform (TF3).** `edit_action(key, modifiers, convention)` turns a key into an
`EditAction` (move, delete, select all, undo, redo, cut, copy, paste) by the table of
`EditConvention::Linux`, `Windows` or `MacOs`. The convention is a value, not a `cfg`, so the Linux
CI tests all three tables. Precisions found while writing them, within "the platform's convention":
Ctrl+→ goes to the end of the word on Linux and macOS but to the start of the next word on Windows;
↑ and ↓ go to the ends of a one-line field on macOS and are not mapped elsewhere (they bubble);
Shift+Backspace deletes like Backspace; macOS's ⌃ keys (Emacs style) are not mapped.

**The editor.** `TextEditor` holds the text, the anchor and the focus of the selection, the undo
history and the convention:

```rust
let mut editor = TextEditor::new("Violin", EditConvention::current());
editor.type_text(" solo");
let key = Key::Named(NamedKey::ArrowLeft);
let primary = Modifiers { primary: true, ..Modifiers::default() };
if let Some(action) = edit_action(&key, primary, editor.convention()) {
    editor.apply(action); // Ctrl+← on Linux: to the start of "solo"
}
editor.apply(EditAction::Undo); // takes back " solo", one word
```

It keeps one line: pasted line breaks and tabs become spaces, other control characters go. After
every edit the caret goes to the grapheme boundary at or after it (a typed regional indicator can
turn the character after it into a flag). Without Shift, ← and → collapse a selection to its edge;
a word or line movement goes on from there. Clipboard actions come back as
`EditResponse::Clipboard`: the widget will carry them out with `selected_text`,
`delete_selection` and `paste` (the widget carries the clipboard actions out, F2.10c1).

**The local undo (TF7).** Every change is an edit (at a byte, a removed text replaced by an inserted
text, with the selection before and after) in groups: consecutive typing is one group until a new
word starts after a space, Backspace and Delete mirror it, a paste, a cut or a deleted word is a
group of its own, any movement closes the group. Never by time (ADR-0026). The texts of all edits
live in one arena `String` with ranges into it, so after `TextEditor::reserve` nothing allocates.

**Tests and cost.** `orchestra-text`'s boundary unit tests and `tests/caret.rs` (stops, trailing
spaces, accents, ligatures, clicks, wrapped lines, and a property test: a click at every caret's x
lands on a caret with the same x); `orchestra-ui`'s `tests/editing.rs` (the three tables, typing,
pasting, movements, selection, deletions, undo groups, and a property test of random edit sequences
in the three conventions: invariants, typing against a `String` model, undo of everything back to
the start, redo back to the end), `tests/editing_no_alloc.rs` and a unit test of `typed_text`.
Three injected bugs: the word groups (caught), the caret's snap after an edit (caught once a flag
test was added), the redo branch's bytes left in the arena (no visible effect: memory only).
Benchmarks: a typed key 4 175 instructions, a word movement 12 206.

#### The text field

Step F2.10b2 (ADR-0047, with precisions of ADR-0040, ADR-0043, ADR-0045 and ADR-0047), in
`orchestra-ui` (`src/widget/field.rs` new; `src/widget/tree.rs`, `src/widget/ui.rs`,
`src/widget/access.rs`, `src/window/mod.rs`, `src/window/shell.rs`, `src/window/pointer.rs`,
`src/draw/skia.rs`, `src/draw/glyph_cache.rs`) and `orchestra-app` (`src/demo.rs`). The editing
core of F2.10b1 becomes a widget you can click and type into: `TextField`.

**Using it.** A field is built with its text and the message it sends when the text is
*committed*; the rest is optional:

```rust
let field = TextField::new("", |text| DemoMessage::TrackName(text.to_owned()))
    .placeholder(texts.track_name_placeholder.clone())
    .labelled(texts.track_name.clone());
```

`placeholder` is shown in `text-muted` while the field is empty, `labelled` names it for screen
readers, `on_change` adds a message at every edit (for a search that filters as you type), and
`convention` picks another platform's keys (tests only; the default is the platform's).

**What it does.** Tab focuses it and selects everything, so typing replaces the text; a click
focuses it and puts the caret where it lands. The keys are the platform's (F2.10b1); typed text
arrives after its key, and the field swallows plain character keys so a single-key shortcut never
fires while typing, while Ctrl+K and friends bubble to the application. Enter **commits** (the
`on_commit` message, only if the text changed) and bubbles, so a dialog can treat it as OK; leaving
the field commits too. Escape brings back the text the field had when it got the focus, and a
second Escape bubbles (to close a dialog). With the pointer: click, Shift+click, drag, double click
for a word (then dragging by words), triple click for everything, and the text beam over the
field. A text wider than the field scrolls to keep the caret in view with a margin of about three
characters, and comes back when you delete at the end. Disabled, it takes no focus and shows the
arrow.

**When the text is laid out again.** The field's size does not depend on its text, so an edit does
not ask for a layout (which would measure every ancestor again) but for an **arrange**
(`EventCx::request_arrange`): `arrange` receives a `LayoutCx`, which reaches the shaper, so the line
is shaped again there and the scroll offset recomputed. A caret movement asks the same, for the
offset alone.

**The caret's blink, and time.** The caret blinks 530 ms on, 530 ms off and stops, visible, 10 s
after the last input. That needs the window to wake without an event, which W2 of ADR-0040 did not
allow: now `WindowApp` has `next_wakeup()` and `advance(now, list)`. The window calls `advance` with
the real clock at the start of each batch of events (`new_events`) and, after the batch
(`about_to_wait`), sleeps until the next wake-up (`ControlFlow::WaitUntil`) or, without one, until
the next event, as before. Inside the interface, a widget asks `cx.request_wakeup(at)` (one pending
wake-up per widget), receives `WidgetEvent::WakeUp` and reads the time with `cx.now()`: it never
reads the clock, so the tests drive the blink with made-up instants:

```rust
bench.tab();
assert_eq!(bench.ui.next_wakeup(), Some(bench.start + ms(530)));
bench.at(ms(530));
assert!(!bench.field().caret_on());
```

The halves are counted from the last input rather than toggled, so a late wake-up keeps the rhythm.

**Overlays: redrawing only the caret.** A blink must not redraw the whole field. A widget may now
own a second segment, its **overlay** (`Widget::has_overlay`, `record_overlay`), recorded right
after its main segment and re-recorded alone with `cx.request_overlay()`. Its `SegmentId` is the
widget's number with the high bit set (`WidgetId::overlay_segment`), which no widget number ever
reaches. Recording it together with the main segment the first time keeps it just above the field
and below anything recorded later, such as a dialog.

**The renderer had to learn something too.** The first measures were far above the budgets of
ADR-0047 TF13: a key 1.24 M instructions (budget 0.5 M), a blink 0.59 M (budget 0.1 M). Almost all
of it was drawing. A partial redraw grows its scratch area to every anti-aliased shape it touches
(F2.04a), and that rule grew it for the field's rounded background, border, focus ring and text even
though they come from the shape and glyph caches, whose masks give the same pixels anywhere. Four
changes, a precision of ADR-0043:
- cached rounded rectangles and glyph runs no longer grow the area (only those too large for their
  cache do), nor do rectangular clips, which are snapped to whole pixels;
- the outermost rectangular clip's mask is written row by row instead of being filled as a path;
- every cached mask keeps, per row, where its ink is, its longest zero run and its longest fully
  covered run (`RowRuns`): blending skips the zeros in the middle of a border and copies the full
  part of a background as a block, with the same bytes as before; only masks at least 48 pixels
  wide get the runs (a control's shapes): on glyphs, a dozen pixels wide, they cost more than they
  saved (a frame of labels +45% at first), so glyphs keep their old loop; the runs are found with
  `chunk_by`, one slice per run, cheaper than a byte-by-byte walk (a first frame of 200 buttons
  went from +5% to −2%);
- the scratch buffer is no longer zeroed before being filled with `surface`.

The result: a key 0.43 M, a blink 68 thousand instructions. A first try that blended eight pixels
at a time was slower and was dropped.

**In the preview.** The Playback preview has a *Track name* field (`playback-track-name`, placeholder
`playback-track-name-placeholder`: *Unnamed*, researched in Ardour's catalogues and added to the
glossary as `track_name` and `unnamed`). The committed name is written above the staff, the way a
score names its instrument; `Demo` passes the time and the wake-ups through to its `Ui`.

**Tests and cost.** `tests/field.rs` (17 tests: focus and its selection, typing, keys that bubble
and keys swallowed, Enter, leaving, Escape, the local undo, click and Shift+click, drag and
double and triple clicks, the text beam, scrolling, the blink and its stop, focus lost, the small
damage of a blink, drawing of text, placeholder, caret and selection, `set_text`, the width given
by the parent, removing a blinking field), `tests/field_no_alloc.rs` (typing, moving and blinking
allocate nothing), a draw test that redraws caret-sized regions through a field at scales 1, 1.5
and 2 against a full frame, a unit test of `RowRuns`, and the preview's test of the committed name.
Five injected bugs: four caught (the full run skipped, the zero run one pixel too long, a commit
without a change, the blink inverted); the fifth (rounded clips no longer growing the area) gave
the same pixels at the positions tried, and that rule was left as it was. Benchmarks
`field_type_key` and `field_caret_blink` in `benches/widgets.rs`.

#### The text field's accessibility

Step F2.10b3 (ADR-0047 TF11 and ADR-0045 WI1–WI4, precisions approved by the owner on 2026-11-15),
in `orchestra-ui` (`src/widget/access.rs`, `src/widget/field.rs`, `src/widget/tree.rs`,
`src/widget/ui.rs`; `tests/field_access.rs` new) and `orchestra-text` (`src/boundary.rs`). Until
now a screen reader saw the field as "Track name, text input" and nothing else. Now it can read
the text character by character and word by word, follow the caret and the selection, and change
them.

**What the field says.** A widget still never sees AccessKit: it fills an `AccessInfo`, which
gained two fields, `text` (a `TextInfo`) and `placeholder`:

```rust
fn access_info(&self, info: &mut AccessInfo) {
    info.label.clone_from(&self.name);
    info.disabled = !self.enabled;
    info.text = Some(self.text_info());
    if !self.placeholder.is_empty() {
        info.placeholder = Some(self.placeholder.clone());
    }
}
```

`TextInfo` is the line as a screen reader needs it: the value, and for every **character** its
length in bytes, where it starts (from the line's left edge) and how wide it is; the characters at
which a word starts; the selection's anchor and focus, counted in characters; and the line's
rectangle in the window. A character is a grapheme (the "é" written as "e" plus an accent is one,
a flag is one), because that is what a caret can stand between. The word starts come from
`orchestra_text::word_starts`, a new function that gives every stop of `next_word_start` in one
pass, so a screen reader's "next word" and the editing keys agree; spaces and punctuation belong to
the word before them, as AccessKit asks.

**Two limits of AccessKit, and what we do about them.** AccessKit keeps a character's length in a
byte. A grapheme longer than 255 bytes (a letter under a pile of combining accents) is therefore
given in pieces of at most 255 bytes, cut at code points (`for_each_character` in `field.rs`): the
first piece has the grapheme's width, the others none. It also keeps a run's word starts in bytes
and reads a character's index as one, so a **run holds at most 255 characters**
(`RUN_CHARACTERS`). ADR-0047 said "one text run for the line"; a longer line is now several runs,
linked with `next_on_line` and `previous_on_line` so that "end of line" still means the text's end.
`push_text_runs` in `access.rs` cuts the `TextInfo` into runs: each gets its part of the value, its
characters with positions counted from its own left edge, the word starts that fall in it and its
own rectangle.

**The runs' names.** A run is a node of the accessibility tree that is not a widget, and needs a
number no widget has. F2.10b2 had reserved the high bit for it; with several runs per field the
number became (`WidgetId::text_run_node`):

```rust
Some(HIGH_BIT | ((run as u64) << RUN_SHIFT) | widget)
```

Bit 63 says "not a widget", bits 62–48 are the run's number and bits 47–0 the widget's: 32 768 runs
(about 8.3 million characters; a longer text is cut short for screen readers only) and widget
numbers below 2⁴⁸. `WidgetId::text_run_of` reads a number back.

**Geometry.** A scrolled text is wider than its field: the runs' rectangles follow the text and
reach outside the field, whose node says that it clips its children. So a screen magnifier that
follows the caret gets the caret's real place, and nothing outside the field is offered as
visible.

**What a screen reader can ask.** Three requests reach the field as events, after `access.rs`
turned AccessKit's positions (run and index) into characters of the whole text and checked that
they belong to the target's own runs:
- `WidgetEvent::SetText(text)`: replace everything, as a paste over a full selection (one line,
  one undo step);
- `WidgetEvent::ReplaceSelectedText(text)`: a paste at the selection;
- `WidgetEvent::SetTextSelection { anchor, focus }`: select, in characters.

They go through the same `TextEditor` as the keys. With the focus they are edits like any other:
the `on_change` listener hears of them, Ctrl+Z takes them back, Enter or leaving commits. Without
the focus there would be nothing to commit them later, so a changed text is **committed at once**
and the local history cleared (owner's choice). A disabled field keeps its text readable and offers
none of the three. `AccessAction` and `AccessActionKind` now own a text, so they are no longer
`Copy`.

**Tests.** The tests read the tree the way a screen reader does, with `accesskit_consumer`, the
library AccessKit's own adapters are built on (a dev-dependency only, pinned to the version already
in the lock file):

```rust
let node = bench.node();
assert_eq!(node.value().as_deref(), Some("Violin I, solo"));
let mut position = node.document_start();
let mut stops = Vec::new();
while !position.is_document_end() {
    position = position.forward_to_word_start();
    stops.push(position.to_global_usv_index());
}
assert_eq!(stops, vec![7, 10, 14]);
```

`tests/field_access.rs` has 12 cases (name, text, caret and words; the rectangles; an empty field
and its placeholder; accents and flags; a 600-character text in three runs, with the caret on the
borders; a text that shrinks; a giant grapheme; a scrolled text; the three requests with and
without the focus; a disabled field; what an edit sends) and a property test on random texts and
selections. Unit tests in `access.rs` cover the translation of the requests and the round trip
between characters and run positions. The property test found that a word can start *inside* a
grapheme (after a joiner): two word starts then fall on the same character, which is listed once.
Eleven injected bugs, all caught.

**A word start inside the last character (F2.15c, 2026-12-01).** While checking F2.15b, a new
random case of the property test failed, on `main` too. A word may start inside the **last**
grapheme: in `"🇹\u{301}🇹🇹\u{200d}"` the word segmenter pairs the first two regional indicators
across the accent, so the third starts a word at byte 10, inside the last grapheme (bytes 6–17,
two regional indicators and a zero-width joiner). No character starts at or after it. The widget
was right: it lists only indices of characters that exist (an index equal to the number of
characters names none). The test's oracle was wrong: it mapped that start to the text's end. The
oracle now drops such starts (`.filter(|&character| character < graphemes)`), the failing seed is
kept in `tests/field_access.proptest-regressions`, and a fixed case,
`a_word_starting_inside_the_last_character_is_not_listed`, checks that text: no word start in the
description nor in its run. Without the oracle's fix, the seed fails again. No code of the widget
changed.

**Cost.** The description is built only when the field's node is sent, which the window does
only while an assistive technology listens. `text_info` walks the graphemes once and asks the
layout for one `caret_x` per grapheme: a character starts where the one before it ended, so the
second lookup a first version made was dropped (a key went from 481 to 473 thousand
instructions). The benchmark `field_type_key`, which includes the accessibility update, went from
435 to 473 thousand instructions (+8.8%), under the 0.5 M of ADR-0047 TF13: accepted by the owner
with the trailer `Bench-regression: accepted`. The caret's blink is unchanged.

#### The clipboard

Step F2.10c1 (ADR-0047 TF12, with a precision of ADR-0040; approved by the owner on 2026-11-15),
in `orchestra-ui` (`src/platform/clipboard/mod.rs` and `system.rs` new; `src/widget/field.rs`,
`src/widget/tree.rs`, `src/widget/ui.rs`, `src/window/mod.rs`, `src/window/shell.rs`) and
`orchestra-app` (`src/demo.rs`). Cut, Copy and Paste in a text field were recognised since F2.10b1
and did nothing; now they work, with other programs too.

**One trait, two clipboards.** Everything goes through a small trait, text only:

```rust
pub trait ClipboardSource: fmt::Debug {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError>;
    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError>;
}
```

`read_text` answers `None` for an empty clipboard or one that holds no text (an image), which is
not an error. There are two implementations. `MemoryClipboard` keeps the text in the program: it
is what every `Ui` starts with, so the tests need no display, and copying and pasting still work
inside Orchestra where the system has no clipboard. `SystemClipboard` (`system.rs`, the only file
that knows the crate `arboard`) is the real one: the pasteboard on macOS, the Win32 clipboard on
Windows, and on Linux the *data-control* protocol where the Wayland compositor offers it (KDE
Plasma, Sway, Hyprland, COSMIC, niri) or X11 otherwise, which on GNOME means through XWayland.

**Who owns it.** On Linux the program that copied serves every later paste for as long as it
lives, so there must be **one** clipboard object for the whole session. The window creates it
once, when it is created, and hands it to the application before the first layout, through a new
method of `WindowApp` that an application built on `Ui` passes on:

```rust
fn attach_clipboard(&mut self, clipboard: Box<dyn ClipboardSource>) {
    self.ui.set_clipboard(clipboard);
}
```

If the system has no clipboard, the method is never called and the `Ui` keeps its own in memory.
Widgets reach whichever is there with `cx.clipboard()`, and never know which.

**The three commands in the field.** The editor of F2.10b1 has no clipboard: for Cut, Copy and
Paste it answers `EditResponse::Clipboard(action)`, and the field carries the action out:

```rust
EditAction::Copy | EditAction::Cut => {
    let selected = self.editor.selected_text();
    if selected.is_empty() || cx.clipboard().write_text(selected).is_err() {
        return EditResponse::Unchanged;
    }
    if action == EditAction::Cut {
        self.editor.delete_selection()
    } else {
        EditResponse::Unchanged
    }
}
EditAction::Paste => match cx.clipboard().read_text() {
    Ok(Some(text)) => self.editor.paste(&text),
    Ok(None) | Err(_) => EditResponse::Unchanged,
},
```

Copy writes the selection and changes nothing in the field. Cut copies and then deletes, one undo
step; if the clipboard could not be written it does **not** delete, so a failing clipboard never
loses text. Paste goes through `TextEditor::paste`, which makes one line of whatever arrives (line
breaks and tabs become spaces, control characters go) and is one undo step. With nothing selected,
Copy and Cut do nothing and the clipboard keeps what it had. A clipboard that fails is ignored:
nothing is shown to the user for now. The keys are the platform's own (Ctrl+X, C, V and
Shift+Delete, Ctrl+Insert, Shift+Insert on Linux and Windows; ⌘X, C, V on macOS).

**Dependencies.** `arboard` 3.7.0 without its default features (no images) and with
`wayland-data-control`. It brings three older copies of crates already in the tree, listed in
`deny.toml` with their exit: `hashbrown` 0.15 and `foldhash` 0.1 on Linux, `objc2-app-kit` 0.2
beside its 0.3 on macOS. It adds no native library (`docs/native-deps.md`).

**Tests.** Six cases in `tests/field.rs`, with the in-memory clipboard and with one that always
fails: copy, copy and cut with nothing selected, cut and its undo, paste (one line, two undo
steps, the commit), an empty clipboard, a failing clipboard. Three injected bugs, all caught. The
`arboard` file is not exercised in CI (it needs a display and another program): the owner checks
it by hand on Wayland and on X11 through XWayland.

#### Input methods

Step F2.10c2 (ADR-0047 TF5–TF6, with precisions of ADR-0040 and ADR-0045; choices approved by the
owner on 2026-11-17), in `orchestra-ui` (`src/window/input.rs`, `src/window/mod.rs`,
`src/window/shell.rs`, `src/widget/tree.rs`, `src/widget/ui.rs`, `src/widget/field.rs`) and
`orchestra-app` (`src/demo.rs`). An *input method* (IME) is the system program that turns keys
into text a keyboard cannot type directly: Japanese written in romaji and turned into kana and
kanji, Chinese written in pinyin, Korean jamo joined into syllables. On Linux the usual ones are
Fcitx5 and IBus. While the user composes, the input method shows the text it is building (the
*preedit*) in the program, at the caret, and opens a small window of candidates beside it; when
the user picks one, it *commits* the finished text.

**A new input event.** `winit`'s IME events become ours, in `window/input.rs`:

```rust
pub enum ImeEvent {
    Enabled,
    Preedit { text: String, cursor: Option<std::ops::Range<usize>> },
    Commit(String),
    Disabled,
}
```

`cursor` is the input method's own cursor inside the preedit, in bytes: an empty range is a
caret, a non-empty one is the segment being converted (Mozc's current word). `winit` passes on
whatever the platform gave, so `ime_event` orders the pair and replaces a cursor outside the text
or inside a character with `None`, rather than letting a buggy input method make us slice a
string at an invalid place.

**On only while a field has the focus.** A widget says whether it takes text, and where its
caret is, with two new hooks of `Widget` (both answer from stored state, without allocating):

```rust
fn accepts_text(&self) -> bool { false }
fn ime_area(&self) -> Option<Rect> { None }
```

`Ui::text_input()` asks the focused widget and answers `Some(TextInput { area, reset })` or
`None`. The window asks after every event, exactly as it asks the pointer's shape, and calls the
system only when the answer changed:

```rust
match (open.ime, wanted) {
    (_, None) => window.set_ime_allowed(false),
    (old, Some(new)) => {
        match old {
            None => window.set_ime_allowed(true),
            Some(old) if old.reset != new.reset => {
                window.set_ime_allowed(false);
                window.set_ime_allowed(true);
            }
            Some(_) => {}
        }
        // ... set_ime_cursor_area(position, size), logical pixels
    }
}
```

So the input method is on exactly while a text field has the focus: a single-key shortcut
elsewhere keeps its key, and the candidates open beside the caret and follow it as it moves.
`reset` is a count: a widget that wants the composition ended calls `cx.reset_ime()`, the count
changes, and the window turns the input method off and on again (`winit` 0.30 has no call that
just ends a composition).

**Why nothing is typed twice.** The worry of ADR-0047 TF6 was that some platforms send a key's
text both as a key and as a commit. Reading `winit` 0.30.13's sources showed that it already
keeps the two apart everywhere: on X11 a key the input method lets through is a key event with
its text, and a composed text is only a commit; on macOS a commit comes only after composed
text, and that key's event is then suppressed; on Windows the result of a composition is only a
commit; on Wayland every key goes through the input method, which either forwards it or commits
it. So the field inserts both, with no filter (rule (b)); the other rule, commits only, would
have lost every plain key on X11 and macOS. The owner's tests by hand with Fcitx5 confirmed it on 2026-11-17.

**The composition in the field.** The field keeps the preedit apart from its text, and a second
string, `composed`, with what is shown: the text before the selection, the preedit, the text
after it. It is rebuilt only when one of them changes, and keeps its capacity:

```rust
fn compose(&mut self) {
    let text = self.editor.text();
    let selection = self.editor.selection();
    self.composed.clear();
    self.composed
        .push_str(text.get(..selection.start).unwrap_or_default());
    self.composed.push_str(&self.preedit);
    self.composed
        .push_str(text.get(selection.end..).unwrap_or_default());
}
```

Everything drawn and measured (the layout, the scroll offset, the caret, the description for
assistive technologies) reads `shown()`, which is `composed` while composing and the editor's
text otherwise; editing always reads the editor. A click over the shown text is turned back into
an offset of the real text by `to_text_offset` (a click on the composition lands at its start).
The rules, chosen with the owner:
- the composition is shown **in place of the selection**, and the commit replaces the selection
  (one undo step, grouped like typing, because it goes through `type_text`);
- while it is shown, **every key belongs to the input method**: the field swallows them, so Enter
  does not commit the field, Tab does not move the focus, Backspace does not edit;
- a **click** inside the field ends it: the field drops its copy and calls `cx.reset_ime()`; most
  input methods then commit it at the new caret;
- losing the focus, being disabled, `Disabled` and a text set by the application drop it;
- it has a one-pixel line under it in the text's colour, and a two-pixel line under the segment
  being converted, when the input method gives one (the caret is then hidden, as in GTK and Qt);
- assistive technologies get the text as shown, composition included, with the caret inside it.

Japanese, Chinese and Korean show as boxes for now: the bundled fonts do not cover them and
there is no fallback font yet (ADR-0044 TX4). The candidate window, drawn by the input method
itself, shows them correctly.

**Tests and measures.** `tests/ime.rs` (ten cases: when the input method is wanted, the candidates
following the caret, the composition not being the text, the commit and its undo, the selection,
plain keys still typing, the keys swallowed, the click and its reset, what drops a composition,
the lines drawn on pixels); one case in `tests/field_access.rs` (the composition described as
shown); one in `tests/field_no_alloc.rs` (a composition growing, moving its segment and ending
allocates nothing); unit tests of `ime_event`. The benchmark `field_preedit_update` (one letter
more of pinyin in the reference panel, drawing and accessibility included) counts 0.457 M
instructions, within a key's 0.5 M. Windows and macOS are only built and tested by the CI; the
owner checks the real input method by hand with Fcitx5 on KDE Wayland and on X11 through
XWayland.

#### Texts shortened with an ellipsis

Step F2.09f (precisions WJ1–WJ7 of ADR-0045 and one of ADR-0044; approved by the owner on
2026-11-15), in `orchestra-text` (`src/elide.rs`, new) and `orchestra-ui` (`src/widget/elide.rs`,
new; `label.rs`, `button.rs`, `toggle.rs`, `tree.rs`).

**The problem.** A control *asks* for the width of its whole text, but its parent may give it
less: a pane narrowed by a splitter, a fixed column. Until this step it then drew the whole text
anyway. Inside a scroll area the text was cut at the pane's edge, in the middle of a letter (the
clipping fix above); anywhere else it went over its neighbours. Now a one-line `Label`, a
`Toggle` (check box and switch) and a `Button` draw the start of the text followed by an
ellipsis, "Reverb send le…", and never anything outside the room they have.

**The rule (`Shaper::elide` in `orchestra-text`).** The text is cut at its end, on a grapheme
boundary (never inside a letter with its accent, an emoji sequence or a flag), the white space
left before the cut is dropped, and the kept part is the longest that fits. When not even one
grapheme fits before the ellipsis, the ellipsis stands alone; when the ellipsis does not fit
either, nothing is drawn. The sign is the single character U+2026, a typographic constant that is
the same in the six languages (so it is not a catalogue key); a face without it gets three full
stops. The shortened text is **shaped again** as one run: cutting the glyphs already laid out
would be cheaper but wrong, because a ligature cannot be cut in half and the kerning next to the
ellipsis would be missing.

**How the cut is found.** The control already has the layout of its whole text (it measured with
it). Its caret stops say where the pen is at every grapheme boundary, so the first guess is the
last boundary whose pen position, plus the ellipsis' advance, still fits: no shaping needed. The
guess is then shaped with its ellipsis and measured; if it fits, one more grapheme is tried
while that fits too, otherwise one less until it does. In practice that is two shapings of a
text shorter than the original: the guess, and the one-grapheme-longer candidate that proves it
is the longest. The shortened string and a spare layout are working memory of the `Shaper`, so
nothing is allocated once they have grown.

**In the widgets (`ElidedText`).** One small type holds both layouts, the whole text and the
shortened one, for the three controls. `measure` lays the whole text out and answers its natural
size, exactly as before: a control still asks for the room its whole text needs. `arrange`, which
knows the rectangle really received, calls `fit` with the room left for the text (a label's
width; a button's without its padding; a toggle's without its indicator and gap, the indicator
itself never shrinking); `record` draws `shown()`.

```rust
// In `arrange`, a control tells its text how much room it really got:
let room = rect.width() - 2.0 * cx.spacing().control_padding; // a button
self.layout.fit(cx, &self.text, STYLE, room);
// In `record`, it draws whatever was decided: the whole text, or its start and "…".
recorder.text(self.layout.shown(), origin, color);
```

A text that fits costs one comparison. A fit for the same width as last time is answered from
what is kept (a layout pass in which something else changed). A wrapping label wraps and is
never elided. Assistive technologies always get the whole text, since the accessible name comes
from the control's own string; each control also answers `is_elided()`, which a future tooltip
showing the whole text will ask (noted in SCALETTA).

**Limits.** Left to right only, like all text here. A one-line text holding a mandatory line
break is left as it was. A text field's placeholder is not shortened (the field clips it).
Cutting in the middle, for file paths, comes when something needs it.

**Tests.** `orchestra-text`, `tests/elide.rs`: eleven hand-written cases (a text that fits, a
cut, the dropped space, graphemes never split, the ellipsis alone and then nothing, leading
spaces, a mandatory line break, a face without the ellipsis, refused widths and sizes, a reused
shaper), sweeps of every width for several labels, and a property test of 600 random texts,
faces and widths. All against an oracle that shares no code with the library: it builds every
possible shortened string, shapes each on its own and keeps the longest that fits; the library's
output must equal that string's layout glyph for glyph. `tests/no_alloc.rs`: eliding the same
texts again allocates nothing. `orchestra-ui`, `tests/eliding.rs` (ten cases): the frame is
rendered and its pixels are read, so "nothing is drawn past the rectangle" is checked for real,
for a label, both toggles and a button (which keeps its padding and centres the shortened text);
the whole text comes back when there is room again; a new text and new text tokens are fitted
again; the accessible names stay whole; a wrapping label wraps.
`tests/widgets_no_alloc.rs`: dragging a divider that narrows a label, a switch and a button
never allocates. Nineteen bugs were injected on purpose: seventeen were caught; the other two
are equivalent (letting the text's end be a candidate of the first guess, which the text being
too wide already rules out, and not remembering the last fit, which only costs time).

**Benchmarks.** `elide_line` (`orchestra-text`): the 40-character line shortened to 60 % of its
width ≈ 149 000 instructions, about 0.15 ms by the rule of F1.16c. `splitter_drag_eliding`
(`orchestra-ui`): one move of a divider that narrows 40 labels and 40 switches, all already
shortened, each shortened again and the pane drawn: **9.5 M instructions**, within a frame's
33 M. That is the worst case, a whole pane of texts too long. The existing benchmarks did not
move (at most +0.13 %): a control whose text fits pays nothing.

#### Popups and the tooltip

Step F2.11c (ADR-0048 AM11 and AM14) gives the interface what is drawn **above** it: menus (their
look and keys come in F2.11d) and the tooltip. The new files are `crates/ui/src/widget/popup.rs`
(where a popup goes) and `crates/ui/src/widget/tooltip.rs` (the tooltip's box); the routing lives
in `Ui` (`crates/ui/src/widget/ui.rs`).

**Layers in the display list (a precision of ADR-0039 D1).** Until now segments were drawn in the
order they were first recorded. A popup cannot live with that: a widget added to the main window
while a menu is open would be recorded for the first time *after* the menu, and drawn over it.
Every segment now carries a `layer` (0 for the main interface), fixed when it is first recorded;
the list keeps segments sorted by layer, and a new one is inserted after the last segment of its
layer, found by binary search:

```rust
let index = self
    .segments
    .partition_point(|segment| segment.layer <= layer);
self.segments.insert(index, Segment { id: Some(id), layer, ..Segment::default() });
```

Appending (the usual case) is O(1); inserting below a popup shifts the segments above it, like a
removal. `Ui` picks the layer while it records: 0 for the main tree, 1, 2, … for the open menus,
`u32::MAX` for the tooltip.

**Popups are roots in the same arena.** A menu is opened with `Ui::open_menu(widget, Popup {
anchor, side, owner }, list)`: its root has no parent, so it is laid out alone, at its natural
size, and `popup::place` puts it on the preferred side of the anchor (below, or to the right for
a submenu), on the other side when there is no room, and then pushes it inside the window
(`winit` 0.30 has no popup windows on Wayland). While a menu is open:
- the pointer reaches only the menus and their `owner` (a menu bar's title); a press anywhere else
  closes them all, is consumed together with its release, and each owner gets
  `WidgetEvent::MenuClosed`;
- keys go to the topmost menu's root, Tab moves nothing, the focused widget keeps the focus (so
  Edit will act on the field), and typed text and the input method are off (`text_input()` answers
  `None`);
- the window losing the focus closes every menu. `Ui::close_menu` closes a menu and its
  submenus without telling the owner.

Popups are kept out of the accessibility tree for now: the tooltip is not for assistive
technologies, and the menus will describe themselves in F2.11d.

**The tooltip.** A control answers `Widget::tooltip()`; the label, the button and the toggles
answer their whole text while it is shortened with an ellipsis:

```rust
fn tooltip(&self) -> Option<&str> {
    self.is_elided().then_some(self.text.as_str())
}
```

`Ui` starts a 500 ms timer when the pointer comes over such a control (its own wake-up, counted by
`next_wakeup`), shows the tooltip 20 px below the pointer, and shows the next one at once if the
pointer reaches another control within 500 ms of the previous tooltip going away. A key, a press
or the wheel hide it (the key still does its job: Escape also closes a dialog), and that control's
tooltip stays away until the pointer leaves it; the pointer can move onto the tooltip. The
tooltip's widget is created once and kept hidden, so showing and hiding allocate nothing
(`showing_and_hiding_tooltips_never_allocates`). It draws `text` in `size-small` on
`surface-overlay`, with a `border`, the theme's corner radius, at most 320 px wide, and **no
shadow**: with the overlay shadow, showing a tooltip cost 15.4 M instructions, because the shadow
cache of ADR-0043 is keyed by the exact position and a tooltip opens at the pointer (owner's choice
B; the menus dropped it too in F2.11d2a). Its position is rounded to whole pixels, so its glyphs come from
the glyph cache. Tests and screenshot scenes read what is shown with `Ui::tooltip_text()` and
`Ui::tooltip_rect()` (both `None` while no tooltip is shown).

**Tests and benchmarks.** `crates/ui/tests/popups.rs` covers the layers (a widget added under an
open menu is drawn below it), placement, the outside press, the owner, keys and focus, submenus,
the window's focus, and the tooltip's timing, dismissal and hovering, with made-up times. The
benchmarks `tooltip_show`, `tooltip_hide` and `first_record_under_a_menu` measure, on the real
panel: 2.0 M instructions to show a tooltip at a new place (its glyphs and box drawn there for the
first time), 0.23 M at the same place, 0.14 M to hide it, 0.35 M to record a widget under an open
menu. The screenshot scene `demo-tooltip` shows a shortened button's tooltip in the demonstration
window narrowed to 200 px (`TOOLTIP_SCENE_WIDTH`), checked by a test of `crates/app/tests/demo.rs`.

#### Actions and shortcuts

Step F2.11d1 (ADR-0048 AM1–AM8, AM13) adds the **actions**: the things a menu item, a shortcut or
a button invoke by name (Undo, Save, Full screen). They are not called *commands* because that
word belongs to the changes of the document (ADR-0026); an action that changes the document will
produce one command, one undo step. The generic machinery is in the new private module
`crates/ui/src/action/` of `orchestra-ui`, which knows nothing of music; the concrete list of the
program's actions is in `crates/app/src/actions.rs`.

**What a shortcut is** (`action/shortcut.rs`). A `Shortcut` is the abstract modifiers
(`Modifiers`: *Primary* is Ctrl or ⌘) plus one `ShortcutKey`, always normalised by
`Shortcut::new`, so two spellings of the same press are equal and hash the same:
- a letter, in any script with upper and lower case, is kept in lower case and Shift is a
  modifier of its own: Ctrl+Shift+Z is `Primary+Shift+z` whether the layout reported "Z" or "z";
- an ASCII digit becomes `ShortcutKey::Digit`, the digit row; the keypad is `ShortcutKey::Numpad`;
- any other character (punctuation, symbols) is kept as produced and **Shift is dropped** (the
  owner's choice A): ⌘? is `Primary+?` and fires whether the layout needs Shift for "?" (US) or
  not;
- a named key (F1, an arrow) is `ShortcutKey::Named`.

```rust
} else if has_case(character) {
    ShortcutKey::Character(lower(character))
} else {
    // The character already says whether Shift was needed (precision A).
    modifiers.shift = false;
    ShortcutKey::Character(character)
}
```

**The physical key and the two fallbacks.** `InputEvent::Key` now also carries `physical`, a
`PhysicalKey` (a precision of ADR-0040 W5): only the positions the shortcuts need are named, the
26 letters and the ten digits where the US layout has them, and the keypad's digits; every other
key is `Other`. `candidates(key, physical, modifiers)` turns a press into at most two shortcuts,
tried in this order: the **logical** one, then a **fallback by position**:
- the digit row counts as its digit on every layout, so on French AZERTY the key that types "&"
  (and "1" with Shift) is also the digit 1, as step input (F2.22) will need;
- a letter outside the Latin script (Cyrillic, Greek…) also counts as the US letter at its place,
  so Ctrl+Z still undoes with a Russian layout. "Latin" is a small table of Unicode ranges,
  enough for every Latin keyboard layout, instead of a Unicode script crate.

The logical shortcut comes first: a user who bound `Primary+/` on German QWERTZ (where "/" is
Shift+7) gets their action, and only a press that matches nothing falls back to the position.

**Fixed keys** (`Shortcut::is_fixed`, the owner's choice B). No action may take Tab, the arrows,
Enter, Escape or Space with no modifier or with Shift alone (the widgets' navigation), F10 and
Shift+F10, the Menu key (`NamedKey::ContextMenu`, new), on Linux and Windows Alt+letter (the
menus' mnemonics, F2.11d2), and on macOS ⌘H, ⌥⌘H and ⌘M, the shortcuts of the system's own menu
items (F2.11e2: macOS carries them out before the window sees the key, so an action given one
would never run). With *Primary* the arrows stay free (Ctrl+↑ in the score). The editing keys of a
text field are not refused: inside a field the field wins anyway.

**The registry** (`action/registry.rs`). One `Registry` for the whole program, made for one
`Platform` (chosen by value, so the tests on Linux build the tables of all three). It holds:
- the **contexts**: `Context::GLOBAL` and those added with `add_context("notation")`;
- the **actions**, registered with an `ActionSpec` (a stable identifier `group.name`, the Fluent
  key of the name, the context, the `Defaults` of the three platforms, whether a held key repeats
  it, and its `EditRole` if it is a standard editing action) and found again by an `ActionId`, a
  small index: no string is compared or hashed while keys are handled;
- each action's **state** (`ActionState`: enabled, checked);
- the **lookup**, a hash map from (context, shortcut) to `ActionId`, hashed with the glyph cache's
  FxHash: about 180 instructions per probe (`registry_lookup`, 1 024 probes in 186 382).

`register` refuses malformed or repeated identifiers, unknown contexts, fixed keys and two actions
of the same context with the same shortcut: a program whose own tables are wrong fails in its
tests, never in a user's hands. A context's shortcut that covers a global one is allowed. The
user's shortcuts (AM7) exist in the API until the settings file arrives (F2.12): `set_shortcuts`
(all or nothing, refusing conflicts and fixed keys), `restore`, `restore_all`, `overrides` (only
the differences from the defaults, what the file will store) and `load_overrides`, which applies a
file's entries with the **later entry winning** a conflict, drops fixed keys, keeps unknown
actions to write them back, and returns `LoadWarning`s instead of failing.

**The path of a key in `Ui`** (`widget/ui.rs`). The application hands in the registry and the
message that runs an action:

```rust
ui.set_actions(registry, DemoMessage::Action);
```

A key press still goes to the focused widget and bubbles; only if nobody handles it (and it is not
Tab) is it looked up. The **active contexts** are collected from the focused widget up to the root
(`Widget::context()`, new, `None` by default; at most eight, in a fixed array), innermost first,
with *Global* last; in each context the logical shortcut is tried before the fallback. When an
action is found the press is consumed, its repeats run it again only if it is *repeatable*, and
its release is consumed too (compared by key alone, because the modifiers may be released
first). A disabled action does nothing; an enabled one becomes the application's message, in the
same queue as the widgets' messages. With a menu open no shortcut is looked up (the keys are the
menu's).

**The Edit actions on a focused field (AM13).** Cut, Copy, Paste, Select all, Undo and Redo carry
an `EditRole`. Before running one, `Ui` asks the focused widget `Widget::edit_state(role)` (new):
`None` means "not my business" and the application runs the action; `Some(true)` means the widget
does it, and gets `WidgetEvent::Edit(role)` (new); `Some(false)` means it takes the action but
cannot do it now, so nothing runs. The text field answers from its editor (Copy and Cut need a
selection, Undo and Redo its local history) and carries the action out on the same path as its
keys:

```rust
fn edit_state(&self, role: EditRole) -> Option<bool> {
    ...
    Some(match role {
        EditRole::Cut | EditRole::Copy => !self.editor.selection().is_empty(),
        EditRole::Paste | EditRole::SelectAll => true,
        EditRole::Undo => self.editor.can_undo(),
        EditRole::Redo => self.editor.can_redo(),
    })
}
```

So with the focus in a field, Undo never reaches the document, even after the user moved Undo to
another key. `Ui::action_state(id)` gives the state a menu will show (F2.11d2): the registry's,
or the field's for these six.

**What the window is asked** (a precision of ADR-0040). `WindowApp::take_window_request` (new,
`None` by default) lets the app ask its window for a `WindowRequest`: `Close` or
`ToggleFullScreen` (borderless on the current monitor). The window asks after every window event,
until the app has nothing more.

**The program's actions** (`crates/app/src/actions.rs`). `registry(platform)` registers the
fourteen actions of AM6 with their defaults (Ctrl+Z, Ctrl+Shift+Z and on Windows also Ctrl+Y,
Ctrl+X/C/V/A, Ctrl+N/O/S, Ctrl+Shift+S, Ctrl+Q except on Windows where Alt+F4 is the system's,
Ctrl+, for Preferences, F11 or ⌃⌘F for Full screen, F1 or ⌘? for Help). By the owner's choice E,
Quit and Full screen work in the demonstration window; New, Open, Save, Save as, Preferences and
Help are registered but disabled until what they do exists; the editing actions act on the Track
name field and are disabled outside it. Each action's name is the Fluent key of its menu item
(`menu-edit-undo`, `menu-file-save-as`, …), translated in the six catalogues after the research in
MuseScore's and Ardour's shipped catalogues, recorded in the glossary (twelve new terms; *Save
as*, *New* in Spanish and *Full screen* in German are marked for review by native speakers).

**Tests and benchmarks.** `crates/ui/src/action/tests.rs` covers the normalisation, the candidates
with made-up AZERTY, Russian, Greek and QWERTZ presses, the keypad, the fixed keys on the three
platforms, registration, the user's shortcuts and the loading rules. `crates/ui/tests/actions.rs`
runs the actions through `Ui`: a key no widget handles, a consumed release, repeats, a view's
context covering a global shortcut, a disabled action, the fallbacks, and Undo and Copy on a
focused field (also after moving Undo to Ctrl+U). `widgets_no_alloc.rs` checks that running
actions from the keyboard allocates nothing; `crates/app/tests/actions.rs` builds the program's
registry on the three platforms, finds every name in the six languages and checks that F11 and
Ctrl+Q reach the window. The benchmark `shortcut_press` measures a whole Ctrl+S (press, bubbling,
contexts, lookup, message, consumed release) on the panel of 200 widgets: 26 174 instructions.
The user's shortcuts are written in the settings file with `Shortcut::settings_text` and read
back with `Shortcut::from_settings_text` (see "The settings file").

#### Menus and context menus

Step F2.11d2a (ADR-0048 AM9, AM11–AM13) draws the first real menus: the **context menus**, with
the keyboard, the pointer, submenus and accessibility, built from **one menu model** that the menu
bar (F2.11d2b) and `muda` on macOS (F2.11e) will share. The new files are
`crates/ui/src/action/label.rs` (a shortcut written for people), `crates/ui/src/widget/menu.rs`
(the model and the two widgets of a drawn menu) and `crates/ui/src/widget/ui/menus.rs` (what a
menu does, a child module of `Ui`).

**A shortcut written for people** (choice S1). `Shortcut::write_label(platform, names, out)`
writes a shortcut in the platform's style. On Linux and Windows the keys' names are **translated**
and joined by "+", modifiers in a fixed order (Ctrl, Alt, Shift, then the logo key: Super on Linux,
Win on Windows), the letter in upper case: "Ctrl+Shift+S", "Strg+Umschalt+S", "Ctrl+Maiusc+S". On
macOS Apple's symbols in Apple's order, with no separator: "⇧⌘S", "⌃⌘F". The names come from the
catalogues through `KeyNames`, asked once for every key:

```rust
let keys = KeyNames::new(|key| {
    key_name(localizer, key).unwrap_or_else(|failure| {
        error.get_or_insert(failure);
        String::new()
    })
});
```

Each name was researched in GTK's and Qt's translations and in Microsoft's localised list of
Windows shortcuts, and recorded in the glossary (`key_ctrl` … `key_numpad`, 23 entries). The
messages `key-function` (F1–F24) and `key-numpad` take the number as a Fluent argument; the app
drops the invisible isolation marks Fluent puts around it, because a key's name ends up in the
accessibility tree.

**Texts in the registry, and what changed** (choices S1, S3). `Registry::set_texts(keys, name)`
stores each action's name and the text of its **first** shortcut (`name_text`, `shortcut_text`),
written again only when the language or that action's shortcuts change: a menu that opens copies
them and formats nothing. Every change of a state, of shortcuts or of texts sets the action's bit
in a bit set sized at registration; `Registry::drain_changed` hands the marked actions over and
clears them. The interface drains it at the start of every frame and brings the open menus' items
up to date; `muda` will read the same marks.

**The menu model** (AM9). A `MenuModel` is a list of `MenuItem`s: an action (its name, shortcut,
state and check are the registry's), a submenu (a name, already translated, and its own items) or
a separator, each with an optional `MenuRole` that only macOS will use. It is built with a few
calls:

```rust
pub fn field_menu(ids: &ActionIds) -> MenuModel {
    MenuModel::new()
        .action(ids.undo)
        .action(ids.redo)
        .separator()
        .action(ids.cut)
        .action(ids.copy)
        .action(ids.paste)
        .separator()
        .action(ids.select_all)
}
```

**The widgets** (`widget/menu.rs`). `Ui::open_menu_model(model, popup, from_keyboard, list)` opens a
menu layer (the popup layer of F2.11c) whose root is a `MenuPanel` (the box: `surface-overlay`, a
`border` and the theme's corners, **no shadow**: the owner's choice B, see below) with one
`MenuEntry` per item. **Each entry is a widget of its own**, so moving the highlight re-records two entries. The entries handle no
events: the interface owns what a menu does, as it owns the tooltip, and tells an entry how to
look. An entry is `control-height` high, with its name at the left and its shortcut at the right
in `text-muted` (in `text` when highlighted: `text-muted` on `control-hover` is not a checked
contrast pair), an arrow for a submenu, a check mark in a column when the menu has a toggle; a
disabled entry is drawn in `text-disabled`.

**The keyboard** (AM12). With a menu of a model on top, the keys are its own: Up and Down move the
highlight, wrapping and skipping separators and disabled items; Home and End; Enter or Space
choose; Right opens a submenu with its first item highlighted, Left and Escape close it; Escape
closes the first menu. Every other key is consumed. A menu opened from the keyboard starts with its
first enabled item highlighted, one opened by the pointer with none.

**The pointer** (AM12). Moving over an item highlights it. Resting on a submenu's item for
`SUBMENU_DELAY` (250 ms, a wake-up of the interface) opens its submenu; moving to another item
closes an open submenu after the same delay, so crossing a neighbour on the way to the submenu
does not lose it. A press on a submenu's item opens it at once. Choosing happens on the
**release**, so press-drag-release works, but only once the chain of menus is **armed** (a press
inside it, or a pointer move since it opened): otherwise a context menu that opens on the press,
under the pointer, would choose an item at the release of the very press that opened it.

**Choosing** (AM13). Every menu of the chain closes and the action runs on the shortcut's path
(`Ui::invoke`): an editing action goes to the focused widget, which kept the focus, so Copy in a
text field's menu copies the field's selection.

**Context menus.** A widget answers `Widget::context_menu()` (new, `None` by default). The
interface opens it with the secondary button when no widget handled it, **on the press on Linux and
macOS, on the release on Windows**; with the Menu key or Shift+F10, at the widget (at the caret
for a text field); and for AccessKit's `ShowContextMenu`. A click opens it under the pointer,
rounded to whole logical pixels. The text field takes a menu with `with_context_menu(model)`; a
secondary press gives it the focus, keeps the selection when it lands inside it and otherwise moves
the caret there, and is left unhandled so the menu opens. In the demonstration window the Track
name field has the program's editing menu (`actions::field_menu`).

**Accessibility** (AM12). The open menus are children of the window node, after the root; the
window node is sent again whenever a menu opens or closes. A panel is a `Menu`, an entry a
`MenuItem` or a `MenuItemCheckBox`, with its shortcut in `keyboard_shortcut`, its place among the
items (`position_in_set`, `size_of_set`) and, for a submenu, `has_popup` and `expanded`; a
separator is a hidden node. While a menu is open the accessibility focus is its highlighted item,
even though the keyboard focus of the interface stays on the field. AccessKit's click on an item
chooses it.

**Ellipsis and the guide's item** (choice S2). The items that open a window end with an ellipsis
in the catalogues ("Open…", "Save as…", "Preferences…", U+2026, with no space before it in any
language). Help's item, which opens the guide, is now named "User guide" ("Guida per l'utente"),
like the guides' own subtitles.

**Tests and benchmarks.** `crates/ui/tests/menus.rs` (16 tests) writes shortcuts on the three
platforms in two languages, checks the registry's texts and marks, and drives a field's context
menu: opened on the press on Linux and on the release on Windows, by the Menu key, Shift+F10 and
an assistive technology; the keyboard's walk; submenus by the keys and by the pointer with
made-up times (also the diagonal move); a release under a menu that just opened choosing nothing
until the pointer moves; disabled items; a state changed while the menu is open; the accessibility
tree. `widgets_no_alloc.rs` checks that moving inside an open menu allocates nothing;
`crates/app/tests/actions.rs` checks the shortcuts in the six languages, the ellipses and the
field's menu. The screenshot scene `demo-context-menu` shows the Track name field's menu with Copy
highlighted. The benchmarks `context_menu_open` and `menu_highlight_move` measure, on the real
panel: 4.6 M instructions to open the menu where none was drawn before, 0.71 M where it was, 0.17 M
to move the highlight. With the overlay shadow they were 27.1 M, 4.0 M and 0.82 M: the shadow was
recomputed at every new place (its cache is keyed by the exact position) and drawn again under the
opaque panel at every redraw. After the measures and screenshots of both appearances (a soft
effect in the light half, almost nothing in the dark one) the owner chose **B: no shadow on
menus**, as on the tooltip.

#### The menu bar and mnemonics

Step F2.11d2b (ADR-0048 AM9, AM10, AM12) draws the **menu bar** of Linux and Windows and gives
every title and item a **mnemonic**. The new file is `crates/ui/src/widget/ui/bar.rs` (what the bar
does, another child module of `Ui`); the bar's widgets, `MenuBar` and `BarTitle`, are in
`crates/ui/src/widget/menu.rs`.

**Adding a bar.** `Ui::add_menu_bar(parent, model, props)` adds a `MenuBar` with one `BarTitle` per
submenu of a `MenuModel`; each submenu now has a mnemonic too
(`MenuModel::submenu(name, mnemonic, items)`). The bar's menus are ordinary menus of the model,
opened below their title with the bar as their owner, so the pointer still reaches the titles while
one is open. In the demonstration window it sits at the top, edge to edge, on Linux and Windows:

```rust
let model = actions::menu_bar(actions?, texts);
let root = ui.root();
ui.add_menu_bar(
    root,
    &model,
    LayoutProps::default().width(Length::Fill(1.0)),
)
.ok()
```

`actions::menu_bar` builds File (New, Open…, Save, Save as…, Quit), Edit (Undo, Redo, Cut, Copy,
Paste, Select all, Preferences…), View (Full screen) and Help (User guide), with Format before Help since F2.22d1 and Add before Format since F2.22d2a; the actions that do not
exist yet are shown disabled. On macOS the demonstration has no bar until `muda` (F2.11e).

**The keyboard.** F10, or **Alt pressed and released alone**, puts the keyboard on the first title
(the bar is *active*); Left and Right move across the titles, Down, Up, Enter or Space open the
title's menu with its first enabled item highlighted, a title's letter opens it, Escape, F10, Tab or
Alt leave. "Alone" means nothing else in between: `NamedKey::Alt` (new) arms the release only if no
other key, press or wheel comes before it, so Alt+Tab and Alt+drag never open the bar. In a menu of
the bar, Left and Right go to the neighbouring title's menu (Right opens a submenu first, if the
item has one), Escape goes back to the title, a second Escape leaves.

**Alt+letter before the focused widget** (a precision of AM4 and AM8). Alt+letter, with neither
Ctrl nor Super, is looked up among the titles **before** the focused widget gets the key: otherwise
a text field would take Alt+E as typing. `AltGr` still types, because it is not Alt (Ctrl+Alt on
Windows, a key of its own on Linux).

**Mnemonics** (AM10). Each menu message has a `.mnemonic` attribute in the catalogues:

```
menu-edit = Modifica
    .mnemonic = m
```

The new `Localizer::format_attribute(id, attribute, args)` reads it; `Registry::set_mnemonics`
keeps each action's letter (in lower case) next to its name. Inside an open menu the letter alone
(or with Alt) chooses its item; on the bar it opens its title. The letters are **underlined only
while Alt is held or while the bar is used from the keyboard** (`Ui::mnemonics_underlined`), never
on macOS, and the underline goes under the first occurrence of the letter **at the start of a
word**, otherwise under its first occurrence ("Save **a**s…", "Speichern **u**nter…"). Assistive
technologies get the letter as `access_key`. The letters were chosen from MuseScore's shipped
catalogues where our words are the same, and recorded in the glossary (`menu_mnemonics`);
a test checks, in the six languages, that each is a letter of its name and unique among its
siblings.

**The pointer.** A press on a title opens its menu, a second press on the open title closes it,
and while a menu of the bar is open moving over another title opens that one. Press-drag-release
from a title works as in every menu. Choosing an item, or a press outside, leaves the bar.

**Accessibility.** The bar is a `MenuBar` node; its titles are `MenuItem`s with `has_popup`,
`expanded` and their `access_key`. While the bar is active the accessibility focus is its title;
AccessKit's click on a title opens its menu.

**Tests and benchmarks.** `crates/ui/tests/menu_bar.rs` (8 tests): the pointer on the titles,
F10 and the arrows, letters on the bar and in a menu, Alt alone (and not with a key, a press or
Ctrl in between), Alt+letter before a focused field with `AltGr` untouched, the underlines, macOS
without a bar, the accessibility tree. Two injected bugs (Alt+letter after the field, a press not
disarming Alt) were caught. `crates/app/tests/actions.rs` checks the mnemonics in the six languages
and the demonstration's bar from the keyboard. The scene `demo-menu-bar` shows File's menu opened
from the keyboard with the letters underlined. The benchmark `bar_menu_switch` measures moving the
pointer from File to Edit with File's menu open (one menu closed, the other opened where none was
drawn before): 6.7 M instructions.

#### The system's menu bar (macOS)

Step F2.11e1 (ADR-0048 AM9, ADR-0036 B5) gives macOS its own menu bar, at the top of the screen,
built by `muda` from the same menu model as the drawn bar of Linux and Windows. The new files are
`crates/ui/src/platform/menu/mod.rs` (a description of the menus, on every platform),
`crates/ui/src/platform/menu/muda.rs` (macOS only) and `crates/ui/src/widget/ui/system.rs` (the
interface's side).

**A description first.** `Ui::system_menu(model, app_name, texts)` turns the model into a `SystemMenu`:
every action's name, first shortcut and state resolved from the registry. `SystemMenu::for_macos`
then moves the items whose role is About, Preferences or Quit into the **application menu**, the
first one, named after the program, and tidies the menus they left (no separator at an end, never
two in a row, no empty submenu). The roles are on the model itself:

```rust
.action(ids.quit)
.role(MenuRole::Quit);
```

The description is plain data, so Linux CI checks what the Mac will show.

**The system's own items** (F2.11e2). Every Mac program has the same items around ours, and
`for_macos` adds them in Apple's order:

```text
Settings…            ⌘,    (our Preferences action, named the macOS way)
───────────────
Services             ▸
───────────────
Hide Orchestra       ⌘H
Hide Others         ⌥⌘H
Show All
───────────────
Quit Orchestra       ⌘Q    (our Quit action, with the program's name)
```

and a **Window** menu before Help (Minimize ⌘M, Zoom, a line, Bring All to Front), to which macOS
appends the list of windows; if the model ever has its own submenu with the role Window, the
system's items go at its start instead. These are `SystemItem::System { command, name }`: the
system does what they do, no action of ours runs, and `muda` builds them with its predefined
items (`PredefinedMenuItem::hide`, `minimize`, `bring_all_to_front`…), which carry macOS's own
shortcuts. There is no About item yet: it comes as a real action with its window (F2.12).

The names are ours, because macOS does not translate the items a program builds itself and
`muda`'s defaults are English. The app reads them from the catalogues into a `SystemTexts`
(`orchestra_app::system_texts`); the messages name the program through `{ app-name }`, so each
language puts it where it wants:

```fluent
menu-mac-quit = Esci da { app-name }
```

(`{ app-name } beenden` in German). Fluent's isolation marks around the reference are dropped.
The words are Apple's in each language (Firefox's macOS menus and Apple's own guides, glossary
entries `mac_*`), including the title case of the English names ("Hide Others"), so they match
every other Mac program.

**`muda`.** On macOS the window installs the description once, when the event loop runs:
submenus, items (check items for toggles) and separators, each action item with its state and its
shortcut as a `KeyAccelerator`, the **logical** key, so ⌘? is the character "?" and works on every
layout. The Help menu is given to the system. `winit`'s own default menu is switched off
(`with_default_menu(false)`), or the two would fight over the bar. Elsewhere `install` answers
`None`.

**Choosing an item.** `muda` calls back on the main thread; the window sends
`ShellEvent::MenuAction` through its proxy (ADR-0040 W3) and the app runs it with
`Ui::run_action`, on the shortcuts' path: Copy goes to the focused field (AM13), Quit becomes the
application's message.

**States** (choice 3a). The registry's marks of changed actions keep one reader, the interface,
which drains them at every frame; once a system menu exists it also keeps them for the window,
which takes them after every batch of events (`Ui::take_menu_updates`) and tells `muda`. The six
editing actions change with the focused field without the registry knowing, so their states are
compared with the ones the menu last got at the same moment.

**Tests.** `crates/ui/src/platform/menu/tests.rs` checks the application menu with the system's
items and the renamed role items, the Window menu (before Help, last without Help, or merged into
the model's own), the tidying, and the shortcuts turned into macOS's modifiers and logical keys; `crates/ui/tests/system_menu.rs`
the description built by the interface, the states handed on once each (also Copy following the
field's selection), and an action run from the system's menu. `crates/ui/tests/system_menu_macos.rs`
builds the menu with `muda` for real on macOS CI: it has its own `main`, because AppKit's menus
are made on the main thread, and answers `nextest`'s `--list` so it runs in `cargo xtask check`.
`crates/app/tests/actions.rs` checks the names in the six catalogues (the program's name in Hide
and Quit, no isolation mark, the ellipsis of Settings) and that no action has ⌘H, ⌥⌘H or ⌘M.

**A typed error (seventh codebase review, R2.1).** `build_system_menu` and the module that builds
the menu with `muda` answered a plain `String` when `muda` refused an item. They now answer
`SystemMenuError`, an exhaustive enum (ADR-0034): `Shortcut { item, message }` when an item's
shortcut is refused, `Append { item, message }` when an item, a submenu or a separator cannot be
added, with the item's name and `muda`'s own message. It exists on macOS only, like the code that
makes it.

#### Our own title bar (Wayland without the compositor's frame)

Step F2.11b2 (ADR-0049) draws our own title bar **only where the system draws no frame**: on
Wayland when the compositor gives no decorations (GNOME); X11, KDE and sway on Wayland, Windows
and macOS keep the system's frame. The new files are `crates/ui/src/platform/decorations/`
(the decision and the Wayland probe), `crates/ui/src/widget/titlebar.rs` (the bar and its
buttons) and `crates/ui/src/widget/ui/title.rs` (the interface's side).

**Who draws the frame.** `winit` does not say whether the compositor accepted to draw the frame,
so before the window exists `orchestra_ui::decorations()` asks it: a second, short connection
(`wayland-client`, `wayland-protocols`, already in the tree through `winit`) creates a toplevel
that never gets a buffer, asks for server-side decorations and reads the mode the compositor
answers. Server-side, or no Wayland at all (X11): `Decorations::System`. Client-side, no
protocol, no answer or any failure: `Decorations::Own`, because a window without a frame could
not be moved or closed. The decision is a small function tested with made-up answers:

```rust
match probe() {
    ProbeAnswer::NotWayland | ProbeAnswer::ServerSide => Decorations::System,
    ProbeAnswer::ClientSide
    | ProbeAnswer::NoManager
    | ProbeAnswer::NoAnswer
    | ProbeAnswer::Failed => Decorations::Own,
}
```

`ORCHESTRA_DECORATIONS=own` (or `=system`) skips the question: that is how our bar is seen on KDE.
`cargo run -p orchestra-ui --example decorations_probe` prints the answer and how long it took: on
KDE Plasma (Wayland), "server-side" in 1.5–3.1 ms per question (debug build).
The program passes the answer both to the window (`WindowOptions::decorations`, the window is
then created with `with_decorations(false)`) and to the interface it builds, so the two agree.
`winit`'s own Wayland decorations (`sctk-adwaita`) are gone, and with them the second `tiny-skia`.

**The bar.** `Ui::add_title_bar(parent, model, spec)` adds a `TitleBar` whose children are the
leading window buttons, the menu bar of ADR-0048 in a **compact** form (as wide as its titles,
drawing no background of its own), then the trailing buttons; the title goes in the free space,
centred on the window when it fits. `TitleBarSpec::gnome_default` has only Close, GNOME's
default; reading the user's layout from the system comes with F2.11b3.

**What it asks of the window.** A widget can now ask something of the window through its event
context (`EventCx::request_window`); the interface queues it and the application hands it on
(`Ui::take_window_request`, before its own Quit and Full screen). Four new `WindowRequest`s:
`Drag` (a press on the free space and a move of more than 4 logical pixels, so a double click
is still possible), `ToggleMaximized` (a double click, the Maximise button), `Minimize`, and
`ShowWindowMenu { at }` (a secondary click). Close is the existing `WindowRequest::Close`, the
same path as the system's close button. The window carries them out right after the event.

**The window's state.** A new input event, `InputEvent::WindowState { maximized, fullscreen }`,
sent when the window opens and after every resize that changes it: Maximise becomes Restore (also
for assistive technologies), and in full screen the title and the buttons disappear while the
menus stay. The window's focus dims the title and the symbols (`text-muted`).

**Accessibility.** The bar is a `TitleBar` node named after the window; the buttons are `Button`
nodes with their names from the catalogues (`window-close`, `window-maximize`, `window-restore`,
`window-minimize`, GTK's words, glossary entries `window_*`), outside the Tab chain.

**The edges** (F2.11b3, ADR-0049 TB7). `softbuffer` cannot draw outside the window yet, so the
resize band is **inside** it: 6 logical pixels along the left, right and bottom edges, which the
content leaves free (`Ui::content_bounds`), and along the top, where it lies over the title bar's
highest pixels instead of above them (owner's choice). Within 16 pixels of a corner the corner
wins. `band_edge` answers which edge a point is on; the interface asks it before any widget sees
the pointer: over the band the pointer takes the edge's shape (four new `PointerShape`s, the
cursor theme's `ew-resize`, `ns-resize`, `nwse-resize`, `nesw-resize`), and a press asks the
window `WindowRequest::Resize(edge)`, which calls `winit`'s `drag_resize_window`. An open menu
takes the press instead (it closes). A one-pixel `border` line around the window is drawn by
`WindowFrame`, a root of its own in the widget arena recorded after the interface on its layer:
above the content, below every menu. Maximised or in full screen, band and line go and the
content takes the whole window again.

**The buttons' layout** (TB4). `orchestra_ui::button_layout()` reads GNOME's
`org.gnome.desktop.wm.preferences button-layout` once through the desktop portal (`ReadOne`,
then the older `Read`), on a thread of its own, waited for at most 250 ms; `TitleBarSpec::
from_setting` turns the text into the two lists of buttons:

```rust
assert_eq!(parse("appmenu:minimize,maximize,close"), (vec![], vec![Minimize, Maximize, Close]));
```

Names our bar does not have (`appmenu`, `icon`, `spacer`) are skipped, a button named twice
appears once, without a colon everything goes on the leading side. The program reads it in
`main` only when our bar is drawn and passes it to `Demo::with_decorations`, so the tests and the
screenshots never depend on the desktop they run on.

**Measured.** `title_bar_focus_change` (in `benches/widgets.rs`): the real panel of 200 widgets
under our bar with three buttons, the window losing the focus: 0.39 M instructions, under an
event's 0.5 M. The guides' strip `title-bar.png` is rendered by the scene `title-bar` of
`cargo xtask screenshots` (the program's menus, three buttons, 640 × 36 logical pixels).

**Tests.** `crates/ui/src/platform/decorations/tests.rs` (the decision, the override and the
buttons' layout), `titlebar.rs`'s own (the band's edges and corners),
`crates/ui/tests/title_bar.rs` (13 tests: layout with buttons at either edge, drag only after a
move, double click, window menu, buttons on release, the menus still opening, full screen, the
accessibility tree, Tab; since F2.11b3 the band from every edge and corner, its top over the bar,
no band when maximised or in full screen, an open menu taking the press), a no-allocation test
in `widgets_no_alloc.rs`, and in `crates/app/tests/demo.rs` the demonstration with
`Decorations::Own`. Three injected bugs (no drag threshold, Close asking to minimise, the band
resizing under an open menu) were caught. The probe itself needs a compositor: it is
checked by hand.

**One walk over the window buttons (fifth codebase review, A3).** Renaming the window buttons
(a change of language) and giving them the window's state (maximised, focused, full screen) each
walked the title bar's buttons with the same chain of lookups; `Ui::window_button_mut(place)` now
answers the button and its slot for both.

**Named flags instead of anonymous booleans (sixth codebase review, P2.1).** The title bar told the
interface what to redo with tuples of `bool` (`(record, layout, access)`), and the interface
marked a widget with calls such as `mark(slot, false, false, true)`, which said nothing at the
call site. `Refresh` (in `widget/tree.rs`) names the three needs, with the constants `NOTHING`,
`RECORD`, `ACCESS` and `EVERYTHING`; the window buttons and the bar take the window's state as the
`WindowState` it already is, instead of two loose `bool`s; and a title of the menu bar receives a
`TitleState { highlighted, open, mnemonic_shown }`. `ScrollArea::new(bool, bool)` stays private
behind its named constructors (`vertical`, `horizontal`, `both`), which already say what they
mean. The default methods of the `Widget` and `WindowApp` traits keep `let _ = (cx, rect);` for
the parameters they ignore: renaming them `_cx` would put the underscores into the traits'
documentation and into what an editor proposes to an implementer (P2.2, dropped by the owner for
that reason).

#### Dialogs

**The secondary button inside a dialog** (F2.21a1). The invisible root of a dialog's layer consumes
the pointer's events so that nothing reaches the window behind, but it leaves the secondary button
unhandled: a text field inside a dialog then opens its context menu under the pointer, as in the
window (see "The main window"). An unhandled event never leaves the modal layer.

**What a dialog is** (ADR-0050 DG1–DG3, SCALETTA F2.12a3a). A question the program asks
("Save the changes?") or an error it reports, drawn by us inside the main window: in the middle,
a panel with a thick frame in the accent colour, a title, a message, an optional detail and a row
of buttons. The application describes it and the interface builds it:

```rust
let spec = DialogSpec::new(DialogKind::Question, title, message)
    .detail(file_name)
    .button(cancel, ButtonRole::Cancel, Msg::Cancel)
    .button(dont_save, ButtonRole::Destructive, Msg::Discard)
    .button(save, ButtonRole::Affirmative, Msg::Save);
let panel = ui.open_dialog(spec, &mut list)?;
```

**The pieces** (`crates/ui/src/widget/dialog.rs`). `DialogSpec` holds the kind (`Question`, or
`Error`, an *alert* for assistive technologies), the texts already translated, and the buttons,
each with a `ButtonRole`: *affirmative* (the first one is the default, drawn in the accent),
*destructive* (never the default), *cancel* (the first one answers Escape; a lone button answers
it whatever its role) and *other*. Two private widgets draw it: `DialogRoot`, the root, which
spans the window but draws nothing, centres the panel on whole pixels and consumes every pointer
event that reaches it; and `DialogPanel`, the box in `surface-overlay` with the menus' corner, a
frame in the `accent` as wide as the new shape token `dialog-frame` (3 logical pixels in every
pair) and no shadow (like the menus), which lays out the texts in a vertical scroll area (a low window
scrolls them and keeps the buttons) and the buttons right-aligned at the bottom, between 320 and
480 logical pixels wide. When no child handled Enter or Escape, the panel sends the default's or
the cancel button's message and closes the dialog.

**The order of the buttons** (`crates/ui/src/platform/dialog.rs`). Windows and KDE Plasma put
the affirmative button first (*Save, Don't save, Cancel*), macOS, GNOME and the other Linux
desktops last (*Don't save, Cancel, Save*). On Linux the desktop is read from
`XDG_CURRENT_DESKTOP`, a colon-separated list in which a `KDE` (any case) means Plasma;
`system_button_order()` reads it once and the application hands the answer to
`Ui::set_button_order`. The decision itself, `button_order(platform, desktop)`, takes both as
arguments, so the tests check every system everywhere.

**In the interface** (`crates/ui/src/widget/ui/dialogs.rs`). A dialog is a layer of the same stack
as the menus: it has a root of its own with the next layer number, so a menu opened from
inside it goes above it, and a dialog opened from a dialog goes above the first; when the last
menu closes, the next menu's layer goes back to just above the topmost dialog. The root is also
pushed as a modal layer (WA4, WB9): Tab cycles inside it, keys go to its focused button and
bubble to the panel, and the pointer reaches nothing behind it. At the opening the open menus
close, the tooltip hides and the focus goes to the default button (or the cancel one, or the
first); at the closing it goes back where it was. The menu bar's keys (Alt, F10, the mnemonics)
and the actions' shortcuts are off while a dialog is open, except the standard editing actions
on a focused field: Ctrl+S must not save behind a question. A dialog's buttons are ordinary
`Button`s made with `closing_dialog()`: activated, they send their message and ask, through
`EventCx::close_dialog`, for their dialog to close at the next frame, so the message is already
queued when the dialog goes. `Ui::close_dialog` closes one from the program, `Ui::dialogs` lists
the open ones, and `Ui::open_dialog_with` opens a panel of the caller's for the Preferences
(F2.12a4). For assistive technologies the panel is a modal `Dialog` (or `AlertDialog`), named by
its title and described by its message (two new fields of `AccessInfo`, `description` and
`modal`), and the dialogs' roots are children of the window node, after the main root and before
the menus.

**Why a frame and no veil** (owner's choice, an amendment of ADR-0050 DG2). The first version
dimmed the whole window under a dialog with a translucent veil (a colour token `scrim`). The
benchmark measured about 47 M instructions to open a dialog in a 1000 × 1000 window, almost all of
it `tiny-skia` blending the veil over every pixel (about 43 instructions per pixel; about 90 M at
1080p), over the frame's budget of 33 M. After screenshots of the veil and of the frame, the owner
chose the frame: only the panel's rectangle is drawn, so opening costs the same in any window. The
window behind is not dimmed; the frame, the default button and the focus tell where to look.

**What the user sees, and does not yet.** Nothing in the program opens a dialog in this step: the
first one the user can open is *About Orchestra* (F2.12a3b), which brings the screenshot and the
guides' chapter (owner's choice C8). The buttons' words *OK*, *Cancel* and *Close* are in the six
catalogues (`dialog-ok`, `dialog-cancel`, `dialog-close`), checked in Qt's catalogues of the
standard buttons (glossary: `ok`, `cancel`, `dialog_close`).

**Tests and benchmarks.** `crates/ui/tests/dialogs.rs`: the order on both conventions and the
focus on the default button; Enter, Escape (also with the focus on another button), Tab cycling
inside; a focused button pressed by Enter, a click outside that does nothing and a click on a
button; an error above a question, closed by Escape alone, with the focus back on the question;
a menu above a dialog; Ctrl+S and F10 doing nothing behind a dialog; the panel's size and place
in a large and in a small window; the frame's width in every pair and the damage of an opening limited to the panel
(and to the focus ring of the field behind); the accessibility nodes. A
bug injected on purpose (shortcuts running behind a dialog) was caught. `widgets_no_alloc.rs`
checks that Tab, keys, the pointer and a click outside the panel of an open dialog allocate
nothing. The benchmarks of `benches/widgets.rs` (group `dialogs`), on the panel of 200 widgets in
a 1000 × 1000 window:

```text
benchmark                       instructions
dialog_open (open + draw)         13 219 421
dialog_tab  (Tab + draw)             582 300
```

Building the dialog costs about 2 M instructions, the rest is drawing the panel: its frame, its
buttons and its texts, whose glyphs are new to the cache. Within the frame's budget of 33 M
(F2.07c), and independent of the window's size.

#### About Orchestra

**What the user sees** (ADR-0050 DG10, SCALETTA F2.12a3b). *Help → About Orchestra* (on macOS the
first item of the application menu, through the *About* role of ADR-0048 AM9) opens our first real
dialog: the logo in the theme's text colour, the title, the version, and in the muted colour the
licence (GNU GPL 3.0 or later), the note that the logo is not under it (all rights reserved), the
source repository's address and the bundled fonts with their licence. One button, *Close*, which
has the focus and which Escape presses too. The action is the fifteenth of the registry,
`help.about`, enabled, with no shortcut on any platform (none of them gives one to About).

**The logo, converted by our own code** (owner's choice 1). DG10 forbids an SVG renderer as a
dependency for one picture. The logo file was made by `pdftocairo` and uses a tiny part of SVG: a
square `viewBox`, one path for the drawing, one path per letter in `<defs>` placed with
`<use x y>`, only the absolute commands `M`, `L`, `C`, `Z`, one colour, the non-zero rule.
`crates/ui/build/logo_svg.rs` reads exactly that and refuses everything else with a typed error
(a `transform`, another element, a relative command, the even-odd rule), so a future edit of the
logo that needs more fails the build instead of drawing another shape. It runs **at build time**:
`crates/ui/build.rs` converts the logo and writes the paths into `OUT_DIR/logo_paths.rs`, never
committed, because the logo is not GPL and must not live in a source file with the GPL's header.
The script also checks that the logo stays inside its canvas, measuring each curve's true extent
(its extrema), not its control points: one control point of the drawing is at x ≈ 2642 on a
2384 canvas, while the curve itself reaches only x ≈ 2228.

```rust
// crates/ui/src/widget/logo.rs: the generated table, included once.
mod generated {
    use super::LogoElement;
    include!(concat!(env!("OUT_DIR"), "/logo_paths.rs"));
}
```

**The widget** (`crates/ui/src/widget/logo.rs`). `Logo::new(side, label)` asks for a square of
`side` logical pixels and draws the ten shapes (the drawing and nine letters, the R twice) with one
uniform scale into the largest centred square of its rectangle, each filled on its own with the
non-zero rule in `ColorToken::Text`: recoloured, never reshaped (`assets/logo/README.md`). For
assistive technologies it is an image (`AccessRole::Image`, new) named by `label`.

**What the dialogs gained** (`crates/ui/src/widget/dialog.rs`). `DialogKind::Information` (a
dialog that asks nothing, a plain `Dialog` for assistive technologies); `DialogSpec::logo(label)`,
the logo above the title at `DIALOG_LOGO_SIDE` (128 logical pixels), centred; and any number of
details, `DialogSpec::details` replacing the single `detail` (the builder `.detail(…)` now adds
one more). The About dialog is built by `crates/app/src/about.rs`: `AboutTexts` reads its texts,
`about_dialog(texts, close)` makes the `DialogSpec`. The version is `CARGO_PKG_VERSION` and the
address `CARGO_PKG_REPOSITORY`, written as plain text (owner's choices 2 and 3: no clickable link
and no commit hash for now). The program now gives the interface the system's order of the
buttons at start-up (`Ui::set_button_order(system_button_order())` in `main.rs`).

**Texts.** Seven new messages in the six catalogues (`menu-help-about` with its mnemonic, the
dialog's `about-*`), after research in Firefox's and GTK's shipped catalogues; seven new glossary
terms (`about`, `version`, `license`, `source_code`, `bundled_fonts`, `all_rights_reserved`,
`logo`). French elides before the program's name (*À propos d'Orchestra*); `about` and
`bundled_fonts` (Spanish *fuentes*) are marked for review.

**Tests and benchmark.** In `logo.rs`: the generated table is exactly what the converter makes of
today's logo, ten shapes inside the canvas; glyphs placed twice, implicit repetitions, and twelve
kinds of unsupported or malformed input refused. In `crates/app/tests/actions.rs`: About is
enabled with no shortcut, opens one dialog with the catalogue's texts filled in, and Escape closes
it. The screenshot scene `about-dialog` shows it for the guides. The benchmark `about_open`
(group `dialogs`, panel of 200 widgets, 1000 × 1000 window):

```text
benchmark                       instructions
about_open (open + draw)          24 068 635
```

About 11 M more than a question, almost all of it `tiny-skia` filling the logo's paths: once per
opening, within the frame's budget of 33 M.

#### The Preferences

**What the user sees** (ADR-0050 DG8–DG9, SCALETTA F2.12a4a). *Edit → Preferences…* (Ctrl+,, or
*Settings…* ⌘, in macOS's application menu) opens a large dialog: the list of sections on the
left, the chosen section on the right, one *Close* button. Today there is one section,
**Appearance** (owner's choice 7; Language, Playback and Keyboard come with F2.12a4b): the
**Theme** (a drop-down of the ten pairs by their translated names, plus the custom theme in use if
the settings chose one), the **Mode** (*System / Light / Dark*, a group of options) and **Blinking
cursor** (a check box). Every change applies at once and is saved half a second later; there is no
OK or Cancel (DG8). Escape, *Close* and Ctrl+, again close the dialog.

**Changing the theme while the program runs** (owner's choice 1). The window received its pair
and mode once, when it opened. Now the app can ask `WindowRequest::SetTheme { pair, mode }`: the
window's `ThemeState` takes the new choice (`set_choice`, which also remembers the system's last
answer, so back to *System* the right half shows at once), redraws everything when what it shows
changed, and tells `winit` the forced half (`set_theme(Some(…))` for Light and Dark, `None` for
System, so the title bar of Windows and macOS matches; back to System the window's own theme is fed
to the reporter, because the system did not report while a half was forced). A mode chosen by hand
in the settings is applied the same way when the window opens. The app applies the pair's density,
text and shape tokens itself with `Ui::set_theme`.

**The settings inside the demonstration** (owner's choice 2). `orchestra_ui::run` now takes
`&mut app` (a `&mut A` is a `WindowApp` too, by a forwarding implementation), so `main.rs` keeps
the demonstration and gets its settings back after the loop:

```rust
demo.attach_settings(store);
let result = orchestra_ui::run(&mut demo, options);
let store = demo.take_settings();
for failure in store.close() {
    eprintln!("orchestra: settings: {failure}");
}
```

The demonstration's `next_wakeup` is the earlier of the interface's and the store's, and its
`advance` hands the store the time, so a change is written half a second after the last one.

**Three new widgets** (`crates/ui/src/widget/choice.rs`, owner's choice 3). `DropDown` looks like
a button with the chosen value and a chevron, as wide as its widest value; a click, Enter, Space or
Down opens its list below it, a menu of the interface built from `MenuItem::Choice` items (new):
the value in use has a check mark and is highlighted when the list is opened from the keyboard, and
choosing closes the list and comes back to the drop-down as `WidgetEvent::Chosen(index)` (new),
which sends the application its message. The widget asks for the list with
`EventCx::open_choices` (or closes it with `close_choices`); the interface opens it at the next
frame (`Ui::open_requested_choices`). `RadioGroup` draws its values as segments in one box, the
chosen one in the accent; it is one Tab stop, the arrows, Home and End choose at once. `ListBox` is
a column of rows, the selected one in the accent, moved by the arrows. All three are one
accessibility node (`ComboBox`, `RadioGroup`, `ListBox`, new roles, with the chosen value in the
new `AccessInfo::value_text`); the list's values are `MenuItemRadio` items.

**The large dialog** (owner's choice 6). `Ui::open_large_dialog(LargeDialog { title, close_text,
close_message, closed_by }, list)` opens a panel of 720 × 520 logical pixels (`DIALOG_LARGE_SIZE`)
within the window, never below 480 × 320 while the window allows it, with the title, an empty
content column that fills the room (its ID is answered, the app adds its widgets there) and
*Close*. The action `closed_by` (Preferences) is the one exception to "no shortcut behind a
dialog": while that dialog is on top its shortcut presses the panel's Escape (DG8).

**The cursor's blink** (owner's choice 5). `Ui::set_caret_blink(false)` keeps a field's caret
solid and stops its wake-ups (`EventCx::caret_blink`, read by the field); a wake-up already waiting
comes once more and shows the caret.

**The Preferences themselves** (`crates/app/src/preferences.rs`). `PreferencesTexts` reads the
texts, `open_preferences` builds the dialog's content on the current settings, and `apply` writes a
change into the settings and answers its `Effect` (a pair and a mode to draw, or the blink), which
the demonstration hands to the window and the interface. `edit.preferences` is now enabled.

**Texts.** Nine messages for the Preferences and the ten pairs' names in the six catalogues, after
research in GNOME Settings', Firefox's and MuseScore's catalogues; the names were approved by the
owner (choice 8: translated where they are common words, *Studio* kept, *Nocturne* kept in French
and German). Nine glossary terms; the German *Darstellung* for the theme is marked for review.

**Tests and benchmarks.** `crates/ui/tests/choices.rs` (8 tests: the drop-down by click and by
keyboard, Escape and a second click closing its list, the group and the list by keys and clicks,
the large dialog's size and content area, its three ways of closing, the caret without wake-ups);
a test of `ThemeState::set_choice`; `preferences.rs`' own tests; in `crates/app/tests/actions.rs`
the whole round: Ctrl+, opens, Tab and End choose Dark (a `SetTheme` request and the settings
changed), Space turns the blink off, Ctrl+, closes. The screenshot scene `preferences-dialog`. The
benchmarks (group `dialogs`, panel of 200 widgets, 1000 × 1000 window):

```text
benchmark                          instructions
preferences_open (open + draw)       10 432 946
drop_down_open   (Enter + draw)      10 276 661
```

Both once per user action, within the frame's budget of 33 M.

**Language and Keyboard** (F2.12a4b1, owner's choices 1–6). The list of sections now holds
three: choosing one replaces the pane on the right (`preferences::show_section`, which removes the
pane's widgets and builds the section's grid; the list keeps the focus).
- **Language**: a drop-down of *System language* and the six languages, each written in its own
  language and identical in every catalogue ("English (US)", "Italiano"…): `main.rs` creates the
  `Localizer` in the settings' language. Since F2.13 the muted note "Applies the next time
  Orchestra starts." is gone, the language changes at once and *System language* names the
  system's (see *Changing the language while the program runs* below).
- **Keyboard**: the modifier of **fine adjustment** (ADR-0046 V3), a group of three options named
  as the platform writes the keys (`modifier_label`: "Ctrl", "Shift", "Alt" in the catalogue's
  words, ⌘ ⇧ ⌥ on macOS). The interface has a new `FineModifier` (`Ui::set_fine_modifier`,
  `EventCx::fine()`, `Modifiers::holds`), which the slider and the splitter read instead of the
  primary modifier. With **Shift** chosen, Shift+wheel over a slider adjusts finely instead of
  scrolling the area around it (a precision of ADR-0046 V5, choice 3).
- **At start-up** `Demo::attach_settings` applies what the settings hold besides the theme: the
  blink, the fine modifier and the user's **shortcuts** (`apply_settings_shortcuts` on the
  registry, whose shortcut texts, and so the menus, follow); what cannot be used comes back as
  `SettingsProblem`s, which `main.rs` writes to the standard error.

```rust
for problem in demo.attach_settings(store) {
    eprintln!("orchestra: settings: {problem}");
}
```

Tests: the fine modifier chosen in `crates/ui/tests/controls.rs`; in `preferences.rs` the language
and the modifier written into the settings; in `crates/app/tests/actions.rs` the saved settings
applied (Quit moved to Ctrl+Shift+Q, the modifier, the blink, an unreadable shortcut reported) and
the sections changing the pane (Language chosen and saved). Screenshot scenes
`preferences-language` and `preferences-keyboard`.

**Playback** (F2.12a4b2, owner's choices 1–6). The values of ADR-0027 §14–§15 tuned by ear are no
longer constants of the engine: `orchestra-playback` has a `Tuning` (`crates/playback/src/tuning.rs`)
of eighteen values, each named by a `TuningValue` with its stable name in the settings file
(`"accent.step"`, `"fp.hold-ms"`), its unit (a step of the 0–127 scale, or whole milliseconds),
its range (steps 0–40, the unstress −40–0, times 0–2000 ms) and its default (round 2 of §15).
The levels the marks reach (*rf* one level up, *fp* from *f* to *p*) stay rules of H3–H4.

```rust
let mut tuning = Tuning::default();
tuning.set(TuningValue::AccentStep, 30); // clamped to its range; `true` if it was outside
let performance = Performance::with_tuning(&doc, &path, &tuning)?;
```

`Performance::new` uses the default; `with_tuning` and `set_tuning` (a whole recomputation, only
when the tuning changed) take the user's. Inside, the tuning travels with each voice's timeline,
which `mark_effect`, `articulation_step` and `profile` read; times become exact seconds
(`ms/1000`), so the defaults give exactly the rationals the constants gave and every earlier test
passes unchanged.

In the settings the values that differ from the defaults go into the `playback` map by name
(`tuning_to_settings`; a value back at its default leaves the map, unknown names stay, S2);
`tuning_from_settings` reads them back, clamping and reporting a value out of range.

The section (`crates/app/src/preferences/playback.rs`) scrolls: a sentence saying the values are
personal, then three groups (*Articulation accents*, *Dynamic accents*, *Changes of level*), each a
grid of rows with a slider and its value written beside it ("+22", "−7" with the true minus, "250
ms" with a no-break space), and *Restore defaults*. A slider sends a plain function pointer, so a
table of eighteen functions (`MESSAGES`, one generic function per index) tells which value moved.
The value's text is formatted from the catalogue message split once around its number (`Around`),
so the language decides where the number and the unit go. Nobody listens yet (the audio comes
with F3): the demonstration keeps the settings and answers `Demo::tuning()`.

Tests: `tuning.rs` (the table, the clamping, the differences), `loudness_cases.rs` (a new tuning
changes the accent and the *fp*, `set_tuning` recomputes only on a change), `preferences.rs` (the
values written by name, *Restore defaults* keeping unknown names), `playback.rs` (the values' texts,
the messages), and in `crates/app/tests/actions.rs` the slider moved by an arrow, its label and the
settings, then *Restore defaults*. Screenshot scene `preferences-playback`.

#### The shortcut editor

**What the user sees** (ADR-0048 AM7, SCALETTA F2.12c1). The Preferences' Keyboard section shows,
under the fine modifier, every command with its shortcuts (written as the platform writes them),
a search field, and for the selected command its shortcuts with *Add…*, *Remove* and *Restore
defaults*; *Restore all shortcuts* closes the section. *Add…* shows a box, "Press the shortcut,
or Esc to cancel": the combination pressed is added. A fixed key (AM8) gets a muted line beside
the box saying why, and the box keeps waiting. A shortcut that another command has opens a
question over the Preferences, *"Ctrl+N is already assigned to "New""*, with *Reassign* (the
default) and *Cancel*; *Restore defaults* asks the same when some defaults belong to others now,
listing them. Every change applies at once (the menus follow) and is saved.

**The capture box** (`crates/ui/src/widget/capture.rs`, `ShortcutCapture`). A widget of
`orchestra-ui` that looks like a text field and reads keys:

```rust
match key {
    Key::Named(NamedKey::Escape) => self.finish(cx, (self.on_cancel)()),
    // A modifier alone: the user is still building the combination.
    Key::Named(NamedKey::Alt) | Key::Unknown => {}
    _ => {
        let [logical, fallback] = candidates(key, physical, modifiers);
        // … a fixed key → on_refused (and keep waiting); anything else → on_capture
    }
}
```

It reads the key exactly as the actions' lookup does (`candidates`), so what is recorded is what
will match; for that `WidgetEvent::Key` now carries the `physical` key (the keypad's digits are
kept apart). Since the focused widget sees a key before the actions (AM4), even Ctrl+, (which
closes the Preferences) is captured. Tab is not handled, so the focus moves on, and the focus
leaving cancels; one message at most is sent.

**The registry** (`crates/ui/src/action/registry.rs`). New: `ids()` (every action in
registration order), `shortcut_label(shortcut)` (any shortcut written for people, not only the
first), `owner_of(id, shortcut)` (who else has it), `reassign(id, shortcut)` (adds it, taking it
from its owner, all or nothing; answers the loser), `restore_conflicts(id)` and
`restore_reassigning(id)` (the defaults others hold now, and restoring by taking them back).

**The list with details** (`crates/ui/src/widget/choice.rs`). `ListBox` gains a second, muted
column at the right of each row (`details`), `set_items` and `set_selected` (the search replaces
the items), may be empty, and is read as "item, detail" by assistive technologies. When the
selection moves from the keyboard it asks the scroll areas around it to show the selected row
through the new `EventCx::request_reveal`. And a `Label` with an empty text now measures zero, so
a line shown only sometimes leaves no empty line.

**The editor** (`crates/app/src/preferences/keyboard.rs`). `ShortcutEditor` keeps the widgets'
IDs, the search, the commands shown, the selection and the question pending; `handle(message)`
changes the registry and the widgets and answers a `KeyboardOutcome`: nothing, `Changed` (the
demonstration writes `shortcuts_to_settings(registry)` into the settings: only the differences
from the defaults, AM7) or `Ask(dialog)`. The search (`matches`) looks in the name and in the
shortcuts' text, ignoring case. The texts with values (`$command`, `$owner`, `$shortcut`,
`$search`) are `Template`s (`crates/app/src/template.rs`), the generalisation of F2.12a5b's
`NameTemplate` to several variables: one private-use placeholder per variable (U+E000, U+E001…),
so Fluent still decides their order in each language.

**Texts.** 17 new messages in the six catalogues; the glossary gains *shortcut*, *command*,
*reassign*, *add*, *remove* and *search* (MuseScore Studio's and GTK 4's catalogues, and Logic
Pro's guide).

**Limit recorded.** AM7 asks to show a context's shortcut that covers a global one. Since
F2.21c2b1 the `notation` context has eight actions, listed after the menus' ones, but none of their
default shortcuts is also a global action's, so there is still nothing to show by default; the
display comes when the user's choices or a later view's defaults can make such a cover.

**Tests.** `crates/ui/tests/capture.rs` (7): a combination with its modifiers, a modifier alone
waited past, the keypad, fixed keys refused, Escape and Tab cancelling, Ctrl+, captured inside a
large dialog, the list's details, new items and an empty list. `crates/ui/src/action/tests.rs`:
reassigning and restoring by taking back. `crates/app/tests/keyboard.rs` (8): every command
listed, the search by name and by shortcut, a shortcut added and saved, a fixed key refused,
Escape, a conflict reassigned, a default taken back, *Remove* and *Restore all*, the new shortcut
running its command, the texts in six languages. Every expected shortcut text is built with the
registry's own `shortcut_label`, so the tests hold on the three platforms (macOS writes Enter as
"↩": a first version that expected "Enter" failed there in CI). The screenshots
`preferences-keyboard` and `shortcut-conflict` show the section and the question.

#### The shortcut files

**What the user sees** (ADR-0051, SCALETTA F2.12c2). *Import…* and *Export…* beside *Restore all
shortcuts*. *Export…* opens the system's chooser (*Export shortcuts*, the filter *Orchestra
shortcuts* on `*.orchestra-shortcuts`, the name *Shortcuts* proposed) and writes the whole
keyboard. *Import…* reads a file and puts its shortcuts in place of the current ones, asking
first if the user had changed some; afterwards it says how many entries could not be used, when
some could not. A file that is not a shortcut file, is damaged, too large or newer is a translated
error naming it, and nothing changes.

**The file** (`crates/io/src/shortcuts.rs`, `orchestra_io::shortcuts`). JSON with the version
first and the settings file's own entries, with the abstract modifiers:

```json
{
  "orchestra_shortcuts": 1,
  "shortcuts": [
    { "action": "file.new", "keys": ["Primary+n"] },
    { "action": "help.contents", "keys": [] }
  ]
}
```

`from_bytes` and `load` read it leniently entry by entry (the settings file's entry reader,
`settings::read_shortcut_entries`, shared) and count what they drop (`ShortcutFile::dropped`);
the whole file fails with an `ExchangeFileError` when it is unreadable, larger than 1 MiB, not
JSON, without `orchestra_shortcuts`, or newer than version 1. `to_bytes` and `save` write safely
(a temporary file renamed over the target). The migration chain is empty (version 1 is the
first) and uses the engine shared with the project and settings files; a golden file of version
1, `tests/golden/shortcuts-v1/keyboard.orchestra-shortcuts`, is read and written back byte for
byte.

**What is exported** (SF2). `Registry::layout()` lists every action with its whole list,
defaults included, then the kept entries of unknown actions; `layout_to_entries` turns it into
the file's entries. So the file means the same whatever the defaults of the version that reads
it, while the settings file keeps storing only the differences.

**Importing** (SF3). The file is read first (an error changes nothing). If the registry has
differences from the defaults (`overrides()` is not empty) the question *Replace your shortcuts
with those of "File"?* comes, with *Replace* (destructive) and *Cancel*. Then
`apply_settings_shortcuts` starts from the defaults and applies the entries with AM7's rules, and
the settings are written. The report counts the file's dropped entries and the registry's
problems (keys that are not shortcuts, fixed keys, conflicts lost), not the unknown actions,
which are kept.

**Exporting** (SF5). The extension is added to a typed name that lacks it
(`with_extension_added`, the generalisation of the project's `with_project_extension`), and a file
the chooser did not confirm is asked about, as *Save as* does.

**Who gets the chooser's answer** (SF6). The demonstration keeps `chooser: Option<ChooserOwner>`
(`Project` or `Shortcuts`), set when it opens a chooser, so the answer goes to the open project or
to the shortcut editor (`ShortcutEditor::file_chosen`). The editor answers
`KeyboardOutcome::Choose(request)` to ask for one, and `Changed { report }` after an import.

**Texts.** 15 new messages in the six catalogues (the system's reasons reuse the project's error
texts); the glossary gains *import* and *export* (MuseScore Studio's *Import shortcuts*, *Export
shortcuts*).

**Tests.** `crates/io/tests/shortcuts_cases.rs` (4): the golden file, leniency, the files that
are refused, saving and loading back with the failing path. `crates/ui/src/action/tests.rs`: the
layout lists every action and loads back. `crates/app/tests/keyboard.rs` (4 more): the export's
request and the whole keyboard written, the replacement question, the import with its report and
the saved differences, the question before replacing one's own shortcuts, a file that cannot be
imported. The screenshot `preferences-keyboard` shows the two buttons.

#### The theme editor

**What the user sees** (ADR-0037 T7–T8, SCALETTA F2.12b1, owner's choices 1–8 of 2026-11-25).
Under *Theme*, *Mode* and *Blinking cursor*, the Appearance section (which now scrolls) shows
*Duplicate* and *Delete*. With a built-in pair chosen, a muted line says it cannot be changed and
*Delete* is disabled. *Duplicate* makes a custom theme from the chosen one, named "Studio (copy)"
(a number is added when the name is taken), and chooses it; the theme drop-down lists the ten
pairs, then every custom theme. A custom theme shows its **Name** (a field, committed with Enter
or when left), then **Readability** (below), then the heading **Colors** with a line saying which
half is shown, and one row per colour token (a warning dot, its name, a swatch, its value,
*Restore*). *Delete* asks *Delete the theme "Name"?* and goes back to the theme's base.

**Values** (`crates/app/src/preferences/theme.rs`). A value is read by `parse_color`: `#rrggbb` or
`#rrggbbaa`, the `#` optional, any case, spaces ignored; anything else is `None` and changes
nothing (the text stays in the field). `color_text` writes it back (`#rrggbb` when opaque).

**The settings are the theme.** Every action is a function on `Settings`: `duplicate`,
`rename_chosen` (trimmed, made unique by `unique_name`, empty or unchanged does nothing),
`delete_chosen` (back to the base), `choose` (the drop-down's index), `set_color(settings, half,
token, color)`. `set_color` keeps only the differences (T7): the token's earlier overrides of that
half go, and a value equal to the base's adds none, so *Restore* is just `set_color(…, None)`:

```rust
overrides.retain(
    |item| !matches!(item, ThemeOverride::Color { token: name, .. } if name == token.name()),
);
if let Some(color) = color.filter(|color| *color != base) {
    overrides.push(ThemeOverride::Color { token: token.name().to_owned(), rgba: /* … */ });
}
```

The window's theme is then derived from the settings again (`theme_from_settings`), so there is
one source of truth: what is saved is what is drawn. `theme_values` lists the drop-down's values;
a custom choice whose theme is missing shows Studio, as the window draws it.

**The half edited** (choice 2). The editor shows and edits the half the window draws. The window
tells the interface which one with the new `InputEvent::Appearance(half)`, sent as soon as the
window exists and whenever the half changes (the system switched, or the user chose a mode);
`Ui::appearance()` remembers it. The demonstration passes it to `ThemeEditor::show_half`, which
rewrites the fields, the note, the marks and the contrast lines without rebuilding anything (the
focus stays where it is).

**The widgets.** `ThemeEditor` keeps the IDs of the drop-down, *Duplicate*, *Delete*, the area
rebuilt when another theme is chosen, the name field, the note, the rows and the contrast column.
`handle(message)` changes the settings and the widgets and answers a `ThemeOutcome`: nothing,
`Theme` (the demonstration applies the settings' theme to the window and to the interface: the
whole window is the preview) or `Ask(dialog)`. Each colour field sends its message through a plain
function, one per token (`color_message::<I>`, ADR-0045 WA7), on every change, so a value is
applied as soon as it is a colour. Two new widgets help: `Swatch` (`crates/ui/src/widget/swatch.rs`)
draws a small square filled with a colour token, so it follows every change by itself, and
`DropDown::set_values` replaces a drop-down's values and choice (the custom themes come and go).

**Readability** (choice 5, T8, owner's requests of 2026-11-26;
`crates/app/src/preferences/theme/readability.rs`). At the top of a custom theme, so it is seen
without scrolling, and **in plain words, without numbers**: the owner found the ratios ("1.9:1, at
least 4.5:1") meaningless to most people. A first version advised "move the colour away from the
one behind it", and told black text on a dark background to get darker, which is impossible
(owner's report). The warnings now follow three rules.

*The colour to fix.* For each failing pair of `Theme::contrast_failures`, the "culprit" is the
colour the user edited last in this session (`ThemeEditor` remembers it, forgetting it when
another theme or half is shown or the colour is restored), else the one of the two that differs
from the theme's base, else the foreground. The pairs are grouped by culprit, so a white window
background in a dark theme is one warning about the background, not nine about the texts on it.

*Advice that works.* The culprit is moved step by step towards white, then towards black,
keeping its transparency; a direction is advised only if some colour on that path makes **every**
pair the culprit belongs to pass (the failing ones and those that pass now):

```rust
fn all_pass(theme: &Theme, token: ColorToken, color: Color) -> bool {
    let theme = theme.with_color(token, color);
    pairs_of(token).all(|pair| {
        contrast_ratio(theme.color(pair.foreground), theme.color(pair.background))
            >= pair.kind.minimum()
    })
}
```

The path is walked in 64 steps, then the step that first passes is refined by 16 bisections: a
plain bisection would not do, because a pair that passes now may fail half way (the colour
crosses its partner's lightness) and pass again further on. If both directions work, the smaller
change wins (`best_fix`); if neither, the advice is *Restore*. When the warning is about a single
pair, the other colour's way out is added too (choice c): with several pairs, changing all the
backgrounds would break the theme.

*Plain words.* How bad, from the worst pair: below 2:1 *almost invisible*, below 3:1 *hard to
read* (*hard to make out* for graphics, whose threshold is 3:1), up to 4.5:1 *readable, but not
well enough for people who don't see well*. A warning is up to three whole sentences, each its own
Fluent message: `prefs-theme-readability-problem` (kind and severity; the two colours),
`prefs-theme-readability-same` (a plural on the other pairs' count; the culprit) and
`prefs-theme-readability-advice` (*change*, *either* or *restore*, with the directions; the
culprit and the other colour). They select on values, so `Template::with_values` formats each
once per combination (5 + 8 + 7 formats when the language is chosen), with only the colours'
names left as placeholders; `issue_line` joins the sentences with a space, which is not
concatenation: no word of one depends on another. Each warning has the same dot as the rows; with
none, a muted line says every text and control is easy to read. Never a block.

**Text, lines and density** (SCALETTA F2.12b2a, owner's choices of 2026-11-26;
`crates/app/src/preferences/theme/shared.rs`). Between the readability warnings and the colours,
each setting is a block with its name on a line of its own and, below it, the control (taking the
room left), the value (fixed width) and *Restore*, so the values and the buttons still line up on
the right edge. A first version put the names in a column of a grid: in Italian, and with the text
at 150%, the grid was wider than the section and *Restore* was cut at the window's edge (owner's
report); with the name above, nothing can overflow, and a drop-down too narrow shortens its text
with an ellipsis. The blocks are: **Text**, a slider
for the size of all the text, 85–150% of the base's in steps of 5, and drop-downs for the
interface's, the numbers' and the file paths' fonts among the bundled text faces (the music face,
Bravura, is not offered: it would draw symbols instead of letters); **Lines, corners and shadows**,
six sliders with safe limits (corners 0–16 px, lines 1–4, the focus decoration 2–6 as WCAG 2.4.13
asks, the shadow's blur 0–32 and distance 0–16, the dialogs' frame 1–8); **Density**, *Comfortable*
or *Compact*. Each value has its *Restore*; a slider's double click also gives the base's value
(ADR-0046).

These values are **the same in both halves** (owner's choice): `set_shared` writes the override into
both lists of the custom theme, and they are read from the light half, the one the interface takes
them from. As for colours, a value equal to the base's removes the override. One percentage
stands for the six text sizes, each scaled with integer arithmetic:

```rust
pub(crate) fn scaled(size: u8, percent: u16) -> u8 {
    let pixels = (u32::from(size) * u32::from(percent) + 50) / 100;
    u8::try_from(pixels)
        .unwrap_or(MAX_TEXT_SIZE)
        .clamp(MIN_TEXT_SIZE, MAX_TEXT_SIZE)
}
```

`text_scale` reads the percentage back as the step whose six scaled sizes are exactly the saved
ones (the tests check every step of every built-in pair), so the slider never jumps when the
Preferences open again. A change is applied at once: `Ui::set_theme` lays the whole window out
again when the text changes (ADR-0044 TX9); a step of the text slider costs about 0.7 ms natively
on the development machine, far within the 16 ms of a re-layout. The texts are 20 new messages in
the six catalogues, in plain words ("Rounded corners", "Inter, equal-width digits"), with five
glossary entries; the scene `theme-text-lines` shows text at 110% and 12 px corners. Tests: four
in `shared.rs` (scaling, every step read back, both halves and only the differences with the
limits, colours untouched) and three integration tests (the rows before the colours, the text
size in both halves and restored with its slider, shapes, density and a font saved, sent to the
window and each restored, and every control of every Preferences section inside the pane in the
six languages with the text at 150%, which also made the colours' names and the Playback
section's columns share the width instead of taking their content's); five injected bugs were caught, one only once the test checked each
control right after its own *Restore* (a later *Restore*, which moves every control back, had been
hiding it).

**The colour picker in the editor** (SCALETTA F2.12b3b, owner's choices 1–7 and variant B of
2026-11-26). Each colour's swatch is now a `SwatchButton` (`orchestra-ui`: drawn as a swatch, acts as
a button, named "Choose the color “Accent color”" for screen readers). A click opens a
`ColorPicker` **inside the list, under its row** (variant B: no layer above the window): every
colour's row now sits in a block of its own, and the picker is added to that block, so the rows
below move down. The rows still line up without a grid: each has the same parts with the same widths
(the warning mark a fixed 18 px, the name and the field sharing the rest). The picker is laid out
before it takes the focus, so the focus brings it into view whole (a first version focused it
before its layout and it stayed below the visible part, as the screenshot showed). Each move of the
picker (`ThemeMessage::Picked`) sets the colour at once (the whole window is the preview), writes
its code in the field and updates the readability; a code typed in the field, or *Restore*, moves the
open picker (`follow_in_picker`). *Enter* (the picker's new `on_done`) or a new click on the swatch
keeps the colour and closes; *Escape* gives back the colour it opened with and closes, without
closing the Preferences (the picker handles the key first); opening another row's picker closes the
first, its colour kept; the transparency strip shows only for a colour transparent in the theme's
base (the shadow). One step of the picker, with the window redrawn whole at 1920 × 1200, takes about
7.4 ms natively on the development machine (16 ms at worst). Tests (3 more in
`crates/app/tests/theme.rs`): the picker opens under its row, in view and focused, the arrows set the
colour, Enter keeps it; Escape cancels and leaves the Preferences open, the field moves the picker,
another row closes the first; transparency only for the shadow. Five injected bugs were caught.

**The picker's drag, fast and still** (owner's reports of 2026-11-26). Dragging felt very slow when
the program was tried with `cargo run`: measured, the development build spent about 18 ms of work
and 282 ms redrawing the whole window at each step (the release build: 1 ms and 11 ms). The
development profile now optimises the dependencies and our two drawing crates (`Cargo.toml`, a
precision of ADR-0035): 2.8 ms and 15.6 ms. And dragging up and down in the square seemed to scroll
the section: the readability warnings above the picker come and go as the colour changes, moving
everything below by a line while the scroll offset stayed. `ThemeEditor::keep_picker_still` now
moves the offset by the same amount after every refresh (as browsers' scroll anchoring), so the
picker stays under the pointer; the editor knows its scroll area from the Appearance section
(`set_scroll_area`). A test checks the picker does not move while warnings appear above it.

**Focus rings in the scroll areas.** `ScrollArea` clips everything to its viewport, and a focus
ring is drawn 3 px outside its control (1 px + `focus-width`): its documentation asks the content
to leave a padding. The Appearance and Playback sections' columns had none, and the Keyboard
section's list of commands filled the viewport, so the rings of controls at the edges were cut
(the owner saw *Duplicate*'s). The two columns now have the small padding (`Space::S`, 8 px, 4 px
compact) and the list sits in a column with it.

**Texts.** The 24 colour names (`theme-color-*`) and the editor's texts in the six catalogues;
`number-decimal-separator` is gone with the numbers. The glossary gains the colour names, the
editor's words and *readability* (it *leggibilità*, fr *lisibilité*, de *Lesbarkeit*, es
*legibilidad*; KDE's colour scheme catalogues, MuseScore Studio's, WCAG's Understanding page,
web.dev in Spanish, a German WCAG 2.2 map).

**Tests.** In `theme.rs` (4): colours read and written, unique names, duplicate, choose, rename
and delete, only the differences kept. In `readability.rs` (7): the thresholds; the owner's case
(black secondary text on the dark half: one warning, *lighter*); a white background (one warning
about the background, *darker*); a single pair offering both colours; the nearer way winning; the
colour edited last as the culprit; and **every case a user can make with one colour**: each
built-in pair, both halves, every colour set to black, white or a middle grey, with and without
the last edit remembered. For every warning the test checks, with the theme's own
`contrast_failures` (independent of the code under test), that doing what it says works, that the
way advised is right, that the colour advised is the nearest, that the smaller way is chosen, and
that *Restore* comes only when nothing else works. `crates/app/tests/theme.rs` (8), through the
demonstration and the keyboard: a pair duplicated, a colour typed and restored, a value that is
not a colour, the fields following the half, a colour hard to read explained at the top, the name
committed and made unique, *Delete* asked and answered, the texts in six languages (every
sentence's placeholders), and the focus rings of every control of Appearance, Playback and
Keyboard inside their scroll area. Eight injected bugs were caught (five in the advice, three paddings
removed); one injected change was equivalent. The screenshots `theme-editor` and `theme-contrast` show a theme with its accent
changed and a readability warning; `preferences-dialog` now shows *Duplicate* and *Delete*.

#### The theme files

**What the user sees** (ADR-0052, SCALETTA F2.12b2b). *Import…* and *Export…* beside *Duplicate*
and *Delete*. *Export…* (disabled for a built-in pair: there is nothing of the user's in it) opens
the system's chooser with the filter *Orchestra themes*, proposing the theme's own name
(`Night.orchestra-theme`), and writes the chosen custom theme. *Import…* reads a file and **adds**
its theme to the custom ones, never replacing one: a taken name gets a number ("Night (2)"), and
the imported theme is chosen at once. When some entries could not be used a short report says how
many; a file that is not a theme file, is damaged, too large or newer is a translated error
naming it, and nothing changes.

**The file** (`crates/io/src/theme_file.rs`, `orchestra_io::theme_file`). JSON with the version
first and one custom theme, exactly as the settings file holds it:

```json
{
  "orchestra_theme": 1,
  "theme": {
    "name": "Night",
    "base": "studio",
    "light": [{ "color": "accent", "value": "#3366ccff" }],
    "dark": [{ "color": "accent", "value": "#5b9bf0ff" }]
  }
}
```

The settings file's own reader and writer of a custom theme are shared (`read_custom_theme`,
`written_custom_theme`), so a theme means the same in both files. `from_bytes` and `load` read it
leniently override by override and count what they drop or ignore (`ThemeFile::dropped`); the
whole file fails with an `ExchangeFileError` when it is unreadable, larger than 1 MiB, not JSON,
without `orchestra_theme` or without a `theme` object, or newer than version 1. `to_bytes` and
`save` write safely. The migration chain is empty and uses the shared engine; the golden file
`tests/golden/theme-v1/Night.orchestra-theme` (colours in both halves, one translucent, text,
lines and density, a token from the future) is read and written back byte for byte.

**Importing** (`crates/app/src/preferences/theme/files.rs`, `import`). The name is the file's own,
or the file's name without the extension, made unique; a base this Orchestra does not know becomes
Studio; text, lines and density are made the same in both halves, the light half's winning; the
overrides of unknown tokens are kept (a newer Orchestra finds them again). The report's count adds
the entries the reader dropped, a base replaced, the dark half's own text, lines and density, and
what the window's conversion (`custom_theme_from_settings`) cannot use. **Exporting** adds the
extension to a typed name that lacks it and asks before replacing a file the chooser did not
confirm, as *Save as*. The demonstration's chooser now has three possible askers (`ChooserOwner`:
the project, the shortcut editor, the theme editor), and `ThemeOutcome` gains `Choose(request)`
and `ThemeAndReport(dialog)` (the theme applied, then the report).

**Texts.** 12 new messages in the six catalogues (the system's reasons reuse the project's error
texts, as for the shortcut files). **Tests.** `crates/io/tests/theme_file_cases.rs` (4): the golden
file, leniency, refused files, saving and loading back with the failing path. In `files.rs` (2): an
import added, chosen, named after the file and made unique; unknown and mismatched entries counted.
`crates/app/tests/theme.rs` (3 more): the export disabled for a built-in pair, its request and the
theme written, the replacement question; the import chosen and shown, a second one numbered; the
report, and a file that is not a theme refused. Four injected bugs were caught.

#### Changing the language while the program runs

**What the user sees** (SCALETTA F2.13, ADR-0053). In *Preferences → Language* the first value
now names the language the system gives, *System language (Deutsch)*, and the note "applies the
next time Orchestra starts" is gone: choosing a language shows the **whole window in it at once**
(menus, title bar, content, the Preferences themselves, which open again on Language with the
focus on the drop-down). Choosing *System language* reads the system's languages again first.

**Where the system's languages come from** (`crates/ui/src/platform/language.rs`). A small
trait, as for the clipboard:

```rust
pub trait LanguageSource: fmt::Debug {
    fn preferred_languages(&self) -> Vec<String>;
    fn locale(&self) -> Locale {
        let languages = self.preferred_languages();
        Locale::negotiate(languages.iter().map(String::as_str)).unwrap_or(Locale::EnUs)
    }
}
```

`SystemLanguages` asks `sys-locale` (on Linux the environment, `LANGUAGE` then `LC_ALL`,
`LC_MESSAGES`, `LANG`; on Windows and macOS the system's ordered list), `FixedLanguages` answers a
list given in advance: the demonstration holds an empty one until `main.rs` hands it the system's
with `Demo::set_language_source`, so tests and screenshots never depend on the machine. At
start-up `main.rs` uses `SystemLanguages.locale()` when the settings say *System language*.

**How the window is shown again** (`Demo::set_language`). The approach is to **build the views
again from the model and the settings**, not to teach every widget its message key:

1. `Localizer::new(locale)` and `DemoTexts::new` make every text in the new language;
2. the Preferences, if open, close (their section is remembered);
3. what is not a view is renamed in place: the registry (`ActionTexts::apply`: names, mnemonics,
   key names; the user's shortcuts and the actions' states stay), the drawn menu bar
   (`Ui::set_menu_bar_model`, which replaces the bar's titles but keeps the bar widget, important
   inside our title bar, which also owns the window's frame), our title bar's buttons
   (`Ui::set_window_button_names`); on macOS `WindowRequest::RebuildSystemMenu` makes the window
   build `muda`'s bar again;
4. the content column under the bar is removed and built again by `build_content`, the same
   function that built it the first time, with a `ContentState` read from the old widgets (the
   metronome, the count-in, the volume, the field's text, the name above the staff, the divider):
   those options belong to no model yet, so their widgets are the only place they live;
5. the Preferences open again on their section (`open_preferences` now takes the section).

The open project and its undo history, the settings and the theme are never touched. The change
is refused (`Ok(false)`) when the language is already shown, or when another dialog or a file
chooser is open, so a question waiting for its answer is never lost.

**Tests and cost.** `crates/app/tests/language.rs` checks, for every language and with both kinds
of frame, that after the change the accessibility tree and the registry's texts are **exactly**
those of a window built from the start in that language (no text left behind), that what the user
changed survives, that the Preferences come back on Language with the focus, that *System
language* reads the system again, and that a dialog keeps the change waiting; five bugs injected
on purpose were all caught. `crates/app/benches/language.rs` measures the whole change with the
frame drawn: 17.2 M instructions, about 10 ms on the reference laptop (budget: 50 ms from input
to frame).

#### What the application's files, sections and actions share

Fourth codebase review (2026-12-01, points A7–A9, approved by the owner), in `orchestra-app`:
`src/file_failure.rs` (new), `src/actions.rs`, `src/preferences.rs` and the places that used
their own copies. Nothing changes on screen or in the catalogues.

**One rule for the system's reasons (A7).** When a file cannot be read or written, the user can
act on a few reasons (the file is not there, a permission is refused, the disk is full); every
other one is "could not be read" or "could not be written". *Open* and *Save*, the recovery of a
copy, and the shortcut and theme files' import and export each chose with their own `match` on
the error kind. They now ask

```rust
pub(crate) const fn io_reason(kind: ErrorKind, writing: bool) -> IoReason
```

and only pick their own words; `IoReason::key` gives the project's catalogue key, which the
recovery dialog formats itself. The automatic save keeps its own short list
(`autosave_dialogs`): it names only the reasons that make it stop.

The shortcut files (`KeyboardTexts`) and the theme files (`FileTexts`) each loaded the same 11
texts (the project's sentences for those reasons, the "kept" note after a failed write, and the
question before replacing a file). They now keep one `FileFailureTexts` each, in a field named
`files`, whose `io_message(kind, writing)` picks the sentence; the template with a value is still
checked in the six languages through each section's `templates()`.

The fifth review (A1) went one step further: with one error type for both kinds of file, the two
sections' error dialogs became one, `file_failure::exchange_error_dialog`, which each section
calls with its own three sentences (`ExchangeTexts`: a file of another kind, a newer format, a
damaged file) and the message that closes it.

**One `set_label` (A8).** Giving a label a new text and laying it out again only when it changed
was written twice (the keyboard and theme sections); the Saving section and the Playback values
always laid the label out again. `preferences::set_label` is now the one helper, used by all
four, so a refresh that gives a label the text it already has costs no layout.

**One table of actions (A9).** The fifteen actions were named in five places (the `ActionIds`
struct, `all()`, the specs' tables, the registration, the building of the indices). A local macro,
`action_table!`, now takes each action once, with its documentation and its specification:

```rust
action_table! {
    /// `file.new`.
    new => global("file.new", "menu-file-new", everywhere(ch(PRIMARY, 'n')?), None),
    // …
}
```

and writes `ActionIds` with its named fields (so `ids.preferences` reads as before), `all()`,
`from_registered`, the number of actions and `specs()`, all in the same order by construction.
The steps of Phase 2B will add many actions (note input alone); each will be one entry.

Tests: a unit test of `io_reason` (reading and writing reasons, a missing file while writing is a
write failure); every existing test of the app (dialogs of the shortcut and theme files, *Open*
and *Save*, recovery, the registry on the three platforms) unchanged.

**The texts handed to the registry in order (fifth codebase review, D1).** `ActionTexts::apply`
gave the registry every action's name and mnemonic by searching its list for each one:
O(actions²) in all, harmless with fifteen actions, less so with the dozens of Phase 2B. The
registry asks in registration order, which is the order of the list (both come from `specs`), so
`entry_in_order` answers each question with the next entry and falls back to a search only for a
question out of order: O(actions).

**Errors that cannot happen, and one clock (sixth codebase review, P1.1 and P1.4).** The
interface's errors (`UiError`: an unknown widget, the root removed) are bugs of ours, yet about
thirty calls of the demonstration and the Preferences (opening a dialog, adding, removing or
focusing a widget) discarded them with `let _ =`, and building the demonstration hung a widget
on the root without a word when its parent was missing. They now go through
`orchestra_invariant::ok_or_bug`, and the building through `root_after_bug`: release builds go on
as before, debug builds (every test) stop at the line that failed. The few discards that are
legitimate keep `let _ =` with a comment (an assistive technology's action on a widget removed
since, a busy layer already up, a language whose catalogue loaded already).

The demonstration also read the clocks itself in five places: `Instant::now()` for the automatic
save's timer and the wake-ups, `SystemTime::now()` for the recovery copies' times. The monotonic
time now always comes from the interface (`Ui::now`, moved by `advance`, which the tests drive),
and the date from `Demo::wall_clock`, the system's in the program and settable with
`Demo::set_wall_clock` for tests and screenshots. A test can no longer depend on how fast the
machine running it is through those paths.

**The worker's answer, always in a later batch (ADR-0054 AT1).** The intermittent failure of the
recovery tests (about once in thirty runs, on macOS in CI and locally) had another cause, found
while doing the above: right after sending a job, the demonstration took every answer already
there, so on a fast machine the worker thread's answer was handled in the same batch, the busy
state lasted no batch at all, and a test that then waited for the job (`wait_for_project`) or
looked at the busy state failed. Now only the answers of jobs run on the interface's own thread
are taken at once (`ProjectWorker::take_ran_here`); the thread's comes in the next batch, which
its waker starts immediately. Nothing changes for the user, and the tests are deterministic: 60
runs in a row of the six suites concerned, without a failure.

#### The file choosers

**What the user sees** (ADR-0050 DG4, SCALETTA F2.12a5a). *File → Open…* (Ctrl+O, ⌘O) and *File →
Save as…* (Ctrl+Shift+S, ⇧⌘S) open the **system's own** window for choosing a file: the native
dialogs on Windows and macOS (a sheet on the window there), the XDG desktop portal's on Linux (the
KDE or GNOME chooser, whichever the desktop provides). The chooser is titled *Open project* or *Save
project as*, shows `*.orchestra` files under the filter *Orchestra project*, and *Save as* proposes
`Untitled.orchestra` (or the project's own name once it has one). What happens to the chosen path is
the next section's (F2.12a5b). While the chooser is open our window keeps redrawing, but nothing in it reacts,
and it cannot be closed. On a Linux system with no file chooser at all, the user gets an error,
*Files can't be chosen*, which says to install `xdg-desktop-portal` and the package for the desktop.

**The pieces** (`crates/ui/src/platform/file_chooser/`). `FileRequest` is what the application
asks: open or save, the title, the filter's name and extensions, the name proposed when saving, the
folder to start in (none yet: the system then opens the last one used). `FileChoice` is the answer:
`Chosen(path)`, `Cancelled` or `Unavailable`. The window starts a chooser through the crate-private
trait `FileChooser`, whose one implementation, `system.rs`, is the only file that names `rfd`
(0.18.0, with the features `xdg-portal` and `wayland`: the second is what gives the portal our
window as parent on Wayland). The flow:

1. the application calls `Ui::choose_file(request, list)`, which puts an empty modal layer over the
   window and keeps the request;
2. after every batch of events the window asks `WindowApp::take_file_request()` and, if there is
   one, starts the chooser with our window as parent (`set_parent`, read on the main thread while
   the window surely exists);
3. a worker thread, `orchestra-file-chooser`, waits for the answer, so the interface thread stays
   free;
4. the answer comes back through the event loop's proxy as `ShellEvent::FileChosen` and reaches
   `WindowApp::file_chosen`, where the application removes the layer (`Ui::file_chosen`) and acts:

```rust
// The application asks (an action's handler, `crates/app/src/demo.rs`):
let _ = self.ui.choose_file(open_request(&self.files), list);

// The window answers later, through the proxy (`WindowApp::file_chosen`):
fn file_chosen(&mut self, choice: FileChoice, list: &mut DisplayList) {
    self.ui.file_chosen(list); // the blocking layer goes
    match choice {
        FileChoice::Chosen(path) => { /* the open project opens or saves it (F2.12a5b) */ }
        FileChoice::Cancelled => {}
        FileChoice::Unavailable => { /* the error dialog */ }
    }
}
```

**Where the chooser is created.** `rfd`'s dialogs do their work when their future is *created*, not
when it is first polled. On macOS that means calling `AppKit`, which must happen on the main
thread: the future is created in `SystemChooser::start`, called from the event loop, and the sheet
does not block. On Windows the creation starts `rfd`'s own thread with the system's dialog, owned
by our window. On Linux the creation calls the portal at once, so there it happens on the worker,
after the probe below. The worker waits with `block_on`, a dozen lines of our own on
`std::task::Wake` (the waker unparks the worker, which parks between polls): `futures-lite` and
`zbus` are Linux-only dependencies here and `pollster` comes only with `rfd`'s Linux feature, so a
new crate for Windows and macOS was not worth it. If the system refuses the worker thread, the
answer is `Unavailable`, never silence.

**Cancelled or failed?** (`portal.rs`, Linux). `rfd` answers `None` both when the user cancels and
when nothing could open (no FileChooser portal, then no `zenity` to fall back on). So before showing
anything the worker reads the `version` property of `org.freedesktop.portal.FileChooser` through
`org.freedesktop.DBus.Properties.Get`, on a `zbus` connection of its own whose calls are limited
to 5 s: the call succeeds exactly when a portal back end implements the chooser. When it fails,
`program_in_path` looks for `zenity` in the `PATH` folders. With neither, the answer is
`Unavailable` at once; otherwise `rfd` runs and its `None` means `Cancelled`. The decision itself,
`decide(available, show)`, takes the two system parts as closures, so the tests play every case.
One case stays silent and is recorded (ADR-0050, `docs/native-deps.md`): a portal that answers on a
system without libdbus-1 and without `zenity`.

**The blocking layer** (`crates/ui/src/widget/ui/files.rs`). A layer of the dialogs' stack whose
panel is `Blocker`, a widget with no size that draws nothing: the window looks as it was, but the
root of the layer consumes the pointer, no widget inside can take the focus (so keys, typed text
and Tab reach nothing), and the menu bar and the shortcuts are off as under any dialog: a second
Ctrl+O cannot open a second chooser. It is not one of `Ui::dialogs`, and the window node does not
list it for assistive technologies, which should read the system's chooser instead.
`Ui::choose_file` answers `false` while a chooser is pending, `Ui::choosing_file` tells whether one
is, and the shell (`crates/ui/src/window/shell.rs`) keeps a `choosing` flag of its own: while it is
set it starts no other chooser and ignores the close requests (the system's button, Alt+F4, Quit),
as Windows and macOS do with the parent of a modal dialog.

**In the application** (`crates/app/src/files.rs`). `FileTexts` reads the six new catalogue keys
(`file-untitled`, `file-filter-project`, `file-open-title`, `file-save-title`,
`file-chooser-unavailable-title`, `file-chooser-unavailable-message`), dropping Fluent's isolation
marks around the program's name. `open_request` and `save_request` build the two requests with the
extension `orchestra_io::PROJECT_EXTENSION` (a new constant of `io`, ADR-0029 S14, so the program
spells it once), and `unavailable_dialog` the error with its *OK* button. The actions `file.open`
and `file.save-as` are now enabled; `file.new` and `file.save` came with F2.12a5b. The glossary has
two new terms, *project* and *untitled*, researched in MuseScore Studio's catalogues and in Logic
Pro's and Cubase's localised manuals.

**What it costs.** On Linux the stripped release binary grows by 181 248 bytes (+1.4%, this step's
code and texts included) and `rfd` adds about 7 s of work to a clean release build; new crates:
`rfd` and `pollster` on Linux, `rfd` on Windows, `rfd`, `block2` 0.6, `dispatch2` and
`objc2-uniform-type-identifiers` on macOS (`block2` 0.6 is listed in `deny.toml` next to winit's
0.5). The probe costs one connection and one call per chooser, on the worker.

**Tests.** `platform/file_chooser/tests.rs`: the decision in its three cases (the chooser never
shown when nothing can appear), the `PATH` search, the two requests, `block_on` with a ready future
and with one woken from another thread (`program_in_path` is compiled on every system, though only Linux calls it, so its tests run on all three). `crates/ui/tests/file_chooser.rs`: one request at a time,
the layer blocking typing, Tab, a click, the shortcuts and F10, the focus back after the answer, a
chooser above a dialog, no dialog for assistive technologies. `widgets_no_alloc.rs`: input behind
the layer allocates nothing. `crates/app/tests/files.rs`: Ctrl+O and Ctrl+Shift+S with their texts
and filter, a second Ctrl+O refused, a missing file chosen reported (F2.12a5b), *Cancelled*, the error dialog for
*Unavailable*, the texts in the six languages. A real chooser needs a desktop: it is checked by
hand.

#### The open project

**What the user sees** (ADR-0050 DG5, SCALETTA F2.12a5b). The window is named after the project:
*Untitled — Orchestra* for a project never saved, *Song — Orchestra* for `Song.orchestra`, with a
bullet in front (*• Song — Orchestra*) while it has unsaved changes; our own title bar shows the
same text. *File → New* (Ctrl+N) makes a new project, *Open…* reads one, *Save* (Ctrl+S) writes
over the project's file (or asks for one the first time), *Save as…* writes a new file, which from
then on is the project's. Before *New*, before *Open* and before the window closes (Quit, the
system's close button, Alt+F4, our title bar's close button) a project with unsaved changes asks
*Save the changes to “Song”?* with *Save*, *Don't save* and *Cancel*. A name typed without
`.orchestra` gets it; if a file with the name so made already exists, the program asks *“Song.orchestra”
already exists. Do you want to replace it?* (the focus on *Cancel*, so Enter and Escape both keep
the file). Every failure is a translated error that names the file, with its path under the
message.

**The logic** (`crates/app/src/project/mod.rs`), without widgets, so the tests drive every path:

- `new_document()`: what *New* makes. The model has no defaults on purpose
  (`DocumentBuilder::new` takes them), so until the "new score" dialog exists they are constants
  here: 4/4, ♩ = 120 not printed, C major, **one empty bar**, no tracks. One bar because the model
  keeps at least one everywhere else (deleting bars always leaves one).
- `OpenProject`: the `Editor` (the one history, ADR-0026), the file's path (`None` for
  *Untitled*) and the editor's **history state** when it was opened or last saved.
  `is_modified()` compares that with the state now, or answers `true` while a gesture (a drag) is
  open; since F2.22c1 undoing back to the saved point is no longer a change and redoing is again
  (ADR-0066 precision L6, which completes DG5). `save_job(path)` makes the job that writes a
  snapshot of the document, and `saved_at(path, state)` adopts the path and the state once that
  job succeeded (F2.14a, see *The project worker thread*).
- `ProjectFlow`: the project and the `Step` it is in, `Idle`, `Asking(Then)`, `Saving(Option<Then>)`,
  `Replacing { path, then }`, `Opening`, or (since F2.14a) `Writing(Option<Then>)` and `Reading`, where `Then` is what waits for the project to be put
  away (`New`, `Open`, `Close`). Every input (`new_project`, `open`, `save`, `save_as`, `close`,
  `save_answer`, `chosen`, `replace_answer`, and `finished` for a job's answer) answers an optional
  `ProjectEffect`: ask to save, open a chooser, confirm a replacement, hand a job to the worker,
  report a failure, or close. A command while a step is open
  is ignored; what waits runs only if the project was really put away (*Don't save*, or a save that
  succeeded).
- `with_project_extension(path)`: adds `.orchestra` unless the extension already is that (in any
  case), on the `OsStr`, never on a lossy string: `Song.txt` becomes `Song.txt.orchestra`, `Song.`
  becomes `Song.orchestra`.

```rust
// Quit with unsaved changes, a project never saved:
let mut flow = ProjectFlow::new(OpenProject::new()?);
// … the document changes through flow.project_mut().editor_mut() …
assert_eq!(flow.close(), Some(ProjectEffect::AskToSave { name: None }));
assert_eq!(flow.save_answer(SaveAnswer::Save), Some(ProjectEffect::ChooseSave { name: None }));
// The chooser answers "…/Song": the flow hands out the job that writes "…/Song.orchestra".
let Some(ProjectEffect::Run(job)) = flow.chosen(Some(folder.join("Song"))) else { return };
// The worker thread runs it (F2.14a); its answer lets the window close.
assert_eq!(flow.finished(job.run()), Some(ProjectEffect::Close));
```

Until F2.14a reading and writing happened on the interface's thread: `orchestra-io`'s benchmarks
give about 5.5 ms to save and 11 ms to load the normal reference score, and the heavy one (168 /
396 ms) was a visible pause. They now happen on a worker thread: see *The project worker thread*.

**The texts** (`crates/app/src/files.rs`). `ProjectTexts` holds 25 new catalogue messages: the two
window titles, the two questions, the buttons *Save*, *Don't save*, *Replace*, and one title per
failed operation with one message per reason the user can act on (file missing, not allowed,
unreadable, too large, not a project, newer format, damaged; permission, disk full, write error,
internal error; and "the file already there was left as it was" under every failed save). The
texts that hold a name are formatted once with a placeholder, U+E000, instead of the name
(`NameTemplate`), because the demonstration keeps formatted texts, not the localizer; Fluent still
decides where the name goes, and a test checks that every language has exactly one placeholder.
`window_title`, `save_changes_dialog`, `replace_dialog` and `project_error_dialog` build the title
and the dialogs. The glossary has two new terms, *don't save* and *replace*, from MuseScore
Studio's and GTK 4's file chooser's catalogues (downloaded and searched on 2026-11-25).

**In the demonstration** (`crates/app/src/demo.rs`). The `Demo` holds the `ProjectFlow` and runs a
step for New, Open, Save, Save as and Quit (all enabled now), for the answers of the two questions
and for a chooser's answer; `show_effect` turns a `ProjectEffect` into a dialog, a chooser or
`WindowRequest::Close`, and `refresh_title` gives the interface the title after every step.

**In `orchestra-ui`** (a precision of ADR-0040). Two new methods of `WindowApp`:
`close_requested(list) -> bool` (the window asks before closing: `false` keeps it open, the app
shows its question and closes later with `WindowRequest::Close`) and `title() -> Option<&str>`
(asked after every batch of events; the window calls `set_title` only when it changed, and opens
with it). `Ui::set_title` now also updates our title bar (ADR-0049), and `Ui::title` reads it. Our
title bar's close button sends the new `WindowRequest::RequestClose`, which the window handles like
the system's close button, so it asks the app too.

**A bug found on the way** (`crates/core-model/src/edit.rs`). Inserting bars at the start of a
document **without bars** left the initial meter shifted past the new last bar, which validation
rule 13 forbids and the project file cannot write (`SaveError::Encode`). Now an insertion into a
document without bars takes the span's entries and the initial meter, dropping the shifted copy,
and removing every bar (only undo does it) appends a copy of the first bar's meter that slides to
the start; a span whose first bar has another meter is refused, so undo stays exact. Test:
`bars_inserted_into_a_document_without_bars_keep_it_valid`.

**Tests.** `crates/app/tests/project.rs` (14 tests): the new document valid and saved and loaded
back, the extension, Save of an untitled project, Save over its own file, Save as, the replacement
question, the question before New, Open and closing with each answer, a failed save keeping the
window, the three kinds of files that cannot be opened with their messages, every error's message,
the texts in the six languages, and the demonstration: the title following the project, closing
with changes (Escape, then Enter, the chooser, the save, the close), Enter and Escape never
replacing a file. `files.rs`, `demo.rs` and `actions.rs` follow the change (New and Save enabled,
Close of our title bar asking, the window node named *Untitled — Orchestra*). The screenshot
`save-changes-dialog` shows the question. A real window's close and title are checked by hand.

#### The project worker thread

**What the user sees** (ADR-0054 AR1, SCALETTA F2.14a). Opening and saving a project no longer
freeze the window. While a project is read or written the window keeps redrawing and answering
the system, the pointer becomes the system's **wait** shape, and nothing can be clicked or typed
until the work is done: a short moment for an ordinary score (about 5 ms to save and 11 ms to
open the normal reference score), longer for a very large one (168 ms and 396 ms for the heavy
one), but never a window the system reports as not responding. Pressing the window's close button
during a save is not refused: the window closes once the save has finished (or asks about the
changes, if the project changed meanwhile).

**The flow hands out jobs** (`crates/app/src/project/mod.rs`). The flow of *The open project* no
longer reads or writes itself: where it used to call `orchestra_io`, it now answers
`ProjectEffect::Run(Job)` and waits in one of two new steps, `Step::Writing(Option<Then>)` or
`Step::Reading`, for `ProjectFlow::finished(JobAnswer)`.

- `Job::Write { path, state, document }` carries a **snapshot**: `OpenProject::save_job` copies
  the document (`Document::clone`) with the editor's history state. The copy is what the interface's thread
  pays; the encoding and the write are the worker's. The document itself is never shared with
  the worker, so no edit ever waits for a lock.
- When the answer says the save succeeded, `OpenProject::saved_at(path, state)` records the
  **snapshot's** state as the saved one: anything that changed while the job was out still
  counts as modified.
- `Job::Read { path }` is all the worker's: reading, parsing and the full validation of ADR-0029
  build the document there; the flow only swaps it in.
- `Job::run` is a plain function, so the tests run a job where they are, and the worker uses the
  same function.
- A close asked while a job is out (`ProjectFlow::close`) is **kept** (`close_waiting`) and runs
  after the answer, if nothing failed and the flow is idle; after a failure the error is shown and
  the close is dropped, so the user decides again.
- An answer that is not the job's (another kind, or nothing out) changes nothing.

```rust
// Ctrl+S on a project with a file: the snapshot goes to the worker.
let Some(ProjectEffect::Run(job)) = flow.save() else { return };
assert_eq!(flow.step(), &Step::Writing(None));
// … the user keeps editing; on the worker thread:
let answer = job.run();
// Back on the interface's thread: saved at the snapshot's state, still modified.
assert_eq!(flow.finished(answer), None);
assert!(flow.project().is_modified());
```

**The worker** (`crates/app/src/project/worker.rs`). `ProjectWorker` owns one thread,
`orchestra-projects`, started at the first job, with two standard channels: jobs go in and run
**one at a time, in the order sent** (two saves of one file can never cross, a read after a save
sees what the save wrote), answers come out in the same order. After each answer the thread calls
the **waker** given with `set_waker`: in the program, the window's `WindowWaker`, so the event loop
starts a batch and the app takes the answer in its `advance` (`try_take`, never blocking). If the
system refuses a thread, the job runs on the calling thread at once, as before F2.14a
(`ProjectWorker::on_this_thread` makes that path testable). If a job panics (a bug), the thread
catches it and answers `JobAnswer::Stopped`, which the flow reports as `ProjectError::Stopped`:
the operation's usual title (*“Song.orchestra” can't be saved*) and the message that already says
"This is a mistake in Orchestra: please report it.", so no new text was needed, and the window is
never left blocked. Dropping the worker joins the thread after the jobs already sent: a save in
flight at exit is finished, never cut. `wait` blocks for the next answer and serves only the tests
and the screenshots, which have no event loop.

**In `orchestra-ui`** (precisions of ADR-0040 W3 and ADR-0045, F2.14a).

- `WindowWaker` (`src/window/mod.rs`): a `Clone + Send` handle on the event loop's proxy, given to
  the app once with the new `WindowApp::attach_waker`. `wake()` sends an empty event
  (`ShellEvent::Wake`); the batch it starts calls `advance` first, then the window takes the app's
  requests, pointer shape and damage, as after any event of the app. The answers stay the app's:
  carrying them in the window's own event type would make `orchestra-ui` know the app's types.
- The **busy layer** (`src/widget/ui/busy.rs`): `Ui::begin_busy` pushes the same empty modal layer
  as the file chooser's (nothing drawn, the pointer and the keys reach nothing under it, the menu
  bar and the shortcuts off), `Ui::end_busy` removes it and gives the focus back, `Ui::is_busy`
  says whether it is up. While it is, `Ui::pointer_shape` answers the new `PointerShape::Wait` over
  the whole window, and the window's accessibility node is marked **busy** (AccessKit's `busy`,
  ARIA's `aria-busy`), so a screen reader can tell why nothing answers; the layer is not listed
  as a dialog. `end_busy` also finds again what is under the pointer: without it the text field's
  beam came back only when the pointer moved (found by the tests).
- `PointerShape::Wait` (`src/window/pointer.rs`) becomes `winit`'s `CursorIcon::Wait`: `IDC_WAIT`
  on Windows, the cursor theme's `wait` on X11 and Wayland, and on macOS, where no public wait
  cursor exists, AppKit's "busy but clickable" cursor (read in `winit` 0.30.13's sources).

**In the demonstration** (`crates/app/src/demo.rs`). `show_effect` turns `ProjectEffect::Run` into
`Ui::begin_busy` and `ProjectWorker::submit`; `advance` takes the answers ready
(`take_project_answers`), and each one first ends the busy layer, so a question or an error it
brings opens over the interface. `attach_waker` hands the window's waker to the worker.
`Demo::wait_for_project` (tests, screenshots) and `Demo::set_project_worker` (only while nothing is
out) serve the tests.

**Tests.** `crates/ui/tests/busy.rs` (6): one layer at a time, everything blocked (typing, Tab,
clicks, the shortcut, F10), the wait pointer over the whole window and the text beam right after,
the interface given back, busy above a dialog, the window busy for assistive technologies.
`widgets_no_alloc.rs`: input while busy allocates nothing. `crates/app/tests/project_worker.rs`
(12): the snapshot written and later changes still modified, commands ignored while a job is out,
a close waiting for a save and for an opening (closing, asking, or dropped after a failure), an
answer that is not the job's, a stopped job's dialog, the worker's order and waker, the path
without a thread, dropping the worker finishing its jobs, and the demonstration busy while a
project opens with its close waiting. `project.rs` and `files.rs` run the jobs they cause
(`settle`, `wait_for_project`). Three bugs injected on purpose were caught: the current revision
recorded instead of the snapshot's, the waiting close forgotten, and a stopped answer of the wrong
kind accepted.

**Measured** (`crates/core-model/benches/parts.rs`, `snapshot`): a copy costs about **0.51 M instructions** for the normal score and **2.24 M** for the
heavy one, far below one frame. It is so cheap because the voices' content lives in shared,
copy-on-write chunks (`Arc`, ADR-0022 §7, designed for snapshots like this one): the copy shares
them and duplicates only the indices and the small structures, and an edit made afterwards copies
only the chunk it touches. ADR-0054 had estimated it from `to_parts`, a full copy (36 M for the
heavy score); its precision records the measure.

#### Automatic saving and recovery copies

**What it is** (ADR-0054 AR2–AR5, AR7; SCALETTA F2.14b1). While the user works, Orchestra copies
the open project every 2 minutes (1 to 60 in the settings) into a **recovery copy** in a folder of
its own, never over the user's file. If the program crashes, or is killed, the copy is still there
at the next start. Step F2.14b1 built the engine; the question at start-up (*Recover / Discard /
Later*) came with F2.14b2a (next section), the failure's dialog and the Preferences' section with
F2.14b2b (the section after it; nothing edits a document from the window yet, F2.21).

**Where the copies live** (`crates/io/src/platform/state_dir.rs`, AR2). On Linux in
`$XDG_STATE_HOME/orchestra/recovery/` (or `~/.local/state/orchestra/recovery/`), on Windows in
`%LOCALAPPDATA%\Orchestra\Recovery\`, on macOS in `~/Library/Application Support/Orchestra/Recovery/`.
The rules are the settings directory's: environment variables only, the system chosen by value so
that the tests on Linux check all three, empty or relative values ignored, `None` when nothing is
usable (`orchestra_io::recovery::directory()`). XDG's *state* directory is the specification's place
for "state data that should persist between application restarts"; Windows' **local** application
data, not the roaming one, because a recovery copy belongs to this computer.

**A session per process** (`crates/io/src/recovery/session.rs`, AR3, AR5). At start-up
`Session::start` makes `recovery/<start time>-<process id>/` (for example
`20261129T101500Z-4242`, UTC, readable by a person looking at the folder) and creates
`session.lock` in it, locked with the standard library's `File::try_lock` for the life of the
process. In the same directory the automatic save writes `project.orchestra` (the project file
v1, the whole document) and then `recovery.json`, its description, both with the safe write of
ADR-0029 S13, the description **after** the copy so that a description always names a complete
copy (`write_copy`); `remove_copy` removes them in the opposite order. A normal exit calls
`Session::close`, which removes the directory.

**How a crash is recognised.** The lock belongs to the open file handle, and the operating system
drops it when the process ends, however it ends. So `scan`, at start-up, tries the lock of every
other session: taken means that Orchestra is running (left alone); obtained means it ended without
cleaning up, it crashed. A crashed session with a complete copy is returned as a `Found`, **still
locked** so that a second Orchestra starting at the same moment cannot offer it too, most recent
copy first, the ones whose description cannot be read last; one without a copy is removed. Then
`Found::adopt` moves the copy and its description into this process's session (*Recover*: two
renames in the same folder, O(1) whatever the size), `Found::discard` removes it (*Discard*), and
dropping it releases the lock (*Later*).

```rust
let session = Session::start(&root, SystemTime::now(), std::process::id())?;
let found = recovery::scan(&root, Some(session.directory()), SystemTime::now());
if let Some(newest) = found.into_iter().next() {
    newest.adopt(&session)?; // the copy is now ours, opened like any project file
}
```

Why a lock and not a file with the process ID: process IDs are reused, and asking whether a
process is alive needs `unsafe` or a crate; the lock answers "is the owner still there?" with the
standard library alone on the three systems. Two details close the gaps of a lock taken in two
steps (create, then lock; precision AQ3): a scan never removes a session without a copy whose lock
file is younger than one minute (it may belong to a process that is starting right now), and a
starting session that finds its own new lock taken tries again, at most 20 times 5 ms. On Windows
every removal closes the lock's handle first, since a directory with an open file inside cannot be
removed. The folder's name needs a date from seconds since 1970, which the standard library does
not give: `civil_from_days` is Howard Hinnant's public-domain algorithm, a few lines checked
against known dates, rather than a calendar crate for one name.

**The description** (`crates/io/src/recovery/description.rs`, a fourth file format):

```json
{
  "orchestra_recovery": 1,
  "original": "/home/user/Scores/Song.orchestra",
  "name": "Song",
  "copied_at": 1764412345,
  "written_by": "Orchestra 0.0.0"
}
```

`original` and `name` are `null` for a project never saved; `copied_at` is in whole seconds since
the Unix epoch, UTC, so there is no time zone to get wrong (the question of F2.14b2 shows an age,
"5 minutes ago"). The reading is **strict**: nobody writes these files by hand, so an unknown or
missing field, a wrong type or a newer version is an error (`DescriptionError`), and the copy is
offered as one that cannot be read. Version, migrations through the shared engine (an empty chain
today), golden files of version 1 (`tests/golden/recovery-v1/`). A path that is not valid Unicode
(possible on Unix) cannot be written in JSON: it is not recorded, and such a project comes back as
*Untitled* with its content intact (precision AQ5).

**When the copy is made** (`crates/app/src/project/autosave.rs`, AR4). `Autosave` is the timer,
plain logic with no clock of its own: the window gives it the instant. Its rules:
- the timer **starts at the first change** after the last copy or save (the document's revision
  differs from the copy's), and the copy is due one interval later;
- when due, `tick` answers `Tick::Copy`: the demonstration takes a snapshot
  (`OpenProject::copy_job`, the same cheap `Document::clone` as a manual save) and sends a
  `Job::Copy` to the project worker; **editing never stops**, nothing is shown;
- while a **gesture** is open (a drag is not a state to keep), while a manual save or an opening is
  out, or while the previous copy is still being written, the copy is **postponed** by one second
  (`AUTOSAVE_RETRY`), so a long drag wakes the window once a second, not on every frame;
- a manual save that succeeds, or another project replacing this one, **puts the copy away**: the
  flow says so with `ProjectFlow::take_put_away`, and the demonstration sends a `Job::RemoveCopy`;
- `Autosave::written` answers the error to show only for the **first** failure after a success
  (AR7): a dialog every two minutes would be worse than the failure.

**One worker, in order** (precision AQ1). The copies and their removal go to the same
`ProjectWorker` as the user's saves and openings. Jobs run in the order sent, so a removal sent
after a manual save can never be overtaken by a copy still being written, which would leave
behind, and offer after a crash, the copy of a project that was saved. The answers
(`JobAnswer::Copied`, `JobAnswer::CopyRemoved`, told apart by `JobAnswer::is_recovery`) go to the
timer, never to the flow, and never block the interface; a copy that panics answers
`CopyError::Stopped`. If the project is put away while a copy is being written, that copy is
marked stale and its answer does not count as a copy on disk.

**In the demonstration and the program.** `Demo::attach_recovery` hands the session in; `advance`
takes the answers and then gives the timer its turn; `next_wakeup` adds the timer's instant, and
asks to wake at once for a change made after this batch's `advance` (`Autosave::needs_tick`),
since `next_wakeup` cannot change the timer itself. `attach_settings` sets the interval from the
settings' `autosave`. `finish_recovery` waits for the worker's jobs and gives the session back;
`main.rs` starts the session before the window and, at exit, closes it, so a normal exit leaves
nothing to recover. Without a recovery directory, or if the session cannot start, the program runs
without automatic saving, says so on the standard error and tells the demonstration, which shows
a notice (F2.14b2b).

**Tests.** `crates/io/tests/recovery_cases.rs` (8), on real files: the golden descriptions, a
running session left alone and removed on close, two names in the same second, crashed sessions
(made by hand: a directory whose lock nobody holds) found most recent first with the damaged one
last and not offered twice, *Later*, *Discard* and *Recover*, sessions without a copy removed
unless young, what is not a session, the copy written, replaced and removed and never written into
a session that is gone; unit tests for the directory of each system, the calendar, the
description's damages and truncations. `crates/app/tests/autosave.rs` (7): the copy after the
interval and identical to the document, a gesture postponing it, a manual save removing it, off
meaning never, one failure reported once, a normal exit removing the session, nothing without a
session; the timer has its own unit tests. **A crash for real**:
`crates/app/tests/recovery_crash.rs` starts the test binary again as a child that makes a session
and a copy, checks that its session is left alone while it runs, **kills** it (`SIGKILL`,
`TerminateProcess`) and finds its copy offered: the proof on the three systems of the CI that the
operating system drops the lock. Six bugs injected on purpose were caught: the lock ignored by the
scan, the gesture ignored, a stale copy counted, the copy not removed after a save, every failure
reported, and a session that lets its lock go.

**Measured** (`crates/app/benches/autosave.rs`, `autosave_turn`): the interface's part of an
automatic save, the timer's turn plus the snapshot and the description, costs **0.51 M
instructions** for the normal score and **2.24 M** for the heavy one: as much as the snapshot
alone, far below the budget of one frame (16 ms, about 24 M).

#### The question at start-up after a crash

**What it is** (ADR-0054 AR6, precision AQ7; SCALETTA F2.14b2a). When Orchestra starts and finds
the copy of a session that crashed, it asks, before anything else: *Recover unsaved changes?* The
message names the project ("Do you want to recover the unsaved changes to “Sonata”?"), and the
detail says how long ago the copy was made ("Saved automatically 5 minutes ago.") and, if the
user's file was saved after the copy, that it was. Three answers: **Recover** (the default,
Enter), **Discard** (destructive, never the default), **Later** (Escape: the copy stays for the next
start).

**Who finds the copy.** `main.rs` (`start_recovery`) starts this process's session, then calls
`recovery::scan` on the recovery directory, skipping its own session. Only the **most recent**
copy is offered, with `Demo::offer_recovery`: one window holds one project. The others are
dropped, which releases their locks, so they wait for the next start.

```rust
let mut found = orchestra_io::recovery::scan(&root, Some(session.directory()), now).into_iter();
if let Some(first) = found.next() {
    demo.offer_recovery(first);
}
drop(found);
demo.attach_recovery(session);
```

**When the question opens.** Not in `offer_recovery`: there is no window yet. The offer waits in
the demonstration (`OfferStep::Waiting`) and `next_wakeup` asks to wake the window at once; the
first `advance` calls `show_offer`, which opens the question if the copy's description could be
read, or the error of a copy that cannot be read if not. So the question comes "after the main
window opens and before anything else", as AR6 says.

**The texts** (`crates/app/src/recovery.rs`). Plain logic and dialog descriptions, no widgets and
no files: the facts come in as values, so the tests check every case without a disk or a clock.
- `CopyAge::between(copied_at, now)` turns two times in seconds into the age: less than a minute,
  whole minutes, whole hours, whole days, always **rounded down** (so "5 minutes ago" never
  overstates the work in the copy). A clock set back since the crash (a copy "from the future")
  counts as less than a minute.
- `RecoveryOffer::new` collects the name, the original file, the age and whether the original was
  changed after the copy. That compares whole seconds (the description's unit), and a file saved
  in the **same** second as the copy counts as not changed: the copy was made after that save.
  The one file-system read (`modified_seconds`, a `stat` of the original) is done by the
  demonstration, once.
- Why AQ7 replaced the date with an age: the standard library has no time zone, and writing a
  local date would need a crate.

These dialogs are not formatted once per language like the others. The age **selects** a plural
form on its number ("1 minute", "5 minutes"; other rules in other languages), and the placeholders
of `Template` cannot select. So `question_dialog`, `unreadable_dialog` and `discard_error_dialog`
take a `Localizer` and format with the real values. The demonstration makes one for its language
when it shows them: a few catalogues parsed, at most a few times per run.

```rust
let mut args = FluentArgs::new();
args.set("count", FluentValue::from(count));
text(localizer, "recovery-age-minutes", Some(&args))
// en-US: "Saved automatically 5 minutes ago."  it: "Salvate automaticamente 5 minuti fa."
```

**Recover, step by step.** The answer goes to the project flow: `ProjectFlow::recover(copy,
original)` enters the new step `Step::Recovering` and hands out an ordinary `Job::Read` of the
copy (the interface is blocked with the wait pointer, as for an opening). When the document
arrives, it becomes the project through `OpenProject::recovered`:
- it belongs to the user's **original** file, so *Save* writes there, without a chooser; a project
  never saved comes back as *Untitled*;
- it is **modified** until saved. The saved state is an `Option<u64>`, and a recovered project
  has `None`, which no state equals: the title shows the dot even right after
  recovering, because the file on disk lacks the changes. The user's file is written only by an
  explicit *Save*.

Then the flow raises `take_recovered`, and only **now**, with the copy read, does the
demonstration move it under its own session (`Found::adopt`, two renames). That way a second
crash before saving loses nothing. The order matters (owner's choice B): moving the copy first
would put a copy that turns out to be unreadable into this session, whose directory a normal exit
removes, so it would be lost without the user's answer. Recovering is not a "putting away": no
copy is removed, and the automatic save then copies the recovered project into this session as
usual. If the move fails (rare: the recovery directory became read-only in between), the project
stays recovered and the copy stays where it was, offered again at the next start; the failure is
written to the standard error at exit (`Demo::take_recovery_problems`, no log yet: owner's choice
C).

**When the copy cannot be read.** A damaged description, a newer format, or a project file that
does not open (`ProjectEffect::RecoveryFailed`) lead to the same error dialog: *The unsaved
changes can't be recovered*, with the reason (damaged, newer version, missing, not allowed, not
readable, or "a mistake in Orchestra" if the reading stopped), the line "Discard the copy, or
choose Later…" and the session's folder as a detail. Two buttons, *Discard* and *Later*, and no
default: the focus starts on *Later*, so Enter and Escape both keep the copy.

**When Discard fails** (owner's choice D). `Found::discard` can fail (permissions): an error dialog
says why and that the question will come back at the next start. Without it the copy would
reappear with no explanation.

**Tests.** `crates/app/tests/recovery.rs` (11), on real files in a scratch recovery directory: a
crashed session is made by hand (a session started, a copy written, the session dropped without
`close`), found by `scan` as the program does, offered, and answered. Nothing asked without one;
the question's texts (name, age, no line about the original when it does not exist); *Recover*
(the project modified, for the original file, with the copy's bars; the copy moved here, the
crashed session gone, the user's file untouched); saving the recovered project over the original
and the copy going away; a project never saved coming back as *Untitled*; *Discard*; *Later* (the
copy found again by the next scan); only the most recent copy offered; a damaged description; an
unreadable copy **not** moved into this session; the dialogs formatted in the six languages with
counts 1, 2, 5, 11, 21. Unit tests in `recovery.rs`: the age's boundaries and the clock set back;
"changed" only when strictly later. Three bugs injected on purpose were caught: a recovered project
not marked modified, *Later* removing the copy, and the copy not moved after recovering.

**The check by hand: `cargo run -p orchestra-app --example crash`** (`crates/app/examples/crash.rs`).
It runs the program's own code headless: the demonstration with a session in the **real** recovery
directory, the project given on the command line opened through the real *Open* path (or a new
one), three bars inserted, the timer advanced to its due time with a made-up instant, the copy
written by the real job, and then `std::process::abort()`: no destructor runs, the system drops
the lock, exactly what a crash leaves. The next `cargo run -p orchestra-app` asks the question. An
example and not an option of the program, so that the program never carries a "crash now" switch.

**Screenshot.** The scene `recovery-question` makes a crashed session in a scratch folder of the
system's temporary directory (a copy of "Sonata" made five minutes ago), offers it and runs one
batch; the folder is removed afterwards.

**The catalogues kept for the dialogs (fourth codebase review, D1).** The dialogs of this
section and the automatic save's notices are formatted when shown, so `Demo` needs the catalogues
of the interface's language then. It used to build them again (`Localizer::new`) for every such
dialog: about 0.23 ms in Italian in a release build, measured on 2026-12-01, on a path that runs
a few times per session at most. They are now built once, kept in `Demo::localizer` as an
`Rc<Localizer>` (so a caller can hold them while it changes the demonstration), and replaced by
the ones the change of language builds anyway (`set_language`).

#### The automatic save's dialogs and the Saving section

**What it is** (ADR-0054 AR2, AR4, AR7, precision AQ7; SCALETTA F2.14b2b). The last part of the
automatic save the user sees: the **error of its first failure**, the **notice** at start-up when
automatic saving is not available, and the Preferences' **Saving** section. The engine (F2.14b1)
already knew to report a failure only once (`Autosave::written` answers the first failure and then
nothing until a copy succeeds); now the demonstration shows it.

**The dialogs** (`crates/app/src/autosave_dialogs.rs`). Two dialog descriptions built from plain
values, so the tests need neither a disk nor a window:

```rust
pub enum Unavailable {
    NoDirectory,
    Unusable { directory: PathBuf, failure: IoFailure },
}

pub fn autosave_unavailable_dialog<M>(localizer: &Localizer, reason: &Unavailable, ok: M)
    -> Result<DialogSpec<M>, I18nError>;
pub fn autosave_error_dialog<M>(localizer: &Localizer, error: &CopyError, directory: &Path, ok: M)
    -> Result<DialogSpec<M>, I18nError>;
```

The reason named is one the user can act on: a permission refused or a read-only disk gives
*Orchestra isn't allowed to write in the folder for its recovery copies* (the save's own sentence
speaks of "this file or its folder", and the user never chose this folder); a full disk reuses the
save's `project-save-error-full`; anything else has a sentence of its own ("couldn't use the
folder", "the recovery copy couldn't be written"); a copy that could not be encoded or a job
stopped by a mistake of the program reuses `project-save-error-internal`. The error adds *Your work
isn't lost: you can still save it with Save. This message won't appear again until saving
automatically works again.* and the session's folder; the notice adds what it means (unsaved
changes cannot be recovered after a crash) and the folder when there is one. Both have one *OK*.

**When they open** (owner's choice B). Dialogs are layers of a stack, and closing one closes those
above it: an error opened over *Save the changes?* would vanish with the answer, unread, and one
opened during a drag would cut it off. So the demonstration keeps the notice waiting
(`autosave_failure`, `unavailable_notice`) and `show_notices`, at the end of every `advance`, opens
it only when nothing holds the user:

```rust
fn calm(&self) -> bool {
    self.ui.dialogs().next().is_none()
        && !self.ui.choosing_file()
        && !self.ui.is_busy()
        && self.ui.menus().next().is_none()
        && !self.ui.pointer_captured()
        && self.project_state().is_none_or(|state| !state.in_gesture)
}
```

The Preferences count as a dialog: the error waits until they close. `next_wakeup` asks to wake at
once when a notice waits and nothing holds the user; while something does, the input that ends it
(a click, a key, a release) starts the batch that shows it. `Ui::pointer_captured` is new in
`orchestra-ui` for this: a captured pointer is a press not released yet.

**Not available** (owner's choice C). `main.rs`'s `start_recovery` calls
`Demo::autosave_unavailable` when the system names no directory (`Unavailable::NoDirectory`) or
when `Session::start` fails (`Unavailable::Unusable`, with the directory and the failure); the
notice opens in the first batch, once per start. The crashed sessions are not looked at then:
without a session of its own the program could not take a recovered copy in, and they wait on the
disk for a start that can.

**The Saving section** (`crates/app/src/preferences/saving.rs`). After *Language* in the list
(`SECTIONS` now has five), in a vertical scroll area: a muted introduction, the switch *Save
automatically*, the sentence *Save a copy every 2 minutes* above a slider of 1 to 60 (step 1, Page
Up and Page Down by 10, the default 2 for its double click), and the folder of the copies in the
code font, which `Demo::attach_recovery` takes from the session (its parent directory). The slider
is disabled while the switch is off. With automatic saving not available, the title and the
reason replace the folder and both controls are disabled. No *Restore defaults*: two controls, the
default in the guides (owner's choice D).

The sentence selects a plural form on its number, which needs the localizer; the slider's changes
have none at hand, so `SavingTexts` formats the sixty sentences once per language and `every(m)`
picks one in O(1). The messages `PreferencesMessage::Autosave(bool)` and `AutosaveMinutes(u8)` go
through `apply` into `settings.autosave` and come back as `Effect::Autosave`, which the
demonstration gives to the timer (`Autosave::set` with the interface's instant: a new interval
restarts a running timer from now, AQ4) and to the section (`refresh_saving`: the sentence, the
slider's state). `Toggle::is_enabled` and `Slider::is_enabled` are new, for the tests.

**Tests.** `crates/app/tests/autosave_interface.rs` (6), on real files in scratch directories: the
error said once, with its texts and the folder, and said again after a copy succeeded; the error
waiting for *About* to close, for a captured pointer (a press on *Restore defaults*) and for a
gesture of the project begun while the copy was on its way; the notice for no directory and for a
directory where a file stands, once per start, and the Saving section with the reason and both
controls disabled; the section writing the settings (the switch, Right, Page Up, Home) and the
timer taking the new interval, the sentence following in the singular and the plural; the texts in
the six languages. Unit tests: the reasons of each kind of failure, the dialogs' texts, the
sentences' plurals, the slider's whole minutes (NaN included), the settings written by `apply`.
The other tests follow the new order of the sections (Playback is now three Downs away, the focus
rings of the Saving section are checked too). Six bugs injected on purpose were caught: a notice
opened over a dialog, during a captured pointer, during a gesture; the timer not told of a new
interval; the slider never disabled; the notice shown at every batch.

**Screenshots.** `preferences-saving` (the section, the folder named as Linux's default for a user
"you", `Demo::show_recovery_folder`, so the picture never shows the machine's paths),
`autosave-error` (a real failure, a copy written into a folder that is gone, its dialog opened with
a session folder under the same made-up path) and `autosave-unavailable` (no directory).

#### The window and the event loop

Step F2.04a (ADR-0040) puts the drawing of ADR-0039 in a real window. The module `window` of
`orchestra-ui` is the only place that knows `winit` (windows, the event loop, input) and
`softbuffer` (putting CPU pixels on screen); everything outside it sees our own types, so a
`winit` update touches this module only.

**How a program uses it.** What a window shows implements `WindowApp`: `layout` records the whole
interface into the display list when the window gets a size (and after every resize or scale
change), and `input` re-records the segments an event changes. `run` opens the window and runs the
loop until the window is closed:

```rust
let options = WindowOptions {
    title,
    pair: *BuiltInTheme::Studio.pair(),
    mode: ThemeMode::System,
    width: 960.0,
    height: 600.0,
    faces,
};
let demo = Demo::new(&options.faces, &theme, &options.title, &texts);
orchestra_ui::run(demo, options)?;
```

**Frames on demand.** The loop sleeps until an event arrives. A frame is drawn only when the list
has damage, or the window's size or scale changed, so an idle Orchestra uses no CPU. Drawing
renders only the damage into the interface's own full frame (an `Image` in device pixels), then
copies it into `softbuffer`'s buffer as `0RGB`. If that buffer holds exactly the previous frame
(its *age* is 1), only the damaged rectangles are copied and presented with
`present_with_damage`; otherwise (age 0 after a resize, or older buffers when the system rotates
two or three) the whole frame is copied. A frame the *system* asks for with no damage at all is a
whole copy too: on X11 a window restored after being minimised has lost its pixels on screen
although the buffer still reports age 1, and presenting zero rectangles left it black until the
pointer repainted it piece by piece (found by the owner). And when the window becomes visible
again (`Occluded(false)`) the next frame is always a whole copy: on KDE Plasma with X11, restoring
a minimised window sends that event together with a pointer move, so the frame had a little damage
*and* lost pixels, and copying only the damage still left the rest black (found with a diagnostic
build that printed the window's events). Keeping our own frame is what makes partial drawing
correct whatever the system does with its buffers. The damaged regions in device pixels come from
one function (`draw/device.rs`) shared by the renderer and the window, so what is redrawn is
exactly what is presented.

**Input.** `winit`'s events become ours, in logical pixels: the pointer (moved, buttons, left the
window), the wheel (lines, or pixels from a touchpad), keys as the keyboard layout names them (a
character, or a named key such as Enter or an arrow, with repeats), focus, and the modifiers.
Modifiers have an abstract **primary** (Ctrl on Linux and Windows, Cmd on macOS) and a
**secondary** (the other), plus Shift and Alt; shortcuts will be written with `primary`, so one
table works everywhere. Text input and input methods come with the text field in F2.10.

**Following the system's theme** (F2.04b). The window receives the theme as a **pair and a mode**
(`WindowOptions::pair`, `WindowOptions::mode`), not as a resolved half, so it can switch half by
itself. The first time the loop resumes, before the window exists, it starts observing the
system's preference (the previous section) and takes its first answer, so the first frame is
already right. Every change then reaches the window along **one path on every platform**: the
portal's thread on Linux, or `ThemeChanged` fed into the reporter on Windows and macOS, calls the
callback, which sends our own event `ShellEvent::SystemAppearance` through `winit`'s
`EventLoopProxy` (ADR-0040 W3); `user_event` hands it to `ThemeState::set_system`. That function
answers whether the half to draw with changed: if so, everything is damaged and one frame is
drawn; layout does not depend on colours, so nothing is re-recorded. With the mode *Light* or
*Dark*, or with the same half again, nothing is redrawn. On Windows and macOS, right after
creating the window, its own theme is fed once more, to close the gap between reading
`system_theme()` and the window existing (a repeat is dropped). `ThemeChanged` already arrives on
the loop's thread there, and it takes the detour through the proxy on purpose: one rule for
repeats and one place that applies a change, at the cost of one more wake-up per theme change.

**Creating the window.** The window is created invisible, set up (today the surface and the first
size; AccessKit's adapter with the first widgets, which panics if it arrives after the window was
shown), and only then shown. `window/order.rs` does this in a function generic over the window, so
a test checks the order with a fake window.

**The demonstration window.** `cargo run -p orchestra-app` opens `crates/app/src/demo.rs` (in the
crate's library since F2.05, so the screenshots draw the very same view): a raised
panel with its shadow and three controls, a staff of five 1 px lines with noteheads (which must
stay sharp at every scale), four squares that light up with the primary and secondary modifiers,
Shift and Alt, and a disc that follows the pointer (accent colour while a button is held). Moving
the pointer re-records only the disc's segment, so only its old and new place are redrawn. The
title is the localised `app-name`; the theme is Studio in the *System* mode, and switching the
desktop between light and dark while the window is open redraws it in the other half (checked by
hand by the owner on Linux, Wayland and X11). Without a display the program stops with a clear message
("Could not find wayland compositor") instead of a panic.

**Dependencies.** `winit` 0.30.13 and `softbuffer` 0.4.8, with the features of ADR-0036 (X11 and
Wayland loaded at run time; since F2.11b2 no Wayland decorations of `winit`'s own, ADR-0049 TB3).
They bring older copies of some crates (`rustix`, `windows-sys`, `objc2`, `bitflags`,
`thiserror`), listed in `deny.toml` with their exit, `winit` 0.31 (the older `getrandom` was gone
after the dependency updates of the fourth codebase review, and its entry was removed by the
fifth); the `tiny-skia` 0.11 of `winit`'s decorations left with our title bar. The release binary of the demonstration is 7.0 MB.

**Tests.** `window/tests.rs` (13 tests) runs on the three platforms without a display: the primary
modifier on macOS and elsewhere, keys, buttons and wheels, the `0RGB` conversion, copying a region
touches only that region, the choice between partial and whole copies by buffer age, the
presented rectangles in device pixels, the order of window creation (also when creation fails),
`winit`'s themes as ours, and `ThemeState` (the *System* mode follows every answer and asks for a
redraw only when the half changes; *Light* and *Dark* ignore the system). The window itself is
checked by hand by the owner on Linux; on Windows and macOS the theme code is compiled and tested
by CI but not looked at (ADR-0040 W9).

#### The main window (`window`, F2.21a1)

Until F2.21a1 the program opened a *demonstration window* (`demo.rs`, about 2,300 lines): a
preview of the Playback options, a *Track name* field and a hand-drawn staff, built in F2.09c to
try the widgets. Step F2.21a1 (choices V1 and V2 of F2.21a) removes that content and splits the file
into a module, `crates/app/src/window/`, whose type is `MainWindow`. The window is now the menu bar
(or our title bar on GNOME, ADR-0049) and, under it, the **score area**, where the notation view
arrives in F2.21a2.

`MainWindow` is only the **link** between the parts of the program: it owns the interface (`Ui`),
the open project with its worker, the recovery session and the Preferences while they are open,
and turns the widgets' messages into calls on them. No business logic lives in it. Each concern has
its own submodule:

| Module | What |
|---|---|
| `window/mod.rs` | `MainWindow`, its constructors, the language, the Preferences' opening, the message loop |
| `window/texts.rs` | `WindowMessage` and `WindowTexts`: the window's messages and texts in one language |
| `window/frame.rs` | the menu bar or our title bar, the actions, the score area |
| `window/flow.rs` | the open project: its steps, the worker's answers, the automatic save, recovery |
| `window/prefs.rs` | the Preferences: their changes, the theme, the shortcuts, the choosers |
| `window/app.rs` | `impl WindowApp for MainWindow`: what the event loop calls |

```rust
pub struct MainWindow {
    ui: Ui<WindowMessage>,
    // … the project flow, the worker, the recovery session, the settings …
    score_area: WidgetId, // F2.21a1: where the notation view goes (F2.21a2)
}
```

The score area is a widget of its own, `ScoreArea` (`crates/app/src/notation.rs`, since F2.21a2
`notation/mod.rs`, where it holds the notation view: see the next section): it takes all the
room the bar leaves (`Length::Fill` both ways), asks for no size, and paints `surface-sunken`, the
background the pages will lie on (V5). It has no accessibility node yet: the notation view brings
one ("Score, N pages", V7).

```rust
impl<M: 'static> Widget<M> for ScoreArea {
    fn measure(&mut self, _cx: &mut LayoutCx<'_, M>, constraints: Constraints) -> Size {
        constraints.constrain(Size::new(0.0, 0.0))
    }
    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        recorder.fill_rect(cx.rect, ColorToken::SurfaceSunken);
    }
}
```

**What went with the demonstration.** The messages `Metronome`, `CountIn`, `Volume`, `TrackName`,
`RestoreDefaults` and `Ok`, the `StaffPreview` widget, the splitter between options and staff, and
six catalogue keys (`playback-title`, `playback-metronome`, `playback-count-in`,
`playback-metronome-volume`, `playback-track-name`, `playback-track-name-placeholder`) in the six
languages. The same Playback options live in the Preferences since F2.12a4b2, so the user loses
nothing.

**The context menu moves to the Preferences.** The demonstration's *Track name* was the only text
field with the editing context menu (Undo, Redo, Cut, Copy, Paste, Select all; ADR-0048 AM13).
Now every text field of the Preferences has it: the shortcuts' search field, the theme editor's
name and colour values. The menu is carried with the texts the sections are built from
(`KeyboardTexts::field_menu`, `ThemeTexts::field_menu`); the window sets it from its actions
when it is made and again after a change of language, and the sections build their fields through
`preferences::with_menu`, so none can forget it.

```rust
pub fn set_field_menu(&mut self, menu: Option<MenuModel>) {
    self.keyboard.field_menu.clone_from(&menu);
    self.theme_editor.field_menu = menu;
}
```

Doing so showed a bug in `orchestra-ui`: the root of a dialog's layer consumed **every** pointer
button, so a secondary click on a field inside a dialog never opened its menu (the Menu key did).
The root now leaves the secondary button unhandled; the interface then opens the menu of the
widget under the pointer or of its nearest ancestor with one, and nothing leaves the modal layer
(see "Dialogs").

**Tests.** `tests/window.rs` (was `tests/demo.rs`): the window is named and holds nothing of the
demonstration; the score area fills the window under the bar (the whole window on macOS, whose
menus are the system's); our title bar and its Close. `tests/keyboard.rs`: the search field opens
its context menu with the Menu key. `tests/language.rs`: the score area and the user's changes
survive a change of language, and the fields keep their menu in the new language.
`tests/screenshots.rs`: the scene `main-window` shows `surface-sunken` in the middle of the area.
In `orchestra-ui`, `tests/menus.rs`: a field in a dialog opens its menu with the secondary button,
and a secondary click outside the panel opens nothing.

#### The notation view (`notation`, F2.21a2)

Step F2.21a2 fills the score area with the open project's music on pages (ADR-0061). The view is
a small tree of retained widgets inside the score area (NV1):

```text
ScoreArea                       the area under the menu bar (F2.21a1): `surface-sunken`
└─ ScrollArea (both, focusable) scrolling (NV5)
   └─ PageColumn                the pages, stacked and centred; the Document node (NV6)
      ├─ PageWidget             one sheet of paper (NV2)
      │  ├─ SystemWidget        one placed system: one display-list segment (ADR-0056 EG7)
      │  └─ …
      └─ …
```

The module became a folder, `crates/app/src/notation/`:

| File | What |
|---|---|
| `notation/mod.rs` | `ScoreArea` (now a container for the view), `NotationView` (what the window calls), `ZoomRequest` |
| `notation/score.rs` | the shared state (`Score`, `ScoreState`), the zoom's steps, `ColumnLayout` (where the pages stand) |
| `notation/widgets.rs` | `PageColumn`, `PageWidget`, `SystemWidget` |

**One copy of the music.** The placed systems live only in the `PageView` of `orchestra-notation-layout`
(ADR-0056 EG9). The widgets share one `Rc<Score>` and keep only the index of the page or system
they show; they borrow the state when they measure, arrange or record. The interface has one
thread, so a `RefCell` is enough, and every borrow ends before the function that took it returns.

```rust
pub(super) struct Score {
    faces: Faces,                 // Bravura and the score's text face, for record_items
    state: RefCell<ScoreState>,   // engraver, words, page view, zoom, accessibility texts
}
```

**A system draws itself.** `SystemWidget::record` reads its system from the page view and hands
each bar's items, staff by staff, to `ui::record_items` in the `ink` colour, at the current number of
logical pixels per staff space. Its rectangle spans the whole page width (a brace or a bracket
stands left of the staves) and exactly the system's ink, so the staff's top line is found from the
ink's top:

```rust
let left = cx.rect.x0 + geometry.margins.left * state.pixels_per_mm();
let line = cx.rect.y0 - system.ink.0 * space;
let Some(row) = system.row.as_ref() else { return }; // waiting (F2.21b): nothing to draw
for bar in row {
    for (items, staff_top) in bar.staves.iter().zip(&row.staff_tops) {
        let origin = Point::new(left + bar.x * space, line + staff_top * space);
        record_items(recorder, self.score.faces(), items, origin, space, ColorToken::Ink);
    }
}
```

A page is a `paper` rectangle with a one-pixel `border` outline; it places its systems at the top
margin plus `Page::tops` (NV2). An empty score (a new project has no instrument) shows one blank
page.

**Zoom (NV3, NV4).** At 100 % one millimetre is `96 / 25.4` logical pixels: the CSS convention for
"actual size", with the system's scale factor on top as for the whole interface. The zoom takes
fixed steps from 25 to 400 % (`ZOOM_STEPS`) and never engraves again: only the pixels per staff
space change. Three new actions in the View menu: *Zoom in* (Primary+= and Primary++, repeatable),
*Zoom out* (Primary+-, repeatable) and *Actual size* (Primary+0); Primary+wheel over the score zooms
one step per notch (a touchpad's pixels gather into notches of 50 pixels).

**The anchor.** A zoom must keep the paper under the pointer (or under the viewport's centre, for
the menu) where it is. `NotationView::zoom_to` turns the point into a page and a point of its paper
in millimetres with the layout of the old zoom, then back into the column's coordinates with the
layout of the new one, and sets the scroll offset so it lands under the anchor again. Both
directions use the same `ColumnLayout`, the one the column lays itself out with, so the anchor
holds to the pixel; near an edge the scroll area clamps the offset and the point may move.

```rust
let (page, paper) = before.paper_of(Point::new(offset.x + local.x, offset.y + local.y),
                                    width_before, old_scale);
let target = after.point_of(page, paper, width_after, new_scale);
area.set_offset(Point::new((target.x - local.x).max(0.0), (target.y - local.y).max(0.0)));
```

**Following the document.** The project flow gained a one-shot signal, `ProjectFlow::take_replaced`:
after *New*, an opening or a recovery the window calls `NotationView::replace`, which builds the
state again at 100 % and at the top (NV7) and makes the page widgets again. An edit goes through
`MainWindow::execute` (the path F2.22's input will take): the editor runs the command, the view
follows it with `NotationView::apply`. To know which widgets to record again, `PageUpdate` of
`orchestra-notation-layout` now lists the systems it placed again (`placed_systems`); when every
page still holds the same systems the widgets stay and only those are recorded again (EG7),
otherwise the page widgets are made again.

**Accessibility (NV6).** `orchestra-ui` gains the role `AccessRole::Document` (AccessKit's
`Document`). The column is that node, named *Score* (`score-view`) with the number of pages as its
description (`score-view-pages`, a Fluent plural), formatted again when the language changes. New texts
only ask for the column to be recorded again (`request_record`), which sends its node again: they
change no size, and a layout request would lay out every ancestor, the whole window.

**Tests and measures.** `tests/notation.rs`: a new project's single blank page at 100 % and centred;
one widget per page and per system, in order, the systems inside their page; the zoom's steps and
limits through the actions; Primary+wheel keeps the paper under the pointer within a pixel and the
plain wheel scrolls; the Document node in English and in Italian; *New* brings back 100 % and the
top; an edit that keeps the pages keeps the widgets and places one or two systems again; an edit
that adds pages makes their widgets again. Unit tests in `score.rs` check the steps' limits and that
a paper point goes back where it was. The benchmark `crates/app/benches/notation_view.rs` (Gungraun)
measures opening a score, one scroll step and one zoom step, on the normal and heavy plain scores
in a 1280 × 800 window:

| Case | Normal (100 bars × 10 staves) | Heavy |
|---|---|---|
| `open` | 63.9 M instructions | 1,946 M |
| `scroll_step` | 0.68 M | 1.82 M |
| `zoom_step` | 0.75 M | 2.70 M |

Opening the heavy score engraves and places every one of its systems: F2.21b engraves only those in
view (EG6). The screenshot `score-window` (in both guides) shows the demonstration score of the
engraving scenes opened as the project, at 75 %.

#### Systems placed when they come into sight (`notation`, F2.21b)

Step F2.21b makes the notation view lazy (ADR-0056 R69, ADR-0061 NV10–NV12). `ScoreState` builds
`PageView::new_lazy`, so opening a score engraves every cell and column and breaks the lines, but
places no system; a waiting system's widget records nothing.

**What is in sight is placed before the frame (L3).** `NotationView::follow` finds the systems
whose ink meets the viewport widened by one viewport height above and below
(`MARGIN_VIEWPORTS`), adds one system on each side, places those that wait, and lays out and
records the interface at once. The main window calls it after every layout, input event,
assistive action, system-menu action, edit and wake-up (`MainWindow::follow_view`), so a frame
never shows a waiting system in sight. Finding the band is two binary searches over the systems,
which stand in order down the column; `ScoreState::system_span` gives a system's place with the
same arithmetic as the system widget's rectangle:

```rust
let paper = self.column(gap).page_rect(page, Rect::new(0.0, 0.0, 0.0, 0.0));
let line = paper.y0 + self.view.geometry().margins.top * mm + top * space;
Some((line + system.ink.0 * space, line + system.ink.1 * space))
```

**What the user looks at stays still (L2).** A placed system's real height replaces its estimate,
and what is below it moves, possibly to another page. Before placing, the view notes the first
system in sight and where its ink starts in the column; after, it scrolls by as much as that system
moved:

```rust
let moved = after - before;
if moved != 0.0
    && let Some(area) = ui.widget_mut::<ScrollArea>(self.scroll)
{
    let offset = area.offset();
    area.set_offset(Point::new(offset.x, (offset.y + moved).max(0.0)));
    ui.request_layout(self.scroll);
}
```

**The idle work (L4).** While systems wait, `MainWindow::next_wakeup` asks to be woken at once and
each `advance` calls `NotationView::work`: up to `IDLE_BUDGET` cells (300, about 6 million
instructions, about 4 ms on the reference laptop) placed, the nearest to the first system in sight
first. The input events of a batch come after it, so the user never waits for more than one call;
once nothing waits the window stops waking itself. `MainWindow::finish_view` places everything at
once, for the `score-window` screenshot (its picture never depends on how far the idle work had
gone) and the tests. An edit answers how many systems it placed **in sight**: the touched systems
out of sight wait, with the height they had.

**Tests and measures.** `tests/notation.rs` gains: opening places only the systems in sight and a
few around them; an edit in sight is placed at once, one out of sight waits and keeps the widgets;
the window wakes itself up until every system is placed, then stops; placing the waiting systems
above the sight keeps the first system in sight within a pixel of where it was while the column
moves under it. The benchmark `notation_view` (1280 × 800 window) now reads:

| Case | Normal (100 bars × 10 staves) | Heavy |
|---|---|---|
| `open` | 54.3 M instructions (was 63.9 M) | 1,603 M (was 1,946 M) |
| `idle_work` | 5.3 M | 6.5 M |
| `scroll_step` | 0.68 M | 1.83 M |
| `zoom_step` | 0.75 M | 2.71 M |

`scroll_step` and `zoom_step` now start from a view with every system placed; they grew by
0.3–0.6 % (the search for the systems in sight). Opening the heavy score still costs about 1.07 s on
the reference laptop: what remains is the engraving of every cell and column (S1, S2), which EG6
keeps at once; making it lazy too would be a decision of its own (noted for F2.23).

#### The score's paper (`orchestra-ui` `theme`, `preferences`, F2.21c1)

**What it is** (ADR-0062). The page the score is engraved on has two colours of the theme, `paper`
and `ink` (F2.21a1). Until this step they came from the half the interface showed, so the dark
mode drew a dark page. Now the paper is a choice of its own, **Score paper** in the Preferences'
Appearance section, with three values: *Light* (the default), *Dark* and *Follow theme*. With
*Light* the music sits on a light page even in the dark window; with *Dark* it sits on a dark page
even in the light window; *Follow theme* is the old behaviour.

**One half gives both colours.** `ScorePaper` (`crates/ui/src/theme/mode.rs`) says which half of
the pair gives the page, given the half the interface shows:

```rust
pub const fn resolve(self, shown: Appearance) -> Appearance {
    match self {
        Self::Light => Appearance::Light,
        Self::Dark => Appearance::Dark,
        Self::FollowTheme => shown,
    }
}
```

`ThemePair::drawn` (`pair.rs`) builds the instance a window draws with: the shown half, a copy,
with only `paper` and `ink` replaced by those of the paper's half. Paper and ink always travel
together from the **same** half, so the check of F2.21a1 (ink on paper at 7:1 in every built-in
half) covers every combination with no new test of contrast, and a pair keeps its own paper
(Parchment's warm white, a custom theme's colours) instead of a fixed white.

**Computed when the choice changes, not per frame.** The window's `ThemeState`
(`crates/ui/src/window/appearance.rs`) now keeps the paper and the drawn instance (about 112
bytes). `set_choice(pair, mode, paper)` computes it again and answers `true` only when it differs
from the one kept, so choosing a paper equal to what is already drawn redraws nothing;
`set_system` recomputes it when the shown half changes. `theme()` lends the kept instance to the
renderer as it lent the pair's half before, so a frame costs exactly what it cost.

**The path of a choice.** `PreferencesMessage::Paper(index)` (an index in `PAPERS`) writes
`theme.paper` into the settings and answers `Effect::Theme(pair, mode, paper)`; the main window
sends `WindowRequest::SetTheme { pair, mode, paper }` (`window/prefs.rs`), and at start-up
`main.rs` puts the saved paper in `WindowOptions::paper`. `theme_from_settings` now returns the
triple, and `paper_to_settings` is its inverse for the paper.

**The settings file, version 3.** `orchestra-io` gains `Paper` (`"light"`, `"dark"`, `"theme"`) in
`ThemeSettings`, read leniently (an unknown word: the default and a warning) and written after
`mode`. The migration `v2 → v3` writes `"light"`, the owner's default, rather than `"theme"`, the
old behaviour: no release ever had that behaviour, so nobody loses a habit (ADR-0062 SP3).

**Screenshots.** `screenshots::theme()` is Studio's dark half with the default paper, so
`score-window` and the engraving scenes show a light page in the dark window; the new
`score-window-dark-paper` (a `Themed` scene) shows the same window on the dark paper. The other
scenes draw neither paper nor ink and did not change.

**Texts.** `prefs-paper` (*Score paper*, the glossary's `score_paper_ink`) and its three values
`prefs-paper-light`, `-dark`, `-theme` in the six languages; the new glossary entry
`score_paper_choice` explains the agreement with the paper's gender (it *Chiara*, *Scura*; fr
*Clair*, *Sombre*; es *Claro*, *Oscuro*) and why the third value names the theme instead of saying
"Automatic", as Firefox's similar choice does.

**Tests.** `ScorePaper::resolve` and `ThemePair::drawn` in every built-in pair and every
combination (`orchestra-ui`); `ThemeState` with the paper (`the_paper_changes_only_the_page`: only
the page changes, a redraw only when something visible changes, the paper stays while the system
turns the interface); the migration's four cases; the golden files of version 3 read and written
back byte for byte, those of version 2 read through the migration with the light paper; the
property test of the round trip with the paper; in the app, the Preferences' unit test (each value
written and applied, an index outside the group ignored) and the keyboard round of
`tests/actions.rs` (Tab to the group, End chooses *Follow theme*, a `SetTheme` request with that
paper).

#### The selection in the notation view (`notation`, `orchestra-ui`, F2.21c2a)

**What the user sees** (ADR-0063 SL2). A click on a notehead selects that note, a click on a stem,
a rest or an articulation selects the chord or the rest, a click on a slur, a dynamic, a hairpin
or a clef change selects that object; Ctrl (⌘ on macOS) adds or removes an object; a click on the
empty part of a bar selects that bar on that staff, and Shift+click extends it into a rectangle of
bars across staves; a click on the paper away from the music, or Escape, clears. What is selected
is drawn in blue; a range is a pale blue tint under the music.

**From the press to the selection.** The widgets have no document, so they only say what was hit.
`SystemWidget::event` turns a press of the primary button into a point of its row, with the same
arithmetic `record` uses to place the row (the left margin, the first staff's top line), and asks
the shared state:

```rust
let at = Point::new((position.x - left) / space, (position.y - line) / space);
state.click(self.index, at, CLICK_TOLERANCE / space)
```

`ScoreState::click` calls `hit::hit` and names what it found: the bar on the staff as a `BarCell`
(the engraver's staves give the `StaffId`), and the object, unless its ID is one of the system's
bars (a barline stands for its bar). The widget sends `WindowMessage::ScoreClick` with that
`ScoreHit` and the modifiers held (`toggle` for Primary, `extend` for Shift). A press that no system
took reaches `PageColumn`, which sends a click on nothing; Escape, which bubbles from the focused
scroll area, reaches `ScoreArea`, which sends one too. `MainWindow::score_click` applies the table
of SL2 with the document in hand (`Document::selectable` tells a note from an event from anything
else) and shows the result. Since F2.21c2b1 it no longer moves the focus itself: the press that
made the click already gave it to the column of pages, without a visible ring (see *The keyboard
in the score*).

**What is drawn as selected.** `NotationView::show_selection` asks the state to derive a
`Highlight` from the selection: the raw IDs to draw in `ink-selected` (the selected objects, plus
the notes of every selected chord, since its noteheads carry their notes' IDs), the range as staff
and bar indices, and the number of objects for the screen reader. Only when it changed are the
systems **in sight** recorded again, and the accessibility texts set again: a system out of sight
records an empty segment and is recorded again when it comes into sight, so it will show the
selection of that moment (ADR-0063 SL6, a simpler rule than the index of F2.20a4 the analysis had
proposed, and one that also covers clef and key changes).

**Recording a system.** A selected range first: one `selection-fill` rectangle per bar of the range
in the system, from a staff space above its first staff to one below its last. Then the items: with
no object selected, exactly as before; otherwise each list is recorded twice through the new
`ui::record_items_where`, the unselected items in `ink`, then the selected ones in `ink-selected`
on top:

```rust
let selected = |item: &orchestra_notation_layout::item::Item| {
    highlight.contains(item.target())
};
```

`record_items_where` is `record_items` with a filter asked at every pass over the list (lines,
beams, curves, turned glyphs, braces, the two glyph runs, the words); a slur is kept or dropped as a
whole through its ends' item. No list of selected items is ever built, so recording still
allocates nothing beyond the display list's arenas; `record_items` itself is the filter that keeps
everything.

The filter is a **generic** closure (`keep: &impl Fn(&Item) -> bool`), not a `&dyn Fn`: the first
version took a `&dyn Fn`, and the CI's benchmarks found `scroll_step` and `zoom_step` 6–12 % more
expensive even with nothing selected, an indirect call per item and pass. Generic, every caller
gets its own copy with the filter inlined, and `record_items`' `|_| true` disappears: the two
benchmarks came back to `main`'s counts (±0.1 %).

**Two page tokens** (`crates/ui/src/theme/token.rs`, ADR-0063 SL4). `ink-selected` and
`selection-fill` join `paper` and `ink` (28 colour tokens). Like them they come from the half the
score paper picks: `ThemePair::drawn` now copies the four `PAGE_TOKENS`, so the selection is always
checked against the paper it is drawn on. The contrast table gains two pairs (34): `ink-selected`
on `paper` at 4.5:1, `ink` on `selection-fill` at 7:1; a test of `tests/theme.rs` also wants a
colour difference ΔE\*ab of at least 40 between `ink-selected` and `ink` in every built-in
instance, so a selected note never passes for an unselected one where both are dark. Every pair
uses the same blue: `#1a5fd0` on a tint `#dce8fc` in the light halves, `#6fa6ff` on `#1f3554` in
the dark ones. The theme editor names them *Score selection* and *Score selection background*. A
`ThemePair` is now 258 bytes, past clippy's limit for passing by value, so `ThemeState::new`,
`ThemeState::set_choice`, the shell's `set_theme` and the window's `apply_theme` take it by
reference.

**What a screen reader hears** (SL5). The description of the view's node adds the selection after
the pages, with one message per kind so every language builds its own sentence:
`score-view-pages-objects` (*3 pages, 2 items selected*) and `score-view-pages-range` (*3 pages, 4
measures selected on 2 staves*; it *3 pagine, 4 battute selezionate su 2 righi*). New glossary
entries: `score_selection_colors` and `selected_items`.

**After an edit and a new document.** `MainWindow::execute` prunes the selection with the change
set and shows it again even when nothing was pruned (an edited chord may have other notes). A
replaced document (new, opened, recovered) clears it.

**Screenshots.** Two scenes go on from `score-window`: `score-window-selection` selects the chords
of the second bar's first voice (a click, then Primary+clicks) and `score-window-range` a range of
two bars on every staff (a click on a bar, then Shift on another).
Their clicks are `ScoreClick`s handed to the window, with no press, so nothing is focused and no
focus ring shows (the first version focused the scroll area, whose ring fell, on macOS, on the
corner pixel that `screenshots_use_studio_dark` checks: a failure found by the CI). The guides'
*Selecting* section shows them.

**Measures** (`benches/notation_view.rs`): `click_note` (a click on a notehead of the first system:
the hit test, the selection, the systems in sight recorded again, the layout) and `select_range`
(the two clicks of a range, then the layout), on the normal and heavy reference scores.

**Tests** (`tests/notation.rs`): a click on a notehead selects its note, draws it as selected,
focuses the view and changes the description; Escape clears; Primary adds and removes, a plain
click replaces, a click on the page's margin clears; a bar then Shift gives a range described in
English and in Italian; deleting a selected chord empties the selection; *New* clears it.

#### The keyboard in the score (`notation`, `orchestra-ui`, F2.21c2b1)

**What the user does** (ADR-0064). Tab reaches the score, and a ring inside the view says so. ← and
→ select the previous or next note or rest (with nothing selected, the first one in sight), Shift
with them adds to the selection, Shift+↑/↓ selects a range over the staves above or below,
Ctrl+←/→ (⌘ on macOS) goes by bars, Alt+↑/↓ goes through the notes of a chord and then to the
staves, Ctrl+Home/End to the first or last note. ↑, ↓, Page Up/Down, Home and End still scroll.
The view scrolls by itself to keep the selection in sight.

**Who takes the keys.** Keys go to the focused widget and bubble towards the root (ADR-0045 WB7);
only a key no widget took is looked up among the actions, in the contexts met on the way (ADR-0048
AM3–AM4). So the view's widgets changed places:

```text
ScoreArea      opens the shortcuts' context `notation`; takes Escape
└─ ScrollArea  not focusable any more; scrolls for ↑ ↓ Page Up/Down Home End;
   │           draws the column's ring when the focus came from the keyboard
   └─ PageColumn  focusable: takes ← →, Shift+← →, Shift+↑ ↓ (fixed keys)
```

The plain arrows and Shift+arrows are **fixed keys** (ADR-0048 AM8: never actions), so the column
handles them itself and sends `WindowMessage::ScoreMove(Move)`; `score_move` (in `widgets.rs`)
maps a key and its modifiers to a `Move`, and leaves Shift+↑/↓ to the scroll area when nothing is
selected. The combinations with Primary or Alt are **actions** of the new `notation` context, eight
of them in `crate::actions` (`previous_bar`, `next_bar`, `extend_previous_bar`, `extend_next_bar`,
`note_up`, `note_down`, `first_event`, `last_event`), repeatable, in no menu, so the user can change
them in the Preferences' shortcut editor. The registry makes the context before the actions
(`Registry::add_context`), and `action_table!` now takes it as a parameter of `specs`, since a
`Context` cannot be written as a constant. The score area answers it from `Widget::context`.

For the actions to reach the registry, the scroll area had to stop eating them: it now ignores a
key held with Primary, Secondary or Alt (a shortcut, not a scroll).

**From the key to the view.** `MainWindow::score_move` gives `navigate` the first bar in sight
(`NotationView::first_bar_in_sight`), shows the new selection (`show_selection`, as a click does),
then calls `NotationView::reveal_bar` with the bar of the selection's moved end. That method builds
the rectangle of the bar in its system (the whole system while it waits to be placed) and asks the
scroll area to bring it into view (`scroll_into_view`), the smallest scroll that shows it; the
layout that follows arranges and records what came into sight, and `follow` places what was
waiting.

**The ring, only from the keyboard.** `orchestra-ui` now remembers how the focus came (KS6):
`Ui::focus_visible` is `false` after a press of the pointer and `true` after Tab, an assistive
technology or the application. `RecordCx` gains `focus_visible` and `holds_focus` (the widget or a
widget inside it has the focus). The column of pages is many screens high and cannot draw its own
ring, so the scroll area, built with `ScrollArea::ring_for_content()`, draws it inside its viewport
when `holds_focus && focus_visible`. A scroll area now has one of three ways with the focus:

```rust
enum AreaFocus {
    Children, // never focused; what is inside draws its own rings (the default)
    Itself,   // focusable(): takes the focus, for content with nothing focusable
    Content,  // ring_for_content(): draws the ring of a focused content
}
```

When the focus moves or turns visible, the interface records again the widget and only those
ancestors that answer `Widget::rings_focus_within` (the first version marked every ancestor, and a
test of `orchestra-ui` caught their accessibility nodes being sent again for nothing).

**Only what reads the cue is recorded again.** The first version set the focus visible in
`set_focus_slot` and then hid it in `focus_on_press`: a right click on a text field that already
had a hidden focus flipped the cue twice and recorded the field twice, repainting it and sending its
accessibility node again, though nothing it draws had changed. The `context_menu_open` benchmarks
caught it (+6 % and +39 % in CI). Now the cue travels with the focus, as a named flag, and is set
once:

```rust
enum FocusCue {
    Shown,  // Tab, an assistive technology, the application, a modal layer
    Hidden, // a press of the pointer
}

fn set_focus_slot(&mut self, target: Option<usize>, cue: FocusCue) {
    if target == self.focused {
        // The same widget: only the cue may change, and only the widgets that read it are
        // recorded again.
        self.set_focus_visible(cue == FocusCue::Shown);
        return;
    }
    // ...
}
```

When the cue changes on the same widget, `set_focus_visible` records the focused widget only if it
answers `Widget::reads_focus_visible` (no widget does yet; one drawing its own ring by the
browsers' rule must), plus the ancestors that answer `rings_focus_within`. The test
`a_click_records_again_only_the_widgets_that_read_the_seen_focus` counts the recordings of two
probes, one plain and one that reads the cue.

**Tab onto a very tall widget.** When the focus moves, the interface asks the scroll areas around
the widget to bring it into view; for a target longer than the viewport the area went to its start,
so Tab onto the column jumped to the first page. `reveal_shift` now leaves a target that already
covers the viewport where it is.

**Texts.** The actions' names in the six languages (`action-notation-…`), modelled on MuseScore
Studio's shipped catalogues (glossary `score_navigation_actions`, `review = true`). Their messages
have no `.mnemonic`: `action_texts` asks one only of the `menu-…` keys.

**Measures.** The benchmark `arrow_step` (`notation_view`): one press of → in the focused score on
the normal and heavy scores.

**Tests.** `orchestra-ui` (`tests/scrolling.rs`, three tests:
`keys_with_primary_or_alt_are_shortcuts_not_scrolls`,
`a_content_ring_shows_only_for_a_focus_from_the_keyboard`,
`a_target_that_already_covers_the_viewport_is_left_where_it_is`): keys with Primary or Alt do not
scroll, Shift does; the content's ring only after Tab, not after a click; a covering target stays. The app
(`tests/notation.rs`): Tab focuses the column with a visible focus, → walks the first staff, ←
comes back, ↓ still scrolls; a click shows no ring, Primary+End reaches the last bar and the view
follows, Primary+Home comes back to the top, Primary+→ goes to bar 2; Shift+→ and Shift+↓ extend
and the screen reader's description follows. `tests/actions.rs` and `tests/keyboard.rs` count the
26 actions.

#### What the screen reader hears (`notation`, `orchestra-ui`, F2.21c2b2a)

**What the user hears** (ADR-0065). Each time the selection changes, with the mouse or the
keyboard, the screen reader says what is now selected, in the interface's language, after what it
is saying: *F sharp 4, dotted eighth note, tied, voice 1, measure 1, beat 2, Piano, staff 1*. Tab
back into the score says the selection again. Before this step it heard only "1 item selected".

**A live node.** A screen reader reads a node's description when the focus arrives, not when it
changes, so the `Document` node of the column could not speak at each arrow. AccessKit's **live
regions** can: a node marked `Live::Polite` whose name changes is announced on the three platforms.
`orchestra-ui` gains the role `AccessRole::Status` (AccessKit's `Status`), always polite, and the
view a new child, the **reader**:

```text
ScoreArea          context `notation`; Escape
├─ ScrollArea      scrolls; draws the column's ring from the keyboard
│  └─ PageColumn   focusable: the score's fixed keys; FocusGained → ScoreFocused
└─ ScoreReader     zero size, draws nothing; role Status; name = the sentence
```

The reader keeps nothing: its name comes from the view's `Score`, which holds the sentence sent
(`now`) and one waiting (`next`). It is derived from the selection, like the highlight, never
stored in the document.

**The same sentence twice.** A live node is announced when its text *changes*: Tab back onto the
same note would say nothing. So `NotationView::announce` empties the node for one update and keeps
the sentence waiting; the window asks to be woken up at once (`reading_waiting` in `view_waiting`,
as for the lazy systems) and `say_waiting` sends it in the next frame:

```rust
pub fn announce(&mut self, ui: &mut Ui<WindowMessage>, text: Option<String>) {
    let Some(mut reading) = self.score.reading() else {
        return;
    };
    if text.is_some() && text == reading.now {
        reading.now = None;
        reading.next = text;
    } else {
        reading.now = text;
        reading.next = None;
    }
    drop(reading);
    ui.request_record(self.reader);
}
```

**When.** `show_selection` (called by a click, a key, an edit) announces the new sentence when the
highlight changed. The column emits `WindowMessage::ScoreFocused` when it gains the focus; the
window's `select_and_say` then calls `announce_again`, but only if the focus is seen (Tab, not a
click) and no click or move came in the same batch: those have just said their own sentence, and
saying it "again" on top would send it through the empty update for nothing. A test found that
case: a focus set by the program, then an arrow, both drained together.

**The sentence** (`notation/reading.rs`, new). `describe(doc, selection, concert_pitch, localizer)`
builds a list of **segments**, each a whole Fluent message, joined by `score-reading-separator`:
what it is and its value first, the facts that hold next (tie, grace, voice when the staff has
several, tuplet), where it is last (bar, beat, staff). A chord says *chord of 3 notes* and its
pitches lowest first; a notehead of a chord adds *note 2 of 3*; several objects say how many, then
the last one picked (the cursor of ADR-0064); a range says its bars and its staves. Each language
writes whole segments, because their words agree with each other: a French quarter rest is a
*soupir* and takes *pointé*, a half rest is a *demi-pause* and takes *pointée*; German says
*punktierte Achtelnote* and names a pitch in one word (*Fis*, *Es*, *B*, *H*).

**Pitch and beat.** The pitch read is the **written** one, what the page shows. The engraver's
transposition moved to `core-model` as `Instrument::written_pitch`, so the drawing and the reading
share it; at concert pitch no transposition is applied. The beat is the meter's, from 1; when the
event does not start on a beat, the fraction of the beat follows (*beat 2 and 3/4*), computed with
`MeterMap::beat_length` (new in `core-time`: the length of one beat of a bar, `None` in a free
bar). The bar is the number printed above it, *8a* in a lettered volta.

**Texts.** About 20 messages (`score-reading-…`, `score-pitch`, `score-pitch-microtonal`,
`score-duration`, `score-rest`, `score-rest-whole-bar`) in the six languages, with new glossary
entries (`pitch_names`, `note_value_names`, `dotted_note`, `rest_names`, `whole_bar_rest`, `beat`,
`chord`, `triplet`, `score_reading`) researched in MuseScore Studio's shipped catalogues and
Wikipedia; several are marked for review by a native musician (Italian *movimento* for the beat,
the names of the shortest values).

**Tests.** `reading.rs` has five unit tests on a small document of known content (a chord, a
dotted F♯ tied to a sixteenth, a quarter rest, a triplet, a whole-bar rest, a second voice, a
clarinet in B♭): the sentences in en-US, en-GB, it, fr, de, es, several objects, a range.
`tests/notation.rs` checks the live node's name after each →, and Tab back into the score: first
no name, then the sentence after the wake-up. `orchestra-ui`'s `tests/controls.rs` checks the
role and that a changed text is sent again. `core-time` tests `beat_length` (uniform, additive and
free bars), `core-model` the clarinet's written C4.

#### The other objects, read aloud (`notation`, `core-model`, F2.21c2b2b)

**What the user hears** (ADR-0065 RD9). A click on a clef change, a key change, a dynamic, a
hairpin, a slur, an ottava line, a group's bracket or a barline now says what it is, where it is
and whose it is: *alto clef, measure 2, beat 3, Piano, staff 2*; *crescendo hairpin dal niente,
measure 1, from beat 1, to beat 4, Piano*; *double barline, end of measure 2*. Before this step
the screen reader said only "1 item selected". Objects the engraver does not draw as targets yet
(tempo marks, voltas, repeat signs, jumps) still say that.

**From a raw ID to an object.** A click keeps only the raw ID of the item it hit
(`Selected::Object(NonZeroU64)`): the view does not know the kind. `core-model` gains
`Document::object`, which asks each kind in turn. Every ID comes from the document's one counter,
so at most one kind can hold a value:

```rust
pub fn object(&self, raw: NonZeroU64) -> Option<ObjectRef> {
    let candidates = [
        ObjectRef::Bar(BarId::from_counter(raw)),
        ObjectRef::Event(EventId::from_counter(raw)),
        ObjectRef::ClefChange(ClefId::from_counter(raw)),
        // ... one per kind
    ];
    if let Some(found) = candidates.into_iter().find(|name| self.contains(*name)) {
        return Some(found);
    }
    // ...
}
```

It reuses `contains`, the check the commands already make. The lists of dynamics, hairpins and
clef changes are sorted by their place in the score, not by ID, so each check is a scan:
O(objects of the document), about 15 600 instructions per click on a score with 4 000 dynamics
and hairpins (benchmark `object_lookup` in `benches/dynamic.rs`). Key changes and an instrument's
own keys share their kind of ID, so they are told apart by asking their lists directly.

**The sentences** (`notation/reading/objects.rs`, new). `Reader::other` matches the kind and calls
one method per kind (`clef_change`, `key_change`, `key_override`, `dynamic_object`, `hairpin`,
`slur`, `ottava`, `group`, `barline`). `place` (bar and beat, split out of `position`) says where
a point is; `span` says from where to where, and says the bar once when both ends are in it. A
barline's kind comes from the engraver's own `line::barline_after`, now public, so the drawing
and the reading cannot disagree. Dynamics are spoken as words (*mezzo forte*, *sforzando*): the
letters would be spelled.

**Agreement.** Italian, French and Spanish choose the preposition's article by the word that
follows (*dalla battuta*, *dal movimento*; *de la mesure*, *du temps*), so `score-reading-from`
and `score-reading-to` receive `$what` (`bar` or `beat`) besides the place. German keys write a
minor tonic in lower case (*h-Moll*), so `score-key` lists the German names twice.

**Texts.** 17 messages in six languages (`score-reading-barline`, `-clef`, `-key-…`,
`score-key`, `-dynamic`, `-hairpin`, `-slur`, `-ottava`, `-group`, `-from`, `-to`…), with glossary
entries `clef_names`, `key_names`, `barline_kinds`, `dynamic_words`, `ottava_lines`,
`group_brackets`, researched in MuseScore Studio's catalogues, all marked for review.

**Tests.** `objects.rs` has four tests on a document with one object of each kind: every sentence
in en-US and Italian, the other languages' names, German minor keys, and a tempo mark still read
as "1 item selected". `core-model`'s `a_raw_id_names_its_object` checks each kind, a notehead and
an unknown ID.

#### Note input in the window (`notation`, `window`, F2.22a2a)

**What the user sees** (ADR-0066 SI4, precisions J1–J12). With the focus in the score, **N**
switches note input on. A blue line appears across the staff, just before the event the next
note will replace, with the current duration drawn small above it (a quarter note to begin
with). **1–9** choose the duration (1 = sixty-fourth … 5 = quarter … 9 = longa), the **full stop**
adds or removes a dot, **A–G** write that note and **0** writes a rest. Each entry replaces what
stood there, fills the rest of the bar with properly grouped rests, moves the line on and selects
the new note, so the screen reader reads it. **←/→** walk the line from stop to stop. **Escape**
leaves note input and keeps the selection; a second Escape clears it. **Ctrl+Z** and
**Ctrl+Shift+Z** (⌘ on macOS) now undo and redo, one entry at a time.

**Where the state lives** (`window/note_input.rs`, new). The window keeps two fields beside the
selection: `caret: Option<Caret>` (`Some` while note input is on) and `input_value`, the duration
of the next entry. Both are view state: never in the document, never in the history, never saved.

```rust
pub(super) struct InputValue {
    base: BaseValue,
    dotted: bool,
}
```

A digit sets `base` and drops the dot, as MuseScore does; the full stop flips `dotted`.

**From a key to an entry.** The nineteen actions live in the notation view's context
(`actions.rs`: `note_input`, `duration_64th` … `duration_longa`, `dot`, `enter_a` … `enter_g`,
`enter_rest`). The toggles and the durations are built with `in_score_once`, so holding the key
does not repeat them; the letters repeat, as typing does. `input_step` maps an action to an
`InputStep`; the window queues it with the clicks, the moves and Escape in **one** list,
`ScoreInput`, so a fast "C, →, D" runs in the order it was typed. A letter then does:

```rust
let pitch = caret.letter(document, letter).ok()?;      // SI5: octave and key
let command = Command::Overwrite(NewEvent { at: caret.placement(), body });
self.run_edit(&command, list)?;                         // one transaction, one undo step
self.selection.select_only(Selected::Event(caret.event(document)?));
self.caret = Some(caret.after(document, value)?);       // SI1: after the entry
```

`Caret::event` (new in `core-model`) names the event that starts at a caret; called with the
caret the entry started from, on the document after it, it finds the entered event even when the
entry added bars at the end of the score.

**One path for every change.** `run_edit` and `undo_or_redo` both end in `follow_edit`: the
selection pruned, the view's incremental re-layout, the selection shown again, the title, and
`sync_edit_actions`, which enables the durations, the dot, the letters and the rest only while
note input is on (J2), checks N, and enables Undo and Redo only when the editor has a step
(`undo_steps`, `redo_steps`). `MainWindow::execute`, used by the tests and the screenshots,
now runs `run_edit` too.

**Escape.** The score area used to send a click on nothing; it now sends `ScoreEscape`, and the
window decides: out of note input, or the selection cleared.

**Drawing the caret** (`notation/caret.rs`, new). The window hands the view the caret and the
duration (`NotationView::show_caret`); `ScoreState::set_caret` turns them into a `CaretMark`: the
bar, the staff, the IDs of the event under the caret and of its notes, and the caret's fraction of
the bar. The x is not stored: `SystemWidget::record` finds it among the items of that bar and
staff, before the leftmost glyph carrying one of those IDs, so the line follows every re-layout
and zoom. Without an event (an empty bar, the end of the score) it stands at the caret's fraction
of the bar's free width. The duration is composed of Bravura's glyphs at the small size (a
notehead, a stem, a flag, the dots), all in `ink-selected` (J7: checked for contrast on both
papers, unlike the interface's accent). Only the systems of the bars the caret leaves and enters
are recorded again, and the view scrolls to keep the caret's bar in sight.

**Reading** (`notation/reading.rs`). `reading::note_input` says "Note input, quarter note",
"Note input off", or the duration alone when it changes, with the words of `score-duration`.

**Texts.** 21 messages in six languages: the actions' names (`action-notation-note-input`,
`-duration-…`, `-dot`, `-enter-…`) and `score-note-input-on`/`-off`, modelled on MuseScore
Studio's catalogues (glossary entries `note_input` and `note_input_actions`; German names the
B key's note H).

**The check by hand.** *New*, I to add a piano (F2.22e2; before it an example, now removed, wrote a
project with an empty piano), then N.

**Cost.** The benchmark `note_entry` (`benches/notation_view.rs`) measures one letter typed, from
the key to the recorded frame: about 3.2 million instructions on the normal score and 8.3 million
on the heavy one, about 2 and 5.5 ms on the reference laptop, within the 16 ms of a re-layout.

**Screenshot.** `score-window-note-input` goes on from `score-window`: a click on the second
bar's first chord, then N, 4, D, E, F typed into the focused score; the focus then goes again, so
no focus ring shows (the caret is the window's state and stays drawn). The guides' *Writing notes*
section shows it.

**Tests.** `tests/note_input.rs` drives the window with real key presses on the empty piano: N
and Escape with what the reader says, the entries with the rests they write, the durations and
the dot, the keys disabled out of the mode, the arrows' stops, Undo and Redo with their states,
and a new document ending note input. `caret.rs` tests the glyphs and the line's place;
`core-model` tests `Caret::event`.

#### Chords and pitch in the window (`notation`, `window`, F2.22a2b)

**What the user sees** (ADR-0066 SI4, precisions K1–K8). In note input, **Shift+A–G** add that
note above the chord just written (the nearest one above its highest note) and **Alt+2–9** add an
interval above its highest note, a second to a ninth, spelled by the key. The added note alone is
selected, so the next one goes above it, and the caret stays: the next letter starts a new chord.
**↑/↓** move the selected notes a semitone and **Primary+↑/↓** an octave, in and out of note
input, on a note, a chord or every note of a range of bars. Without notes selected ↑ and ↓ scroll,
as before. Each change is one undo step, and the screen reader reads the selection again.

**Seventeen actions** (`actions.rs`): `add_a` … `add_g` (Shift+letter), `interval_2` …
`interval_9` (Alt+digit: no menu uses Alt+digit, its mnemonics are Alt+letters) and `octave_up`,
`octave_down` (Primary+↑/↓). All repeat while the key is held (K6). The octaves are enabled from
the start, as the selection moves; the chord keys only in note input, as the letters (J2), by
`sync_edit_actions`. ↑ and ↓ alone are not actions: they are fixed keys (ADR-0048 AM8), taken by
the score's column only when the selection names notes. `ScoreState`'s highlight keeps a
`pitched` flag, computed with `Selection::has_notes` whenever the selection is shown, and the
column reads it:

```rust
if pitched && modifiers == Modifiers::default() {
    let shift = match *key {
        NamedKey::ArrowUp => Some(PitchShift::SemitoneUp),
        NamedKey::ArrowDown => Some(PitchShift::SemitoneDown),
        _ => None,
    };
    // … cx.emit(WindowMessage::ScorePitch(shift)) and the key is handled.
}
```

The window queues `ScorePitch` as `InputStep::Shift`, with the other inputs, in typing order.

**Adding to a chord** (`window/note_input.rs`, `add_to_chord`). The chord is the selection's
cursor: its last object, an event or a note of one (K3); a rest, nothing or another object leave
the key without effect. The pitch comes from the model's `note_above` or `interval_above`, then
one `Command::ChangeEvent` with `EventChange::AddNote` runs through `run_edit`; the note of that
pitch is then found in the chord and selected alone (K4).

**Moving the pitch** (`shift_pitch`). `Selection::notes` lists the notes, and one
`Command::ShiftPitch` moves them all (the model spells them by the key and keeps tie chains
whole). A pitch out of range is refused and nothing changes.

**Reading again** (K5). The selection is the same after ↑, so `show_selection` reports no
change and the reader used to stay silent. `follow_edit` now calls the new
`NotationView::read_selection` when nothing changed, so the new pitch is heard after every edit.

**Texts.** 17 names in six languages, modelled on MuseScore Studio's catalogues: "Add note A to
chord", "Enter interval: third above", "Move up an octave" (glossary entry
`chord_pitch_actions`; German names the B key's note H).

**Cost.** The benchmark `pitch_step` measures one ↑ on the selected first chord, from the key to
the recorded frame: about 2.1 million instructions on the normal score and 6.1 million on the
heavy one, about 1.4 and 4 ms on the reference laptop, within the 16 ms of a re-layout. The
other benchmarks did not move (under 0.4 %).

**Screenshot.** `score-window-chord`: N, 5, C, Shift+E, Alt+3 typed after a click, the C major
triad with its G selected. The scenes of note input now share `record_typed`, which presses a
list of characters with their modifiers. The guides' *Chords and pitch* section shows it.

**Tests.** `tests/note_input.rs` adds three: a chord built with Shift+letter and Alt+digit, the
added note selected and read, one undo step, nothing on a rest; ↑, ↓ and Primary+↑/↓ in and out
of note input with the reading and the key's spelling, and ↑ scrolling with nothing selected; ↑
on a range of bars moving every note in it. `navigate`'s tests cover `Selection::notes`.

#### Editing the selection in the window (`window`, `notation`, F2.22c1)

**What the user sees** (ADR-0066 precisions L1–L8). **Delete** (Backspace too on macOS), also in
*Edit → Delete*, turns the selected notes and chords into rests of their value; a note selected
alone in a chord leaves the chord. Out of note input, the **digits** and the **full stop** change
the selected events' duration and dot. **Toggle double duration dot** has no key at first. **`+`**
ties: in note input it writes the selected chord again at the caret, tied to it; outside, it ties
the selected notes to the same pitch after them, or unties them. After **Undo** or **Redo** what
the step touched is selected and read, and an undo in note input brings the caret back to where
the undone change began. The title's mark of unsaved changes goes away when the user undoes back
to the saved point. A refused edit is said by the screen reader.

**Three actions** (`actions.rs`): `delete` (`edit.delete`, in the notation context so a text field
keeps its keys, and in the Edit menu after Paste), `double_dot` (no default key, as MuseScore
Studio 4), `tie` (`+`, matched by the character). Their states follow the selection:
`sync_edit_actions` enables Delete when the selection names events, the durations and dots in note
input **or** with events selected (J2 narrowed by L2), `+` in note input or with notes selected;
`score_inputs` calls it after every batch, since a click or an arrow changes what is selected.

**One transaction for several commands.** `run_transaction` runs a closure through
`Editor::transact`: one undo step, the window following it as after `run_edit`, a refusal said.
Delete uses it for its `DeleteEvent` + `EnterEvent` pairs (a rest of the chord's value in its
place, in its tuplet if any) and its `RemoveNote`s; the durations for one `ChangeDuration` per
selected event, skipping those a longer one already overwrote; `+` in note input for `Overwrite`
then `TieForward`.

```rust
let ran = self.run_transaction(list, |tx| {
    tx.execute(&entry)?; // the chord of the selected chord's pitches at the caret
    tx.execute(&tie)     // the selected chord tied to it
});
```

**The input value has dots.** `InputValue { base, dots }` replaces the boolean: the full stop
toggles one dot, the double dot two (`toggled`), a digit drops them.

**Undo and redo.** `undo_or_redo` collects the events the step inserted or replaced, sorts them by
bar and offset, and makes them the selection; in note input an undo puts the caret at the first of
them (`Caret::start` on that event alone). The project's modified mark now follows the editor's
history state (see *The open project*).

**Refusals** (`reading::refusal`): `score-refused-tuplet`, `score-refused-tie` or `score-refused`,
announced by `say_refusal` from `run_edit` and `run_transaction`.

**Texts.** `menu-edit-delete` with its mnemonic, `action-notation-double-dot`,
`action-notation-tie`, the three refusals, in six languages (glossary `editing_actions`).

**Cost.** Benchmarks `delete_step` and `duration_step` (`notation_view`), one key on the selected
first chord, key to recorded frame: Delete about 3.2 million instructions on the normal score and 8.3 million
on the heavy one, a digit 2.1 and 6.1 million (about 2 and 5.3 ms, 1.4 and 3.9 ms on the
reference laptop), within the 16 ms of a re-layout. The other benchmarks moved by less than
0.5 %.

**Screenshot.** `score-window-tie`: N, 5, G, `+` after a click, two Gs tied. The guides' *Editing
what you wrote* section shows it.

**Tests.** `tests/note_input.rs` adds four: Delete (a chord, a note of a chord, the rest read, the
undo selecting what came back), digits and dots out of note input with the double dot by its
action, `+` in and out of note input with the refusal read, and the modified mark after undo and
redo. The undo test now checks the caret's new place.

#### Voices in the window (`window`, `notation`, F2.22c2a)

**What the user sees** (ADR-0066 precisions M1–M7). In note input **Ctrl+Alt+1** to **Ctrl+Alt+4**
(⌘⌥ on macOS, MuseScore's keys) choose the voice written into, and the screen reader says "Voice
2". The caret keeps its place in the music. A voice the staff does not have yet is created by the
first note typed: rests fill the beats before it and the rest of the bar, the new voice's stems go
down. A small digit after the duration on the caret shows the voice when it is not the first.
**Delete** on a rest of voices 2–4 removes it and leaves a gap.

**Four actions** (`actions.rs`): `voice_1` … `voice_4` (`notation.voice-1` …), Primary+Alt and the
digit, in the notation context, enabled only in note input, not repeatable. The digit is matched by
its key of the digit row, so Alt Gr+2 (Windows reads Ctrl+Alt as the Alt Gr key), which types "²" on a German
keyboard, still chooses voice 2: the test `altgr_digits_still_choose_the_voice` presses exactly
that.

**A voice still to create** (`note_input.rs`). `PendingVoice { staff, rank }` is view state like
the caret. `choose_voice` moves the caret into a voice the staff has (`Caret::in_voice`), or keeps
it where it is and remembers the choice. Every entry, letters, rests and `+`, now runs as one
transaction through `entry_caret`, which creates the voice when one is pending and gives back the
caret in it:

```rust
let ran = self.run_transaction(list, |tx| {
    entered = entry_caret(tx, caret, pending)?;
    tx.execute(&Command::Overwrite(NewEvent {
        at: entered.placement(),
        body,
    }))
});
```

`after_entry` then selects the entered event and moves the caret after it, in the new voice. The
choice is dropped whenever the caret starts again (note input on, a click, an undo that removed
its voice, a new document).

**What is drawn and said.** `CaretMark` gains `voice`, the number drawn after the duration as a
Bravura tuplet digit when it is not 1. Without an event of its own voice at the caret (a voice
entered in the middle of a bar), the line now stands before the events of the staff's other voices
that start there (`staff_events_at`), instead of at a fraction of the bar. `reading::note_input`
takes the voice too: `InputNews::Voice` says "Voice 2", and entering note input in a voice other
than the first says "Note input, voice 2, quarter note".

**Delete** keeps a rest of voice 1, and of a tuplet, but removes one of voices 2–4
(`voice_rank` > 0) with a plain `DeleteEvent`.

**Texts.** `action-notation-voice-1` … `4`, `score-note-input-on-voice`, `score-note-input-voice`
in six languages (glossary `voice_actions`, after MuseScore's "Use voice 1").

**Cost.** Benchmark `voice_entry` (`notation_view`): the first letter typed in the first voice
the first staff does not have yet (voice 2 or 3 of the reference scores), key to recorded frame, the voice created in the same transaction: about 3.3 million instructions on the
normal score and 8.4 million on the heavy one (about 2.1 and 5.3 ms on the reference laptop), 2 %
more than a letter in an existing voice (`note_entry`), within the 16 ms of a re-layout. The other
benchmarks moved by less than 1 %.

**Screenshot.** `score-window-voices`: N, 6, Ctrl+Alt+2, B, G after a click (half notes under the first voice's
eighths: quarters near the clicked chord fell among them), a second voice with
its stems down and the small 2 on the caret. The guides' *Writing in several voices* section shows
it.

**Tests.** `tests/note_input.rs` adds three: choosing voice 2, its creation by the first letter
with one undo, back to voice 1 at the same place; Delete on a rest of voice 2; AltGr+2. The
keyboard tests count 69 actions. `caret.rs` checks the digit after the duration.

#### Stem directions in the window (`window`, `notation`, F2.22c2b)

Two actions of the Format menu (`actions.rs`; the Edit menu until F2.22d1): **X**, `notation.flip-stem` (*Flip direction*),
and `notation.auto-stem` (*Automatic stem direction*, no default key). Both are enabled only when
the selection has notes (`has_notes`: a rest has none), and both work in and out of note input,
where the selection is the chord just entered.

`note_input.rs` turns them into `InputStep::FlipStem` and `InputStep::AutoStem`.
`selected_chords` collects the chord of every selected note, once each (a range gives all its
chords). `flip_stems` asks the notation view `drawn_stems`, then splits the chords into those
drawn up (forced down) and those drawn down (forced up): at most two `SetStem` in one
`run_transaction`, so one undo step. `automatic_stems` is a single `SetStem` with `None`.

**What the screen reader hears.** After the edit the window says one short sentence,
`reading::stems(StemNews, …)`: "Stem up" / "Stems down" (plural by count), "Stems flipped" when
some went each way, "Automatic stems". It replaces the selection's reading, which would sound as
if nothing happened; the note's reading does not mention its stem (choice N5).

**Cost.** Benchmark `stem_flip` (`notation_view`): one X on the selected first chord, the drawn
direction asked (one cell computed again), the command, the cell re-engraved, the sentence, the
layout: about 2.2 M instructions on the normal reference score, 6.1 M on the heavy one (a frame's
budget is about 24 M). Test `x_flips_the_stems_and_the_automatic_direction_removes_the_choice`
(`tests/note_input.rs`): X in note input, X again, undo, a mixed selection, the automatic direction
from the menu, the actions disabled on a rest. Screenshot `score-window-stems`.

#### Tuplets in the window (`window`, `notation`, F2.22c2c2)

Eight actions (`actions.rs`), `notation.tuplet-2` … `notation.tuplet-9`, on **Primary+2…9**
(Ctrl, ⌘ on macOS), MuseScore's keys and ratios (2:3, 3:2, 4:3, 5:4, 6:4, 7:4, 8:6, 9:8,
`tuplet_normal`). Like the voices, the digit matches by its key of the digit row, so AZERTY works.
Not repeatable, no menu item until F2.22d2a (ADR-0066 P10): the shortcut editor lists them. Enabled in note input,
with events selected, or with a range.

`note_input.rs` turns them into `InputStep::Tuplet(n)`:

- **In note input** (`tuplet_at_caret`, P4): one `OverwriteTuplet` of the current duration at the
  caret, in one transaction with a voice still to create; then the tuplet's first rest is selected
  and the caret follows it, so the next letter writes the first note.
- **Out of note input** (`tuplets_on_selection`, P5, T1–T5): the selected chords and rests plus
  `Selection::range_events` for a range, sorted by position; one `OverwriteTuplet` with `keep` per
  event, all in one transaction. A refused command is atomic and skipped; an event an earlier
  tuplet overwrote is gone and skipped; only when nothing was made is the whole refused, with the
  first reason said. Afterwards the first tuplet's first member is selected and the duration of note
  input becomes its unit.

```rust
// One transaction: each target its own atomic command; the refused ones are skipped.
match tx.execute(&Command::OverwriteTuplet { at, tuplet, keep: Some(id) }) {
    Ok(()) => first = first.or(Some((id, unit))),
    Err(error) => refusal = refusal.or(Some(error)),
}
```

**Delete** (T6): a selected rest of a tuplet that `holds_only_rests` (asked before the edits)
sends `ClearTuplet` for its own tuplet, once; the first Delete turns chords into rests, the second
removes the tuplet. Afterwards the event now covering the place is selected and read.

**What the screen reader hears.** The new selection, which already says "triplet"; two new
refusals, `score-refused-tuplet-barline` ("A tuplet cannot cross the barline") and
`score-refused-tuplet-depth` ("Tuplets cannot be nested any deeper"); a whole-bar rest gets "Not
possible here". Names and refusals in six languages (glossary `tuplet_names`, from MuseScore's
catalogues; Italian *Ottina*, *Novina* and French *Nonolet* chosen by the owner).

**Cost.** Benchmarks (`notation_view`): `tuplet_step`, Primary+3 in note input, about 3.5 M
instructions on the normal score and 9.1 M on the heavy one; `clear_tuplet_step`, Delete on a
triplet of rests, about 3.4 M and 9.4 M (a frame's budget is about 24 M).

**Tests.** `tests/note_input.rs` adds five: a triplet at the caret filled by three letters and
undone, the barline refusal; a selected D kept as the first member, then the two Deletes; a range
(one tuplet made, the others skipped, one undo step); a whole-bar rest refused; AZERTY.
Screenshot `score-window-tuplet`.

#### Voices, empty bars and breaks in the window (`window`, `notation`, F2.22d1)

The window side of F2.22d1 (ADR-0066 U1–U10), in `note_input.rs`:

- **`move_to_voice`**: Primary+Alt+1–4 out of note input. One `MoveToVoice` per unit in one
  transaction; the refused ones stay. `select_moved` keeps the selection, replacing a chord that
  joined another one with that one.
- **`clear_range`**: Delete with a range selected sends `ClearBars`; the range stays selected.
- **`toggle_break`**: a system or a page break after the selection. If every place already has a break
  of that kind they are removed, otherwise they all get it:

```rust
let present = bars.iter().all(|&bar| {
    document.breaks().iter().any(|b| b.bar() == bar && b.kind() == kind)
});
let wanted = (!present).then_some(kind);
```

**Enter is a fixed key** (ADR-0048 AM8): the registry refuses it as a shortcut. So the column of
pages takes it, as it takes ↑ and ↓ (`notation/widgets.rs`), only with something selected, and sends
`WindowMessage::ScoreBreak`; a held key is swallowed, or it would add and remove the break over and
over. The action `notation.system-break` does the same from the menu, without a default key;
`notation.page-break` has Primary+Enter, which is an ordinary shortcut.

**The Format menu** (`actions::menu_bar`, U9) stands between View and Help with the two breaks and the
two stem actions, moved from Edit. Their identifiers did not change, so saved shortcuts stay valid.
81 actions in all.

**What the screen reader hears** (`reading.rs`): "Moved to voice 2", with "2 notes had no room" when
some stayed; "Another note is in the way in that voice"; "Measures cleared"; "System break added",
"Page break added", "Break removed". Nothing on the score shows a break yet (U10), so the sentence
matters. Six languages, glossary `menu_format`, `layout_breaks`, `clear_measures`.

**Cost.** Benchmarks (`notation_view`), instructions on the normal and on the heavy score:
`move_voice_step` 2.21 M / 6.60 M, `clear_range_step` 5.31 M / 7.68 M, `break_step` 3.69 M / 12.28 M (a frame's budget is about 24 M).
`move_voice_step` presses Primary+Alt+3, not 2: in the heavy score voice 2 is already taken at that
place, so the first version measured a refusal. Its setup now tries the move on a second window and
checks that an undo step was recorded.

**A quadratic cost found by `break_step`.** It first cost 83 M on the heavy score, over the budget:
85 % was `DisplayList::remove`. When the pages change, `NotationView::remove_pages` removes all the
widgets, and each removal moved every later segment down a place. `remove_pages` and
`Ui::remove_slot` now go from the last to the first, so there is almost nothing later to move; every
edit that changes the pages gains.

**Tests.** `tests/note_input.rs` adds five with real key presses: a note to voice 2 and back, notes
without room counted, a chord joining another, a range emptied, Enter and Primary+Enter. Screenshots
`score-window-moved` and `score-window-break`.

#### The Add menu, ottava lines and Delete on objects (`window`, `actions`, F2.22d2a)

The window side of F2.22d2a (ADR-0066 V1–V8).

**The Add menu** (`actions::menu_bar`, V1) stands between View and Format, with two submenus: *Tuplets*
(the eight actions of Primary+2…9, then *Turn into normal notes*) and *Ottava lines* (8va alta, 8va
bassa, 15ma alta, 15ma bassa). The submenus' names are the last two of `TITLES`, after the bar's six
titles. The five new actions have no default key; 86 actions in all. `action_texts` reads the
mnemonics of the tuplets too, now that they are menu items, and the test of the mnemonics checks the
submenus.

In `note_input.rs`:

- **`add_ottava`** plans the lines with the model's `ottava_spans` and `add_ottava_commands`, then runs
  them in one transaction: one undo step, and one overlap refuses all of them.
- **`plain_values`** sends one `PlainValues` per run; a refused run stays while the others change.
- **`delete`** also takes selected drawn objects (`delete_object`), before the notes, so that a slur
  is still there when its turn comes:

```rust
match document.object(raw) {
    Some(ObjectRef::Ottava(id)) => commands.extend(remove_ottava_commands(document, id)?),
    Some(name) if removable(name) => commands.push(Command::RemoveMark(name)),
    _ => {}
}
```

`removable` lists the kinds: ottava lines, slurs, dynamics, hairpins, clef and key changes, an
instrument's own keys. A barline or a bracket stays, and Delete is disabled on it.

**What the screen reader hears**: "Ottava line added", "Tuplet turned into normal notes", "Object
deleted"; the refusals "There is already an ottava line here" and "A tied note would reach outside
the ottava line". Six languages, glossary `menu_add`, `plain_values`, `ottava_actions`,
`objects_deleted`.

**Cost.** Benchmarks (`notation_view`), instructions on the normal and on the heavy score:
`ottava_step` 4.34 M and 15.67 M (a range of two bars on every staff), `plain_values_step` 2.45 M and
7.42 M; the closing of the menu is included.

**Tests.** `tests/note_input.rs` adds three, through the menu with real keys: a line added, refused a
second time and deleted; a triplet made and turned into normal notes; Delete on a slur, a dynamic, a
key and a clef change, not on a barline. On macOS, whose
menus are the system's, they run the item's action instead of its letters. `tests/window.rs` counts the six titles of the bar in our own
title bar. Screenshot `score-window-ottava`.

#### The key dialog and respelling (`key_dialog`, `window`, F2.22d2b)

The window side of F2.22d2b (ADR-0066 Q1–Q9).

**A question with controls.** The dialogs so far were either questions with buttons only, or the large
Preferences without *OK*. `Ui::open_form` (`ui/dialogs.rs`) opens a question with an empty column between
the texts and the buttons, for the application to fill; it shares all its code with `open_dialog`
(`open_question`). Enter in a control that does not use it presses *OK*, Escape cancels.

```rust
let (panel, content) = ui.open_form(spec, list)?;
let keys = ui.add(content, ListBox::new(names, row, message).details(accidentals), props)?;
ui.set_focus(Some(keys), list)?;
```

**`src/key_dialog.rs`.** `KeyDialog` holds the bar, the choice it opened on and the choice now. The mode is a
`RadioGroup`, the fifteen keys a `ListBox` with the number of accidentals as the detail of each row; the
names come from the same messages the screen reader uses for a key on the score (`key_name` and
`key_accidentals` in `reading.rs`, taken out of `objects.rs`). Changing the mode renames the rows and keeps
the chosen one. `answer` is `None` when the choice is the one it opened on, so *OK* pressed at once never
turns a Dorian key into a major one (Q3).

**In `note_input.rs`**, `open_key_dialog`, `key_message` and `respell`; `run_commands` runs a planned list in
one transaction, for the ottava lines too. The two actions, `notation.key-signature` in the Add menu and
`notation.respell` in the Edit menu, have no default key; 88 actions in all. `input_step` was split
(`single_step`).

**What the screen reader hears**: "key signature, D major, 2 sharps" after *OK*; "3 notes respelled", or "The
notes are already spelled by the key signature", and then no undo step. Six languages, glossary `respell`,
`key_dialog`.

**Cost.** Benchmarks (`notation_view`), instructions on the normal and on the heavy score: `key_step`
57.12 M and 1737 M (the key of a whole score: every bar is engraved again), `respell_step` 2.83 M and
17.09 M. The first grows with the score, about 58,000 instructions per bar and staff: the reference score
(100 bars × 10 staves) stays within the 50 ms budget, about 75 M; the heavy one (1,000 bars × 30 staves,
thirty times the cells) takes about a second. The profile shows no waste, only engraving; doing it in the
background, or only for the systems in sight, would be a design decision still to be taken.

**Tests.** `tests/note_input.rs` adds two: the dialog with real keys (*OK* at once, Escape, a key added,
renamed to minor, taken away, the initial key), the respelling and its two sentences; `tests/dialogs.rs` of
`ui` adds one for the form. Screenshot `key-dialog`.

#### Repeat previous measure, drawn and read (`cell`, `engraver`, `window`, F2.22d3)

**Drawing.** A cell without events asks whether it is under a one-bar sign; the usual cell pays nothing.

```rust
if events.is_empty() && under_one_bar_repeat(doc, staff, bar) {
    engrave_bar_repeat(&mut cell);
}
```

The sign (`repeat1Bar` of Bravura) is centred in its bar as a whole-bar rest is. Its item has no target, so
a click finds the bar on its staff, which is how a sign is selected. The two- and four-bar signs came with
F2.22g (below).

**Updating.** A run that only grows or shrinks changes no events, so the changed cells do not tell which
bars gained or lost a sign. The `Engraver` keeps where every run was (`repeat_index`) and engraves again its
bars before and after. Editing the repeated bar engraves that bar alone: the signs look the same.

**In the window**, `repeat_bars` (`note_input.rs`) runs one `RepeatBars` per run of selected bars in one
transaction, then selects the bars that got a sign, since the notes selected before are gone. The action is
`notation.repeat-bar`, in the Add menu, without a default key; 89 actions in all.

**What the screen reader hears**: on a sign, "measure repeat, repeats measure 1, measure 2, Piano"; after
several, "3 measure repeats added"; after Delete, "2 measure repeats removed"; and a sentence for each
refusal. Six languages, glossary `bar_repeat`.

**Cost.** Benchmark `repeat_bar_step` (`notation_view`): 7.88 M instructions on the normal score and 82.60 M on
the heavy one.

**Tests.** The engraving oracle puts and empties signs at random and compares the updated page with a fresh
one; `tests/note_input.rs` adds one with real keys. Screenshot `score-window-repeat`.

#### Two- and four-bar signs, drawn and read (`repeat_sign`, `breaking`, `window`, F2.22g)

**Drawing.** These signs stand on the middle barline of their bars, between two cells. A cell therefore draws
nothing and only says which bar of which sign it is; the row, which knows where the barlines are, draws the
sign and its number (`repeat_sign::draw_row`).

```rust
pub struct RepeatPart {
    pub span: BarRepeatSpan, // two or four bars
    pub part: u8,            // the bar's place in the sign, from 0
}
```

Where a clef, a key or a meter changes at that barline, the sign stands left of it. If a break of a file cuts
the sign, it is drawn whole before the end of the first system. Two glyphs of Bravura more: `repeat2Bars` and
`repeat4Bars`.

**One system.** In `breaking.rs`, `held` lists the bars that must stay with the one before them, and a system
that ends there costs `SPLIT_COST` (5 000) more: less than a bar wider than the line, so a narrow page still
has its breaks. When a sign comes or goes, `follow_held` compares the old and new lists, and only the bars
that differ move the breaks.

**In the window**, the submenu *Add → Measure repeats* holds the three commands: `notation.repeat-bar`,
`notation.repeat-two-bars` and `notation.repeat-four-bars`, without default keys; 109 actions in all.
`InputStep::RepeatBars` carries the span. The refusals say how many bars the sign takes, that another sign is
in the way, or that a break cannot stand inside a sign.

**What the screen reader hears**: "two-measure repeat, repeats measures 1 and 2, measures 3 and 4, Piano"
(`score-reading-bars` for the pairs and the fours). Six languages, glossary `bar_repeat`.

**Cost.** Benchmark `repeat_two_bars_step` (`notation_view`): 7.68 M instructions on the normal score and 98.33 M on
the heavy one.

**Tests.** The engraving oracle puts signs of the three kinds; `tests/systems.rs` (+4) checks the place of the
sign, that no system cuts it, that the breaks after an edit are those of a fresh breaking, and a file with a
break inside; the optimality test counts the new cost; `tests/note_input.rs` (+1) uses real keys. Screenshot
`score-window-repeat-two`.

#### Bars put in and deleted from the window (`bars_dialog`, `window`, F2.22b1)

Four actions, all in the score's context: `notation.insert-bar` (Insert), `notation.insert-bars`
(Primary+Insert), `notation.append-bar` (Primary+B) and `notation.delete-bars` (Primary+Delete and
Primary+Backspace). 113 actions in all then. The first three are in the *Add → Measures* submenu, the last in *Edit*.

**`src/bars_dialog.rs`** asks how many bars, and where. It opens on 1, selected. "Before" and "after the
selection" are there only when something is selected. The places are a list (`ListBox`) and not a row of
buttons, because four phrases do not fit side by side. The dialog is `checked`: with a number that is not from 1
to 999 it stays open and says why.

**In `note_input.rs`**, `add_bars` runs one `AddBars` and leaves the selection where it was: a second Insert puts
another bar in the same place. `delete_bars` deletes on all staves and then selects the bar that took the place
of the first one, or the last one left:

```rust
if let Some(bar) = bars.id_at(first).or_else(|| bars.ids().last().copied()) {
    self.selection.select_bar(BarCell { staff, bar });
}
```

So the keyboard always stands somewhere, and note input goes on there. The number of bars is said and shown
(`say_and_show`): those at the start or at the end may be out of sight. In note input with nothing selected, the
bar is the blue line's (`bars_selection`).

**Cost.** Benchmarks `insert_bar_step` and `delete_bars_step` (`notation_view`): 6.33 and 7.29 M
instructions on the normal score, 83.15 and 95.07 M on the heavy one.

**The blank page** (the owner's hand test). After a deletion the view stayed empty until an undo. The mistake was
in `breaking.rs` (`notation-layout`): `follow_bars` drops the systems from the place where the bars change, and
`apply` made them again only if a bar nearby had changed its measures. Among bars all alike none does. Now the bar
at that place and the one before it always count as changed. `tests/systems.rs` checks that every bar is on a
system, which it did not before, and takes bars away from a uniform score.

**Tests.** `tests/note_input.rs` (+8, with the bars drawn after every deletion) with real keys: Insert, Primary+B, the dialog with a wrong number and a
right one, the deletion, the last bars and every bar, note input after a deletion, the refusal in the repeat.
Screenshots `bars-dialog` and `score-window-bars`. Six languages, glossary `insert_bars`.

#### The time signature and the beats (`meter_dialog`, `window::meter`, F2.22b2)

Two actions in the *Add* menu: `notation.time-signature` (Shift+M) and `notation.group-beats` (no key). 115 actions
in all.

**`src/meter_dialog.rs`** holds both dialogs. *Time signature…* has the common meters on the left; on the right a
field for the meter, a field and a list for the grouping, and *Keep the contents of the measures*. *Group beats…*
has only the grouping. The fields hold the answer and the lists write into them, so what will happen is always
visible as text. A text that no row says gets a row of its own, brought into sight.

**A mixed meter must be asked about** (AH6). For 7/8 the first row says *Choose a grouping* and *OK* is off, with a
line that says what is missing. `ui` had no way of doing that, so there is one now:

```rust
self.ui.set_default_enabled(panel, answer.is_some())?; // the button and Enter together
```

Escape and *Cancel* always work.

**C and cut C** (F2.22b4, AI3). Their rows say "4/4, common time" and "2/2, cut time", because the sign alone would mean
nothing to a screen reader; the field holds `C` or `C|`. From 4/4 to C the grouping stays in its field: it is the same
meter. The dialog remembers which meter the grouping is for (`counted`, the last text that was a meter), so emptying the
field and typing C, or the same numbers again, does not lose it. The reader then says "time signature common time, 4/4", the name and the numbers.

**`src/window/meter.rs`** opens the dialogs and runs the commands. After a rewrite the selected bars may be gone: the
bar of the change is selected then, and note input goes on there. The new meter is read aloud; the number of bars
grouped is also shown, because without short notes nothing changes on the page.

**On the page** (AH9). A click selects a time signature and the screen reader says "time signature 3/4, measure 5". A
double click sends `WindowMessage::OpenObject` after the click: the view does not know what the object is, the window
does. Delete takes the selected ones away from the last to the first, so no bar is written twice. The first one stays,
and the reason is said and shown.

**Cost.** Benchmark `meter_step` (`notation_view`): 72.55 M instructions on the normal score, 285.07 M on the heavy
one. It is a rare command that changes everything up to the next time signature (ADR-0026 R11). At about 1.5
instructions per nanosecond the normal score takes some 48 ms, just within the 50 ms from input to frame.

**Tests.** `tests/meters.rs` (7) with real keys and clicks: a meter typed, the grouping asked, a time signature
clicked, double-clicked and deleted, the contents kept, the beats bar by bar, the row in sight, C and the cut C
(`common_and_cut_time`: the sign drawn, the grouping kept after the field is emptied, the sentence read, and the selected
row as the list tells it to a screen reader, which hears that row alone). `ui` +1 for the
button. Screenshots `meter-dialog`, `score-window-meter` and `score-window-cut-time`. Six languages, glossary `group_beats` and `common_time`.

#### The properties of a bar and its + or − (`bar_dialog`, `window::meter`, `notation::widgets`, F2.22b3)

`notation.bar-properties`, in the *Format* menu, has no key; 116 actions in all.

**`src/bar_dialog.rs`** is about the first selected bar. The kind and the length follow each other: *Normal* writes the
meter's length, another length typed into a normal bar makes it *Incomplete or longer*, and *Pickup measure* proposes
one unit of the meter. On the first bar it also turns on *Exclude from the measure count* (AH12); if the user has not
touched the box, another kind turns it off again, also when the bar was an uncounted pickup already when the dialog
opened (F2.22b5). A line says what is wrong, and *OK* is off meanwhile.

**The + and −** (AH14) are drawn by the system's widget and not by the engraver, so they are on the screen only. They
have the caret's colour, `ink-selected`, because they are not music. The screen reader says the same of one selected
bar: "shorter than its time signature".

**Tests.** `tests/meters.rs` (+5) with real keys: a pickup and back, the check box, lengths and numbers right and wrong,
the numbers after a bar is put in. Screenshots `bar-dialog` and `score-window-pickup`. Six languages, glossary
`bar_properties` and `pickup`.

#### Why a command did nothing (`toast`, `window`, F2.22h)

A refused command changes nothing, and until this step only a screen reader heard why. Now a short message
also shows at the bottom of the score (ADR-0066 W1–W8).

**In the interface** (`crates/ui/src/widget/ui/toast.rs`):

```rust
self.ui.show_toast(text, self.score_area);   // five seconds, or until hide_toast
```

The box is the tooltip's widget with another look (`Look` in `tooltip.rs`): wider, larger text, a border in
the `warning` colour. It has a root of its own and the display-list layer just above the main interface, so
menus and dialogs cover it. Hit testing never starts from it, so clicks reach the score underneath; it
takes no focus and no key; it is left out of the accessibility tree, because the score's live node
already says the same words. A new message replaces the old one and the time starts again. The window sleeps
until the time is over (`Ui::next_wakeup`), so nothing is polled.

**In the window** (`note_input.rs`), every refusal already went through one function:

```rust
fn say_refusal(&mut self, error: &CommandError) {
    self.say_and_show(|localizer| reading::refusal(error, localizer));
}
```

`say_and_show` also serves two commands that succeed without anything to see: respelling notes that already
follow the key, and a break where a system or a page ended anyway. The second is found by comparing
`NotationView::arrangement` (the bars of each system, the systems of each page) before and after. The message
is hidden by the next edit (`follow_edit`), and when the selection or the caret moves: it would speak of
something past.

**A frame at the end of the batch.** Writing the tests showed that what a key changed after the edit's own
frame, the selection first of all, was drawn only at the next event: usually the key's release, and never
after a choice in macOS's own menu. `score_inputs` now ends with a frame.

**Cost.** Benchmark `refusal_step` (`notation_view`): 0.17 M instructions on the normal score and 0.34 M on the
heavy one.

**Tests.** `crates/ui/tests/popups.rs` (the time, the place, clicks through it, no node, a narrow window),
`widgets_no_alloc.rs` (no allocation once warm), `crates/app/tests/note_input.rs` (three, with real keys).
Screenshot `score-window-refusal`.

#### Cut, copy, paste and repeat in the window (`window/clipboard`, F2C.01b)

The window's half of ADR-0070: four commands, the music they copy, and what the user is told. The rules of what
is copied and overwritten are the model's ("Copying and pasting music" above), so the module is short.

```rust
match flow.project_mut().editor_mut().execute(&Command::Paste { at, fragment }) {
    Ok(change) => /* fragment.left_out(&change), at.pasted(document, &fragment), at.after(…) */,
    Err(error) => self.say_refusal(&error),
}
```

**The four commands** (`crates/app/src/window/clipboard.rs`). They are steps of the same table as the other editing
commands (`InputStep`, `single_step`); with R the actions are 117 in all.

- `copy_music` makes a `Fragment` of the selection and puts it on the clipboard.
- `cut_music` does the same, then calls `delete`, the function of the Delete key. If the copy is refused nothing is
  deleted. A slur or a dynamic selected together with the notes is not in the copy, so it leaves the selection
  before the deletion. `delete` now answers whether it was carried out, so a refused one is not announced as a cut.
- `paste_music` looks for the place: the caret in note input (in the voice chosen, even if the staff does not
  have it yet), otherwise `PastePlace::at_selection`.
- `repeat_selection` (R) copies the selection and pastes it at its own end, leaving the clipboard alone.

**Three questions for the model** (`crates/core-model/src/paste.rs`), because only the model knows barlines and staves:
`PastePlace::at_selection` is the **start** of the selection (precision of CP2: the cursor is the last object
picked, so selecting from right to left would have pasted elsewhere); `after` is the place after the pasted music,
where the caret goes and where R pastes; `pasted` is that music as a selection, without the rests written around it.
`Fragment::left_out` counts the signs that gave way to those already there.

**Where the music is kept.** On the system's clipboard (next section). A fragment names no ID, so it survives any
edit and the opening of another project.

**What is said.** The screen reader hears "2 measures copied" or "4 notes and rests pasted". On the screen that is
seen, so only two things are written there: a refusal (eight new sentences in `reading::refusal`) and the signs left
out. The message comes after the selection is shown, because a moved selection takes an older message away.

**A fault found on the way** (`crates/ui/src/widget/ui.rs`). While a dialog is open only the editing actions run, on its
focused field. With the focus on a *button* they went on to the application instead: Ctrl+Z behind the *About* dialog
undid the score, and Ctrl+X would have cut it. `invoke` now stops there.

**Cost.** Benchmarks (`notation_view`), normal and heavy score: `paste_step` (four chords and rests) 3.36 M / 8.85 M instructions,
`repeat_selection_step` (two bars on every staff, copied and pasted) 7.42 M / 15.18 M; a frame's budget is about 24 M.

**Tests.** `crates/app/tests/clipboard.rs` (nine, with real keys), two more in `paste_tests.rs`. Screenshot
`score-window-paste`.

#### Music on the system's clipboard (`music_text`, `window/clipboard`, F2C.01c)

Copied music now travels between two windows of Orchestra, and between projects (ADR-0070 CP11, AP1–AP10). The
system's clipboard carries text only, so a fragment becomes one line of JSON.

```rust
let text = music_text::to_text(&fragment)?;      // {"orchestra_music":1,"length":"1/2","staves":…
ui.clipboard().write_text(&text)?;               // Copy
let fragment = music_text::from_text(&text)?;    // Paste: NotMusic, OtherVersion, TooLarge, Unreadable
```

**The text** (`crates/io/src/music_text.rs`). It begins with its name and version, so the first bytes tell what it is
(`is_music`). Pitches, durations and the names of the signs are spelled as in the project file, by the same code
(`project::codec`, and a few functions of `project::convert` now shared). The records are its own: a project names
its parts by ID, a fragment by **place**, so a tie goes to `[staff, rank, event, note]`.

**No migrations.** A clipboard lives for minutes: a text of another version is refused. The sample
`tests/golden/music-v1/range.json` must come out the same byte for byte, so nobody can change the format, not even
through a name shared with the project file, without raising `MUSIC_TEXT_VERSION`.

**A text from outside.** Any program can write on the clipboard. Reading is strict and refuses more than 64 MiB;
what a fragment must be to make sense is checked by the model when it is pasted (`BrokenFragment`). The tests cut
the sample at every character and change letters and numbers at random: what is still read is pasted, and either
refused or valid.

**One place only** (`crates/app/src/window/clipboard.rs`). The window no longer keeps the music: `copied_music` reads it
from the clipboard when the user pastes, never before, because a read can wait for another program. For this
*Paste* is enabled whenever there is a staff, and `NoMusic` says why there was nothing to paste. A Cut that the
clipboard does not take deletes nothing.

**Text fields** (`crates/ui`). `Ui::set_not_words` gives the fields a test for the texts they must not paste;
`EventCx::clipboard_words` applies it. Without it, Ctrl+V in an instrument's name would have written the whole line
of code there. The application passes `music_text::is_music`, so `orchestra-ui` still knows nothing of music.

**Cost.** Benchmarks `music_to_text` and `music_from_text` (`orchestra-io`): 0.02 M instructions each for a passage,
0.47 M and 0.48 M for two bars on ten staves, 23 M and 25 M for the whole normal score. Measured by hand, the whole
heavy score (10.7 MB of text) is written in 0.10 s and read in 0.13 s.

**Tests.** `crates/io/tests/music_text.rs` (seven), three more in `crates/app/tests/clipboard.rs` (two windows with one
clipboard, each refusal, a clipboard that fails), one in `crates/ui/tests/field.rs`. The system's clipboard itself
is tried by hand, as for text (ADR-0047).

#### The Instruments dialog and the empty score (`instrument_dialog`, `notation`, F2.22e2)

The window side of ADR-0068 (precisions AA1–AA9). With it a score can be written from *New* to the end
without leaving the program.

**In the interface.** `Ui::open_large_form` (`ui/dialogs.rs`) is `open_form` at the size of the Preferences;
the two share the buttons' code with every question (`add_dialog_buttons`). `ListBox` gains three things, all
optional:

```rust
ListBox::new(names, 0, selected)
    .details(keys)                    // "in B flat"
    .headings(families)               // (index of the first item, "Woodwinds")
    .on_activate(|_| WindowMessage::Instruments(InstrumentMessage::Add))
```

A heading takes a row but has no index: the arrows and the clicks never choose it, and a screen reader hears
it after the item ("Oboe, Woodwinds"). `on_activate` answers a double click and Space, `on_remove` Delete.
`Label::status` makes a label a polite live region, so a screen reader hears a text that changes.

**Where a long list scrolls.** Writing the tests showed that Tab onto a list longer than its area went back to
its first rows, leaving the selected one out of sight, because the whole widget was brought into view.
`Widget::focus_part` lets a widget answer which part matters; the list answers its selected row.
`Ui::bring_into_view` asks the same from the application, after it selected a row itself.

**`src/instrument_dialog/plan.rs`.** `Plan` is the list the score will have: entries that are tracks of the
document and entries still to add, plus the tracks to remove. It has no widget and never touches the document.
`add` finds the place with `InstrumentKind::position_among` (the rule of `score_position`, now on any list of
kinds) and `number` names the new instruments of that kind: one alone has no number, several are numbered, and
beside one the score already has they go on from its number. Only the same kind is compared, because the French
*Alto* is both the viola and a voice. `changes` answers the commands: removals first, then each new instrument
at its final position from the top down, so every one lands where the list shows it.

**`src/instrument_dialog.rs`** builds the two lists and keeps them up to date. The key beside a name is read
from the kind's transposition (`key_message`), not from a second table.

**In `note_input.rs`**, *OK* runs everything in one transaction:

```rust
let changes = dialog.answer();        // None: nothing changed, no undo step
self.run_commands(&changes.commands, list);
self.after_instruments(changes.first_added, list);
```

`after_instruments` leaves note input if its instrument is gone, selects the first bar of the first new
instrument if nothing is selected, and puts the focus in the score. The action is `notation.instruments`, first
in the Add menu, key I, always enabled; 90 actions in all.

**The empty score** (`src/notation/notice.rs`). While the document has no track, `NotationView` keeps a small
panel over the middle of the score area with a sentence and the button. It is a child of the area, not of the
page, so it does not scroll; `follow_instruments` adds or removes it at each edit, undo included. N shows the
same sentence as a refusal.

**Cost.** Benchmark `instruments_step` (`notation_view`), *OK* with one violin more: 52.85 M instructions on the
normal score and 1531 M on the heavy one. As for a new key, everything is engraved again; F2.23 judges it.

**Tests.** `tests/instruments.rs` (6, real keys and clicks), the unit tests of the plan and of the names in the
six languages, `ui`: the headings and the large form. Screenshots `empty-score` and `instruments-dialog` (the first without the focus in the score, as after *New*: the focus ring would reach the window's top on macOS). Six
languages, glossary `instrument_names`, `instrument_families`, `instrument_keys`, `instruments_dialog`.

#### Changing an instrument's names (`names_dialog`, `instrument_dialog`, `hit`, F2.22e3b)

The window side of the names on the score (ADR-0068 AC8–AC10, AD1–AD5, AE1–AE8).

**The abbreviations** are thirty messages in each language, `instrument-violin-short = Vln.`: the key of the
name with `-short`. `kind_name(kind, localizer)` answers both as a `KindName`. A test checks in the six
languages that none is missing, that no two are alike and that none is longer than its name. The table and
its sources are in ADR-0068 and in the glossary (`instrument_abbreviations`).

**In the interface: a checked dialog.** Until now a dialog's button always closed it. A form whose field may
be empty needs to stay open:

```rust
DialogSpec::new(DialogKind::Question, title, message)
    .button(ok, ButtonRole::Affirmative, confirmed)   // sends, does not close
    .button(cancel, ButtonRole::Cancel, cancelled)    // closes, as does Escape
    .checked()
```

The application then calls `Ui::close_dialog` when it accepts the answer. *Cancel* and Escape always close, so
nobody is locked in.

**`src/names_dialog.rs`.** `NamesDialog` has two fields, *Suggest* (only when the instrument's kind is known)
and a live line for what is missing. `answer` takes the spaces off both ends; with an empty name it writes
"Type a name.", puts the focus back on the name and answers `None`. `suggestion` writes the usual abbreviation
with the number the name ends with: "Violin 2" gives "Vln. 2". `NamesTarget` says whose names they are: a track
of the document, or an entry of the *Instruments…* dialog's plan.

**From the score.** `hit::name_at` answers which instrument's name a point touches: the box around all the
letters of the name, so the gaps count. `SystemWidget` asks it only at the second press of a double click and
then sends `OpenNames` instead of a click. The window finds the track of that staff, and *OK* runs one
`RenameInstrument`, or nothing when both names are as they were.

**From the *Instruments…* dialog.** *Names…*, a double click and Space on the right open the same dialog above
it. `Plan::rename` changes the plan only; `changes` adds a `RenameInstrument` for each instrument of the score
whose names are different in the end, between the removals and the additions. A new instrument the user has
named is never numbered again; the others of its kind leave out the number it uses, so no two are alike, and
are numbered again around it, as after a removal.

**What is heard.** "1 instrument renamed". Closing the dialog gives the focus back to the score, which would
make the reader repeat its text: `names_step` drops that message.

**Cost.** Opening asks for a dozen short messages. The change itself is the benchmark `renaming` of
`notation-layout`. `name_at` reads the items of one bar, once per double click.

**Tests.** `tests/instruments.rs` (+2, real keys and clicks), the plan (+3), `names_dialog` (1), `ui`: the
checked dialog, `notation-layout`: a point on a name. Screenshot `names-dialog`. Glossary
`instrument_abbreviations`, `instrument_names_dialog`.

#### Dynamics and hairpins in the window (`dynamic_dialog`, `window`, F2.22f1)

The *Add* menu has two new submenus, *Dynamics* and *Hairpins*: 15 more actions, 105 in all. Only three have a
key: Primary+D, `<` and `>`, the last two matched by the character, because their key changes from one keyboard
to another.

**`src/dynamic_dialog.rs`** is a question with a text field. It opens on the dynamic that would be replaced,
already selected. A dialog closes, with its widgets, before its answer is read: so the field sends every change,
and the text is kept in the dialog. `dynamic_message` updates it while the queue of messages is drained, and
makes the closing a step in order with the others:

```rust
WindowMessage::Dynamic(message) => {
    inputs.extend(dynamic_message(&mut self.dynamic_dialog, message));
}
```

**`mark_selection`** is the common path of dynamics and hairpins: it plans the commands, runs them in one
transaction and says what happened (added or changed). If the sign is there already it says so and shows it, as
every command without effect (F2.22h). The actions are enabled on notes, rests and ranges, and on the sign
itself (`mark_states`); `selection_kinds` looks for it among the dynamics and the hairpins at every change of
the selection, in time proportional to the selected objects times the number of those signs.

**Cost.** Benchmarks `dynamic_step` and `hairpin_step` (`notation_view`), over a range of bars: `dynamic_step`
1.67 M instructions on the normal score and 5.63 M on the heavy one; `hairpin_step` 1.74 M and 7.24 M.

**Tests.** Four tests with real keys in `tests/note_input.rs`. Screenshots `score-window-dynamics` and
`dynamic-dialog`. Six languages, glossary `dynamic_actions`.

#### Slurs and J in the window (`window`, `notation`, F2.22f2)

Two new actions, 107 in all: *Add → Slur* (S) and *Edit → Change enharmonic spelling* (J). X, now *Flip
direction*, acts on slurs too.

**S out of note input** goes through `mark_selection`, like the dynamics. **In note input** `input_slur` remembers
in `open_slur` the note the slur starts on; nothing enters the document until the second S closes it, in an undo
step of its own. `show_input`, which every edit goes through, forgets it when it is of no use any more:

```rust
self.open_slur = self.open_slur.filter(|&start| /* note input is on, the note is still there */);
```

**The sign beside the caret** is a small curve above the duration (`CaretMark::slur`), drawn with the same items as
the slurs of the score. `CaretMark::new` is told by the window, besides the duration and the voice, whether a slur
is open: when that changes, the mark differs from the one before and only the caret's system is drawn again.

**X** must know on which side the slur is drawn, even when the engraving decides it. `ScoreState::slur_above` reads
it from the curve on screen instead of computing the rule again: so the answer is always what is seen. Slurs and
stems selected together are flipped in one step.

**Cost.** Benchmarks `slur_step` and `spelling_step` (`notation_view`), over a range of bars: `slur_step` 2.48 M instructions on the normal score and
7.91 M on the heavy one; `spelling_step` 5.17 M and 21.78 M.

**Tests.** Four tests with real keys in `tests/note_input.rs`. Screenshot `score-window-slur`. Six languages,
glossary `slur_actions` and `next_spelling`.

#### The screenshots

Step F2.05 (ADR-0041) renders the guides' screenshots with the program's own views and renderer,
without a window. Three pieces work together.

**A catalogue of scenes.** `crates/app/src/screenshots.rs` lists every screenshot in `SCENES`: a
name in kebab case (the file name), a size in logical pixels and a function that brings a view
into the state to show, exactly as a window would: `layout` for the scene's size, then any input
events. Today there is one scene, the demonstration window with the keyboard focus on its first
control:

```rust
pub const SCENES: &[Scene] = &[Scene {
    name: "demo-window",
    width: 640.0,
    height: 370.0,
    record: Record::Plain(record_demo_window),
}];

fn record_demo_window(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = Demo::new(&context.faces, &theme(), &context.app_name, &context.demo);
    demo.layout(bounds, list);
    demo.input(&InputEvent::Key { key: Key::Named(NamedKey::Tab), /* … */ }, list);
}
```

Since F2.12b1 `record` is a `Record`: `Plain` scenes (all but two) are drawn with `theme()`; `Themed` scenes answer the theme to draw with. The theme editor's scenes need it: their colours change the theme itself, which a real window receives as a request (`WindowRequest::SetTheme`) and a headless scene must hand to `render`. They also tell the demonstration first that the half on screen is the dark one (`InputEvent::Appearance`), as a window does when it opens.

`render` draws a scene with `CpuRenderer::render_to_image` at **scale 2** (a 640-pixel-wide scene
becomes 1280 pixels, about 200 dpi across the text width of an A4 page) in **Studio's dark half**,
set explicitly and never read from the system (the owner's choice; it amends ADR-0014 §7 and
ADR-0037 T10, which said light). The language is en-US: since F2.07c `render` prepares a
`SceneContext` (the bundled faces and the en-US `app-name`) and passes it to every scene, so the
scenes stay plain functions and a missing font or catalogue is a typed error
(`ScreenshotError::Setup`), not a panic. Since F2.09c the scene is the
Playback preview with the focus on its first control (a Tab), so the focus ring is in the picture.

**A developer binary.** `orchestra-app` is now a library (`src/lib.rs`, with `demo` and
`screenshots`) and two binaries: `orchestra`, the program, and `orchestra-screenshots <OUT_DIR>`,
which renders every scene and writes `<OUT_DIR>/<name>.png`. It is never distributed. The manifest's
`default-run = "orchestra"` keeps `cargo run -p orchestra-app` starting the program (F2.09c). A hidden
option in `orchestra` was rejected: developer code and messages would live inside the program users
run.

**`cargo xtask screenshots`.** It deletes the `.png` files already in `dist/screenshots/` (so a
renamed scene leaves nothing behind; other files are left alone) and runs the tool with
`cargo run`. The pictures are never committed, like the PDFs: `cargo xtask guides` renders them
first, so a guide never shows a picture older than the code, and includes them as
`/dist/screenshots/<name>.png`. Until F2.15 the guides kept grey placeholders, since the
demonstration window behind every dialog is a throw-away view; closing Phase 2A (F2.15, owner's
approval) they show every scene, and the last chapter says that the window in the pictures is a
demonstration. Only the picture of the notation and DAW views is gone, replaced by a sentence: it
comes with those views.

**The scenes of the main window** (F2.21a1). With the demonstration gone, `demo-window` and
`demo-tooltip` are gone too, and the other two are renamed: `menu-bar` (File opened from the
keyboard, over the empty score area) and `context-menu`, now the menu of the shortcuts' search
field in the Preferences' Keyboard section (a word typed, selected, the secondary click, the
pointer on *Copy*). The new `main-window` shows the window as it opens; the guides begin their tour
of the window with it. The test `screenshots_use_studio_dark` now accepts either of the dark half's backgrounds near a
scene's corner: on macOS there is no drawn menu bar, so the score area (`surface-sunken`) reaches
the top.

**Tests.** `crates/app/tests/screenshots.rs` (4 tests) runs on the three platforms, in memory:
names are unique kebab-case file names; every scene has its size times the scale, is fully opaque,
encodes as PNG and renders identically twice; every scene uses Studio dark; a bad size is a typed
error (`ScreenshotError::Size`), not a panic. Pixel-identical pictures across platforms are not
required (`tiny-skia` runs different code on x86 and ARM), and there are no reference images yet:
the guides' files are generated on Linux by CI.

Since F2.11c the catalogue also has `demo-tooltip` (a shortened button's tooltip), and since
F2.11d2a `demo-context-menu`: the Track name field holding "Violin I", selected, with its context
menu opened by a secondary click and the pointer resting on Copy.
Since F2.11d2b also `demo-menu-bar`: File's menu opened from the keyboard (F10, Enter), its letters
underlined.

**Named sizes, an up-to-date catalogue (fifth codebase review, A4 and C2).** The scenes' sizes
are named (`NARROW_WIDTH` and `DEMO_HEIGHT` for the demonstration window and the small dialogs,
`PREFERENCES_WIDTH` and `PREFERENCES_HEIGHT` for the Preferences) instead of twenty repeated
literals, and the documentation of `SCENES` no longer says that the guides include none of them:
since F2.15 they show them all.

### orchestra-test-support: counting allocations in tests

A crate that exists **only for tests and benchmarks** (ADR-0016). Every other crate may use it,
but only in `[dev-dependencies]`: `cargo xtask check` fails otherwise, so it can never end up in
the program. It depends on nothing in the workspace, which is why even `core-time`, at the bottom
of the graph, can use it.

What it offers is a **global allocator that counts**: `CountingAllocator` passes every request on
to the system allocator, and before doing so it adds one to a counter. ADR-0007 requires it ("a
test fails if the audio thread allocates") and ADR-0015 needs it to prove that the rational type
never allocates. A test file registers it with one line and then measures closures:

```rust
// At the top of a file under tests/ (each file there is its own binary):
use std::hint::black_box;

orchestra_test_support::install_counting_allocator!();

#[test]
fn comparison_never_allocates() {
    let a = black_box(3_u64);
    let b = black_box(4_u64);
    // Fails the test if the closure allocates, reallocates or frees on this thread.
    let less = orchestra_test_support::assert_no_allocations(|| a < b);
    assert!(less);
}
```

`count_allocations` returns the result together with an `AllocationStats` with five counters:
allocations, reallocations, deallocations, bytes requested and bytes given back (a reallocation
gives back the old block and takes a new one). For example, from `tests/counting.rs`:

```rust
let ((), stats) = count_allocations(|| {
    let v: Vec<u32> = Vec::with_capacity(16);
    drop(black_box(v));
})
.unwrap();
// 1 allocation of 16 × 4 bytes, 1 deallocation.
assert_eq!(stats.bytes_allocated, 64);
```

Three details that matter:

- **Counters are per thread.** Tests run in parallel: with a single global counter, a test that
  checks "this does not allocate" would fail at random whenever another test allocates at the
  same moment. Each thread has its own counters (a `thread_local!` with `const` initialisation and
  no destructor, so reading it never allocates, otherwise the allocator would recurse forever).
  This is also what the audio-thread test of Phase 3 will need.
- **Freeing counts too.** `assert_no_allocations` fails on allocations, reallocations *and*
  deallocations: `free` can take a lock inside the system allocator, so the audio thread must not
  call it either.
- **No vacuous passes.** If a test file forgets `install_counting_allocator!()`, every counter
  stays at zero and "does not allocate" would always pass. So `count_allocations` first makes a
  tiny probe allocation and checks that the counter moved; if not, it returns
  `NotInstalledError` (and `assert_no_allocations` fails the test). `tests/not_installed.rs` is a
  test binary without the allocator that checks exactly this.

**How much memory a structure keeps** (F1.09c). `net_bytes()` is the bytes requested minus the
bytes given back over the measured window: the growth of the live heap, in which temporary buffers
cancel out. `core-model`'s memory test uses it to measure the bytes per note of the heavy score.
It counts what the program asks for, not the allocator's rounding: a lower bound of the resident
memory, the same on every platform. The extra counter makes the counter's own benchmarks slower
(snapshots ≈ 1 167 → 1 423 instructions, one counted allocation ≈ 7 641 → 8 025): a test-only cost,
accepted with the `Bench-regression: accepted` trailer of ADR-0017.

```rust
let (document, stats) = count_allocations(build_the_heavy_score).unwrap();
// What the document keeps: allocated minus given back, temporary buffers cancel out.
let per_note = stats.net_bytes() / i128::try_from(noteheads(&document)).unwrap();
assert!(per_note <= CEILING_BYTES_PER_NOTE);
```

It is the fourth crate allowed to contain `unsafe`, because the `GlobalAlloc` trait is `unsafe`
by definition; the only unsafe operations are the forwarding calls to the system allocator, each
with its `// SAFETY:` comment.

**A folder per test: `TempDir` (sixth codebase review, P3.1).** About twenty test files of `io`
and `app` made their own temporary folder from `std::env::temp_dir()`, the test's name and the
process id: half never removed it, so a failing test left it behind, and two tests of one process
with the same name would have shared it. `TempDir::new(name)` (`src/temp_dir.rs`) makes
`orchestra-<name>-<pid>-<n>` with a counter, so every folder is new, and removes it in `Drop`,
also when the test fails. It dereferences to its `Path`, so it goes wherever a `&Path` does:

```rust
let dir = orchestra_test_support::TempDir::new("settings").unwrap();
let path = dir.join("settings.json");
// … the test; the folder is removed when `dir` goes out of scope.
```

The `tempfile` crate would do the same, but this crate already exists for test helpers and the
helper is thirty lines (CLAUDE.md §10). The few tests that delete a folder on purpose (the
automatic save's, whose session folder disappears) still do it themselves.

### orchestra-test-scores: the reference scores

The second crate that exists **only for tests and benchmarks** (ADR-0031, SCALETTA F1.16). It
generates from code, always identically, the scores that the tests and benchmarks measure: the
**normal** score (100 bars × 10 staves, the size named by the budgets of ADR-0007) and the
**heavy** one (1 000 bars × 30 staves, which shows whether a cost grows linearly). Phase 2 (layout)
and Phase 3 (audio) will measure the same music.

Why a crate of its own and not a module of `orchestra-test-support`? Because a generator builds a
`Document`, so it needs `core-model`, while `test-support` must stay at the bottom of the graph,
depending on nothing, so that even `core-time` can use its counting allocator (ADR-0016 §6). The
new crate sits **above** the model instead. The same rule as for `test-support` applies: only in
`[dev-dependencies]`, enforced by `cargo xtask check`. It can be used by integration tests and
benchmarks, not by the unit tests inside `core-time`/`core-model`, which are compiled as a second
copy of their crate and would see different types.

```rust
// In Cargo.toml: orchestra-test-scores.workspace = true, under [dev-dependencies] only.
use orchestra_test_scores::{Instruments, Size, plain};

// 100 bars × 10 staves, without the empty editing instrument at the end.
let document = plain(Size::Normal, Instruments::Plain);
assert_eq!(document.bars().len(), 100);
```

**The plain preset** (`src/plain.rs`) is the generator that until F1.16 was
`crates/core-model/tests/common/score.rs`, included with `#[path]` into seven test and benchmark
files of `core-model`, `io` and `playback`: notes, rests and chords of 1–4 notes, 4/4 with a passage
of 6/8, one tempo, C major, nothing else. It was moved **without changing its output**: the
existing benchmarks keep their numbers and the regression gate of ADR-0017 keeps comparing like
with like. `tests/plain_fingerprint.rs` pins this: it saves the four plain documents (two sizes,
with and without the editing instrument) with `orchestra_io::to_bytes` and checks the length and a
64-bit FNV-1a hash of the bytes. The values were computed both with the new crate and with the old
file on `main`, and they match. A change to the preset must therefore be deliberate (ADR-0031 §7):
it fails this test until the constants are updated, in its own commit.
Since the bytes are those of the project file, a new **format version** changes them too, without
any change to the scores: on 2026-12-06 (F2.19c2a, version 2) all six fingerprints, the two full
ones included, changed only because the file now starts with `"orchestra_format": 2`. The lengths
stayed the same, and with that one byte set back to `1` the old hashes came back exactly; the new
constants carry that note beside them. On 2026-12-08 (F2.20a2b1, version 3) the same happened to
the four plain fingerprints (`"orchestra_format": 3`, lengths unchanged, the old hashes back with
the byte set to `2`), and on 2026-12-09 (F2.20a3b, version 4) once more (`"orchestra_format": 4`,
the old hashes back with the byte set to `3`), and on 2026-12-10 (F2.20b1, version 5) for all six
(`"orchestra_format": 5`, lengths unchanged, the old hashes back with the byte set to `4`: the
preset has no spacing choices), and on 2026-12-24 (F2.22c2b, version 6) for all six again
(`"orchestra_format": 6`, lengths unchanged, the old hashes back with the byte set to `5`: the
presets have no stem choices), and on 2026-12-27
(F2.22e1, version 7) for all six once more (`"orchestra_format": 7`, the old hashes back with the
byte set to `6`: those scores' instruments are of unknown kind), and on 2026-12-29 (F2.22e3a, version 8) for all six
again (`"orchestra_format": 8`, the old hashes back with the byte set to `7`: no short names), and on 2027-01-01
(F2.22b4, version 9) for all six once more (`"orchestra_format": 9`, the old hashes back with the byte set to `8`: no
time signature drawn as C). The full scores changed those days for their own
reasons too, each checked the same way: with the new objects taken out (the groups in F2.20a2b1,
the forced breaks in F2.20a3b: a page break before section C and before every movement but the
first, a system break before the coda) and the counter lowered by their number, the bytes of the
previous version came back exactly.

The random choices come from a three-line xorshift written in the crate, not from `rand`: the only
requirement is that the same seed gives the same score forever, on every platform and Rust
version. The generators panic (with `unwrap`) if a builder refuses their input: they only pass
valid input, so a refusal is a bug in the generator, and the crate never reaches the program
(ADR-0031 §5). There is no `unsafe` (`#![forbid(unsafe_code)]`).

**The empty piano** (`src/piano.rs`, F2.22a2a): `empty_piano(bars)` is a piano's grand staff with
nothing written, 4/4, C major, as the program's *New* document. Note input's tests write into it.

#### The full preset

The **full** preset (`src/full/`, SCALETTA F1.16b) is the reference score proper: a **plausible**
piece that uses everything the model can hold (owner's choice, 2026-11-07), not a dense catalogue.
`full(Size::Normal)` is one movement of 100 bars for 10 staves (piano, flute, oboe, clarinet in B♭,
horn in F, violins I and II, viola, violoncello); `full(Size::Heavy)` repeats the movement ten
times (1 000 bars), each time in another key, for an orchestra of 30 staves. It lives in four
files:

- `plan.rs`, **the plan of a movement**: a pickup and a repeated section A with two voltas (4/4,
  E♭ major), a section B in 6/8 counted 3+3 with a hemiola bar (C minor), a section C that starts
  at the segno (G major), a section D in 3/4 with a free cadenza bar and a D.S. al Coda (B♭ major),
  and a coda. Also the tempo marks (immediate, hidden, text only, two "rit." with and without a
  starting tempo) and the harmony (I IV V I vi IV V I per 8-bar phrase). The sections are a
  plain function of the local bar:

```rust
// One movement of the plan, local bars 0–99 (src/full/plan.rs).
pub(super) const fn of(local: u32) -> Self {
    match local {
        0..=17 => Self::A,
        18..=41 => Self::B,
        42..=59 => Self::C,
        60..=79 => Self::D,
        _ => Self::Coda,
    }
}
```

- `ensemble.rs`, **the instruments**: names, clefs (alto for the viola, tenor for the cello in
  section D), transpositions (B♭, F, octaves), the horns written without key signature, and one
  role and one written register per voice.
- `music.rs`, **the notes**: rhythm cells per role and bar shape (in sixteenths), pitches chosen
  in the written key from the bar's harmony, ties, triplets and duplets, grace notes, ornaments,
  articulations, arpeggios, fermatas, microtiming, slurs, and the flute's cadenza with a nested
  tuplet and a quarter-tone. Markings that must appear at least once (every articulation, every
  ornament) **rotate** instead of being left to chance.
- `marks.rs`, **the markings of each instrument**: dynamics at every section start ("dolce" for the
  flute, fp for the held parts in D), hairpins per phrase (one written as text, one to niente,
  one of a single voice), clef changes, bar repeats in section B, the "2nd time only" of the horn.

One choice is not obvious. The D.S. al Coda uses `RepeatsAfterJump::Play`. With the default `Skip`,
the unrolling skips every later repeat **to the end of the document** (ADR-0025 §8). In one piece
that changes nothing here, because section C has no repeat. In the heavy score it would remove the
repeats of movements 2–10. With `Play` every movement unrolls the same **133 bars**.

`tests/full.rs` checks three things. First, that the normal score contains every kind of object of
the "everything" document of the golden files: one fragment of the `Debug` form of `to_parts()`
per kind, plus the articulations through the API, because they are a bit mask in `Debug`. The
owner's three exceptions are left out: the lettered numbering, a numbering restart and a short
last bar. Second, that both sizes unroll to 133 and 1 330 bars and that their performance can be
computed. Third, that saving and loading gives back the same document, IDs included. A unit test
of `music.rs` checks that every rhythm cell fills its bar exactly, because `validate` would not
flag an overfull bar. Today the normal score has 3 396 events and 3 939 noteheads, the heavy one
75 811 and 77 225.

`tests/full_fingerprint.rs` pins the output of both sizes like the plain preset's (length and
FNV-1a of the saved bytes), with the same helper, now in `tests/common/mod.rs`. Since F2.20a2b1
(G6) both sizes group their instruments as real scores do, the groups added last so that every
other ID is unchanged: in the normal score the woodwinds, the horn alone and the strings each in a
bracket, the two violins in a sub-bracket (`CHAMBER_GROUPS`); in the heavy one a bracket per family
with a sub-bracket over each set of one instrument, flutes, oboes, clarinets and bassoons in
pairs, the four horns, the trumpets, the trombones and the violins (`ORCHESTRA_GROUPS`); timpani,
piano and harp stand outside. Their fingerprints were updated that day, after checking that with
the groups removed, the counter lowered by their number and the version set to 2 the bytes give
exactly the old values. The coverage test now asks for a bracket and a sub-bracket too; a bracket
with separate barlines (a choir's layout) joins the deliberate exclusions, as no instrumental
piece uses it. The owner chose
this density on 2026-11-07, about half the plain preset's, because it is what a real score has;
the plain preset still measures the dense case.

#### Many graces and long notes (`playback`, `benches/perform.rs`, F2.23a)

The review of 2026-11-08 found two linear scans in `playback` that no score exercised (points D5 and D6): each grace note
looks for the note before it among all the notes of its instrument, and each update walks the bars that long notes cover.
The cases `graces` and `long_notes` measure them on 1 000 bars of one instrument: an acciaccatura before each of 4 000
quarters, and four voices of notes tied over 32 bars. `plain_part` is the same score without either, to compare with.

The first was real: the whole performance took 23.5 M instructions without graces and 969 M with them, because the cost
grew with graces times notes. F2.23b brought it to 67 M with an index (section "The notes a grace takes its time from"), and
the case `appoggiaturas`, added then, went from 204 M to 53 M. The second is not what the review suspected: an update among
the long notes costs as much as computing everything (15.0 M, about 4 ms), but the walk over the bars does not even show in
the profile. Notes that overlap all along the score carry the window to recompute from one to the next. The owner chose to
leave it.

#### The phase benchmarks

`benches/phase.rs` (SCALETTA F1.16c) measures **whole paths the user waits for**, end to end, on
the full preset, in instructions. They sit here and not in the crates that own the code because
they cross three of them (`io`, `core-model`, `playback`): this test-only crate may depend on all of
them as dev-dependencies without adding any edge to the real graph.

- `open`, normal and heavy: from the file's bytes to a score ready to play, that is `from_bytes`,
  then `Unrolled::new`, then `Performance::new`. The disk is left out. Budget: ≤ 1 s for 100 bars.
- `edit`, four variants:
  - `pitch_normal` and `pitch_heavy`: a note of the repeat of section A (played twice) goes up a
    step, the edit from the notation;
  - `daw_normal` and `daw_heavy`: the same kind of note is dragged by a 64th from the DAW, within
    the tolerance threshold, so it stays a performance offset.

  Each variant measures the command through the editor (undo step and change set included), the
  path's update and the played notes' update:

```rust
// One edit end to end: the command, the path's update, the played notes' update.
let changes = editor.execute(black_box(&command)).unwrap();
path.update(editor.document(), &changes).unwrap();
performance.update(editor.document(), &path, &changes).unwrap();
```

  Budget: from input to frame ≤ 50 ms, of which the model should take a small part.
- `unroll` and `save`, normal only: the path alone and the file's bytes.

The setup of an edit checks three things, so that a refusal or another path is never measured by
mistake: the note is in a bar played twice, the command succeeds, and the DAW move leaves the
written position unchanged.

**From instructions to time** (owner's rule, 2026-11-07): **one instruction per nanosecond** on
the reference laptop. It is pessimistic on purpose, because a core of that class retires 2–4 per
nanosecond, so a count far below a budget by this rule is safely below it. The real times are
measured in F2.23.

The first numbers (2026-11-07, stable within 0.005% from one run to the next):

| Benchmark | Instructions | By the rule | Budget |
|---|---|---|---|
| `open` normal | 86.6 M | ~87 ms | ≤ 1 s |
| `open` heavy | 2.03 G | ~2.0 s | (10× the bars, 3× the staves) |
| `edit` pitch, normal / heavy | 0.39 M / 0.49 M | ~0.4 / 0.5 ms | ≤ 50 ms |
| `edit` DAW, normal / heavy | 0.38 M / 0.49 M | ~0.4 / 0.5 ms | ≤ 50 ms |
| `unroll` normal | 0.38 M | ~0.4 ms | — |
| `save` normal | 24.0 M | ~24 ms | — |

Opening 100 bars is about eleven times under its budget, and an edit takes about 1% of the 50 ms.
The edited note is the first single note of violin I in the repeat, so that the normal and heavy
variants edit the same kind of note. A first version took the first note of any instrument, which
was the piano in the normal score and the piccolo in the heavy one, and gave counts that could not
be compared. That first version also shows that a piano note costs more: about 1.6 M instructions,
because the piano's update window holds more notes. Running these benchmarks adds about two and a
half minutes to the CI job.

### orchestra-i18n: the interface in six languages

This is the first crate with real code. It owns every user-visible string, in Fluent catalogs for
en-US (source), en-GB, it, fr, de and es (ADR-0008).

#### Catalogs

Each language has a folder in `crates/i18n/locales/` with a `main.ftl` file. Messages are found by
key, never by English text; numbers and other values are variables, and plurals are written for
each language's own rules:

```ftl
status-measures-selected =
    { $count ->
        [one] { $count } measure selected
       *[other] { $count } measures selected
    }
```

The en-GB catalog is a separate file, not a spelling patch: in it the same message says "bars",
because in British usage a measure is a *bar*.

The catalogs are compiled into the program with `include_str!`. That avoids file access at
start-up (faster, nothing to install next to the executable, no paths to get wrong on Windows)
at the price of a rebuild of this crate when a catalog changes, which is negligible.

#### The glossary

`crates/i18n/glossary.toml` lists every musical and technical term with the correct word in each
language, the sources consulted and a note on the choice. Musical terms are not translated
literally: a quarter note is a *crotchet* in British English, a *semiminima* in Italian, a *noire*
in French. The first 45 terms were researched in the UI translation catalogs of MuseScore
(notation) and Ardour (DAW), in Apple's localised Logic Pro guide and in Wikipedia's interlanguage
links. Where sources disagree the entry says so and carries `review = true`, waiting for a
native-speaking musician. The procedure for new texts is in `docs/i18n-process.md`.

#### The Localizer

The public API is small: a closed `Locale` enum and a `Localizer` built for one locale.

```rust
use orchestra_i18n::{FluentArgs, Locale, Localizer};

let it = Localizer::new(Locale::It)?;
let mut args = FluentArgs::new();
args.set("count", 3);
let text = it.format("status-measures-selected", Some(&args))?;
```

`Localizer::new` parses the catalog of the requested language and of its fallbacks (en-GB falls
back to en-US, every other language to en-US too) into a chain of Fluent bundles; `format`
uses the first bundle of the chain that knows the key. The bundles are the `concurrent` variant,
so a `Localizer` can be shared between threads.

`format` is strict: an unknown key, a message without a value or a formatting error (for example
a missing `$count`) is a typed `I18nError`, not a best-effort string with `{$count}` in it. Fluent
also wraps every placeable in the invisible Unicode isolation marks U+2068/U+2069: we keep them,
because they make mixed left-to-right and right-to-left text (a track named in Arabic, say) render
correctly.

Since F2.11d2b `format_attribute(id, attribute, args)` reads a message's attribute (the menus'
`.mnemonic`), from the catalogue that defines the message: a translation never mixes its own name
with another language's letter. A missing attribute is `I18nError::MissingAttribute`.

#### The system's language brought down to ours

Since F2.13 (ADR-0053 LR3) the crate also knows how to bring a language tag *as a system writes
it* down to one of our six. It does not read the system (that is `orchestra-ui`'s
`platform::language`): it only answers the question "which of our languages serves someone who
asked for `de-CH`?", so it stays deterministic and is tested without a machine.

```rust
use orchestra_i18n::Locale;

assert_eq!(Locale::matching("de_DE.UTF-8@euro"), Some(Locale::De));
assert_eq!(Locale::matching("en-AU"), Some(Locale::EnGb));
assert_eq!(Locale::matching("en-CA"), Some(Locale::EnUs));
assert_eq!(Locale::negotiate(["pt-BR", "it-CH", "en-US"]), Some(Locale::It));
```

`matching` cuts what a POSIX name adds after the language (`.UTF-8`, `@euro`), accepts `_` as well
as `-`, ignores case, and looks at the **language** first: `it`, `fr`, `de`, `es` win whatever the
country. Only English needs the **region**, because the two English catalogues differ in their
musical words: Great Britain, Australia, New Zealand, Ireland, South Africa and India get en-GB
(*crotchet*, *bar*), everyone else en-US, Canada included. A script before the region
(`en-Latn-GB`) is skipped, a variant (`en-oxendict`) is not a region. `negotiate` walks the user's
list in their order and takes the first one that is ours; `None` means "none of these", and the
caller falls back to en-US. Neither allocates: the subtags are slices of the tag, checked by
`tests/matching_no_alloc.rs` with the counting allocator.

#### The tests

`crates/i18n/tests/parity.rs` parses all six catalogs with `fluent-syntax` and fails if a key is
missing (or left over) in any language, if a message uses different variables than in en-US, or
if a message cannot be formatted in some language with sample values that reach every plural
category.

`crates/i18n/tests/no_hardcoded_strings.rs` scans the `ui` and `app` crates for string literals
that look like interface text (a capital letter and at least two words). It is a heuristic for the
obvious cases; a developer-only string can be exempted with a `// i18n-ignore: <reason>` comment
on the same line. When our own widgets exist (ADR-0012), the plan is a stronger, type-level
guarantee: their label APIs will accept only message keys, not arbitrary strings.

**Numbers in the texts: a known limit (seventh codebase review, R3.1).** The values the interface
puts into translated sentences (milliseconds of the playback's tuning, percentages, pixels, counts
of entries not used) are turned into text with Rust's `to_string`, then filled into a template:
they get no separator of thousands in the user's language (Fluent's `NUMBER` is not involved).
Today every such value is small (at most 2000 ms), and "2000 ms" reads correctly in the six
languages, so nothing is changed. To take up again when large numbers arrive (bar numbers, times
in seconds in the DAW view): they will go through Fluent with a number formatter.

## Automation

### cargo xtask

`xtask/` is a small Rust program with no dependencies, run through the alias described above:

```sh
cargo xtask setup        # use the versioned git hooks (once per clone)
cargo xtask check        # everything CI checks
cargo xtask guides       # render the screenshots, then build dist/GUIDA.pdf and dist/GUIDE.pdf
cargo xtask screenshots  # render the guides' screenshots into dist/screenshots/ (ADR-0041)
cargo xtask bench        # instruction-count benchmarks (Linux; compile-only elsewhere)
cargo xtask bench --compare main  # same, plus the regression gate against main (ADR-0017)
cargo xtask bench --shard 1/4     # only one part of the benchmarks (ADR-0069)
cargo xtask timings      # the budgets in milliseconds on this machine (F2.23a), never in CI
```

`check` runs, in this order: `cargo fmt --check`, the documentation and guide parity checks,
`cargo clippy -D warnings`, `cargo nextest` (which includes the translation parity tests), the
doctests (nextest does not run them), `cargo deny check` and finally the **test-only crates
check**. It stops at the first failure.

The last step makes sure that the two test-only crates, `orchestra-test-support` and
`orchestra-test-scores` (ADR-0031), are never a normal or build dependency of any crate. For each
it runs `cargo tree --invert <crate> --edges normal,build --target all`:
the output lists the crate and everything that depends on it through normal or build edges (dev
edges are excluded), on every target platform. For a correct workspace the output is exactly one
line, the crate itself; every further line is an offender, and the error names it.

The parity checks live in `xtask/src/parity.rs`. For the two developer documents they compute the
same structural signature as the Stop hook: the sequence of heading levels plus the exact content
of code blocks. For the guides they also require the same files in `docs/guide/it/` and
`docs/guide/en/`, and in each pair of Typst files the same headings, `#include`s and screenshots.
On failure they point at the first difference.

`screenshots` runs the developer tool `orchestra-screenshots` (the section "The screenshots"
above); `guides` runs `screenshots` first, because the guides include the pictures from
`dist/screenshots/`.

### The times in milliseconds (`crates/app/examples/timings.rs`, F2.23a)

The CI counts instructions, which never change from run to run; the budgets of ADR-0007 are in seconds. This tool tells
the seconds, on the machine where it runs:

```sh
cargo xtask timings                  # the normal score: 100 bars, 10 staves
cargo xtask timings --heavy          # the heavy one: 1000 bars, 30 staves
cargo xtask timings meter            # only the cases whose name contains "meter"
cargo xtask timings --window         # scrolling and zooming in a real window, start-up, memory
```

**What it measures.** Each case prepares a window one key press away from the step, draws it once (the glyphs are then in
the cache, as in use), and times two things: the *work* (the command, the engraving, the layout, the recording) and the
*drawing* of what changed, into an image in memory. The table gives the medians and the worst run, and the verdict looks
at the worst. What is over its budget is marked `OVER`; it is not an error, because what to do about it is a decision.

**The same steps as the benchmarks.** The prepared windows live in `crates/app/benches/steps/mod.rs`, used by the benchmark
`notation_view` and by this tool: a count and a time of the same name are of the same thing. It is an example and not a
program because it needs the reference scores, which only tests may use (ADR-0031).

**In a window.** An image in memory says nothing of the way to the screen. `--window` opens the real window, which scrolls
and zooms the normal score by itself for five seconds each and closes. The tool wraps the main window in an app of its own
(`Driven`) that asks to be woken at once after every frame and ignores the user's pointer; a wake-up that finds damage
still waiting counts no frame. It also says how long the first frame took and how much memory an empty project holds (read
from `/proc`, so only on Linux).

### Benchmarks and property tests

The tools were chosen in ADR-0016 after a comparison (versions, licenses, dependency counts and
build times are in the ADR).

**Benchmarks: Gungraun.** `cargo xtask bench` runs `cargo bench --workspace --bench '*'` (only the
`[[bench]]` targets, not the empty default harness of every library). Each benchmark file has
`harness = false` in its `Cargo.toml` and ends with Gungraun's `main!`, which hands the work to the
`gungraun-runner` program: it runs every benchmark function **once** under Valgrind's Callgrind
and counts the instructions executed. The count is the same on every run of the same binary,
which is why ADR-0007 prefers it to times in seconds (noisy on shared CI machines). Valgrind only
exists on Linux: on Windows and macOS `cargo xtask bench` only compiles the benchmarks
(`--no-run`), so they cannot break there unnoticed.

What you need to install, once, on Linux:

```sh
sudo pacman -S valgrind                                       # Arch / CachyOS
cargo install gungraun-runner --version 0.20.0 --locked      # same version as gungraun
cargo xtask bench
```

The runner must have **exactly** the version of the `gungraun` library, which is why Cargo.toml
pins it with `=0.20.0`: an innocent `cargo update` must not move it. When it is bumped, the runner
is reinstalled with the same version and `GUNGRAUN_RUNNER_VERSION` in `ci.yml` follows.

The first benchmark (`crates/test-support/benches/counting.rs`) measures the counter itself and
proves that the whole chain works. A run prints, for each benchmark, the count and the
difference from the previous run (kept in `target/gungraun/`):

```text
counting::counting::snapshots
  Instructions:                                       1167|1167                 (No change)
counting::counting::allocations_of_64_bytes
  Instructions:                                       7641|7641                 (No change)
counting::counting::empty_measurements
  Instructions:                                      10067|10067                (No change)
```

Each benchmark runs its operation on a **batch of 64** inputs (the counts above are for 64
operations: divide by 64 for one). A single operation is a few dozen instructions, and one
instruction more or less can appear when *unrelated* code in the same binary changes (the
compiler inlines and lays out code differently): on a 15-instruction benchmark that would already
be 7%, enough to trip the regression gate described below. Batches put the counts in the
thousands, where such drift is a fraction of a percent.

The benchmarks of the rational type (`crates/core-time/benches/rational.rs`, step F1.03b) cover
every operation that ADR-0015 §9 names. Their inputs are `const` arrays computed at compile time
(the constructors are `const fn`), read through `black_box` so that the compiler cannot compute
the results in advance too. An excerpt of a run:

```text
rational::rational::add_same_denominator
  Instructions:                                      12686|12686                (No change)
rational::rational::add_wide_intermediate
  Instructions:                                      77147|77147                (No change)
rational::rational::cmp_different_denominators
  Instructions:                                       1410|1410                 (No change)
```

The first numbers, per operation (count ÷ 64), on the development machine:

| Benchmark | Instructions per operation |
|---|---|
| `add_same_denominator` | ~198 |
| `add_different_denominators` | ~233 |
| `add_wide_intermediate` (intermediates beyond 64 bits) | ~1205 |
| `sub_different_denominators` | ~232 |
| `mul` | ~196 |
| `div` | ~207 |
| `cmp_same_denominator` | ~18 |
| `cmp_different_denominators` | ~22 |
| `new_with_reduction` | ~99 |
| `overflow_errors` (one sum + one product that overflow) | ~910 |

Three things they show. Comparisons are an order of magnitude cheaper than arithmetic, as
expected (no gcd). The equal-denominator fast path of the sum saves less than hoped, because the
final reduction (a gcd) dominates the cost of both paths. And the 128-bit gcd costs about five
times the 64-bit one, which confirms the fast path of ADR-0015 §9. None of this needs action
today: these numbers are the reference against which future changes are judged, and possible
optimisations are noted in the ROADMAP.

The case "beyond 64 bits" needs carefully built inputs: `x = a/(G·P)` and `y = c/(G·Q)` with
`G = 2³⁰` and two primes `P`, `Q` just below 2²⁰, so that the common denominator is about 2⁷⁰.
`c` is chosen (with a modular inverse computed at compile time) so that the numerator of the sum
is a multiple of `G`, and the reduced result has a denominator of about 2⁴⁰, which fits. All 64
inputs were checked with an independent script before being used.

**The regression gate (ADR-0017).** `cargo xtask bench --compare <rev>` measures two versions of
the code in the same run: first the **merge base** of `HEAD` and `<rev>` (for a branch and
`main`: the commit of `main` the branch started from), then the working tree, and fails if an
instruction count grew by more than **5%**. The logic is in `xtask/src/bench.rs`:

- the base commit is exported with `git archive <commit> | tar -x` into `target/bench-base/`
  (no `git worktree`, which would write into `.git/`, read-only in the sandbox), and built in its
  own `target/bench-base-target/`. Sharing the usual `target/` would compile the dependencies
  only once, but it is wrong: cargo gives the artifacts of the two trees the same names (they are
  derived from paths relative to the workspace root), and in the first CI run of F1.03b its
  freshness check, based on file dates, ran the base commit's benchmark binaries for the current
  tree;
- that directory has one subdirectory per base commit, `target/bench-base-target/<hash>/`
  (fourth codebase review, D3): the export keeps the commit's file dates, so cargo could not tell
  two base commits apart and, after a comparison with a newer base, took the newer build for an
  older base's. Comparing again with the same base stays incremental; the directories of other
  bases are removed;
- its numbers are saved as the Gungraun baseline `base` in a fresh `target/gungraun-compare/`
  (`GUNGRAUN_SAVE_BASELINE`), then the working tree runs with `GUNGRAUN_BASELINE=base` and
  `GUNGRAUN_CALLGRIND_LIMITS=ir=5%`;
- a benchmark that the base does not have passes (nothing to compare), and so does every
  improvement;
- if the `HEAD` commit message has the trailer `Bench-regression: accepted` (with the reason in
  the message), the comparison is still printed but no limit is applied.

Why the merge base and not the tip of `main`: a branch must be judged on its own changes; if
`main` moved on, its tip contains other people's work. Why measure both in the same run: counts
are deterministic for a given binary, but they depend on the compiler, Valgrind and the machine,
so only two measurements taken together are comparable. To check that the gate works, a
regression was introduced on purpose during development (the snapshot benchmark taking two
snapshots instead of one):

```text
counting::counting::snapshot
  Instructions:                                         37|15                   (+146.667%) [+2.46667x]
Performance has regressed: Instructions (15 -> 37) regressed by +146.667% (>+5.00000%)
xtask: `cargo bench --workspace --locked --bench *` failed (exit status: 3)
If an instruction count grew by more than the limit (ir=5%) on purpose, explain why in the commit message and add the trailer `Bench-regression: accepted` (ADR-0017).
```

Measuring the working tree, not only `HEAD`, means the gate can be tried before committing:
`cargo xtask bench --compare HEAD` compares uncommitted changes with the last commit. In CI the
gate runs on every branch except `main`, and the `bench (instruction counts)` job is a required
check of the `main` ruleset, so a branch that regresses cannot be merged without the trailer.
At first the price was small (in the CI runs of F1.03b the job took about 49 s instead of 35 s);
at the end of 2026 it was 73 minutes, and the work had to be divided.

**In parallel, and not twice (ADR-0069).** `cargo xtask bench --shard 1/4`, with or without
`--compare`, measures one part of the benchmarks, on both sides when comparing: each comparison
still happens on one machine. The division is a table in `xtask/src/shards.rs`:

```rust
enum Share {
    Target(&'static str),
    Functions(&'static str, &'static [&'static str]),
}
```

- the first three shards name what they measure: whole targets or, for `notation_view`, which alone
  takes more than half of the time, some of its functions. **Everything not named belongs to the
  last shard**, so a new benchmark is measured even if nobody touches the table;
- the shards are balanced on the time of each function, not on its instruction count: a function of
  `notation_view` takes about 28 seconds or a multiple of that, nearly all for its `heavy` case (the
  `normal` one takes 2 to 6 seconds). In the first CI run a shard took 21 minutes on a usual runner
  and 30 on a slower one, instead of the 73 of the single job;
- whole targets go to a single `cargo bench`. The cases of a divided target are asked of the target
  itself (`--list`) and run one by one, because Gungraun accepts one name pattern per run. The
  names do not change, so the baselines remain;
- a shard goes on after a failure, so one run shows all its regressions;
- unit tests check that the table names existing benchmarks, each once, and that the CI matrix
  lists exactly these shards.

With `--marker-key` too, the command measures nothing and prints a key made of the shard, the
trailer and a fingerprint of the two sides: the hash that git gives to the list of tracked files,
without the documents (`*.md` and `docs/`). CI stores the key when a shard passes; when it finds it
again, the code is the same and the shard is not repeated. A pass obtained with
`Bench-regression: accepted` has a key of its own and never counts for a commit without the
trailer. A test fails if a source file includes a document, which would make the exclusion wrong.

A benchmark whose meaning changes gets a new name. In F1.03b the three benchmarks of the
counter became batches and were renamed (`snapshot` → `snapshots`, and so on): Gungraun keys
baselines by name, so under the old names the comparison would have reported a meaningless
+7000%.

Two practical notes. Gungraun's `#[library_benchmark]` rejects doc comments on the benchmark
functions (they are `#[doc]` attributes), so those functions have plain `//` comments and the file
lifts the documentation lints for the code the macros generate. And Gungraun clears the
environment of what it runs, so Valgrind would write its temporary files to `/tmp`: where `/tmp`
is not writable (the Claude Code sandbox) xtask forwards `TMPDIR` through `GUNGRAUN_ENVS`.

**Property tests: proptest.** A property test states a rule that must hold for *every* input
(for example "allocating n buffers counts n allocations and their total size in bytes") and
proptest checks it on hundreds of random inputs. When it finds a failure it **shrinks** the input
to the simplest case that still fails, and saves its seed in a `proptest-regressions/` file next
to the test: those files are committed, so the case is re-run forever. It is used without its
default features (`fork` and `timeout` would bring in more crates we do not need).

#### Shared test helpers of `orchestra-ui` and `orchestra-app`

Fourth codebase review (2026-12-01, points B1 and C3, approved by the owner). The two interface
crates had no `tests/common` module, unlike `core-model`, `io`, `playback` and `test-scores`, and
their test files repeated the same helpers: `theme()` (Studio light) in ten files, `rgba()` in
four, `ctrl()`, `NONE` and `middle()` in three each; in the application, `demo()` in five files,
`press()` and `PRIMARY` in three. Each now lives once in `crates/ui/tests/common/mod.rs` or
`crates/app/tests/common/mod.rs`, which a test file includes with

```rust
mod common;
use common::{rgba, theme};
```

Only helpers with the same body **and the same meaning** moved (the rule of the third review):
same-named helpers that mean something else in each file (a window's size, a bench, a `press` of
a named key alone, `PRIMARY` with or without other keys) stay where they are. As in `playback`,
the module allows `dead_code`, because each test file is its own crate and uses only some
helpers.

The theme editor's `ThemeTexts::file_templates` existed so a test could check the theme files'
texts with values in the six languages, but no test called it: a translation that dropped
`$file` or `$count` from the import report would not have been caught. The test
`the_texts_exist_in_the_six_languages` of `crates/app/tests/theme.rs` now checks each of them
(every variable in place exactly once); with a wrong count injected it fails.

### Claude Code hooks

The project's `.claude/settings.json` configures three hooks (and the sandbox, see the last section):

- **PostToolUse on Edit/Write**: when Claude writes a `.rs` file, `rustfmt` formats it at once.
  The hook reads the file path from the JSON on its standard input:

```sh
FILE=$(jq -r '.tool_input.file_path // empty'); case "$FILE" in *.rs) rustfmt "$FILE" 2>/dev/null ;; esac; exit 0
```

- **UserPromptSubmit**: when a new turn starts, `scripts/turn-start.sh` takes a snapshot of the
  working tree and stores its git tree id in `.git/claude-turn-start-<session>`. The snapshot is
  made by `scripts/worktree-snapshot.sh` with a temporary copy of the index (`git add -A` into
  it, then `git write-tree`), so HEAD, branches, the real index and the stash are never touched.
- **Stop**: when Claude is about to end its turn, `scripts/check-docs-updated.sh` takes a new
  snapshot and compares it with the one from the start of the turn, so it sees exactly the files
  changed *in this turn*, including files committed during the turn. If any source changed
  (`.rs`, `.toml`, `.ftl` under `crates/` or `xtask/`; the root `Cargo.toml`, `deny.toml`,
  `clippy.toml`, `rustfmt.toml`, `.cargo/config.toml`; the CI workflows, `scripts/*.sh` and
  `.githooks/` — everything these documents explain, except `Cargo.lock` and `spikes/`) and `DOCUMENTAZIONE.md` or
  `DOCUMENTATION.md` was not touched, or the two have different structures, it answers
  `{"decision": "block", "reason": …}` and Claude has to fix it before finishing. A
  `stop_hook_active` flag prevents an endless loop. Without a snapshot it falls back to every
  change on the branch since `origin/main`; that was the original design, and the Phase 0 tests
  showed its flaw: once the documents had been touched anywhere on the branch, it never blocked
  again.

### The commit-msg hook

`.githooks/commit-msg` refuses any commit without a `User-visible: yes` or `User-visible: no`
trailer; with `yes` the commit must also change the sources of both guides (`docs/guide/it/` and
`docs/guide/en/`). Merge, revert and fixup commits are exempt; only the **subject** line decides
it, so a body line that starts with "Merge" does not switch the check off. The script runs in
strict mode (`set -euo pipefail`). An amend (`git commit --amend`) replaces HEAD, so its guide
edits may already be in HEAD and not staged again: git does not tell the hook it is amending, so
when the subject is the same as HEAD's the hook also compares the index with HEAD's parent.

Git only recognises trailers in the **last paragraph** of the message, so `User-visible` must be
in the same block as any other trailer:

```text
Add i18n infrastructure (step 9)

Longer explanation of the change.

User-visible: no
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
```

Git does not version `.git/config`, so every clone must run `cargo xtask setup` once to activate
the hook.

### Continuous integration

`.github/workflows/ci.yml` runs on every push to any branch, on demand (`workflow_dispatch`) and
**once a week on `main`**, on Monday at 06:00 UTC:

```yaml
schedule:
  - cron: "0 6 * * 1"
```

Why a weekly run if the code has not changed? Because the world around it changes: GitHub updates
its runner images, and the RustSec advisory database that `cargo deny` downloads gains new
entries. Without this run, a platform could turn red silently and we would only find out at the
next pull request. Two GitHub rules apply: the failure email goes to whoever last edited the
`cron` line, and scheduled runs are switched off after 60 days without activity in the repository
(GitHub sends an email first).

The jobs:

- **check**, on `ubuntu-latest`, `windows-latest` and `macos-latest`: installs Rust 1.99.1 (the
  same version as `rust-version`), restores the build cache, installs prebuilt `cargo-nextest` and
  `cargo-deny`, and runs `cargo xtask check`. The three platforms run independently
  (`fail-fast: false`), so a Windows failure does not hide a macOS one;
- **guides**, on Linux: installs Typst 0.15.1, runs `cargo xtask guides` (which builds
  `orchestra-app` and renders the screenshots first) and uploads `GUIDA.pdf` and `GUIDE.pdf` as the
  `user-guides` artifact and the PNG files as the `screenshots` artifact, both kept for 30 days;
- **bench-shard**, on Linux, four jobs in parallel (ADR-0069): each installs Valgrind (`apt-get`)
  and the prebuilt `gungraun-runner` of the pinned version, runs `cargo xtask bench --shard <n>/4`
  and uploads the numbers (with one `summary.json` per benchmark) as the `benchmarks-<n>` artifact.
  On every branch except `main` it adds `--compare origin/main`, the regression gate of ADR-0017
  (with the whole git history, `fetch-depth: 0`, because the merge base must be available), and
  skips the measurement if the same code already passed;
- **bench**, the required check: waits for the four shards, writes their numbers into the run's
  summary page (only the comparison, when there is one) and passes only if all of them succeeded.
  It runs even when a shard fails (`if: always()`), because GitHub would count a skipped required
  check as passed. On Windows and macOS the **check** job runs `cargo xtask bench` too, which there only compiles
  the benchmarks.

Every job has a `timeout-minutes` (check 45, guides 30, bench-shard 60, bench 10): without one,
GitHub waits six hours before stopping a job that hangs (a test stuck in a loop, a runner that stops
answering). The values are a few times the longest normal run (about 10 minutes for a cold Windows
check, 21 to 30 for a benchmark shard), so a slow runner still finishes and a stuck one is stopped early.

Only the standard GitHub-hosted runners are used: they are free for public repositories, while
larger runners are billed even there. Every third-party action is pinned to a full commit hash,
with the tag in a comment, because a tag can be moved by whoever controls the action's repository:

```yaml
- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
```

The workflow only has read access to the repository, and a newer push to the same branch cancels
the older run. The event name is part of the cancellation group
(`ci-${{ github.ref }}-${{ github.event_name }}`), so a merge into `main` and the weekly run never
cancel each other.

## The user guides

The user guides are written in Typst. `docs/guide/template.typ` defines the whole look once: an
ink-blue cover with the Orchestra logo in white, running headers, chapter openings
with a large brass number, code blocks, "note"/"tip"/"warning" boxes and a `screenshot` helper
that frames an image and adds a caption. The two guides only import it:

```typ
#import "/docs/guide/template.typ": guide

#show: guide.with(
  title: "Orchestra",
  // subtitle, edition, lang: set by each guide in its own language
)

#include "chapters/01-introduction.typ"
#include "chapters/02-first-piece.typ"
#include "chapters/03-reading-and-selecting.typ"
#include "chapters/04-writing-music.typ"
#include "chapters/05-projects-and-files.typ"
#include "chapters/06-preferences.typ"
```

`docs/guide/it/` and `docs/guide/en/` contain the same files with the same chapters. Screenshots
are generated headless by the application (`cargo xtask screenshots`, ADR-0041), in English and in
Studio's dark theme, shared by both guides and included as `/dist/screenshots/<name>.png` through `screenshot(path, caption, width: …)`
(a frame, a caption, and a width below the page's for the 640-pixel scenes, so a dialog is not
drawn larger than a window). The `screenshot-placeholder` of the first editions was removed in
F2.15, when every chapter got its pictures; a picture that does not exist stops Typst, so the CI's
guides job checks them. Typst's own words ("Figure", "Contents") follow the `lang`
setting, so the template contains no text in any language.

**The chapters** (F2.24a). Until then everything but the Preferences was in one chapter of 10 000 words. Now chapter 1 is the
program and its window, 3 reading and selecting, 4 writing, 5 projects and files, 6 the Preferences. The texts that had
grown old (a preview "without a view of the score") were corrected, and the guide says what cannot be written yet.

**The first piece** (chapter 2) leads the reader through four bars for piano, key by key. Such instructions go wrong in
silence when the program changes, so the keys are typed for real by `crates/app/src/screenshots/first_piece.rs`:

```rust
const MELODY: &[(char, Modifiers)] = &[
    ('n', PLAIN),
    ('g', PLAIN),
    // …
];
```

One list for each stage (the melody, the second voice, the left hand, the expression), typed into the main window from an
empty project: the same lists make the chapter's three pictures and are checked by two tests, which read the music written
in the document and undo and redo it all. Where the chapter says "click", the scenes use the keys that select the same
thing. Change the chapter and the lists together.

`cargo xtask guides` renders the screenshots, then compiles both PDFs into `dist/` with `--ignore-system-fonts`, so only the
fonts in `assets/fonts/` are used and the output is identical on every machine. The PDFs are never
committed; CI publishes them as artifacts.

### The logo and the themes

`assets/logo/orchestra-logo.svg` is the only logo of Orchestra (ADR-0014): its shape never
changes, only its colour. The owner's original drawing kept the wordmark as live text in the
Alte Haas Grotesk font, which would be replaced by another font on any machine without it, so the
repository version was made from the owner's own PDF export with `pdftocairo -svg`, which turns
the glyphs into outlines; rendered at 1000 × 1000 px it differs from the original in 0 pixels.
Everything in the file is filled with one colour, `#000000`, and recolouring means replacing that
string before rendering. The guide template does exactly this:

```typ
#let logo(colour, width: 100%) = {
  let svg = read("/assets/logo/orchestra-logo.svg").replace("#000000", colour.to-hex())
  image(bytes(svg), format: "svg", width: width)
}
```

The same ADR fixes that the program has a light and a dark theme from its first widget: widgets
and renderers never use literal colours, only semantic tokens of the active theme; the default
follows the operating system, and the score can either follow the theme or stay on white paper.

Unlike the code, the logo is **not** under the GPL: all rights reserved (owner's decision). The
repository README says so, and the logo lives only in `assets/logo/` so that a distribution that
requires fully free artwork can replace it without touching the code.

### Bundled fonts

`assets/fonts/` holds four families, all under the SIL Open Font License 1.1 (verified through the
GitHub API, recorded with versions and sources in `assets/fonts/README.md`): Source Serif 4 for
body text, Inter for headings, JetBrains Mono for code, and Bravura (with Bravura Text), the
reference font of the SMuFL music-font standard, which the notation engine will also use.

## Evaluation spikes

`spikes/` is a separate Cargo workspace with time-boxed prototypes: those of Phase 0, Step 13 and
the model storage prototype of step F1.06. It is excluded from the main workspace
(`exclude = ["spikes"]` in the root `Cargo.toml`), never built by `cargo xtask check` or CI, and
never shipped: its job was to measure and decide. The decisions and all the numbers are in
ADR-0011, ADR-0012 and ADR-0022 (with `spikes/model/ANALYSIS.md`); this section explains how to run
the spikes again.

### The GUI spike

`spikes/scene` is the common test scene: exactly 2000 SMuFL glyphs from Bravura on 10 staves, a
menu bar, one sentence per interface language in Inter, and a deterministic path of 120 views that
scroll and zoom. Four candidates (`gui-own`, `gui-iced`, `gui-egui`, `gui-slint`) drew it in a
`headless` mode (PNG without any window) and a `bench` mode (frame times on the CPU).

The four candidates were removed by the fourth codebase review (2026-12-01, C5, approved by the
owner): ADR-0012 decided long ago, no document cited them by path, and `spikes/Cargo.toml` itself
says to throw the code away after the decision. They are still in the history, for instance at
the tag `pre-refactor-2026-12-01`:

```sh
git show pre-refactor-2026-12-01:spikes/gui-own/src/render.rs
```

`spikes/scene` stays, because ADR-0012 and ADR-0039 cite it. Two lessons are worth keeping.
First, music glyphs must be drawn as cached outlines, never as "text" shaped every frame: in iced
that alone made frames go from 243 ms to 29 ms. Second, every toolkit needed our own score
renderer anyway (egui cannot fill concave shapes, Slint has no canvas), which is part of why
ADR-0012 chose no toolkit at all. `gui-own/src/render.rs` was the tiny-skia renderer the decision
built on: glyph outlines parsed once, cached per character, and only transformed and filled at
draw time.

### The plugin hosting spike

`spikes/plugin-host` is one executable with three roles: `scan`, `host` and `bridge`. The host
starts one bridge process per plugin, shares a memory-mapped file with it for the audio, and
triggers each block with one byte on the bridge's stdin; the bridge answers with one byte on a
private copy of its stdout (plugins print on stdout, so fd 1 is redirected to stderr). The host
measures the round trip, kills the bridge in the middle of the stream, checks that it survives and
restarts it. A `gui` mode opens the plugin editor in a separate X11 window owned by the bridge.

```sh
cd spikes
./target/release/plugin-host scan
./target/release/plugin-host host lv2 "Compressor Stereo"
./target/release/plugin-host gui vst3 "ZL Equalizer 2" 60
```

The spike used truce-rack inside the bridge; ADR-0011 decided to write our own host layer on the
same low-level bindings instead, keeping the bridge architecture that the measurements validated.

### The model storage spike

`spikes/model` (step F1.06) compares three ways to store the events of a voice, with the real
`core-time` types: P1, one vector per voice sorted by absolute position; P2, one chunk per bar
with offsets relative to the bar, bars named by index; P3, the same chunks keyed by stable bar IDs
behind `Arc`. `src/lib.rs` generates two deterministic scores (100 bars × 10 staves, 8 690 notes;
1 000 bars × 30 staves, 255 776 notes) and the meter map edits, `tests/agree.rs` checks that the
three hold the same music after every operation, `benches/model.rs` counts instructions and
`src/bin/report.rs` measures memory, allocations and wall-clock times:

```sh
cd spikes
cargo test --release -p model
GUNGRAUN_ENVS=TMPDIR cargo bench -p model
cargo run --release -p model --bin report
```

The `spikes` workspace strips release binaries, so its `[profile.bench]` keeps symbols: Callgrind
finds the measured function by name, and without symbols every count is 0. The numbers and the
choice of P3 are in `spikes/model/ANALYSIS.md` and ADR-0022.

### The file format spike

`spikes/fileformat` (step F1.15) measures candidate encodings of the project file on the real
normal and heavy scores of `core-model`'s tests: it used their generator
(`crates/core-model/tests/common/score.rs`, included with `#[path]`; since F1.16 it depends on the
plain preset of `orchestra-test-scores`, same output), reads the voice contents through the
model's public API into a file schema of plain structs with serde derives, and writes them as JSON
(structured, compact and pretty-printed), RON and postcard, with and without deflate. For each it
prints the size, the native time to write, to read back into the typed schema and to read through
`serde_json::Value` (the path of a file being migrated):

```sh
cd spikes
cargo run --release -p fileformat
```

The numbers and the findings (RON's generic tree cannot read enums back, postcard is not
self-describing) are in `spikes/fileformat/RESULTS.md` and ADR-0029.

### The UI building blocks spike

`spikes/gui-blocks` (step F2.01) links every building block of ADR-0012 into one binary, before
any of them enters the workspace: `winit`, `softbuffer`, `tiny-skia`, `skrifa`, `harfrust`,
`accesskit` with `accesskit_winit`, `rfd`, and `muda` on macOS. It does just enough with each one
that the linker keeps it. It shapes a line of text in Inter with harfrust and draws the outlines
that skrifa reads, and does the same for a few Bravura glyphs:

```rust
let shaper = ShaperFont::new(font);
let mut buffer = Buffer::new();
buffer.push_str(text);
buffer.guess_segment_properties();
harfrust::shape(&shaper, &mut buffer, ShapeOptions::new()).expect("shaping failed");
let scaler = ScalerFont::unhinted(font.clone(), Some(ppem));
```

The same `skrifa::Font` feeds both the shaper and the scaler, which is why ADR-0036 keeps skrifa
and drops ttf-parser. The `headless` mode writes the picture to a PNG. The `window` mode shows it
with winit and softbuffer, publishes a two-node AccessKit tree and opens the native file dialog
on `O`. Cargo features (`a11y`, `dialogs`, `csd`, `dialogs-ashpd`) leave blocks out, so the cost
of each one can be measured:

```sh
cd spikes
cargo build --release -p gui-blocks
./target/release/gui-blocks headless out/blocks.png
./target/release/gui-blocks window
cargo build --release -p gui-blocks --no-default-features --features dialogs,csd
```

The sizes, the crate counts per platform, the build times, the libraries loaded at run time and
the duplicate versions that `cargo deny` reports are in `spikes/gui-blocks/RESULTS.md`. The
choices built on them are in ADR-0036. The libraries are recorded in `docs/native-deps.md`.
For step F2.02b the spike gained a `theme` mode and three features, one per candidate for reading
the system's light/dark preference: `theme-zbus` (our own code on `zbus`), `theme-darklight` and
`theme-mundy`. `gui-blocks theme` prints the preference, then every change. The figures are in
the same `RESULTS.md`, the choice in ADR-0038.

### The GPU renderer spike

`spikes/gpu-render` (step F2.06) answers one question before any GPU code enters the workspace:
is a GPU renderer worth its cost, and which one? It draws the reference scene of F2.03 (10 staves
× 20 measures at 1920 × 1080, plus a widget panel with a shadow) with four renderers: our own
`CpuRenderer` on `tiny-skia` (with segments and damage, exactly as the product uses it),
`vello_cpu` (on one thread and on several), `vello` on `wgpu` 30 (compute shaders on the GPU) and
`vello_hybrid` on `wgpu` 29 (strips on the CPU, filling on the GPU). The scene is described once
as a list of plain operations, so every renderer draws exactly the same thing:

```rust
pub enum Op {
    Rect(Rect, ColorToken),
    RoundRect(Rect, f64, ColorToken),
    StrokeRoundRect(Rect, f64, f64, ColorToken),
    Ellipse { cx: f64, cy: f64, a: f64, b: f64, color: ColorToken },
    Shadow(Rect, f64, f64, ColorToken),
}
```

`gpu-render bench` measures, for each renderer in a fresh process, the start-up (opening the GPU,
compiling the shaders, the first frame), memory, and three cases of 300 frames: the whole frame,
one note moving, and scrolling with zoom, at 1920 × 1080 and, with `--scale 2`, at 3840 × 2160 (a 4K screen). It writes a PNG per renderer, to check that they all
draw the same picture. `vello` and `vello_hybrid` need two different major versions of `wgpu`, so
`run.sh` builds three variants of the binary and runs them all; `gpu-render window` opens a
window that scrolls continuously, to judge smoothness by eye:

```sh
cd spikes
./gpu-render/run.sh 300
out/gpu-render/bin/gpu-render-gpu window vello
out/gpu-render/bin/gpu-render-hybrid window hybrid
```

The GPU numbers must be taken outside the Claude Code sandbox, which has no GPU (there wgpu falls
back to a software driver; the report prints the adapter's name). The figures are in
`spikes/gpu-render/RESULTS.md`. The decision is ADR-0042: no GPU for now (at 1080p it was not
faster than the best CPU renderer, and it costs start-up time, memory, crates and binary size).
Its choice of `vello_cpu` was reverted by ADR-0043: the spike's `tiny-skia` figures included a
shadow recomputed at every frame, and without it `tiny-skia` was as fast (see the correction in
`RESULTS.md`).

### The engraving spike

`spikes/engraving` (step F2.16) prototypes the engraving pipeline before `notation-layout` is
written: the four stages of ADR-0056 on the real model, with their caches and their incremental
update from the real `ChangeSet`. The engraving itself is fake where it does not change the shape
of the cost (constant glyph widths, straight beams) and real where it does (every event and note
is read from the model, accidentals follow the bar's state, spacing follows Gourlay's springs,
breaking solves for real forces). The heart of it is `Engraver::apply`, which turns a `ChangeSet`
into the cells, columns and systems to recompute; a cell is recomputed when it was edited or when
the context it reads (clef, key, bar length, accidentals carried by ties) changed:

```rust
let needs = forced || {
    let ctx = context_of(doc, &self.staves[s], BarIndex::new(b as u32), previous);
    self.cells.get(&key).is_none_or(|c| c.ctx_in != ctx)
};
```

Three ways to run it:

```sh
cd spikes
cargo test --release -p engraving                     # the oracle: incremental = from scratch
cargo run --release -p engraving --bin measure        # times, memory, what each edit recomputed
GUNGRAUN_ENVS=TMPDIR cargo bench -p engraving         # instruction counts (Callgrind)
```

`tests/oracle.rs` runs a sequence of edits and undos and, after each one, compares every cache
with a fresh engraving of the edited document, bit for bit. Inside the Claude Code sandbox
Valgrind cannot write to `/tmp`: `GUNGRAUN_ENVS=TMPDIR` passes the sandbox's temporary directory
through Gungraun, which otherwise clears the environment (`cargo xtask bench` does the same). The
analysis, the sources and all the numbers are in `spikes/engraving/ANALYSIS.md`; the decision is
ADR-0056.

## Lessons from Phase 0

Things that are not obvious and cost time when you meet them for the first time:

- **The Claude Code sandbox** filters network traffic through an HTTP proxy. SSH (`git push` on
  port 22) and the `gh` token in the system keyring (reached through D-Bus) do not work inside it,
  so `git push`, `git fetch`, `git pull`, `git ls-remote` and `gh` are listed in
  `sandbox.excludedCommands`. That applies only to a command run *on its own*: `cd … && git push`
  stays sandboxed and fails.
- Inside the sandbox `~/.cargo`, `~/.rustup` and `.git/config` are read-only. New dependencies are
  downloaded with `cargo fetch` (run on its own, it is in `sandbox.excludedCommands`; after it,
  builds work with `--offline`),
  toolchain updates are done by the owner with `rustup update stable`, and `cargo xtask setup` runs
  outside the sandbox.
- CI caches `target/` with rust-cache, which prunes files it does not recognise as build output:
  the cargo-deny database we keep in `target/advisory-dbs` came back empty on the second run and
  `cargo deny` failed with "failed to load any advisories". The workflow now deletes that folder
  before `cargo xtask check`.
- `gh` inside a pipeline (`gh … | grep`) runs inside the sandbox, without its token: GitHub then
  answers as an anonymous user (60 requests per hour, no access to job logs). Run `gh` on its own.
- Commit trailers must be in the last paragraph of the message (see the commit-msg hook).
- `rustfmt` on a single file fails if that file declares a `mod` whose file does not exist yet,
  so the formatting hook silently skips it: write module files before the `mod` line that uses
  them, or run `cargo fmt --all` afterwards (`cargo xtask check` catches it anyway).
- Wikipedia's interlanguage links are a good start for terminology, but they can mislead: English
  "Bar (music)" links to Spanish "Barra de compás", which is the *barline*; the measure is
  *compás*. Software UI catalogs (MuseScore, Ardour) are better evidence of what users actually
  read.
- In Typst a single `*` is bold and `_` is italic; `**text**` produces an empty bold and a warning.
