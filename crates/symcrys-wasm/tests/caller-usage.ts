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
  OperationKind,
  OrbitEntry,
  PointOp,
  Sense,
} from 'symcrys';

/** Cartesian operations: a value of its matrix and time reversal. */
export const op: CartesianOp = new CartesianOp([[0, -1], [1, 0]]);
export const magnetic: CartesianOp = new CartesianOp([[-1]], { timeReversal: true });
export const matrix: readonly (readonly number[])[] = op.matrix();
export const reversal: boolean | undefined = op.timeReversal();
export const description: CartesianOperationDescription = op.describe({ tolerance: 1e-6 });
export const kind: OperationKind = description.kind;
export const axis: readonly number[] | undefined = description.axis;
export const sense: Sense | undefined = description.sense;
export const opJSON: { matrix: readonly (readonly number[])[]; timeReversal?: boolean } = op.toJSON();
export const opBack: CartesianOp = CartesianOp.fromJSON(JSON.parse(JSON.stringify(op)));
// @ts-expect-error: a description is readonly.
description.n = 2;
// @ts-expect-error: the matrix is readonly.
matrix[0] = [1, 0];
// @ts-expect-error: the time reversal is a boolean.
new CartesianOp([[1]], { timeReversal: 1 });

/** A Cartesian group: made once, of operations of a caller. */
export const group: CartesianGroup = new CartesianGroup([op], { tolerance: 1e-6 });
export const ops: CartesianOp[] = group.exactOperations();
export const deviation: number = group.deviation() + group.operatorDeviation();
export const descriptions: CartesianOperationDescription[] = group.describeOperations();
export const found:
  | CartesianIdentified<LinePointGroup>
  | CartesianIdentified<PlanePointGroup>
  | CartesianIdentified<CrystalClass>
  | undefined = group.pointGroup();
export const orientation: readonly (readonly number[])[] | undefined = found?.orientation();
export const site: SiteSymmetry<readonly number[], CartesianOp> = group.siteSymmetry([1, 0], { tolerance: 1e-3 });
export const siteGroup:
  | CartesianIdentified<LinePointGroup>
  | CartesianIdentified<PlanePointGroup>
  | CartesianIdentified<CrystalClass>
  | undefined = site.pointGroup();
export const orbit: OrbitEntry<readonly number[]>[] = group.orbit([1, 0]);
export const groupBack: CartesianGroup = CartesianGroup.fromJSON(JSON.parse(JSON.stringify(group)));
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

/** The Cartesian operations and group of a setting of a point group. */
const cubic = CrystalClass.of('m-3m').defaultSetting();
export const cubicOps: CartesianOp[] = cubic.cartesianOperations();
export const cubicGroup: CartesianGroup = cubic.cartesianGroup();
// @ts-expect-error: the Cartesian group is one of a point group.
PlaneGroup.of('p2').defaultSetting().cartesianGroup();
// @ts-expect-error: as are its Cartesian operations.
LineGroup.of('pm').defaultSetting().cartesianOperations();

/** An orthogonal matrix, checked once. */
export const turn: OrthogonalMatrix = new OrthogonalMatrix([[0, -1], [1, 0]], { tolerance: 1e-9 });
export const proper: boolean = turn.isProper() && turn.equals(OrthogonalMatrix.fromJSON(turn.toJSON()));

/** A group with translations of a caller. */
const p4mm = PlaneGroup.of('p4mm').defaultSetting();
export const affine: AffineGroup = new AffineGroup(p4mm.operations());
export const reduced: AffineOp[] = affine.reducedOperations();
export const complete: boolean = affine.isComplete() && affine.equals(AffineGroup.fromJSON(affine.toJSON()));
export const affineDescriptions: AffineOperationDescription[] = affine.describeOperations();
export const pointGroup: Identified<CrystalClass> | Identified<PlanePointGroup> | Identified<LinePointGroup> =
  affine.pointGroup();
export const spaceGroup: AffineIdentified<PlaneGroup> | AffineIdentified<LineGroup> = affine.spaceGroup();
export const exact: SiteSymmetry<readonly Rational[], AffineOp> = affine.siteSymmetry([Rational.ZERO, Rational.ZERO]);
export const float: SiteSymmetry<readonly number[], AffineOp> = affine.siteSymmetry([0, 0], { tolerance: 1e-6 });
export const exactOrbit: OrbitEntry<readonly Rational[]>[] = affine.orbit([Rational.ZERO, Rational.ZERO]);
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
export const mapOrbit: OrbitEntry<Uvw>[] = map.orbit(new Uvw(1, 1));
export const pointOps: PointOp[] = map.operations();
export const coset: readonly number[] = map.coset(0);
export const same: boolean = map.equals(PointGroupMap.fromJSON(map.toJSON())) && map.correspondence().length > 0;
// @ts-expect-error: the map is one of a group with translations.
cubic.pointGroupMap();
// @ts-expect-error: the map answers the questions of directions, not of points.
map.siteSymmetry([0, 0]);
// @ts-expect-error: the map is given by the crate.
new PointGroupMap();
