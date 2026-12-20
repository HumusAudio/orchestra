// SPDX-License-Identifier: GPL-3.0-or-later

//! The event loop's handler (ADR-0040): owns the window, the surface, the frame and the display
//! list, translates `winit`'s events into ours for the [`WindowApp`], draws frames on demand, and
//! follows the system's light/dark preference (`super::appearance`).

use std::num::NonZeroU32;
use std::rc::Rc;

use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalSize};
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::window::{Fullscreen, Window, WindowId};

use super::appearance::{ShellEvent, ThemeState, appearance_from_winit};
use super::input::{self, ButtonState, InputEvent, Modifiers, WindowState};
use super::order::open_in_order;
use super::pointer::{self, PointerShape};
use super::present::{CopyPlan, copy_region, copy_whole, softbuffer_rect};
use super::{WindowApp, WindowError, WindowOptions, WindowRequest};
use crate::draw::device::DeviceRegions;
use crate::platform::appearance::{Reporter, SystemObservation, observe_system};
use crate::platform::file_chooser::{FileChooser, system::SystemChooser};
use crate::platform::menu::{SystemMenuHost, install as install_system_menu};
use crate::{AppearanceWatch, CpuRenderer, DisplayList, Image, Point, Rect, Renderer};

/// The window and what draws into it, once it exists.
struct Open {
    /// The window. `Rc` because the surface holds it too.
    window: Rc<Window>,
    /// `softbuffer`'s connection to the display; kept alive with the surface.
    _context: Context<Rc<Window>>,
    /// Where the frame is presented.
    surface: Surface<Rc<Window>, Rc<Window>>,
    /// Our full frame in device pixels (ADR-0040 W4); `None` while the window has no area.
    frame: Option<Image>,
    /// Device pixels per logical pixel.
    scale: f64,
    /// AccessKit's adapter (ADR-0045 WA5), created before the window was shown (W7).
    access: accesskit_winit::Adapter,
    /// The pointer's shape last given to the system (F2.09e). A new window starts with the
    /// arrow (`winit`'s default), so this starts as [`PointerShape::Default`] and the system is
    /// called only when the app's answer differs.
    shape: PointerShape,
    /// What the input method was last told (F2.10c2): `None` while it is off. A new window starts
    /// with it off (`winit`'s default), so this starts as `None` and the system is called only
    /// when the app's answer differs.
    ime: Option<crate::TextInput>,
    /// The window's state last told to the app (ADR-0049 TB6, F2.11b2): `None` until it is
    /// told the first time, right after the window opens.
    state: Option<WindowState>,
}

/// The handler of the event loop.
pub(crate) struct Shell<A> {
    /// What the window shows.
    app: A,
    /// The options it was started with.
    options: WindowOptions,
    /// The theme in use: the pair and mode of the options, and the half the system selects.
    theme: ThemeState,
    /// The way into our own event loop from other threads (ADR-0040 W3); a clone goes into the
    /// appearance callback.
    proxy: EventLoopProxy<ShellEvent>,
    /// The observation of the system's preference, started in the first `resumed` and kept for
    /// the whole session: dropping it would stop the changes (ADR-0038 S1).
    appearance: Option<AppearanceWatch>,
    /// Where `winit`'s `ThemeChanged` is passed on (Windows, macOS: ADR-0038 S3); `None` on Linux,
    /// where the portal's thread reports by itself, and before the first `resumed`.
    appearance_feed: Option<Reporter>,
    /// What to draw.
    list: DisplayList,
    /// How to draw it.
    renderer: CpuRenderer,
    /// The window, once created (`winit` creates windows only after `resumed`).
    open: Option<Open>,
    /// The modifiers held, kept to attach them to key events.
    modifiers: Modifiers,
    /// The pointer's last position, logical pixels, for button events.
    pointer: Point,
    /// The click series in progress, for double clicks (ADR-0046 V4).
    clicks: input::ClickCounter,
    /// `true` when the system said the window's pixels on screen may be lost (it became visible
    /// again): the next frame copies the whole frame (`CopyPlan::choose`), then this is reset.
    pixels_lost: bool,
    /// The damage rectangles for `present_with_damage`, reused from frame to frame.
    present_rects: Vec<softbuffer::Rect>,
    /// The error that stopped the loop, returned by [`super::run`].
    pub(crate) error: Option<WindowError>,
    /// The system's menu bar once installed (macOS, F2.11e1); `None` elsewhere.
    system_menu: Option<Box<dyn SystemMenuHost>>,
    /// The changed states the app hands on after a batch, reused from batch to batch.
    menu_updates: Vec<(crate::ActionId, crate::ActionState)>,
    /// Who starts the system's file choosers (ADR-0050 DG4, F2.12a5a).
    chooser: Box<dyn FileChooser>,
    /// `true` from the start of a file chooser until its answer arrives: the window then starts
    /// no other one and ignores the requests to close it (choice 4 of F2.12a5a; see
    /// `crate::platform::file_chooser`).
    choosing: bool,
    /// The half of the theme last told to the app ([`InputEvent::Appearance`], F2.12b1); `None`
    /// before the first time.
    told_appearance: Option<crate::Appearance>,
    /// The title the window was last given (F2.12a5b): the one it opened with, then the app's
    /// ([`WindowApp::title`]) whenever it changed. Kept so the system is told only of changes.
    title: String,
}

impl<A: WindowApp> Shell<A> {
    /// A handler for `app`, with no window yet. `proxy` belongs to the event loop that will run it.
    pub(crate) fn new(app: A, options: WindowOptions, proxy: EventLoopProxy<ShellEvent>) -> Self {
        let renderer = CpuRenderer::new(options.faces.clone());
        let title = options.title.clone();
        Self {
            app,
            theme: ThemeState::new(&options.pair, options.mode, options.paper),
            options,
            proxy,
            appearance: None,
            appearance_feed: None,
            list: DisplayList::new(),
            renderer,
            open: None,
            modifiers: Modifiers::default(),
            pointer: Point::default(),
            clicks: input::ClickCounter::default(),
            pixels_lost: false,
            present_rects: Vec::new(),
            error: None,
            system_menu: None,
            menu_updates: Vec::new(),
            chooser: Box::new(SystemChooser),
            choosing: false,
            title,
            told_appearance: None,
        }
    }

    /// Stops the loop with `error`.
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: WindowError) {
        self.error = Some(error);
        event_loop.exit();
    }

    /// Starts observing the system's preference (ADR-0038) and takes its first answer, before the
    /// window exists, so the first frame already has the right half of the pair.
    ///
    /// On Linux this waits at most 250 ms for the portal (ADR-0038 S5); on Windows and macOS the
    /// answer is `winit`'s, read here and at once. Every later change arrives as a
    /// [`ShellEvent::SystemAppearance`] through the proxy (`user_event`).
    fn start_appearance(&mut self, event_loop: &ActiveEventLoop) {
        let proxy = self.proxy.clone();
        let SystemObservation { watch, feed } = observe_system(
            event_loop.system_theme().map(appearance_from_winit),
            Box::new(move |value| {
                // Fails only when the event loop has already ended, that is while the program is
                // closing: there is no window left to theme, so the change is rightly dropped.
                let _closed = proxy.send_event(ShellEvent::SystemAppearance(value));
            }),
        );
        // At start-up, before the first frame: that frame draws everything anyway, so whether
        // the half changed does not matter here.
        let _ = self.theme.set_system(watch.current());
        self.appearance = Some(watch);
        self.appearance_feed = feed;
    }

    /// Applies a new answer of the system: when the half to draw with changes, everything is
    /// damaged and a frame is requested (ADR-0037 T6). Layout does not depend on colours, so
    /// nothing is re-recorded.
    fn apply_system_appearance(&mut self, system: Option<crate::Appearance>) {
        if self.theme.set_system(system) {
            self.list.damage_all();
            if let Some(open) = self.open.as_ref() {
                open.window.request_redraw();
            }
        }
    }

    /// Creates the window (invisible), its surface and the first frame, then shows it (W7).
    fn open_window(&mut self, event_loop: &ActiveEventLoop) -> Result<(), WindowError> {
        // The app's title if it has one already (F2.12a5b: "Untitled — Orchestra"), so the window
        // never shows the options' title for a moment before changing it.
        if let Some(title) = self.app.title() {
            title.clone_into(&mut self.title);
        }
        let attributes = Window::default_attributes()
            .with_title(self.title.clone())
            .with_inner_size(LogicalSize::new(
                f64::from(self.options.width),
                f64::from(self.options.height),
            ))
            // Where the system draws no frame the app draws its own title bar (ADR-0049 TB1): the
            // window then asks for none, so no frame of winit's own is drawn around ours.
            .with_decorations(self.options.decorations == crate::Decorations::System)
            .with_visible(false);
        let (window, surface) = open_in_order(
            || {
                event_loop
                    .create_window(attributes)
                    .map(Rc::new)
                    .map_err(|error| WindowError::CreateWindow {
                        detail: error.to_string(),
                    })
            },
            // The setup hook (ADR-0040 W7): the surface and AccessKit's adapter, which panics if
            // the window was ever shown, so it is created here, between creation and showing.
            |window| -> Result<_, WindowError> {
                let context =
                    Context::new(Rc::clone(window)).map_err(|error| surface_error(&error))?;
                let surface = Surface::new(&context, Rc::clone(window))
                    .map_err(|error| surface_error(&error))?;
                let access = accesskit_winit::Adapter::with_event_loop_proxy(
                    event_loop,
                    window,
                    self.proxy.clone(),
                );
                Ok((context, surface, access))
            },
        )?;
        let (context, surface, access) = surface?;
        // The system may have changed between `system_theme()` and the window's creation, and no
        // `ThemeChanged` is promised for that moment: the window's own theme (Windows, macOS,
        // which follow the system because we never call `set_theme`) closes the gap. A repeat is
        // dropped by the reporter. On Linux there is no feed, and `winit` would only echo what the
        // application set.
        if let (Some(feed), Some(theme)) = (self.appearance_feed.as_ref(), window.theme()) {
            feed.answer(Some(appearance_from_winit(theme)));
        }
        // A half chosen by hand in the settings (F2.12a4a, ADR-0050 DG9): the system's decorations
        // take it too, after the system's own answer was read above (forcing a half first would
        // hide it). With *System* nothing is forced.
        let forced = forced_theme(self.theme.mode());
        if forced.is_some() {
            window.set_theme(forced);
        }
        // The system's clipboard, one for the whole session (ADR-0047 TF12): connected here, once
        // the display server is known to be there, and handed to the application before its
        // first layout. Without one (the error says why, for developers only) the application
        // keeps its in-memory clipboard and everything else works.
        if let Ok(clipboard) = crate::platform::clipboard::system::SystemClipboard::new() {
            self.app.attach_clipboard(Box::new(clipboard));
        }
        // The app's threads wake the loop through this (ADR-0054 AR1), before anything they
        // could be asked to do: the first layout comes after.
        self.app
            .attach_waker(super::WindowWaker::new(self.proxy.clone()));
        let scale = window.scale_factor();
        let size = window.inner_size();
        self.open = Some(Open {
            window,
            _context: context,
            surface,
            frame: None,
            scale,
            access,
            shape: PointerShape::Default,
            ime: None,
            state: None,
        });
        self.resize(size)?;
        Ok(())
    }

    /// Tells the app the window's state (ADR-0049 TB6, TB8) if it changed since it was last told:
    /// maximised, full screen. `winit` has no event for either, but both change the window's size,
    /// so this runs after every resize (and the first one, when the window opens).
    fn sync_window_state(&mut self) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let state = WindowState {
            maximized: open.window.is_maximized(),
            fullscreen: open.window.fullscreen().is_some(),
        };
        if open.state == Some(state) {
            return;
        }
        open.state = Some(state);
        self.deliver(&InputEvent::WindowState(state));
    }

    /// Adapts to a new size or scale (W6): reallocates the frame, resizes the surface, asks the
    /// app to lay the interface out again, and damages everything.
    fn resize(&mut self, size: PhysicalSize<u32>) -> Result<(), WindowError> {
        let Some(open) = self.open.as_mut() else {
            return Ok(());
        };
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            // Minimised or zero-sized: nothing to draw until it has an area again.
            open.frame = None;
            return Ok(());
        };
        open.surface
            .resize(width, height)
            .map_err(|error| surface_error(&error))?;
        open.frame = Some(Image::new(size.width, size.height).map_err(WindowError::Draw)?);
        let bounds = Rect::new(
            0.0,
            0.0,
            input::to_logical(f64::from(size.width), open.scale),
            input::to_logical(f64::from(size.height), open.scale),
        );
        self.app.layout(bounds, &mut self.list);
        self.list.damage_all();
        open.window.request_redraw();
        // A new layout may have moved a widget under the pointer (a divider placed elsewhere), and
        // the caret with its field.
        self.sync_pointer();
        self.sync_text_input();
        // Maximising and full screen show as a resize (no event of their own in winit).
        self.sync_window_state();
        Ok(())
    }

    /// Gives the system the pointer shape the app asks for now (F2.09e), if it changed.
    ///
    /// # Why only on a change
    /// The question is asked after every event, pointer moves included (hundreds per second);
    /// `set_cursor` is a call into the display server on every platform (an X11 request, a
    /// Wayland `set_cursor` with a buffer from the cursor theme, a Win32 `SetCursor`, an `AppKit`
    /// call), so it is made only when the shape is not the one already shown.
    ///
    /// # When the pointer leaves the window and comes back
    /// Nothing special is needed: the shape is a property of the window, and the system shows it
    /// again when the pointer re-enters (`winit` keeps it per window on every platform). While the
    /// pointer is outside, the app answers the arrow (nothing hovered), so a drag that ended
    /// outside does not leave a resize shape waiting for the pointer's return.
    fn sync_pointer(&mut self) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let shape = self.app.pointer_shape();
        if shape != open.shape {
            open.window.set_cursor(pointer::to_winit(shape));
            open.shape = shape;
        }
    }

    /// Gives the system's input method what the app asks for now (ADR-0047 TF5, TF6; F2.10c2),
    /// if it changed: on while a widget that takes text has the focus, off otherwise; the caret's
    /// area for the candidate window; and the end of a composition the app asked to reset.
    ///
    /// # Why only on a change
    /// As for the pointer's shape: the question comes after every event, and each of these calls
    /// reaches the display server (an XIM request on X11, a `text-input-v3` commit on Wayland,
    /// an IMM call on Windows, an `AppKit` call on macOS). While typing, the caret moves at each
    /// key, so the area is sent at each key: a few per second.
    ///
    /// # How a reset is done
    /// `winit` 0.30 has no call to end a composition, so the input method is turned off and on
    /// again: every platform then ends the composition its own way (most commit it, some drop it)
    /// and sends `Disabled` and `Enabled`, which the field handles like any other.
    fn sync_text_input(&mut self) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let wanted = self.app.text_input();
        if wanted == open.ime {
            return;
        }
        let window = &open.window;
        match (open.ime, wanted) {
            (_, None) => window.set_ime_allowed(false),
            (old, Some(new)) => {
                match old {
                    None => window.set_ime_allowed(true),
                    Some(old) if old.reset != new.reset => {
                        window.set_ime_allowed(false);
                        window.set_ime_allowed(true);
                    }
                    Some(_) => {}
                }
                // Logical pixels, as all of our coordinates: `winit` converts with the window's
                // scale. X11 uses only the position (the caret's top left); the others use the
                // whole rectangle, so the candidates avoid covering the caret's line.
                let area = new.area;
                window.set_ime_cursor_area(
                    LogicalPosition::new(f64::from(area.x0), f64::from(area.y0)),
                    LogicalSize::new(
                        f64::from(area.width().max(1.0)),
                        f64::from(area.height().max(1.0)),
                    ),
                );
            }
        }
        open.ime = wanted;
    }

    /// Draws the damage into the frame and presents it (W4).
    fn paint(&mut self) -> Result<(), WindowError> {
        let Some(open) = self.open.as_mut() else {
            return Ok(());
        };
        let Some(frame) = open.frame.as_mut() else {
            return Ok(());
        };
        let damage = self.list.take_damage();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "scale factors are small numbers like 1, 1.25 or 2; f64 is only winit's type"
        )]
        let scale = open.scale as f32;
        let (width, height) = (frame.width(), frame.height());
        let regions = DeviceRegions::new(&damage, scale, width, height);
        self.renderer
            .render(&self.list, self.theme.theme(), &damage, scale, frame)
            .map_err(WindowError::Draw)?;
        let mut buffer = open
            .surface
            .buffer_mut()
            .map_err(|error| surface_error(&error))?;
        let plan = CopyPlan::choose(buffer.age(), &regions, width, height, self.pixels_lost);
        self.pixels_lost = false;
        match plan {
            CopyPlan::Whole => {
                copy_whole(frame, &mut buffer);
                buffer.present().map_err(|error| surface_error(&error))?;
            }
            CopyPlan::Damage => {
                self.present_rects.clear();
                for region in regions.iter() {
                    copy_region(frame, region, &mut buffer);
                    self.present_rects.extend(softbuffer_rect(region));
                }
                buffer
                    .present_with_damage(&self.present_rects)
                    .map_err(|error| surface_error(&error))?;
            }
        }
        Ok(())
    }

    /// Hands an input event to the app (the segments it re-records damage the list), then updates
    /// the pointer's shape.
    fn deliver(&mut self, event: &InputEvent) {
        self.app.input(event, &mut self.list);
        // Every input event may change what is under the pointer or who captures it, and who
        // has the focus or where the caret is.
        self.sync_pointer();
        self.sync_text_input();
    }

    /// Carries out what the app asks of the window ([`WindowApp::take_window_request`]), every
    /// request until the app has none.
    fn apply_requests(&mut self, event_loop: &ActiveEventLoop) {
        while let Some(request) = self.app.take_window_request() {
            match request {
                // Not while a file chooser is open (choice 4 of F2.12a5a): its answer would have
                // nobody to go to. The interface's blocking layer keeps Quit from being chosen
                // then anyway; this guards the other ways.
                WindowRequest::Close => {
                    if !self.choosing {
                        event_loop.exit();
                    }
                }
                // Our title bar's close button (F2.12a5b): as the system's own.
                WindowRequest::RequestClose => self.ask_close(event_loop),
                WindowRequest::ToggleFullScreen => {
                    if let Some(open) = self.open.as_ref() {
                        // Borderless on the window's monitor (`None`): no change of video mode.
                        let full = open.window.fullscreen().is_some();
                        open.window
                            .set_fullscreen((!full).then_some(Fullscreen::Borderless(None)));
                    }
                }
                // Our title bar's requests (ADR-0049 TB6). Where the system draws the frame the
                // app has no title bar and never asks; a request anyway does what the system's
                // own buttons do, except dragging, which belongs to the system's title bar.
                WindowRequest::Drag => {
                    if let Some(open) = self.open.as_ref()
                        && self.options.decorations == crate::Decorations::Own
                    {
                        // Refused when the press it belongs to is too old or already released
                        // (the compositor's rule): then the window simply does not move.
                        let _refused = open.window.drag_window();
                    }
                }
                WindowRequest::ToggleMaximized => {
                    if let Some(open) = self.open.as_ref() {
                        open.window.set_maximized(!open.window.is_maximized());
                    }
                }
                WindowRequest::Minimize => {
                    if let Some(open) = self.open.as_ref() {
                        open.window.set_minimized(true);
                    }
                }
                WindowRequest::Resize(edge) => {
                    if let Some(open) = self.open.as_ref()
                        && self.options.decorations == crate::Decorations::Own
                    {
                        // Refused like a drag when its press is too old (the compositor's rule).
                        let _refused = open.window.drag_resize_window(resize_direction(edge));
                    }
                }
                WindowRequest::SetTheme { pair, mode, paper } => {
                    self.set_theme(&pair, mode, paper);
                }
                // Only where one is installed (macOS): dropping the old host after the new one is
                // in place keeps the bar from being empty in between (`init_for_nsapp` replaces
                // the application's main menu; the old `Menu` then has nothing to show).
                WindowRequest::RebuildSystemMenu => {
                    if self.system_menu.is_some() {
                        let old = self.system_menu.take();
                        self.install_system_menu();
                        drop(old);
                    }
                }
                WindowRequest::ShowWindowMenu { at } => {
                    if let Some(open) = self.open.as_ref() {
                        open.window.show_window_menu(LogicalPosition::new(
                            f64::from(at.x),
                            f64::from(at.y),
                        ));
                    }
                }
            }
        }
    }

    /// The user chose `pair` in `mode`, the score on `paper` ([`WindowRequest::SetTheme`],
    /// F2.12a4a, ADR-0062): the system's
    /// decorations are told the forced half (or none for *System*), and the window is redrawn
    /// when what it shows changed.
    ///
    /// # Back to *System* on Windows and macOS
    /// While a half was forced the system did not report its changes, so the last answer may be
    /// stale: after `set_theme(None)` the window's own theme (the system's again) is fed to the
    /// reporter, which drops it when it is the same as before. On Linux `winit` reports no theme
    /// and the portal never stopped reporting, so there is nothing to feed.
    fn set_theme(
        &mut self,
        pair: &crate::ThemePair,
        mode: crate::ThemeMode,
        paper: crate::ScorePaper,
    ) {
        let was = self.theme.mode();
        let changed = self.theme.set_choice(pair, mode, paper);
        if let Some(open) = self.open.as_ref() {
            let forced = forced_theme(mode);
            if was != mode {
                open.window.set_theme(forced);
                if forced.is_none()
                    && let (Some(feed), Some(theme)) =
                        (self.appearance_feed.as_ref(), open.window.theme())
                {
                    feed.answer(Some(appearance_from_winit(theme)));
                }
            }
            if changed {
                self.list.damage_all();
                open.window.request_redraw();
            }
        }
    }

    /// Sends AccessKit what changed in the interface, if an assistive technology is listening
    /// (WC6). The app is asked only then: without a listener its marks just wait (WC3).
    fn push_access(&mut self, full: bool) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let app = &mut self.app;
        let title = &self.options.title;
        open.access.update_if_active(|| {
            app.access_update(full).map_or_else(
                || crate::widget::access::window_only(title),
                crate::AccessUpdate::into_tree_update,
            )
        });
    }

    /// An AccessKit request (WC5, WC6).
    fn handle_access(&mut self, event: accesskit_winit::WindowEvent) {
        match event {
            accesskit_winit::WindowEvent::InitialTreeRequested => self.push_access(true),
            accesskit_winit::WindowEvent::ActionRequested(request) => {
                if let Some(action) = crate::widget::access::action_from(&request) {
                    self.app.access_action(action, &mut self.list);
                    // An assistive technology may have moved a widget under the pointer, or the
                    // focus and the caret.
                    self.sync_pointer();
                    self.sync_text_input();
                    self.push_access(false);
                    if !self.list.damage().is_empty()
                        && let Some(open) = self.open.as_ref()
                    {
                        open.window.request_redraw();
                    }
                }
            }
            accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
        }
    }

    /// Shows in the system's menu bar the states that changed in this batch (F2.11e1, AM2): asked
    /// of the app only while a system menu is installed, so Linux and Windows pay nothing.
    fn sync_system_menu(&mut self) {
        let Some(host) = self.system_menu.as_mut() else {
            return;
        };
        self.menu_updates.clear();
        self.app.take_menu_updates(&mut self.menu_updates);
        for &(action, state) in &self.menu_updates {
            host.update(action, state);
        }
    }

    /// Asks the app for its system menu and installs it (macOS, F2.11e1): at start-up, and again
    /// when the app asks for it to be rebuilt ([`WindowRequest::RebuildSystemMenu`], ADR-0053
    /// LR1). Nothing when the app has none; elsewhere `install` answers `None`.
    fn install_system_menu(&mut self) {
        let Some(menu) = self.app.system_menu() else {
            return;
        };
        // `muda` calls back on the main thread, but asks for a `Send + Sync` handler: the proxy
        // goes in behind a mutex, locked once per choice.
        let proxy = std::sync::Mutex::new(self.proxy.clone());
        self.system_menu = install_system_menu(&menu, move |action| {
            if let Ok(proxy) = proxy.lock() {
                // A closed loop has nobody to run the action for: nothing to do.
                let _closed = proxy.send_event(ShellEvent::MenuAction(action));
            }
        });
    }

    /// Starts the file chooser the app asks for, if any (ADR-0050 DG4, F2.12a5a): with our window
    /// as its parent, its answer sent back through the proxy as [`ShellEvent::FileChosen`]. One
    /// at a time: a request while one is open is dropped (the app's blocking layer prevents it),
    /// and so is one before the window exists (there is no parent, and no input could have asked
    /// for it).
    fn start_file_chooser(&mut self) {
        let Some(request) = self.app.take_file_request() else {
            return;
        };
        let Some(open) = self.open.as_ref() else {
            return;
        };
        if self.choosing {
            return;
        }
        self.choosing = true;
        let proxy = self.proxy.clone();
        self.chooser.start(
            request,
            &open.window,
            Box::new(move |choice| {
                // Fails only when the event loop has already ended (the program is closing):
                // nobody is left to receive the path.
                let _closed = proxy.send_event(ShellEvent::FileChosen(choice));
            }),
        );
    }

    /// The user asked to close the window ([`WindowEvent::CloseRequested`] or our title bar's
    /// [`WindowRequest::RequestClose`], F2.12a5b): ignored while a file chooser is open (choice 4
    /// of F2.12a5a: its answer would have nobody to go to), otherwise the app decides
    /// ([`WindowApp::close_requested`]). What it shows instead (a question) is damaged in the
    /// list, and the caller asks for the frame as after every event.
    fn ask_close(&mut self, event_loop: &ActiveEventLoop) {
        if !self.choosing && self.app.close_requested(&mut self.list) {
            event_loop.exit();
        }
    }

    /// Tells the app the half of the theme drawn now when it differs from what it was last told
    /// ([`InputEvent::Appearance`], F2.12b1). Only once the window exists: before, nothing is
    /// drawn and the system has not answered yet. O(1).
    fn sync_appearance(&mut self) {
        if self.open.is_none() {
            return;
        }
        let now = self.theme.appearance();
        if self.told_appearance != Some(now) {
            self.told_appearance = Some(now);
            self.deliver(&InputEvent::Appearance(now));
            if !self.list.damage().is_empty()
                && let Some(open) = self.open.as_ref()
            {
                open.window.request_redraw();
            }
        }
    }

    /// Gives the system the app's title when it changed ([`WindowApp::title`], F2.12a5b): the
    /// frame's text, the task switcher's, the dock's. Called after every batch of events.
    ///
    /// # Cost
    /// O(title length) for the comparison; a change copies the title once and asks the system,
    /// which is rare (the project was saved, opened or modified for the first time).
    fn sync_title(&mut self) {
        let Some(title) = self.app.title() else {
            return;
        };
        if title == self.title {
            return;
        }
        title.clone_into(&mut self.title);
        if let Some(open) = self.open.as_ref() {
            open.window.set_title(&self.title);
        }
    }

    /// The scale in effect, 1 before the window exists.
    fn scale(&self) -> f64 {
        self.open.as_ref().map_or(1.0, |open| open.scale)
    }
}

impl<A: WindowApp> ApplicationHandler<ShellEvent> for Shell<A> {
    /// A new batch of events begins, after a wait, a timed wake-up or the start (F2.10b2, a
    /// precision of W2): the app receives the time first, so the batch's events share it and a
    /// wake-up that came is handled before them. A frame is asked for if that damaged anything (a
    /// caret that blinked).
    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        // Before `resumed` there is no window and nothing to wake.
        if matches!(cause, StartCause::Init) {
            return;
        }
        self.app.advance(std::time::Instant::now(), &mut self.list);
        if !self.list.damage().is_empty()
            && let Some(open) = self.open.as_ref()
        {
            open.window.request_redraw();
            self.push_access(false);
        }
    }

    /// The batch is over: sleep until the app's next wake-up, or until the next event when it has
    /// none (frames on demand, W2). Set after every batch, so a wake-up asked by any event of it
    /// (a key that restarted the caret's blink) is in effect before the loop sleeps.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.sync_system_menu();
        // After every batch, so the title follows whatever changed the project in it.
        self.sync_title();
        // After every batch, so a change of half (the system, the user's mode) reaches the app
        // before the loop sleeps (F2.12b1).
        self.sync_appearance();
        // After every batch, so a chooser asked by any event of it (a shortcut, a menu item, an
        // assistive technology's action, the system's menu) starts before the loop sleeps.
        self.start_file_chooser();
        let flow = self
            .app
            .next_wakeup()
            .map_or(ControlFlow::Wait, ControlFlow::WaitUntil);
        event_loop.set_control_flow(flow);
    }

    /// Creates the window the first time the application is resumed (`winit` 0.30 allows window
    /// creation only from here on), after starting to observe the system's preference.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.appearance.is_none() {
            self.start_appearance(event_loop);
        }
        if self.open.is_none()
            && let Err(error) = self.open_window(event_loop)
        {
            self.fail(event_loop, error);
        }
        // The system's menu bar, once (macOS, F2.11e1): the event loop runs, so the system's
        // application object exists. Elsewhere `install` answers `None`.
        if self.system_menu.is_none() {
            self.install_system_menu();
        }
    }

    /// Translates one window event, and asks for a frame if anything is damaged (W2).
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // AccessKit's adapter follows the window's focus and size itself (WC6).
        if let Some(open) = self.open.as_mut() {
            open.access.process_event(&open.window, &event);
        }
        let scale = self.scale();
        match event {
            // Not while a file chooser is open (choice 4 of F2.12a5a; see `WindowRequest::Close`):
            // Windows and macOS keep the chooser's parent from closing anyway.
            // The app is asked first (F2.12a5b): it may have unsaved changes to ask about.
            WindowEvent::CloseRequested => self.ask_close(event_loop),
            WindowEvent::Resized(size) => {
                if let Err(error) = self.resize(size) {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                // A `Resized` with the new physical size follows; it lays out and damages.
                if let Some(open) = self.open.as_mut() {
                    open.scale = scale_factor;
                }
                self.list.damage_all();
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.paint() {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = Point::new(
                    input::to_logical(position.x, scale),
                    input::to_logical(position.y, scale),
                );
                self.deliver(&InputEvent::PointerMoved {
                    position: self.pointer,
                });
            }
            WindowEvent::CursorLeft { .. } => self.deliver(&InputEvent::PointerLeft),
            WindowEvent::MouseInput { state, button, .. } => {
                let (button, state) = (input::pointer_button(button), input::button_state(state));
                // The click count of a press (ADR-0046 V4); a release carries its press's.
                let clicks = if state == ButtonState::Pressed {
                    self.clicks
                        .press(std::time::Instant::now(), self.pointer, button)
                } else {
                    self.clicks.current()
                };
                self.deliver(&InputEvent::PointerButton {
                    button,
                    state,
                    position: self.pointer,
                    clicks,
                });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.deliver(&InputEvent::Wheel {
                    delta: input::wheel_delta(delta, scale),
                });
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = Modifiers::from_winit(modifiers.state());
                self.deliver(&InputEvent::ModifiersChanged {
                    modifiers: self.modifiers,
                });
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let state = input::button_state(event.state);
                self.deliver(&InputEvent::Key {
                    key: input::key(&event.logical_key),
                    physical: input::physical_key(event.physical_key),
                    state,
                    repeat: event.repeat,
                    modifiers: self.modifiers,
                });
                // The text the press typed, after its key (ADR-0047 TF5): from `text`, not from
                // the logical key, so dead keys and compose sequences give their result.
                // Releases type nothing.
                if state == ButtonState::Pressed
                    && let Some(text) = input::typed_text(event.text.as_deref(), self.modifiers)
                {
                    self.deliver(&InputEvent::Text(text));
                }
            }
            // The input method's events (ADR-0047 TF6, F2.10c2), sent only while it is on, that
            // is while a field has the focus (`sync_text_input`).
            WindowEvent::Ime(ime) => self.deliver(&InputEvent::Ime(input::ime_event(ime))),
            WindowEvent::Focused(focused) => self.deliver(&InputEvent::Focus(focused)),
            // The system's preference changed (Windows, macOS; never sent on Linux). It goes
            // through the reporter, so it reaches `user_event` like the portal's changes.
            WindowEvent::ThemeChanged(theme) => {
                if let Some(feed) = self.appearance_feed.as_ref() {
                    feed.answer(Some(appearance_from_winit(theme)));
                }
            }
            // Visible again (restored, uncovered): the system may have dropped the window's
            // pixels, so the next frame is a whole copy (`CopyPlan::choose`), even if a pointer
            // move arriving at the same time damages part of it.
            WindowEvent::Occluded(false) => {
                self.pixels_lost = true;
                if let Some(open) = self.open.as_ref() {
                    open.window.request_redraw();
                }
            }
            _ => {}
        }
        // What the app asked of the window while it handled the event (Quit, Full screen).
        self.apply_requests(event_loop);
        // Frames on demand (W2): only when something is damaged.
        if !self.list.damage().is_empty()
            && let Some(open) = self.open.as_ref()
        {
            open.window.request_redraw();
            // Something changed in the interface: AccessKit may need to know (WC3).
            self.push_access(false);
        }
    }

    /// Our own events, sent through the proxy (ADR-0040 W3): the system's preference, AccessKit's
    /// requests, the system menu's actions, a file chooser's answer.
    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: ShellEvent) {
        match event {
            ShellEvent::SystemAppearance(system) => self.apply_system_appearance(system),
            ShellEvent::Access(event) => self.handle_access(event),
            ShellEvent::MenuAction(action) => {
                self.app.run_action(action, &mut self.list);
                self.after_app_event(event_loop);
            }
            // The app found what its thread finished in the `advance` that began this batch
            // (`new_events`); what that changed is taken here, as after any event of the app.
            ShellEvent::Wake => self.after_app_event(event_loop),
            ShellEvent::FileChosen(choice) => {
                self.choosing = false;
                self.app.file_chosen(choice, &mut self.list);
                self.after_app_event(event_loop);
            }
        }
    }
}

impl<A: WindowApp> Shell<A> {
    /// What follows an app's reaction to one of our own events (a system menu's action, a file
    /// chooser's answer): the pointer and the input method follow what changed, the app's window
    /// requests are carried out, and a frame is asked for if anything is damaged.
    fn after_app_event(&mut self, event_loop: &ActiveEventLoop) {
        self.sync_pointer();
        self.sync_text_input();
        self.apply_requests(event_loop);
        if !self.list.damage().is_empty()
            && let Some(open) = self.open.as_ref()
        {
            open.window.request_redraw();
            self.push_access(false);
        }
    }
}

/// The half `mode` forces on the system's decorations: none for *System* (ADR-0050 DG9).
const fn forced_theme(mode: crate::ThemeMode) -> Option<winit::window::Theme> {
    match mode {
        crate::ThemeMode::System => None,
        crate::ThemeMode::Light => Some(winit::window::Theme::Light),
        crate::ThemeMode::Dark => Some(winit::window::Theme::Dark),
    }
}

/// A `softbuffer` error as ours.
fn surface_error(error: &softbuffer::SoftBufferError) -> WindowError {
    WindowError::Surface {
        detail: error.to_string(),
    }
}

/// Our edge as `winit`'s resize direction (the same eight).
const fn resize_direction(edge: super::ResizeEdge) -> winit::window::ResizeDirection {
    use super::ResizeEdge;
    use winit::window::ResizeDirection;
    match edge {
        ResizeEdge::North => ResizeDirection::North,
        ResizeEdge::South => ResizeDirection::South,
        ResizeEdge::East => ResizeDirection::East,
        ResizeEdge::West => ResizeDirection::West,
        ResizeEdge::NorthEast => ResizeDirection::NorthEast,
        ResizeEdge::NorthWest => ResizeDirection::NorthWest,
        ResizeEdge::SouthEast => ResizeDirection::SouthEast,
        ResizeEdge::SouthWest => ResizeDirection::SouthWest,
    }
}
