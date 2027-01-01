// SPDX-License-Identifier: GPL-3.0-or-later

//! The full preset never changes by accident (ADR-0031 §7).
//!
//! # Why this test exists
//! The phase benchmarks (SCALETTA F1.16c) will measure the full scores, and the regression gate
//! (ADR-0017) compares their instruction counts with the merge base: if the generator changed what
//! it builds, the gate would compare two different inputs. The exact output is therefore pinned
//! here, like the plain preset's; a change must be deliberate, in its own commit, with the two
//! constants below updated and the reason stated.
//!
//! # What is compared
//! The length and the FNV-1a hash of the saved bytes of the two full documents: see
//! `common/mod.rs`.
//!
//! # Where the values come from
//! Computed on 2026-11-07 from the first version of the preset (SCALETTA F1.16b), twice, with the
//! same results: 3 939 noteheads in the normal score, 77 225 in the heavy one (the density the
//! owner chose that day, option A).
//!
//! Updated on 2026-12-06 (F2.19c2a) for the project file's **version 2**, not for the preset: the
//! saved bytes now start with `"orchestra_format": 2`. The lengths are the same, and with that one
//! byte set back to `1` the two hashes are exactly the old ones (`0x94a0_473a_ae4d_a774` and
//! `0xdd40_1214_e95e_fdc3`), checked that day: the scores themselves did not change.
//!
//! Updated on 2026-12-08 (F2.20a2b1) for the **instrument groups** the preset now has (ADR-0058,
//! the owner's choice G6: 4 groups in the normal score, 11 in the heavy one, added last) and the
//! file's **version 3**. Checked that day: with the groups taken out, the counter's next ID
//! lowered by their number and `"orchestra_format": 2`, the bytes give exactly the hashes and
//! lengths of version 2 (`0x21a5_c18e_9523_7821`, 509 739; `0x48d4_5590_1efd_2938`,
//! 11 997 030): nothing but the groups changed.
//!
//! Updated on 2026-12-09 (F2.20a3b) for the **forced breaks** the preset now has (ADR-0059,
//! decision B10: 2 in the normal score, 29 in the heavy one, added last) and the file's
//! **version 4**. Checked that day: with the breaks taken out, the counter's next ID lowered by
//! their number and `"orchestra_format": 3`, the bytes give exactly the hashes and lengths of
//! version 3 (`0x1bca_f706_f626_5b5f`, 510 061; `0x16fd_831a_cbf7_6cbe`, 11 997 837): nothing
//! but the breaks changed.
//!
//! Updated on 2026-12-10 (F2.20b1) for the project file's **version 5** (ADR-0060), not for the
//! preset: the saved bytes now start with `"orchestra_format": 5`. The lengths are the same, and
//! with that one byte set back to `4` the two hashes are exactly the previous ones
//! (`0xae66_6374_f779_536d` and `0x5628_611b_dd10_fd00`), checked that day.
//!
//! Updated on 2026-12-24 (F2.22c2b) for the project file's **version 6** (ADR-0067), not for the
//! preset: the saved bytes now start with `"orchestra_format": 6`. The lengths are the same, and
//! with that one byte set back to `5` the two hashes are exactly the previous ones
//! (`0x9d81_920e_1d20_d4a6` and `0x111f_f264_328e_b661`), checked that day.
//!
//! Updated on 2026-12-27 (F2.22e1) for the project file's **version 7** (ADR-0068), not for the
//! preset, whose instruments are of unknown kind: the saved bytes now start with
//! `"orchestra_format": 7`. The lengths are the same, and with that one byte set back to `6` the
//! two hashes are exactly the previous ones (`0x5368_b719_c18f_c4fb` and
//! `0x0d2e_5b90_8601_6552`), checked that day.
//!
//! Updated on 2026-12-29 (F2.22e3a) for the project file's **version 8** (ADR-0068 AC1), not for the
//! preset, whose instruments have no short names: the lengths are the same, and with the version
//! byte set back to `7` the two hashes are exactly the previous ones (`0xf330_5715_94ed_df94` and
//! `0x198e_9744_a215_e47b`), checked that day.
//!
//! Updated on 2027-01-01 (F2.22b4) for the project file's **version 9** (ADR-0018 §7), not for the
//! preset, whose time signatures are all in numbers: the lengths are the same, and with the version
//! byte set back to `8` the two hashes are exactly the previous ones (`0x8d04_f0cd_6b0b_b411` and
//! `0x7654_9ad9_2a99_0b34`), checked that day.
//!
//! # Cost
//! Dominated by the heavy score: generation and saving take a few seconds in a debug build.

mod common;

use orchestra_test_scores::{Size, full};

/// The normal full score.
#[test]
fn the_normal_full_score_is_unchanged() {
    common::assert_fingerprint(
        "full(Normal)",
        &full(Size::Normal),
        510_187,
        0x7fc9_a104_974e_c8ea,
    );
}

/// The heavy full score.
#[test]
fn the_heavy_full_score_is_unchanged() {
    common::assert_fingerprint(
        "full(Heavy)",
        &full(Size::Heavy),
        11_999_200,
        0x3cae_8ba4_48bf_8415,
    );
}
