# Gates and CI

**Gates**, run by CI on every pull request for the whole workspace, job `gates` on stable Rust:
`fmt`, `clippy`, `test`, `test (all features)`, `doc` (public and private items), `package` (the
published crate `symcrys`) and `mapping` (the public API of the crate against `crates/MAPPING.md`;
the step runs on stable but for the JSON output of rustdoc, which the pinned toolchain
`nightly-2026-12-15` writes, `RUSTDOC_NIGHTLY` of the job and `TOOLCHAIN` of
`tests/api_mapping_audit.rs`); job `msrv`: build and test with the `rust-version` of `Cargo.toml`;
job `wasm`: the npm package built and tested in Node, from the checkout and as installed from its
tarball (there also on the oldest Node that `engines` names), and the tarball loaded in a headless
Chrome, bundled by Vite and unbundled, where it answers as in Node; its layer in TypeScript compiled
by `tsc` under `strict` against the declarations that wasm-bindgen generates, its declarations
checked with a caller of them, compared with the exports of the module and their examples run, both
against `crates/MAPPING.md`, and the module against its budget of size, 4 MiB (`crates/MAPPING.md`,
decision 18); job `python`: the wheel built and installed into Python 3.10 and the latest Python,
each checked by `pytest` (the package against `crates/MAPPING.md` and the examples of its
documentation included), `mypy --strict` and `stubtest`; job `docs`: the code of the site checked by
`mypy --strict`, the documentation site built from the checkout with both packages, the page of the
project and the reference of each language, every example of the guide run, the outputs of its three
languages compared, every public item of the Python package found in its reference, and every
cross-reference (`nitpicky`, warnings as errors) and every link of a page, in all parts, to a file of
the site resolved, kept as an artefact of the run, which the workflow `release` publishes. The examples of the guide (`docs/examples/`) are checked by the
tools of their languages in the gates of those, each failing on a failure or a word on the standard
error: Rust by `clippy` and `test` (the package `symcrys-guide`), Python by `pytest` and `mypy
--strict` in `python`, TypeScript by `tsc` under `strict` and Node in `wasm`. A report names all
eleven with their result, a skipped one as skipped. Not gates: `coverage` (a report of untested
paths, no percentage to reach), run on demand, and `wheels` (the wheel of the Python package for
each platform it is published for, built and tested there, and its source distribution, nothing
published), run on demand, for a release and on a pull request that changes the Python package, the
crate (`src/`, `Cargo.toml`, `Cargo.lock`), `crates/MAPPING.md` or `crates/members.txt`, the
transcriptions of print (`references/`), the Python examples of the guide (`docs/examples/*.py`),
the licence or the workflow itself. The commands: `README.md`, "Development".

**CI** runs on every pull request and every push to `main`, and on demand; a newer push cancels the
run it makes obsolete. `msrv` runs locally only where that toolchain is installed. A pull request is
merged only up to date with `main`, so that its run already tested the merged code. `coverage`,
`wheels` and `release` (`releases.md`) are workflows of their own.

**The ruleset `main`** protects the default branch: no deletion and no force push; changes only
through a pull request, merged with a merge commit (squash and rebase merges are off); the checks
`gates`, `msrv`, `wasm`, `python` and `docs` green on a branch up to date with `main`. Head branches
are deleted after the merge. Administrators may bypass it through a pull request only; Claude,
working with the maintainer's access, does not.
