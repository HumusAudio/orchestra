// SPDX-License-Identifier: GPL-3.0-or-later

//! What the *Instruments…* dialog is going to do (F2.22e2, ADR-0068 precisions AA3–AA5): the
//! instruments the score will have, in their final order and with their final names, kept apart
//! from the document until *OK*. Plain data without widgets, so its rules are tested alone.
//!
//! Since F2.22e3b an instrument has an abbreviation beside its name, numbered with it (AC10), and
//! the user may change both here (AE1): a new instrument with the user's names is numbered no more
//! (AE5).

use orchestra_core_model::{Command, Document, InstrumentKind, NewInstrument, TrackId};

use super::KindName;
use crate::template::Template;

/// One instrument of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    /// The score's track, `None` for an instrument to add.
    track: Option<TrackId>,
    /// What it is, if known (always for a new one).
    kind: Option<InstrumentKind>,
    /// Its names: the score's, or the ones it will get.
    pub(super) names: KindName,
    /// The names a track of the score has now, to know whether they change; `None` for a new
    /// instrument.
    before: Option<KindName>,
    /// The user has written its names here: they are never numbered again (AE5).
    renamed: bool,
}

impl Entry {
    /// What it is, if known.
    pub(super) const fn kind(&self) -> Option<InstrumentKind> {
        self.kind
    }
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
    /// How many of the score's own get other names (F2.22e3b).
    pub(crate) renamed: usize,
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
            .map(|track| {
                let instrument = track.instrument();
                let names = KindName {
                    name: instrument.name().to_owned(),
                    abbreviation: instrument.abbreviation().to_owned(),
                };
                Entry {
                    track: Some(track.id()),
                    kind: instrument.kind(),
                    before: Some(names.clone()),
                    names,
                    renamed: false,
                }
            })
            .collect();
        Self {
            entries,
            removed: Vec::new(),
            numbered,
        }
    }

    /// Adds an instrument of `kind`, called as `base` says, with a number if it needs one, where
    /// the score's order puts it; answers its position. O(n).
    pub(super) fn add(&mut self, kind: InstrumentKind, base: &KindName) -> usize {
        let kinds: Vec<_> = self.entries.iter().map(|entry| entry.kind).collect();
        let at = kind.position_among(&kinds);
        self.entries.insert(
            at,
            Entry {
                track: None,
                kind: Some(kind),
                // Given just below, with their number if they need one.
                names: KindName::default(),
                before: None,
                renamed: false,
            },
        );
        self.number(kind, base);
        at
    }

    /// Takes away the instrument at `at`, one of the score's or one just added; the new ones of
    /// its kind are numbered again. `base_of` gives a kind's own names. Nothing for a position
    /// past the end. O(n).
    pub(super) fn remove(&mut self, at: usize, base_of: impl Fn(InstrumentKind) -> KindName) {
        if at >= self.entries.len() {
            return;
        }
        let gone = self.entries.remove(at);
        self.removed.extend(gone.track);
        if let Some(kind) = gone.kind {
            self.number(kind, &base_of(kind));
        }
    }

    /// Gives the instrument at `at` the user's `names` (AE1), and answers whether they are other
    /// ones; the new ones of its kind are numbered again around it (AE5). O(n).
    pub(super) fn rename(
        &mut self,
        at: usize,
        names: KindName,
        base_of: impl Fn(InstrumentKind) -> KindName,
    ) -> bool {
        let Some(entry) = self.entries.get_mut(at) else {
            return false;
        };
        if entry.names == names {
            return false;
        }
        entry.names = names;
        entry.renamed = true;
        if let Some(kind) = entry.kind {
            self.number(kind, &base_of(kind));
        }
        true
    }

    /// Names every **new** instrument of `kind` (AA4): `name` alone if it is the only one of
    /// that name, otherwise numbered on from the highest number the score's own use, an
    /// unnumbered one counting as 1; the abbreviation gets the same number (AC10). The score's own
    /// never change. The new ones the user has named (AE5) do not either; the others leave out the
    /// numbers they use, so no two are alike. O(n²) for n new ones of one kind, a handful.
    ///
    /// Only instruments of the same kind count, because two kinds may share a word (the French
    /// *Alto* is the viola and the alto voice). An instrument of an older file has no kind: its
    /// name is all there is to compare.
    fn number(&mut self, kind: InstrumentKind, base: &KindName) {
        // A character no name holds, in the number's place: the text before and after it is what
        // surrounds a number in this language.
        const MARK: &str = "\u{1}";
        let name = base.name.as_str();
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
            .filter_map(|e| number_in(&e.names.name))
            .max()
            .unwrap_or(0);
        let of_kind = |entry: &Entry| entry.track.is_none() && entry.kind == Some(kind);
        let used: Vec<u32> = self
            .entries
            .iter()
            .filter(|entry| of_kind(entry) && entry.renamed)
            .filter_map(|entry| number_in(&entry.names.name))
            .collect();
        let is_new = |entry: &Entry| of_kind(entry) && !entry.renamed;
        let count = self.entries.iter().filter(|entry| is_new(entry)).count();
        let alone = taken == 0 && used.is_empty() && count == 1;
        let mut next = taken;
        for entry in self.entries.iter_mut().filter(|entry| is_new(entry)) {
            next = next.saturating_add(1);
            // Ends: `used` is finite, and the numbers grow.
            while used.contains(&next) && next < u32::MAX {
                next = next.saturating_add(1);
            }
            entry.names = if alone {
                base.clone()
            } else {
                let number = next.to_string();
                KindName {
                    name: self.numbered.fill(&[name, &number]),
                    abbreviation: self.numbered.fill(&[&base.abbreviation, &number]),
                }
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
        // The new names of the score's own, after the removals: a removed one is no entry any more.
        commands.extend(self.entries.iter().filter_map(|entry| {
            let changed = entry.before.as_ref() != Some(&entry.names);
            Some(Command::RenameInstrument {
                track: entry.track.filter(|_| changed)?,
                name: entry.names.name.clone(),
                abbreviation: entry.names.abbreviation.clone(),
            })
        }));
        let renamed = commands.len().saturating_sub(removed);
        let mut first_added = None;
        for (at, entry) in self.entries.iter().enumerate() {
            let (None, Some(kind)) = (entry.track, entry.kind) else {
                continue;
            };
            // Never refused for the kinds of the table (`InstrumentKind::transposition`).
            let Ok(mut instrument) = NewInstrument::of_kind(kind, entry.names.name.clone()) else {
                continue;
            };
            instrument
                .abbreviation
                .clone_from(&entry.names.abbreviation);
            first_added = first_added.or(Some(at));
            commands.push(Command::AddInstrument { instrument, at });
        }
        (!commands.is_empty()).then(|| InstrumentChanges {
            added: commands
                .len()
                .saturating_sub(removed.saturating_add(renamed)),
            removed,
            renamed,
            commands,
            first_added,
        })
    }

    /// The names, top to bottom.
    pub(super) fn names(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|entry| entry.names.name.clone())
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
    fn name(kind: InstrumentKind) -> KindName {
        base(&format!("{kind:?}"))
    }

    /// `name` with its first two letters as the abbreviation.
    fn base(name: &str) -> KindName {
        KindName {
            name: name.to_owned(),
            abbreviation: name.chars().take(2).chain(['.']).collect(),
        }
    }

    /// The user's `name` and `abbreviation`.
    fn own(name: &str, abbreviation: &str) -> KindName {
        KindName {
            name: name.to_owned(),
            abbreviation: abbreviation.to_owned(),
        }
    }

    /// The abbreviations of the plan, top to bottom.
    fn short(plan: &Plan) -> Vec<&str> {
        plan.entries
            .iter()
            .map(|entry| entry.names.abbreviation.as_str())
            .collect()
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
                plan.add(Violin, &base("Violin"));
                assert_eq!(plan.names(), [theirs, new], "{kind:?}");
            }
        }
    }

    /// The same word for two kinds (the French *Alto*) is not a second one of either.
    #[test]
    fn kinds_of_the_same_name_are_not_numbered_together() {
        let mut plan = plan(Locale::Fr, &[(Some(Alto), "Alto")]);
        plan.add(Viola, &base("Alto"));
        assert_eq!(plan.names(), ["Alto", "Alto"]);
    }

    /// A plan that ends as it began does nothing; a removal comes before the additions.
    #[test]
    fn the_commands_of_a_plan() {
        let mut plan = plan(Locale::EnUs, &[(Some(Flute), "Flute")]);
        assert_eq!(plan.changes(), None);
        plan.add(Violin, &base("Violin"));
        plan.remove(1, name);
        plan.remove(9, name);
        assert_eq!(plan.changes(), None);
        plan.add(Violin, &base("Violin"));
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

    /// AC10: the abbreviation has the name's number, and goes into the command.
    #[test]
    fn abbreviations_are_numbered_with_the_names() {
        let mut plan = plan(Locale::EnUs, &[(Some(Violin), "Violin")]);
        plan.add(Cello, &base("Cello"));
        plan.add(Violin, &base("Violin"));
        // The score's own has none, and gets none by itself (AC2).
        assert_eq!(short(&plan), ["", "Vi. 2", "Ce."]);
        let changes = plan.changes().unwrap();
        assert!(matches!(
            &changes.commands[0],
            Command::AddInstrument { instrument, .. } if instrument.abbreviation == "Vi. 2"
        ));
    }

    /// AE1: the names of the score's own change with one command each, only if they are other
    /// ones in the end.
    #[test]
    fn the_scores_own_are_renamed_on_ok() {
        let mut plan = plan(Locale::EnUs, &[(Some(Flute), "Flute"), (None, "Old")]);
        assert!(!plan.rename(0, own("Flute", ""), name), "the same");
        assert!(plan.rename(0, own("Soloist", "S. Fl."), name));
        assert!(plan.rename(1, own("New", ""), name));
        assert!(plan.rename(1, own("Old", ""), name), "back as it was");
        assert!(!plan.rename(9, own("Nobody", ""), name));
        let changes = plan.changes().unwrap();
        assert_eq!((changes.added, changes.removed, changes.renamed), (0, 0, 1));
        assert!(matches!(
            &changes.commands[..],
            [Command::RenameInstrument { name, abbreviation, .. }]
                if name == "Soloist" && abbreviation == "S. Fl."
        ));
        // Removed after being renamed: only the removal is left.
        plan.remove(0, name);
        let changes = plan.changes().unwrap();
        assert_eq!((changes.removed, changes.renamed), (1, 0));
    }

    /// AE5: a new instrument the user named keeps its names; the others are numbered around it.
    #[test]
    fn the_users_names_are_not_numbered() {
        let mut plan = plan(Locale::EnUs, &[]);
        plan.add(Violin, &base("Violin"));
        plan.add(Violin, &base("Violin"));
        // Only the abbreviation of the second: its name still holds the number 2.
        assert!(plan.rename(1, own("Violin 2", "V2"), name));
        assert_eq!(plan.names(), ["Violin 1", "Violin 2"]);
        plan.add(Violin, &base("Violin"));
        assert_eq!(plan.names(), ["Violin 1", "Violin 2", "Violin 3"]);
        assert_eq!(short(&plan), ["Vi. 1", "V2", "Vi. 3"]);
        // A name of another sort leaves the count; a lone one needs no number.
        assert!(plan.rename(1, own("Leader", "L."), name));
        assert_eq!(plan.names(), ["Violin 1", "Leader", "Violin 2"]);
        plan.remove(2, name);
        assert_eq!(plan.names(), ["Violin", "Leader"]);
    }
}
