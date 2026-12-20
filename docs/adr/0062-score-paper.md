# ADR-0062 — The score's paper, chosen apart from the theme: light by default, settings version 3

- **Status:** Accepted (owner, 2026-12-16; SCALETTA F2.21c1: choices W1–W5 of the analysis
  approved as recommended, then changed by the owner the same day, a paper chosen apart from the
  theme and light by default; this ADR, with SP1–SP6, approved as recommended). Precision of F2.21c2a (four page tokens): accepted with ADR-0063 (2026-12-20), at the end.
- **Date:** 2026-12-16
- **Supersedes:** ADR-0014 §4, first sentence ("the score page follows the theme by default …,
  with an independent option to always show the score on white paper"). Its second sentence
  (printing and PDF export always use light colours) stays.
- **Amends:** ADR-0037's precision of F2.21a1 (the sentence "'Always white paper' stays an option
  for F2.21c"), ADR-0050 DG6 (the settings file, now version 3) and DG9 (the Appearance section
  gains a control), ADR-0041 S3 (the screenshots' theme: Studio's dark half with the default
  paper).
- **Refines:** ADR-0061 (the notation view draws `paper` and `ink`, unchanged).

## Context

ADR-0014 §4 decided, before any score was drawn, that the page follows the theme (dark paper and
light ink in the dark mode) and that an option shows it on white paper "because many musicians
prefer the printed-page look". F2.21a1 gave the page two colour tokens, `paper` and `ink`, in every
half of every pair (ink on paper at 7:1), and left the option to F2.21c.

While analysing F2.21c1 the owner went further: the paper is **light by default**, and anybody
who wants a **dark** paper can have it, **with the dark interface and with the light one**. The page
and the interface are two separate choices. This reverses ADR-0014 §4's default, so it needs this
ADR.

The nearest model in other programs is Firefox's *Website appearance* (*Automatic / Light /
Dark*): the colours of the content are chosen apart from the browser's own theme. Its *Automatic*
was found to say nothing about what it follows (Mozilla's bug 1788822). MuseScore Studio has only
*Invert score colors*, a different thing (it swaps ink and paper of whatever colours are set).

## Decision

### SP1 — One setting with three values; the paper and ink come from one half of the same pair

The score's paper is a setting of its own, `ScorePaper` in `orchestra-ui`:

| Value | The page's `paper` and `ink` come from |
|---|---|
| *Light* (default) | the light half of the theme in use, whatever the mode |
| *Dark* | the dark half of the theme in use, whatever the mode |
| *Follow theme* | the half the interface shows (the behaviour before this ADR) |

Only the two tokens `paper` and `ink` change. Every other token (the window, the controls, the
page's border on the score area) is still the shown half's. `ThemePair::drawn(shown, paper)` builds
the instance a window draws with: the shown half, with the paper and ink of the half the paper
picks.

The paper and ink come from **the same pair** (choice W1), not from a fixed white and black, so a
pair keeps its identity on the page (Parchment's warm `#fdfbf6`, a custom theme's own paper), and
the readability F2.21a1 checks in every half (ink on paper at 7:1 in every built-in instance; the
theme editor warns for a custom one) holds in every combination with no new check: paper and ink
always come from one half together.

*Follow theme* was not asked for. It is kept, on the owner's approval, because it costs one value
and keeps the page in step with the interface for whoever wants that.

### SP2 — Light by default

`ScorePaper::default()` is *Light*: a new user sees the music on a light page in either mode, and
the dark interface keeps its dark frame around the page. Printing and PDF export use light colours
whatever this setting says (ADR-0014 §4's second sentence, unchanged).

### SP3 — Settings file version 3, migrated to the new default

The settings file (ADR-0050 DG6) gains `theme.paper`, after `mode`: `"light"`, `"dark"` or
`"theme"`. This is **version 3**, with a migration `v2 → v3` and golden files
`crates/io/tests/golden/settings-v3/` (CLAUDE.md §9), for the same reason as version 2 (ADR-0054
AQ2): an older Orchestra then keeps a newer file read-only instead of dropping the field.

The migration writes `"light"`, the new default. A version-2 file's page followed the theme, so a
migration that only preserved the old behaviour would write `"theme"`. But no release of Orchestra
was ever published with that behaviour, so no user would lose a habit, and every file then starts
from the default the owner chose. Its cases: `paper` added when `theme` is an object without it; a
`paper` written by hand kept; a missing `theme` created with only the paper; a `theme` of the wrong
type left to the lenient reader, which warns as before. An unknown word in `paper` gives the
default and a warning, like every value of this lenient file.

### SP4 — The control: a group of options under the Mode

The Preferences' Appearance section gains **Score paper**, between *Mode* and *Blinking cursor*,
with the same control as the Mode (a group of options) and its three values in SP1's order. It
applies at once like every preference (ADR-0050 DG8): `Effect::Theme` and `WindowRequest::SetTheme`
carry the paper next to the pair and the mode, and the window redraws only when what it draws
changed. The control is always enabled: with the light half shown *Light* changes nothing visible,
but in the *System* mode the interface may turn dark at any moment, and the choice must hold then.

Texts in the six languages: `prefs-paper` (the glossary's existing *score paper*,
`score_paper_ink`), `prefs-paper-light`, `prefs-paper-dark`, `prefs-paper-theme` (new glossary
entry `score_paper_choice`: the Mode's words made to agree with the paper's gender, and "Follow
theme" naming what it follows, after Firefox's *Automatic*, which did not).

### SP5 — The instance drawn is computed when the choice changes, not per frame

The window's theme state (`ThemeState`) keeps the instance drawn and computes it again only when
the pair, the mode, the paper or the system's answer changes (a copy of about 112 bytes and two
token writes). The renderer still borrows one instance per frame, so a frame costs exactly what it
cost before. A change that draws nothing new (a paper equal to the shown half's) does not redraw
the window.

### SP6 — Screenshots

The screenshots' theme (ADR-0041 S3) is Studio's dark half **with the default paper**: the scenes
that show a score (`score-window`, the engraving scenes) now show a light page in the dark window,
which is what a new user sees. One new scene, `score-window-dark-paper`, shows the same window with
the *Dark* paper, so the guides can show both. The other scenes draw no paper or ink and do not
change.

## Consequences

- The default look changes: whoever used the dark interface sees the page turn light after the
  update (SP3).
- What is selected or played on the page (F2.21c2, F3) will be drawn on whichever paper is chosen,
  so its colours must be readable on the light and on the dark paper whatever the interface's
  half. F2.21c2 must choose its tokens with that in mind (noted in the SCALETTA).
- A custom theme's light half may give the "light" paper any colour the user typed: the page then
  shows that colour. This is the user's own choice, and the theme editor's readability warnings
  already cover ink on paper.
- Cost: none per frame (SP5); the settings file grows by one field.

## Precision of F2.21c2a: four page tokens (accepted with ADR-0063 (2026-12-20))

SP1's rule holds for every token of the page, not only `paper` and `ink`: `ThemePair::drawn` now
copies the four **page tokens** (`PAGE_TOKENS`: `paper`, `ink`, `ink-selected`,
`selection-fill`) from the half the paper picks, so what is selected is checked against the same
paper it is drawn on (ADR-0063 SL4). SP5's cost is four token writes instead of two.
