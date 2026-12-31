// SPDX-License-Identifier: GPL-3.0-or-later

//! Moving the selection from the keyboard (SCALETTA F2.21c2b1, ADR-0064 KS3–KS5): the next or the
//! previous event, bar, note of a chord or staff, the first and the last event, and the ways of
//! extending a selection, all computed on the document's IDs.
//!
//! # Why here
//! The rules read only the document (voices, bars, chords) and change only the [`Selection`], a
//! value of this crate (ADR-0063 SL3): they are the same for every view that selects (the notation
//! view today, the DAW view in F3), and they can be tested without an interface.
//!
//! # The cursor
//! Every move starts from one place, the **cursor**: the last object of an object selection (the
//! one picked last, so Shift+→ goes on from where the user is), or a cell of a range. A note's
//! cursor is its chord; any other object (a slur, a dynamic…) has no cursor, so a move from it
//! starts again as from nothing. With nothing selected, a horizontal move selects the first event
//! of the bar the view gives as **in sight** (the first bar of the first system the user sees),
//! on the first staff.
//!
//! # Order
//! Staves in score order (tracks, then each instrument's staves top to bottom: the engraver's
//! order); on a staff, the instrument's first voice whose home staff it is (ADR-0064 KS3); events
//! in a voice by bar, then by their order in the bar's chunk (offset, then slot: grace chords
//! before their main event). Empty bars are skipped, except those under a **bar repeat** (%,
//! F2.22d3, ADR-0066 R9): the sign is a stop of its own, selected as its bar on its staff (a range
//! of one cell; a two- or four-bar sign, as all its bars, AG9), since the bar holds no event. Moves of single events (Shift+arrows) pass over it.
//!
//! # Cost
//! A move is O(staves) to list the staves, plus O(bars skipped) for empty bars and O(events of a
//! bar) to find an event in its chunk: nothing near a frame's budget, and done once per key press.
//! The list of staves is the only allocation.

use std::ops::ControlFlow;

use crate::document::{Document, Voice};
use crate::id::{BarId, EventId, NoteId, StaffId, VoiceId};
use crate::selection::{BarCell, BarRange, Selected, Selection};
use orchestra_core_time::{BarIndex, Duration};

/// Which way a move goes. For a horizontal move, back or on in time; for a vertical one,
/// [`Direction::Previous`] is **up** (a higher note, the staff above) and [`Direction::Next`] is
/// down, as staves are listed top to bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Earlier in time, or up.
    Previous,
    /// Later in time, or down.
    Next,
}

/// A move of the selection from the keyboard (ADR-0064 KS2–KS5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Move {
    /// ← and →: the previous or next event of the cursor's voice, alone. From a range, its first
    /// or last event on the anchor's staff. From nothing, the first event in sight.
    Event(Direction),
    /// Shift+← and Shift+→: the event beside the cursor joins the selection; if it is already in
    /// it (the user turns back), the cursor leaves it instead, as a text selection shrinks.
    ExtendEvent(Direction),
    /// Primary+← and Primary+→: the first event of the next bar; back, the first event of the
    /// cursor's bar, or of the previous bar when the cursor is already the first. A range moves
    /// as a single cell.
    Bar(Direction),
    /// Primary+Shift+← and Primary+Shift+→: a range of bars whose focus moves by one bar (from an
    /// object, the range starts at its cell).
    ExtendBar(Direction),
    /// Alt+↑ and Alt+↓: the next note up or down in a chord, then the event at the same time on the
    /// staff above or below (its lowest note going up, its highest going down).
    Vertical(Direction),
    /// Shift+↑ and Shift+↓: a range whose focus moves to the staff above or below (from an object,
    /// the range starts at its cell).
    ExtendStaff(Direction),
    /// Primary+Home: the first event of the cursor's staff (the first staff without a cursor).
    First,
    /// Primary+End: the last event of the cursor's staff (the first staff without a cursor).
    Last,
}

/// Where a move starts: an event of a voice, and the note of its chord when one is selected.
#[derive(Debug, Clone, Copy)]
struct Cursor {
    /// The event's voice.
    voice: VoiceId,
    /// The voice's home staff.
    staff: StaffId,
    /// The bar holding the event.
    bar: BarIndex,
    /// The event.
    event: EventId,
    /// The selected note of the chord, if a note (not the whole event) is the cursor.
    note: Option<NoteId>,
    /// The event's distance from the start of its bar.
    offset: Duration,
}

impl Selection {
    /// Moves the selection by `step` in `doc` (ADR-0064 KS3–KS5; see [`Move`]). `in_sight` is the
    /// first bar the view shows, where a horizontal move from nothing starts. Returns whether the
    /// selection changed: a move past the first or last event, or from nothing where nothing can
    /// start, leaves it as it is.
    ///
    /// # Complexity
    /// See the module documentation: O(staves + bars skipped + events of a bar).
    pub fn navigate(&mut self, doc: &Document, step: Move, in_sight: Option<BarIndex>) -> bool {
        let staves = staves(doc);
        let next = match step {
            Move::Event(direction) => self.event_move(doc, &staves, direction, in_sight),
            Move::ExtendEvent(direction) => self.extend_event(doc, &staves, direction, in_sight),
            Move::Bar(direction) => self.bar_move(doc, &staves, direction),
            Move::ExtendBar(direction) => self.extend_bar(doc, direction),
            Move::Vertical(direction) => self.vertical(doc, &staves, direction),
            Move::ExtendStaff(direction) => self.extend_staff(doc, &staves, direction),
            Move::First | Move::Last => self.end_move(doc, &staves, step == Move::Last),
        };
        match next {
            Some(selection) if selection != *self => {
                *self = selection;
                true
            }
            _ => false,
        }
    }

    /// [`Move::Event`].
    fn event_move(
        &self,
        doc: &Document,
        staves: &[StaffId],
        direction: Direction,
        in_sight: Option<BarIndex>,
    ) -> Option<Self> {
        if let Some(range) = self.range() {
            // A range collapses to its first event (going back) or its last (going on), on the
            // anchor's staff, as a text selection collapses to an end.
            let (low, high) = bar_span(doc, range)?;
            let voice = voice_of(doc, range.anchor.staff)?;
            if let Some(sign) = self.bar_repeat_sign(doc) {
                // A bar-repeat sign: on to the stop beside it, from its edge that way (a two- or
                // four-bar sign is one stop, AG9).
                let edge = sign_edge(doc, sign, direction)?;
                return beyond(doc, voice, edge, direction, last_bar(doc)?);
            }
            return match direction {
                Direction::Previous => first_stop(doc, voice, low, high),
                Direction::Next => last_stop(doc, voice, low, high),
            };
        }
        let Some(cursor) = cursor(doc, self) else {
            // Nothing (or an object without a cursor): the first event in sight, top staff.
            let voice = voice_of(doc, *staves.first()?)?;
            let start = in_sight.unwrap_or(BarIndex::FIRST);
            return first_stop(doc, voice, start, last_bar(doc)?);
        };
        let (_, voice) = doc.voice(cursor.voice)?;
        match beside_in_bar(voice, &cursor, direction) {
            Some(event) => Some(Self::event(event)),
            None => beyond(doc, voice, cursor.bar, direction, last_bar(doc)?),
        }
    }

    /// [`Move::ExtendEvent`].
    fn extend_event(
        &self,
        doc: &Document,
        staves: &[StaffId],
        direction: Direction,
        in_sight: Option<BarIndex>,
    ) -> Option<Self> {
        if self.range().is_some() {
            // A range grows by bars (Primary+Shift), not by events.
            return None;
        }
        let Some(cursor) = cursor(doc, self) else {
            return self.event_move(doc, staves, direction, in_sight);
        };
        let (_, voice) = doc.voice(cursor.voice)?;
        let beside = Selected::Event(neighbour(voice, &cursor, direction, last_bar(doc)?)?);
        let mut objects = self.objects().to_vec();
        if objects.contains(&beside) {
            // Turning back over what is selected: the cursor leaves, and the event beside it
            // becomes the cursor (moved to the end of the list).
            objects.pop();
            objects.retain(|&object| object != beside);
        } else if let Some(Selected::Note(_)) = objects.last() {
            // A note as cursor: its whole chord takes its place, so the run is of events.
            objects.pop();
            objects.retain(|&object| object != Selected::Event(cursor.event));
            objects.push(Selected::Event(cursor.event));
        }
        objects.push(beside);
        Some(Self::Objects(objects))
    }

    /// [`Move::Bar`].
    fn bar_move(&self, doc: &Document, staves: &[StaffId], direction: Direction) -> Option<Self> {
        let last = last_bar(doc)?;
        if let Some(range) = self.range() {
            // A range moves as one cell: its focus, one bar on; a sign, as one bar (AG9).
            let index = match self.bar_repeat_sign(doc) {
                Some(sign) => sign_edge(doc, sign, direction)?,
                None => doc.bars().index_of(range.focus.bar)?,
            };
            let moved = step_bar(index, direction, last)?;
            let bar = doc.bars().id_at(moved)?;
            let staff = range.focus.staff;
            return Some(
                sign(doc, staff, moved)
                    .unwrap_or(Self::Range(BarRange::single(BarCell { staff, bar }))),
            );
        }
        let (voice, bar, at_start) = match cursor(doc, self) {
            Some(cursor) => {
                let (_, voice) = doc.voice(cursor.voice)?;
                let first = voice.events_at(cursor.bar).first()?.event().id();
                (voice, cursor.bar, first == cursor.event)
            }
            None => (voice_of(doc, *staves.first()?)?, BarIndex::FIRST, true),
        };
        let target = match direction {
            // Back: the start of this bar, unless the cursor is already there.
            Direction::Previous if !at_start => bar,
            _ => step_bar(bar, direction, last)?,
        };
        // The first event of that bar (or its bar-repeat sign), or of the nearest bar with one
        // that way.
        match direction {
            Direction::Next => first_stop(doc, voice, target, last),
            Direction::Previous => (0..=target.get())
                .rev()
                .map(BarIndex::new)
                .find_map(|index| first_stop(doc, voice, index, index)),
        }
    }

    /// [`Move::ExtendBar`].
    fn extend_bar(&self, doc: &Document, direction: Direction) -> Option<Self> {
        let last = last_bar(doc)?;
        let range = match self.range() {
            Some(range) => range,
            None => BarRange::single(cursor_cell(doc, &cursor(doc, self)?)?),
        };
        let index = doc.bars().index_of(range.focus.bar)?;
        let bar = doc.bars().id_at(step_bar(index, direction, last)?)?;
        Some(Self::Range(BarRange {
            anchor: range.anchor,
            focus: BarCell {
                staff: range.focus.staff,
                bar,
            },
        }))
    }

    /// [`Move::ExtendStaff`].
    fn extend_staff(
        &self,
        doc: &Document,
        staves: &[StaffId],
        direction: Direction,
    ) -> Option<Self> {
        let range = match self.range() {
            Some(range) => range,
            None => BarRange::single(cursor_cell(doc, &cursor(doc, self)?)?),
        };
        let at = staves.iter().position(|&s| s == range.focus.staff)?;
        let staff = *staves.get(match direction {
            Direction::Previous => at.checked_sub(1)?,
            Direction::Next => at.checked_add(1)?,
        })?;
        Some(Self::Range(BarRange {
            anchor: range.anchor,
            focus: BarCell {
                staff,
                bar: range.focus.bar,
            },
        }))
    }

    /// [`Move::Vertical`].
    fn vertical(&self, doc: &Document, staves: &[StaffId], direction: Direction) -> Option<Self> {
        if let Some(BarRange { anchor: cell, .. }) = self.bar_repeat_sign(doc) {
            // From a bar-repeat sign: the start of its first bar on another staff.
            let bar = doc.bars().index_of(cell.bar)?;
            return other_staff(doc, staves, (cell.staff, bar, Duration::ZERO), direction);
        }
        let cursor = cursor(doc, self)?;
        let placed = doc.event(cursor.event)?;
        // Within the chord first: the next note up (Previous) or down (Next).
        if let Some(chord) = placed.event().chord() {
            let notes: Vec<NoteId> = chord.notes().map(crate::event::Note::id).collect();
            let within = match cursor.note {
                // From the whole chord: its highest note going up, its lowest going down.
                None => match direction {
                    Direction::Previous => notes.last().copied(),
                    Direction::Next => notes.first().copied(),
                },
                Some(note) => {
                    let at = notes.iter().position(|&n| n == note)?;
                    match direction {
                        Direction::Previous => notes.get(at.checked_add(1)?).copied(),
                        Direction::Next => at.checked_sub(1).and_then(|i| notes.get(i).copied()),
                    }
                }
            };
            if let Some(note) = within {
                return Some(Self::Objects(vec![Selected::Note(note)]));
            }
        }
        // Then the staves that way.
        other_staff(
            doc,
            staves,
            (cursor.staff, cursor.bar, cursor.offset),
            direction,
        )
    }

    /// [`Move::First`] and [`Move::Last`].
    fn end_move(&self, doc: &Document, staves: &[StaffId], last: bool) -> Option<Self> {
        let staff = match (self.range(), cursor(doc, self)) {
            (Some(range), _) => range.anchor.staff,
            (None, Some(cursor)) => cursor.staff,
            (None, None) => *staves.first()?,
        };
        let voice = voice_of(doc, staff)?;
        let end = last_bar(doc)?;
        if last {
            last_stop(doc, voice, BarIndex::FIRST, end)
        } else {
            first_stop(doc, voice, BarIndex::FIRST, end)
        }
    }

    /// The selection of one event.
    fn event(event: EventId) -> Self {
        Self::Objects(vec![Selected::Event(event)])
    }
}

impl Selection {
    /// The notes the selection names, for the commands that act on notes (F2.22a2b, ADR-0066 SI4
    /// and precisions K1–K2: ↑ and ↓ move the selected notes): a selected note; every note of a
    /// selected chord; in a range, every note of every chord (grace chords included) placed on
    /// its staves, in every voice, in its bars. Rests and other objects name none. In selection
    /// order, then score order; a note named twice (a note and its chord) appears twice, which
    /// [`crate::Command::ShiftPitch`] tolerates (it moves each tie chain once).
    ///
    /// # Complexity
    /// O(selected objects × notes per chord); for a range, O(staves) to order them plus
    /// O(events of every voice in the range's bars).
    #[must_use]
    pub fn notes(&self, doc: &Document) -> Vec<NoteId> {
        let mut out = Vec::new();
        // Never breaks: every note is collected.
        let _ = self.visit_notes(doc, &mut |note| {
            out.push(note);
            ControlFlow::Continue(())
        });
        out
    }

    /// Whether the selection names at least one note ([`Self::notes`]): then ↑ and ↓ move its
    /// notes, otherwise they scroll (precision K1). Stops at the first note found.
    #[must_use]
    pub fn has_notes(&self, doc: &Document) -> bool {
        self.visit_notes(doc, &mut |_| ControlFlow::Break(()))
            .is_break()
    }

    /// Calls `f` on each note of [`Self::notes`], in its order, until `f` breaks; answers whether
    /// it broke.
    fn visit_notes(
        &self,
        doc: &Document,
        f: &mut dyn FnMut(NoteId) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        let chord_notes = |id: EventId, f: &mut dyn FnMut(NoteId) -> ControlFlow<()>| {
            if let Some(chord) = doc.event(id).and_then(|e| e.event().chord()) {
                for note in chord.notes() {
                    f(note.id())?;
                }
            }
            ControlFlow::Continue(())
        };
        for object in self.objects() {
            match *object {
                Selected::Note(id) => {
                    if doc.note(id).is_some() {
                        f(id)?;
                    }
                }
                Selected::Event(id) => chord_notes(id, f)?,
                // A slur, a dynamic, another drawn object: no notes of its own.
                Selected::Object(_) | Selected::Meter(_) => {}
            }
        }
        self.visit_range_events(doc, &mut |event| {
            if let Some(chord) = event.chord() {
                for note in chord.notes() {
                    f(note.id())?;
                }
            }
            ControlFlow::Continue(())
        })
    }

    /// The chords and rests of the range, grace chords left out (F2.22c2c2, ADR-0066 precision
    /// T4: Primary+2…9 on a range makes a tuplet on each of them): every event placed on the
    /// range's staves, in every voice, in its bars, voice after voice and in score order within a
    /// voice. Empty without a range (selected objects are the window's to list).
    ///
    /// # Complexity
    /// O(staves) to order them plus O(events of every voice in the range's bars).
    #[must_use]
    pub fn range_events(&self, doc: &Document) -> Vec<EventId> {
        let mut out = Vec::new();
        let _ = self.visit_range_events(doc, &mut |event| {
            if event.grace().is_none() {
                out.push(event.id());
            }
            ControlFlow::Continue(())
        });
        out
    }

    /// Whether the selection names a chord or a rest in a tuplet (F2.22d2a, ADR-0066 precision V8):
    /// then *Turn into normal notes* has something to do. Stops at the first one found.
    ///
    /// # Complexity
    /// O(selected objects), or O(events of the range) when none is in a tuplet.
    #[must_use]
    pub fn has_tuplet(&self, doc: &Document) -> bool {
        let selected = self.objects().iter().any(|object| {
            let event = match *object {
                Selected::Event(id) => doc.event(id),
                Selected::Note(id) => doc.note(id).map(|(event, _)| event),
                Selected::Object(_) | Selected::Meter(_) => None,
            };
            event.is_some_and(|found| found.event().tuplet().is_some())
        });
        selected
            || self
                .visit_range_events(doc, &mut |event| {
                    if event.tuplet().is_some() {
                        ControlFlow::Break(())
                    } else {
                        ControlFlow::Continue(())
                    }
                })
                .is_break()
    }

    /// The bars **before which** *System break* and *Page break* act (F2.22d1, ADR-0066 precision
    /// U8, owner's choice A: as MuseScore, a break goes **after** the selected bar; the document
    /// keeps it before the bar that opens the new system, ADR-0059 BR2):
    /// - for selected notes, chords and rests, the bar after the last picked one's;
    /// - for a range, the bar after its last bar, and, when it spans several bars, its first bar
    ///   too, so that the range gets a system (or a page) of its own.
    ///
    /// The first bar of the score is never among them (a system starts there anyway), nor is the
    /// "bar" after the last. Empty when nothing is left: no selection, or only other objects.
    ///
    /// # Complexity
    /// O(selected objects) from the end until one with a bar is found.
    #[must_use]
    pub fn break_bars(&self, doc: &Document) -> Vec<BarId> {
        let mut starts: Vec<u32> = Vec::new();
        if let Some(range) = self.range() {
            let Ok((low, high)) = range.bars(doc) else {
                return Vec::new();
            };
            if low != high {
                starts.push(low.get());
            }
            starts.extend(high.get().checked_add(1));
        } else if let Some(cursor) = cursor(doc, self) {
            starts.extend(cursor.bar.get().checked_add(1));
        }
        starts
            .into_iter()
            .filter(|&index| index > 0)
            .filter_map(|index| doc.bars().id_at(BarIndex::new(index)))
            .collect()
    }

    /// Calls `f` on each event of the range (grace chords included), voice after voice and in
    /// score order within a voice, until `f` breaks; answers whether it broke. Nothing without a
    /// range. The one walk over a range's cells, shared by [`Self::notes`] and
    /// [`Self::range_events`].
    fn visit_range_events(
        &self,
        doc: &Document,
        f: &mut dyn FnMut(&crate::event::Event) -> ControlFlow<()>,
    ) -> ControlFlow<()> {
        let Some(range) = self.range() else {
            return ControlFlow::Continue(());
        };
        let order = staves(doc);
        let position = |staff: StaffId| order.iter().position(|s| *s == staff);
        let (Some(a), Some(b), Some((from, to))) = (
            position(range.anchor.staff),
            position(range.focus.staff),
            bar_span(doc, range),
        ) else {
            return ControlFlow::Continue(());
        };
        let wanted = order.get(a.min(b)..=a.max(b)).unwrap_or(&[]);
        for track in doc.tracks() {
            let instrument = track.instrument();
            // Only instruments with a staff in the range: the others have nothing to give.
            if !instrument.staves().iter().any(|s| wanted.contains(&s.id())) {
                continue;
            }
            for voice in instrument.voices() {
                for index in from.get()..=to.get() {
                    for placed in voice.events_at(BarIndex::new(index)) {
                        let event = placed.event();
                        // The staff the event is drawn on (a cross-staff chord counts there).
                        if !wanted.contains(&event.staff()) {
                            continue;
                        }
                        f(event)?;
                    }
                }
            }
        }
        ControlFlow::Continue(())
    }
}

/// What Alt+↑ or Alt+↓ selects past the staff of `from` (a staff, a bar and an offset in it): on
/// the nearest staff that way with something in this bar, the event sounding at that offset (the
/// last one starting at or before it), or its bar-repeat sign. O(staves + events of the bar).
fn other_staff(
    doc: &Document,
    staves: &[StaffId],
    from: (StaffId, BarIndex, Duration),
    direction: Direction,
) -> Option<Selection> {
    let (staff, bar, offset) = from;
    let at = staves.iter().position(|&s| s == staff)?;
    let mut others: Box<dyn Iterator<Item = &StaffId>> = match direction {
        Direction::Previous => Box::new(staves.get(..at)?.iter().rev()),
        Direction::Next => Box::new(staves.get(at.checked_add(1)?..)?.iter()),
    };
    others.find_map(|&staff| {
        let voice = voice_of(doc, staff)?;
        let events = voice.events_at(bar);
        let Some(placed) = events
            .iter()
            .rev()
            .find(|placed| placed.offset() <= offset)
            .or_else(|| events.first())
        else {
            return sign(doc, staff, bar);
        };
        Some(match placed.event().chord() {
            // Entering a chord from below, its lowest note; from above, its highest.
            Some(chord) => Selection::Objects(vec![Selected::Note(match direction {
                Direction::Previous => chord.notes().next()?.id(),
                Direction::Next => chord.notes().last()?.id(),
            })]),
            None => Selection::event(placed.event().id()),
        })
    })
}

/// The selection of the bar-repeat sign covering `bar` on `staff`, `None` without one (F2.22d3, R9;
/// every bar of a two- or four-bar sign, F2.22g, AG9). Cost of [`Document::bar_repeat_at`].
fn sign(doc: &Document, staff: StaffId, bar: BarIndex) -> Option<Selection> {
    doc.bar_repeat_sign(staff, bar).map(Selection::Range)
}

/// The bar at the edge of `sign` (first to last bar) that way: where a move from it starts. O(1)
/// average.
fn sign_edge(doc: &Document, sign: BarRange, direction: Direction) -> Option<BarIndex> {
    doc.bars().index_of(match direction {
        Direction::Previous => sign.anchor.bar,
        Direction::Next => sign.focus.bar,
    })
}

/// The first stop of `voice` from bar `from` to bar `to` (both included): an event, or the
/// bar-repeat sign of a bar without events. O(bars skipped × log of the bar repeats).
fn first_stop(doc: &Document, voice: &Voice, from: BarIndex, to: BarIndex) -> Option<Selection> {
    (from.get()..=to.get())
        .map(BarIndex::new)
        .find_map(|bar| match voice.events_at(bar).first() {
            Some(placed) => Some(Selection::event(placed.event().id())),
            None => sign(doc, voice.home_staff(), bar),
        })
}

/// The last stop of `voice` from bar `from` to bar `to` (both included), as [`first_stop`].
fn last_stop(doc: &Document, voice: &Voice, from: BarIndex, to: BarIndex) -> Option<Selection> {
    (from.get()..=to.get())
        .rev()
        .map(BarIndex::new)
        .find_map(|bar| match voice.events_at(bar).last() {
            Some(placed) => Some(Selection::event(placed.event().id())),
            None => sign(doc, voice.home_staff(), bar),
        })
}

/// The nearest stop of `voice` in the bars before or after `bar`, `None` past the ends. Cost of
/// [`first_stop`].
fn beyond(
    doc: &Document,
    voice: &Voice,
    bar: BarIndex,
    direction: Direction,
    last: BarIndex,
) -> Option<Selection> {
    let next = step_bar(bar, direction, last)?;
    match direction {
        Direction::Previous => last_stop(doc, voice, BarIndex::FIRST, next),
        Direction::Next => first_stop(doc, voice, next, last),
    }
}

/// The staves in score order: tracks, then each instrument's staves top to bottom (the engraver's
/// order, `Engraver::staves`). O(staves), one allocation.
pub(crate) fn staves(doc: &Document) -> Vec<StaffId> {
    doc.tracks()
        .iter()
        .flat_map(|track| {
            track
                .instrument()
                .staves()
                .iter()
                .map(crate::document::Staff::id)
        })
        .collect()
}

/// The voice a move uses on `staff`: the instrument's first voice whose home staff it is
/// (ADR-0064 KS3). O(staves of the document + voices of the instrument).
fn voice_of(doc: &Document, staff: StaffId) -> Option<&Voice> {
    let (instrument, _) = doc.staff(staff)?;
    instrument
        .voices()
        .iter()
        .find(|voice| voice.home_staff() == staff)
}

/// The index of the last bar, `None` for a document without bars. O(1).
fn last_bar(doc: &Document) -> Option<BarIndex> {
    let count = u32::try_from(doc.bars().len()).ok()?;
    Some(BarIndex::new(count.checked_sub(1)?))
}

/// The bar one step from `bar` in `direction`, within `0..=last`. O(1).
fn step_bar(bar: BarIndex, direction: Direction, last: BarIndex) -> Option<BarIndex> {
    let index = match direction {
        Direction::Previous => bar.get().checked_sub(1)?,
        Direction::Next => bar.get().checked_add(1)?,
    };
    (index <= last.get()).then(|| BarIndex::new(index))
}

/// The bars a range spans, lowest first, as indices. O(1) average.
fn bar_span(doc: &Document, range: BarRange) -> Option<(BarIndex, BarIndex)> {
    let a = doc.bars().index_of(range.anchor.bar)?;
    let b = doc.bars().index_of(range.focus.bar)?;
    Some(if a.get() <= b.get() { (a, b) } else { (b, a) })
}

/// The first event of `voice` from bar `from` to bar `to` (both included). O(bars skipped).
fn first_in(voice: &Voice, from: BarIndex, to: BarIndex) -> Option<EventId> {
    (from.get()..=to.get())
        .map(BarIndex::new)
        .find_map(|index| voice.events_at(index).first())
        .map(|placed| placed.event().id())
}

/// The last event of `voice` from bar `from` to bar `to` (both included). O(bars skipped).
fn last_in(voice: &Voice, from: BarIndex, to: BarIndex) -> Option<EventId> {
    (from.get()..=to.get())
        .rev()
        .map(BarIndex::new)
        .find_map(|index| voice.events_at(index).last())
        .map(|placed| placed.event().id())
}

/// The event before or after the cursor in its own bar, `None` at either end of the bar. O(events
/// of the bar).
fn beside_in_bar(voice: &Voice, cursor: &Cursor, direction: Direction) -> Option<EventId> {
    let events = voice.events_at(cursor.bar);
    let at = events
        .iter()
        .position(|placed| placed.event().id() == cursor.event)?;
    let beside = match direction {
        Direction::Previous => at.checked_sub(1),
        Direction::Next => at.checked_add(1),
    }?;
    events.get(beside).map(|placed| placed.event().id())
}

/// The event before or after the cursor in its voice, across bars (empty bars skipped), `None`
/// at either end of the voice. O(events of the bar + bars skipped).
fn neighbour(
    voice: &Voice,
    cursor: &Cursor,
    direction: Direction,
    last: BarIndex,
) -> Option<EventId> {
    if let Some(event) = beside_in_bar(voice, cursor, direction) {
        return Some(event);
    }
    match direction {
        Direction::Previous => {
            let before = cursor.bar.get().checked_sub(1)?;
            last_in(voice, BarIndex::FIRST, BarIndex::new(before))
        }
        Direction::Next => {
            let after = cursor.bar.get().checked_add(1)?;
            (after <= last.get())
                .then(|| first_in(voice, BarIndex::new(after), last))
                .flatten()
        }
    }
}

/// The cursor of an object selection: its last object, a note or an event (ADR-0064 KS3).
/// `None` for nothing, a range, or another kind of object. O(1) average plus the scan of a
/// chunk ([`Document::event`]).
fn cursor(doc: &Document, selection: &Selection) -> Option<Cursor> {
    let (event, note) = match selection.objects().last()? {
        Selected::Event(event) => (*event, None),
        Selected::Note(note) => {
            let (found, _) = doc.note(*note)?;
            (found.event().id(), Some(*note))
        }
        Selected::Object(_) | Selected::Meter(_) => return None,
    };
    let found = doc.event(event)?;
    let (_, voice) = doc.voice(found.voice())?;
    Some(Cursor {
        voice: found.voice(),
        staff: voice.home_staff(),
        bar: doc.bars().index_of(found.bar())?,
        event,
        note,
        offset: found.offset(),
    })
}

/// The cell of a cursor: its staff and its bar. O(1).
fn cursor_cell(doc: &Document, cursor: &Cursor) -> Option<BarCell> {
    Some(BarCell {
        staff: cursor.staff,
        bar: doc.bars().id_at(cursor.bar)?,
    })
}

#[cfg(test)]
mod tests {
    //! The moves on the editor tests' rich document: a piano (right hand on the treble staff,
    //! left hand on the bass staff) and a flute, 8 bars of 4/4. Right hand, bar 0: a chord C–E,
    //! two grace notes, then D, E, F; bar 1: a triplet G, A, B. Left hand, bar 0: two half notes
    //! C3. Flute: a whole note in bar 3, a quarter in bar 4.
    use super::*;
    use crate::editor_tests::rich;

    /// The events of voice `voice` of track `track` in bar `bar`.
    fn events(doc: &Document, track: usize, voice: usize, bar: u32) -> Vec<EventId> {
        doc.tracks()[track].instrument().voices()[voice]
            .events_at(BarIndex::new(bar))
            .iter()
            .map(|placed| placed.event().id())
            .collect()
    }

    /// The notes of event `event`, lowest first.
    fn notes(doc: &Document, event: EventId) -> Vec<NoteId> {
        doc.event(event)
            .unwrap()
            .event()
            .chord()
            .unwrap()
            .notes()
            .map(crate::event::Note::id)
            .collect()
    }

    /// The selection of one event.
    fn event(id: EventId) -> Selection {
        Selection::Objects(vec![Selected::Event(id)])
    }

    /// The cell of staff `staff` (score order) and bar `bar`.
    fn cell(doc: &Document, staff: usize, bar: usize) -> BarCell {
        BarCell {
            staff: staves(doc)[staff],
            bar: doc.bars().ids()[bar],
        }
    }

    /// ← and →: from nothing to the first event in sight, then event by event across bars; at
    /// the ends nothing changes.
    #[test]
    fn arrows_walk_the_voice() {
        let doc = rich();
        let bar0 = events(&doc, 0, 0, 0);
        let bar1 = events(&doc, 0, 0, 1);
        let mut selection = Selection::None;
        assert!(selection.navigate(&doc, Move::Event(Direction::Next), None));
        assert_eq!(selection, event(bar0[0]));
        // Back from the very first event: nothing changes.
        assert!(!selection.navigate(&doc, Move::Event(Direction::Previous), None));
        assert!(selection.navigate(&doc, Move::Event(Direction::Next), None));
        assert_eq!(selection, event(bar0[1]), "the grace note comes next");
        // From the last event of bar 0 into bar 1, and back.
        selection = event(*bar0.last().unwrap());
        assert!(selection.navigate(&doc, Move::Event(Direction::Next), None));
        assert_eq!(selection, event(bar1[0]));
        assert!(selection.navigate(&doc, Move::Event(Direction::Previous), None));
        assert_eq!(selection, event(*bar0.last().unwrap()));
        // From nothing, in sight from bar 1: its first event.
        let mut selection = Selection::None;
        assert!(selection.navigate(&doc, Move::Event(Direction::Next), Some(BarIndex::new(1))));
        assert_eq!(selection, event(bar1[0]));
    }

    /// Primary+← and Primary+→: bar by bar, back first to the start of the bar; empty bars are
    /// skipped, and past the last event nothing changes.
    #[test]
    fn bars_jump_to_their_first_event() {
        let doc = rich();
        let bar0 = events(&doc, 0, 0, 0);
        let bar1 = events(&doc, 0, 0, 1);
        let mut selection = event(bar0[0]);
        assert!(selection.navigate(&doc, Move::Bar(Direction::Next), None));
        assert_eq!(selection, event(bar1[0]));
        let mut selection = event(*bar0.last().unwrap());
        assert!(selection.navigate(&doc, Move::Bar(Direction::Previous), None));
        assert_eq!(selection, event(bar0[0]), "first the start of the bar");
        assert!(!selection.navigate(&doc, Move::Bar(Direction::Previous), None));
        // The flute: bar 3, bar 4, then its bar-repeat sign (F2.22d3), then nothing.
        let flute3 = events(&doc, 1, 0, 3)[0];
        let flute4 = events(&doc, 1, 0, 4)[0];
        let mut selection = event(flute3);
        assert!(selection.navigate(&doc, Move::Bar(Direction::Next), None));
        assert_eq!(selection, event(flute4));
        assert!(selection.navigate(&doc, Move::Bar(Direction::Next), None));
        let repeat = doc.tracks()[1].instrument().bar_repeats()[0];
        assert_eq!(
            selection,
            Selection::Range(BarRange::single(BarCell {
                staff: repeat.staff(),
                bar: repeat.first(),
            }))
        );
        // Primary+End and Primary+Home on the cursor's staff.
        let _ = selection.navigate(&doc, Move::Last, None);
        assert!(selection.bar_repeat_sign(&doc).is_some(), "the last sign");
        assert!(selection.navigate(&doc, Move::First, None));
        assert_eq!(selection, event(flute3));
    }

    /// Alt+↑ and Alt+↓: through the chord's notes, then to the staff below, entering its chord
    /// from above.
    #[test]
    fn vertical_moves_go_through_the_chord_then_the_staves() {
        let doc = rich();
        let chord = events(&doc, 0, 0, 0)[0];
        let [low, high] = notes(&doc, chord)[..] else {
            panic!("the first chord has two notes");
        };
        let mut selection = event(chord);
        assert!(selection.navigate(&doc, Move::Vertical(Direction::Previous), None));
        assert_eq!(selection, Selection::Objects(vec![Selected::Note(high)]));
        // Nothing above the top staff.
        assert!(!selection.navigate(&doc, Move::Vertical(Direction::Previous), None));
        assert!(selection.navigate(&doc, Move::Vertical(Direction::Next), None));
        assert_eq!(selection, Selection::Objects(vec![Selected::Note(low)]));
        // Below the lowest note: the left hand's half note at the same time, its highest note.
        assert!(selection.navigate(&doc, Move::Vertical(Direction::Next), None));
        let left = events(&doc, 0, 1, 0)[0];
        let top = *notes(&doc, left).last().unwrap();
        assert_eq!(selection, Selection::Objects(vec![Selected::Note(top)]));
    }

    /// The notes a selection names (F2.22a2b, precision K2): a note, a chord's notes, and in a
    /// range every chord's notes of its staves and bars; a rest names none.
    #[test]
    fn a_selection_names_its_notes() {
        let doc = rich();
        let chord = events(&doc, 0, 0, 0)[0];
        let chord_notes = notes(&doc, chord);
        assert_eq!(event(chord).notes(&doc), chord_notes);
        assert!(event(chord).has_notes(&doc));
        let single = Selection::Objects(vec![Selected::Note(chord_notes[1])]);
        assert_eq!(single.notes(&doc), [chord_notes[1]]);
        assert!(!Selection::default().has_notes(&doc));
        // A range of bar 0 on the first staff: the notes of every chord there, in every voice of
        // that staff, the first chord's among them.
        let mut range = Selection::default();
        range.select_bar(cell(&doc, 0, 0));
        let in_range = range.notes(&doc);
        assert!(chord_notes.iter().all(|n| in_range.contains(n)));
        let expected: usize = doc.tracks()[0]
            .instrument()
            .voices()
            .iter()
            .flat_map(|v| v.events_at(BarIndex::new(0)))
            .filter(|p| p.event().staff() == staves(&doc)[0])
            .filter_map(|p| p.event().chord())
            .map(|c| c.notes().count())
            .sum();
        assert_eq!(in_range.len(), expected);
        assert!(range.has_notes(&doc));
    }

    /// Shift+→ adds the next event, Shift+← takes it back; Shift+↓ and Primary+Shift+→ make a
    /// range from the cursor's cell; → collapses it to its last event on the anchor's staff.
    #[test]
    fn extending_by_events_and_by_ranges() {
        let doc = rich();
        let bar0 = events(&doc, 0, 0, 0);
        let mut selection = event(bar0[0]);
        assert!(selection.navigate(&doc, Move::ExtendEvent(Direction::Next), None));
        assert_eq!(
            selection,
            Selection::Objects(vec![Selected::Event(bar0[0]), Selected::Event(bar0[1])])
        );
        assert!(selection.navigate(&doc, Move::ExtendEvent(Direction::Previous), None));
        assert_eq!(selection, event(bar0[0]));
        assert!(selection.navigate(&doc, Move::ExtendStaff(Direction::Next), None));
        assert_eq!(
            selection,
            Selection::Range(BarRange {
                anchor: cell(&doc, 0, 0),
                focus: cell(&doc, 1, 0),
            })
        );
        assert!(selection.navigate(&doc, Move::ExtendBar(Direction::Next), None));
        assert_eq!(selection.range().unwrap().focus, cell(&doc, 1, 1));
        // A range does not grow by events.
        assert!(!selection.navigate(&doc, Move::ExtendEvent(Direction::Next), None));
        assert!(selection.navigate(&doc, Move::Event(Direction::Next), None));
        assert_eq!(selection, event(*events(&doc, 0, 0, 1).last().unwrap()));
    }

    /// An object without a cursor (a raw object) starts again from nothing; a vertical move from
    /// it does nothing.
    #[test]
    fn other_objects_have_no_cursor() {
        let doc = rich();
        let raw = std::num::NonZeroU64::new(u64::MAX).unwrap();
        let mut selection = Selection::Objects(vec![Selected::Object(raw)]);
        assert!(!selection.navigate(&doc, Move::Vertical(Direction::Next), None));
        assert!(selection.navigate(&doc, Move::Event(Direction::Next), None));
        assert_eq!(selection, event(events(&doc, 0, 0, 0)[0]));
    }
}
