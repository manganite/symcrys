// The declarations of the groups with translations and of the questions of points as a caller
// imports them, checked by `tsc` under `strict`: what compiles, and with `@ts-expect-error`, what
// does not.

import {
  AffineOperationDescription,
  AsymmetricUnit,
  CrystalClass,
  FriezeGroup,
  Hkl,
  LatticeBasis,
  LineGroup,
  LinePointGroup,
  PlaneGroup,
  PlanePointGroup,
  Rational,
  Setting,
  SymmetryElement,
  SymmetryElementKind,
  SymOp,
  Uvw,
  WyckoffDistance,
  WyckoffPosition,
} from 'symcrys';
import type {
  AffineGroupKey,
  AffineOp,
  AffineOperationKind,
  CatalogueKey,
  Facet,
  FriezeGroupSymbol,
  Inequality,
  LineGroupSymbol,
  OrbitEntry,
  PlaneGroupSymbol,
  PointOp,
  SiteSymmetry,
} from 'symcrys';
import type { Equal } from './equal.js';

/** The keys of the groups with translations, written as the unions of their symbols. */
export const plane: PlaneGroupSymbol = PlaneGroup.of('pmg').toString();
export const frieze: FriezeGroupSymbol = FriezeGroup.of('p 1 1 g').toString();
export const line: LineGroupSymbol = LineGroup.of('pm').toString();
// @ts-expect-error: p211 is a symbol of a frieze group, not of a plane group.
export const notPlane: PlaneGroupSymbol = 'p211';
// @ts-expect-error: a key of one family is no key of another, though both write p1.
export const wrongFamily: FriezeGroup = LineGroup.of('p1');
export const keys: readonly AffineGroupKey[] = [PlaneGroup.of('p2'), FriezeGroup.of('p211'), LineGroup.of('pm')];
export const catalogue: readonly CatalogueKey[] = keys;
// @ts-expect-error: a point group is no group with translations.
export const notAffine: AffineGroupKey = PlanePointGroup.of('2');
// @ts-expect-error: the keys are the singletons of `of`, made by no constructor.
new PlaneGroup();
// @ts-expect-error: the query of a plane group has the criterion symbol only.
PlaneGroup.of('p2').settingWith({ axes: 'Hexagonal' });

/** A setting of a group with translations has the affine operations and descriptions. */
const p2mg: Setting<PlaneGroup> = PlaneGroup.of('p2mg').standardSetting();
export const operations: readonly AffineOp[] = p2mg.operations();
export const generators: readonly AffineOp[] = p2mg.generators();
export const described: readonly AffineOperationDescription[] = p2mg.describeOperations();
export const kind: AffineOperationKind | undefined = described[0]?.kind;
// @ts-expect-error: the operations of a group with translations are affine, not point operations.
export const notPoint: readonly PointOp[] = p2mg.operations();
export const pointOperations: readonly PointOp[] = PlanePointGroup.of('2mm').standardSetting().operations();
export const pointGroup: Setting<PlanePointGroup> = p2mg.pointGroup();
export const linePointGroup: Setting<LinePointGroup> = LineGroup.of('pm').standardSetting().pointGroup();
// @ts-expect-error: the point group of a line group is a point group of the line.
export const wrongPointGroup: Setting<PlanePointGroup> = LineGroup.of('pm').standardSetting().pointGroup();
// @ts-expect-error: a point group has no point group of a group with translations.
PlanePointGroup.of('2mm').standardSetting().pointGroup();
// @ts-expect-error: a point group has no asymmetric unit.
CrystalClass.of('m').standardSetting().asymmetricUnit();
// @ts-expect-error: a group with translations has no lattice basis of the Cartesian frame.
p2mg.latticeBasis();
// @ts-expect-error: a group with translations has no crystal forms.
p2mg.crystalForms();
export const unit: AsymmetricUnit = FriezeGroup.of('p2mm').standardSetting().asymmetricUnit();
export const inequalities: readonly Inequality[] = unit.inequalities();
export const facets: readonly Facet[] = unit.facets();
// @ts-expect-error: the fields of an inequality are read only.
inequalities[0]!.bound = 2;

/** An affine operation is described; a point operation is not. */
const half = new Rational(1, 2);
export const glide: AffineOperationDescription = new SymOp([[-1, 0], [0, 1]], [Rational.ZERO, half]).describe();
// @ts-expect-error: a point operation has no affine description.
SymOp.identity(2).describe();
// @ts-expect-error: an operation with time reversal has no affine description.
SymOp.identity(2, { affine: true, magnetic: true }).describe();

/** The options `affine` and `magnetic` of `SymOp.parse` and `SymOp.identity` state the kind
 * of the operation made, absent the plain one; a boolean known at run time only types the result
 * for either kind. Each overload is checked by the exact type it gives. */
export const parsedGlide: AffineOperationDescription = SymOp.parse('-x,y+1/2', { affine: true }).describe();
export const parsedGlideStated: AffineOperationDescription = SymOp.parse('-x,y+1/2', { affine: true, magnetic: false }).describe();
declare const chosen: boolean;
type AnyPart = readonly Rational[] | undefined;
const r1 = SymOp.read([[-1, 0], [0, 1]], [0, 0.5], { timeReversal: true });
const r2 = SymOp.read([[-1, 0], [0, 1]], [0, 0.5]);
const r3 = SymOp.read([[-1, 0], [0, 1]], [0, 0.5], { timeReversal: chosen });
declare const reversing: boolean | undefined;
const r4 = SymOp.read([[-1, 0], [0, 1]], [0, 0.5], { timeReversal: reversing });
export const readKinds: [
  Equal<typeof r1, AffineOp<boolean>>,
  Equal<typeof r2, AffineOp>,
  Equal<typeof r3, AffineOp<boolean>>,
  Equal<typeof r4, AffineOp<boolean | undefined>>,
] = [true, true, true, true];
// @ts-expect-error: a translation read from floating point is of numbers.
SymOp.read([[1]], [Rational.ZERO]);
const p1 = SymOp.parse('-x,y+1/2,-1', { affine: true, magnetic: true });
const p2 = SymOp.parse('-x,y+1/2', { affine: true, magnetic: false });
const p2a = SymOp.parse('-x,y+1/2', { affine: true });
const p3 = SymOp.parse('-x,y+1/2', { affine: true, magnetic: chosen });
const p4 = SymOp.parse('-x,y [u,-v]', { magnetic: true });
const p4a = SymOp.parse('-x,y [u,-v]', { affine: false, magnetic: true });
const p5 = SymOp.parse('-x,y');
const p5a = SymOp.parse('-x,y', {});
const p5b = SymOp.parse('-x,y', { affine: false, magnetic: false });
const p6 = SymOp.parse('-x,y', { magnetic: chosen });
const p7 = SymOp.parse('-x,y,-1', { affine: chosen, magnetic: true });
const p8 = SymOp.parse('-x,y', { affine: chosen, magnetic: false });
const p8a = SymOp.parse('-x,y', { affine: chosen });
const p9 = SymOp.parse('-x,y', { affine: chosen, magnetic: chosen });
export const parseTypes: [
  Equal<typeof p1, AffineOp<boolean>>,
  Equal<typeof p2, AffineOp>,
  Equal<typeof p2a, AffineOp>,
  Equal<typeof p3, AffineOp<boolean | undefined>>,
  Equal<typeof p4, PointOp<boolean>>,
  Equal<typeof p4a, PointOp<boolean>>,
  Equal<typeof p5, PointOp>,
  Equal<typeof p5a, PointOp>,
  Equal<typeof p5b, PointOp>,
  Equal<typeof p6, PointOp<boolean | undefined>>,
  Equal<typeof p7, SymOp<boolean, AnyPart>>,
  Equal<typeof p8, SymOp<undefined, AnyPart>>,
  Equal<typeof p8a, SymOp<undefined, AnyPart>>,
  Equal<typeof p9, SymOp<boolean | undefined, AnyPart>>,
] = [true, true, true, true, true, true, true, true, true, true, true, true, true, true];
const i1 = SymOp.identity(2, { affine: true, magnetic: true });
const i2 = SymOp.identity(2, { affine: true, magnetic: false });
const i2a = SymOp.identity(2, { affine: true });
const i3 = SymOp.identity(2, { affine: true, magnetic: chosen });
const i4 = SymOp.identity(2, { magnetic: true });
const i5 = SymOp.identity(2);
const i5a = SymOp.identity(2, { affine: false, magnetic: false });
const i6 = SymOp.identity(2, { magnetic: chosen });
const i7 = SymOp.identity(2, { affine: chosen, magnetic: true });
const i8 = SymOp.identity(2, { affine: chosen });
const i9 = SymOp.identity(2, { affine: chosen, magnetic: chosen });
export const identityTypes: [
  Equal<typeof i1, AffineOp<boolean>>,
  Equal<typeof i2, AffineOp>,
  Equal<typeof i2a, AffineOp>,
  Equal<typeof i3, AffineOp<boolean | undefined>>,
  Equal<typeof i4, PointOp<boolean>>,
  Equal<typeof i5, PointOp>,
  Equal<typeof i5a, PointOp>,
  Equal<typeof i6, PointOp<boolean | undefined>>,
  Equal<typeof i7, SymOp<boolean, AnyPart>>,
  Equal<typeof i8, SymOp<undefined, AnyPart>>,
  Equal<typeof i9, SymOp<boolean | undefined, AnyPart>>,
] = [true, true, true, true, true, true, true, true, true, true, true];
/** The constructor types the kind from the values given: a time reversal `true` or `false` makes
 * an operation of a magnetic group, `boolean`, so that operations of either value compose. */
const primed = new SymOp([[-1, 0], [0, 1]], undefined, { timeReversal: true });
const unprimed = new SymOp([[1, 0], [0, -1]], undefined, { timeReversal: false });
declare const maybe: boolean | undefined;
const either = new SymOp([[1, 0], [0, 1]], undefined, { timeReversal: maybe });
const plainGlide = new SymOp([[-1, 0], [0, 1]], [Rational.ZERO, half]);
const reversedGlide = new SymOp([[-1, 0], [0, 1]], [Rational.ZERO, half], { timeReversal: true });
export const constructorTypes: [
  Equal<typeof primed, PointOp<boolean>>,
  Equal<typeof either, PointOp<boolean | undefined>>,
  Equal<typeof plainGlide, SymOp<undefined, Rational[]>>,
  Equal<typeof reversedGlide, SymOp<boolean, Rational[]>>,
  Equal<ReturnType<typeof primed.compose>, PointOp<boolean>>,
] = [true, true, true, true, true];
export const composed: PointOp<boolean> = primed.compose(unprimed);
declare const declared: { readonly timeReversal?: boolean | undefined };
const fromDeclared = new SymOp([[1]], undefined, declared);
export const fromDeclaredType: Equal<typeof fromDeclared, PointOp<boolean | undefined>> = true;
declare const optional: { timeReversal?: boolean };
export const fromOptional: PointOp<boolean | undefined> = new SymOp([[1]], undefined, optional);
// @ts-expect-error: an operation of a magnetic group has no affine description.
SymOp.parse('-x,y+1/2,-1', { affine: true, magnetic: true }).describe();
// @ts-expect-error: a point operation has no affine description.
SymOp.parse('-x,y').describe();
// @ts-expect-error: an option known at run time only types the result for either kind.
SymOp.parse('-x,y+1/2', { affine: true, magnetic: chosen }).describe();
// @ts-expect-error: a time reversal is a boolean.
new SymOp([[1]], undefined, { timeReversal: 'yes' });
// @ts-expect-error: the time reversal is an option of the options object, no argument of its own.
new SymOp([[1]], undefined, true);
// @ts-expect-error: a number is no options object.
new SymOp([[1]], undefined, 5);
// @ts-expect-error: nor is a string.
new SymOp([[1]], undefined, 'true');
// @ts-expect-error: nor is an array.
new SymOp([[1]], undefined, [true]);
// @ts-expect-error: the options have no option of another name.
new SymOp([[1]], undefined, { magnetic: true });
// @ts-expect-error: without the option the operation is no operation of a magnetic group.
export const notMagnetic: PointOp<boolean> = SymOp.parse('-x,y');
// @ts-expect-error: without the option the identity is no operation of a magnetic group.
export const notMagneticIdentity: PointOp<boolean> = SymOp.identity(2);
// @ts-expect-error: the option is a boolean.
SymOp.parse('-x,y', { magnetic: 'yes' });
// @ts-expect-error: the kind is stated by `magnetic`; the time reversal is a value of the constructor.
SymOp.identity(2, { timeReversal: false });
// @ts-expect-error: the kind is stated by `affine`; the translation part is a value of the constructor.
SymOp.parse('x+1/2,y', { translation: true });

/** The site symmetry and the orbit of a point, typed by the kind of the point and of the group. */
const exact: readonly Rational[] = [half, Rational.ZERO];
export const affineSite: SiteSymmetry<readonly Rational[], AffineOp> = p2mg.siteSymmetry(exact);
export const floatSite: SiteSymmetry<readonly number[], AffineOp> = p2mg.siteSymmetry([0.5, 1e-9], { tolerance: 1e-6 });
export const pointSite: SiteSymmetry<readonly Rational[], PointOp> = PlanePointGroup.of('2mm').standardSetting().siteSymmetry(exact);
// @ts-expect-error: the site symmetry of a point of a group with translations holds affine operations.
export const wrongSite: SiteSymmetry<readonly Rational[], PointOp> = p2mg.siteSymmetry(exact);
// @ts-expect-error: a group with translations answers directions through its point group.
p2mg.siteSymmetry(new Uvw(1, 0));
// @ts-expect-error: an exact point takes no tolerance.
p2mg.siteSymmetry(exact, { tolerance: 1e-6 });
// @ts-expect-error: a face takes no tolerance.
PlanePointGroup.of('2mm').standardSetting().siteSymmetry(new Hkl(1, 0), { tolerance: 1e-6 });
export const orbit: readonly OrbitEntry<readonly number[]>[] = p2mg.orbit([0.1, 0.2]);
export const exactOrbit: readonly OrbitEntry<readonly Rational[]>[] = p2mg.orbit(exact);
export const identified = affineSite.pointGroup();

/** The Wyckoff positions and distances. */
export const positions: readonly WyckoffPosition[] = p2mg.wyckoffPositions();
export const position: WyckoffPosition = p2mg.wyckoffPosition([0.25, 0.3], { tolerance: 0.01 });
export const exactDistances: readonly WyckoffDistance<readonly Rational[]>[] = p2mg.wyckoffDistances(exact);
export const distance: Rational = exactDistances[0]!.distance;
export const floatDistances: readonly WyckoffDistance<readonly number[]>[] = p2mg.wyckoffDistances([0.1, 0.2], {
  latticeBasis: new LatticeBasis([[1, 0], [0, 2]]),
});
export const floatDistance: number = floatDistances[0]!.distance;
// @ts-expect-error: an exact point is measured per coordinate, without a basis.
p2mg.wyckoffDistances(exact, { latticeBasis: new LatticeBasis([[1, 0], [0, 2]]) });
// @ts-expect-error: the basis is a LatticeBasis.
p2mg.wyckoffDistances([0.1, 0.2], { latticeBasis: [[1, 0], [0, 2]] });

/** The symmetry elements, and those of a box of a group with translations. */
export const elements: readonly SymmetryElement[] = CrystalClass.of('mmm').standardSetting().symmetryElements();
export const elementKind: SymmetryElementKind | undefined = elements[0]?.kind;
export const order: -1 | 0 | 1 = SymmetryElementKind.compare('Mirror', 'Glide');
export const inBox: readonly SymmetryElement[] = p2mg.symmetryElementsIn(exact, exact);
// @ts-expect-error: a point group has no translates of its elements.
PlanePointGroup.of('2mm').standardSetting().symmetryElementsIn(exact, exact);
// @ts-expect-error: the corners of a box are exact.
p2mg.symmetryElementsIn([0, 0], [1, 1]);
// @ts-expect-error: the fields of an element are read only.
elements[0]!.n = 3;
