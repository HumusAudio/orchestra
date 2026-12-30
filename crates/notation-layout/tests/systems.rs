// SPDX-License-Identifier: GPL-3.0-or-later

//! Systems and pages (F2.20a3a, decisions P1–P6): the line breaking (S3, `breaking`), the
//! systems placed with their courtesy signs (`line::place_row`) and stacked on pages (`page`).
//!
//! - Every system but a ragged last one is exactly as wide as the line, on the plain and the
//!   full reference scores.
//! - The breaks are optimal: an independent forward dynamic programme over every possible break
//!   finds the same least cost.
//! - After an edit the breaking is updated locally (EG5), and its systems equal what a fresh
//!   breaking gives from the first changed system on, while the systems before it are kept; the
//!   placed systems equal fresh placements of the same systems.
//! - A system ending before a change of clef, key and meter shows the courtesy signs; the time
//!   signature does not repeat at a system's start.
//! - Pages: tops in order, full pages justified to the content height, a system taller than the
//!   page alone on its page and marked.
//! - Forced breaks (F2.20a3b, ADR-0059, B7): a system starts at every forced break and none
//!   crosses one; the breaks between them are still optimal; the system before a forced break is
//!   justified; a page break starts a page; setting, moving and removing breaks updates the
//!   breaking like a fresh one, from the system before the break.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a refused command or a missing object fails the test"
)]

use orchestra_core_model::{
    Alteration, BreakKind, Clef, ClefSign, Command, Document, DynamicLevel, DynamicMark,
    DynamicPlacement, Editor, EventChange, Key, MarkSpec, MeterMode, Mode, Pitch, ScorePoint, Step,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, Rational};
use orchestra_notation_layout::breaking::{BreakSetting, Breaker};
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::Engraver;
use orchestra_notation_layout::item::Shape;
use orchestra_notation_layout::line::{BarInput, PlacedRow, PrefixGaps, RowSetting, place_row};
use orchestra_notation_layout::page::{Margins, PageGeometry, PageView};
use orchestra_notation_layout::text::Words;
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_text::Faces;

/// The bundled faces.
fn faces() -> Faces {
    Faces::bundled().expect("the bundled faces parse")
}

/// The page view of `doc` with `geometry`.
fn view(doc: &Document, engraver: &Engraver, geometry: PageGeometry) -> PageView {
    let faces = faces();
    let mut words = Words::new(&faces);
    PageView::new(doc, engraver, &mut words, geometry, PrefixGaps::default())
}

/// The width of a placed row, staff spaces.
fn row_width(row: &PlacedRow) -> f32 {
    row.bars.last().map_or(0.0, |b| b.x + b.width)
}

#[test]
fn every_justified_system_is_as_wide_as_the_line() {
    for doc in [
        plain(Size::Normal, Instruments::Plain),
        orchestra_test_scores::full(Size::Normal),
    ] {
        let engraver = Engraver::new(&doc, Options::default());
        let view = view(&doc, &engraver, PageGeometry::default());
        let line = view.geometry().line_width();
        assert!(
            view.systems().len() > 10,
            "a hundred bars on several systems"
        );
        for placed in view.systems() {
            // Every system of an eager view is placed (0 would fail the test loudly).
            let width = placed.row.as_ref().map_or(0.0, row_width);
            let ragged = !placed.system.ends_at_break
                && placed.system.force.to_bits() == 1.0_f32.to_bits()
                && width < line;
            if !ragged {
                assert!(
                    (width - line).abs() < 1e-3,
                    "{:?}: {width} against {line}",
                    placed.system
                );
            }
        }
        // Every bar on exactly one system, in order.
        let mut next = 0;
        for placed in view.systems() {
            assert_eq!(placed.system.first, next);
            next += placed.system.bars;
        }
        assert_eq!(next, doc.bars().len());
    }
}

#[test]
fn the_breaks_are_optimal() {
    let doc = orchestra_test_scores::full(Size::Normal);
    let engraver = Engraver::new(&doc, Options::default());
    let breaker = Breaker::new(
        &doc,
        &engraver,
        BreakSetting::even(PageGeometry::default().line_width(), PrefixGaps::default()),
    );
    let n = doc.bars().len();
    // The forced breaks of the full score (F2.20a3b): no run may cross one.
    let forced: Vec<usize> = doc
        .breaks()
        .iter()
        .map(|b| doc.bars().index_of(b.bar()).expect("bar").get() as usize)
        .collect();
    assert!(!forced.is_empty(), "the full score has forced breaks");
    let crosses = |i: usize, j: usize| forced.iter().any(|&f| i < f && f < j);
    // Forward: `least[j]` is the least cost of breaking bars 0..j, over every run ending at j.
    let mut least = vec![f64::INFINITY; n + 1];
    least[0] = 0.0;
    for j in 1..=n {
        for i in 0..j {
            if least[i].is_finite()
                && !crosses(i, j)
                && let Some(fit) = breaker.fit_of(&engraver, i, j - i)
            {
                least[j] = least[j].min(least[i] + fit.cost);
            }
        }
    }
    let (kept, _, _) = breaker.optimum(0).expect("bar 0");
    assert!(
        (kept - least[n]).abs() < 1e-9,
        "backward {kept}, forward {}",
        least[n]
    );
    // The systems add up to that cost.
    let total: f64 = breaker
        .systems()
        .iter()
        .map(|s| {
            breaker
                .fit_of(&engraver, s.first, s.bars)
                .expect("fits")
                .cost
        })
        .sum();
    assert!((total - kept).abs() < 1e-9, "{total} against {kept}");
}

/// The plain normal score with forced breaks: system breaks before bars 7 and 21, a page break
/// before bar 20 (so bar 20 is a system of one bar, justified alone), a page break before bar 60.
fn with_breaks() -> Document {
    let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    for (b, kind) in [
        (7, BreakKind::System),
        (20, BreakKind::Page),
        (21, BreakKind::System),
        (60, BreakKind::Page),
    ] {
        let bar = editor
            .document()
            .bars()
            .id_at(BarIndex::new(b))
            .expect("bar");
        editor
            .execute(&Command::SetBreak {
                bar,
                kind: Some(kind),
            })
            .expect("a break");
    }
    editor.document().clone()
}

#[test]
fn forced_breaks_are_fixed_points() {
    let doc = with_breaks();
    let engraver = Engraver::new(&doc, Options::default());
    let view = view(&doc, &engraver, PageGeometry::default());
    let breaker = view.breaker();
    let starts: Vec<usize> = breaker.systems().iter().map(|s| s.first).collect();
    for f in [7, 20, 21, 60] {
        assert!(starts.contains(&f), "a system starts at {f}: {starts:?}");
    }
    // Pages start exactly at the page breaks (and wherever a page is full).
    for system in breaker.systems() {
        assert_eq!(system.starts_page, [20, 60].contains(&system.first));
    }
    for (k, placed) in view.systems().iter().enumerate() {
        if placed.system.starts_page {
            assert!(
                view.pages().iter().any(|p| p.systems.start == k),
                "system {k} opens a page"
            );
        }
    }
    // The systems before the breaks, the one-bar system 20 included, are as wide as the line.
    let line = view.geometry().line_width();
    for placed in view.systems() {
        if placed.system.ends_at_break {
            // Every system of an eager view is placed (0 would fail the test loudly).
            let width = placed.row.as_ref().map_or(0.0, row_width);
            assert!((width - line).abs() < 1e-3, "{:?}: {width}", placed.system);
        }
    }
    // Optimal under the constraint: a forward programme that skips every run crossing a forced
    // break finds the same least cost.
    let n = doc.bars().len();
    let crosses = |i: usize, j: usize| [7, 20, 21, 60].iter().any(|&f| i < f && f < j);
    let mut least = vec![f64::INFINITY; n + 1];
    least[0] = 0.0;
    for j in 1..=n {
        for i in 0..j {
            if least[i].is_finite()
                && !crosses(i, j)
                && let Some(fit) = breaker.fit_of(&engraver, i, j - i)
            {
                least[j] = least[j].min(least[i] + fit.cost);
            }
        }
    }
    let (kept, _, _) = breaker.optimum(0).expect("bar 0");
    assert!(
        (kept - least[n]).abs() < 1e-9,
        "{kept} against {}",
        least[n]
    );
}

#[test]
fn breaks_set_moved_and_removed_follow_a_fresh_breaking() {
    let mut editor = Editor::new(with_breaks());
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let mut breaker = Breaker::new(
        editor.document(),
        &engraver,
        BreakSetting::even(PageGeometry::default().line_width(), PrefixGaps::default()),
    );
    let bar = |editor: &Editor, b: u32| {
        editor
            .document()
            .bars()
            .id_at(BarIndex::new(b))
            .expect("bar")
    };
    let steps = [
        (
            bar(&editor, 45),
            Some(BreakKind::System),
            "system break at 45",
        ),
        (bar(&editor, 7), None, "no break at 7"),
        (
            bar(&editor, 60),
            Some(BreakKind::System),
            "page to system at 60",
        ),
        (bar(&editor, 3), Some(BreakKind::Page), "page break at 3"),
    ];
    for (b, kind, step) in steps {
        let before = breaker.systems().to_vec();
        let at = editor.document().bars().index_of(b).expect("bar").get() as usize;
        let out = run(
            &mut editor,
            &mut engraver,
            &mut breaker,
            &Command::SetBreak { bar: b, kind },
            step,
        );
        // EG5: every system ending before the bar before the break is kept.
        for (old, new) in before.iter().zip(breaker.systems()) {
            if old.first + old.bars >= at.saturating_sub(1) {
                break;
            }
            assert_eq!(old, new, "{step}");
        }
        assert!(out.tried <= 400, "{step}: {out:?}");
    }
    // A break goes with its bars, and inserting bars moves the breaks after them.
    for (command, step) in [
        (
            Command::DeleteBars {
                at: BarIndex::new(44),
                count: 3,
            },
            "delete the bars of the break at 45",
        ),
        (
            Command::InsertBars {
                at: BarIndex::new(10),
                count: 2,
            },
            "insert two bars at 10",
        ),
    ] {
        run(&mut editor, &mut engraver, &mut breaker, &command, step);
    }
    breaker.reoptimise(&engraver);
    let fresh = Breaker::new(editor.document(), &engraver, breaker.setting());
    assert_eq!(breaker.systems(), fresh.systems());
}

/// Checks `breaker` against a fresh breaking of the editor's document: the same measures, the
/// same optima from where the kept ones are valid, every kept system still the fit of its bars,
/// and from the first system at or after the valid bar on, exactly the fresh optimum's systems.
fn check(breaker: &Breaker, engraver: &Engraver, doc: &Document, step: &str) {
    let fresh = Breaker::new(doc, engraver, breaker.setting());
    assert_eq!(breaker.bars(), fresh.bars(), "{step}: bars");
    assert_eq!(breaker.metrics(), fresh.metrics(), "{step}: measures");
    for i in breaker.valid_from()..doc.bars().len() {
        assert_eq!(
            breaker.optimum(i),
            fresh.optimum(i),
            "{step}: optimum at {i}"
        );
    }
    let mut next = 0;
    for (k, system) in breaker.systems().iter().enumerate() {
        assert_eq!(system.first, next, "{step}: systems in order");
        if system.first >= breaker.valid_from() {
            assert_eq!(
                breaker.systems().get(k..).expect("tail"),
                fresh.path_from(system.first).as_slice(),
                "{step}: systems from {}",
                system.first
            );
            break;
        }
        let fit = fresh
            .fit_of(engraver, system.first, system.bars)
            .expect("a kept system still fits");
        assert_eq!(fit.force.to_bits(), system.force.to_bits(), "{step}: force");
        next += system.bars;
    }
}

/// Executes `command`, follows it with the engraver and the breaker, checks.
fn run(
    editor: &mut Editor,
    engraver: &mut Engraver,
    breaker: &mut Breaker,
    command: &Command,
    step: &str,
) -> orchestra_notation_layout::breaking::BreakUpdate {
    let change = editor.execute(command).expect(step);
    let update = engraver.apply(editor.document(), &change);
    let out = breaker.apply(editor.document(), engraver, &change, &update);
    check(breaker, engraver, editor.document(), step);
    for (undo, name) in [(true, "undone"), (false, "redone")] {
        let change = if undo {
            editor.undo().expect("undo").expect("a step")
        } else {
            editor.redo().expect("redo").expect("a step")
        };
        let update = engraver.apply(editor.document(), &change);
        breaker.apply(editor.document(), engraver, &change, &update);
        check(
            breaker,
            engraver,
            editor.document(),
            &format!("{step}, {name}"),
        );
    }
    out
}

/// The editor, engraver and breaker of the plain score of `size`.
fn setup(size: Size) -> (Editor, Engraver, Breaker) {
    let editor = Editor::new(plain(size, Instruments::Plain));
    let engraver = Engraver::new(editor.document(), Options::default());
    let breaker = Breaker::new(
        editor.document(),
        &engraver,
        BreakSetting::even(PageGeometry::default().line_width(), PrefixGaps::default()),
    );
    (editor, engraver, breaker)
}

/// A sharpened note in bar `bar` of the last track: its accidental widens the bar.
fn sharpen(editor: &Editor, bar: u32) -> Command {
    let voice = &editor
        .document()
        .tracks()
        .last()
        .expect("a track")
        .instrument()
        .voices()[0];
    let (event, note) = voice
        .events_at(BarIndex::new(bar))
        .iter()
        .find_map(|p| Some((p.event().id(), p.event().chord()?.notes().next()?.id())))
        .expect("a chord in the bar");
    Command::ChangeEvent {
        event,
        change: EventChange::Pitch {
            note,
            pitch: Pitch::new(Step::F, Alteration::chromatic(1).expect("sharp"), 5),
        },
    }
}

#[test]
fn one_note_breaks_again_from_its_system_only() {
    let (mut editor, mut engraver, mut breaker) = setup(Size::Heavy);
    let before = breaker.systems().to_vec();
    let command = sharpen(&editor, 500);
    let out = run(
        &mut editor,
        &mut engraver,
        &mut breaker,
        &command,
        "note at 500",
    );
    // A few bars measured, a few dozen systems tried: never the whole score.
    assert!(out.measured <= 4, "{out:?}");
    assert!(out.tried <= 200, "{out:?}");
    // Every system ending before bar 499 is kept as it was.
    for (old, new) in before.iter().zip(breaker.systems()) {
        if old.first + old.bars >= 499 {
            break;
        }
        assert_eq!(old, new);
    }
}

#[test]
fn bars_inserted_deleted_and_marks_follow_a_fresh_breaking() {
    let (mut editor, mut engraver, mut breaker) = setup(Size::Normal);
    let bar = |editor: &Editor, b: u32| {
        editor
            .document()
            .bars()
            .id_at(BarIndex::new(b))
            .expect("bar")
    };
    let steps = [
        (
            Command::InsertBars {
                at: BarIndex::new(30),
                count: 2,
            },
            "insert two bars at 30",
        ),
        (
            Command::DeleteBars {
                at: BarIndex::new(70),
                count: 3,
            },
            "delete three bars at 70",
        ),
        (sharpen(&editor, 10), "note at 10"),
        (sharpen(&editor, 90), "note at 90"),
        (
            Command::AddMark(MarkSpec::Key {
                at: ScorePoint::start_of(bar(&editor, 60)),
                key: Key::traditional(4, Mode::Major).expect("E major"),
            }),
            "key at 60",
        ),
        (
            Command::ChangeMeter {
                bar: bar(&editor, 20),
                change: Some(MeterChange::new(Meter::new(&[3], 4).expect("3/4"))),
                mode: MeterMode::Rewrite,
            },
            "3/4 from 20",
        ),
    ];
    for (command, step) in steps {
        run(&mut editor, &mut engraver, &mut breaker, &command, step);
    }
    // After a far earlier edit, the stale optima are computed when needed; a full
    // re-optimisation then equals a fresh breaking everywhere.
    breaker.reoptimise(&engraver);
    let fresh = Breaker::new(editor.document(), &engraver, breaker.setting());
    assert_eq!(breaker.systems(), fresh.systems());
}

/// The glyph names of a placed bar's staff `staff`.
fn glyphs(row: &PlacedRow, bar: usize, staff: usize) -> Vec<&'static str> {
    row.bars[bar]
        .staff(staff)
        .iter()
        .filter_map(|item| match item.shape() {
            Shape::Glyph(g) => Some(g.name()),
            _ => None,
        })
        .collect()
}

/// Bars `bars` of the engraver placed as one row at `force`.
fn row(
    doc: &Document,
    engraver: &Engraver,
    bars: std::ops::Range<usize>,
    force: f32,
    ends: bool,
) -> PlacedRow {
    let inputs: Vec<BarInput<'_>> = bars
        .map(|b| {
            let bar = engraver.bars()[b];
            BarInput {
                bar: BarIndex::new(u32::try_from(b).expect("small")),
                cells: engraver
                    .staves()
                    .iter()
                    .filter_map(|s| engraver.cell(*s, bar))
                    .collect(),
                columns: engraver.columns(bar).expect("columns"),
            }
        })
        .collect();
    let faces = faces();
    place_row(
        doc,
        &mut Words::new(&faces),
        engraver.staves(),
        &inputs,
        force,
        RowSetting {
            gaps: PrefixGaps::default(),
            options: engraver.options(),
            ends_system: ends,
            drawn: Some(engraver.drawn()),
        },
    )
}

#[test]
fn a_system_before_changes_ends_with_courtesy_signs() {
    let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let at = |editor: &Editor, b: u32| {
        ScorePoint::start_of(
            editor
                .document()
                .bars()
                .id_at(BarIndex::new(b))
                .expect("bar"),
        )
    };
    let staff = editor.document().tracks()[0].instrument().staves()[0].id();
    let commands = [
        Command::AddMark(MarkSpec::Clef {
            staff,
            at: at(&editor, 4),
            clef: Clef::new(ClefSign::C, 3, 0).expect("alto"),
        }),
        Command::AddMark(MarkSpec::Key {
            at: at(&editor, 4),
            key: Key::traditional(-2, Mode::Major).expect("B flat"),
        }),
        Command::ChangeMeter {
            bar: editor
                .document()
                .bars()
                .id_at(BarIndex::new(4))
                .expect("bar"),
            change: Some(MeterChange::new(Meter::new(&[3], 4).expect("3/4"))),
            mode: MeterMode::Rewrite,
        },
    ];
    for command in &commands {
        editor.execute(command).expect("accepted");
    }
    let doc = editor.document();
    let engraver = Engraver::new(doc, Options::default());
    let open = row(doc, &engraver, 1..4, 1.0, false);
    let broken = row(doc, &engraver, 1..4, 1.0, true);
    let last = glyphs(&broken, 2, 0);
    assert!(last.contains(&"cClefChange"), "a small alto clef: {last:?}");
    assert!(last.contains(&"accidentalFlat"), "the new key: {last:?}");
    assert!(
        last.iter().any(|g| g.starts_with("timeSig3")),
        "3/4: {last:?}"
    );
    assert!(
        row_width(&broken) > row_width(&open) + 3.0,
        "the courtesy signs widen the system"
    );
    // The bar inside a system has none of them.
    let inside = glyphs(&open, 2, 0);
    assert!(!inside.contains(&"cClefChange"), "{inside:?}");
    // The next system starts with the new clef and key and the time signature of its change;
    // a system starting without a change shows no time signature.
    let next = glyphs(&row(doc, &engraver, 4..6, 1.0, true), 0, 0);
    assert!(
        next.contains(&"cClef") && next.iter().any(|g| g.starts_with("timeSig3")),
        "{next:?}"
    );
    let plain_start = glyphs(&row(doc, &engraver, 1..3, 1.0, true), 0, 0);
    assert!(
        !plain_start.iter().any(|g| g.starts_with("timeSig")),
        "{plain_start:?}"
    );
}

#[test]
fn pages_stack_their_systems_and_justify_the_full_ones() {
    let doc = plain(Size::Normal, Instruments::Plain);
    let engraver = Engraver::new(&doc, Options::default());
    // Small staves, so that several systems of ten staves fit on a page.
    let geometry = PageGeometry {
        staff_height: 3.7,
        margins: Margins {
            top: 15.0,
            bottom: 15.0,
            left: 15.0,
            right: 15.0,
        },
        ..PageGeometry::default()
    };
    let view = view(&doc, &engraver, geometry);
    let height = geometry.content_height();
    assert!(view.pages().len() > 1, "{}", view.pages().len());
    let mut next = 0;
    for (p, page) in view.pages().iter().enumerate() {
        assert_eq!(page.systems.start, next);
        next = page.systems.end;
        assert!(!page.overflow);
        let systems = &view.systems()[page.systems.clone()];
        // Each system's highest ink below the previous one's lowest ink by the gap at least.
        for (k, pair) in page.tops.windows(2).enumerate() {
            let low = pair[0] + systems[k].ink.1;
            let high = pair[1] + systems[k + 1].ink.0;
            assert!(high - low >= 4.0 - 1e-3, "page {p}");
        }
        let first = page.tops[0] + systems[0].ink.0;
        assert!(first.abs() < 1e-3, "page {p} starts at the top margin");
        let bottom = page.tops.last().expect("a system") + systems.last().expect("a system").ink.1;
        assert!(bottom <= height + 1e-3, "page {p}");
        if p + 1 < view.pages().len() && systems.len() > 1 {
            assert!(
                (bottom - height).abs() < 1e-2,
                "page {p} justified: {bottom} of {height}"
            );
        }
    }
    assert_eq!(next, view.systems().len());
}

#[test]
fn a_system_taller_than_the_page_stands_alone() {
    let doc = plain(Size::Normal, Instruments::Plain);
    let engraver = Engraver::new(&doc, Options::default());
    let view = view(
        &doc,
        &engraver,
        PageGeometry {
            staff_height: 14.0,
            ..PageGeometry::default()
        },
    );
    for page in view.pages() {
        assert_eq!(page.systems.len(), 1);
        assert!(page.overflow);
    }
}

#[test]
fn placed_systems_follow_edits_like_fresh_placements() {
    let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let faces = faces();
    let mut words = Words::new(&faces);
    let geometry = PageGeometry::default();
    let mut view = PageView::new(
        editor.document(),
        &engraver,
        &mut words,
        geometry,
        PrefixGaps::default(),
    );
    for (bar, step) in [(10, "note at 10"), (55, "note at 55")] {
        let command = sharpen(&editor, bar);
        let change = editor.execute(&command).expect(step);
        let update = engraver.apply(editor.document(), &change);
        let out = view.apply(editor.document(), &engraver, &mut words, &change, &update);
        assert!(out.placed <= 6, "{step}: {out:?}");
        // Every placed system equals a fresh placement of the same system.
        for (placed, system) in view.systems().iter().zip(view.breaker().systems()) {
            assert_eq!(placed.system, *system, "{step}");
            let mut again = row(
                editor.document(),
                &engraver,
                system.first..system.first + system.bars,
                system.force,
                system.ends_at_break,
            );
            // The page view adds the instruments' names and their indentation (F2.22e3a).
            view.names().of_system(system.first).draw(&mut again);
            assert_eq!(
                placed.row,
                Some(again),
                "{step}: system at {}",
                system.first
            );
        }
    }
}

/// A dynamic added in the middle of the score places again only the system that shows it
/// (F2.20a4, ADR-0056 R65): the engraver's index of drawn objects tells its bar, and before
/// F2.20a4 every system was placed again. Removing it (undo) does the same, from the index
/// alone: the document no longer knows where it was.
#[test]
fn a_dynamic_places_again_only_its_system() {
    let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let faces = faces();
    let mut words = Words::new(&faces);
    let mut view = PageView::new(
        editor.document(),
        &engraver,
        &mut words,
        PageGeometry::default(),
        PrefixGaps::default(),
    );
    let instrument = editor.document().tracks()[0].instrument();
    let command = Command::AddMark(MarkSpec::Dynamic {
        instrument: instrument.id(),
        at: ScorePoint::new(
            editor.document().bars().ids()[30],
            Duration::from_rational(Rational::ZERO),
        ),
        placement: DynamicPlacement::instrument(instrument.staves()[0].id()),
        mark: DynamicMark::Level(DynamicLevel::Ff),
    });
    for step in ["added", "removed"] {
        let change = if step == "added" {
            editor.execute(&command).expect("the dynamic is added")
        } else {
            editor.undo().expect("undo").expect("something to undo")
        };
        let update = engraver.apply(editor.document(), &change);
        assert_eq!(update.drawn_spans.len(), 1, "{step}: {update:?}");
        let out = view.apply(editor.document(), &engraver, &mut words, &change, &update);
        assert_eq!(out.placed, 1, "{step}: {out:?}");
    }
}
