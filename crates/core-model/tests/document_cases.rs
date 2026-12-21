// SPDX-License-Identifier: GPL-3.0-or-later

//! Hand-written cases for the document skeleton (ADR-0022 §1–3, SCALETTA F1.08): IDs, instruments
//! with their staves and voices, the bar list, the limits and the typed errors.

// Helper functions (not `#[test]` functions) are outside the scope of clippy.toml's
// `allow-unwrap-in-tests`, so the exemption is stated here, for this test file only.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, Clef, DocumentBuilder, DocumentError, Interval, Key,
    MAX_STAVES_PER_INSTRUMENT, MAX_VOICES_PER_INSTRUMENT, Metronome, Mode, Pitch, Quality, Step,
    TempoMark,
};
use orchestra_core_time::{
    BarIndex, BarKind, Duration, IrregularBar, Meter, MeterChange, MeterMap, Position, Rational,
    Tempo,
};

/// `n` treble clefs: the initial clefs of an instrument with `n` staves (the skeleton tests do not
/// care which clef each staff starts with, only how many staves there are).
fn clefs(n: usize) -> Vec<Clef> {
    vec![Clef::TREBLE; n]
}

/// C major: the initial key of every test document.
fn c_major() -> Key {
    Key::traditional(0, Mode::Major).unwrap()
}

/// The rational `n/d`.
fn q(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// A builder in 4/4 at ♩ = 120, with a pickup of one quarter in bar 0 when `pickup` is set.
fn builder(pickup: bool) -> DocumentBuilder {
    let mut meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
    if pickup {
        meters
            .set_irregular_bar(
                BarIndex::FIRST,
                IrregularBar {
                    length: Duration::from_rational(q(1, 4)),
                    kind: BarKind::AlignEnd,
                },
            )
            .unwrap();
    }
    let tempo = Tempo::new(Duration::from_rational(q(1, 4)), q(120, 1)).unwrap();
    DocumentBuilder::new(
        meters,
        TempoMark::immediate(None, Metronome::shown(tempo)).unwrap(),
        c_major(),
    )
    .unwrap()
}

/// The unison: the transposition of an instrument at concert pitch.
fn unison() -> Interval {
    Interval::new(0, Rational::ZERO)
}

/// A new document has no bars and no tracks, and keeps the time maps it was given.
#[test]
fn empty_document() {
    let b = builder(false);
    let meters = b.document().meter_map().clone();
    let document = b.build().unwrap();
    assert!(document.bars().is_empty());
    assert_eq!(document.bars().len(), 0);
    assert_eq!(document.tracks(), &[]);
    assert_eq!(document.meter_map(), &meters);
    assert_eq!(document.bars().id_at(BarIndex::FIRST), None);
}

/// IDs come from one counter starting at 1, in creation order, across every kind. The initial
/// tempo mark takes ID 1 when the builder is created (ADR-0024 §11, E1).
#[test]
fn ids_are_sequential_across_kinds() {
    let mut b = builder(false);
    assert_eq!(b.document().initial_tempo().0.get(), 1);
    let bar0 = b.add_bar().unwrap();
    let piano = b
        .add_instrument_track("Piano", unison(), &clefs(2))
        .unwrap();
    let bar1 = b.add_bar().unwrap();
    let document = b.build().unwrap();
    assert_eq!(bar0.get(), 2);
    // Track 3, instrument 4, staves 5 and 6, voices 7 and 8.
    let track = document.track(piano).unwrap();
    let instrument = track.instrument();
    assert_eq!(track.id().get(), 3);
    assert_eq!(instrument.id().get(), 4);
    let staves: Vec<u64> = instrument.staves().iter().map(|s| s.id().get()).collect();
    let voices: Vec<u64> = instrument.voices().iter().map(|v| v.id().get()).collect();
    assert_eq!(staves, [5, 6]);
    assert_eq!(voices, [7, 8]);
    assert_eq!(bar1.get(), 9);
}

/// A piano gets one voice per staff, each at home on its own staff, top to bottom.
#[test]
fn one_voice_per_staff_at_creation() {
    let mut b = builder(false);
    let piano = b
        .add_instrument_track("Piano", unison(), &clefs(2))
        .unwrap();
    let document = b.build().unwrap();
    let instrument = document.track(piano).unwrap().instrument();
    assert_eq!(instrument.name(), "Piano");
    assert_eq!(instrument.staves().len(), 2);
    assert_eq!(instrument.voices().len(), 2);
    for (voice, staff) in instrument.voices().iter().zip(instrument.staves()) {
        assert_eq!(voice.home_staff(), staff.id());
    }
}

/// More voices can be added on any staff of the instrument; the document finds every object by
/// ID, together with its instrument.
#[test]
fn extra_voices_and_lookups() {
    let mut b = builder(false);
    let flute = b
        .add_instrument_track("Flute", unison(), &clefs(1))
        .unwrap();
    let piano = b
        .add_instrument_track("Piano", unison(), &clefs(2))
        .unwrap();
    let upper = b.document().track(piano).unwrap().instrument().staves()[0].id();
    let third = b.add_voice(upper).unwrap();
    let fourth = b.add_voice(upper).unwrap();
    let document = b.build().unwrap();

    let instrument = document.track(piano).unwrap().instrument();
    assert_eq!(instrument.voices().len(), 4);
    let (owner, voice) = document.voice(third).unwrap();
    assert_eq!(owner.id(), instrument.id());
    assert_eq!(voice.home_staff(), upper);
    assert_eq!(document.voice(fourth).unwrap().1.home_staff(), upper);
    assert_eq!(document.staff(upper).unwrap().0.id(), instrument.id());
    assert_eq!(
        document.instrument(instrument.id()).unwrap().name(),
        "Piano"
    );
    // The flute's objects are found on the flute, not on the piano.
    let flute_instrument = document.track(flute).unwrap().instrument();
    let flute_voice = flute_instrument.voices()[0].id();
    assert_eq!(
        document.voice(flute_voice).unwrap().0.id(),
        flute_instrument.id()
    );
    // An instrument only answers for its own staves and voices.
    assert!(flute_instrument.voice(third).is_none());
    assert!(flute_instrument.staff(upper).is_none());
}

/// A transposing instrument keeps its written-to-sounding interval (ADR-0023 §7).
#[test]
fn transposition_is_kept() {
    let mut b = builder(false);
    let major_second_down = Interval::from_quality(Quality::Major, 2, true).unwrap();
    let clarinet = b
        .add_instrument_track("Clarinet in B♭", major_second_down, &clefs(1))
        .unwrap();
    let document = b.build().unwrap();
    let instrument = document.track(clarinet).unwrap().instrument();
    assert_eq!(instrument.transposition(), major_second_down);
    assert_eq!(instrument.name(), "Clarinet in B♭");
    // The written pitch (F2.21c2b2a): a concert B♭3 is written C4, spelled as a C, not a B♯.
    let b_flat = Pitch::new(Step::B, Alteration::chromatic(-1).unwrap(), 3);
    let c = Pitch::new(Step::C, Alteration::chromatic(0).unwrap(), 4);
    assert_eq!(instrument.written_pitch(b_flat), c);
}

/// The bar list maps IDs to indices and back; bar starts come from the meter map (here with a
/// one-quarter pickup, so bar 1 starts at 1/4 and bar 2 at 5/4).
#[test]
fn bar_list_and_bar_starts() {
    let mut b = builder(true);
    let bars: Vec<BarId> = (0..3).map(|_| b.add_bar().unwrap()).collect();
    let document = b.build().unwrap();
    assert_eq!(document.bars().ids(), bars.as_slice());
    for (i, &id) in bars.iter().enumerate() {
        let index = BarIndex::new(u32::try_from(i).unwrap());
        assert_eq!(document.bars().index_of(id), Some(index));
        assert_eq!(document.bars().id_at(index), Some(id));
    }
    assert_eq!(document.bars().id_at(BarIndex::new(3)), None);
    assert_eq!(document.bar_start(bars[0]).unwrap(), Position::ZERO);
    assert_eq!(
        document.bar_start(bars[1]).unwrap(),
        Position::from_rational(q(1, 4))
    );
    assert_eq!(
        document.bar_start(bars[2]).unwrap(),
        Position::from_rational(q(5, 4))
    );
}

/// An ID of another document (or of another kind of object) is not a bar of this one.
#[test]
fn unknown_bar() {
    let mut other = builder(false);
    other.add_bar().unwrap();
    let foreign = other.add_bar().unwrap();
    let mut b = builder(false);
    b.add_bar().unwrap();
    let document = b.build().unwrap();
    assert_eq!(document.bars().index_of(foreign), None);
    assert_eq!(
        document.bar_start(foreign),
        Err(DocumentError::UnknownBar(foreign))
    );
}

/// Staff limits: none is refused, 16 is accepted, 17 is refused; refusals add nothing and
/// consume no ID.
#[test]
fn staff_limits() {
    let mut b = builder(false);
    assert_eq!(
        b.add_instrument_track("Nothing", unison(), &clefs(0)),
        Err(DocumentError::NoStaves)
    );
    assert_eq!(
        b.add_instrument_track("Too many", unison(), &clefs(MAX_STAVES_PER_INSTRUMENT + 1)),
        Err(DocumentError::TooManyStaves)
    );
    assert_eq!(b.document().tracks(), &[]);
    let wide = b
        .add_instrument_track("Wide", unison(), &clefs(MAX_STAVES_PER_INSTRUMENT))
        .unwrap();
    // No ID was consumed by the refusals: the track took the first one after the initial tempo
    // mark's.
    assert_eq!(wide.get(), 2);
    let document = b.build().unwrap();
    let instrument = document.track(wide).unwrap().instrument();
    assert_eq!(instrument.staves().len(), MAX_STAVES_PER_INSTRUMENT);
    assert_eq!(instrument.voices().len(), MAX_STAVES_PER_INSTRUMENT);
}

/// Voice limit: 256 voices per instrument, the 257th is refused without consuming an ID; other
/// instruments are not affected.
#[test]
fn voice_limit() {
    let mut b = builder(false);
    let piano = b
        .add_instrument_track("Piano", unison(), &clefs(2))
        .unwrap();
    let flute = b
        .add_instrument_track("Flute", unison(), &clefs(1))
        .unwrap();
    let staff = b.document().track(piano).unwrap().instrument().staves()[1].id();
    let flute_staff = b.document().track(flute).unwrap().instrument().staves()[0].id();
    // The piano starts with two voices.
    for _ in 2..MAX_VOICES_PER_INSTRUMENT {
        b.add_voice(staff).unwrap();
    }
    let before = b.document().clone();
    assert_eq!(b.add_voice(staff), Err(DocumentError::TooManyVoices));
    assert_eq!(b.document(), &before);
    // The next ID handed out is the one right after the last voice.
    let last = before
        .track(piano)
        .unwrap()
        .instrument()
        .voices()
        .last()
        .unwrap()
        .id();
    let flute_voice = b.add_voice(flute_staff).unwrap();
    assert_eq!(flute_voice.get(), last.get() + 1);
    let document = b.build().unwrap();
    assert_eq!(
        document.track(piano).unwrap().instrument().voices().len(),
        MAX_VOICES_PER_INSTRUMENT
    );
}

/// A voice cannot be added to a staff that does not exist in the document.
#[test]
fn unknown_staff() {
    let mut other = builder(false);
    let foreign_track = other
        .add_instrument_track("Oboe", unison(), &clefs(1))
        .unwrap();
    // Push the other document's counter forward, so its staff ID is unused in `b`.
    for _ in 0..10 {
        other.add_bar().unwrap();
    }
    let foreign_staff = other
        .document()
        .track(foreign_track)
        .unwrap()
        .instrument()
        .staves()[0]
        .id();
    let mut b = builder(false);
    b.add_bar().unwrap();
    assert_eq!(
        b.add_voice(foreign_staff),
        Err(DocumentError::UnknownStaff(foreign_staff))
    );
}

/// Two builders given the same calls produce identical documents, IDs included.
#[test]
fn building_is_deterministic() {
    let make = || {
        let mut b = builder(true);
        for _ in 0..4 {
            b.add_bar().unwrap();
        }
        let piano = b
            .add_instrument_track("Piano", unison(), &clefs(2))
            .unwrap();
        let staff = b.document().track(piano).unwrap().instrument().staves()[0].id();
        b.add_voice(staff).unwrap();
        b.build().unwrap()
    };
    assert_eq!(make(), make());
}

/// The errors print an English description for developers and expose their source.
#[test]
fn error_display_and_source() {
    use std::error::Error;
    assert_eq!(
        DocumentError::TooManyVoices.to_string(),
        "an instrument can have at most 256 voices"
    );
    assert_eq!(
        DocumentError::TooManyStaves.to_string(),
        "an instrument can have at most 16 staves"
    );
    assert!(DocumentError::NoStaves.source().is_none());
}

/// `Document::object` names the kind of object a raw ID belongs to (F2.21c2b2b, ADR-0065 RD9):
/// every kind the screen reader reads, a key change told from an instrument's own key, and
/// nothing for an ID no object has or for a notehead (not an `ObjectRef`).
#[test]
fn a_raw_id_names_its_object() {
    use orchestra_core_model::{
        BaseValue, DynamicLevel, DynamicMark, DynamicPlacement, GroupKind, HairpinShape,
        KeyOverride, KeySignature, NoteValue, ObjectRef, OttavaKind, Placement, ScorePoint,
        SlurPlacement,
    };
    use std::num::NonZeroU64;

    let mut b = builder(false);
    let bars = [b.add_bar().unwrap(), b.add_bar().unwrap()];
    let piano = b
        .add_instrument_track("Piano", unison(), &[Clef::TREBLE, Clef::BASS])
        .unwrap();
    let (instrument, voice, staff) = {
        let i = b.document().track(piano).unwrap().instrument();
        (i.id(), i.voices()[0].id(), i.staves()[0].id())
    };
    // A quarter-note middle C at the start of each bar: what the slur joins.
    let [first, second] = bars.map(|bar| {
        b.add_chord(
            Placement::new(voice, bar, Duration::ZERO),
            NoteValue::plain(BaseValue::Quarter),
            &[Pitch::new(Step::C, Alteration::NATURAL, 4)],
        )
        .unwrap()
    });
    let point = ScorePoint::start_of;
    let placement = DynamicPlacement::instrument(staff);
    let clef = b
        .add_clef_change(staff, bars[1], Duration::ZERO, Clef::ALTO)
        .unwrap();
    let key = b
        .add_key_change(
            bars[1],
            Duration::ZERO,
            Key::traditional(1, Mode::Major).unwrap(),
        )
        .unwrap();
    let own_key = b
        .add_key_override(
            instrument,
            bars[1],
            Duration::ZERO,
            KeyOverride::Signature(KeySignature::NoSignature),
        )
        .unwrap();
    let dynamic = b
        .add_dynamic(
            instrument,
            point(bars[0]),
            placement,
            DynamicMark::Level(DynamicLevel::P),
        )
        .unwrap();
    let hairpin = b
        .add_hairpin(
            instrument,
            point(bars[0]),
            point(bars[1]),
            placement,
            HairpinShape::CRESCENDO,
        )
        .unwrap();
    let slur = b
        .add_slur(first.event, second.event, SlurPlacement::Auto)
        .unwrap();
    let ottava = b
        .add_ottava(
            staff,
            point(bars[0]),
            point(bars[1]),
            OttavaKind::OttavaAlta,
        )
        .unwrap();
    // A sub-bracket must sit inside a bracket: a bracket over the one track is enough.
    let group = b
        .add_group(
            GroupKind::Bracket {
                barlines_joined: true,
            },
            piano,
            piano,
        )
        .unwrap();
    let doc = b.build().unwrap();
    let raw = |value: u64| NonZeroU64::new(value).unwrap();
    for (value, expected) in [
        (bars[0].get(), ObjectRef::Bar(bars[0])),
        (first.event.get(), ObjectRef::Event(first.event)),
        (clef.get(), ObjectRef::ClefChange(clef)),
        (key.get(), ObjectRef::KeyChange(key)),
        (own_key.get(), ObjectRef::KeyOverride(own_key)),
        (dynamic.get(), ObjectRef::Dynamic(dynamic)),
        (hairpin.get(), ObjectRef::Hairpin(hairpin)),
        (slur.get(), ObjectRef::Slur(slur)),
        (ottava.get(), ObjectRef::Ottava(ottava)),
        (group.get(), ObjectRef::Group(group)),
    ] {
        assert_eq!(doc.object(raw(value)), Some(expected));
    }
    // A notehead is selected as a note, never asked here; an unknown ID names nothing.
    assert_eq!(doc.object(raw(first.notes[0].get())), None);
    assert_eq!(doc.object(raw(u64::MAX)), None);
}
