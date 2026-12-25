// The declarations of the magnetic point groups as a caller imports them, checked by `tsc` under
// `strict`: what compiles, and with `@ts-expect-error`, what does not.

import {
  BlackWhitePointGroup,
  CartesianGroup,
  CartesianOp,
  CrystalClass,
  FamilyGroupMap,
  Hkl,
  LinePointGroup,
  PlanePointGroup,
  MagneticPointGroup,
  MagneticTensorProperty,
  MagneticWyckoffPosition,
  Rational,
  Setting,
  TensorProperty,
  Uvw,
} from 'symcrys';
import type {
  BlackWhitePointGroupSymbol,
  CartesianIdentified,
  CatalogueKey,
  Identified,
  MagneticGroupKey,
  MagneticPointGroupSymbol,
  PointGroupKey,
  PointOp,
  SiteSymmetry,
  TensorForm,
  WyckoffPosition,
} from 'symcrys';
import type { Equal } from './equal.js';

/** The keys: singletons of their symbols, of the unions of the key types. */
export const group = MagneticPointGroup.of("4'/mmm'");
export const symbol: MagneticPointGroupSymbol = group.toString();
export const kind: 'White' | 'Grey' | 'BlackWhite' = group.kind;
export const white: MagneticPointGroup = MagneticPointGroup.white(CrystalClass.of('4'));
export const grey: MagneticPointGroup = MagneticPointGroup.grey(CrystalClass.of('4'));
export const blackWhite: BlackWhitePointGroup = BlackWhitePointGroup.of("4'");
export const blackWhiteSymbol: BlackWhitePointGroupSymbol = blackWhite.toString();
export const magnetic: MagneticPointGroup = MagneticPointGroup.blackWhite(blackWhite);
export const asKey: CatalogueKey = group;
export const asPointGroup: PointGroupKey = group;
export const asMagnetic: MagneticGroupKey = group;
export const subsetKey: CatalogueKey = blackWhite;
export const crystalClass: CrystalClass = group.crystalClass();
export const properties: readonly MagneticTensorProperty[] = group.allowedProperties();
// @ts-expect-error: a black-and-white key is no magnetic point group.
MagneticPointGroup.white(blackWhite);
// @ts-expect-error: a magnetic point group allows magnetic properties.
group.allowsProperty('Elastic');

/** A setting of a magnetic point group: its operations with time reversal, its magnetic results. */
export const setting = group.settingWith({ symbol: "4'/mmm'", axes: undefined, uniqueAxis: undefined });
export const settingType: Equal<typeof setting, Setting<MagneticPointGroup>> = true;
export const parsed: Setting<MagneticPointGroup> = Setting.parse(MagneticPointGroup, "m'm'm");
export const operations = setting.operations();
export const operationsType: Equal<typeof operations, readonly PointOp<boolean>[]> = true;
export const generators: readonly PointOp<boolean>[] = setting.generators();
export const cartesian = setting.cartesianOperations();
export const cartesianType: Equal<typeof cartesian, readonly CartesianOp<boolean>[]> = true;
export const cartesianGenerators = setting.cartesianGenerators();
export const cartesianGeneratorsType: Equal<typeof cartesianGenerators, readonly CartesianOp<boolean>[]> = true;
export const cartesianGroup = setting.cartesianGroup();
export const cartesianGroupType: Equal<typeof cartesianGroup, CartesianGroup<boolean>> = true;
export const plainCartesian = CrystalClass.of('4').standardSetting().cartesianGroup();
export const plainCartesianType: Equal<typeof plainCartesian, CartesianGroup> = true;
export const face = setting.siteSymmetry(new Hkl(0, 0, 1));
export const faceType: Equal<typeof face, SiteSymmetry<Hkl, PointOp<boolean>>> = true;
export const direction: SiteSymmetry<Uvw, PointOp<boolean>> = setting.siteSymmetry(new Uvw(0, 0, 1));
export const point: SiteSymmetry<readonly Rational[], PointOp<boolean>> = setting.siteSymmetry([
  Rational.ZERO,
  Rational.ZERO,
  Rational.ONE,
]);
export const surface = face.pointGroup();
export const surfaceType: Equal<typeof surface, Identified<MagneticPointGroup>> = true;
export const position = setting.wyckoffPosition([0, 0, 1], { tolerance: undefined });
export const ofDirection: MagneticWyckoffPosition = setting.cartesianWyckoffPosition([0, 0, 1]);
export const positionType: Equal<typeof position, MagneticWyckoffPosition> = true;
export const positions = setting.wyckoffPositions();
export const positionsType: Equal<typeof positions, readonly MagneticWyckoffPosition[]> = true;
export const moments: readonly (readonly (readonly number[])[])[] = position.moments();
export const plainPositions: readonly WyckoffPosition[] = CrystalClass.of('4').standardSetting().wyckoffPositions();
export const familyGroupMap = setting.familyGroupMap();
export const familyGroupType: Equal<typeof familyGroupMap, FamilyGroupMap<CrystalClass>> = true;
export const unitary: Identified<CrystalClass> = setting.unitarySubgroup();
export const form: TensorForm = setting.tensorForm(MagneticTensorProperty.spec('Ferromagnetic'));
// @ts-expect-error: a magnetic point group takes a MagneticTensorSpec.
setting.tensorForm(TensorProperty.spec('Pyroelectric'));
// @ts-expect-error: a magnetic point group has no crystal forms.
setting.crystalForms();
// @ts-expect-error: the family group is of a magnetic point group.
CrystalClass.of('4').standardSetting().familyGroupMap();

/** The magnetic groups a caller's operations give, narrowed by the time reversal of the group. */
export const identified = new CartesianGroup(cartesian).pointGroup();
export const identifiedType: Equal<typeof identified, CartesianIdentified<MagneticPointGroup> | undefined> = true;
export const plainIdentified = plainCartesian.pointGroup();
export const plainIdentifiedType: Equal<
  typeof plainIdentified,
  | CartesianIdentified<LinePointGroup>
  | CartesianIdentified<PlanePointGroup>
  | CartesianIdentified<CrystalClass>
  | undefined
> = true;
export const anyIdentified = CartesianGroup.fromJSON(JSON.parse('{}')).pointGroup();
export const anyIdentifiedType: Equal<
  typeof anyIdentified,
  | CartesianIdentified<LinePointGroup>
  | CartesianIdentified<PlanePointGroup>
  | CartesianIdentified<CrystalClass>
  | CartesianIdentified<MagneticPointGroup>
  | undefined
> = true;
export const magneticSite = cartesianGroup.siteSymmetry([0, 0, 1]).pointGroup();
export const magneticSiteType: Equal<typeof magneticSite, CartesianIdentified<MagneticPointGroup> | undefined> = true;
export const plainSite = plainCartesian.siteSymmetry([0, 0, 1]).pointGroup();
export const plainSiteType: Equal<
  typeof plainSite,
  | CartesianIdentified<LinePointGroup>
  | CartesianIdentified<PlanePointGroup>
  | CartesianIdentified<CrystalClass>
  | undefined
> = true;
