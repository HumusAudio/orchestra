// SPDX-License-Identifier: GPL-3.0-or-later

//! What the screen reader says about a selected object that is not a note, a chord or a rest
//! (SCALETTA F2.21c2b2b, ADR-0065 RD9): a clef change, a key change or an instrument's own key,
//! a dynamic, a hairpin, a slur, an ottava line, a group's bracket, a barline.
//!
//! # The sentence
//! The same shape as a note's (RD3): **what** it is first, its value, then **where** it is, then
//! the staff or the instrument it belongs to:
//!
//! ```text
//! treble clef        · measure 12 · beat 3            · Violin I
//! dynamic mezzo forte · measure 4  · beat 1            · Flute
//! crescendo hairpin   · from measure 4, beat 1 · to measure 6, beat 3 · Flute
//! └──── what ────┘    └──────────────── where ─────────────────┘   └ whose ┘
//! ```
//!
//! An object that lasts (a hairpin, a slur, an ottava line) is read **from** its start **to** its
//! end; when both are in the same bar the bar is said once ("measure 4, from beat 1, to beat 3",
//! G5). A key change of the whole score belongs to no staff, so nothing follows its place; a
//! group's bracket is read by the instruments it spans; a barline by the bar it ends.
//!
//! # Where the object is found
//! The selection keeps only the raw ID of what the view drew ([`Selected::Object`]); the model's
//! [`Document::object`](orchestra_core_model::Document::object) says which kind of object holds
//! it, then this module finds the object in its list (instrument by instrument, or the
//! document's). Each lookup is a scan of one kind's list, as the model's own checks do: lists are
//! sorted by score position, not by ID.
//!
//! # Which pitch, which key
//! A key change of the whole score is stored at **concert pitch** and has no staff: it is read as
//! stored (on a transposing staff the page shows it transposed; F2.21c2b2b reads the score's
//! key, since the click does not say which staff's drawing it came from). An instrument's own key
//! (an override) is read as stored too.
//!
//! [`Selected::Object`]: orchestra_core_model::Selected::Object

use std::num::NonZeroU64;

use orchestra_core_model::{
    Clef, ClefId, ClefSign, DynamicId, DynamicLevel, DynamicMark, GroupId, GroupKind, HairpinId,
    HairpinKind, HairpinStyle, Key, KeyChangeId, KeyOverride, KeySignature, Mode, ObjectRef,
    OttavaId, OttavaKind, ScorePoint, SlurId,
};
use orchestra_core_time::BarIndex;
use orchestra_i18n::FluentArgs;
use orchestra_notation_layout::primitive::Barline;

use super::{Reader, step_word};

impl Reader<'_> {
    /// The segments of the object holding the raw ID `raw` (RD9), or `None` when its kind has no
    /// reading yet (a tempo mark, a volta, a marker…: the engraver does not draw them with an ID
    /// yet, so they cannot be clicked) or the ID names nothing.
    ///
    /// # Cost
    /// [`Document::object`](orchestra_core_model::Document::object) (a scan of the document's
    /// objects), then one scan of the found kind's list, then a handful of Fluent formattings.
    pub(super) fn other(&self, raw: NonZeroU64, out: &mut Vec<String>) -> Option<()> {
        match self.doc.object(raw)? {
            ObjectRef::Bar(bar) => self.barline(bar, out),
            ObjectRef::ClefChange(id) => self.clef_change(id, out),
            ObjectRef::KeyChange(id) => self.key_change(id, out),
            ObjectRef::KeyOverride(id) => self.key_override(id, out),
            ObjectRef::Dynamic(id) => self.dynamic_object(id, out),
            ObjectRef::Hairpin(id) => self.hairpin(id, out),
            ObjectRef::Slur(id) => self.slur(id, out),
            ObjectRef::Ottava(id) => self.ottava(id, out),
            ObjectRef::Group(id) => self.group(id, out),
            // Not drawn with an ID yet (the engraver does not place them, or not as their own
            // targets): never selected, so never read. Their readings come with their drawing.
            ObjectRef::Event(_)
            // A voice draws nothing of its own (F2.22c2a): its events are read as events.
            | ObjectRef::Voice(_)
            | ObjectRef::Tuplet(_)
            | ObjectRef::TempoMark(_)
            | ObjectRef::RepeatStart(_)
            | ObjectRef::RepeatEnd(_)
            | ObjectRef::Volta(_)
            | ObjectRef::Marker(_)
            | ObjectRef::Jump(_)
            | ObjectRef::BarRepeat(_)
            | ObjectRef::PassRule(_)
            | ObjectRef::Break(_)
            | ObjectRef::BarSpacing(_)
            // A stem choice (F2.22c2b) is a property of its chord, never selected by itself.
            | ObjectRef::Stem(_)
            | ObjectRef::Spacing
            | ObjectRef::InitialTempo
            | ObjectRef::InitialKey
            | ObjectRef::InitialClef(_)
            | ObjectRef::Numbering => None,
        }
    }

    /// A clef change: its clef, where it is, its staff.
    fn clef_change(&self, id: ClefId, out: &mut Vec<String>) -> Option<()> {
        // The staff that holds the change: one scan of every staff's list.
        let (staff, mark) = self
            .doc
            .tracks()
            .iter()
            .flat_map(|t| t.instrument().staves())
            .find_map(|s| {
                s.clef_changes()
                    .as_slice()
                    .iter()
                    .find(|m| m.id() == id)
                    .map(|m| (s.id(), m))
            })?;
        out.push(self.clef(*mark.value())?);
        self.place(mark.bar(), mark.offset(), out)?;
        out.push(self.staff(staff)?);
        Some(())
    }

    /// A key change of the whole score: the key, where it is (no staff: it is everyone's).
    fn key_change(&self, id: KeyChangeId, out: &mut Vec<String>) -> Option<()> {
        let mark = self
            .doc
            .key_changes()
            .as_slice()
            .iter()
            .find(|m| m.id() == id)?;
        self.key(KeySignature::Key(*mark.value()), out)?;
        self.place(mark.bar(), mark.offset(), out)
    }

    /// An instrument's own key from a point on: the key, or "no key signature", or "key signature of the score" when it follows the score again; where; the instrument.
    fn key_override(&self, id: KeyChangeId, out: &mut Vec<String>) -> Option<()> {
        let (name, mark) = self.doc.tracks().iter().find_map(|t| {
            let instrument = t.instrument();
            instrument
                .key_overrides()
                .as_slice()
                .iter()
                .find(|m| m.id() == id)
                .map(|m| (instrument.name().to_owned(), m))
        })?;
        match *mark.value() {
            KeyOverride::Signature(signature) => self.key(signature, out)?,
            KeyOverride::FollowScore => {
                out.push(self.format("score-reading-key-follow", &FluentArgs::new())?);
            }
        }
        self.place(mark.bar(), mark.offset(), out)?;
        out.push(self.instrument(name)?);
        Some(())
    }

    /// A dynamic: its words, where it is, its instrument.
    fn dynamic_object(&self, id: DynamicId, out: &mut Vec<String>) -> Option<()> {
        let (name, dynamic) = self.doc.tracks().iter().find_map(|t| {
            let instrument = t.instrument();
            instrument
                .dynamics()
                .iter()
                .find(|d| d.id() == id)
                .map(|d| (instrument.name().to_owned(), d))
        })?;
        out.push(self.dynamic(dynamic.mark())?);
        let at = dynamic.at();
        self.place(at.bar, at.offset, out)?;
        out.push(self.instrument(name)?);
        Some(())
    }

    /// A hairpin: its kind (and dal or al niente), from where to where, its instrument.
    fn hairpin(&self, id: HairpinId, out: &mut Vec<String>) -> Option<()> {
        let (name, hairpin) = self.doc.tracks().iter().find_map(|t| {
            let instrument = t.instrument();
            instrument
                .hairpins()
                .iter()
                .find(|h| h.id() == id)
                .map(|h| (instrument.name().to_owned(), h))
        })?;
        let shape = hairpin.shape();
        let mut args = FluentArgs::new();
        args.set(
            "kind",
            match shape.kind {
                HairpinKind::Crescendo => "crescendo",
                HairpinKind::Diminuendo => "diminuendo",
            },
        );
        args.set(
            "style",
            match shape.style {
                HairpinStyle::Wedge => "wedge",
                HairpinStyle::Text => "text",
            },
        );
        args.set("niente", if shape.niente { "yes" } else { "no" });
        out.push(self.format("score-reading-hairpin", &args)?);
        self.span(hairpin.start(), hairpin.end(), out)?;
        out.push(self.instrument(name)?);
        Some(())
    }

    /// A slur: from its first event's place to its last's, on the first event's staff.
    fn slur(&self, id: SlurId, out: &mut Vec<String>) -> Option<()> {
        let (_, slur) = self.doc.slur(id)?;
        let start = self.doc.event(slur.start())?;
        let end = self.doc.event(slur.end())?;
        out.push(self.format("score-reading-slur", &FluentArgs::new())?);
        self.span(
            ScorePoint {
                bar: start.bar(),
                offset: start.offset(),
            },
            ScorePoint {
                bar: end.bar(),
                offset: end.offset(),
            },
            out,
        )?;
        out.push(self.staff(start.event().staff())?);
        Some(())
    }

    /// An ottava line: its kind, from where to where, its staff.
    fn ottava(&self, id: OttavaId, out: &mut Vec<String>) -> Option<()> {
        let ottava = self
            .doc
            .tracks()
            .iter()
            .find_map(|t| t.instrument().ottavas().iter().find(|o| o.id() == id))?;
        let mut args = FluentArgs::new();
        args.set(
            "kind",
            match ottava.kind() {
                OttavaKind::OttavaAlta => "ottava-alta",
                OttavaKind::OttavaBassa => "ottava-bassa",
                OttavaKind::QuindicesimaAlta => "quindicesima-alta",
                OttavaKind::QuindicesimaBassa => "quindicesima-bassa",
                OttavaKind::VentiduesimaAlta => "ventiduesima-alta",
                OttavaKind::VentiduesimaBassa => "ventiduesima-bassa",
            },
        );
        out.push(self.format("score-reading-ottava", &args)?);
        self.span(ottava.start(), ottava.end(), out)?;
        out.push(self.staff(ottava.staff())?);
        Some(())
    }

    /// A group's bracket or sub-bracket: its kind, then the instruments it spans.
    fn group(&self, id: GroupId, out: &mut Vec<String>) -> Option<()> {
        let group = self.doc.group(id)?;
        let mut args = FluentArgs::new();
        args.set(
            "kind",
            match group.kind() {
                GroupKind::Bracket { .. } => "bracket",
                GroupKind::SubBracket => "sub-bracket",
            },
        );
        out.push(self.format("score-reading-group", &args)?);
        let first = self.doc.track(group.first())?.instrument().name();
        let last = self.doc.track(group.last())?.instrument().name();
        let mut args = FluentArgs::new();
        args.set("first", first.to_owned());
        args.set("last", last.to_owned());
        args.set(
            "same",
            if group.first() == group.last() {
                "yes"
            } else {
                "no"
            },
        );
        out.push(self.format("score-reading-group-span", &args)?);
        Some(())
    }

    /// A barline, by the bar it ends (a click on a barline selects its bar's ID, the engraver's
    /// `bar_target`): its kind, with the engraver's own rule
    /// ([`orchestra_notation_layout::line::barline_after`]), then "end of measure 8".
    fn barline(&self, bar: orchestra_core_model::BarId, out: &mut Vec<String>) -> Option<()> {
        let index: BarIndex = self.doc.bars().index_of(bar)?;
        let kind = match orchestra_notation_layout::line::barline_after(self.doc, index) {
            Barline::Double => "double",
            Barline::Final => "final",
            Barline::RepeatStart => "repeat-start",
            Barline::RepeatEnd => "repeat-end",
            Barline::RepeatBoth => "repeat-both",
            // A single barline, and (`Barline` is non-exhaustive) any kind the engraver gains
            // later, read as a plain barline until it gets a name of its own.
            _ => "single",
        };
        let mut args = FluentArgs::new();
        args.set("kind", kind);
        out.push(self.format("score-reading-barline", &args)?);
        let mut args = FluentArgs::new();
        args.set("bar", self.bar(bar)?);
        out.push(self.format("score-reading-bar-end", &args)?);
        Some(())
    }

    /// A clef by its name ("treble clef", "alto clef"): the clefs that have one, from the sign,
    /// its line and its octave; any other ("G clef on line 3") by sign and line.
    fn clef(&self, clef: Clef) -> Option<String> {
        let name = match (clef.sign(), clef.line(), clef.octave()) {
            (ClefSign::G, 2, 0) => Some("treble"),
            (ClefSign::G, 2, -1) => Some("treble-8vb"),
            (ClefSign::G, 2, 1) => Some("treble-8va"),
            (ClefSign::G, 2, -2) => Some("treble-15mb"),
            (ClefSign::G, 2, 2) => Some("treble-15ma"),
            (ClefSign::G, 1, 0) => Some("french-violin"),
            (ClefSign::F, 4, 0) => Some("bass"),
            (ClefSign::F, 4, -1) => Some("bass-8vb"),
            (ClefSign::F, 4, 1) => Some("bass-8va"),
            (ClefSign::F, 3, 0) => Some("baritone-f"),
            (ClefSign::F, 5, 0) => Some("sub-bass"),
            (ClefSign::C, 1, 0) => Some("soprano"),
            (ClefSign::C, 2, 0) => Some("mezzo-soprano"),
            (ClefSign::C, 3, 0) => Some("alto"),
            (ClefSign::C, 4, 0) => Some("tenor"),
            (ClefSign::C, 5, 0) => Some("baritone-c"),
            (ClefSign::Percussion, _, _) => Some("percussion"),
            _ => None,
        };
        let mut args = FluentArgs::new();
        if let Some(name) = name {
            args.set("clef", name);
            return self.format("score-reading-clef", &args);
        }
        args.set(
            "sign",
            match clef.sign() {
                ClefSign::G => "g",
                ClefSign::F => "f",
                ClefSign::C | ClefSign::Percussion => "c",
            },
        );
        args.set("line", u64::from(clef.line()));
        self.format("score-reading-clef-other", &args)
    }

    /// A key signature: "key signature", then the key's name when its mode gives it a tonic ("D
    /// major"), then its accidentals ("2 sharps"); or "no key signature" for an instrument that
    /// shows none.
    fn key(&self, signature: KeySignature, out: &mut Vec<String>) -> Option<()> {
        let KeySignature::Key(key) = signature else {
            out.push(self.format("score-reading-key-none", &FluentArgs::new())?);
            return Some(());
        };
        out.push(self.format("score-reading-key-signature", &FluentArgs::new())?);
        let Key::Traditional(key) = key;
        if let Some((step, alteration)) = key.tonic() {
            // The tonic as a pitch class: the step and its accidental, without an octave.
            let alter = match alteration.semitones().numerator() {
                1 => "sharp",
                -1 => "flat",
                2 => "double-sharp",
                -2 => "double-flat",
                3 => "triple-sharp",
                -3 => "triple-flat",
                _ => "natural",
            };
            let mode = match key.mode() {
                Mode::Major => "major",
                Mode::Minor => "minor",
                Mode::Dorian => "dorian",
                Mode::Phrygian => "phrygian",
                Mode::Lydian => "lydian",
                Mode::Mixolydian => "mixolydian",
                Mode::Locrian => "locrian",
                Mode::None => "none",
            };
            let mut args = FluentArgs::new();
            args.set("step", step_word(step));
            args.set("alter", alter);
            args.set("mode", mode);
            out.push(self.format("score-key", &args)?);
        }
        let fifths = key.fifths();
        let mut args = FluentArgs::new();
        args.set("count", u64::from(fifths.unsigned_abs()));
        args.set(
            "kind",
            match fifths.signum() {
                1 => "sharps",
                -1 => "flats",
                _ => "none",
            },
        );
        out.push(self.format("score-reading-key-accidentals", &args)?);
        Some(())
    }

    /// A dynamic spoken in words (G4): "dynamic mezzo forte", not "m f", which is what a screen
    /// reader would make of the letters. The Italian words are the musicians' in every language.
    /// A dynamic of the user's own text ("sempre f") is read as written.
    fn dynamic(&self, mark: &DynamicMark) -> Option<String> {
        let mut args = FluentArgs::new();
        let word = match mark {
            DynamicMark::Level(level) => level_word(*level),
            DynamicMark::Sf => "sf",
            DynamicMark::Sfz => "sfz",
            DynamicMark::Sffz => "sffz",
            DynamicMark::Fz => "fz",
            DynamicMark::Rf => "rf",
            DynamicMark::Rfz => "rfz",
            DynamicMark::Fp => "fp",
            DynamicMark::Sfp => "sfp",
            DynamicMark::Sfpp => "sfpp",
            DynamicMark::Pf => "pf",
            DynamicMark::Niente => "niente",
            DynamicMark::Other(other) => {
                args.set("text", other.text().to_owned());
                "other"
            }
        };
        args.set("mark", word);
        self.format("score-reading-dynamic", &args)
    }

    /// "from measure 4, beat 1", "to measure 6, beat 3" for an object from `start` to `end`;
    /// "measure 4", "from beat 1", "to beat 3" when both are in the same bar (G5). In a free bar
    /// (no beats) the same bar is said once, with nothing after it.
    fn span(&self, start: ScorePoint, end: ScorePoint, out: &mut Vec<String>) -> Option<()> {
        let separator = self.format("score-reading-separator", &FluentArgs::new())?;
        if start.bar == end.bar {
            out.push(self.bar(start.bar)?);
            if let (Some(from), Some(to)) = (
                self.beat(start.bar, start.offset),
                self.beat(end.bar, end.offset),
            ) {
                out.push(self.endpoint("score-reading-from", "beat", from)?);
                out.push(self.endpoint("score-reading-to", "beat", to)?);
            }
            return Some(());
        }
        for (key, point) in [("score-reading-from", start), ("score-reading-to", end)] {
            let mut place = Vec::new();
            self.place(point.bar, point.offset, &mut place)?;
            out.push(self.endpoint(key, "bar", place.join(&separator))?);
        }
        Some(())
    }

    /// `key` ("score-reading-from" or "-to") around an already read place. `what` says whether
    /// the place starts with its bar ("bar") or only a beat ("beat"): Italian, French and Spanish
    /// choose the preposition's article by it ("dalla battuta", "dal movimento").
    fn endpoint(&self, key: &str, what: &'static str, place: String) -> Option<String> {
        let mut args = FluentArgs::new();
        args.set("what", what);
        args.set("place", place);
        self.format(key, &args)
    }

    /// The instrument by its name, as a staff of an instrument with one staff is read
    /// ([`Self::staff`]): objects that belong to the instrument (a dynamic, a hairpin, an
    /// instrument's own key) are not on one of its staves.
    fn instrument(&self, name: String) -> Option<String> {
        let mut args = FluentArgs::new();
        args.set("instrument", name);
        self.format("score-reading-staff", &args)
    }
}

/// The word Fluent selects on for a dynamic level.
const fn level_word(level: DynamicLevel) -> &'static str {
    match level {
        DynamicLevel::Pppppp => "pppppp",
        DynamicLevel::Ppppp => "ppppp",
        DynamicLevel::Pppp => "pppp",
        DynamicLevel::Ppp => "ppp",
        DynamicLevel::Pp => "pp",
        DynamicLevel::P => "p",
        DynamicLevel::Mp => "mp",
        DynamicLevel::Mf => "mf",
        DynamicLevel::F => "f",
        DynamicLevel::Ff => "ff",
        DynamicLevel::Fff => "fff",
        DynamicLevel::Ffff => "ffff",
        DynamicLevel::Fffff => "fffff",
        DynamicLevel::Ffffff => "ffffff",
    }
}

#[cfg(test)]
mod tests {
    //! The other objects' sentences (RD9) on a small document of known content: a piano (two
    //! staves) and a clarinet, three bars of 4/4. A key change to D major at bar 3 (so bar 2 ends
    //! with a double barline, bar 3 with the final one); an alto clef on the piano's lower staff at
    //! bar 2, beat 3; the clarinet without key signature from bar 2; a mezzo forte and two
    //! hairpins on the piano (a crescendo dal niente inside bar 1, a diminuendo from bar 2 to bar
    //! 3, beat 2); a slur from bar 1 to bar 2 on the upper staff; an ottava alta on it, bars 1–2;
    //! a bracket over both instruments.
    use std::num::NonZeroU64;

    use super::super::describe;
    use orchestra_core_model::{
        Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, DynamicLevel, DynamicMark,
        DynamicPlacement, GroupKind, HairpinKind, HairpinShape, HairpinStyle, InstrumentId,
        Interval, Key, KeyOverride, KeySignature, Metronome, Mode, NoteValue, OttavaKind, Pitch,
        Placement, ScorePoint, Selected, Selection, SlurPlacement, StaffId, Step, TempoMark,
    };
    use orchestra_core_time::{Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
    use orchestra_i18n::{Locale, Localizer};

    /// The raw IDs of what the tests select.
    struct Known {
        /// The three bars (their barlines).
        bars: [BarId; 3],
        /// Every other object, by name.
        objects: Vec<(&'static str, u64)>,
    }

    /// The duration `n/den` of a whole note.
    fn d(n: i64, den: i64) -> Duration {
        Duration::from_rational(Rational::new(n, den).unwrap())
    }

    /// The point `n/den` into `bar`.
    fn at(bar: BarId, n: i64, den: i64) -> ScorePoint {
        ScorePoint {
            bar,
            offset: d(n, den),
        }
    }

    /// A builder of a score in 4/4, C major, ♩ = 100, with no bars yet.
    fn blank() -> DocumentBuilder {
        let quarter = Tempo::new(d(1, 4), Rational::from_integer(100).unwrap()).unwrap();
        DocumentBuilder::new(
            MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap(),
            TempoMark::immediate(None, Metronome::shown(quarter)).unwrap(),
            Key::traditional(0, Mode::Major).unwrap(),
        )
        .unwrap()
    }

    /// A wedge hairpin of `kind` on `instrument`, placed on `staff`, from the first point of
    /// `span` to the second, `niente` or not: its raw ID.
    fn hairpin(
        b: &mut DocumentBuilder,
        instrument: InstrumentId,
        staff: StaffId,
        span: (ScorePoint, ScorePoint),
        kind: HairpinKind,
        niente: bool,
    ) -> u64 {
        b.add_hairpin(
            instrument,
            span.0,
            span.1,
            DynamicPlacement::instrument(staff),
            HairpinShape {
                kind,
                style: HairpinStyle::Wedge,
                niente,
            },
        )
        .unwrap()
        .get()
    }

    /// The key change to D major at the third of `bars`, the alto clef on `lower` at the second
    /// bar's beat 3, the clarinet's own "no key signature" from the second bar: their raw IDs, in
    /// the order the tests read them.
    fn keys_and_clef(
        b: &mut DocumentBuilder,
        bars: &[BarId; 3],
        lower: StaffId,
        clarinet: InstrumentId,
    ) -> Vec<(&'static str, u64)> {
        let key = b
            .add_key_change(
                bars[2],
                Duration::ZERO,
                Key::traditional(2, Mode::Major).unwrap(),
            )
            .unwrap();
        let clef = b
            .add_clef_change(lower, bars[1], d(1, 2), Clef::ALTO)
            .unwrap();
        let own_key = b
            .add_key_override(
                clarinet,
                bars[1],
                Duration::ZERO,
                KeyOverride::Signature(KeySignature::NoSignature),
            )
            .unwrap();
        vec![
            ("key", key.get()),
            ("clef", clef.get()),
            ("own key", own_key.get()),
        ]
    }

    /// The document described in the module documentation.
    fn document() -> (Document, Known) {
        let mut b = blank();
        let bars = [
            b.add_bar().unwrap(),
            b.add_bar().unwrap(),
            b.add_bar().unwrap(),
        ];
        let unison = Interval::new(0, Rational::ZERO);
        let piano = b
            .add_instrument_track("Piano", unison, &[Clef::TREBLE, Clef::BASS])
            .unwrap();
        let clarinet = b
            .add_instrument_track("Clarinet", unison, &[Clef::TREBLE]) // i18n-ignore: test data
            .unwrap();
        let (piano_id, voice, upper, lower) = {
            let instrument = b.document().track(piano).unwrap().instrument();
            (
                instrument.id(),
                instrument.voices()[0].id(),
                instrument.staves()[0].id(),
                instrument.staves()[1].id(),
            )
        };
        let clarinet_id = b.document().track(clarinet).unwrap().instrument().id();
        let note = |b: &mut DocumentBuilder, bar| {
            b.add_chord(
                Placement::new(voice, bar, Duration::ZERO),
                NoteValue::plain(BaseValue::Quarter),
                &[Pitch::new(Step::G, Alteration::NATURAL, 4)],
            )
            .unwrap()
            .event
        };
        let first = note(&mut b, bars[0]);
        let second = note(&mut b, bars[1]);
        let mut objects = keys_and_clef(&mut b, &bars, lower, clarinet_id);
        let dynamic = b
            .add_dynamic(
                piano_id,
                at(bars[0], 0, 1),
                DynamicPlacement::instrument(upper),
                DynamicMark::Level(DynamicLevel::Mf),
            )
            .unwrap();
        objects.push(("dynamic", dynamic.get()));
        let crescendo = hairpin(
            &mut b,
            piano_id,
            upper,
            (at(bars[0], 0, 1), at(bars[0], 3, 4)),
            HairpinKind::Crescendo,
            true,
        );
        objects.push(("crescendo", crescendo));
        let diminuendo = hairpin(
            &mut b,
            piano_id,
            upper,
            (at(bars[1], 0, 1), at(bars[2], 1, 4)),
            HairpinKind::Diminuendo,
            false,
        );
        objects.push(("diminuendo", diminuendo));
        let slur = b.add_slur(first, second, SlurPlacement::Auto).unwrap();
        objects.push(("slur", slur.get()));
        let ottava = b
            .add_ottava(
                upper,
                at(bars[0], 0, 1),
                at(bars[1], 1, 1),
                OttavaKind::OttavaAlta,
            )
            .unwrap();
        objects.push(("ottava", ottava.get()));
        let group = b
            .add_group(
                GroupKind::Bracket {
                    barlines_joined: true,
                },
                piano,
                clarinet,
            )
            .unwrap();
        objects.push(("group", group.get()));
        (b.build().unwrap(), Known { bars, objects })
    }

    /// The reading of the object with raw ID `raw` in `locale`.
    fn read(doc: &Document, raw: u64, locale: Locale) -> String {
        let mut selection = Selection::default();
        selection.select_only(Selected::Object(NonZeroU64::new(raw).unwrap()));
        describe(doc, &selection, false, &Localizer::new(locale).unwrap()).unwrap()
    }

    /// Every object read in `locale`, in the order of [`Known::objects`], then the three
    /// barlines.
    fn all(doc: &Document, known: &Known, locale: Locale) -> Vec<String> {
        known
            .objects
            .iter()
            .map(|(_, raw)| *raw)
            .chain(known.bars.iter().map(|bar| bar.get()))
            .map(|raw| read(doc, raw, locale))
            .collect()
    }

    #[test]
    fn each_object_says_what_where_and_whose_in_american_english() {
        let (doc, known) = document();
        assert_eq!(
            all(&doc, &known, Locale::EnUs),
            [
                "key signature, D major, 2 sharps, measure 3, beat 1",
                "alto clef, measure 2, beat 3, Piano, staff 2",
                "no key signature, measure 2, beat 1, Clarinet",
                "dynamic mezzo forte, measure 1, beat 1, Piano",
                "crescendo hairpin dal niente, measure 1, from beat 1, to beat 4, Piano",
                "diminuendo hairpin, from measure 2, beat 1, to measure 3, beat 2, Piano",
                "slur, from measure 1, beat 1, to measure 2, beat 1, Piano, staff 1",
                // The line ends exactly at the end of bar 2: no beat holds that point.
                "ottava alta, from measure 1, beat 1, to measure 2, Piano, staff 1",
                "bracket, from Piano to Clarinet",
                "barline, end of measure 1",
                "double barline, end of measure 2",
                "final barline, end of measure 3",
            ]
        );
    }

    #[test]
    fn italian_chooses_the_article_by_the_place() {
        let (doc, known) = document();
        assert_eq!(
            all(&doc, &known, Locale::It),
            [
                "armatura di chiave, Re maggiore, 2 diesis, battuta 3, movimento 1",
                "chiave di contralto, battuta 2, movimento 3, Piano, rigo 2",
                "nessuna armatura di chiave, battuta 2, movimento 1, Clarinet",
                "dinamica mezzo forte, battuta 1, movimento 1, Piano",
                "forcella crescendo dal niente, battuta 1, dal movimento 1, al movimento 4, Piano",
                "forcella diminuendo, dalla battuta 2, movimento 1, alla battuta 3, movimento 2, Piano",
                "legatura di portamento, dalla battuta 1, movimento 1, alla battuta 2, movimento 1, Piano, rigo 1",
                "ottava alta, dalla battuta 1, movimento 1, alla battuta 2, Piano, rigo 1",
                "parentesi quadra, da Piano a Clarinet",
                "stanghetta, fine della battuta 1",
                "doppia stanghetta, fine della battuta 2",
                "stanghetta finale, fine della battuta 3",
            ]
        );
    }

    #[test]
    fn the_other_languages_name_keys_clefs_and_barlines_their_way() {
        let (doc, known) = document();
        let de = all(&doc, &known, Locale::De);
        assert_eq!(de[0], "Tonart, D-Dur, 2 Kreuze, Takt 3, Schlag 1"); // i18n-ignore: test data
        assert_eq!(de[1], "Altschlüssel, Takt 2, Schlag 3, Piano, Notenzeile 2"); // i18n-ignore: test data
        assert_eq!(
            de[5],
            "Diminuendo-Gabel, von Takt 2, Schlag 1, bis Takt 3, Schlag 2, Piano" // i18n-ignore: test data
        );
        assert_eq!(de[11], "Schlussstrich, Ende von Takt 3"); // i18n-ignore: test data
        let fr = all(&doc, &known, Locale::Fr);
        assert_eq!(fr[0], "armure, ré majeur, 2 dièses, mesure 3, temps 1");
        assert_eq!(
            fr[4],
            "soufflet de crescendo dal niente, mesure 1, du temps 1, au temps 4, Piano"
        );
        let es = all(&doc, &known, Locale::Es);
        assert_eq!(
            es[1],
            "clave de do en tercera línea, compás 2, tiempo 3, Piano, pentagrama 2"
        );
        assert_eq!(es[10], "doble barra, final del compás 2");
        // A kind with no reading yet (a tempo mark: not drawn with an ID) says only how many.
        let tempo = doc.initial_tempo().0.get();
        assert_eq!(read(&doc, tempo, Locale::EnUs), "1 item selected");
        let gb = all(&doc, &known, Locale::EnGb);
        assert_eq!(gb[1], "alto clef, bar 2, beat 3, Piano, stave 2");
    }

    #[test]
    fn a_key_in_german_minor_is_written_in_lower_case() {
        // B minor (two sharps) is "h-Moll"; E flat major (three flats) is "Es-Dur".
        let mut b = blank();
        let bars = [
            b.add_bar().unwrap(),
            b.add_bar().unwrap(),
            b.add_bar().unwrap(),
        ];
        let minor = b
            .add_key_change(
                bars[1],
                Duration::ZERO,
                Key::traditional(2, Mode::Minor).unwrap(),
            )
            .unwrap();
        let flats = b
            .add_key_change(
                bars[2],
                Duration::ZERO,
                Key::traditional(-3, Mode::Major).unwrap(),
            )
            .unwrap();
        let doc = b.build().unwrap();
        assert_eq!(
            read(&doc, minor.get(), Locale::De),
            "Tonart, h-Moll, 2 Kreuze, Takt 2, Schlag 1" // i18n-ignore: test data
        );
        assert_eq!(
            read(&doc, flats.get(), Locale::De),
            "Tonart, Es-Dur, 3 Be, Takt 3, Schlag 1" // i18n-ignore: test data
        );
        assert_eq!(
            read(&doc, flats.get(), Locale::It),
            "armatura di chiave, Mi bemolle maggiore, 3 bemolli, battuta 3, movimento 1"
        );
    }
}
