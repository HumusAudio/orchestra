// SPDX-License-Identifier: GPL-3.0-or-later

//! The label (F2.09b, choice WC7): static text, in the theme's text tokens, optionally wrapped.
//!
//! # When the text is laid out again
//! Only when its text, its style or the width it may wrap at changes: the laid-out text is kept
//! with the width it was made for, and a measure with the same width (the common case: a frame
//! where something else changed) answers from it. Re-laying out reuses the layout's vectors
//! (ADR-0044 TX9).
//!
//! # When the text does not fit (F2.09f, ADR-0045 WJ1–WJ7)
//! A one-line label that gets a rectangle narrower than its text draws the start of the text and
//! an ellipsis ("Reverb send le…"), never past its rectangle; see
//! [`ElidedText`](super::elide::ElidedText). A wrapping label wraps instead and is never elided.
//! Assistive technologies always get the whole text.
//!
//! # An empty label takes no room (F2.12c1)
//! A label whose text is empty measures zero, so a line that is shown only sometimes (the shortcut
//! editor's "No command matches…", the reason a key cannot be assigned) does not leave an empty
//! line while it says nothing. Its parent's spacing around it stays.

use crate::draw::geometry::{Point, Rect};
use crate::draw::list::Recorder;
use crate::theme::text::{FamilyToken, SizeToken, Weight};
use crate::theme::token::ColorToken;

use super::access::{AccessInfo, AccessRole};
use super::elide::ElidedText;
use super::layout::{Constraints, Size};
use super::tree::{LayoutCx, RecordCx, Widget};

/// Static text (WC7).
#[derive(Debug)]
pub struct Label {
    /// The text, already localised by the application (CLAUDE.md §7).
    text: String,
    /// Its family, size and weight tokens.
    style: (FamilyToken, SizeToken, Weight),
    /// Its colour (`text` or `text-muted`, usually).
    color: ColorToken,
    /// Whether it wraps at the width its parent allows.
    wrap: bool,
    /// Whether assistive technologies hear each new text (F2.22e2, [`Label::status`]).
    status: bool,
    /// The laid-out text: whole (wrapped at the width its parent allows, if it wraps) and, for
    /// a one-line label narrower than its text, shortened with an ellipsis (F2.09f).
    layout: ElidedText,
}

impl Label {
    /// A one-line label in the body size, regular weight, `text` colour.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: (FamilyToken::Ui, SizeToken::Body, Weight::Regular),
            color: ColorToken::Text,
            wrap: false,
            status: false,
            layout: ElidedText::new(),
        }
    }

    /// The same label with another family, size and weight.
    #[must_use]
    pub fn styled(mut self, family: FamilyToken, size: SizeToken, weight: Weight) -> Self {
        self.style = (family, size, weight);
        self
    }

    /// The same label in another colour.
    #[must_use]
    pub const fn color(mut self, color: ColorToken) -> Self {
        self.color = color;
        self
    }

    /// The same label, wrapping at the width its parent allows.
    #[must_use]
    pub const fn wrapping(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// The same label as a **status** (F2.22e2): a screen reader says each new text without the
    /// focus moving to it ([`AccessRole::Status`]). For a line that tells what just happened in
    /// a dialog ("Violin 2 added"), which the eye reads and the ear would otherwise miss.
    #[must_use]
    pub const fn status(mut self) -> Self {
        self.status = true;
        self
    }

    /// The text, whole (also when it is drawn shortened).
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// `true` when the last layout gave the label less width than its text needs, so it is drawn
    /// shortened with an ellipsis (F2.09f). What a tooltip showing the whole text would ask.
    #[must_use]
    pub const fn is_elided(&self) -> bool {
        self.layout.is_elided()
    }

    /// Replaces the text. The caller asks the interface to lay the label out again
    /// ([`Ui::request_layout`](crate::Ui::request_layout)).
    pub fn set_text(&mut self, text: &str) {
        if text != self.text {
            text.clone_into(&mut self.text);
            self.layout.invalidate();
        }
    }
}

impl<M: 'static> Widget<M> for Label {
    fn measure(&mut self, cx: &mut LayoutCx<'_, M>, constraints: Constraints) -> Size {
        if self.text.is_empty() {
            return constraints.constrain(Size::new(0.0, 0.0));
        }
        let width =
            (self.wrap && constraints.max.width.is_finite()).then_some(constraints.max.width);
        // The natural size, also for a one-line label that will not get it: the parent decides
        // how much room there is, and `arrange` then shortens the text if needed (WJ6).
        self.layout.measure(cx, &self.text, self.style, width)
    }

    fn arrange(&mut self, cx: &mut LayoutCx<'_, M>, rect: Rect) {
        // A wrapping label already fits its width by wrapping (WJ7).
        if !self.wrap {
            self.layout.fit(cx, &self.text, self.style, rect.width());
        }
    }

    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        recorder.text(
            self.layout.shown(),
            Point::new(cx.rect.x0, cx.rect.y0),
            self.color,
        );
    }

    /// The whole text while it is drawn shortened (F2.09f), so the tooltip shows what the
    /// ellipsis hides (F2.11c, ADR-0048 AM14); nothing while the whole text shows.
    fn tooltip(&self) -> Option<&str> {
        self.is_elided().then_some(self.text.as_str())
    }

    fn access_role(&self) -> AccessRole {
        if self.status {
            AccessRole::Status
        } else {
            AccessRole::Label
        }
    }

    fn access_info(&self, info: &mut AccessInfo) {
        info.label = Some(self.text.clone());
    }
}
