// The declarations of the point groups as a caller imports them, checked by `tsc` under
// `strict`: what compiles, and with `@ts-expect-error`, what does not.

import {
  BlackWhitePointGroup,
  CartesianGroup,
  CartesianIdentified,
  CartesianOp,
  CoordinateChange,
  FamilyGroupMap,
  PlaneCrystalSystem,
  PlaneGroup,
  PlaneLatticeSystem,
  TensorProperty,
  CrystalClass,
  CrystalForm,
  CrystalFormType,
  Eigensymmetry,
  Hkl,
  Identified,
  LatticeBasis,
  LinePointGroup,
  MagneticPointGroup,
  MagneticWyckoffPosition,
  OperationDescription,
  PlanePointGroup,
  Rational,
  Setting,
  SiteSymmetry,
  SymOp,
  Uvw,
} from 'symcrys';
import type {
  AffineOp,
  AffineOperationDescription,
  AffineGroupKey,
  CatalogueKey,
  CrystalClassSymbol,
  Direction,
  AxialSystem,
  LatticeSystem,
  LineCrystalFormType,
  OrbitEntry,
  PlaneCrystalFormType,
  PlanePointGroupSymbol,
  PointGroupKey,
  PointOp,
  Site,
  WyckoffPosition,
} from 'symcrys';
import type { Equal } from './equal.js';

/** A key is written as the union of the symbols of its family. */
export const symbol: CrystalClassSymbol = CrystalClass.of('4/m 2/m 2/m').toString();
// @ts-expect-error: '4/m 2/m 2/m' is read by `of`, but is no symbol the crate writes.
export const full: CrystalClassSymbol = '4/m 2/m 2/m';
// @ts-expect-error: a symbol of a crystal class is no symbol of a plane point group.
export const plane: PlanePointGroupSymbol = 'm-3m';
// @ts-expect-error: the keys are the singletons of `of`, made by no constructor.
new CrystalClass();
// @ts-expect-error: a key of one family is no key of another.
export const wrongFamily: CrystalClass = PlanePointGroup.of('m');
export const keys: readonly CatalogueKey[] = [CrystalClass.of('m'), PlanePointGroup.of('m'), LinePointGroup.of('m')];
export const all: readonly PlanePointGroup[] = PlanePointGroup.ALL;

/** A setting is generic in its key, its methods typed on their receiver. */
const cubic: Setting<CrystalClass> = CrystalClass.of('m-3m').standardSetting();
export const general: Setting<PointGroupKey> = cubic;
export const parsed: Setting<PlanePointGroup> = Setting.parse(PlanePointGroup, '3 1 m');
export const axes: AxialSystem | undefined = cubic.axes();
// @ts-expect-error: the axes are a choice of the crystal classes, not of the plane point groups.
parsed.axes();
// @ts-expect-error: the query of a plane point group has no criterion axes.
PlanePointGroup.of('3m').settingWith({ axes: 'Hexagonal' });
// @ts-expect-error: the axes are a member of AxialSystem.
CrystalClass.of('3').settingWith({ axes: 'hexagonal' });
// @ts-expect-error: a setting is parsed in a family of keys.
Setting.parse(LatticeBasis, 'm');

/** The overloads of the families give the type of a crystal form. */
export const forms: readonly CrystalForm<CrystalFormType>[] = cubic.crystalForms();
export const edges: readonly CrystalForm<PlaneCrystalFormType>[] = parsed.crystalForms();
export const line: readonly CrystalForm<LineCrystalFormType>[] = LinePointGroup.of('m').standardSetting().crystalForms();
export const formOfFace: CrystalForm<CrystalFormType> = cubic.crystalForm(new Hkl(1, 1, 2));
export const formOfEdge: CrystalForm<PlaneCrystalFormType> = parsed.crystalForm(new Hkl(1, 1));
// @ts-expect-error: a face is an Hkl, not a lattice direction.
cubic.crystalForm(new Uvw(1, 1, 2));
// @ts-expect-error: the forms of a crystal class are of the kinds of space.
export const wrongForms: readonly CrystalForm<PlaneCrystalFormType>[] = cubic.crystalForms();

/** The overloads of the kinds of site give the type of the site symmetry and the orbit. */
export const face: SiteSymmetry<Hkl, PointOp> = cubic.siteSymmetry(new Hkl(1, 1, 1));
export const direction: SiteSymmetry<Uvw, PointOp> = cubic.siteSymmetry(new Uvw(0, 0, 1));
export const orbit: readonly OrbitEntry<Uvw>[] = cubic.orbit(new Uvw(1, 0, 0));
// @ts-expect-error: the orbit of a face holds faces.
export const wrongOrbit: readonly OrbitEntry<Uvw>[] = cubic.orbit(new Hkl(1, 0, 0));
export const sites: readonly Site[] = [new Uvw(1, 0), new Hkl(1, 0), [new Rational(1, 2)], [0.5]];
export const directions: readonly Direction[] = [new Uvw(1, 0), new Hkl(1, 0)];
export const identified: Identified<CrystalClass> | Identified<PlanePointGroup> | Identified<LinePointGroup> = face.pointGroup();
// The site symmetry of a magnetic point group has a magnetic point group.
export const magneticSurface: Identified<MagneticPointGroup> = MagneticPointGroup.of("m'm'm")
  .standardSetting()
  .siteSymmetry(new Hkl(0, 0, 1))
  .pointGroup();
// @ts-expect-error: the results are readonly.
face.operations.push(0);
// @ts-expect-error: a list of objects of a result is readonly as well.
cubic.crystalForms().pop();
// @ts-expect-error: and so is a list of settings.
CrystalClass.of('2').settings().reverse();

/** A value whose family or kind of operation the type does not tell has the methods of all: a
 * site symmetry read from JSON may be one of a Cartesian group. */
const read = SiteSymmetry.fromJSON(JSON.parse(JSON.stringify(face)));
export const readGroup:
  | Identified<CrystalClass>
  | Identified<PlanePointGroup>
  | Identified<LinePointGroup>
  | Identified<MagneticPointGroup>
  | CartesianIdentified<CrystalClass>
  | CartesianIdentified<PlanePointGroup>
  | CartesianIdentified<LinePointGroup>
  | CartesianIdentified<MagneticPointGroup>
  | undefined = read.pointGroup();
export const surfaceForms: readonly CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>[] | undefined =
  face.pointGroup().setting()?.crystalForms();
const anyFamily: Setting<PointGroupKey> = parsed;
// The crystal forms are those of the point groups without time reversal.
const anyPlain: Setting<CrystalClass | PlanePointGroup | LinePointGroup> = parsed;
export const anyForms: readonly CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>[] =
  anyPlain.crystalForms();
// @ts-expect-error: a magnetic point group, which the union holds, has no crystal forms.
anyFamily.crystalForms();
// The overloads for a setting whose family the type does not tell give the union of the results
// of its families, checked by `Equal`, so that a narrower overload ahead of them fails.
type AnyOp = SymOp<boolean | undefined, readonly Rational[] | undefined>;
export const anyOperations = anyFamily.operations();
export const anyOperationsType: Equal<typeof anyOperations, readonly AnyOp[]> = true;
export const anyGenerators = anyFamily.generators();
export const anyGeneratorsType: Equal<typeof anyGenerators, readonly AnyOp[]> = true;
export const anyPositions = anyFamily.wyckoffPositions();
export const anyPositionsType: Equal<typeof anyPositions, readonly WyckoffPosition[] | readonly MagneticWyckoffPosition[]> = true;
export const anyPosition = anyFamily.wyckoffPosition([0.5, 0, 0]);
export const anyPositionType: Equal<typeof anyPosition, WyckoffPosition | MagneticWyckoffPosition> = true;
export const anyExactPosition = anyFamily.wyckoffPosition([Rational.ZERO, Rational.ZERO]);
export const anyExactPositionType: Equal<typeof anyExactPosition, WyckoffPosition | MagneticWyckoffPosition> = true;
export const anyDescriptions = anyFamily.describeOperations();
export const anyDescriptionsType: Equal<typeof anyDescriptions, readonly OperationDescription[]> = true;
export const anyOrbit: readonly OrbitEntry<Hkl>[] = anyFamily.orbit(new Hkl(1, 0));
export const anySite = anyFamily.siteSymmetry(new Uvw(1, 0));
export const anySiteType: Equal<typeof anySite, SiteSymmetry<Uvw, PointOp<boolean | undefined>>> = true;
export const anyFace = anyFamily.siteSymmetry(new Hkl(1, 0));
export const anyFaceType: Equal<typeof anyFace, SiteSymmetry<Hkl, PointOp<boolean | undefined>>> = true;
export const anyCartesian = anyFamily.cartesianOperations();
export const anyCartesianType: Equal<typeof anyCartesian, readonly CartesianOp<boolean | undefined>[]> = true;
export const anyCartesianGenerators = anyFamily.cartesianGenerators();
export const anyCartesianGeneratorsType: Equal<typeof anyCartesianGenerators, readonly CartesianOp<boolean | undefined>[]> = true;
export const anyCartesianGroup = anyFamily.cartesianGroup();
export const anyCartesianGroupType: Equal<typeof anyCartesianGroup, CartesianGroup<boolean | undefined>> = true;
/** Of any family, with and without translations. */
const anyKey: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>> = parsed;
export const everyOperations = anyKey.operations();
export const everyOperationsType: Equal<typeof everyOperations, readonly AnyOp[]> = true;
export const everyDescriptions = anyKey.describeOperations();
export const everyDescriptionsType: Equal<
  typeof everyDescriptions,
  readonly OperationDescription[] | readonly AffineOperationDescription[]
> = true;
export const everyPoint = anyKey.siteSymmetry([Rational.ZERO, Rational.ZERO]);
export const everyPointType: Equal<
  typeof everyPoint,
  SiteSymmetry<readonly Rational[], PointOp<boolean | undefined> | AffineOp>
> = true;
export const everyFloatPoint = anyKey.siteSymmetry([0.5, 0.5], { tolerance: 1e-6 });
export const everyFloatPointType: Equal<
  typeof everyFloatPoint,
  SiteSymmetry<readonly number[], PointOp<boolean | undefined> | AffineOp>
> = true;
/** Of a group with translations whose family the type does not tell: the union of the settings
 * of the point groups. */
const anyAffine: Setting<AffineGroupKey> = PlaneGroup.of('p2').standardSetting();
export const anyAffinePointGroup = anyAffine.pointGroup();
export const anyAffinePointGroupType: Equal<
  typeof anyAffinePointGroup,
  Setting<PlanePointGroup> | Setting<LinePointGroup>
> = true;
/** Of a group of space whose family the type does not tell no tensor form: its argument depends on
 * the family. */
const anySpace: Setting<CrystalClass | MagneticPointGroup> = CrystalClass.of('m').standardSetting();
// @ts-expect-error: the specification of a crystal class or of a magnetic point group.
anySpace.tensorForm(TensorProperty.spec('Pyroelectric'));
// @ts-expect-error: the black-and-white point groups, a subset of a family, have no settings.
export const noSettings: Setting<BlackWhitePointGroup> | undefined = undefined;
// @ts-expect-error: no setting is read in the black-and-white point groups.
Setting.parse(BlackWhitePointGroup, "4'");
// @ts-expect-error: nor from JSON.
Setting.fromJSON(BlackWhitePointGroup, "4'");
// @ts-expect-error: nor is a map onto a family group.
FamilyGroupMap.fromJSON(BlackWhitePointGroup, { setting: "4'", correspondence: [0] });
export const anyBasis: LatticeBasis = anyFamily.latticeBasis();
export const anyChange: CoordinateChange = anyFamily.changeFromStandard();
export const affineChange: CoordinateChange = anyAffine.changeFromStandard();
export const anyDirections = anyFamily.symbolPositions();
export const anyRestrictions = anyFamily.cellRestrictions();
// @ts-expect-error: the axes are a choice of the crystal classes, which the union does not tell.
anyFamily.axes();

/** An operation is generic in its time reversal and translation part. */
export const op: PointOp = new SymOp([[0, -1], [1, 0]]);
export const affine: AffineOp = new SymOp([[1, 0], [0, 1]], [new Rational(1, 2), Rational.ZERO]);
export const magnetic: PointOp<boolean> = SymOp.identity(3, { magnetic: true });
export const affineIdentity: AffineOp = SymOp.identity(2, { affine: true });
export const parsedAffine: AffineOp = SymOp.parse('x+1/2,y', { affine: true });
export const exact: readonly Rational[] = op.point([Rational.ZERO, Rational.ONE]);
export const float: readonly number[] = op.point([0.5, 0.5]);
// @ts-expect-error: a point in floating point gives numbers.
export const wrongPoint: readonly Rational[] = op.point([0.5, 0.5]);
// @ts-expect-error: a point operation has no translation part.
export const noTranslation: readonly Rational[] = op.translationPart();
// @ts-expect-error: a translation part is of rationals.
new SymOp([[1]], [0.5]);
// @ts-expect-error: an operation composes with one of its kind.
op.compose(affine);
export const ops: readonly PointOp[] = cubic.operations();
export const kept: readonly number[] = new LatticeBasis([[1, 0], [0, 1]]).operationsInBravaisGroup(PlanePointGroup.of('4mm').standardSetting().operations());

/** The descriptions and the vocabulary. */
export const description: OperationDescription = OperationDescription.parse('3+_111', 3);
export const eigensymmetry: Eigensymmetry = CrystalFormType.eigensymmetry('Cube');
// @ts-expect-error: the name of a type of form is no member of the union.
CrystalFormType.faces('cube');
/** The holohedry of a lattice system of the plane is a plane point group, of no other family. */
export const holohedry: PlanePointGroup = PlaneLatticeSystem.holohedry('Square');
// @ts-expect-error: the holohedry of the plane is no crystal class.
export const notAClass: CrystalClass = PlaneLatticeSystem.holohedry('Square');
// @ts-expect-error: a lattice system of space is no lattice system of the plane.
PlaneLatticeSystem.holohedry('Rhombohedral');
export const planeLattices: readonly PlaneLatticeSystem[] = PlaneCrystalSystem.latticeSystems('Square');
export const groupLattices: readonly PlaneLatticeSystem[] = PlanePointGroup.of('4mm').latticeSystems();
// @ts-expect-error: the lattice systems of a plane point group are no lattice systems of space.
export const spaceLattices: readonly LatticeSystem[] = PlanePointGroup.of('4mm').latticeSystems();
