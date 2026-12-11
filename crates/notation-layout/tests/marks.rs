// SPDX-License-Identifier: GPL-3.0-or-later

//! The marks on chords and rests and the changes inside a bar (step F2.19a1), against the rules
//! chosen by the owner (Gould, *Behind Bars*; precision "Chord marks" of ADR-0056). Each test
//! builds a one-bar document with the mark under test and checks where the cell puts it; the
//! expected positions are worked out by hand from the rule, in staff spaces (y downwards from the
//! top line, so the treble staff's A4 space is at y = 2.5).

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, Arpeggio, Articulation, ArticulationSet, BarId, BaseValue, Clef, ClefSign,
    Document, DocumentBuilder, EventId, Fermata, Interval, Key, Metronome, Mode, NoteValue,
    Ornament, Pitch, Placement, RestValue, StaffId, Step, TempoMark, TremoloStrokes, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::marks::MARK_PADDING;
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PrefixGaps, place};
use orchestra_notation_layout::smufl::Glyph;

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn natural(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A one-staff document in 4/4 being built, with two bars.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The only voice.
    voice: VoiceId,
    /// The only staff (treble clef).
    staff: StaffId,
    /// The two bars.
    bars: Vec<BarId>,
}

impl Doc {
    /// An empty document in C major (`fifths` 0) or another key.
    fn new(fifths: i8) -> Self {
        let meter = Meter::new(&[4], 4).expect("4/4");
        let map = MeterMap::new(MeterChange::new(meter)).expect("map");
        let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
        let mut builder = DocumentBuilder::new(
            map,
            TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
            Key::traditional(fifths, Mode::Major).expect("key"),
        )
        .expect("builder");
        let bars = (0..2).map(|_| builder.add_bar().expect("bar")).collect();
        let track = builder
            .add_instrument_track("Flute", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
            .expect("track");
        let instrument = builder.document().track(track).expect("track").instrument();
        let voice = instrument.voices().first().expect("voice").id();
        let staff = instrument.staves().first().expect("staff").id();
        Self {
            builder,
            voice,
            staff,
            bars,
        }
    }

    /// A chord in bar 0; returns its event.
    fn chord(&mut self, offset: Duration, value: BaseValue, pitches: &[Pitch]) -> EventId {
        let at = Placement::new(self.voice, self.bars[0], offset);
        self.builder
            .add_chord(at, NoteValue::plain(value), pitches)
            .expect("chord")
            .event
    }

    /// Bar 0's cell.
    fn engrave(self) -> (Document, Cell) {
        let staff = self.staff;
        let doc = self.builder.build().expect("valid document");
        let options = Options::default();
        let context = cell::context(&doc, staff, BarIndex::new(0), None, options).expect("context");
        let cell = cell::engrave(&doc, staff, BarIndex::new(0), context, options);
        (doc, cell)
    }
}

/// The glyphs of a cell with their (x, y).
fn glyphs(cell: &Cell) -> Vec<(Glyph, f32, f32)> {
    cell.items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Glyph(g) => Some((g, i.x(), i.y())),
            _ => None,
        })
        .collect()
}

/// The first glyph `glyph` of a cell: (x, y). Fails the test, naming the glyph, if there is none.
fn find(cell: &Cell, glyph: Glyph) -> (f32, f32) {
    let found = glyphs(cell)
        .into_iter()
        .find(|(g, _, _)| *g == glyph)
        .map(|(_, x, y)| (x, y));
    assert!(found.is_some(), "no {glyph:?} in the cell");
    found.unwrap_or_default()
}

/// The vertical centre of a glyph placed at y (our axes, y down).
fn centre_y(glyph: Glyph, y: f32) -> f32 {
    let b = glyph.metrics().bbox;
    y - f32::midpoint(b.ne.y, b.sw.y)
}

/// The (top, bottom) of a glyph placed at y.
fn span(glyph: Glyph, y: f32) -> (f32, f32) {
    let b = glyph.metrics().bbox;
    (y - b.ne.y, y - b.sw.y)
}

/// Approximate equality for positions rounded to 1/256 of a staff space.
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.0 / 128.0
}

/// A chord of one quarter note with the given articulations, engraved.
fn quarter_with(pitch: Pitch, articulations: &[Articulation]) -> Cell {
    let mut doc = Doc::new(0);
    let event = doc.chord(d(0, 1), BaseValue::Quarter, &[pitch]);
    doc.builder
        .set_articulations(event, articulations.iter().copied().collect())
        .expect("articulations");
    doc.engrave().1
}

#[test]
fn a_staccato_sits_in_the_first_space_its_notehead_leaves_free() {
    // A4 is in the second space (position 3); its stem goes up, so the staccato goes below, in
    // the next space down: the first space (position 1, y = 3.5).
    let cell = quarter_with(natural(Step::A, 4), &[Articulation::Staccato]);
    let (_, y) = find(&cell, Glyph::ArticStaccatoBelow);
    assert!(near(centre_y(Glyph::ArticStaccatoBelow, y), 3.5), "y {y}");
    // G4 is on the second line (position 2) and covers half of the first space, so the first
    // free space is below the staff: the staccato stacks MARK_PADDING below the bottom line
    // (y = 4).
    let cell = quarter_with(natural(Step::G, 4), &[Articulation::Staccato]);
    let (_, y) = find(&cell, Glyph::ArticStaccatoBelow);
    let (top, _) = span(Glyph::ArticStaccatoBelow, y);
    assert!(near(top, 4.0 + MARK_PADDING), "top {top}");
    // F4 is in the first space (position 1), stem up: its next space below (position −1) is
    // outside the staff too.
    let cell = quarter_with(natural(Step::F, 4), &[Articulation::Staccato]);
    let (_, y) = find(&cell, Glyph::ArticStaccatoBelow);
    let (top, _) = span(Glyph::ArticStaccatoBelow, y);
    assert!(near(top, 4.0 + MARK_PADDING), "top {top}");
}

#[test]
fn a_note_on_a_line_inside_the_staff_skips_the_half_covered_space() {
    // D5 is on the fourth line (position 6) and stems down: the space above it (position 7) is
    // half covered by its notehead, so the staccato goes above the staff.
    let cell = quarter_with(natural(Step::D, 5), &[Articulation::Staccato]);
    let (_, y) = find(&cell, Glyph::ArticStaccatoAbove);
    let (_, bottom) = span(Glyph::ArticStaccatoAbove, y);
    assert!(near(bottom, -MARK_PADDING), "bottom {bottom}");
    // B4 on the middle line (position 4) stems down: the free space is position 7 (y = 0.5).
    let cell = quarter_with(natural(Step::B, 4), &[Articulation::Staccato]);
    let (_, y) = find(&cell, Glyph::ArticStaccatoAbove);
    assert!(near(centre_y(Glyph::ArticStaccatoAbove, y), 0.5), "y {y}");
}

#[test]
fn a_stem_down_note_takes_its_close_marks_above() {
    // C5 (third space, position 5) stems down: tenuto above, in the top space (position 7,
    // y = 0.5).
    let cell = quarter_with(natural(Step::C, 5), &[Articulation::Tenuto]);
    let (_, y) = find(&cell, Glyph::ArticTenutoAbove);
    assert!(near(centre_y(Glyph::ArticTenutoAbove, y), 0.5), "y {y}");
}

#[test]
fn close_marks_outside_the_staff_stack_from_the_notehead() {
    // E4 (bottom line, position 0) stems up: its first space below is outside the staff, so
    // the staccato stacks MARK_PADDING below the notehead's edge (y = 4.5).
    let cell = quarter_with(natural(Step::E, 4), &[Articulation::Staccato]);
    let (_, y) = find(&cell, Glyph::ArticStaccatoBelow);
    let (top, _) = span(Glyph::ArticStaccatoBelow, y);
    assert!(near(top, 4.5 + MARK_PADDING), "top {top}");
}

#[test]
fn an_accent_goes_outside_the_staff_after_the_close_marks() {
    // A4 with staccato and accent: the staccato in the first space, the accent below the
    // staff (the bottom line at y = 4 and the staccato are both above its top).
    let cell = quarter_with(
        natural(Step::A, 4),
        &[Articulation::Staccato, Articulation::Accent],
    );
    let (_, staccato_y) = find(&cell, Glyph::ArticStaccatoBelow);
    let (_, accent_y) = find(&cell, Glyph::ArticAccentBelow);
    let (_, staccato_bottom) = span(Glyph::ArticStaccatoBelow, staccato_y);
    let (accent_top, _) = span(Glyph::ArticAccentBelow, accent_y);
    assert!(
        accent_top >= 4.0 + MARK_PADDING - 1e-3,
        "accent top {accent_top}"
    );
    assert!(accent_top >= staccato_bottom + MARK_PADDING - 1e-3);
}

#[test]
fn marcato_and_fermata_go_above_the_staff_and_the_stem_fermata_outermost() {
    // A4 stems up (its stem ends above the staff's middle): marcato above everything, then the
    // fermata above the marcato.
    let mut doc = Doc::new(0);
    let event = doc.chord(d(0, 1), BaseValue::Quarter, &[natural(Step::A, 4)]);
    doc.builder
        .set_articulations(event, ArticulationSet::EMPTY.with(Articulation::Marcato))
        .expect("marcato");
    doc.builder
        .set_fermata(event, Some(Fermata::Normal))
        .expect("fermata");
    let (_, cell) = doc.engrave();
    let stem_top = cell
        .items
        .iter()
        .find(|i| i.kind() == ItemKind::Stem)
        .map(Item::y)
        .expect("a stem");
    let (_, marcato_y) = find(&cell, Glyph::ArticMarcatoAbove);
    let (_, fermata_y) = find(&cell, Glyph::FermataAbove);
    let (marcato_top, marcato_bottom) = span(Glyph::ArticMarcatoAbove, marcato_y);
    let (_, fermata_bottom) = span(Glyph::FermataAbove, fermata_y);
    assert!(marcato_bottom <= stem_top.min(0.0) - MARK_PADDING + 1e-3);
    assert!(fermata_bottom <= marcato_top - MARK_PADDING + 1e-3);
}

#[test]
fn a_rest_carries_its_fermata_above_the_staff() {
    let mut doc = Doc::new(0);
    let at = Placement::new(doc.voice, doc.bars[0], d(0, 1));
    let rest = doc
        .builder
        .add_rest(at, RestValue::Value(NoteValue::plain(BaseValue::Quarter)))
        .expect("rest");
    doc.builder
        .set_fermata(rest, Some(Fermata::Long))
        .expect("fermata");
    let (_, cell) = doc.engrave();
    let (_, y) = find(&cell, Glyph::FermataLongAbove);
    let (_, bottom) = span(Glyph::FermataLongAbove, y);
    assert!(bottom <= -MARK_PADDING + 1e-3, "bottom {bottom}");
}

#[test]
fn a_trill_shows_its_auxiliary_accidental_above_it() {
    let mut doc = Doc::new(0);
    let event = doc.chord(d(0, 1), BaseValue::Half, &[natural(Step::C, 5)]);
    let sharp = Alteration::chromatic(1).expect("sharp");
    doc.builder
        .set_ornament(
            event,
            Some(Ornament::Trill {
                auxiliary: Some(sharp),
            }),
        )
        .expect("trill");
    let (_, cell) = doc.engrave();
    let (_, trill_y) = find(&cell, Glyph::OrnamentTrill);
    let (_, sharp_y) = find(&cell, Glyph::AccidentalSharpSmall);
    let (trill_top, _) = span(Glyph::OrnamentTrill, trill_y);
    let (_, sharp_bottom) = span(Glyph::AccidentalSharpSmall, sharp_y);
    assert!(sharp_bottom <= trill_top - MARK_PADDING + 1e-3);
}

#[test]
fn tremolo_strokes_are_centred_on_the_stem() {
    let mut doc = Doc::new(0);
    let event = doc.chord(d(0, 1), BaseValue::Half, &[natural(Step::A, 4)]);
    let strokes = TremoloStrokes::new(3).expect("three strokes");
    doc.builder
        .set_ornament(event, Some(Ornament::Tremolo(strokes)))
        .expect("tremolo");
    let (_, cell) = doc.engrave();
    let stem = cell
        .items
        .iter()
        .find(|i| i.kind() == ItemKind::Stem)
        .copied()
        .expect("a stem");
    let (x, y) = find(&cell, Glyph::Tremolo3);
    let b = Glyph::Tremolo3.metrics().bbox;
    assert!(near(x + f32::midpoint(b.sw.x, b.ne.x), stem.x()), "x {x}");
    // Between the notehead (A4's top at y = 2.0) and the stem's end.
    let (top, bottom) = span(Glyph::Tremolo3, y);
    assert!(
        top >= stem.y() - 1e-3 && bottom <= 2.0 + 1e-3,
        "{top} {bottom}"
    );
}

#[test]
fn an_arpeggio_stands_left_of_the_chord_and_widens_the_column() {
    let chord = [
        natural(Step::C, 4),
        natural(Step::E, 4),
        natural(Step::G, 4),
    ];
    let plain = {
        let mut doc = Doc::new(0);
        doc.chord(d(0, 1), BaseValue::Quarter, &chord);
        doc.engrave().1
    };
    let mut doc = Doc::new(0);
    let event = doc.chord(d(0, 1), BaseValue::Quarter, &chord);
    doc.builder
        .set_arpeggio(event, Some(Arpeggio::Up))
        .expect("arpeggio");
    let (_, cell) = doc.engrave();
    let upwards: Vec<&Item> = cell
        .items
        .iter()
        .filter(|i| i.kind() == ItemKind::GlyphUpwards)
        .collect();
    assert!(upwards.len() >= 2, "segments and an arrow");
    // The arrow is the last segment, at the top.
    assert!(matches!(
        upwards.last().map(|i| i.shape()),
        Some(Shape::GlyphUpwards(Glyph::WiggleArpeggiatoUpArrow))
    ));
    assert!(upwards.iter().all(|i| i.x() < 0.0));
    let left = |c: &Cell| c.columns.first().map_or(0.0, |col| col.left);
    assert!(
        left(&cell) > left(&plain) + 0.4,
        "{} {}",
        left(&cell),
        left(&plain)
    );
}

#[test]
fn a_non_arpeggio_is_a_thin_bracket() {
    let mut doc = Doc::new(0);
    let event = doc.chord(
        d(0, 1),
        BaseValue::Quarter,
        &[natural(Step::C, 4), natural(Step::G, 4)],
    );
    doc.builder
        .set_arpeggio(event, Some(Arpeggio::NonArpeggio))
        .expect("non-arpeggio");
    let (_, cell) = doc.engrave();
    let kinds: Vec<ItemKind> = cell.items.iter().map(Item::kind).collect();
    assert_eq!(
        kinds
            .iter()
            .filter(|k| **k == ItemKind::BracketVertical)
            .count(),
        1
    );
    assert_eq!(
        kinds
            .iter()
            .filter(|k| **k == ItemKind::BracketHorizontal)
            .count(),
        2
    );
}

#[test]
fn a_clef_change_in_the_bar_is_drawn_small_before_its_notes() {
    let mut doc = Doc::new(0);
    doc.chord(d(0, 1), BaseValue::Half, &[natural(Step::C, 5)]);
    doc.chord(d(1, 2), BaseValue::Half, &[natural(Step::C, 4)]);
    let alto = Clef::new(ClefSign::C, 3, 0).expect("alto");
    let (staff, bar) = (doc.staff, doc.bars[0]);
    doc.builder
        .add_clef_change(staff, bar, d(1, 2), alto)
        .expect("clef change");
    let (_, cell) = doc.engrave();
    let (x, y) = find(&cell, Glyph::CClefChange);
    // On the alto clef's line (the middle line, y = 2), left of the second column's notes.
    assert!(near(y, 2.0), "y {y}");
    assert!(x < 0.0);
    let second = cell.columns.get(1).expect("two columns");
    assert!(second.left >= Glyph::CClefChange.metrics().bbox.ne.x);
    // Middle C on the alto clef sits on the middle line.
    let noteheads: Vec<f32> = glyphs(&cell)
        .into_iter()
        .filter(|(g, _, _)| *g == Glyph::NoteheadHalf)
        .map(|(_, _, y)| y)
        .collect();
    assert_eq!(noteheads.last().copied(), Some(2.0));
}

#[test]
fn a_key_change_to_c_in_the_bar_shows_naturals_and_resets_the_accidentals() {
    // D major (two sharps) until the middle of the bar, then C major: two naturals at the
    // change, and the F after it needs no natural of its own (the new key has no sharps).
    let mut doc = Doc::new(2);
    doc.chord(d(0, 1), BaseValue::Half, &[natural(Step::A, 4)]);
    doc.chord(d(1, 2), BaseValue::Half, &[natural(Step::F, 5)]);
    let bar = doc.bars[0];
    doc.builder
        .add_key_change(bar, d(1, 2), Key::traditional(0, Mode::Major).expect("C"))
        .expect("key change");
    let (_, cell) = doc.engrave();
    let naturals = glyphs(&cell)
        .iter()
        .filter(|(g, _, _)| *g == Glyph::AccidentalNatural)
        .count();
    assert_eq!(naturals, 2, "the two cancelled sharps, and none on the F");
}

#[test]
fn a_key_change_to_sharps_in_the_bar_shows_only_the_new_signature() {
    let mut doc = Doc::new(0);
    doc.chord(d(0, 1), BaseValue::Half, &[natural(Step::A, 4)]);
    doc.chord(d(1, 2), BaseValue::Half, &[natural(Step::A, 4)]);
    let bar = doc.bars[0];
    doc.builder
        .add_key_change(bar, d(1, 2), Key::traditional(3, Mode::Major).expect("A"))
        .expect("key change");
    let (_, cell) = doc.engrave();
    let count = |glyph: Glyph| glyphs(&cell).iter().filter(|(g, _, _)| *g == glyph).count();
    assert_eq!(count(Glyph::AccidentalSharp), 3);
    assert_eq!(count(Glyph::AccidentalNatural), 0);
}

#[test]
fn a_mark_on_a_beamed_up_stem_clears_its_beam_in_the_row() {
    // C5 E4 E4 C5 in eighths: E4 is farthest from the middle line, so the stems go up; the
    // beam is level at the C5s' height (B2, B3), far above the E4s' default stems (their ends at
    // y = 0.5). A fermata on the first E4 is placed by the cell above that default stem, inside
    // the beam: the row must move it above the beam.
    let mut doc = Doc::new(0);
    let low = [
        natural(Step::C, 5),
        natural(Step::E, 4),
        natural(Step::E, 4),
        natural(Step::C, 5),
    ];
    let mut events = Vec::new();
    for (k, pitch) in low.iter().enumerate() {
        let offset = d(i64::try_from(k).expect("small"), 8);
        events.push(doc.chord(offset, BaseValue::Eighth, &[*pitch]));
    }
    doc.chord(d(1, 2), BaseValue::Half, &[natural(Step::A, 4)]);
    doc.builder
        .set_fermata(events[1], Some(Fermata::Normal))
        .expect("fermata");
    let staff = doc.staff;
    let (doc, cell) = doc.engrave();
    assert!(
        cell.beams.iter().any(|g| !g.marks.is_empty()),
        "the fermata is recorded in its beam group"
    );
    let columns = BarColumns::build(&[&cell], d(1, 1), SpacingRule::default());
    let input = BarInput {
        bar: BarIndex::new(0),
        cells: vec![&cell],
        columns: &columns,
    };
    let row = place(
        &doc,
        &mut orchestra_notation_layout::text::Words::new(
            &orchestra_text::Faces::bundled().expect("the bundled faces parse"),
        ),
        &[staff],
        &[input],
        1.0,
        PrefixGaps::default(),
        Options::default(),
    );
    let items = row.first().expect("one bar").staff(0);
    let (fermata_x, fermata_bottom) = items
        .iter()
        .find_map(|i| match i.shape() {
            Shape::Glyph(Glyph::FermataAbove) => {
                let b = Glyph::FermataAbove.metrics().bbox;
                Some((
                    i.x() + f32::midpoint(b.sw.x, b.ne.x),
                    span(Glyph::FermataAbove, i.y()).1,
                ))
            }
            _ => None,
        })
        .expect("a fermata");
    // The primary beam (the longest), and its top edge right under the fermata: the beam is
    // sloped, so its highest point elsewhere says nothing about this stem.
    let beam_top = items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Beam { length, rise } => Some((i, length, rise)),
            _ => None,
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, length, rise)| {
            let along = (fermata_x - i.x()) / length;
            i.y() + rise * along - ItemKind::Beam.thickness() / 2.0
        })
        .expect("a beam");
    assert!(
        fermata_bottom <= beam_top - MARK_PADDING + 1e-2,
        "fermata {fermata_bottom}, beam {beam_top}"
    );
}
