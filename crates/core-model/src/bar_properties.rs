// SPDX-License-Identifier: GPL-3.0-or-later

//! # The properties of one bar, from the window (F2.22b3, ADR-0066 precisions AH11, AH12, AH14)
//!
//! The model has had irregular bars, uncounted bars and numbering restarts since F1.04 (ADR-0018).
//! This module is what the *Measure properties…* dialog needs around them: what a bar is now
//! ([`bar_properties`]), lengths as text ([`parse_length`], [`length_text`]), the commands that make
//! it something else ([`bar_properties_commands`]), and which bars are fuller or shorter than their
//! meter ([`bar_fullness`]), which the view marks with a small + or −.
//!
//! # The length changes in place
//! A bar made longer or shorter keeps its music where it is (`MeterMode::KeepBars`), and what comes
//! after moves in time: the user is speaking of this bar, not of where the barlines fall. The
//! **rests** follow the new length ([`resize_bar`], [`Command::ResizeBar`]): a longer bar is filled up
//! with rests, a shorter one loses those that no longer fit. Notes are never removed: a bar too short
//! for them is overfull, a valid state (ADR-0022 §4) that the + shows.
//!
//! ## A pickup grows at its start
//! A pickup is the end of a bar whose beginning is not there. Made longer, it gets that beginning:
//! its music keeps its place against the next barline, with the marks on it (dynamics, hairpins,
//! ottava lines), and the missing rests come before it ([`grow_at_start`]; the owner's request of
//! 2026-12-31).
//!
//! ## A bar made a pickup loses its beginning
//! The same the other way (F2.22b5): the silence every part begins with goes first, and only then
//! the rests at the end ([`shrink_at_start`]). So a pickup made normal and a pickup again is what it
//! was, even when it ends with rests of its own.
//!
//! ## A silent pickup has rests of its own length
//! A quarter rest in a pickup of a quarter, not the whole-bar sign, which reads as a full bar of
//! silence (the owner's choice of 2026-12-31; `crate::step_input::empty_bar_rests`). Any other bar
//! gets its one whole-bar rest back.
//!
//! # Cost
//! Reading is O(log m) for the m entries of the meter map; a new length is one rebuild of the map
//! plus O(voices + events of the bar). [`bar_fullness`] is O(voices).

use orchestra_core_time::{BarIndex, BarKind, Duration, IrregularBar, Meter, Rational};

use crate::command::{Command, replace_event_at};
use crate::document::{Document, DocumentError, is_whole_bar_rest};
use crate::edit::{Edit, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::event::PlacedEvent;
use crate::id::{BarId, EventId, VoiceId};
use crate::marks::ScorePoint;
use crate::meter_command::MeterMode;
use crate::rewrite::{PointKind, is_plain_rest, move_marks};
use crate::tempo_mark::TempoMarkChange;

/// What a bar is, beyond its music: the content of the *Measure properties…* dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarProperties {
    /// Its own length and kind; `None` for a regular bar, as long as its meter.
    pub irregular: Option<IrregularBar>,
    /// Whether it is left out of the numbering.
    pub uncounted: bool,
    /// The number the numbering restarts with at this bar, if it does.
    pub restart: Option<u32>,
}

/// Whether a bar holds more or less than its meter says (ADR-0066 precision AH14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarFullness {
    /// Longer than its meter, or with music past its end.
    More,
    /// Shorter than its meter.
    Less,
}

/// The properties of `bar`; `None` for a bar the document does not have. O(log m).
#[must_use]
pub fn bar_properties(doc: &Document, bar: BarId) -> Option<BarProperties> {
    let index = doc.bars().index_of(bar)?;
    let map = doc.meter_map();
    let restarts = map.numbering_restarts();
    Some(BarProperties {
        irregular: irregular_at(doc, index),
        uncounted: map.uncounted_bars().binary_search(&index).is_ok(),
        restart: restarts
            .binary_search_by_key(&index, |(bar, _)| *bar)
            .ok()
            .and_then(|i| restarts.get(i))
            .map(|(_, number)| *number),
    })
}

/// The irregular entry of the bar `index`, if any. O(log m): the list is sorted.
fn irregular_at(doc: &Document, index: BarIndex) -> Option<IrregularBar> {
    let bars = doc.meter_map().irregular_bars();
    bars.binary_search_by_key(&index, |(bar, _)| *bar)
        .ok()
        .and_then(|i| bars.get(i))
        .map(|(_, irregular)| *irregular)
}

/// Whether the bar `index` is a pickup, the end of a bar whose beginning is not there. O(log m).
pub(crate) fn is_pickup(doc: &Document, index: BarIndex) -> bool {
    irregular_at(doc, index).is_some_and(|i| i.kind == BarKind::AlignEnd)
}

/// The commands that give `bar` the properties `new`, only for what differs: none when it has them
/// already. An irregular bar that counts from its start and is as long as its meter is a regular one.
///
/// # Errors
/// [`DocumentError::UnknownBar`]; the meter's arithmetic (never for a valid document).
pub fn bar_properties_commands(
    doc: &Document,
    bar: BarId,
    new: BarProperties,
) -> Result<Vec<Command>, DocumentError> {
    let old = bar_properties(doc, bar).ok_or(DocumentError::UnknownBar(bar))?;
    let nominal = doc
        .meter_map()
        .meter_at(doc.bar_index(bar)?)?
        .nominal_length()?;
    let irregular = new
        .irregular
        .filter(|i| i.kind != BarKind::AlignStart || i.length != nominal);
    let mut commands = Vec::new();
    if irregular != old.irregular {
        commands.push(Command::ResizeBar { bar, irregular });
    }
    if new.uncounted != old.uncounted {
        commands.push(Command::SetUncounted {
            bar,
            uncounted: new.uncounted,
        });
    }
    if new.restart != old.restart {
        commands.push(Command::SetNumberingRestart {
            bar,
            number: new.restart,
        });
    }
    Ok(commands)
}

/// The length `text` says, a fraction of a whole note such as `1/4` or `5/8`, spaces allowed; `None`
/// for anything else, for zero, and for more than 2,040 units, the longest meter's (ADR-0018 §2).
/// O(characters).
#[must_use]
pub fn parse_length(text: &str) -> Option<Duration> {
    let (above, below) = text.split_once('/')?;
    // Digits alone: Rust's own parsing would accept "+3" too.
    let number = |part: &str| {
        let part = part.trim();
        part.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| part.parse::<u16>().ok())
            .flatten()
            .filter(|n| *n > 0)
    };
    let (above, below) = (number(above)?, number(below)?);
    if above > 2040 {
        return None;
    }
    Rational::new(i64::from(above), i64::from(below))
        .ok()
        .map(Duration::from_rational)
}

/// `length` as text, in the units of `meter` when they fit: a bar of 4/4 with a half note is `2/4`,
/// and one with an eighth `1/8`. O(1).
#[must_use]
pub fn length_text(length: Duration, meter: &Meter) -> String {
    let value = length.as_rational();
    let below = i64::from(meter.denominator());
    if below % value.denominator() == 0
        && let Some(above) = value.numerator().checked_mul(below / value.denominator())
    {
        return format!("{above}/{below}");
    }
    format!("{}/{}", value.numerator(), value.denominator())
}

/// Whether the bar `index` is fuller or shorter than its meter; `None` for a bar that is as it
/// should be, and for a free one, which has no measure to keep. O(voices).
#[must_use]
pub fn bar_fullness(doc: &Document, index: BarIndex) -> Option<BarFullness> {
    let irregular = irregular_at(doc, index);
    if irregular.is_some_and(|i| i.kind == BarKind::Free) {
        return None;
    }
    let nominal = doc
        .meter_map()
        .meter_at(index)
        .ok()?
        .nominal_length()
        .ok()?;
    let length = irregular.map_or(nominal, |i| i.length);
    let overfull = doc
        .instruments()
        .flat_map(crate::document::Instrument::voices)
        .any(|voice| {
            music_end(voice, voice.events_at(index), length).is_ok_and(|end| end > length)
        });
    match length.cmp(&nominal) {
        _ if overfull => Some(BarFullness::More),
        std::cmp::Ordering::Greater => Some(BarFullness::More),
        std::cmp::Ordering::Less => Some(BarFullness::Less),
        std::cmp::Ordering::Equal => None,
    }
}

/// Where the last of `events` (those of `voice` in a bar `length` long) ends, from the bar's start;
/// zero without events. Grace notes last nothing. O(grace notes at the end).
fn music_end(
    voice: &crate::document::Voice,
    events: &[PlacedEvent],
    length: Duration,
) -> Result<Duration, DocumentError> {
    let Some(last) = events.iter().rfind(|e| e.event().grace().is_none()) else {
        return Ok(Duration::ZERO);
    };
    Ok(last
        .offset()
        .checked_add(voice.metric_duration(last.event(), length)?)?)
}

/// Executes [`Command::ResizeBar`]: `SetIrregularBar` with the bars kept, then the rests of `bar`
/// made to fit its new length (see the module documentation).
///
/// # Errors
/// [`DocumentError::LengthInBarRepeat`] over a bar repeat or its source; those of
/// `SetIrregularBar`; [`DocumentError::NotWritable`] when no rests add up to what is missing.
pub(crate) fn resize_bar(
    tx: &mut Transaction<'_>,
    bar: BarId,
    irregular: Option<IrregularBar>,
) -> Result<(), CommandError> {
    let index = tx.document().bar_index(bar)?;
    let old = tx.document().meter_map().bar_length(index)?;
    let pickup = is_pickup(tx.document(), index);
    crate::meter_command::set_irregular_bar(tx, bar, irregular, MeterMode::KeepBars).map_err(
        |error| match error {
            // Named for what the user asked, as for a meter change.
            CommandError::Document(DocumentError::InsideBarRepeat(id)) => {
                DocumentError::LengthInBarRepeat(id).into()
            }
            other => other,
        },
    )?;
    let new = tx.document().meter_map().bar_length(index)?;
    // A pickup writes its silence in another way than the other bars: a new kind alone counts too.
    if new == old && pickup == is_pickup(tx.document(), index) {
        return Ok(());
    }
    let voices: Vec<VoiceId> = tx
        .document()
        .instruments()
        .flat_map(crate::document::Instrument::voices)
        .filter(|voice| !voice.events_at(index).is_empty())
        .map(crate::document::Voice::id)
        .collect();
    let shift = if pickup {
        grow_at_start(tx, &voices, (bar, index), (old, new))?
    } else {
        Duration::ZERO
    };
    // Where the old bar ends now, for the rests after the music that moved.
    let mut moved_end = old.checked_add(shift)?;
    // At most one of the two moves anything: the first needs music shorter than the new bar, the
    // second music longer than it.
    if is_pickup(tx.document(), index) {
        moved_end = shrink_at_start(tx, &voices, (bar, index), (moved_end, new))?;
    }
    for voice in voices {
        // A silent voice has not moved: its rests still end where the old bar did. Measured against
        // the moved end it would look like a voice that stopped early, and be left short.
        let (_, content) = tx
            .document()
            .voice(voice)
            .ok_or(DocumentError::UnknownVoice(voice))?;
        let silent = is_silent(content, content.events_at(index));
        let end = if silent { old } else { moved_end };
        fit_rests(tx, voice, (bar, index), (end, new))?;
    }
    Ok(())
}

/// Whether `events`, those of `voice` in one bar, are only whole-bar rests and plain rests.
/// O(events).
fn is_silent(voice: &crate::document::Voice, events: &[PlacedEvent]) -> bool {
    events.iter().all(|placed| {
        is_plain_rest(placed.event(), voice.home_staff()) || is_whole_bar_rest(placed.event())
    })
}

/// A voice and its events in the bar that changes, copied.
type VoiceEvents = (VoiceId, Vec<PlacedEvent>);

/// The voices of `voices` that have music in the bar at `index`, `old` long, with their events, and
/// where the longest of all the voices ends (`old` at least). A silent voice, a whole-bar rest or
/// plain rests, is left out: it gets the rests of an empty bar anyway ([`fit_rests`]).
///
/// # Complexity
/// O(events of the bar), copied because the edits that follow change the document.
fn voices_with_music(
    doc: &Document,
    voices: &[VoiceId],
    index: BarIndex,
    old: Duration,
) -> Result<(Vec<VoiceEvents>, Duration), DocumentError> {
    let mut end = old;
    let mut moving = Vec::new();
    for &voice in voices {
        let (_, content) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
        let events = content.events_at(index);
        end = end.max(music_end(content, events, old)?);
        if !is_silent(content, events) {
            moving.push((voice, events.to_vec()));
        }
    }
    Ok((moving, end))
}

/// Moves the music of a pickup, `old` long, to the end of the bar it has become, `new` long, with
/// rests before it, and answers by how much; the bar has its new length already. Every voice and
/// mark moves by the same amount: what the longest voice leaves free, so that a pickup that held too
/// much music (a whole bar made a pickup, and now normal again) is not pushed past the barline.
///
/// What stands on the barline stays there: a clef, a key, a tempo, and the end of a line that came
/// from the bar before.
///
/// # Complexity
/// O(events of the bar) edits, plus those of [`move_marks`].
fn grow_at_start(
    tx: &mut Transaction<'_>,
    voices: &[VoiceId],
    (bar, index): (BarId, BarIndex),
    (old, new): (Duration, Duration),
) -> Result<Duration, CommandError> {
    let (moving, end) = voices_with_music(tx.document(), voices, index, old)?;
    if end >= new || moving.is_empty() {
        return Ok(Duration::ZERO);
    }
    let shift = new.checked_sub(end)?;
    for (voice, events) in moving {
        // In order, so that grace notes at the same place stay in theirs.
        for placed in events {
            let offset = placed.offset().checked_add(shift)?;
            replace_event_at(tx, voice, bar, offset, placed.event().clone())?;
        }
        crate::step_input::fill_rests(tx, voice, bar, Duration::ZERO, shift)?;
    }
    move_marks(tx, &|_, point, kind| {
        let on_barline = point.offset == Duration::ZERO && kind != PointKind::Music;
        if point.bar != bar || on_barline {
            return Ok(None);
        }
        Ok(Some(ScorePoint::new(bar, point.offset.checked_add(shift)?)))
    })?;
    Ok(shift)
}

/// Takes away the silence a bar begins with, now that it is a pickup `new` long where it was `old`:
/// the opposite of [`grow_at_start`]. Answers where the bar's old end is now: `old` itself when
/// nothing moves.
///
/// Every voice and mark moves back by the same amount, so that no part slips against another: the
/// silence **common** to the voices with music, and no more than what the bar has too much of. A
/// voice that plays from the start therefore keeps everything in place, and only the rests at the
/// end go (`fit_rests`, as for any other bar).
///
/// A dynamic or the start of a line that stood on the silence goes to the start of the pickup. When
/// the marks would not all find a place there ([`marks_fit`]) nothing moves: no mark is ever lost,
/// and the + says that the bar holds too much.
///
/// # Complexity
/// O(events of the bar) edits, plus those of [`move_marks`].
fn shrink_at_start(
    tx: &mut Transaction<'_>,
    voices: &[VoiceId],
    (bar, index): (BarId, BarIndex),
    (old, new): (Duration, Duration),
) -> Result<Duration, CommandError> {
    let (moving, end) = voices_with_music(tx.document(), voices, index, old)?;
    if end <= new || moving.is_empty() {
        return Ok(old);
    }
    let mut shift = end.checked_sub(new)?;
    // For each voice, how many plain rests it begins with; what comes after them starts its music.
    let mut leading = Vec::with_capacity(moving.len());
    for (voice, events) in &moving {
        let (_, content) = tx
            .document()
            .voice(*voice)
            .ok_or(DocumentError::UnknownVoice(*voice))?;
        let home = content.home_staff();
        let rests = events
            .iter()
            .take_while(|placed| is_plain_rest(placed.event(), home))
            .count();
        // There is always one: a voice of rests alone is not among the moving ones.
        let music = events
            .get(rests)
            .map_or(Duration::ZERO, PlacedEvent::offset);
        shift = shift.min(music);
        leading.push((rests, music));
    }
    if shift.is_zero() || !marks_fit(tx.document(), bar, shift) {
        return Ok(old);
    }
    for ((voice, events), (rests, music)) in moving.into_iter().zip(leading) {
        // The rests that begin in the silence taken away go; the last of them may reach past it, and
        // `rest` is then where the silence that stays must be written again up to.
        let mut rest = Duration::ZERO;
        for (i, placed) in events.iter().enumerate() {
            if i < rests && placed.offset() < shift {
                tx.apply(Edit::Remove(ObjectRef::Event(placed.event().id())))?;
                rest = events
                    .get(i.saturating_add(1))
                    .map_or(music, PlacedEvent::offset);
                continue;
            }
            // In order, so that grace notes at the same place stay in theirs.
            let offset = placed.offset().checked_sub(shift)?;
            replace_event_at(tx, voice, bar, offset, placed.event().clone())?;
        }
        if rest > shift {
            let to = rest.checked_sub(shift)?;
            crate::step_input::fill_rests(tx, voice, bar, Duration::ZERO, to)?;
        }
    }
    move_marks(tx, &|_, point, _| {
        if point.bar != bar || point.offset.is_zero() {
            return Ok(None);
        }
        // What stood on the silence goes to the start.
        let offset = point.offset.max(shift).checked_sub(shift)?;
        Ok(Some(ScorePoint::new(bar, offset)))
    })?;
    Ok(end.checked_sub(shift)?)
}

/// Whether the marks of `bar` all keep a place of their own when its first `shift` goes and what
/// stood there moves to its start ([`shrink_at_start`]). They do not when:
/// - a clef, a key, a tempo or a pass rule would end up on the barline, where another may be in force
///   already, and where the first bar of the score allows none (`Edit::Insert`);
/// - a hairpin, an ottava line, a pass rule or a gradual tempo would have no length left;
/// - two dynamics of the same scope would be at one point.
///
/// # Complexity
/// O(marks of the score), plus O(d²) for the d dynamics on the silence of one instrument (one or
/// two).
fn marks_fit(doc: &Document, bar: BarId, shift: Duration) -> bool {
    // Whether a point is moved to the bar's start, or is there already.
    let at_start = |point: ScorePoint| point.bar == bar && point.offset <= shift;
    // The same, for what stands after the barline now and would be on it.
    let onto_barline = |point: ScorePoint| at_start(point) && !point.offset.is_zero();
    let collapses = |start: ScorePoint, end: ScorePoint| at_start(start) && at_start(end);
    let instruments_fit = doc.instruments().all(|instrument| {
        let on_silence: Vec<_> = instrument
            .dynamics()
            .iter()
            .filter(|d| at_start(d.at()))
            .map(|d| d.placement().scope)
            .collect();
        let twice = on_silence
            .iter()
            .enumerate()
            .any(|(i, scope)| on_silence.iter().take(i).any(|other| other == scope));
        !twice
            && !instrument
                .hairpins()
                .iter()
                .any(|h| collapses(h.start(), h.end()))
            && !instrument
                .ottavas()
                .iter()
                .any(|o| collapses(o.start(), o.end()))
            && !instrument
                .pass_rules()
                .iter()
                .any(|r| onto_barline(r.start()) || collapses(r.start(), r.end()))
            && !instrument
                .key_overrides()
                .as_slice()
                .iter()
                .any(|m| onto_barline(m.point()))
            && !instrument
                .staves()
                .iter()
                .flat_map(|staff| staff.clef_changes().as_slice())
                .any(|m| onto_barline(m.point()))
    });
    instruments_fit
        && !doc
            .key_changes()
            .as_slice()
            .iter()
            .any(|m| onto_barline(m.point()))
        && !doc.tempo_marks().as_slice().iter().any(|m| {
            onto_barline(m.point())
                || matches!(m.value().change(), Some(TempoMarkChange::Gradual(g))
                    if collapses(m.point(), g.end))
        })
}

/// Makes the rests of `voice` in one bar fit its length, `new` where it was `old`. A voice that ended
/// before the bar did, and still fits, is left as it is: its emptiness is what the user wrote.
///
/// # Complexity
/// O(events of the voice in the bar) edits at most.
fn fit_rests(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    (bar, index): (BarId, BarIndex),
    (old, new): (Duration, Duration),
) -> Result<(), CommandError> {
    let pickup = is_pickup(tx.document(), index);
    // What there is: each event with whether it is a plain rest, and where it ends.
    let (events, end) = {
        let (_, content) = tx
            .document()
            .voice(voice)
            .ok_or(DocumentError::UnknownVoice(voice))?;
        let placed = content.events_at(index);
        let mut events: Vec<(EventId, bool, Duration, Duration)> = Vec::with_capacity(placed.len());
        for one in placed {
            let event = one.event();
            // A whole-bar rest is as long as the bar, whatever that is; in a pickup it becomes rests
            // of the pickup's length, unless it says something of its own (a fermata).
            let whole = is_whole_bar_rest(event);
            if whole && !(pickup && is_plain_rest(event, content.home_staff())) {
                return Ok(());
            }
            let length = if event.grace().is_some() {
                Duration::ZERO
            } else {
                content.metric_duration(event, old)?
            };
            events.push((
                event.id(),
                is_plain_rest(event, content.home_staff()),
                one.offset(),
                one.offset().checked_add(length)?,
            ));
        }
        (events, music_end(content, placed, old)?)
    };
    if end < old && end <= new {
        return Ok(());
    }
    // Rests alone become those of an empty bar.
    if events.iter().all(|(_, plain, ..)| *plain) {
        for (id, ..) in &events {
            tx.apply(Edit::Remove(ObjectRef::Event(*id)))?;
        }
        return crate::step_input::fill_rests(tx, voice, bar, Duration::ZERO, new);
    }
    if end < new {
        return crate::step_input::fill_rests(tx, voice, bar, end, new);
    }
    // The rests at the end that no longer fit, the last first; the one across the new end is
    // written again up to it.
    let mut from = None;
    for (id, plain, start, stop) in events.into_iter().rev() {
        if !plain || stop <= new {
            break;
        }
        tx.apply(Edit::Remove(ObjectRef::Event(id)))?;
        from = Some(start);
    }
    match from {
        Some(from) => crate::step_input::fill_rests(tx, voice, bar, from, new),
        None => Ok(()),
    }
}
