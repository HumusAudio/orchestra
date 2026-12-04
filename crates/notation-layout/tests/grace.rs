// SPDX-License-Identifier: GPL-3.0-or-later

//! Grace notes (step F2.19a3) against the rules chosen by the owner: small (70 %), stems always
//! up, a small beam for a group, a small flag and Bravura's slash for a lone acciaccatura, a
//! `Before` group left of its note, an `After` group (*Nachschlag*) left of the next note or right
//! of the last one when it ends the bar, accidentals by the bar's state. Each test engraves one
//! bar and reads the cell.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, DocumentBuilder, Grace, GraceAttach, GraceKind, Interval,
    Key, Metronome, Mode, NoteValue, Pitch, Placement, StaffId, Step, TempoMark, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::item::{Item, ItemKind, SMALL_SCALE, Shape};
use orchestra_notation_layout::smufl::Glyph;

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A pitch with an alteration in semitones.
fn p(step: Step, semitones: i64, octave: i8) -> Pitch {
    Pitch::new(
        step,
        Alteration::chromatic(semitones).expect("alteration"),
        octave,
    )
}

/// A one-bar treble document in 4/4, C major.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The voice.
    voice: VoiceId,
    /// The staff.
    staff: StaffId,
    /// The bar.
    bar: BarId,
}

impl Doc {
    /// An empty bar.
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
        let bar = builder.add_bar().expect("bar");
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
            bar,
        }
    }

    /// A main note.
    fn note(&mut self, offset: Duration, value: BaseValue, pitch: Pitch) {
        let at = Placement::new(self.voice, self.bar, offset);
        self.builder
            .add_chord(at, NoteValue::plain(value), &[pitch])
            .expect("note");
    }

    /// A grace note.
    fn grace(
        &mut self,
        offset: Duration,
        kind: GraceKind,
        attach: GraceAttach,
        value: BaseValue,
        pitch: Pitch,
    ) {
        let at = Placement::new(self.voice, self.bar, offset);
        self.builder
            .add_grace_chord(
                at,
                Grace { kind, attach },
                NoteValue::plain(value),
                &[pitch],
            )
            .expect("grace");
    }

    /// The bar's cell.
    fn engrave(self) -> Cell {
        let staff = self.staff;
        let doc = self.builder.build().expect("valid document");
        let options = Options::default();
        let context = cell::context(&doc, staff, BarIndex::new(0), None, options).expect("context");
        cell::engrave(&doc, staff, BarIndex::new(0), context, options)
    }
}

/// The small glyphs of a cell.
fn small(cell: &Cell) -> Vec<(Glyph, Item)> {
    cell.items
        .iter()
        .filter(|i| i.scale() < 1.0)
        .filter_map(|i| match i.shape() {
            Shape::Glyph(g) => Some((g, *i)),
            _ => None,
        })
        .collect()
}

/// Four quarters filling the bar: C5 D5 E5 F5.
fn four_quarters(doc: &mut Doc) {
    for (k, step) in [Step::C, Step::D, Step::E, Step::F].into_iter().enumerate() {
        doc.note(
            d(i64::try_from(k).expect("small"), 4),
            BaseValue::Quarter,
            p(step, 0, 5),
        );
    }
}

#[test]
fn a_lone_acciaccatura_is_small_with_a_flag_and_a_slash_and_its_stem_up() {
    // A5 is high in the staff: a main note there stems down, a grace still stems up.
    let mut doc = Doc::new();
    four_quarters(&mut doc);
    doc.grace(
        d(1, 4),
        GraceKind::Acciaccatura,
        GraceAttach::Before,
        BaseValue::Eighth,
        p(Step::A, 0, 5),
    );
    let cell = doc.engrave();
    let glyphs: Vec<Glyph> = small(&cell).iter().map(|(g, _)| *g).collect();
    assert!(glyphs.contains(&Glyph::NoteheadBlack));
    assert!(glyphs.contains(&Glyph::Flag8thUp));
    assert!(glyphs.contains(&Glyph::GraceNoteSlashStemUp));
    let (_, head) = small(&cell)
        .into_iter()
        .find(|(g, _)| *g == Glyph::NoteheadBlack)
        .expect("a small notehead");
    assert!((head.scale() - SMALL_SCALE).abs() < f32::EPSILON);
    // Its stem rises from the notehead: it ends above it.
    let column = &cell.columns[1];
    let stems: Vec<Item> = cell.items[column.items.start as usize..column.items.end as usize]
        .iter()
        .filter(|i| i.kind() == ItemKind::Stem && i.x() < 0.0)
        .copied()
        .collect();
    assert_eq!(stems.len(), 1, "the grace's stem");
    assert!(stems[0].y() < head.y(), "the stem goes up");
}

#[test]
fn a_group_of_graces_shares_a_small_beam_without_flags() {
    let mut doc = Doc::new();
    four_quarters(&mut doc);
    for step in [Step::G, Step::F] {
        doc.grace(
            d(1, 4),
            GraceKind::Appoggiatura,
            GraceAttach::Before,
            BaseValue::Sixteenth,
            p(step, 0, 5),
        );
    }
    let cell = doc.engrave();
    let small_beams = cell
        .items
        .iter()
        .filter(|i| i.kind() == ItemKind::SmallBeam)
        .count();
    assert_eq!(small_beams, 2, "two levels for sixteenths");
    let glyphs: Vec<Glyph> = small(&cell).iter().map(|(g, _)| *g).collect();
    assert!(!glyphs.contains(&Glyph::Flag16thUp), "beamed: no flag");
    assert!(
        !glyphs.contains(&Glyph::GraceNoteSlashStemUp),
        "appoggiaturas: no slash"
    );
}

#[test]
fn a_before_group_stands_left_of_its_note_and_widens_its_column() {
    let plain = {
        let mut doc = Doc::new();
        four_quarters(&mut doc);
        doc.engrave()
    };
    let mut doc = Doc::new();
    four_quarters(&mut doc);
    doc.grace(
        d(1, 4),
        GraceKind::Acciaccatura,
        GraceAttach::Before,
        BaseValue::Eighth,
        p(Step::B, 0, 4),
    );
    let cell = doc.engrave();
    // Every small item of the second column is left of the column's x (its notes at 0).
    let column = &cell.columns[1];
    let items = &cell.items[column.items.start as usize..column.items.end as usize];
    assert!(
        items
            .iter()
            .filter(|i| i.scale() < 1.0)
            .all(|i| i.x() < 0.0)
    );
    assert!(column.left > plain.columns[1].left + 1.0);
}

#[test]
fn a_nachschlag_stands_before_the_next_note_or_ends_the_bar() {
    // After the first quarter: an `After` grace at 1/4, drawn left of the second column.
    let mut doc = Doc::new();
    four_quarters(&mut doc);
    doc.grace(
        d(1, 4),
        GraceKind::Appoggiatura,
        GraceAttach::After,
        BaseValue::Eighth,
        p(Step::E, 0, 5),
    );
    let cell = doc.engrave();
    let column = &cell.columns[1];
    let items = &cell.items[column.items.start as usize..column.items.end as usize];
    assert!(items.iter().any(|i| i.scale() < 1.0 && i.x() < 0.0));
    // After the last quarter: an `After` grace at the bar's end, right of the last column.
    let mut doc = Doc::new();
    four_quarters(&mut doc);
    doc.grace(
        d(1, 1),
        GraceKind::Appoggiatura,
        GraceAttach::After,
        BaseValue::Eighth,
        p(Step::E, 0, 5),
    );
    let cell = doc.engrave();
    let last = cell.columns.last().expect("columns");
    let items = &cell.items[last.items.start as usize..last.items.end as usize];
    let notehead_right = Glyph::NoteheadBlack.metrics().bbox.ne.x;
    assert!(
        items
            .iter()
            .any(|i| i.scale() < 1.0 && i.x() > notehead_right)
    );
    assert!(last.right > notehead_right + 1.0);
}

#[test]
fn a_graces_accidental_follows_and_changes_the_bars_state() {
    // An F♯5 grace before the F5 quarter: the grace shows a small sharp, and the F5 after it
    // needs a natural (the bar's state now holds F♯5).
    let mut doc = Doc::new();
    four_quarters(&mut doc);
    doc.grace(
        d(3, 4),
        GraceKind::Acciaccatura,
        GraceAttach::Before,
        BaseValue::Eighth,
        p(Step::F, 1, 5),
    );
    let cell = doc.engrave();
    let small: Vec<Glyph> = small(&cell).iter().map(|(g, _)| *g).collect();
    assert!(small.contains(&Glyph::AccidentalSharp));
    let naturals = cell
        .items
        .iter()
        .filter(|i| i.scale() >= 1.0 && matches!(i.shape(), Shape::Glyph(Glyph::AccidentalNatural)))
        .count();
    assert_eq!(naturals, 1, "the F5 after the F♯5 grace");
}
