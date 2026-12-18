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
  PlaneLatticeSystem,
  PrimitiveTetragonalCell,
  RhombohedralCell,
  RhombohedralSetting,
  TripleHexagonalCell,
  UniqueAxis,
} from './cells.js';
export type { CellRestrictions } from './cells.js';
export { CartesianGroup, CartesianIdentified, CartesianOp, OrthogonalMatrix } from './cartesian.js';
export type { CartesianOperationDescription } from './cartesian.js';
export { CoordinateChange } from './change.js';
export { Coordinates } from './coordinates.js';
export { ConventionalDefect, GroupDefect, SymcrysError, ToleranceDefect } from './errors.js';
export type { SymcrysErrorData, SymcrysErrorKind, SymcrysErrorOf } from './errors.js';
export {
  AffineOperationDescription,
  DirectionElements,
  OperationDescription,
  SymmetryPosition,
} from './descriptions.js';
export type { AffineOperationKind, OperationKind, Sense } from './descriptions.js';
export { AsymmetricUnit, SymmetryElement, SymmetryElementKind } from './elements.js';
export type { Facet, Inequality } from './elements.js';
export { CrystalForm } from './forms.js';
export { AffineGroup, AffineIdentified, PointGroupMap } from './groups.js';
export { Hkil, Hkl, IndexForm, SymbolicIndices, Uvtw, Uvw } from './indices.js';
export {
  BlackWhitePointGroup,
  CrystalClass,
  FriezeGroup,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  PlaneGroup,
  PlanePointGroup,
} from './keys.js';
export type {
  AffineGroupKey,
  BlackWhitePointGroupSymbol,
  CatalogueKey,
  CrystalClassSymbol,
  FriezeGroupSymbol,
  LineGroupSymbol,
  LinePointGroupSymbol,
  MagneticGroupKey,
  MagneticPointGroupSymbol,
  PlaneGroupSymbol,
  PlanePointGroupSymbol,
  PointGroupKey,
} from './keys.js';
export { CellAngles, CellParameters, Lattice, PlaneCellParameters } from './lattice.js';
export type { DirectVector, ReciprocalVector } from './lattice.js';
export { SymOp } from './operations.js';
export type { AffineOp, PointOp } from './operations.js';
export { MagneticWyckoffPosition, WyckoffDistance, WyckoffPosition } from './positions.js';
export { Rational } from './rational.js';
export { FamilyGroupMap, Setting } from './setting.js';
export {
  IntrinsicSymmetry,
  MagneticTensorProperty,
  MagneticTensorSpec,
  Tensor,
  TensorForm,
  TensorKind,
  TensorRank,
  TensorSpec,
  TimeParity,
  VoigtFactor,
} from './tensors.js';
export { Identified, OrbitEntry, SiteSymmetry } from './sites.js';
export type { Direction, Point, Site } from './sites.js';
export { EPSILON, tolerances } from './tolerances.js';
export {
  CrystalFamily,
  CrystalFormType,
  CrystalSystem,
  Eigensymmetry,
  HhlCondition,
  LineCrystalFormType,
  PlaneCrystalFormType,
  PlaneCrystalSystem,
  TensorProperty,
} from './vocabulary.js';
export type { LatticeAxes } from './vocabulary.js';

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
