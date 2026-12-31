// SPDX-License-Identifier: GPL-3.0-or-later

//! The selection: what the user has picked in a view, named by the document's IDs (SCALETTA
//! F2.21c2a, ADR-0063).
//!
//! # Why it lives here, outside the [`Document`]
//! The selection is **view state** (ADR-0003 §2, ADR-0026 §3): it is not part of the score, it is
//! not saved in the project file, and selecting is not an edit, so it never enters the undo
//! history. But it is not the state of *one* view either: the notation view selects today, the
//! DAW view will select the same notes later (F3), and the commands of F2.22 will act on it. So
//! the type lives in the crate every view and every command already depends on, as a plain value
//! next to the document, and each window keeps **one** of it (ADR-0063 SL3). Nothing in the
//! document refers to it.
//!
//! # What a selection is
//! Either nothing, or a list of **objects** (notes, events, and every other object the engraving
//! draws with an ID: slurs, dynamics, hairpins, ottava lines, clef and key changes, tempo marks,
//! tuplets, groups), or a **range**: a rectangle of bars across staves, from an anchor cell to a
//! focus cell (ADR-0063 SL2). The two kinds never mix: clicking an object after a range replaces
//! the range, and the other way round, as in the notation programs we compared (Dorico, MuseScore,
//! Sibelius).
//!
//! # Names, not places
//! Everything is held by ID (ADR-0022 §1): an ID is never handed out twice, so a selection can
//! never name a different object after an edit, only one that is gone. [`Selection::prune`] drops
//! those after every edit, from the [`ChangeSet`] and the document.
//!
//! # Cost
//! Selecting and toggling are O(n) in the number of selected objects (a linear scan of a small
//! vector: a user selects a handful of objects by clicking, and a vector keeps the order of
//! selection, which a hash set would lose). [`Selection::prune`] is O(n · log r) with r the
//! objects the edit removed (a binary search in the sorted list of the change set), plus one
//! hash lookup per selected note or event.

use std::num::NonZeroU64;

use crate::change::ChangeSet;
use crate::document::Document;
use crate::id::{BarId, EventId, NoteId, StaffId};

/// One selected object.
///
/// Notes and events are told apart from every other kind because the view draws them differently
/// (selecting an event colours its noteheads too) and because the document can say at once
/// whether they still exist (its indices of notes and events). Every other kind is held by its raw
/// ID: the engraving gives the view raw IDs only, the ID space is shared by every kind (ADR-0022
/// §1), so the raw value is enough to name the object; the commands of F2.22 will tell the kind
/// when they need it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Selected {
    /// A notehead of a chord.
    Note(NoteId),
    /// A chord or a rest, with all its noteheads, stem, flags and marks.
    Event(EventId),
    /// Any other object drawn with an ID: a slur, a dynamic, a hairpin, an ottava line, a clef or
    /// key change, a tempo mark, a tuplet, a group.
    Object(NonZeroU64),
    /// The time signature at the start of this bar (F2.22b2, ADR-0066 AH9). It has no ID of its own
    /// (the meter map keys it by its bar, ADR-0018), and the bar's own ID already names the barline
    /// that ends the bar: its drawn items carry [`BarId::meter_target`].
    Meter(BarId),
}

impl Selected {
    /// The object's raw ID, the value its engraved items carry. O(1).
    #[must_use]
    pub const fn raw(self) -> NonZeroU64 {
        match self {
            // An ID is never 0 (the counter starts at 1, `crate::id`), so `new` always succeeds;
            // `MIN` (1) is only the type's required fallback and is never reached.
            Self::Note(id) => match NonZeroU64::new(id.get()) {
                Some(raw) => raw,
                None => NonZeroU64::MIN,
            },
            Self::Event(id) => match NonZeroU64::new(id.get()) {
                Some(raw) => raw,
                None => NonZeroU64::MIN,
            },
            Self::Object(raw) => raw,
            Self::Meter(bar) => bar.meter_target(),
        }
    }
}

/// The bit that tells the target of a bar's time signature from the bar's ID. IDs come from a
/// counter that starts at 1, so no document that can exist reaches it.
const METER_BIT: u64 = 1 << 63;

impl BarId {
    /// The value that the drawn items of the time signature at the start of this bar carry, in
    /// place of the ID the model does not give it (F2.22b2); [`Document::selectable`] reads it
    /// back. O(1).
    #[must_use]
    pub const fn meter_target(self) -> NonZeroU64 {
        // Never 0: the bit is set.
        match NonZeroU64::new(self.get() | METER_BIT) {
            Some(raw) => raw,
            None => NonZeroU64::MIN,
        }
    }
}

impl Document {
    /// What the object with the raw ID `raw` is, as a [`Selected`]: a notehead, an event, or any
    /// other object (the view gets raw IDs from the engraved items, ADR-0056 EG7). O(1) average:
    /// two hash lookups in the document's indices of notes and events.
    ///
    /// An ID the document does not have is answered as [`Selected::Object`]; the view only asks
    /// about IDs it has just drawn, and [`Selection::prune`] drops anything an edit removed.
    #[must_use]
    pub fn selectable(&self, raw: NonZeroU64) -> Selected {
        // The typed IDs are made here, inside the crate, from a value the document handed out:
        // `from_counter` is for exactly that (`from_raw` is kept for loading saved files).
        let note = NoteId::from_counter(raw);
        if self.notes.contains_key(&note) {
            return Selected::Note(note);
        }
        let event = EventId::from_counter(raw);
        if self.events.contains_key(&event) {
            return Selected::Event(event);
        }
        // Only for a bar that has a time signature: any other value stays what it is.
        if raw.get() & METER_BIT != 0
            && let Some(bar) = NonZeroU64::new(raw.get() & !METER_BIT).map(BarId::from_counter)
            && shows_meter(self, bar)
        {
            return Selected::Meter(bar);
        }
        Selected::Object(raw)
    }
}

/// Whether the document has the bar `bar` and a time signature stands at its start (F2.22b2).
/// O(log m) for m meter changes.
fn shows_meter(doc: &Document, bar: BarId) -> bool {
    doc.bars()
        .index_of(bar)
        .is_some_and(|index| doc.meter_map().meter_change_at(index).is_some())
}

/// One cell of a range: a bar on a staff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BarCell {
    /// The staff.
    pub staff: StaffId,
    /// The bar.
    pub bar: BarId,
}

/// A rectangle of bars across staves (ADR-0063 SL2): every bar from the anchor's to the focus's,
/// on every staff from the anchor's to the focus's, in score order whichever comes first. The
/// anchor is where the range started (the first click), the focus where it was extended to
/// (Shift+click): extending again moves only the focus, as in a text field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BarRange {
    /// Where the range started.
    pub anchor: BarCell,
    /// Where it was extended to (the anchor itself for a single bar).
    pub focus: BarCell,
}

impl BarRange {
    /// The range of one bar on one staff.
    #[must_use]
    pub const fn single(cell: BarCell) -> Self {
        Self {
            anchor: cell,
            focus: cell,
        }
    }
}

/// What a window has selected (see the module documentation).
///
/// The default is nothing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Selection {
    /// Nothing is selected.
    #[default]
    None,
    /// Objects, in the order they were selected, each once; never empty (an empty list is
    /// [`Selection::None`]).
    Objects(Vec<Selected>),
    /// A rectangle of bars across staves.
    Range(BarRange),
}

impl Selection {
    /// Whether nothing is selected. O(1).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        matches!(self, Self::None)
    }

    /// The selected objects, in the order they were selected; empty for nothing or a range. O(1).
    #[must_use]
    pub fn objects(&self) -> &[Selected] {
        match self {
            Self::Objects(objects) => objects,
            Self::None | Self::Range(_) => &[],
        }
    }

    /// The selected range, if the selection is one. O(1).
    #[must_use]
    pub const fn range(&self) -> Option<BarRange> {
        match self {
            Self::Range(range) => Some(*range),
            Self::None | Self::Objects(_) => None,
        }
    }

    /// Whether `object` is one of the selected objects. O(n).
    #[must_use]
    pub fn contains(&self, object: Selected) -> bool {
        self.objects().contains(&object)
    }

    /// Selects `object` alone (a plain click). O(1) besides dropping the old selection.
    pub fn select_only(&mut self, object: Selected) {
        *self = Self::Objects(vec![object]);
    }

    /// Adds `object` if it is not selected, removes it if it is (Primary+click, ADR-0063 SL2). A
    /// range is replaced: objects and ranges never mix. Removing the last object leaves nothing
    /// selected. O(n).
    pub fn toggle(&mut self, object: Selected) {
        match self {
            Self::Objects(objects) => {
                if let Some(index) = objects.iter().position(|o| *o == object) {
                    let _ = objects.remove(index);
                    if objects.is_empty() {
                        *self = Self::None;
                    }
                } else {
                    objects.push(object);
                }
            }
            Self::None | Self::Range(_) => self.select_only(object),
        }
    }

    /// Selects the one bar `cell` (a plain click on a bar away from any object). O(1).
    pub fn select_bar(&mut self, cell: BarCell) {
        *self = Self::Range(BarRange::single(cell));
    }

    /// Extends the range to `cell` (Shift+click): its anchor stays, its focus moves to `cell`.
    /// Without a range there is nothing to extend, so `cell` alone is selected, as a plain click
    /// on a bar does. O(1).
    pub fn extend_to(&mut self, cell: BarCell) {
        match self {
            Self::Range(range) => range.focus = cell,
            Self::None | Self::Objects(_) => self.select_bar(cell),
        }
    }

    /// Clears the selection (Esc, or a click away from the music). O(1).
    pub fn clear(&mut self) {
        *self = Self::None;
    }

    /// Drops what an edit took away (ADR-0063 SL3): a note or an event the document no longer
    /// has, another object the change set lists as removed, a range whose anchor or focus names a
    /// bar or a staff the document no longer has. Answers whether the selection changed.
    ///
    /// An object the edit only **replaced** (same ID, new content or place) stays selected: that
    /// is what lets a user change a selected note and keep working on it. Objects brought back by
    /// an undo are not selected again here (ADR-0026 §5 allows it; F2.22 decides).
    ///
    /// # Cost
    /// O(n · log r): for each selected object one hash lookup (notes, events) or one binary search
    /// in the change set's sorted list of removed objects (r of them).
    pub fn prune(&mut self, doc: &Document, change: &ChangeSet) -> bool {
        match self {
            Self::None => false,
            Self::Objects(objects) => {
                let before = objects.len();
                // The raw IDs the edit removed, sorted: `removed()` is sorted by kind, then ID,
                // so the raw values are gathered and sorted once here (r is small: an edit
                // removes a few objects; a bar deletion removes its events, a few hundred).
                let mut removed: Vec<u64> = change
                    .removed()
                    .iter()
                    .filter_map(|object| object.raw_id())
                    .collect();
                removed.sort_unstable();
                objects.retain(|object| match *object {
                    Selected::Note(id) => doc.note(id).is_some(),
                    Selected::Event(id) => doc.event(id).is_some(),
                    Selected::Object(raw) => removed.binary_search(&raw.get()).is_err(),
                    // The bar stays when its time signature goes.
                    Selected::Meter(bar) => shows_meter(doc, bar),
                });
                let changed = objects.len() != before;
                if objects.is_empty() {
                    *self = Self::None;
                }
                changed
            }
            Self::Range(range) => {
                let exists = |cell: BarCell| {
                    doc.bars().index_of(cell.bar).is_some() && doc.staff(cell.staff).is_some()
                };
                if exists(range.anchor) && exists(range.focus) {
                    false
                } else {
                    *self = Self::None;
                    true
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! The selection's rules: plain, toggled and extended selections, and the pruning after an
    //! edit, on the editor tests' rich document (8 bars, a piano and a flute, a slur).
    use super::*;
    use crate::edit::{Edit, ObjectRef};
    use crate::editor::Editor;
    use crate::editor_tests::rich;

    /// A raw object ID for the tests.
    fn object(raw: u64) -> Selected {
        Selected::Object(NonZeroU64::new(raw).unwrap())
    }

    /// The first staff's cell of bar `index`.
    fn cell(doc: &Document, index: usize) -> BarCell {
        BarCell {
            staff: doc.tracks()[0].instrument().staves()[0].id(),
            bar: doc.bars().ids()[index],
        }
    }

    /// Toggling adds, removes, and an empty list becomes nothing.
    #[test]
    fn toggle_adds_and_removes() {
        let mut selection = Selection::default();
        assert!(selection.is_empty());
        selection.toggle(object(5));
        selection.toggle(object(7));
        assert_eq!(selection.objects(), &[object(5), object(7)]);
        assert!(selection.contains(object(7)));
        selection.toggle(object(5));
        assert_eq!(selection.objects(), &[object(7)]);
        selection.toggle(object(7));
        assert_eq!(selection, Selection::None);
    }

    /// A toggle replaces a range, an extension replaces objects.
    #[test]
    fn objects_and_ranges_never_mix() {
        let doc = rich();
        let mut selection = Selection::default();
        selection.select_bar(cell(&doc, 0));
        assert_eq!(selection.range(), Some(BarRange::single(cell(&doc, 0))));
        selection.toggle(object(9));
        assert_eq!(selection.range(), None);
        assert_eq!(selection.objects(), &[object(9)]);
        selection.extend_to(cell(&doc, 2));
        assert_eq!(selection.range(), Some(BarRange::single(cell(&doc, 2))));
        assert_eq!(selection.objects(), &[]);
    }

    /// Extending moves the focus and keeps the anchor.
    #[test]
    fn extending_moves_the_focus() {
        let doc = rich();
        let mut selection = Selection::default();
        selection.select_bar(cell(&doc, 1));
        selection.extend_to(cell(&doc, 5));
        selection.extend_to(cell(&doc, 3));
        assert_eq!(
            selection.range(),
            Some(BarRange {
                anchor: cell(&doc, 1),
                focus: cell(&doc, 3),
            })
        );
    }

    /// An edit that changes nothing selected prunes nothing; a removed slur, a note and an event
    /// the document no longer has, and a range on a bar it no longer has are dropped.
    #[test]
    fn pruning_drops_what_an_edit_removed() {
        let mut editor = Editor::new(rich());
        let slur = editor.document().tracks()[0].instrument().slurs()[0].id();
        let slur_raw = NonZeroU64::new(slur.get()).unwrap();
        let change = editor
            .transact(|tx| tx.apply(Edit::Remove(ObjectRef::Slur(slur))))
            .unwrap();
        let doc = editor.document();
        // The slur is gone; another object stays (nothing removed it).
        let mut selection = Selection::Objects(vec![Selected::Object(slur_raw), object(3)]);
        assert!(selection.prune(doc, &change));
        assert_eq!(selection.objects(), &[object(3)]);
        // Nothing to drop: unchanged.
        assert!(!selection.prune(doc, &change));
        // An event and a note the document never had (IDs far beyond its counter).
        let mut selection = Selection::Objects(vec![
            Selected::Event(EventId::from_raw(u64::MAX).unwrap()),
            Selected::Note(NoteId::from_raw(u64::MAX - 1).unwrap()),
        ]);
        assert!(selection.prune(doc, &change));
        assert!(selection.is_empty());
        // A range whose focus names a bar the document does not have.
        let mut selection = Selection::default();
        selection.select_bar(cell(doc, 0));
        assert!(!selection.prune(doc, &change));
        selection.extend_to(BarCell {
            staff: cell(doc, 0).staff,
            bar: BarId::from_raw(u64::MAX).unwrap(),
        });
        assert!(selection.prune(doc, &change));
        assert!(selection.is_empty());
    }

    /// A note, an event and another object are told apart by their raw IDs.
    #[test]
    fn raw_ids_are_told_apart() {
        let doc = rich();
        let event = doc.tracks()[0].instrument().voices()[0]
            .events_at(doc.bars().index_of(doc.bars().ids()[0]).unwrap())[0]
            .event()
            .clone();
        let note = event.chord().unwrap().notes().next().unwrap().id();
        let slur = doc.tracks()[0].instrument().slurs()[0].id();
        let raw = |value: u64| NonZeroU64::new(value).unwrap();
        assert_eq!(doc.selectable(raw(note.get())), Selected::Note(note));
        assert_eq!(
            doc.selectable(raw(event.id().get())),
            Selected::Event(event.id())
        );
        assert_eq!(doc.selectable(raw(slur.get())), object(slur.get()));
        assert_eq!(Selected::Note(note).raw().get(), note.get());
        assert_eq!(Selected::Event(event.id()).raw().get(), event.id().get());
    }

    /// A selected event and note of the document survive an edit elsewhere.
    #[test]
    fn pruning_keeps_what_exists() {
        let doc = rich();
        let event = doc.tracks()[0].instrument().voices()[0]
            .events_at(doc.bars().index_of(doc.bars().ids()[0]).unwrap())[0]
            .event()
            .clone();
        let note = event.chord().unwrap().notes().next().unwrap().id();
        let mut selection =
            Selection::Objects(vec![Selected::Event(event.id()), Selected::Note(note)]);
        assert!(!selection.prune(&doc, &ChangeSet::default()));
        assert_eq!(selection.objects().len(), 2);
    }
}
