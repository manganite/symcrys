// The declarations of the groups of a caller as a caller imports them, checked by `tsc` under
// `strict`: what compiles, and with `@ts-expect-error`, what does not.

import {
  AffineGroup,
  AffineIdentified,
  CartesianGroup,
  CartesianIdentified,
  CartesianOp,
  CrystalClass,
  Hkl,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  OrthogonalMatrix,
  PlaneGroup,
  PlanePointGroup,
  PointGroupMap,
  Rational,
  SiteSymmetry,
  SymOp,
  Uvw,
} from 'symcrys';
import type {
  AffineOp,
  AffineOperationDescription,
  CartesianOperationDescription,
  Identified,
  MagneticTensorProperty,
  OperationKind,
  OrbitEntry,
  PointOp,
  Sense,
  TensorProperty,
} from 'symcrys';
import type { Equal } from './equal.js';

/** Cartesian operations: a value of its matrix and time reversal, generic in the kind of the
 * time reversal, which the constructor types from the value given. */
export const op = new CartesianOp([[0, -1], [1, 0]]);
export const opType: Equal<typeof op, CartesianOp> = true;
export const opKind: Equal<typeof op, CartesianOp<undefined>> = true;
export const magnetic = new CartesianOp([[-1]], { timeReversal: true });
export const magneticType: Equal<typeof magnetic, CartesianOp<boolean>> = true;
export const unreversed = new CartesianOp([[-1]], { timeReversal: false });
export const unreversedType: Equal<typeof unreversed, CartesianOp<boolean>> = true;
export const magneticReversal: Equal<ReturnType<typeof magnetic.timeReversal>, boolean> = true;
export const matrix: readonly (readonly number[])[] = op.matrix();
export const reversal: Equal<ReturnType<typeof op.timeReversal>, undefined> = true;
declare const chosen: boolean | undefined;
export const either = new CartesianOp([[1]], { timeReversal: chosen });
export const eitherType: Equal<typeof either, CartesianOp<boolean | undefined>> = true;
// An options value of the declared type, whose time reversal is optional, makes either kind.
declare const declared: { readonly timeReversal?: boolean | undefined };
export const fromDeclared = new CartesianOp([[1]], declared);
export const fromDeclaredType: Equal<typeof fromDeclared, CartesianOp<boolean | undefined>> = true;
declare const optional: { timeReversal?: boolean };
export const fromOptional: CartesianOp<boolean | undefined> = new CartesianOp([[1]], optional);
declare const wrong: { timeReversal?: number };
// @ts-expect-error: a time reversal is a boolean, also in an options value.
new CartesianOp([[1]], wrong);
// @ts-expect-error: the time reversal is an option of the options object, no argument of its own.
new CartesianOp([[1]], true);
// @ts-expect-error: a number is no options object.
new CartesianOp([[1]], 5);
// @ts-expect-error: nor is a string.
new CartesianOp([[1]], 'true');
// @ts-expect-error: nor is an array.
new CartesianOp([[1]], [true]);
// @ts-expect-error: the options have no option of another name.
new CartesianOp([[1]], { magnetic: true });
// An operation of either kind is compared with any other.
export const compared: boolean = op.equals(magnetic);
export const description: CartesianOperationDescription = op.describe({ tolerance: 1e-6 });
export const kind: OperationKind = description.kind;
export const axis: readonly number[] | undefined = description.axis;
export const sense: Sense | undefined = description.sense;
export const opJSON: { matrix: readonly (readonly number[])[]; timeReversal?: boolean } = op.toJSON();
export const opBack = CartesianOp.fromJSON(JSON.parse(JSON.stringify(op)));
export const opBackType: Equal<typeof opBack, CartesianOp<boolean | undefined>> = true;
// @ts-expect-error: a description is readonly.
description.n = 2;
// @ts-expect-error: the matrix is readonly.
matrix[0] = [1, 0];
// @ts-expect-error: the time reversal is a boolean.
new CartesianOp([[1]], { timeReversal: 1 });
// @ts-expect-error: an operation without time reversal is no operation of a magnetic group.
export const notMagnetic: CartesianOp<boolean> = op;
// @ts-expect-error: nor one of a magnetic group an operation without time reversal.
export const notPlain: CartesianOp = magnetic;

/** A Cartesian group: made once, of operations of a caller, of their kind. */
export const group = new CartesianGroup([op], { tolerance: 1e-6 });
export const groupType: Equal<typeof group, CartesianGroup<undefined>> = true;
export const ops = group.exactOperations();
export const opsType: Equal<typeof ops, readonly CartesianOp[]> = true;
export const magneticGroup = new CartesianGroup([magnetic, unreversed]);
export const magneticGroupType: Equal<typeof magneticGroup, CartesianGroup<boolean>> = true;
export const magneticOps: Equal<ReturnType<typeof magneticGroup.operations>, readonly CartesianOp<boolean>[]> = true;
export const magneticSite: Equal<
  ReturnType<typeof magneticGroup.siteSymmetry>,
  SiteSymmetry<readonly number[], CartesianOp<boolean>>
> = true;
export const deviation: number = group.maxDeviation() + group.operatorDeviation();
export const groupTolerance: number = group.tolerance();
export const groupJSON: Equal<ReturnType<typeof group.toJSON>, { operations: readonly CartesianOp[]; tolerance: number }> =
  true;
export const descriptions: readonly CartesianOperationDescription[] = group.describeOperations();
export const found:
  | CartesianIdentified<LinePointGroup>
  | CartesianIdentified<PlanePointGroup>
  | CartesianIdentified<CrystalClass>
  | CartesianIdentified<MagneticPointGroup>
  | undefined = group.pointGroup();
export const orientation: readonly (readonly number[])[] | undefined = found?.orientation();
export const site: SiteSymmetry<readonly number[], CartesianOp> = group.siteSymmetry([1, 0], { tolerance: 1e-3 });
export const siteSymmetryGroup:
  | CartesianIdentified<LinePointGroup>
  | CartesianIdentified<PlanePointGroup>
  | CartesianIdentified<CrystalClass>
  | CartesianIdentified<MagneticPointGroup>
  | undefined = site.pointGroup();
export const orbit: readonly OrbitEntry<readonly number[]>[] = group.orbit([1, 0]);
export const groupBack = CartesianGroup.fromJSON(JSON.parse(JSON.stringify(group)));
export const groupBackType: Equal<typeof groupBack, CartesianGroup<boolean | undefined>> = true;
// The properties of each kind of group, and of a group whose kind the type does not tell: of
// either kind (decision 3).
const plainProperties = group.allowedProperties();
const magneticProperties = magneticGroup.allowedProperties();
const eitherProperties = groupBack.allowedProperties();
export const allowedPropertiesTypes: [
  Equal<typeof plainProperties, readonly TensorProperty[]>,
  Equal<typeof magneticProperties, readonly MagneticTensorProperty[]>,
  Equal<typeof eitherProperties, readonly TensorProperty[] | readonly MagneticTensorProperty[]>,
] = [true, true, true];
export const read: CartesianIdentified<CrystalClass> = CartesianIdentified.fromJSON(CrystalClass, {});
// @ts-expect-error: a Cartesian group has no equality, as the crate has none.
group.equals(group);
// @ts-expect-error: the value held in the module is released by the garbage collector.
group.free();
// @ts-expect-error: the operations are CartesianOps.
new CartesianGroup([SymOp.identity(2)]);
// @ts-expect-error: a direction is an array of numbers.
group.siteSymmetry(new Uvw(1, 0));
// @ts-expect-error: the identification is made by the crate.
new CartesianIdentified();

/** The Cartesian operations, generators and group of a setting of a point group. */
const cubic = CrystalClass.of('m-3m').standardSetting();
export const cubicOps: readonly CartesianOp[] = cubic.cartesianOperations();
export const cubicGenerators = cubic.cartesianGenerators();
export const cubicGeneratorsType: Equal<typeof cubicGenerators, readonly CartesianOp[]> = true;
export const cubicGroup: CartesianGroup = cubic.cartesianGroup();
// @ts-expect-error: the Cartesian group is one of a point group.
PlaneGroup.of('p2').standardSetting().cartesianGroup();
// @ts-expect-error: as are its Cartesian operations.
LineGroup.of('pm').standardSetting().cartesianOperations();
// @ts-expect-error: and its Cartesian generators.
PlaneGroup.of('p2').standardSetting().cartesianGenerators();

/** An orthogonal matrix, checked once. */
export const turn: OrthogonalMatrix = new OrthogonalMatrix([[0, -1], [1, 0]], { tolerance: 1e-9 });
export const proper: boolean = turn.isProper() && turn.equals(OrthogonalMatrix.fromJSON(turn.toJSON()));

/** A group with translations of a caller. */
const p4mm = PlaneGroup.of('p4mm').standardSetting();
export const affine: AffineGroup = new AffineGroup(p4mm.operations());
export const reduced: readonly AffineOp[] = affine.reducedOperations();
export const complete: boolean = affine.isComplete() && affine.equals(AffineGroup.fromJSON(affine.toJSON()));
export const affineDescriptions: readonly AffineOperationDescription[] = affine.describeOperations();
export const pointGroup: Identified<CrystalClass> | Identified<PlanePointGroup> | Identified<LinePointGroup> =
  affine.pointGroup();
export const spaceGroup: AffineIdentified<PlaneGroup> | AffineIdentified<LineGroup> = affine.spaceGroup();
export const exact: SiteSymmetry<readonly Rational[], AffineOp> = affine.siteSymmetry([Rational.ZERO, Rational.ZERO]);
export const float: SiteSymmetry<readonly number[], AffineOp> = affine.siteSymmetry([0, 0], { tolerance: 1e-6 });
export const exactOrbit: readonly OrbitEntry<readonly Rational[]>[] = affine.orbit([Rational.ZERO, Rational.ZERO]);
export const readAffine: AffineIdentified<PlaneGroup> = AffineIdentified.fromJSON(PlaneGroup, {});
// @ts-expect-error: an exact point is decided exactly, without a tolerance.
affine.siteSymmetry([Rational.ZERO, Rational.ZERO], { tolerance: 1e-6 });
// @ts-expect-error: the operations of a group with translations are affine.
new AffineGroup(cubic.operations());
// @ts-expect-error: an AffineIdentified is one of a group with translations.
AffineIdentified.fromJSON(CrystalClass, {});

/** The map of a group onto its point group. */
export const map: PointGroupMap = p4mm.pointGroupMap();
export const mapped: PointGroupMap = affine.pointGroupMap();
export const mapSite: SiteSymmetry<Hkl, PointOp> = map.siteSymmetry(new Hkl(1, 0));
export const mapOrbit: readonly OrbitEntry<Uvw>[] = map.orbit(new Uvw(1, 1));
export const pointOps: readonly PointOp[] = map.operations();
export const coset: readonly number[] = map.coset(0);
export const same: boolean = map.equals(PointGroupMap.fromJSON(map.toJSON())) && map.correspondence().length > 0;
// @ts-expect-error: the map is one of a group with translations.
cubic.pointGroupMap();
// @ts-expect-error: the map answers the questions of directions, not of points.
map.siteSymmetry([0, 0]);
// @ts-expect-error: the map is given by the crate.
new PointGroupMap();
