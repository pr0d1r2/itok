//! The compaction machine (T70): CPU derives the candidates, CPU verifies
//! the result, and exactly one inference call does the rewriting in
//! between.
//!
//! Compaction is a COST control, not tidiness (V84): `SPEC.md` is re-sent
//! on every turn of every session, so every byte is a tax on all future
//! work. Measured on one real session, the spec alone carried ~7M itok.
//!
//! What makes cutting SAFE is V26 -- method lives in the commit trail, not
//! the shipped text. Every invariant here landed with a long commit
//! message, so the argumentation already survives outside this file and
//! the spec can keep the RULE, its measured numbers, and its citations.
//!
//! What makes cutting HONEST is that a model cannot audit its own rewrite
//! (V80): the context that produced an edit shares its blind spot. So the
//! must-keep set is derived mechanically and checked mechanically, and a
//! deliberate removal has to be NAMED (V73) rather than merely intended.
//!
//! Lives as a test, not a second binary: `cargo nextest run` executes the
//! units below on every commit, so the verifier cannot rot, while the
//! by-hand report is `#[ignore]` -- the shape this repo already uses for
//! machinery that must compile but not run in the gate (V38).
//!
//!   cargo test --test spec_compact -- --ignored --nocapture
//!   ITOK_ALLOW_DROP=tok,tok cargo test --test spec_compact -- --ignored

use std::collections::BTreeSet;
use std::process::Command;

const DIR: &str = env!("CARGO_MANIFEST_DIR");

// ---------------------------------------------------------------- derive
//
// DELETED, not moved: sizes, the citation graph and orphan detection are
// `mth derive`, and this file held a second implementation of all
// three. `derive_report` below runs the owner instead (V64).
//
// The one thing that did NOT move is the WORKING-PRINCIPLE reading. V80-V87
// bind how the work is done rather than what is built, and low citation
// means opposite things on either side of that line: a product invariant
// nobody cites is a compaction candidate, while a process invariant nobody
// cites is NORMAL -- tasks cite the rules they implement, and no task
// "implements" refute-before-you-trust. So a bare orphan list recommends
// deleting exactly the invariants that govern the work. That is itok's
// knowledge about itok's spec, not a rule any checker owns, so it stays
// here as a caveat printed beside the report rather than as a filter
// reimplemented over it.

/// Every `<prefix><digits>` token, e.g. every `V42` / `T30` / `B7`.
///
/// Kept while the derivation went: this serves `must_keep`, which is the
/// COMPACTION VERIFIER rather than a format rule. microlith answers "is this
/// spec well formed"; this answers "did a rewrite silently drop a fact",
/// which is a claim about two texts and belongs to whoever is rewriting.
fn ids_in(text: &str, prefix: char) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter_map(|t| {
            let num = t.strip_prefix(prefix)?;
            let ok = !num.is_empty() && num.chars().all(|c| c.is_ascii_digit());
            ok.then(|| t.to_owned())
        })
        .collect()
}

// ---------------------------------------------------------------- verify

/// Everything a rewrite must not silently lose.
///
/// Three classes, each chosen because losing one is invisible to a byte
/// count and to a human skim:
///
/// - IDs (`V42`, `T30`, `B7`): a dropped citation breaks the audit trail,
///   and `spec_integrity` only catches a citation pointing at NOTHING --
///   not one that quietly stopped pointing at all.
/// - NUMBERS: the measured evidence. `~250k`, `98`, `32,074` are the
///   difference between an invariant and an opinion (V3).
/// - BACKTICKED identifiers: flag names, file names, verb names. A rewrite
///   that renames `--allow-drop` to `--allowDrop` in prose has published a
///   flag that does not exist.
fn must_keep(spec: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for p in ['V', 'T', 'B'] {
        out.extend(ids_in(spec, p));
    }
    out.extend(numbers(spec));
    out.extend(backticked(spec));
    out
}

/// Digit runs, with separators stripped so `24,927` and `24927` are the
/// same fact. Single digits are skipped: they are prose ("2 hosts", "one
/// of 3"), and treating them as facts would make the verifier fire on any
/// rewording.
fn numbers(spec: &str) -> BTreeSet<String> {
    let cleaned: String = without_ids(spec)
        .chars()
        .filter(|c| *c != ',' && *c != '_')
        .collect();
    cleaned
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| s.len() >= 2)
        .map(str::to_owned)
        .collect()
}

/// The text with every `V42`/`T30`/`B7` token blanked out.
///
/// An id and its digits are ONE fact, counted once as the id. Without this
/// an allowed `V42` drop still trips on a bare `42`, so `--allow-drop`
/// would not actually allow anything -- and a hatch that cannot be used
/// gets bypassed wholesale (V71).
fn without_ids(spec: &str) -> String {
    let mut out = String::with_capacity(spec.len());
    let mut chars = spec.chars().peekable();
    while let Some(c) = chars.next() {
        if !matches!(c, 'V' | 'T' | 'B') {
            out.push(c);
            continue;
        }
        // An id was here, so its digits are not a number of their own.
        let digits = eat_digits(&mut chars);
        out.push(if digits == 0 { c } else { ' ' });
    }
    out
}

fn eat_digits(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> usize {
    let mut n = 0usize;
    while chars.peek().is_some_and(char::is_ascii_digit) {
        let _ = chars.next();
        n = n.saturating_add(1);
    }
    n
}

/// Text inside single backticks -- the identifiers the spec promises.
fn backticked(spec: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut parts = spec.split('`');
    // Skip the text before the first backtick, then take every other run.
    let _ = parts.next();
    let mut inside = true;
    for p in parts {
        if inside && !p.is_empty() && !p.contains('\n') {
            out.insert(p.to_owned());
        }
        inside = !inside;
    }
    out
}

/// Tokens present in `old` but missing from `new`, minus the ones a caller
/// deliberately dropped.
///
/// `allow` is the V73 half: an exemption NAMES what is deliberate. Without
/// it the only way past the verifier is to put the fact back, which is the
/// point -- but a removal that IS intended must be sayable, or the tool
/// gets bypassed wholesale and stops protecting anything (V71's no-bypass
/// reasoning, applied to itself).
fn lost(old: &str, new: &str, allow: &BTreeSet<String>) -> BTreeSet<String> {
    // SET DIFFERENCE, not substring containment. The first version asked
    // `new.contains(token)`, which reported every comma-separated number as
    // lost: `must_keep` normalizes `1,000,000` to `1000000`, and that
    // string appears nowhere in the raw text. Comparing like against like
    // is the only version that can be right -- and the bug surfaced on the
    // first real pass, which is the argument for the verifier existing.
    let kept = must_keep(new);
    must_keep(old)
        .into_iter()
        .filter(|t| !allow.contains(t))
        .filter(|t| !kept.contains(t))
        .collect()
}

fn allow_from_env() -> BTreeSet<String> {
    parse_allow(&std::env::var("ITOK_ALLOW_DROP").unwrap_or_default())
}

/// A comma list of deliberately-dropped tokens. Pure, so the parse is
/// testable without mutating the environment -- which would be a race the
/// moment the suite runs parallel (V68/B5).
fn parse_allow(raw: &str) -> BTreeSet<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

fn spec_now() -> String {
    let p = std::path::Path::new(DIR).join("SPEC.md");
    std::fs::read_to_string(p).unwrap_or_default()
}

/// `SPEC.md` as of a git ref -- the baseline a rewrite is checked against.
///
/// The `GIT_*` scrub is not decoration. `-C` sets the working DIRECTORY,
/// while `GIT_DIR` and friends set the git DIRECTORY and WIN over it -- and
/// git exports them into every hook it runs, which is how this suite
/// executes on `pre-commit`. Unscrubbed, this reads whatever repository
/// invoked the gate (B19). The list is duplicated from `src/gitref.rs`
/// because an integration test cannot see a crate-private helper, and a
/// second copy that drifts is better than a test that silently reads the
/// wrong repo.
fn spec_at(git_ref: &str) -> String {
    let path = format!("{git_ref}:./SPEC.md");
    scrubbed_git()
        .args(["show", &path])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// Every variable through which the invoking repository reaches a child
/// `git`. Duplicated from `src/gitref.rs` because an integration test cannot
/// see a crate-private helper, and a second copy that might drift beats a
/// test that silently reads the wrong repo.
const GIT_ENV: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_CEILING_DIRECTORIES",
    "GIT_NAMESPACE",
    "GIT_PREFIX",
];

fn scrubbed_git() -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(DIR);
    for key in GIT_ENV {
        cmd.env_remove(key);
    }
    cmd
}

// ----------------------------------------------------------- by-hand use

/// The derivation report: what to cut, biggest first.
///
/// Runs `mth derive`, the owner. This used to be a ported copy of the
/// same three derivations, which is the duplication the extraction exists
/// to end (V64): sizes, the citation graph and orphans are one
/// implementation now, and itok reads its output instead of computing a
/// second answer that can disagree.
///
/// NOT a gate, and neither is the command: `derive` exits 0 even with
/// findings, because an uncited invariant might be a dead rule or a missing
/// citation and only a reader can say which. A gate would answer by fiat.
///
/// Printed when `mth` is absent. It names the DEV SHELL, not a sibling
/// checkout: since the release the shell wraps a pinned flake input
/// (`github:pr0d1r2/microlith`, at whatever tag `flake.nix` pins -- the
/// tag is not repeated here, because a second copy of a number that moves
/// is the defect this comment was part of), so nothing has to sit beside
/// this repo. Naming the wrong cause sends the reader to fix a layout that
/// is no longer part of the design.
const NO_MTH: &str = "mth: not on PATH -- enter the dev shell (`nix develop`, or \
                      `direnv reload`). It provides mth from a pinned flake input, \
                      so nothing needs to sit beside this repo.";

/// Every file that together IS the spec now.
///
/// `mth archive` MOVES row text into SPEC-ARCHIVE.md and the vertical split
/// (#126) MOVES rationale into `SPEC.why.md`; reading only SPEC.md would
/// call every moved fact lost.
fn whole_spec_now() -> String {
    format!(
        "{}\n{}\n{}",
        spec_now(),
        read_now("SPEC-ARCHIVE.md"),
        read_now("SPEC.why.md")
    )
}

/// The baseline counterpart of `whole_spec_now`: the same three files as of
/// `git_ref`. `spec` is the `SPEC.md` already read from that ref. A file a
/// ref predates is empty (`read_at`), so pre-split revisions still compare.
fn whole_spec_at(git_ref: &str, spec: &str) -> String {
    format!(
        "{spec}\n{}\n{}",
        read_at(git_ref, "SPEC-ARCHIVE.md"),
        read_at(git_ref, "SPEC.why.md")
    )
}

/// `#[ignore]` because it is a tool, not an assertion -- the gate compiles
/// it so it cannot rot, and a human runs it when paying down the debt
/// (V38's shape, from `live_ollama_smoke`).
///
///   cargo test --test spec_compact -- --ignored --nocapture derive_report
#[test]
#[ignore = "derivation report; run with --ignored --nocapture"]
fn derive_report() {
    let out = Command::new("mth")
        .args(["derive", "--verbose"])
        .arg(std::path::Path::new(DIR).join("SPEC.md"))
        .output();
    let Ok(out) = out else {
        // The gate hard-fails without mth (hk.pkl), so reaching this
        // by hand means the dev shell was not entered. Say which, rather
        // than printing an empty report that reads like a clean spec.
        println!("{NO_MTH}");
        return;
    };
    print!("{}", String::from_utf8_lossy(&out.stdout));
    print!("{}", String::from_utf8_lossy(&out.stderr));
    println!("\nmust-keep tokens: {}", must_keep(&spec_now()).len());
    // The caveat the owner cannot know (see the header of this file's
    // derive section): V80-V87 are WORKING principles, so their appearing
    // as orphans is normal and is not an invitation to cut them.
    println!(
        "NOTE: V80-V87 are working principles -- uncited is NORMAL there, \
         and an orphan in that band is not a candidate"
    );
}

/// The verification pass: run AFTER a rewrite, against the pre-rewrite
/// spec.
///
/// `#[ignore]` for the same reason the derivation is, plus one of its own:
/// as a gate step it would forbid every legitimate wording change that
/// drops a number, which is the noise-nobody-reads failure (V71). It is a
/// deliberate check at a deliberate moment.
#[test]
#[ignore = "verification pass; run with --ignored --nocapture"]
fn verify_against_head() {
    let base = std::env::var("ITOK_BASE").unwrap_or_else(|_| "HEAD".to_owned());
    let old = spec_at(&base);
    assert!(!old.is_empty(), "no SPEC.md at {base}");
    let new = whole_spec_now();
    let old = whole_spec_at(&base, &old);
    let missing = lost(&old, &new, &allow_from_env());
    for t in &missing {
        println!("LOST: {t}");
    }
    assert!(
        missing.is_empty(),
        "{} fact(s) vanished vs {base}; restore them or name them in \
         ITOK_ALLOW_DROP",
        missing.len()
    );
}

// ---------------------------------------------------------------- units

#[cfg(test)]
mod tests {
    use super::*;

    // The three derivation units that stood here are gone with the
    // derivation itself: sizing across continuation lines, a declaration
    // not citing itself, and the working-principle split. The first two are
    // microlith's rules and it tests them; the third was only ever needed to
    // support the local orphan filter, which is now a printed caveat.

    /// V80's rule mechanised: a dropped fact is CAUGHT, because a rewrite
    /// cannot be trusted to audit itself.
    #[test]
    fn a_dropped_id_number_or_identifier_is_caught() {
        const OLD: &str = "V1: cites V42, measured 24,927, flag `--allow-drop`";
        let gone = |new: &str| lost(OLD, new, &BTreeSet::new());
        assert!(
            gone("V1: cites V42, measured 24927, `--allow-drop`").is_empty(),
            "a separator change is the SAME fact"
        );
        assert!(gone("V1: 24,927, `--allow-drop`").contains("V42"));
        assert!(gone("V1: cites V42, `--allow-drop`").contains("24927"));
        assert!(gone("V1: cites V42, 24,927").contains("--allow-drop"));
    }

    /// A renamed identifier reads as a loss, which is the point: prose
    /// promising `--allowDrop` promises a flag that does not exist.
    #[test]
    fn a_renamed_identifier_is_a_loss() {
        let none = BTreeSet::new();
        let got = lost("`--allow-drop`", "`--allowDrop`", &none);
        assert!(got.contains("--allow-drop"), "{got:?}");
    }

    /// V73: a deliberate removal is NAMED, and only the named one passes.
    #[test]
    fn an_allowed_drop_passes_and_only_that_one() {
        let mut allow = BTreeSet::new();
        allow.insert("V42".to_owned());
        let old = "cites V42 and V43";
        assert!(lost(old, "cites V43", &allow).is_empty());
        assert!(
            lost(old, "cites V42", &allow).contains("V43"),
            "an unnamed drop still fails"
        );
    }

    /// Single digits are prose, not facts: counting them would make the
    /// verifier fire on any rewording and get it bypassed wholesale.
    #[test]
    fn single_digits_are_not_treated_as_facts() {
        let none = BTreeSet::new();
        assert!(lost("we used 2 hosts", "we used two hosts", &none).is_empty());
        assert!(
            !lost("a 98 floor", "a floor", &none).is_empty(),
            "two digits IS a fact"
        );
    }

    /// A multi-line code fence is not an identifier -- only inline spans
    /// promise a name.
    #[test]
    fn only_inline_backticks_count_as_identifiers() {
        let ids = backticked("see `--bpe` and\n```\nnot this\n```\n");
        assert!(ids.contains("--bpe"));
        assert!(!ids.iter().any(|s| s.contains("not this")));
    }

    /// The baseline really comes from git, so the pass compares against
    /// what is COMMITTED rather than whatever is in the working tree.
    ///
    /// Reads THIS repo's history, so it is gated like the dogfood tests in
    /// `src/testutil.rs` -- the published .crate ships `SPEC.md` but no
    /// `.git` to read it out of. Spelled out here rather than shared,
    /// because `testutil` is a private `cfg(test)` module of the lib and an
    /// integration test cannot see it.
    #[test]
    fn the_baseline_is_read_from_git() {
        if std::env::var_os("ITOK_DOGFOOD").is_none() {
            return;
        }
        let old = spec_at("HEAD");
        assert!(old.contains("INVARIANTS"), "HEAD:SPEC.md is readable");
        assert!(!must_keep(&old).is_empty(), "and yields a must-keep set");
    }

    /// The hatch parses a list, trims, and ignores blanks. The previous
    /// version of this test asserted `x.is_empty() || !x.is_empty()` --
    /// vacuously true, which is worse than no test at all (V79).
    #[test]
    fn the_allow_list_parses_a_comma_list() {
        let got = parse_allow("V42, T30 ,, `--flag`");
        assert_eq!(got.len(), 3);
        assert!(got.contains("V42") && got.contains("`--flag`"));
        assert!(parse_allow("").is_empty(), "no list means no exemptions");
    }

    /// An id and its digits are ONE fact: blanking ids is what makes
    /// `--allow-drop` able to allow anything at all.
    #[test]
    fn an_id_does_not_also_register_as_a_bare_number() {
        assert!(
            !numbers("cites V42").contains("42"),
            "the id owns its digits"
        );
        assert!(
            numbers("measured 42 turns").contains("42"),
            "prose does not"
        );
    }
}

/// Every `section T` and `section B` row splits into exactly four fields.
///
/// B28: thirteen rows carried a literal `|` -- `--color auto|always|never`,
/// `` `u64 | table` ``, a prose "either/or" -- and the positional split
/// moved, so the LAST field stopped being what the author wrote. `T94`'s
/// citations read `always`; twelve section B rows lost the tail of their `fix`,
/// because eleven of them had appended a citation field the section's shape
/// (`id|date|cause|fix`) does not have.
///
/// It was latent: the flake pins a microlith whose own check ships after
/// the rule, so the gate was green and would have gone red at the next pin
/// bump. That is the whole reason to carry the rule HERE too (V31: a rule
/// the host enforces, the traveling guard must enforce as well), and B28's
/// own record says nothing enforced it until now.
///
/// Counted rather than parsed: a pipe not preceded by a backslash is a
/// separator, and three of them is the shape. That is the same arithmetic
/// mth does, which is the point -- a guard that reasons differently from
/// the checker it stands in for eventually disagrees with it.
#[test]
fn every_row_has_exactly_three_field_separators() {
    let spec = spec_now();
    let mut bad = Vec::new();
    for line in spec.lines() {
        let Some(id) = row_id(line) else { continue };
        let n = separators(line);
        if n != 3 {
            bad.push(format!("{id}: {n} separators, expected 3"));
        }
    }
    assert!(bad.is_empty(), "escape literal pipes as `\\|`:\n{bad:#?}");
}

/// Every `V<n>` row in `SPEC.md` has exactly one `V<n>| ...` line in
/// `SPEC.why.md`, in the same order (#126).
///
/// The why file is keyed by row id, with `-` for a row that has no
/// rationale, so a row that gains or loses its entry is a mismatch here
/// rather than a silent gap in the audit trail.
#[test]
fn every_invariant_has_one_why_entry_in_order() {
    let ids = |text: &str, sep: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.split_once(sep).map(|(id, _)| id.to_owned()))
            .filter(|id| {
                id.strip_prefix('V').is_some_and(|n| {
                    !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
                })
            })
            .collect()
    };
    let rules = ids(&spec_now(), ": ");
    let whys = ids(&read_now("SPEC.why.md"), "| ");
    assert!(!rules.is_empty(), "no V rows found in SPEC.md");
    assert_eq!(rules, whys, "SPEC.why.md must carry one entry per V row");
}

/// The row id, when this line is one: `T99|x|...` or `B28|2026-08-30|...`.
fn row_id(line: &str) -> Option<&str> {
    let id = line.split('|').next()?;
    let mut chars = id.chars();
    let kind = chars.next()?;
    let numbered = !id[1..].is_empty() && chars.all(|c| c.is_ascii_digit());
    ((kind == 'T' || kind == 'B') && numbered).then_some(id)
}

/// Pipes that are NOT escaped. `\|` is a literal pipe in the text.
fn separators(line: &str) -> usize {
    let mut count: usize = 0;
    let mut escaped = false;
    for c in line.chars() {
        match c {
            '\\' => escaped = !escaped,
            '|' if !escaped => count = count.saturating_add(1),
            _ => escaped = false,
        }
    }
    count
}

/// The most raises any path may carry before a reduction is owed.
///
/// Set to what SPEC.md already owes: ten ceiling raises against two
/// compactions. It is a RATCHET -- the number comes down when a reduction
/// resets a path, never up. Raising it is the move this file exists to
/// stop being made quietly (V123).
const MAX_RAISES: u32 = 8;

/// Every registered path carries a raise count, and no count exceeds what
/// is already owed.
///
/// This half needs no git, which is the point: with no resolvable base the
/// guard still enforces the cap. A check that passes because it could not
/// look is B32 repeated.
#[test]
fn the_ratchet_covers_every_registered_path() {
    let limits = counts(&read_now(".context-limits"));
    let ratchet = counts(&read_now(".context-ratchet"));
    for path in limits.keys() {
        let n = ratchet.get(path);
        assert!(n.is_some(), "{path} has a ceiling and no raise count");
        let n = n.copied().unwrap_or(u32::MAX);
        assert!(n <= MAX_RAISES, "{path}: {n} raises, cap is {MAX_RAISES}");
    }
}

/// A raise increments the count, a reduction resets it, and nothing else
/// moves it (V123).
///
/// The base is `ITOK_BASE`, else `origin/main` -- the same baseline this
/// file's other git-reading tests use. Unresolvable means the check above
/// is what ran, and this one says so rather than passing quietly.
#[test]
fn a_raised_ceiling_increments_the_ratchet() {
    let base =
        std::env::var("ITOK_BASE").unwrap_or_else(|_| "origin/main".to_owned());
    let old = counts(&read_at(&base, ".context-ratchet"));
    if old.is_empty() {
        // The commit that INTRODUCES the ratchet has nothing to move
        // against; its numbers are the debt being recorded. One commit
        // only. Deleting the file later does not reach this branch: the
        // cap test reads the tree and fails on a path with no count.
        println!("no .context-ratchet at {base}: recording the opening debt");
        return;
    }
    moves(&base, &old);
}

/// Each path's ceiling move against its count, given a base that has one.
fn moves(base: &str, old: &std::collections::BTreeMap<String, u32>) {
    let old_limits = counts(&read_at(base, ".context-limits"));
    let new_limits = counts(&read_now(".context-limits"));
    let new = counts(&read_now(".context-ratchet"));
    for (path, limit) in &new_limits {
        let Some(was) = old_limits.get(path) else {
            continue;
        };
        check_move(path, (*was, *limit), (old.get(path), new.get(path)));
    }
}

/// One path's move, as a sentence: what the ceiling did, what the count
/// must have done.
fn check_move(
    path: &str,
    limits: (u32, u32),
    counts: (Option<&u32>, Option<&u32>),
) {
    let (was, now) = limits;
    let before = counts.0.copied().unwrap_or(0);
    let after = counts.1.copied().unwrap_or(0);
    let want = if now > was {
        before.saturating_add(1)
    } else if now < was {
        0
    } else {
        before
    };
    assert_eq!(
        after, want,
        "{path}: ceiling {was} -> {now}, so .context-ratchet must read \
         {want}, not {after}"
    );
}

/// `path<space>number` rows, `#` comments and blanks skipped -- the shape
/// `.context-limits` already uses, read the same way for both files so
/// they cannot drift apart in how they are parsed.
fn counts(text: &str) -> std::collections::BTreeMap<String, u32> {
    let mut out = std::collections::BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        if let (Some(p), Some(n)) = (parts.next(), parts.next())
            && let Ok(n) = n.parse::<u32>()
        {
            out.insert(p.to_owned(), n);
        }
    }
    out
}

/// The file as it stands NOW -- the working tree, not the last commit.
/// `itok check` reads the tree, so this reads the tree: a guard that
/// only saw committed state would pass on the change being made.
fn read_now(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(DIR).join(path))
        .unwrap_or_default()
}

/// One file as of a git ref. Empty only when the path is absent from that
/// ref -- the caller decides what that means, and says so. A file that is
/// present but unreadable is a failure, not an empty baseline.
fn read_at(git_ref: &str, path: &str) -> String {
    let spec = format!("{git_ref}:./{path}");
    let present = scrubbed_git()
        .args(["cat-file", "-e", &spec])
        .status()
        .is_ok_and(|s| s.success());
    if !present {
        return String::new();
    }
    let out = scrubbed_git().args(["show", &spec]).output();
    assert!(
        out.as_ref().is_ok_and(|o| o.status.success()),
        "{spec} exists but could not be read"
    );
    out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

// ----------------------------------------------------------------- rungs
//
// V126: the release target is the lowest `ships` version above the newest
// tag, so a V70 rung no milestone declares is invisible to it.

/// V70's rungs below `1.0` that the T table must declare, by milestone.
const RUNGS: [(&str, &str); 4] = [
    ("M4", "0.4.0"),
    ("M5", "0.6.0"),
    ("M6", "0.6.0"),
    ("M7", "0.6.0"),
];

/// Violations of V126 in the `milestones` array of `mth tasks` json.
fn rung_violations(doc: &serde_json::Value) -> Vec<String> {
    let empty = Vec::new();
    let ms = doc["milestones"].as_array().unwrap_or(&empty);
    RUNGS
        .iter()
        .filter(|(id, rung)| {
            !ms.iter().any(|m| m["id"] == *id && m["ships"] == *rung)
        })
        .map(|(id, rung)| format!("{id} does not ship {rung}"))
        .collect()
}

/// Gated on `ITOK_DOGFOOD` like `the_baseline_is_read_from_git`: `mth` is a
/// dev-shell binary, and a consumer running `cargo test` on the published
/// .crate has no reason to have it. The gate sets the variable, so the
/// hard failure on a missing `mth` still holds where it matters.
#[test]
fn spec_declares_every_rung() {
    if std::env::var_os("ITOK_DOGFOOD").is_none() {
        return;
    }
    let out = Command::new("mth")
        .args(["tasks", "--format", "json"])
        .arg(std::path::Path::new(DIR).join("SPEC.md"))
        .output();
    assert!(out.is_ok(), "{NO_MTH}");
    let out = out.map(|o| o.stdout).unwrap_or_default();
    let doc: serde_json::Value =
        serde_json::from_slice(&out).unwrap_or_default();
    let bad = rung_violations(&doc);
    assert!(bad.is_empty(), "V126: {bad:?}");
}

#[test]
fn rung_check_fails_when_a_declaration_is_removed() {
    let m = |id: &str, ships: Option<&str>| serde_json::json!({"id": id, "ships": ships});
    let full = serde_json::json!({"milestones": [
        m("M4", Some("0.4.0")), m("M5", Some("0.6.0")), m("M6", Some("0.6.0")),
        m("M7", Some("0.6.0")), m("M10", Some("0.8.0"))]});
    assert!(rung_violations(&full).is_empty());
    let gap = serde_json::json!({"milestones": [
        m("M4", None), m("M5", Some("0.6.0")), m("M6", Some("0.6.0")),
        m("M7", Some("0.6.0")), m("M10", Some("0.8.0"))]});
    assert_eq!(rung_violations(&gap), ["M4 does not ship 0.4.0"]);
}
