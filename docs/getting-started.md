# Getting started

## Installation

The crate and the two packages are not yet published on crates.io, PyPI and npm; until their first
release, each is built from the repository. The tools that the builds need are listed in the
section "Development" of the
[README of the repository](https://github.com/manganite/symcrys_rust#development).

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

In `Cargo.toml`:

```toml
[dependencies]
symcrys = { git = "https://github.com/manganite/symcrys_rust" }
```
````

````{tab-item} Python
:sync: python

The package needs Python 3.10 or later and NumPy. In a clone of the repository:

```bash
cd crates/symcrys-py
python -m pip install maturin
maturin build --release --out dist
python -m pip install dist/symcrys-*.whl
```
````

````{tab-item} TypeScript
:sync: typescript

The package is an ES module for browsers, bundlers and Node 22.12 or later. In a clone of the
repository:

```bash
cd crates/symcrys-wasm
npm ci
npm run build
npm pack
```

and in the project that uses it, `npm install <path>/symcrys-<version>.tgz`.
````
`````

## A first example

A crystal class is a key of its family, read from its Hermann–Mauguin symbol. Its standard setting
answers the questions asked of the group in a basis: here the site symmetry of the direction
[110], whose orbit, the directions ⟨110⟩, has 12 members.

```{example} getting_started
```
