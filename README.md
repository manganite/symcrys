# symcrys

Crystallographic symmetry in Rust, following the _International Tables for Crystallography_ (ITC). A
group read from its Hermann–Mauguin symbol has its settings, operations and symbols; from these the
crate computes Wyckoff positions, site symmetry and orbits, symmetry elements, crystal forms,
changes of coordinates and the forms of property tensors. Operations in a lattice basis are exact:
integer matrices with rational translations.

The families of groups that symcrys reads from their symbols:

- in space, the 32 crystal classes and the 122 magnetic point groups;
- in the plane, the 10 plane point groups, the 17 plane groups and the 7 frieze groups;
- in one dimension, the 2 point groups and the 2 space groups.

A group can also be given by its operations: a line, plane or space group as an `AffineGroup`, which
gives its point group and the site symmetry and orbits of points, and a point group of space in any
orientation as a `CartesianGroup`, which gives the forms of its tensors and the site symmetry and
orbits of directions. The space, rod and layer groups and the magnetic groups with translations have
no symbols, settings or Wyckoff positions here, and a space group given by its operations is not
identified as one of the 230 types.

The library also exists for [Python](crates/symcrys-py/README.md) and
[TypeScript](crates/symcrys-wasm/README.md), with an API in the idiom of each language.

## Installation

```sh
cargo add symcrys
```

The crate needs Rust 1.88 or later and has no required dependencies. The feature `serde` implements
`Serialize` and `Deserialize` for the value types.

## Example

The Wyckoff positions of the plane group `p4gm`, computed from its operations: the multiplicity and
letter of each, its site symmetry and the first of its coordinates, as ITC prints them (Vol. A,
2016, p. 187).

```rust
use symcrys::plane_groups::PlaneGroup;

fn main() -> Result<(), symcrys::Error> {
    let setting = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let rows: Vec<String> = setting
        .wyckoff_positions()
        .iter()
        .map(|p| {
            let place = format!("{}{}", p.multiplicity(), p.letter());
            format!("{place} {} {}", p.site_symmetry_symbol(), p.coordinates()[0])
        })
        .collect();
    assert_eq!(
        rows,
        ["8d 1 x,y", "4c ..m x,x+1/2", "2b 2.mm 1/2,0", "2a 4.. 0,0"]
    );
    Ok(())
}
```

## Documentation

- **Guide**: [the documentation site](https://manganite.github.io/symcrys/), from
  [Getting started](https://manganite.github.io/symcrys/getting-started.html) on, with every example
  in Rust, Python and TypeScript.
- **Reference**: [docs.rs](https://docs.rs/symcrys), the rustdoc of the crate, which says what each
  item gives.
- **Conventions**: [the frames, settings, symbols and tolerances](https://manganite.github.io/symcrys/conventions.html)
  with their print sources.

## Development

The oldest supported Rust is `rust-version` in `Cargo.toml`. The gates, as CI runs them on every
pull request:

```bash
cargo fmt --all -- --check                                           # fmt
cargo clippy --workspace --all-targets --all-features -- -D warnings # clippy
cargo test --workspace --no-default-features                         # test (includes tests/wording.rs)
cargo test --workspace --all-features                                # test (all features)
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --document-private-items
                                           # doc: public and private items
cargo package --locked -p symcrys          # package: the published crate builds alone
                                           #   (add --allow-dirty on uncommitted changes)
cargo +<nightly> rustdoc -p symcrys --lib --all-features --locked -- -Z unstable-options \
  --output-format json --document-hidden-items
cargo test --test api_mapping_audit -- --ignored  # mapping: the public API, read from the JSON of
                                           #   rustdoc, against crates/MAPPING.md
cargo +<rust-version> test --workspace --all-features --locked       # msrv
cargo +<rust-version> check -p symcrys-py -p symcrys-wasm --all-features --locked
                                           #   and the bindings, tested in their languages
                                           #   (symcrys-wasm's conversions by the line above)
cargo bench                                # timings of the heavy calls (benches/), each case in
                                           #   a fresh process; not a gate
```

The gate `mapping` reads the JSON output of rustdoc, which only a nightly toolchain writes, in the
version of its format that the test reads: `<nightly>` is the toolchain pinned in
`tests/api_mapping_audit.rs` (`TOOLCHAIN`) and in the job `gates` of `.github/workflows/ci.yml`
(`RUSTDOC_NIGHTLY`). The test reads the JSON from the target directory of Cargo
(`CARGO_TARGET_DIR`, or `target`), or from the path in `SYMCRYS_RUSTDOC_JSON`. After a change of
the keys or enumerations of the crate, `SYMCRYS_WRITE_MEMBERS=1 cargo test --test
api_mapping_audit` writes `crates/members.txt`, their members, which the tests of the bindings
read, `npm run members` in `crates/symcrys-wasm` writes their unions into the layer in
TypeScript, which the build checks, and `python scripts/members.py` in `crates/symcrys-py` writes
the members and the unions of the symbols of the keys into the modules of the Python package, which
its tests check.

The gates `wasm` and `python` build and test the bindings, each from the root of the checkout. The
npm package, `wasm`, needs the Rust target `wasm32-unknown-unknown`, Node, and the wasm-bindgen CLI
of the version that `Cargo.lock` holds for `wasm-bindgen`
(`cargo install wasm-bindgen-cli --version <version> --locked`):

```bash
cd crates/symcrys-wasm
npm ci                                     # the tools (TypeScript, the types of Node, Vite)
cargo clippy -p symcrys-wasm --target wasm32-unknown-unknown --all-targets --locked -- -D warnings
npm run build                              # the module (profile `wasm`) and its glue in pkg/,
                                           #   the unions of ts/ checked against members.txt,
                                           #   then the layer in TypeScript (ts/) compiled by
                                           #   tsc into dist/
npm test                                   # node --test: the API, the declarations against the
                                           #   exports, the examples of the docs, of the
                                           #   package's README and of the guide of the site (the
                                           #   files of an application in it compiled), the
                                           #   package against crates/MAPPING.md, the size of the
                                           #   module against its budget
npm run typecheck                          # tsc on a caller of the declarations
npm run test:package                       # tsc and node --test on the packed tarball, installed
npm run test:browser                       # the packed tarball in a headless Chrome or Chromium,
                                           #   bundled by Vite and unbundled (`CHROME` names
                                           #   another browser of the kind)
npm run benchmark -- --runs 3              # not a gate: the calls of the groups of a caller and
                                           #   small calls of a setting with the JIT warm timed,
                                           #   each case in fresh processes (scripts/benchmark.mjs)
```

The Python package, `python`, in a virtual environment of Python 3.10 (CI runs the latest Python
as well):

```bash
cd crates/symcrys-py
python -m pip install --group dev          # maturin, pytest, mypy (pip 25.1 or later)
rm -rf ../../target/wheels                 # so that the next line builds the one wheel there
maturin build --release --locked --out ../../target/wheels
python -m pip install --force-reinstall ../../target/wheels/symcrys-*.whl
python -m pytest                           # with the package against crates/MAPPING.md, the
                                           #   examples of the docs, of the package's README and
                                           #   of the guide of the site
python -m mypy --strict python tests scripts ../../docs/examples
python -m mypy.stubtest symcrys            # the stubs against the native module
python scripts/benchmark.py --runs 3       # not a gate: the calls of the groups of a caller, of
                                           #   the tensors and small calls of a setting timed, each
                                           #   case in fresh processes; --symcrys PYTHON times those
                                           #   of symcrys 0.17.0 installed for that interpreter
```

maturin builds the Python package. A plain `cargo build` of `symcrys-py` (or of the workspace) links
the native module against libpython and needs Python's development library; no gate runs it. The
workflow `wheels` (`.github/workflows/wheels.yml`) builds and tests the source distribution and the
wheel of each platform the package is published for, Linux in the manylinux container of its
architecture (`maturin build --release --locked --manylinux 2_28`).

The documentation site, `docs`, is the page of the project with the guide (Sphinx, `docs/conf.py`)
and beside it a reference for each language, made by the tool of that language; that of Python is a
Sphinx project of its own (`docs/python/conf.py`), whose pages are written from the package as
installed (`docs/_ext/python_pages.py`). One command builds them all. The site is built from the
checkout with the two packages built as above and the tools of the site, which are no dependencies
of the crate or of its packages: those in Python at the versions of `docs/requirements.txt`, in a
virtual environment of the latest Python into which the wheel of the Python package and mypy of its
group `dev` are installed as well, and those in TypeScript of `docs/package.json`, which link the
npm package of the checkout. The examples of the guide, `docs/examples/<name>.rs`, `.py` and `.ts`,
are run while the site is built, which fails where the three print different texts, and checked by
the tools of their languages in the gates `test` and `clippy` (the binaries of the package
`symcrys-guide` of `docs/examples/Cargo.toml`, run by its test `examples`), `python` and `wasm`
(above):

```bash
python -m pip install -r docs/requirements.txt  # Sphinx, MyST, sphinx-design, numpydoc, the themes
                                           #   Furo and pydata-sphinx-theme, docutils stubs
python -m pip install --group crates/symcrys-py/pyproject.toml:dev  # mypy
python -m pip install --force-reinstall target/wheels/symcrys-*.whl
python -m mypy --strict docs/_ext docs/conf.py  # docs: the code of the site
python -m mypy --strict docs/_ext docs/python/conf.py  #   (a run for each of the two conf.py)
npm ci --prefix docs                       # tsc and TypeDoc, after `npm run build` of the package
sphinx-build -W --keep-going -b html -d docs/_build/doctrees docs docs/_build/html
                                           # docs: the pages, every example run, and the
                                           #   references: of the crate (rustdoc, under rust/), of
                                           #   the Python package (Sphinx, under python/) and of the
                                           #   npm package (TypeDoc, under ts/); every reference and
                                           #   link resolves
```

The build reads the inventories of the references of Python and NumPy that its annotations link from
`docs/_inventories/` and needs no network; with a new version of Python or NumPy to link,
`curl -fL -o docs/_inventories/<name>.inv <base URL>/objects.inv` refreshes one, from the base URL of
`INVENTORIES` in `docs/_ext/project_site.py`, which names the version. The links between the parts
of the site are relative, so that a build is read in place, from a server or from its files: where a
source can name a page by its published address only, as the bar above rustdoc does
(`docs/rustdoc/`), the build makes the link relative (`docs/_ext/references.py`). CI keeps the build
of each run as its artefact `site`; the workflow `release` publishes that of a release.

The rules for everyone who works here, human or agent: [`AGENTS.md`](AGENTS.md); those for code and
documentation: [`GUIDE.md`](GUIDE.md); how a release is made:
[`docs/process/releases.md`](docs/process/releases.md).

## Licence

[MIT](LICENSE) © 2026 Thomas Lottermoser
