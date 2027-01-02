# Architecture Decision Records

Each ADR records one decision: context, decision, rejected alternatives, consequences, status.
Statuses: **Proposed** (under discussion), **Accepted** (binding: never contradict it — propose a
new ADR that supersedes it instead), **Superseded** (replaced; links to its successor).

New ADRs: `docs/adr/NNNN-short-title.md`, next free number, same structure.

| # | Title | Status |
|---|---|---|
| [0001](0001-rust-and-native-dependencies.md) | Rust as the implementation language; native dependencies policy | Accepted |
| [0002](0002-license-and-dependency-licenses.md) | GPL-3.0-or-later; dependency licenses; AI-generated code | Accepted |
| [0003](0003-single-document-two-views.md) | One document, two views, video as a track; commands and undo | Accepted |
| [0004](0004-two-layer-note-model.md) | Two-layer note model; tolerance threshold; unrolled timeline | Accepted |
| [0005](0005-time-representation.md) | Exact rational time, one tempo map, derived samples and frames | Accepted |
| [0006](0006-cross-platform-policy.md) | Cross-platform policy | Accepted |
| [0007](0007-performance-policy.md) | Performance policy: reference hardware, budgets, real-time rules | Accepted (measured in milliseconds, F2.23a) |
| [0008](0008-internationalisation.md) | Internationalisation: six languages, Fluent, glossary, parity | Accepted |
| [0009](0009-documentation-system.md) | Documentation system: four documents, parity, trailers, Typst | Accepted |
| [0010](0010-project-file-format.md) | Project file format: versioned with migrations | Accepted (policy; format in ADR-0029) |
| [0011](0011-plugin-hosting.md) | Plugin hosting: own host layer, one process per plugin | Accepted |
| [0012](0012-gui-toolkit.md) | GUI: no toolkit, own interface on low-level building blocks | Accepted |
| [0013](0013-github-hosting-and-workflow.md) | GitHub hosting, protected `main`, PR workflow | Accepted |
| [0014](0014-visual-identity-logo-and-themes.md) | Visual identity: one logo, light and dark themes | Accepted (§4's first sentence superseded by ADR-0062) |
| [0015](0015-rational-type.md) | The rational type: own `i64` fraction, exact `i128` intermediates, typed overflow | Accepted |
| [0016](0016-test-and-benchmark-tools.md) | Test and benchmark tools: Gungraun, proptest, own allocation counter | Accepted |
| [0017](0017-benchmark-regression-gate.md) | Benchmark regression gate: same-job comparison with the merge base, +5% instructions | Accepted |
| [0018](0018-meter-map-and-time-domain-types.md) | Meter map and time domain types: `Position`/`Duration`, meters, irregular and free bars | Accepted (precisions: an uncounted pickup, F2.22b3; the sign of a time signature, F2.22b4) |
| [0019](0019-beat-grouping.md) | Beat grouping: how a bar is counted, separate from how its meter is written | Accepted |
| [0020](0020-tempo-map.md) | Tempo map: gradual changes linear in time, exact boundaries, exact sample rounding | Accepted |
| [0021](0021-tempo-map-time-grid.md) | Tempo map: boundary times on a fixed grid, rounded positions inside gradual changes | Accepted |
| [0022](0022-model-architecture.md) | Model architecture: stable IDs, bar-relative events in per-bar chunks, voices per instrument | Accepted (precision: `MAX_BARS`, seventh review) |
| [0023](0023-pitch-spelling-intervals-keys.md) | Pitch with spelling, intervals, key signatures, transposition | Accepted |
| [0024](0024-voice-content.md) | What a voice contains: events, note values, tuplets, ties, grace notes, markings, offsets | Accepted (precisions §14: ottava lines, F2.19c2a; §15: expressions are free-text dynamics, F2.19d2) |
| [0025](0025-form.md) | The form: repeats, voltas, jumps, bar repeats and pass-specific playing | Accepted |
| [0026](0026-commands-undo-notifications.md) | Commands, one undo history, fine-grained change notifications | Accepted (precisions §12, F2.12a5b; §13, F2.19c2a; §14, F2.20a2b1; §15, F2.20a3b; §16, F2.22c2a; §17, F2.22c2b; §18, F2.22c2c1; §19, F2.22e1) |
| [0027](0027-playback-rules-v0.md) | Playback rules v0: from the written intent to the played notes | Accepted (precision §16, 2026-11-23; §17, F2.12a4b2) |
| [0028](0028-daw-move-tolerance-threshold.md) | Moving a note from the DAW side: tolerance threshold, performance-only edits, pass offsets | Accepted |
| [0029](0029-project-file-format-v1.md) | Project file format v1: plain JSON, a schema of its own, strict loading | Accepted (precisions: version 2, F2.19c2a; version 3, F2.20a2b1; version 4, F2.20a3b; version 5, F2.20b1; version 6, F2.22c2b; version 7, F2.22e1; version 8, F2.22e3a; version 9, F2.22b4) |
| [0030](0030-macos-ci-not-blocking-merges.md) | macOS CI no longer blocks merges; it still decides when work is done | Accepted |
| [0031](0031-test-scores-crate.md) | A test-only crate for the reference scores | Accepted |
| [0032](0032-midi-file-export-v0.md) | MIDI file export v0: Standard MIDI File 1.0, written by us | Accepted (E9 amended by ADR-0033) |
| [0033](0033-midi-half-way-key.md) | One rule for a pitch half way between two MIDI keys: the lower key | Accepted |
| [0034](0034-public-api-policy.md) | Public API of the library crates: one path per item, exhaustive errors | Accepted |
| [0035](0035-release-build-profile.md) | Release build profile: one codegen unit per crate | Accepted (precision F2.12b3b: the development profile) |
| [0036](0036-ui-building-blocks.md) | UI building blocks: versions, features, native libraries (amends ADR-0012) | Accepted |
| [0037](0037-themes-tokens-and-customisation.md) | Themes: tokens, ten built-in pairs, user customisation (amends ADR-0014) | Accepted (precisions F2.12b1, F2.12b2a, F2.12b3, F2.21a1; F2.21a1 amended by ADR-0062) |
| [0038](0038-system-theme-detection.md) | Reading the system light/dark preference: our portal code on Linux, winit elsewhere | Accepted |
| [0039](0039-drawing-abstraction.md) | The drawing abstraction: a segmented display list of themed commands | Accepted (precisions F2.11c, F2.12b3a) |
| [0040](0040-window-and-event-loop.md) | The window and the event loop: on-demand frames, our own input events | Accepted (precisions F2.09e, F2.10b2, F2.10c1, F2.10c2, F2.11d1, F2.12a4a, F2.12a5b, F2.12b1) |
| [0041](0041-headless-screenshots.md) | Headless screenshots: a scene catalogue, rendered by the app, never committed (amends ADR-0014 §7, ADR-0037 T10) | Accepted (precision F2.12b1) |
| [0042](0042-cpu-renderer-vello-cpu.md) | The interface renderer: `vello_cpu` behind our display list, no GPU for now (amends ADR-0039 D9, ADR-0036, ADR-0012) | Accepted; R1, R3, R5, R6 superseded by ADR-0043 |
| [0043](0043-keep-tiny-skia-cache-shadows.md) | Keep `tiny-skia`, cache shadows; `vello_cpu` is dropped (supersedes part of ADR-0042) | Accepted (precisions F2.09b2, F2.09d, F2.10b2) |
| [0044](0044-text-fonts-shaping-glyph-cache.md) | Text: bundled fonts, shaping, measuring and a glyph cache (amends ADR-0036 B1, ADR-0039 D4) | Accepted (precision F2.09f; TX3's list of faces superseded by ADR-0057) |
| [0045](0045-widget-architecture.md) | Widget architecture: a retained tree, our own layout, routed events, AccessKit per widget | Accepted (precisions F2.09a–f, F2.10b2, F2.10b3, F2.10c2, F2.12c1, F2.12b3a) |
| [0046](0046-value-control-conventions.md) | Value-control conventions: wheel, double click to the default, fine adjustment | Accepted (precisions F2.12a4b1) |
| [0047](0047-text-field.md) | The text field: byte offsets on graphemes, platform editing keys, a local undo, IME, the clipboard | Accepted (precisions F2.10b1, F2.10b2, F2.10b3, F2.10c1, F2.10c2) |
| [0048](0048-actions-shortcuts-menus-popups.md) | Actions, shortcuts, menus and popups: one registry, contexts, one menu model, a popup layer | Accepted (precisions F2.11c, F2.11d1, F2.11d2a, F2.11d2b, F2.11e1, F2.11e2, F2.12a4a, F2.12c1) |
| [0049](0049-own-title-bar.md) | Our own title bar, only where the system draws none | Accepted (precisions F2.11b2, F2.11b3, F2.12a5b) |
| [0050](0050-dialogs-settings-file-preferences.md) | Dialogs, the settings file and the Preferences: modal layers, a lenient versioned file, changes applied at once | Accepted (precisions F2.12a2; DG2 amended and precisions F2.12a3a; precisions F2.12a3b, F2.12a4a, F2.12a4b1, F2.12a4b2, F2.12a5a, F2.12a5b, F2.12c1, F2.12b1; the score's paper, settings version 3, F2.21c1) |
| [0051](0051-shortcut-files.md) | Shortcut files: the whole keyboard in a versioned file of its own | Accepted |
| [0052](0052-theme-files.md) | Theme files: one custom theme in a versioned file of its own | Accepted |
| [0053](0053-runtime-language.md) | The interface's language while the program runs: views rebuilt from the model, the system's languages read | Accepted |
| [0054](0054-project-worker-autosave-recovery.md) | Projects read and written on a worker thread, automatic saving, recovery after a crash | Accepted (precisions F2.14a, F2.14b1, F2.14b2; AT1 of the sixth codebase review) |
| [0055](0055-expect-instead-of-allow.md) | Silencing a lint: `#[expect]`, never `#[allow]` | Accepted |
| [0056](0056-engraving-architecture.md) | Engraving architecture: four cached stages, cells with early cutoff, lazy systems | Accepted (precision F2.17a; engraving rules v0, F2.18a; beams, F2.18c1; cutoff reach and beat layout per bar, F2.18b2b; chord marks, F2.19a1; tuplets, F2.19a2; grace notes, F2.19a3; ties, F2.19b1; slurs, F2.19b2; dynamics and hairpins, F2.19c1; ottava lines, F2.19c2b; the score's words, F2.19d1; voices on a staff, F2.20a1; staff coordinates in a row, F2.20a2a1; vertical spacing of a row, F2.20a2a2; instrument groups drawn, F2.20a2b2; the ink of a cell's columns, F2.20a3c; the index of drawn objects, F2.20a4; lazy systems, F2.21b; stem directions chosen, F2.22c2b; bars held on one system, F2.22g; C and the cut C, F2.22b4) |
| [0057](0057-score-text-face.md) | Score text: a bundled italic face, shaped by the engraver, one item per glyph (supersedes part of ADR-0044 TX3) | Accepted (precision: the upright face, F2.22e3a) |
| [0058](0058-instrument-groups.md) | Instrument groups: brackets and sub-brackets over consecutive tracks, file version 3 | Accepted (GR7 implemented in F2.22e1) |
| [0059](0059-engraving-choices-breaks.md) | Engraving choices in the document: forced system and page breaks, file version 4 | Accepted |
| [0060](0060-engraving-choices-spacing.md) | Engraving choices in the document: the spacing (global, per bar, per passage), file version 5 | Accepted (precision of SP8: the spacing in the engraving, F2.20b2) |
| [0061](0061-notation-view.md) | The notation view: pages and systems as widgets, zoom, scrolling | Accepted (precision F2.21b: lazy systems) |
| [0062](0062-score-paper.md) | The score's paper, chosen apart from the theme: light by default, settings version 3 (supersedes ADR-0014 §4's first sentence) | Accepted |
| [0063](0063-selection.md) | The selection: objects or a range of bars, by IDs, one per window | Accepted |
| [0064](0064-keyboard-selection.md) | The selection from the keyboard: fixed keys in the score, actions with modifiers, a focus seen only from the keyboard | Accepted |
| [0065](0065-reading-the-selection.md) | What the screen reader says about the selection: a live node, one sentence per change | Accepted |
| [0066](0066-step-input.md) | Step input: a caret, overwriting, rests written out, keys of MuseScore | Accepted (precisions J1–J12, K1–K8, L1–L8, M1–M12, P1–P10, T1–T8, U1–U10, V1–V10, Q1–Q10, R1–R10, W1–W8, AB1–AB10, AG1–AG10, AH1–AH14, AI1–AI8; L7 amended by W1; P5's range amended by T4, M10's menu by U9) |
| [0067](0067-engraving-choices-stems.md) | Engraving choices in the document: stem directions, file version 6 | Accepted |
| [0068](0068-instruments.md) | Instruments: their kind, adding and removing them, file version 7 | Accepted (precisions: F2.22e2; the names on the score, F2.22e3) |
| [0069](0069-parallel-benchmarks.md) | The benchmark gate in parallel shards, and no second measurement of the same code (refines ADR-0017 §1, §7) | Accepted |
| [0070](0070-cut-copy-paste.md) | Cut, copy and paste in the score: a fragment of music, pasted over what is there | Accepted (precisions: a paste starts at the start of the selection, F2C.01b; the clipboard, F2C.01c) |
