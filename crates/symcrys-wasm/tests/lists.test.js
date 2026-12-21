// The lists of the results of the package (`crates/MAPPING.md`, rule N): every list of a result
// is frozen, lists of objects included, and so is every list and plain object that a value of a
// result holds, so that no caller changes what the package gave; the declarations type them
// `readonly` (tests/point-groups-usage.ts).

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  AffineGroup,
  CartesianGroup,
  CrystalClass,
  FriezeGroup,
  Hkl,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  PlaneGroup,
  PlanePointGroup,
  Rational,
  Tensor,
  TensorProperty,
  Uvw,
} from 'symcrys';

/** Asserts that every array and plain object reachable from `value`, through arrays, plain
 * objects and the own enumerable properties of instances, is frozen. It does not see the
 * `#private` fields of a class: the lists those hold are reached through their public accessors,
 * which the results below call (`coordinates()`, `moments()`, `facets()`, …). */
function deeplyFrozen(value, path, seen = new Set()) {
  if (typeof value !== 'object' || value === null || seen.has(value)) return;
  seen.add(value);
  const prototype = Object.getPrototypeOf(value);
  if (Array.isArray(value) || prototype === Object.prototype || prototype === null) {
    assert.ok(Object.isFrozen(value), `${path} is not frozen`);
  }
  for (const [key, inner] of Object.entries(value)) deeplyFrozen(inner, `${path}.${key}`, seen);
}

test('every list of a result is frozen, lists of objects included', () => {
  const cubic = CrystalClass.of('m-3m').standardSetting();
  const p4mm = PlaneGroup.of('p4mm').standardSetting();
  const magnetic = MagneticPointGroup.of("4'/mmm'").standardSetting();
  const half = new Rational(1, 2);
  const group = new AffineGroup(p4mm.operations());
  const cartesian = cubic.cartesianGroup();
  const results = {
    settings: CrystalClass.of('2').settings(),
    magneticSettings: MagneticPointGroup.of("2'").settings(),
    lineSettings: LineGroup.of('pm').settings(),
    operations: cubic.operations(),
    generators: magnetic.generators(),
    affineOperations: p4mm.operations(),
    describeOperations: cubic.describeOperations(),
    describeAffineOperations: p4mm.describeOperations(),
    symbolPositions: cubic.symbolPositions(),
    siteSymmetry: cubic.siteSymmetry(new Uvw(1, 1, 0)),
    pointSiteSymmetry: p4mm.siteSymmetry([half, Rational.ZERO]),
    orbit: cubic.orbit(new Hkl(1, 0, 0)),
    pointOrbit: p4mm.orbit([0.1, 0.2]),
    wyckoffPositions: p4mm.wyckoffPositions(),
    magneticWyckoffPositions: magnetic.wyckoffPositions(),
    wyckoffDistances: p4mm.wyckoffDistances([0.1, 0.2]),
    symmetryElements: p4mm.symmetryElements(),
    asymmetricUnit: p4mm.asymmetricUnit(),
    crystalForms: cubic.crystalForms(),
    cartesianOperations: cubic.cartesianOperations(),
    cartesianGenerators: magnetic.cartesianGenerators(),
    cartesianGroupOperations: cartesian.operations(),
    exactOperations: cartesian.exactOperations(),
    cartesianDescriptions: cartesian.describeOperations(),
    cartesianOrbit: cartesian.orbit([1, 0, 0]),
    allowedProperties: cartesian.allowedProperties(),
    groupOperations: group.operations(),
    reducedOperations: group.reducedOperations(),
    groupDescriptions: group.describeOperations(),
    groupOrbit: group.orbit([half, Rational.ZERO]),
    mapOperations: p4mm.pointGroupMap().operations(),
    mapOrbit: p4mm.pointGroupMap().orbit(new Uvw(1, 0)),
    coset: p4mm.pointGroupMap().coset(1),
    correspondence: magnetic.familyGroupMap().correspondence(),
    tensorForm: cubic.tensorForm(TensorProperty.spec('Gyrotropic')),
    components: new Tensor(TensorProperty.spec('Pyroelectric'), [0, 0, 1]).components(),
    millerIndices: cubic.crystalForms()[0]?.millerIndices().indices(),
    planeForms: PlanePointGroup.of('4mm').standardSetting().crystalForms(),
    pointGroupOf: new CartesianGroup(cubic.cartesianOperations()).pointGroup(),
    coordinates: p4mm.wyckoffPositions()[0]?.coordinates(),
    moments: magnetic.wyckoffPositions()[0]?.moments(),
    facets: p4mm.asymmetricUnit().facets(),
    inequalities: p4mm.asymmetricUnit().inequalities(),
  };
  // The settings of every family, each read by the code of its own class.
  for (const type of [
    CrystalClass,
    MagneticPointGroup,
    PlanePointGroup,
    LinePointGroup,
    PlaneGroup,
    FriezeGroup,
    LineGroup,
  ]) {
    for (const key of type.ALL) results[`settings of ${String(key)}`] = key.settings();
  }
  for (const [name, result] of Object.entries(results)) {
    assert.ok(result !== undefined, name);
    if (Array.isArray(result)) assert.ok(Object.isFrozen(result), `${name} is not frozen`);
    deeplyFrozen(result, name);
  }
});
