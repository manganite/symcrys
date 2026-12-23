// The reader of the results of the native module (`Flat` of `ts/flat.ts`, `crates/MAPPING.md`,
// decision 20): a result that is not read as the native module writes it, which no input causes,
// is an `Error` of the package, not a wrong value, also where the count of its numbers agrees.
// Forged results of the module of the layer in the checkout; an installed package exports no
// reader.

import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { test } from 'node:test';

const MODULE = new URL('../dist/flat.js', import.meta.url);
const skip = !existsSync(MODULE) && 'an installed package exports no reader';

/** Whether reading `numbers` with `read` throws the `Error` of a result not read as written. */
async function refused(numbers, read) {
  const { Flat } = await import(MODULE.href);
  try {
    Flat.read(new Float64Array(numbers), read);
  } catch (e) {
    return e.constructor === Error && /is not read as the native module wrote it/.test(e.message);
  }
  return false;
}

test('a result is read as the native module writes it', { skip }, async () => {
  const { Flat } = await import(MODULE.href);
  const value = Flat.read(new Float64Array([2, 1, 3, 0, 2, 97, 8722, 1, -1, 2]), (r) => [
    r.list((t) => t.option((u) => u.number())),
    r.text(),
    r.boolean(),
    r.rational(),
  ]);
  assert.deepEqual(value.slice(0, 3), [[3, undefined], 'a−', true]);
  assert.deepEqual([value[3].numerator, value[3].denominator], [-1, 2]);
});

test('a number the native module writes at no place is refused, the count agreeing or not', { skip }, async () => {
  // Booleans and the tags of options: 0 or 1.
  for (const x of [2, -1, 0.5, NaN]) {
    assert.ok(await refused([x], (r) => r.boolean()), String(x));
    assert.ok(await refused([x, 3], (r) => r.option((t) => t.number())), String(x));
  }
  // Lengths: counts of the numbers left.
  for (const x of [-1, 0.5, 3, NaN]) {
    assert.ok(await refused([x, 1, 2], (r) => r.numbers()), String(x));
    assert.ok(await refused([x, 1, 2], (r) => r.list((t) => t.number())), String(x));
  }
  // The units of a text: integers from 0 to 65535.
  for (const x of [65536, -1, 97.5]) assert.ok(await refused([1, x], (r) => r.text()), String(x));
  // Rationals: integers within ±(2⁵³ − 1), the denominator positive.
  for (const parts of [[1, 0], [1, -2], [0.5, 2], [2 ** 53, 1]]) {
    assert.ok(await refused(parts, (r) => r.rational()), String(parts));
  }
  // Numbers left over, and numbers read past the end.
  assert.ok(await refused([1, 5, 6], (r) => r.numbers()));
  assert.ok(await refused([1], (r) => [r.number(), r.number()]));
});

test('a key or a field that the native module gives the layer no counterpart of is a mismatch', { skip }, async () => {
  // A family or an ordinal of a key the layer has no singleton of, and fields of a specification
  // that the layer did not write as the native module reads them: an `Error` of the package, as
  // a result not read as written, not a refusal of a caller's value.
  await import('symcrys');
  const { keyOf } = await import(new URL('../dist/keys.js', import.meta.url).href);
  const { call } = await import(new URL('../dist/errors.js', import.meta.url).href);
  const native = await import(new URL('../pkg/symcrys_wasm.js', import.meta.url).href);
  const mismatch = (f, pattern) =>
    assert.throws(f, (e) => e.constructor === Error && pattern.test(e.message) && /do not match$/.test(e.message));
  assert.equal(String(keyOf('CrystalClass', 0)), '1');
  mismatch(() => keyOf('CrystalClass', 32), /^symcrys: the native module gave the ordinal 32 of a key of CrystalClass, which has 32: /);
  mismatch(() => keyOf('SpaceGroup', 0), /^symcrys: the native module gave the family SpaceGroup, of no class of keys /);
  mismatch(() => keyOf('toString', 0), /^symcrys: the native module gave the family toString, /);
  const spec = ['One', 'Polar', 'General'];
  mismatch(() => call(() => native.tensor_spec_equals(spec, spec.slice(0, 2))), /^TensorSpec\.equals: a specification has /);
  mismatch(
    () => call(() => native.magnetic_tensor_spec_equals([...spec, 'Even'], spec)),
    /^MagneticTensorSpec\.equals: a magnetic specification has /,
  );
});

test('a value that only the layer passes and the native module does not read is a mismatch', { skip }, async () => {
  // The family and the ordinal of a key, the kind of a site or of a vector, and a point as
  // indices, which the layer passes of what it holds and never of a caller's value: an `Error`
  // of the package in one text, not a refusal of a caller's value.
  const { CoordinateChange } = await import('symcrys');
  const { changeInput } = await import(new URL('../dist/change.js', import.meta.url).href);
  const { vectorInput } = await import(new URL('../dist/vectors.js', import.meta.url).href);
  const { call } = await import(new URL('../dist/errors.js', import.meta.url).href);
  const native = await import(new URL('../pkg/symcrys_wasm.js', import.meta.url).href);
  const mismatch = (f, message) =>
    assert.throws(f, (e) => {
      assert.equal(e.constructor, Error);
      assert.equal(e.message, `${message}: the layer and the native module of the package do not match`);
      return true;
    });
  assert.equal(call(() => native.key_ordinal('CrystalClass', 31)), 31);
  for (const ordinal of [32, -1, 0.5]) {
    mismatch(
      () => call(() => native.key_ordinal('CrystalClass', ordinal)),
      `CrystalClass.ordinal: the position of the key is ${ordinal}, and the family has 32 keys`,
    );
  }
  mismatch(
    () => call(() => native.key_ordinal('CrystalClass', '0')),
    'CrystalClass.ordinal: the position of the key must be a number, not string',
  );
  mismatch(
    () => call(() => native.space_schoenflies_symbol('PlaneGroup', 0)),
    'key.schoenfliesSymbol: symcrys answers this for no group of the family PlaneGroup',
  );
  mismatch(
    () => call(() => native.key_ordinal('SpaceGroup', 0)),
    'key.ordinal: symcrys answers this for no group of the family SpaceGroup',
  );
  mismatch(() => call(() => native.key_ordinal(3, 0)), 'key.ordinal: the family must be a string, not number');
  mismatch(
    () => call(() => native.setting_site_symmetry('CrystalClass', 0, 1, 'xyz', new Float64Array([0, 0, 1]))),
    'Setting.siteSymmetry: the kind of the site is Uvw or Hkl, not xyz',
  );
  mismatch(
    () => call(() => native.site_symmetry_point_group('xyz', false, false, new Float64Array())),
    'SiteSymmetry.pointGroup: the kind of the site is Uvw, Hkl, exact or float, not xyz',
  );
  const operation = 'CoordinateChange.point';
  const change = changeInput(CoordinateChange.identity(2), operation);
  mismatch(
    () => call(() => native.coordinate_change_point(change, 'xyz', new Float64Array([2, 1, 0]))),
    'CoordinateChange.point: the kind of the point is indices, exact or float, not xyz',
  );
  mismatch(
    () =>
      call(() =>
        native.coordinate_change_point(change, 'indices', vectorInput('indices', [1, 0], 'the point', operation)),
      ),
    'CoordinateChange.point: the point is passed as indices',
  );
  // An input not read as the layer wrote it: a number left over.
  const drifted = new Float64Array([...change, 7]);
  mismatch(
    () => call(() => native.coordinate_change_inverse(drifted)),
    `CoordinateChange.inverse: an input of ${drifted.length} numbers is not read as the layer wrote it`,
  );
});
