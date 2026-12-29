// SPDX-License-Identifier: GPL-3.0-or-later

//! Key signatures and respelling from the window (SCALETTA F2.22d2b, ADR-0066 precisions V9–V10,
//! Q1–Q9): where a new key goes and the commands that put it there, and the commands that respell
//! notes by the key they stand in.
//!
//! # A new key
//! A key goes at the **start of the first selected bar** and lasts until the next key change (Q2).
//! At the start of the score that is the document's initial key; anywhere else a key change is
//! added, changed or, when the new key is the one in force just before, **removed**, since it
//! would say nothing (Q3). Pitches never change (ADR-0026 X6): the notes get the accidentals they
//! need, and respelling them is the second command.
//!
//! # Respelling (Q6, the owner's choice B)
//! Only the notes **foreign to the key** change. On the line of fifths (`crate::pitch`), a key of
//! `k` fifths has its seven notes at the places `[k − 1, k + 5]`; the five sounds between them
//! have two ordinary spellings each, a flat one in `[k − 6, k − 2]` and a sharp one in
//! `[k + 6, k + 10]`. So the places `[k − 6, k + 10]` hold every note of the key and both ordinary
//! spellings of every chromatic one: a note there is left as the user wrote it (in C major both C♯
//! and D♭), and a note outside (E♯, C♭, a double sharp) gets the spelling MIDI input would choose
//! for its sound ([`Pitch::spell_midi`](crate::Pitch::spell_midi), ADR-0023 §6), which is always
//! inside.
//!
//! Two spellings of one sound are twelve fifths apart, and twelve fifths **down** are one step of
//! the staff **up** (E♯ to F). So a respelling is a transposition by some steps and **zero
//! semitones**: the sound cannot change, whatever the octave (B♯3 becomes C4).
//!
//! # Transposing instruments (Q7)
//! The key and the spelling looked at are the **written** ones, those the player reads, as ↑ and ↓
//! do. The step count found there is applied to the stored concert pitch: transpositions commute.

use orchestra_core_time::{BarIndex, Duration, Rational};

use crate::command::{Command, EventChange};
use crate::document::{Document, DocumentError};
use crate::edit::{Initial, ObjectRef};
use crate::event::Tie;
use crate::id::{BarId, IdSet, NoteId};
use crate::mark_command::MarkSpec;
use crate::marks::{KeySignature, ScorePoint};
use crate::pitch::{Interval, Key, Mode, Pitch};
use crate::selection::{Selected, Selection};

impl Selection {
    /// The bar at whose start *Key signature…* puts the new key (precision Q2): the first bar of a
    /// range, or the first bar holding a selected note, chord, rest or key change. `None` when the
    /// selection names none of them.
    ///
    /// # Complexity
    /// O(selected objects), plus O(key changes) for each selected drawn object.
    #[must_use]
    pub fn key_bar(&self, doc: &Document) -> Option<BarId> {
        let first = if let Some(range) = self.range() {
            range.bars(doc).ok()?.0
        } else {
            self.objects()
                .iter()
                .filter_map(|object| {
                    let bar = match *object {
                        Selected::Event(id) => doc.event(id)?.bar(),
                        Selected::Note(id) => doc.note(id)?.0.bar(),
                        Selected::Object(raw) => match doc.object(raw)? {
                            ObjectRef::KeyChange(id) => doc
                                .key_changes()
                                .as_slice()
                                .iter()
                                .find(|mark| mark.id() == id)?
                                .bar(),
                            _ => return None,
                        },
                    };
                    doc.bars().index_of(bar)
                })
                .min()?
        };
        doc.bars().id_at(first)
    }
}

/// The commands that make `key` the document's key from the start of `bar` to the next key change
/// (precisions Q2, Q3): none when it is the key there already, otherwise one: the initial key at
/// the first bar; elsewhere the change at that point added, changed, or removed when the key in
/// force just before it is `key`. The instruments with a key of their own keep it (Q4).
///
/// The whole [`Key`] is compared, its mode included: D major and B minor have the same signature
/// but are different keys (ADR-0023 §5).
///
/// # Errors
/// [`DocumentError::UnknownBar`].
///
/// # Complexity
/// O(key changes).
pub fn key_commands(doc: &Document, bar: BarId, key: Key) -> Result<Vec<Command>, DocumentError> {
    if doc.key_at(bar, Duration::ZERO)? == key {
        return Ok(Vec::new());
    }
    let index = doc
        .bars()
        .index_of(bar)
        .ok_or(DocumentError::UnknownBar(bar))?;
    if index == BarIndex::FIRST {
        return Ok(vec![Command::SetInitial(Initial::Key(key))]);
    }
    let at = ScorePoint::start_of(bar);
    let marks = doc.key_changes().as_slice();
    let Some(place) = marks.iter().position(|mark| mark.point() == at) else {
        return Ok(vec![Command::AddMark(MarkSpec::Key { at, key })]);
    };
    // The list is in score order, so the mark before this one is what was in force until here.
    let before = place
        .checked_sub(1)
        .and_then(|i| marks.get(i))
        .map_or(doc.initial_key(), |mark| *mark.value());
    let mark = marks
        .get(place)
        .map(|mark| ObjectRef::KeyChange(mark.id()))
        .ok_or(DocumentError::UnknownBar(bar))?;
    Ok(vec![if before == key {
        Command::RemoveMark(mark)
    } else {
        Command::ChangeMark {
            mark,
            to: MarkSpec::Key { at, key },
        }
    }])
}

/// The commands that respell `notes` by the key each stands in (precisions V10, Q6–Q8): one
/// [`EventChange::Pitch`] for each note foreign to its written key, none for the others, so the
/// number of commands is the number of notes respelled. The sound never changes.
///
/// A tie chain is one note: it is looked at once, whichever of its noteheads are named, in the key
/// where it **starts** (Q8), and the pitch change takes the whole chain (ADR-0026 W2). Microtonal
/// notes are left alone (V10), and so is a note whose respelling could not be stored (beyond a
/// triple sharp or flat at concert pitch, or out of the octaves: extreme transpositions only).
///
/// # Errors
/// [`DocumentError::UnknownNote`], or the lookups' of a broken document.
///
/// # Complexity
/// O(n × (chain + log k)) for n notes and k key changes.
pub fn respell_commands(doc: &Document, notes: &[NoteId]) -> Result<Vec<Command>, DocumentError> {
    let mut commands = Vec::new();
    // The first noteheads of the chains already looked at.
    let mut seen: IdSet<NoteId> = IdSet::default();
    for &note in notes {
        let first = chain_start(doc, note);
        if !seen.insert(first) {
            continue;
        }
        let (event, head) = doc.note(first).ok_or(DocumentError::UnknownNote(first))?;
        let (instrument, _) = doc
            .voice(event.voice())
            .ok_or(DocumentError::UnknownVoice(event.voice()))?;
        let key = doc.written_key_at(instrument.id(), event.bar(), event.offset())?;
        let steps = respelling(instrument.written_pitch(head.pitch()), key);
        if steps == 0 {
            continue;
        }
        let Ok(pitch) = head
            .pitch()
            .transposed(Interval::new(steps, Rational::ZERO))
        else {
            continue;
        };
        commands.push(Command::ChangeEvent {
            event: event.event().id(),
            change: EventChange::Pitch { note: first, pitch },
        });
    }
    Ok(commands)
}

/// The commands of J (SCALETTA F2.22f2, ADR-0066 precision AB10): each of `notes` goes to the next
/// spelling of its sound with at most two sharps or flats, the simplest first, and after the last
/// back to the first ([`next_spelling`]). The sound never changes. One command for each note that
/// changes; a tie chain is one note and changes together, as in [`respell_commands`]; the notes
/// that have no other spelling, or a microtonal one, are left alone.
///
/// The spelling is the **written** one (Q7): a clarinet player's part goes through the names that
/// player reads.
///
/// # Errors
/// As [`respell_commands`].
///
/// # Complexity
/// O(n × chain) for n notes.
pub fn next_spelling_commands(
    doc: &Document,
    notes: &[NoteId],
) -> Result<Vec<Command>, DocumentError> {
    let mut commands = Vec::new();
    // The first noteheads of the chains already looked at.
    let mut seen: IdSet<NoteId> = IdSet::default();
    for &note in notes {
        let first = chain_start(doc, note);
        if !seen.insert(first) {
            continue;
        }
        let (event, head) = doc.note(first).ok_or(DocumentError::UnknownNote(first))?;
        let (instrument, _) = doc
            .voice(event.voice())
            .ok_or(DocumentError::UnknownVoice(event.voice()))?;
        let written = instrument.written_pitch(head.pitch());
        // The first of the next spellings that can be stored: at the ends of the octaves, or for
        // extreme transpositions, one may not be.
        let pitch = next_spellings(written).into_iter().find_map(|steps| {
            head.pitch()
                .transposed(Interval::new(steps, Rational::ZERO))
                .ok()
        });
        if let Some(pitch) = pitch {
            commands.push(Command::ChangeEvent {
                event: event.event().id(),
                change: EventChange::Pitch { note: first, pitch },
            });
        }
    }
    Ok(commands)
}

/// The other spellings of `written`'s sound with at most two sharps or flats, as steps of the staff
/// from it, in the order J meets them: first those after it in the order "fewest signs first, then
/// sharps before flats", then, going round, those before it. Empty for a microtonal pitch.
///
/// On the line of fifths the spellings of one sound are twelve places apart (see the module
/// documentation), and the names with at most two signs hold the places from F♭♭ (−15) to B♯♯ (19):
/// three spellings for each sound, two for G♯/A♭. A spelling with three signs, which only a file can
/// hold, comes last in the order, so J brings it to the simplest one. O(1).
fn next_spellings(written: Pitch) -> Vec<i32> {
    if !written.alteration().is_chromatic() {
        return Vec::new();
    }
    let place = written.step().natural_fifths() + 7 * written.alteration().semitones().numerator();
    // The place in the order: its signs (the natural names hold the places −1 (F) to 5 (B), and each
    // sharp is seven more), then sharps before flats.
    let rank = |place: i64| {
        let signs = (place + 1).div_euclid(7);
        (signs.abs(), signs < 0)
    };
    // Twelve fifths down are one step up. |place| ≤ 26 even with three signs, so four turns of
    // twelve reach every name.
    let mut others: Vec<(i64, i32)> = (-4_i32..=4)
        .filter(|&steps| steps != 0)
        .map(|steps| (place - 12 * i64::from(steps), steps))
        .filter(|(place, _)| (-15..=19).contains(place))
        .collect();
    // `false` sorts first: the names after this one, then, going round, those before it.
    others.sort_unstable_by_key(|&(other, _)| (rank(other) < rank(place), rank(other)));
    others.into_iter().map(|(_, steps)| steps).collect()
}

/// The first notehead of the tie chain `note` belongs to: back along the ties, the first of them
/// where several lead in. `seen` stops a loop, which only a broken document could hold. O(chain).
fn chain_start(doc: &Document, note: NoteId) -> NoteId {
    let mut seen: IdSet<NoteId> = IdSet::default();
    let mut first = note;
    while seen.insert(first) {
        let Some(&before) = doc.ties_into(first).first() else {
            break;
        };
        debug_assert!(
            doc.note(before)
                .is_some_and(|(_, head)| head.tie() == Tie::To(first)),
            "the tie index follows the ties"
        );
        first = before;
    }
    first
}

/// How many steps of the staff `written` moves, sounding the same, to be spelled by `key`: 0 when
/// it is already one of the key's ordinary spellings (see the module documentation) or is
/// microtonal. Without a signature, and in "no mode", the key is C major's, as for MIDI input
/// (ADR-0023 §6). O(1).
fn respelling(written: Pitch, key: KeySignature) -> i32 {
    if !written.alteration().is_chromatic() {
        return 0;
    }
    let (fifths, mode) = match key {
        KeySignature::Key(Key::Traditional(key)) if key.mode() != Mode::None => {
            (i64::from(key.fifths()), key.mode())
        }
        _ => (0, Mode::Major),
    };
    // A sharp is seven fifths up; a chromatic alteration is a whole number of semitones.
    let place = written.step().natural_fifths() + 7 * written.alteration().semitones().numerator();
    if (fifths - 6..=fifths + 10).contains(&place) {
        return 0;
    }
    // The window of twelve places of `Pitch::spell_midi`, which holds each sound once.
    let start = fifths - if mode == Mode::Minor { 3 } else { 4 };
    let target = start + (place - start).rem_euclid(12);
    // Twelve fifths down are one step up. Bounded: |place| ≤ 26 and |target| ≤ 22, so the
    // quotient is a few units and the conversion never fails.
    i32::try_from((place - target) / 12).unwrap_or(0)
}
