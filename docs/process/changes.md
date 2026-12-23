# Changes

How a change is made; the rules it keeps are in [`GUIDE.md`](../../GUIDE.md).

## In the code

- **Critical engineering, not translation.** An algorithm is verified mathematically and against
  `references/`. A bug, an edge case that is not handled or a weak design found in symcrys is not
  copied: it is reported to the maintainer with options, and, once confirmed, as an issue in
  symcrys.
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
  shrink; they are empty.
- **Timings.** A change in the code of a call that a case of `benches/timings.rs` times runs that
  case before and after the change (`cargo bench --bench timings -- --case N`, N its place in the
  list of cases from 0), alternating, until each difference is within the scatter of the runs or
  stands out of it, and states the result in the pull request. A case that becomes slower beyond
  its scatter is a timing given up: a question for the maintainer (`GUIDE.md` §4, "One cache per
  kind of result").
- **A difference in a computed result from symcrys**, beyond rounding as the head of
  `tests/pins/DEVIATIONS.md` states it, gets its entry there and a test that shows it, in the same
  pull request.
- **Architecture tests** (`tests/architecture.rs`, `GUIDE.md` §4) run in the gate `test`. No line is
  added to their allowlist and no reason of an entry is changed without the maintainer's consent,
  except the same code listed anew where a change edits or moves a listed line; removing a line
  needs no consent. Code that a change writes is generic or has a mathematical reason that the
  maintainer accepts: where an item can go on only by writing code of a fixed dimension without one,
  it stops and goes to the maintainer (as a question that would change the plan). A change that
  widens the patterns of the test makes the lines they newly match generic in the same pull request,
  or lists them with the maintainer's consent; where that needs a plan of its own, the widening
  waits for it. A change that narrows the patterns or removes a check needs the maintainer's OK.

## Following a plan

Larger work follows a plan: an `epic` issue with phases, each with its items and the criteria by
which it is accepted, built on the systematics of `GUIDE.md` §4. Work outside a plan is a pull
request for an issue, which then stands in place of the item and of the epic.

- **One pull request, one item of the plan**, which it names with its criteria. A question of detail
  that the plan and the rules answer is decided within them; one they do not answer becomes an issue
  linked to the epic and is not solved on the way.
- **A question that would change the plan, a rule or a convention stops the item.** It goes to the
  maintainer with the options and a recommendation; work on the item resumes with the answer.
  Items that do not depend on the question go on.
- **The next phase** begins on the maintainer's OK.

## Literature and sources

- `references/` is the test oracle; `tests/pins/` is a regression test of results (`GUIDE.md` §6).
  Tables are not derived again from the primary PDFs unless the maintainer asks for it.
- The handling of literature is that of the predecessor: its
  [`CLAUDE.md`](https://github.com/manganite/symcrys-ts/blob/main/CLAUDE.md), "Literature and
  sources", the one section of that file that holds here (the Zotero collection, the sources to
  consult before a question of convention or group theory, where each source is and how its printed
  pages are counted, how print is read). A source cited here for the first time is added to the
  Zotero collection as described there.
