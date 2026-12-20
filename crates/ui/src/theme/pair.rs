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

    /// The instance a window draws with: the half for `shown`, whose **page tokens**
    /// ([`PAGE_TOKENS`]: paper, ink, and since F2.21c2a the selected ink and a selected range's
    /// tint) are replaced by those of the half `paper` picks (ADR-0062 SP1, ADR-0063 SL4). Every
    /// other token is the shown half's: only the score's page changes.
    ///
    /// When both halves are the same (`paper` picks `shown`), the result is that half unchanged.
    /// What is drawn on the page is always readable: all the page tokens come from one half, and
    /// every half of the built-in pairs passes their contrast pairs (ADR-0037 T4; a custom theme's
    /// editor warns).
    ///
    /// # Complexity
    /// O(1): a copy of one instance (about 120 bytes) and four token writes. Called when the user
    /// or the system changes the theme, never per frame (the window keeps the result).
    #[must_use]
    pub fn drawn(&self, shown: Appearance, paper: ScorePaper) -> Theme {
        let page = self.instance(paper.resolve(shown));
        PAGE_TOKENS
            .iter()
            .fold(*self.instance(shown), |theme, &token| {
                theme.with_color(token, page.color(token))
            })
    }
}

/// The colour tokens of the score's page (ADR-0062 SP1, ADR-0063 SL4): they all come from the half
/// the score paper picks, so whatever is drawn on the page is checked against the same paper.
pub const PAGE_TOKENS: [ColorToken; 4] = [
    ColorToken::Paper,
    ColorToken::Ink,
    ColorToken::InkSelected,
    ColorToken::SelectionFill,
];

#[cfg(test)]
mod tests {
    //! The drawn instance takes only the page tokens from the paper's half.
    use super::*;
    use crate::BuiltInTheme;

    /// In every built-in pair and every combination, the drawn instance is the shown half with the
    /// paper's half's page tokens (paper, ink, selected ink, range tint), and nothing else changed.
    #[test]
    fn only_the_page_tokens_change() {
        for theme in BuiltInTheme::ALL {
            let pair = theme.pair();
            for shown in [Appearance::Light, Appearance::Dark] {
                for paper in [ScorePaper::Light, ScorePaper::Dark, ScorePaper::FollowTheme] {
                    let drawn = pair.drawn(shown, paper);
                    let page = pair.instance(paper.resolve(shown));
                    let expected = pair
                        .instance(shown)
                        .with_color(ColorToken::Paper, page.color(ColorToken::Paper))
                        .with_color(ColorToken::Ink, page.color(ColorToken::Ink))
                        .with_color(ColorToken::InkSelected, page.color(ColorToken::InkSelected))
                        .with_color(
                            ColorToken::SelectionFill,
                            page.color(ColorToken::SelectionFill),
                        );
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
