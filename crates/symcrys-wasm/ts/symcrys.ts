// The API of the package over the native module (GUIDE.md §5, "Bindings"), typed against the
// declarations that wasm-bindgen generates for it. The entries `index.ts` and `node.ts`
// initialise the module and export this one.

import * as native from '../pkg/symcrys_wasm.js';

export {
  BodyCentredTetragonalCell,
  BravaisLattice,
  CellAngle,
  CellChoice,
  CellParameter,
  CentredCubicCell,
  CentredOrthorhombicCell,
  HexagonalCell,
  LatticeCell,
  LatticeSystem,
  MonoclinicCell,
  OrthorhombicSetting,
  PlaneBravaisLattice,
  PrimitiveTetragonalCell,
  RhombohedralCell,
  RhombohedralSetting,
  TripleHexagonalCell,
  UniqueAxis,
} from './cells.js';
export type { CellRestrictions } from './cells.js';
export { CoordinateChange } from './change.js';
export { Coordinates } from './coordinates.js';
export { ConventionalDefect, GroupDefect, SymcrysError, ToleranceDefect } from './errors.js';
export { Hkil, Hkl, IndexForm, SymbolicIndices, Uvtw, Uvw } from './indices.js';
export { CellAngles, CellParameters, Lattice, PlaneCellParameters } from './lattice.js';
export type { DirectVector, ReciprocalVector } from './lattice.js';
export { Rational } from './rational.js';
export { EPSILON, tolerances } from './tolerances.js';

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
