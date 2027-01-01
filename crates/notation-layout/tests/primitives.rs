// SPDX-License-Identifier: GPL-3.0-or-later

//! The primitives of F2.17b against what engraving guides prescribe, written out by hand so that a
//! change of rule shows up as a changed table here, never silently.
//!
//! Staff positions are half staff spaces up from the bottom line (0 = bottom line, 8 = top line).

#![expect(
    clippy::expect_used,
    reason = "test helpers: an invalid clef or key in a helper fails the test"
)]
#![expect(
    clippy::float_cmp,
    reason = "item coordinates are whole multiples of 1/256 staff space: exact comparison is the \
              point (a position off by one unit must fail)"
)]

use orchestra_core_model::{Clef, ClefSign, Key, Mode, Step, TraditionalKey};
use orchestra_core_time::{Meter, MeterChange, MeterSymbol};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::primitive::{
    Barline, KEY_SIGNATURE_GAP, barline, clef, key_accidentals, key_positions, key_signature,
    staff, time_signature,
};
use orchestra_notation_layout::smufl::{ENGRAVING_DEFAULTS, Glyph};

/// A clef from its sign and line, no octave shift.
fn clef_on(sign: ClefSign, line: u8) -> Clef {
    Clef::new(sign, line, 0).expect("valid clef")
}

/// A major key with `fifths` sharps (positive) or flats (negative).
fn key(fifths: i8) -> Key {
    Key::Traditional(TraditionalKey::new(fifths, Mode::Major).expect("valid key"))
}

#[test]
fn an_item_is_sixteen_bytes() {
    // ADR-0056 EG9: the memory of the caches depends on it.
    assert_eq!(size_of::<Item>(), 16);
}

#[test]
fn the_four_common_clefs_place_their_accidentals_as_engraving_guides_do() {
    // Treble: F5 C5 G5 D5 A4 E5 B4 and B4 E5 A4 D5 G4 C5 F4.
    let treble = key_positions(clef_on(ClefSign::G, 2));
    assert_eq!(treble.0, [8, 5, 9, 6, 3, 7, 4]);
    assert_eq!(treble.1, [4, 7, 3, 6, 2, 5, 1]);
    // Bass: the same shape one line lower; the fifth sharp (A2) in the lowest space and the
    // seventh flat (F2) in the space below the staff.
    let bass = key_positions(clef_on(ClefSign::F, 4));
    assert_eq!(bass.0, [6, 3, 7, 4, 1, 5, 2]);
    assert_eq!(bass.1, [2, 5, 1, 4, 0, 3, -1]);
    // Alto: one position below the treble pattern.
    let alto = key_positions(clef_on(ClefSign::C, 3));
    assert_eq!(alto.0, [7, 4, 8, 5, 2, 6, 3]);
    assert_eq!(alto.1, [3, 6, 2, 5, 1, 4, 0]);
    // Tenor: the sharps start on the lower F (line 2) to avoid a ledger line above the staff:
    // F3 C4 G3 D4 A3 E4 B3; the flats follow the usual shape: B3 E4 A3 D4 G3 C4 F3.
    let tenor = key_positions(clef_on(ClefSign::C, 4));
    assert_eq!(tenor.0, [2, 6, 3, 7, 4, 8, 5]);
    assert_eq!(tenor.1, [5, 8, 4, 7, 3, 6, 2]);
}

#[test]
fn every_clef_keeps_its_key_signature_off_ledger_lines() {
    // The rarer clefs have no rule written in the guides we checked: at least no ledger lines.
    for (sign, lines) in [
        (ClefSign::G, 1..=2),
        (ClefSign::F, 3..=5),
        (ClefSign::C, 1..=5),
    ] {
        for line in lines {
            for octave in -2..=2 {
                let c = Clef::new(sign, line, octave).expect("valid clef");
                let (sharps, flats) = key_positions(c);
                for p in sharps.iter().chain(&flats) {
                    // The mezzo-soprano clef's flats cannot all fit: one may go a step further.
                    assert!((-2..=10).contains(p), "{c:?}: position {p}");
                }
            }
        }
    }
    // Octave clefs use the positions of their plain clef.
    assert_eq!(
        key_positions(Clef::new(ClefSign::G, 2, -1).expect("valid")),
        key_positions(clef_on(ClefSign::G, 2))
    );
}

#[test]
fn keys_beyond_seven_put_the_double_accidentals_last() {
    let treble = clef_on(ClefSign::G, 2);
    // G♯ major: C♯ G♯ D♯ A♯ E♯ B♯ F𝄪, the double sharp where the F sharp would be.
    let (acc, used) = key_accidentals(key(8), treble);
    let steps: Vec<Step> = acc[..used].iter().map(|a| a.step).collect();
    assert_eq!(
        steps,
        [
            Step::C,
            Step::G,
            Step::D,
            Step::A,
            Step::E,
            Step::B,
            Step::F
        ]
    );
    assert!(acc[..6].iter().all(|a| a.glyph == Glyph::AccidentalSharp));
    assert_eq!(acc[6].glyph, Glyph::AccidentalDoubleSharp);
    assert_eq!(acc[6].position, 8, "F double sharp on the F sharp's line");
    // Fourteen sharps: seven double sharps in the order of sharps.
    let (acc, used) = key_accidentals(key(14), treble);
    assert_eq!(used, 7);
    assert!(acc.iter().all(|a| a.glyph == Glyph::AccidentalDoubleSharp));
    assert_eq!(acc[0].step, Step::F);
    // F♭ major (8 flats): E♭ A♭ D♭ G♭ C♭ F♭ B𝄫.
    let (acc, used) = key_accidentals(key(-8), treble);
    assert_eq!(used, 7);
    assert_eq!(acc[0].step, Step::E);
    assert_eq!(acc[6].step, Step::B);
    assert_eq!(acc[6].glyph, Glyph::AccidentalDoubleFlat);
    // C major draws nothing; seven flats draw seven flats.
    assert_eq!(key_accidentals(key(0), treble).1, 0);
    let (acc, used) = key_accidentals(key(-7), treble);
    assert_eq!(used, 7);
    assert!(acc.iter().all(|a| a.glyph == Glyph::AccidentalFlat));
}

#[test]
fn a_key_signature_is_drawn_left_to_right_with_its_gap() {
    let mut out = Vec::new();
    let width = key_signature(&mut out, 10.0, key(2), clef_on(ClefSign::G, 2), None);
    assert_eq!(out.len(), 2);
    let sharp = Glyph::AccidentalSharp.metrics().advance;
    // F♯ on the top line (y = 0), then C♯ in the third space (y = 1.5), downwards from the top.
    assert_eq!((out[0].x(), out[0].y()), (10.0, 0.0));
    assert!((out[1].x() - (10.0 + sharp + KEY_SIGNATURE_GAP)).abs() < 0.01);
    assert_eq!(out[1].y(), 1.5);
    assert!((width - (2.0 * sharp + KEY_SIGNATURE_GAP)).abs() < 0.01);
    // A percussion staff has no key signature.
    let mut out = Vec::new();
    assert_eq!(
        key_signature(&mut out, 0.0, key(3), Clef::PERCUSSION, None),
        0.0
    );
    assert_eq!(out.len(), 0);
}

#[test]
fn clefs_sit_on_their_line() {
    let mut out = Vec::new();
    clef(&mut out, 0.0, clef_on(ClefSign::G, 2), None);
    clef(&mut out, 0.0, clef_on(ClefSign::F, 4), None);
    clef(&mut out, 0.0, clef_on(ClefSign::C, 4), None);
    clef(&mut out, 0.0, Clef::PERCUSSION, None);
    let ys: Vec<f32> = out.iter().map(Item::y).collect();
    // Line 2 is y = 3, line 4 is y = 1, the percussion clef is centred on the middle line.
    assert_eq!(ys, [3.0, 1.0, 1.0, 2.0]);
    assert_eq!(out[0].shape(), Shape::Glyph(Glyph::GClef));
    let mut out = Vec::new();
    clef(
        &mut out,
        0.0,
        Clef::new(ClefSign::G, 2, -1).expect("valid"),
        None,
    );
    assert_eq!(out[0].shape(), Shape::Glyph(Glyph::GClef8vb));
}

#[test]
fn a_staff_is_five_lines_one_space_apart() {
    let mut out = Vec::new();
    assert_eq!(staff(&mut out, 1.0, 20.0, None), 20.0);
    assert_eq!(out.len(), 5);
    for (k, line) in out.iter().enumerate() {
        assert_eq!(line.kind(), ItemKind::StaffLine);
        assert_eq!(line.y(), f32::from(u8::try_from(k).expect("five lines")));
        assert_eq!(line.x(), 1.0);
        assert_eq!(
            line.shape(),
            Shape::Line {
                kind: ItemKind::StaffLine,
                length: 20.0
            }
        );
    }
    assert_eq!(ItemKind::StaffLine.thickness(), 0.13);
}

#[test]
fn time_signatures_stack_their_rows_and_join_additive_groups() {
    // 3+2+2 over 8: five glyphs above (3, plus, 2, plus, 2), one below, both rows centred.
    let meter = Meter::new(&[3, 2, 2], 8).expect("valid meter");
    let mut out = Vec::new();
    let width = time_signature(&mut out, 0.0, &MeterChange::new(meter), None);
    let shapes: Vec<Shape> = out.iter().map(Item::shape).collect();
    assert_eq!(
        shapes,
        [
            Glyph::TimeSig3,
            Glyph::TimeSigPlus,
            Glyph::TimeSig2,
            Glyph::TimeSigPlus,
            Glyph::TimeSig2,
            Glyph::TimeSig8
        ]
        .map(Shape::Glyph)
    );
    assert!(out[..5].iter().all(|i| i.y() == 1.0));
    assert_eq!(out[5].y(), 3.0);
    // The denominator is centred under the wider numerator.
    let eight = Glyph::TimeSig8.metrics().advance;
    assert!((out[5].x() - (width - eight) / 2.0).abs() < 0.01);
    // 12/8: two digits above.
    let mut out = Vec::new();
    let twelve = MeterChange::new(Meter::new(&[12], 8).expect("valid"));
    time_signature(&mut out, 0.0, &twelve, None);
    assert_eq!(out[0].shape(), Shape::Glyph(Glyph::TimeSig1));
    assert_eq!(out[1].shape(), Shape::Glyph(Glyph::TimeSig2));
}

/// C and the cut C are one glyph each, whose ink is centred on the middle line (F2.22b4).
#[test]
fn common_and_cut_time_are_one_sign() {
    for (number, symbol, glyph) in [
        (4, MeterSymbol::Common, Glyph::TimeSigCommon),
        (2, MeterSymbol::Cut, Glyph::TimeSigCutCommon),
    ] {
        let meter = Meter::new(&[number], u16::from(number)).expect("valid meter");
        let mut out = Vec::new();
        let change = MeterChange::new(meter).drawn(symbol);
        let width = time_signature(&mut out, 1.0, &change, None);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].shape(), Shape::Glyph(glyph));
        assert_eq!((out[0].x(), out[0].y()), (1.0, 2.0));
        assert!((width - glyph.metrics().advance).abs() < f32::EPSILON);
    }
}

#[test]
fn barlines_follow_bravuras_engraving_defaults() {
    let d = &ENGRAVING_DEFAULTS;
    let mut out = Vec::new();
    let w = barline(&mut out, 0.0, Barline::Final, &[0.0], None);
    assert!(
        (w - (d.thin_barline_thickness
            + d.thin_thick_barline_separation
            + d.thick_barline_thickness))
            .abs()
            < 0.01
    );
    assert_eq!(out.len(), 2);
    assert_eq!(out[1].kind(), ItemKind::ThickBarline);
    // Across a system of three staves: one line from the first top line to the last bottom line,
    // and repeat dots on every staff.
    let mut out = Vec::new();
    barline(&mut out, 0.0, Barline::RepeatEnd, &[0.0, 8.0, 16.0], None);
    let dots = out
        .iter()
        .filter(|i| i.shape() == Shape::Glyph(Glyph::RepeatDots))
        .count();
    assert_eq!(dots, 3);
    let line = out
        .iter()
        .find(|i| i.kind() == ItemKind::ThinBarline)
        .expect("a thin line");
    assert_eq!(
        line.shape(),
        Shape::Line {
            kind: ItemKind::ThinBarline,
            length: 20.0
        }
    );
}
