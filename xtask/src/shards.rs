// SPDX-License-Identifier: GPL-3.0-or-later

//! The division of the benchmarks into shards, and the key that says "this code was already
//! measured" (ADR-0069).
//!
//! # Why shards?
//! Measuring everything twice (ADR-0017) takes more than an hour on one CI machine. The CI job is
//! therefore a matrix of [`SHARD_COUNT`] jobs; each one measures its own cases on **both** sides,
//! so every comparison still happens on one machine with one set of tools.
//!
//! # How the division stays complete
//! [`NAMED_SHARDS`] names what the first shards measure; **everything else belongs to the last
//! one**. A new benchmark is therefore measured even if nobody touches the table, and
//! [`shard_of`] gives exactly one shard for every case by construction: no case can be measured
//! twice or forgotten.
//!
//! # The key of a passed shard
//! [`marker_key`] identifies the code of both sides. CI stores it when a shard passes and skips
//! the measurement when it finds the same key again, which happens when a push changes only
//! documents.

use std::ffi::OsStr;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::{TaskError, capture, root};

/// What a shard measures of one benchmark target (one file in a crate's `benches/`).
enum Share {
    /// The whole target, by name.
    Target(&'static str),
    /// Some functions of a target: its name, then the functions. The functions that no shard
    /// names go to the last shard.
    Functions(&'static str, &'static [&'static str]),
}

/// The shards that name their work, in order; the last shard (not here) measures the rest.
///
/// # Balance
/// Measured on 2026-12-30 (CI run 52810041269, seconds for one side): about 515, 485, 500 and
/// 525. A function of `notation_view` takes about 28 s or a multiple of that, whatever it
/// measures: nearly all of it is its `heavy` case (the `normal` one takes 2 to 6 s), so the number
/// of functions matters more than their instruction counts. ADR-0069 AF4 says when to divide
/// again.
const NAMED_SHARDS: [&[Share]; 3] = [
    &[Share::Functions(
        "notation_view",
        &[
            "respell_step",
            "key_step",
            "instruments_step",
            "repeat_bar_step",
            "insert_bar_step",
            "spelling_step",
            "ottava_step",
            "plain_values_step",
            "repeat_selection_step",
        ],
    )],
    &[Share::Functions(
        "notation_view",
        &[
            "dynamic_step",
            "hairpin_step",
            "slur_step",
            "repeat_two_bars_step",
            "delete_bars_step",
            "meter_step",
            "move_voice_step",
            "break_step",
            "scroll_step",
            "zoom_step",
            "select_range",
            "arrow_step",
            "note_entry",
            "pitch_step",
            "delete_step",
            "duration_step",
            "paste_step",
        ],
    )],
    &[
        Share::Target("layout"),
        Share::Target("editor"),
        Share::Target("parts"),
    ],
];

/// How many shards there are: the named ones and the one that measures the rest. The matrix in
/// `.github/workflows/ci.yml` must list exactly these (a test checks it).
pub(crate) const SHARD_COUNT: usize = NAMED_SHARDS.len() + 1;

/// One shard, counted from 1 as in `--shard 1/4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shard(usize);

impl Shard {
    /// Reads `<n>/<count>`, e.g. `1/4`.
    ///
    /// The count is written although it can only be [`SHARD_COUNT`]: if the workflow and the
    /// table disagreed (a shard added on one side only), some cases would never be measured, and
    /// this makes the job fail instead.
    ///
    /// # Errors
    /// Fails if the text has another form, the count is not [`SHARD_COUNT`], or the shard does
    /// not exist.
    pub(crate) fn parse(text: &str) -> Result<Self, TaskError> {
        let numbers = text
            .split_once('/')
            .and_then(|(n, count)| Some((n.parse().ok()?, count.parse().ok()?)));
        match numbers {
            Some((n, SHARD_COUNT)) if (1..=SHARD_COUNT).contains(&n) => Ok(Self(n)),
            _ => Err(TaskError(format!(
                "`{text}` is not a shard: expected 1/{SHARD_COUNT} to {SHARD_COUNT}/{SHARD_COUNT}"
            ))),
        }
    }

    /// Whether this shard measures the whole target `target` (never true for a divided one).
    pub(crate) fn has_target(self, target: &str) -> bool {
        !is_divided(target) && shard_of(target, "") == self.0
    }

    /// Whether this shard measures `function` of the divided target `target`.
    pub(crate) fn has_function(self, target: &str, function: &str) -> bool {
        shard_of(target, function) == self.0
    }
}

/// Whether `target` is divided by function among several shards.
pub(crate) fn is_divided(target: &str) -> bool {
    NAMED_SHARDS
        .iter()
        .flat_map(|shares| shares.iter())
        .any(|share| matches!(share, Share::Functions(name, _) if *name == target))
}

/// The number (from 1) of the only shard that measures `function` of `target`; for a target that
/// is not divided the function does not matter.
///
/// O(size of the table), a few dozen comparisons.
fn shard_of(target: &str, function: &str) -> usize {
    NAMED_SHARDS
        .iter()
        .position(|shares| {
            shares.iter().any(|share| match share {
                Share::Target(name) => *name == target,
                Share::Functions(name, functions) => {
                    *name == target && functions.contains(&function)
                }
            })
        })
        // Not named anywhere: the last shard, which is also the first index after the table.
        .map_or(SHARD_COUNT, |index| index + 1)
}

/// The names of the benchmark targets of the source tree `dir`, sorted: the files
/// `crates/<crate>/benches/<name>.rs`.
///
/// Read from the directories and not from `cargo metadata`, whose JSON would need a parser (xtask
/// has no dependencies). Every benchmark of the workspace follows this layout, cargo's default.
///
/// # Errors
/// Fails if a directory cannot be read. A crate without `benches/` is fine.
pub(crate) fn targets(dir: &Path) -> Result<Vec<String>, TaskError> {
    let mut names = Vec::new();
    for krate in paths_in(&dir.join("crates"))? {
        let benches = krate.join("benches");
        if !benches.is_dir() {
            continue;
        }
        for path in paths_in(&benches)? {
            if path.extension() == Some(OsStr::new("rs"))
                && let Some(name) = path.file_stem().and_then(OsStr::to_str)
            {
                names.push(name.to_owned());
            }
        }
    }
    names.sort();
    Ok(names)
}

/// The paths of the entries of the directory `dir`, in no particular order.
///
/// # Errors
/// Fails if the directory or one of its entries cannot be read.
fn paths_in(dir: &Path) -> Result<Vec<std::path::PathBuf>, TaskError> {
    fs::read_dir(dir)
        .and_then(|entries| entries.map(|entry| entry.map(|e| e.path())).collect())
        .map_err(|e| TaskError(format!("cannot read {}: {e}", dir.display())))
}

/// Whether the tracked file `path` (relative to the root, with `/`) is a document, which cannot
/// change a measurement: Markdown anywhere, and everything in `docs/`.
///
/// The list says what to **ignore**, so a kind of file nobody thought of means a new measurement:
/// a mistake here costs time, not a missed regression (ADR-0069 AF7). It is right as long as no
/// document is compiled into the program, which a test checks.
fn is_document(path: &str) -> bool {
    path.starts_with("docs/")
        || Path::new(path)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

/// The lines of a `git ls-tree -r -z` listing that are not documents.
///
/// Each entry is `<mode> <type> <hash>\t<path>`, ended by a NUL (`-z`: paths are never quoted).
/// The hash is that of the file's contents, so the listing describes the code completely.
fn without_documents(listing: &str) -> String {
    listing
        .split_terminator('\0')
        .filter(|entry| {
            // An entry without a tab cannot happen; keeping it is the safe direction.
            entry
                .split_once('\t')
                .is_none_or(|(_, path)| !is_document(path))
        })
        .flat_map(|entry| [entry, "\n"])
        .collect()
}

/// A hash of every tracked file of `commit` except the documents.
///
/// Two commits with the same fingerprint have the same code, workflow, lock file, toolchain file
/// and assets. Git computes the hash (`git hash-object --stdin`), so no hash function is written
/// here and xtask keeps having no dependencies.
///
/// # Errors
/// Fails if a git command fails.
fn fingerprint(commit: &str) -> Result<String, TaskError> {
    let listing = capture("git", &["ls-tree", "-r", "-z", "--full-tree", commit])?;
    let failed = |e: std::io::Error| TaskError(format!("cannot run `git hash-object`: {e}"));
    let mut child = Command::new("git")
        .args(["hash-object", "--stdin"])
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    // The pipe is closed at the end of this statement (the handle is dropped), which is what tells
    // git that the input is complete. Git writes nothing before that, so the two cannot block
    // each other.
    child
        .stdin
        .take()
        .ok_or_else(|| TaskError("`git hash-object` has no input pipe".to_owned()))?
        .write_all(without_documents(&listing).as_bytes())
        .map_err(failed)?;
    let output = child.wait_with_output().map_err(failed)?;
    let hash = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if output.status.success() && !hash.is_empty() {
        Ok(hash)
    } else {
        Err(TaskError(format!(
            "`git hash-object` failed ({})",
            output.status
        )))
    }
}

/// The key under which CI remembers that `shard` passed, comparing `HEAD` with `base`.
///
/// It has every input of the verdict: the shard and the number of shards, whether a regression
/// was `accepted`, and the fingerprints of the two sides. A pass without a limit (`accepted`)
/// has its own key, so it never counts for a commit that must respect the limit (ADR-0069 AF8).
/// `v1` is the version of this format: change it to forget every earlier pass.
///
/// # Errors
/// Fails if a git command fails.
pub(crate) fn marker_key(shard: Shard, base: &str, accepted: bool) -> Result<String, TaskError> {
    let gate = if accepted { "accepted" } else { "limit" };
    Ok(format!(
        "bench-passed-v1-{}of{SHARD_COUNT}-{gate}-{}-{}",
        shard.0,
        fingerprint("HEAD")?,
        fingerprint(base)?
    ))
}

#[cfg(test)]
mod tests {
    //! The table against the benchmarks that exist, the workflow against the table, and the
    //! assumption behind the documents' exclusion.

    use super::*;

    /// Every `.rs` file under `dir`, at any depth.
    fn rust_files(dir: &Path) -> Vec<std::path::PathBuf> {
        let mut found = Vec::new();
        for path in paths_in(dir).unwrap() {
            if path.is_dir() {
                found.extend(rust_files(&path));
            } else if path.extension() == Some(OsStr::new("rs")) {
                found.push(path);
            }
        }
        found
    }

    /// The table names only targets and functions that exist, each once: a renamed benchmark must
    /// be renamed here too, or it would move silently to the last shard and unbalance it.
    #[test]
    fn the_table_names_existing_benchmarks_once() {
        let targets = targets(&root()).unwrap();
        let mut seen = std::collections::HashSet::new();
        for share in NAMED_SHARDS.iter().flat_map(|shares| shares.iter()) {
            match share {
                Share::Target(name) => {
                    assert!(targets.iter().any(|t| t == name), "no target {name}");
                    assert!(seen.insert((*name, "")), "{name} is named twice");
                    assert!(!is_divided(name), "{name} is both whole and divided");
                }
                Share::Functions(name, functions) => {
                    let file = rust_files(&root().join("crates"))
                        .into_iter()
                        .find(|path| path.ends_with(format!("benches/{name}.rs")))
                        .unwrap();
                    let source = fs::read_to_string(file).unwrap();
                    for function in *functions {
                        assert!(
                            source.contains(&format!("fn {function}(")),
                            "no benchmark {name}::{function}"
                        );
                        assert!(seen.insert((*name, *function)), "{function} is named twice");
                    }
                }
            }
        }
    }

    /// Every target that is not divided is in exactly one shard, a function of a divided one too
    /// (named or not), and a benchmark nobody named is measured by the last shard.
    #[test]
    fn every_case_has_exactly_one_shard() {
        let shards: Vec<Shard> = (1..=SHARD_COUNT).map(Shard).collect();
        for target in targets(&root()).unwrap() {
            let owners = shards.iter().filter(|s| s.has_target(&target)).count();
            assert_eq!(owners, usize::from(!is_divided(&target)), "{target}");
        }
        for function in ["scroll_step", "respell_step", "a_new_benchmark"] {
            let owners = shards
                .iter()
                .filter(|s| s.has_function("notation_view", function))
                .count();
            assert_eq!(owners, 1, "{function}");
        }
        assert!(Shard(SHARD_COUNT).has_target("a_new_target"));
        assert!(Shard(SHARD_COUNT).has_function("notation_view", "a_new_benchmark"));
    }

    /// Target names are unique in the workspace: they are what `--bench` and the table use.
    #[test]
    fn target_names_are_unique() {
        let names = targets(&root()).unwrap();
        assert!(names.windows(2).all(|pair| pair[0] != pair[1]), "{names:?}");
    }

    /// The workflow starts every shard of the table, and no other.
    #[test]
    fn the_workflow_runs_every_shard() {
        let workflow = fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
        let numbers: Vec<String> = (1..=SHARD_COUNT).map(|n| n.to_string()).collect();
        let matrix = format!("shard: [{}]", numbers.join(", "));
        assert!(workflow.contains(&matrix), "ci.yml must have `{matrix}`");
        let count = format!("SHARD: ${{{{ matrix.shard }}}}/{SHARD_COUNT}");
        assert!(workflow.contains(&count), "ci.yml must have `{count}`");
    }

    /// Only `<n>/<count>` with the table's own count is accepted.
    #[test]
    fn shards_are_parsed_strictly() {
        assert_eq!(Shard::parse("1/4").unwrap(), Shard(1));
        assert_eq!(Shard::parse("4/4").unwrap(), Shard(4));
        for wrong in ["0/4", "5/4", "1/3", "1", "", "a/4", "1/4/4"] {
            assert!(Shard::parse(wrong).is_err(), "{wrong}");
        }
    }

    /// Documents do not count in the fingerprint; code, workflow, lock file and assets do.
    #[test]
    fn only_documents_are_ignored() {
        for path in ["README.md", "crates/ui/NOTES.MD", "docs/guide/it/main.typ"] {
            assert!(is_document(path), "{path}");
        }
        for path in [
            "Cargo.lock",
            ".github/workflows/ci.yml",
            "crates/ui/src/score.rs",
            "crates/docs/src/lib.rs",
            "assets/logo/orchestra-logo.svg",
            "README",
        ] {
            assert!(!is_document(path), "{path}");
        }
        let listing = "100644 blob aa\tREADME.md\x00100644 blob bb\tsrc/a b.rs\x00";
        assert_eq!(without_documents(listing), "100644 blob bb\tsrc/a b.rs\n");
    }

    /// No source of the program or of a benchmark uses a document: otherwise a change to it could
    /// change a measurement, and [`is_document`] would be wrong.
    ///
    /// Two checks: no `include…!` of a document anywhere in the crates, and no mention of one in
    /// a string of a benchmark, which could read it while it runs.
    #[test]
    fn no_document_enters_the_program() {
        let names_document = |text: &str| {
            text.contains(".md\"") || text.contains(".typ\"") || text.contains("docs/")
        };
        for path in rust_files(&root().join("crates")) {
            let source = fs::read_to_string(&path).unwrap();
            for name in ["include_str!", "include_bytes!", "include!"] {
                for (start, _) in source.match_indices(name) {
                    // The path is within the same statement, possibly inside `concat!`.
                    let rest = &source[start..];
                    let statement = &rest[..rest.find(';').unwrap_or(rest.len())];
                    assert!(!names_document(statement), "{}: {name}", path.display());
                }
            }
            if path.components().any(|part| part.as_os_str() == "benches") {
                for line in source.lines().filter(|l| !l.trim_start().starts_with("//")) {
                    assert!(!names_document(line), "{}: {line}", path.display());
                }
            }
        }
    }
}
