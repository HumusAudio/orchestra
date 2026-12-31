// SPDX-License-Identifier: GPL-3.0-or-later

//! GENERATED from `assets/fonts/bravura/Bravura.json` by `tests/smufl_table.rs`
//! (`write_smufl_table`): never edit it by hand. What the numbers mean, their units and
//! axes: the documentation of the parent module, `smufl`.

use super::{Anchor, BBox, EngravingDefaults, Glyph, GlyphMetrics, Point, anchors};

/// The version of `Bravura.json` this table was generated from (its `fontVersion`).
pub const BRAVURA_VERSION: &str = "1.482";

/// One entry per [`Glyph`], in the order of `Glyph::ALL` (the index is the variant's
/// discriminant). A `static`: one copy in the binary.
pub(super) static METRICS: [GlyphMetrics; Glyph::COUNT] = [
    // gClef
    GlyphMetrics::new(
        2.684,
        BBox {
            sw: Point::new(0.0, -2.632),
            ne: Point::new(2.684, 4.392),
        },
        anchors(&[]),
    ),
    // gClef15mb
    GlyphMetrics::new(
        2.684,
        BBox {
            sw: Point::new(0.0, -3.524),
            ne: Point::new(2.684, 4.392),
        },
        anchors(&[]),
    ),
    // gClef8vb
    GlyphMetrics::new(
        2.656,
        BBox {
            sw: Point::new(0.0, -3.512),
            ne: Point::new(2.684, 4.392),
        },
        anchors(&[]),
    ),
    // gClef8va
    GlyphMetrics::new(
        2.684,
        BBox {
            sw: Point::new(0.0, -2.632),
            ne: Point::new(2.684, 5.28),
        },
        anchors(&[]),
    ),
    // gClef15ma
    GlyphMetrics::new(
        2.684,
        BBox {
            sw: Point::new(0.0, -2.632),
            ne: Point::new(2.684, 5.276),
        },
        anchors(&[]),
    ),
    // cClef
    GlyphMetrics::new(
        2.796,
        BBox {
            sw: Point::new(0.0, -2.024),
            ne: Point::new(2.796, 2.024),
        },
        anchors(&[]),
    ),
    // fClef
    GlyphMetrics::new(
        2.736,
        BBox {
            sw: Point::new(-0.02, -2.54),
            ne: Point::new(2.736, 1.048),
        },
        anchors(&[]),
    ),
    // fClef15mb
    GlyphMetrics::new(
        2.736,
        BBox {
            sw: Point::new(-0.02, -2.968),
            ne: Point::new(2.736, 1.048),
        },
        anchors(&[]),
    ),
    // fClef8vb
    GlyphMetrics::new(
        2.736,
        BBox {
            sw: Point::new(-0.02, -2.976),
            ne: Point::new(2.736, 1.048),
        },
        anchors(&[]),
    ),
    // fClef8va
    GlyphMetrics::new(
        2.736,
        BBox {
            sw: Point::new(-0.02, -2.54),
            ne: Point::new(2.736, 1.98),
        },
        anchors(&[]),
    ),
    // fClef15ma
    GlyphMetrics::new(
        2.736,
        BBox {
            sw: Point::new(-0.02, -2.54),
            ne: Point::new(2.736, 1.984),
        },
        anchors(&[]),
    ),
    // unpitchedPercussionClef1
    GlyphMetrics::new(
        1.528,
        BBox {
            sw: Point::new(0.0, -1.0),
            ne: Point::new(1.528, 1.0),
        },
        anchors(&[]),
    ),
    // gClefChange
    GlyphMetrics::new(
        1.76,
        BBox {
            sw: Point::new(0.0, -1.82),
            ne: Point::new(1.76, 2.828),
        },
        anchors(&[]),
    ),
    // cClefChange
    GlyphMetrics::new(
        2.024,
        BBox {
            sw: Point::new(0.0, -1.328),
            ne: Point::new(2.024, 1.328),
        },
        anchors(&[]),
    ),
    // fClefChange
    GlyphMetrics::new(
        1.848,
        BBox {
            sw: Point::new(-0.06, -1.656),
            ne: Point::new(1.852, 0.68),
        },
        anchors(&[]),
    ),
    // timeSig0
    GlyphMetrics::new(
        1.88,
        BBox {
            sw: Point::new(0.08, -1.0),
            ne: Point::new(1.8, 1.004),
        },
        anchors(&[]),
    ),
    // timeSig1
    GlyphMetrics::new(
        1.336,
        BBox {
            sw: Point::new(0.08, -1.0),
            ne: Point::new(1.256, 1.004),
        },
        anchors(&[]),
    ),
    // timeSig2
    GlyphMetrics::new(
        1.784,
        BBox {
            sw: Point::new(0.08, -1.028),
            ne: Point::new(1.704, 1.016),
        },
        anchors(&[]),
    ),
    // timeSig3
    GlyphMetrics::new(
        1.684,
        BBox {
            sw: Point::new(0.08, -1.004),
            ne: Point::new(1.604, 0.996),
        },
        anchors(&[]),
    ),
    // timeSig4
    GlyphMetrics::new(
        1.88,
        BBox {
            sw: Point::new(0.08, -1.0),
            ne: Point::new(1.8, 1.004),
        },
        anchors(&[]),
    ),
    // timeSig5
    GlyphMetrics::new(
        1.612,
        BBox {
            sw: Point::new(0.08, -1.004),
            ne: Point::new(1.532, 0.984),
        },
        anchors(&[]),
    ),
    // timeSig6
    GlyphMetrics::new(
        1.736,
        BBox {
            sw: Point::new(0.08, -0.996),
            ne: Point::new(1.656, 1.004),
        },
        anchors(&[]),
    ),
    // timeSig7
    GlyphMetrics::new(
        1.764,
        BBox {
            sw: Point::new(0.08, -1.0),
            ne: Point::new(1.684, 0.996),
        },
        anchors(&[]),
    ),
    // timeSig8
    GlyphMetrics::new(
        1.744,
        BBox {
            sw: Point::new(0.08, -1.036),
            ne: Point::new(1.664, 1.036),
        },
        anchors(&[]),
    ),
    // timeSig9
    GlyphMetrics::new(
        1.736,
        BBox {
            sw: Point::new(0.08, -0.996),
            ne: Point::new(1.656, 1.004),
        },
        anchors(&[]),
    ),
    // timeSigCommon
    GlyphMetrics::new(
        1.696,
        BBox {
            sw: Point::new(0.02, -0.996),
            ne: Point::new(1.696, 1.004),
        },
        anchors(&[]),
    ),
    // timeSigCutCommon
    GlyphMetrics::new(
        1.668,
        BBox {
            sw: Point::new(0.0, -1.436),
            ne: Point::new(1.672, 1.444),
        },
        anchors(&[]),
    ),
    // timeSigPlus
    GlyphMetrics::new(
        2.0,
        BBox {
            sw: Point::new(-0.004, -1.0),
            ne: Point::new(1.996, 1.0),
        },
        anchors(&[]),
    ),
    // timeSigPlusSmall
    GlyphMetrics::new(
        1.016,
        BBox {
            sw: Point::new(-0.004, -0.528),
            ne: Point::new(1.016, 0.492),
        },
        anchors(&[]),
    ),
    // tuplet0
    GlyphMetrics::new(
        1.276,
        BBox {
            sw: Point::new(0.0, -0.032),
            ne: Point::new(1.272, 1.5),
        },
        anchors(&[]),
    ),
    // tuplet1
    GlyphMetrics::new(
        0.984,
        BBox {
            sw: Point::new(0.04, 0.0),
            ne: Point::new(1.024, 1.488),
        },
        anchors(&[]),
    ),
    // tuplet2
    GlyphMetrics::new(
        1.276,
        BBox {
            sw: Point::new(0.04, -0.024),
            ne: Point::new(1.316, 1.5),
        },
        anchors(&[]),
    ),
    // tuplet3
    GlyphMetrics::new(
        1.184,
        BBox {
            sw: Point::new(0.04, -0.032),
            ne: Point::new(1.224, 1.5),
        },
        anchors(&[]),
    ),
    // tuplet4
    GlyphMetrics::new(
        1.212,
        BBox {
            sw: Point::new(0.04, 0.0),
            ne: Point::new(1.252, 1.488),
        },
        anchors(&[]),
    ),
    // tuplet5
    GlyphMetrics::new(
        1.268,
        BBox {
            sw: Point::new(0.04, -0.032),
            ne: Point::new(1.308, 1.492),
        },
        anchors(&[]),
    ),
    // tuplet6
    GlyphMetrics::new(
        1.216,
        BBox {
            sw: Point::new(0.04, -0.032),
            ne: Point::new(1.256, 1.5),
        },
        anchors(&[]),
    ),
    // tuplet7
    GlyphMetrics::new(
        1.212,
        BBox {
            sw: Point::new(0.12, -0.016),
            ne: Point::new(1.332, 1.488),
        },
        anchors(&[]),
    ),
    // tuplet8
    GlyphMetrics::new(
        1.252,
        BBox {
            sw: Point::new(0.04, -0.032),
            ne: Point::new(1.292, 1.5),
        },
        anchors(&[]),
    ),
    // tuplet9
    GlyphMetrics::new(
        1.216,
        BBox {
            sw: Point::new(0.04, -0.032),
            ne: Point::new(1.256, 1.5),
        },
        anchors(&[]),
    ),
    // tupletColon
    GlyphMetrics::new(
        0.444,
        BBox {
            sw: Point::new(0.04, 0.232),
            ne: Point::new(0.484, 1.072),
        },
        anchors(&[]),
    ),
    // noteheadDoubleWhole
    GlyphMetrics::new(
        2.396,
        BBox {
            sw: Point::new(0.0, -0.62),
            ne: Point::new(2.396, 0.62),
        },
        anchors(&[
            (Anchor::StemUpSe, Point::new(2.036, 0.004)),
            (Anchor::StemDownNw, Point::new(0.36, 0.004)),
            (Anchor::NoteheadOrigin, Point::new(0.36, 0.0)),
        ]),
    ),
    // noteheadWhole
    GlyphMetrics::new(
        1.688,
        BBox {
            sw: Point::new(0.0, -0.5),
            ne: Point::new(1.688, 0.5),
        },
        anchors(&[
            (Anchor::CutOutSe, Point::new(1.532, -0.364)),
            (Anchor::CutOutNw, Point::new(0.172, 0.332)),
        ]),
    ),
    // noteheadHalf
    GlyphMetrics::new(
        1.18,
        BBox {
            sw: Point::new(0.0, -0.5),
            ne: Point::new(1.18, 0.5),
        },
        anchors(&[
            (Anchor::StemUpSe, Point::new(1.18, 0.168)),
            (Anchor::StemDownNw, Point::new(0.0, -0.168)),
            (Anchor::SplitStemUpSe, Point::new(1.108, 0.372)),
            (Anchor::SplitStemUpSw, Point::new(0.328, 0.38)),
            (Anchor::SplitStemDownNe, Point::new(0.956, -0.3)),
            (Anchor::SplitStemDownNw, Point::new(0.128, -0.428)),
            (Anchor::CutOutSe, Point::new(0.98, -0.3)),
            (Anchor::CutOutNw, Point::new(0.204, 0.296)),
        ]),
    ),
    // noteheadBlack
    GlyphMetrics::new(
        1.18,
        BBox {
            sw: Point::new(0.0, -0.5),
            ne: Point::new(1.18, 0.5),
        },
        anchors(&[
            (Anchor::StemUpSe, Point::new(1.18, 0.168)),
            (Anchor::StemDownNw, Point::new(0.0, -0.168)),
            (Anchor::SplitStemUpSe, Point::new(1.092, 0.392)),
            (Anchor::SplitStemUpSw, Point::new(0.312, 0.356)),
            (Anchor::SplitStemDownNe, Point::new(0.968, -0.248)),
            (Anchor::SplitStemDownNw, Point::new(0.12, -0.416)),
            (Anchor::CutOutSe, Point::new(0.94, -0.296)),
            (Anchor::CutOutNw, Point::new(0.208, 0.3)),
        ]),
    ),
    // augmentationDot
    GlyphMetrics::new(
        0.4,
        BBox {
            sw: Point::new(0.0, -0.2),
            ne: Point::new(0.4, 0.2),
        },
        anchors(&[]),
    ),
    // flag8thUp
    GlyphMetrics::new(
        1.056,
        BBox {
            sw: Point::new(0.0, -3.24),
            ne: Point::new(1.056, 0.036),
        },
        anchors(&[
            (Anchor::StemUpNw, Point::new(0.0, -0.04)),
            (Anchor::GraceNoteSlashSw, Point::new(-0.644, -2.456)),
            (Anchor::GraceNoteSlashNe, Point::new(1.284, -0.796)),
        ]),
    ),
    // flag8thDown
    GlyphMetrics::new(
        1.224,
        BBox {
            sw: Point::new(0.0, -0.056),
            ne: Point::new(1.224, 3.232),
        },
        anchors(&[
            (Anchor::StemDownSw, Point::new(0.0, 0.132)),
            (Anchor::GraceNoteSlashNw, Point::new(-0.596, 2.168)),
            (Anchor::GraceNoteSlashSe, Point::new(1.328, 0.628)),
        ]),
    ),
    // flag16thUp
    GlyphMetrics::new(
        1.116,
        BBox {
            sw: Point::new(0.0, -3.252),
            ne: Point::new(1.116, 0.008),
        },
        anchors(&[(Anchor::StemUpNw, Point::new(0.0, -0.088))]),
    ),
    // flag16thDown
    GlyphMetrics::new(
        1.168,
        BBox {
            sw: Point::new(0.0, -0.036),
            ne: Point::new(1.164, 3.248026),
        },
        anchors(&[(Anchor::StemDownSw, Point::new(0.0, 0.128))]),
    ),
    // flag32ndUp
    GlyphMetrics::new(
        1.048,
        BBox {
            sw: Point::new(0.0, -3.248),
            ne: Point::new(1.044, 0.596),
        },
        anchors(&[(Anchor::StemUpNw, Point::new(0.0, 0.376))]),
    ),
    // flag32ndDown
    GlyphMetrics::new(
        1.096,
        BBox {
            sw: Point::new(0.0, -0.688),
            ne: Point::new(1.092, 3.248),
        },
        anchors(&[(Anchor::StemDownSw, Point::new(0.0, -0.448))]),
    ),
    // flag64thUp
    GlyphMetrics::new(
        1.048,
        BBox {
            sw: Point::new(0.0, -3.248),
            ne: Point::new(1.044, 1.388),
        },
        anchors(&[(Anchor::StemUpNw, Point::new(0.0, 1.172))]),
    ),
    // flag64thDown
    GlyphMetrics::new(
        1.1,
        BBox {
            sw: Point::new(0.0, -1.504),
            ne: Point::new(1.092, 3.248),
        },
        anchors(&[(Anchor::StemDownSw, Point::new(0.0, -1.244))]),
    ),
    // flag128thUp
    GlyphMetrics::new(
        1.036,
        BBox {
            sw: Point::new(0.0, -3.248),
            ne: Point::new(1.044, 2.132),
        },
        anchors(&[(Anchor::StemUpNw, Point::new(0.0, 1.9))]),
    ),
    // flag128thDown
    GlyphMetrics::new(
        1.1,
        BBox {
            sw: Point::new(0.0, -2.32),
            ne: Point::new(1.092, 3.248),
        },
        anchors(&[(Anchor::StemDownSw, Point::new(0.0, -2.076))]),
    ),
    // graceNoteSlashStemUp
    GlyphMetrics::new(
        2.02,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(2.02, 1.604),
        },
        anchors(&[]),
    ),
    // graceNoteSlashStemDown
    GlyphMetrics::new(
        2.02,
        BBox {
            sw: Point::new(0.0, -1.604),
            ne: Point::new(2.02, 0.0),
        },
        anchors(&[]),
    ),
    // tremolo1
    GlyphMetrics::new(
        0.6,
        BBox {
            sw: Point::new(-0.6, -0.372),
            ne: Point::new(0.6, 0.376),
        },
        anchors(&[]),
    ),
    // tremolo2
    GlyphMetrics::new(
        0.596,
        BBox {
            sw: Point::new(-0.604, -0.748),
            ne: Point::new(0.596, 0.748),
        },
        anchors(&[]),
    ),
    // tremolo3
    GlyphMetrics::new(
        0.6,
        BBox {
            sw: Point::new(-0.6, -1.12),
            ne: Point::new(0.6, 1.112),
        },
        anchors(&[]),
    ),
    // tremolo4
    GlyphMetrics::new(
        0.596,
        BBox {
            sw: Point::new(-0.6, -1.48),
            ne: Point::new(0.6, 1.496),
        },
        anchors(&[]),
    ),
    // accidentalFlat
    GlyphMetrics::new(
        0.904,
        BBox {
            sw: Point::new(0.0, -0.7),
            ne: Point::new(0.904, 1.756),
        },
        anchors(&[
            (Anchor::CutOutNe, Point::new(0.252, 0.656)),
            (Anchor::CutOutSe, Point::new(0.504, -0.476)),
        ]),
    ),
    // accidentalNatural
    GlyphMetrics::new(
        0.672,
        BBox {
            sw: Point::new(0.0, -1.34),
            ne: Point::new(0.672, 1.364),
        },
        anchors(&[
            (Anchor::CutOutNe, Point::new(0.192, 0.776)),
            (Anchor::CutOutSw, Point::new(0.476, -0.828)),
        ]),
    ),
    // accidentalSharp
    GlyphMetrics::new(
        0.996,
        BBox {
            sw: Point::new(0.0, -1.392),
            ne: Point::new(0.996, 1.4),
        },
        anchors(&[
            (Anchor::CutOutNe, Point::new(0.84, 0.896)),
            (Anchor::CutOutSe, Point::new(0.84, -0.596)),
            (Anchor::CutOutSw, Point::new(0.144, -0.896)),
            (Anchor::CutOutNw, Point::new(0.144, 0.568)),
        ]),
    ),
    // accidentalDoubleSharp
    GlyphMetrics::new(
        1.0,
        BBox {
            sw: Point::new(0.0, -0.5),
            ne: Point::new(0.988, 0.508),
        },
        anchors(&[]),
    ),
    // accidentalDoubleFlat
    GlyphMetrics::new(
        1.652,
        BBox {
            sw: Point::new(0.0, -0.7),
            ne: Point::new(1.644, 1.748),
        },
        anchors(&[
            (Anchor::CutOutNe, Point::new(0.988, 0.644)),
            (Anchor::CutOutSe, Point::new(1.336, -0.396)),
        ]),
    ),
    // accidentalFlatSmall
    GlyphMetrics::new(
        1.052,
        BBox {
            sw: Point::new(0.004, -0.708),
            ne: Point::new(1.052, 1.772),
        },
        anchors(&[]),
    ),
    // accidentalNaturalSmall
    GlyphMetrics::new(
        0.76,
        BBox {
            sw: Point::new(0.0, -1.336),
            ne: Point::new(0.76, 1.364),
        },
        anchors(&[]),
    ),
    // accidentalSharpSmall
    GlyphMetrics::new(
        1.044,
        BBox {
            sw: Point::new(0.0, -1.396),
            ne: Point::new(1.044, 1.404),
        },
        anchors(&[]),
    ),
    // articAccentAbove
    GlyphMetrics::new(
        1.356,
        BBox {
            sw: Point::new(0.0, 0.004),
            ne: Point::new(1.356, 0.98),
        },
        anchors(&[]),
    ),
    // articAccentBelow
    GlyphMetrics::new(
        1.356,
        BBox {
            sw: Point::new(0.0, -0.976),
            ne: Point::new(1.356, 0.0),
        },
        anchors(&[]),
    ),
    // articStaccatoAbove
    GlyphMetrics::new(
        0.336,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(0.336, 0.336),
        },
        anchors(&[]),
    ),
    // articStaccatoBelow
    GlyphMetrics::new(
        0.336,
        BBox {
            sw: Point::new(0.0, -0.336),
            ne: Point::new(0.336, 0.0),
        },
        anchors(&[]),
    ),
    // articTenutoAbove
    GlyphMetrics::new(
        1.352,
        BBox {
            sw: Point::new(-0.004, 0.0),
            ne: Point::new(1.352, 0.192),
        },
        anchors(&[]),
    ),
    // articTenutoBelow
    GlyphMetrics::new(
        1.352,
        BBox {
            sw: Point::new(-0.004, -0.192),
            ne: Point::new(1.352, 0.0),
        },
        anchors(&[]),
    ),
    // articStaccatissimoAbove
    GlyphMetrics::new(
        0.408,
        BBox {
            sw: Point::new(0.004, -0.008),
            ne: Point::new(0.4, 1.172),
        },
        anchors(&[]),
    ),
    // articStaccatissimoBelow
    GlyphMetrics::new(
        0.408,
        BBox {
            sw: Point::new(0.004, -1.18),
            ne: Point::new(0.4, 0.0),
        },
        anchors(&[]),
    ),
    // articStaccatissimoStrokeAbove
    GlyphMetrics::new(
        0.192,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(0.192, 1.16),
        },
        anchors(&[]),
    ),
    // articStaccatissimoStrokeBelow
    GlyphMetrics::new(
        0.192,
        BBox {
            sw: Point::new(0.0, -1.16),
            ne: Point::new(0.192, 0.0),
        },
        anchors(&[]),
    ),
    // articMarcatoAbove
    GlyphMetrics::new(
        0.944,
        BBox {
            sw: Point::new(-0.004, -0.004),
            ne: Point::new(0.94, 1.012),
        },
        anchors(&[]),
    ),
    // articMarcatoBelow
    GlyphMetrics::new(
        0.944,
        BBox {
            sw: Point::new(-0.004, -1.016),
            ne: Point::new(0.94, 0.0),
        },
        anchors(&[]),
    ),
    // articTenutoStaccatoAbove
    GlyphMetrics::new(
        1.356,
        BBox {
            sw: Point::new(-0.004, 0.0),
            ne: Point::new(1.352, 0.96),
        },
        anchors(&[]),
    ),
    // articTenutoStaccatoBelow
    GlyphMetrics::new(
        1.352,
        BBox {
            sw: Point::new(-0.004, -0.968),
            ne: Point::new(1.352, 0.0),
        },
        anchors(&[]),
    ),
    // articStressAbove
    GlyphMetrics::new(
        0.94,
        BBox {
            sw: Point::new(0.0, 0.02),
            ne: Point::new(0.932, 0.948),
        },
        anchors(&[]),
    ),
    // articStressBelow
    GlyphMetrics::new(
        0.952,
        BBox {
            sw: Point::new(0.016, -0.936),
            ne: Point::new(0.944, 0.0),
        },
        anchors(&[]),
    ),
    // articUnstressAbove
    GlyphMetrics::new(
        1.528,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(1.528, 0.828),
        },
        anchors(&[]),
    ),
    // articUnstressBelow
    GlyphMetrics::new(
        1.532,
        BBox {
            sw: Point::new(0.004, -0.828),
            ne: Point::new(1.532, 0.0),
        },
        anchors(&[]),
    ),
    // articSoftAccentAbove
    GlyphMetrics::new(
        2.832,
        BBox {
            sw: Point::new(0.0, 0.004),
            ne: Point::new(2.832, 0.98),
        },
        anchors(&[]),
    ),
    // articSoftAccentBelow
    GlyphMetrics::new(
        2.832,
        BBox {
            sw: Point::new(0.0, -0.98),
            ne: Point::new(2.832, -0.004),
        },
        anchors(&[]),
    ),
    // fermataAbove
    GlyphMetrics::new(
        2.42,
        BBox {
            sw: Point::new(0.012, -0.012),
            ne: Point::new(2.42, 1.316),
        },
        anchors(&[]),
    ),
    // fermataShortAbove
    GlyphMetrics::new(
        2.412,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(2.416, 1.364),
        },
        anchors(&[]),
    ),
    // fermataLongAbove
    GlyphMetrics::new(
        2.42,
        BBox {
            sw: Point::new(0.0, -0.004),
            ne: Point::new(2.412, 1.332),
        },
        anchors(&[]),
    ),
    // fermataVeryLongAbove
    GlyphMetrics::new(
        2.864,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(2.86, 1.632),
        },
        anchors(&[]),
    ),
    // fermataBelow
    GlyphMetrics::new(
        2.42,
        BBox {
            sw: Point::new(0.012, -1.328),
            ne: Point::new(2.42, 0.0),
        },
        anchors(&[]),
    ),
    // fermataShortBelow
    GlyphMetrics::new(
        2.412,
        BBox {
            sw: Point::new(0.0, -1.364),
            ne: Point::new(2.416, 0.0),
        },
        anchors(&[]),
    ),
    // fermataLongBelow
    GlyphMetrics::new(
        2.42,
        BBox {
            sw: Point::new(0.0, -1.332),
            ne: Point::new(2.412, 0.004),
        },
        anchors(&[]),
    ),
    // fermataVeryLongBelow
    GlyphMetrics::new(
        2.864,
        BBox {
            sw: Point::new(0.0, -1.632),
            ne: Point::new(2.86, 0.0),
        },
        anchors(&[]),
    ),
    // ornamentTrill
    GlyphMetrics::new(
        2.084,
        BBox {
            sw: Point::new(0.0, -0.04),
            ne: Point::new(2.084, 1.56),
        },
        anchors(&[]),
    ),
    // ornamentTurn
    GlyphMetrics::new(
        1.84,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(1.84, 0.872),
        },
        anchors(&[]),
    ),
    // ornamentTurnInverted
    GlyphMetrics::new(
        1.828,
        BBox {
            sw: Point::new(-0.012, 0.0),
            ne: Point::new(1.828, 0.872),
        },
        anchors(&[]),
    ),
    // ornamentShortTrill
    GlyphMetrics::new(
        2.92,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(2.9, 0.98),
        },
        anchors(&[]),
    ),
    // ornamentMordent
    GlyphMetrics::new(
        2.916,
        BBox {
            sw: Point::new(0.004, -0.292),
            ne: Point::new(2.916, 1.276),
        },
        anchors(&[]),
    ),
    // restMaxima
    GlyphMetrics::new(
        1.524,
        BBox {
            sw: Point::new(0.0, -0.996),
            ne: Point::new(1.524, 1.0),
        },
        anchors(&[]),
    ),
    // restLonga
    GlyphMetrics::new(
        0.5,
        BBox {
            sw: Point::new(0.0, -0.996),
            ne: Point::new(0.5, 1.0),
        },
        anchors(&[]),
    ),
    // restDoubleWhole
    GlyphMetrics::new(
        0.504,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(0.5, 1.0),
        },
        anchors(&[]),
    ),
    // restWhole
    GlyphMetrics::new(
        1.132,
        BBox {
            sw: Point::new(0.0, -0.54),
            ne: Point::new(1.128, 0.036),
        },
        anchors(&[]),
    ),
    // restHalf
    GlyphMetrics::new(
        1.132,
        BBox {
            sw: Point::new(0.0, -0.008),
            ne: Point::new(1.128, 0.568),
        },
        anchors(&[]),
    ),
    // restQuarter
    GlyphMetrics::new(
        1.08,
        BBox {
            sw: Point::new(0.004, -1.5),
            ne: Point::new(1.08, 1.492),
        },
        anchors(&[]),
    ),
    // rest8th
    GlyphMetrics::new(
        1.0,
        BBox {
            sw: Point::new(0.0, -1.004),
            ne: Point::new(0.988, 0.696),
        },
        anchors(&[]),
    ),
    // rest16th
    GlyphMetrics::new(
        1.28,
        BBox {
            sw: Point::new(0.0, -2.0),
            ne: Point::new(1.28, 0.716),
        },
        anchors(&[]),
    ),
    // rest32nd
    GlyphMetrics::new(
        1.452,
        BBox {
            sw: Point::new(0.0, -2.0),
            ne: Point::new(1.452, 1.704),
        },
        anchors(&[]),
    ),
    // rest64th
    GlyphMetrics::new(
        1.696,
        BBox {
            sw: Point::new(0.0, -3.012),
            ne: Point::new(1.692, 1.72),
        },
        anchors(&[]),
    ),
    // rest128th
    GlyphMetrics::new(
        1.94,
        BBox {
            sw: Point::new(0.0, -3.0),
            ne: Point::new(1.94, 2.756),
        },
        anchors(&[]),
    ),
    // repeatDots
    GlyphMetrics::new(
        0.4,
        BBox {
            sw: Point::new(0.0, 1.272),
            ne: Point::new(0.4, 2.68),
        },
        anchors(&[]),
    ),
    // repeatDot
    GlyphMetrics::new(
        0.4,
        BBox {
            sw: Point::new(0.0, -0.2),
            ne: Point::new(0.4, 0.2),
        },
        anchors(&[]),
    ),
    // repeat1Bar
    GlyphMetrics::new(
        2.132,
        BBox {
            sw: Point::new(0.0, -1.0),
            ne: Point::new(2.128, 1.116),
        },
        anchors(&[]),
    ),
    // repeat2Bars
    GlyphMetrics::new(
        3.044,
        BBox {
            sw: Point::new(0.0, -1.0),
            ne: Point::new(3.048, 1.116),
        },
        anchors(&[]),
    ),
    // repeat4Bars
    GlyphMetrics::new(
        4.932,
        BBox {
            sw: Point::new(0.0, -1.0),
            ne: Point::new(4.928, 1.116),
        },
        anchors(&[]),
    ),
    // ottava
    GlyphMetrics::new(
        1.544,
        BBox {
            sw: Point::new(0.0, -0.04),
            ne: Point::new(1.544, 1.852),
        },
        anchors(&[]),
    ),
    // ottavaAlta
    GlyphMetrics::new(
        3.54,
        BBox {
            sw: Point::new(0.0, -0.04),
            ne: Point::new(3.54, 1.852),
        },
        anchors(&[]),
    ),
    // quindicesima
    GlyphMetrics::new(
        2.668,
        BBox {
            sw: Point::new(0.0, -0.04),
            ne: Point::new(2.668, 1.844),
        },
        anchors(&[]),
    ),
    // quindicesimaAlta
    GlyphMetrics::new(
        5.26,
        BBox {
            sw: Point::new(0.0, -0.04),
            ne: Point::new(5.26, 1.844),
        },
        anchors(&[]),
    ),
    // ventiduesima
    GlyphMetrics::new(
        3.0,
        BBox {
            sw: Point::new(0.016, -0.028),
            ne: Point::new(3.0, 1.852),
        },
        anchors(&[]),
    ),
    // ventiduesimaAlta
    GlyphMetrics::new(
        5.712,
        BBox {
            sw: Point::new(0.016, -0.028),
            ne: Point::new(5.712, 1.852),
        },
        anchors(&[]),
    ),
    // octaveParensLeft
    GlyphMetrics::new(
        0.548,
        BBox {
            sw: Point::new(0.0, -0.068),
            ne: Point::new(0.652, 1.936),
        },
        anchors(&[]),
    ),
    // octaveParensRight
    GlyphMetrics::new(
        0.548,
        BBox {
            sw: Point::new(-0.104, -0.068),
            ne: Point::new(0.548, 1.936),
        },
        anchors(&[]),
    ),
    // ottavaBassaVb
    GlyphMetrics::new(
        3.184,
        BBox {
            sw: Point::new(0.0, -0.04),
            ne: Point::new(3.184, 1.852),
        },
        anchors(&[]),
    ),
    // quindicesimaBassaMb
    GlyphMetrics::new(
        4.924,
        BBox {
            sw: Point::new(0.0, -0.04),
            ne: Point::new(4.928, 1.844),
        },
        anchors(&[]),
    ),
    // ventiduesimaBassaMb
    GlyphMetrics::new(
        5.34,
        BBox {
            sw: Point::new(0.016, -0.028),
            ne: Point::new(5.34, 1.852),
        },
        anchors(&[]),
    ),
    // dynamicPiano
    GlyphMetrics::new(
        1.46,
        BBox {
            sw: Point::new(-0.356, -0.568),
            ne: Point::new(1.464, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.22, 0.0))]),
    ),
    // dynamicMezzo
    GlyphMetrics::new(
        1.748,
        BBox {
            sw: Point::new(-0.08, -0.04),
            ne: Point::new(1.784, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(0.872, 0.0))]),
    ),
    // dynamicForte
    GlyphMetrics::new(
        1.456,
        BBox {
            sw: Point::new(-0.564, -0.608),
            ne: Point::new(1.456, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.256, 0.0))]),
    ),
    // dynamicRinforzando
    GlyphMetrics::new(
        1.108,
        BBox {
            sw: Point::new(-0.08, 0.0),
            ne: Point::new(1.108, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(0.612, 0.0))]),
    ),
    // dynamicSforzando
    GlyphMetrics::new(
        0.916,
        BBox {
            sw: Point::new(0.0, -0.04),
            ne: Point::new(0.916, 1.092),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(0.444, 0.0))]),
    ),
    // dynamicZ
    GlyphMetrics::new(
        0.976,
        BBox {
            sw: Point::new(-0.12, -0.04),
            ne: Point::new(0.976, 1.072),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(0.5, 0.0))]),
    ),
    // dynamicNiente
    GlyphMetrics::new(
        1.232,
        BBox {
            sw: Point::new(-0.092, -0.04),
            ne: Point::new(1.232, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(0.616, 0.0))]),
    ),
    // dynamicPPPPPP
    GlyphMetrics::new(
        8.496,
        BBox {
            sw: Point::new(-0.408, -0.568),
            ne: Point::new(8.512, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(4.248, 0.0))]),
    ),
    // dynamicPPPPP
    GlyphMetrics::new(
        7.104,
        BBox {
            sw: Point::new(-0.408, -0.568),
            ne: Point::new(7.092, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(3.552, 0.0))]),
    ),
    // dynamicPPPP
    GlyphMetrics::new(
        5.668,
        BBox {
            sw: Point::new(-0.408, -0.568),
            ne: Point::new(5.672, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(3.004, 0.0))]),
    ),
    // dynamicPPP
    GlyphMetrics::new(
        4.288,
        BBox {
            sw: Point::new(-0.368, -0.568),
            ne: Point::new(4.292, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(2.368, 0.0))]),
    ),
    // dynamicPP
    GlyphMetrics::new(
        2.908,
        BBox {
            sw: Point::new(-0.328, -0.568),
            ne: Point::new(2.912, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.708, 0.0))]),
    ),
    // dynamicMP
    GlyphMetrics::new(
        3.304,
        BBox {
            sw: Point::new(-0.08, -0.568),
            ne: Point::new(3.3, 1.096),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.848, 0.0))]),
    ),
    // dynamicMF
    GlyphMetrics::new(
        3.188,
        BBox {
            sw: Point::new(-0.08, -0.66),
            ne: Point::new(3.272, 1.724),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.796, 0.0))]),
    ),
    // dynamicPF
    GlyphMetrics::new(
        3.08,
        BBox {
            sw: Point::new(-0.288, -0.608),
            ne: Point::new(3.08, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.68, 0.0))]),
    ),
    // dynamicFF
    GlyphMetrics::new(
        2.436,
        BBox {
            sw: Point::new(-0.54, -0.608),
            ne: Point::new(2.44, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.852, 0.0))]),
    ),
    // dynamicFFF
    GlyphMetrics::new(
        3.324,
        BBox {
            sw: Point::new(-0.62, -0.608),
            ne: Point::new(3.32, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(2.472, 0.0))]),
    ),
    // dynamicFFFF
    GlyphMetrics::new(
        4.28,
        BBox {
            sw: Point::new(-0.62, -0.608),
            ne: Point::new(4.28, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(2.824, 0.0))]),
    ),
    // dynamicFFFFF
    GlyphMetrics::new(
        5.24,
        BBox {
            sw: Point::new(-0.62, -0.608),
            ne: Point::new(5.24, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(2.976, 0.0))]),
    ),
    // dynamicFFFFFF
    GlyphMetrics::new(
        6.2,
        BBox {
            sw: Point::new(-0.62, -0.608),
            ne: Point::new(6.2, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(3.504, 0.0))]),
    ),
    // dynamicFortePiano
    GlyphMetrics::new(
        2.476,
        BBox {
            sw: Point::new(-0.564, -0.608),
            ne: Point::new(2.476, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.5, 0.0))]),
    ),
    // dynamicForzando
    GlyphMetrics::new(
        1.988,
        BBox {
            sw: Point::new(-0.564, -0.608),
            ne: Point::new(1.988, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.352, 0.0))]),
    ),
    // dynamicSforzando1
    GlyphMetrics::new(
        2.416,
        BBox {
            sw: Point::new(0.0, -0.608),
            ne: Point::new(2.416, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.3, 0.0))]),
    ),
    // dynamicSforzandoPiano
    GlyphMetrics::new(
        3.384,
        BBox {
            sw: Point::new(0.0, -0.608),
            ne: Point::new(3.38, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.904, 0.0))]),
    ),
    // dynamicSforzandoPianissimo
    GlyphMetrics::new(
        4.792,
        BBox {
            sw: Point::new(0.0, -0.608),
            ne: Point::new(4.796, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.972, 0.0))]),
    ),
    // dynamicSforzato
    GlyphMetrics::new(
        2.928,
        BBox {
            sw: Point::new(0.0, -0.608),
            ne: Point::new(2.932, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.76, 0.0))]),
    ),
    // dynamicSforzatoFF
    GlyphMetrics::new(
        3.856,
        BBox {
            sw: Point::new(0.0, -0.608),
            ne: Point::new(3.856, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(2.276, 0.0))]),
    ),
    // dynamicRinforzando1
    GlyphMetrics::new(
        2.5,
        BBox {
            sw: Point::new(-0.08, -0.608),
            ne: Point::new(2.5, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(1.564, 0.0))]),
    ),
    // dynamicRinforzando2
    GlyphMetrics::new(
        2.976,
        BBox {
            sw: Point::new(-0.08, -0.608),
            ne: Point::new(2.976, 1.776),
        },
        anchors(&[(Anchor::OpticalCenter, Point::new(2.084, 0.0))]),
    ),
    // dynamicNienteForHairpin
    GlyphMetrics::new(
        0.536,
        BBox {
            sw: Point::new(0.0, -0.268),
            ne: Point::new(0.536, 0.268),
        },
        anchors(&[]),
    ),
    // wiggleArpeggiatoUp
    GlyphMetrics::new(
        1.02,
        BBox {
            sw: Point::new(-0.132, 0.0),
            ne: Point::new(1.168, 0.476),
        },
        anchors(&[(Anchor::RepeatOffset, Point::new(1.02, 0.0))]),
    ),
    // wiggleArpeggiatoUpArrow
    GlyphMetrics::new(
        2.104,
        BBox {
            sw: Point::new(-0.148, -0.232),
            ne: Point::new(2.104, 0.708),
        },
        anchors(&[(Anchor::RepeatOffset, Point::new(2.064, 0.0))]),
    ),
    // wiggleArpeggiatoDownArrow
    GlyphMetrics::new(
        2.064,
        BBox {
            sw: Point::new(-0.036, -0.172),
            ne: Point::new(2.216, 0.768),
        },
        anchors(&[(Anchor::RepeatOffset, Point::new(2.064, 0.0))]),
    ),
    // brace
    GlyphMetrics::new(
        0.28,
        BBox {
            sw: Point::new(0.0, -0.002531),
            ne: Point::new(0.277415, 4.00244),
        },
        anchors(&[]),
    ),
    // bracketTop
    GlyphMetrics::new(
        1.876,
        BBox {
            sw: Point::new(0.0, 0.0),
            ne: Point::new(1.876, 1.18),
        },
        anchors(&[]),
    ),
    // bracketBottom
    GlyphMetrics::new(
        1.876,
        BBox {
            sw: Point::new(0.0, -1.18),
            ne: Point::new(1.876, 0.0),
        },
        anchors(&[]),
    ),
];

/// The engraving defaults of Bravura, in staff spaces (SMuFL `engravingDefaults`).
pub const ENGRAVING_DEFAULTS: EngravingDefaults = EngravingDefaults {
    arrow_shaft_thickness: 0.16,
    barline_separation: 0.4,
    beam_spacing: 0.25,
    beam_thickness: 0.5,
    bracket_thickness: 0.5,
    dashed_barline_dash_length: 0.5,
    dashed_barline_gap_length: 0.25,
    dashed_barline_thickness: 0.16,
    h_bar_thickness: 1.0,
    hairpin_thickness: 0.16,
    leger_line_extension: 0.4,
    leger_line_thickness: 0.16,
    lyric_line_thickness: 0.16,
    octave_line_thickness: 0.16,
    pedal_line_thickness: 0.16,
    repeat_barline_dot_separation: 0.16,
    repeat_ending_line_thickness: 0.16,
    slur_endpoint_thickness: 0.1,
    slur_midpoint_thickness: 0.22,
    staff_line_thickness: 0.13,
    stem_thickness: 0.12,
    sub_bracket_thickness: 0.16,
    text_enclosure_thickness: 0.16,
    thick_barline_thickness: 0.5,
    thin_barline_thickness: 0.16,
    thin_thick_barline_separation: 0.4,
    tie_endpoint_thickness: 0.1,
    tie_midpoint_thickness: 0.22,
    tuplet_bracket_thickness: 0.16,
};
