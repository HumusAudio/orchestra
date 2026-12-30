# ADR-0069 — The benchmark gate in parallel shards, and no second measurement of the same code

- **Status:** Accepted (owner, 2026-12-30: AF1–AF8 approved as recommended)
- **Date:** 2026-12-30
- **Refines:** ADR-0017 §1 (the comparison runs in several jobs, each comparing in the same
  job as today) and §7 (what the required check `bench (instruction counts)` stands for).
- **Does not change:** ADR-0017 §3 (instructions only, +5%), §4–§6 (batches, new benchmarks, the
  trailer), ADR-0016, and the required checks of ADR-0030.

## Context

The `bench` job has grown with the program. On branches it took 26 minutes on 2026-12-21, 60 on
2026-12-27 and 73 on 2026-12-30. That day another runner, about 30% slower, reached the job's limit
of 90 minutes and GitHub cancelled it. A working session lasts about an hour, so the gate now
takes longer than the work it checks.

Where the 73 minutes go (run 52810041269, commit `f035048`):

| Part | Minutes |
|---|---|
| Building the benchmarks, base and branch | 5.3 |
| Measuring the base | 33.4 |
| Measuring the branch | 33.8 |
| of which `notation_view` | 20.9 |
| of which `layout` | 6.1 |
| of which the other 21 targets | 6.8 |

- The targets run one after the other.
- Most functions of `notation_view` take 27 to 29 seconds, or a multiple of that, whatever they
  measure; nearly all of it is the `heavy` case (the `normal` one takes 2 to 6 seconds). This
  suggests that preparing the heavy score under Valgrind, not the measured step, takes the time;
  it has not been verified.
- Every push measures everything again, even when only documents changed: `1884bac` touched only
  `SCALETTA.md` and started a new comparison of about an hour and a quarter.
- No document is compiled into the program or read by a benchmark (checked on 2026-12-30: no
  `include_str!` or `include_bytes!` of an `.md` or `.typ` file, no path into `docs/`).
- Gungraun 0.20 takes one name filter per run (`GUNGRAUN_FILTER`, a wildcard pattern over
  `FILE::GROUP::FUNCTION::ID`). A target can therefore be divided without renaming its cases, so
  their baselines remain (a new name would start without one, ADR-0017 §4).

## Decision

### Shards

- **AF1 — Four jobs instead of one.** A matrix job runs `cargo xtask bench --compare origin/main
  --shard <n>/4`. Each shard builds the base and the branch and measures **its own cases on both,
  on the same machine**: this is ADR-0017 §1, case by case. The four may get different machines;
  that is harmless, because no number of one shard is compared with a number of another.
- **AF2 — The division is a table in `xtask`**, by target and, for `notation_view`, by function,
  balanced on the measured times (about 8.5 minutes a side for each shard). What the table does
  not name goes to the last shard, so a new benchmark is never left out by mistake. A test checks
  that every case belongs to exactly one shard.
- **AF3 — One required check, with today's name.** A last job, `bench (instruction counts)`,
  waits for the shards and passes only if **all** of them succeeded. It runs even after a failure
  (`if: always()`) and checks the results itself, because GitHub counts a skipped required job as
  passed. The ruleset of `main` does not change. The job also joins the numbers in one summary.
- **AF4 — Limits.** Each shard has a `timeout-minutes` of 60. When the slowest shard takes more
  than 30 minutes on a usual runner, shards are added or rebalanced; that needs no new ADR.
- **AF5 — `main` and local runs.** `main` uses the same shards, without a comparison, as today.
  Without `--shard`, `cargo xtask bench` measures everything, as today.

### Not measuring the same code twice

- **AF6 — A shard that passed is not repeated for the same code.** When a shard passes, it stores
  a marker in the GitHub Actions cache. A later run on the branch that finds a marker with exactly
  the same key skips the measurement, says so in the summary and links the run that measured. The
  key contains:
  - the shard and the number of shards;
  - a fingerprint of the branch's files and one of the merge base's files;
  - whether the regression was accepted by the trailer.
- **AF7 — The fingerprint covers every tracked file except a short list**: `*.md` files, and
  `docs/`. Anything else, including the workflow, `Cargo.lock`, the toolchain file, assets and
  files of a kind not yet foreseen, means a new measurement. An error in the list can then only
  cost time, as long as no document enters the program; a test fails if a source file includes one.
- **AF8 — An accepted regression stays visible.** A pass obtained with `Bench-regression:
  accepted` counts only for commits that have the trailer too. Without it, the shard is measured
  again with the limit on, as before. A pass obtained with the limit on counts for both.

The marker holds **a result, never numbers to compare with**. This is not the cached baseline that
ADR-0017 rejected: a comparison always measures both sides in the same job. If the marker is
missing or evicted (the cache drops entries unused for 7 days), the shard is simply measured. The
weekly run and the runs on `main` always measure.

## Expected effect

These are estimates from the run above, to be verified on the implementing pull request:

| Case | Before | Expected |
|---|---|---|
| Code changed, usual runner | 73 min | about 25 min |
| Code changed, runner 30% slower | more than 90 min | about 32 min |
| Only documents changed after a pass | 73 min | a few minutes at most |

Measured on the implementing pull request (#195): 14, 16, 22 and 27 minutes for the four shards of
run 52854364607, and 21 to 30 in the first run, where three of the four runners were slow.

## Alternatives

- **Only raising the limit** (done separately, PR #194): avoids the cancellations, not the wait.
- **Running the targets in parallel on one machine:** one build instead of four, but Valgrind
  processes would share memory and caches with each other, and `notation_view` alone would still
  take about 42 minutes unless it were divided too.
- **More than four shards:** six would save about 6 more minutes, for two more builds of both
  sides. AF4 leaves this open.
- **Measuring only the targets whose crates changed:** almost every step changes `core-model`,
  `notation-layout` or `ui`, on which the slowest target depends, so it would rarely help.
- **Moving the comparison to after the merge, or to a nightly run:** a regression would reach
  `main` first, against ADR-0017 §7.
- **Fewer or smaller cases:** faster, but it gives up coverage of the paths with a budget.
- **Making the preparation cheaper:** promising, and compatible with this ADR. It may change the
  counts, so it needs its own measurements first.

## Consequences

- Four jobs build both sides, so the total machine time grows by about 20 minutes per run. The
  repository is public, so standard runners are free.
- More jobs start at once, so a run may wait for free runners when several branches are pushed
  together.
- A push cancels the run in progress on the same branch (`cancel-in-progress`). Shards that had
  already passed keep their marker; the others start again.
- `xtask`, `ci.yml`, `DOCUMENTATION.md` and `DOCUMENTAZIONE.md` change together. The program and
  the benchmarks do not.
