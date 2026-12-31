// SPDX-License-Identifier: GPL-3.0-or-later

//! # The bar numbers, at the start of the systems (F2.22b3, ADR-0066 precision AH13)
//!
//! Each system shows the number of its first bar, above the first staff at its left end, as scores
//! do for a rehearsal (Gould, *Behind Bars*; Dorico's and MuseScore's default).
//!
//! ## Rules
//! - The number is the document's ([`Document::bar_label`]): uncounted bars, restarts and the voltas'
//!   letters ("8a") are followed. A bar without a number shows none, and neither does its system.
//! - The **first** system shows none, because everybody knows where a score starts, unless the
//!   numbering is told to start there with a number of its own.
//! - It stands clear of whatever is drawn above the staff there: the clef, an ottava's line, a high
//!   note.
//!
//! ## The face
//! The italic of the score's words ([`crate::text`]), a character at a time: a digit is shaped once
//! and then found again, while whole numbers would fill the shaper's memory, one for each system.
//!
//! ## Cost
//! O(items of the first bar on the first staff) for each system placed. When bars are put in or
//! deleted the numbers after them change and nothing else does: the page view writes those again on
//! the systems it keeps ([`redraw`]), without placing them.

use orchestra_core_model::{BarId, BarLabel, Document};
use orchestra_core_time::BarIndex;

use crate::item::Item;
use crate::line::PlacedRow;
use crate::text::{TEXT_ASCENT, TEXT_DESCENT, TEXT_EM, Words};

/// The space between a number and what is under it, staff spaces. Provisional, tuned by eye.
pub const NUMBER_GAP: f32 = 0.3;

/// The highest ink of a number over a treble clef and nothing else, staff spaces from the staff's top
/// line: what a system waiting to be placed is supposed to need. The clef reaches about 1.7 above.
pub(crate) const USUAL_TOP: f32 = -(1.7 + NUMBER_GAP + (TEXT_ASCENT + TEXT_DESCENT) * TEXT_EM);

/// The number shown by the system that starts with `bar`, the bar `first` of the score; `None` when it
/// shows none (see the module documentation). O(log m), as [`Document::bar_label`].
#[must_use]
pub fn of_system(doc: &Document, first: usize, bar: BarId) -> Option<BarLabel> {
    let restarts = doc.meter_map().numbering_restarts();
    if first == 0
        && restarts
            .first()
            .is_none_or(|(at, _)| *at != BarIndex::FIRST)
    {
        return None;
    }
    doc.bar_label(bar).ok().flatten()
}

/// The characters of `label`: "8", or "8a" in a volta numbered with letters.
fn characters(label: BarLabel) -> String {
    match label.letter() {
        Some(letter) => format!("{}{letter}", label.number),
        None => label.number.to_string(),
    }
}

/// Draws `label` above the first staff of `row`, at its left end, after everything else of the row.
/// Answers the y of its highest ink, staff spaces from the staff's top line. Nothing for a row
/// without bars or staves. O(items of the first bar on the first staff).
pub fn draw(label: BarLabel, row: &mut PlacedRow, words: &mut Words) -> Option<f32> {
    let items = row.bars.first_mut()?.staff_mut(0)?;
    let mut glyphs = Vec::with_capacity(4);
    let mut width = 0.0_f32;
    for c in characters(label).chars() {
        let mut buffer = [0; 4];
        for glyph in words.shape(c.encode_utf8(&mut buffer)) {
            glyphs.push((glyph.id, width + glyph.x, glyph.advance));
        }
        width = glyphs.last().map_or(width, |(_, x, advance)| x + advance);
    }
    // Everything over the number's width: never lower than the staff's own top line.
    let under = items
        .iter()
        .map(Item::bounds)
        .filter(|(left, _, right, _)| *left < width && *right > 0.0)
        .map(|(_, top, ..)| top)
        .fold(0.0, f32::min);
    let baseline = under - NUMBER_GAP - TEXT_DESCENT * TEXT_EM;
    items.extend(
        glyphs
            .into_iter()
            .map(|(id, x, advance)| Item::text_glyph(id, x, baseline, advance, None)),
    );
    Some(baseline - TEXT_ASCENT * TEXT_EM)
}

/// Draws `new` where [`draw`] drew `old`, on a row not touched since. Answers as [`draw`].
pub(crate) fn redraw(
    old: Option<BarLabel>,
    new: Option<BarLabel>,
    row: &mut PlacedRow,
    words: &mut Words,
) -> Option<f32> {
    if let Some(old) = old
        && let Some(items) = row.bars.first_mut().and_then(|bar| bar.staff_mut(0))
    {
        // The number is the last thing drawn: one glyph for each character.
        items.truncate(items.len().saturating_sub(characters(old).len()));
    }
    draw(new?, row, words)
}
