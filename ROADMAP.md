# Roadmap

Read this first at the start of every session (CLAUDE.md §0). It records **where we are**, **what
comes next** and **which decisions are still open**. Decisions themselves live in `docs/adr/`.

## Current status — Phase 2B written: notation (milestone M2B being checked)

**Summary (2027-01-01, F2.24).** Phase 2B, the notation, is written (F2.16–F2.24, ADR-0056–ADR-0069).
Orchestra shows a score on its pages and lets the user write it with the keyboard and the menus:

- **Engraving** (`notation-layout`, ADR-0056–ADR-0060): cells, columns with springs and rods, systems and
  pages, all incremental; several voices and staves, beams, tuplets, ties, slurs, grace notes, dynamics,
  hairpins, ottava lines, words, instrument names and brackets; only the systems in sight are placed.
- **Reading and selecting** (ADR-0061–ADR-0065): zoom, scrolling, light or dark paper, selection with the
  mouse and the keyboard, every note and sign said to a screen reader.
- **Writing** (ADR-0066–ADR-0068): instruments and their names, notes, chords, ties, four voices a staff,
  tuplets, stems, dynamics, hairpins, slurs, ottava lines, keys, meters and groupings, pickups, bar
  repeats, bars added and deleted, respelling, forced breaks; undo and redo of everything; a message when
  a command cannot run.
- **Speed** (ADR-0007, "Measurements"): the 100-bar reference score is within every budget, and scrolls at
  165 frames a second without a GPU on a machine weaker than the reference laptop. On the 1000-bar one
  some rare commands take up to half a second (accepted by the owner).
- **Guides**: six chapters in two languages, the second of which writes a first piece key by key.

**Milestone M2B:** on Linux the owner wrote, undid, saved and opened again the piece of the guide
(2027-01-01, all correct). Still to check: scrolling the reference score, and the same on Windows.

**Next: Phase 2C** (SCALETTA), the signs that are drawn and played but cannot be written yet: cut, copy
and paste in the score; articulations, ornaments and fermatas; clef changes; tempo marks; repeats, voltas
and jumps; grace notes; title and composer. Then Phase 3, the audio engine and the DAW view.

### Phase 2C, step by step

**F2C.01a started (2027-01-02, `feature/f2c-01a`):** cut, copy and paste in the score. The owner approved
AN1–AN14 of the analysis as recommended and the split into **a** (model), **b** (window) and **c** (the
system's clipboard) (SCALETTA v1.95). **ADR-0070 Accepted** on the same day, with its seven new details; one
line of CP5 was corrected to say what ADR-0026 R5 says of a slur that ends on a note cut in two.

**F2C.01a written (2027-01-02):** the model. `Fragment` (`core-model/src/fragment.rs`) is what Copy takes, a
passage or a range, without any ID; `Command::Paste` (`paste.rs`) writes it in one undo step. 18 tests; the
property test of note input draws random copies and pastes too. Found while writing: ties and slurs between
two staves of one instrument are dropped when those staves are pasted on two instruments; a paste that
leaves a silence no rest can write (bars of odd lengths, as 1/3) is refused. Merged (PR #207).

**F2C.01b written (2027-01-02, `feature/f2c-01b`):** the window. The owner approved AO1–AO9 of the analysis as
recommended, with a precision of ADR-0070 CP2: out of note input a paste starts at the **start** of the
selection. Cut, Copy and Paste work in the score, R (*Repeat selection*) writes the selection again after itself
(`app/src/window/clipboard.rs`); the music stays in the window's memory, also across projects. Both guides have the
section *Copying and pasting*. Found while writing: behind a dialog, with the focus on a button, Ctrl+Z reached
the score; it no longer does. Merged (PR #208), `main` green on the three platforms.

**F2C.01c written (2027-01-02, `feature/f2c-01c`):** the system's clipboard. The owner approved AP1–AP10 of the
analysis as recommended (precisions of ADR-0070 CP11; AP2 changes AO2: Paste is enabled whenever there is a staff).
Copied music is one line of JSON with a version of its own (`io/src/music_text.rs`), on the clipboard only, so it
goes between windows and projects; text fields do not paste it. Tried by hand by the owner between two windows on
Linux (2027-01-02), all well; on Windows it is to be tried with the checks of M2B. **Next:** F2C.02, articulations,
ornaments and fermatas.

### Phase 2A summary

**Written on 2026-11-30 (F2.15).** Phase 2A, the interface foundations, is written (F2.01–F2.14,
ADR-0036–ADR-0054) and closed by F2.15; the owner checked milestone **M2A** by hand on Linux and
on Windows on 2026-11-30. Orchestra opens
a real window drawn by our own interface layer (`orchestra-ui` on `winit`, `softbuffer`,
`tiny-skia`, our own text with `orchestra-text`, AccessKit for screen readers): retained widgets,
menus drawn by us (the system's on macOS), our own title bar where the system draws none, dialogs,
file choosers, the Preferences with five sections (Appearance with a theme editor and a colour
picker, Language changed without restarting, Saving, Playback, Keyboard with an editor of
shortcuts), ten light and dark theme pairs and the system's mode, six languages, keyboard
navigation, projects opened and saved on a worker thread, automatic saving and recovery after a
crash, and headless screenshots that illustrate both guides. Windows is checked by hand on the
owner's PC from M2A on; macOS by CI only until the owner has a Mac (decision D18). The window was
a demonstration until F2.21a1 (2026-12-11), which makes it the main window: the menus and the score
area, where the notation view shows the project's score on pages since F2.21a2 (2026-12-12, zoom and
scrolling, ADR-0061), placing only the systems in sight since F2.21b (2026-12-13, ADR-0056 EG6), on a light paper by
default whatever the interface's mode since F2.21c1 (2026-12-16, ADR-0062), with a selection by click since F2.21c2a (2026-12-20, ADR-0063) and from the keyboard since F2.21c2b1 (2026-12-20, ADR-0064), said by a screen reader note by note since F2.21c2b2a (2026-12-21, ADR-0065), and the other objects since F2.21c2b2b (2026-12-21, ADR-0065 RD9).

**After M2A (2026-12-01).** The divider's focus ring found during the check of M2A is fixed
(`fix/splitter-focus-ring`, see the log; SCALETTA F2.15b). F2.15c, the text field's
accessibility test that failed at random, is fixed too (`fix/f2-15c-field-word-start-end`: the
test's oracle was wrong, not the widget).

### Phase 2B, step by step

Not always in order: each step was added next to the one it continued.

**Phase 2B started (2026-12-03): F2.16 done** (`feature/f2-16-engraving-adr`). The
engraving architecture is analysed (`spikes/engraving/ANALYSIS.md`), prototyped and measured
(`spikes/engraving`), and written as **ADR-0056, Accepted** by the owner the same day; SCALETTA
v1.19. F2.16 merged (PR #134), `main` green on the three platforms.

**F2.17a done (2026-12-03, `feature/f2-17a-smufl-metadata`, SCALETTA v1.20, precision of ADR-0056 EG12):** the SMuFL metadata of
Bravura compiled into `notation-layout` as a generated table, checked against `Bravura.json` and
against the font. F2.17a merged (PR #135), `main` green.

**F2.17b done (2026-12-03, `feature/f2-17b-primitives`, SCALETTA v1.21, specimen checked by the owner):** engraved items of 16 bytes,
the primitives (staff, clefs, key and time signatures, barlines), the bridge `ui::record_items`
and the `engraving-specimen` screenshot. **Next:** F2.18 (one staff, one voice) once the PR of F2.17b
is merged. F2.17b merged (PR #136).

**F2.18a done (2026-12-03, `feature/f2-18a-cells`, SCALETTA v1.22):** the engraving rules v0 (ADR-0056
precision, D14 closed) and the S1 cell of one voice. F2.18a merged (PR #137), `main` green on the three platforms.

**F2.18b1 done (2026-12-03, `feature/f2-18b1-columns`):** S2 columns with springs and rods, the
bar's prefix and barline, a row of bars placed at a force, the `engraving-continuous` screenshot.
F2.18b1 merged (PR #138), `main` green.

**F2.18c1 done (2026-12-03, `feature/f2-18c1-beams`):** beams (ADR-0056 B1, R10–R13) and the
tuning by eye of the spacing (R1: s₀ 2.0, a 0.7, padding 0.45). F2.18c1 merged (PR #139),
`main` green.

**F2.18c2 done (2026-12-03, `feature/f2-18c2-measures`):** benchmarks, memory per cell, the golden
numbers test on three platforms. F2.18c2 merged (PR #140), the golden numbers identical on the
three platforms.

**F2.18b2a done (2026-12-03, `feature/f2-18b2a-engine`):** the compaction of columns and spans and
the incremental engine (`Engraver`). The owner asked
for user-adjustable spacing, global, per bar and per passage (SCALETTA, proposed with v1.24).

**F2.18b2b done (2026-12-04, `feature/f2-18b2b-oracle`):** the property-based oracle of the
engine (random commands, undo and redo, the engine compared with a fresh engraving after every
step) found three bugs, fixed with the owner's choices and recorded in ADR-0056 (C1, C2): beams
not engraved again after a meter edit that keeps the bar's length (the beat layout is now kept
once per bar, `MeterMap::beat_counting`), a staff's initial clef not followed, and an early cutoff
that stopped on a change hidden by an override or placed in the middle of a bar (a change now has
a reach). Update benchmarks written. F2.18 is complete. **Next:** F2.19 (ties, slurs, tuplets,
grace notes, articulations, dynamics, hairpins, ottavas) once the PR is merged.

**F2.19a1 done (2026-12-04, `feature/f2-19a1-chord-marks`):** F2.19 split by the
owner into F2.19a1 (marks on chords and changes inside a bar), F2.19a2 (grace notes and tuplets),
F2.19b (ties and slurs) and F2.19c (dynamics, hairpins, ottavas). F2.19a1 draws every mark the
model keeps on a chord (articulations, ornaments, fermatas, tremolos, arpeggios) by Gould's rules,
clef and key changes inside a bar, and the naturals of a key change to C (ADR-0056 R14–R19).

**F2.19a2 done (2026-12-04, `feature/f2-19a2-tuplets`):** F2.19a2 split by the owner into a2
(tuplets) and a3 (grace notes). Tuplet numbers and brackets drawn in the row after the beams
(ADR-0056 R20–R22); tuplets across a barline show their number alone until F2.19b. **Next:**
F2.19a2b (the cell's compaction), then F2.19a3 (grace notes, 70 %, flagged in the glyph
item's free byte). SCALETTA v1.29.

**F2.19a2b done (2026-12-04, `feature/f2-19a2b-compact-cell`):** every vector of a cell and of its
beam groups is a boxed slice; memory 1 157 / 1 105 bytes per cell (was 1 250 / 1 192), ceiling
1 250.

**F2.19a3 done (2026-12-04, `feature/f2-19a3-grace-notes`):** grace notes at 70 %, stems up,
small beams, Bravura's slash, placed before their note or (the *Nachschlag*) before the next one
(ADR-0056 R23–R26); an F2.19a2 bug of tuplets across barlines fixed in the engine.

**F2.19b1 done (2026-12-04, `feature/f2-19b1-ties`):** F2.19b split by the owner into b1 (ties) and
b2 (slurs and the bracket of tuplets across a barline). Ties drawn by the row, half ties at a row's
end and start, laissez vibrer (ADR-0056 R27–R29); the index of drawn objects moves to F2.20.

**F2.19b2 done (2026-12-04, `feature/f2-19b2-slurs`):** slurs (two items each, Gould's side and
ends, high enough to clear what they span, two halves across rows) and one bracket for tuplets
across barlines (ADR-0056 R30–R32, R22 completed).

**F2.19c1 done (2026-12-05, `feature/f2-19c1-dynamics`):** F2.19c split by the owner into c1
(dynamics and hairpins) and c2 (ottava lines: the model has none yet, so c2 starts in the model
and the file format). Dynamics on their optical centre, hairpins of two lines per bar, chains on
one line below the staff, the barline rule, half openings across rows (ADR-0056 R33–R36); the
oracle now compares placed rows too. D10 (slurs found by binary search) was not possible as
proposed (the model keeps slurs by ID): the owner chose an index by position in the engine with
F2.20's S4 cache. SCALETTA v1.34 approved. **Next:** F2.19c2 (ottava lines), then F2.19d (score
text: an italic face, *cresc.*/*dim.*, free dynamics).

**F2.19c2a written (2026-12-06, `feature/f2-19c2a-ottava-model`):** F2.19c2 split by the owner
into c2a (the model, the commands, the file) and c2b (engraving). The ottava lines exist in the
model (ADR-0024 §14, choices O1–O8 as recommended): six kinds, one staff each, kept per
instrument, no overlap on a staff (rule 6b), mark commands with undo, clipped and anchored by the
bar commands like hairpins, `ChangeSet::ottavas_changed()` for engraving. The SCALETTA entry spoke
of "an effect on playback": ADR-0024 C1 wins and the owner confirmed it, a line changes no sound
(a playback test holds it). The project file is now **version 2** (first real migration, `v1 → v2`
only raising the number; golden `v2/`). Precisions of ADR-0026 (§13) and ADR-0029 (version 2).
Nothing visible to the user yet. SCALETTA v1.35 approved by the owner (F2.19c2 split in c2a and c2b). PR #150, merged.

**F2.19c2b written (2026-12-06, `feature/f2-19c2b-ottava-engraving`):** the ottava lines drawn,
with the owner's choices P1–P9 as recommended (ADR-0056 R37–R40): the noteheads under a line
written its octaves away in the cell (grace notes too, accidentals by the written pitches), the
line in the row (8va/15ma/22ma above, 8vb/15mb/22mb below, "(8)" after a row break, dashes to the
last notehead, a hook towards the staff, outside everything of the staff including the dynamics),
the engine engraving again the cells under a changed line. SCALETTA v1.36 approved by the owner;
PR #151, merged.

**F2.19d1 written (2026-12-06, `feature/f2-19d1-score-text`):** F2.19d split by the owner into d1
(the score's words) and d2 (expressions: model, file version 3, engraving). **ADR-0057 Accepted**:
Source Serif 4 Italic is the score's text face (+169 KB), words are shaped by the engraver and
stored one `TextGlyph` item per glyph. Free-text dynamics as words and Bravura letters ("più **f**",
"subito **p**", "dolce"), *cresc.*/*dim.* with dashes; ADR-0056 R41–R43. SCALETTA v1.37 approved by
the owner; PR #152, merged.

**F2.19d2 written (2026-12-06, `feature/f2-19d2-expressions`):** the owner chose option B of the
analysis: expressions are free-text dynamics, no new object, the file stays at version 2
(ADR-0024 §15). Two tests fix the behaviour (engraving and playback). SCALETTA v1.38 approved
by the owner (F2.19 done); PR #153. **Next:** F2.20.

**F2.20a2b2 written (2026-12-08, `feature/f2-20a2b2-groups-drawn`):** instrument groups drawn. Sources read (Dorico's manual on secondary brackets and braces, LilyPond's grouping contexts); the owner chose G5 = A (brackets against the staves, a grouped piano's brace moved out) and H1–H4 as recommended. ADR-0056 R55–R57. A bug of F2.20a2a2 fixed on the way: the start line stopped at the last staff's top line. Benchmarks against `main`: row +1.0 % (normal), +1.2 % (full), nothing over the limit. SCALETTA v1.44 approved (F2.20a2b2 ✅), PR #159 merged. **Next:** F2.20a3 (the provisional gaps can be tuned by eye on the continuous screenshot at any time).

**F2.20a3a written (2026-12-09, `feature/f2-20a3a-systems`):** systems and pages. The owner split F2.20a3 into **a3a** (systems, pages, re-breaking ≤ 1 ms) and **a3b** (forced breaks in the document, format v4), and approved P1–P9 as recommended. Written: the line breaking (`breaking.rs`, S3: exact force by Newton from the right, total-fit dynamic programme from the end, local update with stale entries solved on demand, `reoptimise`), the page view (`page.rs`: `PageGeometry` A4/15 mm/7 mm, placed systems reused when untouched, pages stacked and justified), systems ending at a break with courtesy signs (`line::place_row`, `RowSetting`, `bar_metrics`), the time signature no longer repeated at a system's start, `Update::changed_at` and `widths_changed`, the `engraving-pages` screenshot. ADR-0056 R58–R63. The oracle found three gaps of the first version and one engine bug already on `main` (tuplet neighbours of inserted bars), all fixed. One note re-broken on the heavy score: 0.15 million instructions (target 1 ms). **P7 (profiles per cell, option B of F2.20a2a2) not done:** moved to the new step F2.20a3c. SCALETTA v1.45 approved by the owner (F2.20a3a ✅, F2.20a3b and F2.20a3c added, notes in F2.21, F2.23 and "Oltre"); PR #160. Merged.

**F2.20a3b written (2026-12-09, `feature/f2-20a3b-breaks`):** forced system and page breaks, the first engraving choice of the document (ADR-0056 EG11). The owner approved B1–B10 as recommended. Written: `core-model` `breaks.rs` (`SystemBreak`, `BreakKind`, `BreakId`, `Command::SetBreak`, rule 15, `ChangeSet::breaks_changed`, breaks deleted with their bars and by a meter rewrite), the file's **version 4** (a `layout` section, migration `v3 → v4`, golden files `v4/`), the breaking with fixed points and `System::starts_page` (pages start at page breaks), breaks in the full test score (fingerprints updated, checked equal to version 3 without them) and before bar 9 of the demonstration document. ADR-0059 **Accepted** by the owner (with precisions ADR-0026 §15 and ADR-0029 "Version 4"); SCALETTA v1.46 approved (F2.20a3b ✅, notes in F2.22 and "Oltre"); PR #161. A break set on the heavy score: 32 000 instructions. **Next:** F2.20a3c (profiles per cell).

**F2.21c2a written (2026-12-20, `feature/f2-21c2a-selection`):** the selection. F2.21c1 merged (PR #169), `main` green. The owner split F2.21c2 into **c2a** (model, click, colours, ADR) and **c2b** (keyboard and screen reader note by note) and approved Q1–Q8 as recommended; **ADR-0063 Accepted** by the owner on 2026-12-20 (SL1–SL7, the Q6 deviation included; precisions of ADR-0037, ADR-0061, ADR-0062 accepted with it). Written: `core-model` `selection.rs` (`Selection` None/Objects/Range, `Selected` Note/Event/Object, `BarCell`, `BarRange`, `select_only`, `toggle`, `select_bar`, `extend_to`, `prune` after edits, `Document::selectable`); `notation-layout` `hit.rs` (`hit::hit`: bar and staff by binary search, the nearest item with an ID by (distance, symbol before line, area)); `orchestra-ui` tokens `ink-selected` and `selection-fill` (28 tokens, 34 contrast pairs, ΔE ≥ 40 from ink, `PAGE_TOKENS` copied by `ThemePair::drawn`), `record_items_where`, `ThemePair` passed by reference (258 bytes); app: `ScoreClick`/`ScoreHit`, clicks in `SystemWidget` and `PageColumn`, Escape in `ScoreArea`, `MainWindow::score_click`/`selection`, pruning in `execute`, cleared on a new document, `Highlight` derived once per change, systems in sight recorded again (**deviation from Q6**: no use of the F2.20a4 index, ADR-0063 SL6), two-pass drawing and range tint, accessibility description (`score-view-pages-objects`, `-range`; glossary `score_selection_colors`, `selected_items`, `review = true`); screenshots `score-window-selection`, `score-window-range`; both guides (Selecting; the two colours in Appearance). Benchmarks `click_note`, `select_range` (`notation_view`). Tests: selection model (6), hit test (4), theme (counts, ΔE), window (5). `User-visible: yes`. PR #170. SCALETTA v1.55 approved by the owner (F2.21c2 split, F2.21c2a ✅, notes in F2.21c2b and F2.22). **Open:** the focus ring of the scroll area shows after a click (to decide in F2.21c2b). **Next:** F2.21c2b (keyboard navigation of the selection, the screen reader reading each note).

**F2.21c2b1 written (2026-12-20, `feature/f2-21c2b1-keyboard-selection`):** the selection from the keyboard. F2.21c2a merged (PR #170). The owner split F2.21c2b into **c2b1** (keyboard) and **c2b2** (the screen reader reading each element in the six languages; octave notations other than the scientific one configurable by the user later) and approved R1–R11, R5 revised to respect ADR-0048 AM8 (plain and Shift arrows fixed keys of the score; Primary/Alt combinations actions of a `notation` context; focus on the column of pages; the ring only for a focus from the keyboard). **ADR-0064 Accepted** by the owner on 2026-12-20 (KS1–KS7, with the two choices: Shift+↑/↓ scrolls with nothing selected, ← or → on a range collapses it on the anchor's staff; precisions to ADR-0045, ADR-0048, ADR-0061 accepted with it). Written: `core-model` `navigate.rs` (`Move`, `Direction`, `Selection::navigate`; 5 tests); `orchestra-ui`: `Ui::focus_visible`, `RecordCx::holds_focus`/`focus_visible`, `Widget::rings_focus_within`, `ScrollArea::ring_for_content` (`AreaFocus`), keys with Primary/Secondary/Alt no longer scroll, `reveal_shift` leaves a covering target, `Registry::context` (3 tests); app: context `notation` and 8 actions (`action_table!` takes the context; names in 6 languages after MuseScore, glossary `score_navigation_actions`, `review = true`), `PageColumn` focusable with the fixed keys, `ScoreArea` opens the context, `MainWindow::score_move`, `NotationView::reveal_bar`/`first_bar_in_sight`, `score_click` no longer focuses (the press does, invisibly; screenshots no longer blur), 3 window tests, action counts 26. Benchmark `arrow_step` (`notation_view`). Both guides (Selecting with the keyboard; scrolling; the score's commands in Keyboard). The F2.21c2a open point (ring after a click) is closed by KS6. `User-visible: yes`. PR #171. SCALETTA v1.56 approved by the owner (F2.21c2b split, F2.21c2b1 ✅, the R10 note in F2.21c2b2). **Benchmark fix (2026-12-21, owner's choice A + B):** the CI's bench job found `widgets::menus::context_menu_open` regressed (+6 % fresh, +39 % again): a press set the focus visible and then hid it, recording the focused text field twice for nothing. Now `set_focus_slot` takes the cue once (`FocusCue::Shown`/`Hidden`), and a change of the cue alone records the focused widget only if it answers the new `Widget::reads_focus_visible` (precisions of ADR-0064 KS6 and ADR-0045 WA4); test `a_click_records_again_only_the_widgets_that_read_the_seen_focus`; both benchmarks back to `main` (4 561 049 vs 4 560 959; 709 545 vs 709 165). **Next:** CI, merge; then F2.21c2b2.

**F2.21c2b2a written (2026-12-21, `feature/f2-21c2b2a-reading`):** the screen reader hears the selection. PR #171 merged (`main` green). The owner approved E1–E10 of the analysis as recommended and split F2.21c2b2 into **b2a** (the mechanism, notes, chords, rests, ranges) and **b2b** (the other objects: clefs, dynamics, slurs…). **ADR-0065 Accepted** by the owner on 2026-12-21 (RD1–RD8; precisions of ADR-0061 NV6 and ADR-0045 WA5 accepted with it). Written: `orchestra-ui` `AccessRole::Status` (AccessKit `Status`, `Live::Polite`; 1 test); `core-time` `MeterMap::beat_length` (tests: uniform, additive, free); `core-model` `Instrument::written_pitch`, now also used by the engraver's cells (1 test); app: `notation/reading.rs` (`describe`: segments of whole Fluent messages, 5 tests in the six languages on a document of known content), the `ScoreReader` widget beside the scroll area, the sentence in `Score` (`now`/`next`), `NotationView::announce`/`announce_again`/`say_waiting`/`reading_waiting`, `WindowMessage::ScoreFocused` from the column, `MainWindow::select_and_say` (Tab says the selection again unless a click or a move came in the same batch), the window woken up to send a repeated sentence after an empty update (1 window test). About 20 messages (`score-reading-…`, `score-pitch`, `score-duration`, `score-rest`…) in 6 languages; glossary `pitch_names`, `note_value_names`, `dotted_note`, `rest_names`, `whole_bar_rest`, `beat`, `chord`, `triplet`, `score_reading` (several `review = true`: Italian *movimento*, the shortest values, triple accidentals). Both guides (*Hearing the selection*; not yet checked by hand). **Deviations, confirmed by the owner:** a `Status` role instead of a separate `live` field (E1); with several objects the **last** picked (the cursor) is read, not the first (E6); an ottava line does not change the pitch read. `User-visible: yes`. Benchmark `select_range` (normal) +9 % (671 246 → 731 741 instructions: two sentences formatted by Fluent), `arrow_step` +2 % / +1 %: accepted by the owner (`Bench-regression: accepted`). PR #172. SCALETTA v1.57 approved by the owner (F2.21c2b2 split, F2.21c2b2a ✅, note in F2.21c2b2b). **Open:** the owner's hand test with Orca/NVDA. **Next:** CI, merge; then F2.21c2b2b. **Merged** (PR #172, `main` green on the three platforms).

**F2.21c2b2b written (2026-12-21, `feature/f2-21c2b2b-objects`):** the screen reader reads the other objects. The owner approved G1–G9 of the analysis as recommended. **ADR-0065 precision RD9** accepted by the owner (2026-12-21), with the deviations below; SCALETTA v1.58. Written: `core-model` `Document::object(raw) -> Option<ObjectRef>` (every kind by the existing `contains` scans; key changes told from key overrides, repeat starts from ends; 1 test) and benchmark `object_lookup` (`benches/dynamic.rs`, 64 hairpins on 200 bars × 10 instruments: 999 142 instructions, ≈ 15 600 per click); `notation-layout` `line::barline_after` public; app: `notation/reading/objects.rs` (`Reader::other` and one method per kind: clef change, key change, key override, dynamic, hairpin, slur, ottava, group, barline; `span` from–to, the bar said once in one bar), `Reader::place`/`beat` split out of `position`, `step_word` shared; 4 tests in the six languages plus the tempo mark still "1 item selected". 17 messages in 6 languages (`$what` for the prepositions' agreement in it/fr/es; German minor keys in lower case); glossary `clef_names`, `key_names`, `barline_kinds`, `dynamic_words`, `ottava_lines`, `group_brackets` (all `review = true`). Both guides (the other objects in *Hearing the selection*). **Deviations confirmed by the owner:** `Document::object` is a scan, O(objects of the document), not the O(instruments × log n) of G2 (the lists are sorted by position, not by ID; no index added, as it would duplicate them); a key change of the whole score is read at concert pitch; an end exactly at a bar's end is read by its bar alone ("to measure 2"). `User-visible: yes`. **Open:** the owner's hand test with Orca/NVDA. **Next:** CI, merge (PR #173); then F2.22. **Merged** (PR #173, `main` green).

**F2.22a1 written (2026-12-22, `feature/f2-22a1-step-input-model`):** step input in the model. The owner split F2.22 into **a** (step input), **c** (editing), **d** (composed commands and leftovers) and a new **F2.22e** (adding and removing instruments: a new project has none, so M2B needs it), then F2.22a into **a1** (the model) and **a2** (the interface), and approved I1–I12 of the analysis as recommended: a note-input mode with a caret (N, Escape), overwriting, rests written out as events (MuseScore's way, not Dorico's implicit rests), MuseScore's keys (1–9 durations with 5 the quarter, A–G, 0 rest, full stop dot, Shift+letter, Alt+2…9, ↑/↓ semitone, Primary+↑/↓ octave), the octave nearest the previous note, bars added at the end, one undo step per entry. **ADR-0066 Accepted** by the owner on 2026-12-22 (SI1–SI8); SCALETTA v1.60. Written in `orchestra-core-model`: module `step_input` (`Caret` with `start`, `step`, `after`, `letter`, `placement`, `is_valid`; `note_above`, `interval_above`; `PitchShift`; the private `rest_values`, `fill_rests`, `overwrite`, `shift_pitch`); `Command::Overwrite` and `Command::ShiftPitch`; errors `DocumentError::InsideEvent`, `OverwritesTuplet`; `Clef::bottom_line_index`, which replaces the two copies in `notation-layout` (`cell`, `primitive`). ADR-0026 §6 unchanged: `InsertBars` still makes empty bars, the whole-bar rests are added by the composed command. Tests: `step_input_tests.rs` (16 cases and a property test mixing random overwrites and shifts with the random commands of `command_tests`, whose `random_command`, `OPS` and `expected_refusal` are now shared; checked not to be vacuous: most random overwrites succeed). Benchmark `overwrite_note` (`benches/editor.rs`): 1.47 M / 1.54 M instructions for 64 overwrites on the normal / heavy score, ≈ 24 000 per key press. Limits until F2.22c: no overwriting of tuplets, no ties or voice choice while entering. Nothing visible to the user (`User-visible: no`). PR #174, merged; `main` green on the three platforms.

**F2.22c2a written (2026-12-23, `feature/f2-22c2a-voices`):** voices in note input. F2.22c1 merged (PR #177). The owner approved the analysis of F2.22c2: split into **c2a** (voices, this step), **c2b** (stem direction, file format v6, new ADR-0067) and **c2c** (tuplets), choices M1–M12 as recommended (precisions of ADR-0066; voice creation also ADR-0026 §16). Written in `core-model`: `Object::Voice { id, home_staff }` / `ObjectRef::Voice` (appended to the instrument; removed only when last and empty, otherwise `DocumentError::VoiceNotRemovable`); `step_input::staff_voice`, `voice_rank`, `staff_voice_for_entry` (creates the missing voices inside the entry's transaction), `Caret::in_voice`, `overwrite` step 5 `fill_before` (rests by the beats before a note entered mid-bar, M4; three existing expectations updated). `notation-layout`: `mark_cells` engraves a cell of an unknown voice again on every staff (undo of a creation); `page.rs` ignores voice objects. App: actions `voice_1` … `voice_4` (Primary+Alt+digit, digit row by position so AltGr works; 69 actions); `PendingVoice`, `choose_voice`, every entry through `run_transaction` + `entry_caret` + `after_entry`; Delete removes a rest of voices 2–4 (M5); the caret's voice digit and its fallback to other voices' events (`staff_events_at`); readings "Voice 2" and "Note input, voice 2, …". Texts: 6 messages in six languages, glossary `voice_actions` (review). Tests: model +5 and the property test with voice entries; `tests/note_input.rs` +3 (incl. AltGr+2); `caret.rs` +1; keyboard counts. Benchmark `voice_entry`: 3.28 M / 8.41 M instructions normal / heavy (≈ 2.1 / 5.3 ms), 2 % above `note_entry`; the others within 1 %. Screenshot `score-window-voices` (two half notes of voice 2 under the eighths); both guides: *Writing in several voices* / *Scrivere a più voci*. `User-visible: yes`. SCALETTA v1.64 (split recorded, moving notes between voices added to F2.22d). The owner checked it by hand on 2026-12-23 (Ctrl+Alt+1–4, Alt Gr on Windows included); PR #178. **Open:** the caret's small digit can touch a marking above the staff (seen in the screenshot, as for the duration). Merged (PR #178).

**F2.22c2b written (2026-12-24, `feature/f2-22c2b-stems`):** stem directions chosen by the user. The owner approved choices N1–N7 of the analysis as recommended (ADR-0066 M8–M10). **ADR-0067** (stem directions, file version 6) written as Accepted, with precisions of ADR-0026 §17, ADR-0029 "version 6" and ADR-0056 EG11. Written in `core-model`: `stem.rs` (`StemDirection`, `set_stem`, `check_chord`), `Document::stems: IdMap<EventId, StemDirection>`, `Command::SetStem { events, direction }`, `Object::Stem` / `ObjectRef::Stem` (marks the chord's cell), rule 17 of `validate` (`Violation::StemOnRest`), the editor's central `clear_stems_of_gone_events` after every command (instead of each deleting command: a deviation to confirm), builder and parts. `io`: file **version 6** (`LayoutV6`, `StemV6`, migration v5 → v6), golden `v6/stems` and `v6/everything`, strict-reading tests. `notation-layout`: the choice overrides the voice; first forced member decides a beam group and a grace group; grace stems down (new SMuFL glyph `graceNoteSlashStemDown`); `Engraver::drawn_stems` recomputed per cell on demand; `page.rs` treats stem edits as per-cell. App: actions `flip_stem` (X) and `auto_stem` (no key) in the Edit menu (71 actions), enabled with chords selected; X flips each chord from its drawn direction (≤ 2 `SetStem` in one transaction); readings "Stem up / Stems down / Stems flipped / Automatic stems". Texts: 2 menu items with mnemonics and 4 readings in six languages, glossary `stem`, `stem_actions` (review). Tests: model 10, layout 6, io strictness, app 1 window test; property test of commands +1 kind. Benchmark `stem_flip`: 2.15 M / 6.13 M instructions normal / heavy. Screenshot `score-window-stems`; both guides: *Flipping stems* / *Invertire i gambi*. `User-visible: yes`. SCALETTA v1.65; PR #179. **Open:** the wording "Flip stem direction" (MuseScore says "Flip direction"), translations to review. **Next:** F2.22c2c (tuplets).

**F2.22c2c1 written (2026-12-24, `feature/f2-22c2c1-tuplets-model`):** tuplets in step input, the model. F2.22c2b merged (PR #179, `main` green on all three platforms). The owner approved P1–P10 of the analysis as recommended (precisions of ADR-0066; ADR-0026 §18): split into **c2c1** (model, this step) and **c2c2** (window). M11 checked against MuseScore's source (ratios 2:3 … 9:8; the selected duration is the unit, `SUBDIVISION`). Written in `core-model`: `tuplet_input.rs` (a tuplet's `Span` derived from its members, `containing` = the deepest tuplet at the caret, `overwritten_in` + `delete_doomed` replacing `overwritten`: whole tuplets go, cut ones refuse; `tuplet_rests` aligned to the unit; `overwrite_in_tuplet`, `change_duration_in_tuplet`, `overwrite_tuplet`, `clear_tuplet`); `Command::OverwriteTuplet { at, tuplet }` and `Command::ClearTuplet(id)`; errors `DoesNotFitTuplet`, `TupletCrossesBarline`, `TupletHasNotes` (`OverwritesTuplet` now "would cut"). `Overwrite` inside a tuplet writes into it; `ChangeDuration` works inside one. Brought forward from c2c2: the refusal sentences "That would cut a tuplet" / "It does not fit in the tuplet" in six languages (the old one had become wrong). Tests: `tuplet_input_tests` (8), two legacy expectations updated, the step-input property test draws tuplets and clears (≈ 3/4 succeed). No file format change. Guides: a paragraph on writing inside tuplets. `User-visible: yes`. SCALETTA v1.66; PR #180. **Next:** F2.22c2c2 (keys Primary+2…9, Delete on a tuplet of rests, readings, benchmark, screenshot, guides).

**F2.22c2c2 written (2026-12-25, `feature/f2-22c2c2-tuplets-window`):** tuplets in the window. F2.22c2c1 merged (PR #180); its macOS job on `main` got no runner and was re-run. The owner approved T1–T8 of the analysis as recommended (precisions of ADR-0066; T4 **amends P5**: on a range every event gets a tuplet, as MuseScore, not only the first of each staff; ADR-0026 §18 addition). MuseScore's `edittuplet.cpp` read (unit = the selected value, one tuplet per selected chord/rest, refused ones skipped, measure rests left out, input duration set to the unit). Written in `core-model` (deviation from P1, approved with T1): `OverwriteTuplet { at, tuplet, keep }` keeps the selected event as the first member (`check_keep`, `Event::set_tuplet`, new `DocumentError::NotTupletStart`); public `holds_only_rests`; `Selection::range_events` (the range walk shared with `notes`); **bug fixed** in `Caret::after` (inside a tuplet the caret moved by the written length, so the second letter typed into a tuplet was refused; found by the screenshot). App: 8 actions `tuplet_2` … `tuplet_9` (Primary+digit, digit row by position, not repeatable, no menu item; 79 actions), `tuplet_at_caret` (caret on the first rest), `tuplets_on_selection` (one transaction, failures atomic and skipped, swallowed events skipped, first member selected, input duration = unit), Delete clears a tuplet of rests (T6); refusals `score-refused-tuplet-barline`, `-depth`. Texts: 10 messages in six languages, glossary `tuplet_names` (MuseScore's names; review). Tests: model +4 and the property test keeping events; `tests/note_input.rs` +5 (AZERTY included); keyboard counts. Benchmarks `tuplet_step` 3.48 M / 9.11 M and `clear_tuplet_step` 3.45 M / 9.39 M instructions normal / heavy. Screenshot `score-window-tuplet`; both guides: *Tuplets* / *Gruppi irregolari*. `User-visible: yes`. SCALETTA v1.67; merged (PR #181), `main` green on the three platforms (macOS after two re-runs for want of a runner). The owner checked it by hand on 2026-12-25 and chose it 'Ottina', 'Novina' and fr 'Nonolet' instead of MuseScore's longer phrases (`fix/f2-22c2c2-tuplet-names`, SCALETTA v1.68); the other names and the refusals approved. **Next:** F2.22d.

**F2.22d1 written (2026-12-26, `feature/f2-22d1-voices-bars-breaks`):** notes to another voice, bars emptied, breaks from the keyboard. The owner split F2.22d into **d1** (this step), **d2** (ottava leaving the notes, respelling, tuplets into plain values; first decide where ottavas and keys are inserted from) and **d3** (bar repeats), and approved U1–U10 of the analysis as recommended (precisions of ADR-0066; U9 **amends M10**: the stem actions moved to the new Format menu). Written in `core-model`: `voice_move.rs` (`voice_move_units`, `Command::MoveToVoice { notes, rank }`, errors `VoiceOccupied`, `NothingToMove`), `clear_bars.rs` (`Command::ClearBars(range)`), `Selection::break_bars`. App: Primary+Alt+1–4 out of note input move the selection (one command per unit in one transaction, the refused ones stay and are counted); Delete on a range empties it; Enter and Primary+Enter toggle a break after the selection. **Found on the way:** Enter alone is a fixed key (ADR-0048 AM8), so the score's column takes it, as ↑ and ↓ (`WindowMessage::ScoreBreak`); the action *System break* has no default key and its menu item shows none. 81 actions. Texts: 3 menu items and 8 readings in six languages, glossary `menu_format`, `layout_breaks`, `clear_measures` (review). Tests: model +9 and two commands more in the property test (about 1,800 sequences run once by hand), `tests/note_input.rs` +5. Benchmarks (normal / heavy, instructions): `move_voice_step` 2.21 M / 6.60 M, `clear_range_step` 5.31 M / 7.68 M, `break_step` 3.69 M / 12.28 M (83 M at first: the page widgets were removed first to last, a quadratic cost in `DisplayList::remove`; now last to first, in `Ui::remove_slot` too). Screenshots `score-window-moved`, `score-window-break`; both guides: *Moving notes to another voice* and *System and page breaks*. No file format change. `User-visible: yes`. SCALETTA v1.69; PR #183. Merged (PR #183), `main` green on the three platforms; checked by hand by the owner on 2026-12-26. **Open:** the failing automatic save by hand (left over from F2.22d); translations to review. **Next:** F2.22d2.

**F2.22d2a written (2026-12-26, `feature/f2-22d2a-add-menu-ottavas`):** the *Add* menu, ottava lines, Delete on drawn objects, tuplets into plain values. The owner split F2.22d2 into **d2a** (this step) and **d2b** (key signatures, respelling), added **F2.22f** (dynamics, hairpins, slurs from the window) and approved V1–V10 as recommended (precisions of ADR-0066; V1 completes P10). Written in `core-model`: `ottava_input.rs` (`Selection::ottava_spans`, `add_ottava_commands`, `remove_ottava_commands`: the line and `ShiftPitch` in one transaction, so the notes stay in place on the staff; error `TieLeavesOttava`), `plain_values.rs` (`Command::PlainValues(tuplets)`, `plain_value_runs`, error `TupletsApart`), `Selection::has_tuplet`. App: menu *Add* (six titles, first menus with submenus in the bar), 5 new actions without default keys (86), Delete on ottava lines, slurs, dynamics, hairpins, clef and key changes. **Details settled while writing, confirmed by the owner:** a line that would leave out a note tied to one under it is refused; the outermost tuplet is the one unmade; adjacent selected tuplets are written as one run. Texts in six languages, glossary `menu_add`, `plain_values`, `ottava_actions`, `objects_deleted` (review). Tests: model +13 and two more steps in the property test, `tests/note_input.rs` +3. Benchmarks (normal / heavy, instructions): `ottava_step` 4.34 M / 15.67 M, `plain_values_step` 2.45 M / 7.42 M. Screenshot `score-window-ottava`; both guides: *Ottava lines*. No file format change. `User-visible: yes`. SCALETTA v1.70; merged (PR #184). Checked by hand by the owner on 2026-12-26. **Open:** translations to review. **Next:** F2.22d2b.

**F2.22d2b written (2026-12-26, `feature/f2-22d2b-keys-respelling`):** key signatures and respelling from the window. The owner approved Q1–Q10 of the analysis as recommended (precisions of ADR-0066, V9–V10 in detail; Q6 = B). Written in `core-model`: `key_input.rs` (`Selection::key_bar`, `key_commands`, `respell_commands`: existing commands planned for one transaction; a respelling is a transposition by steps and zero semitones, so the sound cannot change). `ui`: `Ui::open_form`, a question with controls. App: `key_dialog.rs`, *Add → Key signature…*, *Edit → Respell by key signature*, 88 actions, neither with a default key. Texts in six languages, glossary `respell`, `key_dialog` (review). Tests: model +8 and one more step in the property test, `ui` +1, `tests/note_input.rs` +2. Benchmarks (normal / heavy, instructions): `key_step` 57.12 M / 1737 M (every bar of the score engraved again: linear, within the 75 M budget on the reference score, about a second on the heavy one of 1,000 bars × 30 staves), `respell_step` 2.83 M / 17.09 M. Screenshot `key-dialog`; both guides: *Key signatures*. No file format change. `User-visible: yes`. SCALETTA v1.71; merged (PR #185, 2026-12-26), checked by hand and its details confirmed by the owner (a selected key change stands for its bar; church modes and "no mode" shown as the major key; tied notes counted once; notes that cannot be respelled left alone). **Open:** translations to review; whether a key change on very large scores should engrave only what is in sight at first (F2.23, SCALETTA v1.72). **Next:** F2.22d3 (its analysis waits for the owner's approval).

**F2.22d3 written (2026-12-26, `feature/f2-22d3`):** the one-bar repeat (%) from the window. The owner approved R1–R10 of the analysis as recommended (precisions of ADR-0066, which complete ADR-0026 X4 and amend U6 and ADR-0064 KS3). Written in `core-model`: `repeat_input.rs` (`Command::RepeatBars`, `Document::bar_repeat_at` and `repeated_bar`, `Selection::repeat_ranges` and `bar_repeat_cell`; errors `NothingToRepeat`, `BarRepeatLength`, `NotesOfAnotherStaff`), `ClearBars` takes signs away with those after them, navigation stops at the signs. `notation-layout`: the sign drawn centred, `Engraver` follows the runs (`repeat_index`). App: *Add → Repeat previous measure* (89 actions, no default key), six languages, glossary `bar_repeat` (review). Tests: model +6 and one step in the property test, one operation in the engraving oracle, `tests/note_input.rs` +1. Benchmark `repeat_bar_step` (normal / heavy, instructions): 7.88 M / 82.60 M. Screenshot `score-window-repeat`; both guides. No file format change. `User-visible: yes`. SCALETTA v1.73 (new F2.22g: the two- and four-bar signs, which are not drawn yet). **Merged** (PR #186, `322585b`); the owner's check by hand is ok and the details are confirmed. Open: translations to review. **Next:** F2.22h.

**F2.22h written (2026-12-26, `feature/f2-22h`):** why a command did nothing, on the screen. Found by the owner's check of F2.22d3; W1–W8 approved as recommended (precisions of ADR-0066, amending L7). Written in `ui`: the toast (`widget/ui/toast.rs`: `Ui::show_toast`, `hide_toast`, `TOAST_TIME`; the tooltip's widget with another look, a display-list layer of its own under menus and dialogs), one contrast pair more (35). App: every refusal said is also shown, and so are respelling with nothing to change and a break that moves nothing (`NotationView::arrangement`); an edit, a move of the selection or the caret hides it. **Fixed on the way:** what note input and the arrows changed was drawn only at the next event, usually the key's release; a frame now ends the batch. No new text, no file format change. Tests: `ui` +3, `tests/note_input.rs` +3. Benchmark `refusal_step` (normal / heavy, instructions): 0.17 M / 0.34 M. Screenshot `score-window-refusal`; both guides. `User-visible: yes`. SCALETTA v1.75. **Merged** (PR #187, `771fcb3`); the owner's check by hand is ok and the details are confirmed. **Next:** F2.22e.

**F2.22e1 written (2026-12-27, `feature/f2-22e`):** instruments in the model. The owner split F2.22e into **e1** (this step), **e2** (the window) and **e3** (names drawn on the score), approved Z1–Z11 as recommended and added five instruments to the list (**ADR-0068 Accepted**, IN1–IN8; precisions of ADR-0026 §19, ADR-0029 "version 7", ADR-0058 GR7). Written in `core-model`: `instrument.rs` (`InstrumentKind`, 30 kinds in score order; `InstrumentFamily`, `NewInstrument`, `score_position`; `Command::AddInstrument`, `Command::RemoveInstrument`), `Object::Track` in the edit layer (a whole track in one edit, voices indexed again), `Track::empty` shared with the builder, `ChangeSet::tracks_changed`, errors `TrackInUse`, `TrackPositionOutOfRange`, `TrackBarsMismatch`. `io`: **format version 7** (`kind` in a track, migration `v6 → v7`, golden `v7/`). **Fixed on the way:** playback noticed new instruments only by their number, so one removed and one added in the same step would have been missed. Tests: `instrument_tests` (13), one more step in the property tests of the model, of playback and of the engraving oracle (down to no instruments), `project_cases` +1. Benchmarks (normal / heavy, instructions): `add_instrument` 0.47 M / 1.66 M, `remove_instrument` 0.34 M / 3.57 M. The reference scores' fingerprints changed by the version byte alone (checked). `User-visible: no`. SCALETTA v1.77. **Merged** (PR #188, `ca763c4`); the owner confirmed the details (the last instrument may be removed; the clefs of guitar, tenor, bass clarinet and euphonium; tracks of unknown kind passed over; a new kind needs a new file version). **Open:** the time to engrave everything again after adding or removing (F2.23); reordering by hand (to plan). **Next:** F2.22e2.

**F2.24b written (2027-01-01, `feature/f2-24b`):** closing Phase 2B. AM1–AM5 of the analysis approved as recommended: Phase 2C with seven steps (SCALETTA v1.94), estimates computed again, D24 moved to F6, D28 closed (such a file is refused, in F2C.05), this file's summary written and its settled open items removed. `User-visible: no`. **To do:** the rest of the check of M2B (see the summary); merge; then F2C.01.

**F2.24a done (2027-01-01, `feature/f2-24a`, PR #205, merged, `main` green on the three platforms):** the guides for the end of Phase 2B. AL1–AL5 of the analysis approved as recommended: F2.24 is split into **a** (the guides) and **b** (milestone M2B, roadmap and SCALETTA), and a short block **F2C** (the signs that can be drawn but not written) comes before Phase 3. Written: the first chapter split into four (introduction, reading and selecting, writing music, projects and files), a new chapter *Your first piece* whose keys are typed and checked by `crates/app/src/screenshots/first_piece.rs`, outdated passages corrected, the edition "Phase 2B". **Found while writing, for F2C:** no command writes articulations, grace notes, clef changes, tempo marks, repeats or the title, and cut, copy and paste do nothing in the score. `User-visible: yes`.

**F2.23b done (2027-01-01, `feature/f2-23b`, PR #204, SCALETTA v1.93; next: F2.24):** grace notes find the note they take their time from with an index (`playback`, `perform/voice_notes.rs`) instead of searching all the notes of the instrument (D5). AK1–AK5 of the analysis approved as recommended. Instructions of the whole performance, 1 000 bars of one instrument: with 4 000 acciaccaturas 969 → 67 M, with 4 000 appoggiaturas (new case) 204 → 53 M; the other cases within 0.1 %, except the update after a note among graces, +3 % (0.52 M). What is played does not change: in test builds every answer is compared with the old searches, on random scores. `User-visible: no`. F2.23 is complete.

**F2.23a done (2027-01-01, `feature/f2-23a`, PR #203, SCALETTA v1.92; next: F2.23b):** the budgets of ADR-0007 in milliseconds. AJ1–AJ8 of the analysis approved as recommended: F2.23 is split into **a** (measure, change nothing) and **b** (fix only what the owner chooses from the numbers). Written: `cargo xtask timings` (example `timings` of `orchestra-app`, release build, never in CI), `--heavy`, `--window` (a real window that scrolls and zooms by itself); the prepared windows of `notation_view` moved to `benches/steps/`, shared by both; cases `plain_part`, `graces` and `long_notes` in `playback`'s `perform` (D5, D6). Results in ADR-0007, "Measurements": the normal score is within every budget; on the heavy one a new key, an instrument added, the spacing, a new meter, the rewrite of 60 bars, the worst opening and the worst update after a dynamic are over the targets. About 4 instructions per nanosecond, not 1 or 1.5. ADR-0029 corrected: the development machine is weaker than the reference laptop. No change to the program. `User-visible: no`. In a real window, run by the owner: scrolling 165 frames/s, zoom 136, worst frame 10.1 ms, warm start 27 ms, 32 MB with an empty project. **Owner's choices:** F2.23b fixes only the search of the grace notes (D5), after its own analysis; the overruns of the heavy score and the long notes (D6) stay as they are; the spacing is looked at again when it has a dialog.

**F2.22b4 done (2027-01-01, `feature/f2-22b4`, PR #202, SCALETTA v1.91; next: F2.23):** common time (C) and cut time (cut C), AI1–AI8 approved by the owner as recommended (precisions of ADR-0066, ADR-0018 §7, ADR-0029 "version 9", ADR-0056 R72). PR #200 (F2.22b5) and #201 (`zbus` 5.19.3) merged, `main` green on the three platforms, macOS included. Written in `core-time`: `MeterSymbol` in `MeterChange`, a sign on another meter refused (`SymbolOfAnotherMeter`); in `core-model`: `C` and `C|` read and written (`parse_meter`, `meter_sign_text`), the sign alone changed also over a bar repeat; in `io`: **format version 9** (`symbol`, migration `v8 → v9`, golden `v9/`); in `notation-layout`: one glyph on the middle line; in `app`: two rows in *Time signature…*, the grouping kept from 4/4 to C, name and numbers read aloud; six languages, glossary `common_time` (review), screenshot `score-window-cut-time`, both guides. No benchmark of its own. `User-visible: yes`. **Left for later:** the cut C for 4/2 (SCALETTA's "Oltre"). The owner checked the step by hand and confirmed its details.

**F2.22b5 done (2027-01-01, `feature/f2-22b5`, PR #200, SCALETTA v1.90):** two refinements of pickups, approved by the owner as recommended (precisions of ADR-0066 after AH14). In `core-model`, `bar_properties.rs`: a bar made a pickup, or a pickup made shorter, loses first the silence at the start common to all the voices with notes, then the rests at the end (`shrink_at_start`), with the marks moved along; when a mark would find no place nothing moves and the + shows (`marks_fit`). In `app`, `bar_dialog.rs`: *Exclude from the measure count* goes off with another kind also when the dialog is opened again on an uncounted pickup. No file format change, no new texts. `User-visible: yes`. PR #200. The owner's hand test found that a staff without notes kept the pickup's short rest when the bar was normal again: fixed (a silent voice's rests are measured against the end the bar had before). The detail of the marks without a place is confirmed (2027-01-01). The hand test of the fix is ok. `zbus` moved to 5.19.3 for RUSTSEC-2026-0752 (PR #201, ADR-0038 S10). **Next:** F2.22b4 (C and cut time, with a file format change), after an analysis.

**F2.22b3 done (2026-12-31; PR #199 merged, `main` green on the three platforms, macOS included; next: F2.22b5, two refinements of pickups, then F2.22b4):** irregular bars and bar numbers (AH11–AH14 of ADR-0066, approved with F2.22b). PR #198 (F2.22b2) merged on 2026-12-31, `main` green on the three platforms, macOS included. Written in `core-model`: `bar_properties.rs` (`Command::ResizeBar`: a new length with the rests following it, notes never removed; `bar_fullness`; the refusal `LengthInBarRepeat`); in `core-time`: an uncounted pickup leaves number 1 to the next bar (precision of ADR-0018 §5); in `notation-layout`: `numbers.rs`, the numbers at the start of the systems, written again without placing the systems when bars come or go; in `app`: *Format → Measure properties…* (116 actions, no key), `bar_dialog.rs`, the + and − on the screen, the reading of one selected bar, six languages, glossary `bar_properties` and `pickup` (review), two screenshots, both guides. Benchmarks against `main` (every normal case of `layout`, `notation_view` and `editor`, six heavy ones): the most are `idle_work` +4.2 % / +3.2 %, `pages` normal +4.1 %, `repaging` dynamic +3.9 % / +4.2 % (normal / heavy), all under the 5 % limit. No file format change. `User-visible: yes`. The owner's hand test is ok and the details are confirmed (2026-12-31); at the owner's request a pickup made longer or normal gets its rests at the start, its notes staying before the barline, a pickup without notes has rests of its own length instead of a whole-bar rest, and bars put in at the start no longer leave a second time signature (precision of ADR-0026 §6). PR #199. **Open:** translations to review. **Next:** F2.22b4 (C and cut time, with a file format change), after an analysis.

**F2.22b2 written (2026-12-31, `feature/f2-22b2`):** meters and beats from the window (AH5–AH10 of ADR-0066, approved with F2.22b). PR #197 (F2.22b1) merged on 2026-12-31, `main` green on the three platforms, macOS included. Written in `core-model`: `meter_input.rs` (texts, groupings to offer, the commands for a selection), `Selected::Meter`, the whole-bar rests kept in `rewrite.rs` (AH8, a precision of ADR-0026 R6), the refusal `MeterInBarRepeat`; in `notation-layout`: the drawn time signatures carry their bar; in `ui`: `set_default_enabled`; in `app`: two actions (115), `meter_dialog.rs` and `window/meter.rs`, double click and Delete on a time signature, six languages, glossary `group_beats` (review), two screenshots, both guides. The sentence of AH7 in the ADR was inverted: corrected. Benchmark `meter_step` (normal / heavy, instructions): 72.55 M / 285.07 M, about 48 ms on the normal score, just within the 50 ms from input to frame: to measure in F2.23 with ADR-0026 R11. The first CI run refused `rewrite_meter` (+17 % / +20 %); after measuring only the rests it is about +2 % / +4 %. No file format change. `User-visible: yes`. PR #198. The owner's hand test is ok and the details are confirmed (2026-12-31, SCALETTA v1.88). **Open:** translations to review; C and cut time, not in the model yet (new step F2.22b4, with a file format change). **Next:** F2.22b3 (AH11–AH14).

**F2.22b1 written (2026-12-31, `feature/f2-22b`):** bars put in and deleted from the window. The owner approved the split of F2.22b (b1 bars, b2 meters, b3 irregular bars and bar numbers, a PR each) and AH1–AH14 as recommended (precisions of ADR-0066; AH5 = A, AH13 = A). Written in `core-model`: `bar_input.rs` (`Command::AddBars`, bars with their whole-bar rests; `delete_bars_commands`; `Selection::bar_span`; the refusal `InsertInBarRepeat`); in `app`: four actions with MuseScore's keys, the *Add → Measures* submenu, the *Insert measures…* dialog (`bars_dialog.rs`), readings and refusals in six languages, glossary `insert_bars`, two benchmarks, two screenshots, both guides. PR #196 (F2.22g) merged on 2026-12-31, `main` green on the three platforms, macOS included. The owner's first hand test found the page blank after a deletion: a mistake of the incremental system breaking (`breaking.rs`), there since F2.20, which lost the systems when bars went and no measure changed; fixed, and the tests of `notation-layout` now check that every bar is on a system. The owner's second hand test is ok, the details are confirmed (2026-12-31, SCALETTA v1.87); PR #197, merged.

**F2.22g written (2026-12-31, `feature/f2-22g`):** the two- and four-bar repeat signs from the window. PR #195 merged (2026-12-31, it contains #194), `main` green on the three platforms, macOS included. The owner approved AG1–AG10 of the analysis as recommended (precisions of ADR-0066; AG2 = A, AG7 = A, AG8 = A; ADR-0056 R70–R71). Written in `core-model`: `Command::RepeatBars { range, span }`, `BarRange::for_bar_repeats`, `Document::bar_repeat_sign`, `Selection::bar_repeat_sign` (was `bar_repeat_cell`) and `select_bar_or_sign`, `bars_inside_repeat_signs`; errors `BarRepeatGroup`, `BreakInBarRepeat`; the arrows cross a sign in one step. `notation-layout`: `repeat_sign.rs` (the sign on its middle barline, drawn by the row), `Cell::repeat`, two more glyphs, bars held on one system in the breaking (`SPLIT_COST`). App: submenu *Add → Measure repeats* with three commands, no default keys; 109 actions. Six languages, glossary `bar_repeat` (review). No file format change. Tests: model +5, `tests/systems.rs` +4, `tests/note_input.rs` +1, the property test and the engraving oracle with the three signs. Benchmark `repeat_two_bars_step`: 7.68 M / 98.33 M (normal / heavy, instructions). Screenshot `score-window-repeat-two`; both guides. `User-visible: yes`. The owner checked the step by hand and confirmed the details (2026-12-31; PR #196). **Next:** F2.22b. **Open point:** a file may hold a two- or four-bar sign whose source lies under a one-bar sign: it plays silence (`playback/src/unroll.rs`, `staff_contents` looks one step back only) and `validate` does not say so; the window cannot write it. To be decided (SCALETTA D28): refuse such a file or play the bars behind the sign.

**Benchmark job (2026-12-30):** the comparison of ADR-0017 took 73 minutes on a usual runner and was cancelled at its limit of 90 on a slow one. The limit goes to 150 (`fix/bench-timeout`, PR #194). **ADR-0069 (Accepted, AF1–AF8 as recommended; `feature/bench-shards`, on top of F2.22e3b):** four shards in parallel and no second measurement of the same code. Written: `xtask/src/shards.rs` (the table, the key), `cargo xtask bench --shard <n>/4 [--marker-key]`, the `bench-shard` matrix and the summing `bench` job in `ci.yml`; the four shards were checked to cover the 255 cases exactly once. First CI run (52841136321): 21 minutes for a shard on a usual runner, 29–30 for the three that got one about 35 % slower, same 255 cases and regressions as the single job. Third run (52854364607), with the 5 % limit on: green, 14, 16, 22 and 27 minutes. In the second, installing Valgrind took 25 minutes on one runner instead of seconds (a slow download): if it happens again, give that step a limit and a retry. That run also compared with an old commit, because after PR #193 the branch and `main` had two merge bases and git takes one: after merging the branch under a stacked one, merge `main` into the stacked one. **To look at:** `phase::edit` *daw_heavy* counts +3.4 % and `layout::rebreaking` *note_normal* +1.3 % against a base with the same program code, so part of the 5 % margin is the difference between the two builds, not the code.

**F2.22e3 merged (2026-12-30, PR #192 and #193).** The owner also accepted two regressions of F2.22e3b, which the trailer meant for e3a's seven had let through: `instruments_step` normal +5.6 %, heavy +7.0 %. The violin added by the dialog now has its abbreviation, printed left of the later systems, so they are laid out again; without it the normal case is back at the old count (measured). Working rule of the owner: while the benchmarks run, work goes on with the next approved step on a stacked branch.

**F2.22e3b written (2026-12-29, `feature/f2-22e3b`, on top of F2.22e3a):** the abbreviations of the thirty instruments in the six languages (table and AD1–AD5 approved by the owner) and the dialog that changes an instrument's two names (AE1–AE8 approved): a double click on a name in the score, or *Names…* in the Instruments dialog. Written: `ui`: `DialogSpec::checked`, a dialog its default button does not close; `notation-layout`: `hit::name_at`; `app`: `names_dialog`, names and abbreviations in the plan of the Instruments dialog; texts and glossary (`instrument_abbreviations`, `instrument_names_dialog`); both guides (*Names*) with the screenshot `names-dialog`. No new benchmark: the change is measured by `renaming` (F2.22e3a). No file format change. `User-visible: yes`. The owner confirmed the three details at the end of the precisions of ADR-0068 and checked the step by hand (2026-12-29). **Next:** F2.22g.

**F2.22e3a written (2026-12-29, `feature/f2-22e3a`, on top of F2.22f2):** the names of the instruments on the score. The owner approved AC1–AC10 of the analysis as recommended and the split of F2.22e3 into **e3a** (this step: model, file, engraving) and **e3b** (the abbreviations in the six languages, the dialog that changes the names). Written in `core-model`: `Instrument::abbreviation`, `Command::RenameInstrument` (`Edit::SetNames`, `ChangeSet::names_changed`, error `BlankInstrumentName`). `io`: **format version 8** (`abbreviation` in a track, migration `v7 → v8`, golden `v8/`). `text`: Source Serif 4 Regular in the program (235 KB; precision of ADR-0057). `notation-layout`: module `names` (full names before the first system, short ones before the others, indentation, long names on several lines, ♭ ♮ ♯ from Bravura), two widths in the breaking (`BreakSetting::first_width`), `ItemKind::NameGlyph`. The example score of the screenshots has real names. Both guides. Tests: model +2 and the renaming in the property test, `tests/names.rs` (8), the renaming in the engraving oracle. The reference scores' fingerprints changed by the version byte alone (checked). Benchmark `renaming` (the worst case, normal / heavy, instructions): 4.0 M / 108 M (after the fix below). `User-visible: yes`. The owner confirmed the four details at the end of the precisions of ADR-0068 and checked the step by hand (2026-12-29). **Next:** F2.22e3b.

**F2.22e3a, benchmarks fixed (2026-12-30, `feature/f2-22e3a`):** the CI's bench job had failed on PR #192 (23 of 58 `notation_view` cases over +5 % against `main`), for two reasons. (1) `ui::score::record_text` read every item once per face at every frame: now one pass over the items' kinds (scroll, zoom, click, note entry back within −1 % and +1.6 % of `main`). (2) A narrower first system moves the later breaks more often: on the heavy score, emptying two bars near the start changes 29 systems instead of 1 (checked equal to a fresh breaking: not a bug), and each system out of sight is estimated. `vertical::estimate` now finds the staves' distance from the ink boxes instead of comparing every column (same result to the bit, property test). Still over the limit against `main`, in millions of instructions: `clear_range_step` heavy 7.9 → 22.0 (+179 %), `break_step` heavy 12.6 → 17.0 (+36 %), `spelling_step` normal 5.2 → 6.6 (+27 %) and heavy 22.1 → 26.3 (+19 %), `slur_step` normal 2.5 → 2.8 (+10 %) and heavy 8.0 → 9.6 (+20 %), `repeat_bar_step` heavy 85.5 → 94.7 (+11 %): more systems really change. **Accepted by the owner** (2026-12-30, `Bench-regression: accepted`); `repeat_bar_step` heavy, about 63 ms against the budget of 50 (57 on `main`), is to be looked at in F2.23. In the same branch, `zbus` 5.19.2 and `zvariant` 5.15.2 for the new advisories RUSTSEC-2026-0740 and 0741 (ADR-0038 S9). `User-visible: no`.

**F2.22f2 written (2026-12-29, `feature/f2-22f2`, on top of F2.22f1):** slurs and the spelling of one note (AB7–AB10, precisions of ADR-0066). Written in `core-model`: `slur_input.rs` (`slur_commands`, `slur_between`, `slur_side_command`, `Selection::slurs`, error `NoNoteToSlur`), `next_spelling_commands` in `key_input.rs`. App: S (a selection; opened and closed in note input, with a curve beside the caret), X on slurs (*Flip direction*, the side read from the curve on screen), J; 107 actions. Six languages, glossary `slur_actions`, `next_spelling` (review). No file format change. Tests: model +7 and one step in the property test, `tests/note_input.rs` +4. Screenshot `score-window-slur`; both guides. Benchmarks (normal / heavy, instructions): `slur_step` 2.48 M / 7.91 M, `spelling_step` 5.17 M / 21.78 M. The owner confirmed the details at the end of the precisions and checked the step by hand (2026-12-29), all well.

**F2.22f1 written (2026-12-29, `feature/f2-22f1`):** dynamics and hairpins from the window. F2.22e2 merged (PR #189, 2026-12-29), green on the three platforms, macOS included. The owner split F2.22f into **f1** (this step) and **f2** (slurs, the spelling of one note) and approved AB1–AB10 of the analysis as recommended (precisions of ADR-0066). Written in `core-model`: `dynamic_input.rs` (`DynamicMark::from_text` and `text`, `dynamic_commands`, `hairpin_commands`, `Selection::dynamic`, `has_dynamic`, `has_hairpin`: existing commands planned for one transaction). App: `dynamic_dialog.rs` (Primary+D), submenus *Add → Dynamics* and *Add → Hairpins*, `<` and `>`; 105 actions. Six languages, glossary `dynamic_actions` (review). No file format change. Tests: model +7 and one step in the property test, `tests/note_input.rs` +4. Screenshots `score-window-dynamics`, `dynamic-dialog`; both guides. Benchmarks (normal / heavy, instructions): `dynamic_step` 1.67 M / 5.63 M, `hairpin_step` 1.74 M / 7.24 M. The details settled while writing were confirmed by the owner on 2026-12-29. The owner's check by hand is done (2026-12-29), all well.

**F2.22e2 written (2026-12-27, `feature/f2-22e2`):** the *Instruments…* dialog. The owner approved AA1–AA9 of the analysis as recommended (precisions of ADR-0068). Written in `ui`: `Ui::open_large_form`, headings, double click/Space and Delete in `ListBox`, `Label::status`. App: `instrument_dialog.rs` with its `plan.rs` (the list the score will have, in order and numbered; one undo step on *OK*), `notation/notice.rs` (what an empty score shows), action `notation.instruments` (key I, first in the Add menu; 90 actions); names of the 30 instruments in six languages, four glossary entries. `core-model`: `InstrumentKind::position_among`. The example `empty-piano` is gone. **Fixed on the way:** Tab onto a list longer than its area scrolled back to the first rows (`Widget::focus_part`). No file format change. Tests: `tests/instruments.rs` (6), units of the plan and of the names, `ui` +2. Benchmark `instruments_step` (normal / heavy, instructions): 52.85 M / 1531 M, everything engraved again as for a new key (F2.23). Screenshots `empty-score`, `instruments-dialog`; both guides. `User-visible: yes`. The owner's check by hand is ok. **Open:** review of the instrument names by native speakers. **Open, not of this step:** RUSTSEC-2026-0724 (`zbus` 5.19.0, local denial of service, fixed only in zbus 6.9.0) is ignored in `deny.toml` by the owner's decision until AccessKit moves to zbus 6 (ADR-0038 S8). **Benchmark accepted by the owner (2026-12-29):** `language_change` 13.55 M → 16.98 M instructions (+25%): the notice of an empty score is laid out and drawn again in the new language (about 3.2 M; the new texts 0.25 M); about 10 ms estimated of the 50 ms budget, only when the language changes; the other 242 compared benchmarks within +0.4%. SCALETTA v1.79. **Next:** F2.22f, then F2.22e3 (names on the score).

**F2.22c1 written (2026-12-22, `feature/f2-22c1-editing`):** editing the selection. The owner approved the analysis of F2.22c: split into **c1** (this step) and **c2** (voices, tuplets, stem direction with file format v6), choices L1–L8 as recommended (precisions of ADR-0066; L6 also a precision of ADR-0050 DG5). Written in `core-model`: `Command::ChangeDuration` (keeps the event's IDs; shorter → rests by the beats, longer → overwrite as `Overwrite`, across barlines a tie chain through `rewrite::write_parts`, now taking `BarId`s; tuplet member refused), `Command::TieForward` (tie to the same pitch right after, toggle, `DocumentError::NothingToTie`), `fill_after` (step 6 of `overwrite`, shared), `Editor::history_state` (a new state per transaction, undo/redo give back theirs). App: actions `delete` (Edit menu, Delete / Backspace on macOS, notation context), `double_dot` (no default key), `tie` (`+`); `change_durations`, `delete`, `tie`, `run_transaction` (several commands, one undo step), `say_refusal` + `reading::refusal` (L7); `InputValue { base, dots }`; after undo/redo the touched events selected in score order, an undo moves the caret to the first (L5); `sync_edit_actions` follows the selection (called after every score batch); `OpenProject` compares the history state (`Job::Write`/`JobAnswer::Written` carry `state`), modified also while a gesture is open. Texts: 6 messages in six languages, glossary `editing_actions` (review). Tests: model (4 new, property test with both commands), editor history state, `tests/note_input.rs` +4, undo test updated to L5, keyboard counts (65 actions). Benchmarks `delete_step`, `duration_step`: 3.19 M / 8.31 M and 2.14 M / 6.11 M instructions normal / heavy (≈ 2 / 5.3 ms, 1.4 / 3.9 ms); the others within 0.5 %. Screenshot `score-window-tie`; both guides: *Editing what you wrote* / *Modificare ciò che hai scritto*. `User-visible: yes`. The owner checked it by hand on 2026-12-22; SCALETTA v1.63. Merged (PR #177).

**F2.22a2b written (2026-12-22, `feature/f2-22a2b-chords-pitch`):** chords and pitch in the window. F2.22a2a merged (PR #175), `main` green on the three platforms. The owner approved K1–K8 as recommended (precisions of ADR-0066). Written: `core-model` `Selection::notes` and `Selection::has_notes` (a note, a chord's notes, every chord's notes of a range); 17 actions in the `notation` context (`add_a` … `add_g` Shift+letter, `interval_2` … `interval_9` Alt+digit, only in note input; `octave_up`, `octave_down` Primary+↑/↓, always enabled); ↑/↓ alone taken by the score's column when the selection names notes (`Highlight::pitched`, `WindowMessage::ScorePitch`), otherwise they scroll; `add_to_chord` (one `ChangeEvent` `AddNote`, the added note selected alone, caret unchanged) and `shift_pitch` (one `ShiftPitch`) in `window/note_input.rs`; `NotationView::read_selection`, called by `follow_edit` when the selection did not change, so the new pitch is read (K5). Texts: 17 names in six languages, glossary `chord_pitch_actions` (review). Tests: `tests/note_input.rs` +3, `navigate` +1, registry and keyboard tests updated (62 actions), the scrolling test of `tests/notation.rs` now starts from nothing selected. Benchmark `pitch_step`: 2.14 M / 6.15 M instructions normal / heavy (≈ 1.4 / 4 ms); the others unchanged (< 0.4 %). Screenshot `score-window-chord` (the note-input scenes share `record_typed`); both guides: section *Chords and pitch* / *Accordi e altezza*, the ↑/↓ sentence of *Selecting with the keyboard*, the guide's status. `User-visible: yes`. The owner checked it by hand on 2026-12-22; SCALETTA v1.62. Merged (PR #176), `main` green on the three platforms (macOS got no runner on the pull request twice, ADR-0030; green on `main`).

**F2.22a2a written (2026-12-22, `feature/f2-22a2a-note-input`):** note input in the window. F2.22a1 merged (PR #174) and `main` green on the three platforms, macOS included. The owner approved the analysis of F2.22a2 (choices J1–J12, recorded as precisions of ADR-0066) and split it into **a2a** (this step) and **a2b** (chords and pitch: Shift+letter, Alt+digit, ↑/↓, Primary+↑/↓). Written: `app/src/window/note_input.rs` (the caret and the duration as window state; N, the digits, the full stop, A–G, 0, ←/→ by stops selecting the event there, Escape leaving the mode then clearing the selection; one ordered `ScoreInput` list for clicks, moves, Escape and note input; `run_edit`/`follow_edit` the one path of every change, `MainWindow::execute` included; Undo and Redo wired to the editor; `sync_edit_actions` enabling note input's keys only in the mode and Undo/Redo only with a step); 19 actions in the `notation` context (`in_score_once` for the toggles and durations, which never repeat); `notation/caret.rs` (`CaretMark`: the line before the leftmost glyph of the event under the caret, found while recording, and the duration composed of Bravura's glyphs, in `ink-selected`, J7); `NotationView::show_caret`; `reading::note_input` ("Note input, quarter note", "Note input off", the duration); `WindowMessage::ScoreEscape`; `Caret::event` in `core-model`; `orchestra_test_scores::empty_piano` and the example `empty-piano` for the check by hand (J11). Texts: 21 messages in six languages, glossary `note_input`, `note_input_actions` (review). Tests: `tests/note_input.rs` (6, real key presses), `caret.rs` (2), `Caret::event`; registry and keyboard tests updated (45 actions). Benchmark `note_entry` (`notation_view`): 3.20 M / 8.33 M instructions normal / heavy, key to recorded frame (≈ 2 / 5.5 ms on the reference laptop). Screenshot `score-window-note-input`; both guides: section *Writing notes* / *Scrivere le note*, the Ctrl+Z bullet and the guide's status. **Open:** a refused entry (inside a tuplet, a bar repeat) changes nothing and says nothing: feedback for refusals to decide (F2.22c or later). The owner checked it by hand on 2026-12-22; SCALETTA v1.61. Merged (PR #175), `main` green on the three platforms.

**F2.21c1 written (2026-12-16, `feature/f2-21c1-score-paper`):** the score's paper. F2.21b merged (PR #168), `main` green. The owner split F2.21c into **c1** (the paper) and **c2** (selection), approved W1–W5 as recommended, then asked for a paper chosen apart from the theme and light by default: this reverses ADR-0014 §4, so **ADR-0062 Accepted** (SP1–SP6; supersedes ADR-0014 §4's first sentence, amends ADR-0037's precision of F2.21a1, ADR-0050 DG6/DG9, ADR-0041 S3). Written: `orchestra-ui` `ScorePaper` (*Light* default, *Dark*, *Follow theme*; `resolve`), `ThemePair::drawn` (the shown half with the paper's half's `paper` and `ink`), `ThemeState` keeps the paper and the drawn instance (redraw only when it changes), `WindowRequest::SetTheme` and `WindowOptions` carry the paper; `orchestra-io` settings **version 3** (`theme.paper`, migration `v2 → v3` writing `"light"`, golden `settings-v3/`); app: `PreferencesMessage::Paper`, `PAPERS`, `Effect::Theme(pair, mode, paper)`, `theme_from_settings` returns the triple, `paper_to_settings`, *Score paper* group in the Appearance section between Mode and Blinking cursor; texts in six languages (`prefs-paper`, `-light`, `-dark`, `-theme`; glossary `score_paper_choice`, source `firefox-web-appearance`, `review = true`); screenshots: `theme()` with the default paper (score scenes now on light paper), new `score-window-dark-paper`; both guides (Light and dark appearance, Appearance). Tests: `ScorePaper`, `drawn` over every pair, `ThemeState` with the paper, the migration's cases, golden v2 through the migration and v3 byte for byte, the round-trip property with the paper, the Preferences' unit test and the keyboard round of `tests/actions.rs`. No hot path changed (the drawn instance is computed on a change of choice, never per frame). `User-visible: yes`. SCALETTA v1.54 approved by the owner (F2.21c split, F2.21c1 ✅, note in F2.21c2); PR #169. **Next:** F2.21c2 (selection; its colours must read on both papers).

**F2.21b written (2026-12-13, `feature/f2-21b-lazy-systems`):** lazy systems (ADR-0056 EG6). F2.21a2 merged (PR #167), `main` green on the three platforms. Measured first: on the heavy plain score `Engraver::new` (S1, S2) is ≈ 250 ms and placing the 343 systems ≈ 105–140 ms on the development machine, so EG6 alone takes about a fifth off the opening; told to the owner, who approved L1–L7 as recommended (estimate from the cells' ink, view kept still on the first system in sight, margin of one viewport, idle work in slices on the UI thread through the existing wake-up, `PageView` without a clock, oracle and benchmarks, `User-visible: no`). Written: `notation-layout` `PageView::new_lazy`, `place`, `place_pending` (outwards from a system, budget in cells), `waiting`, `is_lazy`; `PlacedSystem::row` is now `Option<PlacedRow>` with `is_placed`; `PageUpdate::waiting`; a touched system of the same bars keeps its height while it waits; `line::estimate_row` and `vertical::estimate` (shared `fill_boxes`, `column_of`; `CellInk::reserve`). Precision of ADR-0056 (R66–R69) and of ADR-0061 (NV10–NV12). App: `ScoreState` lazy, `system_span`, `systems_between` (binary searches); `NotationView::follow` (in sight ± one viewport ± one system, then a frame), `work` (`IDLE_BUDGET` = 300 cells), `finish`, `waiting`, the anchor kept still by moving the scroll offset; `MainWindow::follow_view` after layout, input, assistive and system-menu actions, edits and `advance`; `next_wakeup` at once while systems wait; `finish_view` for the `score-window` scene and the tests; `SystemWidget` records nothing for a waiting system. Estimate measured: mean error 2–3 % (plain) and 4–7 % (full), 15 % at worst, almost always short. Tests: `notation-layout/tests/lazy.rs` (5), the oracle follows a lazy view (1 500 cases by hand), `app/tests/notation.rs` (4 new, 1 changed: an edit out of sight now waits). Benchmarks: `layout/lazy_pages` 7.7 M normal / 215 M heavy (eager `pages` 566 M heavy); `notation_view/open` 63.9 → 54.3 M normal, **1 946 → 1 603 M heavy** (≈ 1.07 s on the reference laptop), new `idle_work` 5.3 M / 6.5 M, `scroll_step` and `zoom_step` +0.3–0.6 %. `User-visible: no`. **Open for the owner:** the heavy score still opens in ≈ 1.07 s, almost all S1 and S2 (kept at once by EG6); lazy cells would need a new ADR (proposed as a note for F2.23). **Next:** F2.21c (selection, "always white paper"), split into F2.21c1 and F2.21c2.

**F2.21a2 written (2026-12-12, `feature/f2-21a2-notation-view`):** the notation view. F2.21a1 merged (PR #166), `main` green. The owner approved V3–V5, V7, V8 of F2.21a as recommended, then **ADR-0061 Accepted** (2026-12-12, NV1–NV9). Written: `crates/app/src/notation/` (`mod.rs`: `ScoreArea` now a container, `NotationView`, `ZoomRequest`; `score.rs`: `Score`/`ScoreState` shared through an `Rc` with a `RefCell`, `ZOOM_STEPS` 25–400 %, `ACTUAL_SIZE`, `PIXELS_PER_MM` = 96/25.4, `ColumnLayout` with `paper_of`/`point_of` for the zoom's anchor; `widgets.rs`: `PageColumn` (Document node, Primary+wheel → `WindowMessage::Zoom`), `PageWidget` (`paper` + `border`), `SystemWidget` (one segment per system, `record_items` in `ink`)); `MainWindow::notation`, `execute` (an edit followed by the view: the path of F2.22), `zoom`, `actual_size`, `open_document` (scenes and tests); `ProjectFlow::take_replaced` (new, opened or recovered document → the view is built again at 100 %, at the top); three actions *Zoom in* (Primary+=, Primary++), *Zoom out* (Primary+-), both repeatable, *Actual size* (Primary+0) in the View menu after a separator; `orchestra-ui` `AccessRole::Document`; `notation-layout` `PageUpdate::placed_systems` (which systems were placed again, so only those are recorded again). Texts in six languages: the three menu items with mnemonics, `score-view`, `score-view-pages` (plural); glossary `zoom_in_out` (MuseScore's words, `review = true`), `actual_size` (Firefox's, MuseScore says "Zoom to 100%", `review = true`), `page`, mnemonics updated, source `firefox-zoom`. Scene `score-window` (the demonstration score at 75 %), both guides' new section *The score* / *La partitura* and the zoom's shortcuts. Tests: `tests/notation.rs` (8), unit tests in `score.rs` (2), the window's, actions', keyboard's and screenshots' tests updated (18 actions). Benchmark `notation_view` (instructions, 1280 × 800): open 63.9 M normal / 1 946 M heavy, scroll step 0.68 M / 1.82 M, zoom step 0.75 M / 2.70 M. The bench job then caught `language` tripled (10.3 → 30.3 M): the page filled through the scroll area's clip mask; fixed in `orchestra-ui`'s renderer (`fill_device_rect`: under a single rectangular clip, rectangles, outlines and straight lines are intersected with it and filled without a mask, same pixels, new test in `tests/draw.rs`) → 11.35 M, the remaining +9.8 % (the paper and its border actually drawn) **accepted by the owner** (`Bench-regression: accepted`, 2026-12-12). `User-visible: yes`. **Open for the owner:** opening the heavy score costs ≈ 1.3 s on the reference laptop (every system engraved and placed): F2.21b (EG6) is the answer; a scroll step is far below a frame. **Next:** F2.21b (lazy systems, EG6).

**F2.21a1 written (2026-12-11, `feature/f2-21a1-main-window`):** the main window. F2.20b2 merged (PR #165), `main` green on all three platforms. The owner split F2.21 into **a** (the view in the window; a1 window and colours, a2 the notation view), **b** (lazy engraving, EG6) and **c** (selection, "always white paper") and approved V1–V9 as recommended. Written: `demo.rs` (≈2 300 lines) split into the module `crates/app/src/window/` (`mod`, `texts`, `frame`, `flow`, `prefs`, `app`), its type `MainWindow`, the link between the program's parts (V2); the demonstration's content removed (V1: Playback preview, *Track name*, `StaffPreview`, the splitter, six catalogue keys in six languages), the window is now the menu bar and the **score area** (`notation::ScoreArea`, `surface-sunken`, filled by the notation view in a2). The editing context menu moves to every text field of the Preferences (shortcuts' search, theme name and colour values) through `PreferencesTexts::set_field_menu` and `preferences::with_menu`. Found on the way, fixed in `orchestra-ui`: a dialog's root consumed every pointer button, so a field inside a dialog never opened its context menu by the pointer; it now leaves the secondary button unhandled. Colours (V6): tokens **`paper`** and **`ink`** in the 20 instances (light: white paper, Parchment `#fdfbf6`, ink = `text`; dark: paper = `surface-raised`, ink = `text`), the 32nd contrast pair ink on paper at **7:1** (`ContrastKind::Notation`), the editor's rows *Score paper* / *Score ink* in six languages (glossary `score_paper_ink`, research on MuseScore's catalogues, `review = true`); ADR-0037 precision F2.21a1. Screenshots: `demo-window` and `demo-tooltip` gone, `menu-bar` and `context-menu` (now on the Keyboard section's search field) renamed, `main-window` new; both guides gain "The main window", the paper and ink rows, and lose the demonstration's wording. Tests: `tests/window.rs` (was `demo.rs`), the search field's menu, the menu kept after a change of language, the score area in the screenshot, ink ≥ 7:1 in every instance, a field's menu in a dialog (`orchestra-ui`). `User-visible: yes`. **Next:** F2.21a2 (the notation view: pages, systems, zoom, scrolling, ADR-0061).

**F2.20b2 written (2026-12-11, `feature/f2-20b2-spacing-engraving`):** the engraver reads the spacing. F2.20b1 merged (PR #164), `main` green on all three platforms. The owner approved Z1–Z4 as recommended: the density and a bar's factor are a **scale** kept by `BarColumns` and applied to the force by every reading (Z1, option B: scaling every `inv` of a bar leaves its minimums unchanged, so the scaled bar under F is exactly the unscaled bar under k·F; O(1) a bar, no cell read); the contrast and the padding are a `SpacingRule` given to `BarColumns::build`, and a change of either builds every bar's columns again from the cached cells (Z2; the constants `SPACING_A` and `PADDING` are gone, the defaults give the same bits, the golden numbers did not move); `Engraver::apply` reports rescaled bars like changed bars (`Update::rescaled`), so the breaking and the page view redo only what moved, and a spacing edit no longer places every system (Z3); force 1 is the natural spacing at the chosen density (Z4). ADR-0060 gains the precision of SP8 (SP8a–SP8d). Tests: `tests/spacing.rs` (6), the oracle's op 30 (15 000 cases by hand). Benchmarks (instructions): a factor on 16 bars costs the engine 0.02 M (normal) / 0.08 M (heavy), the breaking 1.2 M and the page view 11.7 M on the heavy score; the density 0.25 M in the engine, then the whole breaking again (73 M); the contrast 15.9 M (normal) and **543 M on the heavy score** (every column rebuilt, about half a second: noted for F2.23). No existing benchmark moved by more than 1 %. `cargo deny` warns about a yanked `pin-project-lite` 0.2.18 (not an error, unrelated to this step). `User-visible: no`. **Next:** F2.21 (the notation view), once the PR is merged.

**F2.20b1 written (2026-12-10, `feature/f2-20b1-spacing-model`):** the spacing as an engraving choice, model and file. F2.20a4 merged (PR #163), `main` green on all three platforms. The owner split F2.20b into **b1** (model and file) and **b2** (engraving), approved S1–S9 as recommended, then **option 1** for the bars' factors (a property of the bar keyed by `BarId`, no ID: a passage of hundreds of bars would otherwise spend an ID per bar and cost a linear search per bar). Found in the analysis: a density factor and s₀ are the same control, so the global spacing is density + contrast (`a`) + padding. Written: `core-model` `spacing.rs` (`Spacing`, `SpacingFactor`, whole hundredths with ranges 50–200 / 30–100 / 20–100, `Violation::SpacingOutOfRange`; `Command::SetSpacing`, `Command::SetBarSpacing` over a passage in one undo step; bars inserted inside a passage join it, deleted bars and a meter rewrite drop their factors; rule 16; `ObjectRef::BarSpacing(BarId)`, `ObjectRef::Spacing`, `Initial::Spacing`), the file's **version 5** (`layout.spacing` omitted when default, `layout.bar_spacing` one record per bar in score order; migration `v4 → v5`; golden files `v5/`), the fingerprints of the six reference scores (version byte only, checked). Tests: `spacing_tests.rs` (8), the commands' property test `op` 26. **ADR-0060 Accepted** by the owner, ADR-0029 precision "Version 5". The ragged system before a forced break stays out (owner's choice). `User-visible: no`. **Next:** F2.20b2 (the engraver reads the spacing).

**F2.20a4 written (2026-12-10, `feature/f2-20a4-drawn-index`):** the index of drawn objects (ADR-0056 EG3, D10 of F2.19c1), approved by the owner as recommended. F2.20a3c merged (PR #162). Measured first: one dynamic placed again every system of the page view (29 on the normal score, about 6.9 ms; 343 on the heavy one, about 253 ms). Written: `drawn.rs` (`DrawnIndex`: every slur's instrument and bars plus the slurs of each bar; the bars of every dynamic, hairpin, ottava line and tempo mark), owned by the `Engraver` and kept in step by `apply` (slurs one by one by ID, also those on an event moved to another bar; the other kinds read again whole only when changed); `Update::drawn_spans`; `page::Touched` places again only the systems overlapping a changed object's old and new span (form, groups, a staff's first clef stay "everything"); `RowSetting::drawn`, so a page view's row reads only the slurs of its bars. Oracle: ops 28 (slurs added, removed, an event under one moved) and 29 (tempo marks), the index compared with a fresh one, placed systems compared with a placement reading every slur; three injected bugs caught. New bench `layout/repaging`: a dynamic now costs 0.68 million instructions (normal) and 2.0 million (heavy), one system; nothing else moved more than 0.7 %. ADR-0056 R65. No format change. `User-visible: no`. SCALETTA v1.48 approved by the owner (F2.20a4 ✅); PR #163. **Next:** F2.20b (customisable spacing).

**F2.20a3c written (2026-12-10, `feature/f2-20a3c-cell-profiles`):** the ink of a cell's columns (option B of F2.20a2a2, P7 of F2.20a3a). Profiling first showed the row's profile at about a fifth of placing a row, and an exact list per item too big for memory (85 % of a cell's items leave the staff); the owner chose **option A**: each `cell::Column` keeps one box above and one below the staff (`ColumnInk`, 12 bytes; 1 215 bytes per cell, ceiling 1 250), the row moves the boxes by the column's x rounded to a unit (`vertical::CellInk`) and reads them instead of the copied items. Found on the way: stems and flags in the boxes pushed staves up to 3 staff spaces apart, so they stay out and the row counts them one by one (`cell::stands_alone`, `Glyph::is_flag`); a one-unit safety widening crossed profile columns, replaced by the exact rounding. Distances: 4 of 153 grew by 0.4–1.0 staff spaces on the plain score, 1 by 0.2 on the full one. Cells first cost +18 %; the owner chose **option 3** (optimise): `f32` sums rounded once per column, no `floorf`/`ceilf`, no list of beamed stems (a `to_units` without `roundf` gained nothing and was dropped). Final: `row` −12.7 % / −1.9 %, `pages` −8.1 %, `cells` +8–11 %, `full` +6–7.5 %, key/meter update +6.5–7 %; **regression accepted by the owner** (`Bench-regression: accepted`). `tests/cell_ink.rs` (boxes hold every item they stand for, on both test scores). ADR-0056 R64. `User-visible: no`. **Next:** F2.20a4 (index of drawn objects).

**F2.20a2b1 written (2026-12-08, `feature/f2-20a2b1-groups`, stacked on PR #157):** PR #157 (F2.20a2a2) all green, macOS included, waiting for the owner's ok to merge. F2.20a2b split by the owner into **b1** (groups in the document, format v3) and **b2** (groups drawn); G1–G4 and G6 approved as recommended (SCALETTA v1.42). Written: instrument groups in the model (`group.rs`: `Group`, `GroupKind::{Bracket { barlines_joined }, SubBracket}`, `GroupSpec`; `GroupId`; `Document::groups`, `group`, `track_position`), rule 14 of `validate`, commands `AddGroup`/`ChangeGroup`/`RemoveGroup` (a bracket takes its sub-brackets; a broken rule is refused, never repaired), `ChangeSet::groups_changed`, the builder's `add_group`, `DocumentParts::groups`; the project file **version 3** (`DocumentV3.groups`, `GroupV3`, migration `v2 → v3`, golden `v3/groups` and `v3/everything`); the full preset grouped (4 groups normal, 11 heavy), fingerprints updated after checking nothing else changed. **ADR-0058 Accepted** by the owner on 2026-12-08 (with precisions ADR-0026 §14 and ADR-0029 "Version 3"); PR #157 merged the same day, PR #158 retargeted to `main`, its CI green on the three platforms; SCALETTA v1.43 approved (F2.20a2b1 ✅), PR #158 merged. Open points for the owner: no benchmark for the group commands (not a hot path); a bracket with separate barlines added to the full preset's deliberate exclusions. **Next:** F2.20a2b2 (brackets drawn, barlines through a group, G5: where a piano's brace stands inside a bracket).

**F2.20a2a2 written (2026-12-07, `feature/f2-20a2a2-staff-distance`):** F2.20a2a1 merged (PR #156), `main` green on all three platforms. The row now spaces its staves from their ink (ADR-0056 R51–R54, owner's D1–D4 and E1–E4 as recommended): `place` returns `PlacedRow { bars, staff_tops }` with `ink_extent()`; new module `vertical` (profile by columns of 0.25 staff spaces, minimums 6/5, ink margin 1.5, one distance per row; barlines joined only within an instrument, a start line through all staves, Bravura's brace as `ItemKind::Brace`); a piano's dynamics stand centred between its staves and widen the gap when they do not fit; the continuous screenshot gains a piano and stacks its strips 4 staff spaces below the previous ink. A pre-existing engine bug found by the oracle is fixed (`walk` stopped before the bar after a deleted one). `cargo xtask check` green. **Benchmark gate:** row normal +68 %, row full score +26 % (everything else within 0.1 %) after three optimisations; the owner chose option A, accept with `Bench-regression: accepted` (about half a millisecond against the 16 ms budget), and option B (each cell keeps its own profile in S1, the row merges them) is postponed to **F2.20a3**, where rows become cached systems. **Closed 2026-12-08:** SCALETTA v1.41 approved by the owner (F2.20a2a2 ✅ PR #157, the note on per-cell profiles in F2.20a3, a registry row); the macOS job, cancelled for lack of a runner, re-run. **Next:** F2.20a2b (instrument groups, format v3).

**F2.20a2a1 written (2026-12-07, `feature/f2-20a2a-staff-spacing`):** F2.20a1 merged (PR #155, with PR #154 for `serde_json`), `main` green on all three platforms. F2.20a2 split by the owner into a2a (staff distances and the piano, no file change; D1–D4 as recommended) and a2b (instrument groups, format v3); then, found before writing code, the owner chose option A and split a2a again: **a2a1** (done here) keeps a placed bar's items one list per staff, each in its staff's own coordinates (ADR-0056 R49–R50, a precision of EG9): with y from the first staff, `i16` coordinates held about a dozen spaced staves, and one mixed list lost each item's staff. Every staff draws its own barline (D4). Benchmarks against `main`: row normal +4.1 %, row of the full score −40.7 % (no more sorting items to staves by height), the rest unchanged. **Next:** F2.20a2a2 (distances, brace, piano barlines and dynamics between the staves).

**F2.20a1 written (2026-12-07, `feature/f2-20a1-voices`):** F2.20 split by the owner into a1
(several voices on a staff), a2 (staves and brackets), a3 (systems and line breaks), a4 (the index
of drawn objects); SCALETTA v1.39. Several voices on one staff with the owner's choices V1–V7 as
recommended (ADR-0056 R44–R48): stems by voice per bar, rests moved, noteheads shifted or shared,
accidentals and dots of a column together, ties and marks on the stem side; all inside the cell,
no engine or file change. The half-bar beams of 4/4 now merge per voice (a bug found by the
tests). Benchmarks below `main` after the owner's option B (cells −11 %, full engraving −7 %): two older costs found by the profile. `serde_json` 1.0.154's two new advisories (RUSTSEC-2026-0649, -0650), which made `cargo deny` fail on every branch, are fixed by 1.0.157 in PR #154 (`fix/serde-json-advisory`, the owner ran the update and the fetch, the sandbox cannot write the cargo cache), merged before this step.

### Phase 1 summary

**Written on 2026-11-08 (F1.17).** Phases 0 and 1 are done. The workspace has the musical engine,
with no interface yet:
- `orchestra-core-time`: exact rationals (ADR-0015), positions and durations, the meter map with
  beat grouping and the tempo map with gradual changes and an exact time grid (ADR-0018–0021);
- `orchestra-core-model`: the single document (ADR-0022), spelled pitches, intervals and keys with
  microtones (ADR-0023), voice content (ADR-0024), the form with repeats, voltas and jumps
  (ADR-0025), commands with one undo/redo history (ADR-0026), DAW moves with the tolerance
  threshold (ADR-0028);
- `orchestra-playback`: the unrolled path and the played notes, with dynamics, hairpins and
  attack profiles tuned by ear (ADR-0025, ADR-0027 §14–§15);
- `orchestra-io`: the project file, version 1, with golden files and migrations (ADR-0029), and
  the MIDI file export (ADR-0032);
- `orchestra-test-scores`: the reference scores and the phase benchmarks (ADR-0031).

**Milestone M1** is checked with `cargo run -p orchestra-io --example m1 -- OUT_DIR` (F1.17): it
creates the full reference score, saves and reopens it identical, prints the unrolled
performance and exports the MIDI file. After M1, a **codebase review** (2026-11-08, outside the
SCALETTA steps, see the log) removed duplicated, obsolete and slow code and unified the half-way
MIDI key rule (ADR-0033). **Next:** Phase 2A, the interface foundations, from F2.01 (SCALETTA); F2.01 is done (ADR-0036 Accepted); F2.02a is done (ADR-0037 Accepted, the theme system); F2.02b is done (ADR-0038 Accepted, the system's light/dark preference); F2.03 is done (ADR-0039 Accepted, the drawing abstraction); F2.04a is done (ADR-0040 Accepted, the window and the event loop); F2.04b is done (the system theme on Windows and macOS, and its changes followed while the window is open); F2.05 is done (ADR-0041 Accepted, `cargo xtask screenshots`); F2.06 is done (ADR-0042 Accepted: no GPU for now); F2.06b is done (ADR-0043 Accepted: `vello_cpu` dropped after a confounded comparison was found, `tiny-skia` kept with cached shadows); F2.07 (text) in progress: ADR-0044 Accepted, F2.07 done (ADR-0044: `orchestra-text`, glyph runs and the glyph cache, text contrast γ = 1.45, text tokens, the reference scene at 18.3 M instructions); merged with PR #64; F2.08 done (ADR-0045 Accepted: retained widgets); F2.09 split in four parts, F2.09a (the widgets' core) done, F2.09b, F2.09b2 and F2.09c (check box, switch, slider, the Playback preview) done and merged (PR #68); F2.09c2 (value-control conventions, ADR-0046 Accepted) done; F2.09d (scroll area and splitter, precisions of ADR-0043, ADR-0045 and ADR-0046) done; F2.09 done; SCALETTA v0.66 adds F2.09e (pointer shapes); F2.09e done (precisions of ADR-0045 and ADR-0040, the resize shape over the divider); F2.10 split in F2.10a–c, F2.10a done (ADR-0047 Accepted, the text field; clipboard: `arboard` with data-control); F2.10b split in F2.10b1–b3 (SCALETTA v0.69), F2.10b1 done (the editing core, headless, PR #73); F2.10b2 done (the text field widget, timed wake-ups, overlays, the renderer's cached shapes no longer growing a partial redraw; precisions of ADR-0040, ADR-0043, ADR-0045, ADR-0047 approved by the owner; merged with PR #74; SCALETTA v0.70); F2.10b3 done (the field's accessibility: text runs, the three text actions; precisions of ADR-0045 WI1–WI4 and ADR-0047 approved by the owner; merged with PR #77, checked with Orca by the owner; SCALETTA v0.71); F2.10c split in F2.10c1 (the clipboard) and F2.10c2 (the input methods), SCALETTA v0.72; F2.10c1 done (`arboard` behind `ClipboardSource`, Cut, Copy and Paste in the field; precisions of ADR-0040 and ADR-0047 approved by the owner; checked by hand by the owner on Wayland and on X11 through XWayland; PR #79; SCALETTA v0.73); F2.09f written (texts shortened with an ellipsis in labels, toggles and buttons: `Shaper::elide`, precisions WJ1–WJ7 of ADR-0045 and one of ADR-0044 approved by the owner; checked on screen by the owner; PR #80; SCALETTA v0.74); F2.10c2 written (input methods: `InputEvent::Ime`, `Widget::accepts_text` and `ime_area`, `Ui::text_input`, the composition in the field; rule (b) without a filter; choices D1–D7 approved by the owner on 2026-11-17; precisions of ADR-0040, ADR-0045, ADR-0047), checked by hand by the owner with Fcitx5 (Pinyin, Mozc) on KDE Wayland and on X11 through XWayland on 2026-11-17; PR #81; SCALETTA v0.75; F2.10 done; PR #81 merged on 2026-11-17; F2.11 split in F2.11a, F2.11c, F2.11d, F2.11e (SCALETTA v0.76); F2.11a done (ADR-0048 Accepted: actions, contexts, shortcuts per platform and customised, fixed keys, one menu model, mnemonics, the popup layer, tooltips, the Edit menu on the focused field); F2.11c done (the display list's layers, a precision of ADR-0039 D1; menus and the tooltip as popups, precisions of ADR-0048; the tooltip without a shadow, owner's choice B on the measures; SCALETTA v0.77); next F2.11d (the action registry, the drawn menu bar and context menus); F2.11d split in F2.11d1 and F2.11d2 by the owner; F2.11d1 done (the action registry and shortcuts, choices A–E and the precisions of ADR-0048 and ADR-0040 approved by the owner; SCALETTA v0.78); next F2.11d2 (the drawn menu bar and context menus); PR #84 merged on 2026-11-19; the owner split F2.11d2 in F2.11d2a (context menus) and F2.11d2b (the menu bar and mnemonics) and approved choices S1–S3; F2.11d2a done (one menu model, drawn menus, context menus, shortcuts written in each platform's style; menus without a shadow, owner's choice B; precisions of ADR-0048 and SCALETTA v0.79 approved by the owner on 2026-11-19; PR #85, checked by hand by the owner and merged on 2026-11-19); F2.11d2b done (the drawn menu bar, F10 and Alt alone, Alt+letter before the focused widget, mnemonics in the six catalogues; choices 1–6, the precisions of ADR-0048 and SCALETTA v0.80 approved by the owner; checked by hand by the owner; PR #86); F2.11d done; next F2.11e (`muda` on macOS); the owner split F2.11e in F2.11e1 (the description, `muda`, the states, CI) and F2.11e2 (the application menu's system items and the Window menu with their texts) and approved points 1–8 (no check by hand on a Mac for now: CI only, ADR-0040 W9); F2.11e1 done (the measure of ADR-0036 B5 on macOS: the stripped binary +3.9%, about 8 s more build work, cost accepted; precisions of ADR-0048 and SCALETTA v0.81 approved by the owner on 2026-11-23; PR #87); next F2.11e2 (the application menu's system items and the Window menu); F2.11e2 done (choices 1–4 approved by the owner on 2026-11-23: no About yet, macOS's names as resolved texts, a Window menu in macOS's description only, ⌘H ⌥⌘H ⌘M fixed on macOS; precisions of ADR-0048 and SCALETTA v0.82 approved by the owner; PR #88); F2.11e done; next F2.11b (our own title bar on Wayland); F2.11b1 done (ADR-0049 Accepted by the owner on 2026-11-23: our own title bar only where the system draws none; SCALETTA v0.83 splits F2.11b in F2.11b1–b3); next F2.11b2 (the probe, the bar, its buttons); F2.11b2 and F2.11b3 done on `feature/f2-11b-title-bar` (one pull request, owner's choice a; checked by hand by the owner on KDE Plasma; precisions of ADR-0049 and SCALETTA v0.84 approved on 2026-11-23); F2.11b done; next F2.12 (dialogs); SCALETTA v0.85 marks F2.11 done and splits F2.12 in F2.12a1–a5; F2.12a1 done (ADR-0050 Accepted, the owner followed every recommendation DG1–DG10: dialogs as modal layers, the settings file, Preferences applied at once, About); next F2.12a2 (the settings file); F2.12a2 done (`orchestra_io::settings`, the lenient versioned settings file, its writer thread in `app`, the saved theme at start-up; choices S1–S9 and precisions P1–P6 of ADR-0050 approved by the owner; SCALETTA v0.86); next F2.12a3 (our dialogs); F2.12a3 split in F2.12a3a and F2.12a3b by the owner; F2.12a3a done (our dialogs as layers of the popup stack, the buttons in each system's order, a 3 px accent frame instead of the veil after the measures; choices C1–C9, the amendment of DG2 and the precisions of ADR-0050 approved by the owner; SCALETTA v0.87); next F2.12a3b (About Orchestra); F2.12a3b done (*About Orchestra*: `help.about`, the logo converted at build time by our own code into `OUT_DIR`, never committed, `Logo` widget, information dialogs with a logo and several details, the system's buttons order at start-up, the screenshot and the guides' chapter *Dialogs*; choices 1–4 and the precisions of ADR-0050 approved by the owner on 2026-11-24; SCALETTA v0.88); next F2.12a4 (the Preferences); F2.12a4 split by the owner in F2.12a4a (the structure and Appearance) and F2.12a4b (Language, Playback, Keyboard, the saved shortcuts, screenshot and guides' chapter); F2.12a4a done (the Preferences open with Appearance: theme, mode and blinking cursor applied at once and saved; `WindowRequest::SetTheme`, `run` borrowing the app, the settings store in the demonstration, `DropDown`, `RadioGroup`, `ListBox`, the large dialog, `Ui::set_caret_blink`, the pairs' names in the six catalogues; choices 1–8 and the precisions of ADR-0050, ADR-0040 and ADR-0048 approved by the owner on 2026-11-24; SCALETTA v0.89; the theme's change checked by hand by the owner on 2026-11-24); next F2.12a4b; F2.12a4b split by the owner in F2.12a4b1 (Language, Keyboard, the saved settings at start-up, the guides' chapter) and F2.12a4b2 (Playback, the values of ADR-0027 as a configuration); F2.12a4b1 done (choices 1–6, the precisions of ADR-0050 and ADR-0046 approved by the owner on 2026-11-24; SCALETTA v0.90); next F2.12a4b2; F2.12a4b2 done (the playback's tuning as a configuration, `Tuning` in `orchestra-playback`, the Playback section with sliders, values written beside them, three groups and *Restore defaults*; choices 1–6, ADR-0027 §17 and the precisions of ADR-0050 approved by the owner on 2026-11-24; SCALETTA v0.91); next F2.12a5 (file choosers and the open project); SCALETTA v0.92 splits it in F2.12a5a (the file choosers, DG4) and F2.12a5b (the open project, DG5); F2.12a5a written on `feature/f2-12a5a-file-chooser` (`rfd` 0.18 with `wayland`, the portal's probe with `zbus` and `zenity` in the `PATH`, the blocking layer, Open and Save as opening the chooser, the error without a portal; choices 1–6 and the precisions of ADR-0050 approved by the owner on 2026-11-24), checked by hand by the owner on KDE Wayland and X11 on 2026-11-24; SCALETTA v0.93; PR #99; next F2.12a5b (the open project); F2.12a5b written on `feature/f2-12a5b-open-project` (the open project: `crates/app/src/project.rs`, New with one empty bar, Open, Save, Save as, the extension added and the question about replacing, "Save the changes?" before New, Open and closing, the window title with the modification mark, the translated errors; `WindowApp::close_requested` and `title`, `WindowRequest::RequestClose`; a bug of `orchestra-core-model` fixed, bars inserted into a document without bars; choices 1–7 and the precisions of ADR-0050, ADR-0040, ADR-0049 and ADR-0026 §12 approved by the owner on 2026-11-25), checked by hand by the owner on 2026-11-25; SCALETTA v0.94; PR #100; F2.12a5 done; next F2.12c (the shortcuts' editor); F2.12c1 written on `feature/f2-12c1-shortcut-editor` (the shortcut editor in the Keyboard section: the commands with their shortcuts, the search, `ShortcutCapture`, *Reassign* and *Restore defaults* with the questions about conflicts, the settings saved at once; `Registry::reassign`, `restore_reassigning`, `owner_of`, `restore_conflicts`, `ids`, `shortcut_label`; `ListBox` details, `EventCx::request_reveal`, empty labels taking no room, `WidgetEvent::Key::physical`; choices 1–8 and the precisions of ADR-0048, ADR-0045 and ADR-0050 approved by the owner on 2026-11-25), checked by hand by the owner on 2026-11-25; SCALETTA v0.95 splits F2.12c in F2.12c1 and F2.12c2; PR #101; next F2.12c2 (import and export of the shortcuts); F2.12c2 written on `feature/f2-12c2-shortcut-files` (ADR-0051 Accepted by the owner on 2026-11-25: shortcut files `.orchestra-shortcuts`, the whole keyboard exported, importing replaces with a question when there is something to lose and a report of what was not used; `orchestra_io::shortcuts` with a golden file of version 1, `Registry::layout`, the demonstration remembering who asked for a chooser; choices 1–7 approved by the owner), checked by hand by the owner on 2026-11-25; SCALETTA v0.96; PR #102; F2.12c done; next F2.12b (the theme editor); F2.12b1 IN PROGRESS on `feature/f2-12b1-theme-editor` (choices 1–8 approved on 2026-11-25, with the owner's correction of choice 6: the decimal separator in the catalogues, not the localizer). Written, tested and documented (2026-11-26): texts (24 colour names, editor texts, `number-decimal-separator`) in six languages with glossary entries (KDE's colour scheme catalogues, MuseScore); `InputEvent::Appearance`, `Ui::appearance`, `Swatch`, `DropDown::set_values`; `crates/app/src/preferences/theme.rs` (pure functions on the settings, `ThemeEditor`), wired into the Appearance section (now scrolling, split into `appearance_section`) and the demonstration (`Demo::theme_editor`); `theme_values` shows Studio for a custom choice whose theme is missing, as the window draws it; 6 unit tests and 7 integration tests (`crates/app/tests/theme.rs`), four injected bugs caught; the scenes `theme-editor` and `theme-contrast` (a scene may now answer the theme it is drawn with, `Record::Themed`, and tells the demonstration the dark half first: without it the editor showed the light half's values beside dark swatches); the guides' subsection *Your own themes* / *I tuoi temi*; the documentation section; `cargo xtask check` green. ADR precisions (ADR-0037, ADR-0040, ADR-0050, ADR-0041) and SCALETTA v0.97 (F2.12b split in b1, b2, and b3 for a visual colour picker) approved on 2026-11-26; checked by hand by the owner on 2026-11-26. Then, at the owner's request, the contrast warnings became **readability** sentences at the top of the theme, in plain words without numbers (grouped by colour, severity below 2:1 / 3:1 / the threshold, the direction to move the colour; `Template::with_values` for messages that select; `number-decimal-separator` removed; the glossary's *readability*), with the ADR-0037 precision updated. The owner checked them by hand and reported that black secondary text on the dark half was told to get darker, and that *Duplicate*'s focus ring was cut on the left: the warnings now name the colour the user changed and give advice computed to work (lighter or darker only if it can fix every pair of that colour, the smaller change, the other colour's way out for a single pair, *Restore* when nothing else works; `preferences/theme/readability.rs`, a test over every one-colour change of every built-in pair), and the Appearance and Playback columns and the Keyboard list leave room for focus rings in their scroll areas (a test checks every control). Checked by hand by the owner on 2026-11-26: everything works. PR #103; SCALETTA v0.98 marks F2.12b1 done. **Next:** F2.12b2, split by the owner on 2026-11-26 (SCALETTA v0.99) in F2.12b2a (text, lines, density) and F2.12b2b (theme files), then F2.12b3 (the visual colour picker). F2.12b2a IN PROGRESS on `feature/f2-12b2a-theme-shapes-text`: written, tested and documented (`preferences/theme/shared.rs`: the text size as one percentage, fonts for the interface, numbers and paths, six shapes within safe limits, density, all the same in both halves, *Restore* per row; one grid with the colours' rows after it; the scene `theme-text-lines`; a text-size step measured at about 0.7 ms natively; ADR-0037 precisions). The owner's check found the text rows and *Restore* cut at the window's edge (Italian, larger text): every setting is now a block with its name above the control, the colours' names wrap, the Playback section's columns share the width, and a test checks every control of every Preferences section in the six languages at 150%. Checked by hand again by the owner on 2026-11-26: everything works. PR #104; SCALETTA v1.00 marks F2.12b2a done. **Next:** F2.12b2b (theme files), then F2.12b3 (the visual colour picker). F2.12b2b IN PROGRESS on `feature/f2-12b2b-theme-files`: **ADR-0052 Accepted** by the owner on 2026-11-26 (choices 1–7: `.orchestra-theme`, one custom theme, export of the chosen custom theme only, import always a new theme with a unique name and chosen, lenient reading with an unknown base made Studio and the halves' text, lines and density aligned, clear errors, a report of the entries not used); written and tested (`orchestra_io::theme_file` with its golden file, `preferences/theme/files.rs`, the demonstration's third chooser owner), guides and documentation. Checked by hand by the owner on 2026-11-26: everything works. PR #105; SCALETTA v1.01 marks F2.12b2b and F2.12b2 done. **Next:** F2.12b3 (the visual colour picker), split by the owner on 2026-11-26 (SCALETTA v1.02) in F2.12b3a (the widget) and F2.12b3b (in the theme editor). F2.12b3a IN PROGRESS on `feature/f2-12b3a-color-picker`: precisions of ADR-0039 D4 and ADR-0045 approved by the owner (widgets own pictures: `Widget::take_images`, `RecordCx::images`, `DisplayList::replace_image` and `live_images`); `ColorPicker` in `orchestra-ui` (HSV square, hue strip, transparency strip when asked, before/now swatches, pointer with fine drag, keyboard through its parts, accessibility), 7 tests, five injected bugs caught, benchmarks of a drag move (about 8.9 and 10.4 M instructions); documentation. Not visible to the user until F2.12b3b. PR #106 (CI green, benchmarks without regression); SCALETTA v1.03 marks F2.12b3a done. **Next:** F2.12b3b (the picker in the theme editor). F2.12b3b IN PROGRESS on `feature/f2-12b3b-picker-in-editor` (variant B and points 1–7 approved by the owner on 2026-11-26): `SwatchButton`, the picker's `on_done`, the colour rows as blocks with the picker opening under its row, field and picker following each other, Escape cancelling without closing the Preferences, transparency only for the shadow; 4 texts in six languages and a glossary entry; 3 integration tests, five injected bugs caught; a picker step with a full redraw measured at about 7.4 ms; the scene `theme-picker` (which showed the picker out of view at first: now laid out before it is focused); guides, documentation, ADR-0037 precision. The owner's check: dragging was very slow with `cargo run` (measured: 282 ms to redraw the window in the development build, 11 ms in release); the development profile now optimises the dependencies and the two drawing crates (precision of ADR-0035 approved by the owner: 15.6 ms); and the section seemed to scroll while dragging, because the readability warnings above the picker came and went: the open picker is now kept still (scroll anchoring), with a test. Checked by hand again by the owner on 2026-11-26: everything works. PR #107; SCALETTA v1.05 marks F2.12b3b done, and with it F2.12b3, F2.12b (the theme editor) and F2.12 (dialogs). PR #107 merged on 2026-11-27. F2.13 IN PROGRESS on `feature/f2-13-runtime-language` (PR #108): **ADR-0053 Accepted** by the owner on 2026-11-27 (recommendations 1–8: the views rebuilt from the model and the settings, `sys-locale` behind `LanguageSource`, the matching rule by language and English region, the system read at start-up and when *System language* is chosen, *System language (Deutsch)*, a benchmark, checks by hand). Written, tested and documented: `Locale::matching`/`negotiate` (allocation-free), `platform::language`, `Ui::set_menu_bar_model`, `Ui::set_window_button_names`, `WindowRequest::RebuildSystemMenu`, `Demo::set_language` with `build_content` and `ContentState`, the Preferences reopened on their section; `crates/app/tests/language.rs` (the accessibility tree and the registry after a change equal a fresh build, every language, both frames; five injected bugs caught); benchmark `language` 17.2 M instructions; guides, documentation, ADR-0050 note; `cargo xtask check` green. Checked by hand by the owner on 2026-11-27: everything works; the doubled brackets of *System language (English (US))* kept (owner's choice). SCALETTA v1.06 marks F2.13 done. PR #108 merged on 2026-11-27. F2.14 started: **ADR-0054 Accepted** by the owner on 2026-11-27 (recommendations 1–8, then the text as written: one worker thread for project files fed with snapshots; recovery copies in the program's state directory; automatic saving every 2 minutes, 1–60 in the Preferences; a crash recognised by a lock the system drops when the process ends; *Recover / Discard / Later* at start-up; the first failure reported once; the developers' log left out); SCALETTA v1.07 splits F2.14 in F2.14a (the worker) and F2.14b (automatic saving and recovery). F2.14a IN PROGRESS on `feature/f2-14a-project-worker`: written, tested and documented (the flow hands out `Job`s and takes `JobAnswer`s, the snapshot with its revision, a close kept while a job is out, a job that panics answered `Stopped`; `ProjectWorker`; `WindowWaker` and `WindowApp::attach_waker`, the busy layer `Ui::begin_busy`/`end_busy`, `PointerShape::Wait`, the window marked busy for assistive technologies; the snapshot benchmark, 0.51 M / 2.24 M instructions; guides and documentation); precisions AP1–AP7 of ADR-0054 approved by the owner on 2026-11-27; checked by hand by the owner on 2026-11-27 with the heavy full score (12 MB): opened and saved as a copy byte-identical to the original, the window alive with the wait pointer, the close waiting for the save. SCALETTA v1.08 marks F2.14a done. PR #109 merged on 2026-11-27. F2.14b: the owner approved on 2026-11-29 every recommendation of the analysis (the check by hand through a crashing example, settings version 2, a new Preferences section *Saving* after *Language*, the copy's age instead of its date, the split in F2.14b1, the engine, and F2.14b2, the interface). F2.14b1 IN PROGRESS on `feature/f2-14b1-autosave-engine`: written, tested and documented (`orchestra_io::recovery`: the recovery directory per system, `Session` with its lock, `write_copy`/`remove_copy`, `scan` and `Found`, the description format with golden files; settings version 2 with `autosave` and the migration `v1 → v2`; `Autosave`, the timer, `Job::Copy`/`RemoveCopy` on the project worker, `ProjectFlow::take_put_away`, the demonstration and `main.rs` wired; a test that kills a real child process; benchmark `autosave_turn` 0.51 M / 2.24 M instructions; six injected bugs caught); `cargo xtask check` green; precisions AQ1–AQ7 of ADR-0054 approved by the owner on 2026-11-29; SCALETTA v1.09 splits F2.14b in F2.14b1 (done) and F2.14b2. Nothing visible yet. F2.14b2: the owner approved on 2026-11-30 the split in F2.14b2a (the question at start-up, the `crash` example, the check by hand) and F2.14b2b (the failure's dialog, the "no directory" notice, the *Saving* section), and choices B–D with points 1–6 of the analysis. F2.14b2a done on `feature/f2-14b2a-recovery-question` (PR #111): written, tested and documented (`crates/app/src/recovery.rs`: `CopyAge`, `RecoveryOffer`, the question, the unreadable copy and the failed *Discard*, formatted with a `Localizer` when shown because the age selects plural forms; `OpenProject::recovered` with an optional saved revision; `ProjectFlow::recover`, `Step::Recovering`, `take_recovered`, `ProjectEffect::RecoveryFailed`; the copy opened where it is and moved under this session only once read; `Demo::offer_recovery` shown in the first batch; `main.rs` `start_recovery` scanning and offering the most recent copy; 16 texts in six languages, glossary entries recover, discard, later, automatic_save from MuseScore and LibreOffice; `crates/app/tests/recovery.rs` (11), three injected bugs caught; the example `crash`, tried against a scratch `XDG_STATE_HOME`; the scene `recovery-question`; the guides' subsection; `cargo xtask check` green). Checked by hand by the owner on 2026-11-30 with the `crash` example: everything works. SCALETTA v1.10 splits F2.14b2 in F2.14b2a (done) and F2.14b2b. F2.14b2b done on `feature/f2-14b2b-autosave-interface` (PR #112) (points A–F of the analysis approved by the owner on 2026-11-30, with no *Restore defaults* and the folder shown): written, tested and documented (`crates/app/src/autosave_dialogs.rs`: `Unavailable`, `AutosavePlace`, the notice and the first failure's error with the reasons the user can act on; `Demo::show_notices` opening them only when nothing holds the user, `calm`; `main.rs` telling the demonstration when there is no directory or the session cannot start; `preferences/saving.rs`, the Saving section after Language with the switch, the interval's sentence (sixty plurals formatted once per language) above its slider, the folder; `Ui::pointer_captured`, `Toggle::is_enabled`, `Slider::is_enabled`; 16 texts in six languages, glossary entries `recovery_copy` and `save_interval` checked against MuseScore's and LibreOffice's catalogues; `crates/app/tests/autosave_interface.rs` (6), six injected bugs caught, two tests made race-free; the scenes `preferences-saving`, `autosave-error`, `autosave-unavailable`; the guides; precisions AS1–AS5 of ADR-0054 approved by the owner on 2026-11-30; `cargo xtask check` green). Checked by hand by the owner on 2026-11-30: the Saving section and the notice work. The failure cannot be provoked by hand while no view changes the project: the owner chose to rely on the tests and the screenshot, and to check it by hand with F2.21. SCALETTA v1.11 marks F2.14b2b, F2.14b and F2.14 done. F2.15 IN PROGRESS on `feature/f2-15-phase-close` (closing Phase 2A: the guides with every screenshot and a section on the keyboard and screen readers, D18 closed, the open items given deadlines, the estimates recalculated). Checked by hand by the owner on Linux and on the Windows PC on 2026-11-30: milestone **M2A reached**. SCALETTA v1.12 marks F2.15 and F2A done (D18 closed; new D23–D27; F2B 35–50 and F3 40–65 sessions). PR #113. **Next:** a small `fix/` step approved by the owner on 2026-11-30 — the owner saw on Linux and Windows that the divider's focus ring touches what lies beside it (the ring is drawn just outside the band, and the staff's pane has no inner margin): the ring kept inside the band, the band as wide as the medium gap, an inner margin for the staff's pane, a rule (an amendment of ADR-0046: every highlight — focus, hover, drag — leaves at least 2 px clear of any other content) checked by a headless test over the demonstration's focusable widgets, and a scene with the divider focused. Then Phase 2B from F2.16. To check on a real GNOME (a virtual machine) when possible: the probe answering "client", `button-layout` really read.
The log below records every step, in order.

### Log, step by step

Phase 0 was merged into `main` (PR #1, 2026-10-29). Then, on `feature/logo-e-temi`: the owner's
logo became the only project logo (outlined SVG in `assets/logo/`, used on the guide covers) and
ADR-0014 fixed light and dark themes from the start. On 2026-10-30 the owner approved the
detailed work plan **`SCALETTA.md`** (Italian, owner's choice): phases, steps with stable IDs,
milestones and the index of open decisions live there. Steps F0.15 and F0.16 are done
(`fix/raccordo-fase-0`, 2026-10-30): every CI run on `main` is green on all three platforms, a
weekly scheduled run was added, and the lint selection was approved. Phase 1 has started: step
F1.01 (`feature/f1-01-adr-razionale`, 2026-10-30) produced **ADR-0015, the rational type**,
accepted by the owner (decision D02 closed). Step F1.02 (`feature/f1-02-bench-test`,
2026-10-31) produced **ADR-0016, test and benchmark tools** (decision D03 closed) and implemented
it: the test-only crate `orchestra-test-support` (per-thread allocation-counting global allocator,
`[dev-dependencies]` only, enforced by `cargo xtask check`), `proptest` for property tests, and
`cargo xtask bench` with Gungraun (instruction counts under Valgrind; CI job on Linux, compile-only
on Windows and macOS). Step F1.03 (`feature/f1-03-rational`, 2026-10-31) implemented
**`Rational`** in `core-time` as ADR-0015 prescribes, with the API choices approved by the owner
that day: base type only (the position/duration newtypes are designed in F1.04), `Debug` only (no
`Display`/`FromStr` until F1.15), English developer-facing `Display` on `RationalError` (the UI will
map variants to Fluent keys), `const fn` constructors and arithmetic. It is covered by property
tests against an independent `i128` oracle (textbook formulas + Euclid), hand-written edge cases
and allocation-free tests; two deliberately injected bugs were caught by the oracle tests. Step
F1.03b (`feature/f1-03b-rational-bench`, 2026-10-31) added the Gungraun benchmarks of `Rational`
(batches of 64, `const` inputs, a case beyond 64 bits) and the **regression gate** of ADR-0017
(Accepted by the owner, 2026-10-31): `cargo xtask bench --compare <rev>` measures the merge
base and the working tree in the same run and fails above +5% instructions, unless the HEAD
commit has the trailer `Bench-regression: accepted`; CI runs it on every branch except `main`. A
deliberately injected regression was caught. The owner added `bench (instruction counts)` to the
required checks of the `main` ruleset (verified with `gh api`, 2026-10-31). The first CI run found
that sharing `target/` between the base export and the current tree made cargo run the base's
benchmark binaries for both; the base now builds in `target/bench-base-target/`. Step F1.04
(`feature/f1-04-meter-map`, started 2026-10-31) is split in two parts. Choices approved by the
owner on 2026-10-31: meters with non-power-of-two denominators are allowed in the type (D04
closed: their engraving is F2B's problem, their MIDI export F1.18's), `Duration` is signed, an
additive meter has at most 8 groups, and basic bar-numbering exceptions are done now (those tied to
voltas go with the form). Reviewing the draft, the owner asked for **free cadenzas** with the
meter suspended: added as `Free` irregular bars (no beats, the meter resumes afterwards), with an
explicit length and counted by default. **ADR-0018 Accepted** (2026-10-31, SCALETTA v0.8). Step
F1.04 (done): the ADR and the types `Position`/`Duration` in `core-time` (`src/position.rs`), with
forwarding/algebra property tests, `compile_fail` doctests for `position + position`, and
allocation-free tests; an injected bug was caught (PR #10, merged). Step **F1.04b**
(`feature/f1-04b-meter-map`, 2026-10-31): before starting, the owner chose that a bar longer than
its meter repeats the beat pattern with the numbers continuing, and asked that the beat grouping
be changeable per bar or per section independently of the written meter (9/8 counted 3+2+2+2):
**ADR-0019** (Accepted by the owner, 2026-10-31) amends ADR-0018 §2 with an optional
`BeatGrouping` (own unit, so hemiola works; up to 16 groups) on a meter change or on one bar; the
default rule stays as it was (7/8 counts seven eighths), and the interface must ask for the
grouping when a mixed meter is entered. Implemented in `core-time`: `Meter`, `BeatGrouping`
(`src/meter.rs`) and `MeterMap` (`src/meter_map.rs`) with all-or-nothing edits that return the
previous value, O(log n) allocation-free lookups (bar ⇄ position, beat ⇄ position, beat range,
displayed number), free bars without beats. Tests: 20 hand-written cases, a property test against a
bar-by-bar naive oracle (two injected bugs caught), an allocation-free test; benchmarks in batches
(≈ 100–1140 instructions per lookup, ≈ 97 000 per edit on a 150-segment map). PR #11; SCALETTA
v0.9 adds step F2.22b (meter entry in the interface) with the mixed-meter requirement (PR #11,
merged). Step **F1.05** (`feature/f1-05-tempo-map`, 2026-10-31): decision **D05** taken by the
owner — gradual tempo changes are linear in **time** (constant acceleration), which makes their
durations rational, so every boundary time stays exact; checked against Friberg & Sundberg 1999
(q = 2 is "linear in time" and, with q = 3, was the best rated; Claude had first misattributed
the runners' model to q = 2 and corrected it). **ADR-0020** (Accepted by the owner,
2026-10-31): tempo as beat unit + rational BPM, tempo map on written positions (the unrolled clock
belongs to `playback`), nearest-sample and containing-frame rounding, exact sample indices even
inside gradual changes via the exact inverse (f64 fallback on overflow, to be measured).
Implemented so far: `Tempo` (`src/tempo.rs`), `Seconds`, `SampleRate`, `FrameRate` with the
rounding rules (`src/clock.rs`), property tests by definition, allocation-free test; an injected
rounding bug was caught. PR #12; SCALETTA v0.10. Step **F1.05b** (`feature/f1-05b-tempo-map`,
started 2026-11-01), split in two parts. Before implementing, a simulation with realistic
metronome marks showed that ADR-0020 §4 could not hold: exact cumulated boundary times overflow
an `i64` fraction after 8–13 gradual changes (an `i128` one after 31–53), and the exact position of
a sample instant inside a gradual change fits an `i64` fraction only in about 25% of cases.
**ADR-0021** (Accepted by the owner, 2026-11-01) amends ADR-0020: boundary times on a grid of
1/705 600 000 s (the "flick"; ≤ half a tick per boundary, deterministic), positions inside gradual
changes rounded to 1/705 600 000 of a whole note, `i128` exact checks for the sample indices, an
optional starting tempo on a gradual change ("Meno mosso, poco a poco accel."), the first change
immediate at 0, an immediate change allowed at the end of a gradual one, back-to-back gradual
changes allowed, `time_at` returning `TimeAt::Exact`/`Approximate`. **First part done**
(2026-11-01): `TempoMap` in `src/tempo_map.rs` with all-or-nothing edits returning the previous
value, segments with start times as integer grid ticks, clamping at segment ends so that both
conversions are non-decreasing, O(log n) allocation-free lookups. Tests: 12 hand-computed cases,
a property test against an oracle sharing no code with the library (own `i128` fractions, linear
scans, trapezoid form) that also bounds the boundary error, an allocation-free test; three
injected bugs caught. The oracle found that times with a denominator foreign to the grid
(`n/3001` s) could overflow the grid rounding: a gcd-reduction fallback now rescues most of them
(1.3% still overflow, with a typed error; never for sample, frame or decimal times). The owner
then approved stating in ADR-0021 §2 that the clamp applies in both directions (SCALETTA v0.11).
**Second part done** (2026-11-01): `sample_at`/`frame_at` return `IndexAt::Exact`/`Estimated`
(owner's choice: the type never hides an estimate), with an `f64` guess checked exactly in `i128`
against the positions where the index's interval begins and ends, at most four corrections, capped
at the next segment's start for consistency with the clamp; `position_of_sample`/`position_of_frame`
go back. Measurement: a 2 h 16 min score with 500 gradual changes and unfriendly marks needed **no
estimate** at 44.1–384 kHz and 24/25/29.97 fps. Index tests: 5 cases, a by-definition property test,
round trip and monotonicity; five injected bugs caught (two only after adding targeted cases).
Benchmarks (`benches/tempo_map.rs`, 250 segments, batches of 64): ≈ 900 instructions per `time_at`,
2000 per `position_at`, 2300 per `sample_at` at constant tempo, 4500 inside a gradual change, 3400
per `frame_at`, 573 000 per edit; the gate against `main` shows no regression. PR #13 (CI green
on the three platforms, merged); SCALETTA v0.12 closes F1.05b and with it F1-A. Step **F1.06**
(`feature/f1-06-model-architecture`, 2026-11-01) in three stages, each approved by the owner:
an analysis of the alternatives (`spikes/model/ANALYSIS.md`), in which the owner chose **voices
per instrument** with a staff per event; a prototype in `spikes/model/` comparing three storages
with the real `core-time` types on generated scores (normal: 100 bars, 10 staves, 8 690 notes;
heavy: 1 000 bars, 30 staves, 255 776 notes), with a test that the three hold the same music after
every operation. On the heavy score, absolute positions in one sorted vector per voice need
≈ 50 ms (≈ 170 M instructions) to insert a bar, lengthen a free bar or change a meter keeping the
bars, while bar-relative offsets in one chunk per bar keyed by stable bar IDs keep every measured
edit under 1.3 ms. **ADR-0022** (Accepted by the owner, 2026-11-01, D06 closed): 64-bit IDs from
one counter, never reused, saved in the file; voices per instrument; bar lengths only in the meter
map plus a list of `BarId`s; events as (bar, offset) in copy-on-write chunks; overfull bars a valid
state; notes split into tie chains at barlines; commands shift the later tempo changes; snapshots
for background readers, the audio thread never reads the model. SCALETTA v0.13 closes F1.06, adds
decision **D21** (default behaviour of a meter change, for F1.11) and writes ADR-0022's
constraints into F1.08, F1.09, F1.11 and F1.16 (PR #14, merged). Step **F1.07**
(`feature/f1-07-pitch`, 2026-11-01): after a search of MusicXML, LilyPond, MuseScore and SMuFL, the
owner separated microtones in notation from tuning and chose step + alteration + octave with a
**rational alteration in semitones** (D07 closed), traditional keys up to ±14 fifths with seven
modes and "none", and **deferred non-traditional key signatures, to be remembered** (MusicXML
thread). **ADR-0023** (Accepted, 2026-11-01, with the shifted spelling window for minor):
scientific octaves, exact sounding pitch and MIDI key with a bend (lower key on a tie, typed error
outside 0–127), intervals as steps + semitones with derived quality, keys on the line of fifths,
spelling of MIDI keys by a window of twelve fifths, transposing instruments as written-to-sounding
intervals. Implemented in `core-model` (`src/pitch.rs`, its first module): 14 hand-written cases,
property and exhaustive tests against an oracle that shares no formula with the library (five
injected bugs caught, one only after adding a tonic oracle), an allocation-free test; benchmarks
≈ 155 instructions per MIDI conversion (after a chromatic fast path, from ≈ 650), 560 per
transposition, 800 per interval and quality, 100 per spelling. SCALETTA v0.14 closes F1.07 and
adds decision **D22** (in which step tuning is done). Errata: ADR-0022, ADR-0023 and a comment
called the MusicXML import "F1.17", which is the phase close; the references now point to the
MusicXML and MIDI import threads of SCALETTA §5. Step **F1.08**
(`feature/f1-08-document-skeleton`, 2026-11-02, PR #16): owner's decisions that day — documents are
created with a public **`DocumentBuilder`** (an existing document will change only through F1.11's
commands, ADR-0003 §4), clef and key signature go to F1.09, a new instrument gets **one voice per
staff**, at most **16 staves and 256 voices per instrument** (technical limits against corrupt
files, not musical ones). Implemented in `core-model`: `src/id.rs` (typed `NonZeroU64` IDs from one
counter, typed error on exhaustion, multiplicative ID hasher) and `src/document.rs` (`Document` with
the meter and tempo maps, `BarList` of `BarId`s with an inverse index, tracks → instrument → staves
and voices with a home staff). Tests: 12 cases, exhaustion unit tests, a property test against a
naive oracle (four injected bugs caught), allocation-free lookups; benchmarks ≈ 42 instructions per
`BarId` → index, 510 per bar start, 280 per voice lookup. SCALETTA v0.15 closes F1.08 and moves clef
and key signature to F1.09. Step **F1.09** (`feature/f1-09-voice-content`, started 2026-11-02),
split as proposed in the briefing into the ADR (F1.09), the events and tuplets (F1.09b) and the
markings and offsets (F1.09c). With the owner's scope (fermatas and ornaments in, lyrics in a
later step of their own) and after a search of MusicXML 4.0, MEI, Dorico and MuseScore, the draft
**ADR-0024** (Proposed) covers event kinds, note values with derived durations, tuplets, ties,
grace notes, markings, slurs, dynamics and hairpins, clefs and keys, tempo marks and the
performance offsets. The owner approved every recommendation (C1–C9) and **ADR-0024 was
Accepted** (2026-11-02). It amends ADR-0022 in two places: tuplet membership is recorded on the
events (§6), and tempo changes become tempo marks at (bar, offset) from which the tempo map is
derived, so they follow inserted bars by construction (§5). SCALETTA v0.16 records the split.
Step **F1.09b** (same branch, 2026-11-02). Before starting, the owner approved four implementation
choices: the initial clef of a staff and the initial key of the document are fields of their owners
(only the changes are marks at (bar, offset)), so `DocumentBuilder::new` takes the initial key and
`add_instrument_track` one clef per staff; `build()` runs `Document::validate` and returns a
`Result`; an instrument's key override is a signature, "no signature" (horns) or "follow the
score"; a tie's target must start strictly later, in the same instrument, with the same sound.
Implemented in `core-model`: `src/event.rs` (note values, rests with the whole-bar rest, tuplets,
ties, notes, chords sorted by sound, events), `src/content.rs` (one `Arc` chunk per bar per voice,
the tuplet table, the derived metric duration), `src/marks.rs` (clefs, key signatures and
overrides, sorted mark lists with an O(log c) lookup), `src/validate.rs` (no overlap within a voice
and bar, whole-bar rests alone, ties), five new ID kinds and the derived index from event and note
IDs to their place. Every caller of the builder was updated. Tests: 16 hand-written cases (ADR-0024
§13), an oracle with its own `i128` fractions for durations, validity and clef lookups (six
injected bugs caught, one only by the oracle), allocation-free lookups and a single allocation in
`validate`. Benchmarks (`benches/voice.rs`, 10 000 events): ≈ 320 instructions per duration while
walking a system, 625 by event ID, 200 per event lookup, 470 per `clef_at`, 555 per
`written_key_at`, ≈ 5.5 M for `validate` of the whole score. Step **F1.09c** (same branch,
2026-11-02) is done in two sessions, as proposed in the briefing. Before starting, the owner
approved the implementation choices E1–E7 (initial tempo as a non-removable mark at bar 0;
text-only tempo marks do not change the tempo map; explicit end of a gradual change; the grace
rules of `validate`; `add_grace_chord` and setters mirroring the future commands; the slur index
built now; a memory test with a ceiling per note), and during the work the **score order**
(position, then slot, then place in the chunk) for ties and slurs, so that an acciaccatura can be
slurred or tied to its main note. **First part (session A, done):** `src/marking.rs` (grace chords
with zero metric duration and the After < Before < main slot order in the chunks, the
articulation bit set, ornaments with 1–4 tremolo strokes, fermatas on chords and rests,
arpeggios, the performance offsets inline in every notehead), `src/slur.rs` (slurs per
instrument sorted by ID, the derived index of the slurs at an event with up to two IDs inline),
`Document::comes_before`, rules 4 (graces have their main event) and 5 (slurs) of `validate`, and
the builder methods. Tests: 9 hand-written cases, an oracle counting in sixteenths (chunk order,
validity, score order on every pair, the index; four injected bugs caught), allocation-free
lookups. Benchmarks (`benches/marking.rs`): ≈ 48 instructions per `slurs_at`, 640 per slur by ID,
1 670 per `comes_before`, ≈ 13.8 M for `validate` of 12 000 events and 4 500 slurs. A first
version of rule 4 in a pass of its own doubled `validate` (+94%); folded into the pass of rule 1
it costs +5% (5.49 → 5.76 M) on the score without graces, and every lookup stayed within ±0.5%,
so no `Bench-regression` trailer was needed. **Second part (session B, done, 2026-11-03).** Before
starting, the owner approved seven implementation choices: the initial tempo mark is a field of the
document with its own ID (no bar exists yet when the builder is created); a mark's offset past the
end of an overfull bar is **clamped to the barline** when the tempo map is derived, and at one
position the later mark in score order wins (a gradual change shrunk to nothing is immediate); the
map is derived again at every `add_tempo_mark`, all or nothing (the ID is peeked and taken only on
success); at most one dynamic per scope at a point, overlapping hairpins of one scope refused by
`validate`; free texts as non-empty `Box<str>`; a `bytes_deallocated` counter in `test-support`
for the memory measurement, with a ceiling of the measure + ≈ 10%. Implemented: `src/dynamic.rs`
(levels, marks, scope and staff, dynamics and hairpins per instrument), `src/tempo_mark.rs` (marks,
the walk that checks them and derives the map), `ScorePoint` in `src/marks.rs`, three new ID kinds,
rules 6 (hairpins) and 7 (tempo marks) of `validate`, `TempoMap::from_changes` in `core-time`
(`TempoMapError::Unsorted`), `AllocationStats::net_bytes` in `test-support`.
`DocumentBuilder::new(meter_map, initial_tempo_mark, key)` now returns a `Result`; every caller was
updated and the initial mark takes ID 1. Tests: 18 hand-written cases, an oracle counting in eighths
for marks and hairpins (seven injected bugs caught, six by the oracle), a bulk-vs-edits property
test in `core-time`, allocation-free reads and `validate` with at most two allocations. **Memory:
257 bytes per note** on a heavy-shaped score (221 169 noteheads, 56.9 MB), ceiling 285.
Benchmarks (`benches/dynamic.rs`): ≈ 985 000 instructions to add a tempo mark among 250 (≈ 0.3 ms),
≈ 620 for the mark in force at a point, ≈ 3.3 M for `validate` with 4 000 dynamics and hairpins;
every existing benchmark within ±0.9%, but the counter's own benchmarks in `test-support` grew
(+5% to +22%, one more field), accepted with the trailer `Bench-regression: accepted`, which must
stay on the **head commit** of the PR. PR #17 (F1.09, F1.09b, F1.09c) merged with CI green on the
three platforms; SCALETTA v0.18. Step **F1.10** (`feature/f1-10-form`, started 2026-11-03), split
as proposed in the briefing into the ADR (F1.10) and the implementation (F1.10b). The owner set the
scope: the core (repeat barlines, voltas, segno, coda, Fine, D.C./D.S.) plus bar repeats (%),
music played only on some passes and jumps written as free text. After a search of MusicXML 4.0,
MEI, Dorico and MuseScore, the draft **ADR-0025** (Proposed) puts the form markings on barlines in
the document, jumps as "to / until / then" with IDs instead of labels, an explicit choice about
repeats after a jump and the pass on which a jump inside a repeat is taken, bar repeats per staff
that store no events, pass rules as ranges, and the unrolling rules F1.12 will follow. After
examples of the numbering styles, the owner chose **one bar-numbering style per document**
(`Continue` by default, `SameAsFirstLettered` 8a/8b, `SameAsFirst` 8/8; after the voltas the count
continues from the longest one) and approved every other recommendation: **ADR-0025 Accepted**
(2026-11-03). SCALETTA v0.19 records it and adds step F1.10b. Step **F1.10b** (same branch, 2026-11-03) in
two sessions. Before starting, the owner approved: later voltas longer than the first continue
the numbering (8a | 8b 9b) and the count after the group resumes from the longest volta; the
style applies on top of `core-time`'s numbering, counting only counted bars, and a restart inside
a group wins; `set_bar_numbering` on the builder (default `Continue`); with voltas `times` must be
2 or n; duplicates are `DuplicateMark`. While writing rule 9 a gap in ADR-0025 §3 emerged
("1. :‖ 2. :‖ 3." could not be written): the owner chose that **every volta but the last ends with
an end repeat** of its section, and ADR-0025 was corrected. **First part (session A, done):**
`src/form.rs` (`PassSet` in one `u64`, `MAX_PLAYS` = 64, `RepeatStart`/`RepeatEnd`, `Volta`,
`BarNumbering`, `BarLabel`, `Form`), rules 8 and 9 of `validate` without allocations,
`Document::bar_label`, the builder methods, two new ID kinds. Tests: 12 hand-written cases, an
oracle that numbers the bars one by one (it found a first volta with only uncounted bars; nine
injected bugs caught, two only after adding the mutations that produce them), allocation-free
reads. Benchmarks (`benches/form.rs`): `bar_label` ≈ 112 instructions with `Continue`, ≈ 13 800
with the lettered style after 25–50 volta groups (O(v log u), ≈ 275 per group; a derived index
could make it O(log g) if F2B's layout benchmarks ever need it), `validate` of 150 voltas
≈ 178 000. **Second part (session B, done, 2026-11-03).** Before starting, the owner approved:
the "until" marker of a jump lies between its target and the jump; one start marker, one end
marker and one jump per bar; `OnPass(n)` only inside a repeated section; a bar repeat covers a
multiple of its span and no form marking lies between its source and its end; pass rules within
their section's plays and not overlapping in a scope; after a D.C. without repeats a section is
pass 1 (for F1.12). These precisions are recorded in ADR-0025 §8. Implemented: `src/jump.rs`
(`Marker`, `MarkerKind`, `Jump` with `JumpSpec` — to / until / then by ID, `RepeatsAfterJump`,
`JumpFires` — and rule 10), `src/bar_repeat.rs` (`BarRepeat` per staff, `PassRule` per instrument
or voice, rule 11), `Document::section_at` (the repeated section of a bar, stopping early and
computing the plays once), four new ID kinds, the builder methods. Tests: 11 hand-written cases, an
oracle for rules 10–11 (the first generator gave 109 valid cases out of 1 024; biased, about a
third; ten injected bugs caught, eight by the oracle), allocation-free reads. Benchmarks:
`validate` with 50 jumps ≈ 933 000 instructions (≈ 15 000 per jump on an extreme score, from
≈ 1.96 M before the lookup was improved); every existing benchmark within ±0.5% of `main`.
PR #18 (F1.10, F1.10b) with SCALETTA v0.20; merged on 2026-11-04, after a re-run of the macOS
job (three runs in a row had been cancelled after 15 minutes without ever getting a runner: a
GitHub queue problem, not the code). Step **F1.11** (`feature/f1-11-commands`, 2026-11-04):
**ADR-0026** (Accepted by the owner, every recommendation U1–U11 approved, D08 and D21 closed):
primitive edits (`Insert`/`Remove`/`Replace` over one enum of object kinds, plus bar and meter
edits) that return their exact inverse, commands as data expanding into them, all-or-nothing
transactions with the derived data (tempo map, indices) updated once at the end, a **linear
history bounded by memory** (128 MB by default, the last step always kept, not saved in the file),
explicit **gestures** with compaction for drags, a **change set** returned by every transaction,
undo and redo plus a document revision number; rules for inserting bars (new bars take what is in
force before them, refused inside a bar repeat) and deleting them (state marks carried to the next
bar, dynamics deleted, ranges clipped, invalid form markings deleted in cascade, at least one bar
left); a **meter change rewrites the music by default** up to the next meter change (music stays
in time, barlines move, notes split into tie chains, an irregular last bar so nothing after moves,
form markings inside a bar split it), with `KeepBars` as an explicit mode. Sources: Dorico, MuseScore,
Sibelius (a course summary only), Logic, Cubase/Nuendo. SCALETTA v0.21 splits the step into F1.11b (the engine
and the commands on events, marks, form markings and bars) and F1.11c (the meter change in both
modes). **F1.11b part 1 done** (2026-11-04, same branch, not yet in a PR): in `core-time`,
`MeterMap::insert_bars`/`remove_bars` with `BarSpan`, exact inverses of each other (oracle property
tests, two injected bugs caught, ≈ 95 000 instructions for four bars); in `core-model`, the modules
`edit` (primitive edits `Insert`/`Remove`/`Replace` over `Object`/`ObjectRef`, `InsertBars`/
`RemoveBars`, `MeterEdit`, `Initial`, each returning its exact inverse, with structural checks only
and the rule "an insertion checks only what no other edit can take away"), `change` (`ChangeSet`),
`editor` (`Editor::transact`, linear history bounded by memory, undo/redo, revision number,
`CommandError`), plus `Document::same_content` and `Document::indices_are_consistent`; history-free
orders (dynamics, hairpins, voltas, bar repeats, pass rules by (point, ID); slur index by ID; events
remember their place in the chunk). Tests in `src/editor_tests.rs` (nine cases and a snapshot-model
property test over random transactions, undos and redos; five injected bugs caught). The tempo-map
"bulk edit" of ADR-0022 §8 already exists (the map is derived from all marks at once); the meter-map
bulk edit is needed only by the rewrite of F1.11c and comes there. Part 2 was split in two by the
owner (2026-11-04). **F1.11b part 2a done** (2026-11-04, same branch, not yet in a PR): before
coding, the owner approved the precisions V1–V9 and W1–W6, now ADR-0026 §11 (events entered only
into free space; tie chains across barlines written with the longest values first; tuplet notes
across a barline refused until F1.11c; free bars grow; a deletion leaves a gap and takes along the
grace notes, slurs and empty tuplets; a move never splits; a new pitch follows the tie chain;
nothing entered past the last bar; deleting bars clips gradual tempo changes and carries the tempo
as an immediate mark (at the start of the score, a gradual change cut in the middle gives its
target tempo: owner's choice after a first draft used its starting tempo); a cascade by the form checks; no insertion from a bar repeat's source to its
end). Implemented in `core-model`: the module `command` (`Command`: `EnterEvent`, `DeleteEvent`,
`ChangeEvent` with `EventChange`, `InsertBars`, `DeleteBars`), `Transaction::execute` and
`Editor::execute` with atomic commands, the gestures (`begin_gesture`/`update_gesture`/
`end_gesture`/`cancel_gesture`, compaction of the `Replace` inverses, tempo map derived live,
`CommandError::GestureOpen`/`NoGesture`), the **local check** `Document::check_cells` (the rules an
event change can break, on the touched cells only; `validate` split into `check_chunk`), the derived
**backward tie index** (`tie_index`, `Document::ties_into`) on the generic `IdRefs<T>` (the former
`SlurRefs`), the internal `ChangeSet::notes_gone`, new typed errors (`PastLastBar`,
`TupletAcrossBarline`, `StartsPastBarline`, `NotWritable`, `InsideBarRepeat`, `NoBarsLeft`). Tests
in `src/command_tests.rs`: 19 hand-written cases and a property test with the full `validate` after
every random command (seven injected bugs caught). **Known limit (W4):** deleting the first bars in
the middle of a gradual tempo change starts the score at the tempo the change arrives at, and the
change is deleted (a gradual change cannot open the score, ADR-0021). **F1.11b part 2b done**
(2026-11-05, same branch): before coding, the owner approved the precisions X1–X10, now ADR-0026
§11 (voltas added a whole group at a time and repeats in pairs; removing cascades, adding, moving
and changing never delete; a bar repeat over music refused; a change is the whole new description
with the same ID and kind; clefs and keys change no pitch; tuplets added empty, changed in place,
removed with their notes; initial values set, never removed; per-bar data that does not move a
barline here, the rest in F1.11c; a local check of the marks). The property test then found that
`InsertBars` put new bars between two voltas of a group, outside both: the owner chose **X11**,
the new bars join the earlier volta and its end repeat moves with them. Implemented in
`core-model`: the module `mark_command` (`MarkSpec`, `NewVolta`) with the commands `AddMark`,
`ChangeMark`, `RemoveMark`, `AddRepeat`, `AddVoltas`, `AddTuplet`, `ChangeTuplet`, `RemoveTuplet`,
`SetInitial`, `SetBarGrouping`, `SetUncounted`, `SetNumberingRestart`; `command::check` with the
new `Document::check_objects`; the in-place replacement of a tuplet in `edit.rs`; new typed errors
`MarkKindMismatch` and `NotAMark`; history steps shrunk to their length (`Step::undoing`). Tests:
16 hand-written cases in `src/mark_command_tests.rs`, the property test drawing from 21 kinds of
command (12 000 sequences passed), seven injected bugs caught; `tests/history_memory.rs` (the
history estimate is exact to the byte but for texts; it fails below 90%); the normal and heavy
scores generated by the shared `tests/common/score.rs`. Benchmarks `benches/editor.rs`, heavy
score, instructions: a note ≈ 8 700, a dynamic ≈ 5 200, undoing a 200-note paste ≈ 385 000,
inserting a bar ≈ 132 000, deleting one ≈ 978 000, one gesture update ≈ 14 500: far under 1 ms
and 16 ms. F1.11b was merged with PR #19 (SCALETTA v0.24). **F1.11c part 1 done** (2026-11-05,
`feature/f1-11c-meter-change`, not yet in a PR): before coding, the owner approved Y1–Y6, now
ADR-0026 §11 (`ChangeMeter` and `SetIrregularBar` with a `MeterMode`; `KeepBars` keeps every bar's
contents; stale per-bar groupings removed; contradictions refused; no change inside a bar repeat;
the bulk edit of the meter map moved to part 2); the property test then found that a shortened bar
could leave a tie or slur going backwards in score order, and the owner chose **Y7**, refuse it;
and that `InsertBars` (part 2a) let a pass rule ending exactly at the insertion point grow out of
its section: **Y8**, ends exactly at the point stay before the new bars (hairpins, pass rules,
gradual tempo changes).
Implemented in `core-model`: the module `meter_command` (`MeterMode::KeepBars`, `check_overfull`),
eight hand-written cases, two more kinds of command in the property test, six injected bugs
caught; benchmarks: a 3/4 at the middle of the heavy score ≈ 5.7 million instructions, a bar made
irregular ≈ 122 000. F1.11c part 2 was split in two by the owner (2026-11-05). **F1.11c part 2a done** (2026-11-05, same
branch): before coding, the owner approved Z1–Z5, now ADR-0026 §11 (the bulk edit of the meter map
`MeterMap::replace_span` with the primitive edit `MeterEdit::Span`; none for the tempo map; tuplet
notes across a barline split inside their tuplet in its own values, which lifts V4 for `EnterEvent`;
one splitting function, `command::split_values`, for `EnterEvent` and `Rewrite`). The error
`TupletAcrossBarline` is gone; `BarSpan` gained its setters. Tests: two cases and an oracle property
test for `replace_span`, three cases for tuplet splits, the command property test now entering
notes inside tuplets; three injected bugs caught (one only by a case written for it). Benchmark:
`replace_span` of 60 bars ≈ 77 000 instructions. **F1.11c part 2b done** (2026-11-05, same branch): before
coding, the owner approved R1–R11, now ADR-0026 §11 (the region up to the next meter change or free
bar; a grid with an irregular last bar so nothing after moves; pickups and free bars kept; the same
algorithm for `SetIrregularBar` and removals; events and marks placed by position, tie chains inside
tuplets, ties and slur ends moved to the last part; whole-bar rests written out; bars split under
form markings; bar repeats refuse). Implemented in `core-model`: the module `rewrite`
(`MeterMode::Rewrite`), `command::replace_event_at`; `ChangeSet::cell` drops recent duplicates and
the editor deduplicates the cells before the local check. Tests: nine hand-written cases, `Rewrite`
in the property test (half the cases without the bar repeat), seven injected bugs caught (five only
by cases written for them). Benchmarks: a rewrite of 60 bars × 41 voices of the heavy score ≈ 118
million instructions (200 million before two fixes found with the profile), 10 bars of the normal
score ≈ 5.3 million; history 2.9 MB. **Open (owner's choice, 2026-11-05):** that rewrite may exceed
the 16 ms of ADR-0026 §8 on the reference laptop: accepted for now, to be measured in real time with
the interface (F2.23) and optimised then if needed (for example with a bulk move of a run of events).
F1.11c was merged with PR #20 (SCALETTA v0.27); phase F1-B is complete.
**F1.12 done** (2026-11-05, `feature/f1-12-unroll`, not yet in a PR): before coding, the owner
approved P1–P8, now ADR-0025 §12 (the path in `orchestra-playback`, derived data; pass index,
section play, exact start and a time shift per played bar; bar-repeat sources per staff; the pass
rules as a query; where each bar is played; the pass-specific offsets table moved to F1.14; whole
rebuild on form, bars or maps; finite by construction). Implemented: the module `unroll`
(`Unrolled`, `PlayedBar`, `StaffContent`, `UnrollError`); tests: sixteen cases (the hard cases of
ADR-0025 §10) and a property test on random forms (40 000 cases passed); eight injected bugs
caught; benchmark ≈ 2.5–3.9 million instructions for 900–1 450 played bars. F1.12 was merged with PR #21 (SCALETTA v0.28).
**F1.13 in progress** (2026-11-05, `feature/f1-13-adr-playback`): research (Dorico, MuseScore,
Sibelius, MusicXML 4.0, Standard MIDI File, MIDI 2.0, MIDI Tuning Standard; the owner asked for the
exchange formats too) and the draft **ADR-0027** (Proposed), with the choices G1–G14 for the owner
(played notes in exact musical time with exact pitch and 16-bit velocity; ties as one note;
articulation and dynamic defaults; grace notes on the beat; ornaments and fermatas deferred;
offsets and bounds; the cell as the incremental unit; intonation D22 after F3.04; the split into
F1.13b and F1.13c). **ADR-0027 Accepted** the same day: the owner changed G4 (dynamics bounded to
*pppp*–*ffff*, more *p*s or *f*s played as the extremes, ten levels spread evenly), G7
(acciaccaturas before the beat, taking time from the previous note; appoggiaturas on the beat) and
G9 (fermatas deferred, then a longer sound, never a slower tempo), and approved the rest.
Decision D22 closed: 12-TET with exact microtones now, tunings after F3.04. **F1.13b done** (2026-11-05,
same branch): before coding, the owner approved N1–N10, now ADR-0027 §13 (ties followed only where
their target sounds next; one note per notehead; shortening on the last notehead, accents on the
first; tenuto with staccato as portato; acciaccaturas from the previous note along the path, after
its `After` graces; arpeggios; chain offsets; *mf* until the dynamics; a whole `Performance`).
Implemented: the module `perform` of `orchestra-playback` (`Performance`, `PlayedNote`,
`PerformError`, `PROVISIONAL_VELOCITY`); fourteen cases and a property test; ten injected bugs
caught. **F1.13c part 1 done** (2026-11-05, same branch): before coding, the owner approved the
precisions H1–H13 and, asking that an accent be louder at the attack only and then go back to its
dynamic at a fixed speed (more slowly after *sf* and the like), the **amendment H14–H17** of
ADR-0027 (§14): every played note has an attack profile (`velocity`, `hold`, `settle_in` in seconds,
`settle_to`), articulation accents are fixed steps instead of percentages, *fp* is *f* held 0.3 s
then *p* in 0.1 s and *pf* the reverse. Implemented: the module `loudness` of `orchestra-playback`
(per-voice timelines along the path, hairpin plans, dynamic accents, the profile, the exact
up-scaling; `INITIAL_VELOCITY` replaces `PROVISIONAL_VELOCITY`); sixteen cases in
`tests/loudness_cases.rs`, the property test with random dynamics, accents and hairpins and an
oracle of the level along the path; nine injected bugs caught. **F1.13c part 2 done** (2026-11-05,
same branch): `ChangeSet::dynamics_changed` in `core-model` (recorded by every insertion and removal
of a dynamic or hairpin, so a removed one still names its instrument); `Performance::update(doc,
path, changes)` in the new module `perform::update`, identical to a full computation: velocities
only, in the stretch where a voice's timeline really changed (`Timeline::changed`), after a change
of the dynamics; a window of played bars around every changed cell, computed by the same
`perform_range` and spliced in place into the sorted lists (now in a total order: start, pitch,
voice, notehead, played bar); everything on a change of the form or the bars, nothing on a tempo
change. `PlayedBar::written_start` added to the path. Tests: six cases with the real editor and a
property test of random command sequences with undo and redo against a full computation; thirteen
mutations, ten real bugs caught, three equivalent; one mutation revealed that a window's bounds could
chase each other for ever (fixed: they only move outwards). Benchmarks `benches/perform.rs` on the
heavy score: the whole performance ≈ 1.67 billion instructions (≈ 0.5 s natively), a note's update
≈ 1.24 million (natively ≈ 0.6 ms mean, 0.96 ms worst, on the development machine), a dynamic's
≈ 2.11 million, after three fixes found with the profile (integer up-scaling, a per-bar summary of
the notes, `Vec::splice` instead of a new list). **To measure on the reference laptop** with the
interface (F2.23), as for the meter rewrite. The editor's `add_dynamic` benchmark grew by 8–9% (≈ 440
instructions per dynamic, the new list of the change set): accepted by the owner with
`Bench-regression: accepted`. SCALETTA v0.32 closes F1.13c and F1.13. **PR #22** (F1.13: ADR-0027,
parts b and c): after four cancelled macOS jobs that never got a runner, the re-run of 2026-11-06 got
one and every check is green (head `6dd728e`, state CLEAN). **Not merged yet:** the merge command was
refused by the session's permission classifier; the owner merges it, or allows the merge.

**F1.14 done** (2026-11-06, branch `feature/f1-14-soglia-tolleranza`, from PR #22's head): **ADR-0028
Accepted**, the DAW move and the tolerance threshold (decision D09 closed: 1/32 in musical time, with a
milliseconds variant). The owner approved Q1–Q10 and added the conscious **performance-only** choice
(offsets of any size, never the score), and the same pair for every DAW edit; for velocity the
reverse (by default only the performance, by choice the written dynamics too, F3). SCALETTA v0.33:
F1.14 split into F1.14 (the ADR), F1.14b and F1.14c, one PR for the whole step. **F1.14b done**
(2026-11-06, same branch): before coding the owner approved T1–T7 (ADR-0028 §10). In `core-model`:
the modules `tolerance` (`Tolerance`, `ToleranceSettings` in the document, `Command::SetTolerance`),
`pass_offsets` (`PassOffsets` per instrument, `Edit::SetPassOffsets`) and `daw_command`
(`Command::MovePlayed` with `MoveMode::ByThreshold`/`PerformanceOnly`: within the threshold an
offset, beyond it a move to the grid with the residual, refusals typed; tie chains moved whole); the
editor clears the pass entries of deleted notes after every command (T5) and compacts them in
gestures; `validate` rule 12; `ChangeSet::tolerance_changed`. In `playback`: pass entries added to the
played notes (T3, T4). Tests: twelve cases and a property test in `src/daw_command_tests.rs`, three
cases in `tests/perform_cases.rs`, DAW moves in `tests/update_props.rs`; eleven injected bugs caught,
one equivalent. Benchmarks: a DAW drag ≈ 23 000 instructions per update on the heavy score; the plain
gesture +2.4%; the whole performance +1.0% and a note's update +1.9% (after a shortcut that skips zero
additions: +7% without it). PR #22 merged on 2026-11-06 (owner's ok), its branch deleted.

**F1.14c done** (2026-11-06, same branch): before coding the owner approved U1–U9 (ADR-0028 §11).
`Command::ResizePlayed` (`length` offset wanted, the rules' `scale`, grid, mode): within the
threshold a length offset, beyond it the written end on the grid and the residual `length − Δ ×
scale`, so the played end lands exactly; `MoveMode::SplitAtBarlines` ("move anyway"); both
rewrite the written tie chain (`rewrite_chain`: cut at barlines, longest values first, the pieces'
IDs reused in order, surplus deleted, slurs and `After` graces following the end). New error
`ScaleNotPositive`. Tests: seven more cases, resizes and splits in both property tests; nine
injected bugs caught (three after cases written for them). A resize drag ≈ 74 000 instructions per
update on the heavy score. **F1.14 complete**, merged with PR #23 (SCALETTA v0.35).

**F1.15 in progress** (2026-11-06, `feature/f1-15-file-format`), split as approved in the briefing
into the ADR (F1.15), the implementation (F1.15b) and the golden files with the migrations
(F1.15c). A spike (`spikes/fileformat/`, `RESULTS.md`) encoded the real normal and heavy scores:
every candidate reads 100 bars in ≤ 30 ms natively; JSON with compact values reads the heavy score
in ≈ 100 ms, RON is 3–5× slower and its generic tree cannot read enums back, postcard is fastest
but not self-describing. Draft **ADR-0029** with the choices S1–S14 for the owner:
JSON with `serde`/`serde_json` only in `io`, one plain uncompressed file in version 1 (a zip as the
alternative; media later, beside the file), deterministic one-record-per-line layout, a file schema
separate from the model with `Document::from_parts`, the version as the first member, canonical
rational strings, compact pitches and note values, no floats, strict loading (unknown fields
refused), limits (1 024 tracks, 1 GiB), rule 13 against meter changes past the last bar, migrations
on `serde_json::Value`, golden and round-trip tests, atomic saving, the extension `.orchestra`.
**ADR-0029 Accepted** the same day (D10 closed): the owner approved S1–S14 as recommended
(one plain JSON file in version 1, compression possible later as a new version; a 1 GiB limit,
since audio and video will live beside the file, never inside), and added two precisions: the
version-1 reader already recognises zip and gzip signatures and answers "made with a newer
Orchestra" (S5); only structural absences are omitted, user settings such as the tolerance are
always written, so a revised program default never changes a saved project (S6). SCALETTA v0.36
adds F1.15b and F1.15c, one PR for the whole step. **F1.15b part 1 done** (2026-11-06, same
branch; split proposed in the briefing and approved): before coding, the owner approved L1–L8, now
in ADR-0029 ("Precisions L1–L8"). In `core-time`: `Display` and a strict `FromStr` for `Rational`
(canonical text only, `ParseRationalError`; the oracle found an error-precedence bug, fixed). In
`core-model`: `from_raw` on every ID type, public constructors of the leaf values with their IDs,
the module `parts` (`DocumentParts` and its containers, `Document::to_parts`,
`Document::from_parts`, which **replays the description through the builder** with the counter in
a script mode handing out the saved IDs, checks IDs unique and issued, runs `validate` and
compares the rebuilt description to refuse lists out of order), `MAX_TRACKS = 1024` in the
builder, rule 13 of `validate` (no meter-map entry past the last bar), new errors `ZeroId`,
`DuplicateId`, `IdNotIssued`, `TooManyTracks`, `NotCanonical`. Tests: the round trip after every
step of every property test of edits and commands (and the refusal of every invalid document they
meet), `src/parts_tests.rs` (nine cases), `tests/rational_text.rs` (cases, round trip, oracle);
seventeen injected bugs caught. Benchmarks `benches/parts.rs`: `to_parts` ≈ 1.2 M / 35.7 M
instructions (normal / heavy), `from_parts` ≈ 29 M / 882 M. **F1.15b part 2 done**
(2026-11-06, same branch): before coding, the owner approved I1–I10, now in ADR-0029 ("Precisions
I1–I10", with three details settled while implementing: `to_bytes` returns a `Result`, the
`Schema` error's line is optional for the conversion's errors, which name the object by ID, and
an omitted default list written explicitly still loads). In `orchestra-io`, the module `project`
(`codec`: the strict text forms and the named enumerations; `schema`: the serde structs of
version 1 with `deny_unknown_fields`; `convert`: schema ⇄ `DocumentParts`; `writer`: the
one-record-per-line formatter; `header`: the version before the rest, with the zip and gzip
signatures), the API `save`/`load`/`to_bytes`/`from_bytes`, `LoadError`/`SaveError`, the safe save
(temporary file in the same directory, sync, rename, directory sync in `src/platform/` behind the
`FileSystem` trait, the crate's first platform code). `serde` 1.0.229 and `serde_json` 1.0.154 in
the workspace (only `io` uses them). Tests: `tests/project_cases.rs` (round trips of a document with
every kind of object, `tests/common/everything.rs`, and of the normal and heavy scores, byte for
byte; layout; BOM and CRLF; every refusal; saving over a file), `tests/project_props.rs` (every
truncation refused, corruption never panicking, random commands round-tripping); seven injected
bugs caught, three after cases written for them. Benchmarks `benches/project.rs`: saving ≈ 42 M / 1.23 G instructions (normal / heavy), loading ≈ 74 M / 2.2 G; natively 5.5 / 168 ms to save and 11 / 396 ms to load, files of 0.84 / 25.4 MB (the heavy load to be measured on the reference laptop, F2.23).
Binary: about +0.6 MB stripped (1.18 MB against 0.55 MB for a probe using only the model). F1.15b
complete (SCALETTA v0.38, which also adds to F2.23 the measurement of the heavy score's opening on
the reference laptop). **F1.15c done** (2026-11-06, same branch): fifteen golden files of version 1
in `crates/io/tests/golden/v1/` (one per kind of saved object, a document with an exhausted
counter, and `everything`), built by `tests/common/golden_docs.rs`, written once by an ignored test
that never overwrites; `tests/golden.rs` compares each with its document (IDs included) and its
bytes, loads every file of every version, refuses every truncation, and feeds random JSON values
into the `everything` file. The migration machinery `src/project/migrate.rs` (the chain on the
generic JSON tree, empty for now, tested with a test-only two-step chain; new
`LoadError::Migration`), wired into `from_bytes` for older versions. `.gitattributes` states LF for
`*.orchestra`. The owner reviewed the golden files by eye on 2026-11-07, as ADR-0029 S12 asks
("hand-reviewed" files): done. F1.15 was merged with PR #25 (2026-11-06), together with ADR-0030
(PR #26: macOS no longer blocks merges).

**Step F1.16** (`feature/f1-16-test-scores`, 2026-11-07). The owner first chose to put the
generator in `test-support`; the analysis found that ADR-0016 §6 forbids that crate to depend on any
workspace crate, so the owner chose option B: **ADR-0031 (Accepted, 2026-11-07)**, a second
test-only crate **`orchestra-test-scores`** (`crates/test-scores`, depending on `core-time` and
`core-model` only, `[dev-dependencies]` only, enforced by the same `cargo xtask check` step; panics
allowed because its input is valid by construction; no `unsafe`). The step was split (SCALETTA
v0.40): **F1.16** moves `crates/core-model/tests/common/score.rs` into the crate as the **plain**
preset, unchanged in output, and migrates its seven includers (`core-model`: `tests/memory.rs`,
`tests/history_memory.rs`, `benches/editor.rs`, `benches/parts.rs`; `io`: `tests/project_cases.rs`,
`benches/project.rs`; `playback`: `benches/perform.rs`) plus `spikes/fileformat`.
`tests/plain_fingerprint.rs` pins the four plain documents (length + FNV-1a of the saved bytes),
values computed both with the new crate and with the old file on `main` (identical). Merged with
PR #27 (2026-11-07), CI green on the three platforms, benchmarks without regressions; SCALETTA
v0.41.

**Step F1.16b** (`feature/f1-16b-full-score`, 2026-11-07). SCALETTA v0.42 split the old F1.16b
into F1.16b (the full preset) and F1.16c (the phase benchmarks). The owner approved a written
specification first: a **plausible** score rather than a dense catalogue (option A), a real
ensemble, and three exceptions (no lettered numbering, no numbering restart, no short last bar).
The **full** preset is in `crates/test-scores/src/full/` (`plan.rs`, `ensemble.rs`, `music.rs`,
`marks.rs`). Each movement has 100 bars: a pickup and A repeated with two voltas, B in 6/8 with a
hemiola, C from the segno, D in 3/4 with a free cadenza and a D.S. al Coda, then a coda. The normal
size is one movement for 10 staves; the heavy size is ten movements in rotating keys for 30
staves. The D.S. uses `RepeatsAfterJump::Play`, so the later movements keep their repeats (see
the open item below). `tests/full.rs` checks coverage (every object kind of
`everything.rs`, every articulation and ornament), the unrolled length (133 / 1 330 bars), the
performance and the save/load round trip. `tests/full_fingerprint.rs` pins the output, and a unit
test checks that every rhythm cell fills its bar. **Density:** 3 939 noteheads in the normal size
and 77 225 in the heavy one, about half of plain. My specification had wrongly estimated it as
similar to plain; the owner kept the realistic density (option A, 2026-11-07), and plain still
covers the dense case. Merged with PR #29 (2026-11-07), CI green on the three platforms; SCALETTA
v0.43.

**Step F1.16c** (`feature/f1-16c-phase-benchmarks`, 2026-11-07). The owner chose (a) and (b), the
size table, and a rule to turn instructions into time. The phase benchmarks are in
`crates/test-scores/benches/phase.rs`, on the full preset, counted in instructions:
- `open`, normal and heavy: bytes → document → unrolled path → played notes;
- `edit`: (a) a note goes up a step from the notation, (b) the same note is dragged from the DAW
  within the threshold. Each is measured as command + path update + played-notes update, on a
  violin I note in the repeat of A, normal and heavy;
- `unroll` and `save`, normal only.

The rule for time is **1 instruction per nanosecond** on the reference laptop, deliberately
pessimistic. With it: open 100 bars 86.6 M ≈ 87 ms (budget 1 s); heavy 2.03 G ≈ 2 s; an edit
0.39–0.49 M ≈ 0.5 ms (budget 50 ms); unroll 0.38 M; save 24 M. A piano note costs about 1.6 M,
because its update window is larger. The CI job grows by about 2.5 minutes. Benchmarks run
outside `cargo xtask bench` need `GUNGRAUN_ENVS=TMPDIR`, or Valgrind fails to start in the
sandbox; `xtask` already does this. Merged with PR #31 (2026-11-07), CI green on the three
platforms (the bench job went from about 13 to about 15 minutes); SCALETTA v0.44, F1.16 complete.
Step **F1.18** (`feature/f1-18-midi-export`, 2026-11-08): before the code the owner accepted
**ADR-0032, MIDI file export v0** (choices E1–E12), and asked that MIDI 1.0 be confined to the file
export, with **MIDI 2.0 by default inside the program** (SCALETTA v0.45: requirement in F3.01, a
MIDI 2.0 file export as an option with F3.04). Implemented in `crates/io/src/midi/`: our own SMF
1.0 encoder (format 1, 960 ticks per quarter, no running status), the tempo rebuilt from the path's
seconds with two exact tempo steps per stretch (units of 1/960 µs), a time signature of each played
bar's real length (a marker for unwritable meters), one channel per instrument (shared beyond 15),
optional General MIDI programs, velocity `max(v, s) >> 9` at least 1, the attack profile as a CC 11
curve in 10 ms steps owned by the latest attack, microtones as pitch bend (RPN ±2) with rounding on
conflict, unisons re-attacked and closed by the last note in the track holding the key. `io` now
depends on `playback` (`docs/ARCHITECTURE.md`); the safe write moved to `src/safe_write.rs`, shared
by the project file and the export; `midly` is a dev-dependency only, the tests' independent
reader. Example `cargo run -p orchestra-io --example export_midi -- (full|plain) (normal|heavy)
OUT.mid` or `-- listening OUT.mid` (the file for tuning ADR-0027 §14 by ear). Tests: a byte-exact
case, 13 cases read back with `midly`, a property test on random scores (an injected tempo bug
caught); benchmarks 18.4 M instructions (normal full preset) and 443 M (heavy), within the
proposed budgets. **Three precisions found while coding, approved by the owner and recorded as ADR-0032
P1–P3 (2026-11-08):** (P1) two attacks of one key at the same tick on one channel are one attack
(236 of the 5 248 notes of the full preset); (P2) between breakpoints, in a constant stretch with a
non-integer number of µs per quarter, a note can be off by up to Δ/4 units of 1/960 µs (21 µs on
the full preset; breakpoints exact); (P3) the lead-in marker's text comes from the caller, none by
default. **Listening, round 1 (2026-11-08):** the owner listened with FluidSynth and FluidR3 GM
and asked for every time a little longer; approved as ADR-0027 §15 (new section, tuning by ear,
one round after another): stress/soft accent 0.2 s, accent 0.25 s, marcato 0.3 s, *rf* 0.5 s,
*sf* 0.8 s, *sffz* 1.0 s, *fp*/*pf* held 0.5 s, *sfp*/*sfpp* held 0.3 s (they had no hold).
**Listening, round 2 (same day, §15):** accent +22 and marcato +30 (were +15, +22), *sfp*/*sfpp*
from *fff* held 0.2 s then down in 0.2 s, *fp*/*pf* held 0.6 s, *rf*/*sf*/*sffz* back to 0.4 /
0.6 / 0.8 s. The owner wants **all the dynamics reviewed again** later (F3, internal instruments).
The owner approved round 2 as it is. **F1.18 done** (2026-11-08, PR #33, merged; SCALETTA v0.46,
PR #34).
**F1.17 done (2026-11-08, PR #35, merged; SCALETTA v0.47):** the phase close. The owner approved the
recommendations: the **test command of milestone M1** is an example of `orchestra-io`, `cargo run
-p orchestra-io --example m1 -- OUT_DIR [--heavy] [--notes]`, on the normal full preset (heavy
with `--heavy`). It creates the score, saves it as `m1.orchestra`, reopens it and checks it is
identical (`same_content`, `to_parts`, the bytes of a second save), prints the played bars (bar,
pass, section play, seconds) and the notes per instrument (every note with `--notes`), and
exports `m1.mid`. Normal preset: 100 bars, 9 instruments, a 509 739-byte file, 133 played bars,
5 248 notes, a 49 481-byte MIDI file with no warning; heavy: 1 000 bars, 28 instruments, 1 330
played bars, 101 783 notes. The General MIDI program table moved to `examples/common/gm.rs`,
shared with `export_midi`. Developer tool, `User-visible: no`, guides unchanged. ROADMAP's status
rewritten as a summary of the end of Phase 1. SCALETTA v0.47: D13 closed (automatic save in
F2.14 confirmed), the playback options of ADR-0027 §14–§15 in the Preferences of F2.12.
**Codebase review (2026-11-08, not a SCALETTA step):** at the owner's request Claude analysed the
whole codebase for duplicated, obsolete, redundant and unoptimised code and wrote a report
(points A1–A3, B1–B20, C1–C7, D1–D7, E1); the owner approved all of it and decided E1. Done in six
pull requests, each with `cargo xtask check` and the benchmark gate:
- **#37 (E1, merged):** a pitch exactly half way between two MIDI keys takes the **lower** key
  bent up by a half everywhere; **ADR-0033** (Accepted) amends ADR-0032 E9, which said "halves
  up". One implementation, `MidiNote::nearest`, shared by `Pitch::midi` and the MIDI export, also
  for bend conflicts. Checked beforehand: bends stay inside ±2 semitones, the range ends move as in
  `Pitch::midi`, no reference score has microtones. The gate first measured the export at +10%
  (rational arithmetic for every note); an integer fast path made it 2% faster than before.
- **#38 (B, C, D1, merged):** one `const_try!`, one Stein GCD, `Debug` through `Display`, the
  unread `Segment::start_ticks` removed; `BarList::key`, `ObjectRef::raw_id`, shared text and
  jump-marker checks, `add_ref`/`drop_ref`, `BarRepeat::covered`, `Document::point_position`,
  one tempo re-derivation in the editor (undo/redo no longer clone the tempo map); public
  `IdMap`/`IdSet` used by `playback` and `io`; grace-note helpers in `playback`; one
  `scaled_round` in the MIDI encoder (a profile overflow is now an error, not a silent
  saturation); one table of alteration signs.
- **#39 (A3, B11–B13, merged):** `core-model/src/chain.rs`, the one implementation of tie chains
  for entering notes, rewriting bars and DAW moves (same IDs as before); `with_…` methods instead
  of rebuilding objects field by field.
- **#40 (A1, B9, B10, D7, merged):** the builder places objects through the edit layer
  (`Document::place_object`), giving IDs back on refusal (`IdCounter::give_back`). The gate
  measured loading at +17%/+21%; a **voice index** (`Document::voice_index`) and an
  allocation-free `insert_event` made it 0.8%/4.6% faster than before.
- **#41 (A2, merged):** `FormSections` / `Document::form_sections`, one reading of the repeated sections for
  validation (`last_end`) and playback (`last`).
- **#42 (D3, D4, merged):** binary searches for meter changes (`MeterMap::meter_change_at`,
  `meter_change_in_force`); `playback` borrows events instead of cloning them.
Benchmark gate of #40–#42 together against `main`: no regression (worst +1.1%), `voice_lookup`
−81%, editor commands −25% to −41%. **Not done, with the reason:** B20 (test helpers mean different
things per file), D5/D6 (no benchmark exercises grace runs or long notes; the reference scores
have 4 grace notes), the written tempi kept in the tempo map's segments (documented as kept for the
metronome and the interface), `palette()` rebuilt per call (a documented choice). #40–#42 were
stacked and merged in order once their CI was green, each next one retargeted to `main` before
its base branch was deleted. SCALETTA v0.48 records the review, ADR-0033 under F1.18, and in
F2.23 the new measurements and a benchmark with many grace notes and long notes (D5, D6).
**Second codebase review (2026-11-09, not a SCALETTA step):** at the owner's request Claude
analysed the codebase for practices that high-quality code avoids (points P1.1–P1.4 robustness,
P2.1–P2.3 errors, P3.1–P3.4 maintainability, P4.1–P4.4 minor); the owner approved all of it, one
pull request per group, and asked for an ADR for P3.3 (public API policy). Progress:
- **P1 (robustness, `fix/review2-p1-robustness`):** unique temporary names in `safe_write`
  (process id + atomic serial, a taken name skipped, at most 64 tries); the `commit-msg` hook
  checks only the subject for exemptions, runs in strict mode and accepts an amend whose guide
  edits are already in HEAD; `core-time::invariant::{convert_or, some_or}` replace the silent
  `try_from(..).unwrap_or(..)` fallbacks where a failure is a bug (debug builds stop there,
  release builds keep the fallback); the `rational!` macro writes rational constants checked at
  compile time, replacing the `Err(_) => Rational::ZERO` fallbacks (5 sites).
- **P2 (errors, `fix/review2-p2-errors`, stacked on P1):** `DocumentError::Inconsistent { at }`
  records the source location of the failed check (`DocumentError::inconsistent()`,
  `#[track_caller]`); `LoadError` gives its cause through `source()`; the `Io` variants of
  `LoadError`, `SaveError` and `MidiError` keep the operating system's error code (`os_code`);
  `MigrationError` replaces the `String` of the migrations, as ADR-0029 S11 already said; `load`
  opens the file once and caps the read at the size limit.
- **P3.1 and P3.4 (`refactor/review2-p3-clarity`, stacked on P2):** comments no longer cite the
  first review's points or describe old code (49 places rewritten in the present tense); 651
  decision codes qualified with their ADR (`(ADR-0026 V2)`), codes left bare inside a parenthesis
  or under a heading that names the ADR; the rule is in DOCUMENTATION "Comments: references to
  decisions". `MeterMap`/`BarSpan::set_uncounted(bar, bool) -> bool` became
  `set_numbering(bar, BarCounting) -> BarCounting`; `test_scores::plain(size, bool)` takes
  `Instruments::{Plain, WithEditing}`.
- **P4 (minor, `chore/review2-p4-minor`, stacked on P3):** `timeout-minutes` on every CI job
  (45/20/90); `#![deny(unsafe_code)]` in `io`, `audio-engine` and `plugin-host`; P4.3 measured and
  **not changed** (the undo of a 200-note paste is ≈ 235 000 instructions in all; the clone keeps
  a failed undo's step whole, documented next to it); `safe_write` saves through symbolic links
  and keeps the Unix permission bits of the file it replaces (within ADR-0029 S13: the temporary
  file still sits in the real file's directory).
- **ADR-0034 (Accepted by the owner, 2026-11-09, PR #46):** private modules with one root path per
  item, error and warning enums exhaustive (the review report had first suggested the opposite;
  the ADR explains why the exhaustive `match` of the interface's Fluent mapping matters more),
  `#[non_exhaustive]` only where a generic case is right.
- **P3.3 and P3.2 (`refactor/review2-p3-api`, tag `pre-refactor-2026-11-09` before it):**
  ADR-0034 implemented: the modules of `core-time`, `core-model`, `playback` and `io` are private,
  their API is the root re-exports (the named namespaces `core-time::invariant` and `io::midi`
  say why); `PerformError`, `UnrollError`, `MidiError` and `MidiWarning` are exhaustive again;
  `MarkSpec` and `EventChange` state why they stay `#[non_exhaustive]`. `document.rs` became
  `document/{mod, error, structure, builder}.rs`; `place_object`, `change_event`, `enter_event`,
  `rewrite_chain` and `Unrolled::new` (now `Walk`) are split into their steps. The
  `too_many_lines` allows left are flat lists (error `Display`s, schema mappings, `object_of`'s
  constructors, test tables): not split, with the reason kept next to each.
- **Benchmark gate of #49:** `add_dynamic` first measured +11% (the duplicate check scanned every
  dynamic with a bar lookup that LLVM stopped inlining after the split): fixed with a binary
  search, now 12.6% faster than before. `parts::to_parts` stays +6.1%/+6.2% (1.23 M → 1.31 M
  instructions on the normal score, ≈ 0.3 ms): the code and the work are unchanged, only the
  generated copy of a bar's events (`[PlacedEvent]::to_vec`) is slower, from the new layout of
  codegen units after `document.rs` was split. **Accepted by the owner** (2026-11-09) with the
  `Bench-regression: accepted` trailer of ADR-0017.
- **Review 2 complete** once this PR is merged.
**Third codebase review (2026-11-09, not a SCALETTA step):** at the owner's request Claude
analysed the codebase again for duplicated, obsolete, redundant and unoptimised code (points
A1–A6, B1, C1; nothing obsolete found); the owner approved all of it as proposed, one pull request
per group. Progress:
- **A1, A2, A3, A5, B1 (`refactor/review3-dedup`):** one implementation of the meter-change lookups
  for `BarSpan` and `MeterMap` (`Sources`); `DocumentBuilder::staff_of` for chords and rests;
  `ObjectRef::is_form_marking`, the one list of form markings, with the difference between the
  change set (bars and numbering included) and the local check written down; `mark_from_file` for
  the four kinds of marks of the file; the complexity notes of the `place_*` methods made exact.
- **A4 (`refactor/review3-io-failure`, stacked on the first):** `IoFailure`, one public type for
  the `Io` variants of `LoadError`, `SaveError` and `MidiError` (`Io(IoFailure)`), with its own
  `Display` and as their `source()`; it replaces `safe_write::WriteFailure` and `describe`.
- **A6 (`refactor/review3-test-helper`, stacked on A4):** the `d(n, den)` duration shorthand,
  identical in 14 test and benchmark files of `core-model`, lives once in
  `tests/common/duration.rs` (integration tests and benchmarks, by `#[path]`) and in
  `src/test_util.rs` (unit tests, `#[cfg(test)]`); same-named helpers with another meaning stay.
- **C1 (tried, not changed):** the +6% of `to_parts` (1 231 868 → 1 308 207 instructions on the
  normal score) is entirely in `[PlacedEvent]::to_vec`, the copy of a bar's events: the same
  derived `Clone` on unchanged code, compiled by LLVM into a different instruction sequence
  (192 → 210 instructions in the function, a different loop) since `document.rs` was split. No
  source-level fix short of chasing the inliner's heuristics; the robust lever, a release profile
  with `codegen-units = 1` or LTO for the whole project, changes build time and binary size
  (CLAUDE.md §5) and would need its own ADR. The regression stays accepted (#49).
- **C1 follow-up, ADR-0035 (Accepted by the owner 2026-11-09, PR #53):** the release profile
  measured four ways (default, `codegen-units = 1`, thin LTO, fat LTO + one unit) on all 97
  benchmarks; proposed `codegen-units = 1` (`to_parts` back to 1 236 653, mean −2.6%, worst +2.0%,
  `m1` 30% smaller, benchmark builds no slower, a single release build about twice as long).
  The profile itself is in `Cargo.toml` (`build/release-codegen-units`).
- **Review 3 complete** (#50–#52 merged). Not done, with the reason: P4.3 (measured, the
  clone is cheap and keeps a failed undo's step whole).

**Fourth codebase review (2026-12-01, not a SCALETTA step):** at the owner's request Claude
analysed the whole workspace for duplicated, obsolete, redundant and unoptimised code (points
A1–A9, B1, C1–C7, D1–D3; the engine's crates were clean, the duplication was in the code written
during Phase 2A); the owner approved all of it as proposed, one pull request per group, with the
snapshot tag `pre-refactor-2026-12-01` before them. Nothing changes for the user (`User-visible:
no` everywhere):
- **#116 (`ui`, A1–A4):** `Rect::contains` (7 copies + 1 inline), `look::inner_border` (9),
  `click::Clickable` with `Looks` (the click rule of 4 widgets; the swatch buttons now follow the
  half-open hit test of every button), the swatches' size and picture shared.
- **#117 (`io`, A5–A6):** `versioned::read_bounded` (5 readers) and `versioned::parse` with
  `Format` (3 small JSON formats), public errors unchanged with a `From<ParseFailure>` each;
  `config_dir::absolute_var` shared by the two directory tables.
- **#118 (`app`, A7–A9):** `file_failure::io_reason` (Open/Save, recovery, shortcut and theme
  files) and `FileFailureTexts`; one `preferences::set_label`; `action_table!` declares each
  action once.
- **#119 (tests, B1, C3):** `tests/common` in `ui` and `app` for the identical helpers;
  `ThemeTexts::file_templates` is now tested in the six languages (it was dead).
- **#120 (cleanup, C1–C4, C6):** stale comments rewritten, the splitter's unkept promise recorded
  as an open item, `Damage::add_damage` and the `menu-view-score/tracks/mixer` keys removed,
  internal dependencies declared only when used (an edit of `core-model` no longer rebuilds
  `orchestra-ui`; `docs/ARCHITECTURE.md` lists the permitted ones).
- **This PR (maintenance, C5, C7, D1, D3):** the four GUI spikes removed (in history at the tag);
  28 semver-compatible dependency updates (`cargo update`; `muda` 0.22 and `zbus` 6 are new major
  versions, to evaluate in their own step against ADR-0036); the demonstration keeps its
  localizer (building one costs about 0.23 ms, measured); `cargo xtask bench --compare` builds
  each base commit in its own `target/bench-base-target/<hash>/`, which fixes the bug of
  2026-11-02.

**Fifth codebase review (2026-12-01, not a SCALETTA step):** at the owner's request Claude
analysed the workspace again from scratch, with two new probes: every `#[allow]` turned into
`#[expect]` for a moment (the compiler names the useless ones) and a search for blocks of the
same structure under other names. The owner approved every point as proposed (snapshot tag
`pre-refactor-2026-12-01-review5`):
- **#122 (B1, ADR-0055 Accepted):** 128 of 352 `allow` silenced nothing and are removed; lints are
  now silenced with `#[expect]` (`clippy::allow_attributes = "deny"`), `cfg_attr` for the
  platform- or test-dependent ones, `allow` only in the shared `tests/common` modules. The Windows
  and macOS CI found four conditions the Linux probe could not see (fixed in the same PR).
- **#123 (A1, A2):** one public `ExchangeFileError` for the shortcut and theme files (and one error
  dialog in the application), one `SaveError` for the project, the settings and the recovery
  copies.
- **#124 (A3, A4, C2, C3, D1):** one walk over the title bar's window buttons, named scene sizes,
  `SCENES` and the parity comments brought up to date, the action texts handed to the registry
  in O(actions).
- **This PR (C1):** the `getrandom@0.3.4` exception of `deny.toml` removed. The three advisory
  exceptions (`RUSTSEC-2026-0370/0371/0372`) **stay**: the CI's fresh database still reports them
  (only the local one was stale).
Found while working: a full local test run failed once and passed on the next two runs, without
the failing test's name recorded (watch with the macOS recovery test below). Explained by the sixth
review (ADR-0054 AT1).

**Sixth codebase review (2026-12-01, not a SCALETTA step):** at the owner's request Claude
analysed the workspace for practices that high-quality code avoids. The owner approved every
point as proposed (snapshot tag `pre-refactor-2026-12-01-review6`), chose the fix of the
intermittent tests, and dropped P2.2 when Claude found its own assessment wrong:
- **#126 (P1.2, P1.3):** the new bottom crate `orchestra-invariant` (`convert_or`, `some_or` from
  `core-time`, and `ok_or_bug`); the "impossible" fallbacks of `ui` and `text` made loud in
  debug builds; `indexing_slicing` denied in every library crate, 24 panicking indexes fixed.
- **#127 (P1.1, P1.4, ADR-0054 AT1):** ~30 discarded `UiError` and the demonstration's silent
  fallbacks to the root made loud; one clock in the demonstration (`Ui::now`, `Demo::wall_clock`);
  the **cause of the intermittent recovery tests** found (a fast worker's answer taken in the same
  batch): the thread's answer is now always taken in a later batch; 60 runs in a row pass.
- **#128 (P2.1):** `Refresh` and `TitleState` instead of anonymous booleans. P2.2 (renaming the
  unused parameters of trait defaults to `_cx`) dropped: in public traits the names belong to the
  documentation.
- **This PR (P3.1, P3.2, P4):** `TempDir` in `orchestra-test-support` for the ~20 hand-made test
  folders (unique names, removed even when a test fails); `rust-toolchain.toml` pins 1.99.1
  (**the owner installs it once**: `rustup toolchain install 1.99.1 --profile minimal -c clippy,rustfmt`);
  a SCALETTA note for F2.21: split `Demo` per view.

**Seventh codebase review (2026-12-01, not a SCALETTA step):** at the owner's request Claude
analysed the workspace again from scratch for practices that high-quality code avoids, with new
angles (untrusted sizes, results that can be dropped, silent empty slices, string errors, numbers
in translated texts). The owner approved every point as proposed (snapshot tag
`pre-refactor-2026-12-01-review7`):
- **#130 (R1.1, ADR-0022 precision):** `MAX_BARS = 100 000`; `InsertBars` with a count of billions
  used to end the program for lack of memory, now it is refused before any reservation.
- **#131 (R1.2):** `#[must_use = "why"]` on the 28 methods whose result must be acted on (the
  project flow's effects first: forgetting one would not save).
- **#132 (R1.3):** `orchestra_invariant::SomeOr`; the 29 empty-slice fallbacks that depend on our
  invariants are loud in debug builds.
- **This PR (R2.1, R3.1):** `SystemMenuError` instead of `String` on macOS; the limit of numbers in
  translated texts written down (no change).

**Phase 2A started (2026-11-09).** Step **F2.01** (`docs/f2-01-ui-building-blocks`): the
building blocks of ADR-0012 checked on crates.io and measured together in `spikes/gui-blocks`
(`RESULTS.md`). Choices approved by the owner before starting: a new ADR rather than an edit of
ADR-0012, `skrifa` only (no `ttf-parser`), clipboard and system theme left to their steps,
native libraries registered now. **ADR-0036 Proposed**: versions (winit 0.30.13, softbuffer 0.4.8,
tiny-skia 0.12.0, skrifa 0.49 + harfrust 0.15, accesskit 0.25.2 + accesskit_winit 0.34.2, rfd
0.17.2, muda 0.21.2 macOS only) and trimmed features; rfd 0.17 (libdbus-1 by dlopen) preferred
to 0.16 (ashpd/zbus, +0.9 MB, +29 crates); all blocks 9.6 MB stripped (1.5 MB of fonts), 163
crates on Linux, 213 s clean release build; AccessKit alone +3.2 MB, +69 crates, +76 s on Linux.
Found: `deny.toml` denies duplicate versions and the blocks bring several, mostly through
winit 0.30 (to list in `[bans] skip` with their exits, ADR-0036 B7); four entries in
`docs/native-deps.md`. The spike's headless mode works; its window mode cannot run in the
sandbox (no compositor); the owner tried it on their desktop (window, text and file dialog
work) and **accepted ADR-0036** the same day. B6: winit's Wayland decorations for now, our own
title bar later in the new step **F2.11b** (SCALETTA v0.50), starting with its own ADR. F2.01 done.

Step **F2.02a** (`feature/f2-02a-themes`, 2026-11-10), the theme system without a window. In the
briefing the owner chose the base UI tokens only (notation and DAW tokens with their steps) and
asked for palette proposals: two or three built on pure black and pure white with straight lines
and square corners, six or seven in other directions, varying corners and lines too. A comparison
page (the owner's private artifact "Temi di Orchestra", version 1) showed ten light/dark pairs on
the same mock window, each checked by a script against 31 WCAG 2.2 AA pairs; two accents (the
guides' amber on light paper, 2.68:1, and Studio's orange) were darkened first. The owner then
**kept all ten pairs** as user choices, with **Studio** as the default, and asked that the user
can customise every detail. **ADR-0037 Accepted** (amends ADR-0014 §1, §3, §7): ten pairs with
stable IDs and their own shape; setting = pair + mode (*System* by default); sRGB 8-bit straight
alpha; 24 colour tokens (with `shadow`) and 5 shape tokens (corners, lines, focus ring 2 px,
shadow blur and offset); 31 pairs, `border`/`text-disabled`/`shadow` exempt; custom themes as a
base pair + overrides, warned about and never refused below the thresholds; **T9 by the owner:
with *System* and no answer from the system, dark**; text tokens in F2.07, density in F2.09,
names and settings file in F2.12, the theme editor in a new step F2.12b. Implemented in
`orchestra-ui`, private module `theme` re-exported at the root (`Color`, `ColorToken`,
`ShapeToken`, `Shape`, `Theme`, `ThemePair`, `BuiltInTheme`, `CustomTheme`, `Override`,
`ThemeMode`, `Appearance`, `CONTRAST_PAIRS`, `EXEMPT_TOKENS`, `contrast_ratio`,
`relative_luminance`, `ContrastFailure`…): the colour tokens listed once in a macro, so a missing
token is a compile error; the ten pairs generated once from the approved page into `builtin.rs`,
their only source from now on. No new dependency (`orchestra-test-support` and `proptest` as
dev-dependencies). Tests: `tests/theme.rs` (14, with an oracle from the WCAG 2.0 text and a
property test) and `tests/theme_no_alloc.rs`; eight injected bugs, seven caught (one only after
adding the threshold test `#767676`/`#777777`), one equivalent. No benchmark (no hot path yet).
With the owner's ok, the same step fixed the guides' text colours that failed WCAG on the white
page: the large chapter numbers (brass 2.97:1 → `accent-large` `#a8701c`, 4.2:1), the "Figure N"
of captions and the warning label (→ `accent-text` `#8a5a12`, ≥ 5.3:1), the tip label (green
3.78:1 → `tip-text` `#3f6b1e`, 5.85:1); rules and box bars keep the brass. SCALETTA v0.51 splits
F2.02 into F2.02a (done) and F2.02b, adds F2.12b (the theme editor) and notes in F2.07, F2.09,
F2.12.

Step **F2.02b** (`feature/f2-02b-system-theme`, 2026-11-10), the system's light/dark preference.
The owner asked to verify the candidates first. Measured in `spikes/gui-blocks` (features
`theme-zbus`, `theme-darklight`, `theme-mundy`; `RESULTS.md`): our own code on `zbus` 5.19 adds
**no crate** on Linux next to AccessKit (+0.62 MB); `dark-light` 3.0 adds 2–4 crates per platform
and on macOS polls every second; libdbus-1 with dlopen would mean about 600 lines of `unsafe` in a
crate that forbids it; `winit` 0.30 reads the preference on Windows and macOS (before any window)
but never on Linux. The owner ran both Linux candidates on their desktop: every change was read,
and the portal sent **each change three times**. **ADR-0038 Accepted**: one trait
`SystemAppearanceSource`, our portal code on Linux (subscribe to `SettingChanged`, then `ReadOne`,
with the old `Read` as fallback), Windows and macOS with `winit` in F2.04 (no answer, so dark,
until then); **S4 by the owner: the portal's 0 ("no preference", GNOME's default light style)
means light**; **S5: the first read waits at most 250 ms** (owner), a late answer arrives through
the callback. During the implementation `cargo deny` flagged three crates of zbus 5 as
unmaintained (RUSTSEC-2026-0370/0371/0372, merged into zbus 6; not vulnerabilities): with the
owner's ok (**S7**) we stay on zbus 5.19 like AccessKit (its PR #834) and ignore those three IDs
until AccessKit moves to zbus 6; `syn` 2 joins `skip` as ADR-0036 B7 foresaw. Implemented in
`orchestra-ui`, private module `platform/appearance` re-exported at the root
(`SystemAppearanceSource`, `system_appearance_source`, `AppearanceWatch`, `AppearanceCallback`,
`SystemAppearanceError`); `zbus` and `futures-lite` are Linux-only dependencies. Tests: 15 in
`platform/appearance/tests.rs`, scripted fake sources for the four rules (bounded wait, repeats
dropped, errors as "no answer", no callback after the drop) on every platform, the portal's value
decoding on Linux, and the real source opened without hanging (no session bus on CI). No
benchmark (no hot path). The real reading is checked by hand on the owner's desktop.

Step **F2.03** (`feature/f2-03-drawing`, 2026-11-10), the drawing abstraction. **ADR-0039
Accepted**, with the owner's four choices: a flat display list in **segments** with opaque ids
(re-recording one damages its old and new area), **theme tokens** in the commands (a theme change
only redraws), the **shadow** now (analytic), no PNG before F2.05. Implemented in the private
module `draw` of `orchestra-ui`, re-exported at the root (`DisplayList`, `SegmentId`, `Recorder`,
`PathBuilder`, `Damage`, `Renderer`, `CpuRenderer`, `Image`, `ImageId`, `DrawError`, `Point`,
`Rect`, `RoundedRect`, `Transform`, `Paint`, `StrokeStyle`, `LineCap`, `LineJoin`, `FillRule`);
`tiny-skia` 0.12.0 enters the workspace (features `std`, `simd`; 7 small crates, `deny` green).
Commands: rectangles, rounded rectangles, lines, paths (fill/stroke), shadow, image, clip and
transform push/pop; bounds computed by the recorder (stroke and shadow reach, transforms, clips;
clipped-away shapes not recorded); damage of at most 8 rectangles in a fixed array; the backend
draws each damaged region in a reused scratch buffer and copies it, or the whole frame above half
of it; straight edges snapped to device pixels. While implementing, the shadow's y integral needed
**12 samples** instead of the 4 the ADR draft said (measured against a brute-force integration: 4
gave errors of 3.5 steps of 8-bit colour near corners, 12 give 0.84), plus an exact formula for
plain rectangles and a normalisation over ±3σ: **recorded in ADR-0039 D6 with the owner's ok**
(SCALETTA v0.53). Tests: 23 in `tests/draw.rs` (exact pixel probes, an anti-aliased circle's area, partial
drawing equal to full drawing), 2 in `tests/draw_no_alloc.rs`, 5 on the shadow formula; six
injected bugs caught (one after strengthening the snapping test). Benchmark `benches/draw.rs`
(reference scene of Phase 0, 1920 × 1080, 200 segments, symbols as paths): record 2.7 M
instructions, **full frame 84.6 M (over the 33 M budget of 30 fps by the rule of F1.16c; 86 % is
filling the 2000 noteheads as anti-aliased paths)**, one-note edit 0.55 M.

Step **F2.04a** (`feature/f2-04a-window`, 2026-11-10), the window and the event loop. Before
starting, the owner split F2.04 into F2.04a and F2.04b, accepted the structure below, chose to test
the window order of ADR-0036 B9 now with an empty hook (AccessKit itself still enters with the first
widget, ADR-0036 B1), a demonstration window, and manual tests only on Linux until D18. **ADR-0040
Accepted**: `winit` 0.30.13 and `softbuffer` 0.4.8 only in the module `window` of `orchestra-ui`
(W1); frames on demand (W2); our own full frame, only the damage drawn and, at buffer age 1, only
the damage copied (W4); our own input events in logical pixels with an abstract primary modifier
(W5); scale and resize (W6); invisible → setup → shown (W7); `cargo run -p orchestra-app` opens the
demonstration window (W8). The device regions are now one function shared by the renderer and the
window (`draw/device.rs`). `tiny-skia` back to a caret requirement (F2.03 had pinned it exactly,
against ADR-0036 B1, with a wrong comment). `winit`'s older duplicates in `deny.toml`'s `skip`,
each with its exit (`getrandom`, `thiserror` and `windows-sys` 0.59 are new, same cause). The owner
tested the window on KDE Plasma, Wayland and X11, and found three bugs, all fixed and covered by
tests: (1) a partial redraw changed the edge pixels of noteheads cut by the region (up to 28/255),
because `tiny-skia` anti-aliases a path cut by the pixmap's edge differently: the scratch area now
grows to whole anti-aliased paths, images and clips (not to snapped shapes or shadows), and only the
region is copied back; (2) that first fix made the pointer sluggish (68 ms a frame, the panel's
shadow recomputed whole): shadows now compute only the kept pixels and use the exact separable
formula away from rounded corners (pointer moves 0.5 ms, a whole 960 × 600 demo frame 16 ms);
(3) on X11 a restored window stayed black: a frame with no damage, and the frame after
`Occluded(false)` (KDE sends it together with a pointer move, seen with a diagnostic build), are now
whole copies. Edit benchmark 0.61 M instructions (0.55 M before), accepted by the owner with the
trailer `Bench-regression: accepted`. Tests: 10 window tests without a display, 1 new drawing
regression test.

Step **F2.04b** (`feature/f2-04b-system-theme`, 2026-11-10), the system theme followed while the
window is open, as ADR-0038 S3 and ADR-0040 W3 planned (no new ADR, no new dependency, no new
interface text). Approved by the owner before starting: one path for every platform, the public
API change below, and the system title bar's colour with a forced mode postponed (see the open
items). On Windows and macOS a new **fed source** (`platform/appearance/fed.rs`) implements the
trait of ADR-0038 S1 with the same `Reporter` as the Linux portal: the event loop feeds it
`ActiveEventLoop::system_theme()` before creating the window, the window's own theme right after
(closing the gap between the two), and every `WindowEvent::ThemeChanged`. On every platform the
callback sends our own `ShellEvent::SystemAppearance` through `EventLoopProxy`; `user_event` hands
it to `ThemeState::set_system`, which damages everything only when the half to draw with changes.
`winit` never sends `ThemeChanged` on Linux (checked in its 0.30.13 source), so the portal stays the
only source there. `no_answer.rs` is gone (other systems get the fed source with `winit`'s `None`).
API: `WindowOptions` takes `pair` and `mode` instead of a resolved `theme`;
`system_appearance_source()` is now crate-private (`observe_system`), because outside the event
loop it could only answer "nothing" on Windows and macOS; `orchestra-app` updated. AccessKit still
uses zbus 5.19 (`accesskit_unix` 0.24.1), so ADR-0038 S7's exceptions stay. Tests: 8 new (fed
source ×5, `ThemeState` ×2, `winit` themes), the platform test now checks that a feed exists
exactly where `winit` is the source. The owner checked it on KDE Plasma, Wayland and X11
(XWayland): right half at start, changes followed at once. A perceived slowdown was compared A/B
against `main` (same debug build): identical. Windows and macOS: not compiled locally (no targets
in the sandbox), only by CI.

Step **F2.05** (`feature/f2-05-screenshots`, 2026-11-11), `cargo xtask screenshots`, with
**ADR-0041** (Accepted by the owner the same day). Before starting, the owner approved S1–S8 and
changed S3: the screenshots use **Studio's dark half**, which amends ADR-0014 §7 and ADR-0037 T10
(both stay Accepted, with a note). `orchestra-app` is now a library (`demo`, `screenshots`) and two
binaries, `orchestra` and the developer tool `orchestra-screenshots <OUT_DIR>` (never
distributed). The catalogue `SCENES` has one scene, `demo-window` (640 × 330 logical, scale 2,
1280 × 660 PNG of about 17 KB). `cargo xtask screenshots` deletes the old `.png` files in
`dist/screenshots/` and runs the tool; `cargo xtask guides` runs it first. The PNGs are never
committed; the CI `guides` job builds them, uploads them as the `screenshots` artifact, and its
timeout grows to 30 minutes. `orchestra-ui`: `Image::encode_png` (tiny-skia's `png-format`) and
`DrawError::PngEncoding`; `png` 0.18.1 and six more small crates enter the tree, `miniz_oxide` 0.8 in
`deny.toml` `skip` (ADR-0036 B7). The guides are unchanged: the demonstration window is not shown
to readers (S7), so `User-visible: no`. Tests: PNG round trip in `orchestra-ui`, 4 catalogue tests
in `orchestra-app` (names, size, opaque, deterministic, Studio dark, bad sizes), all in memory on
the three platforms. Checked locally: `cargo xtask check`, `cargo xtask guides` end to end with a
stale PNG removed and another file kept.

Step **F2.06** (`feature/f2-06-gpu-measure`, started 2026-11-11), the GPU renderer measured. Before
starting the owner approved G1–G8 with all four candidates. The spike `spikes/gpu-render` draws
the reference scene of F2.03 (4216 operations, 1920 × 1080) with our `CpuRenderer` on
`tiny-skia`, `vello_cpu` 0.3 (1 and 3 threads), `vello` 0.11 on `wgpu` 30 and `vello_hybrid` 0.2
on `wgpu` 29; `run.sh` builds the three variants and measures everything, `window` mode shows a
continuous scroll. Found on the way: the development machine is an **Intel N150**, weaker than
the reference hardware; the Claude Code sandbox has no GPU (wgpu falls back to software Vulkan),
so GPU runs are made outside it; Mesa's shader cache hides `vello`'s cold start (1.1 s of shaders
on Vulkan, 3.2–4.2 s on GL). Headline figures (median ms, full / edit / scroll): `tiny-skia`
21.4 / 0.1 / 19.4, `vello_cpu` ×3 7.1 / 7.3 / 6.8, `vello` Vulkan 9.7 / 12.3 / 14.4,
`vello_hybrid` Vulkan 11.5 / 11.8 / 12.7; at 3840 × 2160 (added on the owner's request) `tiny-skia` 68.2 / 0.1 / 64.3, `vello_cpu` ×3 15.7 / 16.2 / 15.0, `vello` GL 11.4 / 12.8 / 15.0. GPU variants add about 40 crates, 2 minutes of clean
build and 8–9 MB of binary. The owner checked the four windows by eye (`tiny-skia` 37–50 fps, `vello_cpu` 99–108 fps and the
smoothest, `vello` 68–95, `vello_hybrid` 61–98 and a little jerky; the GPU windows first panicked
on a spike bug, fixed). **ADR-0042** (Accepted by the owner, option B with points 1–6): no GPU for
now; `vello_cpu` becomes the rasteriser behind our display list, keeping segments and partial
redraw (new step F2.06b); worker threads configurable, at least one core left for audio, measured
in F3; the GPU is re-evaluated with the same spike when a budget is missed with `vello_cpu` or
`vello`'s costs drop. Amends ADR-0039 D9, ADR-0036 B1/B10, ADR-0012's block table.

Step **F2.06b** (`feature/f2-06b-vello-cpu`, 2026-11-11), planned as the `vello_cpu` backend of
ADR-0042, ended by **dropping it** (ADR-0043, Accepted by the owner). Before starting the owner
approved V1–V9. The backend was written and passed the pixel tests, with three findings settled
on the way: `vello_cpu` flattens curves at a fixed 0.25 px, shrinking noteheads by 4.4 % (9.8 % at
zoom 0.5), so the owner chose to flatten them ourselves at 0.05 px (option A); its blur was 28–40
steps off our formula, so ours was kept (ADR-0042 R4); its 8-bit compositing left alpha 254 under
translucent paints. Measuring the threads' threshold then showed that in the product `vello_cpu`
was no faster than `tiny-skia`: the spike had compared `tiny-skia` **recomputing the panel's shadow
at every frame** (25.8 ms vs 11.1 ms without it at 1080p; 83.5 vs 23.8 at 4K) with `vello_cpu`'s
cheap blur. ADR-0043 supersedes ADR-0042 R1, R3, R5, R6: `tiny-skia` stays, the shadow's coverage
is cached between frames (32 shadows, LRU), `vello_cpu`, its threads and `render_threads` leave;
no GPU still stands (R2), and a rule for comparing renderers like for like is recorded (K4). Kept
from the step: `draw/snap.rs`, the tests (busy scene partial redraw, repeated renders, small
noteheads' area, shadow accuracy computed and cached), a new benchmark
`draw_shadowed_panel_frame`, the correction section of `spikes/gpu-render/RESULTS.md`. Closing the
step, the owner asked how much the cached shadow still cost: blending the whole cached area took
31.6 ms for a full 1080p frame with a 1400 × 800 dialog against 3.8 ms without the shadow (a
240 × 320 menu: 5.9 against 3.3). The owner compared screenshots with and without the shadow
(kept: in the light themes a menu over a staff reads worse without it), rejected storing the
shadow already coloured (13.0 ms, 1.57 steps off the formula) and chose to fill the
full-coverage inside from a per-channel table and blend only the soft band, plus rounding with
`+ 0.5` and a saturating cast instead of `round()` (a library call on baseline x86-64): 7.3 ms
for the dialog, 3.8 ms for the menu, still within one step of the formula (K2 unchanged). PR #63; SCALETTA v0.58 closes F2.06b.

**Step F2.07 in progress** (`feature/f2-07-text`, 2026-11-12), split as proposed in the briefing
into the ADR (F2.07), the implementation (F2.07b) and the text tokens with the budget (F2.07c).
Checked on crates.io that day: `skrifa` 0.50 and `harfrust` 0.16 (published that day) replace
ADR-0036's 0.49 + 0.15, both on `read-fonts` 0.47. The owner approved the outline TX1–TX12 and the
draft **ADR-0044** (Proposed) was written: a new bottom crate `orchestra-text` (faces, shaping,
layout, wrapping, metrics, outlines; `notation-layout` will use it for Bravura) with rasterising
and the glyph cache in `ui/draw`; Inter Regular/SemiBold/Bold, Bravura and JetBrains Mono Regular
embedded (≈ 3.0 MB); no fallback font and left-to-right only (recorded limits); unhinted grayscale
anti-aliasing, gamma chosen by eye in F2.07b; quarter-pixel positions, baseline on whole pixels;
an 8 MB LRU cache of 8-bit masks, glyphs above 256 px drawn as paths; shaping once into a
reusable `TextLayout`, recorded as a `GlyphRun` command with a glyph arena; UAX #14 wrapping with
the crate chosen in F2.07b (`unicode-linebreak` is unmaintained since 2023); text tokens (four
families, sizes 11–22, three weights). The owner asked for TX10 (line breaking) to be explained in
full; its table of cases (no-break spaces in French, soft hyphens in German, last-resort breaks,
graphemes) and the comparison of the three candidates were added, and **ADR-0044 was Accepted**
(2026-11-12). In F2.07b `icu_segmenter` is measured without dictionaries and the owner chooses
between it and our own subset. The owner confirmed the crate in CLAUDE.md §2 and approved SCALETTA
v0.59 (F2.07b the implementation, F2.07c the text tokens and the budget), with **one PR for the
whole step** on this branch. F2.07b was split in two parts in the briefing.

**F2.07b part 1 done** (2026-11-12, same branch). Versions checked again that day (unchanged:
`skrifa` 0.50.0, `harfrust` 0.16.0, `read-fonts` 0.47.0). `icu_segmenter` 2.4.0 was measured
without dictionaries (+52 KB stripped, +14 crates in our lock, +2.6 s of clean build; Unicode-3.0)
and **chosen by the owner** over our own subset; with it the owner approved TB1–TB8 (modules by
responsibility, no global state, logical pixels y down with no rounding in the layout, clusters as
UTF-8 byte offsets with caret functions left to F2.10, the greedy filling, the hyphen glyph added
at a soft hyphen, the tests, the benchmarks). Implemented: the new crate **`orchestra-text`**
(`crates/text`: `FaceId`, `Faces` with the five embedded faces, `TextStyle`/`Features`, `Shaper`,
`TextLayout`/`Line`/`PositionedGlyph`/`GlyphId`, `LineMetrics`, `FaceBounds`, `OutlineSink`,
`TextError`), in the workspace, `docs/ARCHITECTURE.md` and both documentation files; `clippy.toml`
gains the proper nouns SemiBold, JetBrains, TrueType, OpenType. Findings: `icu_segmenter`'s
`is_mandatory` needs its `unstable` feature, so mandatory breaks are derived from UAX #14's rule (the
character before); Inter maps some Private Use Area code points to its own glyphs, so SMuFL symbols
are looked up in Bravura only; harfrust composes `e` + U+0301 into one glyph, so the tests use a
`q` with an accent for a mark kept separate. The property test found two real bugs (spaces did not
hang in an emergency cut; a no-break space inside a cut word went to the next line). Tests: five
files (shaping, metrics, wrap cases, a 600-case wrapping property test passed at 5 000 cases too,
no allocation on a second round of layouts); twelve injected bugs, eleven caught, one equivalent
(`hhea` and the typographic metrics hold the same values in all five faces). Benchmarks
(`benches/text.rs`): a 40-character line ≈ 89 400 instructions, a 400-character paragraph at
300 px ≈ 731 000, 27 outlines ≈ 359 000. Size: +4.64 MB stripped (3.03 MB of fonts), 69 s clean
release build. CI of part 1: green on Linux, macOS, benchmarks and guides; the Windows job was
cancelled after 15 minutes without a runner (a GitHub queue problem, no step ran) and was re-run.

**F2.07b part 2 done but for the gamma choice** (2026-11-12, same branch). Before coding, the owner
approved TC1–TC10 and the method for the gamma (three screenshots variants). `orchestra-text`:
`FaceBounds` renamed `GlyphBox`, `TextLayout::bounds` added. `orchestra-ui` (now depending on
`orchestra-text`): the `GlyphRun` command with a per-segment glyph arena, `Recorder::text` and
`Recorder::glyphs`, the module `draw/glyph_cache.rs` (8 MB, batch LRU eviction, no `tiny-skia`),
glyph drawing in `skia.rs` (quarter-pixel phase, whole-pixel baseline, masks blended with one
rounding, an exact copy for fully covered opaque pixels, paths above 256 px), `CpuRenderer::new`
takes the faces (21 callers in 7 files updated), `WindowOptions::faces`, the app parses the faces
once. Tests: `tests/text.rs` (14 cases, among them partial redraws byte for byte equal to full
frames with cached and large glyphs), a warm-cache no-allocation test, the cache's unit tests;
twelve injected bugs, eleven caught (three after tests written for them), one equivalent while
γ = 1. Benchmarks: 200 labels at 1080p ≈ 15.5 M instructions warm, ≈ 20.2 M cold (the exact
full-coverage copy saved 4%; most of the cost is the per-pixel blend); every other drawing
benchmark unchanged. `clippy.toml` gains FreeType, SipHash, FxHash. CI of `15fb30b`: green on the three
platforms (macOS and Windows needed re-runs: their jobs were cancelled twice after 15 minutes
without a runner, no step run). **Text contrast chosen by the owner** (2026-11-12): option c,
γ = 1.45 (a half-covered pixel is blended at 62 % instead of 50 %), recorded in ADR-0044's
precisions; two unit tests of the table and of the blend, which now catch the twelfth injected bug
too. **F2.07b complete.** CI of `2861955`: green on the three platforms. SCALETTA v0.60.

**F2.07c done** (2026-11-12, same branch). Before coding, a throw-away measurement of the
reference scene with Bravura noteheads showed the budget would hold but that Bravura's face box
made an edit cost 7 times more; the owner approved TD1–TD6 (ADR-0044, precisions of part 3). In
`orchestra-text`: `Faces::glyph_box`. In `orchestra-ui`: the text tokens (`src/theme/text.rs`:
`FamilyToken`, `Family`, `SizeToken`, `Weight`, `Typography`, `MIN_TEXT_SIZE`/`MAX_TEXT_SIZE`),
`Theme::text_style`/`typography`/`with_family`/`with_text_size`, `Override::Family` and
`Override::TextSize`. The reference scene of `benches/draw.rs` has Bravura noteheads, instrument
names and bar numbers (benchmarks renamed `*_glyphs`): record 1.21 M + full frame 17.13 M =
**18.3 M instructions, within the 33 M budget** of ADR-0039 D10 (84.7 M with paths before), an
edit 0.25 M (0.61 M before). In `orchestra-app`: `Demo::new(faces, title)` with a bold title, bar
numbers and Bravura noteheads; scenes get a `SceneContext` (`ScreenshotError::Setup` added).
Tests: `tests/typography.rs` (6), glyph boxes enclosing the ink, the demo screenshot's title;
ten injected bugs, nine caught (one after a test written for it), one equivalent (a box without
control points: our fonts have points at every extreme). **F2.07 complete.** SCALETTA v0.61 records it
(notes for F2.17 and F2.12b). Merged with PR #64 (2026-11-12), CI green on the three platforms on
the PR's head and on `main` after the merge.

**Step F2.08 in progress** (`feature/f2-08-widget-adr`, 2026-11-12), session 1 of 2 (research and
spike, as proposed in the briefing). Checked on crates.io: `accesskit` 0.25.2, `accesskit_winit`
0.34.2, `accesskit_unix` 0.24.1 unchanged and still on zbus 5.19 (ADR-0038 S7's exceptions stay);
`taffy` 0.15.1 (MIT); `arboard` 3.7.0 (for F2.10). Spike `spikes/widgets` (`RESULTS.md`): a
198-widget panel on our display list and renderer, retained against immediate. A click costs
0.17 M instructions retained (1 792 of UI work, the rest drawing one checkbox) against 27–33 M
immediate (every segment re-recorded, the whole panel redrawn; B1 also reshapes 132 texts);
AccessKit updates are one node retained, the whole tree immediate. `taffy` lays the panel out in
1.6 M (0.31 M after one change, +362 KB) against 3 300 for a column of our own. **Open:** the
owner's choices WA1–WA8, then the ADR draft (session 2). The owner approved WA1–WA8 the same day and
the draft **ADR-0045** (Proposed) was written: a retained widget tree in an arena with stable
`WidgetId`s, our own two-pass layout (stack, row, column, grid; fixed, content, fill; incremental),
hit testing with capture, keyboard to the focused widget with bubbling, Tab order and modal
focus traps, one AccessKit node per widget with incremental updates, one segment per widget,
typed messages to the application, the clipboard left to F2.10. **ADR-0045 Accepted** (2026-11-12), D12 closed; SCALETTA v0.62.
Merged with PR #65 (CI green on Linux, Windows, benchmarks and guides; macOS cancelled several
times without a runner, re-run on `main`).

**Step F2.09** split in four parts in the briefing (approved): F2.09a the core, F2.09b AccessKit
with label and button, F2.09c checkbox, switch, slider and the demonstration replaced, F2.09d
scroll area, splitter and the 200-widget benchmark. **F2.09a done** (2026-11-12,
`feature/f2-09a-widget-core`): before coding the owner approved WB1–WB11 (with two precisions of
ADR-0045: pointer events bubble, a modal layer blocks the pointer outside it; the density values),
recorded among ADR-0045's precisions. In `orchestra-ui`: `src/theme/density.rs` (`Density`,
`Spacing`, `Override::Density`, `Theme::density`/`spacing`/`with_density`), `src/widget/`
(`tree.rs`: the arena, `WidgetId`, `Widget`, `LayoutCx`, `EventCx`, `RecordCx`, `WidgetEvent`,
`Handled`; `layout.rs`: `Size`, `Constraints`, `Length`, `Align`, `LayoutProps`, `Space`, `Flex`,
`Stack`, `Grid`, `Track`; `ui.rs`: `Ui` with routing, capture, hover, focus, Tab, modal layers,
removal, `UiError`). Tests: `tests/widgets.rs` (16 cases), `tests/widgets_no_alloc.rs`, a density
test; fourteen injected bugs, all caught (one after a test written for it). Benchmarks
`benches/widgets.rs`: first frame of 241 widgets 3.4 M, a click 63 000 with drawing (target 0.5 M),
a growing leaf 116 000, a full re-layout 0.86 M. Merged with PR #66.

**F2.09b** (2026-11-12, `feature/f2-09b-access-label-button`): before coding the owner approved
WC1–WC10 (ADR-0045 precisions). AccessKit (`accesskit` 0.25.2, `accesskit_winit` 0.34.2) entered
the workspace; `cargo deny` stays green. In `orchestra-ui`: `src/widget/access.rs` (`AccessRole`,
`AccessInfo`, `AccessAction`, `AccessActionKind`, `AccessUpdate`, the translation into AccessKit),
`Ui::take_access_update`/`reset_access`/`access_action`/`set_title`, `WidgetEvent::Activate`,
`WindowApp::access_update`/`access_action` (defaults), the adapter in the window's preparation hook
and `ShellEvent::Access`, `Ui::new(root, theme, faces)` with `LayoutCx::lay_out_text` and a text
generation counter, `RecordCx::shape`, `EventCx::rect`; the widgets `Label` and `Button`
(`ButtonKind`). Tests: `tests/controls.rs` (12 cases); fourteen injected bugs, all caught.
Benchmarks (group `controls`, 40 rows of a label and four buttons): first frame 63.3 M, the whole
accessibility tree 0.34 M, **a click on a button 2.7 M** (three redraws of ≈ 0.9 M, mostly
`tiny-skia` filling and stroking the anti-aliased rounded rectangle), above ADR-0045's 0.5 M target
per event. CI of F2.09b green on Linux, Windows, benchmarks and guides (macOS: no runner, GitHub's
macOS arm64 capacity constraints, annotated on the jobs).

**F2.09b2** (2026-11-12, `feature/f2-09b2-shape-cache`, on top of F2.09b): the owner chose to cache
rounded rectangles instead of revising the target. The glyph cache's code became `MaskCache<K>`;
the renderer keeps a second cache (4 MB) of rounded-rectangle coverage keyed by device size,
radius, stroke, join and sub-pixel phase, rasterised from the key alone; shapes over 512 device
pixels are still filled as paths. A click on a real button: **1.12 M** instructions for three
redraws (from 2.7 M), ≈ 0.37 M per event, within ADR-0045's target; shadowed panel −2%, nothing else
changed. Tests: cached shapes against `tiny-skia`'s direct drawing (fractional positions, three
scales, fill and two strokes) and against a clip; seven injected bugs, all caught. Recorded as a
precision of ADR-0043 and in ADR-0045. **Open:** the adapter's manual check with Orca (F2.09c);
macOS green on `main` once GitHub has runners again. Merged with PR #67 (CI green but macOS, no runner).

**F2.09c** (2026-11-12, `feature/f2-09c-controls-demo`): before coding the owner approved WD1–WD8
and then the translations of six new messages (`playback-title`, `playback-metronome`,
`playback-count-in`, `playback-metronome-volume`, `dialog-restore-defaults`, `dialog-ok`; glossary
entries playback, metronome, count_in (review: sources disagree in de and es), volume,
restore_defaults, ok; sources MuseScore's and Ardour's UI catalogues, Logic and Cubase manuals). In
`orchestra-ui`: `Toggle`/`ToggleKind`, `Slider`, `look.rs` (the shared focus ring), AccessKit's
value actions (`AccessActionKind::Increment`/`Decrement`/`SetValue`, `AccessInfo::range`,
`WidgetEvent::Increment`/`Decrement`/`SetValue`). In `orchestra-app`: the demonstration rebuilt as
a Playback preview of real widgets (`Demo::new(faces, theme, title, texts)`, `DemoTexts`,
`DemoMessage`, `StaffPreview`), the screenshot scene with the focus on the check box (640 × 370).
Tests: 18 in `tests/controls.rs`, 2 in `crates/app/tests/demo.rs`; fourteen injected bugs, all
caught. Benchmark `slider_drag_move`: 0.22 M instructions per drag move (0.55 M before a fix of the
track and the thumb). The owner checked it with Orca ("everything works and is very
responsive"); `cargo run -p orchestra-app` starts the program (`default-run`). Merged with PR #68
(macOS cancelled for lack of runners, ADR-0030). **Open:** macOS on `main`.

**F2.09c2** (2026-11-12, `feature/f2-09c2-value-controls`), asked by the owner after trying the
preview: every slider and knob, everywhere, changes with the wheel under the pointer, goes back to
its default with a double click, and adjusts finely with Ctrl. Outline WE1–WE7 approved; **ADR-0046
Accepted** (value-control conventions V1–V7). In `orchestra-ui`: the window
counts clicks (`ClickCounter`, 400 ms, 4 px, same button) and `InputEvent::PointerButton` /
`WidgetEvent::PointerButton` carry `clicks` (every constructor and pattern updated); `Ui` keeps the
modifiers (modifier and key events, forgotten on focus loss) and `EventCx::modifiers()` gives them
to every event; `Slider` gets the wheel (coarse step = 2% of the range in whole steps, 40 px per
notch with remainder, Shift leaves it to the scroll area), the fine adjustment with the primary
modifier (one step per notch or arrow; relative drag at 1/10, no jump on press, re-anchored when
the modifier changes), `default_value` and the double click, and the arrows by the coarse step.
Tests: 24 in `tests/controls.rs` (+6) and the click counter's unit test; twenty-five injected bugs,
twenty-four caught (three after tests written for them), one equivalent (a redundant line, removed).
Benchmark `slider_wheel_notch`: 0.36 M instructions per notch. Guides: a new section "Adjusting
values". SCALETTA v0.65: F2.09c2 recorded, the shortcut registry noted in F2.11 and the new step F2.12c
(shortcut editor).

**F2.09d** (2026-11-13, `feature/f2-09d-scroll-splitter`): the scroll area and the splitter.
Outline WF1–WF8 approved by the owner (recorded as precisions of ADR-0045). `ScrollArea`
(vertical, horizontal, both): scrolling arranges the content again at the new offset
(`EventCx::request_arrange`), the recording walk clips each widget to its ancestors' viewports
(`Widget::child_clip`), hit testing ignores what is clipped away; bars (thumb drag, track paging),
wheel (three lines a notch; Shift horizontal only where the area scrolls horizontally, a precision
of ADR-0046 V5; bubbling at the ends), keyboard (bubbling from inside, or a `focusable()` area), the
focus brought into view (`Widget::scroll_into_view`), AccessKit `ScrollView` with scroll actions
and "scroll into view". `Splitter`: the first pane's share with minimums, drag and fine drag,
double click, keys when focused, AccessKit `Splitter`; between its panes in Tab order
(`Widget::tab_after_child`); **no wheel**, an exception to ADR-0046 V2 found by the tests (the
band moves from under the pointer). The scroll area honours its content's size rules. **Measured**:
the first version cost 397 M instructions per wheel notch on 200 real widgets (a frame-sized clip
mask per clipped segment); clipping only the widgets crossing the edge, dropping empty clips and,
by the owner's choice, reusing the last rectangular clip's mask in the renderer (precision of
ADR-0043) brought it to 17.7 M, within the 33 M of a frame (WF2); a divider drag move 19.1 M. Tests:
`tests/scrolling.rs` (25), an AccessKit unit test, no allocation while scrolling or dragging the
divider, the demo's panes; twenty-three injected bugs, twenty-one caught (six after tests written
for them), two without visible effect. The Playback preview has a splitter with two scroll areas
(its option column padded so focus rings are not cut). Commits `User-visible: no`. SCALETTA v0.66:
F2.09d and F2.09 done, new step F2.09e (pointer shapes), a note in F2.10; the missing registry row
of v0.65 reconstructed.

Step **F2.09e** (`feature/f2-09e-pointer-shapes`, 2026-11-13), choices WG1–WG4 approved by the
owner before coding, written as precisions of ADR-0045 and ADR-0040 (no new ADR): **the pointer's
shape**. A widget answers `Widget::pointer_shape(point)` (`None`: the parent decides);
`Ui::pointer_shape` asks the capturing widget alone during a drag, otherwise the hovered widget and its
ancestors up to the modal layer's root; the window asks after every event, layout and
assistive-technology action and calls `Window::set_cursor` only on a change. Our own
`PointerShape` (`Default`, `ResizeColumn`, `ResizeRow`) is translated to `winit`'s `ColResize` and
`RowResize` in `window/pointer.rs`; no new dependency. The splitter shows the resize shape over its
band and for the whole drag. Buttons keep the arrow (the hand is for links); the text beam comes
with F2.10, the window's edges with F2.11b. Tests: `tests/pointer.rs` (7), a unit test of the
translation, the question added to the no-allocation test, the demo's divider band (8 px); two injected bugs, both caught.
Benchmark `pointer_shape_over_a_widget`: 621 instructions, the other benchmarks unchanged. The real
pointer cannot be seen in the sandbox: **the owner checked it by hand** with `cargo run` over
the Playback preview's divider (2026-11-13): it works as intended. On the owner's request the divider became quieter (WG5): one pixel of
`control-border` under the pointer, two of `accent` only while dragged. SCALETTA v0.67. Commits `User-visible: no`.

Step **F2.10a** (`feature/f2-10a-text-field-adr`, 2026-11-13): F2.10 split in three parts
(approved by the owner at the briefing). **ADR-0047 Accepted**, the text field: UTF-8 byte
offsets on grapheme boundaries (`icu_segmenter`, already in the workspace, also for words); one
line for now (owner); the platform's editing keys, fixed inside a field; the mouse with double and
triple clicks and the text beam; `InputEvent::Text` from `KeyEvent::text` and IME events, the
input method on only while a field has the focus; a local undo grouped by words and kinds of edit
(never by time), one document command at the commit, Escape restores; a blinking caret that stops
after 10 s (owner; a timed wake-up, precision of ADR-0040 W2 to come); the selection redrawn in
`on-selection`; AccessKit `TextInput` and `TextRun`; budgets 0.5 M per key, 0.1 M per blink.
**Clipboard measured on the real app** (stripped release, Linux): `arboard` X11 only +187 KB and
5 crates; with `wayland-data-control` +561 KB and 13 crates; with `smithay-clipboard` +661 KB, a
second `smithay-client-toolkit` and an `unsafe` exception. Mutter (GNOME) offers no data-control
protocol, KWin 6.7 and the wlroots family do. The owner chose `arboard` with data-control behind a
trait (XWayland on GNOME). The Linux primary selection is postponed (owner). No source code
changed. SCALETTA v0.68. Next: F2.10b.

Step **F2.10b1** (`feature/f2-10b1-text-editing-core`, 2026-11-13): F2.10b split in two parts
(owner, at the briefing); this one is the **editing core, headless**. `orchestra-text`: grapheme
and word boundaries (`icu_segmenter`, no dictionaries), caret stops in the layout, `caret_x` (252
instructions) and `hit_test` (6 977; a first O(n²) version at 225 585 was rewritten); shaping costs
1.7% more for the stops. `orchestra-ui`: `InputEvent::Text` from `KeyEvent::text` and
`WidgetEvent::Text` (control characters and primary-only shortcuts dropped, AltGr kept); the key
tables of Linux, Windows and macOS (`edit_action`, `EditConvention`); `TextEditor` (one line,
grapheme-boundary invariant, selection, deletion, paste cleaning); the local undo grouped by words
and kinds of edit, in one arena. Precisions of ADR-0047 (Ctrl+→ differs on Windows, ↑/↓ on macOS,
Shift+Backspace, no Emacs keys, pasted tabs). Tests: boundaries, `tests/caret.rs` with a property
test, `tests/editing.rs` (15, a property test of random edit sequences in the three conventions
with undo/redo round trips), no allocation while editing, `typed_text`; three injected bugs, two
caught (one after a flag test was added), one without visible effect. Benchmarks: a typed key
4 175 instructions, a word movement 12 206. Commits `User-visible: no`. Next: F2.10b2, the widget.

Step **F2.10b2** (`feature/f2-10b2-text-field-widget`, 2026-11-14): PR #73 merged first, SCALETTA
v0.69 (F2.10b split in b1–b3, the field's accessibility moved to the new F2.10b3; the placeholder
and the *Track name* field in the preview, the owner's choices). `orchestra-ui`: the widget
`TextField` (`src/widget/field.rs`): drawing (`surface-sunken`, `control-border`, the selection in
`selection` with the selected glyphs again in `on-selection`, the placeholder in `text-muted`, the
text clipped only when it overflows), focus (Tab selects all, a click places the caret), keys
(editing keys fixed, plain characters swallowed, shortcuts bubbling), Enter commits and bubbles,
Escape restores then bubbles, commit on leaving, the pointer (click, Shift+click, drag, double and
triple clicks, the text beam `PointerShape::Text`), scrolling inside with a 1.5 em margin, the
caret's blink (530 ms, stops visible after 10 s, halves counted from the last input). New in the
toolkit: the interface's time and wake-ups (`Ui::advance`, `Ui::next_wakeup`,
`EventCx::now/request_wakeup/cancel_wakeup`, `WidgetEvent::WakeUp`) and the window's timed wake-up
(`WindowApp::advance/next_wakeup`, `new_events`, `about_to_wait`, `ControlFlow::WaitUntil`),
overlays (a second segment per widget, the caret: `Widget::has_overlay/record_overlay`,
`EventCx::request_overlay`, high-bit segment ids), `AccessRole::TextInput` (name and state only;
the runs in F2.10b3). The first measures were 1.24 M instructions for a key and 0.59 M for a blink,
almost all drawing: in the renderer (precision of ADR-0043) cached rounded shapes, cached glyph runs
and rectangular clips no longer grow a partial redraw, the outermost rectangular clip's mask is
written row by row, cached masks keep per-row runs (`RowRuns`: ink, zero hole, full run) so
blending skips and copies (only on masks at least 48 pixels wide: on glyphs they made a frame of
labels 45% slower, found by the regression gate), and the scratch buffer is no longer zeroed twice; a try that blended
eight pixels at a time was slower and dropped. Now: a key **0.43 M** (steady state; a glyph's first
appearance at a new quarter-pixel phase adds about 0.14 M), a blink **68 thousand**. The preview has
a *Track name* field whose committed name is written above the staff (`playback-track-name`
*Track name / Nome traccia / Nom de la piste / Spurname / Nombre de pista*, placeholder *Unnamed /
Senza nome / Sans nom / Unbenannt / Sin nombre*, researched in Ardour's catalogues; glossary
`track_name`, `unnamed`; the Italian is *Nome traccia*, as Ardour, not the *Nome della traccia*
proposed at the briefing). Tests: `tests/field.rs` (17), `tests/field_no_alloc.rs`, a caret-sized
partial redraw through a field at three scales, `RowRuns`, the preview's committed name; five
injected bugs, four caught, the fifth (rounded clips not growing the area) without visible effect
at the positions tried, its rule left as it was. Precisions written in ADR-0040 (timed wake-ups),
ADR-0043 (cached shapes in partial redraws), ADR-0045 (WH1–WH4) and ADR-0047 (F2.10b2), approved
by the owner on 2026-11-14; merged with PR #74; SCALETTA v0.70. Commits `User-visible: no`. Next:
F2.10b3.

Fix **clipping by what is drawn** (`fix/clip-overflowing-drawing`, 2026-11-14), found by the owner
trying F2.10b2 on screen: with the divider moved far left, the options' labels (narrowed below
their text's width) drew across the divider into the staff's pane. The defect predates F2.10b2
(reproduced headless on `main` before it): the recording walk skipped the clip for widgets whose
**rectangle** was inside, and a label draws its whole text whatever width it gets. Now such a
widget goes through `DisplayList::record_inside`, recorded again inside the clip only when its
commands' bounds leave it, damaging only the old and final areas. The demonstration's options pane
keeps at least 160 logical pixels (`OPTIONS_MIN_WIDTH`). Precision of ADR-0045 WF1 approved by the
owner on 2026-11-14. Test `drawing_wider_than_its_rectangle_stays_inside_its_pane` (two injected
bugs, both caught). Open: shortening labels with an ellipsis, a later widget step. Commit
`User-visible: no`.

Step **F2.10b3**, the text field's accessibility (`feature/f2-10b3-field-accessibility`,
2026-11-15). Reading AccessKit 0.25.2's types before coding showed two limits that ADR-0047 TF11
and ADR-0045 WH1 had not seen: a run's word starts are bytes and a character's index is read as
one, so a run holds at most 255 characters; a character's length is a byte too. The owner
approved (2026-11-15): several runs per line, named with bit 63, the run's number in bits 62–48
and the widget's in bits 47–0 (option A); a grapheme over 255 bytes given in pieces; `AccessInfo`
gaining `text` (`TextInfo`) and `placeholder`, translated to `TextRun` nodes in `access.rs` only;
run rectangles following the scrolled text, the field clipping its children; word starts from the
new `orchestra_text::word_starts`; AccessKit's set value (text), replace selected text and set
text selection delivered as `WidgetEvent::SetText`, `ReplaceSelectedText` and `SetTextSelection`
through `TextEditor`; **without the focus a changed text is committed at once**; `AccessAction`
and `AccessActionKind` no longer `Copy`; a disabled field readable, without the actions;
`accesskit_consumer` 0.39.2 as a dev-dependency of `orchestra-ui`, pinned (`=`) to the version
already in the lock file. Written as precisions WI1–WI4 of ADR-0045 and "F2.10b3" of ADR-0047. I
applied the immediate commit to replace-selected-text too (the same reasoning as for set value;
confirmed by the owner the same day). Tests: `tests/field_access.rs` (12 cases read through
`accesskit_consumer` and a property test on random texts and selections), unit tests in
`access.rs`; the property test found that a word can start inside a grapheme (after a joiner),
which the library already listed once; eleven injected bugs, all caught. Benchmarks:
`field_type_key` (a key with the accessibility update) 435 → 473 thousand instructions (+8.8%,
the field's run built again at every key; 481 before one `caret_x` per grapheme instead of two),
under ADR-0047 TF13's 0.5 M and unchanged without a listening reader: accepted by the owner with
`Bench-regression: accepted`, which must stay on the PR's head commit; the blink unchanged (68
thousand), the whole tree +1.7%.
The owner checked it by ear with Orca on the real application (KDE, Wayland) on 2026-11-15:
everything as expected. Commits `User-visible: no`. PR #77; SCALETTA v0.71 (new
step F2.09f, labels shortened with an ellipsis). Next: F2.10c.

Step **F2.10c1**, the clipboard (`feature/f2-10c1-clipboard`, 2026-11-15). The analysis found
that nothing of the input methods existed yet (`InputEvent::Ime`, `Widget::accepts_text`,
`Ui::wants_text_input`, the window's IME calls) and that no input method is installed on the
development machine, so the owner approved splitting F2.10c into **F2.10c1** (the clipboard) and
**F2.10c2** (the input methods), and for F2.10c1: the window creates the system's clipboard once
and hands it to the application (`WindowApp::attach_clipboard`, `Ui::set_clipboard`), a `Ui`
having one in memory until then (precision of ADR-0040 and of ADR-0047 TF12); a typed
`ClipboardError` that the field ignores (nothing shown to the user for now); Copy and Cut with
nothing selected do nothing; Paste through `TextEditor::paste` with no length limit; only the
in-memory clipboard in CI; commits `User-visible: no`. While writing it I added that a Cut whose
copy failed does not delete (no text lost), recorded in ADR-0047. Implemented in `orchestra-ui`:
`platform/clipboard` (`ClipboardSource`, `MemoryClipboard`, `ClipboardError`, and `system.rs`,
the only file that knows `arboard` 3.7.0, no default features, `wayland-data-control`),
`EventCx::clipboard`, `Ui::set_clipboard`/`clipboard`, `TextField`'s Cut, Copy and Paste; the
demonstration passes the clipboard to its `Ui`. Three older copies in `deny.toml` with their exit
(`hashbrown` 0.15, `foldhash` 0.1, `objc2-app-kit` 0.2); `docs/native-deps.md` records that no
native library is added. Tests: six cases in `tests/field.rs`; three injected bugs, all caught.
The owner checked the real clipboard by hand, with another program, on Wayland (KDE,
data-control) and on X11 through XWayland
(`env -u WAYLAND_DISPLAY cargo run -p orchestra-app --bin orchestra`) on 2026-11-15: everything
as expected. PR #79; SCALETTA v0.73. Next: F2.10c2, for which Fcitx5 must be installed on the
development machine (neither Fcitx5 nor IBus is there today), or F2.09f, which has no
prerequisite.

PR #79 (F2.10c1) was merged on 2026-11-15 with every check green on its head commit, macOS
included; its branch was deleted.

Step **F2.09f**, texts shortened with an ellipsis (`feature/f2-09f-label-ellipsis`, 2026-11-15).
The analysis found that the texts cut in the demonstration were those of the switches, not of
labels, so the owner approved WJ1–WJ7 (precisions of ADR-0045, with one of ADR-0044): one-line
`Label`, `Toggle` and `Button` through one shared piece; the rule in `orchestra-text`, shaping
"start + ellipsis" again as one run; U+2026 as a typographic constant, not a catalogue key; a
cut at the end on a grapheme boundary, the white space before it dropped, the longest start
that fits; the ellipsis alone, then nothing, at tiny widths; always on, decided in `arrange`
while `measure` still answers the natural size; wrapping labels unchanged. The owner also
approved a note in SCALETTA for a future tooltip showing the whole text (the controls answer
`is_elided()` for it). Implemented: `crates/text/src/elide.rs` (`Shaper::elide`, `Elision`),
`crates/ui/src/widget/elide.rs` (`ElidedText`), `LayoutCx::elide_text`, `arrange` in the three
controls. Tests: `orchestra-text` `tests/elide.rs` (eleven cases, width sweeps and a property
test against an oracle sharing no code with the library) and the no-allocation round;
`orchestra-ui` `tests/eliding.rs` (ten cases reading the rendered pixels) and a no-allocation
divider drag; nineteen injected bugs, seventeen caught, two equivalent. Benchmarks:
`elide_line` ≈ 149 000 instructions; `splitter_drag_eliding` (a divider narrowing 80 texts
already shortened) 9.5 M, within a frame's 33 M; the existing benchmarks unchanged (at most
+0.13 %), so no `Bench-regression` trailer. Commits `User-visible: no` (the demonstration is not
in the guides, ADR-0041 S7). Recorded limits: left to right only; a one-line text with a
mandatory line break left as it was; the field's placeholder not shortened; no cut in the
middle yet. The owner checked it on screen on 2026-11-15 (`cargo run -p orchestra-app --bin orchestra`,
moving the divider to the left: the options' labels end with an ellipsis and never touch the
divider): everything as expected. PR #80; SCALETTA v0.74, with the tooltip note in F2.11.
Next: F2.10c2, once Fcitx5 is installed on the development machine.

Step **F2.10c2**, input methods (`feature/f2-10c2-ime`, 2026-11-17). The owner installed Fcitx5
(Mozc and Pinyin; Wayland and XIM front ends). The analysis read `winit` 0.30.13's sources: on
X11, Wayland, Windows and macOS a plain key arrives as a key with its text and a composed text
only as a commit, so rule (a) of ADR-0047 TF6 would lose every plain key on X11 and macOS; the
owner approved rule (b) without a filter, and D1–D7: keys swallowed during a composition; the
composition in place of the selection, replaced by the commit; a click ends it with a reset of
the input method (off and on again); focus loss, disabling, `Disabled` and `set_text` drop it;
accessibility describes the text as shown; one-pixel line, two under the converted segment,
caret then hidden; the commit grouped like typing. Implemented: `ImeEvent` and `ime_event`
(cursor ordered and checked), `WidgetEvent::Ime`, `Widget::accepts_text` and `ime_area`,
`EventCx::reset_ime`, `Ui::text_input` → `TextInput { area, reset }` (replaces the
`Ui::wants_text_input` of TF5), `WindowApp::text_input`, the window's `sync_text_input`
(`set_ime_allowed`, `set_ime_cursor_area` on a change only), the field's `composed` text and
`shown()`. Tests: `tests/ime.rs` (ten cases, lines checked on pixels), one in
`tests/field_access.rs`, one no-allocation round, unit tests of `ime_event`. Benchmark
`field_preedit_update` 0.457 M instructions (a key's budget 0.5 M); the existing benchmarks
unchanged. Recorded limit: Japanese, Chinese and Korean show boxes in the field (no fallback
font, ADR-0044 TX4). Commit `User-visible: no` (the demonstration is not in the guides, ADR-0041
S7), so no screenshot scene and no guide text, contrary to what the analysis had announced.
The owner checked it by hand on 2026-11-17 with Fcitx5 (Pinyin and Mozc), on KDE Wayland and on
X11 through XWayland (`env -u WAYLAND_DISPLAY XMODIFIERS=@im=fcitx cargo run -p orchestra-app
--bin orchestra`): plain keys typed once, compositions underlined with the candidates beside the
caret, the keys kept by the input method while composing, the click, no input method outside the
field; everything as expected. The precisions are marked approved. PR #81; SCALETTA v0.75
(F2.10c2, F2.10c, F2.10b and F2.10 done; a note on a fallback font for a future step). Next: F2.11,
the menus.

PR #81 was found open (its session had ended before the merge) and merged with the owner's ok on 2026-11-17, with the branch deleted. Step **F2.11a**, the ADR of the menus (`docs/f2-11a-actions-menus-adr`, 2026-11-17): F2.11 is split in F2.11a (this ADR), F2.11c (the popup layer and the tooltip), F2.11d (the action registry, the drawn menu bar and context menus) and F2.11e (`muda` on macOS); F2.11b stays the title bar. Before writing, checked the same day: `muda` 0.21.2 is still the latest (Apache-2.0 OR MIT, MSRV 1.90; logical and physical accelerators, its own event channel); `winit` 0.30.13 has no popup windows on Wayland (no `xdg_popup`), so popups are drawn inside the window; AccessKit 0.25.2 has the menu and tooltip roles, `keyboard_shortcut`, `access_key`, `has_popup` and `ShowContextMenu`. The owner chose *actions* as the word (ADR-0026's *commands* are the document's changes), the contexts now (step input needs plain keys in the score), the storage of the user's shortcuts written in the ADR but realised with the settings file (F2.12), and, on the outline AM1–AM15: single combinations only, logical keys with two physical fallbacks (non-Latin layouts, the digit row), the fine modifier as an option of the Preferences, Edit → Preferences on Linux and Windows, tooltips for the pointer only. **ADR-0048 Accepted.** No code in this step. SCALETTA v0.76. Next: F2.11c. PR #82 was merged with the owner's ok after
its macOS job was cancelled twice for want of a runner (no step ran; ADR-0030).

Step **F2.11c**, popups and the tooltip (`feature/f2-11c-popups-tooltip`, 2026-11-17). Before
writing, the owner approved four choices: segments get a **layer** in the display list (a
precision of ADR-0039 D1: drawn by layer, then by first recording, so a widget recorded for the
first time under an open menu stays under it), popups are **roots of their own in the same
arena**, the tooltip's looks (12 px `text` on `surface-overlay`, a border, at most 320 px, 20 px
below the pointer) and a key that hides the tooltip **without being consumed**. Written:
`widget/popup.rs` (`Popup`, `PopupSide`, `place`: the preferred side, the other, then inside the
window), `widget/tooltip.rs`, and in `Ui` the menus (`open_menu`, `close_menu`, `menus`,
`WidgetEvent::MenuClosed`: the pointer reaches only the menus and their owners, a press outside
closes them and is consumed with its release, keys go to the topmost menu, the input method is
off, the window's focus loss closes them) and the tooltip (`Widget::tooltip`, answered by the
label, the button and the toggles while shortened; 500 ms, at once on the next control within
500 ms, dismissed by keys, presses and the wheel, hoverable, its widget created once and kept).
Measured with the overlay shadow, showing a tooltip cost **15.4 M instructions** (the shadow cache
of ADR-0043 K2 is keyed by the exact position, and a tooltip opens at the pointer); the owner chose
**B, no shadow on the tooltip** (menus keep it): 2.0 M where none was drawn before, 0.23 M again,
0.14 M to hide; its position is rounded to whole pixels. A widget recorded under an open menu
costs 0.35 M. Tests: `tests/popups.rs` (13), a no-allocation round for tooltips, a demo test;
screenshot scene `demo-tooltip` (the demonstration narrowed to 200 px, where *Restore defaults*
is shortened). The other benchmarks did not move. Precisions of ADR-0039 and ADR-0048 approved
by the owner on 2026-11-17. SCALETTA v0.77. Next: F2.11d.

Step **F2.11d1**, the action registry and shortcuts (`feature/f2-11d1-action-registry`,
2026-11-18). The owner split F2.11d in F2.11d1 and F2.11d2 and approved choices A–E before the
code: (A) a letter in lower case with Shift as a modifier, digits by position, any other
character as produced without Shift, the logical shortcut tried before the fallback by position;
(B) Tab, arrows, Enter, Escape, Space and F10 fixed only with no modifier or Shift alone, the Menu
key always, Alt+letter on Linux and Windows; (C) an action reaches the application as its own
message (`Ui::set_actions`); (D) `Widget::context()`; (E) the fourteen actions of AM6 registered,
Quit and Full screen working, the six editing actions on the focused field, the others disabled
until they exist. Written: the private module `crates/ui/src/action/` (`Shortcut`, `ShortcutKey`,
`Platform`, `candidates` with the two fallbacks, fixed keys; `Registry` with contexts, defaults per
platform, user shortcuts in the API with the loading rule "later entry wins", states, an FxHash
lookup), `PhysicalKey` in `InputEvent::Key` and `NamedKey::ContextMenu`, the lookup of unhandled
keys in `Ui` (contexts from the focus up, consumed releases, repeatable actions),
`Widget::edit_state` and `WidgetEvent::Edit` answered by the text field (AM13: Undo in a field
never reaches the document, even after the user moved it), `WindowApp::take_window_request`
(`Close`, `ToggleFullScreen`), and in `orchestra-app` the program's actions
(`crates/app/src/actions.rs`) with their names as the menu items' Fluent keys in six languages
(twelve new glossary terms researched in MuseScore's and Ardour's catalogues; *Salva come*,
*Speichern unter*, *Nuevo*, *Vollbild* marked for review). Measured: a whole Ctrl+S on the
200-widget panel 26 174 instructions, a lookup about 180; no allocation (tested). Tests: 21 unit
tests of the shortcuts and the registry, `tests/actions.rs` in `ui` (8) and in `app` (4), a
no-allocation round. Guides: a "Keyboard shortcuts" section. The precisions of ADR-0048 and
ADR-0040 written while coding (among them `WindowApp::take_window_request`) and the SCALETTA
update (v0.78) were approved by the owner on 2026-11-18. Next: F2.11d2.

Step **F2.11d2a**, context menus (`feature/f2-11d2a-menus`, 2026-11-19). PR #84 (F2.11d1) merged
first. The owner split F2.11d2 in F2.11d2a (the menu model, drawn menus, context menus) and
F2.11d2b (the menu bar, the mnemonics, the guide's chapter with the bar), and approved before the
code: (S1) shortcuts written in the platform's style with the keys' names translated (Ctrl, Alt,
Shift, then Super/Win, joined by "+"; Apple's symbols on macOS), composed once and kept by the
registry; (S2) an ellipsis on the items that open a window, in the catalogues; (S3) a bit set of
changed actions in the registry; Help's item renamed "User guide"; the text field's context menu
as the first one, a secondary press focusing the field and keeping the selection when it lands
inside it. Written: `action/label.rs` (`KeyName`, `KeyNames`, `Shortcut::write_label`), the
registry's texts (`set_texts`, `name_text`, `shortcut_text`) and marks (`drain_changed`),
`widget/menu.rs` (`MenuModel`, `MenuItem`, `MenuRole`, the `MenuPanel` and `MenuEntry` widgets),
`widget/ui/menus.rs` (`Ui::open_menu_model`, the keys, the pointer with a 250 ms submenu delay and
the "armed" rule for releases, choosing through `Ui::invoke`, context menus by the secondary
button on the press on Linux and macOS and on the release on Windows, the Menu key, Shift+F10 and
AccessKit's `ShowContextMenu`, items kept up to date at every frame), `Widget::context_menu`, the
menus in the accessibility tree (children of the window node, roles, `keyboard_shortcut`, place in
the set, `has_popup`, `expanded`, the focus on the highlighted item), `TextField::with_context_menu`
and its secondary press; in `orchestra-app` the keys' names and the actions' names from the
catalogues (`action_texts`, `ActionTexts::apply`), `field_menu` on the Track name field, the scene
`demo-context-menu`. Catalogues: 23 key names in six languages (researched in GTK's and Qt's
translations and Microsoft's localised Windows shortcuts; 23 glossary entries, *Win*, *Ins*,
*PgUp/PgDn*, *Runter*, the keypad marked for review), the ellipses, "User guide" (a new glossary
term). Tests: `tests/menus.rs` (16; an injected "always armed" bug was only caught after adding
the test of a menu opening right under the pointer), a no-allocation round inside an open menu,
three app tests. Measured on the 200-widget panel: opening the field's context menu 27.1 M
instructions where no menu was drawn before, 4.0 M where it was, moving the highlight 0.82 M;
without the overlay shadow 4.6 M, 0.71 M and 0.17 M: the shadow, recomputed at a new place and
drawn again under the opaque panel at every redraw, is the whole difference. After screenshots of
both appearances with and without it (soft in the light half, almost invisible in the dark one)
the owner chose **B: no shadow on menus**, as on the tooltip. Guides: a "Context menus" section.
The precisions of ADR-0048 and SCALETTA v0.79 (F2.11d2 split in F2.11d2a and F2.11d2b, notes for
F2.11d2b and F2.11e) were approved by the owner on 2026-11-19. The owner checked the context menus
by hand ("everything works"); PR #85 merged on 2026-11-19 (macOS waiting for a runner, as ADR-0030
allows). Next: F2.11d2b.

Step **F2.11d2b**, the menu bar and mnemonics (`feature/f2-11d2b-menu-bar`, 2026-11-19). Choices
approved by the owner before the code: (1) the bar's content (File, Edit, View, Help with the
fourteen actions, the missing ones disabled; a new `menu-help` key); (2) Alt pressed and released
alone opens the bar only with nothing in between; (3) a precision of AM4/AM8: Alt+letter goes to
the bar **before** the focused widget on Linux and Windows, `AltGr` untouched; (4) no drawn bar on
macOS until F2.11e; (5) the letters choose items in every open menu, underlined only with Alt held
or from the keyboard; (6) the bar at the top of the demonstration window. Written:
`widget/ui/bar.rs` (`Ui::add_menu_bar`, the bar's keys, pointer, Alt alone, Alt+letter, the
underlines, accessibility), `MenuBar` and `BarTitle`, mnemonics in `MenuModel::submenu` and in the
registry (`set_mnemonics`, `mnemonic`), letters in open menus, `NamedKey::Alt` (fixed),
`AccessInfo::access_key`, `Localizer::format_attribute` and `I18nError::MissingAttribute`, the bar
in the demonstration (`actions::menu_bar`, `ActionTexts` with the titles and the letters).
Catalogues: `.mnemonic` on eighteen messages in six languages, chosen from MuseScore's shipped
catalogues where our words are the same (glossary `menu_mnemonics`, marked for review). While
looking at the screenshot the underline went under the first "a" of "Save as…": the rule is now
the first occurrence at a word's start. Tests: `tests/menu_bar.rs` (8; two injected bugs caught),
the mnemonics' uniqueness in the six languages, the demonstration's bar from the keyboard. Measured:
moving from File to Edit with File's menu open 6.7 M instructions (a menu opened where none was
drawn); the menu benchmarks of F2.11d2a unchanged. Guides: a "The menu bar" section. The owner
checked it by hand ("everything works") and approved the precisions of ADR-0048 and SCALETTA v0.80
(F2.11d2b and with it F2.11d done) on 2026-11-19. Next: F2.11e.

Step **F2.11e1**, the system's menu bar on macOS (`feature/f2-11e1-muda`, 2026-11-19). The owner
split F2.11e in F2.11e1 and F2.11e2 and approved: the application menu with the roles (About,
Settings, Quit) and, in F2.11e2, `muda`'s system items with our texts; "Settings…" on macOS
(F2.11e2); one reader of the changed actions, the interface handing them on (3a), plus a
comparison of the six editing actions; the shortcuts' limit of `muda`'s physical keys (found not
to exist: `muda` 0.21 takes logical keys, `KeyAccelerator`); `winit`'s default menu off; a
description tested on Linux and `muda` built for real on macOS CI; no check by hand on a Mac for
now. `muda` 0.21.2 (still the newest) added for macOS only, with `crossbeam-channel` and
`keyboard-types` (objc2 already in the lock file). Written: `platform/menu/` (`SystemMenu`,
`SystemItem`, `SystemMenu::for_macos`, `SystemShortcut`, the `SystemMenuHost` trait, `muda.rs`),
`MenuModel::role`, `Ui::system_menu`, `Ui::take_menu_updates`, `Ui::run_action`,
`WindowApp::system_menu`, `run_action`, `take_menu_updates`, `ShellEvent::MenuAction`, the
roles in `actions::menu_bar`, the demonstration giving its menus to the system on macOS. Tests:
the description (3 unit tests), `tests/system_menu.rs` (3; an injected bug in the editing
comparison caught), `tests/system_menu_macos.rs` (its own `main`, answering `nextest`'s listing,
building the menu with `muda` on macOS's main thread). The rustup macOS target could not be
installed in the sandbox, so the macOS code is checked by CI only. On 2026-11-23 a temporary
workflow (`measure-muda.yml`, removed again in the closing commit) built the `orchestra` release
binary from scratch on macOS at the merge base and at the head: +313 808 bytes as built (+4.3%),
+248 032 stripped (+3.9%); four new crates (`muda`, `crossbeam-channel`, `crossbeam-utils`,
`keyboard-types`); about 8 s more build work by Cargo's per-crate times (wall clock +11 s and +1 s
in two runs, the shared runner is noisy). The job summary page cannot be read through the REST
API: the table was printed in the log too. The owner accepted the cost and approved the
precisions of ADR-0048 (two layers, the roles, choosing an item, the states, shortcuts, tests,
the measure) and SCALETTA v0.81 (F2.11e split in F2.11e1 ✅ and F2.11e2 ⬜). **Next:** F2.11e2.

Step **F2.11e2**, macOS's own menu items (`feature/f2-11e2-macos-system-items`, 2026-11-23). The
owner approved four choices: (1) no About item until it is an action with its window (F2.12), on
every platform; (2) macOS's names ("Settings…", "Quit Orchestra", the system's items) given by
the app as resolved texts, `SystemTexts`; (3) the Window menu built in macOS's description only;
(4) ⌘H, ⌥⌘H and ⌘M fixed keys on macOS. Written: `SystemItem::System`, `SystemCommand`,
`SystemTexts`, `SystemMenu::for_macos(menus, app_name, texts)` with the application menu in
Apple's order and the Window menu (before Help, last, or merged into the model's own), `muda`'s
predefined items, `Shortcut::is_fixed` refusing the three keys on macOS, `orchestra_app::
system_texts`, the demonstration's `MacMenu`; ten messages `menu-mac-*` in the six catalogues
(`{ app-name }` placed by each language) and ten glossary entries `mac_*`, researched in
Firefox's macOS menus (`mozilla-l10n/firefox-l10n`) and Apple's guides of Motion and Pages (fr
"Réglages…", "Placer dans le Dock"; de "Im Dock ablegen", "Zoomen"; it "Contrai",
"Ridimensiona", from OmniOutliner's Italian manual and Apple's name of the yellow button: the
Italian Motion guide does not exist; `mac_minimize` and `mac_zoom` marked for review). Tests:
the description (4 new or changed unit tests), `tests/system_menu.rs`, the fixed keys, two app
tests (the names in six languages, no action on the three keys), `muda` building the system's
items on macOS CI. The guides describe the macOS menus. The owner approved the precisions of
ADR-0048 and SCALETTA v0.82 (F2.11e closed, a note in F2.12 for the About action and its window).
**Next:** F2.11b. **To check on a Mac** when one is available: the
names in the bar, and whether AppKit adds items of its own (Start Dictation, Emoji & Symbols,
Enter Full Screen) that duplicate View → Full screen.

Step **F2.11b1**, the ADR of our own title bar (`feature/f2-11b1-title-bar-adr`, 2026-11-23).
Research in the sources and on the web: GNOME's mutter refuses server-side decorations; `winit`
0.30.13 does not say which decorations it got (`is_decorated()` is `true` either way) but has
`drag_window`, `drag_resize_window`, `show_window_menu` (implemented on Wayland despite its
documentation); `softbuffer` 0.4.8 has no transparency on Wayland (`Xrgb8888`; `AlphaMode` merged
for the unreleased 0.5); Windows 11's Snap Layouts need `HTMAXBUTTON` from `WM_NCHITTEST`;
Rerun's probe of the decoration mode; GNOME's `button-layout` through the Settings portal. The
owner chose on 2026-11-23: our bar only where the system draws none (TB1), the menus inside the
title bar (TB5), the buttons as GNOME's `button-layout` says (TB4), no Preferences option for
now, screenshots without the bar plus one of it (TB11). **ADR-0049 Accepted** by the owner the
same day, with SCALETTA v0.83 (F2.11b split in F2.11b1 ✅, F2.11b2, F2.11b3; a future note for
`softbuffer` 0.5). **Next:** F2.11b2.

Step **F2.11b2**, the probe, the bar and its buttons (`feature/f2-11b-title-bar`, 2026-11-23). The
owner approved: F2.11b2 and F2.11b3 in one pull request (so `main` never loses GNOME's mouse
resizing), a `TitleBar` holding the menu bar, the window's state as an input event, the probe
before the window. Written: `platform/decorations/` (`Decorations`, `decorations()`, the decision
and `ORCHESTRA_DECORATIONS`, the Wayland probe on `wayland-client` 0.31.15 and
`wayland-protocols` 0.32.13, the versions already locked), `widget/titlebar.rs` (`TitleBar`,
`WindowButtonWidget`, `TitleBarSpec`, `WindowButton`, `WindowButtonNames`), `widget/ui/title.rs`
(`Ui::add_title_bar`, `title_bar`, `title_bar_buttons`, `take_window_request`), the compact menu
bar, `EventCx::request_window`, `InputEvent::WindowState`, four `WindowRequest`s, the window
created without decorations for `Own`, `sctk-adwaita` and the second `tiny-skia` out of the tree,
the demonstration's title bar (`Demo::with_decorations`), four messages `window-*` and glossary
entries `window_*` (GTK's words, checked against Qt's), the example `decorations_probe`. Tests:
the decision (3), `tests/title_bar.rs` (9; two injected bugs caught), a no-allocation test, the
demonstration with `Decorations::Own`. The sandbox refuses Unix sockets; the owner ran the probe
on KDE Plasma (Wayland): "server-side", 1.5–3.1 ms per question (debug build). Checked by hand by
the owner on KDE Plasma (Wayland) on 2026-11-23, with `ORCHESTRA_DECORATIONS=own` (our bar:
dragging, double click, window menu, menus, full screen, Close) and without it (KDE's frame): all
working. The owner approved the precisions of ADR-0049 for F2.11b2.

Step **F2.11b3**, the edges and the buttons' layout (same branch, 2026-11-23). The owner chose: the
band inside the window, over the title bar at the top (1), `button-layout` read once (2), the
guides' picture a strip of the bar (3). Written: `band_edge`, `WindowFrame`, the content inset by
the band (`Ui::content_bounds`), the band handled before any widget (shape, `WindowRequest::Resize`
and `ResizeEdge`, `drag_resize_window`), four resize `PointerShape`s, `platform/decorations/
layout.rs` (the parser and the portal read with a 250 ms bound), `orchestra_ui::button_layout`,
`TitleBarSpec::from_setting`, `main` passing the setting to `Demo::with_decorations`, the
benchmark `title_bar_focus_change` (0.39 M), the screenshot scene `title-bar`, the guides'
paragraph and placeholder. Tests: the parser (4), the band's edges (2), `tests/title_bar.rs` 13
(4 new; a third injected bug caught). Checked by hand by the owner on KDE
Plasma (resizing from every edge and corner, the band over the bar, maximised without band): all
working. The owner approved the precisions of ADR-0049 for F2.11b3 and SCALETTA v0.84 (F2.11b
closed). **Next:** F2.12. **To check on a real GNOME** (a virtual machine) when possible: the
probe answering "client", `button-layout` really read; known limit: a window tiled to half the
screen keeps its band.

Step **F2.12a1**, the ADR of the dialogs (`docs/f2-12a-dialogs-adr`, 2026-11-23). Checked the same day: `rfd` 0.18.0 (2026-11-07, MIT) is now past the two-week wait and, with `xdg-portal` only, has the same dependencies as 0.17 except `pollster` 1.0 (and one more `objc2` crate on macOS); `dirs` 7.0.0, `directories` 6.0.0 and `etcetera` 0.11.0 exist for the configuration directory; the widget core already has modal layers; the theme has no veil colour; the logo is outlines only and there is no SVG renderer. The owner followed every recommendation of the outline DG1–DG10: our dialogs are modal layers of the popup stack inside the main window; a new `scrim` token; buttons in each system's order (KDE Plasma with Windows: a correction of the outline, which had put it with GNOME); questions and errors drawn by us; `rfd` 0.18 asynchronous with the main window as parent and an empty blocking layer while it is open; New, Open, Save and Save as connected to the project file with the unsaved-changes question; `settings.json` versioned, read leniently, never overwritten by an older Orchestra, its schema in `io`; the directory from environment variables (no `unsafe` in `io`, `dirs` as the fallback); Preferences applied at once with the sections Appearance, Language (at the next start until F2.13), Playback, Keyboard; `help.about` with the logo converted by our own code into paths. **ADR-0050 Accepted** by the owner the same day, with three points of the text confirmed (KDE Plasma's button order, the logo converted by our own code, the playback values as the user's settings). No code in this step. SCALETTA v0.85 (F2.11 marked done, F2.12 split in F2.12a1–a5).

**Fix `fix/playback-update-order`** (2026-11-23, before merging PR #93). The macOS job of PR #93 failed in `orchestra-playback`'s property test `an_update_equals_a_full_computation` (a crate that PR does not touch): a new random case, reproduced on Linux. A DAW move with a split at the barlines, an inserted (empty) bar and a second move left a note with a negative length before the bounds of ADR-0027 §8; `previous_end` took it as the previous note of an acciaccatura two bars earlier (its end fell before the beat although it starts after it), so the incremental update, which reads at most the bar before, disagreed with the full computation. Fixed in `previous_end`: the previous note must start before the beat (ADR-0027 §16, a precision of N5). The case is now a fixed test (`a_note_starting_later_is_never_the_previous_note`, failing without the fix); 25 runs of the property test (about 9 600 random cases) and the whole workspace pass. PR #93 waits for this fix, then its CI is run again.

Step **F2.12a2**, the settings file (`feature/f2-12a2-settings-file`, 2026-11-23). Before the code the owner approved choices S1–S9 as recommended (the file's shape; the playback values as a name → integer map; a settings text for shortcuts in `orchestra-ui`; warnings to the standard error until a log exists; a half-second delay and a writer thread; one `.broken` file; the theme applied at start-up; tests; `User-visible: no`). Written: `crates/io/src/settings/` (`mod.rs` types and API, `read.rs` the lenient reader walking the JSON tree with a path per warning, `write.rs` borrowing `serde` structs that keep the field order, `migrate.rs` an empty chain with a test chain), `crates/io/src/migration.rs` (the migration engine and the version scanner, now shared with the project file), `crates/io/src/platform/config_dir.rs` (the directory per system from environment variables, tested for the three systems everywhere), `crates/ui/src/action/text.rs` (`Shortcut::settings_text` / `from_settings_text`), `crates/app/src/settings/` (the translation in both directions with `SettingsProblem`, `SettingsStore` with its writer thread), `main.rs` opening the store before the window. Tests: golden files `tests/golden/settings-v1/` (`defaults.json`, `everything.json`) read and written back byte for byte, a round-trip property test, leniency field by field, files moved aside or kept, the app's conversion and store. Benchmark `crates/io/benches/settings.rs` on a large file (≈ 42 KB): 0.72 M instructions per write, 3.1 M per read. Checked by hand without a display: wrong entries reported and a broken file moved aside. The owner approved the precisions P1–P6 of ADR-0050 (shortcuts as a list, lower-case letters, what "broken" means, half-understood entries dropped whole, only the theme applied at start-up for now, the shared engine) and SCALETTA v0.86. **Open:** a real log instead of the standard error (S4), to be decided in a step of its own.
 then
F2.11b3 on the same branch. Still **to check on GNOME** (a virtual machine) before the pull
request is merged, if possible: the probe answering "client".

Step **F2.12a3a**, our dialogs (`feature/f2-12a3a-dialogs`, 2026-11-23). The owner split F2.12a3 in F2.12a3a (the dialogs) and F2.12a3b (About Orchestra with the logo) and approved choices C1–C9 as recommended. Written: `crates/ui/src/widget/dialog.rs` (`DialogSpec`, `ButtonRole`, `DialogKind`, the invisible root and the panel with its frame, Enter and Escape), `crates/ui/src/widget/ui/dialogs.rs` (the layer in the popup stack, modal, the focus on the default button and back, closing at the next frame, keys behind a dialog off except the editing actions), `crates/ui/src/platform/dialog.rs` (the buttons' order, KDE Plasma from `XDG_CURRENT_DESKTOP`), `Button::closing_dialog`, `EventCx::close_dialog`, `AccessRole::Dialog`/`AlertDialog`, `AccessInfo::description`/`modal`, `Ui::children`, the shape token `dialog-frame`, the texts *Cancel* and *Close* in the six catalogues (checked in Qt's catalogues; glossary `cancel`, `dialog_close`). The first version had a translucent veil (`scrim`): the benchmark measured about 47 M instructions to open a dialog, almost all `tiny-skia` blending the veil over every pixel (about 43 per pixel); a blend of our own measured about 5 per pixel in a throwaway benchmark. The owner looked at screenshots with and without the veil and with an accent frame, and chose the 3 px accent frame and no veil: `dialog_open` about 13.2 M instructions, `dialog_tab` about 0.58 M. Tests: `tests/dialogs.rs` (11, one injected bug caught), a no-allocation test inside an open dialog. Nothing in the program opens a dialog yet (C8): the screenshot and the guides come with About (F2.12a3b). The owner approved the amendment of DG2, the precisions of ADR-0050 and SCALETTA v0.87.

Step **F2.12a3b**, About Orchestra (`feature/f2-12a3b-about`, 2026-11-24). The owner approved choices 1–4 as recommended: the logo's converter at build time into `OUT_DIR` (never committed: the logo is not GPL), the repository's address as plain text, the version from `CARGO_PKG_VERSION` only, the dialog's content. Written: `crates/ui/build.rs` and `crates/ui/build/logo_svg.rs` (our converter of exactly the SVG subset the logo uses, everything else a typed build error; the canvas check uses the curves' extrema, because one control point of the drawing lies outside the canvas while the curve does not), `crates/ui/src/widget/logo.rs` (`Logo`, ten shapes filled in `text`, uniform scale, `AccessRole::Image`), `DialogKind::Information`, `DialogSpec::logo`, `DialogSpec::details` (several details), `crates/app/src/about.rs` (`AboutTexts`, `about_dialog`, `VERSION`, `REPOSITORY`), the action `help.about` (the fifteenth, *About* role, enabled, no shortcut; after a separator in Help), `Ui::set_button_order(system_button_order())` in `main.rs`, seven messages in the six catalogues and seven glossary terms after research in Firefox's and GTK's catalogues (`about` and `bundled_fonts` marked for review; French elides: *À propos d'Orchestra*), the scene `about-dialog`, the guides' section *Dialogs* / *Finestre di dialogo*. Tests: four in `logo.rs` (the generated table equals the converter's output; repetitions; twelve refused inputs; the centred square), the About test in `crates/app/tests/actions.rs`. Benchmark `about_open` about 24.1 M instructions (13.2 M for a question, the rest the logo's fill). Gungraun's Valgrind cannot start inside Claude Code's sandbox (it writes into `/tmp` whatever `TMPDIR` says): the benchmarks were run outside it.

Step **F2.12a4a**, the Preferences' structure and Appearance (`feature/f2-12a4a-preferences`, 2026-11-24). The owner split F2.12a4 in F2.12a4a and F2.12a4b and approved choices 1–8 as recommended, then the pairs' names and the Appearance labels shown before writing them. Written: `WindowRequest::SetTheme` and `ThemeState::set_choice` (the theme changes at run time, `winit`'s `set_theme` as DG9 says, also at the window's opening), `run(&mut app)` with a forwarding `WindowApp` for `&mut A`, `crates/ui/src/widget/choice.rs` (`DropDown`, `RadioGroup`, `ListBox`), `MenuItem::Choice`, `WidgetEvent::Chosen`, `EventCx::open_choices`/`close_choices`, the roles `ComboBox`, `RadioGroup`, `ListBox`, `MenuItemRadio` and `AccessInfo::value_text`, `Ui::open_large_dialog` with `LargeDialog` (720 × 520, the opening action's shortcut closes it), `Ui::set_caret_blink`, `crates/app/src/preferences.rs` (texts, content, `apply` and its `Effect`), the settings store inside the demonstration (`attach_settings`, `take_settings`, the window's wake-up for its writes), `edit.preferences` enabled, nine Preferences messages and ten pairs' names in the six catalogues, nine glossary terms (Firefox, GNOME Settings, MuseScore; *Darstellung* for review), the scene `preferences-dialog`, a short *Preferences* section in both guides. A first screenshot showed the drop-down empty (its value was fitted without being measured): fixed. Tests: 8 in `tests/choices.rs`, `ThemeState`, `preferences.rs`, the whole round in `crates/app/tests/actions.rs`. Benchmarks: `preferences_open` about 10.4 M instructions, `drop_down_open` about 10.3 M, no regression elsewhere.

Step **F2.12a4b1**, Language and Keyboard (`feature/f2-12a4b1-language-keyboard`, 2026-11-24). The owner split F2.12a4b (Playback needs the values of ADR-0027 as a configuration of the `playback` crate: F2.12a4b2) and approved choices 1–6 as recommended. Written: `FineModifier`, `Modifiers::holds`, `Ui::set_fine_modifier`, `EventCx::fine()` read by the slider and the splitter (Shift+wheel adjusts finely when Shift is the fine modifier, a precision of ADR-0046 V5), `modifier_label`, the sections Language (the six languages named in their own language, the restart note) and Keyboard, `preferences::show_section` (the list of sections changes the pane), `Demo::attach_settings` applying the blink, the fine modifier and the saved shortcuts and answering the problems, `main.rs` creating the texts in the settings' language, conversions of the fine modifier, nine messages and six languages' names in the six catalogues, five glossary terms, the scenes `preferences-language` and `preferences-keyboard`, the guides' chapter *Preferences* (its own file in both guides). The owner checked the theme's change at run time by hand (F2.12a4a). Tests: the fine modifier in `controls.rs`, `preferences.rs`, the saved settings and the sections in `crates/app/tests/actions.rs`.

Step **F2.12a4b2**, Playback (`feature/f2-12a4b2-playback`, 2026-11-24). The owner approved choices 1–6 as recommended. Written: `crates/playback/src/tuning.rs` (`Tuning`, `TuningValue` with stable names, units, ranges and defaults; `TuningUnit`), the tuning threaded through `mark_effect`, `articulation_step`, `profile` and the voices' timelines, `Performance::with_tuning`, `tuning`, `set_tuning` (every earlier test unchanged: the defaults give the same rationals), `tuning_from_settings`/`tuning_to_settings` and `SettingsProblem::PlaybackValue`, the Playback section (`crates/app/src/preferences/playback.rs`: a scroll area, three groups, sliders with their value written beside them through `Around`, a table of eighteen message functions, *Restore defaults*), `Demo::tuning`, texts in the six catalogues, nine glossary terms (MuseScore's articulation names; *Accentuato* for stress in Italian, review), the scene `preferences-playback`, a *Playback* part in the guides' chapter, ADR-0027 §17 (T1–T4). Tests: `tuning.rs`, `loudness_cases.rs`, `preferences.rs`, `playback.rs`, the slider's round in `crates/app/tests/actions.rs`. The benchmarks' comparison with `main` runs in CI.

Step **F2.12a5a**, the file choosers (`feature/f2-12a5a-file-chooser`, 2026-11-24). SCALETTA v0.92 splits F2.12a5 in F2.12a5a and F2.12a5b; the owner approved choices 1–6 as recommended. Written: `rfd` 0.18.0 (`xdg-portal`, `wayland`) measured again (Linux: stripped binary +181 248 bytes, +1.4%; `rfd` about 7 s of a clean release build; new crates Linux +2, Windows +1, macOS +4, `block2` 0.5 listed in `deny.toml`); `crates/ui/src/platform/file_chooser/` (`FileRequest`, `FileChoice`, the `FileChooser` trait, `decide`, `program_in_path`, our own `block_on`; `system.rs` with `rfd`, the future created on the main thread on Windows and macOS and on the worker after the probe on Linux; `portal.rs`, the FileChooser's `version` read with `zbus` within 5 s); `WindowApp::take_file_request` and `file_chosen`, `ShellEvent::FileChosen`, the close requests ignored while a chooser is open; `Ui::choose_file`, `take_file_request`, `choosing_file`, `file_chosen` and the empty blocking layer (`crates/ui/src/widget/ui/files.rs`), left out of `Ui::dialogs` and of the window node; `orchestra_io::PROJECT_EXTENSION`; `crates/app/src/files.rs` (texts, the two requests, the error dialog); Open and Save as enabled; six messages in the six catalogues, two glossary terms (*project*, *untitled*); a part *Choosing a file* in the guides' chapter; precisions of ADR-0050, notes in ADR-0036 and `docs/native-deps.md` (the silent case recorded as a limit). Tests: `platform/file_chooser/tests.rs`, `crates/ui/tests/file_chooser.rs`, `widgets_no_alloc.rs`, `crates/app/tests/files.rs`, the updated `crates/app/tests/actions.rs`; one injected bug caught. The owner checked a real chooser by hand on KDE Wayland and X11 (2026-11-24): it works. PR #99; SCALETTA v0.93. For F2.12a5b: add the extension to a saved name that lacks it.

Step **F2.12a5b**, the open project (`feature/f2-12a5b-open-project`, 2026-11-25). The owner approved choices 1–7 as recommended (New's content; closing asked through the app; the extension added, with our question before replacing a file the chooser did not confirm; "modified" as DG5 writes it; reading and writing on the interface's thread; the errors grouped by what the user can do; the check by hand). Written: `crates/app/src/project.rs` (`new_document`, `OpenProject`, `ProjectFlow` with its steps and `ProjectEffect`s, `with_project_extension`), `crates/app/src/files.rs` (`ProjectTexts`, `NameTemplate` with a private-use placeholder, the window title, the two questions, the error dialog), the demonstration wired to it (New and Save enabled, Quit through the project), `WindowApp::close_requested` and `WindowApp::title`, `WindowRequest::RequestClose` for our title bar's Close, `Ui::set_title` updating our title bar and `Ui::title`; 25 messages in the six catalogues, two glossary terms (*don't save*, *replace*, from the catalogues of MuseScore Studio and of GTK 4's file chooser, downloaded with curl because the web fetch was refused); a part *New, open and save a project* in the guides' chapter and the screenshot `save-changes-dialog`. **A bug found by the tests:** inserting bars at the start of a document without bars left the initial meter past the last bar (validation rule 13), so the document could not be saved; the owner chose both remedies: *New* makes one empty bar, and `Edit::InsertBars`/`RemoveBars` handle a document without bars (ADR-0026 §12, a test in `editor_tests.rs`). Tests: `crates/app/tests/project.rs` (14), the updated `files.rs`, `demo.rs`, `actions.rs`, `crates/ui/tests/title_bar.rs`. The owner approved the precisions and checked the step by hand on 2026-11-25: it works. PR #100; SCALETTA v0.94. **Limits recorded:** changing and undoing still marks the project modified (to review with note entry, F2.22); large projects pause the interface while they load or save until the worker thread of F2.14; the developers' details of an error are not shown anywhere until a log exists (S4 of F2.12a2).

Step **F2.12c1**, the shortcut editor (`feature/f2-12c1-shortcut-editor`, 2026-11-25). The owner split F2.12c in F2.12c1 (the editor) and F2.12c2 (import and export) and approved choices 1–8 as recommended (the section's layout; the capture box; *Reassign* as the default answer to a conflict; the search by name and shortcut, case only; changes applied and saved at once; the list with a detail column; the terminology research; the ADR precisions). Written: `crates/ui/src/widget/capture.rs` (`ShortcutCapture`), `WidgetEvent::Key::physical`, `EventCx::request_reveal`, `ListBox` details/`set_items`/`set_selected`, an empty `Label` measuring zero, the registry's `ids`, `shortcut_label`, `owner_of`, `reassign`, `restore_conflicts`, `restore_reassigning`; `crates/app/src/preferences/keyboard.rs` (`KeyboardTexts`, `KeyboardMessage`, `ShortcutEditor`, `KeyboardOutcome`), `crates/app/src/template.rs` (`Template`, F2.12a5b's placeholders for several variables; `NameTemplate` is now its alias), the Keyboard section built by `keyboard_section`, each section's grid with only its lines; 17 messages in the six catalogues, six glossary terms (*shortcut*, *command*, *reassign*, *add*, *remove*, *search*, from MuseScore Studio's and GTK 4's catalogues downloaded with curl, and Logic Pro's guide); the guides' part *Shortcuts* and the screenshots `preferences-keyboard` (now with the editor) and `shortcut-conflict`. Tests: `crates/ui/tests/capture.rs` (7), a registry test, `crates/app/tests/keyboard.rs` (8), `template.rs`'s unit test. The owner approved the precisions and checked the editor by hand on 2026-11-25: it works. PR #101; SCALETTA v0.95. **Limit recorded:** a context's shortcut covering a global one is not shown (every action is global until F2.21).

Step **F2.12c2**, the shortcut files (`feature/f2-12c2-shortcut-files`, 2026-11-25). The owner approved choices 1–7 as recommended and accepted **ADR-0051** (shortcut files: a versioned JSON file of their own, SF1–SF6). Written: `crates/io/src/shortcuts.rs` (`EXTENSION`, `FORMAT_VERSION`, a 1 MiB limit, `ShortcutFile` with the count of dropped entries, `ShortcutFileError`, `from_bytes`, `load`, `to_bytes`, `save`, an empty migration chain) sharing the settings file's entry reader (`settings::read_shortcut_entries`), the golden file `tests/golden/shortcuts-v1/keyboard.orchestra-shortcuts` (and its line in `.gitattributes`); `Registry::layout`; `layout_to_entries`, `with_extension_added`; *Import…* and *Export…* in the shortcut editor (`KeyboardMessage::Import`, `Export`, `ImportAnswer`, `ExportReplace`, `Closed`; `KeyboardOutcome::Choose` and `Changed { report }`; `ShortcutEditor::file_chosen`), the demonstration's `ChooserOwner`; 15 messages in the six catalogues, glossary *import* and *export*; the guides' part *Taking your shortcuts with you*. Tests: `crates/io/tests/shortcuts_cases.rs` (4), a registry test, 4 more in `crates/app/tests/keyboard.rs`. The owner checked it by hand on 2026-11-25: it works. PR #102; SCALETTA v0.96; F2.12c done.

Step **F2.14a**, projects on a worker thread (`feature/f2-14a-project-worker`, 2026-11-27). The owner approved recommendations 1–8 of the analysis and **ADR-0054** as written (AR1–AR9). Written: `crates/app/src/project.rs` became `project/mod.rs` (`Job`, `JobAnswer`, `Step::Writing`/`Reading`, `ProjectEffect::Run`, `ProjectError::Stopped`, `ProjectFlow::finished`, `is_busy`, `close_waiting`, `OpenProject::save_job`/`saved_at`; `save_to` removed) and `project/worker.rs` (`ProjectWorker`: one thread, jobs in order, the waker after each answer, the job run here when no thread can start, `catch_unwind` turning a panic into `Stopped`, joined on drop); in `orchestra-ui` `WindowWaker` with `WindowApp::attach_waker` and `ShellEvent::Wake`, `src/widget/ui/busy.rs` (`Ui::begin_busy`, `end_busy`, `is_busy`: the chooser's empty layer, the wait pointer, the window node busy), `PointerShape::Wait`; the demonstration wired (`take_project_answers` in `advance`, `wait_for_project`, `set_project_worker`); the stopped job's dialog reuses existing texts (no new message). Found by the tests: after the busy layer went, the pointer kept the arrow over a field until it moved (`end_busy` finds the hovered widget again), and `Ui::dialogs` listed the busy layer. Measured: `Document::clone` 0.51 M (normal) and 2.24 M (heavy) instructions, far less than the `to_parts` estimate of the ADR, thanks to the copy-on-write chunks of ADR-0022 §7 (precision AP1). Tests: `crates/ui/tests/busy.rs` (6), a no-allocation test, `crates/app/tests/project_worker.rs` (12); `project.rs` and `files.rs` adapted; three injected bugs caught (the current revision recorded instead of the snapshot's, the waiting close forgotten, a stopped answer of the wrong kind accepted). `cargo xtask check` green (1202 tests). The owner approved precisions AP1–AP7 and checked the step by hand on 2026-11-27: everything works. The guides' part on saving says that opening and saving happen in the background. Valgrind in the sandbox needs `GUNGRAUN_ENVS=TMPDIR` for a plain `cargo bench`. A stale `.git/config.lock` of 2026-11-13 kept the branch's upstream from being recorded (the push itself works); left alone.

Step **F2.14b1**, the engine of automatic saving and recovery (`feature/f2-14b1-autosave-engine`, 2026-11-29). The owner approved the analysis's recommendations and the split of F2.14b. Written: in `orchestra-io`, `platform/state_dir.rs` (the recovery directory: `XDG_STATE_HOME`, `LOCALAPPDATA`, Application Support) and the public module `recovery` (`Session::start`/`close` with `session.lock` held by `File::try_lock`, `write_copy` and `remove_copy` with the safe write, `scan` returning `Found` most recent first with `adopt`/`discard`, `session_name` with our own `civil_from_days`; `description.rs`, the format `recovery.json` version 1, strict, with golden files `tests/golden/recovery-v1/`); the settings file's **version 2** (`AutosaveSettings`, `autosave` read leniently, the migration `v1_to_v2`, golden files `tests/golden/settings-v2/`, the version-1 ones read through the migration). In `orchestra-app`, `project/autosave.rs` (`Autosave`, the timer: started at the first change, postponed by 1 s during a gesture or a job, first failure only), `Job::Copy`/`Job::RemoveCopy` with `JobAnswer::Copied`/`CopyRemoved` and `CopyError`, `OpenProject::copy_job`, `ProjectFlow::take_put_away`; the demonstration (`attach_recovery`, `finish_recovery`, `take_autosave_failure`, `wait_for_jobs`, the timer in `advance` and `next_wakeup`) and `main.rs` (the session started before the window and closed at exit). Tests: `crates/io/tests/recovery_cases.rs` (8), `crates/app/tests/autosave.rs` (7), `crates/app/tests/recovery_crash.rs` (a child process killed for real), unit tests; six injected bugs caught. Benchmark `crates/app/benches/autosave.rs`: 0.51 M (normal) and 2.24 M (heavy) instructions on the interface's thread. `MuseScore` added to clippy's `doc-valid-idents`. **Found while testing:** restoring a file after an injected bug with `mv` kept its old modification time, so cargo kept the buggy build of `orchestra-io` in another crate's tests and the crash test failed under nextest for no reason in the code; `touch` the restored files (noted for future injections). Precisions AQ1–AQ7 of ADR-0054 approved by the owner on 2026-11-29; SCALETTA v1.09. Nothing visible to the user until F2.14b2.

Step **F2.14b2a**, the question at start-up after a crash (`feature/f2-14b2a-recovery-question`, 2026-11-30). The owner approved the split of F2.14b2 and the analysis's choices: B, the copy is opened where it is and moved under this session only once read (moving it first would put an unreadable copy where a normal exit removes it); C, a failed move leaves the project recovered and the copy where it was, written to the standard error at exit; D, a failed *Discard* says why. Written: `crates/app/src/recovery.rs` (`CopyAge::between`, rounded down, a clock set back counting as "just now"; `RecoveryOffer` with "changed after the copy" only when strictly later in whole seconds; `question_dialog`, `unreadable_dialog`, `discard_error_dialog`, formatted with a `Localizer` when shown since the age selects plural forms, which `Template`'s placeholders cannot); in `project/mod.rs` `OpenProject::recovered` (saved revision `None`: modified until saved), `ProjectFlow::recover`, `Step::Recovering`, `take_recovered`, `ProjectEffect::RecoveryFailed` with `RecoveryFailure`; in the demonstration `offer_recovery`, `show_offer` in the first `advance` (`next_wakeup` wakes at once), `recovery_answer`, `adopt_offer`, `take_recovery_problems`, `DemoMessage::Recovery`; `main.rs` `start_recovery` (scan, the most recent copy offered, the others released). Texts in six languages after `project-save-error-kept`; glossary entries `recover`, `discard`, `later`, `automatic_save` (sources `musescore-session`, `libreoffice-recovery`; KDE's catalogues could not be reached from the sandbox). Tests: `crates/app/tests/recovery.rs` (11) and two unit tests; three injected bugs caught (recovered project not modified, *Later* removing the copy, the copy not moved). `crates/app/examples/crash.rs` checked against a scratch `XDG_STATE_HOME` (copy written, session left unlocked). Scene `recovery-question`; the guides' subsection *If Orchestra closes unexpectedly* / *Se Orchestra si chiude inaspettatamente*. `handle_messages` grew past clippy's 100 lines: *Restore defaults* moved into `reset_options`. **Found while testing:** asserting the busy layer right after *Recover* is racy (the worker may answer first), so the test waits instead. Checked by hand by the owner on 2026-11-30 (`cargo run -p orchestra-app --example crash`, then the program): the question appears and the three answers work. SCALETTA v1.10 approved. Next: F2.14b2b.

Step **F2.14b2b**, the automatic save's dialogs and the Saving section (`feature/f2-14b2b-autosave-interface`, 2026-11-30). The owner approved points A–F of the analysis: A, the first failure's error with reasons of its own (the save's permission sentence speaks of "this file", which the user never chose); B, the notices open only when nothing holds the user (dialogs are a stack, and closing a question would close an error above it unread; a drag must not be cut off); C, one notice at start-up for no directory and for a session that cannot start, and no recovery offered then; D, the Saving section with the folder shown and no *Restore defaults*; E, the check by hand with `chmod` and an empty `HOME`; F, tests, texts, screenshots, guides, ADR precisions. Written: `crates/app/src/autosave_dialogs.rs`; `preferences/saving.rs` (in a scroll area after the ring test found the pane's need); the demonstration's `show_notices`, `calm`, `autosave_unavailable`, `show_recovery_folder` (for the screenshots), `Effect::Autosave` reaching the timer; `main.rs`'s `start_recovery`; `Ui::pointer_captured`, `Toggle::is_enabled`, `Slider::is_enabled`. Saving is the third section, so the tests and scenes reaching Playback and Keyboard by arrows were updated. Tests: `crates/app/tests/autosave_interface.rs` (6), unit tests in the two new modules and `preferences.rs`; six injected bugs caught (a notice over a dialog, during a captured pointer, during a gesture; the timer not told; the slider never disabled; the notice at every batch). **Found while testing:** under `cargo nextest` the worker can answer a copy in the very batch that sends it, so a test asserting "waiting" after that batch was racy (`tests/autosave.rs`, and the gesture case, now made with *About* open first). Checked by hand by the owner on 2026-11-30 (the Saving section, the notice with an empty `HOME`); the failure's check by hand moved to F2.21 (owner's option 2: nothing changes the project from the window yet). Precisions AS1–AS5 and SCALETTA v1.11 approved. Next: F2.15.

Step **F2.15**, closing Phase 2A (`feature/f2-15-phase-close`, 2026-11-30). The owner approved the analysis: A, the guides show every screenshot (until now all 19 pictures were grey placeholders, though the scenes existed): 18 replaced by `screenshot(...)` with a width below the page's for the 640-pixel scenes, the two unnamed ones (the File menu, the context menu) given the existing scenes `demo-menu-bar` and `demo-context-menu`, the picture of the notation and DAW views replaced by a sentence (it comes with those views), `screenshot-placeholder` removed from the template; B, the stale texts updated (the edition "Phase 0" → "Phase 2A", *Status of this guide*, the light and dark appearance and the shortcuts that "will" exist and now do) and a new section *Using Orchestra with the keyboard and a screen reader* (only Orca checked; Windows and macOS said not checked by hand); C, the owner's check of M2A; D, decision D18: the owner has a Windows PC (checks by hand there from M2A on) and will have a Mac later (CI only until then, a deadline before F6); E, the open items of Phase 2A registered in SCALETTA §8 with deadlines; F, the estimates of F2B and F3 recalculated from Phase 2A's real numbers (about 50 step pull requests, #55–#112, from 2026-11-09 to 2026-11-30, against 25–35 sessions estimated). The ROADMAP's summary now describes Phase 2A. PDFs checked page by page (21 pages in English, 22 in Italian). Checked by hand by the owner on Linux and on Windows on 2026-11-30: milestone M2A reached; SCALETTA v1.12 approved. **Found during the check:** the divider's focus ring touches the content beside it (on both systems, so not a platform matter); the fix is a small step of its own before F2.16.

Fix **the divider's focus ring** (`fix/splitter-focus-ring`, 2026-12-01), found by the owner while checking M2A on Linux and Windows: the ring touched the panes' content. `look::focus_ring` strokes outside the rectangle it is given, so the ring around the band fell two pixels into each pane. The owner chose option A: the ring inside the band, the band widened to `max(small gap, 6, 2 × focus width + 6)` (1 px of margin, the ring and 1 px of room on each side of the 2 px drag line, since a press gives the splitter the focus): 10 px with the built-in themes, 18 with the largest custom focus width (6), the same with and without the focus. The shape tokens moved from `Ui` into the widget tree (one copy), `LayoutCx::shape()` gives them to layout, and `Ui::set_theme` lays everything out again when the focus width changes. Tests: three new in `tests/scrolling.rs` (ring inside the band at rest and while dragged, both axes, a 6 px focus width widening the band at once), the band's numbers updated there, in `tests/pointer.rs` and in `crates/app/tests/demo.rs`; the old placement and a `set_theme` not laying out again, injected, were caught. `User-visible: no` (owner's choice). Found while running `cargo xtask check`: an unrelated, pre-existing failure (below).

Step **F2.15c**, the text field's word start at the end (`fix/f2-15c-field-word-start-end`, 2026-12-01). The owner approved the analysis: the widget is right, the test is wrong. Confirmed on the shrunk text before any change: the word segmenter starts a word at byte 66, inside the last grapheme (bytes 62–73, two regional indicators and a zero-width joiner, after a third regional indicator paired across an accent); no character starts at or after it, so the description (character indices) cannot list it, while the property test's oracle mapped it to the text's end (17 of 17 characters). Written: the oracle drops such starts; the failing seed kept in `crates/ui/tests/field_access.proptest-regressions`; a fixed case `a_word_starting_inside_the_last_character_is_not_listed` on `"🇹\u{301}🇹🇹\u{200d}"` (word start at byte 10, none described). Without the oracle's fix the seed fails again. No library code changed. `User-visible: no`.

Step **F2.16**, the engraving architecture (`feature/f2-16-engraving-adr`, 2026-12-03), in three stages like F1.06. Before starting the owner answered three questions: user-chosen engraving data lives in the document as a layer of its own (A), both a page view and a continuous view (B), the prototype inside this step (C). **Stage 1**, `spikes/engraving/ANALYSIS.md`: sources checked (Gourlay 1987 springs and rods, Hegazy–Gourlay 1987 optimal line breaking, Renz's 2002 thesis read from the PDF, LilyPond's `Constrained_breaking`, MuseScore's notes on incremental layout); questions Q1–Q8, all approved as recommended. **Stage 2**, the prototype `spikes/engraving`: cells (staff, bar) with context in/out and early cutoff, columns with Gourlay's springs and an O(log) space–force function, greedy / optimal / optimal-from-the-edited-system breaking, systems and continuous-view windows keyed by bar IDs, `Engraver::apply` driven by the real `ChangeSet`. An oracle test compares every incremental update with a fresh engraving, bit for bit; three injected bugs were each caught. Results (development machine, an N150): normal score, every edit ≤ 0.8 ms and a full engraving 2–4 ms; heavy score, one note 0.1 ms (continuous) or 2.5–4.6 ms (page view, mostly the bisection of the tail's breaking), a clef walking 499 bars 17–18 ms (≈ 12 ms engraving systems out of view), full engraving 70–107 ms, caches 107 MB (40-byte items stored twice); instruction counts in §13.8. The owner approved three new recommendations: lazy systems, compact items with one copy, re-breaking ≤ 1 ms as F2.20's target. **Stage 3**: ADR-0056 (EG1–EG13), Accepted by the owner as drafted; SCALETTA v1.19 (notes in F2.17–F2.21). Found on the way: inside the sandbox Valgrind needs `GUNGRAUN_ENVS=TMPDIR`; `.git/config.lock`, an empty read-only file of 2026-11-13, stops git from writing its configuration (pushes name the branch explicitly; left for the owner to delete). `User-visible: no`.

Step **F2.17a**, the SMuFL metadata of Bravura (`feature/f2-17a-smufl-metadata`, 2026-12-03). Briefing and analysis: the owner approved M1–M6 (metadata from Bravura's own release, our own list of names and code points checked against the font because SMuFL's `glyphnames.json` has no licence of its own, a table generated into Rust and checked by a test instead of parsing JSON at start-up, the table in `notation-layout`, F2.17 split into F2.17a and F2.17b, key signatures beyond seven accidentals with double sharps and flats) and chose the specimen scene for F2.17b (M7). Written: `assets/fonts/bravura/Bravura.json` (1.482, OFL, from the font's release); `orchestra_notation_layout::smufl` with `Glyph` (60 glyphs: clefs, time signature digits and signs, noteheads, the dot, flags, accidentals, rests, repeat signs), `Anchor` (17), `GlyphMetrics`, `EngravingDefaults` and the generated `table.rs`; `tests/smufl_table.rs` (generate with `serde_json` + `rustfmt`, compare; ignored `write_smufl_table`) and `tests/smufl_font.rs` (every code point's outline box equals the metadata's within 0.01 staff spaces; checked beforehand with fontTools: exact boxes identical, control-point boxes within 0.004). Both tests fail on an injected error (eighth flags swapped; a number edited in the table). `serde_json` and `orchestra-text` are development dependencies only: the program never parses JSON, and the library does not need `orchestra-text` yet; the owner approved this as a precision of ADR-0056 EG12, and SCALETTA v1.20 (F2.17 split, notes for F2.17b and for the C and cut-time signatures the model lacks). `User-visible: no`.

Step **F2.17b**, the primitives (`feature/f2-17b-primitives`, 2026-12-03). Analysis approved as recommended (P1–P7): items of 16 bytes (model ID, `i16` coordinates in 1/256 staff space, a length or glyph index, a kind whose thickness comes from Bravura's engraving defaults), y downwards from the top staff line, the bridge in `ui`, keys beyond seven with the doubles last (LilyPond's default; Wikipedia's "Key signature" confirms there is no standard), key signature positions by a rule (treble patterns moved by the clef, a low pattern for the tenor clef's sharps, the first candidate without ledger lines), stacked and centred time signatures with plus signs for additive meters, a specimen scene outside the guides. Written: `notation_layout::item` (`Item`, `ItemKind`, `Shape`), `notation_layout::primitive` (`staff`, `clef`, `key_signature`, `key_accidentals`, `key_positions`, `time_signature`, `barline`), `ui::record_items` (lines as rectangles, glyphs as one Bravura run with bounds from the SMuFL boxes), `app::specimen` and the scene `engraving-specimen`; `tests/primitives.rs` (16-byte item, treble/bass/alto/tenor positions, keys ±8 and ±14, time signatures, barlines). `notation-layout` now denies panicking indices like every library (sixth review): iterators and `get`, one `#[expect]` on the compile-time table builder. `clippy.toml` accepts "LilyPond" in docs; `docs/ARCHITECTURE.md` lists `invariant` and `text` for `notation-layout`. The owner checked the specimen by eye and approved it; SCALETTA v1.21 (notes in F2.18: the provisional key signature gap and clef/key/time spaces, the rarer clefs' key positions). `User-visible: no` (the specimen is not in the guides).

Step **F2.18a**, rules and cells (`feature/f2-18a-cells`, 2026-12-03). F2.18 split into a/b/c by the owner. Sources: LilyPond 2.24's documentation (spacing: `spacing-increment` 1.2, `shortest-duration-space` 2.0, reference duration chosen per bar; stems: lengths 3.5…6.0, `neutral-direction` down, stems extended to the middle line). Decisions S1–S10 approved as recommended, written as ADR-0056 "Engraving rules v0" R1–R9: Gourlay with a = 0.6 and s₀ = 2.4 (closes D14), the eighth as a fixed reference duration for the whole score, stems down on the middle line, beams by the beat grouping with half bars in 4/4, accidentals by the bar's state without courtesy accidentals, seconds and stacked accidentals in chords, rests and dots by the usual rules, written pitches by default. Written: `notation_layout::cell` (`Context`, `Column`, `BeamGroup`, `Cell`, `Options`, `context`, `engrave`): items per rhythmic column with x relative to the column, decisions on integer staff positions; `tests/cell.rs` (9 rules, three injected rule changes caught). SCALETTA v1.22: F2.18 split into a/b/c, D14 closed. `User-visible: no`.

Step **F2.18b1**, columns and a row of bars (`feature/f2-18b1-columns`, 2026-12-03). F2.18b split into b1 and b2 by the owner; decisions T1–T8 approved as recommended (rods per staff across springs, Haken–Blostein; the shortest duration sounding, held notes included; padding 0.3; the bar's prefix and deduced barlines; a demonstration document built in `app`; a row placed at the natural force without beams; tuning by eye; modules `column` and `line`). Written: `notation_layout::numeric::log2` (deterministic, tested against the platform's), `column` (`BarColumns`, `Spring`, `space`, width in O(log s)), `line` (`place`, `PrefixGaps`, `BarInput`, `PlacedBar`: prefix, cells at their columns, barline kinds from the form and the changes, whole-bar rests centred per staff), cells record their events' spans; `tests/columns.rs`; the scene `engraving-continuous`. The owner looked at it and found two problems: (1) stems of different thickness — the bridge drew lines as filled rectangles, snapped edge by edge; it now draws line commands, whose width ADR-0039 D7 rounds once (every stem and barline 2 device pixels, measured); (2) eighths without beams read as quarters — expected (F2.18c), but the owner chose option A: beams next, before F2.18b2, and the tuning of the provisional distances after them. `User-visible: no`.

Step **F2.18c1**, beams and tuning (`feature/f2-18c1-beams`, 2026-12-03). F2.18c split into c1 and c2 by the owner. Sources: Bravura's `beamThickness` 0.5 and `beamSpacing` 0.25; LilyPond 2.24's `beamed-lengths`, `beamlet-default-length` and `beamlet-max-length-proportion` (its slope search is not documented in rules). Decisions B1–B7 approved as recommended: the `Beam` item kind (still 16 bytes: the last free byte is the rise in 1/16 staff space; stems computed from the stored rise), the slope v0 (half the first-to-last interval, at most one space, horizontal when concave), heights by LilyPond's beamed lengths, secondary beams 0.75 apart, beamlets pointing back except on the first stem, beams drawn in the row placement where the stems' x are final, tuning by eye. Written: `notation_layout::beam`, `ItemKind::Beam`/`Shape::Beam`, `line` drawing beams, `ui::record_items` drawing them as anti-aliased parallelograms; `tests/beams.rs` (two of its cases first missed injected bugs and were strengthened until they failed as they should). The owner's look at the continuous view: stems poked past sloped beams (stems now end on the primary beam's centre line, inside it); spacing tuned in three rounds to s₀ 2.0, a 0.7, padding 0.45 (quarters closer, eighths and sixteenths a little wider; Gourlay's equal step per doubling noted as the limit, another formula possible later). The owner then set a requirement: the user must be able to make the spacing tighter or looser, globally, per bar and per passage. `User-visible: no`.

Step **F2.18c2**, measures (`feature/f2-18c2-measures`, 2026-12-03). Decisions M1–M4 approved as recommended. Written: `benches/layout.rs` (Gungraun: cells, columns, a row with beams, whole scores; the inputs returned so their drop is not measured — a first run counted it, 70 % of the heavy case, found in the Callgrind profile), `tests/memory.rs` (live heap per cell with `test-support`'s counter), `tests/golden.rs` and `tests/golden/row.txt` (a fixed four-bar document engraved to the placed row, one line per item, compared byte for byte on the three platforms; rewritten by an ignored test), the shared helper `tests/common/engrave.rs`. `cell::engrave` now shrinks its vectors (−250 bytes per cell). Results: a cell ≈ 27–31 thousand instructions, a column ≈ 150 thousand, a row of ten bars with beams ≈ 0.79 million, the normal score ≈ 41 million (≈ 41 ms), the heavy one ≈ 1.3 billion; memory ≈ 1.34–1.40 KB per cell (≈ 40 MB heavy: items 352 B, columns 365, spans 221, cell 176), above ADR-0056 EG9's 20–30 MB: the owner approved a provisional ceiling of 1 500 B per cell and the compaction of columns and spans in F2.18b2; SCALETTA v1.25. `User-visible: no`.

Step **F2.18b2a**, the engine (`feature/f2-18b2a-engine`, 2026-12-03). F2.18b2 split into a and b by the owner; decisions E1–E6 approved as recommended. Written: the compaction (`Column` 64 → 40 bytes without its shortest duration and with a `u32` item range, `Span { length, column }` 24 bytes instead of an `(offset, length)` pair; memory 1 148–1 203 bytes per cell, measured, ceiling lowered to 1 300, approved by the owner — 1 200 had been estimated, the normal score measured 1 203); `notation_layout::engraver` (`Engraver`, `Update`, `Plan`: cells and columns in ID-keyed maps, `apply` from the `ChangeSet` with the early cutoff, an index of drawn clef and key changes, a full rebuild when staves or options change); `tests/engine.rs` (a note: 1 cell and 1 column; a clef at bar 10 with another at 60: exactly 50 cells; a key change at bar 90: 100 cells; bars inserted and deleted; each with undo and redo, compared with a fresh engraving; three injected bugs caught, after two mutations that were themselves wrong were corrected); the app's continuous scene on the engine, its image identical bit for bit. SCALETTA v1.26. `User-visible: no`.

Step **F2.18b2b**, the oracle (`feature/f2-18b2b-oracle`, 2026-12-04). Begun in an earlier session that left the oracle uncommitted, with its first bug found but not fixed and no note here; finished in this one. Written: `tests/oracle.rs` (`proptest`, 64 cases of up to 19 steps by default, `PROPTEST_CASES` for more: events, clefs, keys in the middle of bars, an instrument's own key, initial key and clef, meters in both modes including additive ones and section groupings, one bar regrouped, pickups aligned at either end, free bars, bars inserted and deleted, undo and redo; a piano and a B♭ clarinet, written or concert pitch; fails if fewer than half of the commands are accepted: about 84 % are). Three bugs found and fixed after the owner chose how: (1) a 3/4 bar rewritten as 6/8 kept its old beams — the beat layout (length and `BeatCounting`, a new opaque reading of `core-time`'s meter map) is kept **once per bar** in the engine (owner's choice over a copy in each cell's context, which had measured 1 259 bytes per cell instead of 1 203) and compared bar by bar after a meter edit; (2) `SetInitial(Clef)` was not followed; (3) the early cutoff stopped on a change hidden by an override, or on a key change in the middle of a bar — each clef or key change now has a **reach** (up to the next change of its kind, plus that bar) inside which every context is compared (owner's choice over jumping to the next revealing point). ADR-0056 precisions C1 and C2. Each bug is also a fixed test in `tests/engine.rs` (a saved seed only replays while the generator stays the same); turning the reach off fails them and the oracle; 5 000 cases pass. `benches/layout.rs` gains `update` (2026-12-04, instructions: a note 0.13 M normal / 0.71 M heavy; a clef over 60 bars 11.4 M; a key change over the last 10 bars 5.9 M normal / 12.1 M heavy; 8/8 over 20 bars 7.9 M; columns dominate the big edits, see F2.23). SCALETTA v1.27, approved by the owner (notes in F2.23: a key change near the start of the heavy score estimated ≈ 1.4 s; in F2.19/F2.20: a key change in the middle of a bar is not drawn yet). `User-visible: no`.

Step **F2.19a1**, marks on chords (`feature/f2-19a1-chord-marks`, 2026-12-04). The owner split F2.19 (a1 marks and changes inside a bar, a2 grace notes and tuplets, b ties and slurs, c dynamics, hairpins, ottavas) and chose: every mark the model holds; Gould's placement; naturals only for a change to a key without accidentals; arpeggios as Bravura's segments with their outline turned in `ui` (ADR-0039 has no rotation); stem-side marks of beamed up stems moved by the row beyond the real beam. Written: 42 SMuFL glyphs and the `repeatOffset` anchor (code points found by outline boxes against `Bravura.json`; the generated table becomes a `static`), `ItemKind::GlyphUpwards`, `BracketHorizontal`/`BracketVertical`, `primitive::clef_change` and `key_change`, the module `cell::marks`, clef and key changes inside a bar in `cell`, `line::place` with `Options` (prefix naturals) and `clear_beam`, `beam::draw` returning the beam's outer edges, the turned outline in `ui::record_items`; the engine engraves a key change's bar again and, inside a key change's reach, the bars with a key change in their middle (found at once by the oracle, which now also changes marks). Found by eye on the screenshot: a staccato on a note on a line touched the notehead (adjacent space half covered): fixed to the first free space, tests added. `tests/marks.rs` (15), a full-score engine test, benchmarks on the full reference score; plain cells +2.9 % instructions after removing a per-cell allocation and adding an early exit (+4.5 % before); memory 1 226 / 1 168 bytes per cell. ADR-0056 R14–R19. SCALETTA v1.28, approved by the owner. `User-visible: no`.

Step **F2.19a2**, tuplets (`feature/f2-19a2-tuplets`, 2026-12-04). The owner split F2.19a2 into a2 (tuplets) and a3 (grace notes) and chose: the stems' side; `Auto` without a bracket under one beam; tuplets across a barline deferred to F2.19b (number alone until then); grace notes at 70 % with a "small" flag in the glyph item's free byte (for F2.19a3). Written: tuplet digits and colon (11 glyphs, code points checked by outline boxes), `cell::tuplets` (S1 groups: anchors, side, bracket, depth; nothing done or allocated without tuplets), `tuplet` (S4 drawing after the beams, clear of the staff's placed items, deepest first), `Item::bounds`, `Cell::empty` and `shrink` (extracted to keep `engrave` short). Found by tests: a bracket without a number was split in two; the number sat 0.37 instead of 0.4 from the beam (Bravura's digits dip below their baseline). Oracle: four tuplet ops, IDs tracked from the `ChangeSet`s, the starting document's last bar empty; about 200 notes enter tuplets in 5 000 cases. A fixed engine test changes a tuplet's look on the full score. Memory 1 250 / 1 192 bytes per cell (+24: the `tuplets` vector), 50 bytes under the ceiling. Instructions vs F2.19a1: cells ≤ +1.1 %, row +1.7 %. ADR-0056 R20–R22. `User-visible: no`.

Step **F2.19a2b**, the cell's compaction (`feature/f2-19a2b-compact-cell`, 2026-12-04). Approved as proposed, extended to all seven vectors of a cell (the step named the rarely used ones) and, told to the owner, to the three of each beam group. A private `Draft` with vectors; `Draft::finish` makes boxed slices (replacing `shrink_to_fit`); `Context::carried` too. Memory 1 250 → 1 157 bytes per cell normal, 1 192 → 1 105 heavy; the cell itself 200 → 144; ceiling 1 300 → 1 250. The first version cost +1 % instructions per cell (beam groups' vectors collected by doubling then reallocated): built at their exact size, +0.6 % remains. Golden, oracle and every test unchanged. SCALETTA v1.30, approved by the owner. `User-visible: no`.

Step **F2.19a3**, grace notes (`feature/f2-19a3-grace-notes`, 2026-12-04). The owner chose: stems always up; Bravura's slash glyph at the flag's anchors; the *Nachschlag* before the next note (right of the last at the bar's end); no marks on graces yet. Written: `SMALL_SCALE` (0.7), `Item::small_glyph` (the free byte), `ItemKind::SmallBeam`, `BeamGroup::small` and scaled beams in `beam::draw`, two glyph runs in `ui`, the glyph `graceNoteSlashStemUp`, the module `cell::grace` (a group drawn at x = 0, accidentals by the bar's state), `Extras` in `cell` (changes and graces in time order with the key and the accidental state; graces drawn before their column's events and placed after it, Before nearest, After beyond, then key and clef). Found by tests and profiles: the bookkeeping cost +5.9 % on plain cells (beyond the 5 % gate) — skipped for bars without extras, +0.2 %; the oracle found an F2.19a2 bug (a tuplet note in the next bar left this bar's bracket) — the engine now engraves the neighbours of a bar with tuplets, fixed test added. `tests/grace.rs` (5), oracle op 24 (about 1 700 graces in 5 000 cases). Memory unchanged (1 157 / 1 105). ADR-0056 R23–R26. SCALETTA v1.31, approved by the owner. `User-visible: no`.

Step **F2.19b1**, ties (`feature/f2-19b1-ties`, 2026-12-04). The owner split F2.19b (b1 ties, b2 slurs and the tuplet bracket across a barline) and chose: the curve's height from its length (one item per tie); the side opposite the stem, chords split; half ties at a row's end now; the EG3 index moved to F2.20. Written: `ItemKind::TieAbove`/`TieBelow`, `item::tie_height` (LilyPond's rule), `Shape::Tie` and its bounds, the crescent in `ui::record_items`, `TieStart` in the cell (`Cell::ties`), the module `tie` (targets found by note ID, half ties out and in, laissez vibrer), `PlacedBar::prefix_end` (found by eye: the incoming half tie started over the time signature). `tests/ties.rs` (6); the golden row gains its first tie. Memory 1 173 / 1 121 bytes per cell (+16); instructions within ±1.5 %. ADR-0056 R27–R29. SCALETTA v1.32, approved by the owner. `User-visible: no`.

Step **F2.19b2**, slurs (`feature/f2-19b2-slurs`, 2026-12-04). The owner chose: two items per slur (the curve and its peak); Gould's side (noteheads' side when stems agree, above when mixed) and ends (stem tip on the stem side); slurs and the tuplet bracket across barlines in one step. Written: `ItemKind::SlurAbove`/`SlurBelow`/`SlurPeak`, `Item::slur`, `ui::record_curves` and `record_curve` (shared by ties and slurs), the module `slur` (read once per row from the instruments; anchors from placed items by event and note ID; the height that clears each obstacle `d/(4u(1−u))`, ends moved out beyond 2.5), `TupletGroup::across` and `tuplet::draw_across` (one bracket per tuplet in a row, open at a row's end), `finish_row` in `line`. Found by eye: slur ends sat on the end notes' staccatos (an end now clears its note's glyphs). `tests/slurs.rs` (6, the clearance checked by mutation), two tuplet tests; `row` benchmark on the full score (slurs ≈ 7 % of 3.06 M). Memory unchanged. ADR-0056 R30–R32. SCALETTA v1.33, approved by the owner. `User-visible: no`.

Step **F2.19c1**, dynamics and hairpins (`feature/f2-19c1-dynamics`, 2026-12-05). The owner split F2.19c (c1 dynamics and hairpins, c2 ottava lines, which the model lacks) and approved D1–D10 as recommended: text waits for a step of score text (F2.19d, an italic face, ADR-0044's successor), always below the staff, chains on one line, provisional distances (1.0 from the staff, 0.5 padding, opening 1.0, gap 0.5), hairpin ends by Gould, two `HairpinLine` items per bar crossed, half open at a row's break, drawn through a whole row. D6 changed with the owner's ok during the step: Bravura has an `opticalCenter` anchor for every dynamic (the analysis wrongly said SMuFL gives none), so a dynamic's optical centre sits on its noteheads. Written: 30 dynamic glyphs and the `opticalCenter` anchor in the SMuFL table (the table's array size bootstrapped by hand to regenerate it), `ItemKind::HairpinLine` and `Item::hairpin_line` (drawn as `Shape::Beam`, no new `ui` code), the module `dynamics` (`Spot`, `Row::heads`/`by_time`, chains by union–find, `staff_ink` in one pass with `nearest_staff`, `slur_ink` from a slur's curve, `hairpin_lines`), `line::bar_start` and `staff_lines` (to keep `place` under clippy's 100 lines), `column::whole_notes` made crate-visible. Found: a diminuendo started closed (test); a hairpin ending on a bar's first note crossed the barline to reach its dynamic (by eye: the barline rule now comes first, LilyPond's `to-barline`); the first `staff_ink` read every staff's items for each staff with dynamics, 7.8 M instead of 3.1 M instructions on the full score's row (now one pass: 3.56 M, +16 %). `tests/dynamics.rs` (10, six mutations caught), two unit tests; the oracle gains op 25 and compares placed rows of three bars (2 000 cases in release: 12 571 of 14 413 accepted, no difference). The continuous screenshot: staves 12 staff spaces apart, p < f, a diminuendo to mp, a crescendo across the strips to ff, mf, fp, a diminuendo to *niente*. ADR-0056 R33–R36. **Not done (D10):** slurs cannot be found by binary search per row, because `Instrument::slurs` is sorted by ID (ADR-0024 §7), not by position; options for the owner: an index by position in the model, an index in the engine with F2.20's S4 cache (EG3), or a note in F2.23; the owner chose the engine's index with F2.20. SCALETTA v1.34, approved by the owner. **Bench gate (owner's option 2: reduce the cost):** the CI's gate (ADR-0017, 5 %) stopped the first version at +16 % on the full score's `row`. Reduced: the dynamics read only the bars their objects reach, sort items by kind, cache the staff band (`Band`) and move boxes instead of items; and the slurs' `staff_items`, which moved every item of every staff (two roundings each) before keeping its own staff's and scanned every staff per item, now sorts bar-local with `nearest_staff` first. Rows of the full score identical item for item (18 392 items, 648 slur items); `row` on the full score 3.06 → 2.12 M (−31 %, dynamics included). `User-visible: no`.

Step **F2.19c2a**, ottava lines in the model (`feature/f2-19c2a-ottava-model`, 2026-12-06). The owner split F2.19c2 into c2a (model, commands, file) and c2b (engraving) and approved O1–O8 as recommended. Raised before starting: the SCALETTA entry's "effect on playback" contradicted ADR-0024 C1 (pitches are stored as they sound, ottavas are display only); C1 kept, confirmed by the owner. Written: `crates/core-model/src/ottava.rs` (`Ottava`, `OttavaKind` with `octaves()`), `OttavaId`, `Instrument::ottavas()` (one list per instrument sorted by (start, ID), the staff naming the instrument), `DocumentBuilder::add_ottava`, `TrackParts::ottavas`, `Object::Ottava`/`ObjectRef::Ottava` in the edits (forwards check, busy bars), `MarkSpec::Ottava` for AddMark/ChangeMark/RemoveMark, rule 6b in `validate` and in the local check (`Violation::OttavaNotForward`, `OttavaOverlap`; `DocumentError::OttavaNotForward`), bar deletion clipping, insertion anchoring at the exclusive end (Y8), rewrite moving; `OttavaReach` and `ChangeSet::ottavas_changed()` (old and new passages, read from the object). `orchestra-io`: format version 2, `TrackV2` with `ottavas`, `OttavaV2` (kinds `"8va"`…`"22mb"`), `v1 → v2` (version number only), the golden test walking every version (`GOLDEN`), `tests/golden/v2/` with `ottavas` and `everything` (the version-1 `everything` is `build(false)`, same IDs), reviewed by eye. Tests: `src/ottava_tests.rs` (5; two injected bugs caught), the rich document holds an 8vb, the commands' property test gains op 23 (3 000 cases once by hand), `crates/playback/tests/ottava_cases.rs` (2: 24 random scores, every command, undo and redo leave the performance identical; the incremental update changes nothing), `tests/project_cases.rs` reading lines strictly (unknown sign, missing staff, backwards, overlap, wrong track → `NotCanonical`, touching accepted), the newer-format test made version-independent. Benchmark `add_ottava` (≈ 7 800 instructions per command on the heavy score; `add_dynamic` +1.6–1.9 % against the previous local run). ADR-0024 §14, ADR-0026 §13, ADR-0029 precision "version 2". Documentation section *Ottava lines* / *Linee d'ottava* and the project file's version 2. Found by `cargo xtask check`: the six fingerprints of the reference scores (ADR-0031 §7) changed with the file's version byte only (same lengths; with the byte set back to `1` the old hashes come back exactly), updated in a commit of their own with the reason written beside them. `User-visible: no` (no command in the interface yet).

Step **F2.19c2b**, ottava lines engraved (`feature/f2-19c2b-ottava-engraving`, 2026-12-06). The owner approved P1–P9 as recommended. Written: eleven octave glyphs in the SMuFL table (bootstrapped, regenerated, code points checked against the font); `ItemKind::OttavaDash` and `OttavaHook` (plain lines, octave line thickness, no `ui` change); in the cell `ottava_stretches`/`ottava_at`/`octaves_down`, the octaves subtracted where the shown pitch is chosen (grace notes, accidental state by written pitch); `src/ottava.rs` drawing the line last in the row (sign at the first notehead, graces included, dashes to the last notehead, hook, "(8)" after a row break, one height clear of the staff's ink and of the dynamics); `dynamics::Row::new` and `heads_with` shared; the engine's `mark_ottavas` from `ottavas_changed`. Found by eye on the continuous view: the sign started at the main note, right of its graces. Tests: `tests/ottavas.rs` (12; four mutations caught), the oracle's op 26 (2 000 cases by hand; removing the engine's handling fails at once). Benchmarks against `main`: cells +0.37–0.44 %, row −0.25 to −2.5 %, nothing else beyond 0.5 %. Continuous screenshot: an 8va over the violin across the strips, an 8vb under the cello. ADR-0056 R37–R40. Documentation section *Ottava lines* / *Le linee d'ottava*. `User-visible: no`.

Step **F2.19d1**, the score's words (`feature/f2-19d1-score-text`, 2026-12-06). The owner split F2.19d (d1 words, d2 expressions) and approved T1–T7 as recommended, then **ADR-0057** (Accepted; it replaces ADR-0044 TX3's list of faces). Researched: Academico has no official public source, Edwin's license is reported both as OFL and AGPL (to be verified), so Source Serif 4 Italic, already vetted. Written: `FaceId::SourceSerifItalic` (sixth face); `notation-layout` depends on `orchestra-text`; `src/text.rs` (`Words`, `TEXT_EM` 2.2, `TEXT_ASCENT` 0.88 and `TEXT_DESCENT` 0.25 measured against the font, `CRESC`, `DIM`); `ItemKind::TextGlyph` (glyph ID in `extent`, advance in `rise`) and `HairpinDash`; `dynamics.rs` with `Piece` (Bravura symbol or text glyph), `pieces_of`, `LazyWords`, `text_hairpin`; `line::place(doc, &mut words, (staves, tops), …)` with every caller updated (first with `&Faces` and a shaper per row: the benchmark gate stopped it at +21 % on the full score's row; owner's option A, `Words` kept by the caller with a cache of shaped words, a precision of ADR-0057 ST2); `ui::score::record_text`. Tests: `tests/text.rs` (2), three new in `tests/dynamics.rs` replacing "text waits for a face"; two mutations caught; `tests/text.rs` gains the cache test. Benchmarks against `main`: the full score's `row` +10.3 % (two objects drawn that were skipped before, their staves' ink read; words cached), accepted by the owner with `Bench-regression: accepted` (ADR-0017 §6), a faster dynamics ink reading noted for F2.23; everything else within 0.6 %. Screenshot: "dolce", "subito p", a *cresc.* across the strips. ADR-0056 R41–R43. Two private-item doc links fixed (`ROW_GAP`). `User-visible: no`.

Step **F2.19d2**, expressions (`feature/f2-19d2-expressions`, 2026-12-06). The analysis compared A (a new "staff text" object with a kind, commands, file version 3), B (expressions are free-text dynamics, as in Dorico) and C (postpone); the owner chose B, then approved ADR-0024 §15: *dolce*, *espress.*, "p dolce" are `DynamicMark::Other`, without a level when they do not change the loudness; playing-technique texts (*pizz.*, *arco*) come with their playback. No code change: `tests/dynamics.rs` gains `expressions_are_free_text_dynamics` ("espress." from the notehead, "p dolce" with the p centred), `crates/playback/tests/loudness_cases.rs` gains `expressions_keep_or_set_the_level`. Documentation paragraph *Expressions* / *Espressioni*. `User-visible: no`.

Step **F2.20a2a2**, the vertical spacing of a row (`feature/f2-20a2a2-staff-distance`, 2026-12-07). Owner's D1–D4 (from F2.20a2) and E1–E4 as recommended: E1 brace = Bravura's `brace` glyph scaled, a new item kind; E2 a thin line at the row's start through every staff; E3 a piano's dynamics centred between its staves, the gap grows if they do not fit; E4 stacked strips 4 staff spaces below the previous ink. Written: `smufl` gains `Brace` (U+E000, table regenerated); `item.rs` `ItemKind::Brace`, `Shape::Brace`, `Item::brace`, `Item::brace_scale`; `orchestra-ui` draws the brace outline (`score.rs`, `Upright`); new `vertical.rs` (`gaps` with kept `Between` profiles, `profile`, `join`, `tops`, constants `MIN_BETWEEN_INSTRUMENTS` 6, `MIN_INSIDE_INSTRUMENT` 5, `INK_MARGIN` 1.5, `STEP` 0.25, `BRACE_GAP` 0.25); `line.rs` `PlacedRow` (Deref to the bars, `ink_extent`), `joined_staves`, `space_staves`; `dynamics.rs` `Deferred`, `draw_between`, `chains`, `Object.bottom`; the continuous scene adds a piano, uses `staff_tops`, `STRIP_GAP`, height 700. ADR-0056 R51–R54. Tests: new `tests/vertical.rs` (7; two injected bugs caught), `tests/staves.rs` skips the start line, `tests/smufl_font.rs` allows the brace 0.02 (its control points lie 0.012 beyond the ink, checked with fontTools). Found on the way: the oracle's new seed showed `Engraver::walk` stopping before the bar after a deleted bar (a tie into the deleted bar removed, the bar before engraved again, early cutoff there); it reproduced on `main`; fixed with `walk_from`, the seed kept in `oracle.proptest-regressions`. Benchmarks against `main`: row normal 884 k → 1.49 M instructions (+68 %), row full score 1.39 M → 1.76 M (+26 %), the rest within 0.1 %; accepted by the owner (option A, trailer `Bench-regression: accepted`), per-cell profiles (option B) postponed to F2.20a3. `User-visible: no`.

Step **F2.20a2b1**, instrument groups in the document (`feature/f2-20a2b1-groups`, 2026-12-08, stacked on PR #157). Owner's G1–G4, G6 as recommended. Written: `core-model` `group.rs` (`Group`, `GroupKind`, `GroupSpec`, commands `add_group`, `change_group`, `remove_group` with the cascade of the sub-brackets), `GroupId`, `Object::Group`/`ObjectRef::Group` (the edit checks only the tracks' existence, sorted by ID), `ChangeSet::groups_changed` (the struct's four bools under `#[expect(clippy::struct_excessive_bools)]`), rule 14 `Document::check_groups` (spans sorted, neighbours for overlaps, binary search for the enclosing bracket; run by `check_objects` whenever a group changed), violations `GroupTracksReversed`, `GroupOverlap`, `SubBracketOutside`, builder `add_group`, `DocumentParts::groups` replayed after the form; `io` `FORMAT_VERSION` 3, `DocumentV3`, `GroupV3`, codec `GroupLevelName`/`BarlinesName` (file-only enums), `group_to_file`/`group_from_file` (bracket without barlines or sub-bracket with them refused), migration `v2_to_v3`; tests `group_tests.rs` (7), property `op` 24, `project_cases::groups_are_read_strictly`, golden v3 (`groups`, `everything`; `everything::build(version)`), `project_cases` ottava IDs moved to 100 (the groups take 97–99); `test-scores` `CHAMBER_GROUPS`, `ORCHESTRA_GROUPS`, fingerprints (full and plain) updated with the check written beside them, coverage asks for a bracket and a sub-bracket. ADR-0058 (Accepted 2026-12-08), ADR-0026 §14, ADR-0029 version 3. `User-visible: no`.

Step **F2.20a2b2**, instrument groups drawn (`feature/f2-20a2b2-groups-drawn`, 2026-12-08). Owner's G5 = A, H1–H4 as recommended. Written: `smufl` `BracketTop`, `BracketBottom` (U+E003/E004, table regenerated); `item.rs` line kinds `Bracket` (0.5), `SubBracket`, `SubBracketHook` (0.16), no change in `ui` (drawn as lines); `vertical.rs` `Links` (`instrument`, `barlines`, `groups`), `Span`, `join` draws brackets (`draw_bracket`, hooks as glyphs), sub-brackets (`draw_sub_bracket`, square hooks to the start line), a grouped brace left of the outermost column, constants `BRACKET_GAP`, `SUB_BRACKET_GAP` 0.25; the start line now crosses the last staff; `line.rs` `links` replaces `joined_staves` (one hash map of staves to track positions); engraver table row for groups (nothing in S1/S2); continuous scene: bracket over violin..piano, sub-bracket over violin..cello. Tests: `tests/vertical.rs` +6 (two injected bugs caught). ADR-0056 R55–R57. `User-visible: no`.

Step **F2.20a3b**, forced breaks (`feature/f2-20a3b-breaks`, 2026-12-09). B1–B10 approved as recommended. Written: `core-model` (`breaks.rs`: `SystemBreak`, `BreakKind`, `set_break`, `remove_breaks_on`, `check_breaks`; `BreakId`; `Object::Break`/`ObjectRef::Break`; `Document::breaks`, `break_at`; `DocumentBuilder::add_break`; `DocumentParts::breaks`; rule 15 `BreakOnFirstBar`, `TwoBreaksOnBar`; `ChangeSet::breaks_changed`; `DeleteBars` and the meter rewrite drop the breaks of their bars; `RemoveBars` refuses bars carrying one); `io` (`FORMAT_VERSION` 4, `FileV4`, `LayoutV4`, `BreakV4`, `BreakKindName`, `v3_to_v4`, golden `v4/breaks` and `v4/everything`, `breaks_are_read_strictly`); `notation-layout` (`Breaker` forced positions, `segment_end`, `System::starts_page`, page stacking, `Touched` ignores breaks; tests `forced_breaks_are_fixed_points`, `breaks_set_moved_and_removed_follow_a_fresh_breaking`; oracle op 27; bench `rebreaking/break_heavy` 32 K); `playback` `tests/break_cases.rs`; `test-scores` breaks in the full score, fingerprints; `app` demo break before bar 9. ADR-0059 Accepted. `User-visible: no`.

Step **F2.20a3a**, systems and pages (`feature/f2-20a3a-systems`, 2026-12-09). F2.20a3 split by the owner into a3a and a3b; P1–P9 approved as recommended. Written: `breaking.rs` (`Breaker`, `BreakSetting`, `System`, `Fit`, `BreakUpdate`; `solve` by Newton from the right with `BarColumns::stretch_below`/`stretch_total`/`last_threshold`; costs `SYSTEM_PENALTY` 0.1, `COMPRESS_WEIGHT` 2, `OVERFULL_COST`, `RIGID_COST`, `LAST_FILL` 0.5; entries from the end with counts, `valid_from`, `fit_of`, `path_from`, `reoptimise`; an index of clef and key marks for removed ones); `page.rs` (`PageGeometry`, `Margins`, `PageView`, `PlacedSystem`, `Page`, `PageUpdate`; `SYSTEM_GAP` 4, `PAGE_FILL` 0.6; `Touched`); `line.rs` (`place_row`, `RowSetting`, `BarMetrics`, `bar_metrics`, `close_at_break`, `changes_at_start`, the time signature only at bar 0 and changes); `engraver.rs` (`Update::changed_at`, `widths_changed`; tuplet neighbours of inserted or removed bars engraved again, found by the oracle, already on `main`); `app` scene `engraving-pages`. Tests: `tests/systems.rs` (8), the oracle with a page view (6 000 cases green). Benchmarks: `breaking` (normal 2.8 M, heavy 73 M), `rebreaking` (one note: normal 0.05 M, heavy 0.15 M), `pages` (normal 23 M). ADR-0056 R58–R63. `User-visible: no`.

Step **F2.20a2a1**, staff coordinates in a row (`feature/f2-20a2a-staff-spacing`, 2026-12-07). The owner split F2.20a2 into a2a (distances, D1–D4 as recommended: a profile by columns, minimums 6 between instruments, 5 in a piano and 1.5 between inks, one distance per row, barlines only through an instrument's staves) and a2b (instrument groups); reading `line.rs` showed that item y measured from the first staff overflows `i16` (±128 staff spaces) past about a dozen spaced staves (the heavy score has 30) and that one list per bar loses each item's staff, which slurs, dynamics, ottavas and tuplets across barlines guessed by height (`nearest_staff`, `Band`). Owner's option A, a2a split into a2a1/a2a2: `PlacedBar::staves: Vec<Vec<Item>>` (one list per staff, its own coordinates), `staff()`, `staff_mut()`, `items()`; `place` takes the staves alone; `tie::Placed` and `tuplet::Part` carry their staff; `slur::staff_items`, the dynamics' and ottavas' `staff_ink` read one staff's list (`nearest_staff` and `Band` removed with their two unit tests); the prefix, barline (`close_bar`, one per staff) and staff lines go into each staff's list. The continuous scene adds `STAFF_TOPS` when drawing; its barlines no longer join violin and cello (D4). ADR-0056 R49–R50. Tests: `tests/staves.rs` (4: same music same items, a barline and five lines per staff, tie/slur/dynamic/ottava in their staff's list, forty staves keep every y small); two injected bugs (ties or dynamics into the first staff) caught; the golden test unchanged. Benchmarks against `main` (instructions): row normal +4.1 %, row full score −40.7 %, full engraving and updates within 0.1 %. `User-visible: no`.

Step **F2.20a1**, several voices on one staff (`feature/f2-20a1-voices`, 2026-12-07). The owner split F2.20 into a1–a4 (SCALETTA v1.39) and approved V1–V7 as recommended: voiced per bar when two or more voices have non-grace events on the staff; stems up/down by the voices' order in the instrument, no reach for the middle line; rests moved 2 spaces then clear of the other voice, ledger lines for whole and half rests outside the staff, whole-bar rests merged when every voice rests; noteheads of a shared column placed down-stem first (`shifts`, with a no-allocation path for two opposite chords, `place_chords`), a second or crossing moving the up-stem voice right, unisons of the same notehead shared; accidentals stacked together, dots in one column (below the line for a down-stem voice); ties and every mark on the stem side (`marks::stem_side_voiced`, four fermata-below glyphs added to the SMuFL table, `line::clear_beam` in both directions). Written: in `cell.rs` `shared_voices`, `voice_up`, the loop by columns with `Walk` (`one`, `shared`, `stems_and_marks`, `shared_rests`), `Member`, `heads_extent`, `collides`, `shares_unison`, `rest_shift`, `dot_positions`, `draw_dots` for several chords, `draw_shared_dots`; `ChordSetting` gains `voiced` and `dx`. **Found by the tests:** `merge_half_bars` compared each group with the last of all groups, so with two voices the half-bar beams of 4/4 never merged; it now compares with the last group of the same voice. Tests: `tests/voices.rs` (23); five injected bugs caught (no shift, no shared unison, rests not moved on, lower dots above, ties not voiced); the oracle gains a second clarinet voice in every other bar (2 000 cases in release pass). The continuous screenshot shows a second violin voice in bars 6 and 10. ADR-0056 R44–R48. Benchmarks: the first version measured cells +16 % against `main`; reduced (a dot vector for every chord, four vectors per shared column, `place_chords` without allocating for two opposite chords) to +8.7 %, of which the loop by columns about 7 % (the chord's helpers no longer inlined; `#[inline(always)]` gained only 1.6 % and was dropped, clippy's `inline_always`). The owner chose option B (look further): a line-by-line profile against the base found two older costs, every note transposed by a unison (about 13 % of the cells) and every event's end added for the ties (about 4 %); both now skipped, with the marks of a chord without any. Final, against `main` (instructions): cells −11 %, full engraving −7 %, updates −0.4 to −6.6 %, rows and columns within 0.5 %. **Found on the way:** `cargo deny` now fails on two new advisories of `serde_json` 1.0.154 (RUSTSEC-2026-0649, -0650; a dev and build dependency through Gungraun and our io); 1.0.157 fixes them (PR #154; the owner ran `cargo update` and `cargo fetch`, since the sandbox cannot write the cargo cache). `User-visible: no`.

Step **F2.13**, the language at runtime (`feature/f2-13-runtime-language`, 2026-11-27). The owner approved recommendations 1–8 of the analysis and **ADR-0053**: the views are built again from the model and the settings rather than every widget keeping its message keys (rejected: 3–4 sessions through all of `orchestra-ui`, and a second way to get a text), the rule that every future view can be rebuilt from the model, the settings and a small view state; `sys-locale` 0.3.2 (checked on crates.io the same day: the latest, of 2024-11, no dependency on the three systems, its source read before adoption: `LANGUAGE` first on Linux) behind `LanguageSource`; the matching rule in `orchestra-i18n`. Found while writing: our title bar owns a second root (the window's frame), so the menu bar is renamed in place instead of being removed and added; `close_dialog` gives the focus back to where it was, so the Preferences close before the content goes. Valgrind needs `GUNGRAUN_ENV_CLEAR=no` (or a run outside the sandbox) for a plain `cargo bench`. Not followed while running (LR4): a change of the system's language; on Linux the environment cannot change anyway.

| Step | What | Status |
|---|---|---|
| 1 | Environment check (CachyOS, Rust, tools) | ✅ |
| 2 | Project name: **Orchestra** | ✅ |
| 3 | Toolchain & system packages (`github-cli`, `cargo-deny`, `cargo-nextest`; Rust 1.99.1) | ✅ |
| 4 | Sandbox: network allowlist; `git push/fetch/pull/ls-remote`, `gh`, `cargo fetch` excluded | ✅ |
| 5 | GitHub repo `HumusAudio/orchestra`, `main` pushed first and protected by a ruleset | ✅ |
| 6 | Workspace skeleton, lints, `deny.toml`, `.gitattributes`, ARCHITECTURE, native-deps | ✅ |
| 7 | CLAUDE.md, ROADMAP, ADR 0001–0013 | ✅ |
| 8 | Hooks: rustfmt (PostToolUse), docs check (UserPromptSubmit + Stop, turn-scoped), commit-msg | ✅ |
| 9 | i18n: Fluent catalogs ×6, glossary (45 researched terms), parity tests | ✅ |
| 10 | Docs: DOCUMENTAZIONE/DOCUMENTATION, Typst guides + template, OFL fonts, `cargo xtask` | ✅ |
| 11 | Every automation verified for real (found and fixed a flaw in the Stop hook) | ✅ |
| 12 | CI on Linux/Windows/macOS + guide PDFs as artifacts | ✅ (all `main` runs green on the 3 OS; weekly run since 2026-10-30) |
| 13 | Spikes → ADR-0012 *no GUI toolkit* and ADR-0011 *own plugin host layer*, both Accepted | ✅ |
| 14 | Closing: docs, roadmap, PR, green CI, merge | ✅ merged (PR #1) |

## Next phases

Summary only; the detailed plan (steps, estimates, acceptance criteria) is `SCALETTA.md`.

1. **Phase 1 — `core-time` and `core-model` (done, 2026-11-08, milestone M1):** rational time
   type with overflow policy, tempo and meter maps with O(log n) lookup, conversions to
   seconds/samples/frames (benchmarks: first `cargo xtask bench`); the document model with two-layer notes (ADR-0004), form (repeats,
   voltas, jumps), commands and unified undo/redo; concrete project file format with version 1
   and its first golden file (ADR-0010); MIDI file export of the performed events (SCALETTA
   F1.18, approved 2026-10-30) so the owner can listen to the model before the audio engine.
2. **Phase 2 — UI foundation and basic notation** (SCALETTA: F2A UI foundation first, then F2B
   notation; order confirmed by the owner 2026-10-30): because ADR-0012 chose no toolkit, this phase
   starts with our own UI layer, and that starts with the **theme system** of ADR-0014 (semantic
   colour tokens, light and dark themes, WCAG contrast test, system light/dark detection): window + input (winit), renderer (tiny-skia, then a measured GPU
   path with wgpu/vello), text shaping and glyph cache, widgets with **AccessKit nodes from day
   one**, focus, text fields with IME, menus (our menu bar on Linux/Windows, muda on macOS),
   native dialogs (rfd), headless rendering → `cargo xtask screenshots` (done, F2.05). Then incremental
   engraving of single- and multi-voice staves with Bravura, and the notation view.
3. **Phase 3 — audio engine and timeline:** null/offline backend, real device backends behind
   traits, the reference project and its benchmarks, the unrolled DAW timeline.
4. **Phase 4 — plugin hosting (ADR-0011):** our own hosts on `clap-sys`, `vst3`, `lilv-sys`
   (+ AU via objc2), one bridge process per plugin, out-of-process scanning, shared-memory audio
   with RT signalling and bounded waits, editors in separate windows owned by the bridge.
5. **Phase 5 — video:** video tracks with proxies on the shared timeline.

**Fix of the meter rewrite after a free bar** (2026-11-06, PR #24, merged the same day, from
`main`, while F1.15b was in progress on its own branch): the command property test of F1.15b
found that a `ChangeMeter` in `Rewrite` mode whose region ends at a free bar let the new meter reach
the bars after the free bar, which kept their old music (overfull bars, and a tie pointing
backwards). The owner chose **R12** (ADR-0026 §11): the old meter is set again after the free bars.
Implemented in `rewrite.rs` (`meter_after_free_bars`, step 8), two cases in
`meter_command_tests.rs`, the seed in the proptest regressions; the property test passed 4 000
cases in release.

**CI rule changed (2026-11-06, ADR-0030 Accepted, branch `chore/ci-macos-non-bloccante`):**
GitHub's macOS runners were often unavailable (11 of the last 30 macOS jobs never got a runner),
which stopped every finished pull request. macOS no longer blocks merges when it is only waiting
for a runner (a macOS job that ran and failed still blocks); after a merge, the macOS job of
`main` is followed until green, and a step is complete only then. The owner removes
`check (macos-latest)` from the required checks of the `main` ruleset.

## Open decisions and open items

The items settled during Phase 2 were removed on 2027-01-01 (F2.24b): the log and the ADRs tell how.

- **The window's layout is not saved (found by the fourth codebase review, 2026-12-01):** the
  splitter's documentation promised its share would be saved with the settings in F2.12; it is
  not, and `Splitter::set_fraction` has no caller. To decide with the real views of F2.21 what
  the window's layout keeps (which panes, their sizes) and where it is saved.

- **Clickable links (F2.12a3b, 2026-11-24): open, for a later step.** The About dialog writes the
  source repository's address as plain text (owner's choice 2). A clickable link needs a link
  widget and a way to open the system's browser on the three platforms (a dependency such as
  `open`, to evaluate for size, licence and portal support on Linux). Also the commit hash in the
  version, with packaging (F6).
- **Text field limits (ADR-0047, 2026-11-13):** one line only; left to right; words of complex
  scripts without dictionaries; no Linux primary selection (postponed by the owner); on GNOME the
  clipboard goes through XWayland (no data-control in Mutter: if users meet problems, the
  `smithay-clipboard` variant replaces it behind the same trait); what was copied is lost at exit
  without a clipboard manager. The IME's double-insertion rule is decided in F2.10c by tests by
  hand.
- **Shortened texts (F2.09f, 2026-11-15):** a text drawn with an ellipsis cannot be read whole
  on screen (assistive technologies do get it whole): a tooltip is the usual answer and no such
  widget exists yet; the controls already answer `is_elided()`. Limits: left to right only; no
  cut in the middle (file paths); a text field's placeholder is clipped, not shortened.

- **Repeats after a jump, in documents with several movements (seen in F1.16b, owner asked to
  record it on 2026-11-07):** after a jump with `RepeatsAfterJump::Skip` (the default), the
  unrolling skips **every** later repeat to the end of the document, even after the coda
  (`crates/playback/src/unroll.rs`: `skip_repeats` is never reset; ADR-0025 §8 "every section is
  played once"). That is right for one piece. With several movements in one document (a suite or
  a concert in the DAW view) it may not be: a possible rule is that repeats play again once the
  jump's path ends, for example at the coda. **To remember:** the model already lets the user ask
  for the repeats to be **played again after a jump** (`RepeatsAfterJump::Play`, ADR-0025 F4); the
  full preset uses it. Revisit with a new ADR when multi-movement documents arrive (no change
  now).
- **GNOME, never tried on a real machine** (D24, before the public alpha): the title bar we draw, the portals,
  and that its light style is reported as 0 (ADR-0038 S4).
- **The window on macOS (ADR-0040 W9):** compiled and tested by CI, never looked at by anyone until the
  owner has a Mac (D23). Windows is checked by hand at every milestone.
- **Whole frames with shadows (F2.04a):** a whole 960 × 600 frame of the demonstration costs about
  16 ms, mostly the panel's shadow: fine for resizing; to watch when real popups and panels arrive.
- **Pixel tolerance across platforms (ADR-0039 D10):** the drawing tests use exact probes on
  snapped pixels and a tolerance of one unit only where anti-aliasing is involved; CI on the three
  platforms tells whether `tiny-skia`'s SIMD gives the same pixels on ARM (macOS).
- **zbus 6 (ADR-0038 S7, S8):** check at every update of the dependencies; when AccessKit moves to zbus 6, move with it in the same step and
  remove the three RustSec ignores and the `syn` 2 skip from `deny.toml`.
- **Tolerance threshold default** (ADR-0028, D09 closed): 1/32 note; still to validate with users
  once the DAW view exists.
- **From F1.14b, to keep in mind:** the interface (F3) must expose `MoveMode::PerformanceOnly` (a
  command, a modifier while dragging) and offer it when a written move is refused; the DAW side
  computes the onset from the note's **current** written start, without what arpeggios and
  acciaccaturas add. Pass-offset tables are sorted vectors: fine while per-pass edits are rare, to
  measure if a recording ever fills them; the file format (F1.15) must save the tolerance settings
  and the tables. Velocity from the DAW: default performance only, the choice that reaches the
  written dynamics comes with the velocity editor (F3), intonation offsets with D22 (after F3.04).
- **REMIND THE OWNER (asked on 2026-11-05):** every time and level of ADR-0027 §14 (accent
  attacks, the hold and the settling times of accents, *sf*-like marks, *fp* and *pf*) is a
  provisional value to be **tuned by ear** with the owner. Bring it up as soon as the owner can
  listen: at F1.18 (MIDI export, first listening) and again with the internal instruments of F3;
  they become playback options in F2.12. **F1.18 (2026-11-08):** the listening file is ready
  (`cargo run -p orchestra-io --example export_midi -- listening listening.mid`); round 1 done and
  recorded in ADR-0027 §15, round 2 too; the owner asked to review all the dynamics again in F3.
- **Possible `Rational` optimisations seen in the first numbers (F1.03b), not urgent:** the
  equal-denominator fast path of the sum saves little because the final gcd dominates; the gcd
  could short-cut when one operand is 1 (integer values, the overflow path at ~455 instructions
  per operation); the 128-bit gcd costs ~5× the 64-bit one. Any change is judged by the gate.
- **Non-traditional key signatures** (Bartók, klezmer and Balkan modes, maqam and makam): deferred
  by the owner on 2026-11-01, **to be remembered**; a second variant of `Key` with its own spelling
  rule, at the MusicXML import or at the first concrete need (ADR-0023 §5, SCALETTA §5).
- **"No mode" spelling:** ADR-0023 §6 spells MIDI keys in a key without mode with the C major
  window, whatever its signature; to revisit if open signatures with accidentals turn out common.
- **From F1.11b part 1, to keep in mind:** while a transaction is open the tempo map is the one
  from before (it is derived once, at the end); gestures derive it after each live update (done in
  part 2a); the meter-map bulk edit of ADR-0022 §8 is left to F1.11c (the only
  user); interface choices confirmed by the owner (2026-11-04, SCALETTA v0.22): `Edit`,
  `Object` and `Transaction::apply` are public (raw edits keep only the structure, the musical
  invariants are the caller's), `Transaction::new_id` returns a raw `NonZeroU64` because the typed ID
  constructors stay crate-private, the editor's tests live inside the crate (`src/editor_tests.rs`).
- **Possible model optimisations, not urgent (F1.06 numbers):** a whole-score iteration with
  absolute positions costs ≈ 17 ms on the heavy score (one rational addition per event); a snapshot
  ≈ 1.4 ms (one reference count per non-empty voice-bar). See ADR-0022, Consequences.
- **From F1.10b, to keep in mind:** the number of a bar in the lettered styles walks the volta
  groups before it (≈ 275 instructions each), and finding the section of a jump or a pass rule
  walks the repeat barlines: fine for real scores, and a derived index of the sections (rebuilt
  with the commands of F1.11) would make both O(log) if F2B's layout or F1.12 ever need it; the
  commands of F1.11 must keep the form valid when bars are inserted or deleted (a deleted bar takes
  its form markings with it).
- **From F1.09c (session B), to keep in mind:** which dynamic wins when an instrument dynamic and
  a voice dynamic (or hairpin) apply at once is a playback rule for F1.13; the commands of F1.11
  must derive the tempo map again after every edit of the tempo marks or of where bars start
  (inserting a bar, a meter change), and the clamping means an overfull bar can silently move a
  tempo change to its barline, which the interface should show; ID lookups of dynamics, hairpins
  and tempo marks (today only the sorted lists) come with the first command that needs them.
- **From F1.09c (session A), to keep in mind:** one ornament per chord (a set if the repertoire
  ever needs two); an arpeggio spanning the two staves of a piano is one sign per chord today (a
  cross-staff arpeggio line is an engraving question for F2B, or a spanner if it must be one
  object); performance offsets are stored unclamped, so the playback rules of F1.13 must clamp the
  results (start ≥ 0, a minimum length, the velocity scale).
- **For F1.11/F1.15 (from F1.08):** whether the model rejects meter map entries and tempo changes
  beyond the last bar (today nothing checks it: the meter map covers infinitely many bars), and a
  cap on the number of tracks when a file is loaded (staves and voices already have one).
- **Possible tempo map optimisations, not urgent (F1.05b numbers):** `sample_at` at constant tempo
  (≈ 2300 instructions) costs more than `time_at` (≈ 900 on mixed points) because the exact time has
  large denominators (boundaries off the grid) and is then multiplied by the rate; computing in
  grid ticks would avoid most gcds. Any change is judged by the benchmark gate.
- **Tempo queries for the interface and the metronome** (the tempo in force at a position, the
  speed at a time inside a gradual change): the segments already keep the written tempi; the API
  comes when a caller needs it.
- **"Region" or "clip"** as the name of a block of material on a track (glossary entry `region`).
- **Glossary entries with `review = true`** (grand staff, clef fr, key signature de, slur fr/es,
  hairpin, part es, grace note, volta, region, send, plug-in, velocity, mute, menu Edit fr): to
  be confirmed by native-speaking musicians.
- **Spike findings to keep in mind for Phase 4:** LSP Plugins' CLAP and VST3 crashed when loaded
  through truce-rack; VST3 output was silent through truce-rack (cause not investigated); plugin
  round trip p99 1–2 ms with pipes and normal priority must be brought down with RT signalling.
- **Language of project docs:** ADRs, ARCHITECTURE and this ROADMAP are in English;
  `DOCUMENTAZIONE.md` is the Italian counterpart of the developer documentation. Change if the
  owner prefers Italian.

## Notes for future sessions

- `sandbox.excludedCommands` only applies to a command run **on its own**: `cd … && git push`
  and `gh … | grep` stay sandboxed (and `gh` then has no token: anonymous rate limit, no job
  logs). Run `git push`, `gh …` and `cargo fetch` alone; the cwd is already the repository.
  A `gh` command spanning several lines (e.g. `--body "…"` with newlines) is not recognised as
  excluded either and fails with HTTP 401: write the text to a file and use `--body-file`.
- `.git/config`, `~/.cargo` and `~/.rustup` are read-only inside the sandbox: new dependencies
  are downloaded with `cargo fetch` (then builds work offline), toolchain updates are done by the
  owner, `cargo xtask setup` must run outside the sandbox.
- The sandbox has no GPU and no display: windows (GUI tests, plugin editors) must run outside it
  with the owner's permission, and the owner must look at the screen.
- Commit trailers (`User-visible`, `Co-Authored-By`) must be in the **same last paragraph**.
- Because `.git/config` is read-only, `git switch -c BRANCH START` fails while writing the upstream
  and leaves HEAD on the old branch with the new tree checked out: use `git switch -c BRANCH
  --no-track` (or `git worktree add -b`, which needs no config write).
- Stacked pull requests: **retarget the next PR to `main` before deleting the merged base
  branch**; `gh pr merge --delete-branch` on the base closes the stacked PR instead (#39 had to be
  reopened by recreating its base branch for a moment).
- `gh run view --log` writes a cache under `~/.cache/gh`, read-only in the sandbox: prefix it with
  `XDG_CACHE_HOME=$TMPDIR/ghcache`.
- A job's summary page (`$GITHUB_STEP_SUMMARY`) cannot be read through the REST API: a workflow
  whose numbers Claude must read also prints them in the log. `gh run download` fetches artifacts
  from `productionresultssa5.blob.core.windows.net` (list it in `allowed_domains`).
- The weekly CI run (Monday 06:00 UTC) emails failures to whoever last edited its `cron` line,
  and GitHub disables scheduled workflows after 60 days without repository activity.
- `core-time` denies `clippy::arithmetic_side_effects` and `clippy::indexing_slicing`,
  `core-model` denies `clippy::indexing_slicing` (crate-root attributes): plain `+ - *` and `v[i]`
  do not compile there.
- Benchmarks need Valgrind and `gungraun-runner` of exactly the `gungraun` version in Cargo.toml
  (both installed on the development machine on 2026-10-31). Inside the sandbox `/tmp` is not
  writable: `cargo xtask bench` forwards `TMPDIR` so that Valgrind can create its temporary files.
  A plain `cargo bench --bench <name>` does not (Gungraun clears the environment): prefix it with
  `GUNGRAUN_ENV_CLEAR=no`.
- In `core-time`, clippy's `arithmetic_side_effects` also rejects `wrapping_div` (it may panic on a
  zero divisor) but accepts `wrapping_div_euclid`, `wrapping_neg/abs/shr/shl` and all `checked_*`.
  Helper functions in integration tests are not covered by clippy.toml's `allow-unwrap-in-tests`:
  those files lift `unwrap_used` with a file-level `#![allow(..., reason = ...)]`.
- Every Gungraun runner option has an environment variable (`GUNGRAUN_BASELINE`,
  `GUNGRAUN_SAVE_BASELINE`, `GUNGRAUN_CALLGRIND_LIMITS`, `GUNGRAUN_HOME`, …): xtask passes them
  that way through `cargo bench`. Baselines are keyed by benchmark **name**: rename a benchmark
  whose meaning changes. Small benchmarks drift by an instruction when unrelated code in the same
  binary changes: always benchmark batches (ADR-0017 §4).
- Gungraun's `#[library_benchmark]` rejects doc comments on benchmark functions: use `//` comments.
- `rustfmt` on a single file fails when a `mod` it declares has no file yet: write module files
  first, or run `cargo fmt --all` afterwards.
- The PostToolUse rustfmt hook formats only the edited file; a later script edit can still leave
  `cargo fmt --all --check` failing: run `cargo fmt --all` before `cargo xtask check`.
- `spikes/` strips release binaries; its `[profile.bench]` keeps symbols because Callgrind finds
  the measured function by name (otherwise every count is 0). Run its benchmarks with
  `GUNGRAUN_ENVS=TMPDIR` (Valgrind needs a writable temporary directory inside the sandbox).
  Passing a name filter after `--` filtered out every benchmark there; the whole run takes a few
  minutes. One case (`iterate` on P2) recorded no work under Callgrind while the native timing
  showed it did: always cross-check a suspicious count with a native measurement.
