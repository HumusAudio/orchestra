# ADR-0007 — Performance policy: reference hardware, budgets, real-time rules

- **Status:** Accepted (budgets are initial targets; changing them requires a new ADR)
- **Measured** in milliseconds for the first time on 2027-01-01 (SCALETTA F2.23a): section "Measurements". The
  budgets do not change.
- **Date:** 2026-10-28

## Context

Efficiency is the number-one priority (CLAUDE.md §5). Musicians often work on modest laptops, and
real-time audio has hard deadlines: a missed buffer is an audible click.

## Decision

### Reference hardware

A mid-range laptop of about five years ago: 4 cores / 8 threads (Core i5-1135G7 or Ryzen 5 5500U
class), 8 GB RAM, integrated GPU, SSD, 1080p screen. Every feature must run well there.

### Initial budgets (to be calibrated after the first measurements)

| Area | Budget |
|---|---|
| Audio callback | ≤ 50 % of the buffer period (256 frames @ 48 kHz ≈ 5.3 ms → ≤ 2.6 ms) with the *reference project* (16 audio + 16 MIDI tracks, internal instruments only); **zero xruns in 10 minutes** |
| Input → frame | ≤ 50 ms |
| Scroll/zoom 100 bars × 10 staves | 60 fps with GPU, ≥ 30 fps software rendering |
| Re-layout after editing one note | ≤ 16 ms |
| Startup to interactive | ≤ 3 s |
| Open a 100-bar score | ≤ 1 s |
| RAM at rest, empty project | ≤ 250 MB |

### Rules

1. **Audio thread:** no allocations, no locks, no I/O, no unbounded waits. Communication only
   through fixed-capacity lock-free structures. A test fails if the audio thread allocates (via an
   allocation-counting global allocator in test builds).
2. **Choose the best algorithm and data structure from the start** and document the complexity in
   the comment; then measure. Never optimise at random.
3. **Every hot path has a benchmark** (`cargo xtask bench`). Prefer deterministic measures
   (instruction counts, allocation counts) to wall-clock times, which are noisy on shared CI
   runners.
4. **Incremental layout and rendering:** never recompute the whole score for one note.
5. **Software rendering fallback** when no GPU is available.
6. **Video through low-resolution proxy files** for editing; full resolution only for export.
7. **Every new dependency** is also evaluated for binary size and compile time.

## Measurements (SCALETTA F2.23a, 2027-01-01)

Taken with `cargo xtask timings` (owner's choices AJ1–AJ8), a release build, on the development machine: an **Intel N150**
(4 cores, 15 GB), which is weaker than the reference hardware (ADR-0042). A budget kept here should be kept there too;
one missed by little is an open question. Code: `main` at 68b8fc9. Milliseconds; *work* is the command, the engraving,
the layout and the recording, *total* adds the drawing of what changed in a window of 1280 × 800 (1920 × 1080 for
`scroll` and `zoom`). Medians of 15 runs (normal), 5 (heavy), 120 steps (`scroll`, `zoom`).

**Normal score** (100 bars, 10 staves), the one the budgets are about: everything is within them.

| Case | Work | Total | Worst | Budget |
|---|---|---|---|---|
| Open: file read, engraved, shown | 22.4 | 24.3 | 40.1 | 1000 |
| One step of scrolling, 1080p | 0.3 | 3.6 | 8.3 | 33 |
| One step of zoom, 1080p | 0.2 | 5.1 | 10.7 | 33 |
| A note typed | 0.8 | 3.0 | 4.8 | 50 |
| A note moved: re-layout (work) | 0.6 | 2.9 | 0.7 | 16 |
| Previous measure repeated, 2 bars | 1.8 | 4.0 | 5.2 | 50 |
| New meter, whole score | 17.8 | 21.5 | 25.7 | 50 |
| New key, whole score | 14.7 | 17.9 | 22.5 | 50 |
| An instrument added | 12.8 | 15.6 | 19.3 | 50 |
| Spacing of the whole score | 5.4 | 7.5 | 10.0 | 50 |

**Heavy score** (1000 bars, 30 staves), where the budgets are **targets** (AJ5). Everyday work is within them: a note typed
4.0, a scroll step 7.0, two bars repeated 25.1. These are over:

| Case | Work | Total | Worst | Target |
|---|---|---|---|---|
| Open: read 511, shown 431 | 941.6 | 943.7 | 1105.0 | 1000 |
| New meter up to the next change | 84.2 | 87.5 | 119.2 | 50 |
| New key | 430.1 | 433.3 | 538.3 | 50 |
| An instrument added | 380.5 | 382.7 | 407.4 | 50 |
| Spacing of the whole score | 152.3 | 154.1 | 163.0 | 50 |
| 60 bars rewritten in the model alone (ADR-0026 R11) | 30.7 | 30.7 | 33.4 | 16 |
| Played notes updated after a dynamic (ADR-0027 §9) | 0.83 | 0.83 | 1.65 | 1 |

**From instructions to time.** The counts of the same steps give **3.4 to 4.6 instructions per nanosecond** here (a new
key: 57.6 M in 14.7 ms). The earlier estimates used 1 (F1.16c) and 1.5 (the notes of Phase 2B): they were about three to
four times too high.

**In a real window** (`--window`, one run by the owner on the same machine, normal score, window of 1920 × 1016):

| Measure | Result | Budget |
|---|---|---|
| Scrolling for 5 s | 165 frames/s; median 6.0 ms, 99 in 100 within 7.9, worst 10.1 | ≥ 30 software, 60 GPU |
| Zooming for 5 s | 136 frames/s; median 7.4 ms, 99 in 100 within 9.3, worst 10.0 | ≥ 30 software, 60 GPU |
| Start, from the program's first line to the first frame | 27 ms | 3000 |
| Memory with an empty project | 32 MB | 250 |

The start is a warm one: the program had just been run, so its files were already in memory. Even the worst frame is
within the 16.7 ms of 60 frames a second, so the GPU need not be measured again (AJ7).

## Alternatives rejected

- **"Make it work, optimise later":** in a real-time, incremental architecture, the data
  structures *are* the performance; changing them later means rewriting.

## Consequences

- The reference project and the measuring harness must be built early (Phase 3 for audio,
  Phase 2 for layout).
- Benchmarks run in CI; regressions are visible in PRs.
