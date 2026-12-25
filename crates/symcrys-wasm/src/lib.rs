//! The native module of the npm package `symcrys`, built with wasm-bindgen.
//!
//! It converts at the boundary and computes nothing of its own (GUIDE.md §5, "Bindings"); the
//! modules in TypeScript (`ts/`, compiled to `dist/`) initialise it and are the API of the package.
//! Each function here serves one function of that layer and names it in its errors (`boundary`).

mod affine;
mod analyses;
mod arrays;
mod boundary;
mod cartesian;
mod cells;
mod change;
mod conversion;
mod defects;
mod directions;
mod elements;
mod flat;
mod groups;
mod indices;
mod keys;
mod lattice;
mod names;
mod objects;
mod operations;
mod points;
mod rational;
mod settings;
mod tensors;
mod tolerances;
mod vectors;
mod vocabulary;

use wasm_bindgen::prelude::wasm_bindgen;

/// The version of the package, which is that of the crate `symcrys`.
#[wasm_bindgen]
#[must_use]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
