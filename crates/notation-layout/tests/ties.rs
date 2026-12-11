// SPDX-License-Identifier: GPL-3.0-or-later

//! Ties (step F2.19b1) against the rules chosen by the owner: opposite the stem; in a chord
//! split above and below the chord's middle; across a barline in one row; a laissez-vibrer tie
//! short and tied to nothing; half ties where a row ends before the tie's target and where the
//! next row starts; the curve's height from its length (LilyPond's rule).

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, Interval, Key, Metronome, Mode,
    NoteId, NoteValue, Pitch, Placement, StaffId, Step, TempoMark, Tie, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::item::{Shape, tie_height};
use orchestra_notation_layout::line::{BarInput, PlacedBar, PlacedRow, PrefixGaps, place};
use orchestra_notation_layout::tie::{HALF_TIE, LET_RING};

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn natural(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A treble-staff document of two bars of 4/4 being built.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The voice.
    voice: VoiceId,
    /// The staff.
    staff: StaffId,
    /// The two bars.
    bars: Vec<BarId>,
}

impl Doc {
    /// Two empty bars.
    fn new() -> Self {
        let meter = Meter::new(&[4], 4).expect("4/4");
        let map = MeterMap::new(MeterChange::new(meter)).expect("map");
        let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
        let mut builder = DocumentBuilder::new(
            map,
            TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
            Key::traditional(0, Mode::Major).expect("key"),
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

    /// A whole-bar chord (a whole note) in bar `bar`; returns its notes, lowest first as given.
    fn whole(&mut self, bar: usize, pitches: &[Pitch]) -> Vec<NoteId> {
        let at = Placement::new(self.voice, self.bars[bar], d(0, 1));
        self.builder
            .add_chord(at, NoteValue::plain(BaseValue::Whole), pitches)
            .expect("chord")
            .notes
    }

    /// Two half notes in bar 0 with `pitches`, the first tied to the second note by note.
    fn tied_halves(&mut self, pitches: &[Pitch]) {
        let at = |offset| Placement::new(self.voice, self.bars[0], offset);
        let first = self
            .builder
            .add_chord(at(d(0, 1)), NoteValue::plain(BaseValue::Half), pitches)
            .expect("first")
            .notes;
        let second = self
            .builder
            .add_chord(at(d(1, 2)), NoteValue::plain(BaseValue::Half), pitches)
            .expect("second")
            .notes;
        for (from, to) in first.iter().zip(&second) {
            self.builder.set_tie(*from, Tie::To(*to)).expect("tie");
        }
    }

    /// Builds the document and places `bars` (indices) as one row; returns the placed bars.
    fn row(self, bars: &[usize]) -> PlacedRow {
        let staff = self.staff;
        let doc: Document = self.builder.build().expect("valid document");
        place_row(&doc, staff, bars)
    }
}

/// Places the given bars of `doc` (indices) as one row on `staff`.
fn place_row(doc: &Document, staff: StaffId, bars: &[usize]) -> PlacedRow {
    let options = Options::default();
    let mut cells: Vec<Cell> = Vec::new();
    for b in 0..doc.bars().len() {
        let index = BarIndex::new(u32::try_from(b).expect("small"));
        let context = cell::context(doc, staff, index, cells.last(), options).expect("context");
        cells.push(cell::engrave(doc, staff, index, context, options));
    }
    let columns: Vec<BarColumns> = cells
        .iter()
        .map(|c| BarColumns::build(&[c], d(1, 1), SpacingRule::default()))
        .collect();
    let inputs: Vec<BarInput<'_>> = bars
        .iter()
        .map(|&b| BarInput {
            bar: BarIndex::new(u32::try_from(b).expect("small")),
            cells: vec![&cells[b]],
            columns: &columns[b],
        })
        .collect();
    place(
        doc,
        &mut orchestra_notation_layout::text::Words::new(
            &orchestra_text::Faces::bundled().expect("the bundled faces parse"),
        ),
        &[staff],
        &inputs,
        1.0,
        PrefixGaps::default(),
        options,
    )
}

/// The ties of a placed bar: (above, x, y, length, rise).
fn ties(bar: &PlacedBar) -> Vec<(bool, f32, f32, f32, f32)> {
    bar.items()
        .filter_map(|i| match i.shape() {
            Shape::Tie {
                above,
                length,
                rise,
            } => Some((above, i.x(), i.y(), length, rise)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_ties_curve_grows_with_its_length_up_to_one_staff_space() {
    assert!(tie_height(0.0).abs() < 1e-6);
    assert!(tie_height(1.0) < tie_height(3.0));
    assert!(tie_height(3.0) < tie_height(10.0));
    assert!(tie_height(1000.0) <= 1.0);
    // Short ties: about a third of their length.
    assert!((tie_height(0.6) - 0.2).abs() < 0.02);
}

#[test]
fn a_single_notes_tie_goes_opposite_its_stem() {
    // G4 stems up: the tie below. D5 stems down: the tie above.
    for (pitch, above) in [(natural(Step::G, 4), false), (natural(Step::D, 5), true)] {
        let mut doc = Doc::new();
        doc.tied_halves(&[pitch]);
        let row = doc.row(&[0]);
        let drawn = ties(&row[0]);
        assert_eq!(drawn.len(), 1);
        assert_eq!(drawn[0].0, above, "{pitch:?}");
    }
}

#[test]
fn a_chords_ties_split_above_and_below_its_middle() {
    // C4 E4 G4 C5: the two upper notes tie above, the two lower below.
    let mut doc = Doc::new();
    let chord = [
        natural(Step::C, 4),
        natural(Step::E, 4),
        natural(Step::G, 4),
        natural(Step::C, 5),
    ];
    doc.tied_halves(&chord);
    let row = doc.row(&[0]);
    let drawn = ties(&row[0]);
    let above = drawn.iter().filter(|t| t.0).count();
    assert_eq!((above, drawn.len()), (2, 4));
}

#[test]
fn a_tie_across_a_barline_reaches_into_the_next_bar() {
    let mut doc = Doc::new();
    let first = doc.whole(0, &[natural(Step::A, 4)]);
    let second = doc.whole(1, &[natural(Step::A, 4)]);
    doc.builder
        .set_tie(first[0], Tie::To(second[0]))
        .expect("tie");
    let row = doc.row(&[0, 1]);
    let drawn = ties(&row[0]);
    assert_eq!(drawn.len(), 1, "drawn in the bar where it starts");
    let (_, x, _, length, _) = drawn[0];
    assert!(x + length > row[0].width, "it ends in the next bar");
    assert_eq!(ties(&row[1]), Vec::new());
}

#[test]
fn a_laissez_vibrer_tie_is_short_and_tied_to_nothing() {
    let mut doc = Doc::new();
    let notes = doc.whole(0, &[natural(Step::A, 4)]);
    doc.builder
        .set_tie(notes[0], Tie::LetRing)
        .expect("let ring");
    let row = doc.row(&[0]);
    let drawn = ties(&row[0]);
    assert_eq!(drawn.len(), 1);
    assert!((drawn[0].3 - LET_RING).abs() < 0.01);
}

#[test]
fn a_tie_across_rows_is_drawn_as_two_half_ties() {
    // The tie from bar 0 to bar 1, with the two bars in two rows: the first row's tie runs to
    // its end, the second row starts with a half tie after its prefix.
    let mut doc = Doc::new();
    let first = doc.whole(0, &[natural(Step::A, 4)]);
    let second = doc.whole(1, &[natural(Step::A, 4)]);
    doc.builder
        .set_tie(first[0], Tie::To(second[0]))
        .expect("tie");
    let staff = doc.staff;
    let doc_built = doc.builder.build().expect("document");
    let row0 = place_row(&doc_built, staff, &[0]);
    let row1 = place_row(&doc_built, staff, &[1]);
    let outgoing = ties(&row0[0]);
    assert_eq!(outgoing.len(), 1);
    let (_, x, _, length, _) = outgoing[0];
    assert!(
        x + length <= row0[0].width + 1e-3,
        "it stops at the row's end"
    );
    assert!(x + length > row0[0].width - 1.0, "it reaches the row's end");
    let incoming = ties(&row1[0]);
    assert_eq!(incoming.len(), 1);
    let (_, x, _, length, _) = incoming[0];
    assert!(x >= row1[0].prefix_end, "it starts after the prefix");
    assert!(length <= HALF_TIE + 1e-3);
}
