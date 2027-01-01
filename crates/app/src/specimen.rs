// SPDX-License-Identifier: GPL-3.0-or-later

//! # The engraving specimen (step F2.17b, decision M7)
//!
//! One screenshot that shows every primitive of `orchestra-notation-layout` at once, so that the
//! owner can check by eye what numbers cannot show: a clef sitting on the wrong line, a key
//! signature with a sharp in the wrong octave, a time signature off centre, a barline too close to
//! its dots. It is a scene of the catalogue (`engraving-specimen`), rendered by
//! `cargo xtask screenshots` like the others, but **not** shown in the guides: it is a tool for
//! checking the engraving, not something a user does.
//!
//! ## What it shows, top to bottom
//! 1. Every clef the model can hold, on one staff: G on lines 2 and 1, with the octave shifts;
//!    F on lines 4, 3 and 5, with the octave shifts; C on lines 1 to 5; percussion.
//! 2. The key signatures from seven flats to seven sharps on the four common clefs (treble, bass,
//!    alto, tenor), one row each.
//! 3. The theoretical keys of ±8 and ±14 fifths on the treble clef (decision P4).
//! 4. Time signatures, simple, compound, additive and non-binary.
//! 5. Every barline kind, the repeat ones across a system of two staves.
//!
//! Everything is laid out with fixed gaps chosen here for legibility: the real spacing between a
//! clef, a key and a time signature belongs to F2.18.
//!
//! ## The continuous view (step F2.18b1, decisions T5–T7)
//! A second scene, `engraving-continuous`, engraves real music through the whole pipeline so far:
//! a small demonstration document built here (the reference scores of `orchestra-test-scores`
//! are for tests only, ADR-0031), engraved by the incremental engine (`Engraver`: cells S1 and
//! columns with Gourlay's springs S2) and a row of
//! bars placed at the natural force (`line`, the seed of S4). Ten bars for violin and cello, in two
//! strips: quarters and eighths, accidentals, a tie across the barline, a whole-bar rest, a chord,
//! sixteenths, a change of meter, key and clef, and the beams of F2.18c1. Since F2.19a1 it also
//! shows the marks on chords (staccatos in and out of the staff, tenuto, accents, marcato, a
//! mordent above a beam whose stems point up, a trill with its auxiliary natural, a tremolo, a
//! turn, fermatas on a note and on a rest, an upward and a downward arpeggio) and changes inside
//! a bar (the cello's tenor clef in bar 6, the key back to C major in the middle of bar 8, then D
//! major at bar 9). Since F2.19a2 it shows tuplets: two triplets of eighths in the cello's bar 5
//! (one under a beam, its number alone; one with a rest, its bracket shown) and a triplet of
//! quarters in the violin's bar 7, written as a ratio below the staff. Since F2.19a3 it shows grace
//! notes in the violin: an acciaccatura in bar 1, two beamed appoggiaturas in bar 3, a
//! *Nachschlag* after the dotted half of bar 4 and one ending the last bar. Since F2.19b1 it shows
//! ties: the violin's across bars 4–5, the cello's G across the end of the first strip (two half
//! ties) and laissez-vibrer ties on the cello's last chord. Since F2.19b2 it shows slurs: over mixed
//! stems, on the noteheads' side of a beam in each direction, and across the end of the first
//! strip. Since F2.19c1 it shows dynamics and hairpins: a chain p < f in the violin's first bars,
//! a diminuendo to mp, a crescendo across the end of the first strip to ff, and in the cello mf,
//! fp and a diminuendo to nothing (niente) with its circle. Since F2.19c2b it shows ottava lines:
//! an 8va over the violin from the middle of bar 3 across the end of the first strip, going on with
//! "(8)" in the second, and an 8vb under the cello's bars 1–2, outside its dynamics. Since F2.19d1
//! it shows the score's words (ADR-0057): a "dolce" in the violin, a "subito p" and a *cresc.*
//! with its dashes across the end of the first strip in the cello. Since F2.20a1 the violin has a
//! second voice in two bars: in bar 6, under the first voice's whole-bar rest (moved up, hanging
//! from a ledger line), quarters with a staccato below the stem and a rest moved down; in bar 10,
//! quarters under the dotted half, the first a second below it (the dotted half moves right, its
//! dot right of both voices). Since F2.20a2b2 the three instruments stand in a bracket (barlines
//! joined through all of them), the violin and the cello also in a sub-bracket, and the piano's
//! brace stands left of both (ADR-0056 R55–R57). It is the picture on which the provisional
//! distances are tuned by eye.
//!
//! ## The page view (step F2.20a3a)
//! A third scene, `engraving-pages`, shows the same document on the first page of the page view:
//! an A4 page with 15 mm margins and 7 mm staves, the bars broken into systems by the optimal
//! line breaking (S3, `notation_layout::breaking`), each system justified to the line width at
//! its own force and ended, before a break, by the courtesy signs of what changes next; the
//! systems stacked from the top margin (`notation_layout::page`). Since F2.20a3b the document has
//! a forced system break before bar 9 (ADR-0059), so the system before it ends with the courtesy
//! key of D major and the cello's courtesy tenor clef.

use orchestra_core_model::{
    Alteration, Arpeggio, Articulation, ArticulationSet, BarId, BaseValue, BreakKind, Clef,
    ClefSign, Document, DocumentBuilder, DynamicLevel, DynamicMark, DynamicPlacement, EventId,
    Fermata, Grace, GraceAttach, GraceKind, GroupKind, HairpinKind, HairpinShape, HairpinStyle,
    Interval, Key, Metronome, Mode, NoteValue, Ornament, OtherDynamic, OttavaKind, Pitch,
    Placement, RestValue, ScorePoint, SlurPlacement, StaffId, Step, TempoMark, Tie, TrackId,
    TraditionalKey, TremoloStrokes, Tuplet, TupletBracket, TupletDisplay, TupletNumber, VoiceId,
};
use orchestra_core_time::{
    BarIndex, Duration, Meter, MeterChange, MeterMap, MeterSymbol, Rational, Tempo,
};
use orchestra_invariant::ok_or_bug;
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::Engraver;
use orchestra_notation_layout::item::Item;
use orchestra_notation_layout::line::{BarInput, PrefixGaps, place};
use orchestra_notation_layout::page::{PageGeometry, PageView};
use orchestra_notation_layout::primitive::{
    Barline, barline, clef, key_signature, staff, time_signature,
};
use orchestra_notation_layout::text::Words;
use orchestra_ui::{ColorToken, DisplayList, Point, Rect, SegmentId, StrokeStyle, record_items};

use crate::screenshots::SceneContext;

/// The size of the specimen scene, logical pixels.
pub(crate) const SPECIMEN_WIDTH: f32 = 1000.0;

/// See [`SPECIMEN_WIDTH`].
pub(crate) const SPECIMEN_HEIGHT: f32 = 700.0;

/// One staff space, logical pixels: 6 px, so a row of fifteen key signatures fits the width (at the
/// screenshots' scale of 2, 12 device pixels: large enough to judge every glyph).
const STAFF_SPACE: f32 = 6.0;

/// The left margin and the gap between rows, staff spaces.
const MARGIN: f32 = 3.0;

/// The vertical distance from one row's top line to the next row's, staff spaces: the staff
/// (4), room for the clefs and ledger-line accidentals above and below.
const ROW: f32 = 11.0;

/// The gap left after a clef, a key signature or a time signature, staff spaces (fixed here; real
/// spacing is F2.18's).
const GAP: f32 = 1.5;

/// A clef, or `None` for a combination the model refuses (never the case for the literal values
/// below; `ok_or_bug` makes a mistake loud in debug builds).
fn clef_of(sign: ClefSign, line: u8, octave: i8) -> Option<Clef> {
    ok_or_bug(Clef::new(sign, line, octave))
}

/// A major key with `fifths` sharps (positive) or flats (negative).
fn key_of(fifths: i8) -> Option<Key> {
    ok_or_bug(TraditionalKey::new(fifths, Mode::Major)).map(Key::Traditional)
}

/// Row 1: every clef on one staff.
fn clefs_row(items: &mut Vec<Item>, top: f32, width: f32) {
    let mut x = MARGIN;
    let clefs = [
        (ClefSign::G, 2, 0),
        (ClefSign::G, 2, -1),
        (ClefSign::G, 2, 1),
        (ClefSign::G, 2, -2),
        (ClefSign::G, 2, 2),
        (ClefSign::G, 1, 0),
        (ClefSign::F, 4, 0),
        (ClefSign::F, 4, -1),
        (ClefSign::F, 4, 1),
        (ClefSign::F, 4, -2),
        (ClefSign::F, 4, 2),
        (ClefSign::F, 3, 0),
        (ClefSign::F, 5, 0),
        (ClefSign::C, 1, 0),
        (ClefSign::C, 2, 0),
        (ClefSign::C, 3, 0),
        (ClefSign::C, 4, 0),
        (ClefSign::C, 5, 0),
        (ClefSign::Percussion, 3, 0),
    ];
    let mut row = Vec::new();
    staff(&mut row, MARGIN, width, None);
    for (sign, line, octave) in clefs {
        if let Some(c) = clef_of(sign, line, octave) {
            x += clef(&mut row, x, c, None) + GAP + 1.0;
        }
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Rows 2–5: the key signatures from −7 to +7 on one clef, separated by barlines.
fn keys_row(items: &mut Vec<Item>, top: f32, width: f32, c: Clef) {
    let mut row = Vec::new();
    staff(&mut row, MARGIN, width, None);
    let mut x = MARGIN + clef(&mut row, MARGIN, c, None) + GAP;
    for fifths in -7..=7 {
        if let Some(key) = key_of(fifths) {
            x += key_signature(&mut row, x, key, c, None) + GAP;
            x += barline(&mut row, x, Barline::Single, &[0.0], None) + GAP;
        }
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Row 6: the theoretical keys −14, −8, +8, +14 on the treble clef.
fn theoretical_row(items: &mut Vec<Item>, top: f32, width: f32) {
    let Some(treble) = clef_of(ClefSign::G, 2, 0) else {
        return;
    };
    let mut row = Vec::new();
    staff(&mut row, MARGIN, width, None);
    let mut x = MARGIN + clef(&mut row, MARGIN, treble, None) + GAP;
    for fifths in [-14, -8, 8, 14] {
        if let Some(key) = key_of(fifths) {
            x += key_signature(&mut row, x, key, treble, None) + GAP;
            x += barline(&mut row, x, Barline::Single, &[0.0], None) + GAP;
        }
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Row 7: time signatures, the last two C and the cut C.
fn meters_row(items: &mut Vec<Item>, top: f32, width: f32) {
    let Some(treble) = clef_of(ClefSign::G, 2, 0) else {
        return;
    };
    let mut row = Vec::new();
    staff(&mut row, MARGIN, width, None);
    let mut x = MARGIN + clef(&mut row, MARGIN, treble, None) + GAP;
    let meters: [(&[u8], u16); 9] = [
        (&[4], 4),
        (&[3], 4),
        (&[2], 2),
        (&[6], 8),
        (&[12], 8),
        (&[5], 4),
        (&[4], 3),
        (&[3, 2, 2], 8),
        (&[2, 2, 3], 16),
    ];
    let numbers = meters.map(|(groups, unit)| (groups, unit, MeterSymbol::Numbers));
    let signs: [(&[u8], u16, MeterSymbol); 2] =
        [(&[4], 4, MeterSymbol::Common), (&[2], 2, MeterSymbol::Cut)];
    for (groups, denominator, symbol) in numbers.into_iter().chain(signs) {
        if let Some(meter) = ok_or_bug(Meter::new(groups, denominator)) {
            let change = MeterChange::new(meter).drawn(symbol);
            x += time_signature(&mut row, x, &change, None) + GAP;
            x += barline(&mut row, x, Barline::Single, &[0.0], None) + GAP;
        }
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Row 8: every barline kind across a system of two staves (8 staff spaces apart).
fn barlines_row(items: &mut Vec<Item>, top: f32, width: f32) {
    let tops = [0.0, 8.0];
    let mut row = Vec::new();
    for &t in &tops {
        let mut one = Vec::new();
        staff(&mut one, MARGIN, width, None);
        row.extend(one.into_iter().map(|i| i.moved(0.0, t)));
    }
    let mut x = MARGIN + 4.0;
    for kind in [
        Barline::Single,
        Barline::Double,
        Barline::Final,
        Barline::RepeatStart,
        Barline::RepeatEnd,
        Barline::RepeatBoth,
    ] {
        x += barline(&mut row, x, kind, &tops, None) + 6.0;
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Records the specimen: a surface background and every row, in one segment.
pub(crate) fn record_engraving_specimen(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
) {
    let width = bounds.width() / STAFF_SPACE - 2.0 * MARGIN;
    let mut items = Vec::new();
    let mut top = MARGIN + 2.0;
    clefs_row(&mut items, top, width);
    for (sign, line) in [
        (ClefSign::G, 2),
        (ClefSign::F, 4),
        (ClefSign::C, 3),
        (ClefSign::C, 4),
    ] {
        top += ROW;
        if let Some(c) = clef_of(sign, line, 0) {
            keys_row(&mut items, top, width, c);
        }
    }
    top += ROW;
    theoretical_row(&mut items, top, width);
    top += ROW;
    meters_row(&mut items, top, width);
    top += ROW;
    barlines_row(&mut items, top, width);
    list.record(SegmentId(1), |rec| {
        rec.fill_rect(bounds, ColorToken::Surface);
        record_items(
            rec,
            &context.faces,
            &items,
            Point::new(bounds.x0, bounds.y0),
            STAFF_SPACE,
            ColorToken::Text,
        );
    });
}

// =================================================================================================
// The continuous view (F2.18b1)
// =================================================================================================

/// The size of the continuous scene, logical pixels.
pub(crate) const CONTINUOUS_WIDTH: f32 = 1200.0;

/// See [`CONTINUOUS_WIDTH`].
pub(crate) const CONTINUOUS_HEIGHT: f32 = 700.0;

/// One staff space in the continuous scene, logical pixels: a usual on-screen size.
const CONTINUOUS_SPACE: f32 = 7.0;

/// The space between the lowest ink of one strip and the highest ink of the next, staff spaces
/// (E4 of F2.20a2a2): the strips stand as close as their ink allows, never on each other.
const STRIP_GAP: f32 = 4.0;

/// A whole-note fraction (literal values below are valid; `ok_or_bug` makes a mistake loud).
fn frac(num: i64, den: i64) -> Option<Duration> {
    ok_or_bug(Rational::new(num, den)).map(Duration::from_rational)
}

/// A pitch from a step, an alteration in semitones and an octave.
fn pitch(step: Step, semitones: i64, octave: i8) -> Option<Pitch> {
    Some(Pitch::new(
        step,
        ok_or_bug(Alteration::chromatic(semitones))?,
        octave,
    ))
}

/// One note or rest of the demonstration: (bar, offset in sixteenths, value, dots, pitches as
/// (step, semitones, octave)); no pitch is a rest.
type Note = (usize, i64, BaseValue, u8, &'static [(Step, i64, i8)]);

/// The violin's part of the demonstration document.
const VIOLIN: &[Note] = &[
    (0, 0, BaseValue::Quarter, 0, &[(Step::G, 0, 4)]),
    (0, 4, BaseValue::Quarter, 0, &[(Step::A, 0, 4)]),
    (0, 8, BaseValue::Quarter, 0, &[(Step::B, 0, 4)]),
    (0, 12, BaseValue::Quarter, 0, &[(Step::C, 0, 5)]),
    (1, 0, BaseValue::Eighth, 0, &[(Step::D, 0, 5)]),
    (1, 2, BaseValue::Eighth, 0, &[(Step::C, 0, 5)]),
    (1, 4, BaseValue::Eighth, 0, &[(Step::B, 0, 4)]),
    (1, 6, BaseValue::Eighth, 0, &[(Step::A, 0, 4)]),
    (1, 8, BaseValue::Eighth, 0, &[(Step::G, 0, 4)]),
    (1, 10, BaseValue::Eighth, 0, &[(Step::F, 1, 4)]),
    (1, 12, BaseValue::Eighth, 0, &[(Step::G, 0, 4)]),
    (1, 14, BaseValue::Eighth, 0, &[(Step::A, 0, 4)]),
    (2, 0, BaseValue::Half, 0, &[(Step::B, 0, 4)]),
    (2, 8, BaseValue::Quarter, 0, &[]),
    (2, 12, BaseValue::Quarter, 0, &[(Step::C, 1, 5)]),
    (3, 0, BaseValue::Half, 1, &[(Step::D, 0, 5)]),
    (3, 12, BaseValue::Quarter, 0, &[(Step::D, 0, 5)]),
    (4, 0, BaseValue::Quarter, 0, &[(Step::D, 0, 5)]),
    (4, 4, BaseValue::Eighth, 0, &[(Step::E, 0, 5)]),
    (4, 6, BaseValue::Eighth, 0, &[(Step::F, 1, 5)]),
    (4, 8, BaseValue::Eighth, 0, &[(Step::G, 0, 5)]),
    (4, 10, BaseValue::Eighth, 0, &[(Step::A, 0, 5)]),
    (4, 12, BaseValue::Quarter, 0, &[(Step::B, 0, 5)]),
    (6, 0, BaseValue::Quarter, 0, &[(Step::G, 0, 5)]),
    (7, 0, BaseValue::Sixteenth, 0, &[(Step::E, 0, 5)]),
    (7, 1, BaseValue::Sixteenth, 0, &[(Step::D, 0, 5)]),
    (7, 2, BaseValue::Sixteenth, 0, &[(Step::C, 0, 5)]),
    (7, 3, BaseValue::Sixteenth, 0, &[(Step::B, 0, 4)]),
    (7, 4, BaseValue::Quarter, 0, &[(Step::A, 0, 4)]),
    (7, 8, BaseValue::Quarter, 0, &[(Step::G, 0, 4)]),
    (
        8,
        0,
        BaseValue::Half,
        0,
        &[(Step::F, 1, 4), (Step::A, 0, 4), (Step::D, 0, 5)],
    ),
    (8, 8, BaseValue::Quarter, 0, &[]),
    (9, 0, BaseValue::Half, 1, &[(Step::D, 0, 5)]),
];

/// The cello's part.
const CELLO: &[Note] = &[
    (0, 0, BaseValue::Whole, 0, &[(Step::G, 0, 2)]),
    (1, 0, BaseValue::Half, 0, &[(Step::G, 0, 2)]),
    (1, 8, BaseValue::Half, 0, &[(Step::D, 0, 3)]),
    (2, 0, BaseValue::Quarter, 0, &[(Step::G, 0, 2)]),
    (2, 4, BaseValue::Quarter, 0, &[(Step::A, 0, 2)]),
    (2, 8, BaseValue::Quarter, 0, &[(Step::B, 0, 2)]),
    (2, 12, BaseValue::Quarter, 0, &[(Step::C, 1, 3)]),
    (3, 0, BaseValue::Half, 0, &[(Step::D, 0, 3)]),
    (3, 8, BaseValue::Half, 0, &[(Step::D, 0, 2)]),
    (5, 0, BaseValue::Quarter, 0, &[(Step::G, 0, 2)]),
    (5, 4, BaseValue::Quarter, 0, &[(Step::B, 0, 2)]),
    (5, 8, BaseValue::Quarter, 0, &[(Step::D, 0, 3)]),
    (5, 12, BaseValue::Quarter, 0, &[(Step::G, 0, 3)]),
    (6, 0, BaseValue::Half, 1, &[(Step::C, 0, 3)]),
    (7, 0, BaseValue::Half, 1, &[(Step::G, 0, 2)]),
    (8, 0, BaseValue::Half, 1, &[(Step::D, 0, 4)]),
    (
        9,
        0,
        BaseValue::Half,
        1,
        &[(Step::D, 0, 4), (Step::F, 1, 4)],
    ),
];

/// The piano's upper staff (F2.20a2a2): quarters, chords and held notes under the violin's and
/// cello's bars, so its dynamics (written on this staff) stand between its two staves.
const PIANO_UPPER: &[Note] = &[
    (0, 0, BaseValue::Quarter, 0, &[(Step::G, 0, 4)]),
    (0, 4, BaseValue::Quarter, 0, &[(Step::B, 0, 4)]),
    (0, 8, BaseValue::Quarter, 0, &[(Step::D, 0, 5)]),
    (0, 12, BaseValue::Quarter, 0, &[(Step::B, 0, 4)]),
    (
        1,
        0,
        BaseValue::Half,
        0,
        &[(Step::B, 0, 4), (Step::D, 0, 5)],
    ),
    (
        1,
        8,
        BaseValue::Half,
        0,
        &[(Step::A, 0, 4), (Step::C, 0, 5)],
    ),
    (2, 0, BaseValue::Quarter, 0, &[(Step::G, 0, 4)]),
    (2, 4, BaseValue::Quarter, 0, &[(Step::A, 0, 4)]),
    (2, 8, BaseValue::Quarter, 0, &[(Step::B, 0, 4)]),
    (2, 12, BaseValue::Quarter, 0, &[(Step::C, 0, 5)]),
    (3, 0, BaseValue::Whole, 0, &[(Step::D, 0, 5)]),
    (4, 0, BaseValue::Quarter, 0, &[(Step::B, 0, 4)]),
    (4, 4, BaseValue::Quarter, 0, &[(Step::C, 0, 5)]),
    (4, 8, BaseValue::Quarter, 0, &[(Step::D, 0, 5)]),
    (4, 12, BaseValue::Quarter, 0, &[(Step::E, 0, 5)]),
    (
        5,
        0,
        BaseValue::Whole,
        0,
        &[(Step::G, 0, 4), (Step::B, 0, 4), (Step::D, 0, 5)],
    ),
    (6, 0, BaseValue::Half, 1, &[(Step::E, 0, 5)]),
    (7, 0, BaseValue::Quarter, 0, &[(Step::C, 0, 5)]),
    (7, 4, BaseValue::Quarter, 0, &[(Step::B, 0, 4)]),
    (7, 8, BaseValue::Quarter, 0, &[(Step::A, 0, 4)]),
    (
        8,
        0,
        BaseValue::Half,
        1,
        &[(Step::F, 1, 4), (Step::A, 0, 4), (Step::D, 0, 5)],
    ),
    (9, 0, BaseValue::Half, 1, &[(Step::D, 0, 5)]),
];

/// The piano's lower staff (F2.20a2a2): held notes and fifths in the bass.
const PIANO_LOWER: &[Note] = &[
    (
        0,
        0,
        BaseValue::Whole,
        0,
        &[(Step::G, 0, 2), (Step::D, 0, 3)],
    ),
    (1, 0, BaseValue::Half, 0, &[(Step::G, 0, 2)]),
    (1, 8, BaseValue::Half, 0, &[(Step::D, 0, 3)]),
    (2, 0, BaseValue::Whole, 0, &[(Step::C, 0, 3)]),
    (3, 0, BaseValue::Whole, 0, &[(Step::D, 0, 3)]),
    (4, 0, BaseValue::Whole, 0, &[(Step::G, 0, 2)]),
    (
        5,
        0,
        BaseValue::Whole,
        0,
        &[(Step::G, 0, 2), (Step::D, 0, 3)],
    ),
    (6, 0, BaseValue::Half, 1, &[(Step::C, 0, 3)]),
    (7, 0, BaseValue::Half, 1, &[(Step::G, 0, 2)]),
    (8, 0, BaseValue::Half, 1, &[(Step::D, 0, 3)]),
    (
        9,
        0,
        BaseValue::Half,
        1,
        &[(Step::D, 0, 3), (Step::A, 0, 3)],
    ),
];

/// The demonstration score alone (F2.21a2): the document of [`demo_document`], for the main
/// window's `score-window` scene, which opens it as the project.
pub(crate) fn demo_score() -> Option<Document> {
    demo_document().map(|(document, _)| document)
}

/// Builds the demonstration document: ten bars for violin, cello and piano (see the module docs).
/// Returns the document and its four staves, top to bottom (the piano's two last). `None` only if
/// a literal below were invalid, which `ok_or_bug` reports in debug builds.
fn demo_document() -> Option<(Document, [StaffId; 4])> {
    let four = ok_or_bug(Meter::new(&[4], 4))?;
    let three = ok_or_bug(Meter::new(&[3], 4))?;
    let mut meters = ok_or_bug(MeterMap::new(MeterChange::new(four)))?;
    ok_or_bug(meters.set_meter_change(BarIndex::new(6), MeterChange::new(three)))?;
    let tempo = ok_or_bug(Tempo::new(
        frac(1, 4)?,
        ok_or_bug(Rational::from_integer(96))?,
    ))?;
    let mut b = ok_or_bug(DocumentBuilder::new(
        meters,
        ok_or_bug(TempoMark::immediate(None, Metronome::shown(tempo)))?,
        ok_or_bug(Key::traditional(1, Mode::Major))?,
    ))?;
    let bars: Vec<BarId> = (0..10)
        .map(|_| ok_or_bug(b.add_bar()))
        .collect::<Option<Vec<_>>>()?;
    let unison = Interval::new(0, Rational::ZERO);
    let mut parts: Vec<(VoiceId, StaffId)> = Vec::new();
    // The names are the document's own text, as a user writing in English would have it: the
    // screenshots are always in en-US (CLAUDE.md §8). The short ones stand before the systems after
    // the first (F2.22e3a).
    for (name, short, clef) in [
        ("Violin", "Vln.", Clef::TREBLE),
        ("Cello", "Vc.", Clef::BASS),
    ] {
        let track = ok_or_bug(b.add_instrument_track(name, unison, &[clef]))?;
        ok_or_bug(b.set_instrument_abbreviation(track, short))?;
        let instrument = b.document().track(track)?.instrument();
        parts.push((
            instrument.voices().first()?.id(),
            instrument.staves().first()?.id(),
        ));
    }
    let [(violin, violin_staff), (cello, cello_staff)] =
        <[(VoiceId, StaffId); 2]>::try_from(parts).ok()?;
    ok_or_bug(b.add_key_change(
        *bars.get(8)?,
        Duration::ZERO,
        ok_or_bug(Key::traditional(2, Mode::Major))?,
    ))?;
    ok_or_bug(b.add_clef_change(
        cello_staff,
        *bars.get(8)?,
        Duration::ZERO,
        ok_or_bug(Clef::new(ClefSign::C, 4, 0))?,
    ))?;

    ok_or_bug(b.add_clef_change(
        cello_staff,
        *bars.get(5)?,
        frac(3, 4)?,
        ok_or_bug(Clef::new(ClefSign::C, 4, 0))?,
    ))?;
    ok_or_bug(b.add_key_change(
        *bars.get(7)?,
        frac(1, 2)?,
        ok_or_bug(Key::traditional(0, Mode::Major))?,
    ))?;

    let events = fill_notes(&mut b, &bars, violin, cello)?;
    add_marks(&mut b, &events)?;
    add_tuplets(&mut b, &bars, violin, cello)?;
    add_graces(&mut b, &bars, violin)?;
    add_dynamics(&mut b, &bars, [violin_staff, cello_staff])?;
    add_ottavas(&mut b, &bars, [violin_staff, cello_staff])?;
    add_second_voice(&mut b, &bars, violin_staff)?;
    ok_or_bug(b.add_rest(
        Placement::new(violin, *bars.get(5)?, Duration::ZERO),
        RestValue::WholeBar,
    ))?;
    let [piano_upper, piano_lower] = add_piano(&mut b, &bars)?;
    // The instrument groups (F2.20a2b2, ADR-0058): a bracket over the three instruments, barlines
    // joined, and a sub-bracket over the violin and the cello. The piano's brace stands left of
    // both (choice G5 = A), which is what the owner checks by eye here.
    let tracks: Vec<TrackId> = b
        .document()
        .tracks()
        .iter()
        .map(orchestra_core_model::Track::id)
        .collect();
    let [violin_track, cello_track, piano_track] = <[TrackId; 3]>::try_from(tracks).ok()?;
    ok_or_bug(b.add_group(GroupKind::BRACKET, violin_track, piano_track))?;
    ok_or_bug(b.add_group(GroupKind::SubBracket, violin_track, cello_track))?;
    // A forced system break before bar 9 (F2.20a3b, ADR-0059, B10), where the key turns to D major
    // and the cello's clef changes: the page view's system before it ends with the courtesy key
    // and clef, which the owner checks by eye in `engraving-pages`. Added last, so every other ID
    // stays what it was; the continuous views ignore it.
    ok_or_bug(b.add_break(*bars.get(8)?, BreakKind::System))?;
    Some((
        ok_or_bug(b.build())?,
        [violin_staff, cello_staff, piano_upper, piano_lower],
    ))
}

/// Adds the piano of the demonstration (F2.20a2a2): one instrument with a treble and a bass staff,
/// one voice on each ([`PIANO_UPPER`], [`PIANO_LOWER`]), and dynamics and hairpins written on its
/// upper staff, which the row places between its two staves (E3). Returns the two staves, top
/// first. `None` only if a literal were invalid (loud in debug builds).
fn add_piano(b: &mut DocumentBuilder, bars: &[BarId]) -> Option<[StaffId; 2]> {
    let unison = Interval::new(0, Rational::ZERO);
    let track = ok_or_bug(b.add_instrument_track("Piano", unison, &[Clef::TREBLE, Clef::BASS]))?;
    ok_or_bug(b.set_instrument_abbreviation(track, "Pno."))?;
    let instrument = b.document().track(track)?.instrument();
    let id = instrument.id();
    // An instrument made with its voices has one per staff, in the staves' order.
    let voices: Vec<VoiceId> = instrument
        .voices()
        .iter()
        .map(orchestra_core_model::Voice::id)
        .collect();
    let staves: Vec<StaffId> = instrument
        .staves()
        .iter()
        .map(orchestra_core_model::Staff::id)
        .collect();
    let (&[upper_voice, lower_voice], &[upper, lower]) = (voices.as_slice(), staves.as_slice())
    else {
        return None;
    };
    for (voice, list) in [(upper_voice, PIANO_UPPER), (lower_voice, PIANO_LOWER)] {
        for &(bar, sixteenths, base, dots, pitches) in list {
            let at = Placement::new(voice, *bars.get(bar)?, frac(sixteenths, 16)?);
            let value = ok_or_bug(NoteValue::new(base, dots))?;
            let pitches = pitches
                .iter()
                .map(|&(s, a, o)| pitch(s, a, o))
                .collect::<Option<Vec<_>>>()?;
            ok_or_bug(b.add_chord(at, value, &pitches))?;
        }
    }
    let point = |bar: usize, sixteenths: i64| -> Option<ScorePoint> {
        Some(ScorePoint::new(*bars.get(bar)?, frac(sixteenths, 16)?))
    };
    let placement = DynamicPlacement::instrument(upper);
    for ((bar, at), level) in [
        ((0, 0), DynamicLevel::Mf),
        ((3, 0), DynamicLevel::F),
        ((5, 0), DynamicLevel::P),
        ((8, 0), DynamicLevel::Mp),
    ] {
        ok_or_bug(b.add_dynamic(id, point(bar, at)?, placement, DynamicMark::Level(level)))?;
    }
    for (from, to, shape) in [
        ((2, 0), (3, 0), HairpinShape::CRESCENDO),
        ((4, 0), (5, 0), HairpinShape::DIMINUENDO),
    ] {
        ok_or_bug(b.add_hairpin(
            id,
            point(from.0, from.1)?,
            point(to.0, to.1)?,
            placement,
            shape,
        ))?;
    }
    Some([upper, lower])
}

/// One quarter of the violin's second voice: (bar index, offset in quarters, pitch as (step,
/// semitones, octave), none for a rest).
type SecondVoiceNote = (usize, i64, Option<(Step, i64, i8)>);

/// Writes the violin's second voice (F2.20a1; see the module docs): bar 6 (index 5) under the
/// first voice's whole-bar rest, bar 10 (index 9, in D major) under its dotted half. `None` only
/// if a literal were invalid (loud in debug builds).
fn add_second_voice(b: &mut DocumentBuilder, bars: &[BarId], staff: StaffId) -> Option<()> {
    let voice = ok_or_bug(b.add_voice(staff))?;
    let quarter = NoteValue::plain(BaseValue::Quarter);
    let notes: [SecondVoiceNote; 7] = [
        // Under the 8va that goes on into bar 6: written an octave lower, G4 A4 B4 on the staff.
        (5, 0, Some((Step::G, 0, 5))),
        (5, 1, Some((Step::A, 0, 5))),
        (5, 2, None),
        (5, 3, Some((Step::B, 0, 5))),
        (9, 0, Some((Step::C, 1, 5))),
        (9, 1, Some((Step::B, 0, 4))),
        (9, 2, Some((Step::A, 0, 4))),
    ];
    for (bar, quarters, note) in notes {
        let at = Placement::new(voice, *bars.get(bar)?, frac(quarters, 4)?);
        match note {
            None => {
                ok_or_bug(b.add_rest(at, RestValue::Value(quarter)))?;
            }
            Some((step, semitones, octave)) => {
                let ids = ok_or_bug(b.add_chord(at, quarter, &[pitch(step, semitones, octave)?]))?;
                // A staccato on bar 6's A, drawn below the stem of the lower voice.
                if bar == 5 && quarters == 1 {
                    ok_or_bug(b.set_articulations(
                        ids.event,
                        ArticulationSet::EMPTY.with(Articulation::Staccato),
                    ))?;
                }
            }
        }
    }
    Some(())
}

/// The events of the demonstration, by (violin?, bar, offset in sixteenths).
type Events = Vec<((bool, usize, i64), EventId)>;

/// Writes the two parts of the demonstration into the builder, with the violin's tie from bar 3
/// into bar 4, and returns every event. `None` only if a literal were invalid (loud in debug
/// builds).
fn fill_notes(
    b: &mut DocumentBuilder,
    bars: &[BarId],
    violin: VoiceId,
    cello: VoiceId,
) -> Option<Events> {
    let mut events = Events::new();
    let mut tie_from = None;
    for (voice, list) in [(violin, VIOLIN), (cello, CELLO)] {
        for &(bar, sixteenths, base, dots, pitches) in list {
            let at = Placement::new(voice, *bars.get(bar)?, frac(sixteenths, 16)?);
            let value = ok_or_bug(NoteValue::new(base, dots))?;
            let key = (voice == violin, bar, sixteenths);
            if pitches.is_empty() {
                events.push((key, ok_or_bug(b.add_rest(at, RestValue::Value(value)))?));
            } else {
                let pitches = pitches
                    .iter()
                    .map(|&(s, a, o)| pitch(s, a, o))
                    .collect::<Option<Vec<_>>>()?;
                let ids = ok_or_bug(b.add_chord(at, value, &pitches))?;
                events.push((key, ids.event));
                // The violin's D5 of bar 3, beat 4 ties into bar 4.
                if voice == violin && bar == 3 && sixteenths == 12 {
                    tie_from = ids.notes.first().copied();
                } else if voice == violin
                    && bar == 4
                    && sixteenths == 0
                    && let (Some(from), Some(&to)) = (tie_from, ids.notes.first())
                {
                    ok_or_bug(b.set_tie(from, Tie::To(to)))?;
                }
            }
        }
    }
    Some(events)
}

/// Writes the tuplets of the demonstration (F2.19a2): in the cello's bar 5, a triplet of eighths
/// under one beam (its number alone) and one with a rest in the middle (its bracket shown), then a
/// half note; in the violin's bar 7, a triplet of quarters written as a ratio with its bracket,
/// stems down, so below the staff. `None` only if a literal were invalid (loud in debug builds).
fn add_tuplets(
    b: &mut DocumentBuilder,
    bars: &[BarId],
    violin: VoiceId,
    cello: VoiceId,
) -> Option<()> {
    let eighth = NoteValue::plain(BaseValue::Eighth);
    let quarter = NoteValue::plain(BaseValue::Quarter);
    let auto = TupletDisplay {
        bracket: TupletBracket::Auto,
        number: TupletNumber::Actual,
    };
    let ratio = TupletDisplay {
        bracket: TupletBracket::Shown,
        number: TupletNumber::Ratio,
    };
    // Cello, bar 5: two triplets of eighths (each eighth 1/12), then a half note.
    let bar = *bars.get(4)?;
    for (start, notes) in [
        (
            frac(0, 1)?,
            [Some((Step::G, 2)), Some((Step::B, 2)), Some((Step::D, 3))],
        ),
        (frac(1, 4)?, [Some((Step::G, 3)), None, Some((Step::D, 3))]),
    ] {
        let t = ok_or_bug(b.add_tuplet(
            cello,
            ok_or_bug(Tuplet::new(3, 2, eighth))?.with_display(auto),
            None,
        ))?;
        for (k, note) in notes.into_iter().enumerate() {
            let offset = ok_or_bug(start.checked_add(frac(i64::try_from(k).ok()?, 12)?))?;
            let at = Placement::new(cello, bar, offset).in_tuplet(t);
            match note {
                Some((step, octave)) => {
                    ok_or_bug(b.add_chord(at, eighth, &[pitch(step, 0, octave)?]))?;
                }
                None => {
                    ok_or_bug(b.add_rest(at, RestValue::Value(eighth)))?;
                }
            }
        }
    }
    let half = ok_or_bug(b.add_chord(
        Placement::new(cello, bar, frac(1, 2)?),
        NoteValue::plain(BaseValue::Half),
        &[pitch(Step::G, 0, 2)?],
    ))?;
    // That G ties into the G of bar 6, across the end of the first strip (F2.19b1): half a tie
    // runs to the strip's end, another comes into the second strip.
    let next = b
        .document()
        .voice(cello)?
        .1
        .events_at(BarIndex::new(5))
        .first()?
        .event()
        .chord()?
        .notes()
        .next()?
        .id();
    ok_or_bug(b.set_tie(*half.notes.first()?, Tie::To(next)))?;
    // Violin, bar 7 (3/4): after the quarter on beat 1, a triplet of quarters (each 1/6).
    let bar = *bars.get(6)?;
    let t = ok_or_bug(b.add_tuplet(
        violin,
        ok_or_bug(Tuplet::new(3, 2, quarter))?.with_display(ratio),
        None,
    ))?;
    for (k, step) in [Step::F, Step::E, Step::D].into_iter().enumerate() {
        let offset = ok_or_bug(frac(1, 4)?.checked_add(frac(i64::try_from(k).ok()?, 6)?))?;
        let at = Placement::new(violin, bar, offset).in_tuplet(t);
        ok_or_bug(b.add_chord(at, quarter, &[pitch(step, 0, 5)?]))?;
    }
    Some(())
}

/// Writes the grace notes of the demonstration (F2.19a3), all in the violin: an acciaccatura (a
/// small eighth with its slash) before the A of bar 1; two appoggiaturas under a small beam before
/// the C♯ of bar 3; a *Nachschlag* of two sixteenths after the dotted half of bar 4, just before
/// the next note; and one ending the last bar, right of its last note. `None` only if a literal
/// were invalid (loud in debug builds).
fn add_graces(b: &mut DocumentBuilder, bars: &[BarId], violin: VoiceId) -> Option<()> {
    let eighth = NoteValue::plain(BaseValue::Eighth);
    let sixteenth = NoteValue::plain(BaseValue::Sixteenth);
    let before = |kind| Grace {
        kind,
        attach: GraceAttach::Before,
    };
    let after = Grace {
        kind: GraceKind::Appoggiatura,
        attach: GraceAttach::After,
    };
    let grace = |b: &mut DocumentBuilder, bar: usize, at: Duration, g, value, step, o| {
        let place = Placement::new(violin, *bars.get(bar)?, at);
        ok_or_bug(b.add_grace_chord(place, g, value, &[pitch(step, 0, o)?]))
    };
    grace(
        b,
        0,
        frac(1, 4)?,
        before(GraceKind::Acciaccatura),
        eighth,
        Step::B,
        4,
    )?;
    for (step, octave) in [(Step::D, 5), (Step::B, 4)] {
        grace(
            b,
            2,
            frac(3, 4)?,
            before(GraceKind::Appoggiatura),
            sixteenth,
            step,
            octave,
        )?;
    }
    for (step, octave) in [(Step::C, 5), (Step::D, 5)] {
        grace(b, 3, frac(3, 4)?, after, sixteenth, step, octave)?;
    }
    // The last bar is in 3/4: its dotted half ends the bar.
    grace(b, 9, frac(3, 4)?, after, eighth, Step::C, 5)?;
    Some(())
}

/// Puts the marks of the demonstration on its events (F2.19a1): one of each rule to check by eye.
/// `None` only if an event or a literal were missing (loud in debug builds).
fn add_marks(b: &mut DocumentBuilder, events: &Events) -> Option<()> {
    let at = |violin: bool, bar: usize, sixteenths: i64| {
        events
            .iter()
            .find(|(k, _)| *k == (violin, bar, sixteenths))
            .map(|(_, e)| *e)
    };
    let set = |list: &[Articulation]| list.iter().copied().collect::<ArticulationSet>();
    // Bar 1: staccato in a space, tenuto, accent outside the staff, marcato with staccato on a
    // stem-down note.
    ok_or_bug(b.set_articulations(at(true, 0, 0)?, set(&[Articulation::Staccato])))?;
    ok_or_bug(b.set_articulations(at(true, 0, 4)?, set(&[Articulation::Tenuto])))?;
    ok_or_bug(b.set_articulations(at(true, 0, 8)?, set(&[Articulation::Accent])))?;
    ok_or_bug(b.set_articulations(
        at(true, 0, 12)?,
        set(&[Articulation::Marcato, Articulation::Staccato]),
    ))?;
    // Bar 2: staccatos above a stem-down beam, a mordent above a stem-up beam.
    for sixteenths in [0, 2, 4, 6] {
        ok_or_bug(b.set_articulations(at(true, 1, sixteenths)?, set(&[Articulation::Staccato])))?;
    }
    ok_or_bug(b.set_ornament(at(true, 1, 10)?, Some(Ornament::Mordent)))?;
    // Bar 3: a trill with its auxiliary natural (C natural above B in G major).
    ok_or_bug(b.set_ornament(
        at(true, 2, 0)?,
        Some(Ornament::Trill {
            auxiliary: Some(Alteration::NATURAL),
        }),
    ))?;
    // Bar 7: a turn; bar 8: a tremolo of two strokes.
    ok_or_bug(b.set_ornament(at(true, 6, 0)?, Some(Ornament::Turn)))?;
    ok_or_bug(b.set_ornament(
        at(true, 7, 8)?,
        Some(Ornament::Tremolo(ok_or_bug(TremoloStrokes::new(2))?)),
    ))?;
    // Bar 9: an upward arpeggio on the violin's chord, a fermata on its rest; bar 10: a
    // downward arpeggio on the cello's chord and a fermata on the violin's last note.
    ok_or_bug(b.set_arpeggio(at(true, 8, 0)?, Some(Arpeggio::Up)))?;
    ok_or_bug(b.set_fermata(at(true, 8, 8)?, Some(Fermata::Normal)))?;
    ok_or_bug(b.set_arpeggio(at(false, 9, 0)?, Some(Arpeggio::Down)))?;
    // Slurs (F2.19b2): over bar 1's mixed stems (above), over bar 2's first beam (stems down:
    // above, on the noteheads' side) and its second (stems up: below), and from bar 5 into
    // bar 7, across the end of the first strip.
    for (from, to) in [
        ((0, 0), (0, 12)),
        ((1, 0), (1, 6)),
        ((1, 8), (1, 14)),
        ((4, 4), (6, 0)),
    ] {
        ok_or_bug(b.add_slur(
            at(true, from.0, from.1)?,
            at(true, to.0, to.1)?,
            SlurPlacement::Auto,
        ))?;
    }
    // The cello's last chord rings on (F2.19b1): two laissez-vibrer ties, split above and below.
    let ring: Vec<_> = b
        .document()
        .event(at(false, 9, 0)?)?
        .event()
        .chord()?
        .notes()
        .map(orchestra_core_model::Note::id)
        .collect();
    for note in ring {
        ok_or_bug(b.set_tie(note, Tie::LetRing))?;
    }
    ok_or_bug(b.set_fermata(at(true, 9, 0)?, Some(Fermata::Normal)))?;
    Some(())
}

/// Puts the dynamics and hairpins of the demonstration (F2.19c1): in the violin a chain p < f over
/// bar 1 into bar 2, a diminuendo to mp over bar 3, and a crescendo from bar 5 across the end of
/// the first strip to ff at bar 7; in the cello mf at the start, fp at bar 7 and a diminuendo to
/// nothing (niente) under its last chords. `None` only if a literal were invalid (loud in debug
/// builds).
fn add_dynamics(b: &mut DocumentBuilder, bars: &[BarId], staves: [StaffId; 2]) -> Option<()> {
    let point = |bar: usize, sixteenths: i64| -> Option<ScorePoint> {
        Some(ScorePoint::new(*bars.get(bar)?, frac(sixteenths, 16)?))
    };
    for (k, staff) in staves.into_iter().enumerate() {
        let instrument = b.document().staff(staff)?.0.id();
        let placement = DynamicPlacement::instrument(staff);
        let (dynamics, hairpins): (&[_], &[_]) = if k == 0 {
            (
                &[
                    ((0, 0), DynamicMark::Level(DynamicLevel::P)),
                    ((1, 0), DynamicMark::Level(DynamicLevel::F)),
                    ((3, 0), DynamicMark::Level(DynamicLevel::Mp)),
                    ((6, 0), DynamicMark::Level(DynamicLevel::Ff)),
                    // A free-text dynamic of words only (F2.19d1): set in the text face.
                    (
                        (8, 0),
                        DynamicMark::Other(ok_or_bug(OtherDynamic::new("dolce", None))?),
                    ),
                ],
                &[
                    ((0, 0), (1, 0), HairpinShape::CRESCENDO),
                    ((2, 0), (3, 0), HairpinShape::DIMINUENDO),
                    ((4, 4), (6, 0), HairpinShape::CRESCENDO),
                ],
            )
        } else {
            (
                &[
                    ((0, 0), DynamicMark::Level(DynamicLevel::Mf)),
                    // A word and a dynamic letter (F2.19d1): "subito" in the text face, the p
                    // from Bravura, centred on the note.
                    (
                        (3, 0),
                        DynamicMark::Other(ok_or_bug(OtherDynamic::new(
                            "subito p",
                            Some(DynamicLevel::P),
                        ))?),
                    ),
                    ((6, 0), DynamicMark::Fp),
                ],
                &[
                    // A crescendo written as text, across the end of the first strip (F2.19d1).
                    (
                        (3, 8),
                        (6, 0),
                        HairpinShape {
                            kind: HairpinKind::Crescendo,
                            style: HairpinStyle::Text,
                            niente: false,
                        },
                    ),
                    (
                        (8, 0),
                        (9, 12),
                        HairpinShape {
                            niente: true,
                            ..HairpinShape::DIMINUENDO
                        },
                    ),
                ],
            )
        };
        for ((bar, at), mark) in dynamics {
            ok_or_bug(b.add_dynamic(instrument, point(*bar, *at)?, placement, mark.clone()))?;
        }
        for (from, to, shape) in hairpins {
            ok_or_bug(b.add_hairpin(
                instrument,
                point(from.0, from.1)?,
                point(to.0, to.1)?,
                placement,
                *shape,
            ))?;
        }
    }
    Some(())
}

/// Puts the ottava lines of the demonstration (F2.19c2b): an 8va over the violin from the middle of
/// bar 3 to the middle of bar 7, across the end of the first strip, and an 8vb under the cello's
/// bars 1 and 2. The notes do not change: the lines only move where they are drawn. `None` only if
/// a literal were invalid (loud in debug builds).
fn add_ottavas(b: &mut DocumentBuilder, bars: &[BarId], staves: [StaffId; 2]) -> Option<()> {
    let point = |bar: usize, sixteenths: i64| -> Option<ScorePoint> {
        Some(ScorePoint::new(*bars.get(bar)?, frac(sixteenths, 16)?))
    };
    let [violin, cello] = staves;
    ok_or_bug(b.add_ottava(violin, point(3, 8)?, point(7, 8)?, OttavaKind::OttavaAlta))?;
    ok_or_bug(b.add_ottava(cello, point(1, 0)?, point(3, 0)?, OttavaKind::OttavaBassa))?;
    Some(())
}

/// Records the continuous scene: two strips of five bars, each placed at the natural force. The
/// row spaces its staves (F2.20a2a2) and says how far its ink reaches: each strip starts
/// [`STRIP_GAP`] below the previous one's lowest ink (E4).
pub(crate) fn record_engraving_continuous(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
) {
    let Some((doc, staves)) = demo_document() else {
        return;
    };
    // The incremental engine engraves the cells (S1) and the columns (S2) once (F2.18b2a); the
    // scene only reads them.
    let engraver = Engraver::new(&doc, Options::default());
    let mut placed = Vec::new();
    // The shaper of the score's words, shared by both strips (F2.19d1): each word shaped once.
    let mut words = Words::new(&context.faces);
    // Where the next strip's highest ink may start, staff spaces from the scene's top.
    let mut next_ink_top = MARGIN;
    for range in [0..5usize, 5..10] {
        let inputs: Vec<BarInput<'_>> = range
            .filter_map(|b| {
                let bar = *engraver.bars().get(b)?;
                Some(BarInput {
                    bar: BarIndex::new(u32::try_from(b).ok()?),
                    cells: staves
                        .iter()
                        .filter_map(|staff| engraver.cell(*staff, bar))
                        .collect(),
                    columns: engraver.columns(bar)?,
                })
            })
            .collect();
        let row = place(
            &doc,
            &mut words,
            &staves,
            &inputs,
            1.0,
            PrefixGaps::default(),
            engraver.options(),
        );
        // The strip's first top line: its highest ink right below the margin, or
        // `STRIP_GAP` below the previous strip's lowest ink.
        let (ink_top, ink_bottom) = row.ink_extent();
        let top = next_ink_top - ink_top;
        next_ink_top = top + ink_bottom + STRIP_GAP;
        placed.push((top, row));
    }
    list.record(SegmentId(1), |rec| {
        rec.fill_rect(bounds, ColorToken::Surface);
        for (top, row) in &placed {
            for bar in row {
                // Each staff's items at its own top line, as the row spaced them.
                for (items, staff_top) in bar.staves.iter().zip(&row.staff_tops) {
                    let origin = Point::new(
                        bounds.x0 + (MARGIN + bar.x) * CONTINUOUS_SPACE,
                        bounds.y0 + (top + staff_top) * CONTINUOUS_SPACE,
                    );
                    record_items(
                        rec,
                        &context.faces,
                        items,
                        origin,
                        CONTINUOUS_SPACE,
                        ColorToken::Text,
                    );
                }
            }
        }
    });
}

// The page view (F2.20a3a)
// =================================================================================================

/// The size of the page scene, logical pixels: one A4 page at [`PAGE_SCALE`] with a margin of
/// [`PAGE_BACKDROP`] around it.
pub(crate) const PAGES_WIDTH: f32 = 210.0 * PAGE_SCALE + 2.0 * PAGE_BACKDROP;

/// See [`PAGES_WIDTH`].
pub(crate) const PAGES_HEIGHT: f32 = 297.0 * PAGE_SCALE + 2.0 * PAGE_BACKDROP;

/// Logical pixels per millimetre of the page: a 7 mm staff is 24.5 pixels high, a staff space
/// 6.125 pixels, about the continuous scene's size.
const PAGE_SCALE: f32 = 3.5;

/// The backdrop around the page, logical pixels.
const PAGE_BACKDROP: f32 = 24.0;

/// Records the page scene: the demonstration document on the page view's first page (A4, 15 mm
/// margins, 7 mm staves: `PageGeometry::default`), broken into systems by the optimal line
/// breaking (S3), each system placed at its force and ended by the courtesy signs of a break,
/// the systems stacked from the top margin (F2.20a3a, decisions P1–P6). Not in the guides: like
/// the other engraving scenes, it is for checking the engraving by eye.
pub(crate) fn record_engraving_pages(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let Some((doc, _)) = demo_document() else {
        return;
    };
    let engraver = Engraver::new(&doc, Options::default());
    let mut words = Words::new(&context.faces);
    let geometry = PageGeometry::default();
    let view = PageView::new(&doc, &engraver, &mut words, geometry, PrefixGaps::default());
    // Logical pixels per staff space, and the page's corner.
    let space = geometry.space() * PAGE_SCALE;
    let page = Rect::new(
        bounds.x0 + PAGE_BACKDROP,
        bounds.y0 + PAGE_BACKDROP,
        bounds.x0 + PAGE_BACKDROP + geometry.width * PAGE_SCALE,
        bounds.y0 + PAGE_BACKDROP + geometry.height * PAGE_SCALE,
    );
    // The content area's corner: inside the left and top margins.
    let left = page.x0 + geometry.margins.left * PAGE_SCALE;
    let top = page.y0 + geometry.margins.top * PAGE_SCALE;
    list.record(SegmentId(1), |rec| {
        // The scene's surface (every screenshot's corner is the theme's surface, ADR-0041 S3),
        // the page outlined on it; the white paper of ADR-0014 §4 comes with the view (F2.21).
        rec.fill_rect(bounds, ColorToken::Surface);
        rec.stroke_rect(page, StrokeStyle::new(1.0), ColorToken::Border);
        let Some(first) = view.pages().first() else {
            return;
        };
        for (system, system_top) in view
            .systems()
            .get(first.systems.clone())
            .unwrap_or_default()
            .iter()
            .zip(&first.tops)
        {
            // The specimen's page view is eager: every system is placed (one that were not would
            // simply be left out).
            let Some(row) = system.row.as_ref() else {
                continue;
            };
            for bar in row {
                // Each staff's items at its own top line, as the row spaced them.
                for (items, staff_top) in bar.staves.iter().zip(&row.staff_tops) {
                    let origin =
                        Point::new(left + bar.x * space, top + (system_top + staff_top) * space);
                    record_items(rec, &context.faces, items, origin, space, ColorToken::Text);
                }
            }
        }
    });
}
