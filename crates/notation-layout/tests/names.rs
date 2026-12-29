// SPDX-License-Identifier: GPL-3.0-or-later

//! The names of the instruments left of the systems (F2.22e3a, ADR-0068 AC1–AC7): which name stands
//! before which system, the indentation, the breaking of long names, the place beside the staves,
//! and what a renaming places again. The oracle (`oracle.rs`) checks that the incremental view
//! equals a fresh one after renamings mixed with every other edit; here the rules themselves.

#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test helpers: a failed expectation or an index out of range fails the test"
)]

use orchestra_core_model::{
    Clef, Command, Document, DocumentBuilder, Editor, GroupKind, GroupSpec, Interval, Key,
    Metronome, Mode, TempoMark, TrackId,
};
use orchestra_core_time::{Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::Engraver;
use orchestra_notation_layout::hit::name_at;
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{PlacedRow, PrefixGaps};
use orchestra_notation_layout::names::{NAME_GAP, NAME_LEADING, NAME_LIMIT};
use orchestra_notation_layout::page::{PageGeometry, PageUpdate, PageView};
use orchestra_notation_layout::smufl::Glyph;
use orchestra_notation_layout::text::{TEXT_ASCENT, TEXT_DESCENT, TEXT_EM, Words};
use orchestra_text::{FaceId, Faces, GlyphId};

/// Rounding of an item's position (1/256 staff space) and of an advance (1/16), with some room.
const EPS: f32 = 0.05;

/// `bars` empty bars of 4/4 with one instrument per entry: name, abbreviation, clefs.
fn score(bars: u32, instruments: &[(&str, &str, &[Clef])]) -> Document {
    let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).expect("4/4"))).expect("map");
    let quarter = Duration::from_rational(Rational::new(1, 4).expect("a quarter"));
    let tempo = Tempo::new(quarter, Rational::from_integer(100).expect("100")).expect("a tempo");
    let mut b = DocumentBuilder::new(
        meters,
        TempoMark::immediate(None, Metronome::shown(tempo)).expect("a mark"),
        Key::traditional(0, Mode::Major).expect("C major"),
    )
    .expect("a builder");
    for _ in 0..bars {
        b.add_bar().expect("a bar");
    }
    for (name, short, clefs) in instruments {
        let track = b
            .add_instrument_track(*name, Interval::new(0, Rational::ZERO), clefs)
            .expect("a track");
        b.set_instrument_abbreviation(track, *short)
            .expect("the track");
    }
    b.build().expect("a valid score")
}

/// An editor, the engraver and the view of one score, following its edits together.
struct Bench {
    /// The document and its history.
    editor: Editor,
    /// The engraver.
    engraver: Engraver,
    /// The shaper of the words.
    words: Words,
    /// The page view.
    view: PageView,
}

impl Bench {
    /// Engraves `doc` on the default page.
    fn new(doc: Document) -> Self {
        let editor = Editor::new(doc);
        let engraver = Engraver::new(editor.document(), Options::default());
        let mut words = Words::new(&Faces::bundled().expect("bundled faces"));
        let view = PageView::new(
            editor.document(),
            &engraver,
            &mut words,
            PageGeometry::default(),
            PrefixGaps::default(),
        );
        Self {
            editor,
            engraver,
            words,
            view,
        }
    }

    /// Runs `command` and brings the view up to date.
    fn run(&mut self, command: &Command) -> PageUpdate {
        let change = self.editor.execute(command).expect("accepted");
        let update = self.engraver.apply(self.editor.document(), &change);
        self.view.apply(
            self.editor.document(),
            &self.engraver,
            &mut self.words,
            &change,
            &update,
        )
    }

    /// The track at `position`.
    fn track(&self, position: usize) -> TrackId {
        self.editor.document().tracks()[position].id()
    }

    /// Renames the instrument at `position`.
    fn rename(&mut self, position: usize, name: &str, short: &str) -> PageUpdate {
        let track = self.track(position);
        self.run(&Command::RenameInstrument {
            track,
            name: name.to_owned(),
            abbreviation: short.to_owned(),
        })
    }

    /// The placed row of system `k`.
    fn row(&self, k: usize) -> &PlacedRow {
        self.view.systems()[k].row.as_ref().expect("placed")
    }
}

/// The items of the names beside staff `staff`: its upright letters.
fn letters(row: &PlacedRow, staff: usize) -> Vec<Item> {
    row[0]
        .staff(staff)
        .iter()
        .filter(|item| item.kind() == ItemKind::NameGlyph)
        .copied()
        .collect()
}

/// The left and right edges of some items, in the row's coordinates.
fn edges(row: &PlacedRow, items: &[Item]) -> (f32, f32) {
    items
        .iter()
        .map(Item::bounds)
        .fold((f32::MAX, f32::MIN), |(l, r), b| {
            (l.min(row[0].x + b.0), r.max(row[0].x + b.2))
        })
}

/// The distinct baselines of some items, top to bottom.
fn baselines(items: &[Item]) -> Vec<f32> {
    let mut out: Vec<f32> = items.iter().map(Item::y).collect();
    out.sort_by(f32::total_cmp);
    out.dedup();
    out
}

#[test]
fn full_names_before_the_first_system_and_short_ones_before_the_others() {
    let bench = Bench::new(score(
        60,
        &[
            ("Flute", "Fl.", &[Clef::TREBLE]),
            ("Violoncello", "Vc.", &[Clef::BASS]),
        ],
    ));
    let line = PageGeometry::default().line_width();
    let names = bench.view.names();
    assert!(names.first().indent() > names.rest().indent());
    assert!(bench.view.systems().len() > 2);
    for (k, placed) in bench.view.systems().iter().enumerate() {
        let row = bench.row(k);
        let (flute, cello) = (letters(row, 0), letters(row, 1));
        let expected = if k == 0 { (5, 11) } else { (3, 3) };
        // Letters may join in a ligature ("Fl"): at most as many glyphs as letters.
        assert!(!flute.is_empty() && flute.len() <= expected.0, "system {k}");
        assert!(!cello.is_empty() && cello.len() <= expected.1, "system {k}");
        // The bars start after the indentation, and a full system still ends at the margin.
        let indent = names.of_system(placed.system.first).indent();
        assert!((row[0].x - indent).abs() < 1e-3);
        if placed.system.ends_at_break {
            let last = row.last().expect("a bar");
            assert!((last.x + last.width - line).abs() < 1e-2, "system {k}");
        }
        // Aligned on the right, the widest from the page's margin; the gap before the staves.
        let (flute, cello) = (edges(row, &flute), edges(row, &cello));
        assert!((flute.1 - cello.1).abs() < EPS);
        assert!((flute.1 - (indent - NAME_GAP)).abs() < EPS);
        assert!(flute.0.min(cello.0).abs() < EPS, "{flute:?} {cello:?}");
    }
}

#[test]
fn one_instrument_or_no_text_shows_nothing() {
    let alone = Bench::new(score(40, &[("Piano", "Pno.", &[Clef::TREBLE, Clef::BASS])]));
    // Old files have no short names (AC2): only the first system is indented.
    let old = Bench::new(score(
        60,
        &[
            ("Flute", "", &[Clef::TREBLE]),
            ("Oboe", "", &[Clef::TREBLE]),
        ],
    ));
    for k in 0..alone.view.systems().len() {
        assert_eq!(letters(alone.row(k), 0), Vec::new());
        assert!(alone.row(k)[0].x.abs() < f32::EPSILON);
    }
    assert_ne!(letters(old.row(0), 0), Vec::new());
    for k in 1..old.view.systems().len() {
        assert_eq!(letters(old.row(k), 0), Vec::new());
        assert!(old.row(k)[0].x.abs() < f32::EPSILON);
    }
}

#[test]
fn a_name_is_centred_on_its_staves() {
    let bench = Bench::new(score(
        8,
        &[
            ("Flute", "Fl.", &[Clef::TREBLE]),
            ("Piano", "Pno.", &[Clef::TREBLE, Clef::BASS]),
        ],
    ));
    let row = bench.row(0);
    // The capitals' middle is the baseline less half their height.
    let middle = |items: &[Item]| baselines(items)[0] - 0.67 * TEXT_EM / 2.0;
    assert!((middle(&letters(row, 0)) - 2.0).abs() < EPS);
    let height = row.staff_tops[2] - row.staff_tops[1] + 4.0;
    assert!((middle(&letters(row, 1)) - height / 2.0).abs() < EPS);
    assert_eq!(letters(row, 2), Vec::new(), "one name for the piano");
    // It ends before the brace, by the gap at least.
    let brace = row[0]
        .staff(1)
        .iter()
        .find(|item| item.kind() == ItemKind::Brace)
        .expect("the piano's brace");
    let (_, right) = edges(row, &letters(row, 1));
    assert!(right <= row[0].x + brace.bounds().0 - NAME_GAP + EPS);
}

#[test]
fn long_names_go_on_in_further_lines() {
    let limit = PageGeometry::default().line_width() * NAME_LIMIT;
    let endless = "W".repeat(40);
    let bench = Bench::new(score(
        8,
        &[
            (
                "Clarinetto basso e poi corno inglese di riserva",
                "",
                &[Clef::TREBLE],
            ),
            (&endless, "", &[Clef::TREBLE]),
            ("Oboe", "", &[Clef::TREBLE]),
        ],
    ));
    let row = bench.row(0);
    for staff in 0..2 {
        let items = letters(row, staff);
        let lines = baselines(&items);
        assert!(lines.len() > 1, "staff {staff}");
        for pair in lines.windows(2) {
            assert!((pair[1] - pair[0] - NAME_LEADING).abs() < EPS);
        }
        let (left, right) = edges(row, &items);
        assert!(right - left <= limit + EPS, "staff {staff}");
        // The lines together are centred on the staff.
        let middle = f32::midpoint(lines[0], lines[lines.len() - 1]) - 0.67 * TEXT_EM / 2.0;
        assert!((middle - 2.0).abs() < EPS);
    }
    assert_eq!(letters(row, 1).len(), 40, "no letter is lost");
    assert_eq!(baselines(&letters(row, 2)).len(), 1);
}

#[test]
fn accidentals_in_a_name_come_from_the_music_font() {
    let faces = Faces::bundled().expect("bundled faces");
    for c in ['\u{266d}', '\u{266e}', '\u{266f}'] {
        // The reason for it: once the face has them, the special case can go.
        assert!(
            faces
                .glyph_for_char(FaceId::SourceSerifRegular, c)
                .is_none()
        );
    }
    let bench = Bench::new(score(
        4,
        &[
            ("Clarinet in B♭ 1", "", &[Clef::TREBLE]),
            ("Horn", "", &[Clef::TREBLE]),
        ],
    ));
    let row = bench.row(0);
    let items = row[0].staff(0);
    // The flat left of the staff, small, between two letters, its bottom on the line.
    let flat = items
        .iter()
        .find(|i| i.x() < 0.0 && matches!(i.shape(), Shape::Glyph(Glyph::AccidentalFlat)))
        .expect("the flat");
    assert!(flat.scale() < 1.0);
    let line = letters(row, 0);
    assert!((flat.bounds().3 - line[0].y()).abs() < EPS);
    assert!(line.iter().any(|i| i.x() < flat.x()) && line.iter().any(|i| i.x() > flat.x()));
}

#[test]
fn a_bracket_pushes_the_names_out() {
    let instruments: &[(&str, &str, &[Clef])] = &[
        ("Violin", "Vl.", &[Clef::TREBLE]),
        ("Viola", "Vla.", &[Clef::TREBLE]),
    ];
    let mut bench = Bench::new(score(40, instruments));
    let before = bench.view.names().rest().indent();
    let (first, last) = (bench.track(0), bench.track(1));
    bench.run(&Command::AddGroup(GroupSpec {
        kind: GroupKind::BRACKET,
        first,
        last,
    }));
    assert!((bench.view.names().rest().indent() - before - 0.75).abs() < 1e-3);
    let row = bench.row(1);
    let bracket = row[0]
        .items()
        .filter(|i| i.kind() == ItemKind::Bracket)
        .map(|i| i.bounds().0)
        .fold(f32::MAX, f32::min);
    let (_, right) = edges(row, &letters(row, 0));
    assert!(right <= row[0].x + bracket - NAME_GAP + EPS);
}

/// What a renaming costs (AC4): a full name no wider than the widest places the first system again
/// and nothing else, the same for a short one places every system but moves no break; a wider one
/// breaks the lines again.
#[test]
fn a_renaming_places_only_what_shows_the_name() {
    let mut bench = Bench::new(score(
        80,
        &[
            ("Flute", "Fl.", &[Clef::TREBLE]),
            ("Violoncello", "Violonc.", &[Clef::BASS]),
        ],
    ));
    let count = bench.view.systems().len();
    let out = bench.rename(0, "Oboe", "Fl.");
    assert_eq!(
        (out.placed_systems.as_slice(), out.breaking.tried),
        (&[0][..], 0)
    );
    let out = bench.rename(0, "Oboe", "Ob.");
    assert_eq!((out.placed, out.breaking.tried), (count, 0));
    let before = bench.view.names().first().indent();
    let out = bench.rename(0, "Clarinetto contrabbasso", "Ob.");
    assert!(bench.view.names().first().indent() > before);
    assert!(out.breaking.tried > 0 && out.placed_systems.contains(&0));
    // The indentation is the page's own again after the undo, like a fresh view's.
    let change = bench.editor.undo().expect("undo").expect("a step");
    let update = bench.engraver.apply(bench.editor.document(), &change);
    bench.view.apply(
        bench.editor.document(),
        &bench.engraver,
        &mut bench.words,
        &change,
        &update,
    );
    let fresh = Bench::new(bench.editor.document().clone());
    assert_eq!(bench.view.systems(), fresh.view.systems());
}

/// The constants the engraver uses without the font, against the upright face: the box of every
/// letter, and the height of the capitals a line is centred by.
#[test]
fn the_upright_face_fits_the_constants() {
    let faces = Faces::bundled().expect("bundled faces");
    let face = FaceId::SourceSerifRegular;
    let extent = |c: char| {
        let id: GlyphId = faces.glyph_for_char(face, c).expect("the letter");
        let b = faces.glyph_box(face, id, TEXT_EM).expect("a valid size");
        b.map_or((0.0, 0.0), |b| (-b.top / TEXT_EM, b.bottom / TEXT_EM))
    };
    for c in "ÀÈÉÌÒÙÄÖÜÑÇŒàèéìòùäöüñçœßfgjpqy0123456789.,()-'’&".chars()
    {
        let (top, bottom) = extent(c);
        assert!(
            top <= TEXT_ASCENT && bottom <= TEXT_DESCENT,
            "{c}: {top} {bottom}"
        );
    }
    assert!((extent('H').0 - 0.67).abs() < 0.005);
}

/// AC8: a point on a name finds its instrument's first staff, whichever line or gap it falls on;
/// the music, the space between two names and a score without names find nothing.
#[test]
fn a_point_on_a_name_finds_its_instrument() {
    let piano: &[Clef] = &[Clef::TREBLE, Clef::BASS];
    let bench = Bench::new(score(
        2,
        &[
            ("Flute", "", &[Clef::TREBLE]),
            ("Piano", "", piano),
            ("Cello", "", &[Clef::BASS]),
        ],
    ));
    let row = bench.row(0);
    let bar = &row.bars[0];
    for staff in [0, 1, 3] {
        for item in &bar.staves[staff] {
            if matches!(item.kind(), ItemKind::NameGlyph) {
                let (left, top, right, bottom) = item.bounds();
                let x = bar.x + f32::midpoint(left, right);
                let y = row.staff_tops[staff] + f32::midpoint(top, bottom);
                assert_eq!(name_at(row, x, y, 0.0), Some(staff));
                assert_eq!(name_at(row, x, y + 6.0, 0.1), None, "below it");
            }
        }
    }
    assert_eq!(name_at(row, bar.x + 5.0, 2.0, 0.5), None, "the music");
    let alone = Bench::new(score(1, &[("Flute", "", &[Clef::TREBLE])]));
    assert_eq!(name_at(alone.row(0), -1.0, 2.0, 1.0), None);
}
