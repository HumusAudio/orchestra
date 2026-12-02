// SPDX-License-Identifier: GPL-3.0-or-later

//! # orchestra-invariant — what cannot fail while the program is correct, loud in debug builds
//!
//! Conversions, values and results that **cannot fail** while the program is correct, made loud in
//! debug builds.
//!
//! # Why a crate of its own
//! These rules lived in `orchestra-core-time` (`core-time::invariant`, second codebase review,
//! P1.3) and served only the crates that depend on it. The interface (`orchestra-ui`), the text
//! (`orchestra-text`) and the application had the same kind of "impossible" fallbacks and the
//! same kind of discarded errors, but no access to the rules (`ui` does not depend on `core-time`
//! since the fourth review, C6). The sixth codebase review (P1.2, owner's choice (a)) moved them
//! here, at the bottom of the workspace with no dependency, so every crate can use them.
//!
//! # The problem
//! Library code never panics (CLAUDE.md §4), so a conversion such as `u32::try_from(index)` whose
//! failure would mean a bug still needs a value for the impossible case. Writing
//! `.unwrap_or(0)` gives one, but silently: if the invariant ever breaks, a plausible but wrong
//! value (an octave 0, a tick 0) flows on and nobody notices.
//!
//! # The rule
//! [`convert_or`] keeps the fallback for release builds (no panic for the user) and adds a
//! `debug_assert!`, so every debug build, and therefore every test run, stops at the very
//! conversion that broke, with the value and the caller's location (`#[track_caller]`).
//!
//! # When NOT to use it
//! Only where a failure is a **bug**. Where it is a legitimate input (an absurd hand-built
//! interval that saturates on purpose, a capacity hint, an index turned into a lookup that fails
//! with `None` on its own), keep the plain `unwrap_or`, with a comment saying so.

#![forbid(unsafe_code)]
// No panicking index in library code (CLAUDE.md §4; owner's decision of the sixth codebase review,
// P1.3, extending SCALETTA F0.16's choice for core-time and core-model to every library crate):
// `v[i]` panics when `i` is out of range, so use `get` and handle `None`, or iterate. Tests are
// exempt through clippy.toml.
#![deny(clippy::indexing_slicing)]

use core::fmt::{Debug, Display};

/// Converts `value` with `TryFrom`; if that fails, which must never happen while the program is
/// correct, returns `fallback` in release builds and fails a `debug_assert!` in debug builds.
///
/// `#[track_caller]` makes the assertion message point at the caller's line, not at this
/// function, so a failing test names the broken conversion directly.
///
/// # Complexity
/// O(1) plus the cost of the conversion; the assertion is compiled out of release builds.
#[track_caller]
#[inline]
pub fn convert_or<T, U>(value: T, fallback: U) -> U
where
    T: Copy + Debug,
    U: TryFrom<T>,
{
    let converted = U::try_from(value);
    debug_assert!(
        converted.is_ok(),
        "a conversion that cannot fail did: {value:?} (an invariant is broken)"
    );
    converted.unwrap_or(fallback)
}

/// Returns `value` when `holds` is true; otherwise, which must never happen while the program is
/// correct, returns `fallback` in release builds and fails a `debug_assert!` in debug builds. The
/// same rule as [`convert_or`] for an `Option` produced by a constructor that may refuse its input
/// (for example an alteration outside the supported range).
///
/// # Complexity
/// O(1).
#[track_caller]
#[inline]
pub fn some_or<T>(value: Option<T>, fallback: T) -> T {
    debug_assert!(
        value.is_some(),
        "a value that is always present was missing (an invariant is broken)"
    );
    value.unwrap_or(fallback)
}

/// The value of `result`, or `None` when it is an error, which must never happen while the
/// program is correct: a failed `debug_assert!` in debug builds, with the error and the caller's
/// location, and `None` in release builds, so the caller goes on as if the call had done nothing.
///
/// For calls whose only errors are bugs of ours: the interface's `UiError` (an unknown widget, the
/// root removed) when the application asks for a dialog, a focus or a widget it has just made.
/// Until the sixth codebase review (P1.1) the application discarded those results with
/// `let _ =`, so a dialog that failed to open left no trace anywhere. Where an error is a
/// legitimate outcome (a widget removed by the user since), the caller handles it, or discards it
/// with a comment saying so.
///
/// # Complexity
/// O(1); the assertion is compiled out of release builds.
#[track_caller]
#[inline]
pub fn ok_or_bug<T, E: Display>(result: Result<T, E>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            debug_assert!(
                false,
                "a call that cannot fail did: {error} (an invariant is broken)"
            );
            None
        }
    }
}

/// [`some_or`] as a method of `Option`, for the end of a chain: `text.get(range).some_or("")`
/// instead of `text.get(range).unwrap_or_default()` where the range is always inside the text
/// while the program is correct (seventh codebase review, R1.3). The ban on panicking indexes
/// (P1.3 of the sixth review) turned many `v[a..b]` into `v.get(a..b)`; where the range is an
/// invariant of ours, the plain `unwrap_or(&[])` would hide a broken one as an empty slice, so
/// these stop debug builds at the caller's line, like [`some_or`].
pub trait SomeOr<T> {
    /// The value, or `fallback` in release builds (a failed `debug_assert!` in debug builds) when
    /// it is missing, which must never happen while the program is correct. O(1).
    fn some_or(self, fallback: T) -> T;

    /// The value, or `T::default()` in release builds (a failed `debug_assert!` in debug builds)
    /// when it is missing. O(1) plus the default.
    fn some_or_default(self) -> T
    where
        T: Default;
}

impl<T> SomeOr<T> for Option<T> {
    #[track_caller]
    #[inline]
    fn some_or(self, fallback: T) -> T {
        some_or(self, fallback)
    }

    #[track_caller]
    #[inline]
    fn some_or_default(self) -> T
    where
        T: Default,
    {
        debug_assert!(
            self.is_some(),
            "a value that is always present was missing (an invariant is broken)"
        );
        self.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    //! The fallback is returned only in release builds; in debug builds a failure panics.

    use super::*;

    /// A successful conversion returns the converted value.
    #[test]
    fn a_valid_conversion_converts() {
        assert_eq!(convert_or(300_i64, 0_u16), 300);
        assert_eq!(some_or(Some(3), 0), 3);
    }

    /// A failing conversion is caught in debug builds (the tests run in debug).
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "an invariant is broken")]
    fn a_failing_conversion_is_caught() {
        let _ = convert_or(-1_i64, 0_u16);
    }

    /// A successful result gives its value.
    #[test]
    fn a_successful_result_gives_its_value() {
        assert_eq!(ok_or_bug::<u8, &str>(Ok(3)), Some(3));
    }

    /// A failed result is caught in debug builds.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "an invariant is broken")]
    fn a_failed_result_is_caught() {
        let _ = ok_or_bug::<u8, &str>(Err("no widget"));
    }

    /// The method form gives the value when it is there.
    #[test]
    fn the_method_form_gives_the_value() {
        let text = "abc";
        assert_eq!(text.get(1..).some_or(""), "bc");
        assert_eq!(Some(4_u8).some_or_default(), 4);
    }

    /// The method form is caught in debug builds too.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "an invariant is broken")]
    fn the_method_form_is_caught() {
        let _ = "abc".get(5..).some_or_default();
    }

    /// A missing value is caught in debug builds.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "an invariant is broken")]
    fn a_missing_value_is_caught() {
        let _ = some_or(None, 0_u8);
    }
}
