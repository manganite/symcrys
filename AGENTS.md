# symcrys (Rust)

The crate `symcrys`, a library for building applications that work with crystallographic
symmetry, with its Python and npm packages of the same name. Everything else about it is in
[`README.md`](README.md).

This file is the source of the rules for everyone who works here, human or agent. Where another
document disagrees on process, this one wins. The rules of symcrys, the predecessor, and of the
applications do not hold here, except where a file here links to a section of them.

## Commands

| What                              | Command                                                                   |
| --------------------------------- | ------------------------------------------------------------------------- |
| Format, lint                      | `cargo fmt --all`; `cargo clippy --workspace --all-targets --all-features -- -D warnings` |
| Test                              | `cargo test --workspace --all-features`                                   |
| Documentation of the crate        | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --document-private-items` |
| npm package (`crates/symcrys-wasm`) | `npm ci && npm run build && npm test && npm run typecheck`              |
| Python package (`crates/symcrys-py`) | `maturin build`, install the wheel, `python -m pytest`                 |

Every gate with its options, the site and the benchmarks: [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Rules that always hold

- Conversation in German; everything in the repository in English.
- **ITC is the one convention, and print is the authority.** An expected value of a test of
  correctness comes from print or from a derivation calibrated against it, never from the crate and
  never from an application. A file of `references/` changes only by transcription from print or
  correction against it; the pins of `tests/pins/` are never edited.
- **One algorithm, generic in the dimension and the lattice,** for every family. No code of one
  dimension or one family without a mathematical reason; `tests/architecture.rs` checks it, and its
  allowlist grows only with the maintainer's consent.
- **Exact data are authoritative.** Integer arithmetic on a caller's data is checked; no panic on
  public input, no `unsafe`, no I/O. A wrong input is an error, never a silent answer.
- **A binding computes nothing.** A change of the public API of the crate changes both bindings,
  `crates/MAPPING.md` and `CHANGELOG.md` in the same pull request.
- **A new runtime dependency** of the crate, optional or not, or of a binding only with the
  maintainer's consent.
- **The current state only, in neutral words:** documentation, comments and rules state what holds,
  without persons, dates or history, and without issue numbers in what users read
  (`tests/wording.rs`).
- **symcrys**, the predecessor in TypeScript and Python, is followed in two things only: the
  transcriptions of `references/` and the pins, a regression test of results. That it does something
  is no reason. A bug found in it is not copied; it is reported to the maintainer.
- The repository is public: nothing private. On the maintainer's computer commit and tag with
  `git config user.email 6277652+manganite@users.noreply.github.com`; GitHub rejects the private
  address (GH007).

## Read when needed

| Before                                                                               | Read                                                                                                             |
| ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------- |
| changing code, a test, documentation or the API, or working on an item of a plan     | [`GUIDE.md`](GUIDE.md), the binding rules, and [`docs/process/changes.md`](docs/process/changes.md)              |
| a question of convention or group theory, citing a source or transcribing print      | [`docs/process/conventions.md`](docs/process/conventions.md) and `docs/process/changes.md`, "Literature and sources"             |
| changing a binding                                                                   | `GUIDE.md` §5, "Bindings", and [`crates/MAPPING.md`](crates/MAPPING.md)                                          |
| changing a workflow, or reporting on the gates                                       | [`docs/process/gates.md`](docs/process/gates.md)                                                                 |
| a release                                                                            | [`docs/process/releases.md`](docs/process/releases.md)                                                           |
| an audit                                                                             | [`docs/process/audits.md`](docs/process/audits.md)                                                               |
| working in a cloud session (claude.ai)                                               | [`docs/process/cloud.md`](docs/process/cloud.md)                                                                 |

## Where things are, and where they go

| What                                                                | Where                                            |
| ------------------------------------------------------------------- | ------------------------------------------------ |
| The crate: private generic layers, public families and `lattices`   | `src/`; what an item does, in its rustdoc        |
| The bindings                                                        | `crates/symcrys-py`, `crates/symcrys-wasm`       |
| Tests; pins and fixtures of symcrys with their version (`SOURCE.md`) | `tests/`, `tests/pins/`                          |
| Transcriptions of print, read by the tests                          | `references/`                                    |
| Benchmarks                                                          | `benches/`                                       |
| The guide of the site and its examples                              | `docs/`, `docs/examples/`                        |
| Conventions with their print anchors                                | `docs/process/conventions.md`                    |
| Their overview for users, without anchors                           | `docs/conventions.md`                            |
| Differences in computed results from symcrys                        | `tests/pins/DEVIATIONS.md`                       |
| The public API in the bindings, with exclusions and reasons         | `crates/MAPPING.md`                              |
| The packages: what they give, with figures, installation, one example | `README.md` of the crate and of each package     |
| Building and checking; the logo and the figures                     | `CONTRIBUTING.md`; `docs/logo/`, `docs/readme/`  |
| How symcrys is cited                                                | `CITATION.cff`                                   |
| Changes per version                                                 | `CHANGELOG.md`                                   |
| Supported versions, reporting a vulnerability                       | `SECURITY.md`                                    |
| The binding rules of the crate; the process                         | `GUIDE.md`; this file and the rest of `docs/process/` |
| Open work, ideas, questions; reasons of decisions                   | issues and pull requests                         |
| The plan of a larger piece of work                                  | its `epic` issue                                 |
| The figures of an audit                                             | where `docs/process/audits.md` says              |

Each thing has one place and is linked elsewhere. No TODO, STATUS or BACKLOG files, and no folder of
decision records.

## Way of working

- Ask when something is unclear; say so when you do not know. Precise, verifiable, to the point.
  Proposals are welcome.
- The maintainer is the domain authority. A question that would change the plan, a rule, a
  convention or the design goes to the maintainer with options and a recommendation, before the
  work. The answer becomes a rule in `GUIDE.md` or a convention in `docs/process/conventions.md`,
  worded as what holds; the discussion stays in the issue.
- An issue labelled `idea` is not commissioned: it is implemented only on the maintainer's word.
- **One pull request, one item**, named with its criteria. What turns up on the way becomes an
  issue. A pull request that changes a rule changes its file too.
- Never commit to `main`: a short-lived branch (`feature/`, `fix/`, `refactor/`, `docs/`, `chore/`,
  `audit/`, `test/`, `perf/`), Conventional Commits, a pull request, a merge commit (no squash).
- The gates run locally before a push, as far as the local toolchains allow; a branch is pushed once
  per round of work or review.
- **Merging, releases, tags and publishing only on the maintainer's OK.** A pull request is reported
  as ready once CI is green on a branch up to date with `main` and its review is done. Claude does
  not use the bypass of the ruleset.
- Commits end with `Co-Authored-By: …`, in sessions with a link (claude.ai) also with
  `Claude-Session: …`.

## Review before a pull request is handed over

When in doubt, the higher tier.

| Tier     | Here | Check |
| -------- | ---- | ----- |
| None     | typos, wording, updates of development tools and of actions | CI only |
| Normal   | tests, examples, tools, texts of the guide, updates of dependencies that a package ships, refactoring and performance without a change of results or of the API | one review of the diff (`/code-review medium` in Claude Code) |
| Thorough | computed results, the public API, bindings, errors and tolerances, conventions and `references/`, rules, workflows and releases, deleting or moving content | an independent agent given only repository, branch, purpose and the item of the plan, or `/code-review high` |

- The change is reviewed, not the project (`git diff main...HEAD`): findings are about what it
  causes or breaks; what was already there becomes an issue. A follow-up review starts at the last
  reviewed commit, noted in the pull request.
- A thorough review checks first the systematics of `GUIDE.md` §4, and for a binding §5,
  "Bindings"; then special cases without a stated technical reason, errors, edge cases,
  contradictions with the rules, and domain claims against code and print. A difference from symcrys
  alone is no finding.
- Findings are verified, then fixed or answered, and listed in the pull request under "Review".
- Audits of the whole crate are no part of a review (`docs/process/audits.md`).
