// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules of a valid document that need the whole document to check (ADR-0024 §1, §2, §4, §5,
//! §7; SCALETTA F1.09b and F1.09c).
//!
//! # Which rules live here, and which elsewhere
//! The builder (and later the commands of F1.11) checks every rule it can see **locally** before
//! creating anything: the bar, voice, staff and tuplet exist and belong together, offsets are not
//! negative, tuplets nest at most four deep, a whole-bar rest or a grace chord is not in a tuplet,
//! a slur's ends exist. What needs more than one object is checked here, once, by
//! [`Document::validate`]:
//!
//! 1. **No overlap within a voice and bar** (ADR-0024 §1): each event of a chunk starts at or
//!    after the end of the previous one. Gaps are fine. The check is per bar, not across bars,
//!    because an **overfull** bar (ADR-0022 §4) is valid: its last events reach past the barline
//!    into the time of the next bar, and the score shows it as an error for the user to fix.
//! 2. **A whole-bar rest is alone** in its voice and bar (ADR-0024 §2).
//!    Grace chords last zero (ADR-0024 §5), so they never make a later event overlap.
//! 3. **Ties** (ADR-0024 §4): the target notehead exists, belongs to the same instrument, sounds
//!    at the same pitch, and comes strictly after the starting notehead in **score order**
//!    (position, then slot, then place in the chunk: see `crate::document`).
//! 4. **Grace chords have their main event** (ADR-0024 §5): a `Before` grace sits at the offset
//!    of a main (non-grace) event of the same voice and bar; an `After` grace sits exactly where
//!    the previous main event of its chunk ends. Several graces in a row share one main event.
//! 5. **Slurs** (ADR-0024 §7): both ends exist, belong to the slur's instrument, and the end
//!    comes strictly after the start in score order.
//! 6. **Hairpins** (ADR-0024 §8): each ends strictly after it starts, and two hairpins of the
//!    same scope of one instrument never overlap (the end is exclusive, so touching is fine). A
//!    hairpin of the whole instrument and one of a single voice may overlap: which one a voice
//!    follows is a playback rule (F1.13), like for dynamics.
//!
//!    **6b. Ottava lines** (ADR-0024 §14, F2.19c2a): each ends strictly after it starts, and two
//!    lines of one **staff** never overlap (again touching is fine). Lines of different staves of
//!    the same instrument are independent: a piano's two hands each have their own.
//! 7. **Tempo marks** (ADR-0024 §11): a gradual change ends strictly after it starts, and no
//!    other tempo change starts strictly inside it, both in score order (`crate::tempo_mark`).
//! 8. **Repeats** (ADR-0025 §2): sections do not nest or overlap; an end repeat without a start
//!    goes back to the start of the score, so only the first end of the score may lack one, apart
//!    from the further ends of the voltas of one section.
//! 9. **Voltas** (ADR-0025 §3): groups of at least two, consecutive, with ascending disjoint
//!    passes that are exactly `1..=n`; every volta but the last ends with an end repeat of its
//!    section whose `times` is 2 or n; no start repeat inside a group.
//! 10. **Markers and jumps** (ADR-0025 §4): targets of the right kind, the "until" marker between
//!     the target and the jump, `OnPass(n)` only inside a repeated section with at most n plays
//!     (`crate::jump`).
//! 11. **Bar repeats and pass rules** (ADR-0025 §6–§7): see `crate::bar_repeat`.
//! 12. **The DAW move's data** (ADR-0028 §1, §5): every entry of an instrument's pass-offset
//!     table names a notehead of that instrument (the editor removes the entries of deleted notes,
//!     ADR-0028 T5), and every tolerance override names an existing track with a positive
//!     threshold.
//! 13. **The meter map ends with the bars** (ADR-0029 S10): no meter change, irregular bar, beat
//!     grouping, uncounted bar or numbering restart at a bar index the document does not have
//!     (the initial meter at index 0 excepted).
//! 14. **Instrument groups** (ADR-0058): each group's tracks exist and its first track does not
//!     come after its last; two brackets never share a track; every sub-bracket lies inside a
//!     bracket, and two sub-brackets never share a track (`crate::group`).
//! 15. **Forced breaks** (ADR-0059): each break stands on a bar of the document that is not the
//!     first, and no bar has two breaks (`crate::breaks`).
//! 16. **Spacing factors** (ADR-0060): each bar with a factor is a bar of the document
//!     (`crate::spacing`).
//! 17. **Forced stem directions** (ADR-0067): each chord with a choice is an event of the document
//!     and a chord, not a rest (`crate::stem`). The editor clears the choice of every event a
//!     command removes or turns into a rest, so a command never leaves one dangling.
//!
//! `DocumentBuilder::build` calls it, so no invalid document can exist (owner's decision of
//! 2026-11-02); the loader of saved documents (`Document::from_parts`, ADR-0029 S4) replays the
//! saved data through the builder and gets it for free.

use std::error::Error;
use std::fmt;
use std::hash::BuildHasherDefault;

use orchestra_core_time::{BarIndex, Duration};

use crate::document::{Document, DocumentError, Instrument, Voice, is_whole_bar_rest};
use crate::dynamic::DynamicScope;
use crate::event::{EventBody, Note, PlacedEvent, Tie};
use crate::id::{
    BarId, BarRepeatId, EventId, GroupId, HairpinId, IdMap, InstrumentId, JumpId, NoteId, OttavaId,
    PassRuleId, RepeatId, SlurId, StaffId, TempoMarkId, TrackId, VoiceId, VoltaId,
};
use crate::marking::GraceAttach;
use crate::marks::point_key;

/// The first rule of a valid document that a document breaks (see the module documentation).
///
/// The `Display` texts are English and meant for developers; the interface maps each variant to a
/// Fluent key, like every other user-visible text (CLAUDE.md §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Violation {
    /// This event starts before the previous event of its voice and bar has ended.
    Overlap(EventId),
    /// This whole-bar rest shares its voice and bar with other events.
    WholeBarRestNotAlone(EventId),
    /// This notehead is tied to a notehead of another instrument.
    TieToAnotherInstrument(NoteId),
    /// This notehead is tied to a notehead that does not sound the same.
    TieToAnotherPitch(NoteId),
    /// This notehead is tied to a notehead that does not start later.
    TieNotForward(NoteId),
    /// This notehead is tied to a notehead the document does not have.
    TieTargetMissing(NoteId),
    /// This `Before` grace chord has no main event at its offset in its voice and bar.
    BeforeGraceWithoutEvent(EventId),
    /// This `After` grace chord is not where the previous main event of its voice and bar ends.
    AfterGraceWithoutEvent(EventId),
    /// One end of this slur is an event the document does not have.
    SlurEndMissing(SlurId),
    /// One end of this slur belongs to another instrument than the slur.
    SlurToAnotherInstrument(SlurId),
    /// The end of this slur does not come after its start in score order.
    SlurNotForward(SlurId),
    /// The end of this hairpin does not come after its start in score order.
    HairpinNotForward(HairpinId),
    /// This hairpin starts before the previous hairpin of the same scope has ended.
    HairpinOverlap(HairpinId),
    /// The end of this ottava line does not come after its start in score order.
    OttavaNotForward(OttavaId),
    /// This ottava line starts before the previous line of the same staff has ended.
    OttavaOverlap(OttavaId),
    /// The end of this gradual tempo change does not come after its start in score order.
    GradualTempoNotForward(TempoMarkId),
    /// This tempo change starts strictly inside a gradual tempo change.
    TempoChangeInsideGradual(TempoMarkId),
    /// This repeat barline nests in or overlaps another repeated section.
    RepeatsOverlap(RepeatId),
    /// This end repeat's number of plays contradicts the voltas of its section.
    RepeatTimesMismatch(RepeatId),
    /// This volta starts before the previous one has ended.
    VoltaOverlap(VoltaId),
    /// This volta does not directly follow the previous volta of its group with higher passes, or
    /// it starts a group without pass 1.
    VoltaOrder(VoltaId),
    /// The passes of the group starting at this volta are not exactly `1..=n`.
    VoltaPassesIncomplete(VoltaId),
    /// This volta lacks the end repeat it needs (every volta but the last of a group has one), or
    /// is a group of its own.
    VoltaWithoutRepeat(VoltaId),
    /// A marker of this jump has the wrong kind, or `then` is missing or extra.
    JumpTargetKind(JumpId),
    /// The "until" marker of this jump is not between its target and the jump.
    JumpUntilOutOfRange(JumpId),
    /// This jump's `OnPass(n)` is outside a repeated section or beyond its plays.
    JumpPassOutOfRange(JumpId),
    /// This bar repeat has fewer bars before it than its span.
    BarRepeatNoSource(BarRepeatId),
    /// This bar repeat overlaps another one on the same staff.
    BarRepeatOverlap(BarRepeatId),
    /// The bars of this bar repeat hold events drawn on its staff.
    BarRepeatNotEmpty(BarRepeatId),
    /// A form marking lies between the source and the end of this bar repeat.
    BarRepeatAcrossForm(BarRepeatId),
    /// This pass rule is not inside one repeated section.
    PassRuleOutsideRepeat(PassRuleId),
    /// The passes of this pass rule go beyond the plays of its section.
    PassRulePasses(PassRuleId),
    /// This pass rule starts before the previous rule of its scope has ended.
    PassRuleOverlap(PassRuleId),
    /// A pass-specific offset names this notehead, which the instrument does not have.
    PassOffsetWithoutNote(NoteId),
    /// A tolerance override names this track, which the document does not have, or is not
    /// strictly positive.
    ToleranceOverride(TrackId),
    /// The meter map has an entry (a meter change, an irregular bar, a beat grouping, an uncounted
    /// bar or a numbering restart) at this bar index, which is not a bar of the document (rule 13).
    MeterChangePastLastBar(u32),
    /// The first track of this instrument group comes after its last track (rule 14).
    GroupTracksReversed(GroupId),
    /// This instrument group shares a track with another group of its level: two brackets, or two
    /// sub-brackets (rule 14). Named is the lower of the two in the score.
    GroupOverlap(GroupId),
    /// This sub-bracket does not lie inside a bracket (rule 14).
    SubBracketOutside(GroupId),
    /// A forced break stands on the first bar of the score, where a system starts anyway (rule
    /// 15).
    BreakOnFirstBar(BarId),
    /// This bar has two forced breaks; a page break already implies the system break (rule 15).
    TwoBreaksOnBar(BarId),
    /// A spacing value (the density, the contrast, the padding or a bar's factor) is outside its
    /// range (ADR-0060 S1). Refused when the value is built, so no document can hold one.
    SpacingOutOfRange,
    /// A stem direction is forced on this event, which is a rest: only a chord has a stem (rule 17,
    /// ADR-0067).
    StemOnRest(EventId),
}

impl fmt::Display for Violation {
    /// Writes a short English description of the violation, for developers.
    #[expect(
        clippy::too_many_lines,
        reason = "one short arm per violation: splitting the match would only scatter it"
    )]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overlap(id) => write!(
                f,
                "event {} starts before the previous event of its voice ends",
                id.get()
            ),
            Self::WholeBarRestNotAlone(id) => write!(
                f,
                "whole-bar rest {} is not alone in its voice and bar",
                id.get()
            ),
            Self::TieToAnotherInstrument(id) => {
                write!(f, "notehead {} is tied to another instrument", id.get())
            }
            Self::TieToAnotherPitch(id) => {
                write!(f, "notehead {} is tied to a different pitch", id.get())
            }
            Self::TieNotForward(id) => write!(
                f,
                "notehead {} is tied to a notehead that does not start later",
                id.get()
            ),
            Self::TieTargetMissing(id) => write!(
                f,
                "notehead {} is tied to a notehead that does not exist",
                id.get()
            ),
            Self::BeforeGraceWithoutEvent(id) => write!(
                f,
                "grace chord {} has no main event at its offset",
                id.get()
            ),
            Self::AfterGraceWithoutEvent(id) => write!(
                f,
                "grace chord {} is not where the previous event of its voice ends",
                id.get()
            ),
            Self::SlurEndMissing(id) => {
                write!(f, "slur {} has an end that does not exist", id.get())
            }
            Self::SlurToAnotherInstrument(id) => {
                write!(f, "slur {} has an end in another instrument", id.get())
            }
            Self::SlurNotForward(id) => write!(
                f,
                "slur {} does not end after it starts in score order",
                id.get()
            ),
            Self::HairpinNotForward(id) => write!(
                f,
                "hairpin {} does not end after it starts in score order",
                id.get()
            ),
            Self::HairpinOverlap(id) => write!(
                f,
                "hairpin {} starts before the previous hairpin of its scope ends",
                id.get()
            ),
            Self::OttavaNotForward(id) => write!(
                f,
                "ottava line {} does not end after it starts in score order",
                id.get()
            ),
            Self::OttavaOverlap(id) => write!(
                f,
                "ottava line {} starts before the previous line of its staff ends",
                id.get()
            ),
            Self::GradualTempoNotForward(id) => write!(
                f,
                "gradual tempo change {} does not end after it starts in score order",
                id.get()
            ),
            Self::TempoChangeInsideGradual(id) => write!(
                f,
                "tempo change {} starts inside a gradual tempo change",
                id.get()
            ),
            Self::RepeatsOverlap(id) => write!(
                f,
                "repeat barline {} nests in or overlaps another repeated section",
                id.get()
            ),
            Self::RepeatTimesMismatch(id) => write!(
                f,
                "end repeat {} has a number of plays that contradicts its voltas",
                id.get()
            ),
            Self::VoltaOverlap(id) => {
                write!(f, "volta {} starts before the previous one ends", id.get())
            }
            Self::VoltaOrder(id) => write!(
                f,
                "volta {} does not follow the previous volta of its group with higher passes",
                id.get()
            ),
            Self::VoltaPassesIncomplete(id) => write!(
                f,
                "the voltas from {} do not cover the passes 1 to n exactly",
                id.get()
            ),
            Self::VoltaWithoutRepeat(id) => write!(
                f,
                "volta {} lacks its end repeat or has no other volta",
                id.get()
            ),
            Self::JumpTargetKind(id) => {
                write!(f, "jump {} points at a marker of the wrong kind", id.get())
            }
            Self::JumpUntilOutOfRange(id) => write!(
                f,
                "the until marker of jump {} is not between its target and the jump",
                id.get()
            ),
            Self::JumpPassOutOfRange(id) => write!(
                f,
                "jump {} fires on a pass its section does not have",
                id.get()
            ),
            Self::BarRepeatNoSource(id) => {
                write!(f, "bar repeat {} has no bars to repeat before it", id.get())
            }
            Self::BarRepeatOverlap(id) => write!(
                f,
                "bar repeat {} overlaps another one on its staff",
                id.get()
            ),
            Self::BarRepeatNotEmpty(id) => write!(
                f,
                "the bars of bar repeat {} hold events on its staff",
                id.get()
            ),
            Self::BarRepeatAcrossForm(id) => write!(
                f,
                "a form marking lies inside bar repeat {} and its source",
                id.get()
            ),
            Self::PassRuleOutsideRepeat(id) => write!(
                f,
                "pass rule {} is not inside one repeated section",
                id.get()
            ),
            Self::PassRulePasses(id) => write!(
                f,
                "pass rule {} names passes its section does not have",
                id.get()
            ),
            Self::PassRuleOverlap(id) => write!(
                f,
                "pass rule {} starts before the previous rule of its scope ends",
                id.get()
            ),
            Self::PassOffsetWithoutNote(id) => write!(
                f,
                "a pass-specific offset names notehead {}, which its instrument does not have",
                id.get()
            ),
            Self::ToleranceOverride(id) => write!(
                f,
                "the tolerance override of track {} names no track or is not positive",
                id.get()
            ),
            Self::MeterChangePastLastBar(index) => write!(
                f,
                "the meter map has an entry at bar index {index}, past the last bar"
            ),
            Self::GroupTracksReversed(id) => write!(
                f,
                "the first track of group {} comes after its last track",
                id.get()
            ),
            Self::GroupOverlap(id) => write!(
                f,
                "group {} shares a track with another group of its level",
                id.get()
            ),
            Self::SubBracketOutside(id) => {
                write!(f, "sub-bracket {} does not lie inside a bracket", id.get())
            }
            Self::BreakOnFirstBar(bar) => write!(
                f,
                "a forced break stands on bar {}, the first of the score",
                bar.get()
            ),
            Self::TwoBreaksOnBar(bar) => {
                write!(f, "bar {} has two forced breaks", bar.get())
            }
            Self::SpacingOutOfRange => write!(f, "a spacing value is outside its range"),
            Self::StemOnRest(event) => write!(
                f,
                "a stem direction is forced on event {}, which is a rest",
                event.get()
            ),
        }
    }
}

impl Error for Violation {}

impl Document {
    /// Checks the rules of a valid document that need the whole document (see the module
    /// documentation of `validate`). `DocumentBuilder::build` calls it.
    ///
    /// # Complexity
    /// O(n log m) for n events and m meter changes: every event is visited once, and every tie and
    /// every slur costs two event lookups and two bar starts. Hairpins cost O(h · s) for h
    /// hairpins and s scopes in use in their instrument (one or a few), ottava lines O(o · s) for o
    /// lines and s staves of their instrument, tempo marks O(t log m). It allocates one small map
    /// from voices to instruments (a few hundred entries at most), sized up front, and, if there
    /// are hairpins or ottava lines, one list of their scopes or staves, reused by every
    /// instrument.
    ///
    /// # Errors
    /// [`DocumentError::Invalid`] with the first violation found, in score order of tracks, voices
    /// and bars; the arithmetic and meter map errors of the durations (absurd meters only).
    pub fn validate(&self) -> Result<(), DocumentError> {
        // Which instrument owns each voice: the tie rule compares the two ends' instruments.
        // Sized up front, so that building it is one allocation however many voices there are.
        let voices = self.instruments().map(|i| i.voices().len()).sum();
        let mut owner: IdMap<VoiceId, InstrumentId> =
            IdMap::with_capacity_and_hasher(voices, BuildHasherDefault::default());
        for instrument in self.instruments() {
            for voice in instrument.voices() {
                owner.insert(voice.id(), instrument.id());
            }
        }

        // Rule 6: the end of the last hairpin seen in each scope, reused by every instrument.
        let mut hairpin_ends: Vec<(DynamicScope, (u32, Duration))> = Vec::new();
        // Rule 6b: the same for ottava lines, keyed by staff.
        let mut ottava_ends: Vec<(StaffId, (u32, Duration))> = Vec::new();

        for instrument in self.instruments() {
            for voice in instrument.voices() {
                for (index, _) in self.bars().ids().iter().enumerate() {
                    let index = BarIndex::new(
                        u32::try_from(index).map_err(|_| DocumentError::TooManyBars)?,
                    );
                    self.check_chunk(&owner, instrument.id(), voice, index)?;
                }
            }
            // Rule 5, for every slur of the instrument.
            for slur in instrument.slurs() {
                self.check_slur(&owner, instrument, slur.id(), slur.start(), slur.end())?;
            }
            // Rule 6, for every hairpin of the instrument.
            self.check_hairpins(instrument, &mut hairpin_ends)?;
            // Rule 6b, for every ottava line of the instrument.
            self.check_ottavas(instrument, &mut ottava_ends)?;
        }
        // Rules 8 and 9 (the form) come before the rules that look sections up.
        self.check_form()?;
        // Rule 10: markers and jumps.
        self.check_jumps()?;
        // Rule 11: bar repeats and pass rules, per instrument.
        for instrument in self.instruments() {
            self.check_bar_repeats_and_pass_rules(instrument)?;
        }
        // Rule 12: the DAW move's data.
        self.check_daw_data(&owner)?;
        // Rule 13: nothing in the meter map past the last bar.
        self.check_meter_map_extent()?;
        // Rule 14: the instrument groups.
        self.check_groups()?;
        // Rule 15: the forced breaks.
        self.check_breaks()?;
        // Rule 16: the bars' spacing factors stand on bars of the document.
        self.check_bar_spacing()?;
        // Rule 17: the forced stem directions stand on chords of the document.
        self.check_stems()?;
        // Rule 7: the walk that derives the tempo map checks the rules of the marks. The map
        // itself is not rebuilt (the builder derived it when each mark was added), so nothing is
        // allocated.
        self.walk_tempo_marks(|_, _| {})?;
        Ok(())
    }

    /// Checks rule 13 (ADR-0029 S10, owner's approval of 2026-11-06): every entry of the meter map
    /// is at the index of a bar of the document. The meter map itself covers infinitely many bars
    /// (ADR-0018), so an entry past the last bar would be invisible, unreachable data that a file
    /// could carry and a command could never touch. The initial meter (index 0) is exempt: the map
    /// always has it, even for a document without bars.
    ///
    /// O(entries) on the meter map's sorted lists (only the last entry of each needs looking at,
    /// but the lists are short and the full scan is clearer); no allocation.
    fn check_meter_map_extent(&self) -> Result<(), DocumentError> {
        let bars = u32::try_from(self.bars().len()).map_err(|_| DocumentError::TooManyBars)?;
        let map = self.meter_map();
        let indices = map
            .meter_changes()
            .iter()
            .map(|(b, _)| *b)
            .filter(|b| b.get() != 0)
            .chain(map.irregular_bars().iter().map(|(b, _)| *b))
            .chain(map.bar_groupings().iter().map(|(b, _)| *b))
            .chain(map.uncounted_bars().iter().copied())
            .chain(map.numbering_restarts().iter().map(|(b, _)| *b));
        for index in indices {
            if index.get() >= bars {
                return Err(DocumentError::Invalid(Violation::MeterChangePastLastBar(
                    index.get(),
                )));
            }
        }
        Ok(())
    }

    /// Checks rule 14 (ADR-0058): the instrument groups are well formed (see `crate::group`).
    ///
    /// # How
    /// Each group becomes a span of track positions (first, last); the brackets and the
    /// sub-brackets are sorted by their first position, so that "no two share a track" is a check
    /// of neighbours (a span must start after the previous one ends), and the bracket around a
    /// sub-bracket is found by a binary search: the last bracket starting at or before it, which
    /// must also end at or after it. A sub-bracket that only touches a bracket's edge from outside
    /// therefore fails, as it should.
    ///
    /// # Complexity
    /// O(t) to map the t tracks to their positions, O(g log g) for the g groups (a handful; at most
    /// two per track by these very rules). Allocates the map and two small vectors, and nothing at
    /// all for a document without groups, the common case.
    ///
    /// # Errors
    /// [`DocumentError::UnknownTrack`] for a group naming a track the document does not have (the
    /// edits refuse it, but a hand-written file goes through here too), else
    /// [`DocumentError::Invalid`] with [`Violation::GroupTracksReversed`],
    /// [`Violation::GroupOverlap`] or [`Violation::SubBracketOutside`].
    pub(crate) fn check_groups(&self) -> Result<(), DocumentError> {
        if self.groups().is_empty() {
            return Ok(());
        }
        let mut position: IdMap<TrackId, usize> =
            IdMap::with_capacity_and_hasher(self.tracks().len(), BuildHasherDefault::default());
        for (at, track) in self.tracks().iter().enumerate() {
            position.insert(track.id(), at);
        }
        let find = |track: TrackId| {
            position
                .get(&track)
                .copied()
                .ok_or(DocumentError::UnknownTrack(track))
        };
        // (first position, last position, ID), one list per level.
        let mut brackets: Vec<(usize, usize, GroupId)> = Vec::new();
        let mut subs: Vec<(usize, usize, GroupId)> = Vec::new();
        for group in self.groups() {
            let (first, last) = (find(group.first())?, find(group.last())?);
            if first > last {
                return Err(DocumentError::Invalid(Violation::GroupTracksReversed(
                    group.id(),
                )));
            }
            let level = if group.kind().is_bracket() {
                &mut brackets
            } else {
                &mut subs
            };
            level.push((first, last, group.id()));
        }
        brackets.sort_unstable();
        subs.sort_unstable();
        for level in [&brackets, &subs] {
            for pair in level.windows(2) {
                if let [before, after] = pair
                    && after.0 <= before.1
                {
                    return Err(DocumentError::Invalid(Violation::GroupOverlap(after.2)));
                }
            }
        }
        for &(first, last, id) in &subs {
            // The brackets are disjoint and sorted, so only the last one starting at or before
            // the sub-bracket can contain it.
            let candidates = brackets.partition_point(|b| b.0 <= first);
            let inside = candidates
                .checked_sub(1)
                .and_then(|i| brackets.get(i))
                .is_some_and(|b| b.1 >= last);
            if !inside {
                return Err(DocumentError::Invalid(Violation::SubBracketOutside(id)));
            }
        }
        Ok(())
    }

    /// Checks rule 12: every pass-offset entry names a notehead of its own instrument, and every
    /// tolerance override an existing track with a positive threshold (the project value is
    /// checked too, for a file loaded in F1.15). O(entries × (1 + voices)) for the note lookups,
    /// O(overrides × tracks); no allocation.
    fn check_daw_data(&self, owner: &IdMap<VoiceId, InstrumentId>) -> Result<(), DocumentError> {
        for instrument in self.instruments() {
            for entry in instrument.pass_offsets().entries() {
                let mine = self
                    .note(entry.note)
                    .is_some_and(|(event, _)| owner.get(&event.voice()) == Some(&instrument.id()));
                if !mine {
                    return Err(DocumentError::Invalid(Violation::PassOffsetWithoutNote(
                        entry.note,
                    )));
                }
            }
        }
        self.tolerance().project().check()?;
        for &(track, tolerance) in self.tolerance().per_track() {
            if self.track(track).is_none() || tolerance.check().is_err() {
                return Err(DocumentError::Invalid(Violation::ToleranceOverride(track)));
            }
        }
        Ok(())
    }

    /// Checks rules 1, 2 and 4 on the chunk of `voice` for the bar at `index`, and rule 3 for every
    /// tie that starts in it. O(k) for k events in the chunk, plus two event lookups per tie.
    pub(crate) fn check_chunk(
        &self,
        owner: &impl Owner,
        instrument: InstrumentId,
        voice: &Voice,
        index: BarIndex,
    ) -> Result<(), DocumentError> {
        let events = voice.events_at(index);
        // Rules 1, 2 and 4, inside one chunk, in one pass: the duration each event needs for rule
        // 1 is the one rule 4 needs, so it is computed once.
        let mut end_of_previous: Option<Duration> = None;
        let mut graces = GraceCheck::default();
        for placed in events {
            let event = placed.event();
            let bar_length = if is_whole_bar_rest(event) {
                if events.len() > 1 {
                    return Err(DocumentError::Invalid(Violation::WholeBarRestNotAlone(
                        event.id(),
                    )));
                }
                self.meter_map().bar_length(index)?
            } else {
                Duration::ZERO
            };
            if end_of_previous.is_some_and(|end| placed.offset() < end) {
                return Err(DocumentError::Invalid(Violation::Overlap(event.id())));
            }
            let duration = voice.metric_duration(event, bar_length)?;
            let end = placed.offset().checked_add(duration)?;
            end_of_previous = Some(end);
            graces.step(placed, end)?;

            // Rule 3, for every tie that starts in this event.
            if let EventBody::Chord(chord) = event.body() {
                for note in chord.notes() {
                    if let Tie::To(target) = note.tie() {
                        self.check_tie(owner, instrument, event.id(), note, target)?;
                    }
                }
            }
        }
        graces.finish()
    }

    /// Checks the hairpins of one instrument (rule 6). `ends` is scratch space, emptied first.
    ///
    /// # How one pass suffices
    /// The hairpins are sorted by start. Within one scope, they do not overlap exactly when each
    /// starts at or after the end of the previous one of that scope; and since the previous one
    /// then ended before this one starts, this one's end is the latest so far. So one end per
    /// scope is all that needs remembering. O(h · s) for h hairpins and s scopes (the scopes are
    /// few, so a linear search beats a map), plus two O(1) bar lookups per hairpin.
    fn check_hairpins(
        &self,
        instrument: &Instrument,
        ends: &mut Vec<(DynamicScope, (u32, Duration))>,
    ) -> Result<(), DocumentError> {
        ends.clear();
        for hairpin in instrument.hairpins() {
            let start = point_key(self.bars(), hairpin.start());
            let end = point_key(self.bars(), hairpin.end());
            if end <= start {
                return Err(DocumentError::Invalid(Violation::HairpinNotForward(
                    hairpin.id(),
                )));
            }
            let scope = hairpin.placement().scope;
            match ends.iter_mut().find(|(s, _)| *s == scope) {
                Some((_, previous)) if start < *previous => {
                    return Err(DocumentError::Invalid(Violation::HairpinOverlap(
                        hairpin.id(),
                    )));
                }
                Some((_, previous)) => *previous = end,
                None => ends.push((scope, end)),
            }
        }
        Ok(())
    }

    /// Checks the ottava lines of one instrument (rule 6b). `ends` is scratch space, emptied first.
    ///
    /// The same one pass as [`check_hairpins`](Self::check_hairpins), with the staff in place of
    /// the scope: the lines are sorted by start, so within one staff they do not overlap exactly
    /// when each starts at or after the end of the previous one of that staff. O(n · s) for n
    /// lines and s staves of the instrument (at most 16, usually one or two), plus two O(1) bar
    /// lookups per line; no allocation once `ends` has room for the staves.
    fn check_ottavas(
        &self,
        instrument: &Instrument,
        ends: &mut Vec<(StaffId, (u32, Duration))>,
    ) -> Result<(), DocumentError> {
        ends.clear();
        for ottava in instrument.ottavas() {
            let start = point_key(self.bars(), ottava.start());
            let end = point_key(self.bars(), ottava.end());
            if end <= start {
                return Err(DocumentError::Invalid(Violation::OttavaNotForward(
                    ottava.id(),
                )));
            }
            match ends.iter_mut().find(|(s, _)| *s == ottava.staff()) {
                Some((_, previous)) if start < *previous => {
                    return Err(DocumentError::Invalid(Violation::OttavaOverlap(
                        ottava.id(),
                    )));
                }
                Some((_, previous)) => *previous = end,
                None => ends.push((ottava.staff(), end)),
            }
        }
        Ok(())
    }

    /// Checks one slur (rule 5). Two event lookups + [`Document::comes_before`].
    fn check_slur(
        &self,
        owner: &impl Owner,
        instrument: &Instrument,
        slur: SlurId,
        start: EventId,
        end: EventId,
    ) -> Result<(), DocumentError> {
        for event in [start, end] {
            let found = self
                .event(event)
                .ok_or(DocumentError::Invalid(Violation::SlurEndMissing(slur)))?;
            if owner.instrument_of(found.voice()) != Some(instrument.id()) {
                return Err(DocumentError::Invalid(Violation::SlurToAnotherInstrument(
                    slur,
                )));
            }
        }
        if !self.comes_before(start, end)? {
            return Err(DocumentError::Invalid(Violation::SlurNotForward(slur)));
        }
        Ok(())
    }

    /// Checks one tie (rule 3). O(event lookup) twice + [`Document::comes_before`].
    fn check_tie(
        &self,
        owner: &impl Owner,
        instrument: InstrumentId,
        event: EventId,
        note: &Note,
        target: NoteId,
    ) -> Result<(), DocumentError> {
        let Some((target_event, target_note)) = self.note(target) else {
            return Err(DocumentError::Invalid(Violation::TieTargetMissing(
                note.id(),
            )));
        };
        // The index must agree with what the chunk holds: a target found by `note` always has an
        // owner, so a missing one is reported as another instrument rather than a panic.
        if owner.instrument_of(target_event.voice()) != Some(instrument) {
            return Err(DocumentError::Invalid(Violation::TieToAnotherInstrument(
                note.id(),
            )));
        }
        if !note.pitch().sounds_like(target_note.pitch())? {
            return Err(DocumentError::Invalid(Violation::TieToAnotherPitch(
                note.id(),
            )));
        }
        if !self.comes_before(event, target_event.event().id())? {
            return Err(DocumentError::Invalid(Violation::TieNotForward(note.id())));
        }
        Ok(())
    }
}

impl Document {
    /// The **local check** of the commands (ADR-0026 §1, SCALETTA F1.11b, owner's decision V8 of
    /// 2026-11-04): checks, on the cells (voice, bar) a transaction touched, every rule of
    /// [`validate`](Self::validate) that a change of events can break, without visiting the rest
    /// of the score.
    ///
    /// # What is checked
    /// For each touched cell that still exists:
    /// - rules 1, 2 and 4 on its chunk, and rule 3 for the ties starting in it
    ///   ([`check_chunk`](Self::check_chunk));
    /// - rule 3 for the ties leading **into** its noteheads (the backward tie index), whose source
    ///   may be in an untouched cell;
    /// - rule 5 for the slurs starting or ending on its events (the slur index);
    /// - the "no event under a bar repeat" part of rule 11, for the bar repeats of its
    ///   instrument that cover the bar.
    ///
    /// Plus, for what left the document: a removed event that slurs still name, and a notehead
    /// that is gone while ties still lead into it.
    ///
    /// # Why this is enough for events
    /// Rules 6–11 are about hairpins, tempo marks and the form, which an event command does not
    /// touch; the only link between them and the events is the bar-repeat rule above. The property
    /// tests check it: after every command, the full [`validate`](Self::validate) passes.
    ///
    /// # Complexity
    /// O(k) per touched cell for its k events, plus two event lookups per tie and slur end, plus
    /// O(voices) to find each cell's voice and O(b) for the b bar repeats of its instrument. Never
    /// O(score). Allocates nothing.
    ///
    /// # Errors
    /// [`DocumentError::Invalid`] with the first violation found.
    pub(crate) fn check_cells(
        &self,
        changes: &crate::change::ChangeSet,
    ) -> Result<(), DocumentError> {
        for &(voice_id, bar) in changes.cells() {
            // A cell whose bar was removed has no events left to check.
            let Some(index) = self.bars().index_of(bar) else {
                continue;
            };
            let Some((instrument, voice)) = self.voice(voice_id) else {
                continue;
            };
            self.check_chunk(self, instrument.id(), voice, index)?;
            for placed in voice.events_at(index) {
                let event = placed.event();
                // Rule 3 for the ties leading into this event's noteheads.
                for note in event
                    .chord()
                    .into_iter()
                    .flat_map(crate::event::Chord::notes)
                {
                    for &source in self.ties_into(note.id()) {
                        // The index only names noteheads that exist (a removal unindexes their
                        // ties), so a missing source is a bug, reported rather than a panic.
                        let (from, from_note) =
                            self.note(source).ok_or(DocumentError::inconsistent())?;
                        let owner = self
                            .instrument_of(from.voice())
                            .ok_or(DocumentError::inconsistent())?;
                        self.check_tie(self, owner, from.event().id(), from_note, note.id())?;
                    }
                }
                // Rule 5 for the slurs touching this event.
                for &slur in self.slurs_at(event.id()) {
                    let (owner, found) = self
                        .slur(slur)
                        .ok_or(DocumentError::Invalid(Violation::SlurEndMissing(slur)))?;
                    self.check_slur(self, owner, slur, found.start(), found.end())?;
                }
            }
            // Rule 11: no event drawn on the staff of a bar repeat covering this bar.
            let at = index.get();
            for repeat in instrument.bar_repeats() {
                let (_, first, end) = repeat.covered(self.bars());
                let covers = first <= at && at < end;
                if covers
                    && voice
                        .events_at(index)
                        .iter()
                        .any(|placed| placed.event().staff() == repeat.staff())
                {
                    return Err(DocumentError::Invalid(Violation::BarRepeatNotEmpty(
                        repeat.id(),
                    )));
                }
            }
        }
        // What left the document: a removed event still named by a slur, a notehead that is gone
        // while a tie still leads into it.
        for removed in changes.removed() {
            if let crate::edit::ObjectRef::Event(id) = *removed
                && self.event(id).is_none()
                && let Some(&slur) = self.slurs_at(id).first()
            {
                return Err(DocumentError::Invalid(Violation::SlurEndMissing(slur)));
            }
        }
        for &note in &changes.notes_gone {
            if self.note(note).is_none()
                && let Some(&source) = self.ties_into(note).first()
            {
                return Err(DocumentError::Invalid(Violation::TieTargetMissing(source)));
            }
        }
        Ok(())
    }

    /// The local check of the marks a command inserted or replaced (ADR-0026 X10): the rules of
    /// [`validate`](Self::validate) that adding, moving or changing a mark can break, checked only
    /// where the command acted. The other half of the local check, next to
    /// [`check_cells`](Self::check_cells).
    ///
    /// - **Slurs** (rule 5): the ends of each slur inserted or replaced.
    /// - **Hairpins** (rule 6): the hairpins of the instrument now holding each one inserted or
    ///   replaced.
    /// - **Ottava lines** (rule 6b): the lines of the instrument now holding each one inserted or
    ///   replaced, for the same reason (no index from a line's ID to its instrument).
    /// - **Tempo marks** (rule 7): the walk over the tempo marks, once, if any tempo mark (or the
    ///   initial one) was inserted or replaced.
    /// - **The form** (rules 8–11): the form checks, once, if any form marking was inserted or
    ///   replaced (they also check the pass rules, and the bar repeats against the music:
    ///   ADR-0026 X4).
    /// - **Stem choices** (rule 17): the chord of each choice inserted or replaced (ADR-0067).
    /// - **Instrument groups** (rule 14): every group, once, if any group was inserted, removed or
    ///   replaced ([`check_groups`](Self::check_groups)): unlike a mark, removing a bracket can
    ///   leave its sub-brackets outside any bracket.
    ///
    /// Dynamics, clef and key changes and key overrides have no rule beyond what their edit
    /// checks (one per point and scope). Removed marks need no check: a removal ends with the
    /// cascade of the form (ADR-0026 X2), and no other rule can be broken by taking a mark away.
    ///
    /// # Why the hairpins of a whole instrument
    /// The edit already looks the hairpin up linearly in its instrument's list (there is no
    /// index from a hairpin ID to its instrument), so the check costs the same order as the edit:
    /// O(h · s) for the h hairpins and s scopes of the instrument (both small), with no
    /// allocation beyond one small vector. Checking only the two same-scope neighbours would save
    /// nothing measurable.
    ///
    /// # Complexity
    /// O(entries of the change set), plus the checks above when they apply: O(t) for the t tempo
    /// marks, O(f) for the f form markings plus O(events of the bar-repeat bars). Never O(score)
    /// for a dynamic, a slur, a hairpin or an ottava line.
    ///
    /// # Errors
    /// [`DocumentError::Invalid`] with the first violation found.
    pub(crate) fn check_objects(
        &self,
        changes: &crate::change::ChangeSet,
    ) -> Result<(), DocumentError> {
        use crate::edit::ObjectRef;
        let mut tempo = false;
        let mut form = false;
        let mut ends: Vec<(DynamicScope, (u32, Duration))> = Vec::new();
        let mut ottava_ends: Vec<(StaffId, (u32, Duration))> = Vec::new();
        for &name in changes.inserted().iter().chain(changes.replaced()) {
            match name {
                ObjectRef::Slur(id) => {
                    // A slur inserted and removed again within the command is not there to check.
                    if let Some((instrument, slur)) = self.slur(id) {
                        self.check_slur(self, instrument, id, slur.start(), slur.end())?;
                    }
                }
                ObjectRef::Hairpin(id) => {
                    if let Some(instrument) = self
                        .instruments()
                        .find(|i| i.hairpins().iter().any(|h| h.id() == id))
                    {
                        self.check_hairpins(instrument, &mut ends)?;
                    }
                }
                ObjectRef::Ottava(id) => {
                    if let Some(instrument) = self
                        .instruments()
                        .find(|i| i.ottavas().iter().any(|o| o.id() == id))
                    {
                        self.check_ottavas(instrument, &mut ottava_ends)?;
                    }
                }
                // Rule 17: the choice stands on a chord of the document. The editor has already
                // cleared the choices of the events this command took away or made rests, so
                // this only refuses a choice the command itself put on a rest or a missing event.
                ObjectRef::Stem(event) => crate::stem::check_chord(self, event)?,
                ObjectRef::TempoMark(_) | ObjectRef::InitialTempo => tempo = true,
                // Only the form markings themselves: the numbering style has no rule of the form,
                // and the commands on bars are checked by the cascade of the form instead
                // (`command::cascade`, ADR-0026 W4–W6), not here.
                o if o.is_form_marking() => form = true,
                _ => {}
            }
        }
        if tempo {
            // Rule 7, without rebuilding the map: the transaction derives it once, at its end.
            self.walk_tempo_marks(|_, _| {})?;
        }
        if form {
            // Rules 8 and 9 first, as `validate` does: the later rules look the sections up.
            self.check_form()?;
            self.check_jumps()?;
            for instrument in self.instruments() {
                self.check_bar_repeats_and_pass_rules(instrument)?;
            }
        }
        if changes.groups_changed() {
            // Rule 14, whole: a handful of groups, and a removal can break it too (a bracket
            // taken away from under its sub-brackets), unlike the removal of a mark.
            self.check_groups()?;
        }
        if !changes.breaks_changed().is_empty() {
            // Rule 15, whole: a handful of breaks. Removing one can break no rule, but a change
            // set does not say which were removed by bar, and the check costs next to nothing.
            self.check_breaks()?;
        }
        Ok(())
    }
}

/// Which instrument owns a voice: the tie and slur rules compare the instruments of their two ends.
///
/// [`Document::validate`] answers from a map of every voice built once (O(1) per question);
/// the local check of the commands ([`Document::check_cells`]) answers by searching the document
/// (O(voices) per question), because building the map would cost more than the few questions a
/// command asks.
pub(crate) trait Owner {
    /// The instrument owning `voice`, if the document has that voice.
    fn instrument_of(&self, voice: VoiceId) -> Option<InstrumentId>;
}

impl Owner for IdMap<VoiceId, InstrumentId> {
    /// One hash lookup, O(1) on average.
    fn instrument_of(&self, voice: VoiceId) -> Option<InstrumentId> {
        self.get(&voice).copied()
    }
}

impl Owner for Document {
    /// A search of the tracks, O(voices).
    fn instrument_of(&self, voice: VoiceId) -> Option<InstrumentId> {
        self.voice(voice).map(|(instrument, _)| instrument.id())
    }
}

/// Rule 4 on one chunk, fed one event at a time by the pass of rule 1: every grace chord has its
/// main event. O(1) per event, never allocates.
///
/// # How one pass suffices
/// The chunk is sorted by (offset, slot), and at one offset the `After` graces come first, then
/// the `Before` graces, then the main event. So:
/// - an `After` grace is valid exactly when the **last main event seen so far** ends at its
///   offset (several `After` graces in a row all compare with the same main event);
/// - a `Before` grace stays *pending* until the next event that is not a `Before` grace: it is
///   valid exactly when that event is a main event at the same offset. Any other next event (an
///   `After` grace, necessarily at a later offset, or a main event at a later offset, or the end
///   of the chunk, see [`finish`](Self::finish)) leaves it without its main event.
///
/// Only the first pending `Before` grace is remembered: all pending graces share the outcome of
/// the same next event, and the first one is the one reported.
///
/// # Why fed by rule 1 rather than a pass of its own
/// The `After` rule needs the end of every main event, which rule 1 has just computed; a separate
/// pass recomputed every metric duration and doubled the cost of `validate` (measured: +94% on the
/// 10 000-event score of `benches/voice.rs`).
#[derive(Debug, Default)]
struct GraceCheck {
    /// (ID, offset) of the first `Before` grace still waiting for its main event.
    pending: Option<(EventId, Duration)>,
    /// Where the last main event seen so far ends.
    last_main_end: Option<Duration>,
}

impl GraceCheck {
    /// Takes the next event of the chunk and where it ends (its offset for a grace). O(1).
    fn step(&mut self, placed: &PlacedEvent, end: Duration) -> Result<(), DocumentError> {
        let event = placed.event();
        match event.grace().map(|g| g.attach) {
            Some(GraceAttach::Before) => {
                if let Some((first, offset)) = self.pending
                    && offset != placed.offset()
                {
                    return Err(DocumentError::Invalid(Violation::BeforeGraceWithoutEvent(
                        first,
                    )));
                }
                self.pending.get_or_insert((event.id(), placed.offset()));
            }
            Some(GraceAttach::After) => {
                if let Some((first, _)) = self.pending {
                    return Err(DocumentError::Invalid(Violation::BeforeGraceWithoutEvent(
                        first,
                    )));
                }
                if self.last_main_end != Some(placed.offset()) {
                    return Err(DocumentError::Invalid(Violation::AfterGraceWithoutEvent(
                        event.id(),
                    )));
                }
            }
            None => {
                if let Some((first, offset)) = self.pending.take()
                    && offset != placed.offset()
                {
                    return Err(DocumentError::Invalid(Violation::BeforeGraceWithoutEvent(
                        first,
                    )));
                }
                self.last_main_end = Some(end);
            }
        }
        Ok(())
    }

    /// Ends the chunk: a `Before` grace still pending has no main event. O(1).
    fn finish(self) -> Result<(), DocumentError> {
        match self.pending {
            Some((first, _)) => Err(DocumentError::Invalid(Violation::BeforeGraceWithoutEvent(
                first,
            ))),
            None => Ok(()),
        }
    }
}
