// The API of the package over the native module (GUIDE.md §5, "Bindings"), typed against the
// declarations that wasm-bindgen generates for it. The entries `index.ts` and `node.ts`
// initialise the module and export this one.

import * as native from '../pkg/symcrys_wasm.js';

/**
 * The version of the package, which is that of the crate `symcrys`.
 *
 * @example
 * ```ts
 * import { version } from 'symcrys';
 *
 * const current: string = version(); // as '0.1.0'
 * ```
 */
export function version(): string {
  return native.version();
}
