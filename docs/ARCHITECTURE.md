# Architecture

This document is the **map of the workspace**: which crates exist, what each one is responsible
for, and which crate may depend on which. The *why* behind the big choices lives in the ADRs
(`docs/adr/`); the detailed, file-by-file explanation lives in `DOCUMENTATION.md` /
`DOCUMENTAZIONE.md`. Keep this file short and current: update it in the same commit that adds,
removes or re-wires a crate.

## Guiding principle

There is **one project document** (`orchestra-core-model`). Notation, DAW and video are views
(projections) of it; every change is a command on the model, with one undo/redo history
(ADR-0003). Musical time is exact and rational, with a single tempo map (ADR-0005).

## Crates

| Directory | Package | Responsibility |
|---|---|---|
| `crates/invariant` | `orchestra-invariant` | Fallbacks for what cannot fail while the program is correct, loud in debug builds (`convert_or`, `some_or`, `ok_or_bug`); no dependency, usable by every crate |
| `crates/core-time` | `orchestra-core-time` | Rational musical time, tempo/meter map, conversions to seconds, samples, video frames |
| `crates/core-model` | `orchestra-core-model` | The single document: tracks, two-layer notes, form (repeats/jumps), commands (including the DAW move with its tolerance threshold, ADR-0028), undo/redo |
| `crates/text` | `orchestra-text` | Bundled fonts, shaping, line breaking, measuring, glyph outlines (ADR-0044); no rasterising, which is `ui`'s |
| `crates/playback` | `orchestra-playback` | Written intent → performance; unrolled timeline; inline and pass-specific offsets applied |
| `crates/notation-layout` | `orchestra-notation-layout` | Incremental engraving into positioned glyphs (no drawing) |
| `crates/plugin-host` | `orchestra-plugin-host` | Our `PluginHost` interface; out-of-process CLAP/VST3/LV2 (+AU) |
| `crates/audio-engine` | `orchestra-audio-engine` | Real-time graph, mixing, device backends behind traits, null/offline backend |
| `crates/io` | `orchestra-io` | Project file and settings file (versioned + migrations), MIDI, MusicXML |
| `crates/i18n` | `orchestra-i18n` | Fluent catalogs for 6 languages, parity tests |
| `crates/ui` | `orchestra-ui` | Our own UI layer (ADR-0012), light/dark themes (ADR-0014), notation/DAW/video views, input → commands, headless screenshots; its widgets follow ADR-0045 (tree, layout, events) and ADR-0046 (value controls: wheel, double click, fine adjustment) |
| `crates/video` | `orchestra-video` | Video tracks (last phase; empty for now) |
| `crates/app` | `orchestra-app` (binaries `orchestra` and the developer tool `orchestra-screenshots`, ADR-0041) | Wiring only; the views shared by both binaries; the screenshot scene catalogue |
| `crates/test-support` | `orchestra-test-support` | Test-only helpers: per-thread allocation-counting global allocator (ADR-0016), `TempDir` (a fresh folder per test, removed when dropped); `[dev-dependencies]` only |
| `crates/test-scores` | `orchestra-test-scores` | Test-only deterministic generators of the reference scores (ADR-0031); `[dev-dependencies]` only |
| `xtask` | `xtask` | Automation: `cargo xtask check/guides/screenshots/bench/timings/setup` |
| `spikes/` (separate workspace) | — | Time-boxed evaluation prototypes; never part of release builds |

## Dependency rules ("only downwards")

```
                app
       ┌─────────┼──────────────┬──────────┐
       ui     audio-engine      io     (all others)
   ┌──┬┴──┬───┐   │    └── plugin-host
   │  │   │   i18n│            │
   │  │ notation-layout        │
   │  playback ◄───────────────┘ (audio-engine reads playback output;
   │  │                             io reads it too, for the MIDI export: ADR-0032)
   │  │
 video core-model
   │  │
   core-time

   text (bottom crate, no internal dependency, ADR-0044: used by `ui` since step F2.07b part 2,
         and by `notation-layout` from phase F2B, which gains the permission below when it does)
```

Allowed internal dependencies, exhaustively. The table says what a crate **may** depend on; its
`[dependencies]` section declares only what its code already uses (fourth codebase review, C6:
a crate declared but unused only made the crate rebuild whenever that one changed), and gains the
next one in the step that first uses it. A future `cargo xtask check` step may verify that every
declared dependency is allowed here:

| Crate | May depend on |
|---|---|
| invariant | — (the very bottom: every crate may use it) |
| core-time | invariant |
| core-model | invariant, core-time |
| text | invariant (external: `skrifa`, `harfrust`, `icu_segmenter`, ADR-0044) |
| playback | invariant, core-time, core-model |
| notation-layout | invariant, core-time, core-model, text (ADR-0044; declared only when its code needs it, ADR-0056 EG12) |
| plugin-host | core-time |
| audio-engine | core-time, playback, plugin-host |
| io | invariant, core-time, core-model, playback (the played notes of the MIDI export, ADR-0032 E11) (external: `serde`, `serde_json`, ADR-0029) |
| i18n | — |
| video | core-time |
| ui | invariant, core-time, core-model, playback, notation-layout, i18n, video, text (ADR-0044) |
| app | everything |
| test-support | — (and it may be used by any crate, but **only** in `[dev-dependencies]`: ADR-0016 §6, checked by `cargo xtask check`) |
| test-scores | core-time, core-model (and it may be used by any crate, but **only** in `[dev-dependencies]` and not by the unit tests of the two crates it depends on: ADR-0031 §2–§3, checked by `cargo xtask check`) |

Notable consequences:

- `core-model` never depends on views, layout, audio or files: it can be tested in isolation.
- `io` reads `playback` only to write what is played (the MIDI export, ADR-0032): an import
  still goes through the model's commands, never through `playback`.
- `audio-engine` does not see `core-model`: the audio thread receives pre-computed event buffers
  from `playback`, never live model data.
- `ui` does not see `audio-engine` or `plugin-host`: transport control goes through `app` wiring
  (exact mechanism decided in Phase 3).

## Unsafe code

`#![forbid(unsafe_code)]` in every crate except `audio-engine`, `plugin-host` and `io` (FFI,
lock-free primitives, shared memory) and the test-only `test-support` (its `GlobalAlloc`
implementation is `unsafe` by definition, ADR-0016 §6). In those four, every `unsafe` block has a
`// SAFETY:` comment (`clippy::undocumented_unsafe_blocks = "deny"`).

## Platform-specific code

Only inside `platform/` modules behind traits, in the crate that needs it (ADR-0006).
