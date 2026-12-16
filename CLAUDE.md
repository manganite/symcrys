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

| Path                           | What                                                                                          |
| ------------------------------ | --------------------------------------------------------------------------------------------- |
| `src/`                         | the crate `symcrys`: the generic layers, private, and one public module per family (`GUIDE.md` §5) |
| `tests/`                       | integration tests; `tests/pins/` the pins and fixtures of symcrys, with `SOURCE.md`           |
| `benches/`                     | dependency-free benchmarks of the heavy calls, each case in a fresh process (`cargo bench`)   |
| `references/`                  | print transcriptions, made here or copied from symcrys, read by the tests                     |
| `docs/conventions.md`          | the conventions of the crate with their print anchors                                         |
| `crates/`                      | workspace members: the bindings (`symcrys-py`, `symcrys-wasm`) once they exist                |

## Where things go

| What                                                                         | Where                                                            |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| The binding rules of the crate                                               | `GUIDE.md`                                                       |
| Way of working, process                                                      | this file                                                        |
| Purpose, use, build commands, release procedure                              | `README.md`                                                      |
| Changes per version                                                          | `CHANGELOG.md` (Keep a Changelog)                                |
| Supported versions, how to report a vulnerability                            | `SECURITY.md`                                                    |
| Open work, ideas, questions; reasons and history of decisions                | GitHub issues and pull requests                                  |
| Conventions (frames, settings, symbols, tolerances) with their print anchors | `docs/conventions.md`                                            |
| Differences in computed results from symcrys                                 | `tests/pins/DEVIATIONS.md`                                       |
| The plan of a larger piece of work, its phases and checkpoints               | its epic on GitHub, built on `GUIDE.md` §4                       |
| The figures of each audit                                                    | the epic of its plan, or the pull request of the release         |
| The symcrys version of `references/` and `tests/pins/`                       | `tests/pins/SOURCE.md`                                           |
| What a function or type does                                                 | its rustdoc comment in `src/`                                    |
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
request for an issue, and what follows holds for it with the issue in place of the item.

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
- **Architecture tests** (`tests/architecture.rs`, `GUIDE.md` §4) run in the gate `test`. An entry
  of their allowlist is added only with the maintainer's consent, with its mathematical reason;
  removing one needs no consent. Code that a change writes is generic or has such a reason: where
  an item can go on only by writing code of a fixed dimension without one, it stops and goes to
  the maintainer (as a question that would change the plan, above). A change that widens the
  patterns of the test makes the lines they newly match generic in the same pull request, or gives
  them entries with the maintainer's consent; where that needs a plan of its own, the widening
  waits for it.
- **Checkpoints.** Before the first phase of a plan and at the end of each phase, the audits
  (below) run; their figures go to the epic. The next phase begins on the maintainer's OK.

## Audits

Three audits keep the crate on the systematics of `GUIDE.md` §4: at the checkpoints of a plan,
before each release (`README.md`, "Releases"), and when the maintainer asks. Each runs as an
independent read-only agent on `src/` with its brief and reports with file:line evidence and
figures, which go to the epic of the plan or to the pull request of the release. A finding is
fixed in a pull request of its own, or kept with its reason, which the report states.

1. **Dimension.** Is every algorithm that is the same mathematics in 1, 2 and 3 dimensions written
   once, generic over N, without copies or special paths per dimension? Figures: lines specific to
   one dimension outside the allowlist, and those without a permanent reason among them.
2. **Point groups and groups with translations.** Are the two kinds kept apart as `GUIDE.md` §4
   states (point groups first, the point group of a group with translations as a map, linear and
   affine questions apart, one engine for orbits and stabilisers)? Figures: places where one kind
   is derived from or stands in for the other, and places where a question has a second
   algorithm.
3. **symcrys.** What in the library exists because symcrys does it so (API shapes, checks, texts,
   limits, behaviour justified by symcrys)? Figures: such places, and entries of
   `tests/pins/DEVIATIONS.md` that are no differences in results. Counted by reading: every string
   literal of the library compared with the symcrys sources and every bound of `tolerances.rs`
   with symcrys's values; a place is a text, a bound, an item of the API or a behaviour.

- **The figures are counted by one method**, so that audits compare: the ignored test
  `the_figures_of_a_checkpoint` of `tests/architecture.rs` (`cargo test --test architecture --
  --ignored --nocapture`, on a clean checkout of the commit the audit names) counts the entries
  and lines of the allowlist, the lines of library code, and the candidate lines of a fixed
  dimension outside the allowlist by its patterns. Audit 1 reports these beside the figures of
  the previous audit, then classifies the candidates by reading and adds what the patterns do not
  see (loops over `0..3`, written-out products, destructuring in the bodies of functions); audits
  2 and 3 count by reading and say how. A change of the patterns counts the previous audit again
  at its commit.
- **Performance is part of the judgement.** A fast path that `GUIDE.md` §4 allows ("No
  duplicates") is no finding. The fix of a finding in code that the benchmarks time compares them
  before and after (below, "Making a change").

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
- **Timings.** A change in code that the benchmarks time (`cargo bench --bench timings`; `--case
  N` runs one case) runs them before and after, alternating, as often as their scatter needs, and
  states the result in the pull request; a timing it gives up is a question for the maintainer
  (`GUIDE.md` §4, "One cache mechanism").
- **A difference in a computed result from symcrys** gets its entry in `tests/pins/DEVIATIONS.md`
  and a test that shows it, in the same pull request.

## Git and pull requests

- Never commit to `main`. Short-lived branch (`feature/`, `fix/`, `refactor/`, `docs/`, `chore/`,
  `audit/`, `test/`, `perf/`), Conventional Commits (`type(scope): summary`), pull request to
  `main`, merged with a merge commit (no squash).
- **Gates**, run by CI on every pull request for the whole workspace, job `gates` on stable Rust:
  `fmt`, `clippy`, `test`, `test (all features)`, `doc` and `package` (the published crate
  `symcrys`); job `msrv`: build and test with the `rust-version` of `Cargo.toml`. A report names
  all seven with their result, a skipped one as skipped. Not a gate: `coverage` (a report of
  untested paths, no percentage to reach), run on demand. The commands: `README.md`,
  "Development".
- **Actions minutes are limited** (a private repository). The gates run locally before a push, as
  far as the local toolchains allow (`msrv` otherwise in CI); a branch of a pull request is pushed
  once per round of work or of review, not after every commit. CI runs on pull requests and on
  demand. On `main` it runs only where the dependencies or the workflow change, to renew the
  caches the pull requests read; a pull request is merged only up to date with `main`, so its run
  already tested the merged code. After a new stable Rust or a week without CI, a run on demand on
  `main` renews the caches. A newer push cancels the run it makes obsolete. `coverage` is a
  workflow of its own, run on demand.
- **Review by an independent agent** on every pull request, before it is merged or reported to the
  maintainer: an agent that does not know the work gets only repository, branch, purpose and the
  item of the plan, and checks the diff first against the systematics of `GUIDE.md` §4 ("Staying on
  the plan"), then for errors, edge cases, contradictions with `GUIDE.md` and this file, and domain
  claims against code and sources. Findings are verified, then fixed or answered, and listed in the
  pull request under "Review".
- **Merging.** A pull request that implements an item of the plan, or that fixes a bug of the crate
  (its code, tests or benchmarks) recorded in an issue or adds the marked test of such a bug, is
  merged by Claude once CI is green on a branch up to date with `main`, the architecture tests pass
  without a new entry in their allowlist, and every finding of the independent review is fixed;
  Claude reports it to the maintainer afterwards. It waits for the maintainer's OK instead when a
  finding is answered rather than fixed, when it raises a question of convention or design or leaves
  something open, when it adds or changes an entry of the allowlist of the architecture tests
  (removing one is part of the change that makes its lines generic), when it gives up a timing of
  the benchmarks, when it adds or updates a dependency that the plan or the issue has not decided,
  or when it changes `GUIDE.md`, `docs/conventions.md` or this file beyond a decision recorded in
  the epic or the issue. Every other pull request (process, rules, releases, dependency updates) is
  merged only on the maintainer's explicit OK.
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

- The repository is private. Pull requests are merged with a merge commit only (squash and rebase
  merges are off); head branches are deleted after merge.
- GitHub offers no ruleset for a private repository on the current plan, so `main` is not
  protected by GitHub: that changes only through a pull request, with the gates green on a branch
  up to date with `main`, is a process rule. Once the repository is public, a ruleset `main`
  enforces it as in symcrys.

## Cloud-session limits (claude.ai)

- Tag push and the tag API fail (403).
- GraphQL is blocked, so no `gh pr create` or `gh issue view`. Use REST:
  `gh api repos/manganite/symcrys_rust/pulls -f title=… -f head=<branch> -f base=main -f body=…`;
  merge with `gh api -X PUT repos/manganite/symcrys_rust/pulls/N/merge -f merge_method=merge`.
- A draft pull request cannot be marked ready (GraphQL only): open regular pull requests.
- The session's GitHub access rewrites the "Generated with Claude Code" footer of pull request
  texts; put the session link on its own line above it.
