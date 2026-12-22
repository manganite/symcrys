# CLAUDE.md – symcrys (Rust)

How work is done in this repository, by humans and agents. The binding rules of the crate are in
the guide, which this file loads:

@GUIDE.md

This repository is a project of its own: the `CLAUDE.md` of symcrys and those of the
crystallography app family do not apply here, except where this file links to them. Where another
document disagrees on process, this file wins.

## Working with the maintainer

- Conversation in German; everything in the repository in English.
- Ask when something is unclear; do not guess. Say so when you do not know. Precise, verifiable, to
  the point. Proactive proposals are welcome.
- The maintainer is the domain authority. A question of convention or design goes to the
  maintainer with the options and a recommendation, before implementing. The answer becomes a rule
  in `GUIDE.md`, or, for a crystallographic convention, a convention in `docs/conventions.md`,
  worded as what holds; the discussion stays in the issue.
- **Critical engineering, not translation.** An algorithm is verified mathematically and against
  `references/`. A bug, an edge case that is not handled or a weak design found in symcrys is not
  copied: it is reported to the maintainer with options, and, once confirmed, as an issue in
  symcrys.
- A new runtime dependency, optional or not, only with the maintainer's consent.

## Layout

| Path                  | What                                                                                               |
| --------------------- | -------------------------------------------------------------------------------------------------- |
| `src/`                | the crate `symcrys`: private generic layers, public `lattices` and family modules (`GUIDE.md` §5)  |
| `tests/`              | integration tests; `tests/pins/` the pins and fixtures of symcrys, with `SOURCE.md`                |
| `benches/`            | dependency-free benchmarks of the heavy calls, each case in a fresh process (`cargo bench`)        |
| `references/`         | print transcriptions, made here or copied from symcrys, read by the tests                          |
| `docs/`               | the documentation site (Sphinx, `conf.py`): the guide, its examples in `examples/`, the references |
| `docs/conventions.md` | the conventions of the crate with their print anchors                                              |
| `crates/`             | workspace members: the bindings, `symcrys-py` (PyPI) and `symcrys-wasm` (npm); `MAPPING.md`        |

## Where things go

| What                                                                         | Where                                                            |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| The binding rules of the crate                                               | `GUIDE.md`                                                       |
| Way of working, process                                                      | this file                                                        |
| Purpose of the crate, adding it, an example, build commands, releases        | `README.md`                                                      |
| The same for the packages: purpose, installation, one example               | `README.md` of each package, in `crates/`                        |
| Changes per version                                                          | `CHANGELOG.md` (Keep a Changelog)                                |
| Supported versions, how to report a vulnerability                            | `SECURITY.md`                                                    |
| Open work, ideas, questions; reasons and history of decisions                | GitHub issues and pull requests                                  |
| Conventions (frames, settings, symbols, tolerances) with their print anchors | `docs/conventions.md`                                            |
| Differences in computed results from symcrys                                 | `tests/pins/DEVIATIONS.md`                                       |
| The mapping of the public API to the bindings, with exclusions and reasons   | `crates/MAPPING.md`                                              |
| The plan of a larger piece of work, its phases and checkpoints               | its epic on GitHub, built on `GUIDE.md` §4                       |
| The figures of each audit                                                    | the epic of its plan, or the pull request of the release         |
| The symcrys version of `references/` and `tests/pins/`                       | `tests/pins/SOURCE.md`                                           |
| What a function or type does                                                 | its rustdoc comment in `src/`                                    |
| Installing and using the crate and its packages, in Rust, Python, TypeScript | the guide of the site, `docs/`; its examples, `docs/examples/`   |
| Agents that read only `AGENTS.md`                                            | `AGENTS.md`, a pointer to this file and `GUIDE.md`               |

A pull request that changes a rule or the process updates `GUIDE.md` or this file in the same pull
request. There is no folder of decision records: reasons live in issues and pull requests.

## Literature and sources

- `references/` is the test oracle; `tests/pins/` is a regression test of results (`GUIDE.md` §6).
  Tables are not derived again from the primary PDFs unless the maintainer asks for it.
- The handling of literature is that of symcrys: its `CLAUDE.md`, "Literature and sources" (the
  Zotero collection, the sources to consult before a question of convention or group theory, where
  each source is and how its printed pages are counted, how print is read). A source cited here for
  the first time is added to the Zotero collection as described there.

## Following symcrys

- symcrys is followed in two things only: the print transcriptions of `references/` and the pins of
  `tests/pins/`, as a regression test of computed results. Its API, its arguments, its checks,
  its errors and its texts are not followed (`GUIDE.md` §1).
- `tests/pins/SOURCE.md` records the symcrys version and commit from which they were taken, and
  the newest release whose changes were checked.
- **Before each release** (or when asked): read symcrys's `CHANGELOG.md` since the recorded
  version, its `references/` and its pins. A corrected transcription or a changed result is taken
  over in a pull request of its own (`chore(sync): …`) that copies the new files, updates
  `SOURCE.md` and `DEVIATIONS.md`, and lists each changed result with its reason.

## Staying on the plan

Larger work follows a plan: an epic on GitHub with phases, each with its items and the criteria by
which it is accepted, built on the systematics of `GUIDE.md` §4. Work outside a plan is a pull
request for an issue, and the rules of this section hold for it with the issue in place of the
item and of the epic.

- **One pull request, one item of the plan.** The pull request names the item and its criteria.
  It does not widen its scope: a question of detail that the plan and the rules answer is decided
  within them; one they do not answer becomes an issue linked to the epic and is not solved on the
  way.
- **A question that would change the plan, a rule or a convention stops the item.** It goes to the
  maintainer with the options and a recommendation; work on the item resumes with the answer.
  Items that do not depend on the question go on.
- **The goal before the details.** The independent review (below) checks first that the change
  keeps the systematics and the invariants of `GUIDE.md` §4 (one core generic in the dimension,
  point groups first, linear and affine questions apart, one engine for orbits and stabilisers, no
  duplicates, nothing because symcrys does it so), then its correctness in detail. A difference
  from symcrys alone is no finding.
- **Architecture tests** (`tests/architecture.rs`, `GUIDE.md` §4) run in the gate `test`. No line
  is added to their allowlist and no reason of an entry is changed without the maintainer's
  consent, except the same code listed anew where a change edits or moves a listed line; removing
  a line needs no consent. Code that a change writes is generic or has a mathematical reason that
  the maintainer accepts: where an item can go on only by writing code of a fixed dimension
  without one, it stops and goes to the maintainer (as a question that would change the plan,
  above). A change that widens the patterns of the test makes the lines they newly match generic
  in the same pull request, or lists them with the maintainer's consent; where that needs a plan
  of its own, the widening waits for it. A change that narrows the patterns or removes a check
  needs the maintainer's OK.
- **Checkpoints.** Before the first phase of a plan and at the end of each phase, the audits
  (below) run; their figures go to the epic. The next phase begins on the maintainer's OK.

## Audits

The audits keep the crate on the systematics of `GUIDE.md` §4 and its bindings on their rules: at
the checkpoints of a plan, before each release (`README.md`, "Releases"), and when the maintainer
asks. Each runs as an independent read-only agent on `src/` (the fourth on `crates/`) with its brief
and reports with file:line evidence and figures, which go to the epic of the plan, to the pull
request of the release, or, for an audit on request, to an issue of its own; the previous audit is
the newest of these. A finding is fixed in a pull request of its own or recorded in an issue; a
candidate that breaks no rule (a fast path that `GUIDE.md` §4 allows, a line of the allowlist) is
answered in the report with its reason. Each audit also counts, in its area, the special cases
without a stated technical reason (`GUIDE.md` §4, "One scheme for every case of a kind").

1. **Dimension and family.** Is every algorithm that is the same mathematics in 1, 2 and 3
   dimensions and in every family written once, generic over N and the lattice, without copies or
   special paths per dimension or family? Figures: lines specific to one dimension or one family
   outside the allowlist, and those without a mathematical reason among them.
2. **Point groups and groups with translations.** Are the two kinds kept apart as `GUIDE.md` §4
   states (point groups first, the point group of a group with translations as a map, linear and
   affine questions apart, one engine for orbits and stabilisers)? Figures: places where one kind
   is derived from or stands in for the other, and places where a question has a second
   algorithm.
3. **symcrys.** What in the library exists because symcrys does it so (API shapes, checks, texts,
   limits, behaviour justified by symcrys)? Figures: such places, and entries of
   `tests/pins/DEVIATIONS.md` that are no differences in results as its head states them. Counted
   by reading: every string literal of the library compared with the symcrys sources and every
   bound of `tolerances.rs` with symcrys's values; a place is a text, a bound, an item of the API
   or a behaviour.
4. **Bindings** (`crates/`). Does each binding compute nothing, give the whole API of the crate
   as its mapping says, and read natively in its language as `GUIDE.md` §5, "Bindings",
   states? Figures: places where a binding computes, items of the crate without a counterpart or an
   exclusion (from the coverage test of the bindings), departures from the rules of the bindings,
   and messages, doc comments or comments that a user of the language would not understand or
   would misread.
   Counted by reading the Rust and the Python or TypeScript source of each binding and its stubs or
   declarations, per binding; a place is a function, a type or a conversion of a binding.

- **The figures are counted by one method**, so that audits compare: the ignored test
  `the_figures_of_an_audit` of `tests/architecture.rs` (`cargo test --test architecture --
  --ignored --nocapture`, on a clean checkout of the commit the audit names) counts the entries
  and lines of the allowlist, the lines of library code, and the candidate lines of a fixed
  dimension outside the allowlist by its patterns. Audit 1 reports these beside the figures of
  the previous audit, then classifies the candidates by reading and adds what the patterns do not
  see (a tuple of three, products written out, an index other than a literal); audits 2, 3 and 4
  count by reading. A figure counted otherwise says how. A change of the patterns counts the
  previous audit again at its commit.
- **Performance is part of the judgement.** A fast path that `GUIDE.md` §4 allows ("No
  duplicates") is no finding. The fix of a finding in code that the benchmarks time runs them
  before and after ("Making a change", "Timings").

## Making a change

The rules are in `GUIDE.md`; here the commands and the places in the code.

- **A test that fails before its fix** goes onto `main` marked: `#[should_panic(expected = "…")]`
  with the message of the failing assertion, and the issue in the name or in a comment. It passes
  while it fails; the fix that makes it pass turns it red ("note: test did not panic as expected"),
  and the pull request of the fix removes the mark.
- **Tests are named by what they check.** Names and comments in tests state the case and what holds
  for it, not where it came from ("what the review found", "before", "on 0.1.0"); a bare `(#N)` in
  a comment may name the issue. Once the mark of a test is removed, so is every note about it.
- **A new public function** goes into the generic layer it belongs to (`GUIDE.md` §4), not into a
  family, unless its mathematics belongs to one family or dimension. It gets a test against print or
  an independent derivation calibrated against print, and an entry in `CHANGELOG.md`; the pins of
  symcrys are a regression test, not its oracle.
- **A change of the public API of the crate** changes each binding in the same pull request: its
  counterpart, or its exclusion in `crates/MAPPING.md`, with the entry in `CHANGELOG.md`. The
  coverage test holds the crate, the mapping and the bindings to each other (`crates/MAPPING.md`,
  "How to read it"); the rows a binding does not bind yet, the traits of bound types without their
  counterpart and the items of the bindings only not yet there are listed in its
  `tests/missing.txt`, and a change of the variants of a key or enumeration writes
  `crates/members.txt` anew. Binding an item removes its line; a new public item of a type not
  yet bound is added to the lists in the pull request that adds it. Otherwise the lists only
  shrink, and they are empty at the end of phase 2 of the plan.
- **Timings.** A change in the code of a call that a case of `benches/timings.rs` times runs that
  case before and after the change (`cargo bench --bench timings -- --case N`, N its place in the
  list of cases from 0), alternating, until each difference is within the scatter of the runs or
  stands out of it, and states the result in the pull request. A case that becomes slower beyond
  its scatter is a timing given up: a question for the maintainer (`GUIDE.md` §4, "One cache per
  kind of result").
- **A difference in a computed result from symcrys**, beyond rounding as the head of
  `tests/pins/DEVIATIONS.md` states it, gets its entry there and a test that shows it, in the same
  pull request.

## Git and pull requests

- Never commit to `main`. Short-lived branch (`feature/`, `fix/`, `refactor/`, `docs/`, `chore/`,
  `audit/`, `test/`, `perf/`), Conventional Commits (`type(scope): summary`), pull request to
  `main`, merged with a merge commit (no squash).
- **Gates**, run by CI on every pull request for the whole workspace, job `gates` on stable Rust:
  `fmt`, `clippy`, `test`, `test (all features)`, `doc` (public and private items), `package`
  (the published crate `symcrys`) and `mapping` (the public API of the crate against
  `crates/MAPPING.md`; the step runs on stable but for the JSON output of rustdoc, which the
  pinned toolchain `nightly-2026-12-15` writes, `RUSTDOC_NIGHTLY` of the job and `TOOLCHAIN` of
  `tests/api_mapping_audit.rs`); job `msrv`: build and test with the `rust-version` of
  `Cargo.toml`; job `wasm`: the npm package built and tested in Node, from the checkout and as
  installed from its tarball (there also on the oldest Node that `engines` names), its layer in
  TypeScript compiled by `tsc` under `strict` against the declarations that wasm-bindgen
  generates, its declarations checked with a caller of them, compared with the exports of the
  module and their examples run, both against `crates/MAPPING.md`, and the module against its
  budget of size, 4 MiB (`crates/MAPPING.md`, decision 18); job `python`: the wheel
  built and installed into Python 3.10 and the latest Python, each checked by `pytest` (the
  package against `crates/MAPPING.md` and the examples of its documentation included),
  `mypy --strict` and `stubtest`; job `docs`: the code of the site checked by `mypy --strict`,
  the documentation site built from the checkout with both packages, every example of the guide
  run, the outputs of its three languages compared, and every cross-reference and link to a file
  of the site resolved (`nitpicky`, warnings as errors), kept as an artefact of the run and not
  published. The examples of the guide (`docs/examples/`) are checked by the tools of their
  languages in the gates of those, each failing on a failure or a word on the standard error:
  Rust by `clippy` and `test` (the package `symcrys-guide`), Python by `pytest` and
  `mypy --strict` in `python`, TypeScript by `tsc` under `strict` and Node in `wasm`. A report
  names all eleven with their result, a skipped one as skipped. Not gates: `coverage` (a report of
  untested paths, no percentage to reach), run on demand, and `wheels` (the wheel of the Python
  package for each platform it is published for, built and tested there, nothing published), run
  on demand and on a pull request that changes the Python package, the crate (`src/`,
  `Cargo.toml`, `Cargo.lock`), `crates/MAPPING.md` or `crates/members.txt`, the transcriptions
  of print (`references/`), the Python examples of the guide (`docs/examples/*.py`) or the
  workflow itself. The commands: `README.md`, "Development".
- **CI** runs on every pull request and every push to `main`, and on demand; a newer push
  cancels the run it makes obsolete. The gates run locally before a push, as far as the local
  toolchains allow (`msrv` otherwise in CI), and a branch of a pull request is pushed once per round
  of work or of review, so that CI reports on finished work. A pull request is merged only up to
  date with `main`, so its run already tested the merged code. `coverage` and `wheels` are
  workflows of their own.
- **Review by an independent agent** on every pull request, before it is merged or reported to the
  maintainer: an agent that does not know the work gets only repository, branch, purpose and the
  item of the plan, and checks the diff first against the systematics of `GUIDE.md` §4 ("Staying on
  the plan"), and a change of a binding against `GUIDE.md` §5, "Bindings", then for special cases
  without a stated technical reason (`GUIDE.md` §4, "One scheme for every case of a kind"), for
  errors, edge cases, contradictions with `GUIDE.md` and this file, and domain claims against code
  and sources.
  Findings are verified, then fixed or answered, and listed in the pull request under "Review".
- **Merging.** A pull request that implements an item of a plan, or that fixes a bug of the crate
  (its code, tests or benchmarks) recorded in an issue or adds the marked test of such a bug, is
  merged by Claude once CI is green on a branch up to date with `main`, the architecture tests pass,
  and every finding of the independent review is fixed; Claude reports it to the maintainer
  afterwards. It waits for the maintainer's OK instead when a finding is answered rather than fixed,
  when it raises a question of convention or design or leaves something open, when it changes the
  allowlist of the architecture tests beyond removing lines and listing anew the same code it edits
  or moves, when it gives up a timing of the benchmarks, when it adds or updates a dependency that
  the plan or the issue has not decided, or when it changes `GUIDE.md`, `docs/conventions.md` or
  this file beyond a decision recorded in the epic or the issue. Every other pull request (process,
  rules, releases, dependency updates) is merged only on the maintainer's explicit OK.
- Commits end with `Co-Authored-By: …`, in sessions with a link (claude.ai) also with
  `Claude-Session: …`. On the maintainer's computer commit and tag with
  `git config user.email 6277652+manganite@users.noreply.github.com` (GitHub rejects the private
  address, GH007). In a cloud session Claude commits with its own signed identity.

## Releases

- Procedure: `README.md`, "Releases". The release pull request is merged on the maintainer's OK.
- **The tag:** Claude Code on the maintainer's computer sets it once the release pull request is
  merged, after checking that `origin/main` is the merge commit of that pull request; in a cloud
  session, where pushing a tag fails, the maintainer sets it.
- **crates.io:** the maintainer publishes, from a clean checkout of the tag. No placeholder
  releases.

## Repository settings

- The repository is public. Pull requests are merged with a merge commit only (squash and rebase
  merges are off); head branches are deleted after merge.
- A ruleset `main` protects the default branch: no deletion and no force push; changes only through
  a pull request, merged with a merge commit; the checks `gates`, `msrv`, `wasm`, `python` and
  `docs` green on a branch up to date with `main`. Administrators may bypass it through a pull
  request only; Claude, merging with the maintainer's access, does not use the bypass: it merges
  only once the required checks are green on a branch up to date with `main`.

## Cloud-session limits (claude.ai)

- Tag push and the tag API fail (403).
- GraphQL is blocked, so no `gh pr create` or `gh issue view`. Use REST:
  `gh api repos/manganite/symcrys_rust/pulls -f title=… -f head=<branch> -f base=main -f body=…`;
  merge with `gh api -X PUT repos/manganite/symcrys_rust/pulls/N/merge -f merge_method=merge`.
- A draft pull request cannot be marked ready (GraphQL only): open regular pull requests.
- The session's GitHub access rewrites the "Generated with Claude Code" footer of pull request
  texts; put the session link on its own line above it.
