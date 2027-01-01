// SPDX-License-Identifier: GPL-3.0-or-later

//! Meters and beat groupings from the window (SCALETTA F2.22b2, ADR-0066 precisions AH5–AH10 of
//! 2026-12-31): what a typed text means, the groupings to offer, and the commands.
//!
//! # A meter as text (AH5)
//! `7/8`, or `3+2+2/8` for a meter written with its groups ([`parse_meter`], [`meter_text`]). The
//! text is language-neutral: digits, `+` and `/` are what is printed on the page.
//!
//! # C and the cut C (F2.22b4, AI3)
//! `C` (or `c`) is 4/4 drawn with its sign, `C|` (or `c|`, `¢`) is 2/2 drawn with its own; `4/4` and
//! `2/2` are always the numbers ([`parse_meter`], [`meter_sign_text`]). [`meter_text`] writes the
//! numbers alone, for what speaks of lengths (AI7).
//!
//! # A grouping as text (AH6, AH10)
//! `2+2+3` counts units of the meter's own denominator; `3+3/8` names another unit, for a
//! hemiola (ADR-0019 §2). Nothing, or a single number that is the whole bar (`7` for 7/8), means
//! **no grouping**: the usual counting of the meter. [`parse_grouping`] refuses one that does not
//! add up to the bar, so an answer it gives is always one the meter map accepts.
//!
//! # Which meters ask (AH6)
//! [`is_mixed`]: one written number that is odd, at least 5 and not compound (5/8, 7/8, 11/8, 5/4).
//! No convention says how they are counted (ADR-0019 §6), so the window asks.
//!
//! # The commands
//! [`set_meter_command`] (AH7), [`remove_meter_command`] (AH9), [`group_beats_commands`] (AH10).

use orchestra_core_time::{
    BarIndex, BarKind, BeatGrouping, Duration, Meter, MeterChange, MeterSymbol, Rational,
};

use crate::command::Command;
use crate::document::{Document, DocumentError};
use crate::id::BarId;
use crate::meter_command::MeterMode;
use crate::selection::Selection;

/// The largest numerator a typed meter may have (the sum of its groups): beyond it a slip of the
/// keyboard is far more likely than a real bar.
const MOST_BEATS: u16 = 99;

/// The largest denominator a typed meter may have: the shortest note value the model writes.
const SMALLEST_UNIT: u16 = 128;

/// The mixed meters up to this numerator are offered every way of counting in twos and threes (nine
/// for 11); above it their number grows quickly, and only the regular ones are offered.
const EVERY_WAY_UP_TO: u16 = 11;

/// The numbers of `text` joined by `+`, spaces around them allowed: `3+2+2`. `None` for anything
/// else, a zero or a number above 255. O(length).
fn numbers(text: &str) -> Option<Vec<u8>> {
    text.split('+')
        .map(|part| {
            let part = part.trim();
            // `parse` alone would accept a sign ("+3").
            if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            part.parse().ok().filter(|n| *n > 0)
        })
        .collect()
}

/// How C is typed and shown in the field.
const COMMON_TIME: &str = "C";

/// How the cut C is typed and shown: the letter and the stroke, both on every keyboard.
const CUT_TIME: &str = "C|";

/// The meter written as `text` and how it is drawn (AH5, AI3): `7/8`, `3+2+2/8`, with spaces allowed
/// around the numbers; `C` and `C|` for the two signs, in either case, and `¢` for the second.
/// `None` when it is not one: no `/`, a zero, more than eight groups, a numerator above 99 or a
/// denominator above 128. A denominator that is no note value (4/3) is a meter too (ADR-0018 §2).
///
/// O(length).
#[must_use]
pub fn parse_meter(text: &str) -> Option<(Meter, MeterSymbol)> {
    let sign = text.trim();
    if sign.eq_ignore_ascii_case(COMMON_TIME) {
        return Some((Meter::new(&[4], 4).ok()?, MeterSymbol::Common));
    }
    if sign.eq_ignore_ascii_case(CUT_TIME) || sign == "¢" {
        return Some((Meter::new(&[2], 2).ok()?, MeterSymbol::Cut));
    }
    let (groups, unit) = text.split_once('/')?;
    let groups = numbers(groups)?;
    let unit = unit.trim();
    if !unit.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let unit = unit.parse().ok().filter(|n| *n <= SMALLEST_UNIT)?;
    // Refuses the zero denominator and the ninth group.
    Meter::new(&groups, unit)
        .ok()
        .filter(|meter| meter.numerator() <= MOST_BEATS)
        .map(|meter| (meter, MeterSymbol::Numbers))
}

/// The groups of `groups` joined by `+`. O(groups).
fn joined(groups: &[u8]) -> String {
    let mut text = String::new();
    for (i, group) in groups.iter().enumerate() {
        if i > 0 {
            text.push('+');
        }
        text.push_str(&group.to_string());
    }
    text
}

/// A time signature as [`parse_meter`] reads it: `C`, `C|`, or the numbers of `meter`. O(groups).
#[must_use]
pub fn meter_sign_text(meter: &Meter, symbol: MeterSymbol) -> String {
    match symbol {
        MeterSymbol::Numbers => meter_text(meter),
        MeterSymbol::Common => COMMON_TIME.to_owned(),
        MeterSymbol::Cut => CUT_TIME.to_owned(),
    }
}

/// `meter` in numbers: `7/8`, `3+2+2/8`. O(groups).
#[must_use]
pub fn meter_text(meter: &Meter) -> String {
    format!("{}/{}", joined(meter.groups()), meter.denominator())
}

/// `grouping`, in a bar of `meter`, as [`parse_grouping`] reads it: `2+2+3`, with its unit only
/// when it is not the meter's (`3+3/8` in 3/4). O(groups).
#[must_use]
pub fn grouping_text(grouping: &BeatGrouping, meter: &Meter) -> String {
    let groups = joined(grouping.groups());
    if grouping.unit() == meter.denominator() {
        groups
    } else {
        format!("{groups}/{}", grouping.unit())
    }
}

/// Whether `meter` has no usual counting, so that the window asks for one at once (AH6): one written
/// number, odd, at least 5 and not a multiple of 3 (9 and 15 are compound). O(1).
#[must_use]
pub fn is_mixed(meter: &Meter) -> bool {
    let n = meter.numerator();
    !meter.is_additive() && n >= 5 && n % 2 == 1 && !n.is_multiple_of(3)
}

/// The grouping written as `text` for bars of `meter`: `Some(None)` is the usual counting (nothing
/// written, or the whole numerator as one number), `None` a text that is no grouping of such a
/// bar: not numbers joined by `+`, more than 16 of them, or a wrong total.
///
/// O(length).
#[must_use]
pub fn parse_grouping(text: &str, meter: &Meter) -> Option<Option<BeatGrouping>> {
    if text.trim().is_empty() {
        return Some(None);
    }
    let (groups, unit) = match text.split_once('/') {
        Some((groups, unit)) => {
            let unit = unit.trim();
            if !unit.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            (groups, unit.parse().ok()?)
        }
        None => (text, meter.denominator()),
    };
    let groups = numbers(groups)?;
    if let [whole] = groups.as_slice()
        && unit == meter.denominator()
        && u16::from(*whole) == meter.numerator()
    {
        return Some(None);
    }
    let grouping = BeatGrouping::new(&groups, unit).ok()?;
    (grouping.total().ok()? == meter.nominal_length().ok()?).then_some(Some(grouping))
}

/// The grouping `text` asks for on bars of `meter` that may lie in a section with a grouping of its
/// own (*Group beats…*, AH10): as [`parse_grouping`], but the whole numerator as one number is the
/// **usual** counting written out (seven eighths for 7/8), which differs from the section's;
/// only a blank text follows the section.
///
/// O(length).
#[must_use]
pub fn parse_bar_grouping(text: &str, meter: &Meter) -> Option<Option<BeatGrouping>> {
    let parsed = parse_grouping(text, meter)?;
    Some(if parsed.is_none() && !text.trim().is_empty() {
        usual_grouping(meter)
    } else {
        parsed
    })
}

/// The usual counting of `meter` as a grouping: its written groups, threes for a compound meter,
/// ones for a simple one. `None` with more than 16 beats, which a grouping cannot hold. O(beats).
fn usual_grouping(meter: &Meter) -> Option<BeatGrouping> {
    let n = meter.numerator();
    let groups = if meter.is_additive() {
        meter.groups().to_vec()
    } else if n > 3 && n.is_multiple_of(3) {
        vec![3; usize::from(n / 3)]
    } else {
        vec![1; usize::from(n)]
    };
    BeatGrouping::new(&groups, meter.denominator()).ok()
}

/// The ways of counting a bar of `meter` in groups of two and three that the window offers, the
/// usual counting left out (AH6, AH10): for 7/8 2+2+3, 3+2+2 and 2+3+2, for 9/8 2+2+2+3, 3+2+2+2…,
/// for 4/4 3+3+2 eighths and the like. Any other grouping can be typed.
///
/// # The order
/// More threes first (fewer, longer beats); for the same number of threes, the threes at the end,
/// then at the start, then mixed with the twos.
///
/// # Complexity
/// At most a few dozen groupings of at most 16 groups: every way up to eleven units, two per number
/// of threes above.
#[must_use]
pub fn grouping_choices(meter: &Meter) -> Vec<BeatGrouping> {
    let n = meter.numerator();
    // Below five units there is nothing to group: the bar is counted in units half as long.
    let (units, unit) = if n < 5 {
        (n.saturating_mul(2), meter.denominator().saturating_mul(2))
    } else {
        (n, meter.denominator())
    };
    let usual = usual_beat(meter);
    let mut choices = Vec::new();
    for threes in (0..=units / 3).rev() {
        let left = units.saturating_sub(threes.saturating_mul(3));
        if left % 2 != 0 {
            continue;
        }
        let twos = left / 2;
        for groups in arrangements(
            usize::from(twos),
            usize::from(threes),
            units <= EVERY_WAY_UP_TO,
        ) {
            let Ok(grouping) = BeatGrouping::new(&groups, unit) else {
                // More than 16 groups.
                continue;
            };
            // Beats all as long as the usual one are the usual counting.
            let same = groups.iter().all(|group| {
                Rational::new(i64::from(*group), i64::from(unit))
                    .is_ok_and(|length| Some(Duration::from_rational(length)) == usual)
            });
            if !same {
                choices.push(grouping);
            }
        }
    }
    choices
}

/// The length of the beats `meter` is usually counted in, when they are all alike: three units for
/// a compound meter, one for a simple one (ADR-0018 §2); `None` for a meter written in groups.
fn usual_beat(meter: &Meter) -> Option<Duration> {
    let n = meter.numerator();
    if meter.is_additive() {
        return None;
    }
    let units = if n > 3 && n.is_multiple_of(3) { 3 } else { 1 };
    Rational::new(units, i64::from(meter.denominator()))
        .ok()
        .map(Duration::from_rational)
}

/// The arrangements of `twos` groups of two and `threes` of three: the threes last, the threes
/// first, then, with `every`, all the others in lexicographic order. No arrangement twice.
///
/// O(arrangements × groups).
fn arrangements(twos: usize, threes: usize, every: bool) -> Vec<Vec<u8>> {
    let run = |first: (u8, usize), second: (u8, usize)| {
        let mut groups = vec![first.0; first.1];
        groups.extend(std::iter::repeat_n(second.0, second.1));
        groups
    };
    let mut all = vec![run((2, twos), (3, threes))];
    if twos > 0 && threes > 0 {
        all.push(run((3, threes), (2, twos)));
        if every {
            let mut stack = vec![(Vec::new(), twos, threes)];
            while let Some((groups, twos, threes)) = stack.pop() {
                if twos == 0 && threes == 0 {
                    if !all.contains(&groups) {
                        all.push(groups);
                    }
                    continue;
                }
                // The three is pushed first, so the two is taken first: lexicographic order.
                if let Some(left) = threes.checked_sub(1) {
                    let mut next = groups.clone();
                    next.push(3);
                    stack.push((next, twos, left));
                }
                if let Some(left) = twos.checked_sub(1) {
                    let mut next = groups;
                    next.push(2);
                    stack.push((next, left, threes));
                }
            }
        }
    }
    all
}

/// The command that makes `change` the meter from the start of `bar` to the next meter change (AH7),
/// or `None` when it is what the bar's own time signature says already. With `keep` every bar
/// keeps its contents ([`MeterMode::KeepBars`]), otherwise the music is written again in the new
/// bars ([`MeterMode::Rewrite`]).
///
/// Only the counting of a time signature that is already there changes nothing in the bars,
/// whatever `keep` says: a rewrite would undo the irregular bars after it for nothing.
///
/// # Errors
/// [`DocumentError::UnknownBar`].
///
/// # Complexity
/// O(log m) for m meter changes.
pub fn set_meter_command(
    doc: &Document,
    bar: BarId,
    change: MeterChange,
    keep: bool,
) -> Result<Option<Command>, DocumentError> {
    let index = doc.bar_index(bar)?;
    let present = doc.meter_map().meter_change_at(index);
    if present == Some(change) {
        return Ok(None);
    }
    let same = present.is_some_and(|present| present.meter == change.meter);
    Ok(Some(Command::ChangeMeter {
        bar,
        change: Some(change),
        mode: if keep || same {
            MeterMode::KeepBars
        } else {
            MeterMode::Rewrite
        },
    }))
}

/// The command that takes away the time signature at the start of `bar` (AH9): the meter before it
/// goes on, and the music is written again in its bars. `None` for the first bar, whose time
/// signature the score needs, and for a bar without one.
///
/// O(log m).
#[must_use]
pub fn remove_meter_command(doc: &Document, bar: BarId) -> Option<Command> {
    let index = doc.bars().index_of(bar)?;
    (index != BarIndex::FIRST && doc.meter_map().meter_change_at(index).is_some()).then_some(
        Command::ChangeMeter {
            bar,
            change: None,
            mode: MeterMode::Rewrite,
        },
    )
}

/// The meter the selected bars share and the grouping they are counted by now, for *Group beats…*
/// (AH10): `None` when nothing selected names a bar, when the bars are of different meters (one
/// grouping cannot fit them all) or all free (a free bar has no beats). The grouping is the one the
/// first bar that is not free has of its own: `None` in the pair when it follows its time
/// signature, which is also the answer [`group_beats_commands`] takes to go back to that.
///
/// O(b log m) for b bars.
#[must_use]
pub fn beats_of(doc: &Document, selection: &Selection) -> Option<(Meter, Option<BeatGrouping>)> {
    let (first, last) = selection.bar_span(doc)?;
    let map = doc.meter_map();
    let mut found: Option<(Meter, Option<BeatGrouping>)> = None;
    for i in first.get()..=last.get() {
        let bar = BarIndex::new(i);
        if map.is_free(bar).ok()? {
            continue;
        }
        let meter = map.meter_at(bar).ok()?;
        match found {
            Some((other, _)) if other != meter => return None,
            Some(_) => {}
            None => found = Some((meter, own_grouping(doc, bar))),
        }
    }
    found
}

/// The grouping the bar `index` has of its own, if any. O(log g): the list is sorted.
fn own_grouping(doc: &Document, index: BarIndex) -> Option<BeatGrouping> {
    let own = doc.meter_map().bar_groupings();
    own.binary_search_by_key(&index, |(bar, _)| *bar)
        .ok()
        .and_then(|i| own.get(i))
        .map(|(_, grouping)| *grouping)
}

/// The commands that count every selected bar by `grouping` (AH10), or as its time signature says
/// with `None`: one [`Command::SetBarGrouping`] for each bar where something changes. Free bars are
/// passed over. The time signature that is drawn does not change.
///
/// A grouping that is the section's own is not repeated on the bar: the bar then follows its
/// section, also when that changes later. And `None` in a section with a grouping counts the bar
/// as that section: a time signature "says" its grouping too.
///
/// O(b log m) for b bars.
#[must_use]
pub fn group_beats_commands(
    doc: &Document,
    selection: &Selection,
    grouping: Option<BeatGrouping>,
) -> Vec<Command> {
    let Some((first, last)) = selection.bar_span(doc) else {
        return Vec::new();
    };
    let map = doc.meter_map();
    let mut commands = Vec::new();
    for i in first.get()..=last.get() {
        let index = BarIndex::new(i);
        let free = map
            .irregular_bars()
            .binary_search_by_key(&index, |(bar, _)| *bar)
            .ok()
            .and_then(|k| map.irregular_bars().get(k))
            .is_some_and(|(_, irregular)| irregular.kind == BarKind::Free);
        let Some(bar) = doc.bars().id_at(index).filter(|_| !free) else {
            continue;
        };
        // What the bar is counted by without a grouping of its own.
        let section = map
            .meter_change_in_force(index)
            .and_then(|change| change.grouping.or_else(|| usual_grouping(&change.meter)));
        let wanted = grouping.filter(|grouping| Some(*grouping) != section);
        if own_grouping(doc, index) != wanted {
            commands.push(Command::SetBarGrouping {
                bar,
                grouping: wanted,
            });
        }
    }
    commands
}
