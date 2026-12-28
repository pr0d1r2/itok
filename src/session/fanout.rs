//! Fan-out rollup (V60): a ledger keyed by session, with sidechain and
//! subagent sessions rolled up to their parent.
//!
//! A subagent owns a SEPARATE context window, so a 12-agent fan-out is
//! twelve windows and its true cost is the SUM -- invisible in any single
//! window. The ledger therefore never merges transcripts: each session
//! keeps its own turns, and the rollup adds the per-session figures
//! afterwards. Merging turns would fabricate one window that never
//! existed, and `peak` would then report a size nothing was billed at.
//!
//! Absent stays absent (V47): a rollup over sessions that carried no
//! `usage` reports `None`, not a zero.

use super::{Session, Turn};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

struct Entry {
    parent: Option<String>,
    session: Session,
}

/// Sessions by key, each optionally naming the session that spawned it.
#[derive(Default)]
pub struct Ledger {
    entries: BTreeMap<String, Entry>,
}

/// One root session and everything that fanned out beneath it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rollup {
    pub root: String,
    /// Windows involved: the root plus every descendant (V60's N).
    pub windows: usize,
    /// SUM of billed input across all of them, `None` when no window
    /// reported any (V47).
    pub billed_input: Option<u64>,
    /// SUM of output tokens, `None` when no window reported any.
    pub output: Option<u64>,
    /// The largest single window, to set the SUM against: the number a
    /// reader would have taken for the whole cost.
    pub peak_window: Option<u64>,
}

impl Ledger {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a session under `key`. `parent` is the key of the session
    /// that spawned it, `None` for a root. Re-adding a key replaces it.
    pub fn add(&mut self, key: &str, parent: Option<&str>, session: Session) {
        self.entries.insert(
            key.to_owned(),
            Entry {
                parent: parent.map(str::to_owned),
                session,
            },
        );
    }

    /// Sessions recorded, roots and children alike.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The root a key rolls up to. A parent that was never recorded is
    /// itself the root, so an orphaned subagent still reports somewhere
    /// rather than vanishing from the sum. A transcript set that names
    /// itself as its own ancestor stops at the first repeated key, so a
    /// cycle terminates however deep the acyclic chains above it run.
    fn root_of<'a>(&'a self, key: &'a str) -> &'a str {
        let mut seen = BTreeSet::new();
        let mut at = key;
        while seen.insert(at) {
            let next = self
                .entries
                .get(at)
                .and_then(|e| e.parent.as_deref())
                .filter(|p| self.entries.contains_key(*p));
            match next {
                Some(p) => at = p,
                None => break,
            }
        }
        at
    }

    /// Every root with its descendants summed, in key order.
    #[must_use]
    pub fn rollups(&self) -> Vec<Rollup> {
        let mut by_root: BTreeMap<&str, Vec<&Session>> = BTreeMap::new();
        for (key, entry) in &self.entries {
            by_root
                .entry(self.root_of(key))
                .or_default()
                .push(&entry.session);
        }
        by_root
            .into_iter()
            .map(|(root, sessions)| sum(root, &sessions))
            .collect()
    }
}

fn sum(root: &str, sessions: &[&Session]) -> Rollup {
    let billed = sessions
        .iter()
        .flat_map(|s| s.turns.iter().filter_map(Turn::billed_input))
        .reduce(u64::saturating_add);
    let outputs = sessions.iter().filter_map(|s| s.output_tokens());
    Rollup {
        root: root.to_owned(),
        windows: sessions.len(),
        billed_input: billed,
        output: outputs.reduce(u64::saturating_add),
        peak_window: sessions
            .iter()
            .flat_map(|s| s.turns.iter().filter_map(Turn::billed_input))
            .max(),
    }
}

/// Where the harness keeps a session's subagent transcripts:
/// `<project>/<session-id>/subagents/*.jsonl`, beside `<session-id>.jsonl`.
/// Sorted, so two reads list them in the same order (V5).
#[must_use]
pub fn subagent_transcripts(parent: &Path) -> Vec<PathBuf> {
    let Some(stem) = parent.file_stem() else {
        return Vec::new();
    };
    let dir = parent.with_file_name(stem).join("subagents");
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = read
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    found.sort();
    found
}

fn read_session(path: &Path) -> Option<Session> {
    let text = std::fs::read_to_string(path).ok()?;
    Some(super::claude_code::parse(super::complete_prefix(&text)))
}
/// The fan-out beneath one transcript, read from disk: the parent as the
/// root and each `subagents/*.jsonl` beside it as a child window.
///
/// `None` when nothing fanned out -- a one-window session has no SUM to
/// add to what the headroom row already says (V71). An unreadable
/// subagent transcript is skipped rather than failing the report.
#[must_use]
pub fn rollup_beside(parent: &Path) -> Option<Rollup> {
    let kids = subagent_transcripts(parent);
    if kids.is_empty() {
        return None;
    }
    let mut ledger = Ledger::new();
    ledger.add("", None, read_session(parent)?);
    for (i, kid) in kids.iter().enumerate() {
        if let Some(s) = read_session(kid) {
            ledger.add(&format!("sub-{i:06}"), Some(""), s);
        }
    }
    ledger.rollups().into_iter().next()
}

impl Rollup {
    /// The line `doctor --session` prints: the SUM, set against the
    /// largest single window so the two are never confused (V60).
    #[must_use]
    pub fn human(&self) -> String {
        let n = |v: Option<u64>| {
            v.map_or_else(|| "--".to_owned(), |x| x.to_string())
        };
        format!(
            "  fan-out    {} windows, SUM billed input {} output {} \
             (largest single window {})\n",
            self.windows,
            n(self.billed_input),
            n(self.output),
            n(self.peak_window),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Turn;

    fn session(windows: &[u64], out: Option<u64>) -> Session {
        Session {
            turns: windows
                .iter()
                .map(|w| Turn {
                    input: Some(*w),
                    output: out,
                    ..Turn::default()
                })
                .collect(),
            ..Session::default()
        }
    }

    /// V60: twelve agents are twelve windows and the cost is the SUM.
    #[test]
    fn a_fan_out_is_summed_not_merged() {
        let mut l = Ledger::new();
        l.add("root", None, session(&[100], Some(5)));
        for i in 0..12 {
            l.add(&format!("a{i}"), Some("root"), session(&[50], Some(1)));
        }
        let got = l.rollups();
        assert_eq!(got.len(), 1);
        let r = got.first().cloned().unwrap_or_else(|| sum("", &[]));
        assert_eq!(r.windows, 13);
        assert_eq!(r.billed_input, Some(700));
        assert_eq!(r.output, Some(17));
        // The biggest window is 100: nothing was ever billed at 700.
        assert_eq!(r.peak_window, Some(100));
    }

    /// The peak is the largest window ANY turn saw, not the last turn's:
    /// compaction shrinks the context after an earlier peak.
    #[test]
    fn peak_is_the_largest_turn_not_the_last() {
        let mut l = Ledger::new();
        l.add("root", None, session(&[100, 10], None));
        assert_eq!(l.rollups().first().and_then(|r| r.peak_window), Some(100));
        l.add("kid", Some("root"), session(&[40, 90, 5], None));
        assert_eq!(l.rollups().first().and_then(|r| r.peak_window), Some(100));
    }

    /// A grandchild rolls to the ROOT, not to its direct parent.
    #[test]
    fn nested_subagents_roll_to_the_root() {
        let mut l = Ledger::new();
        l.add("root", None, session(&[10], None));
        l.add("kid", Some("root"), session(&[20], None));
        l.add("grandkid", Some("kid"), session(&[30], None));
        let got = l.rollups();
        assert_eq!(got.len(), 1);
        assert_eq!(got.first().and_then(|r| r.billed_input), Some(60));
        assert_eq!(got.first().map(|r| r.windows), Some(3));
    }

    /// Independent roots stay separate; absent output stays absent (V47).
    #[test]
    fn separate_roots_stay_separate_and_absent_is_not_zero() {
        let mut l = Ledger::new();
        l.add("a", None, session(&[10], None));
        l.add("b", None, session(&[20], Some(0)));
        let got = l.rollups();
        assert_eq!(got.len(), 2);
        assert_eq!(got.first().and_then(|r| r.output), None);
        assert_eq!(got.get(1).and_then(|r| r.output), Some(0));
    }

    /// A chain deeper than any fixed cap still reaches its real root, so
    /// every node in it lands in one rollup.
    #[test]
    fn a_deep_chain_reaches_its_real_root() {
        let mut l = Ledger::new();
        l.add("n0", None, session(&[1], None));
        for i in 1..=100 {
            l.add(
                &format!("n{i}"),
                Some(&format!("n{}", i - 1)),
                session(&[1], None),
            );
        }
        let got = l.rollups();
        assert_eq!(got.len(), 1);
        assert_eq!(got.first().map(|r| r.root.as_str()), Some("n0"));
        assert_eq!(got.first().map(|r| r.windows), Some(101));
        assert_eq!(got.first().and_then(|r| r.billed_input), Some(101));
    }

    /// A subagent whose parent was never recorded is its own root rather
    /// than dropping out of the sum; a cycle terminates.
    #[test]
    fn orphans_and_cycles_still_report() {
        let mut l = Ledger::new();
        l.add("orphan", Some("missing"), session(&[7], None));
        l.add("x", Some("y"), session(&[1], None));
        l.add("y", Some("x"), session(&[2], None));
        let total: u64 =
            l.rollups().iter().filter_map(|r| r.billed_input).sum();
        assert_eq!(total, 10);
        assert!(!l.is_empty());
        assert_eq!(l.len(), 3);
    }

    /// V47: a session with no usage is absent, not zero, and an explicit
    /// zero is still a value.
    #[test]
    fn absent_billed_input_stays_none_and_zero_stays_zero() {
        let mut l = Ledger::new();
        l.add("none", None, Session::default());
        l.add("zero", None, session(&[0], None));
        let got = l.rollups();
        assert_eq!(got.first().and_then(|r| r.billed_input), None);
        assert_eq!(got.get(1).and_then(|r| r.billed_input), Some(0));
    }

    #[test]
    fn subagent_transcripts_are_found_beside_the_parent_sorted() {
        let d = std::env::temp_dir()
            .join(format!("itok-fanout-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let sub = d.join("s1").join("subagents");
        assert!(std::fs::create_dir_all(&sub).is_ok());
        for n in ["agent-b.jsonl", "agent-a.jsonl", "note.txt"] {
            assert!(std::fs::write(sub.join(n), "").is_ok());
        }
        let got = subagent_transcripts(&d.join("s1.jsonl"));
        let names: Vec<_> =
            got.iter().filter_map(|p| p.file_name()?.to_str()).collect();
        assert_eq!(names, ["agent-a.jsonl", "agent-b.jsonl"]);
        assert!(subagent_transcripts(&d.join("none.jsonl")).is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    fn usage_line(tok: u64) -> String {
        format!(
            "{{\"type\":\"assistant\",\"uuid\":\"a\",\"message\":{{\"role\":\"assistant\",\"content\":[],\"usage\":{{\"input_tokens\":{tok},\"output_tokens\":1}}}}}}\n"
        )
    }

    fn write_fan_out(d: &Path) {
        let _ = std::fs::remove_dir_all(d);
        let sub = d.join("s1").join("subagents");
        std::fs::create_dir_all(&sub).unwrap_or_default();
        std::fs::write(d.join("s1.jsonl"), usage_line(100)).unwrap_or_default();
        std::fs::write(sub.join("a.jsonl"), usage_line(40)).unwrap_or_default();
        std::fs::write(sub.join("b.jsonl"), usage_line(60)).unwrap_or_default();
    }

    #[test]
    fn rollup_beside_sums_parent_and_subagent_files() {
        let d = std::env::temp_dir()
            .join(format!("itok-fanout-beside-{}", std::process::id()));
        write_fan_out(&d);
        let r = rollup_beside(&d.join("s1.jsonl"));
        let _ = std::fs::remove_dir_all(&d);
        let r = r.unwrap_or_else(|| sum("", &[]));
        let got = (r.windows, r.billed_input, r.peak_window);
        assert_eq!(got, (3, Some(200), Some(100)));
        assert!(r.human().contains("3 windows"));
    }

    #[test]
    fn no_subagents_means_no_rollup_and_absent_prints_dashes() {
        assert!(rollup_beside(Path::new("/nonexistent/x.jsonl")).is_none());
        assert!(sum("r", &[]).human().contains("--"));
    }
}
