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

test('a point passed to the native module as indices is refused in one text', { skip }, async () => {
  // The layer passes a point exact or in floating point only (`pointInput`); the native module
  // refuses indices in one text for every question of a point.
  const { CoordinateChange } = await import('symcrys');
  const { changeInput } = await import(new URL('../dist/change.js', import.meta.url).href);
  const { vectorInput } = await import(new URL('../dist/vectors.js', import.meta.url).href);
  const { call } = await import(new URL('../dist/errors.js', import.meta.url).href);
  const native = await import(new URL('../pkg/symcrys_wasm.js', import.meta.url).href);
  const operation = 'CoordinateChange.point';
  assert.throws(
    () =>
      call(() =>
        native.coordinate_change_point(
          changeInput(CoordinateChange.identity(2), operation),
          'indices',
          vectorInput('indices', [1, 0], 'the point', operation),
        ),
      ),
    new TypeError('CoordinateChange.point: the point is an array of coordinates, not indices'),
  );
});
