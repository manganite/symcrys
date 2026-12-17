// The entry for browsers, bundlers and CDNs: it fetches the WebAssembly module next to the
// generated glue and initialises it by a top-level `await`, so that every function is
// synchronous once the import has resolved.

import init from '../pkg/symcrys_wasm.js';
import { initialise } from './tolerances.js';

await init();
initialise();

export * from './symcrys.js';
