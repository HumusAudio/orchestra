// SPDX-License-Identifier: GPL-3.0-or-later

//! The program's actions (ADR-0048 AM1, AM6; F2.11d1): the concrete list, with the default
//! shortcuts of each platform and the Fluent keys of their names. The generic machinery (the
//! registry, the lookup, the contexts) is `orchestra-ui`'s; this module only fills it.
//!
//! # Which actions, and their state today (choice E of F2.11d1)
//! The fourteen of ADR-0048 AM6's table, so that the menus of F2.11d2 have real items,
//! *About Orchestra* (F2.12a3b, ADR-0050 DG10) and the notation view's three zoom actions
//! (F2.21a2, ADR-0061 NV4), eighteen in all:
//! - **working:** Quit and Full screen (they ask the window, [`orchestra_ui::WindowRequest`]),
//!   Zoom in, Zoom out and Actual size (the notation view, [`crate::notation`]),
//!   About (it opens the About dialog, [`crate::about`]), Preferences (F2.12a4a,
//!   [`crate::preferences`]), New, Open, Save and Save as (F2.12a5a–b: the open project,
//!   [`crate::project`], with the system's file chooser, [`crate::files`]; Quit goes through it
//!   too, to ask about unsaved changes), and the six editing actions on a focused text field
//!   (AM13: the interface sends them to the field itself);
//! - **registered but disabled** until what they do exists: Help (the guides), and Cut, Copy,
//!   Paste and Select all outside a field.
//!
//! The notation view's context adds the eight movements of the selection (F2.21c2b1) and the
//! nineteen keys of note input (F2.22a2a, ADR-0066 SI4): N (a toggle, enabled), the durations, the
//! dot, the letters and the rest, disabled until note input is on. Undo and Redo, outside a field,
//! run the project's history since F2.22a2a, enabled only when there is a step to undo or redo:
//! the window sets these states as they change (`MainWindow::sync_edit_actions`).
//!
//! # Names (AM10)
//! An action's name is the Fluent key of its menu item (`menu-edit-undo`), so the menus of
//! F2.11d2, the search of actions and the tooltips show one text, translated once.
//!
//! # The defaults (AM6)
//! | Action | Linux | Windows | macOS |
//! |---|---|---|---|
//! | New, Open, Save | Ctrl+N, O, S | Ctrl+N, O, S | ⌘N, O, S |
//! | Save as | Ctrl+Shift+S | Ctrl+Shift+S | ⇧⌘S |
//! | Quit | Ctrl+Q | none: Alt+F4 is the system's, a close request | ⌘Q |
//! | Undo | Ctrl+Z | Ctrl+Z | ⌘Z |
//! | Redo | Ctrl+Shift+Z | Ctrl+Y, Ctrl+Shift+Z | ⇧⌘Z |
//! | Cut, Copy, Paste, Select all | Ctrl+X, C, V, A | Ctrl+X, C, V, A | ⌘X, C, V, A |
//! | Preferences | Ctrl+, | Ctrl+, | ⌘, |
//! | Full screen | F11 | F11 | ⌃⌘F |
//! | Zoom in | Ctrl+=, Ctrl++ | Ctrl+=, Ctrl++ | ⌘=, ⌘+ |
//! | Zoom out | Ctrl+- | Ctrl+- | ⌘- |
//! | Actual size | Ctrl+0 | Ctrl+0 | ⌘0 |
//! | Help | F1 | F1 | ⌘? |
//! | About Orchestra | none | none | none (as every Mac program) |
//!
//! They are written with the abstract modifiers (*Primary* is Ctrl or ⌘, *Secondary* is the
//! Windows/Super key or ⌃), so one table serves the three platforms, chosen by value: the tests
//! on Linux build the registries of all three.
//!
//! # The texts people read (F2.11d2a, choice S1)
//! [`action_texts`] reads from the catalogues every action's name and every key's name (`key-ctrl`,
//! `key-shift`… researched for the six languages, see `crates/i18n/glossary.toml`), and
//! [`ActionTexts::apply`] hands them to the registry, which writes each shortcut in the platform's
//! style ("Strg+Umschalt+S", "⇧⌘S"). The names of the items that open a window end with an
//! ellipsis in the catalogues themselves (choice S2: "Open…", "Save as…", "Preferences…").
//!
//! # The menu bar and the mnemonics (F2.11d2b)
//! [`menu_bar`] is the drawn bar of Linux and Windows (ADR-0048 AM9): File (New, Open…, Save,
//! Save as…, Quit), Edit (Undo, Redo, Cut, Copy, Paste, Select all, Preferences…), View (Full
//! screen, then Zoom in, Zoom out and Actual size after a separator), Add (the submenus Tuplets and
//! Ottava lines; F2.22d2a; Bar repeats, F2.22g), Format (System break, Page
//! break, then the stem directions after a separator; F2.22d1) and Help (User guide, then About Orchestra after a separator, as GNOME, KDE and Windows
//! programs place it). Each title and item has a **mnemonic**, the `.mnemonic`
//! attribute of its message, chosen for each language from the shipped catalogues of a music program and
//! unique among its siblings (tested in the six languages; glossary entries `menu_mnemonics`).
//!
//! The roles of ADR-0048 AM9 are on the model too: About, Preferences and Quit go into macOS's
//! application menu (About first), the Help menu is given to the system (F2.11e1); on Linux and Windows they
//! change nothing.
//!
//! # The field's context menu (F2.11d2a)
//! [`field_menu`] is the standard editing menu of a text field (ADR-0048 AM13): Undo, Redo, then
//! Cut, Copy, Paste, then Select all. Its items act on the focused field.

use orchestra_i18n::{FluentArgs, I18nError, Localizer};
use orchestra_ui::{
    ActionId, ActionSpec, ActionState, Context, Defaults, EditRole, KeyName, KeyNames, MenuModel,
    MenuRole, Modifiers, NamedKey, Platform, Registry, RegistryError, Shortcut, ShortcutError,
    ShortcutKey, SystemTexts,
};

/// Declares the program's actions **once** (fourth codebase review, A9): each entry is the
/// field of [`ActionIds`] that names the action, its documentation, and its [`ActionSpec`] (an
/// expression that may use `?` on a [`ShortcutError`]). From the one table the macro writes
/// [`ActionIds`], [`ActionIds::all`], `ActionIds::from_registered`, the number of actions and
/// `specs`, the table in registration order.
///
/// # Why a macro
/// Until the review the fifteen names were written in five places (the struct, `all`, the specs'
/// tables, the registration and the building of the indices), and the steps of F2B will add
/// dozens of actions (step input alone). A plain array of specs indexed by an enum would change
/// every `ids.preferences` of the program and its tests into an index; the macro keeps the named
/// fields and writes the lists itself, in the same order by construction.
///
/// # The view's context
/// The table starts with `context $name;`: the specs are built for a registry where the
/// notation view's context (ADR-0048 AM3, F2.21c2b1) is `$name`, a parameter of `specs`, because
/// a [`Context`] is handed out by the registry ([`Registry::add_context`]) and cannot be written
/// as a constant here.
macro_rules! action_table {
    (context $context:ident; $($(#[$doc:meta])* $field:ident => $spec:expr,)+) => {
        /// The program's actions, by their index in the registry.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct ActionIds {
            $($(#[$doc])* pub $field: ActionId,)+
        }

        /// How many actions the program registers.
        const ACTION_COUNT: usize = [$(stringify!($field)),+].len();

        impl ActionIds {
            /// Every action, in registration order.
            #[must_use]
            pub const fn all(&self) -> [ActionId; ACTION_COUNT] {
                [$(self.$field),+]
            }

            /// The indices from the results of registering [`specs`] in order: the first
            /// refusal, if any.
            fn from_registered(
                registered: [Result<ActionId, RegistryError>; ACTION_COUNT],
            ) -> Result<Self, RegistryError> {
                let [$($field),+] = registered;
                Ok(Self { $($field: $field?),+ })
            }
        }

        /// Every action with the defaults of AM6, in the order of [`ActionIds::all`], with the
        /// notation view's actions in the context given.
        ///
        /// # Errors
        /// [`ShortcutError`] when a default shortcut is malformed; the tests prevent it.
        fn specs($context: Context) -> Result<[ActionSpec; ACTION_COUNT], ShortcutError> {
            Ok([$($spec),+])
        }
    };
}

action_table! {
    context notation;
    /// `file.new`.
    new => global("file.new", "menu-file-new", everywhere(ch(PRIMARY, 'n')?), None),
    /// `file.open`.
    open => global("file.open", "menu-file-open", everywhere(ch(PRIMARY, 'o')?), None),
    /// `file.save`.
    save => global("file.save", "menu-file-save", everywhere(ch(PRIMARY, 's')?), None),
    /// `file.save-as`.
    save_as => global(
        "file.save-as",
        "menu-file-save-as",
        everywhere(ch(PRIMARY_SHIFT, 's')?),
        None,
    ),
    /// `file.quit`. On Windows a window is closed with Alt+F4, which `winit` reports as a close
    /// request: no shortcut there.
    quit => global(
        "file.quit",
        "menu-file-quit",
        Defaults {
            linux: vec![ch(PRIMARY, 'q')?],
            windows: Vec::new(),
            macos: vec![ch(PRIMARY, 'q')?],
        },
        None,
    ),
    /// `edit.undo`.
    undo => global(
        "edit.undo",
        "menu-edit-undo",
        everywhere(ch(PRIMARY, 'z')?),
        Some(EditRole::Undo),
    ),
    /// `edit.redo`.
    redo => global(
        "edit.redo",
        "menu-edit-redo",
        Defaults {
            linux: vec![ch(PRIMARY_SHIFT, 'z')?],
            windows: vec![ch(PRIMARY, 'y')?, ch(PRIMARY_SHIFT, 'z')?],
            macos: vec![ch(PRIMARY_SHIFT, 'z')?],
        },
        Some(EditRole::Redo),
    ),
    /// `edit.cut`.
    cut => global(
        "edit.cut",
        "menu-edit-cut",
        everywhere(ch(PRIMARY, 'x')?),
        Some(EditRole::Cut),
    ),
    /// `edit.copy`.
    copy => global(
        "edit.copy",
        "menu-edit-copy",
        everywhere(ch(PRIMARY, 'c')?),
        Some(EditRole::Copy),
    ),
    /// `edit.paste`.
    paste => global(
        "edit.paste",
        "menu-edit-paste",
        everywhere(ch(PRIMARY, 'v')?),
        Some(EditRole::Paste),
    ),
    /// `edit.repeat-selection` (F2C.01b, ADR-0070 CP10, precisions AO4, AO5): the selected music written
    /// again right after itself. In the Edit menu, under Paste. R, as in MuseScore, in the score only.
    /// Not repeatable: holding the key must not fill the score with copies.
    repeat_selection => in_score_once(notation, "edit.repeat-selection",
        "menu-edit-repeat-selection", ch(NONE, 'r')?),
    /// `edit.select-all`.
    select_all => global(
        "edit.select-all",
        "menu-edit-select-all",
        everywhere(ch(PRIMARY, 'a')?),
        Some(EditRole::SelectAll),
    ),
    /// `edit.preferences`.
    preferences => global(
        "edit.preferences",
        "menu-edit-preferences",
        everywhere(ch(PRIMARY, ',')?),
        None,
    ),
    /// `view.full-screen`.
    full_screen => global(
        "view.full-screen",
        "menu-view-full-screen",
        Defaults {
            linux: vec![function(11)?],
            windows: vec![function(11)?],
            macos: vec![ch(PRIMARY_SECONDARY, 'f')?],
        },
        None,
    ),
    /// `view.zoom-in` (F2.21a2, ADR-0061 NV4): the notation view one zoom step larger. Primary+=
    /// is the key of every browser and of MuseScore, Dorico and Sibelius; Primary++ is the same
    /// key with Shift on a US keyboard, and a key of its own on many others (Italian, German),
    /// so both are given. Repeatable: holding it zooms on.
    zoom_in => repeatable(
        "view.zoom-in",
        "menu-view-zoom-in",
        Defaults::everywhere(&[ch(PRIMARY, '=')?, ch(PRIMARY, '+')?]),
    ),
    /// `view.zoom-out` (F2.21a2): one zoom step smaller, Primary+-. Repeatable.
    zoom_out => repeatable(
        "view.zoom-out",
        "menu-view-zoom-out",
        everywhere(ch(PRIMARY, '-')?),
    ),
    /// `view.actual-size` (F2.21a2): the notation view at 100 %, the page at its real size
    /// (ADR-0061 NV3), Primary+0 as in every browser.
    actual_size => global(
        "view.actual-size",
        "menu-view-actual-size",
        everywhere(ch(PRIMARY, '0')?),
        None,
    ),
    /// `help.contents`. ⌘? is Shift+⌘/ on the US layout; the shortcut is the character
    /// (precision A).
    help => global(
        "help.contents",
        "menu-help-contents",
        Defaults {
            linux: vec![function(1)?],
            windows: vec![function(1)?],
            macos: vec![ch(PRIMARY, '?')?],
        },
        None,
    ),
    /// `help.about` (F2.12a3b). No shortcut anywhere: no platform gives one to About (ADR-0050
    /// DG10).
    about => global("help.about", "menu-help-about", Defaults::everywhere(&[]), None),
    /// `notation.previous-bar` (F2.21c2b1, ADR-0064 KS2): the selection to the start of its bar,
    /// or of the previous bar, Primary+←, as in MuseScore and Dorico. The plain arrows are fixed
    /// keys (ADR-0048 AM8) that the score's widget takes itself; the combinations with Primary or
    /// Alt are actions of the notation view's context, so the user can change them.
    previous_bar => in_score(notation, "notation.previous-bar", "action-notation-previous-bar",
        arrow(PRIMARY, NamedKey::ArrowLeft)?),
    /// `notation.next-bar`: the first event of the next bar, Primary+→.
    next_bar => in_score(notation, "notation.next-bar", "action-notation-next-bar",
        arrow(PRIMARY, NamedKey::ArrowRight)?),
    /// `notation.extend-previous-bar`: a range of bars, its focus one bar back, Primary+Shift+←.
    extend_previous_bar => in_score(notation, "notation.extend-previous-bar",
        "action-notation-extend-previous-bar", arrow(PRIMARY_SHIFT, NamedKey::ArrowLeft)?),
    /// `notation.extend-next-bar`: a range of bars, its focus one bar on, Primary+Shift+→.
    extend_next_bar => in_score(notation, "notation.extend-next-bar",
        "action-notation-extend-next-bar", arrow(PRIMARY_SHIFT, NamedKey::ArrowRight)?),
    /// `notation.note-up`: the next note up in the chord, then the staff above, Alt+↑ (⌥↑).
    note_up => in_score(notation, "notation.note-up", "action-notation-note-up",
        arrow(ALT, NamedKey::ArrowUp)?),
    /// `notation.note-down`: the next note down in the chord, then the staff below, Alt+↓.
    note_down => in_score(notation, "notation.note-down", "action-notation-note-down",
        arrow(ALT, NamedKey::ArrowDown)?),
    /// `notation.first`: the first event of the staff, Primary+Home.
    first_event => in_score(notation, "notation.first", "action-notation-first",
        arrow(PRIMARY, NamedKey::Home)?),
    /// `notation.last`: the last event of the staff, Primary+End.
    last_event => in_score(notation, "notation.last", "action-notation-last",
        arrow(PRIMARY, NamedKey::End)?),
    /// `notation.note-input` (F2.22a2a, ADR-0066 SI4): enters or leaves note input, N as in
    /// MuseScore. A toggle: it never repeats (holding N would switch on and off).
    note_input => in_score_once(notation, "notation.note-input", "action-notation-note-input",
        ch(NONE, 'n')?),
    /// `notation.duration-64th`: the duration of the next entries, 1 (SI4: the digits of
    /// MuseScore, 1 the shortest). The digits match by the key's place (ADR-0048 AM5), so they
    /// work on AZERTY keyboards without Shift. Not repeatable: holding a digit changes nothing.
    duration_64th => in_score_once(notation, "notation.duration-64th",
        "action-notation-duration-64th", ch(NONE, '1')?),
    /// `notation.duration-32nd`: 2.
    duration_32nd => in_score_once(notation, "notation.duration-32nd",
        "action-notation-duration-32nd", ch(NONE, '2')?),
    /// `notation.duration-16th`: 3.
    duration_16th => in_score_once(notation, "notation.duration-16th",
        "action-notation-duration-16th", ch(NONE, '3')?),
    /// `notation.duration-eighth`: 4.
    duration_eighth => in_score_once(notation, "notation.duration-eighth",
        "action-notation-duration-eighth", ch(NONE, '4')?),
    /// `notation.duration-quarter`: 5, the duration note input starts with (choice J9).
    duration_quarter => in_score_once(notation, "notation.duration-quarter",
        "action-notation-duration-quarter", ch(NONE, '5')?),
    /// `notation.duration-half`: 6.
    duration_half => in_score_once(notation, "notation.duration-half",
        "action-notation-duration-half", ch(NONE, '6')?),
    /// `notation.duration-whole`: 7.
    duration_whole => in_score_once(notation, "notation.duration-whole",
        "action-notation-duration-whole", ch(NONE, '7')?),
    /// `notation.duration-breve`: 8.
    duration_breve => in_score_once(notation, "notation.duration-breve",
        "action-notation-duration-breve", ch(NONE, '8')?),
    /// `notation.duration-longa`: 9.
    duration_longa => in_score_once(notation, "notation.duration-longa",
        "action-notation-duration-longa", ch(NONE, '9')?),
    /// `notation.dot`: adds or removes a dot to the duration, the full stop. A toggle: never
    /// repeats.
    dot => in_score_once(notation, "notation.dot", "action-notation-dot", ch(NONE, '.')?),
    /// `notation.enter-a`: enters an A at the caret (SI5 chooses its octave). Repeatable, as a
    /// held letter types it again in a text.
    enter_a => in_score(notation, "notation.enter-a", "action-notation-enter-a", ch(NONE, 'a')?),
    /// `notation.enter-b`.
    enter_b => in_score(notation, "notation.enter-b", "action-notation-enter-b", ch(NONE, 'b')?),
    /// `notation.enter-c`.
    enter_c => in_score(notation, "notation.enter-c", "action-notation-enter-c", ch(NONE, 'c')?),
    /// `notation.enter-d`.
    enter_d => in_score(notation, "notation.enter-d", "action-notation-enter-d", ch(NONE, 'd')?),
    /// `notation.enter-e`.
    enter_e => in_score(notation, "notation.enter-e", "action-notation-enter-e", ch(NONE, 'e')?),
    /// `notation.enter-f`.
    enter_f => in_score(notation, "notation.enter-f", "action-notation-enter-f", ch(NONE, 'f')?),
    /// `notation.enter-g`.
    enter_g => in_score(notation, "notation.enter-g", "action-notation-enter-g", ch(NONE, 'g')?),
    /// `notation.enter-rest`: enters a rest of the duration at the caret, 0.
    enter_rest => in_score(notation, "notation.enter-rest", "action-notation-enter-rest",
        ch(NONE, '0')?),
    /// `notation.add-a` (F2.22a2b, ADR-0066 SI4, precision K3): adds an A above the selected
    /// chord, Shift+A, in note input. Repeatable, as the letters.
    add_a => in_score(notation, "notation.add-a", "action-notation-add-a", ch(SHIFT, 'a')?),
    /// `notation.add-b`.
    add_b => in_score(notation, "notation.add-b", "action-notation-add-b", ch(SHIFT, 'b')?),
    /// `notation.add-c`.
    add_c => in_score(notation, "notation.add-c", "action-notation-add-c", ch(SHIFT, 'c')?),
    /// `notation.add-d`.
    add_d => in_score(notation, "notation.add-d", "action-notation-add-d", ch(SHIFT, 'd')?),
    /// `notation.add-e`.
    add_e => in_score(notation, "notation.add-e", "action-notation-add-e", ch(SHIFT, 'e')?),
    /// `notation.add-f`.
    add_f => in_score(notation, "notation.add-f", "action-notation-add-f", ch(SHIFT, 'f')?),
    /// `notation.add-g`.
    add_g => in_score(notation, "notation.add-g", "action-notation-add-g", ch(SHIFT, 'g')?),
    /// `notation.interval-2`: adds a second above the selected chord's highest note, Alt+2 (⌥2), in
    /// note input. Alt+digit is no menu's mnemonic (those are Alt+letter, ADR-0048 AM8).
    interval_2 => in_score(notation, "notation.interval-2", "action-notation-interval-2", ch(ALT, '2')?),
    /// `notation.interval-3`: a third above, Alt+3.
    interval_3 => in_score(notation, "notation.interval-3", "action-notation-interval-3", ch(ALT, '3')?),
    /// `notation.interval-4`: a fourth above, Alt+4.
    interval_4 => in_score(notation, "notation.interval-4", "action-notation-interval-4", ch(ALT, '4')?),
    /// `notation.interval-5`: a fifth above, Alt+5.
    interval_5 => in_score(notation, "notation.interval-5", "action-notation-interval-5", ch(ALT, '5')?),
    /// `notation.interval-6`: a sixth above, Alt+6.
    interval_6 => in_score(notation, "notation.interval-6", "action-notation-interval-6", ch(ALT, '6')?),
    /// `notation.interval-7`: a seventh above, Alt+7.
    interval_7 => in_score(notation, "notation.interval-7", "action-notation-interval-7", ch(ALT, '7')?),
    /// `notation.interval-8`: a octave above, Alt+8.
    interval_8 => in_score(notation, "notation.interval-8", "action-notation-interval-8", ch(ALT, '8')?),
    /// `notation.interval-9`: a ninth above, Alt+9.
    interval_9 => in_score(notation, "notation.interval-9", "action-notation-interval-9", ch(ALT, '9')?),
    /// `notation.voice-1` (F2.22c2a, ADR-0066 precision M1): writes in the staff's first voice,
    /// Primary+Alt+1 (Ctrl+Alt+1, ⌘⌥1 on macOS), MuseScore's key; out of note input it moves the
    /// selected notes there (F2.22d1, precisions U1–U4). The digit
    /// is matched by its key of the digit row whatever the layout produces (`ShortcutKey::Digit`,
    /// AM5): on Windows Ctrl+Alt is the Alt Gr key, and Alt Gr+2 types "²" on a German keyboard,
    /// which the fallback by position still reads as 2. Not repeatable: a voice is chosen once.
    voice_1 => in_score_once(notation, "notation.voice-1", "action-notation-voice-1",
        ch(PRIMARY_ALT, '1')?),
    /// `notation.voice-2`: voice 2, Primary+Alt+2; created by the first note written in it (M2).
    voice_2 => in_score_once(notation, "notation.voice-2", "action-notation-voice-2",
        ch(PRIMARY_ALT, '2')?),
    /// `notation.voice-3`: voice 3, Primary+Alt+3.
    voice_3 => in_score_once(notation, "notation.voice-3", "action-notation-voice-3",
        ch(PRIMARY_ALT, '3')?),
    /// `notation.voice-4`: voice 4, Primary+Alt+4.
    voice_4 => in_score_once(notation, "notation.voice-4", "action-notation-voice-4",
        ch(PRIMARY_ALT, '4')?),
    /// `notation.tuplet-2` (F2.22c2c2, ADR-0066 M11, precisions P4, P5, P9, T1–T5): a duplet,
    /// two in the time of three (MuseScore's ratios, `Tuplet::conventionalTupletDenominator`),
    /// Primary+2 (Ctrl+2, ⌘2 on macOS), MuseScore's key. In note input at the caret, the unit
    /// being the current duration; out of it on each selected chord or rest (and each event of a
    /// range), the unit being the event's value, the event its first member. The digit matches by
    /// its key of the digit row (ADR-0048 AM5), so it works on AZERTY keyboards without Shift.
    /// Not repeatable: holding the key must not stack tuplets. In the *Tuplets* submenu of the Add
    /// menu since F2.22d2a (V1).
    tuplet_2 => in_score_once(notation, "notation.tuplet-2", "action-notation-tuplet-2",
        ch(PRIMARY, '2')?),
    /// `notation.tuplet-3`: a triplet, 3:2, Primary+3.
    tuplet_3 => in_score_once(notation, "notation.tuplet-3", "action-notation-tuplet-3",
        ch(PRIMARY, '3')?),
    /// `notation.tuplet-4`: a quadruplet, 4:3, Primary+4.
    tuplet_4 => in_score_once(notation, "notation.tuplet-4", "action-notation-tuplet-4",
        ch(PRIMARY, '4')?),
    /// `notation.tuplet-5`: a quintuplet, 5:4, Primary+5.
    tuplet_5 => in_score_once(notation, "notation.tuplet-5", "action-notation-tuplet-5",
        ch(PRIMARY, '5')?),
    /// `notation.tuplet-6`: a sextuplet, 6:4, Primary+6.
    tuplet_6 => in_score_once(notation, "notation.tuplet-6", "action-notation-tuplet-6",
        ch(PRIMARY, '6')?),
    /// `notation.tuplet-7`: a septuplet, 7:4, Primary+7.
    tuplet_7 => in_score_once(notation, "notation.tuplet-7", "action-notation-tuplet-7",
        ch(PRIMARY, '7')?),
    /// `notation.tuplet-8`: an octuplet, 8:6, Primary+8.
    tuplet_8 => in_score_once(notation, "notation.tuplet-8", "action-notation-tuplet-8",
        ch(PRIMARY, '8')?),
    /// `notation.tuplet-9`: a nonuplet, 9:8, Primary+9.
    tuplet_9 => in_score_once(notation, "notation.tuplet-9", "action-notation-tuplet-9",
        ch(PRIMARY, '9')?),
    /// `notation.octave-up` (precision K1): the selected notes an octave up, Primary+↑, in and out
    /// of note input; repeatable.
    octave_up => in_score(notation, "notation.octave-up", "action-notation-octave-up",
        arrow(PRIMARY, NamedKey::ArrowUp)?),
    /// `notation.octave-down`: an octave down, Primary+↓.
    octave_down => in_score(notation, "notation.octave-down", "action-notation-octave-down",
        arrow(PRIMARY, NamedKey::ArrowDown)?),
    /// `edit.delete` (F2.22c1, ADR-0066 precision L1): the selected notes and chords become rests
    /// of their value, a note of a chord leaves the chord; the bars of a selected range are emptied
    /// (F2.22d1, precision U5). Delete, and Backspace on macOS (where
    /// the key marked "delete" sends it; fn+delete sends Delete). In the notation view's context,
    /// so a text field keeps both keys; in the Edit menu after Paste, as GTK, Qt and Windows put
    /// it. Not repeatable: holding it must not eat the score.
    delete => ActionSpec {
        identifier: "edit.delete",
        name: "menu-edit-delete",
        context: notation,
        defaults: Defaults {
            linux: vec![arrow(NONE, NamedKey::Delete)?],
            windows: vec![arrow(NONE, NamedKey::Delete)?],
            macos: vec![arrow(NONE, NamedKey::Backspace)?, arrow(NONE, NamedKey::Delete)?],
        },
        repeatable: false,
        edit: None,
    },
    /// `notation.double-dot` (F2.22c1, precision L3): two dots on the duration, or none, as the
    /// full stop does one. No default key, as in MuseScore Studio 4: it can be given one in the
    /// Preferences.
    double_dot => ActionSpec {
        identifier: "notation.double-dot",
        name: "action-notation-double-dot",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.tie` (F2.22c1, precision L4): `+`, matched by the character (a key of its own on
    /// Italian and German keyboards, Shift+= on a US one). In note input a note of the selected
    /// chord's pitches, tied to it; outside, the selected notes tied to the same pitch after
    /// them, or untied. Not repeatable: outside note input it toggles.
    tie => in_score_once(notation, "notation.tie", "action-notation-tie", ch(NONE, '+')?),
    /// `notation.flip-stem` (F2.22c2b, ADR-0066 M10, ADR-0067; owner's choices N2–N4): X, as in
    /// MuseScore, matched by the character. Every chord the selection names gets the direction
    /// opposite to the one drawn (forced); in note input the last entered chord, which is the
    /// selection. In the Format menu (the Edit menu until F2.22d1), so it can be found and given another key. Not repeatable:
    /// holding X must not flip the stems back and forth.
    flip_stem => in_score_once(notation, "notation.flip-stem", "menu-format-flip-stem", ch(NONE, 'x')?),
    /// `notation.auto-stem` (F2.22c2b, ADR-0066 M10): the selected chords' stems automatic again,
    /// their forced directions removed. No default key (M10): it is in the Format menu, and can be
    /// given one in the Preferences.
    auto_stem => ActionSpec {
        identifier: "notation.auto-stem",
        name: "menu-format-auto-stem",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.system-break` (F2.22d1, ADR-0066 precisions U7–U9): a new system after the
    /// selected music, or no longer. First in the Format menu. MuseScore's key is Enter, a fixed
    /// key that no action may have (ADR-0048 AM8): the score's column of pages takes it, as it
    /// takes ↑ and ↓, and sends [`crate::WindowMessage::ScoreBreak`]. No default key here, so
    /// the menu writes none; the user can add one. Not repeatable: it toggles.
    system_break => ActionSpec {
        identifier: "notation.system-break",
        name: "menu-format-system-break",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.page-break` (F2.22d1): a new page after the selected music, Primary+Enter.
    page_break => in_score_once(notation, "notation.page-break", "menu-format-page-break",
        arrow(PRIMARY, NamedKey::Enter)?),
    /// `notation.bar-properties` (F2.22b3, ADR-0066 precision AH11): the dialog that makes the first
    /// selected bar a pickup, incomplete, longer or free, and changes its number. In the Format menu,
    /// after the breaks. No default key; the user can give it one.
    bar_properties => ActionSpec {
        identifier: "notation.bar-properties",
        name: "menu-format-bar-properties",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.plain-values` (F2.22d2a, ADR-0066 precision V8): the tuplets of the selection
    /// turned into normal notes, which keep their written values. Last in the *Tuplets* submenu of
    /// the Add menu. No default key; the user can give it one.
    plain_values => ActionSpec {
        identifier: "notation.plain-values",
        name: "menu-add-plain-values",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.ottava-alta` (F2.22d2a, precisions V2–V4): an 8va over the selection, whose notes
    /// stay in place on the staff and sound an octave higher. In the *Ottava lines* submenu of the
    /// Add menu, with the three below; none has a default key (V2).
    ottava_alta => ActionSpec {
        identifier: "notation.ottava-alta",
        name: "menu-add-ottava-alta",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.ottava-bassa`: an 8vb, an octave lower.
    ottava_bassa => ActionSpec {
        identifier: "notation.ottava-bassa",
        name: "menu-add-ottava-bassa",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.quindicesima-alta`: a 15ma, two octaves higher.
    quindicesima_alta => ActionSpec {
        identifier: "notation.quindicesima-alta",
        name: "menu-add-quindicesima-alta",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.quindicesima-bassa`: a 15mb, two octaves lower.
    quindicesima_bassa => ActionSpec {
        identifier: "notation.quindicesima-bassa",
        name: "menu-add-quindicesima-bassa",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic` (F2.22f1, ADR-0066 precisions AB1–AB4): the dialog where a dynamic is typed.
    /// First in the *Dynamics* submenu of the Add menu. Primary+D, as in MuseScore.
    dynamic => in_score_once(notation, "notation.dynamic", "menu-add-dynamic",
        ch(PRIMARY, 'd')?),
    /// `notation.dynamic-ppp` (F2.22f1): *ppp* on the selection, in place of the dynamic there. In the
    /// *Dynamics* submenu, with the nine below; none has a default key (Primary+D types any of them).
    dynamic_ppp => ActionSpec {
        identifier: "notation.dynamic-ppp",
        name: "menu-add-dynamic-ppp",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-pp`: *pp*, pianissimo.
    dynamic_pp => ActionSpec {
        identifier: "notation.dynamic-pp",
        name: "menu-add-dynamic-pp",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-p`: *p*, piano.
    dynamic_p => ActionSpec {
        identifier: "notation.dynamic-p",
        name: "menu-add-dynamic-p",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-mp`: *mp*, mezzo piano.
    dynamic_mp => ActionSpec {
        identifier: "notation.dynamic-mp",
        name: "menu-add-dynamic-mp",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-mf`: *mf*, mezzo forte.
    dynamic_mf => ActionSpec {
        identifier: "notation.dynamic-mf",
        name: "menu-add-dynamic-mf",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-f`: *f*, forte.
    dynamic_f => ActionSpec {
        identifier: "notation.dynamic-f",
        name: "menu-add-dynamic-f",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-ff`: *ff*, fortissimo.
    dynamic_ff => ActionSpec {
        identifier: "notation.dynamic-ff",
        name: "menu-add-dynamic-ff",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-fff`: *fff*, fortississimo.
    dynamic_fff => ActionSpec {
        identifier: "notation.dynamic-fff",
        name: "menu-add-dynamic-fff",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-sfz`: *sfz*, sforzato.
    dynamic_sfz => ActionSpec {
        identifier: "notation.dynamic-sfz",
        name: "menu-add-dynamic-sfz",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.dynamic-fp`: *fp*, forte piano.
    dynamic_fp => ActionSpec {
        identifier: "notation.dynamic-fp",
        name: "menu-add-dynamic-fp",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.crescendo` (F2.22f1, ADR-0066 precisions AB5–AB6): an opening hairpin from the first
    /// selected note to the end of the last. In the *Hairpins* submenu of the Add menu. `<`, as in
    /// MuseScore, matched by the character: its key differs from keyboard to keyboard.
    crescendo => in_score_once(notation, "notation.crescendo", "menu-add-crescendo",
        ch(NONE, '<')?),
    /// `notation.diminuendo`: a closing hairpin. `>`, as in MuseScore.
    diminuendo => in_score_once(notation, "notation.diminuendo", "menu-add-diminuendo",
        ch(NONE, '>')?),
    /// `notation.crescendo-text`: the same as a word, *cresc.*, with dashes. No default key.
    crescendo_text => ActionSpec {
        identifier: "notation.crescendo-text",
        name: "menu-add-crescendo-text",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.diminuendo-text`: *dim.*, with dashes. No default key.
    diminuendo_text => ActionSpec {
        identifier: "notation.diminuendo-text",
        name: "menu-add-diminuendo-text",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.slur` (F2.22f2, ADR-0066 precisions AB7–AB8): a slur over the selected notes; in note
    /// input it opens one on the note just written, then closes it. In the Add menu. S, as in
    /// MuseScore.
    slur => in_score_once(notation, "notation.slur", "menu-add-slur", ch(NONE, 's')?),
    /// `notation.next-spelling` (F2.22f2, precision AB10): the next spelling of the selected notes'
    /// sounds. In the Edit menu. J, as in MuseScore.
    next_spelling => in_score_once(notation, "notation.next-spelling", "menu-edit-next-spelling",
        ch(NONE, 'j')?),
    /// `notation.time-signature` (F2.22b2, ADR-0066 precisions AH5–AH7): the dialog that sets the meter
    /// from the first selected bar on. In the Add menu. Shift+M, as in Dorico.
    time_signature => in_score_once(notation, "notation.time-signature", "menu-add-time-signature",
        ch(SHIFT, 'm')?),
    /// `notation.group-beats` (F2.22b2, precision AH10): the dialog that says how the beats of the
    /// selected bars are grouped. In the Add menu. No default key.
    group_beats => ActionSpec {
        identifier: "notation.group-beats",
        name: "menu-add-group-beats",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.key-signature` (F2.22d2b, ADR-0066 precisions V9, Q1–Q5): the dialog that sets the
    /// key from the first selected bar on. In the Add menu. No default key.
    key_signature => ActionSpec {
        identifier: "notation.key-signature",
        name: "menu-add-key-signature",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.repeat-bar` (F2.22d3, ADR-0066 precisions R2–R6): a one-bar repeat sign (%) in place
    /// of the music of every selected bar. First in the *Bar repeats* submenu of the Add menu. No default
    /// key.
    repeat_bar => ActionSpec {
        identifier: "notation.repeat-bar",
        name: "menu-add-repeat-bar",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.repeat-two-bars` (F2.22g, ADR-0066 precisions AG1–AG5): a two-bar repeat sign on every
    /// two selected bars, or on the selected one and the free one after it. No default key.
    repeat_two_bars => ActionSpec {
        identifier: "notation.repeat-two-bars",
        name: "menu-add-repeat-two-bars",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.repeat-four-bars` (F2.22g): the same with the four-bar sign. No default key.
    repeat_four_bars => ActionSpec {
        identifier: "notation.repeat-four-bars",
        name: "menu-add-repeat-four-bars",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
    /// `notation.insert-bar` (F2.22b1, ADR-0066 precision AH1): one empty bar before the selected
    /// one. First in the *Measures* submenu of the Add menu. Insert, as in MuseScore.
    insert_bar => in_score_once(notation, "notation.insert-bar", "menu-add-insert-bar",
        arrow(NONE, NamedKey::Insert)?),
    /// `notation.insert-bars` (F2.22b1): the dialog that asks how many bars, and where.
    /// Primary+Insert, as in MuseScore; in a text field that key still copies.
    insert_bars => in_score_once(notation, "notation.insert-bars", "menu-add-insert-bars",
        arrow(PRIMARY, NamedKey::Insert)?),
    /// `notation.append-bar` (F2.22b1): one empty bar at the end of the score. Primary+B, as in
    /// MuseScore.
    append_bar => in_score_once(notation, "notation.append-bar", "menu-add-append-bar",
        ch(PRIMARY, 'b')?),
    /// `notation.delete-bars` (F2.22b1, precision AH3): the bars of the selection taken away on every
    /// staff, where Delete only empties them. In the Edit menu, after Delete. Primary+Delete and
    /// Primary+Backspace, as in MuseScore (on a Mac the key marked "delete" sends Backspace).
    delete_bars => ActionSpec {
        identifier: "notation.delete-bars",
        name: "menu-edit-delete-bars",
        context: notation,
        defaults: Defaults::everywhere(&[
            arrow(PRIMARY, NamedKey::Delete)?,
            arrow(PRIMARY, NamedKey::Backspace)?,
        ]),
        repeatable: false,
        edit: None,
    },
    /// `notation.instruments` (F2.22e2, ADR-0068 AA1–AA8): the dialog that adds instruments to the
    /// score and takes them away. First in the Add menu. I, as in MuseScore. Always enabled: a new
    /// score has no instrument, and this is how it gets its first.
    instruments => in_score_once(notation, "notation.instruments", "menu-add-instruments",
        ch(NONE, 'i')?),
    /// `notation.respell` (F2.22d2b, precisions V10, Q6–Q9): the selected notes foreign to their key
    /// spelled by it. In the Edit menu. No default key.
    respell => ActionSpec {
        identifier: "notation.respell",
        name: "menu-edit-respell",
        context: notation,
        defaults: Defaults::everywhere(&[]),
        repeatable: false,
        edit: None,
    },
}
/// Why the program's registry could not be built: its own tables are wrong (the tests of this
/// crate build it for the three platforms, so this never reaches a user).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionsError {
    /// A default shortcut is malformed.
    Shortcut(ShortcutError),
    /// The registry refused an action.
    Registry(RegistryError),
}

impl std::fmt::Display for ActionsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Shortcut(error) => write!(f, "a default shortcut is malformed: {error}"),
            Self::Registry(error) => write!(f, "the registry refused an action: {error}"),
        }
    }
}

impl std::error::Error for ActionsError {}

impl From<ShortcutError> for ActionsError {
    fn from(error: ShortcutError) -> Self {
        Self::Shortcut(error)
    }
}

impl From<RegistryError> for ActionsError {
    fn from(error: RegistryError) -> Self {
        Self::Registry(error)
    }
}

/// No modifier.
const NONE: Modifiers = Modifiers {
    primary: false,
    secondary: false,
    shift: false,
    alt: false,
};

/// *Primary* (Ctrl, ⌘).
const PRIMARY: Modifiers = Modifiers {
    primary: true,
    ..NONE
};

/// *Primary* and Shift.
const PRIMARY_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..PRIMARY
};

/// Shift alone (F2.22a2b: Shift+letter adds a note to a chord).
const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..NONE
};

/// *Alt* (⌥ on macOS).
const ALT: Modifiers = Modifiers { alt: true, ..NONE };

/// *Primary* and Alt (Ctrl+Alt; ⌘⌥ on macOS): the voices of note input (F2.22c2a).
const PRIMARY_ALT: Modifiers = Modifiers {
    alt: true,
    ..PRIMARY
};

/// *Primary* and *Secondary* (⌃⌘ on macOS).
const PRIMARY_SECONDARY: Modifiers = Modifiers {
    secondary: true,
    ..PRIMARY
};

/// The shortcut of a character key.
fn ch(modifiers: Modifiers, character: char) -> Result<Shortcut, ShortcutError> {
    Shortcut::new(modifiers, ShortcutKey::Character(character))
}

/// The shortcut of a function key, without modifiers.
fn function(number: u8) -> Result<Shortcut, ShortcutError> {
    Shortcut::new(NONE, ShortcutKey::Named(NamedKey::Function(number)))
}

/// The shortcut of a named key (an arrow, Home, End) with `modifiers`, the same on the three
/// platforms (F2.21c2b1).
fn arrow(modifiers: Modifiers, key: NamedKey) -> Result<Shortcut, ShortcutError> {
    Shortcut::new(modifiers, ShortcutKey::Named(key))
}

/// An action of the notation view's context (F2.21c2b1, ADR-0064 KS2): it works while the focus
/// is in the score, and repeats while its key is held (holding Primary+→ walks bar after bar, as
/// holding → walks event after event). Not in a menu.
fn in_score(
    context: Context,
    identifier: &'static str,
    name: &'static str,
    shortcut: Shortcut,
) -> ActionSpec {
    ActionSpec {
        identifier,
        name,
        context,
        defaults: Defaults::everywhere(&[shortcut]),
        repeatable: true,
        edit: None,
    }
}

/// An action of the notation view's context that does **not** repeat while its key is held
/// (F2.22a2a): the toggles (note input, the dot) and the durations, where a repeat would switch
/// back and forth or do nothing. Not in a menu.
fn in_score_once(
    context: Context,
    identifier: &'static str,
    name: &'static str,
    shortcut: Shortcut,
) -> ActionSpec {
    ActionSpec {
        repeatable: false,
        ..in_score(context, identifier, name, shortcut)
    }
}

/// An action of the global context.
const fn global(
    identifier: &'static str,
    name: &'static str,
    defaults: Defaults,
    edit: Option<EditRole>,
) -> ActionSpec {
    ActionSpec {
        identifier,
        name,
        context: Context::GLOBAL,
        defaults,
        repeatable: false,
        edit,
    }
}

/// An action of the global context that repeats while its key is held (the zoom, F2.21a2): the
/// registry runs it again at each automatic repeat of the key (ADR-0048 AM4).
const fn repeatable(
    identifier: &'static str,
    name: &'static str,
    defaults: Defaults,
) -> ActionSpec {
    ActionSpec {
        identifier,
        name,
        context: Context::GLOBAL,
        defaults,
        repeatable: true,
        edit: None,
    }
}

/// The same shortcut on the three platforms.
fn everywhere(shortcut: Shortcut) -> Defaults {
    Defaults::everywhere(&[shortcut])
}

/// The program's registry for `platform`, with the initial states of choice E (see the module
/// documentation), and the actions' indices.
///
/// # Errors
/// [`ActionsError`] when the tables above are wrong; the tests prevent it.
pub fn registry(platform: Platform) -> Result<(Registry, ActionIds), ActionsError> {
    let mut registry = Registry::new(platform);
    // The notation view's context first (F2.21c2b1): its actions name it.
    let notation = registry.add_context(NOTATION)?;
    // Registered in the order of the table, which is the order of `ActionIds`'s fields.
    let ids = ActionIds::from_registered(specs(notation)?.map(|spec| registry.register(spec)))?;
    // What does not exist yet is disabled (choice E). The editing actions are enabled by the
    // focused field itself when it has the focus (AM13); outside it there is nothing to edit.
    let working = [
        ids.previous_bar,
        ids.next_bar,
        ids.extend_previous_bar,
        ids.extend_next_bar,
        ids.note_up,
        ids.note_down,
        ids.first_event,
        ids.last_event,
        ids.octave_up,
        ids.octave_down,
        ids.quit,
        ids.full_screen,
        ids.zoom_in,
        ids.instruments,
        ids.zoom_out,
        ids.actual_size,
        ids.about,
        ids.preferences,
        ids.new,
        ids.open,
        ids.save,
        ids.save_as,
    ];
    for id in ids.all() {
        if !working.contains(&id) {
            registry.set_state(id, ActionState::DISABLED)?;
        }
    }
    // Note input (F2.22a2a, ADR-0066 SI4): N is a toggle, off at start. The durations, the dot,
    // the letters and the rest stay disabled until note input is on (choice J2: a stray key
    // writes nothing), and Undo and Redo until there is something to undo or redo (choice J6);
    // the window changes their states as that happens (`MainWindow::sync_edit_actions`).
    registry.set_state(
        ids.note_input,
        ActionState {
            enabled: true,
            checked: Some(false),
        },
    )?;
    Ok((registry, ids))
}

/// The name of the notation view's context in the registry (ADR-0048 AM3, F2.21c2b1): the score's
/// widget answers the [`Context`] the registry gave for it ([`notation_context`]).
pub(crate) const NOTATION: &str = "notation";

/// The notation view's context in `registry` (F2.21c2b1), `None` in a registry built without it
/// (only [`registry`] builds the program's).
#[must_use]
pub(crate) fn notation_context(registry: &Registry) -> Option<Context> {
    registry.context(NOTATION)
}

/// The texts of the actions in one language (F2.11d2a): the actions' names by their Fluent key,
/// and the keys' names for the shortcuts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActionTexts {
    /// Each action's Fluent key ([`ActionSpec::name`]), its text and its mnemonic.
    names: Vec<(&'static str, String, Option<char>)>,
    /// The keys' names.
    keys: KeyNames,
    /// The menu bar's titles ([`TITLES`]): their names and mnemonics (F2.11d2b).
    titles: Vec<(String, Option<char>)>,
}

impl ActionTexts {
    /// Hands the texts to `registry` ([`Registry::set_texts`], [`Registry::set_mnemonics`]):
    /// every action's name, its shortcut written in the registry's platform's style, and its
    /// menu item's mnemonic.
    ///
    /// # Complexity
    /// O(actions): the registry asks in registration order, which is the order of `names` (both
    /// come from `specs`), so each question is answered by the next entry. A question out of
    /// that order (a registry built from another table) falls back to a search, O(actions) for
    /// that one (fifth codebase review, D1: every question used to search, O(actions²) in all,
    /// which the dozens of actions of Phase 2B would have made noticeable).
    pub fn apply(&self, registry: &mut Registry) {
        let mut cursor = 0;
        registry.set_texts(self.keys.clone(), |key| {
            self.entry_in_order(&mut cursor, key)
                .map_or_else(String::new, |(_, text, _)| text.clone())
        });
        let mut cursor = 0;
        registry.set_mnemonics(|key| {
            self.entry_in_order(&mut cursor, key)
                .and_then(|(_, _, mnemonic)| *mnemonic)
        });
    }

    /// The entry of `names` for the Fluent `key`, expected at `cursor` (questions come in
    /// registration order): `cursor` moves past it. Anywhere else, a search finds it and the
    /// cursor follows. O(1) in order, O(actions) otherwise.
    fn entry_in_order(
        &self,
        cursor: &mut usize,
        key: &str,
    ) -> Option<&(&'static str, String, Option<char>)> {
        let at = match self.names.get(*cursor) {
            Some((name, _, _)) if *name == key => *cursor,
            _ => self.names.iter().position(|(name, _, _)| *name == key)?,
        };
        *cursor = at.saturating_add(1);
        self.names.get(at)
    }

    /// The keys' names, for writing modifiers as the platform does (the Preferences' Keyboard
    /// section, F2.12a4b1).
    #[must_use]
    pub const fn keys(&self) -> &KeyNames {
        &self.keys
    }

    /// The name and the mnemonic of the bar's title number `title` ([`TITLES`]).
    #[must_use]
    pub fn title(&self, title: usize) -> (&str, Option<char>) {
        self.titles
            .get(title)
            .map_or(("", None), |(name, mnemonic)| (name.as_str(), *mnemonic))
    }
}

/// The Fluent keys of the menu bar's titles, in order: File, Edit, View, Format, Help (F2.11d2b; Format since F2.22d1).
pub const TITLES: [&str; 12] = [
    "menu-file",
    "menu-edit",
    "menu-view",
    "menu-add",
    "menu-format",
    "menu-help",
    "menu-add-tuplets",
    "menu-add-ottavas",
    "menu-add-dynamics",
    "menu-add-hairpins",
    "menu-add-bar-repeats",
    "menu-add-bars",
];

/// The mnemonic of the message `key`: the single character of its `.mnemonic` attribute
/// (F2.11d2b, ADR-0048 AM10), or `None` when the attribute is empty or longer than one character
/// (the catalogues' test prevents both).
///
/// # Errors
/// The localizer's, if the message or its attribute is missing (the catalogues' parity tests and
/// the mnemonics' test prevent it).
fn mnemonic_of(localizer: &Localizer, key: &str) -> Result<Option<char>, I18nError> {
    let text = localizer.format_attribute(key, "mnemonic", None)?;
    let mut characters = text.chars();
    Ok(match (characters.next(), characters.next()) {
        (Some(letter), None) => Some(letter),
        _ => None,
    })
}

/// The *Dynamics* submenu (F2.22f1, ADR-0066 precision AB1): the dialog that takes any text, then the
/// common signs, soft to loud. O(1).
fn dynamics_menu(ids: &ActionIds) -> MenuModel {
    MenuModel::new()
        .action(ids.dynamic)
        .separator()
        .action(ids.dynamic_ppp)
        .action(ids.dynamic_pp)
        .action(ids.dynamic_p)
        .action(ids.dynamic_mp)
        .action(ids.dynamic_mf)
        .action(ids.dynamic_f)
        .action(ids.dynamic_ff)
        .action(ids.dynamic_fff)
        .separator()
        .action(ids.dynamic_sfz)
        .action(ids.dynamic_fp)
}

/// The *Hairpins* submenu (F2.22f1, ADR-0066 precision AB5): the wedges, then the words. O(1).
fn hairpins_menu(ids: &ActionIds) -> MenuModel {
    MenuModel::new()
        .action(ids.crescendo)
        .action(ids.diminuendo)
        .separator()
        .action(ids.crescendo_text)
        .action(ids.diminuendo_text)
}

/// The *Measure repeats* submenu: the signs that repeat one, two or four bars (F2.22g, ADR-0066
/// precision AG1). O(1).
fn bar_repeats_menu(ids: &ActionIds) -> MenuModel {
    MenuModel::new()
        .action(ids.repeat_bar)
        .action(ids.repeat_two_bars)
        .action(ids.repeat_four_bars)
}

/// The *Measures* submenu (F2.22b1, ADR-0066 precision AH1): one bar before the selection, the dialog,
/// one bar at the end. O(1).
fn bars_menu(ids: &ActionIds) -> MenuModel {
    MenuModel::new()
        .action(ids.insert_bar)
        .action(ids.insert_bars)
        .action(ids.append_bar)
}

/// The *Format* menu: how the music is laid out (F2.22d1, ADR-0066 precision U9): the breaks, the
/// properties of a bar (F2.22b3), then the stems of the selected chords, which were in the Edit menu until then (F2.22c2b). O(1).
fn format_menu(ids: &ActionIds) -> MenuModel {
    MenuModel::new()
        .action(ids.system_break)
        .action(ids.page_break)
        .separator()
        .action(ids.bar_properties)
        .separator()
        .action(ids.flip_stem)
        .action(ids.auto_stem)
}

/// The menu bar of Linux and Windows (F2.11d2b, ADR-0048 AM9; see the module documentation),
/// with the titles' names and mnemonics of `texts`. The actions' own names and letters come from
/// the registry.
#[must_use]
pub fn menu_bar(ids: &ActionIds, texts: &ActionTexts) -> MenuModel {
    let file = MenuModel::new()
        .action(ids.new)
        .action(ids.open)
        .action(ids.save)
        .action(ids.save_as)
        .separator()
        .action(ids.quit)
        .role(MenuRole::Quit);
    let edit = MenuModel::new()
        .action(ids.undo)
        .action(ids.redo)
        .separator()
        .action(ids.cut)
        .action(ids.copy)
        .action(ids.paste)
        .action(ids.repeat_selection)
        .action(ids.delete)
        .action(ids.delete_bars)
        .separator()
        .action(ids.select_all)
        .separator()
        .action(ids.next_spelling)
        .action(ids.respell)
        .separator()
        .action(ids.preferences)
        .role(MenuRole::Preferences);
    // Full screen, then the notation view's zoom (F2.21a2, ADR-0061 NV4) after a separator.
    let view = MenuModel::new()
        .action(ids.full_screen)
        .separator()
        .action(ids.zoom_in)
        .action(ids.zoom_out)
        .action(ids.actual_size);
    // What is written on the selection (F2.22d2a, ADR-0066 precision V1), between View and Format
    // as in MuseScore: the instruments (F2.22e2), a submenu for the bars (F2.22b1), one for the
    // tuplets, those of the dynamics, the hairpins and the ottava lines, the slur, the key
    // (F2.22d2b), one for the bar repeats (F2.22d3, F2.22g).
    let tuplets = MenuModel::new()
        .action(ids.tuplet_2)
        .action(ids.tuplet_3)
        .action(ids.tuplet_4)
        .action(ids.tuplet_5)
        .action(ids.tuplet_6)
        .action(ids.tuplet_7)
        .action(ids.tuplet_8)
        .action(ids.tuplet_9)
        .separator()
        .action(ids.plain_values);
    let ottavas = MenuModel::new()
        .action(ids.ottava_alta)
        .action(ids.ottava_bassa)
        .action(ids.quindicesima_alta)
        .action(ids.quindicesima_bassa);
    let help = MenuModel::new()
        .action(ids.help)
        .separator()
        .action(ids.about)
        .role(MenuRole::About);
    let title = |index: usize| {
        let (name, mnemonic) = texts.title(index);
        (name.to_owned(), mnemonic)
    };
    // The names of the Add menu's submenus follow the bar's titles in `TITLES`.
    let mut add = MenuModel::new().action(ids.instruments).separator();
    for (index, items) in [
        (11, bars_menu(ids)),
        (6, tuplets),
        (8, dynamics_menu(ids)),
        (9, hairpins_menu(ids)),
        (7, ottavas),
    ] {
        let (name, mnemonic) = title(index);
        add = add.submenu(name, mnemonic, items);
    }
    let (name, mnemonic) = title(10);
    let add = add
        .action(ids.slur)
        .action(ids.key_signature)
        .action(ids.time_signature)
        .action(ids.group_beats)
        .submenu(name, mnemonic, bar_repeats_menu(ids));
    let mut bar = MenuModel::new();
    for (index, items) in [file, edit, view, add, format_menu(ids), help]
        .into_iter()
        .enumerate()
    {
        let (name, mnemonic) = title(index);
        bar = bar.submenu(name, mnemonic, items);
    }
    // macOS gives the Help menu its search field (AM9, F2.11e1).
    bar.role(MenuRole::Help)
}

/// The Fluent message of a key's name (choice S1 of F2.11d2a); the function keys and the keypad
/// take their number as an argument.
const fn key_message(key: KeyName) -> &'static str {
    match key {
        KeyName::Ctrl => "key-ctrl",
        KeyName::Shift => "key-shift",
        KeyName::Alt => "key-alt",
        KeyName::Super => "key-super",
        KeyName::Windows => "key-windows",
        KeyName::Enter => "key-enter",
        KeyName::Escape => "key-escape",
        KeyName::Tab => "key-tab",
        KeyName::Space => "key-space",
        KeyName::Backspace => "key-backspace",
        KeyName::Delete => "key-delete",
        KeyName::Insert => "key-insert",
        KeyName::Home => "key-home",
        KeyName::End => "key-end",
        KeyName::PageUp => "key-page-up",
        KeyName::PageDown => "key-page-down",
        KeyName::Left => "key-left",
        KeyName::Right => "key-right",
        KeyName::Up => "key-up",
        KeyName::Down => "key-down",
        KeyName::Menu => "key-menu",
        KeyName::Function(_) => "key-function",
        KeyName::Numpad(_) => "key-numpad",
    }
}

/// The name of `key` from `localizer`.
///
/// # Why the isolation marks are removed
/// Fluent surrounds an argument with the invisible marks U+2068 and U+2069 (our `Localizer` keeps
/// them on purpose, for right-to-left text mixed into a message). A key's name holds only a
/// number from us, never the user's text, and it ends up in the accessibility tree's
/// `keyboard_shortcut`, where a screen reader would meet the marks: they are dropped here.
///
/// # Errors
/// The localizer's, if the message is missing (the catalogues' parity tests prevent it).
fn key_name(localizer: &Localizer, key: KeyName) -> Result<String, I18nError> {
    let number = match key {
        KeyName::Function(number) => Some(("number", number)),
        KeyName::Numpad(digit) => Some(("digit", digit)),
        _ => None,
    };
    let text = match number {
        Some((name, value)) => {
            let mut args = FluentArgs::new();
            args.set(name, u32::from(value));
            localizer.format(key_message(key), Some(&args))?
        }
        None => localizer.format(key_message(key), None)?,
    };
    Ok(text.replace(['\u{2068}', '\u{2069}'], ""))
}

/// The actions' and the keys' names in `localizer`'s language (F2.11d2a).
///
/// # Errors
/// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
pub fn action_texts(localizer: &Localizer) -> Result<ActionTexts, I18nError> {
    // The names come from the same table the registry is built from; if that table were wrong,
    // there would be no registry to name either (`registry` fails the same way).
    // The context does not change a name: any value serves to build the table.
    let keys = specs(Context::GLOBAL)
        .map(|specs| specs.map(|spec| spec.name).to_vec())
        .unwrap_or_default();
    let mut names = Vec::with_capacity(keys.len());
    for key in keys {
        // A name may hold the program's name (`About { app-name }`, F2.12a3b): Fluent's isolation
        // marks around it are dropped, as for the system's names below (the program's name is
        // never right-to-left, and the name reaches menus and the accessibility tree).
        let name = localizer
            .format(key, None)?
            .replace(['\u{2068}', '\u{2069}'], "");
        // Only a menu's item has a mnemonic (AM10); the notation view's movements (F2.21c2b1,
        // `action-…` keys) are in no menu, and their messages have no `.mnemonic`. The tuplets
        // kept their keys when they entered the Add menu (F2.22d2a), so the test names them too.
        let in_menu = key.starts_with("menu-") || key.starts_with("action-notation-tuplet-");
        let mnemonic = if in_menu {
            mnemonic_of(localizer, key)?
        } else {
            None
        };
        names.push((key, name, mnemonic));
    }
    let mut titles = Vec::with_capacity(TITLES.len());
    for key in TITLES {
        titles.push((localizer.format(key, None)?, mnemonic_of(localizer, key)?));
    }
    // Every key's name, asked once; the first missing message is reported.
    let mut error = None;
    let keys = KeyNames::new(|key| {
        key_name(localizer, key).unwrap_or_else(|failure| {
            error.get_or_insert(failure);
            String::new()
        })
    });
    match error {
        Some(error) => Err(error),
        None => Ok(ActionTexts {
            names,
            keys,
            titles,
        }),
    }
}

/// The names macOS's own menus need (F2.11e2, ADR-0048 AM9), in `localizer`'s language: the
/// application menu's Settings, Services, Hide, Hide Others, Show All and Quit, and the *Window*
/// menu with Minimize, Zoom and Bring All to Front. The messages name the program through
/// `{ app-name }` ("Quit Orchestra", "Esci da Orchestra", "Orchestra beenden"), so the word order
/// is each language's. Fluent's isolation marks around that reference are dropped, as for the
/// keys' names: the program's name is never right-to-left, and the system's menu shows the text
/// as given.
///
/// # Errors
/// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
pub fn system_texts(localizer: &Localizer) -> Result<SystemTexts, I18nError> {
    let text = |key: &str| -> Result<String, I18nError> {
        Ok(localizer
            .format(key, None)?
            .replace(['\u{2068}', '\u{2069}'], ""))
    };
    Ok(SystemTexts {
        settings: text("menu-mac-settings")?,
        services: text("menu-mac-services")?,
        hide: text("menu-mac-hide")?,
        hide_others: text("menu-mac-hide-others")?,
        show_all: text("menu-mac-show-all")?,
        quit: text("menu-mac-quit")?,
        window: text("menu-mac-window")?,
        minimize: text("menu-mac-minimize")?,
        zoom: text("menu-mac-zoom")?,
        bring_all_to_front: text("menu-mac-bring-all-to-front")?,
    })
}

/// The context menu of a text field (F2.11d2a, ADR-0048 AM13): Undo and Redo, then Cut, Copy and
/// Paste, then Select all, the order and grouping of GTK's, Qt's and Windows' own field menus.
#[must_use]
pub fn field_menu(ids: &ActionIds) -> MenuModel {
    MenuModel::new()
        .action(ids.undo)
        .action(ids.redo)
        .separator()
        .action(ids.cut)
        .action(ids.copy)
        .action(ids.paste)
        .separator()
        .action(ids.select_all)
}
