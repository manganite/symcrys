// The entry for browsers, bundlers and CDNs: it fetches the WebAssembly module next to the
// generated glue and initialises it by a top-level `await`, so that every function is
// synchronous once the import has resolved.

import init from '../pkg/symcrys_wasm.js';
import { initialise } from './tolerances.js';

await init();
initialise();

/**
 * Crystallographic symmetry in one, two and three dimensions, following the International Tables
 * for Crystallography; ITA is its Volume A, 6th edition (2016).
 *
 * The conventions, each with its source, are stated in {@link
 * https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md | the conventions of the
 * package}; those of the lattices and cells in its sections "Classifications", "Changes of
 * coordinates", "Cartesian frame" and "Metric of a cell".
 *
 * @packageDocumentation
 */
export * from './symcrys.js';
