// SPDX-License-Identifier: GPL-3.0-or-later

//! Dynamics and hairpins from the window (SCALETTA F2.22f1, ADR-0066 precisions AB1–AB6): what a
//! text typed by the user means, where a sign goes for a selection, and the commands that put it
//! there.
//!
//! # One sign per instrument
//! A sign added here speaks to the **whole instrument** (AB3): a selection on both staves of a
//! piano gives one sign, written on the upper of the two, which the engraver draws between them
//! (ADR-0056 R53). A sign for one voice only exists in the model and in files, not yet here.
//!
//! # No new command
//! Everything is planned with the commands on marks ([`Command::AddMark`],
//! [`Command::ChangeMark`]), to run in **one transaction**: one undo step, nothing new in the file.

use std::num::NonZeroU64;

use orchestra_core_time::{BarIndex, Duration};

use crate::command::Command;
use crate::document::{Document, DocumentError};
use crate::dynamic::{
    Dynamic, DynamicLevel, DynamicMark, DynamicPlacement, DynamicScope, Hairpin, HairpinShape,
    OtherDynamic,
};
use crate::edit::ObjectRef;
use crate::id::{DynamicId, HairpinId, InstrumentId, StaffId};
use crate::mark_command::MarkSpec;
use crate::marks::ScorePoint;
use crate::selection::{Selected, Selection};

/// The named signs with the letters the user types for them, which are the letters drawn.
///
/// Soft to loud, then the accents. A linear search over two dozen short strings, once per typed
/// dynamic: a map would cost more to build than it saves.
const NAMED: [(&str, DynamicMark); 25] = [
    ("pppppp", DynamicMark::Level(DynamicLevel::Pppppp)),
    ("ppppp", DynamicMark::Level(DynamicLevel::Ppppp)),
    ("pppp", DynamicMark::Level(DynamicLevel::Pppp)),
    ("ppp", DynamicMark::Level(DynamicLevel::Ppp)),
    ("pp", DynamicMark::Level(DynamicLevel::Pp)),
    ("p", DynamicMark::Level(DynamicLevel::P)),
    ("mp", DynamicMark::Level(DynamicLevel::Mp)),
    ("mf", DynamicMark::Level(DynamicLevel::Mf)),
    ("f", DynamicMark::Level(DynamicLevel::F)),
    ("ff", DynamicMark::Level(DynamicLevel::Ff)),
    ("fff", DynamicMark::Level(DynamicLevel::Fff)),
    ("ffff", DynamicMark::Level(DynamicLevel::Ffff)),
    ("fffff", DynamicMark::Level(DynamicLevel::Fffff)),
    ("ffffff", DynamicMark::Level(DynamicLevel::Ffffff)),
    ("sf", DynamicMark::Sf),
    ("sfz", DynamicMark::Sfz),
    ("sffz", DynamicMark::Sffz),
    ("fz", DynamicMark::Fz),
    ("rf", DynamicMark::Rf),
    ("rfz", DynamicMark::Rfz),
    ("fp", DynamicMark::Fp),
    ("sfp", DynamicMark::Sfp),
    ("sfpp", DynamicMark::Sfpp),
    ("pf", DynamicMark::Pf),
    ("n", DynamicMark::Niente),
];

impl DynamicMark {
    /// The sign a typed text means (precision AB1): a named one (`mf`, `sfz`…), whatever the case
    /// and the spaces around it, or else the text itself as a free dynamic ("più f"), without a
    /// level: playback then keeps the level in force (ADR-0024 §8).
    ///
    /// # Errors
    /// [`DocumentError::EmptyText`] for an empty text or one of white space only.
    ///
    /// # Complexity
    /// O(length of `text`); a free text is copied.
    pub fn from_text(text: &str) -> Result<Self, DocumentError> {
        let text = text.trim();
        if let Some((_, mark)) = NAMED
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(text))
        {
            return Ok(mark.clone());
        }
        OtherDynamic::new(text, None).map(Self::Other)
    }

    /// The text of the sign, as the user would type it: the reverse of [`DynamicMark::from_text`]
    /// (but for the playback level of a free text, which no text shows). O(named signs).
    #[must_use]
    pub fn text(&self) -> &str {
        if let Self::Other(other) = self {
            return other.text();
        }
        // Every other sign is in the table (tested): the empty text is never answered.
        NAMED
            .iter()
            .find(|(_, mark)| mark == self)
            .map_or("", |(name, _)| name)
    }
}

impl Selection {
    /// The dynamic a new one would replace first (precision AB4): the first selected one, else the
    /// one at the start of the selected music, if there is one. The window's dialog opens on it.
    ///
    /// # Errors
    /// As [`dynamic_commands`].
    ///
    /// # Complexity
    /// As [`dynamic_commands`].
    pub fn dynamic<'a>(&self, doc: &'a Document) -> Result<Option<&'a Dynamic>, DocumentError> {
        if let Some((_, dynamic)) = selected_dynamics(doc, self).next() {
            return Ok(Some(dynamic));
        }
        let spans = spans(doc, self)?;
        Ok(spans.iter().find_map(|span| dynamic_at(doc, span)))
    }

    /// Whether a dynamic is selected (then another one may replace it, precision AB4). O(selected
    /// objects × dynamics).
    #[must_use]
    pub fn has_dynamic(&self, doc: &Document) -> bool {
        selected_dynamics(doc, self).next().is_some()
    }

    /// Whether a hairpin is selected (then it may take another shape). O(selected objects ×
    /// hairpins).
    #[must_use]
    pub fn has_hairpin(&self, doc: &Document) -> bool {
        selected_hairpins(doc, self).next().is_some()
    }
}

/// The dynamics among the selected objects, with their instruments, in the selection's order.
/// O(selected objects × dynamics).
fn selected_dynamics<'a>(
    doc: &'a Document,
    selection: &Selection,
) -> impl Iterator<Item = (InstrumentId, &'a Dynamic)> {
    raw_objects(selection).filter_map(|raw| {
        let id = DynamicId::from_counter(raw);
        doc.instruments().find_map(|instrument| {
            let dynamic = instrument.dynamics().iter().find(|d| d.id() == id)?;
            Some((instrument.id(), dynamic))
        })
    })
}

/// The hairpins among the selected objects, as [`selected_dynamics`].
fn selected_hairpins<'a>(
    doc: &'a Document,
    selection: &Selection,
) -> impl Iterator<Item = (InstrumentId, &'a Hairpin)> {
    raw_objects(selection).filter_map(|raw| {
        let id = HairpinId::from_counter(raw);
        doc.instruments().find_map(|instrument| {
            let hairpin = instrument.hairpins().iter().find(|h| h.id() == id)?;
            Some((instrument.id(), hairpin))
        })
    })
}

/// The raw IDs of the selected objects that are neither notes nor events.
fn raw_objects(selection: &Selection) -> impl Iterator<Item = NonZeroU64> {
    selection
        .objects()
        .iter()
        .filter_map(|object| match object {
            Selected::Object(raw) => Some(*raw),
            Selected::Note(_) | Selected::Event(_) | Selected::Meter(_) => None,
        })
}

/// The dynamic for the whole instrument at the start of `span`, if there is one: the model allows
/// at most one there. O(dynamics of the instrument).
fn dynamic_at<'a>(doc: &'a Document, span: &Span) -> Option<&'a Dynamic> {
    let instrument = doc.instruments().find(|i| i.id() == span.instrument)?;
    instrument
        .dynamics()
        .iter()
        .find(|d| d.at() == span.start && d.placement().scope == DynamicScope::Instrument)
}

/// The part of a selection that belongs to one instrument: where a sign over it starts and ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    /// The instrument.
    instrument: InstrumentId,
    /// The uppermost of its staves touched, where the sign is written.
    staff: StaffId,
    /// The start of the first selected event, or of the range.
    start: ScorePoint,
    /// The end (exclusive) of the last one, or of the range.
    end: ScorePoint,
}

/// The spans of `selection`, one per instrument, in the order met. Built on
/// [`Selection::ottava_spans`], which gives one per staff: those of one instrument are joined.
///
/// # Errors
/// The lookups' and the arithmetic's.
///
/// # Complexity
/// That of `ottava_spans`, plus O(staves touched × staves of their instruments).
fn spans(doc: &Document, selection: &Selection) -> Result<Vec<Span>, DocumentError> {
    let mut spans: Vec<Span> = Vec::new();
    for (staff, start, end) in selection.ottava_spans(doc)? {
        let (owner, _) = doc.staff(staff).ok_or(DocumentError::UnknownStaff(staff))?;
        let Some(span) = spans.iter_mut().find(|s| s.instrument == owner.id()) else {
            spans.push(Span {
                instrument: owner.id(),
                staff,
                start,
                end,
            });
            continue;
        };
        if key(doc, start)? < key(doc, span.start)? {
            span.start = start;
        }
        if key(doc, end)? > key(doc, span.end)? {
            span.end = end;
        }
        // The instrument's staves are kept from top to bottom: the first of the two found is the
        // upper one.
        if let Some(upper) = owner
            .staves()
            .iter()
            .map(crate::Staff::id)
            .find(|&id| id == staff || id == span.staff)
        {
            span.staff = upper;
        }
    }
    Ok(spans)
}

/// The commands that put the dynamic `mark` on `selection` (precisions AB2–AB4), for one
/// transaction:
/// - every **selected dynamic** says `mark` from now on, in its own place;
/// - on selected music, a sign for each instrument at the start of its first selected event (or of
///   the range); one already there for the whole instrument is **replaced**, keeping its identity.
///
/// Signs that say `mark` already are left alone, so an empty list means nothing to change (or a
/// selection without music).
///
/// # Errors
/// The lookups' and the arithmetic's.
///
/// # Complexity
/// O(selected objects × staves touched + dynamics of the instruments touched).
pub fn dynamic_commands(
    doc: &Document,
    selection: &Selection,
    mark: &DynamicMark,
) -> Result<Vec<Command>, DocumentError> {
    let mut commands = Vec::new();
    for (instrument, dynamic) in selected_dynamics(doc, selection) {
        commands.extend(replaced(instrument, dynamic, mark));
    }
    for span in spans(doc, selection)? {
        if let Some(dynamic) = dynamic_at(doc, &span) {
            // Its own command already, if the sign is selected together with its note.
            let command = replaced(span.instrument, dynamic, mark);
            if command.as_ref().is_some_and(|c| !commands.contains(c)) {
                commands.extend(command);
            }
        } else {
            commands.push(Command::AddMark(MarkSpec::Dynamic {
                instrument: span.instrument,
                at: span.start,
                placement: DynamicPlacement::instrument(span.staff),
                mark: mark.clone(),
            }));
        }
    }
    Ok(commands)
}

/// The command that makes `dynamic` say `mark`; `None` if it does already. O(1).
fn replaced(instrument: InstrumentId, dynamic: &Dynamic, mark: &DynamicMark) -> Option<Command> {
    (dynamic.mark() != mark).then(|| Command::ChangeMark {
        mark: ObjectRef::Dynamic(dynamic.id()),
        to: MarkSpec::Dynamic {
            instrument,
            at: dynamic.at(),
            placement: dynamic.placement(),
            mark: mark.clone(),
        },
    })
}

/// The commands that put a hairpin of `shape` on `selection` (precisions AB5, AB6), for one
/// transaction:
/// - every **selected hairpin** takes `shape` from now on, in its own place;
/// - on selected music, a hairpin for each instrument from the start of the first selected event
///   to the end of the last one, which is where the next event starts: a single note gives a
///   hairpin up to the next one.
///
/// A hairpin over another of the same instrument is refused when the commands run
/// ([`Violation::HairpinOverlap`](crate::Violation::HairpinOverlap)); nothing is replaced. An empty
/// list means nothing to change (or a selection without music).
///
/// # Errors
/// The lookups' and the arithmetic's.
///
/// # Complexity
/// As [`dynamic_commands`], for hairpins.
pub fn hairpin_commands(
    doc: &Document,
    selection: &Selection,
    shape: HairpinShape,
) -> Result<Vec<Command>, DocumentError> {
    let mut commands = Vec::new();
    for (instrument, hairpin) in selected_hairpins(doc, selection) {
        if hairpin.shape() != shape {
            commands.push(Command::ChangeMark {
                mark: ObjectRef::Hairpin(hairpin.id()),
                to: reshaped(instrument, hairpin, shape),
            });
        }
    }
    for span in spans(doc, selection)? {
        commands.push(Command::AddMark(MarkSpec::Hairpin {
            instrument: span.instrument,
            start: span.start,
            end: at_barline(doc, span.end)?,
            placement: DynamicPlacement::instrument(span.staff),
            shape,
        }));
    }
    Ok(commands)
}

/// `end` written as the start of the next bar when it is exactly the closing barline of its own:
/// the form ADR-0024 §8 gives to a hairpin that stops at a barline. The two points are the same
/// moment, but only this one **touches** a dynamic on the first beat of the next bar, so that the
/// engraver sets the two on one line (ADR-0056 R35). At the end of the score there is no next bar
/// and the point stays. O(log m) for m meter changes.
///
/// # Errors
/// The lookups'.
fn at_barline(doc: &Document, end: ScorePoint) -> Result<ScorePoint, DocumentError> {
    let bar = doc.bar_index(end.bar)?;
    if end.offset != doc.meter_map().bar_length(bar)? {
        return Ok(end);
    }
    let next = doc.bars().id_at(BarIndex::new(bar.get().saturating_add(1)));
    Ok(next.map_or(end, ScorePoint::start_of))
}

/// `hairpin` of `instrument` as it is, but of `shape`. O(1).
const fn reshaped(instrument: InstrumentId, hairpin: &Hairpin, shape: HairpinShape) -> MarkSpec {
    MarkSpec::Hairpin {
        instrument,
        start: hairpin.start(),
        end: hairpin.end(),
        placement: hairpin.placement(),
        shape,
    }
}

/// The sorting key of `point`: its bar, then its offset, the order of the lists of marks (an offset
/// may lie past the end of an overfull bar, so points are never compared as absolute positions).
/// O(1) average.
///
/// # Errors
/// [`DocumentError::UnknownBar`].
fn key(doc: &Document, point: ScorePoint) -> Result<(BarIndex, Duration), DocumentError> {
    Ok((doc.bar_index(point.bar)?, point.offset))
}
