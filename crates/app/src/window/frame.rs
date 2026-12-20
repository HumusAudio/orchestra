// SPDX-License-Identifier: GPL-3.0-or-later

//! The main window's frame: the actions, the menu bar or our title bar, the score area (see the
//! parent module).

use orchestra_ui::{Context, Decorations, Platform, TitleBarSpec};
use orchestra_ui::{LayoutProps, Length, Ui, WidgetId};

use super::{WindowMessage, WindowTexts};
use crate::actions::{self, ActionIds, ActionTexts};
use crate::notation::ScoreArea;

/// The window's frame (F2.11d2b): the program's actions handed to `ui` first (the context menus
/// and the bar name them, F2.11d1, F2.11d2a), the menu bar along the top, and below it the score
/// area (F2.21a1), filling the rest of the window. Returns the actions, the bar and the area.
pub(super) fn frame_window(
    ui: &mut Ui<WindowMessage>,
    frame: &Frame<'_>,
) -> (Option<ActionIds>, Option<WidgetId>, WidgetId) {
    let texts = &frame.texts.actions;
    let (actions, notation) = attach_actions(ui, texts).unzip();
    let menu_bar = add_menu_bar(ui, actions.as_ref(), frame);
    (actions, menu_bar, score_area(ui, notation.flatten()))
}

/// Adds the score area ([`ScoreArea`]) as the last child of the window's root, under the menu bar
/// or our title bar, filling the rest of the window, and answers it. Once, with the frame: unlike
/// the demonstration's content before F2.21a1, it holds no text, so a change of language leaves
/// it alone (the notation view of F2.21a2 is built from the document, ADR-0053 LR1). The area
/// opens the notation view's context of shortcuts, `notation` (F2.21c2b1).
fn score_area(ui: &mut Ui<WindowMessage>, notation: Option<Context>) -> WidgetId {
    let fill = LayoutProps::default()
        .width(Length::Fill(1.0))
        .height(Length::Fill(1.0));
    let window_root = ui.root();
    // `add` fails only for an unknown parent: the root always exists.
    ui.add(window_root, ScoreArea::new(notation), fill)
        .unwrap_or(window_root)
}

/// What frames the main window: its texts, its title, who draws its frame.
pub(super) struct Frame<'a> {
    /// The window's texts.
    texts: &'a WindowTexts,
    /// The window's title (the program's name).
    title: &'a str,
    /// Who draws the window's frame (ADR-0049 TB1).
    decorations: Decorations,
    /// GNOME's `button-layout`, if the program read it (F2.11b3).
    button_layout: Option<&'a str>,
}

impl<'a> Frame<'a> {
    /// The frame of a window titled `title` with `texts`, whose frame `decorations` draws, with
    /// the buttons of `button_layout` in our title bar.
    pub(super) const fn new(
        texts: &'a WindowTexts,
        title: &'a str,
        decorations: Decorations,
        button_layout: Option<&'a str>,
    ) -> Self {
        Self {
            texts,
            title,
            decorations,
            button_layout,
        }
    }
}

/// Adds the menu bar at the top of the window (F2.11d2b), on Linux and Windows only: macOS shows
/// the system's bar through `muda` (F2.11e).
/// `None` without the actions or on macOS.
fn add_menu_bar(
    ui: &mut Ui<WindowMessage>,
    actions: Option<&ActionIds>,
    frame: &Frame<'_>,
) -> Option<WidgetId> {
    if Platform::CURRENT == Platform::MacOs {
        return None;
    }
    let model = actions::menu_bar(actions?, &frame.texts.actions);
    let root = ui.root();
    // Where the system draws no frame, the menus go into our own title bar (ADR-0049 TB5), with
    // the buttons GNOME's `button-layout` asks for (F2.11b3; only Close by default).
    if let Decorations::Own = frame.decorations {
        let spec = TitleBarSpec::from_setting(
            frame.button_layout,
            frame.title.to_owned(),
            frame.texts.window_buttons.clone(),
        );
        return ui.add_title_bar(root, &model, &spec).ok();
    }
    ui.add_menu_bar(
        root,
        &model,
        LayoutProps::default().width(Length::Fill(1.0)),
    )
    .ok()
}

/// Hands the program's actions and their shortcuts to `ui` (F2.11d1), with their names and the
/// keys' names in the interface's language (F2.11d2a), and returns their indices. Their tables
/// are checked by the tests on the three platforms; if they were wrong anyway, the window
/// runs without shortcuts and menus (`None`) rather than not at all. Also answers the notation
/// view's context in the registry (F2.21c2b1), for the score area.
fn attach_actions(
    ui: &mut Ui<WindowMessage>,
    texts: &ActionTexts,
) -> Option<(ActionIds, Option<Context>)> {
    let (mut registry, ids) = actions::registry(Platform::CURRENT).ok()?;
    texts.apply(&mut registry);
    let notation = actions::notation_context(&registry);
    ui.set_actions(registry, WindowMessage::Action);
    Some((ids, notation))
}
