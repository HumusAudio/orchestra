// SPDX-License-Identifier: GPL-3.0-or-later

//! # S2 — the columns of a bar: springs, rods and the space–force function (step F2.18b1)
//!
//! [`BarColumns::build`] merges the cells of every staff of one bar (S1, [`crate::cell`]) into one
//! row of **rhythmic columns** (every offset where something starts on some staff) and puts a
//! **spring** after each column (ADR-0056 EG1, rules R1–R2):
//!
//! - **Natural length (Gourlay).** The spring from column k to column k + 1 covers `ds`, the time
//!   between them (to the barline for the last one). It is governed by `d`, the **shortest
//!   duration sounding** at column k on any staff, notes held from earlier columns included
//!   (decision T2). Its length under force 1 is `ds / d · space(d)`, with
//!   `space(d) = s₀ · (1 + a · log₂(d / d₀))`, `a` = the contrast of the [`SpacingRule`],
//!   `s₀` = [`SPACE_REFERENCE`],
//!   `d₀` = an eighth for the whole score ([`reference_duration`]). Under force F it is F times
//!   that, so `inv` = the length per unit of force.
//! - **Rods (Haken & Blostein).** Each staff needs room between two of *its* consecutive columns:
//!   the right extent of the first, the left extent of the second and the padding of the
//!   [`SpacingRule`]. When another
//!   staff has columns in between, the rod spans several springs (decision T1). A rod over one
//!   spring becomes that spring's minimum length; a rod over several is met by the force `F_r` that
//!   stretches the chain to it, and each spring of the chain gets `F_r · inv` as its minimum
//!   (Haken and Blostein's way, as Renz 2002 §4.5.1 describes it). So every spring is
//!   `length(F) = max(min, F · inv)`.
//!
//! The bar's width under a force is then `lead + Σ max(min_k, F · inv_k)`, piecewise linear in F.
//! With the springs' thresholds `min / inv` sorted once and two prefix sums, [`BarColumns::width`]
//! answers in **O(log s)** for s springs: the breaking of F2.20 asks it many times per bar.
//!
//! ## The document's spacing (F2.20b2, ADR-0060)
//! The global spacing of the document (`Spacing`: density, contrast, padding) and the factor of
//! each bar (`SpacingFactor`) reach the columns in two ways, because they act differently:
//!
//! - **Contrast and padding change the shape** of the springs: the contrast enters `space(d)`,
//!   the padding every rod. They are a [`SpacingRule`] given to [`BarColumns::build`], so a change
//!   of either builds the columns of every bar again (from the cells, which stay valid).
//! - **The density and the bar's factor only scale** every `inv` of the bar by the same number
//!   `k` (their product, [`scale_of`]). Scaling every `inv` by `k` leaves every minimum as it
//!   was: a one-spring rod does not read `inv`, and a chain rod is met by the force
//!   `rod / Σ k·inv`, which gives each spring `k·inv · rod / Σ k·inv = inv · rod / Σ inv`, the same
//!   minimum. Every threshold `min / (k·inv)` is then divided by `k`, so the bar's width under
//!   force F with the scale is **exactly** its width under force k·F without it. The columns keep
//!   their springs unscaled and a `scale` that every reading applies to the force
//!   ([`BarColumns::set_scale`], option B of the analysis of F2.20b2, ADR-0060 SP8's precision):
//!   a change of a passage's factor costs O(1) per bar, with no cell read and no rounding piled
//!   up by scaling back and forth. Scaling the springs themselves (option A) would have built the
//!   columns of every bar of the passage again, for the same widths.
//!
//! ## Cost of `build`
//! O(c log c + Σ spans · c) for c merged columns: one sort of the offsets, then for each column the
//! shortest sounding span on each staff (a bar has a few dozen spans). No cache here: the
//! incremental engine of F2.18b2 keeps one `BarColumns` per bar.

use orchestra_core_model::{Spacing, SpacingFactor};
use orchestra_core_time::{Duration, Rational};

use crate::cell::Cell;
use crate::numeric::log2;

/// Gourlay's `s₀`, staff spaces: the space after a note of the reference duration (R1). Started
/// at LilyPond's 2.4; tuned by the owner's eye (F2.18c1) to 2.0: an eighth gets 2.0, a quarter
/// 3.4, a half 4.8, a whole note 6.2.
pub const SPACE_REFERENCE: f32 = 2.0;

/// The smallest space a duration gets from the formula, as a fraction of `s₀`: very short notes
/// (a 64th is three halvings below the eighth: 1 − 1.8 < 0) would otherwise get a negative or zero
/// spring. Their rods still give them room (R2: "never less than their rods").
const SPACE_FLOOR: f32 = 0.1;

/// What of the document's spacing shapes the springs (ADR-0060 SP1, SP8): the contrast and the
/// padding, in staff-space units. The density is not here: it only scales the springs, and goes
/// into each bar's scale with the bar's factor ([`scale_of`]).
///
/// The defaults are the values tuned in F2.18c1 (ADR-0056 R1), now kept by the document as
/// `Spacing::DEFAULT`: Gourlay's `a` = 0.7 (started at LilyPond's 0.6; quarters closer, eighths
/// and sixteenths a little wider) and a padding of 0.45 staff spaces between the ink of two
/// columns (decision T3; started at 0.3, which held sixteenths at their rods too tightly).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpacingRule {
    /// Gourlay's `a`: each doubling of a duration adds `a · s₀` of space. Between 0.30 and 1.00.
    pub contrast: f32,
    /// The minimum gap between the ink of two neighbouring columns of a staff, staff spaces.
    /// Between 0.20 and 1.00.
    pub padding: f32,
}

impl SpacingRule {
    /// The rule of a document's spacing: the hundredths of the model turned into numbers.
    ///
    /// # Exactness
    /// Each value is a whole number of hundredths (at most 100) divided by 100: both operands are
    /// exact in `f32` and IEEE division is correctly rounded, so the result is the `f32` nearest
    /// to the decimal value, the same bits on every platform (ADR-0056 EG8), and the default
    /// gives exactly the literals 0.7 and 0.45 used before F2.20b2 (the golden numbers of
    /// F2.18c2 do not move). O(1).
    #[must_use]
    pub fn of(spacing: Spacing) -> Self {
        Self {
            contrast: f32::from(spacing.contrast()) / 100.0,
            padding: f32::from(spacing.padding()) / 100.0,
        }
    }
}

impl Default for SpacingRule {
    /// The rule of `Spacing::DEFAULT` (the document's default, one source of truth).
    fn default() -> Self {
        Self::of(Spacing::DEFAULT)
    }
}

/// The scale of a bar's springs: the density times the bar's factor (ADR-0060 SP3, SP8), 1.0 for
/// the defaults.
///
/// # Exactness
/// The product of the two hundredths is a whole number at most 40 000, exact in `f32`; one
/// correctly rounded division by 10 000 gives the same bits everywhere, and exactly 1.0 when both
/// are 100. Between 0.25 and 4.0. O(1).
#[must_use]
pub fn scale_of(density: SpacingFactor, bar: SpacingFactor) -> f32 {
    let product = u32::from(density.hundredths()) * u32::from(bar.hundredths());
    // At most 200 · 200 = 40 000 < 2²⁴: exactly representable.
    #[expect(
        clippy::cast_precision_loss,
        reason = "the product is at most 40 000, exact in f32"
    )]
    let product = product as f32;
    product / 10_000.0
}

/// The reference duration `d₀` (ADR-0056 R2): an eighth note, for the whole score.
#[must_use]
pub fn reference_duration() -> Duration {
    // 1/8 is a valid fraction: `Rational::new` cannot fail here; the fallback keeps library code
    // free of panics and is never taken.
    Duration::from_rational(Rational::new(1, 8).unwrap_or(Rational::ONE))
}

/// A duration in whole notes as an `f32`: the quotient of two integers, correctly rounded, so the
/// same bits on every platform (ADR-0056 EG8).
pub(crate) fn whole_notes(d: Duration) -> f32 {
    let r = d.as_rational();
    #[expect(
        clippy::cast_precision_loss,
        reason = "note values have small numerators and denominators, exact in f32"
    )]
    let value = r.numerator() as f32 / r.denominator() as f32;
    value
}

/// Gourlay's space for a duration (R1), staff spaces, never below the floor; `contrast` is
/// Gourlay's `a` ([`SpacingRule::contrast`]). O(1).
#[must_use]
pub fn space(d: Duration, contrast: f32) -> f32 {
    let ratio = whole_notes(d) / whole_notes(reference_duration());
    (SPACE_REFERENCE * (1.0 + contrast * log2(ratio))).max(SPACE_FLOOR * SPACE_REFERENCE)
}

/// A spring between two columns: its length under force F is `max(min, F · inv)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    /// Length per unit of force, staff spaces (the inverse of Gourlay's spring constant).
    pub inv: f32,
    /// The minimum length the rods impose, staff spaces.
    pub min: f32,
}

impl Spring {
    /// The spring's length under force `force`.
    #[must_use]
    pub fn length(&self, force: f32) -> f32 {
        self.min.max(force * self.inv)
    }
}

/// The S2 entry of one bar: its merged columns, its springs and its space–force function.
#[derive(Debug, Clone, PartialEq)]
pub struct BarColumns {
    /// The merged column offsets, ascending.
    pub offsets: Vec<Duration>,
    /// One spring after each column; the last one ends at the barline. **Unscaled**: a spring's
    /// length in the bar is `spring.length(force · scale)` (module docs, "The document's
    /// spacing"); [`BarColumns::column_x`] applies the scale.
    pub springs: Vec<Spring>,
    /// Room before the first column's x, staff spaces: the widest left extent among the first
    /// columns of the staves (accidentals), so the bar's prefix is measured from ink to ink.
    pub lead: f32,
    /// `Some(width)` when every staff of the bar holds only a whole-bar rest (`width`: the widest
    /// rest's ink). The placement centres each staff's whole-bar rest on its own (R8, `line`);
    /// this tells the breaking of F2.20 that the bar is empty music.
    pub centred: Option<f32>,
    /// The springs' thresholds `min / inv`, ascending: under a force above a threshold the spring
    /// is longer than its minimum.
    thresholds: Vec<f32>,
    /// `prefix_inv[m]`: the sum of `inv` of the first m springs in threshold order.
    prefix_inv: Vec<f32>,
    /// `suffix_min[m]`: the sum of `min` of the springs after the first m in threshold order.
    suffix_min: Vec<f32>,
    /// The density times the bar's factor ([`scale_of`]): every reading multiplies the force by
    /// it, which is the same as multiplying every `inv` (module docs). 1.0 after `build`.
    scale: f32,
}

/// The shortest duration sounding at `at` on one staff: the shortest span that started at or
/// before `at` and has not ended. `None` if nothing sounds.
fn shortest_sounding(cell: &Cell, at: Duration) -> Option<Duration> {
    cell.spans
        .iter()
        .filter(|span| {
            cell.columns.get(usize::from(span.column)).is_some_and(|c| {
                c.offset <= at && c.offset.checked_add(span.length).is_ok_and(|end| end > at)
            })
        })
        .map(|span| span.length)
        .min()
}

impl BarColumns {
    /// Builds the columns of a bar from its cells (one per staff, top to bottom) and its length,
    /// with the contrast and padding of `rule`, at scale 1.0 ([`Self::set_scale`] gives the
    /// density and the bar's factor).
    #[must_use]
    pub fn build(cells: &[&Cell], bar_length: Duration, rule: SpacingRule) -> Self {
        // The merged offsets: every column of every staff, once.
        let mut offsets: Vec<Duration> = cells
            .iter()
            .flat_map(|c| c.columns.iter().map(|col| col.offset))
            .collect();
        offsets.sort_unstable();
        offsets.dedup();
        if offsets.is_empty() {
            // An empty bar still has one column, where a whole-bar rest would be.
            offsets.push(Duration::ZERO);
        }

        // Natural springs (Gourlay).
        let mut springs: Vec<Spring> = Vec::with_capacity(offsets.len());
        for (k, &at) in offsets.iter().enumerate() {
            let next = offsets.get(k + 1).copied().unwrap_or(bar_length);
            let ds = next.checked_sub(at).unwrap_or(Duration::ZERO);
            let d = cells
                .iter()
                .filter_map(|c| shortest_sounding(c, at))
                .min()
                .unwrap_or(ds);
            let inv = if d.is_zero() || ds.is_zero() {
                0.0
            } else {
                whole_notes(ds) / whole_notes(d) * space(d, rule.contrast)
            };
            springs.push(Spring { inv, min: 0.0 });
        }

        // Rods, staff by staff (T1). `index` maps an offset to its merged column.
        let index = |offset: Duration| offsets.binary_search(&offset).ok();
        let last_spring = springs.len();
        let mut chains: Vec<(usize, usize, f32)> = Vec::new(); // springs [from, to), rod length
        let mut lead: f32 = 0.0;
        let mut centred = None;
        for cell in cells {
            let mut previous: Option<(usize, f32)> = None;
            for column in &cell.columns {
                let Some(k) = index(column.offset) else {
                    continue;
                };
                if let Some((a, right)) = previous {
                    chains.push((a, k, right + column.left + rule.padding));
                } else {
                    lead = lead.max(column.left);
                }
                previous = Some((k, column.right));
                if column.centred && cell.columns.len() == 1 {
                    centred = Some(column.right);
                }
            }
            // The last column to the barline.
            if let Some((a, right)) = previous {
                chains.push((a, last_spring, right + rule.padding));
            }
        }
        // Only a bar where every staff rests for the whole bar is centred.
        if cells
            .iter()
            .any(|c| c.columns.iter().any(|col| !col.centred))
        {
            centred = None;
        }
        apply_rods(&mut springs, &chains);

        let (thresholds, prefix_inv, suffix_min) = space_force(&springs);
        Self {
            offsets,
            springs,
            lead,
            centred,
            thresholds,
            prefix_inv,
            suffix_min,
            scale: 1.0,
        }
    }

    /// The scale of the bar's springs ([`scale_of`]). O(1).
    #[must_use]
    pub const fn scale(&self) -> f32 {
        self.scale
    }

    /// Sets the scale of the bar's springs (the density times the bar's factor, [`scale_of`]);
    /// returns whether it changed. Nothing else is touched: the readings apply it (module docs).
    /// A scale that is not positive and finite is ignored (never from [`scale_of`], which gives
    /// 0.25..=4.0): the readings divide by it. O(1).
    pub fn set_scale(&mut self, scale: f32) -> bool {
        if !(scale.is_finite() && scale > 0.0) || scale.to_bits() == self.scale.to_bits() {
            return false;
        }
        self.scale = scale;
        true
    }

    /// The bar's width from its first column's lead to the barline, under `force`, staff spaces.
    /// O(log s): one binary search in the thresholds.
    #[must_use]
    pub fn width(&self, force: f32) -> f32 {
        // The scaled bar under `force` is the unscaled bar under `force · scale` (module docs).
        let force = force * self.scale;
        let m = self.thresholds.partition_point(|t| *t <= force);
        let stretched = self.prefix_inv.get(m).copied().unwrap_or(0.0);
        let at_minimum = self.suffix_min.get(m).copied().unwrap_or(0.0);
        self.lead + force * stretched + at_minimum
    }

    /// How fast the bar widens just **below** `force`: the sum of `inv` of the springs already
    /// stretched there (threshold strictly below `force`), staff spaces per unit of force. The
    /// left derivative of [`Self::width`], which the exact force solve of the breaking follows
    /// down from the right (F2.20a3a, module [`crate::breaking`]). O(log s).
    #[must_use]
    pub fn stretch_below(&self, force: f32) -> f32 {
        // d/dF of w(F · k) is k · w'(F · k): the unscaled slope at the scaled force, times k.
        let m = self.thresholds.partition_point(|t| *t < force * self.scale);
        self.scale * self.prefix_inv.get(m).copied().unwrap_or(0.0)
    }

    /// How fast the bar widens above every threshold: the sum of `inv` of every spring that can
    /// stretch. O(1).
    #[must_use]
    pub fn stretch_total(&self) -> f32 {
        self.scale * self.prefix_inv.last().copied().unwrap_or(0.0)
    }

    /// The highest finite threshold: above it every spring that can stretch does, and the width
    /// is linear in the force. 0 for a bar without springs. O(log s) (springs that never stretch
    /// have an infinite threshold and sort last).
    #[must_use]
    pub fn last_threshold(&self) -> f32 {
        let finite = self.thresholds.partition_point(|t| t.is_finite());
        finite
            .checked_sub(1)
            .and_then(|i| self.thresholds.get(i))
            // The scaled bar reaches the unscaled threshold t at the force t / k. The scale is
            // positive (`set_scale` refuses anything else).
            .map_or(0.0, |t| t / self.scale)
    }

    /// The x of every column under `force`, from the bar's spacing origin (the lead is included:
    /// the first column is at `lead`), into `out` (cleared first). O(c).
    pub fn column_x(&self, force: f32, out: &mut Vec<f32>) {
        out.clear();
        let force = force * self.scale;
        let mut x = self.lead;
        for spring in &self.springs {
            out.push(x);
            x += spring.length(force);
        }
    }

    /// The index of the column at `offset`, if any. O(log c).
    #[must_use]
    pub fn index_of(&self, offset: Duration) -> Option<usize> {
        self.offsets.binary_search(&offset).ok()
    }
}

/// Applies the rods to the springs (Haken and Blostein): a rod over one spring is its minimum; a
/// rod over a chain gives each spring of the chain the length it has under the force that
/// stretches the chain's natural lengths to the rod. Single-spring rods first, so the chains see
/// them. O(rods × chain length).
fn apply_rods(springs: &mut [Spring], chains: &[(usize, usize, f32)]) {
    for &(from, to, rod) in chains.iter().filter(|(a, b, _)| b - a == 1) {
        if let Some(s) = springs.get_mut(from) {
            s.min = s.min.max(rod);
            let _ = to;
        }
    }
    for &(from, to, rod) in chains.iter().filter(|(a, b, _)| b - a > 1) {
        let Some(chain) = springs.get_mut(from..to) else {
            continue;
        };
        let current: f32 = chain.iter().map(|s| s.min).sum();
        if current >= rod {
            continue;
        }
        let total_inv: f32 = chain.iter().map(|s| s.inv).sum();
        if total_inv <= 0.0 {
            // No stretchable spring: give the deficit to the first one.
            if let Some(first) = chain.first_mut() {
                first.min += rod - current;
            }
            continue;
        }
        let force = rod / total_inv;
        for s in chain {
            s.min = s.min.max(force * s.inv);
        }
    }
}

/// The space–force tables of a set of springs: thresholds sorted ascending, the prefix sums of
/// `inv` and the suffix sums of `min` in that order. O(s log s).
fn space_force(springs: &[Spring]) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut order: Vec<Spring> = springs.to_vec();
    // A spring that never stretches (inv 0) has an infinite threshold: it stays at its minimum.
    let threshold = |s: &Spring| {
        if s.inv > 0.0 {
            s.min / s.inv
        } else {
            f32::INFINITY
        }
    };
    order.sort_by(|a, b| threshold(a).total_cmp(&threshold(b)));
    let thresholds: Vec<f32> = order.iter().map(threshold).collect();
    let mut prefix_inv = Vec::with_capacity(order.len() + 1);
    let mut sum = 0.0;
    prefix_inv.push(sum);
    for s in &order {
        sum += s.inv;
        prefix_inv.push(sum);
    }
    let mut suffix_min = vec![0.0; order.len() + 1];
    let mut sum = 0.0;
    for (slot, s) in suffix_min.iter_mut().rev().skip(1).zip(order.iter().rev()) {
        sum += s.min;
        *slot = sum;
    }
    (thresholds, prefix_inv, suffix_min)
}
