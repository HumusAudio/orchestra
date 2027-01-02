// SPDX-License-Identifier: GPL-3.0-or-later

//! The screenshots of the user guides (ADR-0041): a catalogue of **scenes**, each rendered headless
//! by the program's own views and renderer, then encoded as PNG by `orchestra-screenshots`.
//!
//! # Why a catalogue
//! Every screenshot in the guides is one entry of [`SCENES`]: a file name, a logical size and a
//! function that brings a view into the state to photograph. Adding a picture to the guides means
//! adding one entry here; renaming one means renaming the file the guides include. Nothing else in
//! the pipeline changes (ADR-0041 S2).
//!
//! # What is fixed for every scene (ADR-0041 S3)
//! - the theme: **Studio, dark half** ([`theme`]), set explicitly and never read from the system,
//!   so the pictures do not depend on the desktop of whoever runs the tool;
//! - the language: en-US (ADR-0009 §6): the texts come from the en-US catalogue, through the
//!   [`SceneContext`] that [`render`] prepares;
//! - the scale: [`SCALE`] device pixels per logical pixel.
//!
//! # How a scene is drawn
//! Exactly as a window would draw its first frame: the view's [`WindowApp::layout`] records the
//! whole interface for the scene's size, then the scene may feed it [`InputEvent`]s (for example
//! to place the pointer), and [`CpuRenderer::render_to_image`] draws the whole list. The window
//! itself, `winit` and `softbuffer` are not involved, so no display is needed (CLAUDE.md §3).

use std::fmt;
use std::num::NonZeroU64;

use orchestra_core_model::BarCell;
use orchestra_i18n::{Locale, Localizer};
use orchestra_invariant::ok_or_bug;
use orchestra_text::Faces;
use orchestra_ui::{
    Appearance, BuiltInTheme, ButtonState, CpuRenderer, DisplayList, DrawError, Image, InputEvent,
    Key, Modifiers, NamedKey, Point, Rect, ScorePaper, Theme, WindowApp,
};

use crate::MainWindow;
use crate::notation::{ScoreClick, ScoreHit};
use crate::preferences::ShortcutEditor;

mod first_piece;

/// Device pixels per logical pixel in every screenshot (ADR-0041 S3).
///
/// # Why 2
/// A guide page is A4 with about 16 cm of text width. A scene 640 logical pixels wide becomes
/// 1280 device pixels, which printed across the text width is ≈ 200 dpi: sharp in a PDF viewer at
/// any usual zoom and in print. It also exercises the high-DPI path of the renderer (lines snapped
/// to device pixels), which is what most users of recent laptops see. Scale 3 would make every file
/// 2.25 times larger (3² / 2²) for no visible gain.
pub const SCALE: f32 = 2.0;

/// The largest side of a screenshot, in device pixels: far beyond any page, and small enough that
/// a mistyped size in the catalogue is an error instead of gigabytes of pixels.
const MAX_SIDE: f32 = 16_384.0;

/// One screenshot: its file name, its size and how to bring the view into the state shown.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    /// The file name without extension, in kebab case: the guides include
    /// `/dist/screenshots/<name>.png`. Unique in [`SCENES`] (checked by a test).
    pub name: &'static str,
    /// Width in logical pixels.
    pub width: f32,
    /// Height in logical pixels.
    pub height: f32,
    /// Records the scene into an empty list for `bounds` (origin at the top left, the scene's
    /// size), with the fonts and texts of `context`; see [`Record`].
    pub record: Record,
}

/// How a scene is recorded, and with which theme it is then drawn.
///
/// # Why two kinds?
/// Almost every scene is drawn with [`theme`] (Studio's dark half), whatever happens in it. The
/// theme editor's scenes (F2.12b1) change the theme itself: the whole window is the preview of
/// the colours typed, which a real window shows because the main window sends it the new theme
/// ([`orchestra_ui::WindowRequest::SetTheme`]). Headless there is no window to receive it, so
/// such a scene answers the theme the window would draw with, and [`render`] uses that. An enum
/// rather than one signature returning an `Option` keeps the many plain scenes as they were.
#[derive(Debug, Clone, Copy)]
pub enum Record {
    /// Recorded, then drawn with [`theme`].
    Plain(fn(bounds: Rect, list: &mut DisplayList, context: &SceneContext)),
    /// Recorded, then drawn with the theme the function answers.
    Themed(fn(bounds: Rect, list: &mut DisplayList, context: &SceneContext) -> Theme),
}

/// What every scene may need besides its size, prepared once by [`render`]: the bundled faces
/// (ADR-0044) and the en-US texts (ADR-0009 §6). Preparing them can fail (in theory: the fonts
/// and catalogues are inside the binary), so [`render`] does it and reports a typed error, and
/// the scenes stay plain functions.
#[derive(Debug, Clone)]
pub struct SceneContext {
    /// The bundled faces.
    pub faces: Faces,
    /// The program's name in en-US (the catalogue's `app-name`).
    pub app_name: String,
    /// The main window's texts in en-US.
    pub window_texts: crate::WindowTexts,
}

impl SceneContext {
    /// The faces and the en-US texts.
    ///
    /// # Errors
    /// [`ScreenshotError::Setup`] if the faces or the en-US catalogue cannot be read.
    pub fn new() -> Result<Self, ScreenshotError> {
        let faces = Faces::bundled().map_err(|error| ScreenshotError::Setup {
            detail: error.to_string(),
        })?;
        let (app_name, window_texts) = Localizer::new(Locale::EnUs)
            .and_then(|localizer| {
                Ok((
                    localizer.format("app-name", None)?,
                    crate::WindowTexts::new(&localizer)?,
                ))
            })
            .map_err(|error| ScreenshotError::Setup {
                detail: error.to_string(),
            })?;
        Ok(Self {
            faces,
            app_name,
            window_texts,
        })
    }
}

impl Scene {
    /// The image size in device pixels: the logical size times [`SCALE`], rounded to the nearest
    /// whole pixel (the scenes use sizes that are exact at scale 2, so nothing is rounded today).
    ///
    /// # Errors
    /// [`ScreenshotError::Size`] when a side is not between 1 and 16 384 device pixels (a mistake
    /// in the catalogue, caught by the tests).
    pub fn device_size(&self) -> Result<(u32, u32), ScreenshotError> {
        let side = |logical: f32| {
            let device = (logical * SCALE).round();
            // `as` would saturate silently; check the range first so a bad entry is an error. NaN
            // fails both comparisons, so it is rejected too.
            if (1.0..=MAX_SIDE).contains(&device) {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "checked just above: between 1 and 16 384, and already rounded to a \
                              whole number, so the conversion is exact"
                )]
                Ok(device as u32)
            } else {
                Err(ScreenshotError::Size {
                    scene: self.name,
                    width: self.width,
                    height: self.height,
                })
            }
        };
        Ok((side(self.width)?, side(self.height)?))
    }
}

/// The width of the scenes of the main window and of the small dialogs, logical pixels: narrow
/// enough to sit in the guides' column.
const NARROW_WIDTH: f32 = 640.0;

/// The height of the main window's scenes, logical pixels.
const WINDOW_HEIGHT: f32 = 370.0;

/// The size of the Preferences' scenes, logical pixels: large enough for a section and its list of
/// sections side by side, as in the program's default window.
const PREFERENCES_WIDTH: f32 = 960.0;

/// See [`PREFERENCES_WIDTH`].
const PREFERENCES_HEIGHT: f32 = 600.0;

/// The height of the first piece's scenes, logical pixels (F2.24a): its single system, without the
/// blank page under it. The width is [`PREFERENCES_WIDTH`], which shows the whole page.
const FIRST_PIECE_HEIGHT: f32 = 250.0;

/// Every screenshot of the guides, in the order they are written. Since F2.15 (the closing of
/// Phase 2A) the guides show every one of them, through `screenshot(…)` in their Typst sources
/// (ADR-0041 S2): the main window's menu bar, a text field's context menu, the title bar, the dialogs, the
/// Preferences' sections and the theme editor. The views of the score and the DAW will add theirs.
/// Three scenes are **not** in the guides: `engraving-specimen` (F2.17b), a sheet of every engraving
/// primitive, `engraving-continuous` (F2.18b1), real music through the engraving pipeline, and
/// `engraving-pages` (F2.20a3a), the same music on a page of the page view; they are for checking
/// the engraving by eye, and come last.
pub const SCENES: &[Scene] = &[
    Scene {
        name: "main-window",
        width: NARROW_WIDTH,
        height: WINDOW_HEIGHT,
        record: Record::Plain(record_main_window),
    },
    Scene {
        name: "score-window",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window),
    },
    Scene {
        name: "score-window-dark-paper",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Themed(record_score_window_dark_paper),
    },
    Scene {
        name: "score-window-selection",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_selection),
    },
    Scene {
        name: "score-window-range",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_range),
    },
    Scene {
        name: "score-window-note-input",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_note_input),
    },
    Scene {
        name: "score-window-chord",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_chord),
    },
    Scene {
        name: "score-window-tie",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_tie),
    },
    Scene {
        name: "score-window-voices",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_voices),
    },
    Scene {
        name: "score-window-stems",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_stems),
    },
    Scene {
        name: "score-window-tuplet",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_tuplet),
    },
    Scene {
        name: "score-window-moved",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_moved),
    },
    Scene {
        name: "score-window-paste",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_paste),
    },
    Scene {
        name: "score-window-break",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_break),
    },
    Scene {
        name: "score-window-ottava",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_ottava),
    },
    Scene {
        name: "score-window-dynamics",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_dynamics),
    },
    Scene {
        name: "score-window-slur",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_slur),
    },
    Scene {
        name: "dynamic-dialog",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_dynamic_dialog),
    },
    Scene {
        name: "score-window-repeat",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_repeat),
    },
    Scene {
        name: "score-window-repeat-two",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_repeat_two),
    },
    Scene {
        name: "bars-dialog",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_bars_dialog),
    },
    Scene {
        name: "meter-dialog",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_meter_dialog),
    },
    Scene {
        name: "score-window-meter",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_meter),
    },
    Scene {
        name: "score-window-cut-time",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_cut_time),
    },
    Scene {
        name: "bar-dialog",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_bar_dialog),
    },
    Scene {
        name: "score-window-pickup",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_pickup),
    },
    Scene {
        name: "score-window-bars",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_bars),
    },
    Scene {
        name: "score-window-refusal",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_score_window_refusal),
    },
    Scene {
        name: "key-dialog",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_key_dialog),
    },
    Scene {
        name: "empty-score",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_empty_score),
    },
    Scene {
        name: "instruments-dialog",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_instruments_dialog),
    },
    Scene {
        name: "first-piece-melody",
        width: PREFERENCES_WIDTH,
        height: FIRST_PIECE_HEIGHT,
        record: Record::Plain(first_piece::record_melody),
    },
    Scene {
        name: "first-piece-two-hands",
        width: PREFERENCES_WIDTH,
        height: FIRST_PIECE_HEIGHT,
        record: Record::Plain(first_piece::record_two_hands),
    },
    Scene {
        name: "first-piece-finished",
        width: PREFERENCES_WIDTH,
        height: FIRST_PIECE_HEIGHT,
        record: Record::Plain(first_piece::record_finished),
    },
    Scene {
        name: "names-dialog",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_names_dialog),
    },
    Scene {
        name: "context-menu",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_context_menu),
    },
    Scene {
        name: "menu-bar",
        width: NARROW_WIDTH,
        height: WINDOW_HEIGHT,
        record: Record::Plain(record_menu_bar),
    },
    Scene {
        name: "title-bar",
        width: NARROW_WIDTH,
        height: TITLE_BAR_HEIGHT,
        record: Record::Plain(record_title_bar),
    },
    Scene {
        name: "about-dialog",
        width: NARROW_WIDTH,
        height: ABOUT_SCENE_HEIGHT,
        record: Record::Plain(record_about_dialog),
    },
    Scene {
        name: "save-changes-dialog",
        width: NARROW_WIDTH,
        height: ABOUT_SCENE_HEIGHT,
        record: Record::Plain(record_save_changes_dialog),
    },
    Scene {
        name: "recovery-question",
        width: NARROW_WIDTH,
        height: ABOUT_SCENE_HEIGHT,
        record: Record::Plain(record_recovery_question),
    },
    Scene {
        name: "preferences-dialog",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_preferences_dialog),
    },
    Scene {
        name: "preferences-language",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_preferences_language),
    },
    Scene {
        name: "preferences-saving",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_preferences_saving),
    },
    Scene {
        name: "autosave-error",
        width: NARROW_WIDTH,
        height: ABOUT_SCENE_HEIGHT,
        record: Record::Plain(record_autosave_error),
    },
    Scene {
        name: "autosave-unavailable",
        width: NARROW_WIDTH,
        height: ABOUT_SCENE_HEIGHT,
        record: Record::Plain(record_autosave_unavailable),
    },
    Scene {
        name: "preferences-playback",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_preferences_playback),
    },
    Scene {
        name: "preferences-keyboard",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_preferences_keyboard),
    },
    Scene {
        name: "shortcut-conflict",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Plain(record_shortcut_conflict),
    },
    Scene {
        name: "theme-editor",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Themed(record_theme_editor),
    },
    Scene {
        name: "theme-text-lines",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Themed(record_theme_text_lines),
    },
    Scene {
        name: "theme-picker",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Themed(record_theme_picker),
    },
    Scene {
        name: "theme-contrast",
        width: PREFERENCES_WIDTH,
        height: PREFERENCES_HEIGHT,
        record: Record::Themed(record_theme_contrast),
    },
    Scene {
        name: "engraving-specimen",
        width: crate::specimen::SPECIMEN_WIDTH,
        height: crate::specimen::SPECIMEN_HEIGHT,
        record: Record::Plain(crate::specimen::record_engraving_specimen),
    },
    Scene {
        name: "engraving-continuous",
        width: crate::specimen::CONTINUOUS_WIDTH,
        height: crate::specimen::CONTINUOUS_HEIGHT,
        record: Record::Plain(crate::specimen::record_engraving_continuous),
    },
    Scene {
        name: "engraving-pages",
        width: crate::specimen::PAGES_WIDTH,
        height: crate::specimen::PAGES_HEIGHT,
        record: Record::Plain(crate::specimen::record_engraving_pages),
    },
];

/// The Preferences open on their section number `down` (F2.12a4b1): opened as their menu item
/// opens them, then Down pressed `down` times in the list of sections, which has the focus.
fn record_preferences_section(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
    down: usize,
) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    if let Some(ids) = demo.actions() {
        demo.run_action(ids.preferences, list);
    }
    for _ in 0..down {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            demo.input(
                &InputEvent::Key {
                    key: Key::Named(NamedKey::ArrowDown),
                    physical: orchestra_ui::PhysicalKey::Other,
                    state,
                    repeat: false,
                    modifiers: Modifiers::default(),
                },
                list,
            );
        }
    }
}

/// The Preferences' Language section (F2.12a4b1, F2.13): the drop-down on *System language*,
/// which names the language the system's give (en-US in the screenshots: they never depend on
/// the machine, ADR-0009 §6).
fn record_preferences_language(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    record_preferences_section(bounds, list, context, 1);
}

/// The recovery folder the screenshots name (F2.14b2b): Linux's default for a user called
/// "you" (`$HOME/.local/state/orchestra/recovery`, ADR-0054 AR2), so the pictures never show
/// the machine's own paths.
const SHOWN_RECOVERY_FOLDER: &str = "/home/you/.local/state/orchestra/recovery";

/// The Preferences' Saving section (F2.14b2b, ADR-0054 AQ7): the switch on, *Save a copy every
/// 2 minutes* above its slider, and the folder of the recovery copies
/// ([`SHOWN_RECOVERY_FOLDER`]).
fn record_preferences_saving(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.show_recovery_folder(std::path::PathBuf::from(SHOWN_RECOVERY_FOLDER));
    demo.layout(bounds, list);
    if let Some(ids) = demo.actions() {
        demo.run_action(ids.preferences, list);
    }
    for _ in 0..2 {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            demo.input(
                &InputEvent::Key {
                    key: Key::Named(NamedKey::ArrowDown),
                    physical: orchestra_ui::PhysicalKey::Other,
                    state,
                    repeat: false,
                    modifiers: Modifiers::default(),
                },
                list,
            );
        }
    }
}

/// The error of the automatic save's first failure (F2.14b2b, ADR-0054 AR7), over the
/// main window: a real failure (a copy written into a session's directory that is gone,
/// the case of `tests/autosave.rs`), its dialog opened as the main window opens it, with a
/// session folder under [`SHOWN_RECOVERY_FOLDER`] instead of the temporary one, so the picture
/// does not depend on the machine.
fn record_autosave_error(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    let gone = std::env::temp_dir().join(format!(
        "orchestra-screenshot-autosave-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&gone);
    let Ok(project) = crate::OpenProject::new() else {
        return;
    };
    let description = orchestra_io::recovery::Description::new(None, None, 0);
    let Err(error) =
        orchestra_io::recovery::write_copy(&gone, project.editor().document(), &description)
    else {
        let _ = std::fs::remove_dir_all(&gone);
        return;
    };
    let session = std::path::Path::new(SHOWN_RECOVERY_FOLDER).join("20261130T101500Z-4242");
    let spec = Localizer::new(context.window_texts.locale)
        .ok()
        .and_then(|localizer| {
            crate::autosave_error_dialog(
                &localizer,
                &crate::CopyError::Save(error),
                &session,
                crate::WindowMessage::ProjectErrorClosed,
            )
            .ok()
        });
    if let Some(spec) = spec {
        ok_or_bug(demo.ui_mut().open_dialog(spec, list));
    }
}

/// The notice at start-up when automatic saving is not available (F2.14b2b, ADR-0054 AR2): the
/// system names no folder for the recovery copies, so the program says so in its first batch.
fn record_autosave_unavailable(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    demo.autosave_unavailable(crate::Unavailable::NoDirectory);
    demo.advance(std::time::Instant::now(), list);
}

/// The Preferences' Playback section (F2.12a4b2): the tuning's eighteen values with their
/// sliders, in three groups, the first ones visible.
fn record_preferences_playback(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    record_preferences_section(bounds, list, context, 3);
}

/// The Preferences' Keyboard section (F2.12a4b1): the modifier of fine adjustment, as Linux
/// names the keys (the scenes are rendered on Linux).
fn record_preferences_keyboard(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    record_preferences_section(bounds, list, context, 4);
}

/// The shortcut editor's question about a conflict (F2.12c1, ADR-0048 AM7): in the Keyboard
/// section, *Open…* selected, *Add…* pressed, then *Primary*+N, which *New* has: "Ctrl+N is
/// already assigned to "New"", with *Reassign* (the default) and *Cancel*, over the Preferences.
fn record_shortcut_conflict(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    if let Some(ids) = demo.actions() {
        demo.run_action(ids.preferences, list);
    }
    let press = |demo: &mut MainWindow, list: &mut DisplayList, key: Key, modifiers: Modifiers| {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            demo.input(
                &InputEvent::Key {
                    key: key.clone(),
                    physical: orchestra_ui::PhysicalKey::Other,
                    state,
                    repeat: false,
                    modifiers,
                },
                list,
            );
        }
    };
    // The Keyboard section (the last, End in the list of sections), then the focus on the
    // commands' list, where Down selects *Open…*.
    press(
        &mut demo,
        list,
        Key::Named(NamedKey::End),
        Modifiers::default(),
    );
    let Some((commands, add)) = demo
        .shortcut_editor()
        .map(|editor| (editor.commands(), editor.add_button()))
    else {
        return;
    };
    if demo.ui_mut().set_focus(Some(commands), list).is_err() {
        return;
    }
    press(
        &mut demo,
        list,
        Key::Named(NamedKey::ArrowDown),
        Modifiers::default(),
    );
    // *Add…* from the keyboard, then the combination.
    if demo.ui_mut().set_focus(Some(add), list).is_err() {
        return;
    }
    press(
        &mut demo,
        list,
        Key::Named(NamedKey::Space),
        Modifiers::default(),
    );
    let primary = Modifiers {
        primary: true,
        ..Modifiers::default()
    };
    press(&mut demo, list, Key::Character("n".into()), primary);
}

/// Presses and releases `key` with `modifiers` in `window` (the scenes drive the window as a keyboard would).
fn press_key(window: &mut MainWindow, list: &mut DisplayList, key: &Key, modifiers: Modifiers) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        window.input(
            &InputEvent::Key {
                key: key.clone(),
                physical: orchestra_ui::PhysicalKey::Other,
                state,
                repeat: false,
                modifiers,
            },
            list,
        );
    }
}

/// The Preferences on Appearance with Studio duplicated into "Studio (copy)" (F2.12b1) and the
/// colour token `token` given the value `value`, typed into its field as a user would (the focus
/// on it, *Primary*+A, the text). Answers the main window, for the scene to continue, and the
/// theme the window would now draw with (the dark half of the pair the main window last sent
/// it); `None` if the editor is not there (never expected: the scene is then drawn as far as it
/// got, with the catalogue's theme).
///
/// # The half
/// The scenes are drawn with a dark half ([`theme`]). A real window tells the interface which half
/// it draws as soon as it exists ([`InputEvent::Appearance`]); headless nobody does, and the
/// interface would believe it is the light one (its default): the editor would then show and
/// change the light half's values beside swatches drawn in the dark one. So the scene tells it
/// first, as the window does.
fn theme_editor_with(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
    token: orchestra_ui::ColorToken,
    value: &str,
) -> Option<(MainWindow, Theme)> {
    custom_theme_scene(bounds, list, context, |demo, list| {
        // The token's field, in `ColorToken::ALL`'s order like the rows.
        let index = orchestra_ui::ColorToken::ALL
            .iter()
            .position(|known| *known == token)?;
        let field = demo.theme_editor()?.field(index)?;
        demo.ui_mut().set_focus(Some(field), list).ok()?;
        let primary = Modifiers {
            primary: true,
            ..Modifiers::default()
        };
        press_key(demo, list, &Key::Character("a".into()), primary);
        demo.input(&InputEvent::Text(value.to_owned()), list);
        Some(())
    })
}

/// The Preferences on Appearance with Studio duplicated into "Studio (copy)", the dark half told
/// (see [`theme_editor_with`]), then `edit` run on the main window. Answers it with the theme
/// the window would now draw with (the dark half of the last pair sent to it); `None` if a widget
/// is missing (never expected).
fn custom_theme_scene(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
    edit: impl FnOnce(&mut MainWindow, &mut DisplayList) -> Option<()>,
) -> Option<(MainWindow, Theme)> {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    demo.input(&InputEvent::Appearance(Appearance::Dark), list);
    let ids = demo.actions()?;
    demo.run_action(ids.preferences, list);
    // *Duplicate* from the keyboard: the focus on it, then Space.
    let duplicate = demo.theme_editor()?.duplicate_button();
    demo.ui_mut().set_focus(Some(duplicate), list).ok()?;
    press_key(
        &mut demo,
        list,
        &Key::Named(NamedKey::Space),
        Modifiers::default(),
    );
    edit(&mut demo, list)?;
    // The last theme sent to the window: the one it would draw with now.
    let mut drawn_with = theme();
    while let Some(request) = demo.take_window_request() {
        if let orchestra_ui::WindowRequest::SetTheme { pair, paper, .. } = request {
            drawn_with = pair.drawn(Appearance::Dark, paper);
        }
    }
    Some((demo, drawn_with))
}

/// Scrolls the Appearance section by `pixels` (positive: towards the top), as a wheel turned over
/// it: the pointer first moves to the centre of the Preferences' panel, which lies in the
/// section's scroll area (the list of sections takes only the panel's left quarter), then the
/// turn. A turn far larger than the section stops at its end. Nothing if the Preferences are
/// closed.
fn scroll_section(demo: &mut MainWindow, list: &mut DisplayList, pixels: f32) {
    let Some(rect) = demo.preferences().and_then(|panel| demo.ui().rect(panel)) else {
        return;
    };
    demo.input(
        &InputEvent::PointerMoved {
            position: Point::new(
                f32::midpoint(rect.x0, rect.x1),
                f32::midpoint(rect.y0, rect.y1),
            ),
        },
        list,
    );
    demo.input(
        &InputEvent::Wheel {
            delta: orchestra_ui::WheelDelta::Pixels { x: 0.0, y: pixels },
        },
        list,
    );
}

/// The colour picker open under the accent's row (F2.12b3b): opened from its swatch, the hue
/// moved towards blue from the keyboard, so the swatch "now" differs from "before" and the whole
/// window already draws with the new accent.
fn record_theme_picker(bounds: Rect, list: &mut DisplayList, context: &SceneContext) -> Theme {
    custom_theme_scene(bounds, list, context, |demo, list| {
        let index = orchestra_ui::ColorToken::ALL
            .iter()
            .position(|token| *token == orchestra_ui::ColorToken::Accent)?;
        let swatch = demo.theme_editor()?.swatch(index)?;
        let none = Modifiers::default();
        demo.ui_mut().set_focus(Some(swatch), list).ok()?;
        press_key(demo, list, &Key::Named(NamedKey::Space), none);
        // To the hue strip, then 30 steps of 6°: from Studio's orange to a blue.
        press_key(demo, list, &Key::Named(NamedKey::Tab), none);
        for _ in 0..30 {
            press_key(demo, list, &Key::Named(NamedKey::ArrowRight), none);
        }
        Some(())
    })
    .map_or_else(theme, |(_, drawn_with)| drawn_with)
}

/// The theme editor's text, lines and density (F2.12b2a): a custom theme from Studio with its
/// text at 110% and its corners rounder (12 px), set with the keyboard as a user would; the whole
/// window already draws with them, *Restore* is enabled on the corners' row; the focus on the
/// density's group brings the lines' settings and the density into view.
fn record_theme_text_lines(bounds: Rect, list: &mut DisplayList, context: &SceneContext) -> Theme {
    custom_theme_scene(bounds, list, context, |demo, list| {
        let rows = *demo.theme_editor()?.shared_rows()?;
        let none = Modifiers::default();
        demo.ui_mut()
            .set_focus(Some(rows.text_scale.slider), list)
            .ok()?;
        for _ in 0..2 {
            press_key(demo, list, &Key::Named(NamedKey::ArrowRight), none);
        }
        demo.ui_mut()
            .set_focus(Some(rows.shapes[0].slider), list)
            .ok()?;
        // Home to 0 px, then twelve steps of one pixel (the slider's step): 12 px.
        press_key(demo, list, &Key::Named(NamedKey::Home), none);
        for _ in 0..12 {
            press_key(demo, list, &Key::Named(NamedKey::ArrowRight), none);
        }
        // The density group last: its focus brings the end of the rows into view.
        demo.ui_mut()
            .set_focus(Some(rows.density.control), list)
            .ok()?;
        Some(())
    })
    .map_or_else(theme, |(_, drawn_with)| drawn_with)
}

/// The theme editor (F2.12b1, ADR-0037 T7): a custom theme duplicated from Studio, with the
/// accent of its dark half changed to a light blue. The whole window already draws with it (the
/// selected section, the dialog's frame, the check box behind, the swatch), *Restore* is enabled
/// on that row only; the note about the half and the first ten colours are in view.
fn record_theme_editor(bounds: Rect, list: &mut DisplayList, context: &SceneContext) -> Theme {
    // The value is a picture's choice, not a colour of a theme: a blue far from Studio's orange,
    // light enough to keep the contrast of the dark text written on the accent.
    // The section stays where typing left it: the accent's row in view, at the bottom (the top,
    // with the theme and the editor's buttons, is in `preferences-dialog`).
    theme_editor_with(
        bounds,
        list,
        context,
        orchestra_ui::ColorToken::Accent,
        "#5b9bf0",
    )
    .map_or_else(theme, |(_, drawn_with)| drawn_with)
}

/// The theme editor's readability warning (F2.12b1, ADR-0037 T8, owner's requests of
/// 2026-11-26): secondary text made too dark on the dark half, so the box at the top says in plain
/// words that it is almost invisible on the menus' background and on three other colours, and to
/// make it lighter; its row and its backgrounds' rows carry the warning dot. The section is
/// scrolled back to its top with the wheel over it (typing had scrolled to the field).
fn record_theme_contrast(bounds: Rect, list: &mut DisplayList, context: &SceneContext) -> Theme {
    // A grey close to the dark surfaces: below 4.5:1 on all four.
    let Some((mut demo, drawn_with)) = theme_editor_with(
        bounds,
        list,
        context,
        orchestra_ui::ColorToken::TextMuted,
        "#4a4a48",
    ) else {
        return theme();
    };
    scroll_section(&mut demo, list, 10_000.0);
    drawn_with
}

/// The main window with the Preferences open (F2.12a4a, ADR-0050 DG8–DG9), as their menu
/// item opens them, in the window's default size: the list of sections (Appearance), the theme's
/// drop-down, the mode's group, the blinking cursor's check box, *Close*; the focus on the list.
fn record_preferences_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    if let Some(ids) = demo.actions() {
        demo.run_action(ids.preferences, list);
    }
}

/// The height of the About dialog's scene (F2.12a3b), logical pixels: the main window
/// made tall enough for the whole dialog (logo, title, version, four details, *Close*) to show
/// without scrolling its texts.
const ABOUT_SCENE_HEIGHT: f32 = 600.0;

/// The main window with *About Orchestra* open (F2.12a3b, ADR-0050 DG10), run as its
/// menu item would: the logo in the text colour, the version, the licence, the logo's notice, the
/// repository's address and the bundled fonts, the focus on *Close*. The buttons' order does not
/// matter with one button, so the scene does not depend on the desktop.
fn record_about_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    if let Some(ids) = demo.actions() {
        demo.run_action(ids.about, list);
    }
}

/// The question "Save the changes?" (F2.12a5b, ADR-0050 DG5): the open project, never saved,
/// has a change (two bars inserted, the same edit as the tests), and the window was asked to
/// close. The title shows *Untitled*, the three buttons are in the interface's default order
/// (the scenes never read the desktop's), *Save* is the default.
fn record_save_changes_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    let Some(flow) = demo.project_mut() else {
        return;
    };
    let insert = orchestra_core_model::Command::InsertBars {
        at: orchestra_core_time::BarIndex::FIRST,
        count: 2,
    };
    if flow.project_mut().editor_mut().execute(&insert).is_err() {
        return;
    }
    demo.refresh_title();
    let _ = demo.close_requested(list);
}

/// The question at start-up after a crash (F2.14b2a, ADR-0054 AR6): a crashed session is made
/// in a scratch recovery directory of the system's temporary folder (a session started, the copy
/// of a project "Sonata" changed five minutes ago written, the session dropped without closing,
/// as a crash leaves it), found by `scan` and offered to the main window as the program does;
/// its first batch opens the question. The folder is removed afterwards. The age is computed
/// from the clock, so the picture says "5 minutes ago" unless rendering takes a minute.
fn record_recovery_question(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    use orchestra_io::recovery::{self, Description, Session};
    use std::time::{Duration, SystemTime};
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    let root = std::env::temp_dir().join(format!(
        "orchestra-screenshot-recovery-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let now = SystemTime::now();
    let five_minutes = Duration::from_mins(5);
    let crashed = Session::start(&root, now.checked_sub(five_minutes).unwrap_or(now), 2);
    let made = crashed.ok().and_then(|session| {
        let mut project = crate::OpenProject::new().ok()?;
        let insert = orchestra_core_model::Command::InsertBars {
            at: orchestra_core_time::BarIndex::FIRST,
            count: 2,
        };
        project.editor_mut().execute(&insert).ok()?;
        let copied_at = crate::recovery::unix_seconds(now)?.saturating_sub(five_minutes.as_secs());
        let original = std::path::Path::new("Sonata.orchestra");
        let description = Description::new(Some(original), Some("Sonata".to_owned()), copied_at);
        recovery::write_copy(
            session.directory(),
            project.editor().document(),
            &description,
        )
        .ok()?;
        // Dropped without `close`: what a crash leaves.
        drop(session);
        Some(())
    });
    if made.is_some()
        && let Some(found) = recovery::scan(&root, None, now).into_iter().next()
    {
        demo.offer_recovery(found);
        demo.advance(std::time::Instant::now(), list);
    }
    // The offer (its lock) goes with the main window, then the folder.
    drop(demo);
    let _ = std::fs::remove_dir_all(&root);
}

/// The height of the title bar's strip (F2.11b3): the bar (a control's height at Studio's
/// density) and the resize band under it, with the frame's line around.
const TITLE_BAR_HEIGHT: f32 = 36.0;

/// Our own title bar alone (F2.11b3, ADR-0049 TB11, owner's choice: a strip, not the whole
/// window): the program's four menus, its name, and the three buttons of GNOME's
/// `appmenu:minimize,maximize,close`, in the frame of a window that is neither maximised nor in
/// full screen. The pointer rests on nothing, so the picture shows the bar at rest.
fn record_title_bar(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    use orchestra_ui::{Flex, Platform, Space, TitleBarSpec, Ui};
    let mut ui: Ui<crate::WindowMessage> = Ui::new(
        Flex::column(Space::None, Space::None),
        &theme(),
        context.faces.clone(),
    );
    ui.set_title(&context.app_name);
    // The program's own actions and menus, with their names (Linux: the platform the bar is for).
    let Ok((mut registry, ids)) = crate::actions::registry(Platform::Linux) else {
        return;
    };
    context.window_texts.actions.apply(&mut registry);
    ui.set_actions(registry, crate::WindowMessage::Action);
    let model = crate::actions::menu_bar(&ids, &context.window_texts.actions);
    let spec = TitleBarSpec::from_setting(
        Some("appmenu:minimize,maximize,close"),
        context.app_name.clone(),
        context.window_texts.window_buttons.clone(),
    );
    let root = ui.root();
    if ui.add_title_bar(root, &model, &spec).is_err() {
        return;
    }
    ui.layout(bounds, list);
}

/// The main window with the menu bar used from the keyboard (F2.11d2b, ADR-0048 AM12):
/// F10 puts the keyboard on *File*, Enter opens its menu; its first enabled item (*New*, since
/// F2.12a5b) is highlighted and the mnemonics are underlined, as they are while the bar is used from the
/// keyboard. The scenes are rendered on Linux, where the bar is drawn.
fn record_menu_bar(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    demo.layout(bounds, list);
    for key in [NamedKey::Function(10), NamedKey::Enter] {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            demo.input(
                &InputEvent::Key {
                    key: Key::Named(key),
                    physical: orchestra_ui::PhysicalKey::Other,
                    state,
                    repeat: false,
                    modifiers: Modifiers::default(),
                },
                list,
            );
        }
    }
}

/// The context menu of a text field (F2.11d2a, ADR-0048 AM12), on the Preferences' Keyboard
/// section since F2.21a1 (before, on the demonstration's *Track name* field): a word typed in the
/// shortcuts' search field and selected, the menu opened by a secondary click inside the
/// selection, the pointer resting on *Copy* (highlighted). Undo is enabled by the typing, Redo is
/// disabled (nothing undone yet), so the picture shows both looks, the separators and the
/// shortcuts written at the right.
fn record_context_menu(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut window = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    window.layout(bounds, list);
    if let Some(ids) = window.actions() {
        window.run_action(ids.preferences, list);
    }
    // The Keyboard section: the last of the list, End from the list of sections (which has the
    // focus when the Preferences open on Appearance).
    press_key(
        &mut window,
        list,
        &Key::Named(NamedKey::End),
        Modifiers::default(),
    );
    let Some(field) = window.shortcut_editor().map(ShortcutEditor::search) else {
        return;
    };
    if window.ui_mut().set_focus(Some(field), list).is_err() {
        return;
    }
    // The word, typed as a keyboard would give its text (a field inserts the text events).
    window.input(&InputEvent::Text("save".to_owned()), list);
    // Select everything with the field's own editing key (Ctrl+A, ⌘A on macOS).
    press_key(
        &mut window,
        list,
        &Key::Character("a".to_owned()),
        Modifiers {
            primary: true,
            ..Modifiers::default()
        },
    );
    let Some(rect) = window.ui().rect(field) else {
        return;
    };
    let at = Point::new(rect.x0 + 16.0, f32::midpoint(rect.y0, rect.y1));
    window.input(&InputEvent::PointerMoved { position: at }, list);
    // The secondary click (on the press on Linux, on the release on Windows: both are sent).
    for state in [ButtonState::Pressed, ButtonState::Released] {
        window.input(
            &InputEvent::PointerButton {
                button: orchestra_ui::PointerButton::Right,
                state,
                position: at,
                clicks: 1,
            },
            list,
        );
    }
    // The pointer onto Copy, the fifth item (Undo, Redo, a separator, Cut, Copy…).
    let copy = window
        .ui()
        .menus()
        .next()
        .and_then(|menu| window.ui().menu_items(menu).nth(4))
        .and_then(|item| window.ui().rect(item));
    if let Some(copy) = copy {
        let position = Point::new(copy.x0 + 30.0, f32::midpoint(copy.y0, copy.y1));
        window.input(&InputEvent::PointerMoved { position }, list);
    }
}

/// The main window as it opens (F2.21a1): the menu bar and the empty score area under it, where
/// the notation view arrives in F2.21a2; the guides open their tour of the window with it.
fn record_main_window(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut window = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    window.layout(bounds, list);
}

/// The main window with a score (F2.21a2, ADR-0061 NV8): the demonstration score of the engraving
/// scenes (`crate::specimen`) opened as the project, its first page at 75 %, so the guides show
/// the pages, the paper and the systems as the program shows them. Two steps out from 100 %,
/// with the anchor at the score area's top left corner, so the view stays at the top of the
/// first page.
fn record_score_window(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let _ = score_window(bounds, list, context);
}

/// The window of `score-window` (see [`record_score_window`]), for the scenes that go on from it.
fn score_window(bounds: Rect, list: &mut DisplayList, context: &SceneContext) -> MainWindow {
    let mut window = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    if let Some(document) = crate::specimen::demo_score() {
        window.open_document(document, list);
    }
    window.layout(bounds, list);
    if let Some(area) = window.ui().rect(window.score_area()) {
        window.zoom(crate::ZoomRequest {
            steps: -2,
            anchor: Some(Point::new(area.x0, area.y0)),
        });
    }
    window.layout(bounds, list);
    // Every system placed, as once the idle work is over (F2.21b L6): the picture never depends
    // on how far that work had gone.
    window.finish_view(list);
    window.layout(bounds, list);
    window
}

/// The cells and chords the selection scenes pick in the demonstration score (F2.21c2a): the first
/// staff's cell of the second bar, the last staff's cell of the third bar, and the chords of the
/// second bar's first voice (their raw IDs, in order). Empty when the score has fewer bars or
/// staves (never: it is the engraving scenes' score).
fn selection_picks(window: &MainWindow) -> Option<(BarCell, BarCell, Vec<NonZeroU64>)> {
    let document = window.project()?.project().editor().document();
    let staves: Vec<_> = document
        .tracks()
        .iter()
        .flat_map(|track| {
            track
                .instrument()
                .staves()
                .iter()
                .map(orchestra_core_model::Staff::id)
        })
        .collect();
    let bars = document.bars().ids();
    let first = BarCell {
        staff: *staves.first()?,
        bar: *bars.get(1)?,
    };
    let last = BarCell {
        staff: *staves.last()?,
        bar: *bars.get(2)?,
    };
    let voice = document.tracks().first()?.instrument().voices().first()?;
    let index = document.bars().index_of(first.bar)?;
    let chords = voice
        .events_at(index)
        .iter()
        .filter(|placed| placed.event().chord().is_some())
        .filter_map(|placed| NonZeroU64::new(placed.event().id().get()))
        .collect();
    Some((first, last, chords))
}

/// The main window with selected chords (F2.21c2a, ADR-0063): `score-window`, then a click on the
/// second bar's first chord and Primary+clicks on its other chords, as a user selects them. The
/// guides' *Selecting* section shows the selected ink.
fn record_score_window_selection(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut window = score_window(bounds, list, context);
    if let Some((cell, _, chords)) = selection_picks(&window) {
        for (k, chord) in chords.into_iter().enumerate() {
            let click = ScoreClick {
                hit: Some(ScoreHit {
                    object: Some(chord),
                    cell,
                }),
                toggle: k > 0,
                extend: false,
            };
            window.score_click(click);
        }
    }
    window.layout(bounds, list);
}

/// The main window with a selected range (F2.21c2a, ADR-0063): `score-window`, then a click on the
/// empty part of the second bar of the first staff and a Shift+click on the third bar of the last
/// staff: two bars on every staff, on the range's tint.
fn record_score_window_range(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut window = score_window(bounds, list, context);
    if let Some((first, last, _)) = selection_picks(&window) {
        for (cell, extend) in [(first, false), (last, true)] {
            let click = ScoreClick {
                hit: Some(ScoreHit { object: None, cell }),
                toggle: false,
                extend,
            };
            window.score_click(click);
        }
    }
    window.layout(bounds, list);
}

/// The main window in note input (F2.22a2a, ADR-0066): `score-window`, then a click on the
/// second bar's first chord, N, 4 (eighths) and the letters D, E, F typed, as a user writes them.
/// The caret stands after the entered notes with the eighth above it, the last note selected.
/// The guides' *Writing notes* section shows it.
fn record_score_window_note_input(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let keys = [
        ('n', plain),
        ('4', plain),
        ('d', plain),
        ('e', plain),
        ('f', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A chord built in note input (F2.22a2b, ADR-0066 SI4): `score-window`, a click on the second
/// bar's first chord, N, 5 (quarters), C, then Shift+E (an E above it) and Alt+3 (a third above
/// the E: G), as a user builds a C major triad. The added G is selected, the caret after the
/// chord. The guides' *Chords and pitch* section shows it.
fn record_score_window_chord(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    let alt = Modifiers { alt: true, ..plain };
    let keys = [
        ('n', plain),
        ('5', plain),
        ('c', plain),
        ('e', shift),
        ('3', alt),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A tie written in note input (F2.22c1, ADR-0066 precision L4): `score-window`, a click on the
/// second bar's first chord, N, 5 (quarters), G, then `+` (a G of the same pitch, tied from it). The
/// second G is selected and the caret after it. The guides' *Editing what you wrote* section shows
/// it.
fn record_score_window_tie(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let keys = [('n', plain), ('5', plain), ('g', plain), ('+', plain)];
    record_typed(bounds, list, context, &keys);
}

/// A second voice written in note input (F2.22c2a, ADR-0066 precisions M1–M6): `score-window`, a
/// click on the second bar's first chord, N, 6 (half notes), Primary+Alt+2 (voice 2, which the
/// staff does not have yet), then B and G: the first letter creates voice 2, whose two half notes
/// fill the bar under the first voice's eighths with their stems down, and the caret, now at the
/// next bar, shows a small 2 after the half note. Half notes below the eighths keep the two voices
/// apart on the picture; quarters near the clicked chord fell among the eighths. The guides'
/// *Writing in several voices* section shows it.
fn record_score_window_voices(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let voice = Modifiers {
        primary: true,
        alt: true,
        ..plain
    };
    let keys = [
        ('n', plain),
        ('6', plain),
        ('2', voice),
        ('b', plain),
        ('g', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A stem flipped with X (F2.22c2b, ADR-0066 M10, ADR-0067 M9): `score-window`, a click on the
/// second bar's first chord, N twice (note input on and off: the selection stays, and the window
/// sets the states of its actions, as after a user's click, which the scene's direct click
/// skips), then X. The chord's stem is forced the other way, and since it is the first member of
/// its beam group the whole group follows it, beam included. The guides' *Flipping stems* section
/// shows it.
fn record_score_window_stems(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let keys = [('n', plain), ('n', plain), ('x', plain)];
    record_typed(bounds, list, context, &keys);
}

/// A triplet written in note input (F2.22c2c2, ADR-0066 M11, precision P4): `score-window`, a
/// click on the second bar's first chord, N, 5 (quarters), Primary+3 (a triplet of quarters at the
/// caret: three rests under a bracket with its 3), then C, D and E, which fill it. The caret
/// stands after the triplet, the E selected. The guides' *Tuplets* section shows it.
fn record_score_window_tuplet(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let primary = Modifiers {
        primary: true,
        ..plain
    };
    let keys = [
        ('n', plain),
        ('5', plain),
        ('3', primary),
        ('c', plain),
        ('d', plain),
        ('e', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A chord moved to another voice (F2.22d1, ADR-0066 M7, precisions U1–U3): `score-window`, a click
/// on the second bar's first chord, N twice (as [`record_score_window_stems`]), then Primary+Alt+2:
/// the chord is in voice 2 with its stem down, voice 1 has a rest in its place. The guides'
/// *Moving notes to another voice* section shows it.
fn record_score_window_moved(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let voice = Modifiers {
        primary: true,
        alt: true,
        ..plain
    };
    let keys = [('n', plain), ('n', plain), ('2', voice)];
    record_typed(bounds, list, context, &keys);
}

/// Music pasted (F2C.01b, ADR-0070): `score-window`, a click on the second bar's first chord, N
/// twice (as [`record_score_window_stems`]), Shift+→ (two chords selected), Primary+C, then
/// Primary+→ to the next bar and Primary+V: the two chords are there too, and selected. The guides'
/// *Copying and pasting* section shows it.
fn record_score_window_paste(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    let primary = Modifiers {
        primary: true,
        ..plain
    };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('→', shift),
        ('c', primary),
        ('→', primary),
        ('v', primary),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A system break (F2.22d1, ADR-0066 precisions U7–U8): `score-window`, a click on the second
/// bar's first chord, N twice, then Enter: the first system ends after the second bar, which is
/// stretched to the margin with the first. The guides' *System and page breaks* section shows it.
fn record_score_window_break(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let keys = [('n', plain), ('n', plain), ('\n', plain)];
    record_typed(bounds, list, context, &keys);
}

/// An ottava line from the Add menu (F2.22d2a, ADR-0066 precisions V1–V4): `score-window`, a click on
/// the second bar's first chord, N twice (as [`record_score_window_stems`]), Shift+→ five times
/// (the chords after it join the selection), then Alt+A, O, A: *Add → Ottava lines → 8va alta*. The
/// line runs over the selected chords, whose noteheads have not moved. The guides' *Ottava lines*
/// section shows it.
fn record_score_window_ottava(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    let alt = Modifiers { alt: true, ..plain };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('→', shift),
        ('→', shift),
        ('→', shift),
        ('→', shift),
        ('→', shift),
        ('a', alt),
        ('o', plain),
        ('a', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A dynamic and a hairpin (F2.22f1, ADR-0066 precisions AB1–AB5): `score-window`, a click on the
/// second bar's first chord, Shift+→ three times, Alt+A, D, P (*Add → Dynamics → p*), then `<`: the
/// hairpin starts after the sign, on one line with it. The guides' *Dynamics and hairpins* section
/// shows it.
fn record_score_window_dynamics(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    let alt = Modifiers { alt: true, ..plain };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('→', shift),
        ('→', shift),
        ('→', shift),
        ('a', alt),
        ('d', plain),
        ('p', plain),
        ('<', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A slur open in note input (F2.22f2, ADR-0066 precision AB8): `score-window`, a click on the second
/// bar's first chord, N, 5 (quarter notes), C, S, D, E: the caret after the notes shows the curve
/// that waits for the second S. The guides' *Slurs* section shows it.
fn record_score_window_slur(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    // `record_typed` clicks the chord and starts in note input with the first N.
    let keys = ['n', '5', 'c', 's', 'd', 'e'].map(|key| (key, plain));
    record_typed(bounds, list, context, &keys);
}

/// The *Dynamic…* dialog (F2.22f1, ADR-0066 precision AB1): `score-window-dynamics`' first note with
/// its *mf*, then Primary+D: the field holds the sign there, selected. The guides' *Dynamics and
/// hairpins* section shows it.
fn record_dynamic_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let alt = Modifiers { alt: true, ..plain };
    let primary = Modifiers {
        primary: true,
        ..plain
    };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('a', alt),
        ('d', plain),
        ('e', plain),
        ('d', primary),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A bar repeat (F2.22d3, ADR-0066 precisions R2–R10): `score-window`, a click on the second bar's
/// first chord, then Alt+A, R, R (*Add → Measure repeats → Repeat previous measure*): the bar shows the sign and is
/// selected. The guides' *Repeating the previous measure* section shows it.
fn record_score_window_repeat(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let alt = Modifiers { alt: true, ..plain };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('a', alt),
        ('r', plain),
        ('r', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A two-bar repeat sign (F2.22g, ADR-0066 precisions AG1–AG10): `score-window`, a click on the second
/// bar's first chord, Primary+→ to the third bar, Primary+Shift+→ over the third and the fourth, then
/// Alt+A, R, T (*Add → Measure repeats → Repeat previous two measures*). The guides' *Repeating the
/// previous measures* section shows it.
fn record_score_window_repeat_two(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let alt = Modifiers { alt: true, ..plain };
    let primary = Modifiers {
        primary: true,
        ..plain
    };
    let extend = Modifiers {
        shift: true,
        ..primary
    };
    let keys = [
        ('→', primary),
        ('→', extend),
        ('a', alt),
        ('r', plain),
        ('t', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// The *Insert measures…* dialog (F2.22b1, ADR-0066 precision AH1): `score-window`, a click on the second
/// bar's first chord, then Alt+A, M, M (*Add → Measures → Insert measures…*). The guides' *Adding and
/// deleting measures* section shows it.
fn record_bars_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let alt = Modifiers { alt: true, ..plain };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('a', alt),
        ('m', plain),
        ('m', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A bar just put in (F2.22b1, ADR-0066 precisions AH1–AH3): `score-window`, a click on the second bar's
/// first chord, then Alt+A, M, I (*Add → Measures → Insert one measure before*): the empty bar stands
/// before it, on every staff, and the message says so. The same section shows it.
fn record_score_window_bars(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let alt = Modifiers { alt: true, ..plain };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('a', alt),
        ('m', plain),
        ('i', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// The keys that open *Time signature…* on the second bar and write `text` in its field: N twice, so
/// that the click's selection sets the actions, Shift+M, Primary+A and the text.
fn meter_keys(text: &str) -> Vec<(char, Modifiers)> {
    let plain = Modifiers::default();
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    let primary = Modifiers {
        primary: true,
        ..plain
    };
    let mut keys = vec![('n', plain), ('n', plain), ('m', shift), ('a', primary)];
    keys.extend(text.chars().map(|c| (c, plain)));
    keys
}

/// The *Time signature…* dialog (F2.22b2, ADR-0066 precisions AH5, AH6) with 7/8 typed: the ways of
/// grouping its beats, and *OK* off until one is chosen. The guides' *Time signatures* section shows
/// it.
fn record_meter_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    record_typed(bounds, list, context, &meter_keys("7/8"));
}

/// The music written again in 3/4 from the second bar on (F2.22b2, precision AH7). The same section
/// shows it.
fn record_score_window_meter(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    record_typed(bounds, list, context, &meter_keys("3/4\n"));
}

/// The cut C from the second bar on (F2.22b4, ADR-0066 precision AI3), typed as in
/// [`record_score_window_meter`]. The same section shows it.
fn record_score_window_cut_time(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    record_typed(bounds, list, context, &meter_keys("C|\n"));
}

/// The keys that empty the first bar on every staff and open *Measure properties…* on it, *Pickup*
/// chosen: N twice as in [`meter_keys`], the bar before, Shift+↓ down to the last staff, Delete,
/// *Format → Measure properties…*, one row down.
fn pickup_keys() -> Vec<(char, Modifiers)> {
    let plain = Modifiers::default();
    let alt = Modifiers { alt: true, ..plain };
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    let primary = Modifiers {
        primary: true,
        ..plain
    };
    vec![
        ('n', plain),
        ('n', plain),
        ('←', primary),
        ('↓', shift),
        ('↓', shift),
        ('↓', shift),
        ('\u{7f}', plain),
        ('o', alt),
        ('r', plain),
        ('↓', plain),
    ]
}

/// The *Measure properties…* dialog (F2.22b3, ADR-0066 precisions AH11, AH12) as *Pickup* is chosen
/// for the first bar: a quarter, not counted. The guides' *Pickups and other irregular measures*
/// section shows it.
fn record_bar_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    record_typed(bounds, list, context, &pickup_keys());
}

/// The score after it (F2.22b3, AH13, AH14): the pickup with its −, and the numbers of the systems.
/// The same section shows it.
fn record_score_window_pickup(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut keys = pickup_keys();
    keys.push(('\n', Modifiers::default()));
    record_typed(bounds, list, context, &keys);
}

/// Why a command did nothing (F2.22h, ADR-0066 precisions W1–W3): the bar repeat of
/// `score-window-repeat`, then N and C, a note written under the sign: refused, and the reason shows
/// at the bottom of the score. The guides' *When a command cannot be carried out* section shows it.
fn record_score_window_refusal(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let alt = Modifiers { alt: true, ..plain };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('a', alt),
        ('r', plain),
        ('r', plain),
        ('n', plain),
        ('c', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// A new project in the main window (F2.22e2, ADR-0068 AA6): the blank page and the notice that
/// offers the *Instruments…* dialog. The guides' *Instruments* section shows it.
fn record_empty_score(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let _ = new_project_window(bounds, list, context, &[]);
}

/// The *Instruments…* dialog (F2.22e2, ADR-0068 AA1): a new project, I, then a piano and two
/// violins added with the arrows and the space bar. The guides' *Instruments* section shows it.
fn record_instruments_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let position = |kind| {
        orchestra_core_model::InstrumentKind::ALL
            .iter()
            .position(|k| *k == kind)
            .unwrap_or(0)
    };
    let piano = position(orchestra_core_model::InstrumentKind::Piano);
    let violin = position(orchestra_core_model::InstrumentKind::Violin);
    let mut keys = vec![Key::Character("i".to_owned())];
    keys.extend(std::iter::repeat_n(Key::Named(NamedKey::ArrowDown), piano));
    keys.push(Key::Named(NamedKey::Space));
    let further = violin.saturating_sub(piano);
    keys.extend(std::iter::repeat_n(
        Key::Named(NamedKey::ArrowDown),
        further,
    ));
    keys.extend([Key::Named(NamedKey::Space), Key::Named(NamedKey::Space)]);
    let _ = new_project_window(bounds, list, context, &keys);
}

/// The dialog of an instrument's names (F2.22e3b, ADR-0068 AC8): a new project, I, a violin added
/// from the end of the list (three kinds before the last), then Tab twice to the list on the right and
/// the space bar. The guides' *Names* section shows it.
fn record_names_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let keys = [
        Key::Character("i".to_owned()),
        Key::Named(NamedKey::End),
        Key::Named(NamedKey::ArrowUp),
        Key::Named(NamedKey::ArrowUp),
        Key::Named(NamedKey::ArrowUp),
        Key::Named(NamedKey::Space),
        Key::Named(NamedKey::Space),
        Key::Named(NamedKey::Tab),
        Key::Named(NamedKey::Tab),
        Key::Named(NamedKey::Space),
    ];
    let _ = new_project_window(bounds, list, context, &keys);
}

/// The main window with a new project, laid out in `bounds`, after `keys` pressed and released in
/// turn without modifiers, the focus in the score, a layout after each; just opened without keys.
fn new_project_window(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
    keys: &[Key],
) -> MainWindow {
    let mut window = MainWindow::new(
        &context.faces,
        &theme(),
        &context.app_name,
        &context.window_texts,
    );
    window.layout(bounds, list);
    // The keys need the focus in the score; without keys it stays where a new project leaves it.
    // A focus set by the program is drawn as one from the keyboard, with its ring around the whole
    // view: not what a user sees after *New*, and on macOS, whose window has no menu bar, the ring
    // reaches the window's top (found by the CI in `screenshots_use_studio_dark`).
    if !keys.is_empty()
        && let Some(column) = window.notation().map(crate::NotationView::column)
    {
        let _ = window.ui_mut().set_focus(Some(column), list);
    }
    for key in keys {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            window.input(
                &InputEvent::Key {
                    key: key.clone(),
                    physical: orchestra_ui::PhysicalKey::Other,
                    state,
                    repeat: false,
                    modifiers: Modifiers::default(),
                },
                list,
            );
        }
        window.layout(bounds, list);
    }
    window
}

/// The *Key signature…* dialog (F2.22d2b, ADR-0066 precisions V9, Q1): `score-window`, a click on
/// the second bar's first chord, N twice, Alt+A, K (*Add → Key signature…*), then ↓: from the
/// score's G major to D major. The guides' *Key signatures* section shows it.
fn record_key_dialog(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let plain = Modifiers::default();
    let alt = Modifiers { alt: true, ..plain };
    let keys = [
        ('n', plain),
        ('n', plain),
        ('a', alt),
        ('k', plain),
        ('↓', plain),
    ];
    record_typed(bounds, list, context, &keys);
}

/// `score-window`, a click on the second bar's first chord, the focus in the score (the notation
/// view's actions work while it is there, ADR-0048 AM3, as after the click a user makes), then
/// `keys` pressed and released in turn, each a character with its modifiers (a line feed stands
/// for the Enter key, F2.22d1, U+007F for Delete, and the arrows →, ← and ↓ for their keys, F2.22d2a), with a layout after
/// each as the event loop does. Shared by the scenes of note input.
fn record_typed(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
    keys: &[(char, Modifiers)],
) {
    let mut window = score_window(bounds, list, context);
    if let Some((cell, _, chords)) = selection_picks(&window)
        && let Some(&chord) = chords.first()
    {
        window.score_click(ScoreClick {
            hit: Some(ScoreHit {
                object: Some(chord),
                cell,
            }),
            toggle: false,
            extend: false,
        });
    }
    if let Some(column) = window.notation().map(crate::NotationView::column) {
        let _ = window.ui_mut().set_focus(Some(column), list);
    }
    type_keys(&mut window, bounds, list, keys);
    finish_typed(&mut window, bounds, list);
}

/// Presses and releases `keys` in turn in `window`, each a character with its modifiers (see
/// [`record_typed`] for the characters that stand for named keys; also ↑, ↖ for Home and U+001B for
/// Escape), with a layout after each as the event loop does.
fn type_keys(
    window: &mut MainWindow,
    bounds: Rect,
    list: &mut DisplayList,
    keys: &[(char, Modifiers)],
) {
    for &(c, modifiers) in keys {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            window.input(
                &InputEvent::Key {
                    key: match c {
                        '\n' => Key::Named(NamedKey::Enter),
                        '→' => Key::Named(NamedKey::ArrowRight),
                        '←' => Key::Named(NamedKey::ArrowLeft),
                        '\u{7f}' => Key::Named(NamedKey::Delete),
                        '↓' => Key::Named(NamedKey::ArrowDown),
                        '↑' => Key::Named(NamedKey::ArrowUp),
                        '↖' => Key::Named(NamedKey::Home),
                        '\u{1b}' => Key::Named(NamedKey::Escape),
                        _ => Key::Character(c.to_string()),
                    },
                    physical: orchestra_ui::PhysicalKey::Other,
                    state,
                    repeat: false,
                    modifiers,
                },
                list,
            );
        }
        // The text of a plain key follows it, as the system sends it: only a text field takes it.
        if !c.is_control() && !"→←↓↑↖".contains(c) && modifiers == Modifiers::default() {
            window.input(&InputEvent::Text(c.to_string()), list);
        }
        window.layout(bounds, list);
    }
}

/// What every typed scene ends with: no modifier held, no focus ring, every system placed.
fn finish_typed(window: &mut MainWindow, bounds: Rect, list: &mut DisplayList) {
    // The modifiers of the last key are let go, as a user would: a held Alt would keep the menus'
    // letters underlined in the picture (ADR-0048 AM10).
    window.input(
        &InputEvent::ModifiersChanged {
            modifiers: Modifiers::default(),
        },
        list,
    );
    window.layout(bounds, list);
    // The focus goes again, so no focus ring shows (as in the other scenes of the score: the ring
    // would fall on the corner pixel `screenshots_use_studio_dark` checks); the caret is the
    // window's state and stays drawn.
    let _ = window.ui_mut().set_focus(None, list);
    window.finish_view(list);
    window.layout(bounds, list);
}

/// The theme of every screenshot: Studio's dark half (ADR-0041 S3, which amends ADR-0014 §7 and
/// ADR-0037 T10 on the owner's request), with the default score paper, the light half's
/// (ADR-0062 SP2): what a new user sees in the dark interface. Only the scenes that show the score
/// (or the engraving) draw paper and ink, so the other scenes are unchanged by it.
#[must_use]
pub fn theme() -> Theme {
    BuiltInTheme::Studio
        .pair()
        .drawn(Appearance::Dark, ScorePaper::default())
}

/// The theme of `score-window-dark-paper` (F2.21c1): Studio's dark half with its own dark paper,
/// the *Dark* choice of the Appearance section (ADR-0062).
fn dark_paper_theme() -> Theme {
    BuiltInTheme::Studio
        .pair()
        .drawn(Appearance::Dark, ScorePaper::Dark)
}

/// The main window with the demonstration score on the dark paper (F2.21c1): the same picture as
/// `score-window`, drawn with [`dark_paper_theme`] so the guides can show both papers side by side.
fn record_score_window_dark_paper(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
) -> Theme {
    record_score_window(bounds, list, context);
    dark_paper_theme()
}

/// Draws `scene` into a new image with `renderer` (reuse one renderer for the whole catalogue: it
/// keeps its scratch buffers).
///
/// # Complexity
/// One full frame: O(commands + device pixels).
///
/// # Errors
/// [`ScreenshotError::Size`] for a bad catalogue entry, [`ScreenshotError::Setup`] if the fonts or
/// the texts cannot be read, [`ScreenshotError::Draw`] if the renderer rejects the image.
pub fn render(scene: &Scene, renderer: &mut CpuRenderer) -> Result<Image, ScreenshotError> {
    let (width, height) = scene.device_size()?;
    let context = SceneContext::new()?;
    let mut list = DisplayList::new();
    let bounds = Rect::from_origin_size(0.0, 0.0, scene.width, scene.height);
    // The theme to draw with: the catalogue's, or the one a themed scene answers (see `Record`).
    let drawn_with = match scene.record {
        Record::Plain(record) => {
            record(bounds, &mut list, &context);
            theme()
        }
        Record::Themed(record) => record(bounds, &mut list, &context),
    };
    renderer
        .render_to_image(&list, &drawn_with, width, height, SCALE)
        .map_err(|error| ScreenshotError::Draw {
            scene: scene.name,
            error,
        })
}

/// What can go wrong while rendering a screenshot. Exhaustive (ADR-0034 D2). The messages are for
/// developers (the tool is never shown to users), so they are English and not translated.
#[derive(Debug, Clone, PartialEq)]
pub enum ScreenshotError {
    /// A catalogue entry whose size is not a positive, representable number of device pixels.
    Size {
        /// The scene's name.
        scene: &'static str,
        /// Its logical width.
        width: f32,
        /// Its logical height.
        height: f32,
    },
    /// The bundled faces or the en-US catalogue could not be read (never with the files in the
    /// binary; a typed error because library code does not panic).
    Setup {
        /// The underlying error's message.
        detail: String,
    },
    /// The renderer failed, or the PNG encoder did.
    Draw {
        /// The scene's name.
        scene: &'static str,
        /// The drawing module's error.
        error: DrawError,
    },
}

impl fmt::Display for ScreenshotError {
    /// One English line naming the scene.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size {
                scene,
                width,
                height,
            } => write!(
                f,
                "scene `{scene}`: size {width} × {height} at scale {SCALE} is not a valid image"
            ),
            Self::Setup { detail } => write!(f, "the fonts or texts of the scenes: {detail}"),
            Self::Draw { scene, error } => write!(f, "scene `{scene}`: {error}"),
        }
    }
}

impl std::error::Error for ScreenshotError {
    /// The drawing error, when there is one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Size { .. } | Self::Setup { .. } => None,
            Self::Draw { error, .. } => Some(error),
        }
    }
}
