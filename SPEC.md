# itok — context-cost estimator

Self-contained spec. `itok` is developed inside a larger workspace but designed to leave it as a standalone crate (`git subtree split`). It carries its own law and stands on its own reasoning — no load-bearing reference outside this directory (V26).

Each §V row here is its RULE only. The evidence, history and rejected alternatives behind it live in `SPEC.why.md`, one `V<n>| rationale` line per row, `-` where a row has none. `mth` reads only `SPEC.md` and `.spec-records`, never `SPEC.why.md`; `tests/spec_compact.rs` alone guards its one-entry-per-row shape.

## §G GOAL

Estimate the token / context-window cost of files & changes, from the command line, with `git`- and `du`-shaped grammar so a human or an agent who knows those tools needs no teaching.

## §C CONSTRAINTS

- Rust. One bin: `itok`. MIT licensed.
- Offline & deterministic by default; runs fully in a NETWORKLESS SANDBOX (V34). Network only behind the opt-in `--ollama` tier (LAN, keyless), ⊥ in core, ⊥ any paid/authed cloud API (V35).
- ASCII-only source (Trojan-Source, LLM-friendliness).
- Zero deps on any host-project internals ⇒ extraction is a move.
- `SPEC.md`'s FORMAT is owned by `mth`, a sibling crate, ⊥ by §V: a dev-time tool on the `rustfmt`/`clippy` rung (V14/V31). Dev shell provides it; the gate fails hard without it.
- Estimation, ⊥ measurement: no public Claude tokenizer exists ∴ the default is a labelled proxy, never a claim of truth.
- Runtime axis (V41) reads the HARNESS's own on-disk transcript, READ-ONLY. ⊥ store content, ⊥ egress, ⊥ touch credentials (V43/V45).
- Enforcement is opt-in & ADAPTER-shaped: no daemon, no server, no in-flight interception, ⊥ in the request path (V52/V53/V58).
- WORKING principles (V80-V87) bind how the work is done, ⊥ only what is built. Lineage: `pr0d1r2/set-and-setting` `set/skills/principles` (Dalio's Principles + DRY/KISS/SOLID/POLA) — a SEE-ALSO, ⊥ load-bearing: each invariant below stands on its OWN reasoning & its own evidence FROM THIS REPO (V26's rule, applied to an external source). Already-encoded ones are ⊥ restated: truth=V3/V44/V47/V48/V61 · reality=V68/V38 · rootcause & progress=the §B→§V loop · machine=V71/V64/V42 · transparency=§V itself · POLA=V1/V2/V46/V49 · KISS=V20/V21/V24/V25/V35/V58 · DRY=V64/V40/V33/V66 · SOLID=the clippy caps + V33/V43/V52.

## §I INTERFACE

- `itok estimate <path>` — `-s` summarize · `-h` human · `--top N` · `--budget N` · `--bpe` · `--format json` · `-C <dir>`.
- `itok diff [<ref>|<A> <B>|<A>..<B>] [-- <path>]` — `--staged` · `--budget N` · `--exit-code` · `--bpe`.
- `itok show [<commit>] [-- <path>]` | `itok show <commit>:<path>` — one commit's per-file token delta (default HEAD); `<commit>:<path>` = a blob's cost at a ref. Report-only · `--bpe` · `--format json`.
- `itok check` — `--format human|json` · `-C <dir>`. Reads `.context-limits`, pinned `--bpe`, pass/fail.
- `itok doctor <path> | --session [<id>]` — `--model X[,Y...]` (a comma-list narrows to those models, each resolved by V6; ONE unresolvable element FAILS the call, naming it) · `--window N` · `--format json` · `-C <dir>`. Advisory: fit-to-window · balance · noise · estimate confidence. `--session [<id>]` (+ `-h`) retargets it at a CONTEXT: progression (use% · rate · `~turns left`) + per-item `projected`, every figure BORROWED from `headroom` & `top` (V99). V97's two levers: PLANNED, ⊥ BUILT (T77) — B31's marker, applied to the half still owed. A SECOND positional = usage error ∵ this form has no fileset (V2). Reports & suggests; never gates.
- `itok log <path>` — `-n N` · `<A>..<B>` · `--reverse` · `--since` · `--bpe` · `--format json`. Per-commit cost + delta; report-only.
- `itok fit --window N [paths]` — `--by size` · `--bpe` · `--format json`. Greedy subset that fits the budget; emits a pipeable path list.
- `--ollama[=HOSTS]` (estimate/doctor) — exact counts via the server's tokenizer + live model→window. Each host `[scheme://]host[:port]` (default `11434`); a comma-list, `-` (stdin), or `.context-hosts`; a BARE host needs the `=` form (V101); honors `OLLAMA_HOST`. Fleet = union of models. Network, the SLOWEST-REMOTE rung (V4); never on `check`/`log`. No CIDR (V24), no `--ollama-port` (V25).
- `itok trace [<session>]` — `-n N` · `--since D` · `--reverse` · `--format json`. Runtime LOAD EVENTS, 1 line each, chronological. Report-only.
- `itok top [<session>] [-- <path>]` — `-h` · `-s` · `--top N` · `--cost` · `--model X` · `--format json` · `-C <dir>`. `--cost` prices the session's EXACT usage split by `.context-models`' `in/cr/cc` column, in the unit that file declares; `--model` is required for it & each absence names itself (V61). Ranked context OCCUPANCY + dup · stale · cache columns. `-- <path>` = that path's loads (per-path attribution; ⊥ a separate `blame` verb, V46). Report-only.
- `itok headroom [<session>]` — `--model X` · `--window N` · `--task N` · `-h` · `--format json`. `--task N` adds a `tasks left` column (`avail`/N, tilde'd, naming the declared cost); `>= 1` is the can-I-finish question & the VERDICT stays `doctor --session`, which T76 BUILT. `df` for a context: window · used · avail · use% · the rate triple · turns left. Report-only (V91).
- `itok calibrate [<session>]` — `-h` · `--format json` · `-C <dir>`. The context FIT: fixed overhead + scale (`bytes/4`→actual) + the HELD-OUT band + `n`. Too few turns ⇒ `n` & NO factor. Report-only (V102).
- `itok cap [N]` — stdin→stdout token filter. `--footer human|json` · the reduction ladder `--strip` · `--dedup` · `--elide` · `--outline` (V50), each OPT-IN & applied in LADDER order whatever order the flags arrive in, stopping at the first rung that meets the budget; every rung that ran is NAMED in the footer. Announces its elision; resumable (V49/V51) — but a published selector ALWAYS ADVANCES: a rung above `cap` REWRITES the text & a budget nothing fits keeps NOTHING, & in both cases the selector is ABSENT w/ the reason named (B37). `input` counts the CALLER's bytes ⊥ the reduced ones.
- `itok guard` — hook ADAPTER: harness hook JSON on stdin → decision JSON on stdout; reads `.context-policy`. The runtime gate (V52/V53). Signals in JSON, ⊥ via exit code — the harness reads stdout.
- `itok rate [<session>]` — `--statusline` · `--color auto|always|never` · `--format human|json` · `-C <dir>`. Pre-formatted throughput string for a statusline badge: `last_turn,bill/bill,growth/h,growth/d`. Cells 3-4 divide GROWTH (Σ positive window deltas), ⊥ the gross bill (V117). Each value SHORTENED by ceiling (V108). `/h` & `/d` wear `~` when the session age does ⊥ cover the period they name (V110). Rates divide by ACTIVE time — each inter-turn gap capped at 300s — ⊥ by the wall-clock span (V111). `--color` reads `[rate]` thresholds from `itok.toml` (V109); per-metric ANSI: green · amber · red, independently per value; a metric with NO threshold gets NO color opinion (V109). `--statusline` reads the harness statusline payload on STDIN & takes `transcript_path` + `cwd` from it, emitting the wrapped badge `(itok:…)`; color defaults to `always` there ∵ the harness captures the string ∴ `auto` would see no tty. Cell 1 is a LEVEL ⊥ a flow ∴ `--color` renders it as a FILL GAUGE against the MEASURED compaction point (V116), else the window capacity, & only then `[rate].turn` (V114); truecolor ramp where `COLORTERM` allows it, V109's 3 buckets otherwise; no capacity | a zero window ⇒ NO color (V115). `--statusline` also reads `model.id` from the payload ∴ the capacity is the SESSION's, ⊥ a flag's. A 5th cell appears only when the gauge does: `~` + time to the red line at the recent growth rate, FLOORED (V119); json `compact_in_active_seconds`. 0–1 turns = empty HUMAN output (badge hidden) ⊥ empty JSON: `--format json` still returns ONE object w/ `null` where nothing was measured (V9/V47). Report-only (V5).
- `<session>` (`trace` · `top` · `headroom` · `calibrate` · `rate`) = a harness ID | a transcript PATH — path when one EXISTS, else the id resolved as `<id>.jsonl` under the project dir. A NAMED session that resolves to neither is a USAGE error naming both forms tried & the dir searched (V104); an INFERRED absence stays silent.
- Config: `.context-limits` (per-path ceiling), `.context-models` (model → encoding + window + optional `in/cr/cc` RATE column, three integers per 1M tokens, read by `--cost`), `.context-policy` (per-glob/per-tool budget · pins · fuse tiers), `itok.toml` (unified config, V109 — `[rate]` thresholds + `compact`, the observed compaction point overridden by hand as ONE number for every model | a `[rate.compact]` table keyed by `model.id` (V116/V121); future sections migrate the dotfiles above).
- Exit: 0 ok · 1 breach/delta · 2 usage · 7 network (`--ollama`).

## §V INVARIANTS

V1: **convention over novelty.** Default to the form `git`/`du`/`rg` already use, even when a novel one is "better". Ship novelty only when value-added > cost-to-teach.
V2: **near-collision is the expensive failure** ∴ match a convention's SEMANTICS exactly | be visibly different — never almost.
V3: **name = estimation; the number self-describes.** Output ALWAYS names its unit & method: `~166k itok (bytes/4)`. `itok` = INPUT tokens (what a file costs fed INTO a model, ⊥ output/generation). The `~` marks a CRUDE estimate — dummy tier ONLY; `--bpe`/`--ollama` drop it (`166k itok (o200k)`, `166k itok (exact)`). json (T3) carries the same intent structurally (`unit`, `estimated`), ⊥ w/ a tilde in a numeric field (V9).
V4: **precision ladder, ordered FASTEST-LOCAL → SLOWEST-REMOTE.** `dummy` (bytes/4 + word proxy, zero-dep, instant) | `--bpe` (tiktoken, offline, deterministic) | `--ollama` (a local model's OWN tokenizer, LAN localhost, keyless, exact for that model — V22). Each rung labelled. The local rungs (`dummy`, `--bpe`) are the CORE & the only tiers a networkless sandbox needs (V34); `--ollama` is the opt-in remote rung. NO cloud/paid-API rung — a provider `count_tokens` behind an API key is rejected (V35).
V5: **only `check` gates.** It pins `--bpe`. `estimate` & `diff` are report-only, exit 0.
V6: **prefix-inference, read-only verbs only.** Unambiguous prefix ⇒ resolve silently (`itok e`, `itok di`, `itok ch`). Ambiguous ⇒ error listing candidates, never silent-pick. Non-prefix typo ⇒ SUGGEST (edit-distance), ⊥ run. Canonical names are the full words; prefixes are convenience, never promised. Any future MUTATING verb requires its full name — no inference into a write. SAME rule binds a name resolved from a DISCOVERED SET: `--model` over an `--ollama` fleet resolves exact > ollama's own `name`=`name:latest` > unique prefix; ambiguous ⇒ error LISTING candidates, absent ⇒ error listing what IS served (V71). Step 2 keeps ollama's grammar EXACTLY where it applies. One prefix grammar, ⊥ a per-domain reinvention (V1). ⊥ `.context-models`: that is a REVIEWED registry & V11 wants an exact row.
V7: **`diff` mirrors `git diff` arg-forms verbatim** — working-tree, `--staged`, `<A> <B>`, `<ref>`, `-- <path>`, `--exit-code`. Zero new mental model (V1).
V8: **`estimate` mirrors `du`** — `-s`/`-h`/`--top` — & operates on git-tracked files by default (like `rg` respects `.gitignore`); explicit paths reach untracked files directly. `du`'s `-d` (recursion depth) & `-a`/ `--all` are ⊥ shipped. Add either only when a real need appears.
V9: **porcelain/plumbing split.** Human table MAY evolve; `--format json` (one object per file) is a STABLE contract.
V10: **`.context-limits` is opt-in**, ⊥ fail-by-default. `check` gates only what the user registered.
V11: **`.context-models`: unknown model ⇒ FAIL, name an encoding.** No silent fallback to a default BPE. A new model is a reviewed row.
V12: **BPE vocab VENDORED**, with license provenance, ⊥ fetched at runtime.
V13: **zero host-internal deps** ∴ extraction = `git subtree split -P crates/itok`, ⊥ surgery. Own `Cargo.toml`, own license, own `SPEC.md`, own vocab. Nothing imported from the monorepo.
V14: **self-checked & dogfooded, & the FORMAT is checked by its OWNER.** `itok check` gates `.context-limits` w/ the binary being built; `mth fmt --check` + `mth check --records .spec-records` gate THIS file's form & structure. The format rules are ⊥ restated in §V. ONE exception is itok's & stays here: `.spec-records`, the CLOSED-option baseline (V83): the checker owns the RULE & this repo owns the LIST. The step fails HARD when the binary is absent (V74, V69).
V15: **`itok` dogfoods its own metric** — it measures token cost ∴ it must be the cheapest tool to learn (V1).
V16: **budget IS the switch** — `--budget N` on `estimate`/`diff` ⇒ exit nonzero when a file (or a change's delta) exceeds N. No separate `--guard` boolean. Name = `budget`: ⊥ `--guard`, ⊥ `--max-tokens`. Complements `check`: `--budget` is the inline one-shot (no registry, the CI one-liner), `check` is committed policy (`.context-limits`). Both gate; both pin `--bpe` when accuracy matters. `--budget` on `diff` needs no registry.
V17: **`doctor` = advisory pre-flight** — "is this context healthy to hand a model?" Answers *should I?* where `estimate` answers *how much?* & `check` answers *passes policy?*. Report-only, suggests fixes; ⊥ a gate. Name = `doctor`; ⊥ `sane`. Composes itok-NATIVE signals ONLY: fit-to-window, budget balance (one file dominating), noise ratio (generated/binary/lock share), estimate confidence (dummy-vs-bpe spread). BOUNDARY: dup-detection & vocab/TTR are separate tools — `doctor` stays a thin composer, ⊥ grows tentacles.
V18: **window override** — `--window N` gives context capacity raw; `--model X` resolves it from `.context-models` (extended to model → encoding + window). Explicit `--window` wins over `--model`. Unit = DECIMAL tokens (`1M` = 1_000_000, `200k` = 200_000), one parser shared w/ `--budget`. Name `--window` ⊥ `--size`. `--size` MAY be a silent alias for muscle memory, ⊥ the documented name.
V19: **`log` = cost across history** — the 5th question (*how did it evolve?*), the creep curve `diff`'s 2 points ! show. Mirrors `git log <path>` verbatim (V1): 1 line/commit that touched the path — sha·date·subject + absolute tokens + delta (like `--stat`'s +/-); `-n N` · `<A>..<B>` · `--reverse` · `--since`. Report-only, exit 0 — raw data like `git log`; judgment (flag N rises) stays OUT (scope). Defaults to `dummy`; `--bpe` opt-in for accurate absolutes at N tokenizations. Per-blob-hash cache ∴ a blob is never re-estimated.
V20: **`fit` = greedy pack, ⊥ knapsack** — select the subset of candidates that fills a `--window` budget. Order candidates (argv/manifest order default; `--by size` to fit-most), take while running total ≤ window, emit survivors. Reuses `--window` parser (V18), estimate tiers (V4, dummy default), tracked-default (V8). Output = a pipeable PATH LIST (NUL/newline, `git ls-files`/`rg -l` shape) ∴ `itok fit --window 200k src/ | xargs cat` assembles a context bundle under budget. Report-only, exit 0. Name = `fit` ⊥ `pack`. It SELECTS ⊥ reports ∴ its own category beside the 5 report verbs.
V21: **optimal fit DEFERRED (⊥ rejected)** — true 0/1 knapsack (max priority under budget for near-capacity large items) & per-file priority tables. Trigger: a real fileset where greedy drops a better-fitting combination.
V22: **`--ollama [HOST]` = self-hosted exact + live windows** — THE slowest-remote rung (V4), keyless & free: `localhost:11434` default, no API key & no payment; TLS AVAILABLE & often WANTED (V23). Ladder = dummy|bpe|`--ollama`; NO cloud rung (V35). Gives 2: (1) EXACT counts via the model's OWN tokenizer (`prompt_eval_count` from a `num_predict:0` generate); (2) live model→window from `/api/tags`+`/api/show` (`context_length`). `doctor --ollama` w/o `--model` enumerates ALL local models & reports fit-% against each. Honors `OLLAMA_HOST` (V1); bare `--ollama` = `OLLAMA_HOST`|`localhost:11434`, `--ollama HOST` overrides. Applies to `estimate` & `doctor` ONLY. `diff` (a gate) & `fit` (a packer) stay on margin'd `--bpe` (V36) — exact there DEFERRED, ⊥ rejected (trigger: a real need for exact deltas/packing). NEVER `check` (V5) | `log`. Precedence: live endpoint > `.context-models` > error; the table is the offline fallback & the only source for cloud windows. Non-deterministic + network ∴ all remote-tier rules (V4/V23).
V23: **network tier feature-gated; the client is BLOCKING & carries TLS.** `--ollama` lives behind a cargo feature (`ollama`) w/ a tiny blocking client (`ureq` 3 + `rustls`, ⊥ an async runtime) ∴ the core ships ZERO network deps, stays small for extraction (V13), & runs in a networkless sandbox (V34). Offline-first is the default BUILD, ⊥ merely the default flag. NO cloud client ships at all (V35). TLS is PRESENT, ⊥ omitted: the exact tier POSTs the FILE'S TEXT to `/api/generate` (V22). `http://` stays the DEFAULT & stays supported.
V24: **`--ollama` takes explicit HOSTS, ⊥ a CIDR — no in-tool scanning.** So `--ollama` accepts a host, a comma-list, `-` (stdin), or `.context-hosts`; a fleet is the UNION of models & windows across named hosts (`doctor --ollama box1,box2` = which model anywhere holds this). Discovery, if truly wanted, is COMPOSED — `nmap -p11434 … | … | itok doctor --ollama - .` — a dedicated scanner pipes hosts in; itok never ships a scanner. Considered & rejected, escape hatch recorded.
V25: **port lives in the host (`host[:port]`), ⊥ a `--ollama-port` flag.** `OLLAMA_HOST=1.2.3.4:6666` is Ollama's own form. Default port `11434`; a `scheme://` prefix carries TLS for a proxied server — same slot, no new flag. Considered & rejected.
V26: **provenance is a DEV-TIME note, kept OUT of the shipped spec.** A reference to the origin repo's invariants is see-also / derived-from, NEVER load-bearing — each itok invariant stands on its own reasoning. ∴ the SHIPPED, public `SPEC.md` names NO origin-repo invariant number. The reasoning a pointer once cited is folded INLINE & self-contained. The scrub lives IN the monorepo (this file is kept public-clean in place) ∴ extraction stays a pure MOVE (V13), ⊥ surgery. Lineage lives in git history & commit trail, ⊥ the shipped text.
V27: **itok self-guards — its guard config TRAVELS.** The fractal: every extractable unit is a mini-repo. crates/itok/ mirrors a repo root — own `SPEC.md`, `lexicon.txt`, `coverage-baseline.json`, `Cargo.toml`, `rustfmt.toml`, `clippy.toml`, `.gitignore`, + the toolchain & gate it runs on (root `flake.nix`/`flake.lock`/`.envrc` + `.github/workflows/ci.yml`, V62). Config that CHANGES a verdict (`rustfmt.toml`'s `max_width`, `clippy.toml`'s thresholds) ! travel beside `Cargo.toml`'s `[lints]`. Reconciles V13 (self-contained) & V14 (dogfooded): in-repo the host RUNS the guards, but the config they read is itok's own.
V28: **⊥ ship a declaration no RUNNER reads.** ∴ the public repo carries only what plain tools read: root `flake.nix`/ `flake.lock`/`.envrc` (V62) & `.github/workflows/ci.yml` (V31). The baselines (`lexicon.txt`, `coverage-baseline.json`, `SPEC.md`, `Cargo.toml`) sit at the crate ROOT — where tools expect them & where they land as root after extraction. Root = what-to-guard-against; the how-to-guard is the WORKFLOW here & the unit declaration THERE. Same ops either way (V31) — one verdict, two runners. THE MONOREPO IS GONE & `.uow/` w/ it ∴ this rule now reads FORWARD, ⊥ back: it is why `hk.pkl` · `flake.nix` · `scripts/` · `.coverage` are `exclude`d from the `.crate` (V39), & why `tests/ci.rs` joined them.
V29: **the phase split is the HOST RUNNER's, ⊥ the repo's** — fmt · clippy · nextest(lib) on pre-commit; nextest(e2e) · `llvm-cov --fail-under-lines` on pre-push; heavier axes on ci. The standalone gate is FLAT & complete, ⊥ phased. Cargo-native ONLY (V31) either way; `cargo run` never (a resolved-path bin, ⊥ a nested cargo). The custom guards (hygiene, lexicon, cavekit-spec, ascii) are ⊥ in either — they run in the monorepo via root config (V31). A standalone contributor who wants the gradient uses a git hook | a task runner — a repo-level convention, ⊥ a specced artifact.
V30: **in-repo, itok's config is honored by NEAREST-config cascade** (a host feature): a file under crates/itok/ is measured against crates/itok/ baselines, ⊥ root's (the editorconfig/gitignore cascade, V1). ∴ itok growth is reviewed vs itok ceilings & root config retires its `crates/itok/**` entries. Bootstrap (single root config) → cascade is the dir-walking native tier the host adds; until then root governs by exact-path (the current `crates/itok/SPEC.md` entry).
V31: **the traveling gate is cargo-native + guards that are THEIR OWN CRATE; a HOST-INTERNAL guard is what cannot travel.** The line is OWNERSHIP, ⊥ fanciness. So the gate is cargo-native tools (fmt, clippy, nextest, llvm-cov) PLUS any guard that stands alone as a crate (T92). Coverage is a `--fail-under-lines` FLOOR, ⊥ the per-file `coverage-freeze` ratchet (a host bin); `coverage-baseline.json` travels as reference, ⊥ enforced standalone. The floor is the UNIT's OWN coverage (itok ≈ 98%), ⊥ the monorepo WORKSPACE total: a floor copied from the aggregate FAILS the single crate. Two-tier by design — the monorepo is itok's full-guard home; the public repo runs the standard gate. Extracting the toolkit is DEFERRED; trigger = the public repo wanting the fancy guards independently. AMENDED by V75: the runner is now the pinned dev shell, ⊥ bare rustup — the OPS stayed cargo-native, only the DELIVERY changed.
V32: **`diff`/`show`/`log` = git's triad, matched to git's CLI** (V1). `diff` = any two points (working · `--staged` · `<A> <B>` · `<A>..<B>`); `show` = ONE commit, deep + per-file (default HEAD, like `git show`); `log` = many commits, one delta-line each. `show <A>..<B>` is ⊥ a thing — a range is `diff` (endpoints) | `log` (walk). `show <commit>:<path>` = a blob's cost at a ref (`git show`'s object syntax). ∴ each verb means exactly what its git namesake means, no almost.
V33: **`--` path filter & `A..B` are GIT-UNIVERSAL, ⊥ per-verb reinvented.** `-- <path>` narrows show/diff/log to a pathspec (git's rev-vs-path separator); itok is lenient when a bare arg is plainly ⊥ a rev (`itok show <sha> SPEC.md`). `A..B` selects endpoints (`diff`, ≡ `A B`) | a range (`log`), per git. All 3 verbs stand on ONE primitive — `gitref`: the token cost of a file AT a commit (`git cat-file` blob → dummy|bpe). Build it once, share it (⊥ 3 copies).
V34: **runs fully in a NETWORKLESS SANDBOX.** Core/default build ! need ZERO network & ZERO extra auth. Tiers stack fastest-local → slowest-remote (V4): `dummy`·`--bpe` = local core (sandbox-safe, always built); `--ollama` = opt-in remote rung, feature-gated (V23) & doc'd as a SLOWER tier of operation. A no-net sandbox runs the local tiers & every gate (`check`, `--budget`) unchanged (V5).
V35: **no paid API, no extra auth — cloud `count_tokens` REJECTED.** A provider exact-count (e.g. anthropic `/v1/messages/count_tokens`) is ⊥ core, ⊥ any default. The exact rung is `--ollama` instead (V22); `o200k` (`--bpe`) is the honest LOCAL proxy for cloud models meanwhile. A cloud rung, if ever wanted, is a separate opt-in feature that ! never be default & ! shout its content egress.
V36: **guardrail wants a CONSERVATIVE estimate, ⊥ a true count.** The gate's job = catch context OVERLOAD, ⊥ report exact tokens ∴ a margin'd local estimate (`--bpe` + headroom under the window) is CORRECT. Exactness ≠ goal; non-overload = goal. `--ollama` exact is a CONVENIENCE for model-fit reporting (doctor/fit), ⊥ a requirement of the gate. Model-fit selection reads a STATIC `.context-models` window (T14).
V37: **the GUARD travels ∴ tests are LAYOUT-AGNOSTIC.** A test ⊥ assume the monorepo path — `CARGO_MANIFEST_DIR.parent().parent()` as the repo root, `crates/itok/…` pathspecs. Derive the git root & the crate's prefix at RUNTIME (`git rev-parse --show-toplevel` / `--show-prefix`) so ONE test passes at `<repo>/crates/itok` AND standalone. V13's "extraction = a move" binds the TESTS too, ⊥ only src. LAYOUT is not the only ambient a test ⊥ assume: repo STATE too — the live `HEAD~1..HEAD` is ⊥ presumed SUBSTANTIAL; drive a delta test from a CONTROLLED range (empty tree → HEAD adds the whole repo), ⊥ ambient history.
V38: **a network backend is CASSETTE-REPLAYED in the gate, ⊥ live.** Record the real HTTP interactions ONCE into a standard `vcr-cassette` file, replay them offline THROUGH the real client (ureq) via a local stub (a `TcpListener` serving the recorded response) so the full path — client → parse → render — is deterministic & CI-safe with NO server. The LIVE endpoint check is a `#[ignore]` test, run by hand (`--ignored`), ⊥ in the gate. The cassette dep is DEV-only (serde/chrono/ url, ⊥ tokio/async) ∴ V23/V13 hold: the shipped binary stays network-free & tiny. ∴ every network feature ALSO runs a CI axis (`--features ollama` clippy+nextest in `hk.pkl`) so the replayed path ⊥ rot.
V39: **publishable = public gate green + honest SemVer + zero private reference.** crates.io needs 4: (1) the STANDARD gate reproduces on plain rustup CI (V31) — fmt · clippy · test · `--features ollama` · `llvm-cov --fail-under-lines`, NO nix & NO host bin, git history fetched FULL; (2) SemVer tells maturity TRUE — the version is a RUNG on the ladder (V70), ⊥ default `0.0.0`; (3) metadata complete (`repository`·`homepage`·`documentation`·`readme`· `keywords`·`categories`·`rust-version`); (4) the shipped `.crate` names NO origin repo (V26) & `exclude`s non-consumer files (dev machinery & baselines) while a `must-package` list names what ! SURVIVE the exclude. Publish = `subtree split` (V13) of a crate carrying all four.
V40: **docs render from ONE command registry — `itok docs` emits it, a guard FREEZES it.** itok hand-rolls args (no clap). One registry (verb → synopsis · flags · exit) feeds EVERY view — `--help`, `itok docs` (markdown reference), later man — so a new verb is a ONE-place edit. READ-ONLY, to stdout (V6): `itok docs > README.md` is the USER's redirect, ⊥ the tool writing. Generated = REFERENCE; the NARRATIVE (intro, ladder, mermaid) stays hand-written ABOVE it. A guard diffs `itok docs` vs the committed reference ∴ staleness FAILS the gate (coverage-freeze, V14) — docs cannot rot, ⊥ merely regenerable.
V41: **second axis — RUNTIME, beside the static one.** V1-V40 answer about FILES, ex ante ("what will this cost?"). The runtime axis answers about a CONTEXT, ex post ("what actually got loaded, by what, at what cost?"). Same estimator engine (V4), new frontend. It earns its own verbs. `itok` = input tokens (V3) ∴ this axis is the name's other half, ⊥ scope creep.
V42: **observe before enforce** — the ORDERING law & the modularization law. Telemetry (read-only, post-hoc, zero interception) ships FIRST & usable ALONE; reduction ships next & usable ALONE (a pipe filter); enforcement ships LAST, tuned from measured numbers. Each rung ! stand on its own & be shippable alone; none may require the next.
V43: **the transcript is the GROUND TRUTH & is READ-ONLY.** Session data comes from the harness's own on-disk transcript (Claude Code: JSONL under `~/.claude/projects/…`), ⊥ from interception. itok NEVER writes/moves/mutates it. FOREIGN & unversioned schema ∴ parse defensively: unknown fields ignored, malformed record SKIPPED w/ a counted total, ⊥ crash, ⊥ a hard schema assert. ONE reader module, harness-PLUGGABLE (a new harness = a new reader, ⊥ a new tool). Read a SNAPSHOT & tolerate a TORN TAIL — the last line MAY be half-written.
V44: **the ledger is a LOWER BOUND & says so** — V3's honesty rule on the runtime axis. Load events cannot see system prompt, tool schemas, `CLAUDE.md`, or prior turns ∴ report `accounted` vs `total` & label the gap `unaccounted`; NEVER silently attribute the remainder. The TOTAL is EXACT & only the ATTRIBUTION is partial — say which, & ⊥ hedge the total as though it were estimated. Every number names its method (V3): `ledger(actual)` ≠ `ledger(bytes/4)`.
V45: **content NEVER enters the ledger & never leaves the box.** Record path · content hash · count · ts · tool · session; ⊥ file bodies, ⊥ message text, ⊥ env, ⊥ credentials. No egress at all (V35): local files & stdout only; itok ships NO uploader, NO endpoint, NO opt-out-shaped default.
V46: **runtime verbs keep top/du/strace grammar** (V1) — `trace` = 1 line per load event, chronological (`-n` · `--since` · `--reverse`, the `git log`/strace shape); `top` = ranked occupancy (`-h` · `-s` · `--top N`, the `du`/`top` shape). Both report-only, exit 0 (V5). `log` stays the PATH-HISTORY verb (V19) & session events are ⊥ routed through it. NO `blame` verb: per-path attribution is `top -- <path>`.
V47: **cache accounting is READ, ⊥ inferred.** `cache_creation` / `cache_read` come from `usage` ∴ prefix re-billing is OBSERVED, ⊥ modelled. Report it as seen & name it; ⊥ a heuristic "you probably busted the cache". Absent fields ⇒ no cache column, ⊥ a zero.
V48: **calibration is REPORTED, ⊥ folded — & the sample is never LAUNDERED.** The correction is reported beside its `n`, ⊥ silently folded into the estimators — the ladder's rungs stay honest & unmodified (V4). Applying it is opt-in & LABELLED as derived: `~186k itok (bytes/4 ×1.12 cal:n=340)`. A factor whose sample is ⊥ stated is a confident lie (V3). CORRECTED, method only: a 2-parameter fit needs NO attribution at all ∴ uses every turn & yields the fixed overhead as a second output (V102, MEASURED in T87).
V49: **`cap` = token-unit filter, visibly ⊥ `head`.** stdin→stdout, pipe shape (V1). `head`/`tail` truncate SILENTLY by bytes/lines; `cap` truncates by TOKENS & ANNOUNCES the elision with a machine-parsable footer ∴ it takes a DIFFERENT NAME, ⊥ `head -t`. Usable with no agent & no hook: `cmd | itok cap 10k` is the whole product of its rung (V42).
V50: **reduction ladder mirrors the precision ladder (V4)** — ordered LOSSLESS → LOSSIEST, every applied rung NAMED in the footer: `strip` (ansi · trailing ws) | `dedup` (repeat lines `×N`) | `elide` (base64 · minified · lockfile bodies) | `outline` (code → signatures, bodies dropped) | `cap` (hard truncate). Applied IN ORDER, stopping the moment the budget is met. Lossless rungs are default-safe; lossy rungs are opt-in per policy. NEVER reorder lossy-first.
V51: **truncation is RESUMABLE & IDEMPOTENT.** The elision footer carries the resume selector (offset · line range · omitted count) so the next read CONTINUES, ⊥ restarts at 0. Re-running the same cap on the same input yields the same cut (V5's determinism, on the filter).
V52: **`guard` is an ADAPTER, ⊥ a daemon.** Shape: harness hook JSON on stdin → decision JSON on stdout, ONE process per call, no server, no background thread, no state beyond an append-only session file. Harness-specific mapping lives in ONE module (V43's pluggability); every other module is harness-agnostic.
V53: **the gate set is CLOSED & every gate is OPT-IN** — extends V5. Gates = `check` (committed registry) · `--budget` (inline one-shot) · `guard` (runtime policy). Nothing else gates, ever. Enforcement never self-enables: no `.context-policy` & no installed hook ⇒ itok is exactly as report-only as it is today. `guard` obeys V5's determinism — its decision pins a fixed tier — & takes the CONSERVATIVE estimate (V36), ⊥ the exact count.
V54: **fuse is GRADUATED, w/ hysteresis & a MANDATORY escape hatch.** Tiers by occupancy: `observe` (ledger only) → `warn` (stderr; the agent reads it & self-corrects) → `cap` (elide, resumable V51) → `deny` (& NAME the cheaper alternative: `itok fit`, a line range, `rg -m`). Plus a RATE fuse over a sliding window (N tokens in M calls = runaway `cat huge.log` / grep into `node_modules`). A trip is STICKY w/ hysteresis ∴ ⊥ flapping on the boundary. There is ALWAYS an override.
V55: **the fuse is judged by its OWN telemetry** — V42's other half. Every trip · cap · override is a ledger event ∴ override-rate & false-positive rate are MEASURABLE. Enforcement that cannot be measured cannot be tuned ∴ ⊥ shipped.
V56: **pins are ABSOLUTE.** Policy MAY pin paths that are never capped, elided, or denied (`CLAUDE.md`, `SPEC.md`, the law files). A pin overrides every tier, including a tripped fuse.
V57: **`.context-policy` is the runtime registry, opt-in like `.context-limits` (V10).** Per-glob & per-tool budgets · pins (V56) · fuse tiers (V54). Absent ⇒ NO enforcement (V53). Reuses the one decimal unit grammar (V18) & DEFINES the glob semantics — `?` one char · `*` WITHIN one path segment · `**` ACROSS segments, incl. zero. The siblings MAY adopt it (V64: one definition, ⊥ a second grown quietly elsewhere). `*` stopping at `/` is LOAD-BEARING. A pin matches by the SAME patterns ∴ one matching rule to learn, ⊥ two.
V58: **in-flight MITM proxy DEFERRED (⊥ rejected).** An `ANTHROPIC_BASE_URL` shim would see EVERYTHING billed & could enforce hard. Trigger to revisit: a measured need for a signal only in-flight interception can give. If ever built: own opt-in feature (V23), NEVER default, ⊥ read/store/log credentials (V45), & ! shout what it intercepts. Considered & deferred, escape hatch recorded (like V21/V24/V25).
V59: **runtime data verbs report AGGREGATES, ⊥ verdicts** — V19's rule, carried over. `trace`/`top` may compute re-read waste (same blob loaded N× = N× billed), stale bytes (occupancy × turns-since-touched), dup & cache columns. "This is unhealthy, do X" belongs to `doctor` if & when it earns a session target (V17's thin-composer boundary still binds: doctor ⊥ grows tentacles).
V60: **fan-out = N windows, ⊥ one.** Subagent / sidechain sessions each own a SEPARATE context ∴ the ledger keys by session & rolls up to the parent.
V61: **money is a RENDERING, ⊥ a source.** `--cost` multiplies counts by a rate read from `.context-models` (an optional per-model column); itok bundles NO price list. Missing rate ⇒ NO money column, ⊥ a guessed one (V11's unknown-model rule). `--cost` ! use the cache split (V47) or omit the column entirely.
V62: **flake at repo ROOT; the dev shell PROVIDES `itok`.** ON PATH, ⊥ `cargo run --` (V15). A SHIM (`exec cargo run -q --manifest-path "$ITOK_MANIFEST" --bin itok -- "$@"`), ⊥ a package in the closure. `ITOK_MANIFEST` resolves at entry from `$PWD` (V37); `ITOK_PROFILE=release`/`ITOK_FEATURES` are the hatches. Dev files `exclude`d from the `.crate` (V39). `packages.*` BUILT (T58): `default` (dummy+bpe) · `itok-minimal` (`--no-default-features`) · `itok-ollama`. Rests on a COMMITTED `Cargo.lock`. `doCheck = false`. `version` READ from `Cargo.toml` ∴ ONE number. BUILT is where this rule STOPS; PUBLISHED is V112's.
V64: **ONE gate definition, many callers — eliminate the second copy, ⊥ freeze it.** `hk.pkl` holds the OPS (which command, which flags, which phase, which order, the coverage floor); the workflow holds ORCHESTRATION ONLY (runner, toolchain, cache, full history). One definition is reached 3 ways — `pre-commit`, `pre-push`, `hk check` in CI.
V65: **the gate of record stays RUSTUP-REPRODUCIBLE — hk RUNS the ops, ⊥ hides them.** Every step is a plain cargo command a human can paste with nothing but rustup ∴ the hook manager is a CONVENIENCE, ⊥ a dependency of the crate (V13/V31). Bars, by construction: no step is a script only hk can call, no verdict depends on hk's own logic.
V66: **the gate's schema is VENDORED, ⊥ fetched at eval** — V12's reasoning, on config instead of vocab. `pkl/Config.pkl` ships in-tree & `hk.pkl` amends the local path. Offline-first is the default BUILD, ⊥ merely the default flag (V34). Re-vendored verbatim on an hk upgrade — the pin in the dev shell, the vendored schema & CI's `HK_VERSION` are ONE version, moved together.
V67: **cargo steps SERIALIZE by `depends`; parallelism is for the rest.** The chain makes the serialization explicit & intended, ⊥ emergent, & leaves hk free to run any future non-cargo check in parallel. Separate `CARGO_TARGET_DIR` per step is the escape hatch & is ⊥ worth it (full recompiles, multiplied disk).
V68: **hermeticity is PROVEN by running parallel, ⊥ argued from inspection.** `--test-threads=1` is a DIAGNOSTIC (it localizes a race), ⊥ a fix (it hides one) ∴ a suite that needs it has a bug, & the bug is the deliverable. The gate runs the suite parallel; a flake found there is fixed at the source, never suppressed by serializing the axis.
V69: **a registry no runner reads is a LIE, ⊥ a guard.** `.file-limits` is dropped here; file-size ceilings stay a MONOREPO guard, where a runner exists. Re-add standalone ONLY together w/ a checker wired into the gate (V64) — the registry & its caller land in the same commit, ⊥ apart.
V70: **version = MATURITY OF THE GUARANTEE, ⊥ feature count.** Each minor answers ONE question — *what can you rely on at this tag?*: `0.1` builds reproducibly anywhere (`nix build`) · `0.2` cannot regress locally (gate in git hooks) · `0.4` KNOWS what a context costs (M4) · `0.6` can ACT on it (M5-M7) · `0.7` PUBLIC, featureset frozen, CI unproven · `0.8` public gate trustworthy · `1.0` CONTRACT frozen. ODD minors (`0.3`/`0.5`/`0.9`) are RESERVED for fix releases ∴ a bugfix never borrows a milestone's number. The ladder ENFORCES V42 STRUCTURALLY: telemetry is `0.4`, enforcement `0.6`. `0.7` freezes the PLANNED featureset; `1.0` freezes the CONTRACT (CLI + json, V9) — additions between them are ALLOWED. Pre-1.0 SemVer (minor MAY break). crates.io is IMMUTABLE (yank HIDES, ⊥ deletes) ∴ the first public artifact is always an `-rc` — cargo ⊥ selects a pre-release by default. WHICH rung goes public is ⊥ this rule's business (V107).
V71: **a passing gate says NOTHING; a failing one says what to DO.** SUCCESS = SILENCE (`HK_HIDE_WHEN_DONE`). FAILURE = LOUD & ACTIONABLE: the tool's own diagnostic + a one-line remediation pointer on steps whose fix is ⊥ obvious from the failing command (`itok`/`ollama`/`no-default-features`/`package`/`coverage`) + a playbook (`AGENTS.md`), for agents & humans alike. FAIL-FAST is LOCAL, ⊥ universal: `depends` orders steps cheapest-first; in CI `--no-fail-fast`, a COMPLETE list. BYPASS ⊥ a fix: `--no-verify` · `HK=0` · lowering a threshold · `#[allow]`. If the CHECK is wrong, that is a SPEC change — deliberate, in its own commit, ⊥ silent at the failure site.
V72: **a gate step MAY need a binary; the VERDICT may ⊥ need one.** The `hk util` family is native to the runner. A second tier (`typos`·`actionlint`·`zizmor`·`taplo`·`shellcheck`) needs a real binary, & that is allowed — V65 binds the OPS a verdict rests on (cargo, rustup-only), ⊥ every auxiliary lint. Rule: the tool is PINNED in the dev shell & installed at a PINNED version in CI, ⊥ floating ∴ the two runners agree (V64).
V73: **an exemption NAMES what is deliberate; it is ⊥ a suppression.** `.typos.toml` exempts `esimate` (V6), `pkl/` (V66) + `tests/fixtures/` (V38). Every exemption carries its REASON in the config file, ⊥ in a commit message nobody reads at the failure site. A suppressed finding w/o a named reason is indistinguishable from a bug (V71's no-bypass rule, applied to config).
V74: **a hook DEGRADES when its runner is absent; it ⊥ BLOCKS.** When the runner is missing — outside the dev shell, a fresh clone, a container — the hook prints ONE line to stderr & exits 0: LOUD about being skipped (V71). The hook command is written BY HAND, ⊥ by `hk install` (B6).
V75: **CI runs the SAME SHELL, ⊥ a parallel install path** — amends V31. `nix develop --command hk check` hands CI the EXACT tools pinned in `flake.lock`. hk stays LOCAL-ONLY as a DIRECT dependency: CI reaches it THROUGH the shell, ⊥ by installing it — same for every linter (V72). V31's real content SURVIVES: no HOST guard bin travels w/ the crate, & the ops stay plain cargo commands (V65). ONLY "no nix in CI" is superseded. What CI cannot yet validate (matrix · MSRV · caching · SHA-pinned actions · publish) is LISTED in the workflow, ⊥ silently absent.
V76: **the transcript records what was BILLED, ⊥ what exists on disk.** A tool result is TRUNCATED before it enters context & the overflow is spilled to a side file. The CONTEXT COST is the truncated content ∴ NEVER substitute an on-disk size for a load size. Corollary: tool-result shapes are TOOL-SPECIFIC & sometimes a bare STRING, ⊥ an object — there is no uniform load record to key on (V43's defensive parse is load-bearing, ⊥ decoration).
V77: **a session read is CONTENT-ADDRESSED & truncated at the last COMPLETE LINE.** Hashing the complete-line PREFIX gives the SAME key until a whole new record lands. A torn tail therefore ⊥ change the key, & two reads a second apart AGREE — which is the requirement (V43), ⊥ a nicety: a report-only verb that contradicts itself is broken (V5). Determinism comes from the TRUNCATION, ⊥ from storing anything. The on-disk CACHE is REJECTED, ⊥ merely deferred. V19's per-blob-hash rule stands for BLOBS; a session is read ONCE per invocation, so the rule does ⊥ transfer. Trigger to revisit: a verb that must re-parse MANY sessions inside an interactive loop, w/ a MEASURED slowness. Considered & rejected, escape hatch recorded.
V78: **the LOAD CLASSES are tool results AND attachments.** Hook output, reminders & injected context are loads too. Counting only tool results would under-report the accounted share & inflate `unaccounted` (V44) while the data sat right there.
V79: **a fixture PINS its own shape, & the guard stays armed WHERE the data lives.** A fixture that quietly stops representing its case does ⊥ fail — it WEAKENS whatever depends on it, invisibly ∴ each property is asserted (torn tail stays torn · garbage line stays mid-file · spilled size stays >> billed). The transcript guard (V45) & the fixtures INTERLOCK on an INTRINSIC signal — a UUID-shaped id — ⊥ on LOCATION: exempting `tests/fixtures/` would disarm the guard.
V80: **try to REFUTE before you trust — self-review is ⊥ review.** The context that produced a finding shares its blind spot ∴ cannot audit it; that is STRUCTURAL, ⊥ a matter of care. Every §V invariant & every §B diagnosis earns an attempt to KILL it — ideally by a fresh context that has ⊥ seen the author's reasoning first. Openness ⊥ indecision: once the disconfirming evidence is sought & weighed, DECIDE; reopening a settled question w/o NEW evidence is churn, ⊥ rigour.
V81: **an unresolved disagreement is a HIDDEN DEFECT.** ∴ surface a disagreement WHEN IT APPEARS, naming the competing positions, their evidence, & the decision they affect; SILENCE ⊥ alignment. Verify alignment by BEHAVIOR — re-run the check, inspect the artifact — ⊥ by verbal assent. Where agreement is impossible, RECORD the governing decision & the REMAINING RISK (V21/V24/V58's "considered & rejected, escape hatch recorded" is this pattern already). `SPEC.md` IS the sync artifact: a resolution lands in §V so future-me & a fresh agent inherit the SAME assumptions.
V82: **believability is per-DOMAIN & earned by OUTCOME, ⊥ asserted.** Weight a claim by its source's track record IN THAT AREA; an unproven source gets a second verification gate. In THIS repo "I read it and it looks correct" carries LOW believability & earns a verification pass BY DEFAULT (V68 generalized beyond tests). Symmetrically, a claim backed by a RUN — exit code, diff, counted output — needs no such gate. Update the weight on evidence, in both directions.
V83: **best idea wins; make the COMPARISON auditable.** itok already does half — V21/V24/V25/V35/V58 record what was considered & CLOSED, why, & the TRIGGER that would reopen it. CLOSED has TWO states & the TRIGGER tells them apart: V24/V25/V35 are REJECTED (no reopening contemplated), V21/V58 are DEFERRED and say `⊥ rejected` in their own text, each naming a CONDITION. ⊥ interchangeable & ⊥ a §T row: done-when lives on the MILESTONE ∴ a deferral moved to §T loses its trigger & keeps only `maybe someday`, & `.` means PLANNED where a deferral is deliberately UNPLANNED-until-X. The baseline is `.spec-records` (B13). Where several designs compete, score them against EXPLICIT criteria & graft the strongest parts of the losers, ⊥ discard them wholesale. Merit is established by SURVIVING SCRUTINY (V80), ⊥ by gathering agreement — & an idea's source is ⊥ evidence for it.
V84: **evolve or decay — & spec growth is a RECURRING cost.** Propagate a proven improvement to every consumer (⊥ leave it local); keep spec & toolchain current; MEASURE the rate of adaptation. Compaction is a COST control, ⊥ tidiness: every added byte is a permanent tax on all future work. T49 is now DUE, ⊥ deferred.
V85: **drive to a TERMINAL state; a marked blocker IS terminal.** Green gate, or an EXPLICIT blocker carrying evidence + the required next action + who can unblock it. SILENCE is abandonment; a clearly-marked blocker is an honest end state (the workflow's PENDING list, V75, is this shape). The MACHINE BOUNDARY is owned — toolchain, CI, config, deps are PARTS of the system producing the result, ⊥ excuses for a bad one (V71). A handoff closes only w/ an acknowledged owner & a VERIFIABLE completion condition; "done" ⊥ mean "I stopped".
V86: **the 5-step loop IS the SDD loop, ⊥ a parallel ritual.** goals = §G + a §T done-when · problems = observed reality vs goal · diagnose = ROOT CAUSE before fix (§B) · design = §V + plan · do = build & VERIFY against the goal. Do ⊥ skip steps; the common skip is problem→fix w/o diagnosis, which patches a symptom & leaves the disease.
V87: **weigh 2nd- & 3rd-order consequences, ⊥ only the 1st.** The immediately pleasant choice is often wrong once downstream effects are counted. Ask what a choice COSTS ON EVERY LATER TURN, ⊥ only what it buys now.
V88: **an unparsable registry row FAILS; it is NEVER skipped.** V11's rule (unknown model ⇒ FAIL, name an encoding) binds EVERY registry, ⊥ only `.context-models`. Applies to `.context-limits` · `.context-models` · `.context-policy` · `.context-hosts`. The diagnostic ! name the FILE, the LINE & what was expected. Corollary for the reader: `checked:N` is part of the contract (V9).
V89: **itok is SAFE TO RUN CONCURRENTLY — many processes, & threads within one.** A PROPERTY TO PROTECT, ⊥ an accident. Any future write ! be (a) ATOMIC whole-file (temp named by PID, then `rename()`) | (b) APPEND-ONLY w/ small records, where the reader already tolerates a torn tail (V43, generalized to our own file). LOCK FILES ⊥ used. DELETION races TOLERATED: ENOENT ⇒ recompute. Every temp path ! carry the PID. Parallel I/O ! ⊥ change the ANSWER: merge in FLEET ORDER, ⊥ completion order (V5).
V90: **a cache is justified only by CROSS-INVOCATION repetition over an IMMUTABLE key.** Repetition WITHIN one run is MEMOIZATION — no storage, invalidation, or concurrency question ∴ try that first. A MUTABLE key (path+mtime) is where caches rot; an immutable one (git blob SHA, content hash) cannot go stale. Both conditions, or no cache (V77/B8). WHERE, if justified: `.git/<tool>/` for git-derived data; `~/.itok/` for content-addressed data shared ACROSS clones. NEVER a working-tree `.itok/`: itok runs on ARBITRARY repos (V10). NEVER both without two DISTINCT lifetimes.
V91: **`headroom` = `df` for a context; the RATE is per TURN, ⊥ per second.** V8 already binds `estimate` to `du`; `df` is `du`'s sibling. Columns are `df`'s own (window · used · avail · use%) (V1). loadavg's THREE-WINDOW shape is kept, but the CLOCK is TURNS, ⊥ wall-seconds. V2: keep the convention's SEMANTICS, ⊥ its literal unit. `headroom` names the QUESTION & has a free prefix (`h`).
V92: **no window ⇒ NO denominator, ⊥ a guessed one.** `avail`/`use%`/ `turns left` all divide by a capacity that comes from `--window` | `--model` | `.context-models` (V18). Absent ⇒ report `used` alone & SAY the capacity is unknown — V11's rule (unknown model ⇒ FAIL, name an encoding) applied to a denominator: assuming 200k | 1M would make every derived column a FICTION while looking measured (V3/V47).
V93: **`turns left` is an EXTRAPOLATION & says so.** Arithmetic on a STATED assumption, ⊥ a verdict, so it stays inside V59's boundary. It ! name the assumption ("at the recent rate") & carry the tilde. A zero-window turn is EXCLUDED from the rate, ⊥ treated as a measurement (V47). The triple's SPREAD is the signal, ⊥ any single number.
V94: **cache reads are cheap PER TOKEN & the aggregate is QUADRATIC.** Total cost = the SUM OF WINDOWS ∴ it is the INTEGRAL of a growing line, ⊥ a constant × turns. ∴ a reduction's value is `size × turns REMAINING`, ⊥ its one-time load cost. EARLIEST reductions dominate. itok bundles NO price list (V61) ∴ it reports the split & the SIZE×TURNS leverage; the reader applies their own rates.

V95: **n=2 is an ANECDOTE; the fuse gets NO new target from it.** There is currently NO evidence that normal agent behavior causes expensive cache busts here, & V50/V54 keep their shape until there is. The cold-cache event is worth REPORTING & is an OBSERVATION, ⊥ a threshold (V42).
V96: **session identity comes from the HARNESS when it offers one.** Prefer an explicit id from the environment; fall back to newest-by-mtime ONLY when none is offered, & SAY which was used (V3) — "the newest transcript" & "your session" are different claims.
V97: **retention is cheap only at ENTRY or at SESSION END; the middle is a TRAP.** Deleting | mutating something EARLY invalidates everything after it & forces a full re-write (V95). ∴ "evict the stale stuff" COSTS MORE THAN IT SAVES, & the two viable levers are (a) cap BEFORE it enters (V50's ladder, which is why the ladder caps at LOAD ⊥ prunes later) & (b) END the session. Harness-owned options (compaction · sub-agent fan-out, V60) are the same two shapes. itok MEASURES all of them & owns only (a).
V98: **`size × turns` is now MEASURED, ⊥ assumed — the stale metric is unblocked.** Report it, & state the CAVEAT it rests on — which is now CONDITIONAL, ⊥ blanket. RULE: a session whose transcript carries a `compactMetadata` had items LEAVE ∴ its product is an UPPER BOUND & the row says so, naming when; a session carrying none keeps the exact reading. The transcript ANSWERS this per session ∴ the branch is READ, ⊥ promised for later (V3).

V99: **progression advice names V97's TWO levers & names the TRAP as a trap.** ∴ the suggestion is REJECTED as advice, ⊥ merely omitted. PERMITTED set = V97's two shapes ONLY: cap at ENTRY (V50) · END the session | fan out (V60). `doctor` gains a SESSION TARGET, ⊥ tentacles (V17): every figure comes from `headroom` (T72) | `top` (T75), ⊥ a new estimator. A level that triggers ADVICE is ⊥ a fuse (V42) ∴ it does ⊥ wait on M6 — but it ! appear only when a level is CROSSED, ⊥ on every run (V71).
V100: **`carried` has TWO directions; they are LABELLED apart.** T75's column is BACKWARD — billing already paid, over OBSERVED turns (V98). `projected` is `size × turns REMAINING`, & its count comes from `headroom`'s `~turns left` (V93): tilde + the named assumption ("at the recent rate"), like every derived number (V3). TWO names, ⊥ one column w/ a sign. No window ⇒ no `turns left` ⇒ NO `projected` (V92). Both directions inherit V98's caveat AND its condition: a compaction makes them UPPER BOUNDS (B29) ∴ the label is read off the session in front of the verb.

V101: **an optional-value flag carries its value with `=`; the space form is a HEURISTIC that MAY decline.** `--flag=value` is the CONTRACT (V1); the looks-like-a-host heuristic (comma-list · `host:port` · `-`) stays as CONVENIENCE. A declined token ! NEVER fall through to the DEFAULT silently (B10). Corollary, V3 on the remote tier: the method label ! name the ENDPOINT — `(exact via 192.0.2.10:11434)`, ⊥ a bare `(exact)`.

V102: **total context is DERIVABLE offline, as a 2-PARAMETER fit w/ a stated BAND.** `unaccounted` (V44) DECOMPOSES into a measured CONSTANT + our own UNDERCOUNT, ⊥ a mystery. RULES: report the BAND & `n`, ⊥ a point (5% of 340k = ±17k); REFUSE a fit verdict INSIDE the band (V92's no-denominator rule, applied to precision); derive PER SESSION & per harness; a compaction breaks the monotonic premise (V98).
V108: **a SHORTENED number uses CEILING, ⊥ floor — a published approximation OVERSTATES, the safe direction.** `shorten(n)`: 0–99 raw digits · 100–999000 `Xk` (`(n+999)/1000`) · 999001+ `Xm` (`(n+999999)/1000000`). The function is PURE & unit-testable in isolation. APPLIED by `rate` (V59's aggregate, ⊥ verdict boundary), & available to any future verb that needs a compact token count.
V109: **`itok.toml` is the unified config — TOML, ONE file, ONE parser.** Project root wins; `~/.config/itok/config.toml` is the global fallback. Sections: `[rate]` (per-metric green/amber thresholds for `rate --color`). FUTURE sections (`[limits]`, `[policy]`, `[models]`) migrate the current dotfiles; migration is a SEPARATE task & the dotfiles keep working — `itok.toml` wins when both exist, ⊥ a merge. Parse via `basic-toml` (dtolnay, ~1k lines). A dep-cost number in this file is READ from the tree, ⊥ reasoned from the manifest (V3). Parse failure = treated as ABSENT, ⊥ error. `[rate]` schema: `turn = { green = N, amber = N }` · `total` · `hour` · `day`; below green = green ANSI, below amber = amber, above = red; missing metric = no color opinion for that value.
V104: **a NAMED source that cannot be read is an ERROR; only an INFERRED absence is silent.** The runtime verbs read a transcript either NAMED by the caller | INFERRED from cwd+mtime (V96). ⊥ a loosening of V5: report-only means never gating on CONTENT, ⊥ that a bad ARGUMENT goes unreported — `top --bpe` already exits 2 on the same verb (§I: 2 = usage). The diagnostic NAMES what was tried (both forms + the dir searched).
V105: **a §T row is LANDABLE ALONE -- its own commit leaves the gate GREEN & the repo HONEST.** A row that cannot land by itself is ⊥ a task, it is HALF of one ∴ a REGISTRY & its CALLER are ONE row, a RULE & its CHECKER are ONE row (V69/V64 say one COMMIT ∴ a task spanning two commits was CUT WRONG). Proven by the gate on the task's OWN commit, ⊥ by a later one.
V106: **what the parser ACCEPTS & the renderer DISPLAYS, the transport ! PERFORM.** A scheme/flag/value the CLI takes & echoes back is a PROMISE ∴ if the build cannot honour it the only honest shapes are (a) make it work or (b) REJECT it at PARSE time w/ a usage error naming the missing capability — NEVER accept, display, then fail at the syscall (B16). A capability the SURFACE names ! have a test that EXERCISES it, or the surface ! decline it. Corollary for docs: an ABSENT mitigation is ⊥ a hardening property — listing it beside a real one (`forbid(unsafe_code)`) puts a weakness in the strengths column, & marking it out of scope tells a reporter ⊥ to tell you.
V107: **publication is a DISTRIBUTION decision, ⊥ a maturity rung.** SPLIT: ship at whatever rung is TRUE, & let the number say what is ⊥ yet done. `0.7` keeps its OWN meaning, featureset frozen: a promise about SCOPE, ⊥ about audience. PRECONDITION, ⊥ optional: publishing early means the PUBLIC-CLEAN rules bind NOW (V26 provenance · V39's four conditions).
V110: **a rate whose PERIOD outruns its SAMPLE is an EXTRAPOLATION & wears the `~`.** RULE: `age < period` ⇒ the value carries `~`; `age >= period` ⇒ bare. json carries it STRUCTURALLY — `projected_hour`/`projected_day` booleans, ⊥ a tilde in a numeric field (V9). SCOPE: the tilde marks the PROJECTION only. It says NOTHING about the denominator being idle-diluted, which is a distinct defect over the same `age_seconds` (B25).
V111: **the rate's DENOMINATOR is ACTIVE time — every inter-turn gap CAPPED at 300s & summed — ⊥ the wall-clock span.** `IDLE_CAP = 300s` is NAMED here, ⊥ a bare `300` in the source (V3). ZERO active time ⇒ the rates are ABSENT (`-` in the badge, `null` in json), ⊥ floored to a 1s denominator (B26). json keeps BOTH clocks: `age_seconds` is the span, `active_seconds` is what DIVIDES, & V110's marks read the active one.
V112: **an output that EXISTS is ⊥ an output that is CALLABLE — DEFINING a package & PUBLISHING one are two acts, & only the second is what the fleet consumes.** GENERALLY: any output the SPEC promises to a CONSUMER needs a runner proving the CONSUMER's path, ⊥ ours — `nix build` proves it compiles HERE & says nothing about the cost of calling it THERE (V80: our own tree is where this class hides).
V113: **the cache is a SPEEDUP & NEVER a gate, & its ARMING ORDER is load-bearing.** `cachix-action` installs a nix post-build-hook ∴ it pushes what is realised WHILE ARMED & ! precede `nix build`. The push is ARMED by a secret & ! DEGRADE without one — `authToken` empty ⇒ substituter configured, push skipped, job GREEN. ∴ NOTHING in CI may depend on a push having happened: the 9 `nix build` jobs stay the VERDICT & the cache only changes how long they take.
V114: **badge cell 1 is a LEVEL & cells 2-4 are FLOWS; a level colored by an ABSOLUTE threshold is the WRONG INSTRUMENT.** RULE: a level is colored against its CAPACITY, a flow against a rate. `[rate].turn` stays HONORED — a user who declared a line owns it — as the FALLBACK rung, ⊥ the instrument: measured compaction point (V116) > capacity (`--window` · `--model` · the payload's `model.id` · `.context-models`) > `[rate].turn` > no color. The capacity ladder is `headroom`'s, EXTRACTED & SHARED ⊥ copied (B4's two-copies class).
V115: **an ABSENT level renders NO color — a zero window ! paint bright GREEN.** RULE: no window | no capacity | a ZERO window ⇒ the digits print UNCOLORED, exactly as V109 already answers a metric with no threshold. RAMP COROLLARY: hue alone ! carry the signal ∴ the top of the ramp earns a SECOND channel, ⊥ merely a redder red.
V116: **the auto-compact point is MEASURED from the harness's OWN record, ⊥ assumed as a fraction of the window.** "Window minus 5%" is REJECTED as a default. The gauge is an APPROACH indicator, ⊥ a countdown. RULES: read the point per MODEL from observed compactions; use the LOWEST `trigger:"auto"` `preTokens` seen; report `n`; EXCLUDE `trigger:"manual"`. No observation & no `[rate].compact` ⇒ fall to capacity (V114's ladder), ⊥ to an invented fraction (V92).
V117: **the badge's FLOWS measure GROWTH, ⊥ RE-BILLING — the two carry OPPOSITE signs.** GROWTH is Σ of POSITIVE window deltas plus the first turn's window. RULES: a ZERO-window turn is EXCLUDED from every delta (V93's phantom -387,741); a NEGATIVE delta is a compaction | an eviction ∴ DROPPED, ⊥ subtracted — growth is what ENTERED, & what LEFT is V116's business.
V118: **`/bill` is a BILL: ⊥ content, & ⊥ money.** The cell is renamed to the quantity it actually holds, its number UNCHANGED — the fix for a mislabelled measurement is the LABEL, ⊥ the number (V2). What it is ⊥: MONEY. OUTPUT is counted NOWHERE by itok, named here as a KNOWN GAP, ⊥ left to look like zero (V44).
V119: **a published approximation's SAFE DIRECTION follows what it is FOR: a COST overstates, a DEADLINE understates.** `~to compaction` FLOORS: 90 seconds publishes `~1m`, ⊥ `~2m`. REFUSALS (V92): NO red line ⇒ NO estimate; ZERO active time | ZERO growth ⇒ NO estimate; used ≥ the red line ⇒ 0, ⊥ absent. CLOCK: it divides growth per ACTIVE hour (V111) ∴ the answer is in ACTIVE seconds & the json key SAYS so (`compact_in_active_seconds`). The badge's 5th cell appears ONLY when the gauge does.
V120: **a gate's FILE SELECTOR is PART of the gate, & an EMPTY selection is a PASS.** RULE, restated to what is ESTABLISHED (B33): a push-side gate is verified by its own REPORT — the range it names (`Fetching files between …`) & the per-step file counts — ⊥ by reading the config that configures it. The MECHANISM B32 first recorded (`hk run` selects staged files) is RETRACTED: 5 probes refute it & the real cause is still unknown. GENERALLY: a step count is a claim about the DEFINITION; only a RUN's own report is a claim about what executed, & the two diverge silently (V113's shape, on the runner ⊥ the cache).
V121: **a threshold that differs per MODEL is KEYED by model, ⊥ by hope.** TWO forms: `compact = N` applies to EVERY model & fits a repo pinned to one; `[rate.compact]` keyed by the payload's `model.id` applies to the models it NAMES. RULE: an unlisted model gets NO opinion — ⊥ a nearest neighbour, ⊥ the first entry, ⊥ a mean — & falls through to the session's OWN observation (V116).
V122: **the precision ladder's tiers agree on DELTAS where they diverge on ABSOLUTES ∴ `--bpe` is licensed for COMPARISON, ⊥ for a count.** "Which of these two texts costs less" is answerable at the CHEAP rung, offline & with no fleet, while "how much will this cost" is ⊥ — V4's ladder stands. SCOPE, stated ∵ it is the limit: gpt-oss is OpenAI-family ∴ this is CONFIRMATION inside one vocabulary lineage, ⊥ independence; `devstral-small-2` (Mistral) returned nothing at exit 0 & is UNMEASURED; no Claude tokenizer is public (§C). Every language figure here carries that caveat.
V123: **a RECURRING cost needs a RECURRING runner; a ceiling that can be RAISED is ⊥ one.** The debt becomes DATA — raises since the last measured reduction, per path — & a traveling guard (V31) caps it at what is ALREADY OWED ∴ the next raise FAILS until a reduction resets the count. RULES: a raise increments; a REDUCTION (the file's own tokens fell against the base) resets to 0; the cap only ever comes DOWN, as `.coverage` & `.context-limits` already do. DEGRADATION, ⊥ a silent skip: with no resolvable base the guard still enforces the CAP.

V124: **a linter that reads a FILE is ⊥ an auditor that reads what the file can REACH.** `actionlint` type-checks the workflow & knows NOTHING about token scope. `zizmor` audits scope, credential persistence, injection of attacker-controlled context & unpinned `uses:` — & does NO syntax checking at all. ∴ neither SUBSTITUTES for the other. GENERALLY: two tools whose findings never overlap are ⊥ redundant.

V125: **run the STRICTER setting & write down what you decline; an exemption with no EXIT is a rule nobody revisits.** `zizmor` runs at the `pedantic` persona as THE setting rather than the default `regular`. ∴ the price of the stricter setting is a LEDGER — `.github/zizmor.yml` — & each entry carries (a) the finding is REAL, (b) WHY it is declined, (c) the CONDITION that retires it. VERIFIED line-scoped, ⊥ rule-wide: a THIRD anonymous job in the same file is still reported ∴ the entry suppresses an INSTANCE & the audit stays live. GENERALLY: a suppression is a CLAIM like any other (V17) & decays like one; the exit condition is its runner.
V492: **a workspace helper duplicates the root deny list to stay detachable.** Cargo lint settings do not cascade into an extracted member, so `dev/` carries the same deny list locally; `publish=false` and release=false keep the helper out of consumers and releases.
V126: **every rung below `1.0` on V70's ladder is DECLARED as a milestone `ships` version.** The release target is the LOWEST declared `ships` above the newest tag, read by `mth tasks --format json`; a rung stated only in V70's prose is invisible to it. `0.4` = M4, `0.6` = M5-M7. `tests/spec_compact.rs` fails when one of those milestones does not ship its rung (B52).

## §T TASKS

| id | scope | tasks | done-when |
|----|-------|-------|-----------|
| M1 | offline core — estimate + report | T1-T4, T12 | `itok estimate`/`itok e` green on a real tree, json stable, `--budget` gates |
| M2 | full ladder + gate + extract | T5, T7-T11, T13-T24, T69, T78-T80, T85, T88 | `--bpe`/`--ollama`/`diff`/`check`/`doctor`/`log`/`fit` done, subtree-split rehearsed |
| M3 | publish — crates.io-ready, public CI | T25-T29, T52, T53, T107 | `cargo publish --dry-run` clean, public CI green, no origin-repo ref shipped, docs regenerate, `itok` installs |
| M4 | runtime introspection — read-only ledger (V41, V42) — ships as `0.4.0` | T30-T38, T49, T72-T77, T86, T87 | `itok trace`/`itok top` green on itok's OWN sessions, accounted-vs-unaccounted stated, calibration factor + `n` reported, zero interception |
| M5 | reduction — the standalone pipe filter — ships as `0.6.0` | T39-T41 | `cmd \| itok cap 10k` useful w/ no agent & no hook, every applied rung named in the footer, cut is resumable & deterministic |
| M6 | enforcement — policy · guard · fuse — ships as `0.6.0` | T43-T46 | hook adapter decides from `.context-policy`, fuse graduated + always overridable, every trip/cap/override lands in the ledger |
| M9 | public exposure — ships as `0.3.0-rc.1` | T59 | repo public, `0.3.0-rc.1` published & installed from crates.io, then `0.3.0`; badges resolve |
| M10 | CI hardening — ships as `0.8.0` | T60 | matrix (linux + macos-arm) green over a streak, release automation, MSRV axis |
| M11 | closure — ships as `1.0.0` | T61 | public feedback folded; CLI surface + json contract frozen |
| M8 | local guardrails — ONE gate definition, run by hk | T50, T51, T54-T58, T62-T68, T70, T71, T90-T93, T98, T108, T110-T111 | `hk.pkl` is the only place an op is written; pre-commit/pre-push/CI all reach it; the suite is green run PARALLEL |
| M12 | correctness sweep -- one rule per PATH (B11) | T81-T84, T89, T105 | every rule carried to every sibling path; a gated flag names its feature; the fleet answers in parallel |
| M13 | live awareness — throughput badge | T94-T97, T100-T104, T106 | `itok rate` returns a pre-formatted string a statusline hook can display; `itok.toml` carries color thresholds; cell 1 reads as a FILL GAUGE against the MEASURED compaction point ∴ the badge names the first compaction before it lands |
| M14 | the fleet can CALL it -- a consumable package, ⊥ a dev shim | T99, T109, T112 | `nix build .#default` yields an `itok` binary, CI pushes it to the cache both repos already read, & a consumer flake pinning the `v0.3.2` tag (T112, flake declares `x86_64-darwin`) gates on `itok check` without building itok from source |
| M7 | runtime CI — replay & regression — ships as `0.6.0` | T47, T48 | a recorded ledger replays deterministically offline ∴ policy A/B w/o an agent; a run over session budget fails CI |

T1|x|A|V13
T2|x|A|V4,V8
T3|x|A|V9
T4|x|A|V6
T5|x|A|V4,V12
T7|x|A|V11
T8|x|A|V7,V2,V32,V33
T9|x|A|V5,V10
T10|x|A|V14
T11|x|A|V13,V27,V37
T12|x|A|V16,V5
T13|x|A|V17,V18
T14|x|A|V18,V11
T15|x|A|V19,V32,V33
T16|x|A|V20
T17|x|A|V22,V23
T18|x|A|V24,V25
T19|x|A|V28,V29
T20|x|A|V28,V62
T21|x|A|V27,V69
T22|x|A|V33
T23|x|A|V32,V33
T24|x|A|V38,V22,V23
T25|x|A|V39,V13
T26|x|A|V26,V39
T27|x|A|V39,V31,V38
T28|x|A|V39,V40,V15
T29|x|A|V40,V6,V9
T30|x|A|V43,V45,V76
T30a|x|A|V77,V43
T30b|x|A|V43,V45,V76,V79
T30c|x|A|V78,V44
T31|x|A|V46,V9,V59
T32|x|A|V46,V59
T33|x|A|V44,V3
T34|x|A|V47
T35|x|fan-out rollup: ledger keyed by session, sidechain/subagent sessions rolled to parent, SUM reported|V60
T36|x|A|V48,V4,V102
T37|x|A|V42,V15
T38|x|A|V61,V11,V47,V3,V44
T39|x|A|V49,V51
T40|x|A|V50
T41|x|A|V51,V5
T43|x|A|V52,V53,V57,V18,V88,V105
T44|.|fuse state machine: occupancy tiers observe→warn→cap→deny (deny NAMES a cheaper alternative) + sliding-window RATE fuse + sticky hysteresis + override hatch|V54
T45|.|pins honored absolutely — above every tier & above a tripped fuse|V56
T46|.|fuse telemetry: trip · cap · override are ledger events; `top` reports override-rate as the policy-quality signal|V55
T47|.|ledger REPLAY: recorded events × a policy, offline & deterministic ⇒ policy A/B with no agent & no network|V53,V5
T48|.|session-cost regression gate: a recorded run over its input-token budget fails CI (the `--budget` shape, on a session)|V53,V16
T49|x|A|V84,V15,V26
T50|x|A|V62,V15,V39
T51|x|A|V28,V29,V31
T52|x|A|V39,V13
T53|x|A|V62,V39
T54|x|A|V64,V66,V67
T55|x|A|V64,V65
T56|x|A|V68,V38
T57|x|A|V69,V28
T58|x|A|V62,V23
T59|x|A|V70,V39,V64,V17,V84
T60|x|A|V70,V39,V64,V75,V84,V10
T61|.|closure: fold public feedback, freeze the CLI surface & the json contract, `1.0.0`|V70,V9
T62|x|A|V71,V65
T63|x|A|V72,V73
T64|x|A|V71,V74
T65|x|A|V62
T66|x|A|V75,V64
T67|x|A|V72
T68|x|A|V45,V71
T69|x|A|V88,V11
T70|x|A|V84,V73,V80
T71|x|A|V89
T72|x|A|V91,V92,V93
T73|x|A|V94,V95,V47
T74|x|A|V96,V3
T75|x|A|V98,V94,V59
T76|x|A|V99,V100,V17
T77|x|A|V99,V97,V71
T78|x|A|V101,V24,V25
T79|x|A|V101,V3,V22
T80|x|A|V6,V22,V71
T81|x|A|V6,V64
T82|x|A|V44
T83|x|A|V47,V8
T84|x|A|V71,V23,V40
T85|x|A|V6,V24
T86|x|A|V91,V93,V59
T87|x|A|V102,V48,V44
T88|.|`partition`: pack a fileset into N bins under `--window`, coupling graph read from STDIN (⊥ derived here — V24's compose-don't-scan), cut-set REPORTED loudly (V81); synthetic fixtures w/ KNOWN size+coupling ∵ real code gives no ground truth. Reopens V20's DECLINED `pack` scope (⊥ V21's knapsack trigger — a different problem): itok itself needs ~3 bins at a realistic 48k budget, & fan-out is one of only 2 cheap levers|V20,V60,V97
T89|x|A|V89,V5,V23,V24
T90|x|A|V13,V31,V74,V79
T91|x|A|V14,V69,V79
T92|x|A|V14,V31,V64,V69,V39
T93|x|A|V64,V83
T94|x|A|V108,V109,V5,V59,V9,V3,V46
T95|x|A|V52,V104,V96,V64
T96|x|A|V110,V3,V9,V108,V109
T97|x|A|V111,V110,V5
T98|x|A|V13,V79,V59,V64
T99|x|A|V4,V13,V62,V105,V112,V113
T100|x|A|V114,V115,V109,V108
T101|x|A|V116,V114,V69,V9
T102|x|A|V98,V100,V116,V3
T103|x|A|V117,V118,V9,V110,V111,V39
T104|x|A|V119,V116,V117,V93,V92,V9,V3
T105|x|A|V106,V31,V80,V13
T106|x|A|V121,V116,V115,V109,V9
T107|x|`docs.rs` splits `blurb` (ONE line, what `--help` prints) from `reference` (the paragraph `docs`/README print), & CUTS the reference where it recites §V ∵ the invariant already has a home (V64). MEASURED: `--help` is 2,570 itok & `rate`'s blurb alone is 3,977 chars (~39%), so entry costs ~2.5k tokens; the struct and module docs falsely promise a terse one-line blurb. Target ~600. REJECTED, both with measurements: extracting to `docs/commands/*.md` + `include_str!` measured no shrink, adds 14 `must-package` files (B17), and repeats B8; a second language is cheaper only for prose, while identifiers cost the same and no runner can check a translation against the binary (V122, V2).|V122,V64,V71,V40,V9
T108|x|A|V123,V31,V69,V42
T109|x|A|V64,V8,V57

T110|x|A|V13,V27,V31,V64,V492
T111|x|A|V17,V31,V64,V72
T112|.|release `0.3.2`: tag the commit whose flake declares `x86_64-darwin`, so a consumer pinning a tag stops building itok from source on an Intel Mac (M14's done-when). PATCH ∵ `cargo semver-checks` vs `v0.3.1` = no semver update required & `0.4`'s rung is still open (`T35`) ∴ the fix band (V70); `main` carried an untagged `0.8.0` that skips three open rungs, & this walks it back before crates.io makes it permanent. Bump + CHANGELOG in the PR; publish = owner: the tail from `main` per `release.toml` (`hook` first)|V70,V112,V64

## §B BUGS

id|date|cause|fix
B1|2026-07-24|A|A
B2|2026-07-24|A|A
B3|2026-07-24|A|A
B4|2026-07-25|A|A
B5|2026-07-25|A|A
B6|2026-07-25|A|A
B7|2026-07-26|A|A
B8|2026-07-26|A|V87
B9|2026-07-26|A|A
B10|2026-07-26|A|A
B11|2026-07-26|A|A
B12|2026-07-26|A|V82
B13|2026-07-28|A|V35,V58
B14|2026-07-28|A|A
B15|2026-07-28|A|A
B16|2026-08-03|A|A
B17|2026-08-09|A|A
B18|2026-08-09|A|A
B19|2026-08-09|A|A
B20|2026-08-09|A|A
B21|2026-08-09|A|V85
B22|2026-08-11|A|A
B23|2026-08-14|A|A
B24|2026-08-16|A|A
B25|2026-08-18|A|A
B26|2026-08-22|A|A
B27|2026-08-22|A|A
B28|2026-08-30|A|A
B29|2026-09-05|A|A
B30|2026-09-05|A|A
B31|2026-09-05|A|A
B32|2026-09-05|A|V120
B33|2026-09-05|A|V120
B34|2026-09-05|A|A
B35|2026-09-05|A|A
B36|2026-09-05|A|A
B37|2026-09-05|A|A
B38|2026-09-07|A|A
B39|2026-09-07|A|A
B40|2026-09-09|A|V124,V125
B41|2026-09-09|A|A
B42|2026-09-28|A|A
B43|2026-10-19|A|A
B44|2026-10-19|A|A
B45|2026-10-24|A|A
B46|2026-10-26|A|A
B47|2026-10-29|A|A
B48|2026-11-14|A|A
B49|2026-11-17|A|A
B50|2026-12-23|A|A
B51|2026-12-24|the ceiling ratchet (V123) hit its cap with nothing that reduced the spec on a schedule ∴ the next task that had to add a row could not land (#112 failed three times, each attempt raised the ceiling)|`mth archive` moved finished §T and §B rows to SPEC-ARCHIVE.md, ceiling lowered 52000 -> 36000, count reset 8 -> 0\|V123
B52|2026-12-26|a rung stated only in V70's prose is invisible to the release target: M4 (`0.4`) & M5-M7 (`0.6`) declared no `ships`, so the lowest DECLARED rung above `v0.3.2` was M10's `0.8.0` while lower rungs stayed open; the loop opened `release: 0.8.0` five times (#56, #89, #104, #107, #108)|M4 declares `0.4.0`, M5-M7 `0.6.0`; test reads `mth tasks --format json`\|V126,V70
