// SPDX-License-Identifier: GPL-3.0-or-later

//! Stem directions forced by the user (step F2.22c2b, ADR-0067; the owner's choices M9 and N6):
//! a forced chord takes its direction over its notes' and over its voice's; a beam group takes the
//! direction of its first forced member; a group of grace notes takes its first forced grace's,
//! drawn down with a down flag and the mirrored slash; the window's question "which direction is
//! drawn?" gives exactly what the cell draws; an edit of a choice re-engraves only its cell and
//! leaves the engraver as a fresh one would be.

#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Command, Document, DocumentBuilder, Editor, EventId, Grace,
    GraceAttach, GraceKind, Interval, Key, Metronome, Mode, NoteValue, Pitch, Placement, RestValue,
    StaffId, StemDirection, Step, TempoMark, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::engraver::Engraver;
use orchestra_notation_layout::item::{ItemKind, Shape};
use orchestra_notation_layout::smufl::Glyph;

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn p(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A treble document of `bars` bars of 4/4, C major, one flute.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The flute's first voice.
    voice: VoiceId,
    /// Its staff.
    staff: StaffId,
    /// The bars.
    bars: Vec<BarId>,
}

impl Doc {
    /// Empty bars.
    fn new(bars: usize) -> Self {
        let meter = Meter::new(&[4], 4).expect("4/4");
        let map = MeterMap::new(MeterChange::new(meter)).expect("map");
        let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
        let mut builder = DocumentBuilder::new(
            map,
            TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
            Key::traditional(0, Mode::Major).expect("key"),
        )
        .expect("builder");
        let bars = (0..bars).map(|_| builder.add_bar().expect("bar")).collect();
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

    /// A note of `voice` in the first bar.
    fn note_in(
        &mut self,
        voice: VoiceId,
        offset: Duration,
        value: BaseValue,
        pitch: Pitch,
    ) -> EventId {
        let at = Placement::new(voice, self.bars[0], offset);
        self.builder
            .add_chord(at, NoteValue::plain(value), &[pitch])
            .expect("note")
            .event
    }

    /// A note of the first voice in the first bar.
    fn note(&mut self, offset: Duration, value: BaseValue, pitch: Pitch) -> EventId {
        self.note_in(self.voice, offset, value, pitch)
    }

    /// An acciaccatura before the note at `offset`.
    fn grace(&mut self, offset: Duration, pitch: Pitch) -> EventId {
        let at = Placement::new(self.voice, self.bars[0], offset);
        self.builder
            .add_grace_chord(
                at,
                Grace {
                    kind: GraceKind::Acciaccatura,
                    attach: GraceAttach::Before,
                },
                NoteValue::plain(BaseValue::Eighth),
                &[pitch],
            )
            .expect("grace")
            .event
    }

    /// Forces the stem of `event`.
    fn force(&mut self, event: EventId, direction: StemDirection) {
        self.builder.set_stem(event, direction).expect("stem");
    }

    /// The document.
    fn build(self) -> (Document, StaffId) {
        let staff = self.staff;
        (self.builder.build().expect("valid document"), staff)
    }
}

/// The first bar's cell.
fn engrave(doc: &Document, staff: StaffId) -> Cell {
    let options = Options::default();
    let context = cell::context(doc, staff, BarIndex::new(0), None, options).expect("context");
    cell::engrave(doc, staff, BarIndex::new(0), context, options)
}

/// Whether the stem drawn for `event` goes up: stems carry their chord's event as target; an up
/// stem ends far above the noteheads, a down stem far below them.
fn drawn_up(cell: &Cell, event: EventId) -> bool {
    let target = std::num::NonZeroU64::new(event.get());
    let stem = cell
        .items
        .iter()
        .find(|i| i.kind() == ItemKind::Stem && i.target() == target)
        .expect("a stem for the event");
    let (_, top, _, bottom) = stem.bounds();
    let head = heads_y(cell, event);
    (head - top) > (bottom - head)
}

/// The middle y of the noteheads of `event` (halfway between the highest and the lowest) (they carry their notes' IDs, which follow the event's
/// ID in a document built note by note: the next ID).
fn heads_y(cell: &Cell, event: EventId) -> f32 {
    let note = std::num::NonZeroU64::new(event.get() + 1);
    let ys: Vec<f32> = cell
        .items
        .iter()
        .filter(|i| i.target() == note && matches!(i.shape(), Shape::Glyph(_)))
        .map(orchestra_notation_layout::item::Item::y)
        .collect();
    assert!(!ys.is_empty(), "no notehead for {event:?}");
    // Halfway between the extremes, which needs no division by a count (no cast from usize).
    let low = ys.iter().copied().fold(f32::INFINITY, f32::min);
    let high = ys.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    low.midpoint(high)
}

/// A quarter note on B4 (the middle line, stem down by default) forced up, and one on E4 (stem up
/// by default) forced down; the automatic note beside them keeps its own direction.
#[test]
fn a_forced_chord_takes_its_direction() {
    let mut doc = Doc::new(1);
    let b = doc.note(d(0, 1), BaseValue::Quarter, p(Step::B, 4));
    let e = doc.note(d(1, 4), BaseValue::Quarter, p(Step::E, 4));
    let auto = doc.note(d(1, 2), BaseValue::Quarter, p(Step::B, 4));
    doc.force(b, StemDirection::Up);
    doc.force(e, StemDirection::Down);
    let (document, staff) = doc.build();
    let cell = engrave(&document, staff);
    assert!(drawn_up(&cell, b));
    assert!(!drawn_up(&cell, e));
    assert!(!drawn_up(&cell, auto));
}

/// M9: a beam group of four eighths on G4–C5 (up by default) takes its first forced member's
/// direction: forcing the third down turns the whole group down; forcing the second up as well
/// (earlier in time) turns it up again.
#[test]
fn a_beam_group_takes_its_first_forced_member() {
    let build = |forced: &[(usize, StemDirection)]| {
        let mut doc = Doc::new(1);
        let pitches = [p(Step::G, 4), p(Step::A, 4), p(Step::G, 4), p(Step::A, 4)];
        let events: Vec<EventId> = pitches
            .iter()
            .enumerate()
            .map(|(i, pitch)| {
                let offset = d(i64::try_from(i).expect("small"), 8);
                doc.note(offset, BaseValue::Eighth, *pitch)
            })
            .collect();
        for &(i, direction) in forced {
            doc.force(events[i], direction);
        }
        let (document, staff) = doc.build();
        (engrave(&document, staff), events)
    };
    let (cell, events) = build(&[]);
    assert!(events.iter().all(|e| drawn_up(&cell, *e)));
    assert_eq!(cell.beams.len(), 1);
    assert!(cell.beams[0].up);
    let (cell, events) = build(&[(2, StemDirection::Down)]);
    assert!(events.iter().all(|e| !drawn_up(&cell, *e)));
    assert!(!cell.beams[0].up);
    let (cell, events) = build(&[(2, StemDirection::Down), (1, StemDirection::Up)]);
    assert!(events.iter().all(|e| drawn_up(&cell, *e)));
}

/// M9: in a cell with two voices the voice decides (first up, second down), unless the user forced
/// a chord: then its choice wins.
#[test]
fn a_forced_chord_overrides_its_voice() {
    let mut doc = Doc::new(1);
    let staff = doc.staff;
    let second = doc.builder.add_voice(staff).expect("voice");
    let upper = doc.note(d(0, 1), BaseValue::Half, p(Step::E, 5));
    let lower = doc.note_in(second, d(0, 1), BaseValue::Half, p(Step::C, 4));
    let other = doc.note(d(1, 2), BaseValue::Half, p(Step::E, 5));
    doc.force(upper, StemDirection::Down);
    let (document, staff) = doc.build();
    let cell = engrave(&document, staff);
    assert!(!drawn_up(&cell, upper));
    assert!(!drawn_up(&cell, lower));
    assert!(drawn_up(&cell, other));
}

/// M9: a grace note forced down draws a small stem below its notehead, a small down flag and the
/// mirrored slash; unforced, it draws them up.
#[test]
fn a_grace_note_forced_down_is_drawn_down() {
    let build = |forced: bool| {
        let mut doc = Doc::new(1);
        let grace = doc.grace(d(0, 1), p(Step::D, 5));
        doc.note(d(0, 1), BaseValue::Half, p(Step::C, 5));
        if forced {
            doc.force(grace, StemDirection::Down);
        }
        let (document, staff) = doc.build();
        (engrave(&document, staff), grace)
    };
    let glyphs = |cell: &Cell| -> Vec<Glyph> {
        cell.items
            .iter()
            .filter(|i| i.scale() < 1.0)
            .filter_map(|i| match i.shape() {
                Shape::Glyph(g) => Some(g),
                _ => None,
            })
            .collect()
    };
    let (cell, grace) = build(false);
    assert!(drawn_up(&cell, grace));
    assert!(glyphs(&cell).contains(&Glyph::Flag8thUp));
    assert!(glyphs(&cell).contains(&Glyph::GraceNoteSlashStemUp));
    let (cell, grace) = build(true);
    assert!(!drawn_up(&cell, grace));
    let small = glyphs(&cell);
    assert!(small.contains(&Glyph::Flag8thDown), "{small:?}");
    assert!(small.contains(&Glyph::GraceNoteSlashStemDown), "{small:?}");
    assert!(!small.contains(&Glyph::GraceNoteSlashStemUp));
}

/// M10: the engraver says which direction is drawn, for chords and grace chords, with rests and
/// unknown events left out and each event once; it agrees with the cell's items.
#[test]
fn the_engraver_says_which_direction_is_drawn() {
    let mut doc = Doc::new(1);
    let grace = doc.grace(d(0, 1), p(Step::D, 5));
    let b = doc.note(d(0, 1), BaseValue::Quarter, p(Step::B, 4));
    let e = doc.note(d(1, 4), BaseValue::Quarter, p(Step::E, 4));
    let rest = doc
        .builder
        .add_rest(
            Placement::new(doc.voice, doc.bars[0], d(1, 2)),
            RestValue::Value(NoteValue::plain(BaseValue::Half)),
        )
        .expect("rest");
    doc.force(e, StemDirection::Down);
    let (document, staff) = doc.build();
    let engraver = Engraver::new(&document, Options::default());
    let unknown = EventId::from_raw(9_999).expect("non-zero");
    let drawn = engraver.drawn_stems(&document, &[e, b, rest, unknown, b, grace]);
    assert_eq!(
        drawn,
        vec![
            (e, StemDirection::Down),
            (b, StemDirection::Down),
            (grace, StemDirection::Up),
        ]
    );
    let cell = engrave(&document, staff);
    for (event, direction) in drawn {
        assert_eq!(drawn_up(&cell, event), direction.is_up());
    }
}

/// N6: an edit of a choice re-engraves the chord's cell only, and leaves the engraver equal to a
/// fresh one; its undo too.
#[test]
fn an_edit_of_a_choice_reengraves_its_cell() {
    let mut doc = Doc::new(3);
    let b = doc.note(d(0, 1), BaseValue::Quarter, p(Step::B, 4));
    let (document, staff) = doc.build();
    let bars = document.bars().ids().to_vec();
    let mut engraver = Engraver::new(&document, Options::default());
    let mut editor = Editor::new(document);
    let flip = Command::SetStem {
        events: vec![b],
        direction: Some(StemDirection::Up),
    };
    let changes = editor.execute(&flip).expect("flip");
    let before: Vec<Cell> = bars[1..]
        .iter()
        .map(|bar| engraver.cell(staff, *bar).expect("cell").clone())
        .collect();
    engraver.apply(editor.document(), &changes);
    let fresh = Engraver::new(editor.document(), Options::default());
    for bar in &bars {
        assert_eq!(engraver.cell(staff, *bar), fresh.cell(staff, *bar));
    }
    // The other bars' cells were not engraved again: still equal to what they were.
    for (bar, old) in bars[1..].iter().zip(&before) {
        assert_eq!(engraver.cell(staff, *bar), Some(old));
    }
    assert!(drawn_up(engraver.cell(staff, bars[0]).expect("cell"), b));
    let undo = editor.undo().expect("undo").expect("a step");
    engraver.apply(editor.document(), &undo);
    let fresh = Engraver::new(editor.document(), Options::default());
    assert_eq!(engraver.cell(staff, bars[0]), fresh.cell(staff, bars[0]));
    assert!(!drawn_up(engraver.cell(staff, bars[0]).expect("cell"), b));
}
