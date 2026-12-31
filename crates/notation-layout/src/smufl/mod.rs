// SPDX-License-Identifier: GPL-3.0-or-later

//! # SMuFL metadata of Bravura, as a table compiled into the program
//!
//! ## What this module answers
//! For every musical symbol the engraver uses, three questions that no font table answers
//! cheaply:
//! - **where the ink is** (`bbox`): the smallest box around the glyph's outline;
//! - **where things attach** (`anchor`): where a stem meets a notehead, where an accidental's
//!   cut-out lets the next one tuck in, where a grace-note slash crosses its stem;
//! - **how thick the lines are** ([`ENGRAVING_DEFAULTS`]): staff lines, stems, barlines, beams,
//!   ledger lines, ties and slurs, chosen by the font's designer to match the glyphs.
//!
//! The answers come from `assets/fonts/bravura/Bravura.json`, the metadata file published by
//! Steinberg with the font itself (same release, 1.482, same license: the SIL Open Font License),
//! in the format the SMuFL specification defines.
//!
//! ## Why a table generated into Rust, and not the JSON read at start-up (ADR-0056 EG12, M3)
//! The JSON file is 1.26 MB and describes 3 434 glyphs; the engraver uses a few dozen. Reading it
//! at every start would cost start-up time (ADR-0007: interactive within 3 s), put 1.26 MB into
//! the binary and make this crate depend on a JSON parser. Instead, the numbers of the glyphs we
//! use are written once into `table.rs` by a test (`tests/smufl_table.rs`, the ignored
//! `write_smufl_table`), and another test (`the_table_matches_bravura_json`) fails whenever the
//! table and the JSON file disagree: a new Bravura without a new table cannot pass CI. Reading a
//! number is then one array access: O(1), no allocation, nothing to initialise.
//!
//! ## Why our own list of names and code points (M2)
//! The metadata names glyphs ("gClef"), the font maps code points (U+E050). The SMuFL
//! specification's `glyphnames.json`, which links the two, is published without a licence of its
//! own, so we do not redistribute it. The few dozen names and code points we use are written below
//! in [`Glyph`], and `tests/smufl_font.rs` checks every one against the font: the box of the outline
//! the font draws at that code point must equal the box the metadata gives for that name, within
//! 0.01 staff spaces. A wrong code point (a flag up where a flag down was meant) fails there.
//!
//! ## Units and axes
//! Everything here is in **staff spaces**, the SMuFL unit: one staff space is the distance
//! between two staff lines, and one em of a SMuFL font is exactly four staff spaces. Axes follow
//! SMuFL too: the origin is the glyph's origin (on the baseline, at its left edge), **x grows to
//! the right and y grows upwards**. The engraver converts to its own axes when it places a glyph
//! (F2.17b); keeping the font's convention here means every number can be compared directly with
//! the JSON file and the specification.
//!
//! ## Adding a glyph
//! Add a line to the `glyphs!` invocation below (variant, SMuFL name, code point, description),
//! run `cargo test -p orchestra-notation-layout --test smufl_table -- --ignored` to rewrite
//! `table.rs`, then run the tests: the font check confirms the code point.

/// The generated numbers: one [`GlyphMetrics`] per [`Glyph`], the engraving defaults and the
/// version of the metadata. Written by `tests/smufl_table.rs`, never by hand.
#[expect(
    clippy::unreadable_literal,
    reason = "generated numbers are printed exactly as Bravura.json has them (3.248026), so they \
              can be compared with the file by eye; digit separators would hide that"
)]
mod table;

use orchestra_invariant::some_or;

pub use table::{BRAVURA_VERSION, ENGRAVING_DEFAULTS};

/// A point in staff spaces, in SMuFL's axes (x to the right, y upwards; see the module docs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Horizontal coordinate, staff spaces, positive to the right of the glyph's origin.
    pub x: f32,
    /// Vertical coordinate, staff spaces, positive above the baseline.
    pub y: f32,
}

impl Point {
    /// A point from its two coordinates (staff spaces, SMuFL axes). `const` so that the generated
    /// table can be built at compile time.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// The box around a glyph's ink, as SMuFL gives it: the south-west (bottom-left) and north-east
/// (top-right) corners, in staff spaces from the glyph's origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BBox {
    /// Bottom-left corner: the smallest x and the smallest y of the outline.
    pub sw: Point,
    /// Top-right corner: the largest x and the largest y of the outline.
    pub ne: Point,
}

/// What the table knows about one glyph.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphMetrics {
    /// The advance width, staff spaces: how far the pen moves after the glyph when glyphs are set
    /// in a row (time signature digits are placed this way).
    pub advance: f32,
    /// The box around the ink.
    pub bbox: BBox,
    /// The anchors the font defines for this glyph, indexed by [`Anchor`] (most glyphs have
    /// none). Private: read through [`GlyphMetrics::anchor`], so the index never leaks.
    anchors: [Option<Point>; Anchor::COUNT],
}

impl GlyphMetrics {
    /// Builds an entry of the table. Only the generated `table.rs` calls it.
    pub(crate) const fn new(
        advance: f32,
        bbox: BBox,
        anchors: [Option<Point>; Anchor::COUNT],
    ) -> Self {
        Self {
            advance,
            bbox,
            anchors,
        }
    }

    /// The anchor `anchor` of this glyph, or `None` if the font defines none (for example a stem
    /// anchor on a clef). O(1).
    #[must_use]
    pub fn anchor(&self, anchor: Anchor) -> Option<Point> {
        // `anchor as usize` is the variant's index, always < Anchor::COUNT because the array has
        // exactly one slot per variant (both come from the same `anchors!` list): `get` never
        // misses, and if it ever did, "no anchor" is the safe answer.
        self.anchors.get(anchor as usize).copied().flatten()
    }
}

/// Generates [`Glyph`] from one list, so that the variants, their SMuFL names, their code points
/// and the list of all of them can never disagree. Each line: `Variant = "smuflName", 0xCODE,
/// "what it is"`.
macro_rules! glyphs {
    ($($variant:ident = $name:literal, $code:literal, $doc:literal;)+) => {
        /// A SMuFL glyph the engraver uses, with its SMuFL name and its code point in Bravura.
        ///
        /// Only the glyphs the engraver actually draws are listed (see "Adding a glyph" in the
        /// module docs). The discriminants are 0, 1, 2… in this order: they index the generated
        /// table.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum Glyph {
            $(
                #[doc = $doc]
                $variant,
            )+
        }

        impl Glyph {
            /// Every glyph, in table order. Used by the tests that generate and check the table.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// How many glyphs the table has.
            pub const COUNT: usize = Self::ALL.len();

            /// The glyph's SMuFL name, as the specification and `Bravura.json` spell it.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }

            /// The glyph's code point in Bravura (SMuFL's range in the Private Use Area).
            #[must_use]
            pub const fn code_point(self) -> char {
                match self {
                    $(Self::$variant => $code,)+
                }
            }
        }
    };
}

glyphs! {
    // Clefs (SMuFL range "Clefs", U+E050–U+E07F).
    GClef = "gClef", '\u{E050}', "G clef (treble clef on line 2).";
    GClef15mb = "gClef15mb", '\u{E051}', "G clef with a 15 below: sounds two octaves lower.";
    GClef8vb = "gClef8vb", '\u{E052}', "G clef with an 8 below: sounds an octave lower (tenor voice).";
    GClef8va = "gClef8va", '\u{E053}', "G clef with an 8 above: sounds an octave higher.";
    GClef15ma = "gClef15ma", '\u{E054}', "G clef with a 15 above: sounds two octaves higher.";
    CClef = "cClef", '\u{E05C}', "C clef (alto on line 3, tenor on line 4, and the other C clefs).";
    FClef = "fClef", '\u{E062}', "F clef (bass clef on line 4).";
    FClef15mb = "fClef15mb", '\u{E063}', "F clef with a 15 below: sounds two octaves lower.";
    FClef8vb = "fClef8vb", '\u{E064}', "F clef with an 8 below: sounds an octave lower.";
    FClef8va = "fClef8va", '\u{E065}', "F clef with an 8 above: sounds an octave higher.";
    FClef15ma = "fClef15ma", '\u{E066}', "F clef with a 15 above: sounds two octaves higher.";
    UnpitchedPercussionClef1 = "unpitchedPercussionClef1", '\u{E069}', "Percussion clef (two thick vertical lines).";
    GClefChange = "gClefChange", '\u{E07A}', "G clef change: the smaller G clef of a change inside a line (F2.19a1).";
    CClefChange = "cClefChange", '\u{E07B}', "C clef change: the smaller C clef of a change inside a line.";
    FClefChange = "fClefChange", '\u{E07C}', "F clef change: the smaller F clef of a change inside a line.";
    // Time signatures (range "Time signatures", U+E080–U+E09F).
    TimeSig0 = "timeSig0", '\u{E080}', "Time signature digit 0.";
    TimeSig1 = "timeSig1", '\u{E081}', "Time signature digit 1.";
    TimeSig2 = "timeSig2", '\u{E082}', "Time signature digit 2.";
    TimeSig3 = "timeSig3", '\u{E083}', "Time signature digit 3.";
    TimeSig4 = "timeSig4", '\u{E084}', "Time signature digit 4.";
    TimeSig5 = "timeSig5", '\u{E085}', "Time signature digit 5.";
    TimeSig6 = "timeSig6", '\u{E086}', "Time signature digit 6.";
    TimeSig7 = "timeSig7", '\u{E087}', "Time signature digit 7.";
    TimeSig8 = "timeSig8", '\u{E088}', "Time signature digit 8.";
    TimeSig9 = "timeSig9", '\u{E089}', "Time signature digit 9.";
    TimeSigCommon = "timeSigCommon", '\u{E08A}', "Common time (C).";
    TimeSigCutCommon = "timeSigCutCommon", '\u{E08B}', "Cut time (C with a vertical stroke).";
    TimeSigPlus = "timeSigPlus", '\u{E08C}', "Plus sign between the groups of an additive meter (3+2+2/8), at digit height.";
    TimeSigPlusSmall = "timeSigPlusSmall", '\u{E08D}', "Smaller plus sign for additive meters.";
    // Tuplet numbers (range "Tuplets", U+E880–U+E88F; F2.19a2): bold italic digits drawn at full
    // size over a tuplet's bracket, and the colon of a ratio (3:2).
    Tuplet0 = "tuplet0", '\u{E880}', "Tuplet number digit 0.";
    Tuplet1 = "tuplet1", '\u{E881}', "Tuplet number digit 1.";
    Tuplet2 = "tuplet2", '\u{E882}', "Tuplet number digit 2.";
    Tuplet3 = "tuplet3", '\u{E883}', "Tuplet number digit 3.";
    Tuplet4 = "tuplet4", '\u{E884}', "Tuplet number digit 4.";
    Tuplet5 = "tuplet5", '\u{E885}', "Tuplet number digit 5.";
    Tuplet6 = "tuplet6", '\u{E886}', "Tuplet number digit 6.";
    Tuplet7 = "tuplet7", '\u{E887}', "Tuplet number digit 7.";
    Tuplet8 = "tuplet8", '\u{E888}', "Tuplet number digit 8.";
    Tuplet9 = "tuplet9", '\u{E889}', "Tuplet number digit 9.";
    TupletColon = "tupletColon", '\u{E88A}', "The colon of a tuplet ratio (3:2).";
    // Noteheads (range "Noteheads", U+E0A0–U+E0FF).
    NoteheadDoubleWhole = "noteheadDoubleWhole", '\u{E0A0}', "Breve (double whole note) notehead.";
    NoteheadWhole = "noteheadWhole", '\u{E0A2}', "Whole note (semibreve) notehead.";
    NoteheadHalf = "noteheadHalf", '\u{E0A3}', "Half note (minim) notehead.";
    NoteheadBlack = "noteheadBlack", '\u{E0A4}', "Black notehead: quarter note (crotchet) and shorter.";
    // Augmentation dot (range "Individual notes", U+E1D0–U+E1EF).
    AugmentationDot = "augmentationDot", '\u{E1E7}', "Augmentation dot.";
    // Flags (range "Flags", U+E240–U+E25F): "up" flags go on stems pointing up.
    Flag8thUp = "flag8thUp", '\u{E240}', "Eighth note flag, stem up.";
    Flag8thDown = "flag8thDown", '\u{E241}', "Eighth note flag, stem down.";
    Flag16thUp = "flag16thUp", '\u{E242}', "16th note flag, stem up.";
    Flag16thDown = "flag16thDown", '\u{E243}', "16th note flag, stem down.";
    Flag32ndUp = "flag32ndUp", '\u{E244}', "32nd note flag, stem up.";
    Flag32ndDown = "flag32ndDown", '\u{E245}', "32nd note flag, stem down.";
    Flag64thUp = "flag64thUp", '\u{E246}', "64th note flag, stem up.";
    Flag64thDown = "flag64thDown", '\u{E247}', "64th note flag, stem down.";
    Flag128thUp = "flag128thUp", '\u{E248}', "128th note flag, stem up.";
    Flag128thDown = "flag128thDown", '\u{E249}', "128th note flag, stem down.";
    // The slash of an acciaccatura (range "Grace notes", U+E560–U+E56F; F2.19a3), placed at the
    // `graceNoteSlash` anchors of an eighth flag, small like its note.
    GraceNoteSlashStemUp = "graceNoteSlashStemUp", '\u{E564}', "Slash through an up stem: the acciaccatura's stroke.";
    // Its mirror for a grace chord whose stem the user forced down (F2.22c2b, ADR-0067 M9).
    GraceNoteSlashStemDown = "graceNoteSlashStemDown", '\u{E565}', "Slash through a down stem: the acciaccatura's stroke on a stem forced down.";
    // Single-note tremolos (range "Tremolos", U+E220–U+E23F; F2.19a1).
    Tremolo1 = "tremolo1", '\u{E220}', "One tremolo stroke through a stem.";
    Tremolo2 = "tremolo2", '\u{E221}', "Two tremolo strokes.";
    Tremolo3 = "tremolo3", '\u{E222}', "Three tremolo strokes.";
    Tremolo4 = "tremolo4", '\u{E223}', "Four tremolo strokes.";
    // Accidentals (range "Standard accidentals", U+E260–U+E26F).
    AccidentalFlat = "accidentalFlat", '\u{E260}', "Flat.";
    AccidentalNatural = "accidentalNatural", '\u{E261}', "Natural.";
    AccidentalSharp = "accidentalSharp", '\u{E262}', "Sharp.";
    AccidentalDoubleSharp = "accidentalDoubleSharp", '\u{E263}', "Double sharp.";
    AccidentalDoubleFlat = "accidentalDoubleFlat", '\u{E264}', "Double flat.";
    // Small accidentals: Bravura's own glyphs in the private range (stylistic alternates, not in
    // the SMuFL ranges), used above a trill for its auxiliary note (F2.19a1).
    AccidentalFlatSmall = "accidentalFlatSmall", '\u{F427}', "Small flat (a trill's auxiliary note).";
    AccidentalNaturalSmall = "accidentalNaturalSmall", '\u{F428}', "Small natural (a trill's auxiliary note).";
    AccidentalSharpSmall = "accidentalSharpSmall", '\u{F429}', "Small sharp (a trill's auxiliary note).";
    // Articulations (range "Articulation", U+E4A0–U+E4BF, and the soft accent of "Articulation
    // supplement", U+ED40–U+ED4F): an above and a below form of each (F2.19a1).
    ArticAccentAbove = "articAccentAbove", '\u{E4A0}', "Accent above.";
    ArticAccentBelow = "articAccentBelow", '\u{E4A1}', "Accent below.";
    ArticStaccatoAbove = "articStaccatoAbove", '\u{E4A2}', "Staccato above.";
    ArticStaccatoBelow = "articStaccatoBelow", '\u{E4A3}', "Staccato below.";
    ArticTenutoAbove = "articTenutoAbove", '\u{E4A4}', "Tenuto above.";
    ArticTenutoBelow = "articTenutoBelow", '\u{E4A5}', "Tenuto below.";
    ArticStaccatissimoAbove = "articStaccatissimoAbove", '\u{E4A6}', "Staccatissimo above.";
    ArticStaccatissimoBelow = "articStaccatissimoBelow", '\u{E4A7}', "Staccatissimo below.";
    ArticStaccatissimoStrokeAbove = "articStaccatissimoStrokeAbove", '\u{E4AA}', "Staccatissimo stroke above: the spiccato of MusicXML.";
    ArticStaccatissimoStrokeBelow = "articStaccatissimoStrokeBelow", '\u{E4AB}', "Staccatissimo stroke below: the spiccato of MusicXML.";
    ArticMarcatoAbove = "articMarcatoAbove", '\u{E4AC}', "Marcato above.";
    ArticMarcatoBelow = "articMarcatoBelow", '\u{E4AD}', "Marcato below.";
    ArticTenutoStaccatoAbove = "articTenutoStaccatoAbove", '\u{E4B2}', "Louré (tenuto-staccato) above: the portato.";
    ArticTenutoStaccatoBelow = "articTenutoStaccatoBelow", '\u{E4B3}', "Louré (tenuto-staccato) below: the portato.";
    ArticStressAbove = "articStressAbove", '\u{E4B6}', "Stress above.";
    ArticStressBelow = "articStressBelow", '\u{E4B7}', "Stress below.";
    ArticUnstressAbove = "articUnstressAbove", '\u{E4B8}', "Unstress above.";
    ArticUnstressBelow = "articUnstressBelow", '\u{E4B9}', "Unstress below.";
    ArticSoftAccentAbove = "articSoftAccentAbove", '\u{ED40}', "Soft accent above.";
    ArticSoftAccentBelow = "articSoftAccentBelow", '\u{ED41}', "Soft accent below.";
    // Fermatas (range "Holds and pauses", U+E4C0–U+E4DF): above the staff in one voice; below
    // it for a down-stem voice of a voiced cell (F2.20a1, V7).
    FermataAbove = "fermataAbove", '\u{E4C0}', "Fermata above.";
    FermataShortAbove = "fermataShortAbove", '\u{E4C4}', "Short fermata above.";
    FermataLongAbove = "fermataLongAbove", '\u{E4C6}', "Long fermata above.";
    FermataVeryLongAbove = "fermataVeryLongAbove", '\u{E4C8}', "Very long fermata above.";
    FermataBelow = "fermataBelow", '\u{E4C1}', "Fermata below.";
    FermataShortBelow = "fermataShortBelow", '\u{E4C5}', "Short fermata below.";
    FermataLongBelow = "fermataLongBelow", '\u{E4C7}', "Long fermata below.";
    FermataVeryLongBelow = "fermataVeryLongBelow", '\u{E4C9}', "Very long fermata below.";
    // Ornaments (range "Common ornaments", U+E560–U+E56F).
    OrnamentTrill = "ornamentTrill", '\u{E566}', "Trill (tr).";
    OrnamentTurn = "ornamentTurn", '\u{E567}', "Turn.";
    OrnamentTurnInverted = "ornamentTurnInverted", '\u{E568}', "Inverted turn.";
    OrnamentShortTrill = "ornamentShortTrill", '\u{E56C}', "Short trill: the upper mordent.";
    OrnamentMordent = "ornamentMordent", '\u{E56D}', "Mordent: the lower mordent, with its stroke.";
    // Rests (range "Rests", U+E4E0–U+E4FF).
    RestMaxima = "restMaxima", '\u{E4E0}', "Maxima rest.";
    RestLonga = "restLonga", '\u{E4E1}', "Longa rest.";
    RestDoubleWhole = "restDoubleWhole", '\u{E4E2}', "Breve (double whole) rest.";
    RestWhole = "restWhole", '\u{E4E3}', "Whole rest (also the whole-bar rest).";
    RestHalf = "restHalf", '\u{E4E4}', "Half rest.";
    RestQuarter = "restQuarter", '\u{E4E5}', "Quarter rest.";
    Rest8th = "rest8th", '\u{E4E6}', "Eighth rest.";
    Rest16th = "rest16th", '\u{E4E7}', "16th rest.";
    Rest32nd = "rest32nd", '\u{E4E8}', "32nd rest.";
    Rest64th = "rest64th", '\u{E4E9}', "64th rest.";
    Rest128th = "rest128th", '\u{E4EA}', "128th rest.";
    // Repeats (ranges "Repeats", U+E040–U+E04F, and "Bar repeats", U+E500–U+E50F).
    RepeatDots = "repeatDots", '\u{E043}', "The two dots of a repeat barline, as one glyph.";
    RepeatDot = "repeatDot", '\u{E044}', "One repeat dot.";
    Repeat1Bar = "repeat1Bar", '\u{E500}', "One-bar repeat sign (%).";
    Repeat2Bars = "repeat2Bars", '\u{E501}', "Two-bar repeat sign, on the barline between them.";
    Repeat4Bars = "repeat4Bars", '\u{E502}', "Four-bar repeat sign, on the middle barline.";
    // Octaves (range "Octaves", U+E510–U+E51F; F2.19c2b). The signs of ottava lines: the full
    // sign at a line's start (8va above, 8vb below, as MuseScore writes them by default: owner's
    // choice P1), and the number alone between parentheses where a line continues on a new row
    // (P5, Dorico's and Gould's "(8)").
    Ottava = "ottava", '\u{E510}', "8: the number alone, between parentheses at the start of a row an ottava line continues on.";
    OttavaAlta = "ottavaAlta", '\u{E511}', "8va: the sign of an ottava alta (one octave higher).";
    Quindicesima = "quindicesima", '\u{E514}', "15: the number alone, for a continued quindicesima.";
    QuindicesimaAlta = "quindicesimaAlta", '\u{E515}', "15ma: two octaves higher.";
    Ventiduesima = "ventiduesima", '\u{E517}', "22: the number alone, for a continued ventiduesima.";
    VentiduesimaAlta = "ventiduesimaAlta", '\u{E518}', "22ma: three octaves higher.";
    OctaveParensLeft = "octaveParensLeft", '\u{E51A}', "The left parenthesis around a continued octave sign.";
    OctaveParensRight = "octaveParensRight", '\u{E51B}', "The right parenthesis around a continued octave sign.";
    OttavaBassaVb = "ottavaBassaVb", '\u{E51C}', "8vb: one octave lower.";
    QuindicesimaBassaMb = "quindicesimaBassaMb", '\u{E51D}', "15mb: two octaves lower.";
    VentiduesimaBassaMb = "ventiduesimaBassaMb", '\u{E51E}', "22mb: three octaves lower.";
    // Dynamics (range "Dynamics", U+E520–U+E54F; F2.19c1). The single letters compose a dynamic
    // the model holds as free text made only of dynamic letters ("sfffz"); every named dynamic of
    // the model has a precomposed glyph, whose spacing and kerning Bravura's designer chose.
    DynamicPiano = "dynamicPiano", '\u{E520}', "Dynamic letter p (piano).";
    DynamicMezzo = "dynamicMezzo", '\u{E521}', "Dynamic letter m (mezzo); its height sets where a hairpin meets the letters.";
    DynamicForte = "dynamicForte", '\u{E522}', "Dynamic letter f (forte).";
    DynamicRinforzando = "dynamicRinforzando", '\u{E523}', "Dynamic letter r (rinforzando).";
    DynamicSforzando = "dynamicSforzando", '\u{E524}', "Dynamic letter s (sforzando).";
    DynamicZ = "dynamicZ", '\u{E525}', "Dynamic letter z.";
    DynamicNiente = "dynamicNiente", '\u{E526}', "Dynamic letter n (niente).";
    DynamicPPPPPP = "dynamicPPPPPP", '\u{E527}', "pppppp.";
    DynamicPPPPP = "dynamicPPPPP", '\u{E528}', "ppppp.";
    DynamicPPPP = "dynamicPPPP", '\u{E529}', "pppp.";
    DynamicPPP = "dynamicPPP", '\u{E52A}', "ppp.";
    DynamicPP = "dynamicPP", '\u{E52B}', "pp.";
    DynamicMP = "dynamicMP", '\u{E52C}', "mp.";
    DynamicMF = "dynamicMF", '\u{E52D}', "mf.";
    DynamicPF = "dynamicPF", '\u{E52E}', "pf.";
    DynamicFF = "dynamicFF", '\u{E52F}', "ff.";
    DynamicFFF = "dynamicFFF", '\u{E530}', "fff.";
    DynamicFFFF = "dynamicFFFF", '\u{E531}', "ffff.";
    DynamicFFFFF = "dynamicFFFFF", '\u{E532}', "fffff.";
    DynamicFFFFFF = "dynamicFFFFFF", '\u{E533}', "ffffff.";
    DynamicFortePiano = "dynamicFortePiano", '\u{E534}', "fp (forte-piano).";
    DynamicForzando = "dynamicForzando", '\u{E535}', "fz (forzando).";
    DynamicSforzando1 = "dynamicSforzando1", '\u{E536}', "sf (sforzando).";
    DynamicSforzandoPiano = "dynamicSforzandoPiano", '\u{E537}', "sfp.";
    DynamicSforzandoPianissimo = "dynamicSforzandoPianissimo", '\u{E538}', "sfpp.";
    DynamicSforzato = "dynamicSforzato", '\u{E539}', "sfz (sforzato).";
    DynamicSforzatoFF = "dynamicSforzatoFF", '\u{E53B}', "sffz.";
    DynamicRinforzando1 = "dynamicRinforzando1", '\u{E53C}', "rf (rinforzando).";
    DynamicRinforzando2 = "dynamicRinforzando2", '\u{E53D}', "rfz (rinforzando).";
    DynamicNienteForHairpin = "dynamicNienteForHairpin", '\u{E541}', "The small circle at the closed end of a hairpin to or from nothing (niente).";
    // Arpeggios (range "Multi-segment lines", U+EAA0–U+EB0F): horizontal segments, drawn rotated
    // a quarter turn anticlockwise so that the line runs upwards (`ItemKind::GlyphUpwards`).
    WiggleArpeggiatoUp = "wiggleArpeggiatoUp", '\u{EAA9}', "One segment of an arpeggio's wavy line.";
    WiggleArpeggiatoUpArrow = "wiggleArpeggiatoUpArrow", '\u{EAAD}', "The last segment of an upward arpeggio, ending in its arrow.";
    WiggleArpeggiatoDownArrow = "wiggleArpeggiatoDownArrow", '\u{EAAE}', "The first segment of a downward arpeggio, starting with its arrow.";
    // Staff brackets (range "Staff brackets and dividers", U+E000–U+E00F; F2.20a2a2): the brace
    // joining the staves of one instrument, drawn scaled to their height (`ItemKind::Brace`), and
    // the two ends of a bracket (F2.20a2b2).
    Brace = "brace", '\u{E000}', "The brace at the start of a multi-staff instrument's staves (a piano's).";
    // The ends of a bracket (F2.20a2b2, ADR-0058): the hooks curling right over the start of the
    // staves, their baseline across the bracket's thick line (x 0 … 0.5, Bravura's bracket
    // thickness), so that each sits on one end of the line drawn between them (`ItemKind::Bracket`).
    BracketTop = "bracketTop", '\u{E003}', "The top end of a bracket, curling up and right from its thick line.";
    BracketBottom = "bracketBottom", '\u{E004}', "The bottom end of a bracket, curling down and right from its thick line.";
}

/// Generates [`Anchor`] from one list, with the same guarantees as `glyphs!`.
macro_rules! anchors {
    ($($variant:ident = $name:literal, $doc:literal;)+) => {
        /// A SMuFL anchor: a named point of a glyph where something else attaches.
        ///
        /// Only the anchors that the glyphs of [`Glyph`] define are listed (the generator test
        /// fails if a listed glyph has an anchor missing here).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Anchor {
            $(
                #[doc = $doc]
                $variant,
            )+
        }

        impl Anchor {
            /// Every anchor, in table order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// How many anchors there are: the size of each glyph's anchor array.
            pub const COUNT: usize = Self::ALL.len();

            /// The anchor's SMuFL name, as `Bravura.json` spells it.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }
        }
    };
}

anchors! {
    StemUpSe = "stemUpSE", "Where an up stem's bottom-right corner meets a notehead.";
    StemDownNw = "stemDownNW", "Where a down stem's top-left corner meets a notehead.";
    StemUpNw = "stemUpNW", "Where an up stem's end meets a flag (on flags).";
    StemDownSw = "stemDownSW", "Where a down stem's end meets a flag (on flags).";
    SplitStemUpSe = "splitStemUpSE", "Split stem up, bottom-right (notehead clusters).";
    SplitStemUpSw = "splitStemUpSW", "Split stem up, bottom-left.";
    SplitStemDownNe = "splitStemDownNE", "Split stem down, top-right.";
    SplitStemDownNw = "splitStemDownNW", "Split stem down, top-left.";
    NoteheadOrigin = "noteheadOrigin", "Where the oval of a notehead with extra strokes (a breve's bars) starts.";
    CutOutNe = "cutOutNE", "Top-right corner of the empty area of an accidental, where another symbol may tuck in.";
    CutOutSe = "cutOutSE", "Bottom-right corner of the empty area of an accidental.";
    CutOutSw = "cutOutSW", "Bottom-left corner of the empty area of an accidental.";
    CutOutNw = "cutOutNW", "Top-left corner of the empty area of an accidental.";
    GraceNoteSlashSw = "graceNoteSlashSW", "Bottom-left end of a grace-note slash on an up stem.";
    GraceNoteSlashNe = "graceNoteSlashNE", "Top-right end of a grace-note slash on an up stem.";
    GraceNoteSlashNw = "graceNoteSlashNW", "Top-left end of a grace-note slash on a down stem.";
    GraceNoteSlashSe = "graceNoteSlashSE", "Bottom-right end of a grace-note slash on a down stem.";
    RepeatOffset = "repeatOffset", "Where the next segment of a multi-segment line starts (an arpeggio's wavy line, before its rotation).";
    OpticalCenter = "opticalCenter", "The point a dynamic is centred on under its note, chosen by the font's designer (F2.19c1): the bowl of a p, not the middle of an mp's box.";
}

/// Builds a glyph's anchor array from the few anchors it has: every other slot is `None`.
/// `const`, so the generated table is still built entirely at compile time; O(anchors listed).
#[expect(
    clippy::indexing_slicing,
    reason = "evaluated only while compiling the generated table: an index out of range there is a \
              build error, never a panic at run time"
)]
pub(crate) const fn anchors(list: &[(Anchor, Point)]) -> [Option<Point>; Anchor::COUNT] {
    let mut out = [None; Anchor::COUNT];
    // A `while` loop because `for` is not allowed in a `const fn` yet.
    let mut i = 0;
    while i < list.len() {
        let (anchor, point) = list[i];
        out[anchor as usize] = Some(point);
        i += 1;
    }
    out
}

/// What [`Glyph::metrics`] would answer for a glyph missing from the table, which cannot happen
/// (see there): no ink, no advance, no anchors.
const EMPTY_METRICS: GlyphMetrics = GlyphMetrics {
    advance: 0.0,
    bbox: BBox {
        sw: Point::new(0.0, 0.0),
        ne: Point::new(0.0, 0.0),
    },
    anchors: [None; Anchor::COUNT],
};

impl Glyph {
    /// The glyph's metrics from the generated table. O(1): one array access.
    #[must_use]
    pub fn metrics(self) -> &'static GlyphMetrics {
        // `self as usize` is the variant's index in `Glyph::ALL`; the table has exactly
        // `Glyph::COUNT` entries in the same order (the generator writes one per element of
        // `Glyph::ALL`, and an array of the wrong length would not compile against the type
        // `[GlyphMetrics; Glyph::COUNT]`). So `get` never misses; the fallback (an empty glyph)
        // exists only because library code never panics, and is loud in debug builds.
        some_or(table::METRICS.get(self as usize), &EMPTY_METRICS)
    }

    /// Whether the glyph is a flag (SMuFL's range "Flags", eighth to 128th, up or down): the
    /// thin end of a stem, which the row's vertical profile counts on its own (F2.20a3c). O(1).
    #[must_use]
    pub const fn is_flag(self) -> bool {
        matches!(
            self,
            Self::Flag8thUp
                | Self::Flag8thDown
                | Self::Flag16thUp
                | Self::Flag16thDown
                | Self::Flag32ndUp
                | Self::Flag32ndDown
                | Self::Flag64thUp
                | Self::Flag64thDown
                | Self::Flag128thUp
                | Self::Flag128thDown
        )
    }
}

/// The line thicknesses and distances the font's designer recommends, in staff spaces (SMuFL's
/// `engravingDefaults`, every numeric field; the text font family is not a number and the engraver
/// chooses its own, ADR-0044).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngravingDefaults {
    /// Thickness of the shaft of an arrow.
    pub arrow_shaft_thickness: f32,
    /// Distance between the two lines of a double barline.
    pub barline_separation: f32,
    /// Distance between two beams of a group (16ths and shorter).
    pub beam_spacing: f32,
    /// Thickness of a beam.
    pub beam_thickness: f32,
    /// Thickness of the vertical line of a bracket grouping staves.
    pub bracket_thickness: f32,
    /// Length of a dash of a dashed barline.
    pub dashed_barline_dash_length: f32,
    /// Length of a gap of a dashed barline.
    pub dashed_barline_gap_length: f32,
    /// Thickness of a dashed barline.
    pub dashed_barline_thickness: f32,
    /// Thickness of the horizontal line of a multi-bar rest (H-bar).
    pub h_bar_thickness: f32,
    /// Thickness of a hairpin's lines.
    pub hairpin_thickness: f32,
    /// How far a ledger line extends beyond each side of a notehead.
    pub leger_line_extension: f32,
    /// Thickness of a ledger line.
    pub leger_line_thickness: f32,
    /// Thickness of a lyric extender line.
    pub lyric_line_thickness: f32,
    /// Thickness of the dashed line of an ottava.
    pub octave_line_thickness: f32,
    /// Thickness of a pedal line.
    pub pedal_line_thickness: f32,
    /// Distance between the dots of a repeat barline and the barline.
    pub repeat_barline_dot_separation: f32,
    /// Thickness of the lines of a volta bracket.
    pub repeat_ending_line_thickness: f32,
    /// Thickness of a slur at its ends.
    pub slur_endpoint_thickness: f32,
    /// Thickness of a slur in its middle.
    pub slur_midpoint_thickness: f32,
    /// Thickness of a staff line.
    pub staff_line_thickness: f32,
    /// Thickness of a stem.
    pub stem_thickness: f32,
    /// Thickness of a sub-bracket (a square bracket inside a bracket).
    pub sub_bracket_thickness: f32,
    /// Thickness of a box or circle around text (rehearsal marks).
    pub text_enclosure_thickness: f32,
    /// Thickness of a thick barline (final and repeat barlines).
    pub thick_barline_thickness: f32,
    /// Thickness of a thin barline.
    pub thin_barline_thickness: f32,
    /// Distance between the thin and the thick line of a final or repeat barline.
    pub thin_thick_barline_separation: f32,
    /// Thickness of a tie at its ends.
    pub tie_endpoint_thickness: f32,
    /// Thickness of a tie in its middle.
    pub tie_midpoint_thickness: f32,
    /// Thickness of a tuplet bracket.
    pub tuplet_bracket_thickness: f32,
}
