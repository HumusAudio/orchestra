// SPDX-License-Identifier: GPL-3.0-or-later

//! # Note input in the main window (F2.22a2a, ADR-0066)
//!
//! The window's side of step input: the **mode** (on or off), the **caret** while it is on, the
//! **duration** of the next entry, and the keys that drive them. The model decides everything
//! musical (where the caret stops, which octave a letter means, which rests fill a bar:
//! `orchestra_core_model::step_input`); this module only turns keys into those calls and into
//! commands, and keeps the view and the screen reader in step.
//!
//! # The state (ADR-0066 SI1, owner's choices J2–J9 of F2.22a2)
//! - [`MainWindow::note_input`]: the caret, `Some` while note input is on. View state, like the
//!   selection: never in the document, never in the undo history, never saved (ADR-0026 §3).
//! - [`MainWindow::input_value`]: the duration of the next entry, a quarter note when the window
//!   opens (J9), kept while the window is open, also across leaving and entering note input.
//!
//! # The keys (SI4)
//! | Key | Off | On |
//! |---|---|---|
//! | N | note input on, the caret at the selection | note input off |
//! | 1–9, . | disabled | the duration; the dot toggles (a digit removes it, as in MuseScore) |
//! | A–G, 0 | disabled | a note or a rest of the duration at the caret, then the caret after it |
//! | ← → | the selection by an event | the caret by a stop, the event there selected |
//! | Escape | clears the selection | note input off, the selection kept (J3) |
//! | Shift+A–G, Alt+2–9 | disabled | a note or an interval above the selected chord, the added note selected (F2.22a2b, K3–K4) |
//! | ↑ ↓, Primary+↑ ↓ | the selected notes a semitone, an octave (K1); without notes ↑ ↓ scroll | the same |
//! | Primary+Z, Primary+Shift+Z | undo, redo (J6) | the same; the caret starts again if its place went |
//! | Primary+Alt+1–4 | the selected notes moved to that voice (F2.22d1, U1–U4) | the voice written into, the caret kept in place (F2.22c2a, M1–M3) |
//! | Delete | chords become rests; rests of voices 2–4 go (M5); a rest of a tuplet of rests takes the tuplet away (P7, T6) | the same |
//! | Primary+X, C, V; R | cut, copy, paste at the start of the selection; the selection repeated (F2C.01b, module `clipboard`) | the same; the paste at the caret, which goes after it |
//! | Primary+2–9 | a tuplet on each selected chord or rest, of its value, kept as the first member (F2.22c2c2, P5, T1–T5) | a tuplet of the current duration at the caret, the caret on its first rest (P4) |
//! | X | the selected chords' stems flipped from the drawn direction (F2.22c2b, M10) | the same: the chord just entered |
//! | *Turn into normal notes* (no key) | the selection's tuplets become plain values (F2.22d2a, V8) | the same |
//! | *Key signature…* (no key) | the dialog that sets the key from the first selected bar (F2.22d2b, V9) | the same |
//! | Shift+M | the *Time signature…* dialog, on the first selected bar (F2.22b2, AH5–AH8); a double click on a time signature too | the same, on the caret's bar |
//! | *Group beats…* (no key) | the dialog that groups the beats of the selected bars (F2.22b2, AH10) | the same |
//! | *Repeat previous measure* (no key) | a one-bar repeat sign (%) in place of the music of every selected bar (F2.22d3, R2–R6) | the same |
//! | I | the *Instruments…* dialog (F2.22e2, ADR-0068 AA1–AA8) | the same |
//! | *Respell by key signature* (no key) | the selected notes foreign to their key spelled by it (F2.22d2b, V10) | the same |
//! | *Ottava lines* (no key) | a line over the selection, its notes staying in place (F2.22d2a, V3–V5) | the same |
//! | *Automatic stem direction* (no key) | the selected chords' stems automatic again | the same |
//!
//! # Voices (F2.22c2a, ADR-0066 precisions M1–M7)
//! Voice *k* of a staff is the *k*-th voice of its instrument whose home staff it is
//! ([`staff_voice`]). Choosing a voice the staff has moves the caret into it at the same place
//! ([`Caret::in_voice`]). Choosing one it lacks keeps the caret where it is, in the voice it was
//! in, and remembers the choice ([`PendingVoice`]): the next entry creates the missing voices in
//! the same transaction as the note ([`staff_voice_for_entry`]), so one undo takes both away and
//! pressing the keys alone never changes the document (M2). The caret draws the voice's number
//! after the duration, and the screen reader says it (M6).
//!
//! The durations, the dot, the letters and the rest are **disabled** while note input is off
//! (J2): their keys do nothing then, so a stray letter never writes a note. Every other move of
//! the selection while note input is on (a click, Primary+→, Shift+→…) moves the caret to the
//! selection's cursor (J5), as entering note input does.
//!
//! # One undo step per entry (SI7)
//! A letter or a rest is one [`Command::Overwrite`]: one transaction, one step of undo, whatever
//! rests and bars it writes. The entered event becomes the selection (SI4), so the screen reader
//! reads it (ADR-0065) and ↑/↓ will change it (F2.22a2b).
//!
//! # A refused entry
//! The model refuses an entry it cannot write (inside a tuplet, a bar repeat): nothing changes,
//! the caret stays. The program says nothing about it yet (no sound, no message): noted in
//! `ROADMAP.md` for the step that brings feedback for refusals.
//!
//! # Cost
//! A key costs its command (the benchmark `overwrite_note`: about 24 000 instructions per entry
//! on the reference scores) plus the view's incremental re-layout (ADR-0056 EG5) and the
//! recording of the systems in sight; the whole path, key to recorded frame, is measured by the
//! benchmark `note_entry` (`notation_view`).

use std::num::NonZeroU64;

use orchestra_core_model::{
    BarCell, BarRange, BarRepeatSpan, BaseValue, BreakKind, Caret, ChangeSet, Command,
    CommandError, Document, DocumentError, DynamicMark, EventBody, EventChange, EventId,
    HairpinShape, HairpinStyle, InstrumentKind, Move, NewBody, NewEvent, NoteId, NoteValue,
    ObjectRef, OttavaKind, PastePlace, Pitch, PitchShift, Placement, RestValue, Selected,
    Selection, SlurId, StaffId, StemDirection, Step, TrackId, Transaction, Tuplet, VoiceId,
    add_ottava_commands, delete_bars_commands, dynamic_commands, hairpin_commands,
    holds_only_rests, interval_above, key_commands, next_spelling_commands, note_above,
    plain_value_runs, remove_meter_command, remove_ottava_commands, respell_commands, slur_between,
    slur_commands, slur_side_command, staff_voice, staff_voice_for_entry, voice_move_units,
    voice_rank,
};
use orchestra_core_time::{BarIndex, Duration};
use orchestra_i18n::Localizer;
use orchestra_invariant::ok_or_bug;
use orchestra_ui::{ActionId, ActionState, DisplayList};

use super::MainWindow;
use crate::WindowMessage;
use crate::actions::ActionIds;
use crate::bar_dialog::BarMessage;
use crate::bars_dialog::{BarsDialog, BarsMessage, BarsPlace};
use crate::dynamic_dialog::{DynamicDialog, DynamicMessage};
use crate::instrument_dialog::{InstrumentDialog, InstrumentMessage, KindName};
use crate::key_dialog::{KeyDialog, KeyMessage};
use crate::meter_dialog::MeterMessage;
use crate::names_dialog::{NamesDialog, NamesMessage, NamesTarget};
use crate::notation::reading::{self, BarRepeatNews, InputNews, MarkNews, SlurNews};
use crate::notation::{NotationView, ScoreClick};

/// The duration of the next entry (ADR-0066 SI4): a base value and its dots, none, one (the full
/// stop) or two (the double dot of F2.22c1, precision L3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct InputValue {
    /// The undotted value.
    base: BaseValue,
    /// The dots, 0 to 2.
    dots: u8,
}

impl InputValue {
    /// The duration a window starts with: a quarter note (choice J9), as MuseScore and Dorico.
    pub(super) const START: Self = Self {
        base: BaseValue::Quarter,
        dots: 0,
    };

    /// The note value. Two dots on any value are within `MAX_DOTS` (`NoteValue::new` refuses
    /// only more), so the plain value is only a formal fallback.
    pub(super) fn value(self) -> NoteValue {
        NoteValue::new(self.base, self.dots).unwrap_or_else(|_| NoteValue::plain(self.base))
    }
}

/// A voice chosen for note input that its staff does not have yet (F2.22c2a, ADR-0066 precision
/// M2): the next entry creates it, with the voices before it, in its own transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PendingVoice {
    /// The staff whose voice it is: the caret's staff when it was chosen.
    staff: StaffId,
    /// Its rank on the staff, counted from 0 (voice 2 is 1).
    rank: usize,
}

impl PendingVoice {
    /// `at` in this voice: the same bar and offset (F2C.01b). The paste creates the voice, as an entry
    /// does. O(1).
    pub(super) const fn place(self, at: PastePlace) -> PastePlace {
        PastePlace {
            staff: self.staff,
            rank: self.rank,
            ..at
        }
    }
}

/// The caret an entry writes at, inside the transaction `tx`: `caret` itself, or, with a voice
/// still to create, the caret moved into that voice once [`staff_voice_for_entry`] has created it
/// (precisions M2–M3). The one place where a pending voice becomes a real one.
///
/// # Errors
/// [`staff_voice_for_entry`]'s and [`Caret::in_voice`]'s.
fn entry_caret(
    tx: &mut Transaction<'_>,
    caret: Caret,
    pending: Option<PendingVoice>,
) -> Result<Caret, CommandError> {
    let Some(pending) = pending else {
        return Ok(caret);
    };
    let voice = staff_voice_for_entry(tx, pending.staff, pending.rank)?;
    Ok(caret.in_voice(tx.document(), voice)?)
}

/// What Delete does with a selected rest `found` (F2.22c1, F2.22c2c2), pushing its command onto
/// `commands`:
/// - in a tuplet holding only rests ([`holds_only_rests`], asked of the document before the
///   Delete's edits): the tuplet becomes plain rests (precisions P7, T6), its own innermost
///   tuplet, once however many of its rests are selected (`cleared` remembers them); the rest's
///   place is answered, for the selection afterwards. A tuplet still holding a note keeps its
///   rests (as L1);
/// - outside tuplets, a rest of voices 2–4 goes and leaves a gap (precision M5, as MuseScore), so
///   a second voice can end before the bar does; a rest of voice 1 stays: the staff's main line
///   keeps its bar full.
///
/// O(events of the voice) for the tuplet question, O(1) otherwise.
fn delete_rest(
    document: &Document,
    found: &orchestra_core_model::EventRef<'_>,
    cleared: &mut Vec<orchestra_core_model::TupletId>,
    commands: &mut Vec<Command>,
) -> Option<Placement> {
    let Some(tuplet) = found.event().tuplet() else {
        if voice_rank(document, found.voice()).is_some_and(|rank| rank > 0) {
            commands.push(Command::DeleteEvent(found.event().id()));
        }
        return None;
    };
    if cleared.contains(&tuplet) || !holds_only_rests(document, tuplet) {
        return None;
    }
    cleared.push(tuplet);
    commands.push(Command::ClearTuplet(tuplet));
    Some(Placement::new(found.voice(), found.bar(), found.offset()))
}

/// The commands by which Delete removes the selected drawn object `raw` (F2.22d2a, ADR-0066
/// precisions V6, V7), pushed onto `commands`; answers whether it is one Delete removes:
/// - an ottava line goes and its notes stay where they are on the staff
///   ([`remove_ottava_commands`]);
/// - a slur, a dynamic, a hairpin, a clef or key change, an instrument's own key simply go;
/// - anything else drawn with an ID (a barline, a group's bracket) stays. The initial clef and key
///   have no ID, so they are never selected as objects.
///
/// O(objects of the document) to find the kind, plus the ottava's notes.
fn delete_object(document: &Document, raw: NonZeroU64, commands: &mut Vec<Command>) -> bool {
    match document.object(raw) {
        Some(ObjectRef::Ottava(id)) => match remove_ottava_commands(document, id) {
            Ok(planned) => {
                commands.extend(planned);
                true
            }
            // The line was just found: only a broken document gets here, and nothing is removed.
            Err(_) => false,
        },
        Some(name) if removable(name) => {
            commands.push(Command::RemoveMark(name));
            true
        }
        _ => false,
    }
}

/// Whether Delete removes an object of this kind (precisions V6, V7). O(1).
const fn removable(name: ObjectRef) -> bool {
    matches!(
        name,
        ObjectRef::Ottava(_)
            | ObjectRef::Slur(_)
            | ObjectRef::Dynamic(_)
            | ObjectRef::Hairpin(_)
            | ObjectRef::ClefChange(_)
            | ObjectRef::KeyChange(_)
            | ObjectRef::KeyOverride(_)
    )
}

/// `dots` toggled by a key that writes `wanted` dots (the full stop 1, the double dot 2): the
/// same count again removes them, any other count becomes `wanted`, as MuseScore's toggles.
const fn toggled(dots: u8, wanted: u8) -> u8 {
    if dots == wanted { 0 } else { wanted }
}

/// One step of note input, asked by an action of the notation view (or Undo and Redo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InputStep {
    /// N: note input on or off.
    Toggle,
    /// A digit: the duration of the next entries.
    Duration(BaseValue),
    /// The full stop: the dot on or off; with `2`, the double dot (F2.22c1, precision L3).
    Dot(u8),
    /// Delete (F2.22c1, precision L1): the selection's notes and chords become rests.
    Delete,
    /// *Cut*, *Copy* and *Paste* in the score, and R (F2C.01b, ADR-0070): module `clipboard`.
    Cut,
    /// See [`Self::Cut`].
    Copy,
    /// See [`Self::Cut`].
    Paste,
    /// *Repeat selection*, see [`Self::Cut`].
    RepeatSelection,
    /// `+` (F2.22c1, precision L4): a tied note in note input, ties toggled outside.
    Tie,
    /// A letter: a note of that step at the caret.
    Note(Step),
    /// 0: a rest at the caret.
    Rest,
    /// Shift+letter (F2.22a2b): a note of that step above the selected chord.
    AddNote(Step),
    /// Alt+digit (F2.22a2b): the interval of that number (2 = a second … 9 = a ninth) above the
    /// selected chord's highest note.
    Interval(u8),
    /// ↑, ↓, Primary+↑, Primary+↓ (F2.22a2b): the selected notes a semitone or an octave.
    Shift(PitchShift),
    /// *Undo* (Primary+Z).
    Undo,
    /// *Redo* (Primary+Shift+Z; Ctrl+Y on Windows too).
    Redo,
    /// Primary+Alt+1–4 (F2.22c2a, precision M1): the voice of that rank (0 is voice 1) on the
    /// caret's staff.
    Voice(usize),
    /// X (F2.22c2b, ADR-0066 M10): the selected chords' stems flipped from the drawn direction.
    FlipStem,
    /// *Automatic stem direction* (F2.22c2b, M10): the selected chords' stems automatic again.
    AutoStem,
    /// Primary+2–9 (F2.22c2c2, ADR-0066 M11, precisions P4, P5, T1–T5): a tuplet of that many
    /// notes (2 = a duplet … 9 = a nonuplet), with MuseScore's ratio for the number.
    Tuplet(u8),
    /// Enter, Primary+Enter (F2.22d1, precisions U7–U8): a system or a page break after the
    /// selected music, or no longer.
    Break(BreakKind),
    /// *Turn into normal notes* (F2.22d2a, precision V8): the selection's tuplets become plain
    /// values.
    PlainValues,
    /// *Ottava lines* (F2.22d2a, precisions V2–V5): a line of that kind over the selection.
    Ottava(OttavaKind),
    /// S (F2.22f2, precisions AB7–AB8): a slur over the selection, or opened and closed in note input.
    Slur,
    /// J (F2.22f2, precision AB10): the next spelling of the selected notes.
    NextSpelling,
    /// *Dynamic…*, Primary+D (F2.22f1, precision AB1): the dialog where a dynamic is typed.
    DynamicDialog,
    /// A sign of the *Dynamics* menu (F2.22f1, precisions AB1–AB4), by the letters the user would
    /// type ([`DynamicMark::from_text`]).
    Dynamic(&'static str),
    /// `<`, `>` and the *Hairpins* menu (F2.22f1, precisions AB5–AB6): a hairpin of that shape.
    Hairpin(HairpinShape),
    /// *Key signature…* (F2.22d2b, precision V9): the dialog that sets the key.
    KeySignature,
    /// *Repeat previous measure*, *two measures*, *four measures* (F2.22d3, precision R2; F2.22g,
    /// AG1): repeat signs of one, two or four bars over the selected bars.
    RepeatBars(BarRepeatSpan),
    /// *Insert one measure before*, Insert (F2.22b1, precision AH1).
    InsertBar,
    /// *Insert measures…*, Primary+Insert (F2.22b1): the dialog that asks how many, and where.
    BarsDialog,
    /// *Add one measure at the end*, Primary+B (F2.22b1).
    AppendBar,
    /// *Delete selected measures*, Primary+Delete (F2.22b1, precision AH3).
    DeleteBars,
    /// *Time signature…*, Shift+M (F2.22b2, precision AH5): the dialog that sets the meter.
    TimeSignature,
    /// *Group beats…* (F2.22b2, precision AH10): the dialog that groups the selected bars' beats.
    GroupBeats,
    /// *Measure properties…* (F2.22b3, precision AH11): the dialog about the first selected bar.
    BarProperties,
    /// *Instruments…* (F2.22e2, ADR-0068 AA1): the dialog that adds and removes instruments.
    Instruments,
    /// *Respell by key signature* (F2.22d2b, precision V10).
    Respell,
}

/// The `normal` number of MuseScore's tuplet of `actual` notes (ADR-0066 M11, checked against
/// `Tuplet::conventionalTupletDenominator` in F2.22c2c): 2:3, 3:2, 4:3, 5:4, 6:4, 7:4, 8:6, 9:8.
/// `None` outside 2–9 (no key asks for one). O(1).
const fn tuplet_normal(actual: u8) -> Option<u8> {
    match actual {
        2 | 4 => Some(3),
        3 => Some(2),
        5..=7 => Some(4),
        8 => Some(6),
        9 => Some(8),
        _ => None,
    }
}

/// What the score asked in one batch of messages, kept **in the order it came**: a fast typist's
/// "C, →, D" must enter C, move, then enter D, whatever batch the keys arrive in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ScoreInput {
    /// A click on the score or on nothing.
    Click(ScoreClick),
    /// A move of the selection from the keyboard (or of the caret, in note input).
    Move(Move),
    /// Escape in the view.
    Escape,
    /// A step of note input, or Undo and Redo.
    Input(InputStep),
    /// A choice in the *Key signature…* dialog, or its closing (F2.22d2b).
    Key(KeyMessage),
    /// The *Dynamic…* dialog closed (F2.22f1): `true` for *OK*.
    Dynamic(bool),
    /// What the *Insert measures…* dialog asks (F2.22b1).
    Bars(BarsStep),
    /// A choice in the *Time signature…* or the *Group beats…* dialog, or its closing (F2.22b2).
    Meter(MeterMessage),
    /// A choice in the *Measure properties…* dialog, or its closing (F2.22b3).
    Bar(BarMessage),
    /// A double click on the object that carries this ID (F2.22b2).
    OpenObject(NonZeroU64),
    /// A choice in the *Instruments…* dialog, or its closing (F2.22e2).
    Instruments(InstrumentMessage),
    /// A double click on the name of the instrument this staff belongs to (F2.22e3b).
    OpenNames(StaffId),
    /// What the dialog of an instrument's names asks (F2.22e3b).
    Names(NamesStep),
}

/// What the *Insert measures…* dialog asks the window (F2.22b1): its messages without what was typed
/// or chosen, which the dialog keeps ([`bars_message`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BarsStep {
    /// The number or the place changed.
    Changed,
    /// *OK*.
    Confirmed,
    /// *Cancel*.
    Cancelled,
}

/// A message of the *Insert measures…* `dialog` as the queue is drained (F2.22b1), as
/// [`names_message`].
fn bars_message(dialog: &mut Option<BarsDialog>, message: &BarsMessage) -> ScoreInput {
    if let Some(dialog) = dialog {
        dialog.choose(message);
    }
    ScoreInput::Bars(match message {
        BarsMessage::Count(_) | BarsMessage::Place(_) => BarsStep::Changed,
        BarsMessage::Confirmed => BarsStep::Confirmed,
        BarsMessage::Cancelled => BarsStep::Cancelled,
    })
}

/// What the dialog of an instrument's names asks the window (F2.22e3b): its messages without
/// their texts, which the dialog keeps ([`names_message`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NamesStep {
    /// A field changed.
    Typed,
    /// *Suggest*.
    Suggest,
    /// *OK*.
    Confirmed,
    /// *Cancel*.
    Cancelled,
}

/// A message of the names' `dialog` as the queue is drained (F2.22e3b), as [`dynamic_message`]: a
/// text typed is kept at once, the rest is a step for [`MainWindow::score_inputs`].
fn names_message(dialog: &mut Option<NamesDialog>, message: &NamesMessage) -> ScoreInput {
    if let Some(dialog) = dialog {
        dialog.typed(message);
    }
    ScoreInput::Names(match message {
        NamesMessage::Name(_) | NamesMessage::Abbreviation(_) => NamesStep::Typed,
        NamesMessage::Suggest => NamesStep::Suggest,
        NamesMessage::Confirmed => NamesStep::Confirmed,
        NamesMessage::Cancelled => NamesStep::Cancelled,
    })
}

/// The step of note input the action `id` asks for, if it is one (F2.22a2a). O(1) per action of
/// the list (a comparison per action of note input at most).
pub(super) fn input_step(ids: &ActionIds, id: ActionId) -> Option<InputStep> {
    let durations = [
        (ids.duration_64th, BaseValue::SixtyFourth),
        (ids.duration_32nd, BaseValue::ThirtySecond),
        (ids.duration_16th, BaseValue::Sixteenth),
        (ids.duration_eighth, BaseValue::Eighth),
        (ids.duration_quarter, BaseValue::Quarter),
        (ids.duration_half, BaseValue::Half),
        (ids.duration_whole, BaseValue::Whole),
        (ids.duration_breve, BaseValue::Breve),
        (ids.duration_longa, BaseValue::Longa),
    ];
    let letters = [
        (ids.enter_a, Step::A),
        (ids.enter_b, Step::B),
        (ids.enter_c, Step::C),
        (ids.enter_d, Step::D),
        (ids.enter_e, Step::E),
        (ids.enter_f, Step::F),
        (ids.enter_g, Step::G),
    ];
    let added = [
        (ids.add_a, Step::A),
        (ids.add_b, Step::B),
        (ids.add_c, Step::C),
        (ids.add_d, Step::D),
        (ids.add_e, Step::E),
        (ids.add_f, Step::F),
        (ids.add_g, Step::G),
    ];
    let intervals = [
        (ids.interval_2, 2),
        (ids.interval_3, 3),
        (ids.interval_4, 4),
        (ids.interval_5, 5),
        (ids.interval_6, 6),
        (ids.interval_7, 7),
        (ids.interval_8, 8),
        (ids.interval_9, 9),
    ];
    if let Some(&(_, step)) = added.iter().find(|(a, _)| *a == id) {
        return Some(InputStep::AddNote(step));
    }
    if let Some(&(_, number)) = intervals.iter().find(|(i, _)| *i == id) {
        return Some(InputStep::Interval(number));
    }
    let voices = [ids.voice_1, ids.voice_2, ids.voice_3, ids.voice_4];
    if let Some(rank) = voices.iter().position(|v| *v == id) {
        return Some(InputStep::Voice(rank));
    }
    let tuplets = [
        (ids.tuplet_2, 2),
        (ids.tuplet_3, 3),
        (ids.tuplet_4, 4),
        (ids.tuplet_5, 5),
        (ids.tuplet_6, 6),
        (ids.tuplet_7, 7),
        (ids.tuplet_8, 8),
        (ids.tuplet_9, 9),
    ];
    if let Some(&(_, number)) = tuplets.iter().find(|(t, _)| *t == id) {
        return Some(InputStep::Tuplet(number));
    }
    if let Some(&(_, base)) = durations.iter().find(|(d, _)| *d == id) {
        Some(InputStep::Duration(base))
    } else {
        letters
            .iter()
            .find(|(l, _)| *l == id)
            .map(|&(_, step)| InputStep::Note(step))
            .or_else(|| single_step(ids, id))
    }
}

/// A message of the *Dynamic…* dialog (`dialog`) as the queue is drained (F2.22f1): the text typed is
/// kept at once (only the dialog changes), its closing is answered as a step for
/// [`MainWindow::score_inputs`], which comes after every text typed before it. A function of the
/// dialog alone, since the queue is borrowed from the window meanwhile.
fn dynamic_message(
    dialog: &mut Option<DynamicDialog>,
    message: DynamicMessage,
) -> Option<ScoreInput> {
    match message {
        DynamicMessage::Text(text) => {
            if let Some(dialog) = dialog {
                dialog.set_text(text);
            }
            None
        }
        DynamicMessage::Confirmed => Some(ScoreInput::Dynamic(true)),
        DynamicMessage::Cancelled => Some(ScoreInput::Dynamic(false)),
    }
}

/// What a `message` of the score or of its dialogs asks, as the queue is drained; `None` for one that
/// asks nothing more (a text typed in the *Dynamic…* dialog) or is not the score's. A function of the
/// three dialogs with fields alone, since the queue is borrowed from the window meanwhile. O(1).
pub(super) fn score_message(
    dynamic: &mut Option<DynamicDialog>,
    names: &mut Option<NamesDialog>,
    bars: &mut Option<BarsDialog>,
    message: WindowMessage,
) -> Option<ScoreInput> {
    Some(match message {
        WindowMessage::Key(message) => ScoreInput::Key(message),
        WindowMessage::Dynamic(message) => return dynamic_message(dynamic, message),
        WindowMessage::Bars(message) => bars_message(bars, &message),
        WindowMessage::Meter(message) => ScoreInput::Meter(message),
        WindowMessage::Bar(message) => ScoreInput::Bar(message),
        WindowMessage::OpenObject(raw) => ScoreInput::OpenObject(raw),
        WindowMessage::Instruments(message) => ScoreInput::Instruments(message),
        WindowMessage::Names(message) => names_message(names, &message),
        WindowMessage::OpenNames(staff) => ScoreInput::OpenNames(staff),
        WindowMessage::OpenInstruments => ScoreInput::Input(InputStep::Instruments),
        WindowMessage::ScoreClick(click) => ScoreInput::Click(click),
        WindowMessage::ScoreMove(step) => ScoreInput::Move(step),
        WindowMessage::ScoreEscape => ScoreInput::Escape,
        WindowMessage::ScorePitch(shift) => ScoreInput::Input(InputStep::Shift(shift)),
        WindowMessage::ScoreBreak => ScoreInput::Input(InputStep::Break(BreakKind::System)),
        _ => return None,
    })
}

/// The actions that put a dynamic on the selection (F2.22f1): the dialog, then the menu's signs.
const fn dynamic_actions(ids: &ActionIds) -> [ActionId; 11] {
    [
        ids.dynamic,
        ids.dynamic_ppp,
        ids.dynamic_pp,
        ids.dynamic_p,
        ids.dynamic_mp,
        ids.dynamic_mf,
        ids.dynamic_f,
        ids.dynamic_ff,
        ids.dynamic_fff,
        ids.dynamic_sfz,
        ids.dynamic_fp,
    ]
}

/// The actions that put a hairpin on the selection (F2.22f1).
const fn hairpin_actions(ids: &ActionIds) -> [ActionId; 4] {
    [
        ids.crescendo,
        ids.diminuendo,
        ids.crescendo_text,
        ids.diminuendo_text,
    ]
}

/// The actions that act on any selected music, notes, rests or bars: the ottava lines (F2.22d2a, V3),
/// the bar repeats (F2.22d3, F2.22g), the breaks after it (F2.22d1, U8). O(1).
const fn music_actions(ids: &ActionIds) -> [ActionId; 9] {
    [
        ids.ottava_alta,
        ids.ottava_bassa,
        ids.quindicesima_alta,
        ids.quindicesima_bassa,
        ids.repeat_bar,
        ids.repeat_two_bars,
        ids.repeat_four_bars,
        ids.system_break,
        ids.page_break,
    ]
}

/// The states of the actions that need selected `notes` (a rest has no note): the spellings (F2.22d2b;
/// F2.22f2, AB10), S (F2.22f2, AB7), the stems (F2.22c2b, choice N3); X flips selected `slurs` too
/// (F2.22f2, AB9). O(1).
fn note_states(
    ids: &ActionIds,
    notes: bool,
    slurs: bool,
) -> impl Iterator<Item = (ActionId, ActionState)> {
    let on_notes = [ids.respell, ids.next_spelling, ids.slur, ids.auto_stem];
    on_notes
        .into_iter()
        .map(move |id| (id, notes))
        .chain([(ids.flip_stem, notes || slurs)])
        .map(|(id, enabled)| {
            let checked = None;
            (id, ActionState { enabled, checked })
        })
}

/// The states of the actions on any selected `music`: [`music_actions`], and the dynamics' and the
/// hairpins' (F2.22f1), enabled also on a selected `dynamic` or `hairpin`, which then changes
/// (precision AB4). O(their number).
fn mark_states(
    ids: &ActionIds,
    music: bool,
    dynamic: bool,
    hairpin: bool,
) -> impl Iterator<Item = (ActionId, ActionState)> {
    let state = |enabled: bool| ActionState {
        enabled,
        checked: None,
    };
    let (dynamics, hairpins) = (state(music || dynamic), state(music || hairpin));
    let signs = dynamic_actions(ids).into_iter();
    let wedges = hairpin_actions(ids).into_iter();
    signs
        .map(move |id| (id, dynamics))
        .chain(wedges.map(move |id| (id, hairpins)))
        .chain(music_actions(ids).map(|id| (id, state(music))))
}

/// The states of the commands on bars (F2.22b1, ADR-0066 precision AH1): one before the selection and
/// the selected ones deleted, the meter and the beats (F2.22b2) need a `named` bar; the dialog and the bar at the end only a score with
/// `staves` to see them on. O(1).
fn bar_states(
    ids: &ActionIds,
    named: bool,
    staves: bool,
) -> impl Iterator<Item = (ActionId, ActionState)> {
    [
        (ids.insert_bar, named),
        (ids.delete_bars, named),
        (ids.time_signature, named),
        (ids.group_beats, named),
        (ids.bar_properties, named),
        (ids.insert_bars, staves),
        (ids.append_bar, staves),
    ]
    .into_iter()
    .map(|(id, enabled)| {
        let checked = None;
        (id, ActionState { enabled, checked })
    })
}

/// The actions of Primary+2–9, in order.
const fn tuplet_ids(ids: &ActionIds) -> [ActionId; 8] {
    [
        ids.tuplet_2,
        ids.tuplet_3,
        ids.tuplet_4,
        ids.tuplet_5,
        ids.tuplet_6,
        ids.tuplet_7,
        ids.tuplet_8,
        ids.tuplet_9,
    ]
}

/// The states of Cut, Copy and *Repeat selection*, which need selected `music`, and of Paste, which
/// needs something copied and a staff to write it on (`ready`; F2C.01b, ADR-0070 precision AO2). O(1).
fn copy_states(
    ids: &ActionIds,
    music: bool,
    ready: bool,
) -> impl Iterator<Item = (ActionId, ActionState)> {
    [
        (ids.cut, music),
        (ids.copy, music),
        (ids.repeat_selection, music),
        (ids.paste, ready),
    ]
    .into_iter()
    .map(|(id, enabled)| {
        let checked = None;
        (id, ActionState { enabled, checked })
    })
}

/// `shape` as a word with dashes (*cresc.*, *dim.*) instead of a wedge. O(1).
const fn as_text(shape: HairpinShape) -> HairpinShape {
    HairpinShape {
        style: HairpinStyle::Text,
        ..shape
    }
}

/// The part of [`input_step`] for the actions that are one step each. O(their number).
fn single_step(ids: &ActionIds, id: ActionId) -> Option<InputStep> {
    let single = [
        (ids.flip_stem, InputStep::FlipStem),
        (ids.auto_stem, InputStep::AutoStem),
        (ids.system_break, InputStep::Break(BreakKind::System)),
        (ids.page_break, InputStep::Break(BreakKind::Page)),
        (ids.plain_values, InputStep::PlainValues),
        (ids.slur, InputStep::Slur),
        (ids.next_spelling, InputStep::NextSpelling),
        (ids.dynamic, InputStep::DynamicDialog),
        (ids.dynamic_ppp, InputStep::Dynamic("ppp")),
        (ids.dynamic_pp, InputStep::Dynamic("pp")),
        (ids.dynamic_p, InputStep::Dynamic("p")),
        (ids.dynamic_mp, InputStep::Dynamic("mp")),
        (ids.dynamic_mf, InputStep::Dynamic("mf")),
        (ids.dynamic_f, InputStep::Dynamic("f")),
        (ids.dynamic_ff, InputStep::Dynamic("ff")),
        (ids.dynamic_fff, InputStep::Dynamic("fff")),
        (ids.dynamic_sfz, InputStep::Dynamic("sfz")),
        (ids.dynamic_fp, InputStep::Dynamic("fp")),
        (ids.crescendo, InputStep::Hairpin(HairpinShape::CRESCENDO)),
        (ids.diminuendo, InputStep::Hairpin(HairpinShape::DIMINUENDO)),
        (
            ids.crescendo_text,
            InputStep::Hairpin(as_text(HairpinShape::CRESCENDO)),
        ),
        (
            ids.diminuendo_text,
            InputStep::Hairpin(as_text(HairpinShape::DIMINUENDO)),
        ),
        (ids.key_signature, InputStep::KeySignature),
        (ids.repeat_bar, InputStep::RepeatBars(BarRepeatSpan::One)),
        (
            ids.repeat_two_bars,
            InputStep::RepeatBars(BarRepeatSpan::Two),
        ),
        (
            ids.repeat_four_bars,
            InputStep::RepeatBars(BarRepeatSpan::Four),
        ),
        (ids.insert_bar, InputStep::InsertBar),
        (ids.insert_bars, InputStep::BarsDialog),
        (ids.append_bar, InputStep::AppendBar),
        (ids.delete_bars, InputStep::DeleteBars),
        (ids.time_signature, InputStep::TimeSignature),
        (ids.group_beats, InputStep::GroupBeats),
        (ids.bar_properties, InputStep::BarProperties),
        (ids.instruments, InputStep::Instruments),
        (ids.respell, InputStep::Respell),
        (ids.ottava_alta, InputStep::Ottava(OttavaKind::OttavaAlta)),
        (ids.ottava_bassa, InputStep::Ottava(OttavaKind::OttavaBassa)),
        (
            ids.quindicesima_alta,
            InputStep::Ottava(OttavaKind::QuindicesimaAlta),
        ),
        (
            ids.quindicesima_bassa,
            InputStep::Ottava(OttavaKind::QuindicesimaBassa),
        ),
        (ids.octave_up, InputStep::Shift(PitchShift::OctaveUp)),
        (ids.octave_down, InputStep::Shift(PitchShift::OctaveDown)),
        (ids.note_input, InputStep::Toggle),
        (ids.dot, InputStep::Dot(1)),
        (ids.double_dot, InputStep::Dot(2)),
        (ids.delete, InputStep::Delete),
        (ids.cut, InputStep::Cut),
        (ids.copy, InputStep::Copy),
        (ids.paste, InputStep::Paste),
        (ids.repeat_selection, InputStep::RepeatSelection),
        (ids.tie, InputStep::Tie),
        (ids.enter_rest, InputStep::Rest),
        (ids.undo, InputStep::Undo),
        (ids.redo, InputStep::Redo),
    ];
    single.iter().find(|(s, _)| *s == id).map(|&(_, step)| step)
}

impl MainWindow {
    /// The note-input caret (F2.22a2a, ADR-0066 SI1): `Some` while note input is on.
    #[must_use]
    pub const fn note_input(&self) -> Option<&Caret> {
        self.caret.as_ref()
    }

    /// The duration of the next entry (choice J9): a quarter note when the window opens.
    #[must_use]
    pub fn input_value(&self) -> NoteValue {
        self.input_value.value()
    }

    /// Acts on what the score asked in one batch, in order (see [`ScoreInput`]), then says the
    /// selection again when the score took the focus from the keyboard and nothing in the batch
    /// said anything (F2.21c2b2a, ADR-0065 RD2). Each click, move and step of note input says its
    /// own news ([`crate::NotationView::show_selection`], [`reading::note_input`]).
    ///
    /// # Why the repeat is skipped after anything else
    /// A click gives the focus without showing it, and says its new selection itself. A move in
    /// the same batch (the focus arrived, then an arrow, before the window drained its queue) has
    /// just said the new sentence too: saying it "again" on top would send it through the "same
    /// text twice" path (an update without a name, then the sentence), one frame late for
    /// nothing.
    pub(super) fn score_inputs(
        &mut self,
        inputs: Vec<ScoreInput>,
        score_focused: bool,
        list: &mut DisplayList,
    ) {
        let said = !inputs.is_empty();
        for input in inputs {
            match input {
                ScoreInput::Click(click) => {
                    self.score_click(click);
                    self.caret_to_selection();
                }
                ScoreInput::Move(step) => self.move_in_input(step),
                ScoreInput::Escape => self.escape(),
                ScoreInput::Input(step) => self.input(step, list),
                ScoreInput::Key(message) => self.key_message(message, list),
                ScoreInput::Dynamic(confirmed) => self.dynamic_answer(confirmed, list),
                ScoreInput::Bars(step) => self.bars_step(step, list),
                ScoreInput::Meter(message) => self.meter_message(&message, list),
                ScoreInput::Bar(message) => self.bar_message(&message, list),
                ScoreInput::OpenObject(raw) => self.open_object(raw, list),
                ScoreInput::Instruments(message) => self.instrument_message(message, list),
                ScoreInput::OpenNames(staff) => self.open_names_of(staff, list),
                ScoreInput::Names(step) => self.names_step(step, list),
            }
        }
        // The selection may have changed: Delete, `+` and the durations follow what it names
        // (F2.22c1).
        self.sync_edit_actions();
        if score_focused
            && !said
            && self.ui.focus_visible()
            && let Some(notation) = self.notation.as_mut()
        {
            notation.announce_again(&mut self.ui);
        }
        if said {
            // Shown in this very batch (F2.22h). The interface ran its frame before the messages
            // were handled, and an edit lays the view out before the selection and the toast
            // change: without a frame here they would wait for the next event, usually the key's
            // release, and for ever after a choice in the system's menu, which has none. What was
            // recorded already is not recorded again: O(widgets), a flag each.
            self.ui.frame(list);
        }
    }

    /// A move from the keyboard: in note input ← and → move the caret by a stop (ADR-0066 SI1)
    /// and select the event that starts there, or nothing at a gap or at the end (choice J4); any
    /// other move, and every move outside note input, moves the selection (ADR-0064), and the
    /// caret follows it (J5).
    fn move_in_input(&mut self, step: Move) {
        let direction = match step {
            Move::Event(direction) if self.caret.is_some() => direction,
            _ => {
                self.score_move(step);
                self.caret_to_selection();
                return;
            }
        };
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let Some(moved) = self.caret.and_then(|c| c.step(document, direction)) else {
            // Past the first or the last stop: nothing moves (as the selection at the score's
            // ends, ADR-0064 KS2).
            return;
        };
        self.caret = Some(moved);
        match moved.event(document) {
            Some(event) => self.selection.select_only(Selected::Event(event)),
            None => self.selection.clear(),
        }
        self.show_selection_now();
        self.show_input();
    }

    /// Escape in the view (choice J3): note input off, the selection kept; out of note input, the
    /// selection cleared (ADR-0063 SL2).
    fn escape(&mut self) {
        if self.caret.is_some() {
            self.set_note_input(false);
        } else {
            self.score_click(ScoreClick {
                hit: None,
                toggle: false,
                extend: false,
            });
        }
    }

    /// Runs one step of note input (see the module documentation). Nothing without a project.
    pub(super) fn input(&mut self, step: InputStep, list: &mut DisplayList) {
        match step {
            InputStep::Toggle => self.set_note_input(self.caret.is_none()),
            InputStep::Duration(base) if self.caret.is_some() => {
                // A new duration drops the dot, as in MuseScore: "dotted quarter" is 5 then the
                // full stop.
                self.input_value = InputValue { base, dots: 0 };
                self.say_duration();
            }
            InputStep::Dot(wanted) if self.caret.is_some() => {
                self.input_value.dots = toggled(self.input_value.dots, wanted);
                self.say_duration();
            }
            // Out of note input a duration or a dot changes the selected events (precision L2).
            InputStep::Duration(base) => {
                self.change_durations(|_| Some(NoteValue::plain(base)), list);
            }
            InputStep::Dot(wanted) => {
                self.change_durations(
                    |value| NoteValue::new(value.base(), toggled(value.dots(), wanted)).ok(),
                    list,
                );
            }
            InputStep::Delete => {
                self.delete(list);
            }
            InputStep::Cut => self.cut_music(list),
            InputStep::Copy => self.copy_music(),
            InputStep::Paste => self.paste_music(list),
            InputStep::RepeatSelection => self.repeat_selection(list),
            InputStep::Tie => self.tie(list),
            InputStep::Note(letter) => {
                self.enter(
                    |document, caret, value| {
                        let pitch = caret.letter(document, letter).ok()?;
                        Some(NewBody::Chord {
                            value,
                            pitches: vec![pitch],
                            grace: None,
                        })
                    },
                    list,
                );
            }
            InputStep::Rest => {
                self.enter(
                    |_, _, value| Some(NewBody::Rest(RestValue::Value(value))),
                    list,
                );
            }
            InputStep::AddNote(step) => {
                self.add_to_chord(
                    |document, event| note_above(document, event, step).ok(),
                    list,
                );
            }
            InputStep::Interval(number) => {
                self.add_to_chord(
                    |document, event| interval_above(document, event, number).ok(),
                    list,
                );
            }
            InputStep::Shift(shift) => self.shift_pitch(shift, list),
            InputStep::Undo => self.undo_or_redo(true, list),
            InputStep::Redo => self.undo_or_redo(false, list),
            InputStep::Voice(rank) if self.caret.is_some() => self.choose_voice(rank),
            // Out of note input the selected notes move there (F2.22d1, M7).
            InputStep::Voice(rank) => self.move_to_voice(rank, list),
            InputStep::Break(kind) => self.toggle_break(kind, list),
            InputStep::PlainValues => self.plain_values(list),
            InputStep::Ottava(kind) => self.add_ottava(kind, list),
            InputStep::Slur if self.caret.is_some() => self.input_slur(list),
            InputStep::Slur => self.mark_selection(slur_commands, MarkNews::Slur, list),
            InputStep::NextSpelling => self.next_spelling(list),
            InputStep::DynamicDialog => self.open_dynamic_dialog(list),
            // Never a blank text: the letters are the menu's own.
            InputStep::Dynamic(text) => {
                if let Ok(mark) = DynamicMark::from_text(text) {
                    self.set_dynamic(&mark, list);
                }
            }
            InputStep::Hairpin(shape) => self.set_hairpin(shape, list),
            InputStep::KeySignature => self.open_key_dialog(list),
            InputStep::TimeSignature => self.open_meter_dialog(list),
            InputStep::GroupBeats => self.open_beats_dialog(list),
            InputStep::BarProperties => self.open_bar_dialog(list),
            InputStep::RepeatBars(span) => self.repeat_bars(span, list),
            InputStep::InsertBar => self.add_bars(1, BarsPlace::Before, list),
            InputStep::BarsDialog => self.open_bars_dialog(list),
            InputStep::AppendBar => self.add_bars(1, BarsPlace::End, list),
            InputStep::DeleteBars => self.delete_bars(list),
            InputStep::Instruments => self.open_instrument_dialog(list),
            InputStep::Respell => self.respell(list),
            InputStep::FlipStem => self.flip(list),
            InputStep::AutoStem => self.automatic_stems(list),
            InputStep::Tuplet(number) => {
                if self.caret.is_some() {
                    self.tuplet_at_caret(number, list);
                } else {
                    self.tuplets_on_selection(number, list);
                }
            }
        }
    }

    /// Primary+2–9 in note input (F2.22c2c2, ADR-0066 M11, precision P4): a tuplet of `number`
    /// notes of the current duration at the caret, as one [`Command::OverwriteTuplet`] in one
    /// transaction with the voice still to create, if any (precision M2): one undo step. Nested
    /// when the caret stands inside a tuplet; refused across a barline, past the end of the tuplet
    /// it would be nested in, or deeper than four levels, and the refusal is said. Then the
    /// tuplet's first rest is selected and the caret stands on it (precision T5), so the next
    /// letter writes the tuplet's first note; the duration stays the unit.
    fn tuplet_at_caret(&mut self, number: u8, list: &mut DisplayList) {
        let Some(caret) = self.caret else {
            return;
        };
        let Some(tuplet) = tuplet_normal(number)
            .and_then(|normal| Tuplet::new(number, normal, self.input_value.value()).ok())
        else {
            return;
        };
        let pending = self.pending_voice;
        let mut entered = caret;
        let ran = self.run_transaction(list, |tx| {
            entered = entry_caret(tx, caret, pending)?;
            tx.execute(&Command::OverwriteTuplet {
                at: entered.placement(),
                tuplet,
                keep: None,
            })
        });
        if ran.is_err() {
            return;
        }
        self.pending_voice = None;
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        // The caret the command started from names the tuplet's first rest, also when the
        // tuplet went into a bar added at the end of the score (`Caret::event`); the caret then
        // follows the selection to that rest (J5).
        if let Some(first) = entered.event(flow.project().editor().document()) {
            self.selection.select_only(Selected::Event(first));
            self.show_selection_now();
        }
        self.caret_to_selection();
        self.show_input();
    }

    /// Primary+2–9 out of note input (F2.22c2c2, ADR-0066 precisions P5, T1–T5, as MuseScore's
    /// `EditTuplet::addTuplets` with `TupletSelectedDuration::SUBDIVISION`): a tuplet of `number`
    /// notes on **each** selected chord or rest and each event of a selected range (T4), in score
    /// order, the unit being the event's own value and the event kept as the first member
    /// ([`Command::OverwriteTuplet`] with `keep`, T1).
    ///
    /// # One transaction, the refused ones skipped (T2)
    /// Every tuplet is a command of one transaction: one undo step for them all. A command that
    /// fails is atomic (the transaction goes on without it), so an event whose tuplet would cross
    /// the barline, for one, is just left as it is. An event an earlier tuplet overwrote is gone
    /// from the document and skipped: that is MuseScore's "an earlier tuplet swallowed it". Only
    /// when no tuplet could be made is the transaction refused, with the first refusal's reason
    /// read aloud. A whole-bar rest has no value to be the unit (T3): its command is sent with a
    /// whole note as the unit and the model refuses it ([`orchestra_core_model::DocumentError::NotTupletStart`]),
    /// so the window keeps no second copy of that rule.
    ///
    /// # Afterwards (T5)
    /// The first tuplet's first member is selected (and read), and the duration of note input
    /// becomes its unit, as MuseScore sets its input duration to the tuplet's base length.
    ///
    /// # Complexity
    /// O(targets × the command), plus sorting the targets by position.
    fn tuplets_on_selection(&mut self, number: u8, list: &mut DisplayList) {
        let Some(normal) = tuplet_normal(number) else {
            return;
        };
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let mut ids = self.selected_events(document);
        for id in self.selection.range_events(document) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        // (position from the start of the score, voice, event, unit): score order, as MuseScore
        // sorts by tick then track, so that an earlier tuplet swallows the later events.
        let mut targets: Vec<(orchestra_core_time::Position, VoiceId, EventId, NoteValue)> =
            Vec::new();
        for id in ids {
            let Some(found) = document.event(id) else {
                continue;
            };
            let unit = match found.event().body() {
                // A grace chord takes no tuplet (MuseScore leaves them out too).
                EventBody::Chord(chord) if chord.grace().is_some() => continue,
                EventBody::Chord(chord) => chord.value(),
                EventBody::Rest(rest) => match rest.value() {
                    RestValue::Value(value) => value,
                    // Refused by the model (T3), see above.
                    RestValue::WholeBar => NoteValue::plain(BaseValue::Whole),
                },
            };
            let Some(position) = document
                .bar_start(found.bar())
                .ok()
                .and_then(|start| start.checked_add(found.offset()).ok())
            else {
                continue;
            };
            targets.push((position, found.voice(), id, unit));
        }
        if targets.is_empty() {
            return;
        }
        targets.sort_by_key(|&(position, _, _, _)| position);
        let mut first: Option<(EventId, NoteValue)> = None;
        let ran = self.run_transaction(list, |tx| {
            let mut refusal: Option<CommandError> = None;
            for &(_, voice, id, unit) in &targets {
                // Swallowed by an earlier tuplet of this press.
                let Some(found) = tx.document().event(id) else {
                    continue;
                };
                let at = Placement::new(voice, found.bar(), found.offset());
                let Ok(tuplet) = Tuplet::new(number, normal, unit) else {
                    continue;
                };
                match tx.execute(&Command::OverwriteTuplet {
                    at,
                    tuplet,
                    keep: Some(id),
                }) {
                    Ok(()) => {
                        if first.is_none() {
                            first = Some((id, unit));
                        }
                    }
                    Err(error) => {
                        if refusal.is_none() {
                            refusal = Some(error);
                        }
                    }
                }
            }
            match (first, refusal) {
                (None, Some(error)) => Err(error),
                _ => Ok(()),
            }
        });
        if ran.is_err() {
            return;
        }
        if let Some((event, unit)) = first {
            self.selection.select_only(Selected::Event(event));
            self.input_value = InputValue {
                base: unit.base(),
                dots: unit.dots(),
            };
            self.show_selection_now();
        }
        self.sync_edit_actions();
    }

    /// The chords the selection names, each once, in selection order (F2.22c2b, owner's choice
    /// N3): the chord of every note [`Selection::notes`] names (a selected note, chord or grace
    /// chord, a range's chords). Rests name none. O(notes) lookups, plus the deduplication over
    /// the chords found (a handful; a range's are compared against a set).
    fn selected_chords(&self, document: &Document) -> Vec<EventId> {
        let mut chords: Vec<EventId> = Vec::new();
        let mut seen = orchestra_core_model::IdSet::<EventId>::default();
        for note in self.selection.notes(document) {
            if let Some((event, _)) = document.note(note) {
                let id = event.event().id();
                if seen.insert(id) {
                    chords.push(id);
                }
            }
        }
        chords
    }

    /// X (F2.22c2b, ADR-0066 M10, owner's choices N2–N5): every selected chord gets the direction
    /// opposite to the one **drawn** (the window asks the engraver, which knows the automatic
    /// rules, the voices and the beam groups), forced. The chords drawn up are forced down and
    /// those drawn down forced up: at most two [`Command::SetStem`] in one transaction, one undo
    /// step (N2). In a beam group every member flips, so the group flips (M9). In note input the
    /// selection is the chord just entered, so X flips it. The screen reader says the new
    /// direction ("Stem up", "Stems down"), or "Stems flipped" when both kinds were there (N5).
    ///
    /// The selected **slurs** go to the other side in the same undo step (F2.22f2, precision AB9), from
    /// the side they are drawn on, which the view knows; alone, the reader says it ("Slur below").
    /// Nothing without selected chords or slurs (the action is disabled then).
    fn flip(&mut self, list: &mut DisplayList) {
        let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_ref()) else {
            return;
        };
        let document = flow.project().editor().document();
        let chords = self.selected_chords(document);
        // Each slur with its new side. One not drawn yet (never: it was clicked) counts as above,
        // the usual side.
        let slurs: Vec<(SlurId, bool)> = self
            .selection
            .slurs(document)
            .into_iter()
            .map(|slur| (slur, !notation.slur_above(slur).unwrap_or(true)))
            .collect();
        let sides: Vec<Command> = slurs
            .iter()
            .filter_map(|&(slur, above)| slur_side_command(document, slur, above))
            .collect();
        if chords.is_empty() {
            if !sides.is_empty() && self.run_commands(&sides, list) {
                let news = match slurs.iter().filter(|(_, above)| *above).count() {
                    0 => SlurNews::Below,
                    up if up == slurs.len() => SlurNews::Above,
                    _ => SlurNews::Flipped,
                };
                self.say(|localizer| reading::slur(news, localizer));
            }
            return;
        }
        let drawn = notation.drawn_stems(document, &chords);
        let (drawn_up, drawn_down): (Vec<_>, Vec<_>) =
            drawn.iter().partition(|(_, direction)| direction.is_up());
        let to_down: Vec<EventId> = drawn_up.iter().map(|(event, _)| *event).collect();
        let to_up: Vec<EventId> = drawn_down.iter().map(|(event, _)| *event).collect();
        let news = match (to_up.len(), to_down.len()) {
            (0, 0) => return,
            (up, 0) => reading::StemNews::Up(up),
            (0, down) => reading::StemNews::Down(down),
            _ => reading::StemNews::Flipped,
        };
        let ran = self.run_transaction(list, |tx| {
            if !to_down.is_empty() {
                tx.execute(&Command::SetStem {
                    events: to_down,
                    direction: Some(StemDirection::Down),
                })?;
            }
            if !to_up.is_empty() {
                tx.execute(&Command::SetStem {
                    events: to_up,
                    direction: Some(StemDirection::Up),
                })?;
            }
            for side in &sides {
                tx.execute(side)?;
            }
            Ok(())
        });
        if ran.is_ok() {
            self.say_stems(news);
        }
    }

    /// *Automatic stem direction* (F2.22c2b, ADR-0066 M10): the selected chords' forced
    /// directions removed, one [`Command::SetStem`] with `None` (one undo step; nothing recorded
    /// when none had a choice). The screen reader says "Automatic stems". Nothing without selected
    /// chords (the action is disabled then).
    fn automatic_stems(&mut self, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let chords = self.selected_chords(flow.project().editor().document());
        if chords.is_empty() {
            return;
        }
        let count = chords.len();
        let command = Command::SetStem {
            events: chords,
            direction: None,
        };
        if self.run_edit(&command, list).is_ok() {
            self.say_stems(reading::StemNews::Automatic(count));
        }
    }

    /// Says what X or *Automatic stem direction* did ([`reading::stems`], choice N5), after the
    /// edit's own reading of the selection, which it replaces: the selection is the same chords.
    fn say_stems(&mut self, news: reading::StemNews) {
        self.say(|localizer| reading::stems(news, localizer));
    }

    /// Primary+Alt+1–4 in note input (F2.22c2a, ADR-0066 precisions M1–M3, M6): the voice of
    /// `rank` on the caret's staff. One the staff has: the caret moves into it, at the same place
    /// (back to the start of an event of that voice it would fall inside). One it lacks: the caret
    /// stays, and the next entry creates it ([`PendingVoice`]). Either way the caret shows the
    /// voice's number and the screen reader says "Voice 2". Out of note input the same keys move
    /// the selection ([`Self::move_to_voice`]).
    fn choose_voice(&mut self, rank: usize) {
        let (Some(caret), Some(flow)) = (self.caret, self.flow.as_ref()) else {
            return;
        };
        let document = flow.project().editor().document();
        let Some((_, voice)) = document.voice(caret.voice) else {
            return;
        };
        let staff = voice.home_staff();
        match staff_voice(document, staff, rank) {
            Some(target) => {
                self.caret = Some(caret.in_voice(document, target).unwrap_or(caret));
                self.pending_voice = None;
            }
            None => self.pending_voice = Some(PendingVoice { staff, rank }),
        }
        self.say_input(InputNews::Voice);
        self.show_input();
    }

    /// Primary+Alt+1–4 out of note input (F2.22d1, ADR-0066 M7, precisions U1–U4): the notes the
    /// selection names move to voice `rank` (0 is voice 1) of their staff, one
    /// [`Command::MoveToVoice`] per unit of [`voice_move_units`] in one transaction: one undo step,
    /// and a unit without room there is left where it is while the others move (U2). Only when
    /// none can move is the transaction refused, with the first refusal's reason read aloud.
    ///
    /// # Afterwards
    /// The same notes stay selected. A selected chord that joined another chord is no longer
    /// there: the chord now holding its notes is selected instead. The screen reader says "Moved
    /// to voice 2", and how many notes had no room.
    ///
    /// # Complexity
    /// O(units × the command).
    fn move_to_voice(&mut self, rank: usize, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let notes = self.selection.notes(document);
        if notes.is_empty() {
            return;
        }
        let units = voice_move_units(document, &notes, rank);
        if units.is_empty() {
            // Everything is in that voice already.
            self.say_refusal(&DocumentError::NothingToMove.into());
            return;
        }
        // Each selected object with a note of its own, to find it again if its chord joins another.
        let selected: Vec<(Selected, Option<NoteId>)> = self
            .selection
            .objects()
            .iter()
            .map(|&object| {
                let note = match object {
                    Selected::Event(id) => document
                        .event(id)
                        .and_then(|e| e.event().chord())
                        .and_then(|chord| chord.notes().next())
                        .map(orchestra_core_model::Note::id),
                    Selected::Note(_) | Selected::Object(_) | Selected::Meter(_) => None,
                };
                (object, note)
            })
            .collect();
        let mut left = 0_usize;
        let ran = self.run_transaction(list, |tx| {
            let mut refusal: Option<CommandError> = None;
            let mut moved = false;
            for unit in units {
                let count = unit.len();
                match tx.execute(&Command::MoveToVoice { notes: unit, rank }) {
                    Ok(()) => moved = true,
                    Err(error) => {
                        left = left.saturating_add(count);
                        refusal.get_or_insert(error);
                    }
                }
            }
            match refusal {
                Some(error) if !moved => Err(error),
                _ => Ok(()),
            }
        });
        if ran.is_err() {
            return;
        }
        self.select_moved(&selected);
        self.say(|localizer| reading::moved_to_voice(rank, left, localizer));
    }

    /// After a move to another voice, selects again what `selected` named (objects, each with a
    /// note of its chord): a chord that joined another one is replaced by that chord. Nothing for a
    /// range, which names bars, not chords. O(selected objects²), a handful.
    fn select_moved(&mut self, selected: &[(Selected, Option<NoteId>)]) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let mut objects: Vec<Selected> = Vec::with_capacity(selected.len());
        for &(object, note) in selected {
            let now = match object {
                Selected::Event(id) if document.event(id).is_none() => note
                    .and_then(|note| document.note(note))
                    .map(|(event, _)| Selected::Event(event.event().id())),
                _ => Some(object),
            };
            if let Some(now) = now
                && !objects.contains(&now)
            {
                objects.push(now);
            }
        }
        if !objects.is_empty() && objects != self.selection.objects() {
            self.selection = Selection::Objects(objects);
            self.show_selection_now();
            self.sync_edit_actions();
        }
    }

    /// Delete on a selected range (F2.22d1, ADR-0066 precisions U5–U6): its bars emptied by one
    /// [`Command::ClearBars`], one undo step. The range stays selected, so the user can write or
    /// delete again; the screen reader says how many bars were emptied, or, when bar-repeat signs
    /// went (those after the range in their run too, F2.22d3, R8), how many signs. Answers `false` for
    /// a refusal.
    fn clear_range(&mut self, range: BarRange, list: &mut DisplayList) -> bool {
        let Some(flow) = self.flow.as_ref() else {
            return false;
        };
        let bars = flow.project().editor().document().bars();
        let (Some(a), Some(b)) = (
            bars.index_of(range.anchor.bar),
            bars.index_of(range.focus.bar),
        ) else {
            return false;
        };
        let count = a.get().abs_diff(b.get()).saturating_add(1);
        let signs = range.bar_repeats_cleared(flow.project().editor().document());
        if self.run_edit(&Command::ClearBars(range), list).is_err() {
            return false;
        }
        self.caret_to_selection();
        self.say(|localizer| {
            if signs == 0 {
                reading::bars_cleared(count, localizer)
            } else {
                reading::bar_repeats(BarRepeatNews::Removed, signs, localizer)
            }
        });
        true
    }

    /// Enter and Primary+Enter (F2.22d1, ADR-0066 precisions U7–U8): a break of `kind` after the
    /// selected music, and before a range of several bars too ([`Selection::break_bars`]). When
    /// every one of those places already has a break of that kind they are all removed; otherwise
    /// they all get it, a break of the other kind changing kind. One transaction of
    /// [`Command::SetBreak`]: one undo step.
    ///
    /// The screen reader says what happened: a break where a system already ended changes nothing
    /// that can be seen (U10). After the last bar there is no place for a break: refused aloud.
    fn toggle_break(&mut self, kind: BreakKind, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let bars = self.selection.break_bars(document);
        if bars.is_empty() {
            self.say_refusal(&DocumentError::PastLastBar.into());
            return;
        }
        let present = bars.iter().all(|&bar| {
            document
                .breaks()
                .iter()
                .any(|b| b.bar() == bar && b.kind() == kind)
        });
        let wanted = (!present).then_some(kind);
        let count = bars.len();
        let before = self.notation.as_ref().map(NotationView::arrangement);
        let ran = self.run_transaction(list, |tx| {
            for bar in bars {
                tx.execute(&Command::SetBreak { bar, kind: wanted })?;
            }
            Ok(())
        });
        if ran.is_ok() {
            let text = |localizer: &Localizer| reading::breaks(wanted, count, localizer);
            // Where a system or a page ended already nothing moves: shown too (F2.22h, W1).
            if before == self.notation.as_ref().map(NotationView::arrangement) {
                self.say_and_show(text);
            } else {
                self.say(text);
            }
        }
    }

    /// *Turn into normal notes* (F2.22d2a, ADR-0066 precision V8): the tuplets holding the selected
    /// chords and rests, or those of a range, become plain values: one [`Command::PlainValues`]
    /// per run of tuplets ([`plain_value_runs`]) in one transaction, one undo step. A run that
    /// would cut another tuplet is left as it is while the others change; only when none can is
    /// the transaction refused, aloud. A run an earlier one overwrote is skipped. The selection
    /// keeps its events, whose IDs stay.
    fn plain_values(&mut self, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let mut events = self.selected_events(document);
        events.extend(self.selection.range_events(document));
        let runs = plain_value_runs(document, &events);
        if runs.is_empty() {
            return;
        }
        let mut count = 0_usize;
        let ran = self.run_transaction(list, |tx| {
            let mut refusal: Option<CommandError> = None;
            for run in runs {
                let size = run.len();
                match tx.execute(&Command::PlainValues(run)) {
                    Ok(()) => count = count.saturating_add(size),
                    // Overwritten by an earlier run of this very command.
                    Err(CommandError::Document(DocumentError::UnknownTuplet(_))) if count > 0 => {}
                    Err(error) => {
                        refusal.get_or_insert(error);
                    }
                }
            }
            match refusal {
                Some(error) if count == 0 => Err(error),
                _ => Ok(()),
            }
        });
        if ran.is_err() {
            return;
        }
        self.caret_to_selection();
        self.say(|localizer| reading::tuplets_plain(count, localizer));
    }

    /// *Key signature…* (F2.22d2b, ADR-0066 precisions V9, Q1–Q2): opens the dialog on the key in
    /// force at the start of the first selected bar. Nothing without a selection (the action is
    /// disabled then).
    fn open_key_dialog(&mut self, list: &mut DisplayList) {
        let (Some(flow), Some(localizer)) = (self.flow.as_ref(), self.localizer.as_deref()) else {
            return;
        };
        let document = flow.project().editor().document();
        let Some(bar) = self.selection.key_bar(document) else {
            return;
        };
        let Ok(key) = document.key_at(bar, Duration::ZERO) else {
            return;
        };
        self.key_dialog = KeyDialog::open(&mut self.ui, (bar, key), localizer, list);
    }

    /// A message of the *Key signature…* dialog: a choice is kept (and the names of the keys
    /// follow the mode); *OK* sets the key chosen, if it is another one, from the dialog's bar to
    /// the next key change ([`key_commands`], precisions Q2–Q3), in one undo step, and the screen
    /// reader says it. The selection stays.
    fn key_message(&mut self, message: KeyMessage, list: &mut DisplayList) {
        let Some(dialog) = self.key_dialog.as_mut() else {
            return;
        };
        match message {
            KeyMessage::Mode(_) | KeyMessage::Signature(_) => {
                if let Some(localizer) = self.localizer.as_deref() {
                    dialog.choose(&mut self.ui, message, localizer, list);
                }
            }
            KeyMessage::Cancelled => self.key_dialog = None,
            KeyMessage::Confirmed => {
                let answer = dialog.answer();
                self.key_dialog = None;
                let (Some((bar, key)), Some(flow)) = (answer, self.flow.as_ref()) else {
                    return;
                };
                let document = flow.project().editor().document();
                let commands = match key_commands(document, bar, key) {
                    Ok(commands) => commands,
                    Err(error) => {
                        self.say_refusal(&error.into());
                        return;
                    }
                };
                if self.run_commands(&commands, list) {
                    self.say(|localizer| reading::key_set(key, localizer));
                }
            }
        }
    }

    /// *Instruments…* (F2.22e2, ADR-0068 AA1): opens the dialog on the score's instruments.
    fn open_instrument_dialog(&mut self, list: &mut DisplayList) {
        let (Some(flow), Some(localizer)) = (self.flow.as_ref(), self.localizer.as_deref()) else {
            return;
        };
        let document = flow.project().editor().document();
        self.instrument_dialog = InstrumentDialog::open(&mut self.ui, document, localizer, list);
    }

    /// A message of the *Instruments…* dialog. *Add* and *Remove* change only the dialog's list;
    /// *OK* takes away and adds everything in one transaction, one undo step (AA3), or does
    /// nothing if the list is as it was. Then [`Self::after_instruments`], and the screen reader
    /// hears how many instruments came and went (AA7).
    fn instrument_message(&mut self, message: InstrumentMessage, list: &mut DisplayList) {
        let Some(dialog) = self.instrument_dialog.as_mut() else {
            return;
        };
        match message {
            InstrumentMessage::Selected => {}
            InstrumentMessage::Add | InstrumentMessage::Remove => {
                if let Some(localizer) = self.localizer.as_deref() {
                    dialog.change(&mut self.ui, message, localizer, list);
                }
            }
            InstrumentMessage::Names => {
                if let Some(names) = dialog.chosen_names(&self.ui) {
                    self.open_names_dialog(names, list);
                }
            }
            InstrumentMessage::Cancelled => self.instrument_dialog = None,
            InstrumentMessage::Confirmed => {
                let answer = dialog.answer();
                self.instrument_dialog = None;
                let Some(changes) = answer else {
                    return;
                };
                if self.run_commands(&changes.commands, list) {
                    self.after_instruments(changes.first_added, list);
                    self.say(|localizer| {
                        reading::instruments_changed(
                            changes.added,
                            changes.removed,
                            changes.renamed,
                            localizer,
                        )
                    });
                }
            }
        }
    }

    /// A double click on a name in the score (F2.22e3b, ADR-0068 AC8): opens the names' dialog on the
    /// instrument `staff` belongs to.
    fn open_names_of(&mut self, staff: StaffId, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let track = document
            .tracks()
            .iter()
            .find(|track| track.instrument().staff(staff).is_some());
        if let Some(track) = track {
            let instrument = track.instrument();
            let names = KindName {
                name: instrument.name().to_owned(),
                abbreviation: instrument.abbreviation().to_owned(),
            };
            let target = NamesTarget::Track(track.id());
            self.open_names_dialog((target, instrument.kind(), names), list);
        }
    }

    /// Opens the names' dialog on `names` (whose, of what kind, and the present ones).
    fn open_names_dialog(
        &mut self,
        names: (NamesTarget, Option<InstrumentKind>, KindName),
        list: &mut DisplayList,
    ) {
        let Some(localizer) = self.localizer.as_deref() else {
            return;
        };
        let menu = self.actions.as_ref().map(crate::actions::field_menu);
        self.names_dialog = NamesDialog::open(&mut self.ui, names, menu.as_ref(), localizer, list);
    }

    /// A step of the names' dialog (F2.22e3b, ADR-0068 AE1–AE6). *OK* with a name closes it and
    /// changes the document, in one undo step (nothing if both names are as they were), or the
    /// plan of the *Instruments…* dialog behind it; without a name it stays open.
    fn names_step(&mut self, step: NamesStep, list: &mut DisplayList) {
        let (Some(dialog), Some(localizer)) =
            (self.names_dialog.as_mut(), self.localizer.as_deref())
        else {
            return;
        };
        match step {
            NamesStep::Typed => dialog.clear_problem(&mut self.ui),
            NamesStep::Suggest => dialog.suggest(&mut self.ui, localizer, list),
            NamesStep::Cancelled => self.names_dialog = None,
            NamesStep::Confirmed => {
                let Some(names) = dialog.answer(&mut self.ui, localizer, list) else {
                    return;
                };
                let target = dialog.target();
                if let Some(dialog) = self.names_dialog.take() {
                    dialog.close(&mut self.ui, list);
                }
                match target {
                    NamesTarget::Planned(at) => {
                        if let Some(dialog) = self.instrument_dialog.as_mut() {
                            dialog.rename(&mut self.ui, at, names, localizer, list);
                        }
                    }
                    NamesTarget::Track(track) => {
                        // Closing gave the focus back to the score, whose message would make the
                        // reader say its text again, right after the news below: it is dropped,
                        // with the closed fields' last words. The queue holds nothing else: this
                        // batch was taken out of it whole before its steps run.
                        self.ui.take_messages().for_each(drop);
                        self.rename(track, names, list);
                    }
                }
            }
        }
    }

    /// Gives the instrument of `track` its new `names`, in one undo step, and says so; nothing if
    /// they are the present ones.
    fn rename(&mut self, track: TrackId, names: KindName, list: &mut DisplayList) {
        let unchanged = self
            .flow
            .as_ref()
            .and_then(|flow| flow.project().editor().document().track(track))
            .is_none_or(|track| {
                let instrument = track.instrument();
                instrument.name() == names.name && instrument.abbreviation() == names.abbreviation
            });
        if unchanged {
            return;
        }
        let command = Command::RenameInstrument {
            track,
            name: names.name,
            abbreviation: names.abbreviation,
        };
        if self.run_commands(&[command], list) {
            self.say(|localizer| reading::instruments_changed(0, 0, 1, localizer));
        }
    }

    /// What follows a change of the instruments (AA7); `first_added` is the position of the first
    /// instrument added, if any:
    /// - note input whose caret stood on an instrument that went is left;
    /// - with nothing selected (any more), the first bar of that instrument is selected, so N
    ///   writes there at once;
    /// - the focus goes to the score: the button of the empty score's notice, where it may have
    ///   been before the dialog, is gone.
    fn after_instruments(&mut self, first_added: Option<usize>, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let lost = self.caret.is_some_and(|caret| !caret.is_valid(document));
        let cell = first_added
            .and_then(|at| document.tracks().get(at))
            .and_then(|track| track.instrument().staves().first())
            .zip(document.bars().ids().first())
            .map(|(staff, &bar)| BarCell {
                staff: staff.id(),
                bar,
            });
        if lost {
            self.set_note_input(false);
        }
        if self.selection.is_empty()
            && let Some(cell) = cell
        {
            self.selection.select_bar(cell);
            self.show_selection_now();
        }
        if let Some(column) = self.notation.as_ref().map(NotationView::column) {
            // Fails only for a widget that is not there: the view is.
            ok_or_bug(self.ui.set_focus(Some(column), list));
        }
    }

    /// *Respell by key signature* (F2.22d2b, ADR-0066 precisions V10, Q6–Q9): the selected notes
    /// foreign to their key spelled by it ([`respell_commands`]), in one undo step; the screen
    /// reader says how many changed, or that there was nothing to change (then no undo step). The
    /// selection stays. Nothing without notes.
    fn respell(&mut self, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let notes = self.selection.notes(document);
        if notes.is_empty() {
            return;
        }
        let commands = match respell_commands(document, &notes) {
            Ok(commands) => commands,
            Err(error) => {
                self.say_refusal(&error.into());
                return;
            }
        };
        if commands.is_empty() {
            // Nothing changes on the page: shown too (F2.22h, W1).
            self.say_and_show(|localizer| reading::respelled(0, localizer));
        } else if self.run_commands(&commands, list) {
            self.say(|localizer| reading::respelled(commands.len(), localizer));
        }
    }

    /// Runs `commands` in one transaction (one undo step) and shows note input again; answers
    /// whether they ran (a refusal is said aloud and changes nothing).
    pub(super) fn run_commands(&mut self, commands: &[Command], list: &mut DisplayList) -> bool {
        let ran = self.run_transaction(list, |tx| {
            for command in commands {
                tx.execute(command)?;
            }
            Ok(())
        });
        if ran.is_ok() {
            self.show_input();
        }
        ran.is_ok()
    }

    /// The selection the commands on bars act on: the window's, or, in note input with nothing
    /// selected (the caret at a gap or at the end), the caret's own bar.
    pub(super) fn bars_selection(&self) -> Selection {
        let staff = self.caret.filter(|_| self.selection.is_empty()).zip(
            self.flow
                .as_ref()
                .map(|flow| flow.project().editor().document()),
        );
        staff
            .and_then(|(caret, document)| {
                let staff = document.voice(caret.voice)?.1.home_staff();
                let bar = caret.bar;
                Some(Selection::Range(BarRange::single(BarCell { staff, bar })))
            })
            .unwrap_or_else(|| self.selection.clone())
    }

    /// Puts `count` empty bars in at `place` (F2.22b1, ADR-0066 precisions AH1, AH2, AH4), as one
    /// [`Command::AddBars`]: one undo step. The selection stays on what it named, so a second
    /// Insert puts another bar in the same place. The number of bars is said and shown: those at
    /// the start or at the end may be out of sight. Nothing before or after without a selection.
    fn add_bars(&mut self, count: u32, place: BarsPlace, list: &mut DisplayList) {
        let selection = self.bars_selection();
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let span = selection.bar_span(document);
        let at = match place {
            BarsPlace::Before => span.map(|(first, _)| first),
            BarsPlace::After => span.map(|(_, last)| BarIndex::new(last.get().saturating_add(1))),
            BarsPlace::Start => Some(BarIndex::FIRST),
            // Far below 2³² bars (`MAX_BARS`).
            BarsPlace::End => u32::try_from(document.bars().len()).ok().map(BarIndex::new),
        };
        let Some(at) = at else {
            return;
        };
        if self.run_commands(&[Command::AddBars { at, count }], list) {
            self.say_and_show(|localizer| reading::bars_added(count, localizer));
        }
    }

    /// Primary+Delete (F2.22b1, ADR-0066 precision AH3): the bars that hold something selected are
    /// taken away on every staff ([`delete_bars_commands`]), without asking, in one undo step; how
    /// many is said and shown. The bar that comes to the place of the first one is selected on the
    /// same staff (the last bar when the end went), and note input goes on there: the keyboard
    /// always stands somewhere. Every bar of the score is refused.
    fn delete_bars(&mut self, list: &mut DisplayList) {
        let selection = self.bars_selection();
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let commands = delete_bars_commands(document, &selection);
        // The staff of the selection's cursor, and the first bar that goes.
        let staff = Caret::start(document, &selection, None)
            .and_then(|caret| Some(document.voice(caret.voice)?.1.home_staff()));
        let (Some(staff), Some((first, _))) = (staff, selection.bar_span(document)) else {
            return;
        };
        let count = commands.iter().fold(0_u32, |sum, command| match command {
            Command::DeleteBars { count, .. } => sum.saturating_add(*count),
            _ => sum,
        });
        // Not `run_commands`: note input is shown again only once its caret has a bar.
        let ran = self.run_transaction(list, |tx| {
            for command in &commands {
                tx.execute(command)?;
            }
            Ok(())
        });
        if ran.is_err() {
            return;
        }
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let bars = flow.project().editor().document().bars();
        if let Some(bar) = bars.id_at(first).or_else(|| bars.ids().last().copied()) {
            self.selection.select_bar(BarCell { staff, bar });
        }
        self.show_selection_now();
        self.caret_to_selection();
        self.sync_edit_actions();
        self.say_and_show(|localizer| reading::bars_deleted(count, localizer));
    }

    /// *Insert measures…*, Primary+Insert (F2.22b1, ADR-0066 precision AH1): opens the dialog.
    fn open_bars_dialog(&mut self, list: &mut DisplayList) {
        let selection = self.bars_selection();
        let (Some(flow), Some(localizer)) = (self.flow.as_ref(), self.localizer.as_deref()) else {
            return;
        };
        let document = flow.project().editor().document();
        let selected = selection.bar_span(document).is_some();
        let menu = self.actions.as_ref().map(crate::actions::field_menu);
        self.bars_dialog = BarsDialog::open(&mut self.ui, selected, menu.as_ref(), localizer, list);
    }

    /// A step of the *Insert measures…* dialog. *OK* with a good number closes it and puts the bars
    /// in; with another one the dialog stays and says what is wrong.
    fn bars_step(&mut self, step: BarsStep, list: &mut DisplayList) {
        let (Some(dialog), Some(localizer)) =
            (self.bars_dialog.as_mut(), self.localizer.as_deref())
        else {
            return;
        };
        match step {
            BarsStep::Changed => dialog.clear_problem(&mut self.ui),
            BarsStep::Cancelled => self.bars_dialog = None,
            BarsStep::Confirmed => {
                let Some((count, place)) = dialog.answer(&mut self.ui, localizer, list) else {
                    return;
                };
                if let Some(dialog) = self.bars_dialog.take() {
                    dialog.close(&mut self.ui, list);
                }
                // The focus came back to the score, whose message would make the reader say its
                // text again after the news: dropped, as in `names_step`.
                self.ui.take_messages().for_each(drop);
                self.add_bars(count, place, list);
            }
        }
    }

    /// *Repeat previous measure*, *two measures*, *four measures* (F2.22d3 and F2.22g, ADR-0066
    /// precisions R2–R6, AG1–AG5): repeat signs of `span` bars over the selected bars, in place of
    /// their music ([`BarRange::for_bar_repeats`] says which bars), or in the bars of the selected notes
    /// ([`Selection::repeat_ranges`]), in one undo step. The notes that were selected are gone, so
    /// the bars that got a sign become the selection (the last run of them, when picked notes were
    /// in bars apart); the screen reader says how many signs there are now. A refusal is said and
    /// changes nothing.
    fn repeat_bars(&mut self, span: BarRepeatSpan, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        // The bars each sign takes; a range that cannot give signs goes on as it is, for the command
        // to refuse with its reason.
        let ranges: Vec<BarRange> = self
            .selection
            .repeat_ranges(document)
            .into_iter()
            .map(|range| range.for_bar_repeats(document, span).unwrap_or(range))
            .collect();
        let Some(&last) = ranges.last() else {
            return;
        };
        // The bars under the signs, over every range and staff.
        let cells = ranges.iter().fold(0_u32, |sum, range| {
            sum.saturating_add(range.cells(document))
        });
        let commands: Vec<Command> = ranges
            .into_iter()
            .map(|range| Command::RepeatBars { range, span })
            .collect();
        if !self.run_commands(&commands, list) {
            return;
        }
        self.selection = Selection::Range(last);
        self.show_selection_now();
        self.sync_edit_actions();
        // One sign is read like any object, with the bars it repeats; several are counted.
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        if commands.len() > 1 || self.selection.bar_repeat_sign(document) != Some(last) {
            // `span` is 1, 2 or 4, never 0.
            let count = cells / span.bars();
            self.say(|localizer| reading::bar_repeats(BarRepeatNews::Added, count, localizer));
        }
    }

    /// *8va alta* and the other ottava lines (F2.22d2a, ADR-0066 precisions V3–V5): a line of
    /// `kind` over the selection, one per staff it touches ([`Selection::ottava_spans`]), the notes
    /// under it staying where they are on the staff ([`add_ottava_commands`]). One transaction,
    /// one undo step: a line already there on any of the staves refuses it all, aloud. The
    /// selection stays, and the screen reader says that the line was added.
    fn add_ottava(&mut self, kind: OttavaKind, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let planned = self.selection.ottava_spans(document).and_then(|spans| {
            let mut commands: Vec<Command> = Vec::new();
            for &(staff, start, end) in &spans {
                commands.extend(add_ottava_commands(document, staff, start, end, kind)?);
            }
            Ok((spans.len(), commands))
        });
        let (count, commands) = match planned {
            Ok((0, _)) => return,
            Ok(planned) => planned,
            Err(error) => {
                self.say_refusal(&error.into());
                return;
            }
        };
        if self.run_commands(&commands, list) {
            self.say(|localizer| reading::ottavas_added(count, localizer));
        }
    }

    /// S in note input (F2.22f2, ADR-0066 precision AB8). The first time a slur opens on the note just
    /// written (the selection), and the caret shows it; nothing enters the document. The second
    /// time it closes on the note just written then: one slur, one undo step of its own, after
    /// those of the notes. On the same note it is given up; on an earlier note, or on a rest, it
    /// stays open and the reason is said.
    fn input_slur(&mut self, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let Some(&here) = self.selected_chords(document).last() else {
            self.say_refusal(&DocumentError::NoNoteToSlur.into());
            return;
        };
        let Some(start) = self.open_slur else {
            self.open_slur = Some(here);
            self.show_input();
            self.say(|localizer| reading::slur(SlurNews::Opened, localizer));
            return;
        };
        if start == here {
            self.open_slur = None;
            self.show_input();
            self.say(|localizer| reading::slur(SlurNews::Cancelled, localizer));
            return;
        }
        match slur_between(document, start, here) {
            Ok(command) => {
                self.open_slur = None;
                if let Some(command) = command {
                    if self.run_commands(&[command], list) {
                        self.say(|localizer| reading::marked(MarkNews::Slur, true, 1, localizer));
                    }
                } else {
                    self.show_input();
                    self.say_and_show(reading::mark_there);
                }
            }
            Err(error) => self.say_refusal(&error.into()),
        }
    }

    /// J (F2.22f2, ADR-0066 precision AB10): each selected note to the next spelling of its sound
    /// ([`next_spelling_commands`]), in one undo step. The selection stays and is read again, so the
    /// new name is heard. Notes without another spelling say so. Nothing without notes.
    fn next_spelling(&mut self, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let notes = self.selection.notes(document);
        if notes.is_empty() {
            return;
        }
        match next_spelling_commands(document, &notes) {
            Ok(commands) if commands.is_empty() => self.say_and_show(reading::no_other_spelling),
            // A refusal is said by the transaction itself.
            Ok(commands) => {
                let _ = self.run_commands(&commands, list);
            }
            Err(error) => self.say_refusal(&error.into()),
        }
    }

    /// *Dynamic…*, Primary+D (F2.22f1, ADR-0066 precision AB1): opens the dialog on the text of the
    /// dynamic a new one would replace, or empty.
    fn open_dynamic_dialog(&mut self, list: &mut DisplayList) {
        let (Some(flow), Some(localizer)) = (self.flow.as_ref(), self.localizer.as_deref()) else {
            return;
        };
        let document = flow.project().editor().document();
        let there = match self.selection.dynamic(document) {
            Ok(there) => there.map_or("", |dynamic| dynamic.mark().text()).to_owned(),
            Err(error) => {
                self.say_refusal(&error.into());
                return;
            }
        };
        let menu = self.actions.as_ref().map(crate::actions::field_menu);
        self.dynamic_dialog =
            DynamicDialog::open(&mut self.ui, &there, menu.as_ref(), localizer, list);
    }

    /// The *Dynamic…* dialog closed: *OK* (`confirmed`) puts the dynamic typed on the selection; a
    /// blank text and *Cancel* change nothing.
    fn dynamic_answer(&mut self, confirmed: bool, list: &mut DisplayList) {
        let answer = self
            .dynamic_dialog
            .take()
            .and_then(|dialog| dialog.answer());
        if let Some(mark) = answer.filter(|_| confirmed) {
            self.set_dynamic(&mark, list);
        }
    }

    /// Puts the dynamic `mark` on the selection (F2.22f1, ADR-0066 precisions AB2–AB4:
    /// [`dynamic_commands`]), in one undo step.
    fn set_dynamic(&mut self, mark: &DynamicMark, list: &mut DisplayList) {
        self.mark_selection(
            |document, selection| dynamic_commands(document, selection, mark),
            MarkNews::Dynamic,
            list,
        );
    }

    /// Puts a hairpin of `shape` on the selection (F2.22f1, ADR-0066 precisions AB5–AB6:
    /// [`hairpin_commands`]), in one undo step; over another one it is refused, aloud.
    fn set_hairpin(&mut self, shape: HairpinShape, list: &mut DisplayList) {
        self.mark_selection(
            |document, selection| hairpin_commands(document, selection, shape),
            MarkNews::Hairpin,
            list,
        );
    }

    /// Runs the commands `plan` makes for the selection, which stays, and says what they did to
    /// the marks `news` names. Without any music or mark of that kind selected, nothing (the
    /// actions are disabled then); when the marks are there already, it says so and shows it, as
    /// every command that changes nothing (F2.22h, W1).
    fn mark_selection(
        &mut self,
        plan: impl FnOnce(&Document, &Selection) -> Result<Vec<Command>, DocumentError>,
        news: MarkNews,
        list: &mut DisplayList,
    ) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        if self.selection.is_empty() {
            return;
        }
        let commands = match plan(flow.project().editor().document(), &self.selection) {
            Ok(commands) => commands,
            Err(error) => {
                self.say_refusal(&error.into());
                return;
            }
        };
        if commands.is_empty() {
            self.say_and_show(reading::mark_there);
            return;
        }
        // Several commands are one kind of news: added if any mark is new.
        let added = commands
            .iter()
            .any(|command| matches!(command, Command::AddMark(_)));
        if self.run_commands(&commands, list) {
            self.say(|localizer| reading::marked(news, added, commands.len(), localizer));
        }
    }

    /// Says a sentence of its own after an edit, replacing the reading of the selection, which
    /// names the same objects as before. Nothing without a view or a language.
    pub(super) fn say(&mut self, text: impl FnOnce(&Localizer) -> Option<String>) {
        if let (Some(notation), Some(localizer)) =
            (self.notation.as_mut(), self.localizer.as_deref())
        {
            let text = text(localizer);
            notation.announce(&mut self.ui, text);
        }
    }

    /// The number of the voice the next entry goes into, as the user counts it: 1 for the
    /// staff's first voice (precision M6). 1 out of note input.
    fn input_voice(&self) -> u8 {
        let rank = match (self.pending_voice, self.caret, self.flow.as_ref()) {
            (Some(pending), _, _) => pending.rank,
            (None, Some(caret), Some(flow)) => {
                voice_rank(flow.project().editor().document(), caret.voice).unwrap_or(0)
            }
            _ => 0,
        };
        u8::try_from(rank.saturating_add(1)).unwrap_or(u8::MAX)
    }

    /// Switches note input on (the caret at the selection's cursor, ADR-0066 SI1) or off, says so
    /// (choice J8), and enables or disables its actions (J2). Switching on does nothing without a
    /// project or a document without voices (no caret can be placed).
    fn set_note_input(&mut self, on: bool) {
        if on == self.caret.is_some() {
            return;
        }
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        if on {
            let in_sight = self
                .notation
                .as_ref()
                .and_then(|n| n.first_bar_in_sight(&self.ui))
                .and_then(|bar| u32::try_from(bar).ok())
                .map(BarIndex::new);
            let Some(caret) = Caret::start(document, &self.selection, in_sight) else {
                // Nowhere to write: N in a score without instruments says how to add one
                // (F2.22e2, ADR-0068 AA6), with the words the empty score shows.
                if document.tracks().is_empty() {
                    self.say_and_show(reading::no_instruments);
                }
                return;
            };
            self.caret = Some(caret);
        } else {
            self.caret = None;
        }
        // A voice still to create belongs to the caret it was chosen with.
        self.pending_voice = None;
        let news = if on { InputNews::On } else { InputNews::Off };
        self.say_input(news);
        self.show_input();
        self.sync_edit_actions();
    }

    /// Enters at the caret the event `body` builds from the document, the caret and the
    /// duration, as one [`Command::Overwrite`] (one undo step, ADR-0066 SI7); then the caret
    /// after it and the event selected (SI4). `body` answers `None` when the entry cannot be
    /// built (a letter whose octave leaves the range): nothing happens, as for a refusal.
    fn enter(
        &mut self,
        body: impl FnOnce(&Document, &Caret, NoteValue) -> Option<NewBody>,
        list: &mut DisplayList,
    ) {
        let (Some(caret), Some(flow)) = (self.caret, self.flow.as_ref()) else {
            return;
        };
        let value = self.input_value.value();
        // The body is built from the caret as it stands: with a voice still to create, its
        // letters take their octave from the voice the caret is in (the staff's music there).
        let Some(body) = body(flow.project().editor().document(), &caret, value) else {
            return;
        };
        // One transaction: the voices still to create (precision M2), then the overwrite.
        let pending = self.pending_voice;
        let mut entered = caret;
        let ran = self.run_transaction(list, |tx| {
            entered = entry_caret(tx, caret, pending)?;
            tx.execute(&Command::Overwrite(NewEvent {
                at: entered.placement(),
                body,
            }))
        });
        // A refusal changes nothing (see the module documentation).
        if ran.is_err() {
            return;
        }
        self.pending_voice = None;
        self.after_entry(entered, value);
    }

    /// After an entry at `entered` (the caret in the voice written into) of duration `value`: the
    /// entered event selected (SI4) and the caret after it (SI1), both shown. The caret the entry
    /// started from names the entered event in the new document (also after bars were added at
    /// the end of the score: `Caret::event`).
    fn after_entry(&mut self, entered: Caret, value: NoteValue) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        if let Some(event) = entered.event(document) {
            self.selection.select_only(Selected::Event(event));
        }
        self.caret = Some(entered.after(document, value).unwrap_or(entered));
        self.show_selection_now();
        self.show_input();
    }

    /// Adds to the selected chord the note `pitch` names from the document and the chord's event
    /// (Shift+letter, Alt+digit; ADR-0066 SI4, precisions K3–K4): one
    /// [`EventChange::AddNote`], one undo step; then the added note alone is selected, so ↑ and ↓
    /// move it and the screen reader reads it ("E5, note 2 of 2"). The chord is the selection's
    /// cursor: its last object, a chord or a note of one. With a rest, nothing or another object
    /// selected, or a pitch out of range, nothing happens. The caret does not move: the chord
    /// already ends where it stands.
    fn add_to_chord(
        &mut self,
        pitch: impl FnOnce(&Document, EventId) -> Option<Pitch>,
        list: &mut DisplayList,
    ) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let event = match self.selection.objects().last() {
            Some(Selected::Event(id)) => *id,
            Some(Selected::Note(id)) => match document.note(*id) {
                Some((event, _)) => event.event().id(),
                None => return,
            },
            _ => return,
        };
        let Some(pitch) = pitch(document, event) else {
            return;
        };
        let command = Command::ChangeEvent {
            event,
            change: EventChange::AddNote(pitch),
        };
        if self.run_edit(&command, list).is_err() {
            return;
        }
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        // The added note: the chord's note of that pitch (a chord holds a pitch once).
        let added = document
            .event(event)
            .and_then(|e| e.event().chord())
            .and_then(|chord| chord.notes().find(|n| n.pitch() == pitch))
            .map(orchestra_core_model::Note::id);
        if let Some(note) = added {
            self.selection.select_only(Selected::Note(note));
            self.show_selection_now();
        }
        self.show_input();
    }

    /// The events the selection names, each once, in selection order (F2.22c1): a selected event
    /// itself, a selected note's chord. Ranges and other objects name none here (a range is
    /// emptied by [`Self::clear_range`]). O(selected objects²) for the deduplication, a handful of objects.
    fn selected_events(&self, document: &Document) -> Vec<EventId> {
        let mut events: Vec<EventId> = Vec::new();
        for object in self.selection.objects() {
            let id = match *object {
                Selected::Event(id) => id,
                Selected::Note(note) => match document.note(note) {
                    Some((event, _)) => event.event().id(),
                    None => continue,
                },
                Selected::Object(_) | Selected::Meter(_) => continue,
            };
            if document.event(id).is_some() && !events.contains(&id) {
                events.push(id);
            }
        }
        events
    }

    /// Gives every selected event the value `value_of` makes of its current one (a digit or the
    /// dot out of note input; F2.22c1, ADR-0066 precision L2), as one transaction of
    /// [`Command::ChangeDuration`]: one undo step. An event a longer one already overwrote is
    /// skipped. The selection keeps its events (their IDs stay) and is read again. A whole-bar
    /// rest counts as a whole rest for the dot. Nothing when nothing changes.
    fn change_durations(
        &mut self,
        value_of: impl Fn(NoteValue) -> Option<NoteValue>,
        list: &mut DisplayList,
    ) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let mut changes: Vec<(EventId, NoteValue)> = Vec::new();
        for id in self.selected_events(document) {
            let Some(found) = document.event(id) else {
                continue;
            };
            let (current, whole) = match found.event().body() {
                EventBody::Chord(chord) => (chord.value(), false),
                EventBody::Rest(rest) => match rest.value() {
                    RestValue::Value(value) => (value, false),
                    RestValue::WholeBar => (NoteValue::plain(BaseValue::Whole), true),
                },
            };
            if let Some(value) = value_of(current)
                && (value != current || whole)
            {
                changes.push((id, value));
            }
        }
        if changes.is_empty() {
            return;
        }
        let _ = self.run_transaction(list, |tx| {
            for (event, value) in changes {
                // A longer event before it may have overwritten it already.
                if tx.document().event(event).is_some() {
                    tx.execute(&Command::ChangeDuration { event, value })?;
                }
            }
            Ok(())
        });
        self.caret_to_selection();
    }

    /// Delete (F2.22c1, ADR-0066 precision L1): each selected chord becomes a rest of its value
    /// where it stood (in its tuplet, if any), a grace chord goes, and a selected note of a chord
    /// with other notes leaves the chord; when every note of a chord is selected the chord
    /// becomes a rest. Rests stay, but a selected rest of a tuplet holding only
    /// rests takes that tuplet away (F2.22c2c2, precisions P7, T6: [`Command::ClearTuplet`] on the
    /// rest's own, innermost tuplet, once per tuplet), and a rest of voices 2–4 outside tuplets
    /// goes (M5). Whether a tuplet holds only rests is asked of the document **before** this
    /// Delete's edits ([`holds_only_rests`]): a Delete that turns a tuplet's chords into rests
    /// leaves the tuplet, and the next Delete takes it away. One transaction, one undo step. When
    /// the selection is gone afterwards, the event now standing where the last rest written or
    /// the last tuplet cleared began is selected, so the screen reader says what is there now; in
    /// note input the caret follows the selection (J5).
    ///
    /// A selected drawn object goes too, if it is of a kind Delete removes ([`delete_object`],
    /// F2.22d2a, precisions V6, V7); the screen reader says how many went.
    ///
    /// A selected range is emptied instead ([`Self::clear_range`], F2.22d1).
    ///
    /// Answers `false` when it was refused, so that *Cut* does not say it cut (F2C.01b).
    pub(super) fn delete(&mut self, list: &mut DisplayList) -> bool {
        if let Some(range) = self.selection.range() {
            return self.clear_range(range, list);
        }
        let Some(flow) = self.flow.as_ref() else {
            return false;
        };
        let document = flow.project().editor().document();
        // The chosen chords, and the notes chosen alone, grouped by their chord.
        let mut chords: Vec<EventId> = Vec::new();
        let mut notes: Vec<(EventId, Vec<NoteId>)> = Vec::new();
        // The drawn objects go first (F2.22d2a): a slur is still there then, whatever happens to
        // its notes.
        let mut commands: Vec<Command> = Vec::new();
        let mut removed = 0_usize;
        for object in self.selection.objects() {
            match *object {
                Selected::Event(id) => {
                    if !chords.contains(&id) {
                        chords.push(id);
                    }
                }
                Selected::Note(note) => {
                    let Some((event, _)) = document.note(note) else {
                        continue;
                    };
                    let event = event.event().id();
                    match notes.iter_mut().find(|(e, _)| *e == event) {
                        Some((_, list)) => list.push(note),
                        None => notes.push((event, vec![note])),
                    }
                }
                Selected::Object(raw) => {
                    if delete_object(document, raw, &mut commands) {
                        removed = removed.saturating_add(1);
                    }
                }
                // Planned below, all together.
                Selected::Meter(_) => {}
            }
        }
        // The time signatures (F2.22b2, AH9), the last one first: each then goes on with the meter
        // that is there in the end, and no bar is written twice in two meters.
        let mut meters: Vec<(Option<BarIndex>, Command)> = self
            .selection
            .objects()
            .iter()
            .filter_map(|object| match *object {
                Selected::Meter(bar) => Some((
                    document.bars().index_of(bar),
                    remove_meter_command(document, bar)?,
                )),
                _ => None,
            })
            .collect();
        meters.sort_unstable_by_key(|(index, _)| std::cmp::Reverse(*index));
        removed = removed.saturating_add(meters.len());
        let mut last_rest: Option<Placement> = None;
        // The tuplets of rests to clear, each once, with where their selected rest stood.
        let mut cleared: Vec<orchestra_core_model::TupletId> = Vec::new();
        for (event, chosen) in notes {
            let size = document
                .event(event)
                .and_then(|e| e.event().chord())
                .map_or(0, |chord| chord.notes().count());
            if chords.contains(&event) {
                continue;
            }
            if chosen.len() >= size {
                // Every note of the chord: the chord itself.
                chords.push(event);
            } else {
                commands.extend(chosen.into_iter().map(|note| Command::ChangeEvent {
                    event,
                    change: EventChange::RemoveNote(note),
                }));
            }
        }
        for id in chords {
            let Some(found) = document.event(id) else {
                continue;
            };
            let Some(chord) = found.event().chord() else {
                if let Some(at) = delete_rest(document, &found, &mut cleared, &mut commands) {
                    last_rest = Some(at);
                }
                continue;
            };
            commands.push(Command::DeleteEvent(id));
            if chord.grace().is_some() {
                continue;
            }
            let mut at = Placement::new(found.voice(), found.bar(), found.offset());
            if let Some(tuplet) = chord.tuplet() {
                at = at.in_tuplet(tuplet);
            }
            commands.push(Command::EnterEvent(NewEvent {
                at,
                body: NewBody::Rest(RestValue::Value(chord.value())),
            }));
            last_rest = Some(at);
        }
        // After the notes, which are named by their IDs wherever the new bars put them.
        commands.extend(meters.into_iter().map(|(_, command)| command));
        let done = self.run_delete(&commands, last_rest, removed, list);
        self.refuse_first_meter();
        done
    }

    /// Runs the `commands` that [`Self::delete`] planned, in one transaction, then selects what
    /// stands at `last_rest` if the selection is gone, moves the caret there and, when nothing at
    /// all is selected, says that `removed` drawn objects went (F2.22d2a). Nothing for no command.
    /// Answers `false` for a refusal.
    fn run_delete(
        &mut self,
        commands: &[Command],
        last_rest: Option<Placement>,
        removed: usize,
        list: &mut DisplayList,
    ) -> bool {
        if commands.is_empty() {
            return true;
        }
        let ran = self.run_transaction(list, |tx| {
            for command in commands {
                // A nested tuplet whose parent was cleared before it went with the parent.
                if let Command::ClearTuplet(tuplet) = command
                    && !holds_only_rests(tx.document(), *tuplet)
                {
                    continue;
                }
                tx.execute(command)?;
            }
            Ok(())
        });
        if ran.is_err() {
            return false;
        }
        if self.selection.is_empty()
            && let Some(at) = last_rest
        {
            self.select_covering(at);
        }
        self.caret_to_selection();
        self.sync_edit_actions();
        // Nothing left to read: say what happened (F2.22d2a).
        if self.selection.is_empty() && removed > 0 {
            self.say(|localizer| reading::objects_deleted(removed, localizer));
        }
        true
    }

    /// Selects (and shows, so the screen reader reads it) the event that now covers the place
    /// `at` after a Delete emptied the selection: the event that starts there (the rest a chord
    /// became), or, where a cleared tuplet's rests by the beats start elsewhere (F2.22c2c2,
    /// precision T6), the last one starting before it. Grace chords take no room and are
    /// skipped. Nothing when the cell holds no such event. O(events of the cell).
    fn select_covering(&mut self, at: Placement) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let covering = document.events(at.voice, at.bar).ok().and_then(|events| {
            events
                .iter()
                .filter(|p| p.offset() <= at.offset && p.event().grace().is_none())
                .max_by_key(|p| p.offset())
                .map(|p| p.event().id())
        });
        if let Some(event) = covering {
            self.selection.select_only(Selected::Event(event));
            self.show_selection_now();
        }
    }

    /// `+` (F2.22c1, ADR-0066 precision L4). In note input: a chord of the selected chord's
    /// pitches and the current duration at the caret, tied from it, as one transaction
    /// ([`Command::Overwrite`] then [`Command::TieForward`]); then the new chord selected and the
    /// caret after it, as a letter does. The selected chord must end at the caret, or the tie has
    /// nothing to reach and the whole entry is refused. Out of note input: the selected notes tied
    /// to the same pitch after them, or untied ([`Command::TieForward`]).
    fn tie(&mut self, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let Some(caret) = self.caret else {
            let notes = self.selection.notes(document);
            if !notes.is_empty() {
                let _ = self.run_edit(&Command::TieForward { notes }, list);
            }
            return;
        };
        let Some(&event) = self.selected_events(document).last() else {
            return;
        };
        let Some(chord) = document.event(event).and_then(|e| e.event().chord()) else {
            return;
        };
        let notes: Vec<NoteId> = chord.notes().map(orchestra_core_model::Note::id).collect();
        let pitches: Vec<Pitch> = chord
            .notes()
            .map(orchestra_core_model::Note::pitch)
            .collect();
        let value = self.input_value.value();
        let body = NewBody::Chord {
            value,
            pitches,
            grace: None,
        };
        let tie = Command::TieForward { notes };
        // With a voice still to create, it is created here too (precision M2); a tie from
        // another voice has nothing to reach and the whole entry is refused.
        let pending = self.pending_voice;
        let mut entered = caret;
        let ran = self.run_transaction(list, |tx| {
            entered = entry_caret(tx, caret, pending)?;
            tx.execute(&Command::Overwrite(NewEvent {
                at: entered.placement(),
                body,
            }))?;
            tx.execute(&tie)
        });
        if ran.is_err() {
            return;
        }
        self.pending_voice = None;
        self.after_entry(entered, value);
        self.sync_edit_actions();
    }

    /// Runs `body` as one transaction of the editor (one undo step, F2.22c1) and makes the window
    /// follow it, as [`MainWindow::run_edit`] does for one command; a refusal is said
    /// ([`MainWindow::say_refusal`]) and changes nothing.
    ///
    /// # Errors
    /// The editor's refusal.
    pub(super) fn run_transaction(
        &mut self,
        list: &mut DisplayList,
        body: impl FnOnce(&mut Transaction<'_>) -> Result<(), CommandError>,
    ) -> Result<(), CommandError> {
        let Some(flow) = self.flow.as_mut() else {
            return Ok(());
        };
        match flow.project_mut().editor_mut().transact(body) {
            Ok(change) => {
                self.follow_edit(&change, list);
                Ok(())
            }
            Err(error) => {
                self.say_refusal(&error);
                Err(error)
            }
        }
    }

    /// Tells the user why an edit was refused ([`reading::refusal`]): the screen reader says it
    /// (F2.22c1, ADR-0066 precision L7) and the same words show at the bottom of the score for a
    /// while (F2.22h, W1). No sound, no dialog.
    pub(super) fn say_refusal(&mut self, error: &CommandError) {
        self.say_and_show(|localizer| reading::refusal(error, localizer));
    }

    /// [`Self::say`], and the same words shown at the bottom of the score ([`Ui::show_toast`],
    /// F2.22h, ADR-0066 W1): for a command after which nothing on the page changed. The message
    /// goes away by itself, or at once when an edit is carried out ([`Self::follow_edit`]) or the
    /// selection or the caret moves (W4).
    ///
    /// [`Ui::show_toast`]: orchestra_ui::Ui::show_toast
    pub(super) fn say_and_show(&mut self, text: impl FnOnce(&Localizer) -> Option<String>) {
        if let (Some(notation), Some(localizer)) =
            (self.notation.as_mut(), self.localizer.as_deref())
        {
            let text = text(localizer);
            if let Some(text) = text.as_deref() {
                self.ui.show_toast(text, self.score_area);
            }
            notation.announce(&mut self.ui, text);
        }
    }

    /// Moves the selected notes by `shift` (↑, ↓, Primary+↑, Primary+↓; ADR-0066 SI4, SI6,
    /// precisions K1–K2): every note the selection names ([`orchestra_core_model::Selection::notes`]: notes, chords, a
    /// range's chords), in or out of note input, as one [`Command::ShiftPitch`] (one undo step).
    /// The selection keeps the same notes, and is read again with their new pitches (K5, done by
    /// `follow_edit`). Nothing without notes; a refusal (a pitch out of range) changes nothing.
    pub(super) fn shift_pitch(&mut self, shift: PitchShift, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let notes = self.selection.notes(flow.project().editor().document());
        if notes.is_empty() {
            return;
        }
        let _ = self.run_edit(&Command::ShiftPitch { notes, shift }, list);
        // The caret's drawing may lean on the moved noteheads: shown again.
        self.show_input();
    }

    /// Undoes (`undo`) or redoes the last step of the editor (choice J6) and makes everything
    /// follow, as after any edit. The events the step touched become the selection (precision L5
    /// of F2.22c1); in note input an undo brings the caret back to where the undone change began,
    /// and a caret whose place went (an undo removed its bar) starts again at the selection.
    /// Nothing when there is nothing to undo or redo.
    fn undo_or_redo(&mut self, undo: bool, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_mut() else {
            return;
        };
        let editor = flow.project_mut().editor_mut();
        let result = if undo { editor.undo() } else { editor.redo() };
        // A refusal of the history (an open transaction: never from the interface) and nothing
        // to undo both leave everything as it was.
        let Ok(Some(change)) = result else {
            return;
        };
        // What the step touched becomes the selection (precision L5 of F2.22c1), in score order,
        // so the user sees and hears what came back or went again; a step that touched no event
        // (bars, a mark) keeps the selection, pruned.
        let mut first_touched = None;
        if let Some(flow) = self.flow.as_ref() {
            let document = flow.project().editor().document();
            let mut touched: Vec<(u32, Duration, EventId)> = Vec::new();
            for object in change.inserted().iter().chain(change.replaced()) {
                if let ObjectRef::Event(id) = *object
                    && let Some(found) = document.event(id)
                    && let Some(index) = document.bars().index_of(found.bar())
                    && !touched.iter().any(|(_, _, t)| *t == id)
                {
                    touched.push((index.get(), found.offset(), id));
                }
            }
            touched.sort_by_key(|&(bar, offset, _)| (bar, offset));
            if !touched.is_empty() {
                first_touched = touched.first().map(|&(_, _, id)| id);
                self.selection = Selection::Objects(
                    touched
                        .into_iter()
                        .map(|(_, _, id)| Selected::Event(id))
                        .collect(),
                );
            }
        }
        self.follow_edit(&change, list);
        // In note input, after an undo the caret goes back to where the undone change began, so
        // the user writes there again; after a redo it stays where it was. If its place went, it
        // starts again at the selection.
        if let (true, Some(first), Some(flow), Some(_)) =
            (undo, first_touched, self.flow.as_ref(), self.caret)
        {
            let document = flow.project().editor().document();
            if let Some(caret) = Caret::start(
                document,
                &Selection::Objects(vec![Selected::Event(first)]),
                None,
            ) {
                self.caret = Some(caret);
                self.pending_voice = None;
            }
        }
        if let (Some(caret), Some(flow)) = (self.caret, self.flow.as_ref())
            && !caret.is_valid(flow.project().editor().document())
        {
            // Its voice may be gone too (an undo of the first note of a voice, precision M2).
            self.caret = None;
            self.pending_voice = None;
            self.caret = Caret::start(flow.project().editor().document(), &self.selection, None);
        }
        self.show_input();
    }

    /// Runs `command` through the editor and makes the window follow it (see
    /// [`MainWindow::execute`], which answers the systems placed again instead).
    ///
    /// # Errors
    /// The editor's refusal; nothing changed then.
    pub(super) fn run_edit(
        &mut self,
        command: &Command,
        list: &mut DisplayList,
    ) -> Result<Option<usize>, CommandError> {
        let Some(flow) = self.flow.as_mut() else {
            return Ok(None);
        };
        let change = match flow.project_mut().editor_mut().execute(command) {
            Ok(change) => change,
            Err(error) => {
                // Said (precision L7 of F2.22c1), then handed back: nothing changed.
                self.say_refusal(&error);
                return Err(error);
            }
        };
        Ok(Some(self.follow_edit(&change, list)))
    }

    /// What every change of the document is followed by (an edit, an undo, a redo): the
    /// selection pruned of what went (ADR-0063 SL3), the view's incremental re-layout (ADR-0061
    /// NV1), the selection shown again, the title (unsaved changes) and the states of Undo and
    /// Redo. Answers how many systems the view placed again.
    pub(super) fn follow_edit(&mut self, change: &ChangeSet, list: &mut DisplayList) -> usize {
        // Something was done: the reason why an earlier command was refused is out of date (F2.22h,
        // W4).
        self.ui.hide_toast();
        let mut placed = 0;
        if let Some(flow) = self.flow.as_ref() {
            let document = flow.project().editor().document();
            let _ = self.selection.prune(document, change);
            if let Some(notation) = self.notation.as_mut() {
                placed = notation.apply(
                    &mut self.ui,
                    list,
                    document,
                    change,
                    self.localizer.as_deref(),
                );
                // Shown again even when nothing was pruned: an edited chord may have other notes.
                let changed = notation.show_selection(
                    &mut self.ui,
                    document,
                    &self.selection,
                    self.localizer.as_deref(),
                );
                // The same objects selected, but the edit may have changed them (↑ moved a note):
                // the screen reader hears them again (precision K5 of F2.22a2b).
                if !changed {
                    notation.read_selection(
                        &mut self.ui,
                        document,
                        &self.selection,
                        self.localizer.as_deref(),
                    );
                }
            }
        }
        self.refresh_title();
        self.sync_edit_actions();
        placed
    }

    /// Moves the caret to the selection's cursor while note input is on (choice J5): after a
    /// click or a move of the selection. An empty selection keeps the caret where it was.
    pub(super) fn caret_to_selection(&mut self) {
        if self.caret.is_none() || self.selection.is_empty() {
            return;
        }
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        if let Some(caret) = Caret::start(flow.project().editor().document(), &self.selection, None)
        {
            self.caret = Some(caret);
            // The caret now stands in the selection's voice: a voice still to create is dropped.
            self.pending_voice = None;
            self.show_input();
        }
    }

    /// Shows the selection as it is now (after note input changed it): drawn, and read.
    pub(super) fn show_selection_now(&mut self) {
        if let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) {
            let changed = notation.show_selection(
                &mut self.ui,
                flow.project().editor().document(),
                &self.selection,
                self.localizer.as_deref(),
            );
            if changed {
                self.ui.hide_toast();
            }
        }
    }

    /// Shows the caret as it is now, or none (ADR-0066 SI7), and keeps its bar in sight.
    pub(super) fn show_input(&mut self) {
        let voice = self.input_voice();
        // An open slur (F2.22f2, precision AB8) goes with note input, and with its first note: an
        // undo or an overwrite may have taken it. Every edit in note input comes through here.
        self.open_slur = self.open_slur.filter(|&start| {
            self.caret.is_some()
                && self.flow.as_ref().is_some_and(|flow| {
                    let document = flow.project().editor().document();
                    document
                        .event(start)
                        .is_some_and(|event| event.event().chord().is_some())
                })
        });
        if let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) {
            let changed = notation.show_caret(
                &mut self.ui,
                flow.project().editor().document(),
                self.caret.as_ref(),
                self.input_value.value(),
                voice,
                self.open_slur.is_some(),
            );
            if changed {
                self.ui.hide_toast();
            }
        }
    }

    /// Says the new duration (choice J8) while note input is on, and draws it on the caret. Out
    /// of note input the digits and the dot are disabled, so this is never reached then.
    fn say_duration(&mut self) {
        self.say_input(InputNews::Duration);
        self.show_input();
    }

    /// Gives the screen reader what changed in note input (choice J8).
    fn say_input(&mut self, news: InputNews) {
        let voice = self.input_voice();
        if let (Some(flow), Some(notation), Some(localizer)) = (
            self.flow.as_ref(),
            self.notation.as_mut(),
            self.localizer.as_deref(),
        ) {
            let text = reading::note_input(
                flow.project().editor().document(),
                news,
                self.input_value.value(),
                voice,
                localizer,
            );
            notation.announce(&mut self.ui, text);
        }
    }

    /// What the selection names, for the states of the actions: events (F2.22c1: Delete and the
    /// durations out of note input, precisions L1, L2), notes (`+`, L4), tuplets (*Turn into
    /// normal notes*, F2.22d2a, V8), drawn objects that Delete removes (V7) and a bar for *Key
    /// signature…* (F2.22d2b, Q2), a dynamic and a hairpin (F2.22f1, AB4), slurs
    /// (F2.22f2, AB9), in this order. All `false` without a project. O(objects selected × dynamics and hairpins).
    fn selection_kinds(&self) -> [bool; 8] {
        let Some(flow) = self.flow.as_ref() else {
            return [false; 8];
        };
        let document = flow.project().editor().document();
        let removes = |object: &Selected| match *object {
            Selected::Object(raw) => document.object(raw).is_some_and(removable),
            // The first one too: Delete then says why it stays (AH9).
            Selected::Meter(_) => true,
            Selected::Note(_) | Selected::Event(_) => false,
        };
        [
            !self.selected_events(document).is_empty(),
            self.selection.has_notes(document),
            self.selection.has_tuplet(document),
            self.selection.objects().iter().any(removes),
            self.selection.key_bar(document).is_some(),
            self.selection.has_dynamic(document),
            self.selection.has_hairpin(document),
            !self.selection.slurs(document).is_empty(),
        ]
    }

    /// Whether the score has an instrument, hence a staff. O(1).
    fn has_staves(&self) -> bool {
        self.flow
            .as_ref()
            .is_some_and(|flow| !flow.project().editor().document().tracks().is_empty())
    }

    /// Sets the states of the actions that depend on the document and on note input (choices J2
    /// and J6): N checked while note input is on; the durations, the dot, the letters and the
    /// rest enabled only then; Undo and Redo enabled when the editor has a step to undo or redo.
    /// The registry marks what changed, and the menus (the macOS bar) follow at the next update.
    /// O(actions of note input).
    pub(super) fn sync_edit_actions(&mut self) {
        let Some(ids) = self.actions else {
            return;
        };
        let on = self.caret.is_some();
        let (undo, redo) = self.flow.as_ref().map_or((false, false), |flow| {
            let editor = flow.project().editor();
            (editor.undo_steps() > 0, editor.redo_steps() > 0)
        });
        let [
            events,
            notes,
            in_tuplet,
            objects,
            keyed,
            dynamic,
            hairpin,
            slurs,
        ] = self.selection_kinds();
        let (range, staves) = (self.selection.range().is_some(), self.has_staves());
        let copied = self.copied.is_some();
        let Some(registry) = self.ui.actions_mut() else {
            return;
        };
        // The durations and the dots: in note input, or on selected events (L2).
        let durations = [
            ids.duration_64th,
            ids.duration_32nd,
            ids.duration_16th,
            ids.duration_eighth,
            ids.duration_quarter,
            ids.duration_half,
            ids.duration_whole,
            ids.duration_breve,
            ids.duration_longa,
            ids.dot,
            ids.double_dot,
        ];
        // Only in note input (J2).
        let input = [
            ids.enter_a,
            ids.enter_b,
            ids.enter_c,
            ids.enter_d,
            ids.enter_e,
            ids.enter_f,
            ids.enter_g,
            ids.enter_rest,
            ids.add_a,
            ids.add_b,
            ids.add_c,
            ids.add_d,
            ids.add_e,
            ids.add_f,
            ids.add_g,
            ids.interval_2,
            ids.interval_3,
            ids.interval_4,
            ids.interval_5,
            ids.interval_6,
            ids.interval_7,
            ids.interval_8,
            ids.interval_9,
        ];
        // The voices (F2.22d1): in note input, or on selected notes, which move there (M7).
        let voices = [ids.voice_1, ids.voice_2, ids.voice_3, ids.voice_4];
        let state = |enabled: bool| ActionState {
            enabled,
            checked: None,
        };
        let toggle = ActionState {
            enabled: true,
            checked: Some(on),
        };
        let changes = input
            .iter()
            .map(|&id| (id, state(on)))
            .chain(durations.iter().map(|&id| (id, state(on || events))))
            .chain(voices.iter().map(|&id| (id, state(on || notes))))
            // The tuplets (F2.22c2c2): at the caret in note input, otherwise on selected events
            // or a range's (P5, T4).
            .chain(tuplet_ids(&ids).map(|id| (id, state(on || events || range))))
            .chain(mark_states(&ids, events || range, dynamic, hairpin))
            .chain(note_states(&ids, notes, slurs))
            .chain(bar_states(&ids, on || keyed, staves))
            .chain(copy_states(&ids, events || range, copied && staves))
            .chain([
                // On a range it empties the bars (F2.22d1, U5).
                (ids.delete, state(events || range || objects)),
                // The Add menu (F2.22d2a): tuplets unmade (V8), a key.
                (ids.plain_values, state(in_tuplet)),
                (ids.key_signature, state(keyed)),
                (ids.tie, state(on || notes)),
                (ids.note_input, toggle),
                (ids.undo, state(undo)),
                (ids.redo, state(redo)),
            ]);
        for (id, new) in changes {
            // The IDs are the registry's own (built with it): an unknown one is a bug.
            let _ = ok_or_bug(registry.set_state(id, new));
        }
    }
}
