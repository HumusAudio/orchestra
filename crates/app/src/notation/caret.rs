// SPDX-License-Identifier: GPL-3.0-or-later

//! # The note-input caret as the view draws it (F2.22a2a, ADR-0066 SI1, SI7)
//!
//! While note input is on, the window keeps a [`Caret`] (a voice, a bar, an offset: view state of
//! the model, ADR-0066 SI1) and the duration the next entry will have. This module turns them
//! into what the score's widgets draw:
//!
//! - a **vertical line** across the caret's staff, from a space above its top line to a space
//!   below its bottom line, just before the event the next entry overwrites;
//! - above the line, the **current duration**, composed of Bravura's own glyphs (a notehead, a
//!   stem, a flag, the dots), drawn small.
//!
//! Both in `ink-selected`, the score's selection colour (ADR-0062), and not in the interface's
//! accent: the owner's precision of SI7 in F2.22a2a (choice J7). `ink-selected` is checked for
//! contrast on both papers, light and dark (ADR-0062, the theme's contrast tests); the accent is
//! a colour of the interface's surfaces, never checked against the paper.
//!
//! # Where the line stands
//! The window computes a [`CaretMark`] when the caret or the document changes: the bar and staff
//! to draw in, the IDs of the event that **starts** at the caret (the event, and its notes, whose
//! noteheads carry their own IDs, ADR-0056 EG7), and the caret's fraction of the bar. The system
//! widget then finds the line's x **while recording**, from the items of that bar and staff: the
//! leftmost glyph of the event (a notehead, an accidental, a rest), a little to its left. So the
//! line follows the music through every re-layout and zoom without being computed again, and the
//! widgets still read no document (they have none).
//!
//! Without such an event (an empty bar written by *Insert bars*, the gap after a tuplet, the end
//! of the score) the line stands at the caret's fraction of the bar's free width, from the end of
//! its prefix (clef, key, time signature) to its barline: the start of an empty bar, the end of
//! the last bar.
//!
//! # Cost
//! [`CaretMark::new`]: O(log m) for the bar's length and O(k) for the k events of the caret's bar
//! (the event under it), plus O(notes of its chord). Recording: O(items of one bar on one staff)
//! to find the x, and at most five items for the duration.

use orchestra_core_model::{BaseValue, Caret, Document, EventId, NoteValue, StaffId};
use orchestra_core_time::{BarIndex, Duration};
use orchestra_notation_layout::item::{Item, ItemKind, SMALL_SCALE};
use orchestra_notation_layout::line::PlacedBar;
use orchestra_notation_layout::smufl::{Anchor, Glyph};

/// The gap between the line and the event's leftmost glyph, staff spaces: enough to see the line
/// apart from an accidental or a notehead, small enough to read it as "before this event".
const GAP: f32 = 0.45;

/// How far the line reaches beyond the staff's top and bottom lines, staff spaces: one space, as
/// MuseScore's caret.
const OVERHANG: f32 = 1.0;

/// The line's thickness, staff spaces: a little thicker than a stem (0.12), so it reads as
/// something laid over the music rather than part of it.
pub(super) const LINE_WIDTH: f32 = 0.2;

/// The height of a five-line staff, staff spaces: from its top line (y = 0) to its bottom line.
/// Staves of one or three lines (percussion) are drawn as the program draws every staff today:
/// the rows place every staff with five lines' height.
const STAFF_HEIGHT: f32 = 4.0;

/// Where the duration's notehead stands above the staff's top line, staff spaces (y grows
/// downwards: a negative y is above the top line): its centre half a space above the line's top
/// end, so the stem and the flag rise above it into the free space over the staff.
const NOTEHEAD_Y: f32 = -(OVERHANG + 0.9);

/// The stem of the small duration, staff spaces: three and a half spaces as a normal stem, at the
/// small scale.
const STEM_LENGTH: f32 = 3.5 * SMALL_SCALE;

/// The curve of an open slur (F2.22f2): its gap above the duration's stem, its length and its height,
/// staff spaces. About as wide as the duration with its flag, so it reads as a sign beside the caret
/// and not as a slur of the music.
const SLUR_GAP: f32 = 0.4;
/// See [`SLUR_GAP`].
const SLUR_LENGTH: f32 = 2.4;
/// See [`SLUR_GAP`].
const SLUR_HEIGHT: f32 = 0.6;

/// What the view needs to draw the caret (see the module documentation).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CaretMark {
    /// The bar's index in the document's bar order (the rows' bars are numbered the same way).
    pub(crate) bar: usize,
    /// The staff's index among the engraver's staves (the rows' staff order).
    pub(crate) staff: usize,
    /// The raw IDs of the event that starts at the caret and of its notes: the line stands before
    /// the leftmost glyph that carries one of them. Empty without such an event.
    pub(crate) targets: Vec<u64>,
    /// The caret's offset as a fraction of the bar's length, 0 to 1: the line's place without an
    /// event (0 at the start of an empty bar, 1 at the end of the score).
    pub(crate) fraction: f32,
    /// The duration of the next entry, drawn above the line.
    pub(crate) value: NoteValue,
    /// The voice the next entry goes into, as the user counts it (1 to 4 from the keys; F2.22c2a,
    /// ADR-0066 precision M6): drawn as a small digit after the duration when it is not 1, so the
    /// eye sees which voice it writes in without colours.
    pub(crate) voice: u8,
    /// Whether a slur is open (F2.22f2, ADR-0066 precision AB8): drawn as a small curve above the
    /// duration, until S closes it.
    pub(crate) slur: bool,
}

impl CaretMark {
    /// The mark of `caret` in `doc`, with `value` the duration of the next entry, `voice` the number
    /// of the voice it goes into (1 for the staff's first voice) and `slur` whether a slur is open
    /// (F2.22f2); `None` for a caret that does not point into the document or whose staff the
    /// engraver does not show (`staves` is the engraver's list of staves, top to bottom).
    ///
    /// # Complexity
    /// See the module documentation.
    pub(crate) fn new(
        doc: &Document,
        staves: &[StaffId],
        caret: &Caret,
        value: NoteValue,
        voice: u8,
        slur: bool,
    ) -> Option<Self> {
        let home = voice_staff(doc, caret)?;
        let staff = staves.iter().position(|s| *s == home)?;
        let index = doc.bars().index_of(caret.bar)?;
        let length = doc.meter_map().bar_length(index).ok()?;
        let bar = usize::try_from(index.get()).ok()?;
        // The event under the caret, only inside the bar: at the bar's end (the end of the
        // score) `Caret::event` would look into the next bar, but the line stands here.
        let mut targets = Vec::new();
        if caret.offset < length {
            // The caret's own voice first; without an event of it there (a voice entered in the
            // middle of a bar, F2.22c2a, precision M3), the events of the staff's other voices
            // that start at the caret, so the line stands at the music's column, not at a
            // fraction of the bar.
            let events: Vec<EventId> = match caret.event(doc) {
                Some(id) => vec![id],
                None => staff_events_at(doc, home, index, caret.offset),
            };
            for id in events {
                targets.push(id.get());
                if let Some(chord) = doc.event(id).and_then(|e| e.event().chord()) {
                    targets.extend(chord.notes().map(|note| note.id().get()));
                }
            }
        }
        // A bar has a positive length (the meter map refuses anything else), so the division is
        // defined; the fraction is only a place on the screen, where f32 is enough.
        let ratio = caret.offset.as_rational().to_f64() / length.as_rational().to_f64();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a fraction between 0 and 1, for a position on the screen"
        )]
        let fraction = ratio.clamp(0.0, 1.0) as f32;
        Some(Self {
            bar,
            staff,
            targets,
            fraction,
            value,
            voice,
            slur,
        })
    }

    /// The line's x in `bar` (the placed bar the mark is in), bar-local staff spaces: before the
    /// leftmost glyph of the caret's event on the mark's staff, or at the mark's fraction of the
    /// bar's free width (see the module documentation). O(items of the bar on that staff).
    pub(crate) fn x_in(&self, bar: &PlacedBar) -> f32 {
        let leftmost = bar
            .staff(self.staff)
            .iter()
            .filter(|item| matches!(item.kind(), ItemKind::Glyph))
            .filter(|item| {
                item.target()
                    .is_some_and(|target| self.targets.contains(&target.get()))
            })
            .map(|item| item.bounds().0)
            .reduce(f32::min);
        if let Some(left) = leftmost {
            return left - GAP;
        }
        // The free width: from the prefix's end (0 without a prefix) to the barline, a gap in from
        // each side so the line never touches a clef or the barline.
        let start = bar.prefix_end + GAP;
        let end = (bar.width - GAP).max(start);
        (end - start).mul_add(self.fraction, start)
    }

    /// The items that draw the caret at bar-local x `x`, in the staff's coordinates (y from its
    /// top line, downwards): the duration above the line. Untargeted (the caret is no
    /// object of the document: a click on it hits what is under it). At most eight items or so (notehead, stem, flag, the dots a value
    /// can have, the voice's digit, the two of a slur).
    pub(crate) fn items(&self, x: f32) -> Vec<Item> {
        let mut items = Vec::with_capacity(6);
        // Only the duration is built here: the line has a thickness of its own, which no kind
        // of `Item::line` has, so the widget draws it as a rectangle ([`Self::line`]).
        let base = self.value.base();
        let head = notehead(base);
        let width = head.metrics().bbox.ne.x * SMALL_SCALE;
        // The notehead centred on the line.
        let head_x = x - width / 2.0;
        items.push(Item::small_glyph(head, head_x, NOTEHEAD_Y, None));
        if has_stem(base) {
            // The up stem at the notehead's stem anchor (its bottom-right corner), rising.
            let anchor = head
                .metrics()
                .anchor(Anchor::StemUpSe)
                .map_or(width, |a| a.x * SMALL_SCALE);
            let stem_x = head_x + anchor - ItemKind::Stem.thickness() / 2.0;
            let top = NOTEHEAD_Y - STEM_LENGTH;
            items.push(Item::line(ItemKind::Stem, stem_x, top, STEM_LENGTH, None));
            if let Some(flag) = flag(base) {
                items.push(Item::small_glyph(
                    flag,
                    stem_x - ItemKind::Stem.thickness() / 2.0,
                    top,
                    None,
                ));
            }
        }
        // The dots after the notehead, in the space above it (a notehead in a space keeps its dot
        // at its own height).
        let mut dot_x = head_x + width + 0.25;
        for _ in 0..self.value.dots() {
            items.push(Item::small_glyph(
                Glyph::AugmentationDot,
                dot_x,
                NOTEHEAD_Y,
                None,
            ));
            dot_x += 0.45;
        }
        // The voice's number after the duration (precision M6), a tuplet digit of Bravura: the
        // score's own digits, small, readable at every zoom, centred on the notehead's height.
        if self.voice > 1
            && let Some(digit) = voice_digit(self.voice)
        {
            let flag_room = if flag(base).is_some() && has_stem(base) {
                0.6
            } else {
                0.0
            };
            items.push(Item::small_glyph(
                digit,
                dot_x + flag_room + 0.15,
                NOTEHEAD_Y + 0.5,
                None,
            ));
        }
        // An open slur (F2.22f2, precision AB8): a small curve over the duration, clear of its stem
        // and flag, starting at the line: it goes on to the right, where the next notes will be.
        if self.slur {
            let y = NOTEHEAD_Y - STEM_LENGTH - SLUR_GAP;
            let peak = (x + SLUR_LENGTH / 2.0, y - SLUR_HEIGHT);
            items.extend(Item::slur(true, (x, y), (SLUR_LENGTH, 0.0), peak, None));
        }
        items
    }

    /// The line's rectangle at bar-local x `x`, in the staff's coordinates: (left, top, right,
    /// bottom), staff spaces. O(1).
    pub(crate) fn line(x: f32) -> (f32, f32, f32, f32) {
        let half = LINE_WIDTH / 2.0;
        (x - half, -OVERHANG, x + half, STAFF_HEIGHT + OVERHANG)
    }
}

/// The staff the caret's voice is drawn on by default: its home staff. O(1) average.
fn voice_staff(doc: &Document, caret: &Caret) -> Option<StaffId> {
    doc.voice(caret.voice).map(|(_, voice)| voice.home_staff())
}

/// The non-grace events of every voice of `staff`'s instrument drawn on `staff` that start at
/// `offset` of bar `index`: the column the caret stands at when its own voice has nothing there.
///
/// # Complexity
/// O(events of the bar in the instrument's voices): a handful of voices, a bar each.
fn staff_events_at(
    doc: &Document,
    staff: StaffId,
    index: BarIndex,
    offset: Duration,
) -> Vec<EventId> {
    let Some((instrument, _)) = doc.staff(staff) else {
        return Vec::new();
    };
    instrument
        .voices()
        .iter()
        .flat_map(|voice| voice.events_at(index))
        .filter(|placed| {
            placed.offset() == offset
                && placed.event().grace().is_none()
                && placed.event().staff() == staff
        })
        .map(|placed| placed.event().id())
        .collect()
}

/// The tuplet digit of Bravura for a voice number from 2 to 9 (the keys reach 4). O(1).
const fn voice_digit(voice: u8) -> Option<Glyph> {
    Some(match voice {
        2 => Glyph::Tuplet2,
        3 => Glyph::Tuplet3,
        4 => Glyph::Tuplet4,
        5 => Glyph::Tuplet5,
        6 => Glyph::Tuplet6,
        7 => Glyph::Tuplet7,
        8 => Glyph::Tuplet8,
        9 => Glyph::Tuplet9,
        _ => return None,
    })
}

/// The notehead of `base`: the engraver's choice (a breve's for the breve and longer). O(1).
const fn notehead(base: BaseValue) -> Glyph {
    match base {
        BaseValue::Maxima | BaseValue::Longa | BaseValue::Breve => Glyph::NoteheadDoubleWhole,
        BaseValue::Whole => Glyph::NoteheadWhole,
        BaseValue::Half => Glyph::NoteheadHalf,
        _ => Glyph::NoteheadBlack,
    }
}

/// Whether `base` is drawn with a stem: the half note and shorter. (The longa and the maxima have
/// one too in mensural notation; the caret shows them with the breve's notehead alone, which is
/// how the engraver draws them, F2.20.) O(1).
const fn has_stem(base: BaseValue) -> bool {
    !matches!(
        base,
        BaseValue::Maxima | BaseValue::Longa | BaseValue::Breve | BaseValue::Whole
    )
}

/// The up flag of `base`, for the eighth to the sixty-fourth (the keys reach no shorter value),
/// the 128th's for anything shorter. O(1).
const fn flag(base: BaseValue) -> Option<Glyph> {
    Some(match base {
        BaseValue::Eighth => Glyph::Flag8thUp,
        BaseValue::Sixteenth => Glyph::Flag16thUp,
        BaseValue::ThirtySecond => Glyph::Flag32ndUp,
        BaseValue::SixtyFourth => Glyph::Flag64thUp,
        BaseValue::OneHundredTwentyEighth
        | BaseValue::TwoHundredFiftySixth
        | BaseValue::FiveHundredTwelfth
        | BaseValue::OneThousandTwentyFourth => Glyph::Flag128thUp,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;

    use super::*;

    /// The raw ID an item carries.
    fn raw(target: Option<NonZeroU64>) -> Option<u64> {
        target.map(NonZeroU64::get)
    }

    /// A mark of `value` with no event under it, at `fraction` of its bar.
    fn mark(value: NoteValue, fraction: f32) -> CaretMark {
        CaretMark {
            bar: 0,
            staff: 0,
            targets: Vec::new(),
            fraction,
            value,
            voice: 1,
            slur: false,
        }
    }

    /// A placed bar of one staff holding `items`, `width` wide, its prefix ending at `prefix`.
    fn bar(items: Vec<Item>, width: f32, prefix: f32) -> PlacedBar {
        PlacedBar {
            bar: orchestra_core_model::BarId::from_raw(1).unwrap(),
            x: 0.0,
            width,
            prefix_end: prefix,
            staves: vec![items],
        }
    }

    /// The duration's items: a notehead alone for the whole note; notehead, stem and flag for the
    /// eighth; and a dot more for a dotted value. None of them is a target.
    #[test]
    fn the_duration_is_composed_of_bravura_glyphs() {
        let whole = mark(NoteValue::plain(BaseValue::Whole), 0.0).items(5.0);
        assert_eq!(whole.len(), 1);
        let eighth = mark(NoteValue::plain(BaseValue::Eighth), 0.0).items(5.0);
        assert_eq!(eighth.len(), 3);
        assert_eq!(eighth[1].kind(), ItemKind::Stem);
        let dotted = mark(NoteValue::new(BaseValue::Quarter, 1).unwrap(), 0.0).items(5.0);
        assert_eq!(dotted.len(), 3);
        assert!(
            whole
                .iter()
                .chain(&eighth)
                .all(|i| raw(i.target()).is_none())
        );
        // Centred on the line: the notehead's middle is at x.
        let (left, _, right, _) = whole[0].bounds();
        assert!((f32::midpoint(left, right) - 5.0).abs() < 0.3);
    }

    /// A voice other than the first adds its number after the duration (precision M6); voice 1
    /// adds nothing.
    #[test]
    fn the_voice_number_follows_the_duration() {
        let mut quarter = mark(NoteValue::plain(BaseValue::Quarter), 0.0);
        assert_eq!(quarter.items(5.0).len(), 2);
        quarter.voice = 2;
        let items = quarter.items(5.0);
        assert_eq!(items.len(), 3);
        // After the notehead, to its right.
        assert!(items[2].bounds().0 > items[0].bounds().2);
    }

    /// The line stands before the leftmost glyph of the event under the caret, else at the
    /// caret's fraction of the free width.
    #[test]
    fn the_line_stands_before_its_event() {
        let id = NonZeroU64::new(7);
        let other = NonZeroU64::new(8);
        let items = vec![
            Item::glyph(Glyph::NoteheadBlack, 4.0, 1.0, other),
            Item::glyph(Glyph::AccidentalSharp, 9.0, 2.0, id),
            Item::glyph(Glyph::NoteheadBlack, 10.0, 2.0, id),
        ];
        let placed = bar(items, 20.0, 2.0);
        let mut on_event = mark(NoteValue::plain(BaseValue::Quarter), 0.5);
        on_event.targets = vec![7];
        let sharp_left = Item::glyph(Glyph::AccidentalSharp, 9.0, 2.0, id).bounds().0;
        assert!((on_event.x_in(&placed) - (sharp_left - GAP)).abs() < 1e-4);
        // No event: the start of the free width, its end, its middle.
        let start = mark(NoteValue::plain(BaseValue::Quarter), 0.0).x_in(&placed);
        assert!((start - (2.0 + GAP)).abs() < 1e-4);
        let end = mark(NoteValue::plain(BaseValue::Quarter), 1.0).x_in(&placed);
        assert!((end - (20.0 - GAP)).abs() < 1e-4);
        let line = CaretMark::line(end);
        assert!(line.1 < 0.0 && line.3 > STAFF_HEIGHT);
    }
}
