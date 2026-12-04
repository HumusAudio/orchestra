// SPDX-License-Identifier: GPL-3.0-or-later

//! # Primitives: staff, clefs, key and time signatures, barlines (step F2.17b)
//!
//! The pieces every bar is built from that do not depend on rhythm. Each function appends
//! [`Item`]s to a caller's vector, starting at a given x (staff spaces, local coordinates, y = 0 on
//! the top staff line, downwards: see [`crate::item`]), and returns the width it took, so the
//! caller can place the next piece. None of them allocates beyond the caller's vector, and each is
//! O(number of items it draws): at most a few dozen.
//!
//! ## What is deliberately left to later steps
//! - **Spacing between the pieces** (clef → key → time → first note): the caller adds it; the
//!   values belong to the spacing of F2.18. The only gap decided here is the one between the
//!   accidentals of a key signature ([`KEY_SIGNATURE_GAP`]), provisional until F2.18 measures it.
//! - **Which barline a bar gets** (double at a change of key or meter, final at the end): the
//!   model stores no barline styles, only repeats (ADR-0025), so S2 deduces them; here every kind
//!   can be drawn.
//! - **Common time and cut time**: the model has no such meters yet (SCALETTA v1.20).

use std::num::NonZeroU64;

use orchestra_core_model::{Clef, ClefSign, Key, KeySignature, Step};
use orchestra_core_time::{MAX_METER_GROUPS, Meter};

use orchestra_invariant::some_or;

use crate::item::{Item, ItemKind};
use crate::smufl::{ENGRAVING_DEFAULTS, Glyph};

/// The number of lines of a standard staff.
const STAFF_LINES: u8 = 5;

/// The y of the bottom staff line, staff spaces (top line at 0, downwards).
const BOTTOM_LINE: f32 = 4.0;

/// The horizontal gap between two accidentals of a key signature, staff spaces. Provisional:
/// Bravura's accidentals have no side bearings (a sharp's advance equals its ink, 0.996), so some
/// gap is needed; the value is chosen to read clearly at the specimen's size and will be set with
/// the rest of the spacing in F2.18.
pub const KEY_SIGNATURE_GAP: f32 = 0.12;

// =================================================================================================
// Staff
// =================================================================================================

/// Draws a five-line staff from `x`, `length` staff spaces long. Returns `length`.
pub fn staff(out: &mut Vec<Item>, x: f32, length: f32, target: Option<NonZeroU64>) -> f32 {
    for line in 0..STAFF_LINES {
        // Lines at y = 0, 1, 2, 3, 4: one staff space apart, the top one first.
        out.push(Item::line(
            ItemKind::StaffLine,
            x,
            f32::from(line),
            length,
            target,
        ));
    }
    length
}

// =================================================================================================
// Clefs
// =================================================================================================

/// The glyph of a clef: its sign with its octave shift (an 8 or a 15 above or below).
///
/// Bravura has octave versions of the G and F clefs in our list; a C clef with an octave shift
/// (rare: some tenor parts) is drawn as a plain C clef for now, and the percussion clef has no
/// octave. Both are recorded in the documentation as known simplifications.
#[must_use]
pub const fn clef_glyph(clef: Clef) -> Glyph {
    match (clef.sign(), clef.octave()) {
        (ClefSign::G, -2) => Glyph::GClef15mb,
        (ClefSign::G, -1) => Glyph::GClef8vb,
        (ClefSign::G, 1) => Glyph::GClef8va,
        (ClefSign::G, 2) => Glyph::GClef15ma,
        (ClefSign::G, _) => Glyph::GClef,
        (ClefSign::F, -2) => Glyph::FClef15mb,
        (ClefSign::F, -1) => Glyph::FClef8vb,
        (ClefSign::F, 1) => Glyph::FClef8va,
        (ClefSign::F, 2) => Glyph::FClef15ma,
        (ClefSign::F, _) => Glyph::FClef,
        (ClefSign::C, _) => Glyph::CClef,
        (ClefSign::Percussion, _) => Glyph::UnpitchedPercussionClef1,
    }
}

/// The y of a staff line given its number (1 = bottom … 5 = top), staff spaces downwards.
fn line_y(line: u8) -> f32 {
    f32::from(STAFF_LINES) - f32::from(line)
}

/// Draws a clef at `x`: its glyph's SMuFL origin sits on the clef's line (a G clef curls around
/// the G line, an F clef's dots surround the F line, a C clef is centred on the C line); the
/// percussion clef is centred on the middle line whatever line the model says. Returns the
/// clef's width (the right edge of its ink).
pub fn clef(out: &mut Vec<Item>, x: f32, clef: Clef, target: Option<NonZeroU64>) -> f32 {
    let glyph = clef_glyph(clef);
    let y = match clef.sign() {
        ClefSign::Percussion => line_y(3),
        _ => line_y(clef.line()),
    };
    out.push(Item::glyph(glyph, x, y, target));
    glyph.metrics().bbox.ne.x
}

/// The glyph of a clef **change** inside a line (step F2.19a1): SMuFL's smaller change clefs
/// for the plain G, F and C clefs (Gould, *Behind Bars*: a clef that changes inside a line is
/// smaller than the clef at its start). The octave clefs and the percussion clef have no change
/// form in SMuFL: they keep their full size, a known simplification recorded in the docs.
#[must_use]
pub const fn clef_change_glyph(clef: Clef) -> Glyph {
    match (clef.sign(), clef.octave()) {
        (ClefSign::G, 0) => Glyph::GClefChange,
        (ClefSign::F, 0) => Glyph::FClefChange,
        (ClefSign::C, _) => Glyph::CClefChange,
        _ => clef_glyph(clef),
    }
}

/// Draws a clef change at `x`, on the clef's line like [`clef`] (the change glyphs share the full
/// clefs' origin: on the clef's line). Returns the width of its ink.
pub fn clef_change(out: &mut Vec<Item>, x: f32, clef: Clef, target: Option<NonZeroU64>) -> f32 {
    let glyph = clef_change_glyph(clef);
    let y = match clef.sign() {
        ClefSign::Percussion => line_y(3),
        _ => line_y(clef.line()),
    };
    out.push(Item::glyph(glyph, x, y, target));
    glyph.metrics().bbox.ne.x
}

// =================================================================================================
// Key signatures
// =================================================================================================

/// The steps in the order sharps are added to a key signature (order of fifths upwards).
const SHARP_ORDER: [Step; 7] = [
    Step::F,
    Step::C,
    Step::G,
    Step::D,
    Step::A,
    Step::E,
    Step::B,
];

/// The steps in the order flats are added (order of fifths downwards).
const FLAT_ORDER: [Step; 7] = [
    Step::B,
    Step::E,
    Step::A,
    Step::D,
    Step::G,
    Step::C,
    Step::F,
];

/// Staff positions (half staff spaces up from the bottom line: 0 = bottom line, 8 = top line) of
/// the sharps F C G D A E B **in the treble clef**: F5 on the top line, C5, G5 in the space above,
/// D5, A4, E5, B4. The zigzag "down a fourth, up a fifth" that every engraving guide shows.
const SHARPS_HIGH: [i8; 7] = [8, 5, 9, 6, 3, 7, 4];

/// The same zigzag started an octave lower for F and G: the pattern of the **tenor clef**, whose
/// sharps "start on the lower F sharp, and not above the stave", to avoid a ledger line (shifted by
/// the clef below: F3 on line 2, C4, G3, D4, A3, E4, B3).
const SHARPS_LOW: [i8; 7] = [1, 5, 2, 6, 3, 7, 4];

/// Staff positions of the flats B E A D G C F in the treble clef: B4, E5, A4, D5, G4, C5, F4.
const FLATS: [i8; 7] = [4, 7, 3, 6, 2, 5, 1];

/// The lowest and highest staff positions a key signature may use: the space below the staff and
/// the space above it, never a ledger line.
const KEY_WINDOW: (i8, i8) = (-1, 9);

/// The diatonic index (`Pitch::diatonic_index`: 7 × octave + step) of the note on a clef's
/// bottom line: the G clef on line 2 has G4 (32) there, so E4 (30) on line 1; the F clef on
/// line 4 has F3 (24), so G2 (18) on line 1; the C clef on line 3 has C4 (28), so F3 (24) on
/// line 1. The octave shift moves the whole staff by seven steps.
fn bottom_line_index(clef: Clef) -> i64 {
    let (reference, line) = match clef.sign() {
        ClefSign::G => (32, clef.line()),
        ClefSign::F => (24, clef.line()),
        // The percussion clef has no pitch; a key signature is never drawn on it (see
        // `key_signature`), and any value would do.
        ClefSign::C | ClefSign::Percussion => (28, clef.line()),
    };
    reference - 2 * (i64::from(line) - 1) + 7 * i64::from(clef.octave())
}

/// How far the overflow of `pattern + shift` falls outside [`KEY_WINDOW`], in staff positions (0
/// when every accidental fits).
fn overflow(pattern: [i8; 7], shift: i8) -> i8 {
    let (low, high) = KEY_WINDOW;
    pattern
        .iter()
        .map(|p| {
            let p = p + shift;
            (low - p).max(0) + (p - high).max(0)
        })
        .sum()
}

/// The staff position of each step's accidental for this clef: `(sharps, flats)`, indexed like
/// [`SHARP_ORDER`] and [`FLAT_ORDER`].
///
/// # The rule (P5)
/// A clef moves the treble patterns by the number of staff positions between its bottom line and
/// the treble clef's, taken modulo an octave: `shift = (30 − bottom) mod 7`, then tried as is and
/// one octave lower (`shift − 7`). Sharps try the high pattern first, then the low one (the tenor
/// clef's); the first candidate whose accidentals all stay inside [`KEY_WINDOW`] wins, else the one
/// that overflows least. This reproduces the treble, bass, alto and tenor positions of every
/// engraving guide (tested) and gives the rarer clefs (soprano, mezzo-soprano, baritone, French
/// violin, sub-bass) positions without ledger lines, which the specimen shows for checking. It is
/// the approach of LilyPond's key signature engraver: one pattern per accidental kind, placed by
/// the clef, with the tenor clef's sharps as the known exception.
///
/// O(1): at most four candidates of seven positions.
#[must_use]
pub fn key_positions(clef: Clef) -> ([i8; 7], [i8; 7]) {
    // rem_euclid gives 0..7 also for clefs whose bottom line is above the treble one.
    let shift = i8::try_from((30 - bottom_line_index(clef)).rem_euclid(7)).unwrap_or(0);
    // The first candidate that fits; if none does, the one that overflows least (the first of
    // equals). `min_by_key` returns the first minimum, so a fitting candidate (overflow 0) listed
    // earlier always wins over a later one.
    let pick = |candidates: &[(&[i8; 7], i8)]| -> [i8; 7] {
        candidates
            .iter()
            .min_by_key(|(pattern, s)| overflow(**pattern, *s))
            .map_or(SHARPS_HIGH, |(pattern, s)| pattern.map(|p| p + s))
    };
    let sharps = pick(&[
        (&SHARPS_HIGH, shift),
        (&SHARPS_HIGH, shift - 7),
        (&SHARPS_LOW, shift),
        (&SHARPS_LOW, shift - 7),
    ]);
    let flats = pick(&[(&FLATS, shift), (&FLATS, shift - 7)]);
    (sharps, flats)
}

/// One accidental of a key signature, in drawing order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyAccidental {
    /// The step it alters.
    pub step: Step,
    /// Its glyph: sharp, flat, double sharp or double flat.
    pub glyph: Glyph,
    /// Its staff position (half staff spaces up from the bottom line).
    pub position: i8,
}

/// The accidentals of a key signature on a clef, left to right; at most seven (one per step).
///
/// # Keys beyond seven sharps or flats (decisions M6 and P4)
/// The model allows up to ±14 fifths (ADR-0023, theoretical keys from transposition). There is no
/// standard notation for them; we follow LilyPond's default: every step with a single accidental
/// first, in the order of fifths, then the steps with a double accidental, in the same order. G♯
/// major (8 sharps) is C♯ G♯ D♯ A♯ E♯ B♯ F𝄪. A double accidental sits where its single one would.
///
/// Returns the array and how many entries are used (no allocation).
#[must_use]
pub fn key_accidentals(key: Key, clef: Clef) -> ([KeyAccidental; 7], usize) {
    let Key::Traditional(key) = key;
    let fifths = key.fifths();
    let (sharp_positions, flat_positions) = key_positions(clef);
    let (order, positions, single, double, count) = if fifths >= 0 {
        (
            SHARP_ORDER,
            sharp_positions,
            Glyph::AccidentalSharp,
            Glyph::AccidentalDoubleSharp,
            fifths.unsigned_abs(),
        )
    } else {
        (
            FLAT_ORDER,
            flat_positions,
            Glyph::AccidentalFlat,
            Glyph::AccidentalDoubleFlat,
            fifths.unsigned_abs(),
        )
    };
    // Step i of the order (0-based) is altered once when i < count and twice when i + 7 < count.
    let doubles = count.saturating_sub(7);
    let empty = KeyAccidental {
        step: Step::C,
        glyph: single,
        position: 0,
    };
    let doubles = usize::from(doubles);
    let altered = usize::from(count.min(7));
    // Each step of the order with its position and its glyph (step i is altered twice when
    // i < doubles, once when i < altered, not at all otherwise).
    let steps = order.into_iter().zip(positions).enumerate();
    // Singles first (doubles ≤ i < altered), then the doubles (i < doubles), each in the order
    // of fifths: two passes over the seven steps, no index arithmetic.
    let singles = steps
        .clone()
        .filter(|(i, _)| (doubles..altered).contains(i))
        .map(|(_, (step, position))| KeyAccidental {
            step,
            glyph: single,
            position,
        });
    let doubled = steps
        .filter(|(i, _)| *i < doubles)
        .map(|(_, (step, position))| KeyAccidental {
            step,
            glyph: double,
            position,
        });
    let mut out = [empty; 7];
    let mut used = 0;
    for (slot, accidental) in out.iter_mut().zip(singles.chain(doubled)) {
        *slot = accidental;
        used += 1;
    }
    (out, used)
}

/// Draws the key signature of `key` for `clef` at `x`, one accidental after the other with
/// [`KEY_SIGNATURE_GAP`] between them. Nothing on a percussion clef (unpitched staves have no
/// key) and nothing for C major / A minor. Returns the width (0 when nothing is drawn).
pub fn key_signature(
    out: &mut Vec<Item>,
    x: f32,
    key: Key,
    clef: Clef,
    target: Option<NonZeroU64>,
) -> f32 {
    if clef.sign() == ClefSign::Percussion {
        return 0.0;
    }
    let (accidentals, used) = key_accidentals(key, clef);
    let mut cursor = x;
    for (k, accidental) in accidentals.iter().take(used).enumerate() {
        if k > 0 {
            cursor += KEY_SIGNATURE_GAP;
        }
        // Position p is p half spaces above the bottom line: y = 4 − p / 2 (downwards).
        let y = BOTTOM_LINE - f32::from(accidental.position) / 2.0;
        out.push(Item::glyph(accidental.glyph, cursor, y, target));
        cursor += accidental.glyph.metrics().advance;
    }
    cursor - x
}

/// Whether a key signature shows no accidental (C major or A minor, or no signature at all).
fn shows_nothing(key: KeySignature) -> bool {
    match key {
        KeySignature::Key(Key::Traditional(key)) => key.fifths() == 0,
        KeySignature::NoSignature => true,
    }
}

/// Draws a **change** of key signature at `x`, from `old` to `new` (step F2.19a1, owner's choice):
/// the new signature, preceded by naturals cancelling the old one **only when the new one shows
/// no accidental** (modern practice, Gould *Behind Bars*: a change to C major or A minor must say
/// so; any other new signature replaces the old one by itself). The naturals stand where the old
/// signature's accidentals stood, in the same order. Nothing on a percussion clef. Returns the
/// width (0 when nothing is drawn).
pub fn key_change(
    out: &mut Vec<Item>,
    x: f32,
    old: KeySignature,
    new: KeySignature,
    clef: Clef,
    target: Option<NonZeroU64>,
) -> f32 {
    if clef.sign() == ClefSign::Percussion {
        return 0.0;
    }
    match (old, new) {
        (KeySignature::Key(old), _) if shows_nothing(new) => {
            // The old signature's accidentals, each replaced by a natural at its place.
            let (accidentals, used) = key_accidentals(old, clef);
            let mut cursor = x;
            for (k, accidental) in accidentals.iter().take(used).enumerate() {
                if k > 0 {
                    cursor += KEY_SIGNATURE_GAP;
                }
                let y = BOTTOM_LINE - f32::from(accidental.position) / 2.0;
                out.push(Item::glyph(Glyph::AccidentalNatural, cursor, y, target));
                cursor += Glyph::AccidentalNatural.metrics().advance;
            }
            cursor - x
        }
        (_, KeySignature::Key(new)) => key_signature(out, x, new, clef, target),
        (_, KeySignature::NoSignature) => 0.0,
    }
}

// =================================================================================================
// Time signatures
// =================================================================================================

/// The time signature glyph of a decimal digit (0–9).
const fn digit_glyph(digit: u16) -> Glyph {
    match digit {
        0 => Glyph::TimeSig0,
        1 => Glyph::TimeSig1,
        2 => Glyph::TimeSig2,
        3 => Glyph::TimeSig3,
        4 => Glyph::TimeSig4,
        5 => Glyph::TimeSig5,
        6 => Glyph::TimeSig6,
        7 => Glyph::TimeSig7,
        8 => Glyph::TimeSig8,
        _ => Glyph::TimeSig9,
    }
}

/// The digits of `n`, most significant first, into `buffer`; returns how many (1–5: a `u16`).
fn digits(n: u16, buffer: &mut [u16; 5]) -> usize {
    // How many digits: 1 for 0–9, 2 for 10–99, … (`checked_ilog10` is `None` only for 0).
    let count = n.checked_ilog10().map_or(1, |l| l as usize + 1);
    // Fill the first `count` slots from the right: the last one gets the units.
    let mut rest = n;
    for slot in buffer.iter_mut().take(count).rev() {
        *slot = rest % 10;
        rest /= 10;
    }
    count
}

/// One row of a time signature: the glyphs left to right and their total advance. 64 slots hold
/// eight groups of five digits with their plus signs (8 × 5 + 7 = 47); a longer row is cut, which
/// no valid meter reaches.
fn row(numbers: &[u16], glyphs: &mut [Glyph; 64]) -> (usize, f32) {
    let mut used = 0;
    let mut width = 0.0;
    let mut push = |g: Glyph, used: &mut usize, width: &mut f32| {
        if let Some(slot) = glyphs.get_mut(*used) {
            *slot = g;
            *used += 1;
            *width += g.metrics().advance;
        }
    };
    for (k, &n) in numbers.iter().enumerate() {
        if k > 0 {
            push(Glyph::TimeSigPlus, &mut used, &mut width);
        }
        let mut buffer = [0u16; 5];
        let count = digits(n, &mut buffer);
        for &d in buffer.iter().take(count) {
            push(digit_glyph(d), &mut used, &mut width);
        }
    }
    (used, width)
}

/// Draws the time signature of `meter` at `x`: the numerator above the middle line (its digits
/// centred on y = 1, the second line), the denominator below (centred on y = 3). An additive
/// meter writes its groups joined by plus signs (3+2+2 over 8, P6). Both rows are centred on the
/// wider one. Returns the width.
///
/// SMuFL's time signature digits are two staff spaces tall and centred on their origin, so placing
/// the origin on a line centres the digit on it.
pub fn time_signature(
    out: &mut Vec<Item>,
    x: f32,
    meter: &Meter,
    target: Option<NonZeroU64>,
) -> f32 {
    let mut top = [Glyph::TimeSig0; 64];
    let mut bottom = [Glyph::TimeSig0; 64];
    // An additive meter (several groups) shows each group; otherwise the single numerator. The
    // groups are copied into a fixed array (a meter has at most MAX_METER_GROUPS of them), so
    // drawing a time signature never allocates.
    let mut groups = [0u16; MAX_METER_GROUPS];
    let mut count = 0;
    for (slot, g) in groups.iter_mut().zip(meter.groups()) {
        *slot = u16::from(*g);
        count += 1;
    }
    // `count` ≤ MAX_METER_GROUPS by construction (the zip above stops at the array's end).
    let numerator = some_or(groups.get(..count), &[]);
    let (top_used, top_width) = row(numerator, &mut top);
    let (bottom_used, bottom_width) = row(&[meter.denominator()], &mut bottom);
    let width = top_width.max(bottom_width);
    for (glyphs, used, row_width, y) in [
        (&top, top_used, top_width, 1.0),
        (&bottom, bottom_used, bottom_width, 3.0),
    ] {
        let mut cursor = x + (width - row_width) / 2.0;
        for &g in glyphs.iter().take(used) {
            out.push(Item::glyph(g, cursor, y, target));
            cursor += g.metrics().advance;
        }
    }
    width
}

// =================================================================================================
// Barlines
// =================================================================================================

/// The kinds of barline the primitives draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Barline {
    /// One thin line.
    Single,
    /// Two thin lines (a change of key or meter, the end of a section).
    Double,
    /// A thin and a thick line (the end of the piece).
    Final,
    /// A thick and a thin line followed by dots (the start of a repeated section).
    RepeatStart,
    /// Dots followed by a thin and a thick line (the end of a repeated section).
    RepeatEnd,
    /// Dots, thin, thick, thin, dots (one section ends and the next one repeats).
    RepeatBoth,
}

/// One element of a barline, left to right.
#[derive(Clone, Copy)]
enum Part {
    /// A vertical line of this kind.
    Line(ItemKind),
    /// The repeat dots, on every staff.
    Dots,
}

/// Draws a barline at `x` across the staves whose top lines are at `staff_tops` (one entry for a
/// single staff, at 0; several for a system), from the first staff's top line to the last staff's
/// bottom line. Distances and thicknesses are Bravura's engraving defaults. Returns the width.
pub fn barline(
    out: &mut Vec<Item>,
    x: f32,
    kind: Barline,
    staff_tops: &[f32],
    target: Option<NonZeroU64>,
) -> f32 {
    let (Some(&first), Some(&last)) = (staff_tops.first(), staff_tops.last()) else {
        return 0.0;
    };
    let top = first;
    let length = last + BOTTOM_LINE - first;
    let thin = Part::Line(ItemKind::ThinBarline);
    let thick = Part::Line(ItemKind::ThickBarline);
    let parts: &[Part] = match kind {
        Barline::Single => &[thin],
        Barline::Double => &[thin, thin],
        Barline::Final => &[thin, thick],
        Barline::RepeatStart => &[thick, thin, Part::Dots],
        Barline::RepeatEnd => &[Part::Dots, thin, thick],
        Barline::RepeatBoth => &[Part::Dots, thin, thick, thin, Part::Dots],
    };
    let d = &ENGRAVING_DEFAULTS;
    let mut cursor = x;
    let mut previous: Option<Part> = None;
    for part in parts {
        // The gap before this part, by the kinds on either side (SMuFL measures every distance
        // from the edge of one element to the edge of the next).
        if let Some(before) = previous {
            cursor += match (before, *part) {
                (Part::Dots, _) | (_, Part::Dots) => d.repeat_barline_dot_separation,
                (Part::Line(a), Part::Line(b)) if a == b => d.barline_separation,
                _ => d.thin_thick_barline_separation,
            };
        }
        match part {
            Part::Line(line) => {
                let width = line.thickness();
                // A vertical line's item x is its centre.
                out.push(Item::line(*line, cursor + width / 2.0, top, length, target));
                cursor += width;
            }
            Part::Dots => {
                // The `repeatDots` glyph sits on the bottom line of its staff and puts its dots in
                // the second and third spaces.
                for &staff_top in staff_tops {
                    out.push(Item::glyph(
                        Glyph::RepeatDots,
                        cursor,
                        staff_top + BOTTOM_LINE,
                        target,
                    ));
                }
                cursor += Glyph::RepeatDots.metrics().bbox.ne.x;
            }
        }
        previous = Some(*part);
    }
    cursor - x
}
