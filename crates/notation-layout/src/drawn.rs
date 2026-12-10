// SPDX-License-Identifier: GPL-3.0-or-later

//! # The index of what S4 draws (F2.20a4, ADR-0056 EG3 and R65)
//!
//! The objects a row draws around its cells (slurs, dynamics, hairpins, ottava lines, tempo marks:
//! S4) live in the document, not in any cell. When one of them is added, changed or removed, the
//! page view must place again the systems that show it, before and after the change. The
//! `ChangeSet` names a removed or moved object by its ID alone, and the document no longer knows
//! where it was; so the layout keeps its own **index of what it drew** (EG3): for every such
//! object, the first and the last bar it covers. Before F2.20a4 there was none, and every such
//! edit placed every system again: on the heavy reference score, 343 systems for one dynamic,
//! about a quarter of a second (measured on 2026-12-10).
//!
//! The same index answers the rows' question about **slurs** (D10 of F2.19c1): which slurs start
//! or end in these bars. A row used to read every slur of its instruments and look up both of
//! each one's events, so its cost grew with the length of the score; now it asks the index for
//! the slurs of its own bars ([`DrawnIndex::slurs_in`]).
//!
//! ## What it keeps
//! - every slur: its instrument and the bars of its two events;
//! - for every bar, the slurs that start or end in it (each slur listed under one or two bars);
//! - every dynamic, hairpin, ottava line and tempo mark: the bars of its start and end (one bar
//!   for a dynamic or a tempo mark).
//!
//! Bars are kept as [`BarId`]s, which inserting or removing other bars never changes: positions
//! are looked up when they are needed.
//!
//! ## How it follows an edit
//! [`DrawnIndex::apply`] reads the `ChangeSet` and returns the bar spans an edit touched: for each
//! object of these kinds inserted, replaced or removed, where it was (the index, before the
//! change) and where it is (the document, after it). Slurs are found by ID in the model
//! ([`Document::slur`]), so a changed slur is updated alone. The other kinds have no lookup by ID
//! in the model (their lists are sorted by position), so a kind that changed is read again from
//! the document, every object of that kind: O(objects of the kind), with no event lookup, a few
//! instructions each; and a kind that did not change costs nothing.
//!
//! An event can move to another bar keeping its ID (`EventChange::Move`), which changes the bars
//! of the slurs on it without naming them in the `ChangeSet`: every event inserted or replaced is
//! therefore checked for slurs ([`Document::slurs_at`], one hash lookup), and those slurs are
//! updated like changed ones.

use orchestra_core_model::{
    BarId, ChangeSet, Document, DynamicId, HairpinId, IdMap, IdSet, InstrumentId, ObjectRef,
    OttavaId, SlurId, TempoMarkId,
};

/// Where one slur is drawn: its instrument and the bars of its first and last events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SlurPlace {
    /// The instrument whose list holds the slur.
    instrument: InstrumentId,
    /// The bar of the event it starts on.
    first: BarId,
    /// The bar of the event it ends on.
    last: BarId,
}

/// The index of objects drawn by S4 (module documentation). Built from the document by
/// [`DrawnIndex::new`], kept in step by [`DrawnIndex::apply`]; owned by the
/// [`crate::engraver::Engraver`], so the continuous and the page view share it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DrawnIndex {
    /// Every slur, by ID.
    slurs: IdMap<SlurId, SlurPlace>,
    /// For each bar, the slurs that start or end in it, in ID order (a slur starting and ending
    /// in one bar is listed once).
    slurs_at: IdMap<BarId, Vec<SlurId>>,
    /// Every dynamic: its bar.
    dynamics: IdMap<DynamicId, BarId>,
    /// Every hairpin: the bars of its start and end.
    hairpins: IdMap<HairpinId, (BarId, BarId)>,
    /// Every ottava line: the bars of its start and end.
    ottavas: IdMap<OttavaId, (BarId, BarId)>,
    /// Every tempo mark after the start: its bar.
    tempo_marks: IdMap<TempoMarkId, BarId>,
}

/// What an edit touched among the objects S4 draws: spans of bars (first, last), each as it was
/// before the edit or as it is after it. A system that shows any bar of a span must be placed
/// again; the bars between the two ends count too (a slur or a hairpin crossing a whole system is
/// part of it, even where a row does not draw it yet).
pub type DrawnSpans = Vec<(BarId, BarId)>;

/// The kinds of objects whose lists must be read again after an edit (all but slurs, which are
/// followed one by one).
#[derive(Debug, Clone, Copy, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four independent flags, one per kind of object; not a state machine"
)]
struct Kinds {
    /// Some dynamic changed.
    dynamics: bool,
    /// Some hairpin changed.
    hairpins: bool,
    /// Some ottava line changed.
    ottavas: bool,
    /// Some tempo mark changed.
    tempo_marks: bool,
}

impl DrawnIndex {
    /// The index of `doc`: every slur, dynamic, hairpin, ottava line and tempo mark. O(objects),
    /// two event lookups per slur (each O(1) on average).
    #[must_use]
    pub fn new(doc: &Document) -> Self {
        let mut index = Self::default();
        for instrument in doc
            .tracks()
            .iter()
            .map(orchestra_core_model::Track::instrument)
        {
            for slur in instrument.slurs() {
                if let Some(place) = slur_place(doc, slur.id()) {
                    index.insert_slur(slur.id(), place);
                }
            }
        }
        index.read_dynamics(doc);
        index.read_hairpins(doc);
        index.read_ottavas(doc);
        index.read_tempo_marks(doc);
        index
    }

    /// Follows one `ChangeSet` (module documentation) and returns the spans it touched, before
    /// and after the change.
    ///
    /// # Cost
    /// O(changed objects) for slurs, one hash lookup per inserted or replaced event, and, for
    /// each other kind with a change, O(objects of that kind). Nothing at all for an edit that
    /// touches none of them (the usual note).
    pub fn apply(&mut self, doc: &Document, change: &ChangeSet) -> DrawnSpans {
        let mut spans = DrawnSpans::new();
        let mut kinds = Kinds::default();
        // The slurs to follow: named by the change, or on an event that was inserted or replaced
        // (it may have moved to another bar). Deduplicated: a slur may come twice.
        let mut slurs: IdSet<SlurId> = IdSet::default();
        for object in change
            .inserted()
            .iter()
            .chain(change.replaced())
            .chain(change.removed())
        {
            match object {
                ObjectRef::Slur(id) => {
                    slurs.insert(*id);
                }
                ObjectRef::Event(id) => slurs.extend(doc.slurs_at(*id).iter().copied()),
                ObjectRef::Dynamic(_) => kinds.dynamics = true,
                ObjectRef::Hairpin(_) => kinds.hairpins = true,
                ObjectRef::Ottava(_) => kinds.ottavas = true,
                ObjectRef::TempoMark(_) => kinds.tempo_marks = true,
                _ => {}
            }
        }
        // Slurs, one by one: where each was (the index), then where it is (the document).
        for id in slurs {
            if let Some(old) = self.remove_slur(id) {
                spans.push((old.first, old.last));
            }
            if let Some(place) = slur_place(doc, id) {
                spans.push((place.first, place.last));
                self.insert_slur(id, place);
            }
        }
        // The other kinds: read the changed ones again, and take the spans of the objects named
        // by the change from the old and the new maps.
        let old = (kinds.dynamics || kinds.hairpins || kinds.ottavas || kinds.tempo_marks)
            .then(|| self.clone_marks(kinds));
        if kinds.dynamics {
            self.read_dynamics(doc);
        }
        if kinds.hairpins {
            self.read_hairpins(doc);
        }
        if kinds.ottavas {
            self.read_ottavas(doc);
        }
        if kinds.tempo_marks {
            self.read_tempo_marks(doc);
        }
        if let Some(old) = old {
            for object in change
                .inserted()
                .iter()
                .chain(change.replaced())
                .chain(change.removed())
            {
                for index in [&old, &*self] {
                    if let Some(span) = index.span_of(*object) {
                        spans.push(span);
                    }
                }
            }
        }
        spans
    }

    /// The slurs that start or end in any of `bars` and belong to `instrument`, in ID order, each
    /// once. O(bars + slurs found · log), allocating one short vector.
    #[must_use]
    pub fn slurs_in(&self, bars: &[BarId], instrument: InstrumentId) -> Vec<SlurId> {
        let mut found: Vec<SlurId> = bars
            .iter()
            .filter_map(|bar| self.slurs_at.get(bar))
            .flatten()
            .copied()
            .filter(|id| {
                self.slurs
                    .get(id)
                    .is_some_and(|place| place.instrument == instrument)
            })
            .collect();
        // A slur starting in one bar of the row and ending in another is found twice.
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The span of one object the index knows, if any: a slur's bars, a dynamic's or a tempo
    /// mark's bar twice, a hairpin's or an ottava line's two bars.
    fn span_of(&self, object: ObjectRef) -> Option<(BarId, BarId)> {
        match object {
            ObjectRef::Slur(id) => self.slurs.get(&id).map(|p| (p.first, p.last)),
            ObjectRef::Dynamic(id) => self.dynamics.get(&id).map(|b| (*b, *b)),
            ObjectRef::Hairpin(id) => self.hairpins.get(&id).copied(),
            ObjectRef::Ottava(id) => self.ottavas.get(&id).copied(),
            ObjectRef::TempoMark(id) => self.tempo_marks.get(&id).map(|b| (*b, *b)),
            _ => None,
        }
    }

    /// A copy of the maps of the kinds that are about to be read again (the others stay
    /// empty: the copy only answers [`Self::span_of`] for the objects of those kinds).
    fn clone_marks(&self, kinds: Kinds) -> Self {
        Self {
            dynamics: if kinds.dynamics {
                self.dynamics.clone()
            } else {
                IdMap::default()
            },
            hairpins: if kinds.hairpins {
                self.hairpins.clone()
            } else {
                IdMap::default()
            },
            ottavas: if kinds.ottavas {
                self.ottavas.clone()
            } else {
                IdMap::default()
            },
            tempo_marks: if kinds.tempo_marks {
                self.tempo_marks.clone()
            } else {
                IdMap::default()
            },
            ..Self::default()
        }
    }

    /// Records a slur under its ID and under its one or two bars.
    fn insert_slur(&mut self, id: SlurId, place: SlurPlace) {
        self.slurs.insert(id, place);
        for bar in [place.first, place.last] {
            let list = self.slurs_at.entry(bar).or_default();
            // Kept in ID order, each slur once per bar (a slur within one bar comes twice here).
            if let Err(at) = list.binary_search(&id) {
                list.insert(at, id);
            }
        }
    }

    /// Forgets a slur; returns where it was.
    fn remove_slur(&mut self, id: SlurId) -> Option<SlurPlace> {
        let place = self.slurs.remove(&id)?;
        for bar in [place.first, place.last] {
            if let Some(list) = self.slurs_at.get_mut(&bar) {
                list.retain(|s| *s != id);
                if list.is_empty() {
                    self.slurs_at.remove(&bar);
                }
            }
        }
        Some(place)
    }

    /// Reads every dynamic of the document again. O(dynamics).
    fn read_dynamics(&mut self, doc: &Document) {
        self.dynamics = doc
            .tracks()
            .iter()
            .map(orchestra_core_model::Track::instrument)
            .flat_map(|i| i.dynamics().iter().map(|d| (d.id(), d.at().bar)))
            .collect();
    }

    /// Reads every hairpin of the document again. O(hairpins).
    fn read_hairpins(&mut self, doc: &Document) {
        self.hairpins = doc
            .tracks()
            .iter()
            .map(orchestra_core_model::Track::instrument)
            .flat_map(|i| {
                i.hairpins()
                    .iter()
                    .map(|h| (h.id(), (h.start().bar, h.end().bar)))
            })
            .collect();
    }

    /// Reads every ottava line of the document again. O(lines).
    fn read_ottavas(&mut self, doc: &Document) {
        self.ottavas = doc
            .tracks()
            .iter()
            .map(orchestra_core_model::Track::instrument)
            .flat_map(|i| {
                i.ottavas()
                    .iter()
                    .map(|o| (o.id(), (o.start().bar, o.end().bar)))
            })
            .collect();
    }

    /// Reads every tempo mark of the document again. O(marks).
    fn read_tempo_marks(&mut self, doc: &Document) {
        self.tempo_marks = doc
            .tempo_marks()
            .as_slice()
            .iter()
            .map(|m| (m.id(), m.bar()))
            .collect();
    }
}

/// Where slur `id` is drawn now, from the document: its instrument and its events' bars; `None`
/// if it or one of its events is gone. O(tracks · log slurs) for the slur, O(1) on average for
/// each event.
fn slur_place(doc: &Document, id: SlurId) -> Option<SlurPlace> {
    let (instrument, slur) = doc.slur(id)?;
    Some(SlurPlace {
        instrument: instrument.id(),
        first: doc.event(slur.start())?.bar(),
        last: doc.event(slur.end())?.bar(),
    })
}
