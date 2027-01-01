// SPDX-License-Identifier: GPL-3.0-or-later

//! The notes of one voice, found by where they end and by the item they start from: what the grace
//! notes ask while they are placed (ADR-0027 §5; SCALETTA F2.23b).
//!
//! # Why an index
//! A grace note takes its time from a neighbour: an acciaccatura or an `After` grace from the
//! previous note, which ends earlier, an appoggiatura from its main note, which starts later. Each
//! of them used to look for that neighbour among all the notes of the instrument, so the cost grew
//! with graces times notes: with an acciaccatura before each of 4 000 quarters, 95 % of the whole
//! performance was spent looking (F2.23a, point D5 of the review of 2026-11-08).
//!
//! # Why not a cursor
//! The graces are met in playing order, so a cursor moving along the notes looks enough. It is not:
//! the performance offsets are already in the notes here, and they can carry a note before or after
//! its neighbours by any amount (ADR-0027 §8), so the notes are not in the order of their items. A
//! set ordered by end stays right wherever they are.
//!
//! # The same answers as before
//! The searches this module replaces are kept in its tests (`scans`): in a test build every
//! question is asked to both, and a different answer fails the test.

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::ops::Bound;

use orchestra_core_time::{Duration, Position};

use super::{Chain, PerformError, Slot};

/// The notes of the chains of one voice, by end and by first item.
///
/// # Invariants
/// - Every index is one of the list of notes the index was made from, which is given again to every
///   method and whose notes are neither added, removed nor moved in between.
/// - `by_end` holds the end each note has **now**: only [`shorten_previous`](Self::shorten_previous)
///   may change an end while the index is in use.
pub(super) struct VoiceNotes {
    /// The voice, by its place in the instrument.
    #[cfg(test)]
    voice: usize,
    /// (end, place in the list) of every note, by end. The place is reversed so that, among notes
    /// ending together, walking **backwards** meets the first of the list first: the noteheads of a
    /// chord end together but may start apart (each has its own onset offset), so which of them is
    /// "the previous note" decides how long it is, and the first of the list always was.
    by_end: BTreeSet<(Position, Reverse<usize>)>,
    /// (first item, place in the list) of every note, sorted.
    by_item: Vec<(usize, usize)>,
}

impl VoiceNotes {
    /// The index of the notes of voice `v` among `notes`. O(n + m log m) for the m notes of the
    /// voice among the n of the instrument.
    pub(super) fn new(notes: &[(Chain, Slot)], v: usize) -> Self {
        let mut by_end = Vec::new();
        let mut by_item = Vec::new();
        for (k, (chain, slot)) in notes.iter().enumerate() {
            // A chain belongs to the voice of its first notehead (a tie may cross voices).
            if let Some(&(cv, item, _)) = chain.links.first()
                && cv == v
            {
                by_end.push((slot.note.end, Reverse(k)));
                by_item.push((item, k));
            }
        }
        by_item.sort_unstable();
        Self {
            #[cfg(test)]
            voice: v,
            // Collected at once, the set is built from a sorted list, not by m insertions.
            by_end: by_end.into_iter().collect(),
            by_item,
        }
    }

    /// The end of the previous note before `at` (the latest end at or before `at` among the notes
    /// **that start before `at`**), with its length, or `(at, None)` when there is none.
    /// O(log m), plus one step for each note skipped for starting at or after `at`.
    ///
    /// # Why "that start before `at`"
    /// The notes here are not bounded yet (ADR-0027 §8 bounds them after the graces are placed), so
    /// a note with a large negative length offset can end before it starts. Such a note, starting
    /// after `at` but ending before it, is not "the previous note"; taking it made an acciaccatura
    /// take time from a note two bars later, so the incremental update (which assumes a grace reads
    /// at most the bar before) disagreed with a full computation (fix of 2026-11-23, a case found
    /// on macOS CI). Only such notes are skipped, and they are rare.
    ///
    /// # Errors
    /// The arithmetic errors of the note's length.
    pub(super) fn previous_end(
        &self,
        notes: &[(Chain, Slot)],
        at: Position,
    ) -> Result<(Position, Option<Duration>), PerformError> {
        // `Reverse(0)` is the greatest place, so the bound takes in every note ending at `at`.
        let previous = self
            .by_end
            .range(..=(at, Reverse(0)))
            .rev()
            .filter_map(|&(_, Reverse(k))| notes.get(k))
            .map(|(_, slot)| &slot.note)
            .find(|note| note.start < at);
        let found = match previous {
            Some(note) => (note.end, Some(note.end.checked_duration_since(note.start)?)),
            None => (at, None),
        };
        #[cfg(test)]
        assert_eq!(found, scans::previous_end(notes, self.voice, at)?);
        Ok(found)
    }

    /// Ends at `from` every note that starts before `from` and ends after it, at or before `at`
    /// (the previous notes a grace takes its time from). O((k + 1) log m) for the k notes that end
    /// between the two.
    pub(super) fn shorten_previous(
        &mut self,
        notes: &mut [(Chain, Slot)],
        at: Position,
        from: Position,
    ) {
        #[cfg(test)]
        let expected = scans::after_shortening(notes, self.voice, at, from);
        // The graces always take a stretch that ends at or before `at`, so this holds today (even a
        // previous note of negative length gives a `from` halfway between its end and its start,
        // both before `at`). It is tested because a range with its ends swapped would panic, and
        // because nothing can end between the two if it does not hold.
        if from < at {
            let moved: Vec<(Position, Reverse<usize>)> = self
                .by_end
                .range((
                    Bound::Excluded((from, Reverse(0))),
                    Bound::Included((at, Reverse(0))),
                ))
                .filter(|&&(_, Reverse(k))| {
                    notes.get(k).is_some_and(|(_, slot)| slot.note.start < from)
                })
                .copied()
                .collect();
            for key in moved {
                let (_, Reverse(k)) = key;
                if let Some((_, slot)) = notes.get_mut(k) {
                    slot.note.end = from;
                    // The note and the index change together (see the invariants).
                    self.by_end.remove(&key);
                    self.by_end.insert((from, Reverse(k)));
                }
            }
        }
        #[cfg(test)]
        assert_eq!(expected, scans::bounds_of(notes));
    }

    /// Starts at `start` every note whose first notehead is in the item `item`: the main note of a
    /// run of appoggiaturas, one note for each notehead of its chord. O(log m + k) for its k notes.
    pub(super) fn delay_main(&self, notes: &mut [(Chain, Slot)], item: usize, start: Position) {
        #[cfg(test)]
        let expected = scans::after_delaying(notes, (self.voice, item), start);
        let first = self.by_item.partition_point(|&(i, _)| i < item);
        let main = self.by_item.get(first..).unwrap_or(&[]);
        for &(_, k) in main.iter().take_while(|&&(i, _)| i == item) {
            if let Some((_, slot)) = notes.get_mut(k) {
                // Only the start: the order of `by_end` does not depend on it.
                slot.note.start = start;
            }
        }
        #[cfg(test)]
        assert_eq!(expected, scans::bounds_of(notes));
    }
}

/// The searches through all the notes that [`VoiceNotes`] replaces, as they were until F2.23b: the
/// reference every answer of the index is compared with in a test build.
#[cfg(test)]
mod scans {
    use orchestra_core_time::{Duration, Position};

    use super::{Chain, PerformError, Slot};
    use crate::perform::PlayedNote;

    /// The start and end of every note: all that the graces may change in them.
    pub(super) fn bounds_of(notes: &[(Chain, Slot)]) -> Vec<(Position, Position)> {
        notes
            .iter()
            .map(|(_, slot)| (slot.note.start, slot.note.end))
            .collect()
    }

    /// What `VoiceNotes::previous_end` must answer. O(notes).
    pub(super) fn previous_end(
        notes: &[(Chain, Slot)],
        v: usize,
        at: Position,
    ) -> Result<(Position, Option<Duration>), PerformError> {
        let mut best: Option<&PlayedNote> = None;
        for (chain, slot) in notes {
            let note = &slot.note;
            if chain.links.first().is_none_or(|&(cv, _, _)| cv != v)
                || note.end > at
                || note.start >= at
            {
                continue;
            }
            // Strictly later: among equal ends the first of the list stays.
            if best.is_none_or(|b| note.end > b.end) {
                best = Some(note);
            }
        }
        Ok(match best {
            Some(note) => (note.end, Some(note.end.checked_duration_since(note.start)?)),
            None => (at, None),
        })
    }

    /// The bounds `VoiceNotes::shorten_previous` must leave. O(notes).
    pub(super) fn after_shortening(
        notes: &[(Chain, Slot)],
        v: usize,
        at: Position,
        from: Position,
    ) -> Vec<(Position, Position)> {
        notes
            .iter()
            .map(|(chain, slot)| {
                let note = &slot.note;
                let shortened = chain.links.first().is_some_and(|&(cv, _, _)| cv == v)
                    && note.end > from
                    && note.end <= at
                    && note.start < from;
                (note.start, if shortened { from } else { note.end })
            })
            .collect()
    }

    /// The bounds `VoiceNotes::delay_main` must leave. O(notes).
    pub(super) fn after_delaying(
        notes: &[(Chain, Slot)],
        main: (usize, usize),
        start: Position,
    ) -> Vec<(Position, Position)> {
        notes
            .iter()
            .map(|(chain, slot)| {
                let is_main = chain
                    .links
                    .first()
                    .is_some_and(|&(cv, ci, _)| (cv, ci) == main);
                let note = &slot.note;
                (if is_main { start } else { note.start }, note.end)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use orchestra_core_model::{
        Alteration, BaseValue, Clef, Document, DocumentBuilder, Grace, GraceAttach, GraceKind,
        Interval, Key, Metronome, Mode, NoteId, NoteValue, PerformanceOffsets, Pitch, Placement,
        Step, TempoMark, Tie,
    };
    use orchestra_core_time::{Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
    use proptest::prelude::*;

    use crate::{Performance, Unrolled};

    /// `n/den` of a whole note.
    fn d(n: i64, den: i64) -> Duration {
        Duration::from_rational(Rational::new(n, den).unwrap())
    }

    /// What is written on one beat of one voice: small random numbers, read by [`score`].
    type Beat = (u8, u8, u8, (i64, i64), (i64, i64));

    /// A random beat: the graces before it, how many of them, whether it is a chord and tied to the
    /// beat before, then the onset and length offsets (in 32nds) of its two noteheads. The offsets
    /// reach over several beats both ways, so that notes overtake each other, end together, and end
    /// before they start.
    fn beat() -> impl Strategy<Value = Beat> {
        // Mostly no offset or a small one; now and then one of several beats.
        let offset = || prop_oneof![4 => Just(0_i64), 3 => -4_i64..5, 1 => -48_i64..49];
        (
            0_u8..6,
            1_u8..4,
            0_u8..8,
            (offset(), offset()),
            (offset(), offset()),
        )
    }

    /// A score of one instrument with two voices of quarters, one for each of `voices`, bars 1–2
    /// repeated, with graces of the three kinds, chords, ties and offsets.
    fn score(voices: [&[Beat]; 2]) -> Document {
        let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
        let tempo = Tempo::new(d(1, 4), Rational::from_integer(120).unwrap()).unwrap();
        let mut b = DocumentBuilder::new(
            meters,
            TempoMark::immediate(None, Metronome::shown(tempo)).unwrap(),
            Key::traditional(0, Mode::Major).unwrap(),
        )
        .unwrap();
        let count = voices[0].len().max(voices[1].len()).div_ceil(4).max(2);
        let bars: Vec<_> = (0..count).map(|_| b.add_bar().unwrap()).collect();
        b.add_repeat_start(bars[0]).unwrap();
        b.add_repeat_end(bars[1], 2).unwrap();
        let track = b
            .add_instrument_track("Flute", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
            .unwrap();
        let (first, staff) = {
            let instrument = b.document().track(track).unwrap().instrument();
            (instrument.voices()[0].id(), instrument.staves()[0].id())
        };
        let second = b.add_voice(staff).unwrap();
        let low = Pitch::new(Step::C, Alteration::NATURAL, 5);
        let high = Pitch::new(Step::E, Alteration::NATURAL, 5);
        for (voice, beats) in [first, second].into_iter().zip(voices) {
            let mut before: Option<NoteId> = None;
            for (i, &(graces, many, shape, one, two)) in beats.iter().enumerate() {
                let bar = bars[i / 4];
                let at = Placement::new(voice, bar, d(i64::try_from(i % 4).unwrap(), 4));
                let eighth = NoteValue::plain(BaseValue::Eighth);
                let mut grace = |at, kind, attach| {
                    for _ in 0..many {
                        b.add_grace_chord(at, Grace { kind, attach }, eighth, &[low])
                            .unwrap();
                    }
                };
                let (crushed, leaning) = (GraceKind::Acciaccatura, GraceKind::Appoggiatura);
                if graces == 1 || graces == 3 {
                    grace(at, crushed, GraceAttach::Before);
                }
                if graces == 2 || graces == 3 {
                    grace(at, leaning, GraceAttach::Before);
                }
                let quarter = NoteValue::plain(BaseValue::Quarter);
                let pitches: &[Pitch] = if shape % 2 == 0 { &[low, high] } else { &[low] };
                let ids = b.add_chord(at, quarter, pitches).unwrap();
                if graces == 4 {
                    // `After` graces, where this quarter ends.
                    let end = Placement::new(voice, bar, d(i64::try_from(i % 4 + 1).unwrap(), 4));
                    for _ in 0..many {
                        let after = Grace {
                            kind: crushed,
                            attach: GraceAttach::After,
                        };
                        b.add_grace_chord(end, after, eighth, &[low]).unwrap();
                    }
                }
                for (&note, (onset, length)) in ids.notes.iter().zip([one, two]) {
                    let offsets = PerformanceOffsets {
                        onset: d(onset, 32),
                        length: d(length, 32),
                        velocity: 0,
                    };
                    b.set_offsets(note, offsets).unwrap();
                }
                if let Some(before) = before
                    && shape >= 6
                {
                    b.set_tie(before, Tie::To(ids.notes[0])).unwrap();
                }
                before = Some(ids.notes[0]);
            }
        }
        b.build().unwrap()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(512))]

        /// On random scores every search of the grace notes answers as the search through all the
        /// notes: the comparisons are inside the three methods, in test builds.
        #[test]
        fn the_index_answers_as_the_searches_it_replaces(
            one in prop::collection::vec(beat(), 1..17),
            two in prop::collection::vec(beat(), 0..17),
        ) {
            let doc = score([&one, &two]);
            let path = Unrolled::new(&doc).unwrap();
            Performance::new(&doc, &path).unwrap();
        }
    }
}
