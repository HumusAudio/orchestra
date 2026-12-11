// SPDX-License-Identifier: GPL-3.0-or-later

//! Several voices on one staff (step F2.20a1) against the rules chosen by the owner (V1–V7,
//! ADR-0056 precision "Voices on a staff", after Gould's *Behind Bars* and LilyPond's
//! `NoteCollision`). Each test builds a small treble-staff document with two voices (three or
//! four where the rule needs them) and checks where the cell (or the row, for beams) puts things.
//! Positions are worked out by hand, in staff spaces, y downwards from the top line: the treble
//! staff's B4 is on the middle line (y = 2), C5 in the space above it (y = 1.5).

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use std::num::NonZeroU64;

use orchestra_core_model::{
    Alteration, Articulation, ArticulationSet, BarId, BaseValue, Clef, Document, DocumentBuilder,
    EventId, Fermata, Interval, Key, Metronome, Mode, NoteId, NoteValue, Pitch, Placement,
    RestValue, StaffId, Step, TempoMark, Tie, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options, REST_PADDING, REST_VOICE_SHIFT};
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

/// A sharp pitch.
fn sharp(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::chromatic(1).expect("sharp"), octave)
}

/// A one-staff document in 4/4 and C major, two bars, with `voices` voices on the staff (the
/// first one the instrument's own, the others added with the same home staff).
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The voices, in the instrument's order.
    voices: Vec<VoiceId>,
    /// The only staff (treble clef).
    staff: StaffId,
    /// The two bars.
    bars: Vec<BarId>,
}

/// A chord just added: its event and its notes (in the order given).
struct Added {
    /// The event.
    event: EventId,
    /// The notes.
    notes: Vec<NoteId>,
}

impl Doc {
    /// An empty document with `voices` voices.
    fn new(voices: usize) -> Self {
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
            .add_instrument_track("Piano", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
            .expect("track");
        let instrument = builder.document().track(track).expect("track").instrument();
        let first = instrument.voices().first().expect("voice").id();
        let staff = instrument.staves().first().expect("staff").id();
        let mut all = vec![first];
        for _ in 1..voices {
            all.push(builder.add_voice(staff).expect("voice"));
        }
        Self {
            builder,
            voices: all,
            staff,
            bars,
        }
    }

    /// A chord of `voice` (index) in `bar` at `offset`.
    fn chord(
        &mut self,
        voice: usize,
        (bar, offset): (usize, Duration),
        value: NoteValue,
        pitches: &[Pitch],
    ) -> Added {
        let at = Placement::new(self.voices[voice], self.bars[bar], offset);
        let added = self.builder.add_chord(at, value, pitches).expect("chord");
        Added {
            event: added.event,
            notes: added.notes,
        }
    }

    /// A plain chord of `voice` in bar 0.
    fn note(
        &mut self,
        voice: usize,
        offset: Duration,
        base: BaseValue,
        pitches: &[Pitch],
    ) -> Added {
        self.chord(voice, (0, offset), NoteValue::plain(base), pitches)
    }

    /// A rest of `voice` in bar 0.
    fn rest(&mut self, voice: usize, offset: Duration, value: RestValue) -> EventId {
        let at = Placement::new(self.voices[voice], self.bars[0], offset);
        self.builder.add_rest(at, value).expect("rest")
    }

    /// The document and the cells of both bars.
    fn engrave(self) -> (Document, StaffId, Vec<Cell>) {
        let staff = self.staff;
        let doc = self.builder.build().expect("valid document");
        let options = Options::default();
        let mut cells: Vec<Cell> = Vec::new();
        for b in 0..2 {
            let bar = BarIndex::new(b);
            let context = cell::context(&doc, staff, bar, cells.last(), options).expect("context");
            cells.push(cell::engrave(&doc, staff, bar, context, options));
        }
        (doc, staff, cells)
    }

    /// Bar 0's cell.
    fn cell(self) -> Cell {
        self.engrave().2.swap_remove(0)
    }
}

/// An item target from a model ID.
fn id(raw: u64) -> Option<NonZeroU64> {
    NonZeroU64::new(raw)
}

/// The items of a cell targeting `target`.
fn of(cell: &Cell, target: u64) -> Vec<Item> {
    cell.items
        .iter()
        .copied()
        .filter(|i| i.target() == id(target))
        .collect()
}

/// The stem of an event: (x, top, bottom). Fails the test if it has none.
fn stem(cell: &Cell, event: EventId) -> (f32, f32, f32) {
    of(cell, event.get())
        .into_iter()
        .find_map(|i| match i.shape() {
            Shape::Line { length, .. } if i.kind() == ItemKind::Stem => {
                Some((i.x(), i.y(), i.y() + length))
            }
            _ => None,
        })
        .expect("a stem")
}

/// Whether an event's stem points up: its free end above its notehead at `head_y`.
fn stem_up(cell: &Cell, event: EventId, head_y: f32) -> bool {
    let (_, top, bottom) = stem(cell, event);
    (head_y - top) > (bottom - head_y)
}

/// The notehead of a note: (x, y).
fn head(cell: &Cell, note: NoteId) -> (f32, f32) {
    of(cell, note.get())
        .into_iter()
        .find_map(|i| match i.shape() {
            Shape::Glyph(g) if g.name().starts_with("notehead") => Some((i.x(), i.y())),
            _ => None,
        })
        .expect("a notehead")
}

/// Every glyph `glyph` of a cell: (x, y).
fn all(cell: &Cell, glyph: Glyph) -> Vec<(f32, f32)> {
    cell.items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Glyph(g) if g == glyph => Some((i.x(), i.y())),
            _ => None,
        })
        .collect()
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

/// The width of a black notehead.
fn black() -> f32 {
    Glyph::NoteheadBlack.metrics().bbox.ne.x
}

/// The y of a treble-staff pitch (natural steps only matter).
fn y_of(step: Step, octave: i8) -> f32 {
    // E4 on the bottom line (y = 4), each diatonic step half a space up.
    let index = i64::from(octave) * 7 + step as i64;
    let e4 = 4 * 7 + Step::E as i64;
    #[expect(clippy::cast_precision_loss, reason = "tiny integers")]
    let steps = (index - e4) as f32;
    4.0 - steps / 2.0
}

// ---------------------------------------------------------------------------------------------
// V1, V2: directions
// ---------------------------------------------------------------------------------------------

#[test]
fn the_first_voice_stems_up_and_the_second_down_whatever_their_pitch() {
    // C6 alone would stem down and C4 alone up: as voices 1 and 2 they go the other way.
    let mut doc = Doc::new(2);
    let upper = doc.note(0, d(0, 1), BaseValue::Half, &[natural(Step::C, 6)]);
    let lower = doc.note(1, d(0, 1), BaseValue::Half, &[natural(Step::C, 4)]);
    let cell = doc.cell();
    assert!(stem_up(&cell, upper.event, y_of(Step::C, 6)));
    assert!(!stem_up(&cell, lower.event, y_of(Step::C, 4)));
}

#[test]
fn a_bar_with_one_voice_left_goes_back_to_the_usual_rule() {
    // V1 per bar: bar 0 has two voices, bar 1 only the first one, whose C6 then stems down.
    let mut doc = Doc::new(2);
    doc.note(0, d(0, 1), BaseValue::Half, &[natural(Step::C, 6)]);
    doc.note(1, d(0, 1), BaseValue::Half, &[natural(Step::C, 4)]);
    let alone = doc.chord(
        0,
        (1, d(0, 1)),
        NoteValue::plain(BaseValue::Half),
        &[natural(Step::C, 6)],
    );
    let (_, _, cells) = doc.engrave();
    assert!(!stem_up(&cells[1], alone.event, y_of(Step::C, 6)));
}

#[test]
fn a_voiced_stem_does_not_reach_for_the_middle_line() {
    // Voice 2's C6 stems down 3.5 spaces, ending at y = 1.5, above the middle line (y = 2): alone
    // it would be stretched to the middle line.
    let mut doc = Doc::new(2);
    doc.note(0, d(0, 1), BaseValue::Half, &[natural(Step::E, 6)]);
    let lower = doc.note(1, d(0, 1), BaseValue::Half, &[natural(Step::C, 6)]);
    let cell = doc.cell();
    let (_, _, bottom) = stem(&cell, lower.event);
    assert!(bottom < 1.9, "the stem ends at {bottom}, stretched");
}

#[test]
fn beams_follow_their_voices_direction() {
    // Voice 1's eighths sit high (A5) and voice 2's low (D4): alone, A5 would beam down and D4
    // up. As voices 1 and 2 they are forced the other way.
    let mut doc = Doc::new(2);
    let mut first = None;
    for k in 0..4 {
        let high = doc.note(0, d(k, 8), BaseValue::Eighth, &[natural(Step::A, 5)]);
        first.get_or_insert(high.event);
        doc.note(1, d(k, 8), BaseValue::Eighth, &[natural(Step::D, 4)]);
    }
    let first = first.expect("an event");
    let cell = doc.cell();
    assert_eq!(cell.beams.len(), 2, "one beam per voice");
    for group in &cell.beams {
        let voice_one = group
            .stems
            .iter()
            .any(|&s| cell.items[s].target() == id(first.get()));
        assert_eq!(group.up, voice_one, "voice 1 beams up, voice 2 down");
    }
}

// ---------------------------------------------------------------------------------------------
// V4: noteheads in one column
// ---------------------------------------------------------------------------------------------

#[test]
fn voices_a_third_apart_stand_in_line() {
    let mut doc = Doc::new(2);
    let upper = doc.note(0, d(0, 1), BaseValue::Quarter, &[natural(Step::E, 5)]);
    let lower = doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::C, 5)]);
    let cell = doc.cell();
    assert!(near(head(&cell, upper.notes[0]).0, 0.0));
    assert!(near(head(&cell, lower.notes[0]).0, 0.0));
}

#[test]
fn voices_a_second_apart_move_the_up_stem_voice_right() {
    let mut doc = Doc::new(2);
    let upper = doc.note(0, d(0, 1), BaseValue::Quarter, &[natural(Step::D, 5)]);
    let lower = doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::C, 5)]);
    let cell = doc.cell();
    assert!(near(head(&cell, lower.notes[0]).0, 0.0));
    assert!(near(head(&cell, upper.notes[0]).0, black()));
    // Its stem moved with it: right of the lower voice's notehead.
    assert!(stem(&cell, upper.event).0 > black());
}

#[test]
fn crossed_voices_move_the_up_stem_voice_right() {
    let mut doc = Doc::new(2);
    let upper = doc.note(0, d(0, 1), BaseValue::Quarter, &[natural(Step::C, 5)]);
    let lower = doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::A, 5)]);
    let cell = doc.cell();
    assert!(near(head(&cell, lower.notes[0]).0, 0.0));
    assert!(near(head(&cell, upper.notes[0]).0, black()));
}

#[test]
fn a_unison_of_the_same_notehead_is_shared() {
    let mut doc = Doc::new(2);
    let upper = doc.note(0, d(0, 1), BaseValue::Quarter, &[natural(Step::C, 5)]);
    let lower = doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::C, 5)]);
    let cell = doc.cell();
    assert_eq!(head(&cell, upper.notes[0]), head(&cell, lower.notes[0]));
    // Two stems on the one notehead, one each way.
    assert!(stem_up(&cell, upper.event, 1.5));
    assert!(!stem_up(&cell, lower.event, 1.5));
}

#[test]
fn a_unison_of_different_noteheads_or_whole_notes_is_not_shared() {
    for (upper_value, lower_value) in [
        (BaseValue::Half, BaseValue::Quarter),
        (BaseValue::Whole, BaseValue::Whole),
    ] {
        let mut doc = Doc::new(2);
        let upper = doc.note(0, d(0, 1), upper_value, &[natural(Step::C, 5)]);
        let lower = doc.note(1, d(0, 1), lower_value, &[natural(Step::C, 5)]);
        let cell = doc.cell();
        assert!(near(head(&cell, lower.notes[0]).0, 0.0));
        assert!(
            head(&cell, upper.notes[0]).0 > 0.5,
            "{upper_value:?} against {lower_value:?}: not moved"
        );
    }
}

#[test]
fn a_dotted_and_a_plain_unison_are_not_shared() {
    let mut doc = Doc::new(2);
    let upper = doc.chord(
        0,
        (0, d(0, 1)),
        NoteValue::new(BaseValue::Quarter, 1).expect("dotted"),
        &[natural(Step::C, 5)],
    );
    let lower = doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::C, 5)]);
    let cell = doc.cell();
    assert!(head(&cell, upper.notes[0]).0 > 0.5);
    assert!(near(head(&cell, lower.notes[0]).0, 0.0));
}

#[test]
fn a_third_voice_stems_up_and_moves_right_of_the_first() {
    // Voices 1 and 3 both stem up: they always collide, so the third moves right; the second,
    // a third below the first, stays in line.
    let mut doc = Doc::new(3);
    let first = doc.note(0, d(0, 1), BaseValue::Quarter, &[natural(Step::G, 5)]);
    let second = doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::E, 5)]);
    let third = doc.note(2, d(0, 1), BaseValue::Quarter, &[natural(Step::C, 5)]);
    let cell = doc.cell();
    assert!(near(head(&cell, first.notes[0]).0, 0.0));
    assert!(near(head(&cell, second.notes[0]).0, 0.0));
    assert!(stem_up(&cell, third.event, y_of(Step::C, 5)));
    assert!(head(&cell, third.notes[0]).0 >= black() - 0.01);
}

// ---------------------------------------------------------------------------------------------
// V3: rests
// ---------------------------------------------------------------------------------------------

#[test]
fn voiced_rests_move_up_and_down_by_two_spaces() {
    let mut doc = Doc::new(2);
    doc.rest(
        0,
        d(0, 1),
        RestValue::Value(NoteValue::plain(BaseValue::Quarter)),
    );
    doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::E, 4)]);
    doc.note(0, d(1, 4), BaseValue::Quarter, &[natural(Step::E, 5)]);
    doc.rest(
        1,
        d(1, 4),
        RestValue::Value(NoteValue::plain(BaseValue::Quarter)),
    );
    let cell = doc.cell();
    let rests = all(&cell, Glyph::RestQuarter);
    assert_eq!(rests.len(), 2);
    assert!(near(rests[0].1, 2.0 - REST_VOICE_SHIFT));
    assert!(near(rests[1].1, 2.0 + REST_VOICE_SHIFT));
}

#[test]
fn a_voiced_rest_moves_on_until_it_clears_the_other_voice() {
    // Voice 2 plays a high B5 (y = −1): voice 1's rest moves up past it.
    let mut doc = Doc::new(2);
    doc.rest(
        0,
        d(0, 1),
        RestValue::Value(NoteValue::plain(BaseValue::Quarter)),
    );
    doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::B, 5)]);
    let cell = doc.cell();
    let (_, y) = all(&cell, Glyph::RestQuarter)[0];
    let (_, bottom) = span(Glyph::RestQuarter, y);
    let head_top = y_of(Step::B, 5) - 0.5;
    assert!(
        bottom <= head_top - REST_PADDING + 0.01,
        "rest bottom {bottom}"
    );
    // Whole spaces only: it still sits where a rest can.
    assert!(near(y.fract().abs(), 0.0));
}

#[test]
fn whole_bar_rests_in_every_voice_merge_into_one_centred_rest() {
    let mut doc = Doc::new(2);
    doc.rest(0, d(0, 1), RestValue::WholeBar);
    doc.rest(1, d(0, 1), RestValue::WholeBar);
    let cell = doc.cell();
    let rests = all(&cell, Glyph::RestWhole);
    assert_eq!(rests.len(), 1);
    assert!(near(rests[0].1, 1.0), "at its usual place");
    assert!(cell.columns[0].centred);
}

#[test]
fn a_whole_bar_rest_beside_notes_moves_and_is_not_centred() {
    // Voice 1 rests the whole bar while voice 2 plays: the rest hangs from a ledger line above
    // the staff (y = 1 − 2), and its column, which holds voice 2's first note, is not centred.
    let mut doc = Doc::new(2);
    doc.rest(0, d(0, 1), RestValue::WholeBar);
    doc.note(1, d(0, 1), BaseValue::Half, &[natural(Step::E, 4)]);
    doc.note(1, d(1, 2), BaseValue::Half, &[natural(Step::E, 4)]);
    let cell = doc.cell();
    let rests = all(&cell, Glyph::RestWhole);
    assert_eq!(rests.len(), 1);
    assert!(near(rests[0].1, -1.0));
    assert!(!cell.columns[0].centred);
    let ledger = cell.items.iter().any(|i| {
        i.kind() == ItemKind::LedgerLine && near(i.y(), -1.0) && i.x() < rests[0].0 + 0.01
    });
    assert!(ledger, "a ledger line under the rest's hook");
}

// ---------------------------------------------------------------------------------------------
// V5, V6: accidentals and dots
// ---------------------------------------------------------------------------------------------

#[test]
fn the_accidentals_of_a_column_are_stacked_left_of_every_notehead() {
    // A second apart, so voice 1 moves right; both sharps stand left of voice 2's notehead.
    let mut doc = Doc::new(2);
    doc.note(0, d(0, 1), BaseValue::Quarter, &[sharp(Step::D, 5)]);
    doc.note(1, d(0, 1), BaseValue::Quarter, &[sharp(Step::C, 5)]);
    let cell = doc.cell();
    let sharps = all(&cell, Glyph::AccidentalSharp);
    assert_eq!(sharps.len(), 2);
    let width = Glyph::AccidentalSharp.metrics().bbox.ne.x;
    for (x, _) in &sharps {
        assert!(x + width <= 0.0, "a sharp at {x} reaches the noteheads");
    }
    // A second apart vertically: they overlap and so stand in two columns.
    assert!(!near(sharps[0].0, sharps[1].0));
    assert!(cell.columns[0].left >= 2.0 * width);
}

#[test]
fn a_unison_sharp_is_written_once() {
    let mut doc = Doc::new(2);
    doc.note(0, d(0, 1), BaseValue::Quarter, &[sharp(Step::F, 5)]);
    doc.note(1, d(0, 1), BaseValue::Quarter, &[sharp(Step::F, 5)]);
    let cell = doc.cell();
    assert_eq!(all(&cell, Glyph::AccidentalSharp).len(), 1);
}

#[test]
fn the_lower_voice_dots_a_note_on_a_line_below_and_dots_share_one_column() {
    // Voice 1's E5 (a space, y = 0.5) and voice 2's B4 (the middle line, y = 2), a fifth apart,
    // stand in line. Voice 2's dot goes in the space below its line (y = 2.5).
    let dotted = NoteValue::new(BaseValue::Quarter, 1).expect("dotted");
    let mut doc = Doc::new(2);
    let upper = doc.chord(0, (0, d(0, 1)), dotted, &[natural(Step::E, 5)]);
    let lower = doc.chord(1, (0, d(0, 1)), dotted, &[natural(Step::B, 4)]);
    let cell = doc.cell();
    let dots_of = |event: EventId| -> Vec<(f32, f32)> {
        of(&cell, event.get())
            .into_iter()
            .filter(|i| matches!(i.shape(), Shape::Glyph(Glyph::AugmentationDot)))
            .map(|i| (i.x(), i.y()))
            .collect()
    };
    let up = dots_of(upper.event);
    let down = dots_of(lower.event);
    assert_eq!(up.len(), 1);
    assert_eq!(down.len(), 1);
    assert!(near(up[0].1, 0.5));
    assert!(near(down[0].1, 2.5));
    assert!(near(up[0].0, down[0].0), "one column of dots");
}

#[test]
fn dots_stand_right_of_a_moved_voice() {
    let dotted = NoteValue::new(BaseValue::Quarter, 1).expect("dotted");
    let mut doc = Doc::new(2);
    let upper = doc.chord(0, (0, d(0, 1)), dotted, &[natural(Step::D, 5)]);
    let lower = doc.chord(1, (0, d(0, 1)), dotted, &[natural(Step::C, 5)]);
    let cell = doc.cell();
    let x_up = head(&cell, upper.notes[0]).0;
    let lower_dot = of(&cell, lower.event.get())
        .into_iter()
        .find(|i| matches!(i.shape(), Shape::Glyph(Glyph::AugmentationDot)))
        .expect("a dot");
    assert!(
        lower_dot.x() > x_up + black(),
        "the lower voice's dot is right of the moved notehead"
    );
}

// ---------------------------------------------------------------------------------------------
// V7: the stem side
// ---------------------------------------------------------------------------------------------

#[test]
fn ties_curve_on_their_voices_stem_side() {
    // B4 on the middle line alone would tie opposite its stem; voiced, voice 1 ties above and
    // voice 2 below, whatever the chord's middle says.
    let mut doc = Doc::new(2);
    let a = doc.note(0, d(0, 1), BaseValue::Half, &[natural(Step::G, 4)]);
    let b = doc.note(0, d(1, 2), BaseValue::Half, &[natural(Step::G, 4)]);
    let c = doc.note(1, d(0, 1), BaseValue::Half, &[natural(Step::D, 5)]);
    let e = doc.note(1, d(1, 2), BaseValue::Half, &[natural(Step::D, 5)]);
    doc.builder
        .set_tie(a.notes[0], Tie::To(b.notes[0]))
        .expect("tie");
    doc.builder
        .set_tie(c.notes[0], Tie::To(e.notes[0]))
        .expect("tie");
    let cell = doc.cell();
    assert_eq!(cell.ties.len(), 2);
    let above_of = |note: NoteId| {
        cell.ties
            .iter()
            .find(|t| cell.items[t.item as usize].target() == id(note.get()))
            .expect("its tie")
            .above
    };
    assert!(above_of(a.notes[0]), "voice 1 ties above");
    assert!(!above_of(c.notes[0]), "voice 2 ties below");
}

#[test]
fn marks_go_beyond_the_stem_on_the_voices_side() {
    let mut doc = Doc::new(2);
    let upper = doc.note(0, d(0, 1), BaseValue::Quarter, &[natural(Step::E, 5)]);
    let lower = doc.note(1, d(0, 1), BaseValue::Quarter, &[natural(Step::C, 5)]);
    let staccato = ArticulationSet::EMPTY.with(Articulation::Staccato);
    doc.builder
        .set_articulations(upper.event, staccato)
        .expect("marks");
    doc.builder
        .set_articulations(lower.event, staccato)
        .expect("marks");
    doc.builder
        .set_fermata(lower.event, Some(Fermata::Normal))
        .expect("fermata");
    let cell = doc.cell();
    let (_, upper_top, _) = stem(&cell, upper.event);
    let (_, _, lower_bottom) = stem(&cell, lower.event);
    let above = all(&cell, Glyph::ArticStaccatoAbove);
    let below = all(&cell, Glyph::ArticStaccatoBelow);
    assert_eq!((above.len(), below.len()), (1, 1));
    assert!(span(Glyph::ArticStaccatoAbove, above[0].1).1 < upper_top.min(0.0));
    let below_top = span(Glyph::ArticStaccatoBelow, below[0].1).0;
    assert!(below_top > lower_bottom.max(4.0));
    // The fermata below, outermost.
    let fermata = all(&cell, Glyph::FermataBelow);
    assert_eq!(fermata.len(), 1);
    assert!(
        span(Glyph::FermataBelow, fermata[0].1).0 > span(Glyph::ArticStaccatoBelow, below[0].1).1
    );
    assert_eq!(all(&cell, Glyph::FermataAbove), Vec::new());
}

#[test]
fn a_lower_voice_rest_carries_its_fermata_below() {
    let mut doc = Doc::new(2);
    doc.note(0, d(0, 1), BaseValue::Quarter, &[natural(Step::E, 5)]);
    let rest = doc.rest(
        1,
        d(0, 1),
        RestValue::Value(NoteValue::plain(BaseValue::Quarter)),
    );
    doc.builder
        .set_fermata(rest, Some(Fermata::Normal))
        .expect("fermata");
    let cell = doc.cell();
    let fermata = all(&cell, Glyph::FermataBelow);
    assert_eq!(fermata.len(), 1);
    assert!(span(Glyph::FermataBelow, fermata[0].1).0 > 4.0);
}

#[test]
fn a_mark_under_a_beamed_lower_voice_clears_its_beam_in_the_row() {
    // Voice 2's eighths D5 F4 F4 D5 beam down: level at the D5s' stem ends, far below the F4s'
    // default stems. A staccato under the first F4 must end up below the beam.
    let mut doc = Doc::new(2);
    doc.note(0, d(0, 1), BaseValue::Whole, &[natural(Step::A, 5)]);
    let line = [
        natural(Step::D, 5),
        natural(Step::F, 4),
        natural(Step::F, 4),
        natural(Step::D, 5),
    ];
    let mut events = Vec::new();
    for (k, pitch) in (0..).zip(line) {
        events.push(doc.note(1, d(k, 8), BaseValue::Eighth, &[pitch]).event);
    }
    doc.note(1, d(1, 2), BaseValue::Half, &[natural(Step::A, 4)]);
    let staccato = ArticulationSet::EMPTY.with(Articulation::Staccato);
    doc.builder
        .set_articulations(events[0], staccato)
        .expect("marks");
    doc.builder
        .set_articulations(events[1], staccato)
        .expect("marks");
    let (doc, staff, cells) = doc.engrave();
    let cell = &cells[0];
    assert!(cell.beams.iter().any(|g| !g.up && !g.marks.is_empty()));
    let columns = BarColumns::build(&[cell], d(1, 1), SpacingRule::default());
    let input = BarInput {
        bar: BarIndex::new(0),
        cells: vec![cell],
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
    let beam_bottom = items
        .iter()
        .filter(|i| i.kind() == ItemKind::Beam)
        .map(|i| i.bounds().3)
        .fold(f32::MIN, f32::max);
    let marks: Vec<f32> = items
        .iter()
        .filter(|i| matches!(i.shape(), Shape::Glyph(Glyph::ArticStaccatoBelow)))
        .map(|i| span(Glyph::ArticStaccatoBelow, i.y()).0)
        .collect();
    assert_eq!(marks.len(), 2);
    for top in marks {
        assert!(
            top >= beam_bottom,
            "a staccato at {top} inside the beam (bottom {beam_bottom})"
        );
    }
}
