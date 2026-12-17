// The entry for Node: it reads the WebAssembly module from the file next to the generated glue
// and initialises it synchronously. It has no top-level `await`, so that `require` loads it as
// well as `import`.

import { readFileSync } from 'node:fs';
import { initSync } from '../pkg/symcrys_wasm.js';
import { initialise } from './tolerances.js';

initSync({ module: readFileSync(new URL('../pkg/symcrys_wasm_bg.wasm', import.meta.url)) });
initialise();

export * from './symcrys.js';
