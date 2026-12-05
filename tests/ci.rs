//! The gate is defined ONCE, in `hk.pkl` (V64), and reached three ways:
//! a local `pre-commit` hook, a local `pre-push` hook, and `hk check` in
//! `.github/workflows/ci.yml`. These tests freeze that arrangement: the
//! ops must stay in the single definition, the workflow must delegate
//! rather than restate, and the orchestration only a runner can provide
//! must stay present. Layout-agnostic (V37): both files sit at the crate
//! root in either layout, so CARGO_MANIFEST_DIR finds them.

use std::path::Path;

fn read(rel: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(p).unwrap_or_default()
}

fn gate() -> String {
    read("hk.pkl")
}

fn workflow() -> String {
    read(".github/workflows/ci.yml")
}

fn flake() -> String {
    read("flake.nix")
}

/// cachix-action's default installer imports unstable nixpkgs, which
/// dropped x86_64-darwin at 26.11 and failed every intel macOS job before
/// it built anything (#114, #116). The client must come from this flake's
/// own lock, so it shares the build's nixpkgs.
///
/// Checked PER STEP, not by counting substrings across the file: a count
/// passes when the override is commented out, or when a matching line sits
/// in some other step. And checked UNDER `with:`, the only place an action
/// reads its inputs: the same line under `env:` passes a step-wide search
/// and reaches nothing. No YAML parser on purpose -- one test does not
/// earn a direct dependency -- so structure is read from indentation: a
/// step is bounded by its `- ` item, a key's children are the lines
/// indented deeper than it.
#[test]
fn the_cache_client_comes_from_the_locked_nixpkgs() {
    const OVERRIDE: &str =
        "installCommand: nix profile install --inputs-from . nixpkgs#cachix";
    let w = workflow();
    let cachix = steps_using(&w, "cachix/cachix-action@");
    assert!(!cachix.is_empty(), "ci.yml no longer uses cachix-action");
    for step in &cachix {
        assert!(
            under(step, "with:").contains(&OVERRIDE),
            "a cachix-action step does not pass the locked-nixpkgs override as an input:\n{step:#?}"
        );
    }
}

/// One step's ACTIVE lines as (indent, text without the indent).
type Step<'a> = Vec<(usize, &'a str)>;

/// The steps whose `uses:` names `action` (a prefix, e.g. `owner/repo@`).
fn steps_using<'a>(workflow: &'a str, action: &str) -> Vec<Step<'a>> {
    let uses = format!("uses: {action}");
    steps(workflow)
        .into_iter()
        .filter(|s| s.iter().any(|(_, l)| l.starts_with(&uses)))
        .collect()
}

/// The DIRECT children of the step's `key` line: of the lines after it
/// indented deeper (up to the first that is not), only those at the first
/// child's column. Deeper lines are a child's own content -- a block
/// scalar's text, a nested map -- so an `installCommand: |` whose body
/// reads like the override is not mistaken for the key. Empty when the
/// step has no such key.
fn under<'a>(step: &[(usize, &'a str)], key: &str) -> Vec<&'a str> {
    let mut lines = step.iter().skip_while(|(_, l)| *l != key);
    let Some((at, _)) = lines.next() else {
        return Vec::new();
    };
    let nested: Vec<_> = lines.take_while(|(i, _)| i > at).collect();
    let col = nested.first().map(|(i, _)| *i);
    nested
        .into_iter()
        .filter(|(i, _)| Some(*i) == col)
        .map(|(_, l)| *l)
        .collect()
}

/// Every step of every job: comments and blanks dropped, so a
/// commented-out key is absent rather than present. A step starts at a
/// `- ` item at the indent of the FIRST item under `steps:` -- so a deeper
/// `- ` (a list under `with:`, a line of a `run: |` block) stays inside
/// its step -- and the list ends when a non-item line falls back to the
/// `steps:` key's own indent. The item line keeps its indent and loses its
/// `- `, so the step's own keys sit deeper than it.
fn steps(workflow: &str) -> Vec<Step<'_>> {
    let mut out: Vec<Step<'_>> = Vec::new();
    // (indent of `steps:`, indent of its items once the first is seen)
    let mut owner: Option<(usize, Option<usize>)> = None;
    for (indent, body) in active_lines(workflow) {
        if body == "steps:" {
            owner = Some((indent, None));
        } else if let Some((key, item)) = owner {
            owner = place(&mut out, (key, item), indent, body);
        }
    }
    out
}

/// Non-blank, non-comment lines as (indent, text without the indent).
fn active_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().filter_map(|line| {
        let body = line.trim_start();
        let active = !body.is_empty() && !body.starts_with('#');
        active.then(|| (line.len().saturating_sub(body.len()), body.trim_end()))
    })
}

/// One line under a `steps:` key: open a step, extend the current one, or
/// close the list. Returns the owner state for the next line.
fn place<'a>(
    out: &mut Vec<Step<'a>>,
    (key, item): (usize, Option<usize>),
    indent: usize,
    body: &'a str,
) -> Option<(usize, Option<usize>)> {
    let is_item = body.starts_with("- ") && item.is_none_or(|i| i == indent);
    if is_item {
        // YAML counts the `- ` as indentation of the item's first key, so
        // that key sits two columns right of the dash, level with its
        // siblings -- recorded at the dash, a `- with:` would swallow them.
        out.push(vec![(
            indent.saturating_add(2),
            body.trim_start_matches("- ").trim(),
        )]);
        return Some((key, Some(indent)));
    }
    if indent <= key {
        return None;
    }
    if let Some(step) = out.last_mut() {
        step.push((indent, body));
    }
    Some((key, item))
}

/// The parser must not see what a substring count would: a commented-out
/// override, one in a neighbouring step, or one under the wrong key.
#[test]
fn a_step_sees_only_its_own_active_lines() {
    let yml = "jobs:\n  a:\n    steps:\n      - uses: cachix/cachix-action@x\n        with:\n          # installCommand: nope\n          name: c\n          - nested\n        env:\n          installCommand: wrong-key\n      - run: echo\n        # installCommand: elsewhere\n  b:\n    runs-on: x\n";
    let s = steps(yml);
    let texts: Vec<Vec<&str>> = s
        .iter()
        .map(|st| st.iter().map(|(_, l)| *l).collect())
        .collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert_eq!(texts.get(1).map(Vec::as_slice), Some(&["run: echo"][..]));
    let first = s.first().map(Vec::as_slice).unwrap_or_default();
    assert_eq!(under(first, "with:"), ["name: c", "- nested"]);
    assert_eq!(under(first, "env:"), ["installCommand: wrong-key"]);
    assert!(under(first, "absent:").is_empty());
}

/// A key on the item line (`- with:`) is level with its siblings, so it
/// does not own them; and a block scalar's body is the value's text, not
/// keys under `with:`.
#[test]
fn under_sees_direct_keys_only() {
    let yml = "    steps:\n      - with:\n          name: c\n        env:\n          installCommand: sibling\n      - uses: x\n        with:\n          installCommand: |\n            installCommand: inner\n";
    let s = steps(yml);
    let first = s.first().map(Vec::as_slice).unwrap_or_default();
    assert_eq!(under(first, "with:"), ["name: c"]);
    let second = s.get(1).map(Vec::as_slice).unwrap_or_default();
    assert_eq!(under(second, "with:"), ["installCommand: |"]);
}

#[test]
fn the_flake_exports_intel_macos() {
    let f = flake();
    assert!(
        f.contains("\"x86_64-darwin\""),
        "flake.nix must include x86_64-darwin in its systems"
    );
    assert!(
        f.contains("packages = forAll"),
        "flake.nix must derive packages for every declared system"
    );
}

/// The Claude Code rust-analyzer plugin needs the binary on PATH (#122).
/// It must come from the pinned nixpkgs so its proc-macro server matches
/// `rustc`, and only in the dev shell -- never `packages.default`.
///
/// Matched as an ACTIVE list item, not a substring: `# pkgs.rust-analyzer`
/// contains the name too, and a commented-out package is not on PATH.
#[test]
fn the_dev_shell_provides_rust_analyzer() {
    let f = flake();
    let shell = f.split("devShells").nth(1).unwrap_or_default();
    let active =
        |l: &str| l.split('#').next().unwrap_or_default().trim().to_owned();
    assert!(
        shell.lines().any(|l| active(l) == "pkgs.rust-analyzer"),
        "the dev shell must carry rust-analyzer from the pinned nixpkgs"
    );
    let before = f.split("devShells").next().unwrap_or_default();
    assert!(
        !before.contains("rust-analyzer"),
        "rust-analyzer is dev-shell only: it must not reach the package"
    );
}

#[test]
fn the_gate_defines_the_standard_ops() {
    let g = gate();
    for op in [
        "cargo fmt --check",
        "cargo clippy",
        "cargo nextest run",
        "cargo test --doc", // nextest skips doctests; this closes that gap
        "--features ollama", // V38: the cassette-replayed network axis
        "--fail-under-lines 98", // itok's OWN standalone coverage floor (B4)
        "itok -- check",    // V14: itok gates itself
    ] {
        assert!(g.contains(op), "hk.pkl missing `{op}`");
    }
}

#[test]
fn the_gate_covers_every_phase() {
    let g = gate();
    for hook in ["[\"pre-commit\"]", "[\"pre-push\"]", "[\"check\"]"] {
        assert!(g.contains(hook), "hk.pkl missing hook {hook}");
    }
}

#[test]
fn the_pkl_schema_is_vendored() {
    // V12's reasoning, applied to the gate config: offline-first is the
    // default BUILD, not merely the default flag. A `package://` amends
    // would fetch the schema over the network at eval time.
    assert!(
        gate().contains("amends \"pkl/Config.pkl\""),
        "hk.pkl must amend the vendored schema, not a package:// URL"
    );
    assert!(!read("pkl/Config.pkl").is_empty(), "pkl/Config.pkl missing");
}

#[test]
fn the_workflow_delegates_to_the_gate() {
    let y = workflow();
    assert!(y.contains("hk check"), "ci.yml must run `hk check`");
    // Through the dev shell, never a separate install: hk is a LOCAL
    // tool, and reaching it via `nix develop` is what keeps CI and a
    // laptop on the same pinned versions (V75).
    assert!(
        y.contains("nix develop --command hk check"),
        "ci.yml must reach hk through the dev shell, not install it"
    );
}

/// V23/V13's zero-dependency core is only a claim until something builds
/// it; CI building all three feature configurations is what makes it one.
///
/// The three used to appear as three literal `nix build` lines, and this
/// test looked for those strings. They are one matrix job now, so the
/// literals are gone and the packages live in the matrix list instead --
/// the CLAIM is unchanged, only where it is written down.
///
/// It happened a SECOND time, which is why the assertions below are shaped
/// the way they are. The command was `nix build .#${{ matrix.package }}`
/// until `zizmor --persona=pedantic` asked for the matrix value to arrive
/// through `env:` rather than be pasted into the script (`V125`), and this
/// test failed on a change that altered nothing about what CI builds. Twice
/// now the guard has fired on the spelling. So it asserts the two halves of
/// the claim separately -- the matrix value reaches the step, and the build
/// consumes it -- because those are what would have to change for the claim
/// itself to stop being true.
#[test]
fn the_workflow_builds_every_feature_configuration() {
    let y = workflow();
    assert!(
        y.contains("PACKAGE: ${{ matrix.package }}"),
        "ci.yml no longer passes the matrix package to the build step"
    );
    assert!(
        y.contains(r#"nix build ".#$PACKAGE""#),
        "ci.yml no longer builds the package it was handed"
    );
    for pkg in ["default", "itok-minimal", "itok-ollama"] {
        assert!(
            y.contains(pkg),
            "ci.yml's package matrix is missing `{pkg}`"
        );
    }
}

#[test]
fn the_workflow_restates_no_op() {
    // The whole point of V64: one definition. A `run: cargo ...` step here
    // is a second copy, and a second copy is what drifted in B4.
    for line in workflow().lines() {
        let t = line.trim_start().trim_start_matches("- ").trim_start();
        assert!(
            !t.starts_with("run: cargo"),
            "ci.yml runs cargo directly (`{t}`) -- ops belong in hk.pkl"
        );
    }
}

#[test]
fn fetches_full_history() {
    // The diff/show/log tests read HEAD~n; a shallow clone fails them (B3).
    assert!(
        workflow().contains("fetch-depth: 0"),
        "ci.yml needs fetch-depth: 0"
    );
}

fn marker(text: &str, needle: &str) -> usize {
    text.find(needle).unwrap_or(usize::MAX)
}

#[test]
fn cache_work_cannot_cancel_a_passing_gate() {
    let y = workflow();
    let restore = marker(&y, "uses: actions/cache/restore@");
    let check = marker(&y, "run: nix develop --command hk check --all --check");
    let save = marker(&y, "uses: actions/cache/save@");
    let ordered = restore < check && check < save;
    let bounded = y[restore..check].matches("timeout-minutes: 3").count() == 1
        && y[save..save + 500].matches("timeout-minutes: 3").count() == 1;
    let best_effort = y[restore..check].contains("continue-on-error: true")
        && y[save..].contains("continue-on-error: true");
    assert!(ordered && bounded && best_effort);
    assert!(y.contains("if: steps.cargo-cache.outputs.cache-hit != 'true'"));
    assert!(
        y[check.saturating_sub(200)..check].contains("timeout-minutes: 15")
    );
}

/// #115: a slow cache upload must not cancel a job whose build passed. The
/// cachix post-step push is replaced by an explicit, bounded, best-effort
/// push after the build, and the tight bound sits on the build step.
#[test]
fn the_cachix_push_cannot_cancel_a_passing_build() {
    let w = workflow();
    for step in steps_using(&w, "cachix/cachix-action@") {
        assert!(
            under(&step, "with:").contains(&"skipPush: true"),
            "cachix-action may push in its post step:\n{step:#?}"
        );
    }
    let build = marker(&w, r#"run: nix build ".#$PACKAGE""#);
    let push = marker(&w, "run: cachix push pr0d1r2");
    assert!(build < push, "the push must follow the build");
    assert!(has_key_line(
        &w[build.saturating_sub(120)..build],
        "timeout-minutes: 10"
    ));
    assert!(bounded_best_effort(&w[push.saturating_sub(120)..push]));
}

/// Whole-line match, so `timeout-minutes: 50` cannot stand in for `: 5`.
fn has_key_line(step: &str, key_value: &str) -> bool {
    step.lines()
        .any(|line| line.trim().trim_start_matches("- ") == key_value)
}

fn bounded_best_effort(step: &str) -> bool {
    has_key_line(step, "timeout-minutes: 5")
        && step.contains("continue-on-error: true")
}

/// B49: the gate's 15-minute bound must time the checks, not the shell
/// build. The shell is materialised by an earlier, separately bounded step.
#[test]
fn the_shell_build_has_its_own_bound() {
    let y = workflow();
    let shell = marker(&y, "run: nix develop --command true");
    let check = marker(&y, "run: nix develop --command hk check --all --check");
    assert!(shell < check);
    assert!(y[shell.saturating_sub(40)..shell].contains("timeout-minutes: 25"));
}

/// V75 amends V31: nix is now this crate's OWN toolchain rather than a
/// host dependency, so CI uses the dev shell. What survives from V31 is
/// the part that still matters -- no tool gets a second, drifting install
/// path. That the runner is hk, reached through the shell, is asserted
/// positively by `the_workflow_delegates_to_the_gate`.
#[test]
fn no_second_install_path() {
    let y = workflow();
    for tool in ["install-action", "install hk", "actionlint_"] {
        assert!(
            !y.contains(tool),
            "ci.yml installs `{tool}` separately -- tools come from the pinned shell (V75)"
        );
    }
}

/// The newest released heading in CHANGELOG.md (skipping `[Unreleased]`).
fn newest_released() -> String {
    read("CHANGELOG.md")
        .lines()
        .filter_map(|l| l.strip_prefix("## ["))
        .filter_map(|l| l.split(']').next())
        .find(|v| v.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .unwrap_or_default()
        .to_string()
}

/// #101: an automated bump set `0.8.0` with no tag or publish, twice. The
/// manifest may carry the newest released version or a newer one only if the
/// CHANGELOG has a heading for it; it must never run ahead of the ladder.
#[test]
fn the_manifest_version_is_a_released_changelog_heading() {
    let want = env!("CARGO_PKG_VERSION");
    assert_eq!(
        want,
        newest_released(),
        "Cargo.toml version must equal the newest released CHANGELOG heading (V70)"
    );
}

/// `major.minor` of a version string, ignoring the patch and any suffix.
fn rung_of(v: &str) -> Option<(u64, u64)> {
    let mut parts = v.split(['.', '-']).map(str::parse::<u64>);
    Some((parts.next()?.ok()?, parts.next()?.ok()?))
}

/// The rungs of the CHANGELOG's `## Versioning` table, in order.
fn ladder() -> Vec<(u64, u64)> {
    let text = read("CHANGELOG.md");
    text.lines()
        .skip_while(|l| *l != "## Versioning")
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .filter_map(|l| l.strip_prefix("| `"))
        .filter_map(|l| l.split('`').next())
        .filter_map(rung_of)
        .collect()
}

/// Every `major.minor` a released CHANGELOG heading has reached.
fn released_rungs() -> Vec<(u64, u64)> {
    read("CHANGELOG.md")
        .lines()
        .filter_map(|l| l.strip_prefix("## ["))
        .filter_map(|l| l.split(']').next())
        .filter_map(rung_of)
        .collect()
}

/// V70: the ladder is "a number you cannot skip". The heading test above
/// cannot see a skip -- a release PR that adds `[0.8.0]` and bumps to
/// `0.8.0` is self-consistent, and that is exactly what PR #108 did while
/// `0.4`, `0.6` and `0.7` were open. So every rung BELOW the manifest's own
/// must already have a released heading.
#[test]
fn the_manifest_version_skips_no_open_rung() {
    let current = rung_of(env!("CARGO_PKG_VERSION"));
    let reached = released_rungs();
    let ladder = ladder();
    assert!(
        ladder.len() >= 2,
        "CHANGELOG.md's Versioning table is unreadable"
    );
    let skipped: Vec<_> = ladder
        .into_iter()
        .filter(|r| Some(*r) < current && !reached.contains(r))
        .collect();
    assert!(
        skipped.is_empty(),
        "Cargo.toml's version skips open rungs {skipped:?} (V70)"
    );
}
