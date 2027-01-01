# yog — Agent Operating Guide

You are working in **yog**, a single published binary crate: the **server** of
the four-component split — the holder of a world of `litany` loops over `balls`
tasks, with no interface and no local execution. A bare `yog` boots the server
and parks; every read and every act crosses the §8.5 control boundary, and the
desktop window is the `lernie` seat crate's (REMOTE §12). Two authorities
govern your work and they do not overlap:

- **`docs/DESIGN.md` is the architecture authority** — what yog *is*, its
  invariants, module map (§12), and the world substrate it composes (§16). When
  code and DESIGN disagree, one of them is a bug; never invent a third answer.
  Do not implement a deviation silently — fix the doc (see the global AGENTS.md
  guidance: "Nothing is set in stone").
- **This file is the code-style authority** — the machine-enforced rules below
  and the repo discipline that surrounds them.

yog composes a **nested world** (DESIGN §16): it overrides `LITANY_HOME` and
`XDG_STATE_HOME` under `$XDG_DATA_HOME/yog/world` and hands that env to every
child it spawns, so yog's `bl`/`litany` substrate never collides with the
user's ambient tools (brazen's config/credentials/cache resolve **per
workspace** since the blast-radius ruling — nothing brazen-shaped
stays ambient, §16.2). If you touch spawn paths, env folds (`src/xdg`), or
`src/world/*`, read §16 first — the nesting is the point.

---

## Code-style rules (Rust Bootstrap v3, adapted to yog)

The house standard is **contained Rust**: complexity lives in function bodies
(local, compiler-caught), not in type signatures (viral). Prefer
clones / `Arc` / `Box<dyn Trait>` / enums over borrow-based APIs — the perf given
up was never why we chose Rust. The rules are flat-numbered so they are
mechanical to follow; most are machine-enforced by a pinned ast-grep rule
(`rules/*.yml`), the clippy manifest (`Cargo.toml [lints]`), or `cargo-deny`.
**Where yog deviates from the standard, the deviation and its reason are
recorded verbatim in the rule — read it before assuming a rule is absolute.**

1. **No named lifetimes.** `'a`/`'ctx`/… on a signature, struct, or impl leaks
   internal storage into the interface. Borrow on the way IN (elided), hand back
   OWNED on the way OUT. `'static` and `'_` are fine (they name nothing).
   Enforced: `rules/no-named-lifetimes.yml`.

2. **A `pub fn` returns an owned, concrete type** — never `&T`/`&mut T`/`&[T]`
   nor an opaque `impl Trait` (edition-2024 implicit capture makes `impl Trait`
   smuggle borrows invisibly). Return `String`/`Vec<T>`/a named struct, or an
   index the caller resolves. If the accessor is internal, demote to
   `pub(crate)` rather than clone-to-own. Enforced:
   `rules/no-pub-borrow-return.yml`.

3. **`unsafe` is confined, not forbidden. yog ADAPTATION:** the standard's
   `unsafe_code = "forbid"` is replaced by an ast-grep *location* rule pinning
   every `unsafe` to `src/cli_outbound/sys.rs`. **Four raw process effects live
   there**, all irreducible and none wrapped safely by std: the SIGTERM in
   `Stream`'s drop; `set_env` — the process-env fold a §16.7 substrate arm
   stands in, because the linked balls/litany read `getenv` themselves and spawn
   children that do too, so no injected `Env` can reach them (DESIGN §16.2's
   value-and-place ruling, bl-81c9); `term_disposition`, the `SIGTERM`
   **catch** both server faces install (DESIGN §8.5, bl-269a) — under the
   default disposition the process dies where it stands, so no `Drop` runs and
   the first of the four is never posted; and `ignore_sigpipe`, the disposition
   `crate::git_env::exec` puts back when an `exec` RETURNS — `CommandExt::exec`
   does not fork, so std reset `SIGPIPE` to `SIG_DFL` in THIS process on the way
   to an `execvp` that then failed, and every later write down a closed pipe is
   a death instead of an error (bl-3792). The soundness argument for the first
   three is the file's: every caller is at the process edge, single-threaded,
   above clap, and the handler's whole body is one
   async-signal-safe atomic store. `ignore_sigpipe` needs no such caller — it
   restores a statically known constant, and an ignored signal is the one
   disposition with no handler any thread could re-enter.
   `forbid` is unoverridable and reaches test code, and a `nix`/`rustix`
   dependency or a crate split for ~10 lines of FFI is worse than a confinement
   rule. **The rule's `ignores` list is the one location authority** — add a
   site to `sys.rs` rather than widening it. Enforced:
   `rules/unsafe-outside-sys.yml`.

4. **No panic paths outside tests.** `unwrap`/`expect`/`panic!`/`todo!`/
   `unimplemented!`/`dbg!` and unchecked `indexing_slicing`/`string_slice` are
   `deny` in the manifest; `assert!`/`assert_eq!`/`assert_ne!` **and their
   `debug_` variants** are banned in prod (a `panic!` in disguise) — the
   ast-grep rule matches all six macros, so `debug_assert!` is not an escape
   hatch. **yog ships tight** (operator ruling 2026-08-23): the strong case for
   `debug_assert!` is guarding an `unsafe` precondition, yog's `unsafe` is
   confined to one file at the process edge (rule 3), and under the 100%
   coverage floor an invariant it would check is test-reachable anyway — where
   it dies as an unstructured panic instead of a named assertion. Locks use
   `unwrap_or_else(PoisonError::into_inner)`; fallible reads use `.get()`/`?`.
   Tests get carve-outs via `clippy.toml` (`allow-*-in-tests`) and
   `rules/no-assert-outside-tests.yml`.

5. **No `#[allow]` in prod.** An inline `#[allow]`, a `#![allow]`, or a
   `#[cfg_attr(…, allow(…))]` hides a warning where it fires. Policy lives in
   the manifest (`Cargo.toml [lints]`) where it is reviewable and justified in
   one place — **that manifest is the only home for a suppression.** Test code
   may relax a lint. Enforced: `rules/no-lint-suppression.yml`.

6. **Dependencies are pre-approved + `cargo-deny`. yog ADAPTATION (amended
   §16.7 W10):** the standard's "rustls-only, no openssl" is now yog's rule
   **verbatim**. The former adaptation — "no TLS surface at all", justified by
   yog being a native GL desktop app with no network — died twice over: first
   when the
   batteries-included wave embedded `brazen`, the LLM network adapter: yog's
   own process now makes the HTTPS calls, so `ureq`/`rustls`/`ring`/
   `webpki-roots` are load-bearing, not incidental; and again when bl-7942 took
   the GL stack out entirely, leaving a server whose network surface is the
   whole point. **`rustls` is a DIRECT
   dependency since bl-b6fa** — approved by operator ruling 2026-08-13 for
   REMOTE §9.5's wire, and cheap because it was already in the graph behind
   `ureq`: the lockfile gained one line, no crate, no license and no advisory.
   Two conditions came with it. The first was **lifted on 2026-12-03 by
   operator ruling (bl-75ca)**: it read "`default-features = false` with
   `ring`, because rustls' defaults select `aws-lc-rs`, whose `aws-lc-sys`
   builds C", and `deny.toml` banned that sys crate to hold it. It fell to
   **post-quantum key exchange**: rustls' `ring` provider has no post-quantum
   group in any version, and `aws-lc-rs` has the hybrid `X25519MLKEM768`
   (X25519 and ML-KEM-768 together). So the wire's provider is now `aws-lc-rs`
   with rustls' `prefer-post-quantum` feature — both ends offer and prefer the
   hybrid group and still land with a peer that only has X25519
   (`src/wire/tls/tests/kx.rs`) — and a C compiler at build time is the
   accepted price. `aws-lc-sys` compiles its own vendored source into the
   binary, so nothing is linked from the system and the single static binary
   survives; that is the difference from the two crates still banned below.
   Certificates are ML-DSA-87 (REMOTE §15.5), the one algorithm that provider verifies.
   The second
   condition stands: **no `tokio` and no `rcgen`**: the
   listener is synchronous `std::net` (rule 8 stays vacuous — do not add tokio
   to satisfy it), and certificates are minted by shelling to `openssl`
   (`src/wire/provision.rs`, the one recipe) rather than by a library yog
   links. **Since bl-ae05 the server's own boot performs that mint** when a box
   has none, which is not an in-channel bootstrap and does not lift REMOTE
   §1.4: the act is the operator's tooling, run on the operator's box, before
   anything is dialled. `yog wire-certs` is the same recipe reached by a verb.
   **`ring` is a DIRECT dependency** on the same argument as rustls: the
   offer's code and confirmation word (REMOTE §15.1) want the system random
   source and SHA-256, both of which `ring` — then in the graph behind `ureq`,
   and the wire's own provider until bl-75ca — already shipped, so the manifest
   held a line and the lockfile a dependency edge: no crate, no license and
   no advisory. **Since brazen 0.0.26 (bl-8cf2) nothing else pulls it**: the
   adapter's HTTPS moved to `aws-lc-rs` for the same post-quantum reason, so
   yog's own line is what keeps the `ring` crate in the build, and rustls'
   `ring` provider feature is off everywhere.
   `deny.toml` still bans
   `openssl-sys` AND `native-tls`, which was always the standard's point — a
   system library linked at build time and a non-portable system bridge,
   either of which breaks the single-binary musl/macOS/Windows story rustls
   keeps. The license allow-list
   is exhaustive over the committed `Cargo.lock`; transitive advisories may be
   ignored only with a reason recorded beside the entry, and **`deny.toml` is
   the authority for which ones and why — no advisory, count or rationale is
   restated here**, an entry that stops matching being a warning telling you to
   drop it. **Zero new dependencies without explicit user approval.**
   Sources are **registry-only, with no exception in force**: since bl-89a4
   all three embedded substrate crates (`balls`, `brazen`, `litany`) are plain
   crates.io pins — **`Cargo.toml` is the pin authority and no version is
   restated here**, the restatement having gone stale once already —
   `deny.toml` has no `allow-git` list, and `make publish` works. The phase-2
   ruling (DESIGN §16.7) still permits ONE interim exception — an embedded
   substrate crate pinned `version = "=x.y.z"` **plus** an exact `git`/`rev`
   while an upstream publish is in flight — but taking it re-blocks
   `make publish` (crates.io refuses git deps) and re-exposes yog to a
   rewritten upstream history orphaning the rev, so it is a last resort with a
   named exit. It has been taken exactly once and spent: bl-fd24 rode litany's
   unpublished bl-ddaa injection-seam amendment on a `rev`, and bl-f91a exited
   at litany 0.0.4 — the shape is the exit, not the exception. The pin must
   always be exact and lockfile-fixed; a `path` dependency is never lawful.

7. **`Mutex`/`RwLock` only in `src/state.rs`; no `Rc`/`RefCell` anywhere. yog
   ADAPTATION:** the lock chokepoint (`state.rs`) has one sanctioned
   carve-out — `test_support`'s test-double interior mutability (a `FakeFs`'
   path→bytes map, a fake clock's shared instant; the `SPAWN_LOCK` this list
   used to name was measured out by bl-fd28, below, and `ENV_LOCK` is already
   gone from the tree). Every production lock — the presence map, the
   invocation mailbox, the watch hub's two singletons and the macOS probe
   cache included — is an alias or singleton in `state.rs`. Four of those were
   once carve-outs, on the claim that folding them in drew "llvm-cov phantom"
   uncovered regions onto `state.rs`; the measurement was tarpaulin's ptrace
   engine (the only one that ran until bl-d147), and under llvm the folds
   cover at 100 % (bl-0769). `Rc`/`RefCell` are banned everywhere, tests
   included (bare `Cell` counters are fine). Enforced:
   `rules/locks-outside-state.yml`, `rules/no-rc-refcell.yml`.

8. **Async is tokio-only, `#[async_trait]` mandatory. yog ADAPTATION:** yog runs
   **no async and no tokio today** — it is a synchronous derivation worker over
   subprocess spawns, with a synchronous `std::net` listener beside it. This rule is installed but **vacuous**; honor it if async
   is ever introduced, do not add tokio to satisfy a rule that currently matches
   nothing.

9. **No trait bounds on a `pub` item** — no `pub struct S<C: Clock>`,
   `pub fn f<T: Into<String>>`, nor a bounded `where`. A bound on the public
   surface forces monomorphization onto every consumer. Dissolve with a trait
   object or a concrete param; demote an internal bounded helper to
   `pub(crate)`. An *unbounded* `pub fn f<T>(x: T)` is fine. **yog ADAPTATION:**
   the shared time source is `Arc<dyn Clock>`, not `Box<dyn Clock>` — the caller
   that injects it (a test advancing a `FakeClock`, `main.rs` handing over a
   `SystemClock`) keeps a handle while the §7.2 sweep schedule holds its own, so
   it must be shared, not owned. Enforced: `rules/no-pub-generic-bounds.yml`.

10. **`thiserror` in libs, `anyhow` in the app. yog ADAPTATION:** `thiserror` is
    in place for the error enums; **`anyhow` is NOT a dependency** — `main.rs` is
    a thin entry with no error-plumbing layer that would justify it. Do not add
    anyhow.

11. **One crate per module boundary. yog ADAPTATION:** yog is a **single
    published binary crate**, not a workspace. The module tree plus the 300-line
    cap (below) already contain complexity; a crates split buys nothing here and
    would fight the 100% coverage floor. No `[workspace]`.

**What "pub" means for rules 2 and 9:** the `pub` surface is the *real* library
surface consumed by the `tests/` integration crate and `src/main.rs`. Anything
internal is `pub(crate)` — the ast-grep rules scan only bare `pub`, so an honest
demotion removes an internal API from the boundary's obligations. Reach for
`pub(crate)` before cloning-to-own or de-generifying a purely internal type.

---

## Repo discipline

- **Task tracking is `bl` (balls).** Run `bl skill` before using it. Session
  start is `bl prime --as YOUR_IDENTITY`, then `bl list`.
- **Claim → work → close, in the worktree.** `bl claim <id> --as ID` prints a
  `work/<id>` worktree; **every edit goes there**, never on `main`. `bl close
  <id> --as ID` folds `main` in, runs the pre-commit gate, squash-delivers, and
  tears the worktree down. Always pass `--as ID` — never let the model invent a
  name. A stray edit on `main` is invisible to the squash and is left behind.
- **`main` is the only durable line, and the remote says so.** Four kinds of ref
  may exist on `origin`, each with an owner; anything else is a defect, and
  which one it is should be answerable from this list alone (bl-7066).
  - `main` — the trunk. **Work lands ONLY by `bl close` squashing a claim
    worktree onto it.** A pushed branch is never how work lands.
  - `balls/tasks` — the task store: structural, owned by `bl`, not a line of
    development. It publishes with the source (see "What may never enter a ball
    body").
  - `release-plz-*` and `speculation/**` — machine-owned and machine-deleted.
    release-plz pushes a new timestamped branch on every refresh;
    `scripts/speculate-gate` pushes one candidate per build and deletes it in a
    trap, on every path a signal can reach. Leave both alone.
  - **anything else is a PROBE, and the agent that pushed it deletes it.** The
    only reason to push a branch at all is to buy a **runner verdict**, and some
    defects exist only on a runner (bl-e492: 1969/1969 locally, five failures on
    CI). That is legitimate; leaving it is not. Read the verdict, land through
    `bl close`, then delete the branch and close its PR in the same breath.

  **The machine collects what you forget, but do not lean on it.**
  `prune-stale-branches` (release-plz.yml) runs after every push to `main` and
  deletes every branch with no open PR, excepting `main`, `balls/tasks` and
  `speculation/**`. That test is exact rather than a heuristic: `ci.yml`
  triggers on `push: branches: [main]` and on `pull_request`, never on a push to
  another branch, so a probe without a PR is getting no verdict and is therefore
  not a live probe. It cannot save you from a SIGKILL'd `speculate-gate`, which
  is the one leak nothing collects.

  **A probe is not free, and deleting it does not make it free.** GitHub keeps
  `refs/pull/<n>/head` forever: the public repo still serves the head refs of
  two branches that no longer exist anywhere. Whatever you push is a permanent
  public artifact of that tree even after the branch is gone — so push a probe
  when you need a verdict, and not to "save work somewhere".
- **Every child process is spawned through `git_env::command`.** `git` exports
  `GIT_DIR`/`GIT_INDEX_FILE` into every process it starts, and those OUTRANK
  `-C <repo>` and `current_dir` — so a child that inherits them forks its *own*
  `git` against the hook's repo. bl-0dff closed that for yog's direct `git`
  forks; bl-916a moved the scrub to the **spawn boundary**, where one
  `env_remove` clears the whole descendant process tree (`bl`, `litany`, `bz`,
  an `$EDITOR` shim, the suite's fake substrate scripts). A bare `Command::new`
  outside `src/git_env.rs` is an error — `rules/no-bare-command.yml`. **So is a
  bare fork** (bl-6397): `git_env::{spawn, output, status}` is the crate's one
  `spawn`/`output`/`status` on a `Command` — `rules/no-bare-fork.yml`. Building
  every child here and letting each caller fork it left a second per-call
  contract open: one place to reason about what a child inherits beats a promise
  at forty call sites.
  **`git commit` inside a `work/<id>` worktree is safe again:** the hook runs
  the suite, and the suite no longer writes to the outer repo (regression:
  `tests/git_env_scrub.rs`; verified by running the whole suite with
  `GIT_DIR`/`GIT_INDEX_FILE` pointed at a decoy repo, which stays untouched).
  Two residuals, both narrow: `make rules-audit` scans `src` only, so a bare
  `Command::new` added under `tests/` is on you; and a test binary that drives
  the embedded substrate **in-process** (`multiplex::dispatch`) must scrub its
  own process env from `git_env::INHERITED`, as `tests/multiplex_bl.rs` and
  `tests/multiplex_litany.rs` do — no spawn boundary exists to do it for them.
- **An executable fixture is written by a CHILD, never by the test process**
  (bl-fd28) — `crate::test_support::write_exec` in the lib binary,
  `tests/support/write_exec.rs` in the integration ones, enforced in `src` by
  `rules/no-hand-chmod.yml`. `fs::write` on a fixture script holds a write fd; a
  fork on any other thread copies it into a child that keeps it until its own
  exec, and an exec of the script inside that window is ETXTBSY. This used to be
  guarded from the fork side by a `cfg(test)` spawn lock, and the note here used
  to read *"the victim's own care cannot save it — the fork is the other
  party"*. **Both are retired.** The lock could only ever exclude yog's OWN
  forks, and yog links `balls`/`litany`/`brazen`, which fork `git` without it —
  bl-6bf5 measured 8 ETXTBSY failures from one in-process substrate beat and
  bl-fd28 another 2 from `fan`, whose beats are `pub(crate)` unit tests that
  cannot be moved out to a `tests/*.rs`. Writing the file from `sh -c 'cat >
  "$1" && chmod 755 "$1"'` leaves no descriptor in this process for ANY fork, in
  any crate, to copy — a write-side *relocation*, which the old argument
  (against a write-side *bracket*) does not reach. With that in place the lock
  measured **0/0/0 with it and 0/0/0 without** over 3,360 runs of the bl-6bf5
  filter per side, so `SPAWN_LOCK` and `spawn_guard` are deleted.
- **300-line hard cap on every source file, inline tests included.** Docs and
  config (`.md`/`.toml`/`.yml`/`.json`/lock, `Makefile`, `LICENSE`) are exempt.
  Anything projected ≥200 is pre-split at design time (DESIGN §12), not at the
  cap — 200 is the aspiration the tree was swept to (bl-52f8), 300 the wall. **`make line-cap` is the one definition of the cap and of the exempt
  set**; `make lint` calls it, and nothing restates it.
  It scans the **whole tree**, not the staged diff — the hook once checked only
  the files you happened to touch, which made the cap a sampling rather than an
  invariant (`src/app/balls.rs` rode at 308 lines undetected until an unrelated
  task edited it, bl-12dc). Over the cap? Split along a real seam and add the
  row to DESIGN §12; never shave lines to duck the limit.
- **100% test coverage, `cargo-tarpaulin` pinned 0.35.2.** `tarpaulin.toml`
  holds the config (excludes `src/main.rs`, the process edge, and nothing
  else since bl-7942 took the shell); the hook and CI
  both run `--fail-under 100`. If it can't be tested, it mustn't be built.
- **The clippy pedantic allow-list lives ONLY in the manifest.** `Cargo.toml
  [lints.clippy]` runs `pedantic = deny` with a justified allow-list (currently
  13 entries in three tiers: the bootstrap five, six empirically-warranted for
  this tree, and two site-specific false positives). Each entry carries a
  one-line justification. Never inline a suppression to dodge it (rule 5) — add
  a justified manifest entry via review instead.
- **`docs/DESIGN.md` is the architecture authority.** Amend the doc when reality
  diverges; do not code around a stale doc.
- **Never credit AI or tooling** in commit messages, code, or docs.

---

## The gate

`make check` is the complete gate, and every judge runs exactly it:

    fmt-check → lint (line-cap + beat-audit + deploy-selftest + ingest-selftest + protocol-gate + leak-scan + clippy + ast-grep scan + cargo-deny) → scripts/check-coverage.sh

**This machine does not run it.** The pre-commit hook (`.githooks/pre-commit`,
seated by `make install-hooks`, the mainline refusal) execs `scripts/pre-commit`,
which is `exec bl-gate "$@"`: the gate is `bl-gate` from userconf
(`~/userconf/bin/bl-gate`, ops bl-1f80, `~/ops/remote-builds.md` "Phase 2"),
the one copy every repo on this machine runs. This laptop does not compile in
the gate, and `cargo tarpaulin` / `cargo llvm-cov` are shimmed here and refuse
to run. bl-gate leak-scans locally (`make leak-scan`, ahead of any cache —
bl-167d), exports `BALLS_TOOLCHAIN`, asks `bl-speculate check` for a verified
verdict on the staged tree, and otherwise has the **noodlezoo builder** run
`make check` in a container whose rustc is the `rust-toolchain.toml` pin and
sign one (`bl-remote-gate`, userconf; runbook `~/ops/noodlezoo/docs/builder.md`).
Its exit is the hook's exit: 0 pass, 1 the builder failed the tree (`ssh builder
cat /tank/build/out/<sha>/log`), 75 no verdict (unreachable, a tool missing from
the image, an unverifiable signature) — nothing recorded, commit refused, next
attempt rebuilds. There is no local build path and no bypass: an unreachable
builder is a 75, not a `make check` here. `bl-remote-run <target>` runs any make
target on the builder when you want tests before committing.
`.github/workflows/ci.yml` runs `make ci` on pull requests and `main`; the
GitHub Actions merge-queue builder (`.github/workflows/speculate.yml`, "The
merge queue" below) runs `scripts/check`, the script `make check` is a door
onto. Nobody restates a step the Makefile defines. Hand-run targets (`make
lint`) still work here; they are just not the gate.

- `make lint` — `make line-cap` (sub-second, so it fails first), then
  `make beat-audit` (milliseconds), then `make deploy-selftest`, then
  `make ingest-selftest`, then `make protocol-gate` (milliseconds), then `make leak-scan` (~5s), then
  `cargo clippy --all-targets -- -D warnings` (picks up the manifest
  `[lints]`), then `make rules-audit`, then `cargo deny check bans licenses sources`.
- `make line-cap` — the 300-line cap over every tracked non-exempt file. Prints
  every offender at once, and fails if it enumerates *nothing* (a broken
  pattern must not pass silently — the same two-direction discipline as
  `rules-audit`'s fixtures). The cap is a parameter, so **`make line-cap
  LINE_CAP=199` lists the ≥200 pre-split band** — run that before you extend a
  module, not after. It is deliberately *not* a gate: the band is wide enough
  that a warning over it would be noise, and a gate there is just the cap moved
  to 200. ≥200 is a **design-time projection rule** — it fires on the author
  about to add to a file, not on the file's existing state. **300 is a hard
  wall, not a target: a file should normally be considerably smaller, and one
  resting ON the wall inverts the rule**, firing on whoever touches it next, at
  the moment they are finishing something else, when the cheapest way out is
  exactly the shave the rule forbids (bl-b278). **Ask `make line-cap
  LINE_CAP=n` for today's census; no count is written here.** This paragraph
  used to carry two, and both rotted — one named `transcript/rows.rs` at 266 as
  the tree's one ≥250 file long after bl-2335 had split that file in two, and
  the other asserted that nothing rode the 300 wall while three files sat on
  it. One fact, one home, and the home is the command.
- `make beat-audit` — the three mechanically checkable shapes of an
  **assertion that proves nothing** (bl-70b8, bl-e33a,
  `scripts/beat-audit.sh`). *(a)* Every label
  handed to `pass` is also handed to `fail`: a `gesture … || pass "…"` emits a
  row only when it succeeds, so the one outcome it exists to catch deletes the
  beat from the verdict instead of reddening it, and a ladder counts the rows
  it has rather than the rows it should have had. No allowlist — a one-armed
  beat is never right. *(b)* No `grep -q` whose whole pattern is one
  interpolation: an empty subject makes it `grep -q ""`, true of every stream,
  and it bites hardest when the beat ABOVE it is the thing that failed to
  produce the id. `grep -qx` is exempt structurally, not by allowlist — `-x`
  anchors to a whole line, so an empty pattern matches only an empty line.
  *(c)* No `grep -q` **fed by a pipe** (bl-e33a): `grep -q` exits the instant
  it matches and closes the read end, the writer dies of SIGPIPE mid-write, and
  `set -o pipefail` then takes the pipeline's status from that dead writer — so
  the pipeline reports failure **exactly when the pattern matched**
  (`PIPESTATUS` reads `141 0`). Read the subject from a herestring instead:
  `grep -q PAT <<<"$subject"` has no second process to die. The ban is on the
  shape and not on the option, because a sourced file cannot see whether its
  caller set `pipefail`. **Shape (c) alone is read over every tracked bash
  script in the repo, not just `scripts/drive/`** — it flaked the leak
  self-test into calling a live rule dead, and at `leak-scan.sh`'s `scan_paths`
  (`… && report`) it would have dropped a real finding in silence, so it is the
  one shape that can make the *gate* lie rather than merely mis-score a beat.
  Scope is where `pipefail` exists, which is bash: a `#!` naming another
  interpreter is skipped (`scripts/deploy/` is POSIX `/bin/sh` on purpose),
  while a file with **no** `#!` is a sourced bash fragment and is in scope. The
  pattern is written `[|]` so the check cannot flag its own text, the same
  idiom `leak-rules.sh` uses for `Fil[e]`.
  Two-direction, like `leak-scan`: the harness must be clean AND the script's
  own fixture must still fire, so an edited pattern that matches nothing cannot
  pass as green forever — and enumerating **zero** scripts fails outright, the
  same discipline `make line-cap` carries. A further shape of this family is
  structural and lives in the harness itself — `one_name_one_definition`
  (`harness.sh`),
  which refuses a duplicate top-level beat name outright, because bash's flat
  sourced namespace lets a later definition silently delete an earlier stage
  and a beat that never runs writes no row at all (bl-0e44).
- `make protocol-gate` — the **release-ordering** gate's logic, both directions
  (bl-bca2). **Since bl-e598 `PROTOCOL` is a MAJOR and moves only on a
  breaking change** (REMOTE §3.2): an addition is an edition `make corpus`
  stamps, so this gate now fires rarely and on a design ball. Its mechanism is
  unchanged. yog is the only component that mints the wire protocol version;
  the seat (`lernie`), the foot (`thrall`) and the phone (`yog-android`) each
  **vendor** a copy of the constant, and the wire is fail-closed on a mismatch
  with no negotiation (REMOTE §3). So a release that raised `PROTOCOL` used to
  publish a suite that could not compose until three other repositories caught
  up — measured on a clean box on 2026-09-06 as server 15, foot 14, seat 13,
  with **no combination on crates.io that composed**, after the same defect had
  been filed and correctly closed eight times across two repositories. The
  ruling is an ordering rule and not a protocol change: **a yog release that
  raises PROTOCOL does not auto-merge until the consumers' mains carry it**; a
  release that moves no wire version is unaffected. The decision lives in
  `scripts/protocol-gate.sh` — pure logic, no network — because the workflow
  that spends it (`.github/workflows/release-automerge.yml`) cannot run
  locally, and that script also holds the ONE roster of which repositories are
  consumers. **The number is read at `PROTOCOL` in the root of every tree, tag
  and main judged** (bl-3e57), and the script names no Rust path: it used to
  name one per repository, and yog moved its own out from under all four gates
  in a module split. Every unreadable input holds rather than merges. This
  target is its self-test: eight verdicts over fabricated trees plus the
  roster's own shape.
- `make leak-scan` — the disclosure gate (bl-fd5a, reworked bl-167d).
  `scripts/leak-rules.sh` is the one definition of what may not be committed:
  private keys, vendor API tokens, credential assignments, routable
  IPv4/IPv6/MAC addresses, **absolute paths under any home root on any
  platform** (`/home/…`, `/Users/…`, `C:\Users\…` — the house synthetic roots
  `/home/u`, `/home/op`, `/home/x` are the only account names that pass),
  email addresses outside the reserved documentation space, dialogue behind a
  speaker label, agent-session artifacts (vendor resource ids, Claude Code
  transcript keys), credential-shaped file paths, and **content no rule can
  read**. `scripts/leak-scan.sh` is the mechanism; findings are truncated to 12
  characters, because a finding must LOCATE a leak, never reprint it into a
  terminal or a CI log.

**Advisories are not in the gate** (ops bl-fb2c; lernie bl-9c29 holds the
full reasoning). A RustSec advisory is a fact about the day, not the tree,
so `make deny` judges bans, licences and sources, and
`.github/workflows/advisories.yml` asks the day's question daily: on a
finding it runs `make mend-advisories`, proves the lockfile move with
`ci.yml` on a branch and fast-forwards `main`; the release follows the push. A
gate failure on `deny` is about the tree, never about the calendar.

**The litany and brazen pins are moved by a workflow, not by a ball**
(bl-38dc). `.github/workflows/ingest.yml` runs `make ingest` hourly:
`scripts/ingest.sh` steps the litany pin to the registry's newest live litany
and the brazen pin to the one THAT litany names (never brazen's own newest —
the lockfile must resolve one brazen), and an empty diff ends the run. A move
is landed exactly as an advisory mend is — `scripts/land-through-gate.sh` is
the one definition both workflows call, and `make ingest-selftest` drives both
scripts under fake tools in `lint` — and the ordinary release follows. **A red
run of `ingest.yml` is the hand's case**: the upstream release needs a change
here, so file a ball that lands the pin move WITH the code it needs; the run
goes green by itself once `main` carries the pins. The `balls` pin is not
ingested: `bl-speculate` on every box must match it (below).

**A red scheduled run tells the owner once per streak** (bl-3102). Every
workflow with a `schedule:` — `ingest.yml`, `advisories.yml`, `store-scan.yml`
— ends with `scripts/alarm.sh red` on failure and `green` on success. The first
red run opens an issue titled `unattended run red: <workflow>` that mentions
the owner (the mention is the mail); later red runs find it open and add
nothing; the next green run closes it. The open issue is the whole state. A
landing refused only because `main` moved while its gate ran is green — the
next run heals it, so it raises no alarm. **A
new scheduled workflow takes the same two steps and `issues: write`.** The
landing itself (`scripts/land-through-gate.sh`) refuses without
`RELEASE_PLZ_TOKEN`: only a push made with it starts CI and the release on
`main`, and nothing can be dispatched in its place.

  **It reads index BLOBS, not the worktree.** `git checkout-index`
  materializes the index into a scratch tree and the scan reads that, so the
  bytes scanned are the bytes committed. The index rather than the diff, for
  the same reason `line-cap` reads it. Until bl-167d the scan enumerated `git
  ls-files` — path NAMES — and grepped the WORKTREE files they pointed at, so a
  leak that was `git add`ed and then overwritten with a clean copy on disk was
  committed unread.

  **Unreadable is rejected, not skipped.** `grep -I` silently passes binary
  files, which is the class most likely to carry a dump (archives, databases,
  PDFs, HAR captures, screenshots, executables). A tracked binary must be a
  regenerable derivation with a byte-for-byte test. **`BINARY_ALLOWED` is now
  empty**: it named the icon PNGs, and the application mark went with the
  window (bl-7942), so this repository tracks no binary at all and every one is
  refused.

  **The scan is never cached.** `bl-gate` (userconf, the hook) runs it BEFORE consulting
  bl-speculate's verdict cache, so no stored verdict — including one imported
  from the remote builder — can let a leak through unread. (A verdict's key
  says which tree and which toolchain, never that this box's rules read it
  just now; the one step that must never be taken on trust is not cacheable.)

  **Two scopes, because they answer different questions (bl-1007).** Bare, it
  scans the whole tracked tree — the right question for a commit hook (the tree
  IS your change) and for CI over a published ref. `--commit REV` scans what
  ONE commit publishes: the blobs it adds or rewrites, read out of that commit,
  plus its MESSAGE. That is the store gate's question, and only it can read a
  `-m` note, which lands in no file at all. A tree scan is wrong for a shared,
  long-lived checkout many agents write: run at every store op it judged every
  agent for every other agent's text, so one polluted ball body refused every
  `bl` op in the checkout — `create` included, so the defect about the wedge
  could not be filed. Prevention is per-author and local; the standing-state
  question stays with `store-scan.yml`, daily, over the whole ref.

  Its regression half is `--self-test` (the harness lives in
  `scripts/leak-selftest.sh`, sourced so it exercises the same functions the
  gate runs), which the target runs first and which is stricter than
  `rules-audit`'s: every rule owns a fixture in
  `scripts/leak-fixtures/` where **every non-comment line** must be flagged
  **by that rule** — so one dead alternative inside a nine-way pattern cannot
  hide behind the eight still working — and must carry `FIXTURE_MARKER`
  (`notreal`), because no regex can tell a real secret from a fabricated one
  and only the value can say so. Plus `clean.txt` / `clean-paths.txt`,
  near-misses that must NOT be flagged. Both directions, because a leak gate
  dies by matching nothing, and a noisy one dies by being bypassed. A fixture
  that does not read as **text** in this locale is reported as an
  infrastructure fault in its own sentence, never as a dead rule (bl-e33a):
  `scan_rule` greps with `-I`, which reports no hits for a file grep judges
  binary and says nothing about why, so without that arm the box's fault and
  the gate's fault arrive as the same sentence.
  `tests/leak_gate.rs` holds the other half: seven tests that drive the real
  scanner over throwaway repositories.

  **There is no allowlist and no per-rule path exemption, and nothing is
  exempt from the tree scan.** There was one — `docs/drive-logs/` was exempt
  from the home-path rule, on the argument that a drive log is evidence of a
  run on a real box and the path *is* the evidence. bl-244f burned those logs
  instead. bl-167d then removed the last two skips: the scanner and its rule
  table are scanned (they stay clean because **no pattern may match its own
  text** — see `leak-rules.sh` on the one that did), and each fixture is
  scanned by every rule EXCEPT the one it is the fixture of, a structural
  exemption keyed to the file's own name rather than an allowlist. **Fix the
  rule, not the coverage.**

  Writing a drive log is still QUALITY.md §3 step 6 — the log now stays where
  it is written, beside its run's evidence under `$DRIVE_ROOT` and outside the
  checkout, and what comes back into the tree is the balls it filed. It stays
  lawful wherever it is quoted because `scripts/drive/logskel.sh` folds `$HOME`
  to `~` in every path it emits, at the one place the text is written.
  Hand-finish a log the same way.

  `.githooks/commit-msg` runs the same scanner over the commit MESSAGE, which
  `pre-commit` never sees. Run `make install-hooks` once to seat it.

  **The scanner scans the tree it is RUN IN, which need not be this repo**
  (bl-1043). It resolves its rule table from its own directory and the tree
  from `git rev-parse` in the working directory, so `cd <any git checkout> &&
  <repo>/scripts/leak-scan.sh` judges that checkout's index by this table. That
  is how the task store is gated below without a second copy of the rules.

  **A second artifact needs a second gate: `make image-scan`** (bl-10f9, under
  DESIGN §10.1). The scan above reads the git INDEX, and an OCI image is built
  from inputs no commit has — the build context as the engine actually receives
  it, the base layers, the package index, and the image CONFIG. The image gate
  reads all three surfaces through **this same rule table**, is a step of `make
  image` rather than a target beside it, and runs both directions (a scratch
  image with a planted secret in a layer, another in an `ENV`, and an
  undeclared binary, all of which must be caught, before the real image is
  scanned). `README.md` §"The image-side disclosure gate" states its mechanism.
  **The build context is the image's `include` list** — `Containerfile` COPYs
  by name and `.containerignore` keeps the rest from being sent at all — so the
  one question the publication checklist asks is now asked once per channel,
  and `make image-scan` is the container half's answer to `cargo package
  --list`. It is **not** part of `make check`: `check` must run on a box with
  no container engine and must not depend on an artifact a build step produced.
- `make rules-audit` — `ast-grep scan src` (must be clean) AND a negative check
  that `ast-grep scan rules/fixtures` *fails* (proving every rule still bites).
  Every rule governs production style. **Three governed the paint layer and
  went with it** (bl-7942): `no-hand-rolled-paint-walk.yml` (`Galley::text()`
  is the string that went IN, so an assertion on it is blind to elision — a
  defect that was fixed three times before it became a rule),
  `no-engine-tree-in-paint.yml` (a `GitTree` reaching a widget) and
  `no-eprintln-in-shell.yml` (a GUI process has no terminal). Each is a rule
  about a face; the seat crate is where a face is. If you are tempted to
  re-add one here, the question to ask first is what in *this* crate it would
  govern.
- `make coverage` — pinned tarpaulin, `--fail-under 100`. The bare invocation,
  always verbose; `check` does not call it directly.
- `scripts/check-coverage.sh` — the coverage STEP, and the one every caller
  shares: `scripts/check`, therefore `make check`, CI (`make ci`) and both
  builders. It holds
  tarpaulin's stdout and replays it only on a failure (bl-0dff), and since
  bl-673a it answers with **three outcomes, not two**, because the gate's exit
  code is what two callers write a cached verdict from:
  - **0** — the tree passed. The builder records a PASS for
    `(tree, BALLS_TOOLCHAIN)`.
  - **75** (`EX_TEMPFAIL`) — **no verdict.** tarpaulin reported *being signaled*
    on both of its two attempts, so something outside the gate killed the run.
    `.github/workflows/speculate.yml` records NOTHING on this code. **make
    cannot carry it**: GNU make exits 2 for any failed recipe, so the workflow
    runs `scripts/check` (the sequence `make check` is a door onto) rather than
    `make check`. The noodlezoo builder runs `make check` and so reads a 75 as a
    FAIL — a builder-side gap recorded in ops bl-3e3f; its own timeout and a
    killed container still land as no verdict.
  - **any other non-zero** — the gate failed on the tree's own merits, and that
    is recorded as a FAIL. **A FAIL is permanent**: balls' `speculate_run` stops
    the candidate chain at a stored FAIL on every later pass *without
    rebuilding*, and no re-run can dislodge it because the tree is unchanged.
    That is why an infrastructure death must not borrow this code — five
    sightings of a runner signalling tarpaulin mid-suite became five permanently
    false-negative trees (one of them with the macOS leg of the same tree green).
  The retry is once and only for the signaled class — a real failure is never
  re-run, and neither is an interrupt (tarpaulin *catches* SIGINT and exits with
  the same message, so the script traps INT/TERM/HUP into 75 itself). The
  runner evidence the five sightings lacked — memory, top-RSS processes, the
  kernel log's OOM lines when it is readable and a statement that it is not when
  it is not — prints from the signaled arm, on every caller.

**Tool pins (must match, or the gate/CI is not reproducible):** rustc `1.95.0`
(`rust-toolchain.toml`), ast-grep `0.44.1` (`sgconfig.yml`), cargo-deny `0.20.2`
(`deny.toml`), cargo-tarpaulin `0.35.2` (`tarpaulin.toml`). Bump a pin only as a
deliberate, isolated change.

---

## What may never enter a ball body

`bl` keeps this project's tasks in a **separate git repository** — `tasks/*.md`
on the `balls/tasks` branch, pushed to the *same remote as the source*. A ball
body is therefore published text on a ref that goes public with the crate
(operator ruling 2026-08-13, bl-dd1d: the store is **scrubbed and published**,
not moved to a private remote). Nothing you write in one is private, and the
source gate has never seen a byte of it — `make leak-scan` reads the index of
*this* tree, and the store is not in it.

Write the reasoning; leave out the identity, the chronology and the machine
state — the same editorial rule bl-2368 applied to the source tree. None of the
following may enter a task title, body, comment or `-m` note:

- **Other people's names, handles and addresses.** Third parties, other
  operators, anyone who did not publish themselves. **The maintainer's own
  `mudbungie` identity and `mudbungie@gmail.com` are explicitly permitted** —
  that is the companion ruling on bl-dd1d, not an oversight: the handle is
  already public in `LICENSE`, `Cargo.toml`, the README and the release-plz
  owner guard, and `leak-rules.sh`'s `personal-email` rule excepts that one
  address on purpose. Every *other* address is a leak.
- **Verbatim transcript prose.** Operator dialogue, model output, an agent's
  own reply pasted back in. Cite the conclusion and the ball it came from — a
  conversation is content somebody said, and quoting it publishes them.
- **Live machine state.** Process ids, load figures, absolute paths under a
  real home (`/home/<account>`, `/Users/<account>`, `C:\Users\<account>`),
  workspace and wall names off a live world, host and device names. Cite the
  *shape*, not the instance: `/home/u` is a house synthetic root and passes.
- **Provider auth state.** Who is signed in to what, which credential exists or
  does not, billing and account-status text quoted from a provider. "The
  account cannot run jobs" is the fact; the provider's sentence about it is
  disclosure.
- **Conversation and session ids.** Vendor resource ids, Claude Code transcript
  keys, and the identifiers of a specific run on a specific box.

The gate below enforces the mechanical half of this list. The half no regex can
reach — an unlabelled paragraph of somebody's conversation, a third party named
in ordinary prose — is yours, and it is the half that actually leaked: bl-dd1d's
audit recovered no credential of any kind. What it recovered was private
context.

### The task store gate

`scripts/yog-leak-gate` is a **balls plugin** that runs `scripts/leak-scan.sh`
— the same script and the same `leak-rules.sh` table as `make leak-scan`,
because two copies of the rules drift within a week — over **the op's own store
commit**, and exits non-zero. A non-zero exit is the balls protocol's abort: the
op is refused and the plugins that already ran roll back in reverse, so the
store commit is un-sealed before `bl-tracker` can push it.

It hangs at `<op>.post`, not `pre`. A `pre` plugin runs **before** `bl` writes
the task file, so it would scan the previous state and wave through the very
body being added; `post` is the one window in which the ball exists and has not
yet been published.

**It scans the op's commit, not the store (bl-1007).** The §7 post payload
carries `commit`; the gate hands it to `leak-scan.sh --commit`, which reads the
blobs that commit adds or rewrites plus its message. The first version scanned
the whole store checkout, and a store checkout is shared, long-lived and
written by concurrent ops: one polluted ball body then refused every agent's
every `bl` op — `create` included, so the defect about the wedge could not be
filed — and reported findings in a body no commit had ever carried, off another
op's in-flight worktree. The author who writes a bad body is now the one who is
told, at the moment of writing; whether the store carries a finding in total is
`store-scan.yml`'s question, and it is asked daily over the published ref.
Fail-closed on either field: a payload naming no store, or no commit, refuses
and names the unwire.

**The machine layer runs the same scanner and must pass the same scope.**
`bl-leak-gate` (the operator's `~/.config/balls/plugins.toml` entry, balls
bl-053a) runs `<project>/scripts/leak-scan.sh` over the store of *every*
opted-in project on the box. Bare, that is the whole-tree scan and the wedge
above; it wants `--commit "$commit"` off the same payload field. That plugin is
not a yog artifact and yog cannot edit it — this note is the record of what it
needs.

Wiring is one act per checkout, and this repo cannot perform it — the plugin
schedule lives in the balls landing (`balls/config`), not in yog's tree:

    bl install --bin yog-leak-gate=<repo>/scripts/yog-leak-gate
    for op in create update claim unclaim close drop; do
      bl conf prepend $op.post yog-leak-gate
    done

`prepend`, never `append`: plugins run in list order and only the irreversible
belongs last, so the gate must sit ahead of `bl-tracker` (which pushes) and
`bl-delivery` (which squashes). Those six ops are exactly the ones this
landing runs `bl-tracker` on — *the gate goes immediately before the publisher,
everywhere the publisher runs*. It is severable: `bl conf remove <op>.post
yog-leak-gate` deletes config, not code.

**Wire it only once the store scrub (bl-dd1d) has landed.** When this gate was
written the store tip tripped `home-path` on nine live task files — bl-dd1d's
own body among them, because it cites the paths as evidence — so wiring it
first would refuse every `bl` op on the box, the scrub's own edits included.

**What it cannot do.** It stops the accident, not the author. The same agent can
`bl conf remove` it, or commit and push inside the store clone by hand, exactly
as `git commit --no-verify` defeats the source hook. There is no unbypassable
*preventive* placement to move it to: a git hook inside the store clone is
strictly worse (untracked, per-clone, re-founded by `bl prime`, absent on every
other box and silently so), and GitHub cannot interpose a check on a direct
push to `balls/tasks` — there is no pull request to require a status check on,
and a server-side hook is not a repo artifact, the same boundary bl-167d drew
for protected refs. The check the author *cannot* switch off is
`.github/workflows/store-scan.yml`, which scans the published ref daily, on
dispatch, and whenever the rule table itself changes. It runs after the push,
so it **detects**; the remedy for a hit is a history rewrite. Prevention is
local and bypassable, enforcement is remote and late, and stating that is worth
more than a gate that implies otherwise.

---

## Before making the repo or a crate version public

**A commit hook scans one tree.** `make leak-scan` reads the index it is about
to commit, and that is the whole of what it can promise. Everything below is
outside any hook's reach, cannot be made an invariant by one, and is therefore
a checklist run by a person once per publication — not a gate, and not
something the gate should imply it has covered (bl-167d).

Nothing here is automated on purpose: each item is a one-time judgement whose
remedy is destructive (a history rewrite, a yank, a rotation), so a green
checkbox would be a worse answer than a person looking.

This list was RUN, once, on 2026-08-13 (bl-4f96). What it found and what that
cost is recorded per item; the notes are the checklist's evidence that it works.

1. **History.** The gate has only ever seen the tip. Sweep every reachable
   commit for the same material before the first public push —
   `git log -p --all` through `scripts/leak-scan.sh FILE...` on a checkout of
   each commit, or a purpose-built history scanner. A hit means a rewrite
   (`git filter-repo`) *and* rotation of whatever it named; the commit is
   public the moment the repo is.

   The 2026-08-13 sweep read all 13,801 objects and hit: the operator address
   in 241 blobs of `docs/DESIGN.md`, operator-home paths in 562 places over 22
   files, and the drive logs bl-244f had deleted from the tip. **A filter was
   the wrong remedy and a squash was the right one**, because the same blobs
   also held verbatim operator dialogue and a third party's name — prose no
   pattern can find, so a filtered history would have been unverifiable. A
   squashed initial commit publishes exactly the tree the gate certifies. Its
   one real cost is that balls binds a task to the repo's ROOT COMMIT: a new
   root orphans every ball, `bl list` answers nothing while `bl list
   --everywhere` answers in full, and every live `tasks/*.md` needs its
   `root_commit` rewritten. Closed balls keep the old binding in store history.
2. **Other refs.** Tags, `speculation/**` branches left by a crashed
   `scripts/speculate-gate` driver, and any `work/bl-*` branch that was pushed.
   Delete what should never have been pushed rather than scanning it twice.
   **`balls/tasks` and `balls/config` are on this same remote and publish with
   it** — the task store is a ref, not a private sidecar (bl-dd1d). Run
   `store-scan` by `workflow_dispatch` rather than trusting the schedule was
   alive, and note that both the workflow and the store gate only ever see the
   TIP: the store's history is item 1's problem too, and rewriting it
   invalidates every existing clone.

   **A rewrite of an existing GitHub repository does not clean it, so do not
   plan one.** GitHub keeps `refs/pull/<n>/head` forever: closing the pull
   request and deleting its branch leaves the ref, and every object it reaches
   stays fetchable. Objects orphaned by a force-push stay reachable by sha as
   well. The only publication that can be certified is into a **fresh object
   store** — rename the private repository to an archive (nothing is deleted,
   the old refs and branches stay where they are), create the public one under
   the original name so `repository =` in Cargo.toml and balls' `task-remote`
   stay correct, and push only the refs that were scanned.

   Nothing about a repository travels with its NAME. The new one starts with no
   secrets (`CARGO_REGISTRY_TOKEN` must be set again or the release job cannot
   publish), and with "Allow GitHub Actions to create and approve pull
   requests" off, which 403s release-plz's PR job.
3. **Commit messages.** `.githooks/commit-msg` covers messages written with the
   hook seated (`make install-hooks`). Messages older than the hook, and any
   written elsewhere, are not covered.
4. **Repository text nobody committed.** Pull-request titles and bodies, issue
   text, review comments, release notes, and the crates.io description and
   metadata. None of it is in the tree.

   **The standing ruling — no agent-session URL in this repository's published
   text, anywhere** (bl-1e67, operator 2026-08-30: *ban them, no reason to
   allow it*). Pull-request titles and bodies, issue text, review comments and
   release notes never carry a session URL or a conversation identifier. The
   harness convention of appending one to a pull-request body is **overridden
   here**: strip it before you open the PR, because a body cannot be
   un-published afterwards — the forge keeps a body's edit history and serves
   `refs/pull/<n>/head` forever, so an edit buys the false assurance a history
   rewrite buys elsewhere (item 2). The ruling came from the seat repository,
   where exactly that happened and is now permanent. `session-artifact` reads
   both forms since bl-1e67 — the bare session id and the code-session URL path
   shape — so a commit message or a ball body carrying one is refused at the
   moment of writing; a PR body is in no tree and no gate will ever see it.
   That half is yours.
5. **Actions logs and artifacts.** A failed gate prints paths, hostnames and
   sometimes the offending line into a public log; `.github/workflows/
   speculate.yml` also uploads a `verdicts` artifact. Both survive the run.
   A fresh repository starts with no run history, which is the other reason
   item 2's rename-and-recreate is cheaper than it looks.
6. **Already-published versions, on BOTH channels.** `cargo publish` is
   irreversible: a yanked version stays downloadable — and so is `podman push`,
   where a bad image can only be superseded by the next version, never recalled
   (DESIGN §10.1: the registry is `ghcr.io/mudbungie/yog`, one immutable
   version tag and one digest, never a moving `latest`). The image half is
   gated: `make image-scan` runs as a step of `make image`, so an image reaches
   a push only through a scan. The crate half is item 6 below. Audit the packaged file list
   (`cargo package --list`) before `make publish CONFIRM=yes`, not after.

   This is the item that was learned the hard way. **0.0.1 was published on
   2026-07-26 carrying everything item 1 found** — the operator address, eleven
   operator-home paths across `src/world/mod.rs`, `src/opslog/tests.rs`,
   `src/binding/tests.rs` and `docs/DESIGN.md`, and three `docs/drive-logs/`
   files — because `Cargo.toml` declared no `include`/`exclude` and so packaged
   the whole tree. It was yanked on 2026-08-13, which changes nothing about who
   can download it. A private repository is not a private crate: the moment a
   version ships, this checklist's items 1 and 6 are the same deadline.

   **This is the one item on the list a gate has since reached** (bl-8340).
   `Cargo.toml` now declares an `include` **allowlist** — the crate's own
   source and the three files crates.io renders — so `docs/**` (DESIGN, VISION,
   QUALITY, REMOTE, STORIES), `tests/**`, `scripts/**` (its
   fabricated-secret `leak-fixtures/` included), `rules/**`, `.github/**`,
   `.githooks/**`, the gate configs and this file no longer ship. An allowlist
   and not an `exclude` because the two failure modes are not symmetric: a
   missing `include` entry costs a build, which is loud and reversible, while a
   missing `exclude` entry costs a publication that cannot be recalled — the
   manifest states that reasoning beside the key.
   `tests/packaged_files.rs` reads the real `cargo package --list` and fails on
   any path outside those classes, in both directions. **Auditing the list is
   still yours**: the guard judges file classes, never content, and every one of
   item 1's eleven home paths lived inside `src`.

## The merge queue — speculative closes, builds on GitHub Actions

The gate above costs minutes and closes serialize on it. yog rides balls'
speculative merge queue (balls `docs/design/bl-24e7-speculative-merge-queue.md`,
adopted in bl-1a5b): the gate consults a tree-keyed **verdict cache** first —
the hook (`bl-gate`) exits in seconds when this exact worktree tree already
passed this exact gate — and speculative builds warm that cache ahead of the
queue, on GitHub Actions (`.github/workflows/speculate.yml`). The per-commit
gate already builds on noodlezoo (`bl-remote-gate`, "The gate"), so a close
whose tip commit passed the hook is a cache hit either way; this queue is the
public-repo path, and the one that folds `main` in ahead of you. After your
last commit in the claim worktree:

    export BALLS_TOOLCHAIN="$(rustc -V)"              # the gate half of every verdict key (balls ≥ 0.5.13)
    bl-speculate enqueue bl-XXXX                      # seal work/bl-XXXX into the queue
    bl-speculate run --gate scripts/speculate-gate    # builds run on GH Actions
    bl close bl-XXXX --as YOU                         # cache hit → seconds

Facts the queue derives from (do not fight them):

- **Sealing is the tag** `merging/bl-XXXX` on your tip. Any new commit unseals
  you; re-running `enqueue` re-seals at the *bottom* of the queue. That is the
  whole eviction mechanism.
- **A conflict or FAIL verdict ahead of you stops the chain** — the fix belongs
  to that branch's owner. Your close still works; it just pays the stock gate.
- **A FAIL verdict is forever, so an infrastructure death must never become
  one** (bl-673a). `speculate_run` reads a stored FAIL and stops the chain there
  on every later pass *without rebuilding*; the key is the tree, so re-running
  answers from cache and only a new commit escapes. Two writers exist and each
  is guarded on its own side. `.github/workflows/speculate.yml` records a FAIL
  only when the gate's exit code says it judged the tree (see "The gate":
  75 means no verdict, and a job killed outright writes no output at all).
  `scripts/speculate-gate` is the other, and since balls 0.5.12 (bl-1643)
  `speculate_run::build` honors the same code: **exit 75 records nothing** and
  leaves the candidate for the next pass to rebuild. So the gate answers 0 only
  for a PASS under the local key, 1 only when the runner FAILED the tree, and
  75 for everything else — an empty `verdicts` artifact, or a runner verdict
  for the tree under a gate key that is not this box's (a fingerprint miss is a
  fact about the machines, not the tree; bl-5909 measured one written as a
  false FAIL).
- **Nothing degrades to a local build** (bl-1b8d). No verdict, no network, no
  builder: the cache misses honestly, `bl close` runs the hook, the hook asks
  noodlezoo, and an unreachable builder is exit 75 — the close waits.
- **A verdict is keyed by (tree, `BALLS_TOOLCHAIN`)** (balls bl-6a84; the
  env var since 0.5.13). The gate scripts are tracked, so editing one is a
  different tree and invalidates every stored verdict (deliberately); the
  toolchain is the only gate input the tree cannot see, and the gate exports
  it itself as `rustc -V` — `bl-gate` (userconf) and `scripts/speculate-gate`
  here, `speculate.yml` on the runner, the builder in its container. Nothing
  else derives it. `rust-toolchain.toml` pins it on every side — bump it in
  lockstep or remote verdicts silently stop matching.
- **The local `bl-speculate` must be the crates.io version `Cargo.toml` pins**
  (`cargo install balls --version <pin>`), never a source build: the runner
  installs the pin, and a build that derives the key differently misses every
  imported verdict (bl-5909).
- A crashed `scripts/speculate-gate` can strand a `speculation/<sha>` branch
  on origin; sweep with `git push origin --delete speculation/<sha>`.

### The other merge queue: the release PR, and the protocol hold (bl-bca2)

**A `PROTOCOL` bump is a MAJOR since bl-e598** (REMOTE §3.2): a field removed
or re-typed, a meaning changed under a spelling in use, a field the server
newly requires on a request. A new field, word, op or reply kind is an
**edition** — `make corpus` stamps it in `corpus/shapes.json`, the server states
its edition in the hello, and no file below moves. The hold below is therefore
the rare path, walked by a design ball carrying a migration note.

`bl close` lands work on `main`; a release PR carries `main` to crates.io, and
`.github/workflows/release-automerge.yml` merges that PR by itself once CI is
green (bl-1c05 — the build is the gate, the merge was only ever a hand). One
condition now stands beside CI, and it is the only one that can park a release
for days:

- **A release that raises the repo-root `PROTOCOL` file is held until
  `mudbungie/thrall`, `mudbungie/lernie` and `mudbungie/yog-android` carry the
  same number in theirs on `main`.** The job reads that file from the release
  PR's own tree, from yog's last release tag (which says whether this release
  moves it at all), and from each consumer's `main`, then hands the four paths
  to `scripts/protocol-gate.sh judge`.
- **A hold is not a failure.** The job exits green, prints the verdict, and
  comments it once on the pull request naming the lagging repositories and what
  each speaks. It is the one thing this workflow writes into a pull request.
- **A re-run merges it.** Every later CI run on the release PR re-judges, and
  so does a `workflow_dispatch` of *Auto-merge release PR* — the door for the
  case that actually happens, a consumer landing the constant hours after the
  last refresh.
- **The skew runs both ways, and the other half is gated in the consumers.**
  While this was being written thrall published 0.0.15 speaking PROTOCOL 16
  against a newest published yog of 15 — a consumer ahead of every installable
  server, the same defect with the arrow reversed. Each consumer's own
  `merge-release-pr` job now holds a release whose `PROTOCOL` **exceeds** the
  newest published yog's, read off this repository's newest `v<x.y.z>` tag
  (thrall bl-635b, lernie bl-52b5, yog-android bl-5b19). *Strictly greater, not
  different*: a consumer behind the published server is the first defect and
  its release is the fix.
- **So a PROTOCOL bump is a four-repository act, and its ORDER is fixed: the
  consumers' mains carry the number first, then yog publishes, then the
  consumers publish.** Bump it here, land the vendored constant in the three
  consumers, and only then does yog's release leave `main`. Landing a constant
  on a `main` is held by neither gate — that is what gate 1 waits for. Nothing
  about the handshake changed: this moves the ORDER in which the four
  components publish, which is the only place the skew was ever decidable.
  **REMOTE §3 is the one home of this rule** and every consumer repository
  cites it.
- **The number is a FILE, in every one of the four repositories** (bl-3e57).
  `PROTOCOL` at the repo root, one line, the integer; `build.rs` compiles it
  into the constant `src/wire/hello/version.rs` includes, so the file IS the
  source and there is no second copy to test against, and each consumer does
  the same for its vendored copy. **Bump it by editing that line** — nothing
  in `src` states the number. It is a file because these gates are four
  repositories *fetching* the number out of trees they do not build, and a Rust
  path is not a stable address for that: bl-94a5's split of
  `src/wire/hello.rs` left the old path re-exporting, which a build cannot
  notice and a regex reads as no declaration, so every consumer's gate had
  silently stopped being able to read this server and would have held forever
  on the bump it was waiting for (thrall bl-c618). **No gate, workflow or
  roster in any of the four repositories names a Rust path for it.**
