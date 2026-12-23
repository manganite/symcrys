# Audits

The audits keep the crate on the systematics of `GUIDE.md` §4 and its bindings on their rules. They
run when the maintainer asks; the first release, 0.18.0, is preceded by one. Each runs as an
independent read-only agent on `src/` (the fourth on `crates/`) with its brief and reports with
file:line evidence and figures, which go to the epic of the plan, to the pull request of the
release, or, for an audit on request, to an issue of its own; the previous audit is the newest of
these. A finding is fixed in a pull request of its own or recorded in an issue; a candidate that
breaks no rule (a fast path that `GUIDE.md` §4 allows, a line of the allowlist) is answered in the
report with its reason. Each audit also counts, in its area, the special cases without a stated
technical reason (`GUIDE.md` §4, "One scheme for every case of a kind").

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
  before and after (`changes.md`, "Timings").
