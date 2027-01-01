// SPDX-License-Identifier: GPL-3.0-or-later

//! The meter map: bars and beats ⇄ positions (ADR-0018 §3–§6, ADR-0019).
//!
//! # What it answers
//! - where bar *k* starts, and how long it is ([`MeterMap::bar_start`], [`MeterMap::bar_length`]);
//! - which bar contains a position, and where inside it ([`MeterMap::locate`]);
//! - which beat of its bar a point falls on, and back ([`MeterMap::beat_of`],
//!   [`MeterMap::beat_position`], [`MeterMap::beat_range`]); in a **free** bar the answer is
//!   explicitly "no beat";
//! - the bar number shown to the user ([`MeterMap::display_number`]).
//!
//! It describes the **written** score bar after bar; repeats and jumps are unrolled elsewhere
//! (`orchestra-playback`, ADR-0004). It knows nothing about notes.
//!
//! # Source data and derived segments
//! The map holds the **source data** that the document stores and commands edit (ADR-0003):
//! meter changes (with an optional beat grouping for their section, ADR-0019 §3), irregular bars
//! (pickups, incomplete bars, free cadenzas), per-bar beat groupings, and the numbering rules. All
//! lists are sorted by bar and have at most one entry per bar.
//!
//! From the source data it derives a sorted vector of **segments**: runs of consecutive bars that
//! share meter, length and beat counting. Each segment knows its first bar and its start position
//! (cumulated), so every lookup is a binary search followed by O(1) arithmetic:
//!
//! ```text
//! bars:      0      1    2    3    4    5   …      (bar 0 a 1/4 pickup, 3/4 from bar 3)
//! segments: [pickup][ 4/4 × 2 ][ 3/4 forever  …
//! starts:    0      1/4        9/4
//! ```
//!
//! The last segment continues **forever**: where the score ends is a model fact, not a meter one.
//!
//! # Editing: all or nothing
//! Every edit rebuilds the segments from a modified copy of the source data and validates the
//! whole result; only if it is valid does it replace the map. An edit that would leave any bar
//! inconsistent (a pickup longer than a new meter, a per-bar grouping whose total no longer
//! matches) fails and leaves the map unchanged, as ADR-0003 commands require. Each edit returns
//! the previous value, which is what an undo needs. Rebuilding is O(n log n) in the number `n` of
//! source entries — tens, rarely hundreds — and allocates: it runs on the editing path, never on
//! the audio thread (ADR-0018 §4).
//!
//! # Lookups: no allocation
//! Every lookup takes `&self`, allocates nothing and runs in O(log n): the audio thread will use
//! them for the metronome (F3). They return a [`MeterMapError`] instead of panicking, including on
//! overflow of the bar index (more than about 4·10⁹ bars) or of the rational arithmetic.

use std::error::Error;
use std::fmt;
use std::ops::Range;

use crate::meter::{BeatGrouping, Meter};
use crate::position::{Duration, Position};
use crate::rational::{Rational, RationalError};

/// The internal, contiguous index of a written bar: 0, 1, 2… (ADR-0018 §3).
///
/// Never shown to the user: the number printed in the score comes from
/// [`MeterMap::display_number`]. Bar 0 is the pickup bar when there is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BarIndex(u32);

impl BarIndex {
    /// The first bar of the score.
    pub const FIRST: Self = Self(0);

    /// Wraps a 0-based bar index. O(1).
    #[must_use]
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// The 0-based bar index. O(1).
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// How the beats of an irregular bar are counted (ADR-0018 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BarKind {
    /// The bar is the *beginning* of a nominal bar: beat 0 at its start. If it is longer than its
    /// meter, the beat pattern starts again and the beat numbers continue (ADR-0019 §4).
    #[default]
    AlignStart,
    /// The bar is the *end* of a nominal bar, as a pickup: a quarter-note pickup in 4/4 is beat 3
    /// (the musician's "beat 4"). Its length may not exceed the nominal one.
    AlignEnd,
    /// The meter is **suspended** (free cadenza, *senza misura*): the bar has no beats at all, and
    /// the meter resumes at the next regular bar without a new meter change.
    Free,
}

/// A bar whose actual length differs from its meter's, or whose meter is suspended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IrregularBar {
    /// The actual length of the bar; must be strictly positive. For a free bar it is explicit
    /// source data, not derived from the notes (owner's choice, ADR-0018 §3).
    pub length: Duration,
    /// How its beats are counted.
    pub kind: BarKind,
}

/// How a time signature is **drawn**: in numbers, or with one of the two signs that stand for a meter
/// (F2.22b4, ADR-0018 §7).
///
/// # Why beside the meter and not in it
/// C is 4/4 in every way that counts: the bar's length, its beats, the playback. Inside [`Meter`] it
/// would make the two unequal, and every comparison of meters would have to look past it. A time
/// signature is a [`MeterChange`], so this belongs there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MeterSymbol {
    /// The numbers of the meter: 4/4, 3+2+2/8.
    #[default]
    Numbers,
    /// C, common time: 4/4 only.
    Common,
    /// C with a stroke, cut time: 2/2 only.
    Cut,
}

impl MeterSymbol {
    /// Whether this can stand for `meter`: C only for 4/4 and the cut C only for 2/2, each written as
    /// one number (2+2/4 says more than a C can). O(1).
    #[must_use]
    pub fn fits(self, meter: &Meter) -> bool {
        match self {
            Self::Numbers => true,
            Self::Common => meter.groups() == [4] && meter.denominator() == 4,
            Self::Cut => meter.groups() == [2] && meter.denominator() == 2,
        }
    }
}

/// A meter change: the meter in force from its bar on, with an optional beat grouping for the
/// whole section (ADR-0019 §3), and how its time signature is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MeterChange {
    /// The written meter.
    pub meter: Meter,
    /// How the bars of the section are counted; `None` means the default rule.
    pub grouping: Option<BeatGrouping>,
    /// How the time signature is drawn; it must fit the meter ([`MeterSymbol::fits`]).
    pub symbol: MeterSymbol,
}

impl MeterChange {
    /// A meter change counted with the default rule, drawn in numbers. O(1).
    #[must_use]
    pub const fn new(meter: Meter) -> Self {
        Self {
            meter,
            grouping: None,
            symbol: MeterSymbol::Numbers,
        }
    }

    /// A meter change counted with an explicit grouping, drawn in numbers. O(1).
    #[must_use]
    pub const fn with_grouping(meter: Meter, grouping: BeatGrouping) -> Self {
        Self {
            meter,
            grouping: Some(grouping),
            symbol: MeterSymbol::Numbers,
        }
    }

    /// The same change drawn with `symbol`. Whether it fits is checked by the map. O(1).
    #[must_use]
    pub const fn drawn(self, symbol: MeterSymbol) -> Self {
        Self { symbol, ..self }
    }
}

/// A point inside a bar: the bar and the offset from its start, `0 ≤ offset < bar length`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BarPosition {
    /// The bar.
    pub bar: BarIndex,
    /// The distance from the start of the bar.
    pub offset: Duration,
}

/// A point expressed in beats: the 0-based beat number within its bar and the offset from the
/// start of that beat.
///
/// Beat numbers are counted from the virtual start of the nominal bar, so in a quarter-note pickup
/// in 4/4 the first point is beat 3; the "beat 1" a musician says is a presentation matter of the
/// interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BeatPosition {
    /// The 0-based beat number.
    pub beat: u32,
    /// The distance from the start of the beat; `0 ≤ offset < beat length`.
    pub offset: Duration,
}

/// Why a meter map edit or lookup failed (ADR-0018 §6).
///
/// The `Display` texts are English and meant for developers; the interface maps each variant to
/// a Fluent key (CLAUDE.md §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MeterMapError {
    /// The exact arithmetic overflowed (ADR-0015): a position or a length too large to represent.
    Arithmetic(RationalError),
    /// A position before the start of the score (before bar 0).
    BeforeStart,
    /// A bar or beat index beyond the representable range (about 4·10⁹).
    IndexOutOfRange,
    /// The meter change at bar 0 cannot be removed: some meter must always be in force.
    NoMeterAtStart,
    /// An irregular bar with a length that is zero or negative.
    NonPositiveLength {
        /// The offending bar.
        bar: BarIndex,
    },
    /// An `AlignEnd` (pickup) bar longer than the nominal length of its meter.
    PickupLongerThanMeter {
        /// The offending bar.
        bar: BarIndex,
    },
    /// A beat grouping whose total differs from the nominal length of the meter in force.
    GroupingLengthMismatch {
        /// The bar of the offending grouping (the meter change's bar for a section grouping).
        bar: BarIndex,
    },
    /// A sign that does not stand for the meter it is on: C on anything but 4/4, the cut C on
    /// anything but 2/2 ([`MeterSymbol::fits`]).
    SymbolOfAnotherMeter {
        /// The bar of the meter change.
        bar: BarIndex,
    },
    /// A per-bar beat grouping on a free bar, which has no beats.
    GroupingOnFreeBar {
        /// The offending bar.
        bar: BarIndex,
    },
    /// An offset outside its bar (negative, or not shorter than the bar).
    OffsetOutsideBar,
    /// A beat was requested in a free bar, which has none.
    NoBeats,
    /// A beat (with its offset) that does not fall inside the given bar.
    BeatOutsideBar,
}

impl From<RationalError> for MeterMapError {
    /// Wraps an arithmetic error, so that `?` works on rational operations inside the map.
    fn from(error: RationalError) -> Self {
        Self::Arithmetic(error)
    }
}

impl fmt::Display for MeterMapError {
    /// Writes a short English description of the error, for developers.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arithmetic(error) => write!(f, "meter map arithmetic failed: {error}"),
            Self::BeforeStart => f.write_str("position before the start of the score"),
            Self::IndexOutOfRange => f.write_str("bar or beat index out of range"),
            Self::NoMeterAtStart => f.write_str("the meter change at bar 0 cannot be removed"),
            Self::NonPositiveLength { bar } => {
                write!(f, "irregular bar {} must have a positive length", bar.0)
            }
            Self::PickupLongerThanMeter { bar } => {
                write!(f, "pickup bar {} is longer than its meter", bar.0)
            }
            Self::GroupingLengthMismatch { bar } => write!(
                f,
                "the beat grouping at bar {} does not add up to the length of its meter",
                bar.0
            ),
            Self::SymbolOfAnotherMeter { bar } => write!(
                f,
                "the time signature at bar {} is drawn with the sign of another meter",
                bar.0
            ),
            Self::GroupingOnFreeBar { bar } => {
                write!(f, "bar {} is free and cannot have a beat grouping", bar.0)
            }
            Self::OffsetOutsideBar => f.write_str("offset outside its bar"),
            Self::NoBeats => f.write_str("a free bar has no beats"),
            Self::BeatOutsideBar => f.write_str("beat outside its bar"),
        }
    }
}

impl Error for MeterMapError {
    /// The arithmetic error behind an `Arithmetic` failure, if any.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Arithmetic(error) => Some(error),
            _ => None,
        }
    }
}

/// How the beats of a bar are laid out, as derived from the meter or from a grouping.
///
/// Kept apart from [`BeatGrouping`] because the default counting of simple and compound meters is
/// **uniform** (a count and one beat length): that needs no array, so a 17/16 with 17 beats does
/// not hit the 16-group limit (ADR-0019 §6), and its lookups are a single division.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum BeatPattern {
    /// `count` beats of equal `beat` length (simple and compound meters).
    Uniform {
        /// Beats in one pass of the pattern; ≥ 1.
        count: u32,
        /// Length of each beat; > 0.
        beat: Duration,
    },
    /// One beat per group (additive meters, explicit groupings).
    Grouped(BeatGrouping),
}

impl BeatPattern {
    /// The default counting of a meter (ADR-0018 §2, unchanged by ADR-0019 §6).
    ///
    /// - additive (two or more written groups): one beat per group;
    /// - single numerator `n` multiple of 3 and greater than 3: compound, `n/3` beats of three
    ///   units (6/8 → two dotted quarters);
    /// - any other single numerator: simple, `n` beats of one unit (3/4, 5/8, 7/8, 4/3).
    fn default_for(meter: &Meter) -> Result<Self, MeterMapError> {
        if meter.is_additive() {
            return Ok(Self::Grouped(BeatGrouping::from_meter(meter)));
        }
        let n = meter.numerator();
        let unit = i64::from(meter.denominator());
        let compound = n > 3 && n.checked_rem(3) == Some(0);
        let (count, units_per_beat) = if compound {
            (n.checked_div(3).unwrap_or(n), 3)
        } else {
            (n, 1)
        };
        Ok(Self::Uniform {
            count: u32::from(count),
            beat: Duration::from_rational(Rational::new(units_per_beat, unit)?),
        })
    }

    /// The beat that contains `offset` (measured from the virtual start of the nominal bar,
    /// `offset ≥ 0`), and the offset inside that beat.
    ///
    /// Offsets beyond one pass of the pattern (a bar longer than its meter) start the pattern
    /// again with the beat numbers continuing (ADR-0019 §4).
    ///
    /// # Complexity
    /// O(1) for uniform patterns; O(g) for grouped ones, g ≤ 16.
    fn locate(&self, offset: Duration) -> Result<(u32, Duration), MeterMapError> {
        match self {
            Self::Uniform { beat, .. } => {
                let (index, rest) = whole_units(offset, *beat)?;
                Ok((index, rest))
            }
            Self::Grouped(grouping) => {
                let cycle = grouping.total()?;
                let (pass, mut rest) = whole_units(offset, cycle)?;
                let first = pass
                    .checked_mul(u32::from(grouping.beat_count()))
                    .ok_or(MeterMapError::IndexOutOfRange)?;
                // Walk the at most 16 groups, subtracting each beat until the rest falls inside
                // one. `rest < cycle`, so the walk always stops at some group; the last group
                // takes whatever is left, so even a mistake in that reasoning cannot loop or
                // index out of range.
                let count = grouping.groups().len();
                for (j, &group) in grouping.groups().iter().enumerate() {
                    let length = grouping.group_length(group)?;
                    if rest < length || j.saturating_add(1) == count {
                        let j = u32::try_from(j).map_err(|_| MeterMapError::IndexOutOfRange)?;
                        let beat = first.checked_add(j).ok_or(MeterMapError::IndexOutOfRange)?;
                        return Ok((beat, rest));
                    }
                    rest = rest.checked_sub(length)?;
                }
                // Unreachable: a grouping has at least one group, so the loop returns.
                Err(MeterMapError::IndexOutOfRange)
            }
        }
    }

    /// The start of beat `index`, measured from the virtual start of the nominal bar.
    ///
    /// # Complexity
    /// O(1) for uniform patterns; O(g) for grouped ones, g ≤ 16.
    fn beat_start(&self, index: u32) -> Result<Duration, MeterMapError> {
        match self {
            Self::Uniform { beat, .. } => {
                Ok(beat.checked_mul(Rational::from_integer(i64::from(index))?)?)
            }
            Self::Grouped(grouping) => {
                let per_pass = u32::from(grouping.beat_count());
                let pass = index
                    .checked_div(per_pass)
                    .ok_or(MeterMapError::IndexOutOfRange)?;
                let within = index
                    .checked_rem(per_pass)
                    .ok_or(MeterMapError::IndexOutOfRange)?;
                let mut start = grouping
                    .total()?
                    .checked_mul(Rational::from_integer(i64::from(pass))?)?;
                // Add the lengths of the groups before `within` in this pass.
                // `within < per_pass ≤ 16`, so it always fits in `usize`.
                let within = usize::try_from(within).map_err(|_| MeterMapError::IndexOutOfRange)?;
                for &group in grouping.groups().iter().take(within) {
                    start = start.checked_add(grouping.group_length(group)?)?;
                }
                Ok(start)
            }
        }
    }
}

/// Splits `offset` into whole `unit`s and a rest: `offset = k · unit + rest`, `0 ≤ rest < unit`.
///
/// This is the "remainder" operation of ADR-0018 §4, made of `checked_ratio` + `floor` +
/// `checked_mul` instead of a dedicated `rem` on `Rational`.
///
/// # Preconditions
/// `offset ≥ 0` and `unit > 0` (the callers guarantee both).
///
/// # Errors
/// [`MeterMapError::IndexOutOfRange`] if `k` does not fit in `u32`; arithmetic overflow.
fn whole_units(offset: Duration, unit: Duration) -> Result<(u32, Duration), MeterMapError> {
    let k = offset.checked_ratio(unit)?.floor();
    let k32 = u32::try_from(k).map_err(|_| MeterMapError::IndexOutOfRange)?;
    let rest = offset.checked_sub(unit.checked_mul(Rational::from_integer(k)?)?)?;
    Ok((k32, rest))
}

/// A run of consecutive bars with the same meter, length and beat counting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Segment {
    /// The first bar of the run.
    first_bar: u32,
    /// The position where `first_bar` starts (cumulated over all earlier segments).
    start: Position,
    /// The actual length of each bar of the run; > 0.
    bar_length: Duration,
    /// The written meter in force (also during a free bar, where it is suspended).
    meter: Meter,
    /// The beat counting; `None` for a free bar.
    beats: Option<BeatPattern>,
    /// How far the bar's start lies after the virtual start of its nominal bar: `nominal − actual`
    /// for an `AlignEnd` pickup, zero otherwise. Beat lookups add it to the offset in the bar.
    beat_shift: Duration,
}

/// Everything that decides **where the beats fall** inside one bar: the written meter, the beat
/// counting in force (`None` for a free bar) and the shift of an end-aligned pickup.
///
/// # Why a value of its own?
/// The engraving caches (ADR-0056 EG2) must know what every bar was engraved with, to engrave
/// again only what an edit changed. Beaming groups notes by beat, so the beat layout is part of
/// that: a meter change from 3/4 to 6/8 in "rewrite" mode leaves every bar as long as before (no
/// note moves), yet every beam changes. The layout keeps this value once per bar and compares it
/// after a meter edit: the exact, cheap way to see such a change, without copying the map's
/// private rules about which grouping or alignment applies to a bar (F2.18b2b).
///
/// It is opaque on purpose: callers only compare two values (`==`) and never look inside, so the
/// map's internal representation (uniform or grouped beats) stays free to change.
///
/// # Size
/// 56 bytes (the written meter, the pattern and a `Duration`); `Copy`, no heap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BeatCounting {
    /// The written meter (also during a free bar, where it is suspended): beaming also reads it
    /// directly, e.g. the half-bar rule of plain 4/4.
    meter: Meter,
    /// The beat layout; `None` for a free bar.
    beats: Option<BeatPattern>,
    /// The shift of an `AlignEnd` pickup (see [`Segment::beat_shift`]); zero otherwise.
    beat_shift: Duration,
}

/// The source data of the map: what the document stores and the commands edit.
///
/// Every list is sorted by bar with at most one entry per bar; `meter_changes` always has an
/// entry for bar 0 (except inside a [`BarSpan`], where the indices are relative to the span and
/// any list may be empty).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
struct Sources {
    /// Meter changes, each with an optional section grouping.
    meter_changes: Vec<(BarIndex, MeterChange)>,
    /// Irregular bars (pickups, incomplete bars, free bars).
    irregular_bars: Vec<(BarIndex, IrregularBar)>,
    /// Per-bar beat groupings, which win over the section's.
    bar_groupings: Vec<(BarIndex, BeatGrouping)>,
    /// Bars that are not counted in the displayed numbering.
    uncounted: Vec<BarIndex>,
    /// Bars where the displayed numbering restarts, with their number.
    restarts: Vec<(BarIndex, u32)>,
}

impl Sources {
    /// The highest bar any list mentions, or `None` if every list is empty. O(1): each list is
    /// sorted, so its last entry is its highest bar.
    fn last_bar(&self) -> Option<BarIndex> {
        [
            self.meter_changes.last().map(|(b, _)| *b),
            self.irregular_bars.last().map(|(b, _)| *b),
            self.bar_groupings.last().map(|(b, _)| *b),
            self.uncounted.last().copied(),
            self.restarts.last().map(|(b, _)| *b),
        ]
        .into_iter()
        .flatten()
        .max()
    }

    /// The meter change written exactly at `bar`, if any: the one implementation behind
    /// [`BarSpan::meter_change_at`] and [`MeterMap::meter_change_at`]. O(log m) for m meter
    /// changes (a binary search on the sorted list).
    fn meter_change_at(&self, bar: BarIndex) -> Option<MeterChange> {
        let changes = &self.meter_changes;
        changes
            .binary_search_by_key(&bar, |&(at, _)| at)
            .ok()
            .and_then(|i| changes.get(i))
            .map(|&(_, change)| change)
    }

    /// The meter change in force at `bar`: the last one at or before it. The one implementation
    /// behind [`BarSpan::meter_change_in_force`] and [`MeterMap::meter_change_in_force`].
    /// O(log m).
    fn meter_change_in_force(&self, bar: BarIndex) -> Option<MeterChange> {
        let changes = &self.meter_changes;
        let after = changes.partition_point(|&(at, _)| at <= bar);
        changes
            .get(after.checked_sub(1)?)
            .map(|&(_, change)| change)
    }
}

/// Whether a bar takes a number in the displayed bar numbering (a pickup or the second half of a
/// bar split by a volta usually does not). Positions never depend on it.
///
/// An enum rather than a `bool` so that a call reads as what it does
/// (`set_numbering(bar, BarCounting::Uncounted)`), not as `set_uncounted(bar, true)`, whose `true`
/// says nothing at the call site and whose returned `bool` meant something else again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarCounting {
    /// The bar is counted (the default).
    Counted,
    /// The bar is left out of the numbering.
    Uncounted,
}

impl BarCounting {
    /// `Uncounted` for `true`, `Counted` for `false`: for data that stores the flag as a `bool`
    /// (the project file, the edits). O(1).
    #[must_use]
    pub const fn uncounted_if(uncounted: bool) -> Self {
        if uncounted {
            Self::Uncounted
        } else {
            Self::Counted
        }
    }

    /// Whether this is [`BarCounting::Uncounted`]. O(1).
    #[must_use]
    pub const fn is_uncounted(self) -> bool {
        matches!(self, Self::Uncounted)
    }
}

/// Sets the numbering of `bar` in the sorted list of uncounted bars; returns how it was numbered
/// before. Shared by [`BarSpan::set_numbering`] and [`MeterMap::set_numbering`]. O(n) for the
/// insertion or removal in the sorted list, O(log n) to find the bar.
fn set_numbering(
    uncounted: &mut Vec<BarIndex>,
    bar: BarIndex,
    numbering: BarCounting,
) -> BarCounting {
    match (uncounted.binary_search(&bar), numbering) {
        (Ok(_), BarCounting::Uncounted) => BarCounting::Uncounted,
        (Ok(i), BarCounting::Counted) => {
            uncounted.remove(i);
            BarCounting::Uncounted
        }
        (Err(i), BarCounting::Uncounted) => {
            uncounted.insert(i, bar);
            BarCounting::Counted
        }
        (Err(_), BarCounting::Counted) => BarCounting::Counted,
    }
}

/// The source data of a run of consecutive bars, outside any map: what
/// [`MeterMap::remove_bars`] takes out and [`MeterMap::insert_bars`] puts in (ADR-0026 §1).
///
/// The bars inside a span are numbered from 0 (its first bar), whatever their place in the map
/// was or will be. A span is plain data: it is checked against the map only when it is inserted.
///
/// # Why a span and not just a count?
/// So that the two operations are exact inverses of each other: removing bars that carry a
/// pickup, a meter change or a numbering restart and inserting them back must give the very same
/// map, which an undo needs (ADR-0003 §4). A span of empty bars is the common case of inserting
/// new bars.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct BarSpan {
    /// How many bars the span has.
    count: u32,
    /// Their source entries, at indices `0..count` relative to the span.
    sources: Sources,
}

impl BarSpan {
    /// `count` bars with no entry of their own: they follow whatever is in force where they are
    /// inserted. Does not allocate. O(1).
    #[must_use]
    pub fn empty(count: u32) -> Self {
        Self {
            count,
            sources: Sources::default(),
        }
    }

    /// How many bars the span has. O(1).
    #[must_use]
    pub const fn count(&self) -> u32 {
        self.count
    }

    /// Whether no bar of the span has an entry of its own. O(1).
    #[must_use]
    pub fn has_no_entries(&self) -> bool {
        self.sources.last_bar().is_none()
    }

    /// Sets the meter change of the span's bar `bar` (relative to the span); returns the previous
    /// one. Used by a command that inserts bars at bar 0, where the map needs a meter change.
    /// Not checked here: [`MeterMap::insert_bars`] checks the span against the map. O(n).
    pub fn set_meter_change(&mut self, bar: BarIndex, change: MeterChange) -> Option<MeterChange> {
        upsert(&mut self.sources.meter_changes, bar, change)
    }

    /// Makes the span's bar `bar` (relative to the span) irregular; returns the previous setting.
    /// Not checked here: the map checks the span when it is inserted or put in place
    /// ([`MeterMap::replace_span`]). O(n).
    pub fn set_irregular_bar(
        &mut self,
        bar: BarIndex,
        irregular: IrregularBar,
    ) -> Option<IrregularBar> {
        upsert(&mut self.sources.irregular_bars, bar, irregular)
    }

    /// Gives the span's bar `bar` its own beat grouping; returns the previous one. Not checked
    /// here (see [`set_irregular_bar`](Self::set_irregular_bar)). O(n).
    pub fn set_bar_grouping(
        &mut self,
        bar: BarIndex,
        grouping: BeatGrouping,
    ) -> Option<BeatGrouping> {
        upsert(&mut self.sources.bar_groupings, bar, grouping)
    }

    /// Leaves the span's bar `bar` out of the displayed numbering, or counts it again; returns
    /// how it was numbered before. O(n).
    pub fn set_numbering(&mut self, bar: BarIndex, numbering: BarCounting) -> BarCounting {
        set_numbering(&mut self.sources.uncounted, bar, numbering)
    }

    /// Restarts the displayed numbering at the span's bar `bar`, or removes the restart with
    /// `None`; returns the previous number. O(n).
    pub fn set_numbering_restart(&mut self, bar: BarIndex, number: Option<u32>) -> Option<u32> {
        match number {
            Some(n) => upsert(&mut self.sources.restarts, bar, n),
            None => remove(&mut self.sources.restarts, bar),
        }
    }

    /// The meter changes of the span, at bars relative to it, sorted. O(1).
    #[must_use]
    pub fn meter_changes(&self) -> &[(BarIndex, MeterChange)] {
        &self.sources.meter_changes
    }

    /// The meter change written exactly at `bar`, if any. O(log m) for m meter changes: a binary
    /// search on the sorted list, so callers never need to scan it.
    #[must_use]
    pub fn meter_change_at(&self, bar: BarIndex) -> Option<MeterChange> {
        self.sources.meter_change_at(bar)
    }

    /// The meter change in force at `bar`: the last one at or before it, with its beat grouping.
    /// Always `Some`, since the map has an entry at bar 0 (kept `Option` so that callers state what
    /// a missing one would mean). O(log m).
    #[must_use]
    pub fn meter_change_in_force(&self, bar: BarIndex) -> Option<MeterChange> {
        self.sources.meter_change_in_force(bar)
    }

    /// The irregular bars of the span, relative to it, sorted. O(1).
    #[must_use]
    pub fn irregular_bars(&self) -> &[(BarIndex, IrregularBar)] {
        &self.sources.irregular_bars
    }

    /// The per-bar beat groupings of the span, relative to it, sorted. O(1).
    #[must_use]
    pub fn bar_groupings(&self) -> &[(BarIndex, BeatGrouping)] {
        &self.sources.bar_groupings
    }

    /// The uncounted bars of the span, relative to it, sorted. O(1).
    #[must_use]
    pub fn uncounted_bars(&self) -> &[BarIndex] {
        &self.sources.uncounted
    }

    /// The numbering restarts of the span, relative to it, sorted. O(1).
    #[must_use]
    pub fn numbering_restarts(&self) -> &[(BarIndex, u32)] {
        &self.sources.restarts
    }
}

/// A sorted list of the map with `count` new bars inserted before `at`: the entries before `at`,
/// then the span's entries moved to `at + relative bar`, then the old entries from `at` on moved
/// `count` bars later. All three runs are sorted and lie in disjoint ranges of bars, so the result
/// is sorted with at most one entry per bar.
///
/// O(n + s) for n entries in the list and s in the span; allocates the new list.
///
/// # Errors
/// [`MeterMapError::IndexOutOfRange`] if a moved index passes `u32::MAX`.
fn spliced_in<V: Clone>(
    list: &[(BarIndex, V)],
    at: BarIndex,
    count: u32,
    span: &[(BarIndex, V)],
) -> Result<Vec<(BarIndex, V)>, MeterMapError> {
    let moved = |bar: BarIndex, by: u32| {
        bar.0
            .checked_add(by)
            .map(BarIndex)
            .ok_or(MeterMapError::IndexOutOfRange)
    };
    let split = list.partition_point(|(bar, _)| *bar < at);
    let (before, after) = list.split_at(split);
    let mut out = Vec::with_capacity(list.len().saturating_add(span.len()));
    out.extend_from_slice(before);
    for (bar, value) in span {
        out.push((moved(*bar, at.0)?, value.clone()));
    }
    for (bar, value) in after {
        out.push((moved(*bar, count)?, value.clone()));
    }
    Ok(out)
}

/// A list of source entries: (bar, value) pairs sorted by bar, at most one per bar.
type Entries<V> = Vec<(BarIndex, V)>;

/// A sorted list of the map split around the removed bars `at..end` (with `end = at + count`):
/// returns the entries that stay (those after the run moved `count` bars earlier) and the entries
/// of the run (at bars relative to `at`). Both stay sorted. O(n); allocates the two lists.
///
/// Cannot fail: every moved index decreases and stays ≥ `at` (or ≥ 0 inside the span), because
/// the entries after the run have bars ≥ `end`.
fn spliced_out<V: Clone>(
    list: &[(BarIndex, V)],
    at: BarIndex,
    end: u32,
    count: u32,
) -> (Entries<V>, Entries<V>) {
    let mut kept = Vec::with_capacity(list.len());
    let mut taken = Vec::new();
    for (bar, value) in list {
        if bar.0 < at.0 {
            kept.push((*bar, value.clone()));
        } else if bar.0 < end {
            // `bar ≥ at` here, so the subtraction never saturates.
            taken.push((BarIndex(bar.0.saturating_sub(at.0)), value.clone()));
        } else {
            // `bar ≥ end = at + count ≥ count`, so the subtraction never saturates.
            kept.push((BarIndex(bar.0.saturating_sub(count)), value.clone()));
        }
    }
    (kept, taken)
}

/// A sorted list of the map with the entries of the bars `at..end` replaced by those of a span of
/// the same number of bars: returns the new list and the entries taken out (at bars relative to
/// `at`, the old span's). Entries before and after the run keep their bars, since the number of
/// bars does not change. O(n + s); allocates the two lists.
///
/// # Errors
/// [`MeterMapError::IndexOutOfRange`] if a span entry moved to `at + bar` passes `u32::MAX`.
fn spliced_replace<V: Clone>(
    list: &[(BarIndex, V)],
    at: BarIndex,
    end: u32,
    span: &[(BarIndex, V)],
) -> Result<(Entries<V>, Entries<V>), MeterMapError> {
    let mut out = Vec::with_capacity(list.len().saturating_add(span.len()));
    let mut taken = Vec::new();
    let first = list.partition_point(|(bar, _)| bar.0 < at.0);
    let after = list.partition_point(|(bar, _)| bar.0 < end);
    out.extend_from_slice(list.get(..first).unwrap_or(&[]));
    for (bar, value) in list.get(first..after).unwrap_or(&[]) {
        // `bar ≥ at` inside the run, so the subtraction never saturates.
        taken.push((BarIndex(bar.0.saturating_sub(at.0)), value.clone()));
    }
    for (bar, value) in span {
        let moved =
            at.0.checked_add(bar.0)
                .ok_or(MeterMapError::IndexOutOfRange)?;
        out.push((BarIndex(moved), value.clone()));
    }
    out.extend_from_slice(list.get(after..).unwrap_or(&[]));
    Ok((out, taken))
}

/// The meter map of a project (ADR-0005 §2, ADR-0018, ADR-0019).
///
/// See the module documentation for how it is organised and what it costs.
///
/// # Examples
/// ```
/// use orchestra_core_time::{
///     BarIndex, BarKind, Duration, IrregularBar, Meter, MeterChange, MeterMap, Position, Rational,
/// };
///
/// let q = |n, d| Rational::new(n, d);
/// // 4/4 with a quarter-note pickup.
/// let mut map = MeterMap::new(MeterChange::new(Meter::new(&[4], 4)?))?;
/// map.set_irregular_bar(
///     BarIndex::FIRST,
///     IrregularBar { length: Duration::from_rational(q(1, 4)?), kind: BarKind::AlignEnd },
/// )?;
/// // Bar 1 (the first full bar, numbered 1) starts after the pickup.
/// assert_eq!(map.bar_start(BarIndex::new(1))?, Position::from_rational(q(1, 4)?));
/// assert_eq!(map.display_number(BarIndex::FIRST)?, Some(0));
/// assert_eq!(map.display_number(BarIndex::new(1))?, Some(1));
/// // The pickup is the musician's "beat 4": 0-based beat 3.
/// let at = map.locate(Position::ZERO)?;
/// assert_eq!(map.beat_of(at)?.map(|b| b.beat), Some(3));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MeterMap {
    /// The source data.
    sources: Sources,
    /// The derived segments: sorted by `first_bar` (and therefore by `start`), never empty, the
    /// first one starting at bar 0 and position 0.
    segments: Vec<Segment>,
}

/// Inserts or replaces the entry for `key` in a list sorted by key, returning the old value.
///
/// O(log n) to find the place, O(n) to shift the tail on insertion.
fn upsert<V>(list: &mut Vec<(BarIndex, V)>, key: BarIndex, value: V) -> Option<V> {
    match list.binary_search_by_key(&key, |(k, _)| *k) {
        Ok(i) => list
            .get_mut(i)
            .map(|entry| std::mem::replace(&mut entry.1, value)),
        Err(i) => {
            list.insert(i, (key, value));
            None
        }
    }
}

/// Removes the entry for `key` from a list sorted by key, returning its value. O(n).
fn remove<V>(list: &mut Vec<(BarIndex, V)>, key: BarIndex) -> Option<V> {
    let i = list.binary_search_by_key(&key, |(k, _)| *k).ok()?;
    Some(list.remove(i).1)
}

/// The value of the entry for `key` in a list sorted by key. O(log n).
fn find<V: Copy>(list: &[(BarIndex, V)], key: BarIndex) -> Option<V> {
    let i = list.binary_search_by_key(&key, |(k, _)| *k).ok()?;
    list.get(i).map(|(_, v)| *v)
}

/// The meter change in force at `bar`: the last one at or before it. O(log n).
///
/// `None` only if the list has no entry at bar 0, which the map never allows.
fn change_at(changes: &[(BarIndex, MeterChange)], bar: BarIndex) -> Option<MeterChange> {
    let after = changes.partition_point(|(k, _)| *k <= bar);
    changes
        .get(after.checked_sub(1)?)
        .map(|(_, change)| *change)
}

/// Checks that a grouping adds up to the nominal length of `meter`.
fn check_grouping(
    grouping: &BeatGrouping,
    meter: &Meter,
    bar: BarIndex,
) -> Result<(), MeterMapError> {
    if grouping.total()? == meter.nominal_length()? {
        Ok(())
    } else {
        Err(MeterMapError::GroupingLengthMismatch { bar })
    }
}

/// Validates the source data and derives the segments.
///
/// # Algorithm
/// 1. Validate every entry on its own and against the meter in force at its bar (groupings add
///    up, irregular lengths are positive, pickups not longer than their meter, no grouping on a
///    free bar).
/// 2. Collect the **breakpoints**: every bar with a meter change, an irregular bar or a per-bar
///    grouping, plus the bar after each irregular or grouped bar (so that those bars are runs of
///    one). Sort and deduplicate.
/// 3. Turn each breakpoint into a segment that lasts until the next breakpoint, cumulating the
///    start positions.
///
/// # Complexity
/// O(n log n) in the number of source entries (the sort, plus a binary search per breakpoint).
fn build_segments(sources: &Sources) -> Result<Vec<Segment>, MeterMapError> {
    let changes = &sources.meter_changes;
    // Step 1: validation.
    if changes.first().map(|(bar, _)| *bar) != Some(BarIndex::FIRST) {
        return Err(MeterMapError::NoMeterAtStart);
    }
    for (bar, change) in changes {
        if !change.symbol.fits(&change.meter) {
            return Err(MeterMapError::SymbolOfAnotherMeter { bar: *bar });
        }
        if let Some(grouping) = &change.grouping {
            check_grouping(grouping, &change.meter, *bar)?;
        }
    }
    for (bar, grouping) in &sources.bar_groupings {
        let change = change_at(changes, *bar).ok_or(MeterMapError::NoMeterAtStart)?;
        check_grouping(grouping, &change.meter, *bar)?;
    }
    for (bar, irregular) in &sources.irregular_bars {
        if !irregular.length.is_positive() {
            return Err(MeterMapError::NonPositiveLength { bar: *bar });
        }
        let change = change_at(changes, *bar).ok_or(MeterMapError::NoMeterAtStart)?;
        match irregular.kind {
            BarKind::AlignEnd if irregular.length > change.meter.nominal_length()? => {
                return Err(MeterMapError::PickupLongerThanMeter { bar: *bar });
            }
            BarKind::Free if find(&sources.bar_groupings, *bar).is_some() => {
                return Err(MeterMapError::GroupingOnFreeBar { bar: *bar });
            }
            _ => {}
        }
    }

    // Step 2: breakpoints. `checked_add` skips the bar after `u32::MAX`, which does not exist.
    let mut breaks: Vec<u32> = changes.iter().map(|(bar, _)| bar.0).collect();
    for bar in sources
        .irregular_bars
        .iter()
        .map(|(bar, _)| *bar)
        .chain(sources.bar_groupings.iter().map(|(bar, _)| *bar))
    {
        breaks.push(bar.0);
        if let Some(next) = bar.0.checked_add(1) {
            breaks.push(next);
        }
    }
    breaks.sort_unstable();
    breaks.dedup();

    // Step 3: segments, with cumulated starts.
    let mut segments = Vec::with_capacity(breaks.len());
    let mut start = Position::ZERO;
    for (i, &first) in breaks.iter().enumerate() {
        let bar = BarIndex(first);
        let change = change_at(changes, bar).ok_or(MeterMapError::NoMeterAtStart)?;
        let nominal = change.meter.nominal_length()?;
        // The counting: per-bar grouping, else the section's, else the default rule.
        let pattern = match find(&sources.bar_groupings, bar).or(change.grouping) {
            Some(grouping) => BeatPattern::Grouped(grouping),
            None => BeatPattern::default_for(&change.meter)?,
        };
        let (bar_length, beats, beat_shift) = match find(&sources.irregular_bars, bar) {
            None => (nominal, Some(pattern), Duration::ZERO),
            Some(IrregularBar { length, kind }) => match kind {
                BarKind::AlignStart => (length, Some(pattern), Duration::ZERO),
                BarKind::AlignEnd => (length, Some(pattern), nominal.checked_sub(length)?),
                BarKind::Free => (length, None, Duration::ZERO),
            },
        };
        segments.push(Segment {
            first_bar: first,
            start,
            bar_length,
            meter: change.meter,
            beats,
            beat_shift,
        });
        // The next segment starts after `next − first` bars of this one. The last segment has no
        // next breakpoint: it continues forever, and `start` is not needed any more.
        if let Some(&next) = breaks.get(i.saturating_add(1)) {
            let bars = next
                .checked_sub(first)
                .ok_or(MeterMapError::IndexOutOfRange)?;
            let run = bar_length.checked_mul(Rational::from_integer(i64::from(bars))?)?;
            start = start.checked_add(run)?;
        }
    }
    Ok(segments)
}

impl MeterMap {
    /// A map with one meter for the whole score, from bar 0, and no irregular bars.
    ///
    /// # Errors
    /// [`MeterMapError::GroupingLengthMismatch`] if the change carries a grouping that does not add
    /// up to the meter's length; arithmetic errors (not in practice).
    pub fn new(initial: MeterChange) -> Result<Self, MeterMapError> {
        let sources = Sources {
            meter_changes: vec![(BarIndex::FIRST, initial)],
            irregular_bars: Vec::new(),
            bar_groupings: Vec::new(),
            uncounted: Vec::new(),
            restarts: Vec::new(),
        };
        let segments = build_segments(&sources)?;
        Ok(Self { sources, segments })
    }

    /// Applies `change` to a copy of the source data, rebuilds and validates it, and replaces the
    /// map only on success (all or nothing, see the module documentation).
    ///
    /// # Complexity
    /// O(n log n) and allocates: editing path only.
    fn edit<T>(&mut self, change: impl FnOnce(&mut Sources) -> T) -> Result<T, MeterMapError> {
        let mut sources = self.sources.clone();
        let result = change(&mut sources);
        let segments = build_segments(&sources)?;
        self.sources = sources;
        self.segments = segments;
        Ok(result)
    }

    // --------------------------------------------------------------------------------------------
    // Editing (commands use these; each returns the previous value for undo)
    // --------------------------------------------------------------------------------------------

    /// Sets the meter change at `bar` (inserting or replacing it); returns the previous one.
    ///
    /// # Errors
    /// Any validation error of the resulting map (e.g. an existing pickup now longer than its
    /// meter); the map is then unchanged.
    pub fn set_meter_change(
        &mut self,
        bar: BarIndex,
        change: MeterChange,
    ) -> Result<Option<MeterChange>, MeterMapError> {
        self.edit(|s| upsert(&mut s.meter_changes, bar, change))
    }

    /// Removes the meter change at `bar`; returns it, or `None` if there was none.
    ///
    /// # Errors
    /// [`MeterMapError::NoMeterAtStart`] for bar 0; any validation error of the resulting map.
    pub fn remove_meter_change(
        &mut self,
        bar: BarIndex,
    ) -> Result<Option<MeterChange>, MeterMapError> {
        if bar == BarIndex::FIRST {
            return Err(MeterMapError::NoMeterAtStart);
        }
        self.edit(|s| remove(&mut s.meter_changes, bar))
    }

    /// Makes `bar` irregular (inserting or replacing); returns the previous setting.
    ///
    /// # Errors
    /// A non-positive length, a pickup longer than its meter, a free bar with a per-bar grouping;
    /// the map is then unchanged.
    pub fn set_irregular_bar(
        &mut self,
        bar: BarIndex,
        irregular: IrregularBar,
    ) -> Result<Option<IrregularBar>, MeterMapError> {
        self.edit(|s| upsert(&mut s.irregular_bars, bar, irregular))
    }

    /// Makes `bar` regular again; returns its previous irregular setting, if any.
    ///
    /// # Errors
    /// Arithmetic errors only (not in practice).
    pub fn remove_irregular_bar(
        &mut self,
        bar: BarIndex,
    ) -> Result<Option<IrregularBar>, MeterMapError> {
        self.edit(|s| remove(&mut s.irregular_bars, bar))
    }

    /// Gives `bar` its own beat grouping (ADR-0019 §3); returns the previous one.
    ///
    /// # Errors
    /// [`MeterMapError::GroupingLengthMismatch`], [`MeterMapError::GroupingOnFreeBar`]; the map is
    /// then unchanged.
    pub fn set_bar_grouping(
        &mut self,
        bar: BarIndex,
        grouping: BeatGrouping,
    ) -> Result<Option<BeatGrouping>, MeterMapError> {
        self.edit(|s| upsert(&mut s.bar_groupings, bar, grouping))
    }

    /// Removes the per-bar grouping of `bar` (the section's counting applies again); returns it.
    ///
    /// # Errors
    /// Arithmetic errors only (not in practice).
    pub fn remove_bar_grouping(
        &mut self,
        bar: BarIndex,
    ) -> Result<Option<BeatGrouping>, MeterMapError> {
        self.edit(|s| remove(&mut s.bar_groupings, bar))
    }

    /// Marks `bar` as counted or not in the displayed numbering; returns how it was numbered
    /// before. O(n), no rebuild: numbering does not affect positions.
    pub fn set_numbering(&mut self, bar: BarIndex, numbering: BarCounting) -> BarCounting {
        set_numbering(&mut self.sources.uncounted, bar, numbering)
    }

    /// Restarts the displayed numbering at `bar` with `number` (`None` removes the restart);
    /// returns the previous restart number of that bar. O(n), no rebuild.
    pub fn set_numbering_restart(&mut self, bar: BarIndex, number: Option<u32>) -> Option<u32> {
        match number {
            Some(number) => upsert(&mut self.sources.restarts, bar, number),
            None => remove(&mut self.sources.restarts, bar),
        }
    }

    // --------------------------------------------------------------------------------------------
    // Inserting and deleting bars (ADR-0022 §8, ADR-0026 §1)
    // --------------------------------------------------------------------------------------------

    /// Inserts `span.count()` bars before `at`, with the source data `span` carries, and shifts
    /// every entry at or after `at` later by that many bars. [`remove_bars`](Self::remove_bars) is
    /// its exact inverse: it takes the same bars out again and returns the same span.
    ///
    /// # What the new bars are
    /// Exactly what `span` says, and nothing else: with an empty span ([`BarSpan::empty`]) they
    /// are regular bars of the meter in force just before `at`, because no entry of theirs
    /// interrupts it. An entry that was at `at` (a meter change, a pickup) moves with its bar to
    /// `at + count`: it stays attached to the same written bar. Inserting at bar 0 shifts the
    /// meter change of bar 0 too, so the span must then carry a meter change at its own bar 0
    /// (the map always needs one there): the document's command decides which (ADR-0026 §6).
    ///
    /// # Complexity
    /// O(n log n) in the number of source entries, and allocates: editing path only. It does not
    /// depend on the number of bars inserted.
    ///
    /// # Errors
    /// [`MeterMapError::IndexOutOfRange`] if an entry of the span lies outside its bars or a
    /// shifted entry would pass the last representable bar; any validation error of the resulting
    /// map (e.g. [`MeterMapError::NoMeterAtStart`]). The map is then unchanged.
    pub fn insert_bars(&mut self, at: BarIndex, span: &BarSpan) -> Result<(), MeterMapError> {
        let count = span.count;
        // Every entry of the span must belong to one of its own bars, or it would land on an
        // existing bar and silently replace (or duplicate) that bar's entry.
        if span.sources.last_bar().is_some_and(|last| last.0 >= count) {
            return Err(MeterMapError::IndexOutOfRange);
        }
        // Build the new lists first, then rebuild: a failure in either step leaves `self` alone.
        let mut sources = Sources::default();
        sources.meter_changes = spliced_in(
            &self.sources.meter_changes,
            at,
            count,
            &span.sources.meter_changes,
        )?;
        sources.irregular_bars = spliced_in(
            &self.sources.irregular_bars,
            at,
            count,
            &span.sources.irregular_bars,
        )?;
        sources.bar_groupings = spliced_in(
            &self.sources.bar_groupings,
            at,
            count,
            &span.sources.bar_groupings,
        )?;
        sources.restarts = spliced_in(&self.sources.restarts, at, count, &span.sources.restarts)?;
        // The uncounted bars are a list of bare indices: give them a unit value to reuse the
        // same splicing, then drop it again.
        let unit = |list: &[BarIndex]| list.iter().map(|&b| (b, ())).collect::<Vec<_>>();
        sources.uncounted = spliced_in(
            &unit(&self.sources.uncounted),
            at,
            count,
            &unit(&span.sources.uncounted),
        )?
        .into_iter()
        .map(|(bar, ())| bar)
        .collect();
        let segments = build_segments(&sources)?;
        self.sources = sources;
        self.segments = segments;
        Ok(())
    }

    /// Removes the `count` bars from `at` on: takes their source entries out (returned in a
    /// [`BarSpan`], at their bars' places inside it) and shifts every later entry earlier by
    /// `count` bars. [`insert_bars`](Self::insert_bars) with the returned span is its exact
    /// inverse.
    ///
    /// # What happens to the bars after
    /// They keep their own entries. They lose those of the removed bars, so if a meter change
    /// inside the removed run was the one in force after it, the later bars now follow the meter
    /// in force before the run. Keeping the meaning of the remaining music (moving that meter
    /// change to the first remaining bar) is the document command's job (ADR-0026 §6), done with
    /// an ordinary [`set_meter_change`](Self::set_meter_change) before this call.
    ///
    /// # Complexity
    /// As [`insert_bars`](Self::insert_bars): O(n log n) in the source entries, independent of
    /// `count`; allocates.
    ///
    /// # Errors
    /// [`MeterMapError::IndexOutOfRange`] if `at + count` passes the last representable bar;
    /// [`MeterMapError::NoMeterAtStart`] if the removal starts at bar 0 and no meter change is
    /// left there (the first remaining bar has none of its own); any other validation error of
    /// the resulting map. The map is then unchanged.
    pub fn remove_bars(&mut self, at: BarIndex, count: u32) -> Result<BarSpan, MeterMapError> {
        let end =
            at.0.checked_add(count)
                .ok_or(MeterMapError::IndexOutOfRange)?;
        let mut sources = Sources::default();
        let mut span = BarSpan::empty(count);
        (sources.meter_changes, span.sources.meter_changes) =
            spliced_out(&self.sources.meter_changes, at, end, count);
        (sources.irregular_bars, span.sources.irregular_bars) =
            spliced_out(&self.sources.irregular_bars, at, end, count);
        (sources.bar_groupings, span.sources.bar_groupings) =
            spliced_out(&self.sources.bar_groupings, at, end, count);
        (sources.restarts, span.sources.restarts) =
            spliced_out(&self.sources.restarts, at, end, count);
        let unit = self
            .sources
            .uncounted
            .iter()
            .map(|&b| (b, ()))
            .collect::<Vec<_>>();
        let (kept, taken) = spliced_out(&unit, at, end, count);
        sources.uncounted = kept.into_iter().map(|(bar, ())| bar).collect();
        span.sources.uncounted = taken.into_iter().map(|(bar, ())| bar).collect();
        let segments = build_segments(&sources)?;
        self.sources = sources;
        self.segments = segments;
        Ok(span)
    }

    /// Replaces the source data of the `span.count()` bars from `at` on with the span's, all at
    /// once, and returns the data they had, as a span of the same size: `replace_span` with the
    /// returned span is the exact inverse (ADR-0026 §1, Z1). The number of bars does not change
    /// ([`insert_bars`](Self::insert_bars) and [`remove_bars`](Self::remove_bars) do that).
    ///
    /// # Why one operation
    /// The meter change that rewrites the music (ADR-0026 §7, `Rewrite`) changes the lengths,
    /// kinds and groupings of many bars together. One edit per bar would rebuild the map once per
    /// bar, and could pass through states that are not valid on their own (a pickup briefly
    /// longer than a meter about to change), which the map refuses. Here the whole new state is
    /// checked once.
    ///
    /// # Complexity
    /// O(n log n) in the number of source entries, independent of the number of bars of the span;
    /// allocates: editing path only.
    ///
    /// # Errors
    /// [`MeterMapError::IndexOutOfRange`] if an entry of the span lies outside its bars or the
    /// run passes the last representable bar; any validation error of the resulting map
    /// ([`MeterMapError::NoMeterAtStart`] if a run starting at bar 0 brings no meter change
    /// there). The map is then unchanged.
    pub fn replace_span(&mut self, at: BarIndex, span: &BarSpan) -> Result<BarSpan, MeterMapError> {
        let count = span.count;
        if span.sources.last_bar().is_some_and(|last| last.0 >= count) {
            return Err(MeterMapError::IndexOutOfRange);
        }
        let end =
            at.0.checked_add(count)
                .ok_or(MeterMapError::IndexOutOfRange)?;
        let mut sources = Sources::default();
        let mut old = BarSpan::empty(count);
        (sources.meter_changes, old.sources.meter_changes) = spliced_replace(
            &self.sources.meter_changes,
            at,
            end,
            &span.sources.meter_changes,
        )?;
        (sources.irregular_bars, old.sources.irregular_bars) = spliced_replace(
            &self.sources.irregular_bars,
            at,
            end,
            &span.sources.irregular_bars,
        )?;
        (sources.bar_groupings, old.sources.bar_groupings) = spliced_replace(
            &self.sources.bar_groupings,
            at,
            end,
            &span.sources.bar_groupings,
        )?;
        (sources.restarts, old.sources.restarts) =
            spliced_replace(&self.sources.restarts, at, end, &span.sources.restarts)?;
        // The uncounted bars are bare indices: a unit value reuses the same splicing.
        let unit = |list: &[BarIndex]| list.iter().map(|&b| (b, ())).collect::<Vec<_>>();
        let (kept, taken) = spliced_replace(
            &unit(&self.sources.uncounted),
            at,
            end,
            &unit(&span.sources.uncounted),
        )?;
        sources.uncounted = kept.into_iter().map(|(bar, ())| bar).collect();
        old.sources.uncounted = taken.into_iter().map(|(bar, ())| bar).collect();
        let segments = build_segments(&sources)?;
        self.sources = sources;
        self.segments = segments;
        Ok(old)
    }

    // --------------------------------------------------------------------------------------------
    // Source data, read only (for the file format and the interface)
    // --------------------------------------------------------------------------------------------

    /// The meter changes, sorted by bar; the first is at bar 0.
    #[must_use]
    pub fn meter_changes(&self) -> &[(BarIndex, MeterChange)] {
        &self.sources.meter_changes
    }

    /// The meter change written exactly at `bar`, if any. O(log m) for m meter changes: a binary
    /// search on the sorted list, so callers never need to scan it.
    #[must_use]
    pub fn meter_change_at(&self, bar: BarIndex) -> Option<MeterChange> {
        self.sources.meter_change_at(bar)
    }

    /// The meter change in force at `bar`: the last one at or before it, with its beat grouping.
    /// Always `Some`, since the map has an entry at bar 0 (kept `Option` so that callers state what
    /// a missing one would mean). O(log m).
    #[must_use]
    pub fn meter_change_in_force(&self, bar: BarIndex) -> Option<MeterChange> {
        self.sources.meter_change_in_force(bar)
    }

    /// The irregular bars, sorted by bar.
    #[must_use]
    pub fn irregular_bars(&self) -> &[(BarIndex, IrregularBar)] {
        &self.sources.irregular_bars
    }

    /// The per-bar beat groupings, sorted by bar.
    #[must_use]
    pub fn bar_groupings(&self) -> &[(BarIndex, BeatGrouping)] {
        &self.sources.bar_groupings
    }

    /// The uncounted bars, sorted.
    #[must_use]
    pub fn uncounted_bars(&self) -> &[BarIndex] {
        &self.sources.uncounted
    }

    /// The numbering restarts, sorted by bar.
    #[must_use]
    pub fn numbering_restarts(&self) -> &[(BarIndex, u32)] {
        &self.sources.restarts
    }

    // --------------------------------------------------------------------------------------------
    // Lookups: O(log n), no allocation
    // --------------------------------------------------------------------------------------------

    /// The segment containing `bar`: the last one whose first bar is ≤ `bar`. O(log n).
    fn segment_for_bar(&self, bar: BarIndex) -> Result<&Segment, MeterMapError> {
        let after = self.segments.partition_point(|s| s.first_bar <= bar.0);
        // The first segment starts at bar 0, so `after ≥ 1`; the error is a defensive fallback.
        after
            .checked_sub(1)
            .and_then(|i| self.segments.get(i))
            .ok_or(MeterMapError::NoMeterAtStart)
    }

    /// The meter written at `bar` (also for a free bar, where it is suspended). O(log n).
    ///
    /// # Errors
    /// None in practice (the map always has a meter at bar 0).
    pub fn meter_at(&self, bar: BarIndex) -> Result<Meter, MeterMapError> {
        Ok(self.segment_for_bar(bar)?.meter)
    }

    /// The actual length of `bar`. O(log n).
    ///
    /// # Errors
    /// None in practice.
    pub fn bar_length(&self, bar: BarIndex) -> Result<Duration, MeterMapError> {
        Ok(self.segment_for_bar(bar)?.bar_length)
    }

    /// `true` if `bar` is free (its meter is suspended). O(log n).
    ///
    /// # Errors
    /// None in practice.
    pub fn is_free(&self, bar: BarIndex) -> Result<bool, MeterMapError> {
        Ok(self.segment_for_bar(bar)?.beats.is_none())
    }

    /// The beat layout of `bar` (see [`BeatCounting`]): two bars with equal values place their
    /// beats at the same offsets and have the same written meter. O(log n).
    ///
    /// # Errors
    /// None in practice (the map always has a meter at bar 0).
    pub fn beat_counting(&self, bar: BarIndex) -> Result<BeatCounting, MeterMapError> {
        // Every field is copied from the bar's segment: a segment is, by construction, a run of
        // bars with the same meter, length and beat counting, so the value is exact.
        let segment = self.segment_for_bar(bar)?;
        Ok(BeatCounting {
            meter: segment.meter,
            beats: segment.beats,
            beat_shift: segment.beat_shift,
        })
    }

    /// The position where `bar` starts: `segment start + (bar − first bar) · bar length`.
    ///
    /// # Errors
    /// [`MeterMapError::Arithmetic`] if the position is too large to represent.
    ///
    /// # Complexity
    /// O(log n).
    pub fn bar_start(&self, bar: BarIndex) -> Result<Position, MeterMapError> {
        let segment = self.segment_for_bar(bar)?;
        let bars = bar
            .0
            .checked_sub(segment.first_bar)
            .ok_or(MeterMapError::IndexOutOfRange)?;
        let into = segment
            .bar_length
            .checked_mul(Rational::from_integer(i64::from(bars))?)?;
        Ok(segment.start.checked_add(into)?)
    }

    /// The bar containing `position`, and the offset from that bar's start.
    ///
    /// # Errors
    /// [`MeterMapError::BeforeStart`] for a negative position; [`MeterMapError::IndexOutOfRange`]
    /// beyond about 4·10⁹ bars; arithmetic overflow.
    ///
    /// # Complexity
    /// O(log n): binary search on the segment starts, then one division.
    pub fn locate(&self, position: Position) -> Result<BarPosition, MeterMapError> {
        if position < Position::ZERO {
            return Err(MeterMapError::BeforeStart);
        }
        let after = self.segments.partition_point(|s| s.start <= position);
        let segment = after
            .checked_sub(1)
            .and_then(|i| self.segments.get(i))
            .ok_or(MeterMapError::BeforeStart)?;
        let into = position.checked_duration_since(segment.start)?;
        let (bars, offset) = whole_units(into, segment.bar_length)?;
        let bar = segment
            .first_bar
            .checked_add(bars)
            .ok_or(MeterMapError::IndexOutOfRange)?;
        Ok(BarPosition {
            bar: BarIndex(bar),
            offset,
        })
    }

    /// The position of a point given as bar and offset (the inverse of [`locate`](Self::locate)).
    ///
    /// # Errors
    /// [`MeterMapError::OffsetOutsideBar`] unless `0 ≤ offset < bar length`; arithmetic overflow.
    ///
    /// # Complexity
    /// O(log n).
    pub fn position_of(&self, at: BarPosition) -> Result<Position, MeterMapError> {
        let length = self.bar_length(at.bar)?;
        if at.offset.is_negative() || at.offset >= length {
            return Err(MeterMapError::OffsetOutsideBar);
        }
        Ok(self.bar_start(at.bar)?.checked_add(at.offset)?)
    }

    /// The beat of a point inside a bar; `None` in a free bar (ADR-0018 §3).
    ///
    /// Beat numbers are 0-based and counted from the virtual start of the nominal bar, so a
    /// pickup starts on a late beat; in a bar longer than its meter they continue past the last
    /// beat of the pattern (ADR-0019 §4).
    ///
    /// # Errors
    /// [`MeterMapError::OffsetOutsideBar`] unless `0 ≤ offset < bar length`; arithmetic overflow.
    ///
    /// # Complexity
    /// O(log n) for the segment, then O(1) (at most 16 groups).
    pub fn beat_of(&self, at: BarPosition) -> Result<Option<BeatPosition>, MeterMapError> {
        let segment = self.segment_for_bar(at.bar)?;
        if at.offset.is_negative() || at.offset >= segment.bar_length {
            return Err(MeterMapError::OffsetOutsideBar);
        }
        let Some(pattern) = &segment.beats else {
            return Ok(None);
        };
        let (beat, offset) = pattern.locate(at.offset.checked_add(segment.beat_shift)?)?;
        Ok(Some(BeatPosition { beat, offset }))
    }

    /// The position of a point given as bar, beat and offset in the beat (the inverse of
    /// [`beat_of`](Self::beat_of)).
    ///
    /// # Errors
    /// [`MeterMapError::NoBeats`] in a free bar; [`MeterMapError::BeatOutsideBar`] if the point
    /// does not fall inside the bar (e.g. beat 0 of a pickup, or a negative offset); arithmetic
    /// overflow.
    ///
    /// # Complexity
    /// O(log n) for the segment, then O(1) (at most 16 groups).
    pub fn beat_position(
        &self,
        bar: BarIndex,
        beat: BeatPosition,
    ) -> Result<Position, MeterMapError> {
        let segment = self.segment_for_bar(bar)?;
        let pattern = segment.beats.as_ref().ok_or(MeterMapError::NoBeats)?;
        if beat.offset.is_negative() {
            return Err(MeterMapError::BeatOutsideBar);
        }
        let from_virtual_start = pattern.beat_start(beat.beat)?.checked_add(beat.offset)?;
        let offset = from_virtual_start.checked_sub(segment.beat_shift)?;
        if offset.is_negative() || offset >= segment.bar_length {
            return Err(MeterMapError::BeatOutsideBar);
        }
        Ok(self.bar_start(bar)?.checked_add(offset)?)
    }

    /// The length of beat `beat` (0-based, as [`beat_of`](Self::beat_of) numbers it) in `bar`;
    /// `None` in a free bar, which has no beats (SCALETTA F2.21c2b2a).
    ///
    /// # Why
    /// A screen reader tells where an event stands as a beat and a fraction of it ("beat 2 and
    /// 1/2", ADR-0065): [`beat_of`](Self::beat_of) gives the offset inside the beat, and this is
    /// what the offset is a fraction of. The beats of an additive meter differ (3+2+2/8: a dotted
    /// quarter, then two quarters), so the length depends on the beat, not only on the meter.
    ///
    /// The beat is counted like [`beat_of`](Self::beat_of)'s: past the last beat of the pattern (a
    /// bar longer than its meter) the pattern starts again, so any `beat` has a length; whether
    /// it falls inside the bar is not checked (the caller asks about a beat it got from
    /// `beat_of`).
    ///
    /// # Errors
    /// Arithmetic overflow only, for a beat number far beyond any bar.
    ///
    /// # Complexity
    /// O(log n) for the segment, then O(1) for a uniform pattern and O(g) for a grouped one
    /// (g ≤ 16 groups).
    pub fn beat_length(&self, bar: BarIndex, beat: u32) -> Result<Option<Duration>, MeterMapError> {
        let segment = self.segment_for_bar(bar)?;
        let Some(pattern) = &segment.beats else {
            return Ok(None);
        };
        // The distance between this beat's start and the next one's: exact for both kinds of
        // pattern, and the grouped one restarts its groups after each pass as `locate` does.
        let next = beat.checked_add(1).ok_or(MeterMapError::IndexOutOfRange)?;
        let length = pattern
            .beat_start(next)?
            .checked_sub(pattern.beat_start(beat)?)?;
        Ok(Some(length))
    }

    /// The beats that **start** inside `bar`, as a range of 0-based beat numbers; `None` for a
    /// free bar. For the metronome (F3) and the counters of the interface.
    ///
    /// A pickup of a quarter in 4/4 gives `3..4`; a 5/4 bar in 4/4 (aligned at the start) gives
    /// `0..5`; a pickup of an eighth in 4/4 gives an empty range, because the only beat it touches
    /// started before it.
    ///
    /// # Errors
    /// Arithmetic overflow only.
    ///
    /// # Complexity
    /// O(log n), then O(1).
    pub fn beat_range(&self, bar: BarIndex) -> Result<Option<Range<u32>>, MeterMapError> {
        let segment = self.segment_for_bar(bar)?;
        let Some(pattern) = &segment.beats else {
            return Ok(None);
        };
        // The beat containing the bar's start: if the start is exactly on it, it counts;
        // otherwise the first beat starting inside the bar is the next one.
        let (first, offset) = pattern.locate(segment.beat_shift)?;
        let first = if offset.is_zero() {
            first
        } else {
            first.checked_add(1).ok_or(MeterMapError::IndexOutOfRange)?
        };
        // Likewise at the end: the beat containing the bar's end point is excluded if the end
        // falls exactly on its start, included otherwise (it starts inside the bar).
        let end_point = segment.beat_shift.checked_add(segment.bar_length)?;
        let (last, offset) = pattern.locate(end_point)?;
        let end = if offset.is_zero() {
            last
        } else {
            last.checked_add(1).ok_or(MeterMapError::IndexOutOfRange)?
        };
        Ok(Some(first..end.max(first)))
    }

    /// The number shown for `bar`, or `None` if it is uncounted (ADR-0018 §5).
    ///
    /// By default bar 0 is numbered 0 if it is a counted `AlignEnd` pickup, otherwise 1 (so the first
    /// full bar after a pickup is 1 whether the pickup is counted or not, F2.22b3); every bar adds
    /// one; uncounted bars (free cadenzas in editions that do not number them) have no number and
    /// do not advance the count; a restart sets the number of its bar (or of the first counted bar
    /// from there, if the restart bar itself is uncounted). Free bars are counted by default
    /// (owner's choice).
    ///
    /// # Errors
    /// [`MeterMapError::IndexOutOfRange`] if the number would exceed `u32::MAX`.
    ///
    /// # Complexity
    /// O(log n): one binary search for the restart, two for the uncounted bars.
    pub fn display_number(&self, bar: BarIndex) -> Result<Option<u32>, MeterMapError> {
        let uncounted = &self.sources.uncounted;
        if uncounted.binary_search(&bar).is_ok() {
            return Ok(None);
        }
        // The last restart at or before `bar`, or the default start at bar 0.
        let restarts = &self.sources.restarts;
        let after = restarts.partition_point(|(k, _)| *k <= bar);
        let (from, number) =
            if let Some(&(k, n)) = after.checked_sub(1).and_then(|i| restarts.get(i)) {
                (k, n)
            } else {
                // No restart before `bar`: bar 0 is numbered 0 if it is a pickup, else 1. A pickup
                // that is not counted has no number, and leaves 1 to the first bar that has one.
                let counted = uncounted.binary_search(&BarIndex::FIRST).is_err();
                let pickup = counted
                    && matches!(
                        find(&self.sources.irregular_bars, BarIndex::FIRST),
                        Some(IrregularBar {
                            kind: BarKind::AlignEnd,
                            ..
                        })
                    );
                (BarIndex::FIRST, u32::from(!pickup))
            };
        // Uncounted bars in `from..bar` do not advance the count.
        let skipped = uncounted
            .partition_point(|k| *k < bar)
            .saturating_sub(uncounted.partition_point(|k| *k < from));
        let skipped = u32::try_from(skipped).map_err(|_| MeterMapError::IndexOutOfRange)?;
        let advanced = bar
            .0
            .checked_sub(from.0)
            .and_then(|d| d.checked_sub(skipped))
            .ok_or(MeterMapError::IndexOutOfRange)?;
        number
            .checked_add(advanced)
            .map(Some)
            .ok_or(MeterMapError::IndexOutOfRange)
    }
}
