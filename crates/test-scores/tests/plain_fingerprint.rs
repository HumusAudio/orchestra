// SPDX-License-Identifier: GPL-3.0-or-later

//! The plain preset never changes by accident (ADR-0031 §6–§7).
//!
//! # Why this test exists
//! The benchmarks of `core-model`, `io` and `playback` measure the plain scores, and the regression
//! gate (ADR-0017) compares their instruction counts with the merge base. If the generator changed
//! what it builds, the gate would compare two different inputs and its verdict would mean nothing,
//! while the memory ceilings of `core-model`'s tests would silently refer to another score. So the
//! exact output is pinned here: a change to it must be deliberate, made in its own commit, with
//! the four constants below updated and the reason stated (ADR-0031 §7).
//!
//! # What is compared
//! The length and the FNV-1a hash of the saved bytes of each of the four plain documents (two
//! sizes, with and without the editing instrument): see `common/mod.rs`.
//!
//! # Where the values come from
//! They were computed on 2026-11-07 twice: with this crate, and with the generator as it was on
//! `main` before the move (`crates/core-model/tests/common/score.rs`, commit 02d7ec8), giving the
//! same four results. That is the proof that the move of SCALETTA F1.16 changed nothing.
//!
//! Updated on 2026-12-06 (F2.19c2a) for the project file's **version 2**, not for the preset: the
//! saved bytes now start with `"orchestra_format": 2`. The lengths are the same, and with that one
//! byte set back to `1` the four hashes are exactly the old ones (`0xfd09_bbc1_911d_e245`,
//! `0x5969_b934_d135_b9d9`, `0xf9ce_11b2_dd09_4128`, `0x6175_3e54_a2cb_4dc0`), checked that day.
//!
//! Updated on 2026-12-08 (F2.20a2b1) for the file's **version 3** (ADR-0058), not for the preset,
//! which has no instrument groups: with `"orchestra_format": 2` the four hashes are exactly those
//! of version 2 (`0x6e81_187f_bc38_656c`, `0x493d_77c6_00b6_d8e6`, `0xd2bf_b83d_c69d_66f3`,
//! `0xb5ce_5440_d9a1_8f7f`), checked that day; the lengths did not change.
//!
//! Updated on 2026-12-09 (F2.20a3b) for the file's **version 4** (ADR-0059), not for the preset,
//! which has no forced breaks: with `"orchestra_format": 3` the four hashes are exactly those of
//! version 3 (`0x277b_f61b_c4b0_d29b`, `0x638a_a2f2_1834_036f`, `0xff33_8b3b_7328_cdd2`,
//! `0x47bc_29ed_e267_49da`), checked that day; the lengths did not change.
//!
//! Updated on 2026-12-10 (F2.20b1) for the file's **version 5** (ADR-0060): with the byte set
//! back to `4` the four hashes are exactly those of version 4 (`0x664c_f343_04ef_81fa`,
//! `0x2fc8_28a6_2fcd_dce4`, `0x0cde_da71_20d1_973d`, `0x5817_6af0_8af1_14f1`), checked that day;
//! the lengths did not change.
//!
//! Updated on 2026-12-24 (F2.22c2b) for the file's **version 6** (ADR-0067), not for the preset,
//! which has no stem choices: with the byte set back to `5` the four hashes are exactly those of
//! version 5 (`0x350c_d64d_ff3e_11e9`, `0x738d_208d_e592_9ba5`, `0x3a7b_f1bc_b620_9a9c`,
//! `0xf27c_dc17_ebdc_463c`), checked that day; the lengths did not change.
//!
//! Updated on 2026-12-27 (F2.22e1) for the file's **version 7** (ADR-0068), not for the preset,
//! whose instruments are of unknown kind: with the byte set back to `6` the four hashes are
//! exactly those of version 6 (`0x3f77_43cf_be5e_7970`, `0xcf13_0f6b_7ed8_5272`,
//! `0xdfe9_8a99_3c50_33a7`, `0x87d5_ffa7_7ab6_5ccb`), checked that day; the lengths did not change.
//!
//! Updated on 2026-12-29 (F2.22e3a) for the file's **version 8** (ADR-0068 AC1), not for the preset,
//! whose instruments have no short names: with the byte set back to `7` the four hashes are
//! exactly those of version 7 (`0x523a_0160_c789_9cdf`, `0xef98_e7fe_8754_889b`,
//! `0x9f15_f7dc_5e62_cbf6`, `0x5c96_1de4_c7bb_2156`), checked that day; the lengths did not change.
//!
//! Updated on 2027-01-01 (F2.22b4) for the file's **version 9** (ADR-0018 §7), not for the preset,
//! whose time signatures are all in numbers: with the byte set back to `8` the four hashes are
//! exactly those of version 8 (`0x400b_a93d_e9b7_517e`, `0x9234_7c09_2ec9_3470`,
//! `0xf340_586b_c241_0501`, `0x96fc_a5c6_9e76_5ffd`), checked that day; the lengths did not change.
//!
//! # Cost
//! Linear in the size of the documents: the heavy ones take most of the time (about 7 seconds in
//! a debug build on the development machine, generation and saving together).

mod common;

use orchestra_test_scores::{Instruments, Size, plain};

/// Asserts the fingerprint of the plain score of `size` with these `instruments`.
fn assert_fingerprint(size: Size, instruments: Instruments, len: usize, hash: u64) {
    let name = format!("plain({size:?}, {instruments:?})");
    common::assert_fingerprint(&name, &plain(size, instruments), len, hash);
}

/// The normal score, without and with the editing instrument.
#[test]
fn the_normal_plain_score_is_unchanged() {
    assert_fingerprint(
        Size::Normal,
        Instruments::Plain,
        836_643,
        0xf08b_06b4_99d9_9ecd,
    );
    assert_fingerprint(
        Size::Normal,
        Instruments::WithEditing,
        836_998,
        0x8d60_4a77_3880_6ee1,
    );
}

/// The heavy score, without and with the editing instrument.
#[test]
fn the_heavy_plain_score_is_unchanged() {
    assert_fingerprint(
        Size::Heavy,
        Instruments::Plain,
        25_361_550,
        0x8eda_90d5_7fff_ef10,
    );
    assert_fingerprint(
        Size::Heavy,
        Instruments::WithEditing,
        25_361_910,
        0xe450_550d_66f4_a4c8,
    );
}

/// The generator is deterministic within one run too: two calls give equal documents. (Equality
/// of documents is the model's own `PartialEq`, IDs included.)
#[test]
fn two_calls_give_the_same_document() {
    assert_eq!(
        plain(Size::Normal, Instruments::WithEditing),
        plain(Size::Normal, Instruments::WithEditing)
    );
}
