// SPDX-License-Identifier: GPL-3.0-or-later

//! # The score area (F2.21a1)
//!
//! The part of the main window under the menu bar where the open project's score is shown. In
//! F2.21a1 it is only the place: a widget that fills the rest of the window with the colour of the
//! document area (`surface-sunken`, ADR-0037 T3: "fields, document area"), so the window's layout
//! is already the final one. The notation view itself (the pages, the systems, zoom and scrolling,
//! SCALETTA F2.21a2, ADR-0056 EG7) takes its place in the next step, built from the open project's
//! document through the incremental engine.
//!
//! # Why a widget of its own now
//! The main window keeps its ID ([`crate::MainWindow::score_area`]) so the tests and the
//! screenshots can find the area, and F2.21a2 changes what is inside it without touching the
//! window's frame. A plain layout container would draw nothing: the window's background would
//! show through, and the area could not be told apart from the frame on screen.

use orchestra_ui::{ColorToken, Constraints, LayoutCx, RecordCx, Recorder, Size, Widget};

/// The score area: fills the space it is given with the document area's colour (see the module
/// documentation). Not focusable, no accessibility node of its own yet: it shows nothing a screen
/// reader could read until the notation view arrives (F2.21a2, choice V7 of F2.21a).
#[derive(Debug, Default)]
pub(crate) struct ScoreArea;

impl<M: 'static> Widget<M> for ScoreArea {
    fn measure(&mut self, _cx: &mut LayoutCx<'_, M>, constraints: Constraints) -> Size {
        // Nothing of its own to measure: the smallest size allowed. Its layout props fill both
        // directions, so the window's column gives it every pixel under the bar anyway; asking
        // for an infinite size would break a parent that measures without a bound.
        constraints.constrain(Size::new(0.0, 0.0))
    }

    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        // One filled rectangle: O(1), recorded again only when the window's size changes.
        recorder.fill_rect(cx.rect, ColorToken::SurfaceSunken);
    }
}
