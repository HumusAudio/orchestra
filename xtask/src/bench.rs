// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo xtask bench`: the instruction-count benchmarks (ADR-0016) and the regression gate
//! against an older commit (ADR-0017), whole or one shard at a time (ADR-0069).
//!
//! # Two modes
//! - `cargo xtask bench` runs every Gungraun benchmark of the workspace and prints the counts,
//!   with the difference from the previous local run. Nothing is enforced.
//! - `cargo xtask bench --compare <rev>` first measures the **merge base** of `HEAD` and `<rev>`
//!   (for a feature branch and `origin/main`: the commit of `main` the branch started from, or
//!   last merged), then measures the working tree against it and **fails** if an instruction
//!   count grew by more than [`INSTRUCTION_LIMIT`]. This is what CI runs on every branch except
//!   `main` (ADR-0017).
//!
//! # One shard
//! Both modes accept `--shard <n>/<count>`: only the cases of that shard are measured, on both
//! sides when comparing. CI starts one job per shard, because everything together takes more than
//! an hour (ADR-0069); `shards.rs` has the division. With `--marker-key` as well, nothing is
//! measured: the key that identifies the code of both sides is printed, and CI skips a shard that
//! already passed with the same key.
//!
//! # Why measure both sides in the same run?
//! Instruction counts are deterministic for a given binary, but they change with the compiler,
//! Valgrind and the machine image. Measuring the base commit in the same job, with the same
//! tools, is what makes the two numbers comparable; a baseline cached from an earlier run (or
//! committed to the repository) could have been produced by different tools and would report
//! changes nobody made (ADR-0017, alternatives).
//!
//! # Why the merge base and not the tip of `<rev>`?
//! A branch must be judged on its own changes. If `main` moved on after the branch was created,
//! its tip contains other people's changes, and a regression (or an improvement) there would be
//! wrongly attributed to the branch.
//!
//! # How the base commit is built without touching `.git`
//! `git archive <commit> | tar -x` exports the files of that commit into
//! `target/bench-base/`, a plain directory. A `git worktree` would be the classic tool, but it
//! writes into `.git/` (read-only in the development sandbox, see ROADMAP) and must be cleaned
//! up explicitly.
//!
//! The export is built in its **own** target directory, `target/bench-base-target/`. Sharing
//! `target/` with the current tree looks attractive (dependencies compiled once) but is wrong:
//! cargo names the artifacts of workspace members from paths *relative to the workspace root*,
//! so both trees produce the same file names, and cargo's freshness check (based on file
//! modification times) can then take the base commit's benchmark binaries for up to date and run
//! them for the current tree. That happened in CI during F1.03b: the "current" run reported the
//! benchmark names of the base commit. The separate directory costs one more build of the
//! dependencies.
//!
//! # One target directory per base commit
//! The export keeps the **commit's** file times (`git archive` writes them), so cargo's freshness
//! check cannot tell two base commits apart by their sources: after a comparison with a newer
//! base, a comparison with an older one found the newer one's build "up to date" and measured
//! the wrong code, or failed to build (found 2026-11-02, fixed in the fourth codebase review,
//! D3). The base is therefore built in `target/bench-base-target/<first 12 digits of its
//! hash>/`: comparing again with the same base (the common case, a branch against `main` while
//! `main` does not move) stays incremental, and another base gets a fresh directory. The
//! directories of other bases are removed at each comparison, so at most one is kept.
//!
//! # Accepting a deliberate regression
//! Sometimes a slower result is the right one (a necessary check, a more general algorithm). If
//! the message of the `HEAD` commit has the trailer `Bench-regression: accepted` (with the reason
//! written in the message body), the comparison is still run and printed, but no limit is
//! applied, so it cannot fail. A trailer rather than a pull-request label because CI runs on
//! `push` events, which do not carry labels (ADR-0017).

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::shards::{self, Shard};
use crate::{TaskError, TaskResult, capture, root, run, run_in};

/// The regression limit passed to Gungraun (`GUNGRAUN_CALLGRIND_LIMITS`): the number of
/// instructions executed (`ir`) may grow by at most 5% against the base commit (ADR-0017).
///
/// Only instructions are checked: they are the deterministic metric of ADR-0007. Cache and cycle
/// figures are Callgrind *estimates* and stay informative only. Improvements never fail.
pub(crate) const INSTRUCTION_LIMIT: &str = "ir=5%";

/// Key of the commit trailer that accepts a deliberate regression (see the module docs).
const ACCEPT_TRAILER_KEY: &str = "Bench-regression";

/// The only value of [`ACCEPT_TRAILER_KEY`] that accepts a regression (compared without regard
/// to case). Any other value is ignored: a typo in the trailer leaves the gate **on**, which is
/// the safe direction (a false failure is visible, a false pass is not).
const ACCEPT_TRAILER_VALUE: &str = "accepted";

/// Name of the Gungraun baseline holding the base commit's numbers.
const BASELINE: &str = "base";

/// Entry point of `cargo xtask bench [--compare <rev>] [--shard <n>/<count>] [--marker-key]`;
/// `args` are the arguments after `bench`, in any order.
///
/// # Errors
/// An unknown or incomplete option, or any failure of the benchmark run or of the comparison (see
/// [`compare`]).
pub(crate) fn bench(args: &[String]) -> TaskResult {
    let usage = || {
        TaskError(
            "usage: cargo xtask bench [--compare <rev>] [--shard <n>/<count>] [--marker-key]\n\
             (--marker-key needs the other two)"
                .to_owned(),
        )
    };
    let mut rev = None;
    let mut shard = None;
    let mut key_only = false;
    let mut args = args.iter();
    while let Some(option) = args.next() {
        match option.as_str() {
            "--compare" => rev = Some(args.next().ok_or_else(usage)?),
            "--shard" => shard = Some(Shard::parse(args.next().ok_or_else(usage)?)?),
            "--marker-key" => key_only = true,
            _ => return Err(usage()),
        }
    }
    match (key_only, rev, shard) {
        (false, None, _) => run_benchmarks(&root(), &[], shard),
        (false, Some(rev), _) => compare(rev, shard),
        (true, Some(rev), Some(shard)) => {
            // The key and nothing else on standard output: the workflow reads it from there.
            let base = merge_base(rev)?;
            println!(
                "{}",
                shards::marker_key(shard, &base, regression_accepted()?)?
            );
            Ok(())
        }
        (true, _, _) => Err(usage()),
    }
}

/// The merge base of `HEAD` and `rev`: the commit a branch is compared with.
///
/// # Errors
/// Fails if `rev` is unknown or the two have no common history (e.g. in a shallow clone).
fn merge_base(rev: &str) -> Result<String, TaskError> {
    capture("git", &["merge-base", "HEAD", rev])
}

/// Runs the benchmark targets of the workspace rooted at `dir`, all of them or those of `shard`,
/// with the extra environment variables `extra` (on top of the inherited environment).
///
/// # Linux
/// `cargo bench --workspace --bench '*'` builds the benchmark targets in release mode and runs
/// them; each target's `main!` (generated by Gungraun) hands the work to `gungraun-runner`, which
/// executes every benchmark function once under Valgrind's Callgrind and prints instruction
/// counts. Requires Valgrind and `gungraun-runner` of exactly the `gungraun` version in
/// Cargo.toml (see DOCUMENTATION.md).
///
/// `--bench '*'` (a glob that cargo expands itself, so no shell is involved) selects only the
/// `[[bench]]` targets: plain `cargo bench` would also run the default libtest harness of every
/// library, which has no benchmarks and only adds noise.
///
/// `TMPDIR` is forwarded to the benchmarks (`GUNGRAUN_ENVS`) when it is set: Gungraun clears the
/// environment of what it runs, and Valgrind then falls back to `/tmp` for its temporary files,
/// which fails wherever `/tmp` is not writable (e.g. the Claude Code sandbox).
///
/// # Windows and macOS
/// Valgrind does not run there, so the benchmarks are only **compiled** (`--no-run`): they cannot
/// rot unnoticed on a platform where they cannot be measured. A shard makes no difference there.
///
/// # Errors
/// Fails if the build fails or a benchmark fails (including a missing or mismatched runner, and
/// a regression beyond the limit when `extra` sets one).
fn run_benchmarks(dir: &Path, extra: &[(&str, OsString)], shard: Option<Shard>) -> TaskResult {
    if !cfg!(target_os = "linux") {
        println!(
            "\nbench: Valgrind is Linux-only, so on this platform the benchmarks are only \
             compiled (ADR-0016 §2)"
        );
        return run(
            "cargo",
            [
                "bench",
                "--workspace",
                "--locked",
                "--bench",
                "*",
                "--no-run",
            ],
        );
    }
    let mut envs: Vec<(&str, &OsStr)> = extra.iter().map(|(k, v)| (*k, v.as_os_str())).collect();
    if env::var_os("TMPDIR").is_some() {
        envs.push(("GUNGRAUN_ENVS", OsStr::new("TMPDIR")));
    }
    match shard {
        None => run_in(
            dir,
            "cargo",
            ["bench", "--workspace", "--locked", "--bench", "*"],
            &envs,
        ),
        Some(shard) => run_shard(dir, &envs, shard),
    }
}

/// Runs the cases of `shard` in the workspace rooted at `dir`, with the environment `envs`.
///
/// Whole targets go to one `cargo bench`. A target divided among shards is run once per case,
/// because Gungraun takes a single name pattern per run; what that repeats is only cargo's check
/// that the target is up to date (about 0.2 s). The cases come from the target itself (`--list`),
/// so the base commit is asked for **its** cases, which may not be those of the working tree.
///
/// Every command runs even if an earlier one failed, so one job shows all the regressions of its
/// shard.
///
/// # Errors
/// Fails if the targets or cases cannot be listed, or if any command failed.
fn run_shard(dir: &Path, envs: &[(&str, &OsStr)], shard: Shard) -> TaskResult {
    /// The arguments shared by every run. Always `--workspace`: cargo then resolves the same
    /// features whatever the target, so nothing is compiled twice.
    const BENCH: [&str; 3] = ["bench", "--workspace", "--locked"];
    let targets = shards::targets(dir)?;
    let mut failures = Vec::new();

    let mut whole: Vec<&str> = BENCH.to_vec();
    for target in targets.iter().filter(|target| shard.has_target(target)) {
        whole.extend(["--bench", target]);
    }
    // Without a `--bench`, cargo would run everything: skip the command instead.
    if whole.len() > BENCH.len()
        && let Err(e) = run_in(dir, "cargo", whole, envs)
    {
        failures.push(e.0);
    }

    for target in targets.iter().filter(|target| shards::is_divided(target)) {
        for case in cases(dir, envs, target)? {
            // `<file>::<group>::<function>::<id>`, without the id for a function that has none.
            let Some(function) = case.split("::").nth(2) else {
                return Err(TaskError(format!("unexpected benchmark name `{case}`")));
            };
            if !shard.has_function(target, function) {
                continue;
            }
            // The full name has no wildcard (Rust identifiers and `::`), so it matches one case.
            let args = BENCH.into_iter().chain(["--bench", target, "--", &case]);
            if let Err(e) = run_in(dir, "cargo", args, envs) {
                failures.push(e.0);
            }
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(TaskError(failures.join("\n")))
    }
}

/// The names of all the cases of the benchmark target `target` of the workspace rooted at `dir`,
/// as Gungraun's `--list` prints them (`<name>: benchmark`, one per line). Builds the target if
/// needed; measures nothing.
///
/// # Errors
/// Fails if cargo fails or no case is found: a change of the list's format must not look like a
/// shard with nothing to do.
fn cases(dir: &Path, envs: &[(&str, &OsStr)], target: &str) -> Result<Vec<String>, TaskError> {
    println!("\n▶ listing the cases of {target}");
    let output = Command::new("cargo")
        .args(["bench", "--workspace", "--locked", "--bench", target])
        .args(["--", "--list"])
        .envs(envs.iter().copied())
        .current_dir(dir)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| TaskError(format!("cannot run `cargo bench`: {e}")))?;
    let names: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.strip_suffix(": benchmark"))
        .map(str::to_owned)
        .collect();
    if output.status.success() && !names.is_empty() {
        Ok(names)
    } else {
        Err(TaskError(format!(
            "cannot list the cases of {target} ({}, {} found)",
            output.status,
            names.len()
        )))
    }
}

/// `cargo xtask bench --compare <rev>`: the regression gate of ADR-0017, for every benchmark or
/// for those of `shard` (ADR-0069).
///
/// Steps:
/// 1. find the merge base of `HEAD` and `rev`;
/// 2. export it to `target/bench-base/`, build it in `target/bench-base-target/` and benchmark
///    it, saving the numbers as the Gungraun baseline [`BASELINE`] in a fresh
///    `target/gungraun-compare/`;
/// 3. benchmark the working tree against that baseline, with [`INSTRUCTION_LIMIT`] unless the
///    `HEAD` commit accepts a regression.
///
/// Benchmarks that do not exist in the base commit have no baseline: Gungraun records them and
/// they pass. The working tree (not only `HEAD`) is measured, so the gate can also be tried
/// locally on uncommitted changes, e.g. `cargo xtask bench --compare HEAD`.
///
/// # Errors
/// Fails if a git command fails (unknown `rev`, shallow clone without the base commit), if the
/// base commit cannot be benchmarked (unless `HEAD` accepts a regression), or if an instruction
/// count grows beyond the limit.
fn compare(rev: &str, shard: Option<Shard>) -> TaskResult {
    if !cfg!(target_os = "linux") {
        // Nothing can be measured: fall back to compiling, as plain `bench` does.
        return run_benchmarks(&root(), &[], shard);
    }
    let root = root();
    let base = merge_base(rev)?;
    let short = base.get(..12).unwrap_or(&base);
    println!("\n▶ comparing the working tree with {short} (merge base of HEAD and {rev})");

    // Fresh directories every time: a stale export or a stale baseline from an earlier
    // comparison against another commit would give silently wrong results.
    let target = root.join("target");
    let base_dir = target.join("bench-base");
    // Deliberately NOT `target/` itself: see "How the base commit is built" in the module docs.
    // One directory per base commit ("One target directory per base commit"): kept between runs
    // against the same base, so rebuilding it is incremental; those of other bases are removed.
    let base_targets = target.join("bench-base-target");
    let base_target = base_targets.join(short);
    remove_other_bases(&base_targets, short)?;
    let home = target.join("gungraun-compare");
    for dir in [&base_dir, &home] {
        if dir.exists() {
            fs::remove_dir_all(dir)
                .map_err(|e| TaskError(format!("cannot remove {}: {e}", dir.display())))?;
        }
    }
    fs::create_dir_all(&base_dir)
        .map_err(|e| TaskError(format!("cannot create {}: {e}", base_dir.display())))?;
    export_commit(&base, &base_dir)?;

    let accepted = regression_accepted()?;

    // Step 2: the base commit, measured and saved as the baseline. If it cannot be measured (for
    // example it no longer builds after a toolchain bump), that is an error, unless HEAD accepts
    // a regression: then there is nothing to enforce anyway, so the working tree is measured
    // without a baseline and the reason is printed.
    let base_run = run_benchmarks(
        &base_dir,
        &[
            ("CARGO_TARGET_DIR", base_target.into_os_string()),
            ("GUNGRAUN_HOME", home.clone().into_os_string()),
            ("GUNGRAUN_SAVE_BASELINE", OsString::from(BASELINE)),
        ],
        shard,
    );
    if let Err(e) = base_run {
        if !accepted {
            return Err(e);
        }
        println!(
            "\n▶ the base commit could not be measured ({e}); HEAD has `{ACCEPT_TRAILER_KEY}: \
             {ACCEPT_TRAILER_VALUE}`, so the working tree is measured without a comparison"
        );
    }

    // Step 3: the working tree, compared with the baseline. The marker line below is what CI
    // looks for to put only this part of the output in the job summary: keep the two in sync.
    println!("\n▶ measuring the working tree against {short}");
    let mut envs = vec![
        ("GUNGRAUN_HOME", home.into_os_string()),
        ("GUNGRAUN_BASELINE", OsString::from(BASELINE)),
    ];
    if accepted {
        println!(
            "\n▶ HEAD has `{ACCEPT_TRAILER_KEY}: {ACCEPT_TRAILER_VALUE}`: the comparison is shown \
             but no limit is applied (ADR-0017)"
        );
    } else {
        envs.push((
            "GUNGRAUN_CALLGRIND_LIMITS",
            OsString::from(INSTRUCTION_LIMIT),
        ));
    }
    run_benchmarks(&root, &envs, shard).map_err(|e| {
        if accepted {
            e
        } else {
            TaskError(format!(
                "{e}\n\nIf an instruction count grew by more than the limit ({INSTRUCTION_LIMIT}) \
                 on purpose, explain why in the commit message and add the trailer \
                 `{ACCEPT_TRAILER_KEY}: {ACCEPT_TRAILER_VALUE}` (ADR-0017)."
            ))
        }
    })
}

/// Removes every entry of `dir` (the per-base target directories) except `keep`, so only the
/// build of the base being compared stays on disk. A missing `dir` is fine (the first
/// comparison). O(entries).
///
/// # Errors
/// Fails if `dir` exists but cannot be read, or an entry cannot be removed.
fn remove_other_bases(dir: &Path, keep: &str) -> TaskResult {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(TaskError(format!("cannot read {}: {e}", dir.display()))),
    };
    for entry in entries {
        let entry = entry.map_err(|e| TaskError(format!("cannot read {}: {e}", dir.display())))?;
        if entry.file_name() == OsStr::new(keep) {
            continue;
        }
        let path = entry.path();
        // Before this layout the base was built directly in `dir`: its `release/`, `debug/` and
        // cargo's own files are removed here too, once.
        let removed = if path.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        removed.map_err(|e| TaskError(format!("cannot remove {}: {e}", path.display())))?;
    }
    Ok(())
}

/// Exports the files of `commit` into the existing, empty directory `dest`, with
/// `git archive <commit> | tar -x -C <dest>`.
///
/// The pipe is built in Rust (no shell), so no quoting issues arise. `tar` is present on every
/// Linux system, which is the only platform where the comparison runs.
///
/// # Errors
/// Fails if either program cannot be started or exits with a non-zero status.
fn export_commit(commit: &str, dest: &Path) -> TaskResult {
    println!("\n▶ git archive {commit} | tar -x -C {}", dest.display());
    let mut archive = Command::new("git")
        .args(["archive", "--format=tar", commit])
        .current_dir(root())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| TaskError(format!("cannot run `git archive`: {e}")))?;
    let Some(stdout) = archive.stdout.take() else {
        return Err(TaskError("`git archive` has no output pipe".to_owned()));
    };
    let untar = Command::new("tar")
        .arg("-x")
        .arg("-C")
        .arg(dest)
        .stdin(stdout)
        .status()
        .map_err(|e| TaskError(format!("cannot run `tar`: {e}")))?;
    let archived = archive
        .wait()
        .map_err(|e| TaskError(format!("`git archive` did not finish: {e}")))?;
    if archived.success() && untar.success() {
        Ok(())
    } else {
        Err(TaskError(format!(
            "exporting {commit} failed (git archive: {archived}, tar: {untar})"
        )))
    }
}

/// Whether the `HEAD` commit accepts a regression: its message has the trailer
/// `Bench-regression: accepted` (value compared without regard to case).
///
/// Git itself parses the trailers (`%(trailers:key=…,valueonly)`), with the same rules the
/// `commit-msg` hook relies on for `User-visible`: the trailer must be in the last paragraph.
///
/// # Errors
/// Fails if `git log` fails.
fn regression_accepted() -> Result<bool, TaskError> {
    let format = format!("--format=%(trailers:key={ACCEPT_TRAILER_KEY},valueonly)");
    let values = capture("git", &["log", "-1", &format])?;
    Ok(values
        .lines()
        .any(|v| v.trim().eq_ignore_ascii_case(ACCEPT_TRAILER_VALUE)))
}
