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
  in `GUIDE.md`, or, for a crystallographic convention, a convention in symcrys's
  `docs/conventions.md`, worded as what holds; the discussion stays in the issue.
- **Critical engineering, not translation.** An algorithm is verified mathematically and against
  `references/`. A bug, an edge case that is not handled or a weak design found in symcrys is not
  copied: it is reported to the maintainer with options, and, once confirmed, as an issue in
  symcrys.
- A new runtime dependency, optional or not, only with the maintainer's consent.

## Layout

| Path                           | What                                                                                          |
| ------------------------------ | --------------------------------------------------------------------------------------------- |
| `src/`                         | the crate `symcrys`: `lib.rs` (crystal classes), `magnetic.rs`, `plane/`, the domain modules  |
| `tests/`                       | integration tests; `tests/pins/` the pins and fixtures of symcrys, with `SOURCE.md`           |
| `benches/`                     | dependency-free benchmarks of the current crate (`cargo bench -p symcrys`)                    |
| `crates/symcrys-next/`         | the new implementation, built beside the current crate until it replaces it; its `benches/` measure both (`cargo bench -p symcrys-next`) |
| `references/`                  | print transcriptions, copied from symcrys (made here for a family symcrys lacks), read by the tests |
| `crates/`                      | workspace members: `symcrys-next`, and the bindings (`symcrys-py`, `symcrys-wasm`) once they exist |

## Where things go

| What                                                                         | Where                                                            |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| The binding rules of the crate                                               | `GUIDE.md`                                                       |
| Way of working, process                                                      | this file                                                        |
| Purpose, use, build commands, release procedure                              | `README.md`                                                      |
| Changes per version                                                          | `CHANGELOG.md` (Keep a Changelog)                                |
| Supported versions, how to report a vulnerability                            | `SECURITY.md`                                                    |
| Open work, ideas, questions; reasons and history of decisions                | GitHub issues and pull requests                                  |
| Conventions (frames, settings, symbols, tolerances) with their print anchors | symcrys, `docs/conventions.md`; for a family symcrys lacks, `GUIDE.md` §2 |
| Deliberate differences in behaviour from symcrys                             | `tests/pins/DEVIATIONS.md`                                       |
| The symcrys version of `references/` and `tests/pins/`                       | `tests/pins/SOURCE.md`                                           |
| What a function or type does                                                 | its rustdoc comment in `src/`                                    |
| Agents that read only `AGENTS.md`                                            | `AGENTS.md`, a pointer to this file and `GUIDE.md`               |

A pull request that changes a rule or the process updates `GUIDE.md` or this file in the same pull
request. There is no folder of decision records: reasons live in issues and pull requests.

## Literature and sources

- `references/` and `tests/pins/` are the test oracle. Tables are not derived again from the
  primary PDFs unless the maintainer asks for it.
- The handling of literature is that of symcrys: its `CLAUDE.md`, "Literature and sources" (the
  Zotero collection, the sources to consult before a question of convention or group theory, where
  each source is and how its printed pages are counted, how print is read). A source cited here for
  the first time is added to the Zotero collection as described there.

## Following symcrys

- `tests/pins/SOURCE.md` records the symcrys version and commit from which `references/` and
  `tests/pins/` were taken, and the newest release whose changes were checked.
- **Before work on a larger change, and before each release** (or when asked): read symcrys's
  `CHANGELOG.md` since the recorded version, its entry points, `references/` and `api.pins.json`.
  A change there that touches the crate is taken over in a pull request of its own
  (`chore(sync): …`) that copies the new files, updates `SOURCE.md`, and adapts code and
  `DEVIATIONS.md`; the pull request lists each change of a pin with its reason.

## Making a change

The rules are in `GUIDE.md`; here the commands and the places in the code.

- **A test that fails before its fix** goes onto `main` marked: `#[should_panic(expected = "…")]`
  with the message of the failing assertion, and the issue in the name or in a comment. It passes
  while it fails; the fix that makes it pass turns it red ("note: test did not panic as expected"),
  and the pull request of the fix removes the mark.
- **Tests are named by what they check.** Names and comments in tests state the case and what holds
  for it, not where it came from ("what the review found", "before", "on 0.1.0"); a bare `(#N)` in
  a comment may name the issue. Once the mark of a test is removed, so is every note about it.
- **A new public function** of a point-group surface goes into the shared domain module and is
  re-exported by both surfaces, unless it exists for the crystal classes only. It gets a test
  against print or the pins of symcrys, and an entry in `CHANGELOG.md`.
- **A deviation from symcrys** gets its entry in `tests/pins/DEVIATIONS.md` and a test that shows it,
  in the same pull request.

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
- **Review by an independent agent** on every pull request, before it is merged or reported to
  the maintainer: an agent that does not know the work gets only repository, branch and purpose,
  and checks the diff for errors, edge cases, contradictions with `GUIDE.md` and this file, and
  domain claims against code and sources. Findings are verified, then fixed or answered, and listed in the pull request
  under "Review".
- **Merging.** A pull request that builds a block of the new implementation (a sub-issue of the
  epic "Target architecture", except the switchover), or that fixes a bug of
  `crates/symcrys-next` (its code, tests or benchmarks) recorded in an issue or adds the marked
  test of such a bug, is merged by Claude once CI is green on a branch up to date with `main` and
  every finding of the independent review is fixed; Claude reports it to the maintainer
  afterwards. It waits for the maintainer's OK instead when a finding is answered rather than
  fixed, when it raises a question of convention or design or leaves something open, when it adds
  or updates a dependency that the epic has not decided, or when it changes `GUIDE.md` or this
  file beyond a decision recorded in the epic, in the sub-issue of the block or in the issue of
  the bug. Every other pull request (the switchover, process, rules, releases, dependency updates)
  is merged only on the maintainer's explicit OK.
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
