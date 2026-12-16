// SPDX-License-Identifier: GPL-3.0-or-later

//! A theme pair: the light and the dark instance of one theme (ADR-0037 T1).

use crate::theme::mode::{Appearance, ScorePaper};
use crate::theme::token::{ColorToken, Theme};

/// A complete theme: a light instance and a dark instance, both with every token (ADR-0014
/// requires both from the first widget; ADR-0037 T1 makes every theme a pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePair {
    /// The light half.
    pub light: Theme,
    /// The dark half.
    pub dark: Theme,
}

impl ThemePair {
    /// The half for `appearance` (see [`ThemeMode::resolve`](crate::ThemeMode::resolve)).
    #[must_use]
    pub const fn instance(&self, appearance: Appearance) -> &Theme {
        match appearance {
            Appearance::Light => &self.light,
            Appearance::Dark => &self.dark,
        }
    }

    /// The instance a window draws with: the half for `shown`, whose **paper and ink** are
    /// replaced by those of the half `paper` picks (ADR-0062 SP1). Every other token is the shown
    /// half's: only the score's page changes.
    ///
    /// When both halves are the same (`paper` picks `shown`), the result is that half unchanged.
    /// The ink on the paper is always readable: both colours come from one half, and every half
    /// of the built-in pairs reaches 7:1 (ADR-0037, F2.21a1; a custom theme's editor warns).
    ///
    /// # Complexity
    /// O(1): a copy of one instance (about 112 bytes) and two token writes. Called when the user
    /// or the system changes the theme, never per frame (the window keeps the result).
    #[must_use]
    pub fn drawn(&self, shown: Appearance, paper: ScorePaper) -> Theme {
        let base = *self.instance(shown);
        let page = self.instance(paper.resolve(shown));
        base.with_color(ColorToken::Paper, page.color(ColorToken::Paper))
            .with_color(ColorToken::Ink, page.color(ColorToken::Ink))
    }
}

#[cfg(test)]
mod tests {
    //! The drawn instance takes only the paper and the ink from the paper's half.
    use super::*;
    use crate::BuiltInTheme;

    /// In every built-in pair and every combination, the drawn instance is the shown half with the
    /// paper's half's paper and ink, and nothing else changed.
    #[test]
    fn only_paper_and_ink_change() {
        for theme in BuiltInTheme::ALL {
            let pair = theme.pair();
            for shown in [Appearance::Light, Appearance::Dark] {
                for paper in [ScorePaper::Light, ScorePaper::Dark, ScorePaper::FollowTheme] {
                    let drawn = pair.drawn(shown, paper);
                    let page = pair.instance(paper.resolve(shown));
                    let expected = pair
                        .instance(shown)
                        .with_color(ColorToken::Paper, page.color(ColorToken::Paper))
                        .with_color(ColorToken::Ink, page.color(ColorToken::Ink));
                    assert_eq!(drawn, expected, "{theme:?} {shown:?} {paper:?}");
                }
            }
            // Following the theme is the shown half itself.
            assert_eq!(
                pair.drawn(Appearance::Dark, ScorePaper::FollowTheme),
                pair.dark
            );
            // The default paper in a dark interface: dark everywhere but the page.
            let drawn = pair.drawn(Appearance::Dark, ScorePaper::Light);
            assert_eq!(
                drawn.color(ColorToken::Paper),
                pair.light.color(ColorToken::Paper)
            );
            assert_eq!(
                drawn.color(ColorToken::Surface),
                pair.dark.color(ColorToken::Surface)
            );
        }
    }
}
