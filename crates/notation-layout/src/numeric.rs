// SPDX-License-Identifier: GPL-3.0-or-later

//! # Deterministic numbers (ADR-0056 EG8)
//!
//! The layout must give the same numbers on Linux, Windows and macOS, so that the engraving looks
//! identical everywhere (CLAUDE.md §6) and golden tests can compare exactly. Correctly rounded
//! IEEE-754 operations (`+ − × ÷`, `sqrt`, comparisons) already do; the platforms' transcendental
//! functions (`log2`, `pow`, `sin`…) do not, because each comes from a different math library.
//! The functions here are written with basic operations only. Rust never contracts `a * b + c`
//! into a fused multiply-add on its own, so their results are the same bits on every target.

/// log₂ of a positive, normal `f32`, from basic operations only.
///
/// # How
/// x = 2ᵉ · m with m in [1, 2), read from the bits; log₂ m = (2 / ln 2) · atanh t with
/// t = (m − 1)/(m + 1) in [0, 1/3), and atanh t = t + t³/3 + t⁵/5 + t⁷/7 + t⁹/9 + …; five terms
/// leave an error below 2·10⁻⁶ (checked against the platform's `log2` in the tests, on the
/// spacing's range), far below anything a spacing can show. About fifteen floating-point
/// operations, O(1).
///
/// # Domain
/// Meant for the ratios of durations of the spacing formula (ADR-0056 R1): positive, normal
/// numbers. Zero, negative, subnormal, infinite or NaN inputs give a meaningless finite result
/// rather than a panic; callers never pass them.
#[must_use]
pub(crate) fn log2(x: f32) -> f32 {
    let bits = x.to_bits();
    // The biased exponent of a normal f32 is in bits 23..31; 127 is the bias.
    #[expect(
        clippy::cast_possible_wrap,
        reason = "an 8-bit field (0..=255) always fits an i32"
    )]
    let exponent = ((bits >> 23) & 0xff) as i32 - 127;
    // Keep the mantissa and force the exponent of 1.0: m in [1, 2).
    let m = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000);
    let t = (m - 1.0) / (m + 1.0);
    let t2 = t * t;
    let series = t * (1.0 + t2 * (1.0 / 3.0 + t2 * (1.0 / 5.0 + t2 * (1.0 / 7.0 + t2 / 9.0))));
    // 2 / ln 2 = 2 · log₂ e (the standard constant, the same bits everywhere); the exponent is
    // exact in f32 (|e| ≤ 127).
    #[expect(
        clippy::cast_precision_loss,
        reason = "|exponent| ≤ 127 is exact in f32"
    )]
    let e = exponent as f32;
    e + series * core::f32::consts::LOG2_E * 2.0
}

#[cfg(test)]
mod tests {
    use super::log2;

    /// Our log2 against the platform's on the spacing's range (ratios of note values, from a
    /// 1024th to a maxima over an eighth, and the steps in between).
    #[test]
    fn log2_matches_the_platform_closely() {
        for k in 1..=4096_u16 {
            let x = f32::from(k) / 64.0;
            let ours = log2(x);
            let platform = x.log2();
            assert!(
                (ours - platform).abs() < 2e-6,
                "log2({x}): {ours} vs {platform}"
            );
        }
        // Exact on powers of two (the exponent alone).
        assert_eq!(log2(0.125), -3.0);
        assert_eq!(log2(8.0), 3.0);
    }
}
