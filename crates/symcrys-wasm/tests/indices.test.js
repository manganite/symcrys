// The indices and coordinates (`crates/MAPPING.md`, "Crystal forms and indices", `Coordinates`):
// `Hkl`, `Uvw`, `Hkil`, `Uvtw`, `SymbolicIndex`, `SymbolicIndices` and `Coordinates`, with the values
// that the crate's tests anchor in print, the refusals of the boundary and of the crate, the JSON
// forms and immutability.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  Coordinates,
  Hkil,
  Hkl,
  SymbolicIndex,
  Rational,
  SymbolicIndices,
  SymcrysError,
  Uvtw,
  Uvw,
} from 'symcrys';

/** Asserts that `f` throws a `SymcrysError` of the kind, with the data given. */
function throwsKind(f, kind, data) {
  assert.throws(f, (e) => {
    assert.ok(e instanceof SymcrysError, String(e));
    assert.equal(e.kind, kind, e.message);
    if (data !== undefined) assert.deepEqual({ ...e.data }, data);
    return true;
  });
}

/** Asserts that `f` throws an error of the language of the class, with the message given. */
function throwsError(f, type, message) {
  assert.throws(f, (e) => {
    assert.equal(e.constructor, type, String(e));
    if (message !== undefined) assert.equal(e.message, message);
    return true;
  });
}

/** The integers divided by their greatest common divisor, signs kept. */
function reduced(v) {
  const gcd = (a, b) => (b === 0 ? Math.abs(a) : gcd(b, a % b));
  const g = v.reduce(gcd, 0);
  return v.map((x) => x / g + 0);
}

test('the conversions between three and four indices are those of Frank', () => {
  // Frank, Acta Cryst. 18, 862 (1965), Eqs. (19)–(22), p. 864, as tests/indices_reference.rs
  // re-parses them: planes index to index, directions up to a positive factor, reduced.
  for (const [s, t, u] of [[1, 0, 0], [1, -1, 0], [2, 1, 3], [-3, 5, -2], [0, 0, 1], [4, -2, 6]]) {
    // Eq. (22): (hkl) → (hkil), i = −(h + k).
    assert.deepEqual(new Hkl(s, t, u).toHkil().indices(), [s, t, 0 - s - t, u]);
    // Eq. (21): (hkil) → (hkl).
    assert.deepEqual(new Hkil(s, t, -s - t, u).toHkl().indices, [s, t, u]);
    // Eq. (20): [uvw] → [uvtw] = [2u − v, 2v − u, −(u + v), 3w].
    assert.deepEqual(new Uvw(s, t, u).toUvtw().indices(), reduced([2 * s - t, 2 * t - s, -(s + t), 3 * u]));
    // Eq. (19): [uvtw] → [uvw] = [u − t, v − t, w].
    const t4 = 0 - s - t;
    assert.deepEqual(new Uvtw(s, t, t4, u).toUvw().indices, reduced([s - t4, t - t4, u]));
  }
  assert.equal(new Uvw(1, 0, 0).toUvtw().toString(), '[2-1-10]');
  assert.equal(new Uvtw(2, -1, -1, 0).toUvw().toString(), '[100]');
});

test('the text forms read and write the indices', () => {
  assert.equal(new Hkl(1, -1, 0).toString(), '(1-10)');
  assert.equal(new Hkl(10, -1, 0).toString(), '(10,-1,0)');
  assert.equal(new Uvw(1, 1).toString(), '[11]');
  assert.equal(new Uvw(-12).toString(), '[-12]');
  assert.deepEqual(Hkl.parse('(1 -1 0)', 3).indices, [1, -1, 0]);
  assert.deepEqual(Hkl.parse('(12)', 2).indices, [1, 2]);
  assert.deepEqual(Hkl.parse('(12)', 1).indices, [12]);
  assert.deepEqual(Uvw.parse('[10,-1,0]', 3).indices, [10, -1, 0]);
  assert.deepEqual(Hkil.parse('(10,-10,0,0)').indices(), [10, -10, 0, 0]);
  assert.deepEqual(Uvtw.parse('[2 -1 -1 0]').indices(), [2, -1, -1, 0]);
  for (const value of [new Hkl(1, -1, 0), new Hkl(10, 0), new Hkl(-3)]) {
    assert.ok(Hkl.parse(value.toString(), value.indices.length).equals(value));
  }
  for (const value of [new Hkil(1, -1, 0, 2), new Hkil(10, -10, 0, 0)]) {
    assert.ok(Hkil.parse(value.toString()).equals(value));
  }
  throwsKind(() => Hkl.parse('(1-1)', 3), 'Parse', {
    operation: 'Hkl.parse',
    input: '(1-1)',
    expected: 'one Miller index per axis (3 in all) in (), such as (1-10) or (10,-1,0)',
  });
  throwsKind(() => Uvtw.parse('[1100]'), 'InvalidInput');
});

test('reduction and the zone law are those of the crate', () => {
  assert.equal(new Hkl(2, -2, 0).reduced().toString(), '(1-10)');
  assert.equal(new Uvw(3, -3, 6).reduced().toString(), '[1-12]');
  // The zone law hu + kv + lw = 0: the cross product, its sign following the order of the planes.
  assert.equal(new Hkl(1, 0, 0).zoneAxis(new Hkl(0, 1, 0))?.toString(), '[001]');
  assert.equal(new Hkl(1, 1, 0).zoneAxis(new Hkl(1, -1, 0))?.toString(), '[00-1]');
  assert.equal(new Hkl(1, 0, 0).zoneAxis(new Hkl(-2, 0, 0)), undefined);
  throwsKind(() => new Uvw(0, 0, 0).reduced(), 'ZeroVector', { operation: 'Uvw.reduced' });
  throwsKind(() => new Hkl(0, 0, 0).zoneAxis(new Hkl(1, 0, 0)), 'ZeroVector', { operation: 'Hkl.zoneAxis' });
  throwsKind(() => new Uvtw(0, 0, 0, 0).toUvw(), 'ZeroVector', { operation: 'Uvtw.toUvw' });
});

test('equality and order are those of the crate', () => {
  assert.ok(new Hkl(1, 0, 0).equals(new Hkl(1, 0, 0)));
  assert.ok(!new Hkl(1, 0).equals(new Hkl(1, 0, 0)));
  assert.ok(!new Uvtw(2, -1, -1, 0).equals(new Uvtw(4, -2, -2, 0)));
  assert.ok(new Hkil(1, -1, 0, 0).equals(Hkil.parse('(1-100)')));
  const sorted = [new Hkl(1, 0, 0), new Hkl(0, 0, 1), new Hkl(0, 1, 0)].sort(Hkl.compare);
  assert.deepEqual(sorted.map(String), ['(001)', '(010)', '(100)']);
  assert.equal(Uvw.compare(new Uvw(1, 0, 0), new Uvw(0, 1, 0)), 1);
  assert.equal(Hkil.compare(new Hkil(0, 0, 0, 1), new Hkil(1, -1, 0, 0)), -1);
  assert.equal(Uvtw.compare(new Uvtw(2, -1, -1, 0), new Uvtw(2, -1, -1, 0)), 0);
  throwsError(() => Hkl.compare(new Hkl(1, 0), new Hkl(1, 0, 0)), RangeError,
    'Hkl.compare: b is of dimension 3, and the dimension is 2: pass one of dimension 2');
  throwsError(() => new Hkl(1, 0, 0).equals(new Uvw(1, 0, 0)), TypeError, 'Hkl.equals: other must be an instance of Hkl, not an instance of Uvw');
});

test('the boundary refuses indices of another type, number or range', () => {
  throwsError(() => new Hkl(), RangeError,
    'Hkl: there are 0 entries in the indices, and symcrys computes in 1, 2 and 3 dimensions: pass 1, 2 or 3 entries, one per axis');
  throwsError(() => new Uvw(1, 2, 3, 4), RangeError);
  throwsError(() => new Hkl(1.5), TypeError, 'Hkl: entry 0 of the indices must be an integer, not 1.5');
  throwsError(() => new Uvw('1'), TypeError, 'Uvw: entry 0 of the indices must be a number, not string');
  throwsKind(() => new Hkl(2 ** 53, 0, 0), 'Overflow', { operation: 'Hkl' });
  throwsKind(() => new Hkil(1, 1, 0, 0), 'InvalidInput', {
    operation: 'Hkil',
    reason: 'the third index i is not −(h + k): pass i = −(h + k)',
  });
  throwsKind(() => new Uvtw(1, 1, 0, 0), 'InvalidInput');
  throwsKind(() => new Hkil(-(2 ** 53), 0, 2 ** 53, 0), 'Overflow');
  throwsError(() => new Hkl(1, 0).toHkil(), RangeError,
    'Hkl.toHkil: symcrys has this for indices of dimension 3 only, not of dimension 2');
  throwsError(() => new Uvw(1).toUvtw(), RangeError,
    'Uvw.toUvtw: symcrys has this for indices of dimension 3 only, not of dimension 1');
  throwsError(() => new Hkl(1, 0, 0).zoneAxis(new Hkl(1, 0)), RangeError,
    'Hkl.zoneAxis: the other face is of dimension 2, and the dimension is 3: pass one of dimension 3');
  throwsError(() => Hkl.parse('(1-1)', 4), RangeError,
    'Hkl.parse: the dimension is 4, and symcrys computes in 1, 2 and 3 dimensions: pass 1, 2 or 3');
  throwsError(() => Hkl.parse('(1-1)', 2.5), TypeError, 'Hkl.parse: the dimension must be an integer, not 2.5');
  throwsError(() => Uvw.parse(110, 3), TypeError, 'Uvw.parse: the text must be a string, not number');
});

test('the JSON forms are the fields and read back as the values', () => {
  for (const value of [new Hkl(1, -1, 0), new Uvw(2, 1), new Hkil(1, 0, -1, 2), new Uvtw(2, -1, -1, 0)]) {
    const type = value.constructor;
    assert.ok(type.fromJSON(JSON.parse(JSON.stringify(value))).equals(value), String(value));
  }
  assert.equal(JSON.stringify(new Hkl(1, -1, 0)), '{"indices":[1,-1,0]}');
  assert.equal(JSON.stringify(new Hkil(1, -1, 0, 0)), '{"indices":[1,-1,0,0]}');
  throwsError(() => Hkl.fromJSON(5), TypeError, 'Hkl.fromJSON: the JSON form of Hkl is an object { indices }, not number');
  throwsError(() => Uvw.fromJSON({ indices: 'x' }), TypeError, 'Uvw.fromJSON: indices must be an array, not string');
  throwsError(() => Hkil.fromJSON({ indices: [1, -1, 0] }), RangeError);
  throwsKind(() => Uvtw.fromJSON({ indices: [1, 1, 0, 0] }), 'InvalidInput', {
    operation: 'Uvtw.fromJSON',
    reason: 'the third index t is not −(u + v): pass t = −(u + v)',
  });
});

test('the indices are immutable', () => {
  const face = new Hkl(1, 0, 0);
  assert.ok(Object.isFrozen(face) && Object.isFrozen(face.indices));
  assert.throws(() => {
    face.indices[0] = 2;
  }, TypeError);
  assert.ok(Object.isFrozen(new Hkil(1, -1, 0, 0).indices()));
  const form = new SymbolicIndex([1, 0, 0], 0);
  assert.ok(Object.isFrozen(form) && Object.isFrozen(form.coefficients()));
});

test('the symbolic Miller indices are those that ITA prints', () => {
  // ITA 2016 Table 3.2.3.2, 6/mmm, p. 764, as tests/crystal_forms_reference.rs compares them.
  for (const printed of ['h,k,i,l', 'h,k,i,0', 'h,0,-h,l', 'h,h,-2h,l', '1,0,-1,0', '1,1,-2,0', '0,0,0,1']) {
    const indices = SymbolicIndices.parse(printed, 3);
    assert.equal(indices.toString(), printed);
    assert.ok(indices.hasI());
  }
  // m-3m, p. 769: (hhl), (0kl).
  for (const printed of ['h,h,l', '0,k,l', '1,1,1']) {
    assert.equal(SymbolicIndices.parse(printed, 3).toString(), printed);
  }
  const prism = SymbolicIndices.parse('h,h,-2h,l', 3);
  assert.deepEqual(prism.indices().map(String), ['h', 'h', 'l']);
  assert.equal(prism.i()?.toString(), '-2h');
  assert.equal(SymbolicIndices.parse('h,k,l', 3).i(), undefined);
  assert.equal(prism.substitute(new Hkl(1, 0, 3)).toString(), '(113)');
  assert.ok(SymbolicIndices.parse('h,k,-h-k,l', 3).equals(SymbolicIndices.parse('h,k,i,l', 3)));
  assert.ok(!SymbolicIndices.parse('h,k', 2).equals(SymbolicIndices.parse('h,k,l', 3)));
  assert.equal(SymbolicIndices.parse('h', 1).toString(), 'h');
  const reason =
    'the third index, i of hexagonal axes, is not the negative sum of the first two: pass that sum, such as -2h ' +
    'after h,h, or i after h,k';
  throwsKind(() => SymbolicIndices.parse('h,k,-2h,l', 3), 'InvalidInput', { operation: 'SymbolicIndices.parse', reason });
  throwsKind(() => SymbolicIndices.fromJSON({ text: 'h,k,l,0', dimension: 3 }), 'InvalidInput', {
    operation: 'SymbolicIndices.fromJSON',
    reason,
  });
  throwsKind(() => SymbolicIndices.parse('h,0,l', 3).substitute(new Hkl(0, 1, 0)), 'InvalidInput');
  throwsError(() => prism.substitute(new Hkl(1, 0)), RangeError);
  throwsKind(() => SymbolicIndices.parse('h,k,l', 2), 'Parse');
  throwsError(() => SymbolicIndices.parse('h', 0), RangeError);
  const json = JSON.stringify(prism);
  assert.equal(json, '{"text":"h,h,-2h,l","dimension":3}');
  assert.ok(SymbolicIndices.fromJSON(JSON.parse(json)).equals(prism));
  throwsError(() => SymbolicIndices.fromJSON('h,k,l'), TypeError);
  // The JSON form is read by the crate: a text it does not read is refused, and the value holds
  // the crate's text of the indices.
  throwsKind(() => SymbolicIndices.fromJSON({ text: 'h,k,q', dimension: 3 }), 'Parse');
  throwsKind(() => SymbolicIndices.fromJSON({ text: 'h,k,l', dimension: 2 }), 'Parse');
  const read = SymbolicIndices.fromJSON({ text: 'h, k, -h-k, l', dimension: 3 });
  assert.deepEqual(read.toJSON(), { text: 'h,k,i,l', dimension: 3 });
  throwsError(() => SymbolicIndices.fromJSON({ text: 'h', dimension: 4 }), RangeError);
  assert.throws(() => new SymbolicIndices('h', 1), TypeError);
});

test('an index form is its coefficients, of the letters of its dimension', () => {
  // ITA 2016 Table 3.2.3.2 writes the index i as an expression, (hk(2k−h)) as h,k,2k-h.
  const form = SymbolicIndex.parse('2k-h', 3);
  assert.deepEqual(form.coefficients(), [-1, 2, 0]);
  assert.equal(form.constant(), 0);
  assert.equal(form.toString(), '2k-h');
  assert.equal(form.value(new Hkl(1, 2, 3)), 3);
  assert.ok(SymbolicIndex.parse('i', 3).equals(new SymbolicIndex([-1, -1, 0], 0)));
  assert.equal(new SymbolicIndex([1, -1, 0], 0).toString(), 'h-k');
  assert.ok(SymbolicIndex.parse('-h+2k', 3).equals(form));
  assert.ok(SymbolicIndex.default(3).equals(new SymbolicIndex([0, 0, 0], 0)));
  assert.equal(JSON.stringify(form), '{"coefficients":[-1,2,0],"constant":0}');
  assert.ok(SymbolicIndex.fromJSON(JSON.parse(JSON.stringify(form))).equals(form));
  // ITA 2016 Table 3.2.3.1, 3m1, p. 744: the edge (h k i) with i = −(h + k), of h and k only.
  const i = SymbolicIndex.parse('i', 2);
  assert.deepEqual(i.coefficients(), [-1, -1]);
  assert.equal(i.toString(), '-h-k');
  assert.equal(i.value(new Hkl(5, 2)), -7);
  assert.ok(SymbolicIndex.default(2).equals(SymbolicIndex.parse('0', 2)));
  assert.ok(!SymbolicIndex.parse('h', 2).equals(SymbolicIndex.parse('h', 3)));
  assert.deepEqual(SymbolicIndex.fromJSON({ coefficients: [1, 1], constant: 0 }).toJSON(), { coefficients: [1, 1], constant: 0 });
  // On the line one letter, h; no i, which needs h and k.
  const line = SymbolicIndex.parse('-2h+1', 1);
  assert.deepEqual([line.coefficients(), line.constant()], [[-2], 1]);
  assert.equal(line.toString(), '1-2h');
  assert.equal(line.value(new Hkl(3)), -5);
  throwsKind(() => SymbolicIndex.parse('l', 2), 'Parse');
  throwsKind(() => SymbolicIndex.parse('i', 1), 'Parse');
  throwsError(() => SymbolicIndex.parse('h', 4), RangeError);
  throwsError(() => SymbolicIndex.default(0), RangeError);
  throwsError(() => form.value(new Hkl(1, 2)), RangeError);
  throwsError(() => new SymbolicIndex([1, 0, 0, 0], 0), RangeError);
  throwsError(() => new SymbolicIndex([], 0), RangeError);
  throwsKind(() => new SymbolicIndex([2 ** 52, 0, 0], 0).value(new Hkl(4, 0, 0)), 'Overflow', { operation: 'SymbolicIndex.value' });
  throwsKind(() => SymbolicIndex.parse('hk', 3), 'Parse');
  throwsError(() => form.value([1, 2, 3]), TypeError, 'SymbolicIndex.value: values must be an instance of Hkl, not an array');
  throwsError(() => new SymbolicIndex([1, 0, 0]), TypeError, 'SymbolicIndex: the constant must be a number, not undefined');
  throwsError(() => new SymbolicIndex(1, 0, 0, 0), TypeError, 'SymbolicIndex: the coefficients must be an array, not number');
  throwsError(() => SymbolicIndex.fromJSON({ h: 1, k: 0, l: 0, constant: 0 }), TypeError);
});

test('the point of coordinates is exact for rationals and in floating point for numbers', () => {
  // The position 4c of p4gm, x,x+1/2 (ITA 2016 p. 187).
  const c = Coordinates.parse('x,x+1/2');
  assert.deepEqual(c.substitute([new Rational(1, 4), Rational.ZERO]).map(String), ['1/4', '3/4']);
  assert.deepEqual(c.substitute([0.125, 7]), [0.125, 0.625]);
  assert.deepEqual(Coordinates.parse('-x+2y+1/2,x,0').substitute([0.25, 0.5, 0]), [1.25, 0.25, 0]);
  const operation = 'Coordinates.substitute';
  throwsKind(() => c.substitute([0.5, NaN]), 'NotFinite', { operation });
  throwsKind(() => c.substitute([Number.MAX_VALUE, Infinity]), 'NotFinite', { operation });
  throwsKind(() => Coordinates.parse('2x').substitute([Number.MAX_VALUE]), 'OutOfRange', { operation });
  throwsError(() => c.substitute([0.5]), RangeError,
    'Coordinates.substitute: there is 1 entry in the vector of values, and the dimension is 2: pass 2 entries');
  throwsError(() => c.substitute('x'), TypeError,
    'Coordinates.substitute: the vector of values must be an array of numbers or Rationals, not string');
  throwsError(() => c.substitute([Rational.ZERO, 0]), TypeError,
    'Coordinates.substitute: the vector of values is exact where every entry is a Rational and in floating point where every entry is a number, not a mix of both');
});

test('the coordinates are those that ITA prints', () => {
  // ITA 2016 Table 3.2.3.2, 6/mmm, p. 764, positions e and f, as tests/wyckoff_reference.rs
  // compares them.
  for (const printed of ['x,2x,z', '-2x,-x,z', '-x+y,-x,z', 'x-y,-y,-z', 'x,y,0', '0,0,z']) {
    assert.equal(Coordinates.parse(printed).toString(), printed);
  }
  assert.deepEqual(Coordinates.parse('-x+y,-x,z').linear, [[-1, 1, 0], [-1, 0, 0], [0, 0, 1]]);
  // The plane group p2mg, ITA 2016 p. 182: positions c and d.
  for (const printed of ['1/4,y', '3/4,-y', '-x+1/2,y', 'x+1/2,-y']) {
    assert.equal(Coordinates.parse(printed).toString(), printed);
  }
  const c = Coordinates.parse('3/4,-y');
  assert.deepEqual(c.linear, [[0, 0], [0, -1]]);
  assert.deepEqual(c.constant.map(String), ['3/4', '0']);
  assert.ok(new Coordinates({ linear: [[0, 0], [0, -1]], constant: [new Rational(3, 4), Rational.ZERO] }).equals(c));
  // Made of the object of its fields, its JSON form.
  assert.ok(new Coordinates(c.toJSON()).equals(c));
  assert.equal(Coordinates.fromLinear([[1, 0, 0], [1, 0, 0], [0, 0, 0]]).toString(), 'x,x,0');
  assert.ok(!Coordinates.parse('x').equals(Coordinates.parse('x,0')));
  assert.ok(Coordinates.fromJSON(JSON.parse(JSON.stringify(c))).equals(c));
  throwsKind(() => Coordinates.parse('x,y,z,w'), 'Parse');
  // The terms of a coordinate read in any order, each letter and the constant once.
  assert.ok(Coordinates.parse('1/2-x,y').equals(Coordinates.parse('-x+1/2,y')));
  assert.equal(Coordinates.parse('1/2-x,y').toString(), '-x+1/2,y');
  // An index 0 with a sign is read in no dimension, so that no dimension is named.
  for (const text of ['[-0]', '[1-0]']) {
    assert.throws(() => Uvw.parse(text, 2), (e) => {
      assert.ok(e instanceof SymcrysError, String(e));
      assert.ok(e.message.endsWith('; an index 0 has no sign: write 0'), e.message);
      return true;
    });
  }
  throwsKind(() => Coordinates.parse('x+x,y'), 'Parse', {
    operation: 'Coordinates.parse',
    input: 'x+x,y',
    expected: 'one coordinate for each of the parameters x, y, each a sum of terms in them and a constant, ' +
      'separated by commas where there are several, such as -x+1/2,y; x stands twice in x+x, where each ' +
      'letter stands once: write it once, with the sum of its coefficients, or leave it out where the sum is zero',
  });
  throwsError(() => new Coordinates({ linear: [[1, 0], [0, 1]], constant: [Rational.ZERO, 0] }), TypeError,
    'Coordinates: entry 1 of constant must be an instance of Rational, not number');
  throwsError(() => new Coordinates({ linear: [[1, 0], [0, 1]], constant: [Rational.ZERO] }), RangeError,
    'Coordinates: there is 1 entry in constant, and the dimension is 2: pass 2 entries');
  throwsError(() => new Coordinates({ linear: [[1, 0], [0]], constant: [Rational.ZERO, Rational.ZERO] }), RangeError,
    'Coordinates: there is 1 entry in row 1 of linear, and the dimension is 2: pass 2 entries');
  throwsError(() => Coordinates.fromJSON({ linear: [[1], [0]], constant: [{ numerator: 0, denominator: 1 }] }), RangeError,
    'Coordinates.fromJSON: there is 1 entry in row 0 of linear, and the dimension is 2: pass 2 entries');
  throwsError(() => new Coordinates([[1, 0], [0, 1]], [Rational.ZERO, Rational.ZERO]), TypeError,
    'Coordinates: the coordinates must be an object, not an array');
  throwsError(() => new Coordinates({ linear: [[1, 0], {}], constant: [Rational.ZERO, Rational.ZERO] }), TypeError,
    'Coordinates: row 1 of linear must be an array, not an object');
  throwsError(() => Coordinates.fromLinear([[1, 0.5], [0, 1]]), TypeError);
  assert.ok(Object.isFrozen(c) && Object.isFrozen(c.linear[0]) && Object.isFrozen(c.constant));
});

test('an integer of a result beyond ±(2⁵³ − 1) is refused as an overflow, never rounded', () => {
  const big = 2 ** 53 - 1;
  // Read from text, the integers of the crate are wider than those of JavaScript.
  throwsKind(() => Hkl.parse('(9007199254740993,0,0)', 3), 'Overflow', { operation: 'Hkl.parse' });
  throwsKind(() => Uvw.parse('[9007199254740993]', 1), 'Overflow', { operation: 'Uvw.parse' });
  throwsKind(() => Hkil.parse('(9007199254740993,-9007199254740993,0,1)'), 'Overflow', { operation: 'Hkil.parse' });
  throwsKind(() => Uvtw.parse('[9007199254740993,-9007199254740993,0,1]'), 'Overflow', { operation: 'Uvtw.parse' });
  throwsKind(() => SymbolicIndex.parse('9007199254740993h', 3), 'Overflow', { operation: 'SymbolicIndex.parse' });
  // i = −(h + k) beyond them.
  throwsKind(() => new Hkl(big, 1, 0).toHkil(), 'Overflow', { operation: 'Hkl.toHkil' });
  // The zone axis (3, −3(2⁵² + 1), 2⁵² + 1), its indices coprime.
  throwsKind(() => new Hkl(2 ** 52 + 1, 1, 0).zoneAxis(new Hkl(0, 1, 3)), 'Overflow', { operation: 'Hkl.zoneAxis' });
  // [2u − v, 2v − u, −(u + v), 3w] = [2⁵⁴ − 2, …, 3], coprime.
  throwsKind(() => new Uvw(big, 0, 1).toUvtw(), 'Overflow', { operation: 'Uvw.toUvtw' });
  // [u − t, v − t, w] = [2⁵³ + 1, 2⁵² + 2, 1].
  throwsKind(() => new Uvtw(2 ** 52, 1, -(2 ** 52 + 1), 1).toUvw(), 'Overflow', { operation: 'Uvtw.toUvw' });
  throwsKind(() => SymbolicIndices.parse('2h,k,l', 3).substitute(new Hkl(2 ** 52, 0, 1)), 'Overflow', {
    operation: 'SymbolicIndices.substitute',
  });
  throwsKind(() => SymbolicIndices.parse('9007199254740993h,k,l', 3).indices(), 'Overflow', {
    operation: 'SymbolicIndices.indices',
  });
  throwsKind(() => SymbolicIndices.parse('9007199254740992h,h,-9007199254740993h,l', 3).i(), 'Overflow', {
    operation: 'SymbolicIndices.i',
  });
  throwsKind(() => Coordinates.parse('9007199254740993x'), 'Overflow', { operation: 'Coordinates.parse' });
  throwsKind(() => Coordinates.parse('1/9007199254740993'), 'Overflow', { operation: 'Coordinates.parse' });
  // At the bound the results are exact.
  assert.deepEqual(new Hkl(big - 1, 1, 0).toHkil().indices(), [big - 1, 1, -big, 0]);
});

test('the coordinates of a text are read in the first dimension in which the crate reads them', () => {
  for (const [text, dimension] of [['1/4', 1], ['x,1/2', 2], ['x,1/2,-z', 3]]) {
    assert.equal(Coordinates.parse(text).linear.length, dimension, text);
  }
  // A text read in no dimension: the crate's refusal in the dimension of its coordinates, of
  // any other number in three dimensions.
  for (const [text, parameters] of [['x,q', 'x, y'], ['x,y,z,w', 'x, y, z']]) {
    assert.throws(() => Coordinates.parse(text), (e) => {
      assert.equal(e.kind, 'Parse');
      assert.ok(e.message.includes(`one coordinate for each of the parameters ${parameters},`), e.message);
      return true;
    });
  }
});
