// The constants of the module `tolerances` of the crate and `EPSILON` (`crates/MAPPING.md`,
// "Tolerances", decision 13): read from the crate when the package is initialised, frozen, and the
// bounds that the errors of the crate give.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CoordinateChange, EPSILON, SymcrysError, tolerances } from 'symcrys';

test('the constants are those of the crate', () => {
  // The orders of the families, which tests/tolerances (the crate) checks against the catalogue:
  // m-3m 48, m-3m1' 96, 6mm 12, m 2 (ITA 2016 Tables 3.2.3.1–3.2.3.2).
  assert.equal(EPSILON, 1e-5);
  assert.equal(tolerances.CRYSTAL_CLASS_ORDER, 48);
  assert.equal(tolerances.MAGNETIC_POINT_GROUP_ORDER, 96);
  assert.equal(tolerances.PLANE_POINT_GROUP_ORDER, 12);
  assert.equal(tolerances.LINE_POINT_GROUP_ORDER, 2);
  assert.equal(tolerances.CALLER_GROUP_ORDER, 240);
  assert.equal(tolerances.WRITTEN_FRACTION_DENOMINATOR, 1000);
  assert.equal(tolerances.WRITTEN_FRACTION_EPSILON, 1e-9);
  assert.equal(tolerances.WRITTEN_TRANSLATION_DENOMINATOR, 24);
  assert.equal(tolerances.WRITTEN_TRANSLATION_PLACES, 3);
  assert.equal(tolerances.FLAT_CELL_RATIO, 1e-6);
  assert.equal(tolerances.HALF_LEAST_DISTANCE, Math.SQRT2 / 6);
  assert.equal(tolerances.EXACT_GROUP_PASSES, 50);
  assert.equal(tolerances.EXACT_GROUP_RESIDUAL, 1e-9);
  assert.equal(tolerances.NEAR_COPIES_FACTOR, 10);
  assert.equal(tolerances.EXACT_GROUP_MATCH, 2 * (240 * 3) * 1e-9);
  assert.equal(tolerances.SYMMETRY_ELEMENT_COUNT, 1_000_000);
  assert.equal(tolerances.LARGEST_EXACT_COUNT, Number.MAX_SAFE_INTEGER);
  assert.equal(tolerances.OPERATIONS_TOLERANCE_BOUND, tolerances.HALF_LEAST_DISTANCE);
  assert.equal(tolerances.DIRECTIONS_TOLERANCE_BOUND, 1);
  assert.equal(Object.keys(tolerances).length, 22);
});

test('the namespace is frozen', () => {
  assert.ok(Object.isFrozen(tolerances));
  assert.throws(() => {
    tolerances.CRYSTAL_CLASS_ORDER = 1;
  }, TypeError);
});

test('a tolerance at the bound of its kind is refused with that bound', () => {
  assert.throws(
    () => CoordinateChange.read([[1]], [0], { tolerance: tolerances.OPERATIONS_TOLERANCE_BOUND }),
    (e) => {
      assert.ok(e instanceof SymcrysError);
      assert.equal(e.kind, 'InvalidTolerance');
      assert.equal(e.data.bound, tolerances.OPERATIONS_TOLERANCE_BOUND);
      assert.equal(e.data.kind, 'operations');
      return true;
    },
  );
  // Just below the bound the tolerance holds.
  const below = tolerances.OPERATIONS_TOLERANCE_BOUND * (1 - Number.EPSILON);
  assert.ok(CoordinateChange.read([[1]], [0], { tolerance: below }).equals(CoordinateChange.identity(1)));
  assert.ok(CoordinateChange.read([[1]], [0], { tolerance: EPSILON }).equals(CoordinateChange.read([[1]], [0])));
});
