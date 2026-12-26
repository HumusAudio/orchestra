// SPDX-License-Identifier: GPL-3.0-or-later

//! # orchestra-ui — the user interface
//!
//! ## Purpose
//! Present the single model through its views — **notation**, **DAW** (always the unrolled
//! timeline, linked to the score) and **video** — and turn user input into model commands.
//!
//! ## Responsibilities (planned; no GUI toolkit, see ADR-0012)
//! - Draw the geometry produced by `orchestra-notation-layout` and the DAW timeline, incrementally,
//!   with a software rendering fallback when no GPU is available.
//! - Our own widgets, layout, focus, text editing and menus (ADR-0012: no GUI toolkit), built on
//!   low-level blocks behind our traits: `winit` (windows, input, IME), `softbuffer`/`wgpu`
//!   (presenting), `tiny-skia` (drawing; a GPU renderer is postponed, ADR-0042/ADR-0043), our
//!   text shaping, `accesskit` (every widget
//!   publishes an accessibility node from day one), `rfd` (native file dialogs).
//! - Bundled fonts: same look and behaviour on every platform, while
//!   respecting system conventions (primary modifier Ctrl/Cmd, global menu bar on macOS, native
//!   file dialogs) through `platform/` modules behind traits.
//! - Themes from the first widget (ADR-0014, ADR-0037): widgets and renderers read only semantic
//!   colour and shape tokens of the active theme, never literal values. Ten built-in light/dark
//!   pairs (Studio by default) and custom themes stored as overrides of a built-in pair; the mode
//!   follows the operating system or is forced light or dark. Implemented in the private module
//!   `theme`, re-exported at the root.
//! - The operating system's light/dark preference and its changes (ADR-0014 §5, ADR-0038), in the
//!   private module `platform` behind the trait `SystemAppearanceSource`: the XDG desktop portal
//!   on Linux, `winit` on Windows and macOS (fed by the window's event loop). The window follows
//!   the changes while the program runs.
//! - The only logo is `assets/logo/orchestra-logo.svg`, recoloured per theme, never reshaped.
//! - Drawing through a display list of themed commands in segments, redrawn only where damaged,
//!   with a `tiny-skia` backend that also renders headless into an image (ADR-0039, private module
//!   `draw`), and encodes an image as PNG for `cargo xtask screenshots` (ADR-0041).
//! - The window and the event loop on `winit` + `softbuffer` (ADR-0040, private module `window`):
//!   frames on demand, our own input events with an abstract primary modifier, scale and resize;
//!   the interface implements `WindowApp` and never sees `winit`.
//! - Actions and shortcuts (ADR-0048, private module `action`): one registry for the whole
//!   program, with contexts, default shortcuts per platform and the user's own; keys no widget
//!   handles run the actions, and the standard editing actions ask the focused field first.
//! - Menus (ADR-0048 AM9–AM12, F2.11d2a): one menu model, drawn menus with their keyboard,
//!   pointer and submenus, context menus, the shortcuts written in each platform's style.
//! - Every visible string comes from `orchestra-i18n`; none is written in the code.
//! - The user's languages from the system (ADR-0053 LR2, F2.13), in the private module `platform`
//!   behind the trait `LanguageSource`, through `sys-locale`: what *System language* means.
//!
//! - Engraved notation into the display list (`record_items`, F2.17b): the items of
//!   `orchestra-notation-layout` become glyph runs of Bravura and rectangles (ADR-0056 EG7).
//!
//! ## What this crate must NOT do
//! - Keep its own copy of musical data: view state (zoom, scroll, selection) only.
//! - Modify the model other than through commands.
//!
//! ## Allowed dependencies
//! `orchestra-core-time`, `orchestra-core-model`, `orchestra-playback`, `orchestra-notation-layout`,
//! `orchestra-i18n`, `orchestra-video`. External: `zbus` and `futures-lite` on Linux only, for the
//! desktop portal (ADR-0038 S2).

#![forbid(unsafe_code)]
// No panicking index in library code (CLAUDE.md §4; owner's decision of the sixth codebase review,
// P1.3, extending SCALETTA F0.16's choice for core-time and core-model to every library crate):
// `v[i]` panics when `i` is out of range, so use `get` and handle `None`, or iterate. Tests are
// exempt through clippy.toml.
#![deny(clippy::indexing_slicing)]

mod action;
mod draw;
mod platform;
mod score;
mod theme;
mod widget;
mod window;

// The theme system (ADR-0014, ADR-0037), re-exported at the root as ADR-0034 D1 requires.
pub use theme::builtin::BuiltInTheme;
pub use theme::color::Color;
pub use theme::contrast::{
    CONTRAST_PAIRS, ContrastFailure, ContrastKind, ContrastPair, EXEMPT_TOKENS, contrast_ratio,
    relative_luminance,
};
pub use theme::custom::{CustomTheme, Override};
pub use theme::density::{Density, Spacing};
pub use theme::mode::{Appearance, ScorePaper, ThemeMode};
pub use theme::pair::{PAGE_TOKENS, ThemePair};
pub use theme::text::{
    Family, FamilyToken, MAX_TEXT_SIZE, MIN_TEXT_SIZE, SizeToken, Typography, Weight,
};
pub use theme::token::{ColorToken, Shape, ShapeToken, Theme};

// The drawing abstraction (ADR-0039), re-exported like the theme system.
pub use draw::Renderer;
pub use draw::damage::Damage;
pub use draw::geometry::{Point, Rect, RoundedRect, Transform};
pub use draw::image::{DrawError, Image, ImageId};
pub use draw::list::{DisplayList, PathBuilder, Recorder, SegmentId};
pub use draw::paint::{FillRule, LineCap, LineJoin, Paint, StrokeStyle};
pub use draw::skia::CpuRenderer;

// Engraved items into the display list (F2.17b, ADR-0056 EG7).
pub use score::{record_items, record_items_where};

// Who draws the window's frame (ADR-0049 TB1, TB2, F2.11b2): the system or our title bar.
pub use platform::decorations::{Decorations, button_layout, decorations};
pub use platform::dialog::{ButtonOrder, button_order, system_button_order};
// The system's file choosers (ADR-0050 DG4, F2.12a5a).
pub use platform::file_chooser::{FileChoice, FileRequest, FileRequestKind};

// The system's menu bar (ADR-0048 AM9, F2.11e1): a description on every platform, `muda` on macOS.
pub use platform::menu::{SystemCommand, SystemItem, SystemMenu, SystemTexts};
#[cfg(target_os = "macos")]
pub use platform::menu::{SystemMenuError, build_system_menu};

// The user's languages from the system (ADR-0053 LR2, F2.13).
pub use platform::language::{FixedLanguages, LanguageSource, SystemLanguages};
// The clipboard (ADR-0047 TF12).
pub use platform::clipboard::{ClipboardError, ClipboardSource, MemoryClipboard};

// Actions and shortcuts (ADR-0048, F2.11d1).
pub use action::label::{KeyName, KeyNames, modifier_label};
pub use action::registry::{
    ActionId, ActionSpec, ActionState, Context, Defaults, EditRole, LoadWarning, Registry,
    RegistryError,
};
pub use action::shortcut::{Platform, Shortcut, ShortcutError, ShortcutKey};
pub use action::text::ShortcutTextError;

// The window and the event loop (ADR-0040), re-exported like the rest.
pub use widget::access::{
    AccessAction, AccessActionKind, AccessInfo, AccessRole, AccessUpdate, RUN_CHARACTERS,
    ScrollInfo, TextInfo,
};
pub use widget::button::{Button, ButtonKind};
pub use widget::capture::ShortcutCapture;
pub use widget::choice::{DropDown, ListBox, RadioGroup};
pub use widget::color_picker::{ColorPicker, Hsv, PickerPart};
pub use widget::dialog::{
    ButtonRole, DialogButton, DialogKind, DialogSpec, LARGE_MIN_SIZE as DIALOG_LARGE_MIN_SIZE,
    LARGE_SIZE as DIALOG_LARGE_SIZE, LOGO_SIDE as DIALOG_LOGO_SIDE, LargeDialog,
    MAX_WIDTH as DIALOG_MAX_WIDTH, MIN_WIDTH as DIALOG_MIN_WIDTH,
};
pub use widget::edit::keys::{Direction, EditAction, EditConvention, Unit, edit_action};
pub use widget::edit::{EditResponse, TextEditor};
pub use widget::field::TextField;
pub use widget::label::Label;
pub use widget::layout::{
    Align, Axis, Constraints, Flex, Grid, LayoutProps, Length, Size, Space, Stack, Track,
};
pub use widget::logo::Logo;
pub use widget::menu::{MenuItem, MenuModel, MenuRole};
pub use widget::popup::{Popup, PopupSide};
pub use widget::scroll::ScrollArea;
pub use widget::slider::Slider;
pub use widget::splitter::Splitter;
pub use widget::swatch::{Swatch, SwatchButton};
pub use widget::titlebar::{TitleBarSpec, WindowButton, WindowButtonNames};
pub use widget::toggle::{Toggle, ToggleKind};
pub use widget::tree::{
    AsAny, EventCx, Handled, LayoutCx, MAX_WIDGET_IMAGES, RecordCx, ScrollDirection, Widget,
    WidgetEvent, WidgetId,
};
pub use widget::ui::{TOAST_TIME, TextInput, Ui, UiError};
pub use window::input::{
    ButtonState, FineModifier, ImeEvent, InputEvent, Key, Modifiers, NamedKey, PhysicalKey,
    PointerButton, WheelDelta, WindowState,
};
pub use window::pointer::PointerShape;
pub use window::{
    ResizeEdge, WindowApp, WindowError, WindowOptions, WindowRequest, WindowWaker, run,
};

// The system's light/dark preference (ADR-0014 §5, ADR-0038), re-exported like the theme system.
pub use platform::appearance::{
    AppearanceCallback, AppearanceWatch, SystemAppearanceError, SystemAppearanceSource,
};
