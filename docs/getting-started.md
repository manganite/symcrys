# Getting started

## Installation

The crate and the two packages are not yet published on crates.io, PyPI and npm; until their first
release, each is built from a clone of the repository, which needs Rust. What else a build needs
is listed in the section "Development" of the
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

The package needs Python 3.10 or later and NumPy, which pip installs with it. In the clone:

```bash
python -m pip install ./crates/symcrys-py
```
````

````{tab-item} TypeScript
:sync: typescript

The package is an ES module for browsers, bundlers and Node 22.12 or later. In
`crates/symcrys-wasm` of the clone, `npm ci` and `npm run build` build it and `npm pack` packs it; the
project that uses it installs the archive:

```bash
npm install <clone>/crates/symcrys-wasm/symcrys-<version>.tgz
```
````
`````

## A first example

A crystal class is a [key of its family](families.md#keys), read from its Hermann–Mauguin symbol.
Its standard [setting](settings.md) answers the questions asked of the group in a basis: here the
[site symmetry](point-groups.md#site-symmetry) of the direction [110], whose orbit, the directions
⟨110⟩, has 12 members.

```{example} getting_started
```
