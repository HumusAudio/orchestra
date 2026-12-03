// SPDX-License-Identifier: GPL-3.0-or-later

//! # Spike F2.16 — the engraving pipeline, measured (stage 2 of `ANALYSIS.md`)
//!
//! A prototype of the four stages of `ANALYSIS.md` §2, with their caches and their incremental
//! update from the model's `ChangeSet`, so that the costs the ADR depends on can be measured
//! before anything is designed for real:
//!
//! - **S1 — cell** (`Cell`, one per (staff, bar)): noteheads, accidentals with a real per-bar
//!   accidental state, ledger lines, dots, stems, flags, rests, and the beam groups; the cell's
//!   rhythmic columns with their left and right extents; the **context in** it read (clef, key,
//!   bar length, accidentals carried in by ties) and the accidentals it carries **out**.
//! - **S2 — column** (`Column`, one per bar): the cells of every staff merged into one set of
//!   columns, Gourlay's springs between them (constants from the durations, `ANALYSIS.md` §1),
//!   rods from the extents, and the bar's **space–force function** in a form that answers
//!   "how wide is this bar under force F" in O(log springs).
//! - **S3 — breaking**: greedy, optimal (Hegazy–Gourlay dynamic programming) and optimal from a
//!   given system on, with the systems before it frozen (`ANALYSIS.md` §6).
//! - **S4 — system** (`System`): the final x of every column under the system's force, items in
//!   system-local coordinates, beams (which need the final x), vertical stacking of the staves.
//!   The continuous view uses the same S4 on **windows** of a few bars (`ANALYSIS.md` §9).
//!
//! The engraving is fake where it does not change the *shape* of the cost (glyph widths are
//! constants, beams are straight lines, no collisions between voices beyond stem directions) and
//! real where it does (every event and note is read from the model, accidentals follow the bar's
//! state, spacing follows the durations of every staff, breaking solves for real forces).
//!
//! Spike rules (see `spikes/Cargo.toml`): never built by the main workspace, relaxed lints,
//! `expect` allowed. The point is to measure and decide, then throw the code away.
//!
//! ## Determinism (`ANALYSIS.md` §7, G1)
//! Every geometric number is an `f32` computed with `+ − × ÷` and comparisons only. Rust never
//! contracts `a * b + c` into a fused multiply-add on its own, so these operations round the same
//! way on every platform. The one transcendental function the spacing needs, `log2`, is
//! [`log2_det`], written here with the same basic operations instead of the platform's `libm`.

pub mod scenario;

use std::cmp::Ordering;

use orchestra_core_model::{
    Alteration, BarId, BaseValue, ChangeSet, Clef, ClefId, ClefSign, Document, EventBody, EventId,
    IdMap, IdSet, Key, NoteId, ObjectRef, PlacedEvent, RestValue, StaffId, Tie,
};
use orchestra_core_time::{BarIndex, Duration};

// =================================================================================================
// Parameters
// =================================================================================================

/// The engraving parameters, in staff spaces unless stated otherwise. Values are plausible, not
/// tuned: F2.18 chooses the real ones.
#[derive(Debug, Clone, Copy)]
pub struct Params {
    /// Space after the shortest reference duration `d_min` under force 1.
    pub space_min: f32,
    /// Gourlay's `a` in ψ(d) = 1 + a·log2(d / d_min) (Renz 2002, eq. 4.3: usually 0.4–0.6).
    pub a: f32,
    /// The reference duration `d_min`, in whole notes.
    pub d_min: f32,
    /// Width of a notehead.
    pub notehead: f32,
    /// Width of an accidental, with its gap to the notehead.
    pub accidental: f32,
    /// Width of one augmentation dot, with its gap.
    pub dot: f32,
    /// The minimum gap between two columns' extents (the rods' padding).
    pub gap: f32,
    /// Room before the first column of a bar.
    pub bar_lead: f32,
    /// Room after the last column of a bar, the barline included.
    pub bar_tail: f32,
    /// Room taken at the start of every system (clef, key and time signature, brace).
    pub system_prefix: f32,
    /// The width of a system in the page view.
    pub line_width: f32,
    /// The ideal force (Hegazy–Gourlay's f_opt).
    pub f_opt: f32,
    /// Minimum distance between two staves' extents.
    pub staff_gap: f32,
    /// Bars per window of the continuous view (a window holds between `window` / 2 and
    /// `window` × 2 bars, see `Engraver::apply`).
    pub window: usize,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            space_min: 1.4,
            a: 0.6,
            d_min: 1.0 / 16.0,
            notehead: 1.18,
            accidental: 1.1,
            dot: 0.6,
            gap: 0.35,
            bar_lead: 1.2,
            bar_tail: 1.0,
            system_prefix: 9.0,
            line_width: 110.0,
            f_opt: 1.0,
            staff_gap: 3.0,
            window: 4,
        }
    }
}

// =================================================================================================
// Deterministic log2
// =================================================================================================

/// log2 of a positive, normal `f32`, with only `+ − × ÷` and bit operations, so that it gives the
/// same bits on every platform (the platforms' `log2` come from different math libraries).
///
/// x = 2^e · m with m in [1, 2); log2(m) = 2/ln 2 · atanh(t) with t = (m − 1)/(m + 1) in
/// [0, 1/3), and atanh(t) = t + t³/3 + t⁵/5 + … ; five terms leave an error below 1e-6, far under
/// what a spacing can show. Cost: about 15 floating-point operations.
pub fn log2_det(x: f32) -> f32 {
    let bits = x.to_bits();
    // The biased exponent of a normal f32 is in bits 23..31.
    let exponent = ((bits >> 23) & 0xff) as i32 - 127;
    // Keep the mantissa and force the exponent of 1.0: m in [1, 2).
    let m = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000);
    let t = (m - 1.0) / (m + 1.0);
    let t2 = t * t;
    let series = t * (1.0 + t2 * (1.0 / 3.0 + t2 * (1.0 / 5.0 + t2 * (1.0 / 7.0 + t2 / 9.0))));
    // 2 / ln 2.
    exponent as f32 + series * 2.885_390_1
}

/// A duration in whole notes as an `f32` (division of two integers: correctly rounded, hence
/// deterministic, as long as numerator and denominator are exact in `f32`, which holds for every
/// note value the reference scores use).
fn whole_notes(d: Duration) -> f32 {
    let r = d.as_rational();
    r.numerator() as f32 / r.denominator() as f32
}

// =================================================================================================
// S1 — cells
// =================================================================================================

/// What an item stands for in the model: hit testing and selection read it (`ANALYSIS.md` §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Event(EventId),
    Note(NoteId),
    Bar(BarId),
}

/// The kind of an item of a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Notehead,
    Accidental,
    Dot,
    Ledger,
    /// A stem from the item's y, `len` staff spaces long (negative: up).
    Stem {
        len: f32,
    },
    Flag,
    Rest,
}

/// One item of a cell, anchored to one of the cell's columns: its final x is the column's x
/// (known only in S4) plus `dx`. `y` is in staff spaces from the top line, downwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub col: u16,
    pub dx: f32,
    pub y: f32,
    pub target: Target,
}

/// A rhythmic column of a cell: everything that starts at `offset` on this staff.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellCol {
    pub offset: Duration,
    /// The shortest duration starting here (zero if only zero-length events start here).
    pub shortest: Duration,
    /// Room needed left of the column's x (accidentals).
    pub left: f32,
    /// Room needed right of the column's x (noteheads, dots).
    pub right: f32,
}

/// What a cell read from before it. When an edit leaves it unchanged for the next cell, the walk
/// stops there: the early cutoff of `ANALYSIS.md` §3.
#[derive(Debug, Clone, PartialEq)]
pub struct Context {
    pub clef: Clef,
    pub key: Key,
    pub bar_len: Duration,
    /// Accidentals carried into the bar by ties from the previous bar: (diatonic index,
    /// alteration). Usually empty.
    pub carried: Vec<(i64, Alteration)>,
}

/// The S1 cache entry of one (staff, bar).
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub ctx_in: Context,
    pub carried_out: Vec<(i64, Alteration)>,
    pub cols: Vec<CellCol>,
    pub items: Vec<Item>,
    /// Beam groups: (index of the first stem item, index of the last stem item).
    pub beams: Vec<(u32, u32)>,
    /// Vertical extent of the cell's items (staff spaces from the top line; top is negative when
    /// something stands above the staff).
    pub top: f32,
    pub bottom: f32,
    /// The clef changes this cell shows, so that a removed one can be found (the `ChangeSet`
    /// names a removed clef by ID alone, and the document no longer holds it).
    pub clefs: Vec<ClefId>,
}

/// A staff of the layout, in layout order, with what S1 needs to read its events.
#[derive(Debug, Clone)]
pub struct StaffInfo {
    pub id: StaffId,
    /// Index of the track in `Document::tracks`.
    pub track: usize,
    /// Index of the staff inside its instrument.
    pub index: usize,
}

/// The diatonic index (`Pitch::diatonic_index`) that sits on the bottom line of a staff with this
/// clef. G clef on line 2 has G4 (index 32) on line 2, so E4 (30) on line 1; and so on.
fn bottom_line(clef: Clef) -> i64 {
    let (reference, line) = match clef.sign() {
        ClefSign::G => (32, clef.line()),
        ClefSign::F => (24, clef.line()),
        ClefSign::C | ClefSign::Percussion => (28, clef.line()),
    };
    reference - 2 * (i64::from(line) - 1) + 7 * i64::from(clef.octave())
}

/// The context of the cell (staff, bar) given the cell before it (`None` at bar 0). Three
/// logarithmic lookups and one copy of a (usually empty) vector.
fn context_of(
    doc: &Document,
    staff: &StaffInfo,
    bar: BarIndex,
    previous: Option<&Cell>,
) -> Context {
    let bar_id = doc.bars().id_at(bar).expect("bar in range");
    Context {
        clef: doc
            .clef_at(staff.id, bar_id, Duration::ZERO)
            .expect("staff exists"),
        key: doc.key_at(bar_id, Duration::ZERO).expect("bar exists"),
        bar_len: doc.meter_map().bar_length(bar).expect("bar in range"),
        carried: previous.map(|c| c.carried_out.clone()).unwrap_or_default(),
    }
}

/// S1: engraves one cell. O(e log e) in the e events of the staff in the bar (one sort), plus one
/// clef lookup per event.
pub fn build_cell(
    doc: &Document,
    staff: &StaffInfo,
    bar: BarIndex,
    ctx: Context,
    p: &Params,
) -> Cell {
    let bars = doc.bars();
    let bar_id = bars.id_at(bar).expect("bar in range");
    let instrument = doc.tracks()[staff.track].instrument();
    let staff_ref = &instrument.staves()[staff.index];

    // Gather the events drawn on this staff from every voice of the instrument (a voice may draw
    // some events on another staff, ADR-0022 §2), with their voice number and metric duration.
    let mut events: Vec<(Duration, usize, &PlacedEvent, Duration)> = Vec::new();
    for (voice_no, voice) in instrument.voices().iter().enumerate() {
        for placed in voice.events_at(bar) {
            if placed.event().staff() != staff.id {
                continue;
            }
            let length = voice
                .metric_duration(placed.event(), ctx.bar_len)
                .expect("valid event");
            events.push((placed.offset(), voice_no, placed, length));
        }
    }
    // Stable: events at the same offset keep their voice order.
    events.sort_by(|a, b| a.0.cmp(&b.0));
    let voices_here = {
        let mut seen = [false; 8];
        for e in &events {
            seen[e.1.min(7)] = true;
        }
        seen.iter().filter(|s| **s).count()
    };

    // The accidental state of the bar: the key's alterations, overridden by what was written
    // (or carried in by a tie). A small vector: a bar rarely alters more than a few steps.
    let mut state: Vec<(i64, Alteration)> = ctx.carried.clone();
    let mut cell = Cell {
        ctx_in: ctx.clone(),
        carried_out: Vec::new(),
        cols: Vec::new(),
        items: Vec::new(),
        beams: Vec::new(),
        top: 0.0,
        bottom: 4.0,
        clefs: Vec::new(),
    };
    for mark in staff_ref.clef_changes().as_slice() {
        if mark.bar() == bar_id {
            cell.clefs.push(mark.id());
        }
    }

    // Beam grouping: consecutive beamable chords of one voice inside one quarter-note beat.
    // (voice, beat index, first stem item, last stem item, count)
    let mut open_beam: Vec<Option<(i64, u32, u32, u32)>> = vec![None; 8];

    for (offset, voice_no, placed, length) in events {
        // The column: a new one when the offset changes.
        if cell.cols.last().is_none_or(|c| c.offset != offset) {
            cell.cols.push(CellCol {
                offset,
                shortest: length,
                left: 0.0,
                right: 0.0,
            });
        }
        let col_index = cell.cols.len() - 1;
        let col = cell.cols.last_mut().expect("just pushed");
        if !length.is_zero() && (col.shortest.is_zero() || length < col.shortest) {
            col.shortest = length;
        }
        let event = placed.event();
        match event.body() {
            EventBody::Rest(rest) => {
                let dots = match rest.value() {
                    RestValue::Value(v) => v.dots(),
                    RestValue::WholeBar => 0,
                };
                cell.items.push(Item {
                    kind: Kind::Rest,
                    col: col_index as u16,
                    dx: 0.0,
                    y: 2.0,
                    target: Target::Event(event.id()),
                });
                col.right = col.right.max(p.notehead + f32::from(dots) * p.dot);
            }
            EventBody::Chord(chord) => {
                let clef = staff_ref
                    .clef_changes()
                    .in_force_at(bars, bar, offset)
                    .map_or(staff_ref.initial_clef(), |m| *m.value());
                let bottom = bottom_line(clef);
                let dots = chord.value().dots();
                let mut lowest = f32::MIN;
                let mut highest = f32::MAX;
                let mut previous_step: Option<i64> = None;
                let mut shifted = false;
                for note in chord.notes() {
                    let pitch = note.pitch();
                    let diatonic = pitch.diatonic_index();
                    // y: two steps per staff space, the bottom line at y = 4.
                    let y = 4.0 - (diatonic - bottom) as f32 / 2.0;
                    // A second in a chord moves every other notehead to the other side.
                    let dx = if previous_step == Some(diatonic - 1) && !shifted {
                        shifted = true;
                        p.notehead
                    } else {
                        shifted = false;
                        0.0
                    };
                    previous_step = Some(diatonic);
                    cell.items.push(Item {
                        kind: Kind::Notehead,
                        col: col_index as u16,
                        dx,
                        y,
                        target: Target::Note(note.id()),
                    });
                    // Accidental: shown when the alteration differs from the state of the bar.
                    let in_force = state
                        .iter()
                        .find(|(d, _)| *d == diatonic)
                        .map_or_else(|| ctx.key.alteration_of(pitch.step()), |(_, a)| *a);
                    if in_force != pitch.alteration() {
                        cell.items.push(Item {
                            kind: Kind::Accidental,
                            col: col_index as u16,
                            dx: -p.accidental,
                            y,
                            target: Target::Note(note.id()),
                        });
                        col.left = col.left.max(p.accidental);
                        match state.iter_mut().find(|(d, _)| *d == diatonic) {
                            Some(entry) => entry.1 = pitch.alteration(),
                            None => state.push((diatonic, pitch.alteration())),
                        }
                    }
                    // Ledger lines above (y < 0) or below (y > 4), one item per line.
                    let mut ledger = -1.0;
                    while ledger >= y {
                        cell.items.push(Item {
                            kind: Kind::Ledger,
                            col: col_index as u16,
                            dx: dx - 0.3,
                            y: ledger,
                            target: Target::Note(note.id()),
                        });
                        ledger -= 1.0;
                    }
                    let mut ledger = 5.0;
                    while ledger <= y {
                        cell.items.push(Item {
                            kind: Kind::Ledger,
                            col: col_index as u16,
                            dx: dx - 0.3,
                            y: ledger,
                            target: Target::Note(note.id()),
                        });
                        ledger += 1.0;
                    }
                    for d in 0..dots {
                        cell.items.push(Item {
                            kind: Kind::Dot,
                            col: col_index as u16,
                            dx: p.notehead + 0.3 + f32::from(d) * p.dot,
                            y,
                            target: Target::Note(note.id()),
                        });
                    }
                    lowest = lowest.max(y);
                    highest = highest.min(y);
                    // A tie into the next bar carries the alteration with it.
                    if let Tie::To(_) = note.tie()
                        && offset.checked_add(length).expect("small") >= ctx.bar_len
                    {
                        cell.carried_out.push((diatonic, pitch.alteration()));
                    }
                }
                col.right = col
                    .right
                    .max(p.notehead * if shifted { 2.0 } else { 1.0 } + f32::from(dots) * p.dot);
                // Stem: up for the first of several voices, down for the second, else by the
                // average position against the middle line.
                let base = chord.value().base();
                if base <= BaseValue::Whole {
                    // No stem.
                } else {
                    let up = if voices_here > 1 {
                        voice_no % 2 == 0
                    } else {
                        (lowest + highest) / 2.0 > 2.0
                    };
                    let (from, len) = if up {
                        (lowest, -(3.5 + (lowest - highest)))
                    } else {
                        (highest, 3.5 + (lowest - highest))
                    };
                    let stem_index = cell.items.len() as u32;
                    cell.items.push(Item {
                        kind: Kind::Stem { len },
                        col: col_index as u16,
                        dx: if up { p.notehead } else { 0.0 },
                        y: from,
                        target: Target::Event(event.id()),
                    });
                    let end = from + len;
                    cell.top = cell.top.min(end);
                    cell.bottom = cell.bottom.max(end);
                    // Beams for eighths and shorter, inside one quarter-note beat.
                    if base >= BaseValue::Eighth {
                        let beat = (whole_notes(offset) * 4.0) as i64;
                        let slot = voice_no.min(7);
                        match open_beam[slot] {
                            Some((b, first, _, n)) if b == beat => {
                                open_beam[slot] = Some((b, first, stem_index, n + 1));
                            }
                            other => {
                                close_beam(&mut cell, other);
                                open_beam[slot] = Some((beat, stem_index, stem_index, 1));
                            }
                        }
                    } else {
                        let other = open_beam[voice_no.min(7)].take();
                        close_beam(&mut cell, other);
                    }
                }
                cell.top = cell.top.min(highest - 0.5);
                cell.bottom = cell.bottom.max(lowest + 0.5);
            }
        }
    }
    for slot in open_beam {
        close_beam(&mut cell, slot);
    }
    cell
}

/// Closes a beam group: two or more stems become a beam, a single one gets a flag.
fn close_beam(cell: &mut Cell, group: Option<(i64, u32, u32, u32)>) {
    let Some((_, first, last, count)) = group else {
        return;
    };
    if count >= 2 {
        cell.beams.push((first, last));
    } else {
        let stem = cell.items[first as usize];
        cell.items.push(Item {
            kind: Kind::Flag,
            ..stem
        });
    }
}

// =================================================================================================
// S2 — columns and the space–force function
// =================================================================================================

/// A spring between two successive columns of a bar (or the last column and the barline): its
/// length under force F is max(rod, F · inv).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    /// 1 / spring constant.
    pub inv: f32,
    /// The rod: the minimum length.
    pub rod: f32,
}

/// The S2 cache entry of one bar: the merged columns and the bar's space–force function.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    /// The merged column offsets, sorted.
    pub offsets: Vec<Duration>,
    /// One spring after each column (the last one ends at the barline).
    pub springs: Vec<Spring>,
    /// Room before the first column.
    pub lead: f32,
    /// The thresholds `rod / inv` sorted ascending: under a force F every spring whose threshold
    /// is ≤ F is stretched past its rod.
    pub thresholds: Vec<f32>,
    /// `prefix_inv[m]`: the sum of `inv` of the first m springs in threshold order.
    pub prefix_inv: Vec<f32>,
    /// `suffix_rod[m]`: the sum of the rods of the springs after the first m.
    pub suffix_rod: Vec<f32>,
}

impl Column {
    /// The bar's width under force `f`: O(log s) with one binary search.
    pub fn width(&self, f: f32) -> f32 {
        let m = self.thresholds.partition_point(|t| *t <= f);
        self.lead + f * self.prefix_inv[m] + self.suffix_rod[m]
    }

    /// Whether two columns give the same widths under every force (then breaking need not run).
    pub fn same_widths(&self, other: &Self) -> bool {
        self.lead == other.lead
            && self.thresholds == other.thresholds
            && self.prefix_inv == other.prefix_inv
            && self.suffix_rod == other.suffix_rod
    }
}

/// Gourlay's ψ(d) = 1 + a·log2(d / d_min), never below a small floor.
fn psi(d: f32, p: &Params) -> f32 {
    (1.0 + p.a * log2_det(d / p.d_min)).max(0.25)
}

/// S2: merges the cells of one bar into a column. O(c log c) in the c columns of all the cells.
pub fn build_column(cells: &[&Cell], bar_len: Duration, p: &Params) -> Column {
    // Merge every cell's columns by offset; each merged column keeps the widest extents and the
    // shortest duration starting there.
    let mut merged: Vec<CellCol> = Vec::new();
    for cell in cells {
        merged.extend_from_slice(&cell.cols);
    }
    merged.sort_by(|a, b| a.offset.cmp(&b.offset));
    let mut cols: Vec<CellCol> = Vec::with_capacity(merged.len());
    for c in merged {
        match cols.last_mut() {
            Some(last) if last.offset == c.offset => {
                last.left = last.left.max(c.left);
                last.right = last.right.max(c.right);
                if !c.shortest.is_zero() && (last.shortest.is_zero() || c.shortest < last.shortest)
                {
                    last.shortest = c.shortest;
                }
            }
            _ => cols.push(c),
        }
    }
    // An empty bar still has one column (the whole-bar rest's place).
    if cols.is_empty() {
        cols.push(CellCol {
            offset: Duration::ZERO,
            shortest: bar_len,
            left: 0.0,
            right: p.notehead,
        });
    }
    let mut springs = Vec::with_capacity(cols.len());
    for (i, c) in cols.iter().enumerate() {
        let next_offset = cols.get(i + 1).map_or(bar_len, |n| n.offset);
        let ds = whole_notes(next_offset.checked_sub(c.offset).expect("sorted")).max(1e-6);
        let di = if c.shortest.is_zero() {
            ds
        } else {
            whole_notes(c.shortest).min(ds)
        };
        // Gourlay (Renz eq. 4.4): c = (di / ds) / (ψ(di) · space_min), so 1/c is:
        let inv = ds / di * psi(di, p) * p.space_min;
        let rod = match cols.get(i + 1) {
            Some(n) => c.right + n.left + p.gap,
            None => c.right + p.bar_tail,
        };
        springs.push(Spring { inv, rod });
    }
    let lead = p.bar_lead + cols[0].left;
    let offsets = cols.iter().map(|c| c.offset).collect();
    let mut order: Vec<Spring> = springs.clone();
    order.sort_by(|a, b| {
        (a.rod / a.inv)
            .partial_cmp(&(b.rod / b.inv))
            .unwrap_or(Ordering::Equal)
    });
    let thresholds: Vec<f32> = order.iter().map(|s| s.rod / s.inv).collect();
    let mut prefix_inv = vec![0.0; order.len() + 1];
    for (i, s) in order.iter().enumerate() {
        prefix_inv[i + 1] = prefix_inv[i] + s.inv;
    }
    let mut suffix_rod = vec![0.0; order.len() + 1];
    for i in (0..order.len()).rev() {
        suffix_rod[i] = suffix_rod[i + 1] + order[i].rod;
    }
    Column {
        offsets,
        springs,
        lead,
        thresholds,
        prefix_inv,
        suffix_rod,
    }
}

// =================================================================================================
// S3 — breaking
// =================================================================================================

/// The force that makes `bars` exactly `avail` wide, or `None` if they do not fit even at their
/// rods. Bisection: 40 rounds of O(bars · log springs); exact enough for the prototype (F2.20 can
/// solve the piecewise-linear equation exactly).
pub fn line_force(bars: &[&Column], avail: f32) -> Option<f32> {
    let width = |f: f32| bars.iter().map(|c| c.width(f)).sum::<f32>();
    if width(0.0) > avail {
        return None;
    }
    let mut hi = 1.0f32;
    while width(hi) < avail {
        hi *= 2.0;
        if hi > 1.0e6 {
            return Some(hi);
        }
    }
    let mut lo = 0.0f32;
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if width(mid) < avail {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(hi)
}

/// The penalty of a line of `bars` and its force: (F − f_opt)², the last line free when it fits at
/// f_opt (drawn at f_opt, not justified), a single bar too wide always accepted with a big
/// penalty (an overfull system). `None`: the line is impossible and so is every longer one.
fn line_penalty(bars: &[&Column], last: bool, p: &Params) -> Option<(f32, f32)> {
    let avail = p.line_width - p.system_prefix;
    if last {
        let natural: f32 = bars.iter().map(|c| c.width(p.f_opt)).sum();
        if natural <= avail {
            return Some((0.0, p.f_opt));
        }
    }
    match line_force(bars, avail) {
        Some(f) => {
            let d = f - p.f_opt;
            Some((d * d, f))
        }
        None if bars.len() == 1 => Some((1.0e6, 0.0)),
        None => None,
    }
}

/// Greedy breaking from bar `from`: fill each system while the bars fit at f_opt. Returns the
/// start index of each system. O(n).
pub fn break_greedy(columns: &[&Column], from: usize, p: &Params) -> Vec<usize> {
    let avail = p.line_width - p.system_prefix;
    let mut starts = vec![from];
    let mut used = 0.0;
    for (i, c) in columns.iter().enumerate().skip(from) {
        let w = c.width(p.f_opt);
        if used > 0.0 && used + w > avail {
            starts.push(i);
            used = 0.0;
        }
        used += w;
    }
    starts
}

/// Optimal breaking from bar `from` on (Hegazy–Gourlay, Renz 2002 Algorithm 3): best[j] is the
/// lowest total penalty of the bars from..j, with the predecessor that gives it. Systems before
/// `from` are not touched: that is the "frozen prefix" of `ANALYSIS.md` §6 when `from` is the
/// start of the edited system. O((n − from) · λ · cost of a line), λ = most bars per system.
pub fn break_optimal(columns: &[&Column], from: usize, p: &Params) -> Vec<usize> {
    let n = columns.len();
    let mut best = vec![f32::INFINITY; n + 1];
    let mut pred = vec![usize::MAX; n + 1];
    best[from] = 0.0;
    for i in from..n {
        if !best[i].is_finite() {
            continue;
        }
        for j in i + 1..=n {
            match line_penalty(&columns[i..j], j == n, p) {
                Some((penalty, _)) => {
                    let total = best[i] + penalty;
                    if total < best[j] {
                        best[j] = total;
                        pred[j] = i;
                    }
                }
                None => break,
            }
        }
    }
    let mut starts = Vec::new();
    let mut k = n;
    while k > from {
        k = pred[k];
        starts.push(k);
    }
    starts.reverse();
    starts
}

// =================================================================================================
// S4 — systems
// =================================================================================================

/// The kind of a placed item: a cell item, a beam or a barline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlacedKind {
    Item(Kind),
    /// A beam from (x, y) to (x2, y2).
    Beam {
        x2: f32,
        y2: f32,
    },
    Barline {
        height: f32,
    },
}

/// An item in system-local coordinates (staff spaces; x from the system's left edge, y from the
/// top line of its first staff).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub kind: PlacedKind,
    pub x: f32,
    pub y: f32,
    pub target: Target,
}

/// The S4 cache entry: one system of the page view, or one window of the continuous view.
#[derive(Debug, Clone, PartialEq)]
pub struct System {
    pub bars: Vec<BarId>,
    pub force: f32,
    pub width: f32,
    pub height: f32,
    pub items: Vec<Placed>,
    /// Where the system sits: y on the page view, x on the continuous view. Changing it never
    /// re-engraves the system (the display list would only move its segment).
    pub origin: f32,
}

/// S4: engraves one system of `bars` under force `force`, `prefix` staff spaces of room at its
/// start. O(items of its cells + columns · log).
pub fn build_system(engraver: &Engraver, bars: &[BarId], force: f32, prefix: f32) -> System {
    let staves = &engraver.staves;
    // Vertical stacking: each staff placed below the previous one's lowest item, with the next
    // one's highest item and a gap in between (a one-number skyline per staff and system).
    let mut staff_y = Vec::with_capacity(staves.len());
    let mut y = 0.0f32;
    for (s, staff) in staves.iter().enumerate() {
        let top = bars
            .iter()
            .map(|b| engraver.cells[&(staff.id, *b)].top)
            .fold(0.0f32, f32::min);
        if s > 0 {
            y += -top + engraver.params.staff_gap;
        }
        staff_y.push(y);
        let bottom = bars
            .iter()
            .map(|b| engraver.cells[&(staff.id, *b)].bottom)
            .fold(4.0f32, f32::max);
        y += bottom;
    }
    let height = y;

    let mut items = Vec::new();
    let mut x = prefix;
    let mut col_x: Vec<f32> = Vec::new();
    for bar in bars {
        let column = &engraver.columns[bar];
        // The x of every merged column under the force.
        col_x.clear();
        let mut cx = x + column.lead;
        for spring in &column.springs {
            col_x.push(cx);
            cx += spring.rod.max(force * spring.inv);
        }
        for (s, staff) in staves.iter().enumerate() {
            let cell = &engraver.cells[&(staff.id, *bar)];
            let first = items.len();
            for item in &cell.items {
                let offset = cell.cols[item.col as usize].offset;
                let merged = column
                    .offsets
                    .binary_search(&offset)
                    .expect("every cell column is a merged column");
                items.push(Placed {
                    kind: PlacedKind::Item(item.kind),
                    x: col_x[merged] + item.dx,
                    y: staff_y[s] + item.y,
                    target: item.target,
                });
            }
            // Beams need the final x of their stems: this is why they live in S4.
            for &(a, b) in &cell.beams {
                let (pa, pb) = (items[first + a as usize], items[first + b as usize]);
                let (la, lb) = match (pa.kind, pb.kind) {
                    (
                        PlacedKind::Item(Kind::Stem { len: la }),
                        PlacedKind::Item(Kind::Stem { len: lb }),
                    ) => (la, lb),
                    _ => (0.0, 0.0),
                };
                items.push(Placed {
                    kind: PlacedKind::Beam {
                        x2: pb.x,
                        y2: pb.y + lb,
                    },
                    x: pa.x,
                    y: pa.y + la,
                    target: pa.target,
                });
            }
        }
        x = cx;
        items.push(Placed {
            kind: PlacedKind::Barline { height },
            x,
            y: 0.0,
            target: Target::Bar(*bar),
        });
    }
    System {
        bars: bars.to_vec(),
        force,
        width: x,
        height,
        items,
        origin: 0.0,
    }
}

// =================================================================================================
// The engraver: caches and their incremental update
// =================================================================================================

/// Which view the systems are for (`ANALYSIS.md` §9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Page,
    Continuous,
}

/// Which invalidation granularity (`ANALYSIS.md` §3): C-A recomputes the edited cells only, C-B
/// every staff of an edited bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    Cell,
    Column,
}

/// Which breaking algorithm the page view uses after an edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Breaking {
    Greedy,
    /// Optimal from the start of the edited system (frozen prefix).
    OptimalTail,
    /// Optimal from the first bar every time.
    OptimalFull,
}

/// What one update recomputed: the measure of incrementality.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub contexts_checked: usize,
    pub cells: usize,
    pub columns: usize,
    pub rebroken_from: Option<usize>,
    pub systems: usize,
    pub systems_reused: usize,
}

/// The engraving of one document in one view: every cache of `ANALYSIS.md` §2.
#[derive(Debug, Clone)]
pub struct Engraver {
    pub params: Params,
    pub view: View,
    pub strategy: Strategy,
    pub breaking: Breaking,
    pub staves: Vec<StaffInfo>,
    /// The bar order of the document when last updated.
    pub bars: Vec<BarId>,
    pub cells: IdMap<(StaffId, BarId), Cell>,
    pub columns: IdMap<BarId, Column>,
    /// Where each displayed clef change was: (staff, bar). The `ChangeSet` names a removed or
    /// moved clef by ID only.
    pub clef_index: IdMap<ClefId, (StaffId, BarId)>,
    pub systems: Vec<System>,
}

impl Engraver {
    /// Engraves the whole document from scratch: every cell, every column, breaking from bar 0,
    /// every system.
    pub fn new(
        doc: &Document,
        view: View,
        strategy: Strategy,
        breaking: Breaking,
        params: Params,
    ) -> Self {
        let mut staves = Vec::new();
        for (t, track) in doc.tracks().iter().enumerate() {
            for (s, staff) in track.instrument().staves().iter().enumerate() {
                staves.push(StaffInfo {
                    id: staff.id(),
                    track: t,
                    index: s,
                });
            }
        }
        let mut e = Self {
            params,
            view,
            strategy,
            breaking,
            staves,
            bars: doc.bars().ids().to_vec(),
            cells: IdMap::default(),
            columns: IdMap::default(),
            clef_index: IdMap::default(),
            systems: Vec::new(),
        };
        for s in 0..e.staves.len() {
            for b in 0..e.bars.len() {
                e.rebuild_cell(doc, s, b);
            }
        }
        for b in 0..e.bars.len() {
            e.rebuild_column(doc, b);
        }
        e.layout_all();
        e
    }

    /// Like [`Engraver::new`], returning the milliseconds spent in S1, S2, S3 and S4 (the
    /// breakdown of a full engraving, for the opening budget).
    pub fn new_timed(doc: &Document, view: View, params: Params) -> (Self, [f64; 4]) {
        use std::time::Instant;
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
        let mut e = Self::new(doc, view, Strategy::Cell, Breaking::OptimalTail, params);
        e.cells.clear();
        e.columns.clear();
        e.systems.clear();
        let t = Instant::now();
        for s in 0..e.staves.len() {
            for b in 0..e.bars.len() {
                e.rebuild_cell(doc, s, b);
            }
        }
        let s1 = ms(t);
        let t = Instant::now();
        for b in 0..e.bars.len() {
            e.rebuild_column(doc, b);
        }
        let s2 = ms(t);
        let t = Instant::now();
        let partition = match view {
            View::Page => break_optimal(&e.ordered_columns(), 0, &e.params),
            View::Continuous => (0..e.bars.len()).step_by(e.params.window).collect(),
        };
        let s3 = ms(t);
        let t = Instant::now();
        e.systems = e.systems_for(&partition, 0, Vec::new(), &IdSet::default(), &mut Stats::default());
        e.place_origins();
        let s4 = ms(t);
        (e, [s1, s2, s3, s4])
    }

    /// Recomputes the cell (staff s, bar b) from its context.
    fn rebuild_cell(&mut self, doc: &Document, s: usize, b: usize) {
        let staff = &self.staves[s];
        let previous = if b == 0 {
            None
        } else {
            self.cells.get(&(staff.id, self.bars[b - 1]))
        };
        let ctx = context_of(doc, staff, BarIndex::new(b as u32), previous);
        let cell = build_cell(doc, staff, BarIndex::new(b as u32), ctx, &self.params);
        for clef in &cell.clefs {
            self.clef_index.insert(*clef, (staff.id, self.bars[b]));
        }
        self.cells.insert((staff.id, self.bars[b]), cell);
    }

    /// Recomputes the column of bar b from its cells.
    fn rebuild_column(&mut self, doc: &Document, b: usize) {
        let bar = self.bars[b];
        let cells: Vec<&Cell> = self
            .staves
            .iter()
            .map(|s| &self.cells[&(s.id, bar)])
            .collect();
        let bar_len = doc
            .meter_map()
            .bar_length(BarIndex::new(b as u32))
            .expect("bar in range");
        let column = build_column(&cells, bar_len, &self.params);
        self.columns.insert(bar, column);
    }

    /// The columns in bar order.
    fn ordered_columns(&self) -> Vec<&Column> {
        self.bars.iter().map(|b| &self.columns[b]).collect()
    }

    /// Breaks (page view) or windows (continuous view) everything from scratch, then engraves
    /// every system.
    fn layout_all(&mut self) {
        let partition = match self.view {
            View::Page => {
                let cols = self.ordered_columns();
                match self.breaking {
                    Breaking::Greedy => break_greedy(&cols, 0, &self.params),
                    _ => break_optimal(&cols, 0, &self.params),
                }
            }
            View::Continuous => (0..self.bars.len()).step_by(self.params.window).collect(),
        };
        self.systems =
            self.systems_for(&partition, 0, Vec::new(), &IdSet::default(), &mut Stats::default());
        self.place_origins();
    }

    /// Engraves the systems starting at `starts[k]` (bar indices, the last one running to the
    /// end), reusing an old system when it has the same bars, the same force and no recomputed
    /// bar. Only the systems from `first` on are built; the caller keeps the ones before.
    fn systems_for(
        &self,
        starts: &[usize],
        first: usize,
        old: Vec<System>,
        dirty_bars: &IdSet<BarId>,
        stats: &mut Stats,
    ) -> Vec<System> {
        // The old systems by their first bar, MOVED (never cloned) into the new list when reused:
        // a system holds thousands of items on the heavy score.
        let mut by_first: IdMap<BarId, System> = IdMap::default();
        for s in old {
            by_first.insert(s.bars[0], s);
        }
        let mut out = Vec::new();
        for k in first..starts.len() {
            let from = starts[k];
            let to = starts.get(k + 1).copied().unwrap_or(self.bars.len());
            let bars = &self.bars[from..to];
            let (prefix, force) = match self.view {
                View::Page => {
                    let cols: Vec<&Column> = bars.iter().map(|b| &self.columns[b]).collect();
                    let (_, f) = line_penalty(&cols, to == self.bars.len(), &self.params)
                        .unwrap_or((0.0, self.params.f_opt));
                    (self.params.system_prefix, f)
                }
                View::Continuous => (0.0, self.params.f_opt),
            };
            if by_first.get(&bars[0]).is_some_and(|old| {
                old.bars == bars
                    && old.force.to_bits() == force.to_bits()
                    && !bars.iter().any(|b| dirty_bars.contains(b))
            }) {
                stats.systems_reused += 1;
                out.push(by_first.remove(&bars[0]).expect("checked"));
                continue;
            }
            stats.systems += 1;
            out.push(build_system(self, bars, force, prefix));
        }
        out
    }

    /// Places the systems one after the other: O(systems), never re-engraves.
    fn place_origins(&mut self) {
        let mut at = 0.0f32;
        for s in &mut self.systems {
            s.origin = at;
            at += match self.view {
                View::Page => s.height + 8.0,
                View::Continuous => s.width,
            };
        }
    }

    /// The bar index (in the current order) where each system starts.
    fn system_starts(&self) -> Vec<usize> {
        let index: IdMap<BarId, usize> =
            self.bars.iter().enumerate().map(|(i, b)| (*b, i)).collect();
        self.systems
            .iter()
            .filter_map(|s| index.get(&s.bars[0]).copied())
            .collect()
    }

    /// Applies one `ChangeSet` to the caches (`ANALYSIS.md` §4) and returns what it recomputed.
    pub fn apply(&mut self, doc: &Document, change: &ChangeSet) -> Stats {
        let mut stats = Stats::default();
        let staff_pos: IdMap<StaffId, usize> = self
            .staves
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id, i))
            .collect();

        // --- Structure: bars inserted or removed. -------------------------------------------
        let structural = change
            .inserted()
            .iter()
            .chain(change.removed())
            .any(|o| matches!(o, ObjectRef::Bar(_)));
        let mut first_structural: Option<usize> = None;
        let old_bars = std::mem::take(&mut self.bars);
        if structural {
            self.bars = doc.bars().ids().to_vec();
            let now: IdSet<BarId> = self.bars.iter().copied().collect();
            // The first index where the old and the new order differ.
            let same = old_bars
                .iter()
                .zip(&self.bars)
                .take_while(|(a, b)| a == b)
                .count();
            first_structural = Some(same);
            for bar in old_bars.iter().filter(|b| !now.contains(b)) {
                self.columns.remove(bar);
                for s in &self.staves {
                    self.cells.remove(&(s.id, *bar));
                }
            }
        } else {
            self.bars = old_bars.clone();
        }
        let bar_pos: IdMap<BarId, usize> =
            self.bars.iter().enumerate().map(|(i, b)| (*b, i)).collect();

        // --- Which cells must be recomputed, and from where contexts must be checked. --------
        // dirty[s]: bar indices of staff s that must be rebuilt; walk[s]: the first bar of staff s
        // whose context must be checked.
        let n_staves = self.staves.len();
        let mut dirty: Vec<Vec<usize>> = vec![Vec::new(); n_staves];
        let mut walk: Vec<Option<usize>> = vec![None; n_staves];
        let walk_all = |walk: &mut Vec<Option<usize>>, from: usize| {
            for w in walk.iter_mut() {
                *w = Some(w.map_or(from, |x| x.min(from)));
            }
        };
        for (voice, bar) in change.cells() {
            let Some(&b) = bar_pos.get(bar) else { continue };
            let (instrument, _) = doc.voice(*voice).expect("voice exists");
            for staff in instrument.staves() {
                dirty[staff_pos[&staff.id()]].push(b);
            }
        }
        if let Some(from) = first_structural {
            for (bar, b) in self.bars.iter().enumerate().skip(from).map(|(i, b)| (b, i)) {
                if !self.columns.contains_key(bar) {
                    for d in dirty.iter_mut() {
                        d.push(b);
                    }
                }
            }
            walk_all(&mut walk, from);
        }
        if let Some(from) = change.meter_from() {
            walk_all(&mut walk, from.get() as usize);
        }
        // Clef changes: where they are now (inserted, replaced) and where they were (replaced,
        // removed: the layout's own index, since the document no longer knows).
        for object in change
            .inserted()
            .iter()
            .chain(change.replaced())
            .chain(change.removed())
        {
            match object {
                ObjectRef::ClefChange(id) => {
                    if let Some((staff, bar)) = self.clef_index.remove(id)
                        && let Some(&b) = bar_pos.get(&bar)
                    {
                        let s = staff_pos[&staff];
                        walk[s] = Some(walk[s].map_or(b, |x| x.min(b)));
                        dirty[s].push(b);
                    }
                    for (s, info) in self.staves.iter().enumerate() {
                        let staff = &doc.tracks()[info.track].instrument().staves()[info.index];
                        if let Some(mark) = staff
                            .clef_changes()
                            .as_slice()
                            .iter()
                            .find(|m| m.id() == *id)
                        {
                            let b = bar_pos[&mark.bar()];
                            walk[s] = Some(walk[s].map_or(b, |x| x.min(b)));
                            dirty[s].push(b);
                        }
                    }
                }
                ObjectRef::KeyChange(_) | ObjectRef::InitialKey | ObjectRef::KeyOverride(_) => {
                    // Prototype: from the first bar, relying on the early cutoff (a key index like
                    // the clefs' one would start at the right bar).
                    walk_all(&mut walk, 0);
                }
                _ => {}
            }
        }
        if self.strategy == Strategy::Column {
            // C-B: every staff of an edited bar.
            let mut all: Vec<usize> = dirty.iter().flatten().copied().collect();
            all.sort_unstable();
            all.dedup();
            for d in dirty.iter_mut() {
                d.clone_from(&all);
            }
        }

        // --- S1: rebuild the dirty cells, walking contexts with the early cutoff. -------------
        let mut column_dirty: Vec<usize> = Vec::new();
        for s in 0..n_staves {
            let mut pending = std::mem::take(&mut dirty[s]);
            pending.sort_unstable();
            pending.dedup();
            let start = match (pending.first(), walk[s]) {
                (Some(&a), Some(b)) => a.min(b),
                (Some(&a), None) => a,
                (None, Some(b)) => b,
                (None, None) => continue,
            };
            let last_pending = pending
                .last()
                .copied()
                .unwrap_or(0)
                .max(walk[s].unwrap_or(0));
            let mut p = 0;
            let mut b = start;
            while b < self.bars.len() {
                while p < pending.len() && pending[p] < b {
                    p += 1;
                }
                let forced = p < pending.len() && pending[p] == b;
                let staff_id = self.staves[s].id;
                let key = (staff_id, self.bars[b]);
                let needs = forced || {
                    stats.contexts_checked += 1;
                    let previous = if b == 0 {
                        None
                    } else {
                        self.cells.get(&(staff_id, self.bars[b - 1]))
                    };
                    let ctx = context_of(doc, &self.staves[s], BarIndex::new(b as u32), previous);
                    self.cells.get(&key).is_none_or(|c| c.ctx_in != ctx)
                };
                if needs {
                    self.rebuild_cell(doc, s, b);
                    stats.cells += 1;
                    column_dirty.push(b);
                    b += 1;
                } else if b >= last_pending {
                    // Early cutoff: the context is unchanged and nothing later is pending.
                    break;
                } else {
                    // Jump to the next pending bar.
                    b = pending.get(p).copied().unwrap_or(self.bars.len());
                }
            }
        }

        // --- S2: rebuild the columns of the touched bars. -----------------------------------
        column_dirty.sort_unstable();
        column_dirty.dedup();
        let mut widths_from: Option<usize> = first_structural;
        let mut dirty_bars: IdSet<BarId> = IdSet::default();
        for &b in &column_dirty {
            let bar = self.bars[b];
            let before = self.columns.get(&bar).cloned();
            self.rebuild_column(doc, b);
            stats.columns += 1;
            dirty_bars.insert(bar);
            if before.is_none_or(|old| !old.same_widths(&self.columns[&bar])) {
                widths_from = Some(widths_from.map_or(b, |w| w.min(b)));
            }
        }

        // --- S3 and S4. --------------------------------------------------------------------
        match self.view {
            View::Page => {
                let starts_now = self.system_starts_after_structure(&bar_pos);
                let (starts, first_new) = match widths_from {
                    Some(w) => {
                        // The system holding bar w (in the current order).
                        let k = starts_now.partition_point(|s| *s <= w).saturating_sub(1);
                        let from = match self.breaking {
                            Breaking::OptimalFull => 0,
                            _ => starts_now.get(k).copied().unwrap_or(0),
                        };
                        stats.rebroken_from = Some(from);
                        let cols = self.ordered_columns();
                        let tail = match self.breaking {
                            Breaking::Greedy => break_greedy(&cols, from, &self.params),
                            _ => break_optimal(&cols, from, &self.params),
                        };
                        let keep = starts_now.partition_point(|s| *s < from);
                        let mut starts: Vec<usize> = starts_now[..keep].to_vec();
                        starts.extend(tail);
                        (starts, keep)
                    }
                    None => (starts_now, 0),
                };
                let mut old = std::mem::take(&mut self.systems);
                let rest = old.split_off(first_new.min(old.len()));
                let mut kept: Vec<System> = Vec::new();
                for (k, system) in old.into_iter().enumerate() {
                    // Systems before the rebroken part: kept unless one of their bars changed.
                    if system.bars.iter().any(|b| dirty_bars.contains(b)) {
                        let to = starts.get(k + 1).copied().unwrap_or(self.bars.len());
                        let bars = &self.bars[starts[k]..to];
                        stats.systems += 1;
                        kept.push(build_system(
                            self,
                            bars,
                            system.force,
                            self.params.system_prefix,
                        ));
                    } else {
                        kept.push(system);
                    }
                }
                let tail = self.systems_for(&starts, first_new, rest, &dirty_bars, &mut stats);
                kept.extend(tail);
                self.systems = kept;
            }
            View::Continuous => {
                // Windows keep their bars by ID: new bars join the window of the bar before them,
                // removed bars leave theirs, and a window outside [window / 2, window × 2] is
                // split or merged. Only windows whose content changed are re-engraved.
                let mut windows: Vec<Vec<BarId>> =
                    self.systems.iter().map(|s| s.bars.clone()).collect();
                if structural {
                    let present: IdSet<BarId> = self.bars.iter().copied().collect();
                    for w in &mut windows {
                        w.retain(|b| present.contains(b));
                    }
                    windows.retain(|w| !w.is_empty());
                    // Rebuild windows over the new order, keeping the old boundaries where the
                    // bars still match: walk the bars and the old windows together.
                    let mut boundary: IdSet<BarId> = IdSet::default();
                    for w in &windows {
                        boundary.insert(w[0]);
                    }
                    let mut rebuilt: Vec<Vec<BarId>> = Vec::new();
                    for bar in &self.bars {
                        if rebuilt.is_empty() || boundary.contains(bar) {
                            rebuilt.push(Vec::new());
                        }
                        rebuilt.last_mut().expect("pushed").push(*bar);
                    }
                    let max = self.params.window * 2;
                    windows = Vec::new();
                    for w in rebuilt {
                        if w.len() > max {
                            for chunk in w.chunks(self.params.window) {
                                windows.push(chunk.to_vec());
                            }
                        } else {
                            windows.push(w);
                        }
                    }
                }
                let starts: Vec<usize> = windows.iter().map(|w| bar_pos[&w[0]]).collect();
                let old = std::mem::take(&mut self.systems);
                self.systems = self.systems_for(&starts, 0, old, &dirty_bars, &mut stats);
            }
        }
        self.place_origins();
        stats
    }

    /// The system starts after a structural change: an old system whose first bar was removed
    /// starts at the next surviving bar; starts are kept sorted and unique.
    fn system_starts_after_structure(&self, bar_pos: &IdMap<BarId, usize>) -> Vec<usize> {
        let mut starts: Vec<usize> = Vec::new();
        for s in &self.systems {
            if let Some(b) = s.bars.iter().find_map(|b| bar_pos.get(b)) {
                starts.push(*b);
            }
        }
        if starts.first() != Some(&0) {
            starts.insert(0, 0);
        }
        starts.sort_unstable();
        starts.dedup();
        starts
    }

    /// A fresh engraving of `doc` with the same partition into systems as `self`: the oracle of
    /// the tests (an incremental update must give exactly what a full engraving gives).
    pub fn rebuilt_like(&self, doc: &Document) -> Self {
        let mut fresh = Self::new(doc, self.view, self.strategy, self.breaking, self.params);
        let starts = self.system_starts();
        fresh.systems =
            fresh.systems_for(&starts, 0, Vec::new(), &IdSet::default(), &mut Stats::default());
        fresh.place_origins();
        fresh
    }

    /// The starts of the current systems (bar indices), for the tests.
    pub fn starts(&self) -> Vec<usize> {
        self.system_starts()
    }

    /// The total number of placed items: what `ui` would record.
    pub fn placed_items(&self) -> usize {
        self.systems.iter().map(|s| s.items.len()).sum()
    }
}
