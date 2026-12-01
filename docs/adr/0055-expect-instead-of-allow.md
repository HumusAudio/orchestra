# ADR-0055 — Silencing a lint: `#[expect]`, never `#[allow]`

- **Status:** Accepted (owner, 2026-12-01: point B1 of the fifth codebase review, option (a),
  approved as proposed).
- **Date:** 2026-12-01
- **Builds on:** SCALETTA F0.16, decision D01 (the workspace's lints and
  `allow_attributes_without_reason`), CLAUDE.md §4 (every choice explained).
- **Amends:** nothing; it adds one lint to the workspace table of `Cargo.toml` and to `xtask`'s.

## Context

The workspace denies many lints (pedantic, a selection of `restriction`, the hard rules of
CLAUDE.md §4). Where a lint is wrong for a piece of code, the code silences it locally with a
reason. Until this ADR the tool was `#[allow(lint, reason = "...")]`.

`allow` has one weakness: it never says when it has become useless. The code around it changes
(a function is shortened, a struct loses two flags, a cast disappears, a test file stops
indexing), the lint no longer fires, and the attribute stays, now silencing nothing and
explaining a problem that no longer exists. The fifth codebase review (2026-12-01) turned every
`allow` of the workspace into `expect` for a moment and asked the compiler: **128 of 352** were
silencing nothing (29 in library code, 68 in tests, 31 in benchmarks). Nobody could have found
them by reading.

Rust 1.81 stabilised `#[expect(lint, reason = "...")]`: it silences the lint exactly as `allow`
does, and in addition reports `unfulfilled_lint_expectations` when the lint does **not** fire. With
`-D warnings` (our `cargo xtask check` and CI) that is an error. Clippy's `allow_attributes`
(restriction group) reports every outer `#[allow]`.

## Decision

**E1 — `expect`, not `allow`.** A lint is silenced with `#[expect(lint, reason = "...")]` (or
`#![expect(...)]` for a whole module). The reason stays mandatory
(`allow_attributes_without_reason`, D01). A silencing that becomes useless now breaks the build
at once, in the commit that made it useless, where its author can see why.

**E2 — Enforced.** `clippy::allow_attributes = "deny"` in the workspace's lint table and in
`xtask`'s (which does not inherit it).

**E3 — Code compiled differently per platform or for tests.** `expect` is checked in each
compilation, so a lint that fires only on some platforms, or only outside the tests, is silenced
with `#[cfg_attr(<where it fires>, expect(lint, reason = "..."))]`, for example
`cfg_attr(all(not(target_os = "macos"), not(test)), expect(dead_code, ...))` for code that only
the macOS host and the tests read. The CI on the three systems checks every such condition.

**E4 — The one place for `allow`: modules shared by several test crates.** A `tests/common`
module is compiled once into each test file that includes it, and each uses only some of its
helpers: `dead_code` fires in some of those crates and not in others, so `expect` would fail
wherever a file happens to use every helper. Those modules keep
`#![allow(dead_code, reason = "...")]`, with a comment pointing here. Clippy's
`allow_attributes` does not report inner attributes (`#![allow]`), only outer ones, so this needs
no further exception.

## Consequences

- The 128 useless silencings found by the review are removed; the 224 others become `expect`.
- Every future change that makes a silencing useless fails `cargo xtask check` and must remove
  it in the same commit: the list of silenced lints stays true.
- Limitation: inner `#![allow]` is not checked by clippy (E4). Outside the shared test modules it
  is still forbidden by this ADR, and a reviewer catches it; an automatic check (a line of
  `cargo xtask check`) can be added if one ever slips in.
- The CI's Windows and macOS jobs are where a platform-specific `expect` is first checked: a
  red job there means a condition of E3 is wrong, never that `expect` is.

## Alternatives considered

- **Only remove the 128 (option (b) of the review).** Cheaper today, but the same pile would grow
  again unseen; rejected by the owner in favour of (a).
- **A periodic script that turns `allow` into `expect` and back.** What the review did by hand;
  it finds the useless ones only when someone runs it. `expect` finds them on every build.
