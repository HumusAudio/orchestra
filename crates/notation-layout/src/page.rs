// SPDX-License-Identifier: GPL-3.0-or-later

//! # The page view: systems placed and stacked on pages (F2.20a3a)
//!
//! A [`PageView`] holds what the page view of one document shows (ADR-0056 EG10): the line
//! breaking ([`Breaker`], S3), every **system** placed by [`place_row`] (S4, the row of its bars
//! at its force, ending at a line break with its courtesy signs), and the **pages**, each a run of
//! systems with the height of each one's top line. It follows every edit with
//! [`PageView::apply`], after the engraver.
//!
//! ## The page geometry (decision P5)
//! The page size, its margins and the staff size are **inputs of the layout**, not part of the
//! document (ADR-0056 EG12): [`PageGeometry`], in millimetres. The default is an A4 page in
//! portrait, margins of 15 mm (MuseScore's default on every page size) and staves 7 mm high
//! (Dorico's default rastral size, a staff space of 1.75 mm). Gould, *Behind Bars*, gives
//! 3.7 mm as the smallest staff of a full score. The default for US Letter in en-US comes with the
//! preferences. The engraving works in staff spaces: the geometry converts.
//!
//! ## Systems placed once, kept while nothing they show changes (EG5)
//! After an edit the breaking says which systems may differ ([`BreakUpdate::first_system`]).
//! Every system is placed again only when it must be: a kept system (same bars, same force, same
//! ending) is **reused** (moved, not copied) unless the edit touched it. "Touched" means:
//! - a bar whose cells changed, and the bars on both sides of it (a tie or a slur from or to it
//!   is drawn in the neighbouring system too);
//! - every system from the bar before the first bar whose meter may have changed (`meter_from`:
//!   time signatures and their courtesy signs);
//! - every system that shows a bar between the first and the last bar of a slur, a dynamic, a
//!   hairpin, an ottava line or a tempo mark added, changed or removed, where it was and where it
//!   is: the engraver's index of drawn objects knows (F2.20a4, ADR-0056 EG3 and R65,
//!   [`Update::drawn_spans`]). Before F2.20a4 every system was placed again after such an edit:
//!   343 systems and about a quarter of a second for one dynamic on the heavy reference score;
//! - the bars whose spacing changed (F2.20b2: a bar's factor, or every bar after a change of the
//!   global spacing), through the engraver's `changed_at` like a bar whose cells changed; before
//!   F2.20b2 a spacing edit placed every system again, with unchanged widths;
//! - every system after an edit of the form, the instrument groups or a staff's first clef
//!   (rare edits that change the whole score's look; kept cautious on purpose).
//!
//! ## Pages (decision P6)
//! Systems fill each page in order, the first one's highest ink at the top margin, each next one
//! [`SYSTEM_GAP`] staff spaces below the previous one's lowest ink. A system that does not fit
//! below the others starts a new page, and so does a system with a forced page break before it
//! (F2.20a3b, ADR-0059: [`System::starts_page`]); a system taller than the page stands alone on its page,
//! marked [`Page::overflow`] (never split: a system is one line of music). On every page but the
//! last, when the systems fill at least [`PAGE_FILL`] of the height, the room left is shared
//! evenly between them (vertical justification, Gould); the last page starts at the top and
//! keeps its natural gaps. The heights are the systems' real ink ([`PlacedRow::ink_extent`]),
//! so every system is placed: the page view of F2.21 engraves only what is in view (EG6) and will
//! need a cheaper estimate of the heights for the others.
//!
//! ## Cost
//! Opening: the breaking (module [`crate::breaking`]) and every system placed. One edit: the
//! breaking's update, the touched or changed systems placed again, O(systems) to stack the pages.

use std::ops::Range;

use orchestra_core_model::{BarId, ChangeSet, Document, IdSet, ObjectRef};

use crate::breaking::{BreakSetting, BreakUpdate, Breaker, System, input_of};
use crate::engraver::{Engraver, Update};
use crate::line::{BarInput, PlacedRow, PrefixGaps, RowSetting, place_row};
use crate::text::Words;

/// The smallest distance between two systems on a page, ink to ink, staff spaces: the gap of the
/// continuous view's strips (F2.20a2a2, E4). Provisional, tuned by eye.
pub const SYSTEM_GAP: f32 = 4.0;

/// A page whose systems fill at least this part of its height is justified vertically (P6).
/// Provisional, tuned by eye.
pub const PAGE_FILL: f32 = 0.6;

/// The page's margins, millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Margins {
    /// Above the first system.
    pub top: f32,
    /// Below the last system.
    pub bottom: f32,
    /// Left of the systems.
    pub left: f32,
    /// Right of the systems.
    pub right: f32,
}

/// The page's size, margins and staff size, millimetres (P5): inputs of the layout, not of the
/// document (EG12).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageGeometry {
    /// The page's width.
    pub width: f32,
    /// The page's height.
    pub height: f32,
    /// The margins.
    pub margins: Margins,
    /// The height of a staff, bottom line to top line (the rastral size): four staff spaces.
    pub staff_height: f32,
}

impl Default for PageGeometry {
    /// A4 portrait, 15 mm margins, 7 mm staves (see the module documentation).
    fn default() -> Self {
        Self {
            width: 210.0,
            height: 297.0,
            margins: Margins {
                top: 15.0,
                bottom: 15.0,
                left: 15.0,
                right: 15.0,
            },
            staff_height: 7.0,
        }
    }
}

impl PageGeometry {
    /// One staff space, millimetres.
    #[must_use]
    pub fn space(&self) -> f32 {
        self.staff_height / 4.0
    }

    /// The width of a system, staff spaces: the page inside its left and right margins.
    #[must_use]
    pub fn line_width(&self) -> f32 {
        (self.width - self.margins.left - self.margins.right) / self.space()
    }

    /// The height the systems may use, staff spaces: the page inside its top and bottom margins.
    #[must_use]
    pub fn content_height(&self) -> f32 {
        (self.height - self.margins.top - self.margins.bottom) / self.space()
    }
}

/// One system placed: what the breaking decided, its bars and the placed row.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedSystem {
    /// The breaking's system (first bar, count, force, ending).
    pub system: System,
    /// Its bars.
    pub bars: Vec<BarId>,
    /// The placed row: its bars' items, staff by staff, and each staff's top line.
    pub row: PlacedRow,
    /// Its highest and lowest ink, staff spaces from its first staff's top line (y down).
    pub ink: (f32, f32),
}

/// One page: a run of systems and where each stands.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// The systems on the page (indices into [`PageView::systems`]).
    pub systems: Range<usize>,
    /// For each of them, the y of its first staff's top line, staff spaces from the top of the
    /// page's content area (inside the top margin).
    pub tops: Vec<f32>,
    /// Whether a system on the page is taller than the page (it stands alone and overflows).
    pub overflow: bool,
}

/// What one [`PageView::apply`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageUpdate {
    /// What the breaking did.
    pub breaking: BreakUpdate,
    /// Systems placed again.
    pub placed: usize,
    /// Which systems were placed again: their indices into [`PageView::systems`] after the
    /// update, ascending (`placed` of them). The notation view re-records exactly these systems'
    /// segments (F2.21a2, ADR-0061 NV1, ADR-0056 EG7); a kept system that only moved needs no
    /// such list, since its new rectangle already makes the interface record it again.
    pub placed_systems: Vec<usize>,
}

/// The page view of one document: breaking, placed systems, pages.
#[derive(Debug, Clone)]
pub struct PageView {
    /// The page geometry.
    geometry: PageGeometry,
    /// The prefix's gaps.
    gaps: PrefixGaps,
    /// The line breaking.
    breaker: Breaker,
    /// Every system placed, in order.
    systems: Vec<PlacedSystem>,
    /// The pages.
    pages: Vec<Page>,
}

impl PageView {
    /// Breaks, places and stacks the whole document.
    #[must_use]
    pub fn new(
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        geometry: PageGeometry,
        gaps: PrefixGaps,
    ) -> Self {
        let breaker = Breaker::new(
            doc,
            engraver,
            BreakSetting {
                line_width: geometry.line_width(),
                gaps,
            },
        );
        let mut view = Self {
            geometry,
            gaps,
            breaker,
            systems: Vec::new(),
            pages: Vec::new(),
        };
        let systems: Vec<System> = view.breaker.systems().to_vec();
        view.systems = systems
            .iter()
            .map(|s| view.place(doc, engraver, words, *s))
            .collect();
        view.stack();
        view
    }

    /// The page geometry.
    #[must_use]
    pub const fn geometry(&self) -> PageGeometry {
        self.geometry
    }

    /// The line breaking.
    #[must_use]
    pub const fn breaker(&self) -> &Breaker {
        &self.breaker
    }

    /// Every system, in order.
    #[must_use]
    pub fn systems(&self) -> &[PlacedSystem] {
        &self.systems
    }

    /// The pages, in order.
    #[must_use]
    pub fn pages(&self) -> &[Page] {
        &self.pages
    }

    /// Follows one `ChangeSet`, after the engraver (`update` is its answer). See the module
    /// documentation.
    pub fn apply(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        change: &ChangeSet,
        update: &Update,
    ) -> PageUpdate {
        let breaking = self.breaker.apply(doc, engraver, change, update);
        let touched = Touched::new(change, update, engraver.bars());
        self.replace(doc, engraver, words, breaking, &touched)
    }

    /// Runs the explicit full re-optimisation of the breaking (EG5) and places what changed.
    pub fn reoptimise(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
    ) -> PageUpdate {
        let breaking = self.breaker.reoptimise(engraver);
        self.replace(doc, engraver, words, breaking, &Touched::default())
    }

    /// Brings the placed systems in line with the breaking's, reusing every system that is the
    /// same and untouched, then stacks the pages again.
    fn replace(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        breaking: BreakUpdate,
        touched: &Touched,
    ) -> PageUpdate {
        let mut out = PageUpdate {
            breaking,
            placed: 0,
            placed_systems: Vec::new(),
        };
        let old = std::mem::take(&mut self.systems);
        // The old systems by their first bar, to find a system that only moved down the list.
        let mut by_first: Vec<(BarId, usize)> = old
            .iter()
            .enumerate()
            .filter_map(|(k, s)| s.bars.first().map(|b| (*b, k)))
            .collect();
        by_first.sort_unstable_by_key(|(bar, _)| bar.get());
        let mut old: Vec<Option<PlacedSystem>> = old.into_iter().map(Some).collect();
        let systems: Vec<System> = self.breaker.systems().to_vec();
        let bars = self.breaker.bars();
        let mut placed = Vec::with_capacity(systems.len());
        for system in systems {
            let ids = bars
                .get(system.first..system.first + system.bars)
                .unwrap_or_default();
            let found = ids.first().and_then(|first| {
                by_first
                    .binary_search_by_key(&first.get(), |(bar, _)| bar.get())
                    .ok()
                    .and_then(|i| by_first.get(i))
                    .map(|(_, k)| *k)
            });
            let reusable = found.and_then(|k| old.get_mut(k)).and_then(|slot| {
                let same = slot.as_ref().is_some_and(|s| {
                    s.bars == ids
                        && s.system.force.to_bits() == system.force.to_bits()
                        && s.system.ends_at_break == system.ends_at_break
                        && !touched.any(ids, system.first)
                });
                if same { slot.take() } else { None }
            });
            if let Some(mut kept) = reusable {
                kept.system = system;
                placed.push(kept);
            } else {
                out.placed += 1;
                // Its index once pushed: `placed` grows in the breaking's order, so the list
                // stays ascending without a sort.
                out.placed_systems.push(placed.len());
                placed.push(self.place(doc, engraver, words, system));
            }
        }
        self.systems = placed;
        self.stack();
        out
    }

    /// Places one system.
    fn place(
        &self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        system: System,
    ) -> PlacedSystem {
        let inputs: Vec<BarInput<'_>> = (system.first..system.first + system.bars)
            .filter_map(|b| input_of(engraver, b))
            .collect();
        let row = place_row(
            doc,
            words,
            engraver.staves(),
            &inputs,
            system.force,
            RowSetting {
                gaps: self.gaps,
                options: engraver.options(),
                ends_system: system.ends_at_break,
                // The slurs of the system's bars from the engraver's index (F2.20a4).
                drawn: Some(engraver.drawn()),
            },
        );
        let bars = row.bars.iter().map(|b| b.bar).collect();
        let ink = row.ink_extent();
        PlacedSystem {
            system,
            bars,
            row,
            ink,
        }
    }

    /// Stacks the systems on pages (module docs, "Pages"). O(systems).
    fn stack(&mut self) {
        let height = self.geometry.content_height();
        let mut pages: Vec<Page> = Vec::new();
        // The page being filled: its first system, the y of each system's highest ink, and the
        // lowest ink so far.
        let mut first = 0;
        let mut ink_tops: Vec<f32> = Vec::new();
        let mut bottom = 0.0_f32;
        for (k, system) in self.systems.iter().enumerate() {
            let tall = system.ink.1 - system.ink.0;
            let y = if ink_tops.is_empty() {
                0.0
            } else {
                bottom + SYSTEM_GAP
            };
            // A system that does not fit below the others starts a new page, and so does one
            // with a forced page break before it (ADR-0059).
            let new_page = system.system.starts_page || y + tall > height;
            if !ink_tops.is_empty() && new_page {
                pages.push(Self::page(
                    &self.systems,
                    first..k,
                    &ink_tops,
                    bottom,
                    height,
                    false,
                ));
                first = k;
                ink_tops.clear();
                ink_tops.push(0.0);
                bottom = tall;
            } else {
                ink_tops.push(y);
                bottom = y + tall;
            }
        }
        if !ink_tops.is_empty() {
            let end = self.systems.len();
            pages.push(Self::page(
                &self.systems,
                first..end,
                &ink_tops,
                bottom,
                height,
                true,
            ));
        }
        self.pages = pages;
    }

    /// One page of `systems[range]`, whose highest inks stand at `ink_tops` and whose lowest ink
    /// ends at `bottom`, in a content area `height` high; justified unless it is the `last`.
    fn page(
        systems: &[PlacedSystem],
        range: Range<usize>,
        ink_tops: &[f32],
        bottom: f32,
        height: f32,
        last: bool,
    ) -> Page {
        let count = range.len();
        // The room shared between the gaps: only on a full enough page that is not the last.
        let share = if !last && count > 1 && bottom >= PAGE_FILL * height && bottom < height {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a page holds a few dozen systems at most: exact in f32"
            )]
            let gaps = (count - 1) as f32;
            (height - bottom) / gaps
        } else {
            0.0
        };
        let tops = systems
            .get(range.clone())
            .unwrap_or_default()
            .iter()
            .zip(ink_tops)
            .enumerate()
            .map(|(k, (system, ink_top))| {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a page holds a few dozen systems at most: exact in f32"
                )]
                let extra = share * k as f32;
                // The top line stands below the system's highest ink by `-ink.0`.
                ink_top + extra - system.ink.0
            })
            .collect();
        Page {
            systems: range,
            tops,
            overflow: bottom > height,
        }
    }
}

/// Which systems an edit touched (module docs, "Systems placed once").
#[derive(Debug, Default)]
struct Touched {
    /// Every system is touched (an S4 object changed).
    all: bool,
    /// The bars whose cells changed and their neighbours.
    bars: IdSet<BarId>,
    /// The spans of positions (first, last, included) of the objects drawn by S4 that the edit
    /// touched (F2.20a4).
    spans: Vec<(usize, usize)>,
    /// Every system ending at or after this position is touched: the bar before the first bar
    /// whose meter may have changed (a time signature and the courtesy signs before it; found
    /// by the oracle: a meter change that rewrote no cell of a system still changed what it
    /// shows).
    from: Option<usize>,
}

impl Touched {
    /// Reads the `ChangeSet` and the engraver's update; `bars` is the bar order now.
    fn new(change: &ChangeSet, update: &Update, bars: &[BarId]) -> Self {
        let s4 = |o: &ObjectRef| {
            !matches!(
                o,
                ObjectRef::Bar(_)
                    | ObjectRef::Event(_)
                    | ObjectRef::Tuplet(_)
                    | ObjectRef::ClefChange(_)
                    | ObjectRef::KeyChange(_)
                    | ObjectRef::KeyOverride(_)
                    // A forced break draws nothing inside a system: the systems whose bars or
                    // ending it changes differ from the old ones and are placed again anyway.
                    | ObjectRef::Break(_)
                    // Followed by the engraver's index of drawn objects (F2.20a4): only the
                    // systems of their bars, in `drawn_spans`.
                    | ObjectRef::Slur(_)
                    | ObjectRef::Dynamic(_)
                    | ObjectRef::Hairpin(_)
                    | ObjectRef::Ottava(_)
                    | ObjectRef::TempoMark(_)
                    // The spacing (F2.20b2): the engraver reports the bars whose widths it
                    // changed in `changed_at`, so only their systems (and those whose force or
                    // bars the breaking changed) are placed again.
                    | ObjectRef::Spacing
                    | ObjectRef::BarSpacing(_)
            )
        };
        let all = update.rebuilt
            || change.form_changed()
            || change.groups_changed()
            || change
                .inserted()
                .iter()
                .chain(change.removed())
                .chain(change.replaced())
                .any(s4);
        // Each changed bar and the bars on both sides of it.
        let mut touched = IdSet::default();
        for at in &update.changed_at {
            let b = at.get() as usize;
            for k in [b.checked_sub(1), Some(b), b.checked_add(1)]
                .into_iter()
                .flatten()
            {
                if let Some(bar) = bars.get(k) {
                    touched.insert(*bar);
                }
            }
        }
        let from = change
            .meter_from()
            .map(|m| (m.get() as usize).saturating_sub(1));
        let spans = update
            .drawn_spans
            .iter()
            .map(|(a, b)| (a.get() as usize, b.get() as usize))
            .collect();
        Self {
            all,
            bars: touched,
            spans,
            from,
        }
    }

    /// Whether a system of these bars, starting at position `first`, was touched: everything
    /// is, it ends at or after [`Self::from`], one of its bars is, or it overlaps the span of a
    /// drawn object that changed. O(bars of the system + spans).
    fn any(&self, bars: &[BarId], first: usize) -> bool {
        let end = first + bars.len();
        self.all
            || self.from.is_some_and(|from| end > from)
            || self.spans.iter().any(|&(a, b)| a < end && b >= first)
            || bars.iter().any(|b| self.bars.contains(b))
    }
}
