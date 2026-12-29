// SPDX-License-Identifier: GPL-3.0-or-later

//! What the *Instruments…* dialog is going to do (F2.22e2, ADR-0068 precisions AA3–AA5): the
//! instruments the score will have, in their final order and with their final names, kept apart
//! from the document until *OK*. Plain data without widgets, so its rules are tested alone.

use orchestra_core_model::{Command, Document, InstrumentKind, NewInstrument, TrackId};

use crate::template::Template;

/// One instrument of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    /// The score's track, `None` for an instrument to add.
    track: Option<TrackId>,
    /// What it is, if known (always for a new one).
    kind: Option<InstrumentKind>,
    /// Its name: the score's, or the one it will get.
    pub(super) name: String,
}

/// What *OK* does (see [`Plan::changes`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InstrumentChanges {
    /// The commands, to run in order in one transaction.
    pub(crate) commands: Vec<Command>,
    /// How many instruments they add.
    pub(crate) added: usize,
    /// How many they remove.
    pub(crate) removed: usize,
    /// The position the first added instrument will have.
    pub(crate) first_added: Option<usize>,
}

/// The instruments the score will have (AA3).
#[derive(Debug, Clone)]
pub(super) struct Plan {
    /// Top to bottom, in the final order.
    pub(super) entries: Vec<Entry>,
    /// The score's tracks to remove, in the order they were removed.
    removed: Vec<TrackId>,
    /// "Violin 2": a name and its number, in the interface's language.
    numbered: Template,
}

impl Plan {
    /// The plan that changes nothing in `doc`; `numbered` writes a name and its number.
    /// O(tracks).
    pub(super) fn new(doc: &Document, numbered: Template) -> Self {
        let entries = doc
            .tracks()
            .iter()
            .map(|track| Entry {
                track: Some(track.id()),
                kind: track.instrument().kind(),
                name: track.instrument().name().to_owned(),
            })
            .collect();
        Self {
            entries,
            removed: Vec::new(),
            numbered,
        }
    }

    /// Adds an instrument of `kind`, called `name` or `name` with a number, where the score's
    /// order puts it; answers its position. O(n).
    pub(super) fn add(&mut self, kind: InstrumentKind, name: &str) -> usize {
        let kinds: Vec<_> = self.entries.iter().map(|entry| entry.kind).collect();
        let at = kind.position_among(&kinds);
        self.entries.insert(
            at,
            Entry {
                track: None,
                kind: Some(kind),
                // Given just below, with its number if it needs one.
                name: String::new(),
            },
        );
        self.number(kind, name);
        at
    }

    /// Takes the instrument at `at` out of the plan (nothing past the end); `name_of` gives a
    /// kind's name, to number again the new ones that remain. O(n).
    pub(super) fn remove(&mut self, at: usize, name_of: impl Fn(InstrumentKind) -> String) {
        if at >= self.entries.len() {
            return;
        }
        let gone = self.entries.remove(at);
        // An instrument that was never in the score leaves nothing to do.
        self.removed.extend(gone.track);
        if let Some(kind) = gone.kind {
            self.number(kind, &name_of(kind));
        }
    }

    /// Names every **new** instrument of `kind` (AA4): `name` alone if it is the only one of
    /// that name, otherwise numbered on from the highest number the score's own use, an
    /// unnumbered one counting as 1. The score's own never change. O(n).
    ///
    /// Only instruments of the same kind count, because two kinds may share a word (the French
    /// *Alto* is the viola and the alto voice). An instrument of an older file has no kind: its
    /// name is all there is to compare.
    fn number(&mut self, kind: InstrumentKind, name: &str) {
        // A character no name holds, in the number's place: the text before and after it is what
        // surrounds a number in this language.
        const MARK: &str = "\u{1}";
        let pattern = self.numbered.fill(&[name, MARK]);
        let (before, after) = pattern.split_once(MARK).unwrap_or((&pattern, ""));
        let number_in = |own: &str| {
            if own == name {
                Some(1)
            } else {
                let digits = own.strip_prefix(before)?.strip_suffix(after)?;
                digits.parse::<u32>().ok()
            }
        };
        let taken = self
            .entries
            .iter()
            .filter(|e| e.track.is_some() && e.kind.is_none_or(|k| k == kind))
            .filter_map(|e| number_in(&e.name))
            .max()
            .unwrap_or(0);
        let is_new = |entry: &Entry| entry.track.is_none() && entry.kind == Some(kind);
        let count = self.entries.iter().filter(|entry| is_new(entry)).count();
        let mut next = taken;
        for entry in self.entries.iter_mut().filter(|entry| is_new(entry)) {
            next = next.saturating_add(1);
            entry.name = if taken == 0 && count == 1 {
                name.to_owned()
            } else {
                self.numbered.fill(&[name, &next.to_string()])
            };
        }
    }

    /// The commands that make the score what the plan says, `None` if it already is.
    ///
    /// The removals come first; the tracks left keep their order, so inserting each new instrument
    /// at its place in the plan, top to bottom, puts every one exactly where the plan shows it.
    /// O(n).
    pub(super) fn changes(&self) -> Option<InstrumentChanges> {
        let mut commands: Vec<Command> = self
            .removed
            .iter()
            .map(|&track| Command::RemoveInstrument(track))
            .collect();
        let removed = commands.len();
        let mut first_added = None;
        for (at, entry) in self.entries.iter().enumerate() {
            let (None, Some(kind)) = (entry.track, entry.kind) else {
                continue;
            };
            // Never refused for the kinds of the table (`InstrumentKind::transposition`).
            let Ok(instrument) = NewInstrument::of_kind(kind, entry.name.clone()) else {
                continue;
            };
            first_added = first_added.or(Some(at));
            commands.push(Command::AddInstrument { instrument, at });
        }
        (!commands.is_empty()).then(|| InstrumentChanges {
            added: commands.len().saturating_sub(removed),
            removed,
            commands,
            first_added,
        })
    }

    /// The names, top to bottom.
    pub(super) fn names(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|entry| entry.name.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    //! The plan's order, names and commands; the dialog itself is driven through the window in
    //! `tests/instruments.rs`.
    use super::*;
    use orchestra_core_model::InstrumentKind::{Alto, Cello, Flute, Piano, Viola, Violin};
    use orchestra_i18n::{Locale, Localizer};

    /// A plan in `locale` for a score with `own` instruments, each a kind and a name.
    fn plan(locale: Locale, own: &[(Option<InstrumentKind>, &str)]) -> Plan {
        let localizer = Localizer::new(locale).unwrap();
        let numbered =
            Template::new(&localizer, "instrument-numbered", &["name", "number"]).unwrap();
        // Real tracks, so the IDs are real ones.
        let project = crate::project::OpenProject::new().unwrap();
        let mut editor = orchestra_core_model::Editor::new(project.editor().document().clone());
        for (at, (kind, name)) in own.iter().enumerate() {
            let mut instrument = NewInstrument::of_kind(kind.unwrap_or(Flute), *name).unwrap();
            instrument.kind = *kind;
            editor
                .execute(&Command::AddInstrument { instrument, at })
                .unwrap();
        }
        Plan::new(editor.document(), numbered)
    }

    /// The names these tests give the kinds.
    fn name(kind: InstrumentKind) -> String {
        format!("{kind:?}")
    }

    /// Two new violins are 1 and 2, one alone has no number; each goes in score order.
    #[test]
    fn new_instruments_are_ordered_and_numbered() {
        let mut plan = plan(Locale::EnUs, &[]);
        for kind in [Violin, Piano, Violin, Cello, Flute] {
            plan.add(kind, &name(kind));
        }
        assert_eq!(
            plan.names(),
            ["Flute", "Piano", "Violin 1", "Violin 2", "Cello"]
        );
        plan.remove(2, name);
        assert_eq!(plan.names(), ["Flute", "Piano", "Violin", "Cello"]);
        let changes = plan.changes().unwrap();
        assert_eq!((changes.added, changes.removed), (4, 0));
        assert_eq!(changes.first_added, Some(0));
    }

    /// The score's own keep their names; new ones go on from the highest number.
    #[test]
    fn the_scores_own_names_never_change() {
        for (theirs, new) in [
            ("Violin", "Violin 2"),
            ("Violin 4", "Violin 5"),
            ("Solo", "Violin"),
            ("Violin x", "Violin"),
        ] {
            for kind in [Some(Violin), None] {
                let mut plan = plan(Locale::EnUs, &[(kind, theirs)]);
                plan.add(Violin, "Violin");
                assert_eq!(plan.names(), [theirs, new], "{kind:?}");
            }
        }
    }

    /// The same word for two kinds (the French *Alto*) is not a second one of either.
    #[test]
    fn kinds_of_the_same_name_are_not_numbered_together() {
        let mut plan = plan(Locale::Fr, &[(Some(Alto), "Alto")]);
        plan.add(Viola, "Alto");
        assert_eq!(plan.names(), ["Alto", "Alto"]);
    }

    /// A plan that ends as it began does nothing; a removal comes before the additions.
    #[test]
    fn the_commands_of_a_plan() {
        let mut plan = plan(Locale::EnUs, &[(Some(Flute), "Flute")]);
        assert_eq!(plan.changes(), None);
        plan.add(Violin, "Violin");
        plan.remove(1, name);
        plan.remove(9, name);
        assert_eq!(plan.changes(), None);
        plan.add(Violin, "Violin");
        plan.remove(0, name);
        let changes = plan.changes().unwrap();
        assert!(matches!(
            changes.commands[..],
            [
                Command::RemoveInstrument(_),
                Command::AddInstrument { at: 0, .. }
            ]
        ));
        assert_eq!((changes.added, changes.removed), (1, 1));
    }
}
