// The API of the package over the native module (GUIDE.md §5, "Bindings"), typed against the
// declarations that wasm-bindgen generates for it. The entries `index.ts` and `node.ts`
// initialise the module and export this one.

import * as native from '../pkg/symcrys_wasm.js';

export { ConventionalDefect, GroupDefect, SymcrysError, ToleranceDefect } from './errors.js';
export { Rational } from './rational.js';

/**
 * The version of the package, which is that of the crate `symcrys`.
 *
 * @example
 * ```ts
 * import { version } from 'symcrys';
 * import manifest from 'symcrys/package.json' with { type: 'json' };
 *
 * version() === manifest.version; // => true
 * ```
 */
export function version(): string {
  return native.version();
}
