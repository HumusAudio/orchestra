// SPDX-License-Identifier: GPL-3.0-or-later

//! The user's mode setting (*System / Light / Dark*, ADR-0014 §1) and how it picks one half of a
//! theme pair (ADR-0037 T1, T9); the score's paper (ADR-0062), which picks the half that gives the
//! page and its ink apart from the mode.

/// One of the two halves of a theme pair.
///
/// Exhaustive (ADR-0034 D2): there are exactly two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Appearance {
    /// Light backgrounds, dark text.
    Light,
    /// Dark backgrounds, light text.
    Dark,
}

/// The user's mode setting. The default is [`ThemeMode::System`] (ADR-0014 §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeMode {
    /// Follow the operating system's preference, and its changes while the program runs.
    #[default]
    System,
    /// Always the light half.
    Light,
    /// Always the dark half.
    Dark,
}

impl ThemeMode {
    /// The appearance to show, given what the operating system reports.
    ///
    /// `system` is what [`AppearanceWatch::current`](crate::AppearanceWatch::current) returns:
    /// `None` when the preference cannot be read (no desktop portal, an error, a system that
    /// does not say; ADR-0038). Then *System* gives **dark** (ADR-0037 T9, owner's choice):
    /// the default pair, Studio, is designed dark first. *Light* and *Dark* ignore `system`.
    #[must_use]
    pub const fn resolve(self, system: Option<Appearance>) -> Appearance {
        match (self, system) {
            (Self::Light, _) => Appearance::Light,
            (Self::Dark, _) | (Self::System, None) => Appearance::Dark,
            (Self::System, Some(appearance)) => appearance,
        }
    }
}

/// Which half of the theme pair gives the score its **paper and ink** (ADR-0062 SP1): the colour
/// tokens [`ColorToken::Paper`](crate::ColorToken::Paper) and
/// [`ColorToken::Ink`](crate::ColorToken::Ink), and only those. Every other token keeps following
/// the mode.
///
/// # Why apart from the mode?
/// ADR-0014 §4 first made the page follow the theme, with "always white paper" as an option. The
/// owner then chose (ADR-0062, which supersedes that paragraph) a light page **by default**, with a
/// dark page possible with either half of the interface: many musicians read music on light paper
/// whatever the colour of the program around it, and some want the opposite. The interface's half
/// and the page's half are therefore two independent choices.
///
/// # Why a half, not fixed white and black?
/// The paper and ink come from one half of the **same pair** (choice W1 of F2.21c1), so a pair
/// keeps its identity on the page (Parchment's warm paper, a custom theme's own colours), and the
/// readability already checked for every half (ink on paper at 7:1, ADR-0037's precision of
/// F2.21a1) holds in every combination with no new check.
///
/// Exhaustive (ADR-0034 D2): three values. The default is [`ScorePaper::Light`] (ADR-0062 SP2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ScorePaper {
    /// The light half's paper and ink, whatever the interface shows: the default.
    #[default]
    Light,
    /// The dark half's paper and ink, whatever the interface shows.
    Dark,
    /// The paper and ink of the half the interface shows: the page changes with the interface.
    FollowTheme,
}

impl ScorePaper {
    /// The half whose paper and ink are drawn, when the interface shows `shown`. O(1).
    #[must_use]
    pub const fn resolve(self, shown: Appearance) -> Appearance {
        match self {
            Self::Light => Appearance::Light,
            Self::Dark => Appearance::Dark,
            Self::FollowTheme => shown,
        }
    }
}

#[cfg(test)]
mod tests {
    //! The paper's half for every value and every half shown.
    use super::*;

    /// *Light* and *Dark* ignore the interface; *Follow theme* takes its half.
    #[test]
    fn the_paper_picks_its_half() {
        for shown in [Appearance::Light, Appearance::Dark] {
            assert_eq!(ScorePaper::Light.resolve(shown), Appearance::Light);
            assert_eq!(ScorePaper::Dark.resolve(shown), Appearance::Dark);
            assert_eq!(ScorePaper::FollowTheme.resolve(shown), shown);
        }
        assert_eq!(ScorePaper::default(), ScorePaper::Light);
    }
}
