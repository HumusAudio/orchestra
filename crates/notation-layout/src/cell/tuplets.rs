// SPDX-License-Identifier: GPL-3.0-or-later

//! # Tuplet groups found by the cell (step F2.19a2)
//!
//! A tuplet's number and bracket span several columns, so, like a beam, they are drawn where the
//! columns' x are final: in the row (S4, `crate::tuplet`). The cell (S1) only finds each tuplet's
//! members on its staff in its bar and decides what does not depend on x: which notes it spans,
//! which side it goes on, whether its bracket is shown, how deep it is nested.
//!
//! ## The rules (owner's choices, ADR-0056 precision "Tuplets")
//! - **Side**: the side most of its chords' stems point to (Gould, LilyPond); above when they are
//!   as many, or when the tuplet holds only rests.
//! - **Bracket**: `Shown` always, `Hidden` never; `Auto` hides it when one beam joins exactly the
//!   tuplet's notes (the beam already shows the group) and shows it otherwise (rests, several
//!   beams, notes beamed with others).
//! - **Across a barline** (ADR-0024 X2): a tuplet with members in the bar before or after records
//!   it (`continues_before`, `continues_after`); the row joins its parts into one bracket with one
//!   number (F2.19b2), open at a row's end.
//! - **Nesting**: each tuplet of an event's chain (innermost to outermost) is a group; its depth is
//!   the number of tuplets around it, so the row places the inner ones first, nearer the notes.
//!
//! ## Cost
//! O(e × d + t × e) for e events, tuplet depth d (at most `MAX_TUPLET_DEPTH`) and t tuplets in
//! the cell: a handful. Nothing is allocated for a cell without tuplets.

use std::num::NonZeroU64;

use orchestra_core_model::{Instrument, TupletBracket, TupletId, Voice};
use orchestra_core_time::BarIndex;

use super::{Across, Gathered, TupletGroup, item_index};

/// One tuplet being collected: its ID, depth and members (indices into the cell's events).
struct Collecting {
    /// The tuplet.
    id: TupletId,
    /// How many tuplets contain it.
    depth: u8,
    /// Its members on this staff in this bar, in event order.
    members: Vec<usize>,
}

/// The chain of tuplets around a tuplet, innermost first, at most `MAX_TUPLET_DEPTH` long (the
/// model bounds it); a broken link ends the chain.
fn chain(voice: &Voice, innermost: TupletId) -> Vec<TupletId> {
    let mut out = vec![innermost];
    let mut next = voice.tuplet(innermost).and_then(|t| t.parent());
    while let Some(id) = next {
        if out.len() > orchestra_core_model::MAX_TUPLET_DEPTH {
            break;
        }
        out.push(id);
        next = voice.tuplet(id).and_then(|t| t.parent());
    }
    out
}

/// Whether `voice` has an event of tuplet `id` (directly or nested) in the bar at `index`.
fn has_member_in(voice: &Voice, id: TupletId, index: Option<BarIndex>) -> bool {
    let Some(index) = index else {
        return false;
    };
    voice.events_at(index).iter().any(|placed| {
        placed
            .event()
            .tuplet()
            .is_some_and(|inner| chain(voice, inner).contains(&id))
    })
}

/// What the cell knows about its events when it looks for tuplets.
pub(super) struct Engraved<'a> {
    /// The events of the cell.
    pub events: &'a [Gathered],
    /// Each event's first item (its lowest notehead or its rest), if it drew one.
    pub anchors: &'a [Option<usize>],
    /// Each event's stem direction.
    pub up: &'a [bool],
    /// Each event's beam group (groups of two or more), if any.
    pub group_of: &'a [Option<usize>],
    /// The beam groups' members.
    pub groups: &'a [Vec<usize>],
}

/// The tuplet groups of the cell's events (see the module docs), outermost first.
pub(super) fn groups(
    instrument: &Instrument,
    bar: BarIndex,
    bars: usize,
    cell: &Engraved<'_>,
) -> Vec<TupletGroup> {
    let mut collecting: Vec<Collecting> = Vec::new();
    for (i, e) in cell.events.iter().enumerate() {
        let (Some(innermost), Some(voice)) = (e.tuplet, instrument.voices().get(e.voice)) else {
            continue;
        };
        let ids = chain(voice, innermost);
        let len = ids.len();
        for (k, id) in ids.into_iter().enumerate() {
            // Innermost first: the outermost (last) has depth 0.
            let depth = u8::try_from(len - 1 - k).unwrap_or(u8::MAX);
            match collecting.iter_mut().find(|c| c.id == id) {
                Some(c) => c.members.push(i),
                None => collecting.push(Collecting {
                    id,
                    depth,
                    members: vec![i],
                }),
            }
        }
    }
    collecting.sort_by_key(|c| c.depth);
    let before = bar.get().checked_sub(1).map(BarIndex::new);
    let after = bar
        .get()
        .checked_add(1)
        .filter(|&b| usize::try_from(b).is_ok_and(|b| b < bars))
        .map(BarIndex::new);
    collecting
        .into_iter()
        .filter_map(|c| group(instrument, cell, &c, before, after))
        .collect()
}

/// The group of one collected tuplet, or `None` if its notes drew nothing to anchor it.
fn group(
    instrument: &Instrument,
    cell: &Engraved<'_>,
    c: &Collecting,
    before: Option<BarIndex>,
    after: Option<BarIndex>,
) -> Option<TupletGroup> {
    let first_event = *c.members.first()?;
    let last_event = *c.members.last()?;
    let first = cell.anchors.get(first_event).copied().flatten()?;
    let last = cell.anchors.get(last_event).copied().flatten()?;
    let voice = instrument
        .voices()
        .get(cell.events.get(first_event)?.voice)?;
    let tuplet = voice.tuplet(c.id)?;
    // The side: the stems of its chords, by majority; above on a tie or without chords.
    let (ups, downs) = c
        .members
        .iter()
        .filter(|&&i| cell.events.get(i).is_some_and(|e| !e.notes.is_empty()))
        .fold((0usize, 0usize), |(u, d), &i| {
            if cell.up.get(i).copied().unwrap_or(true) {
                (u + 1, d)
            } else {
                (u, d + 1)
            }
        });
    let up = ups >= downs;
    let continues_before = has_member_in(voice, c.id, before);
    let continues_after = has_member_in(voice, c.id, after);
    // Across a barline no single beam can join the whole tuplet: `Auto` shows the bracket, which
    // the row draws once over every part (F2.19b2).
    let across = continues_before || continues_after;
    let bracket = match tuplet.display().bracket {
        TupletBracket::Shown => true,
        TupletBracket::Hidden => false,
        TupletBracket::Auto => across || !beamed_exactly(cell, &c.members),
    };
    Some(TupletGroup {
        target: NonZeroU64::new(c.id.get()),
        first: item_index(first),
        last: item_index(last),
        actual: tuplet.actual(),
        normal: tuplet.normal(),
        number: tuplet.display().number,
        bracket,
        up,
        depth: c.depth,
        across: Across {
            before: continues_before,
            after: continues_after,
        },
    })
}

/// Whether one beam group joins exactly `members`: all of them chords of that group, and the group
/// has no other chord.
fn beamed_exactly(cell: &Engraved<'_>, members: &[usize]) -> bool {
    let Some(Some(g)) = members
        .first()
        .map(|&i| cell.group_of.get(i).copied().flatten())
    else {
        return false;
    };
    let all_in = members
        .iter()
        .all(|&i| cell.group_of.get(i).copied().flatten() == Some(g));
    all_in && cell.groups.get(g).is_some_and(|m| m.len() == members.len())
}
