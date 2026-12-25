// Lattice bases and the parameters of cells (`crates/MAPPING.md`, the module `lattices`, and
// "Changes of coordinates"): `LatticeBasis`, `CellParameters`, `PlaneCellParameters` and
// `CellAngles`, with the values that the crate's tests anchor in print, the kinds of argument of
// the questions of directions and faces, the refusals of the boundary and of the crate, the JSON
// forms and immutability.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  CellAngles,
  CellParameters,
  Hkl,
  LatticeBasis,
  PlaneCellParameters,
  Rational,
  SymcrysError,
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

/** Asserts that two arrays of numbers agree within `tolerance`, entry by entry. */
function near(actual, expected, tolerance = 1e-15) {
  assert.equal(actual.length, expected.length);
  actual.forEach((x, i) => {
    if (Array.isArray(x)) near(x, expected[i], tolerance);
    else assert.ok(Math.abs(x - expected[i]) <= tolerance, `${actual} against ${expected}`);
  });
}

const hexagonal = new CellParameters({ a: 1, b: 1, c: 1, alpha: 90, beta: 90, gamma: 120 });

test('the basis of a cell is that of the frame of ITC Vol. B', () => {
  // ITC Vol. B, 3rd ed. (2008), § 1.1.5.2, Eqs. (1.1.5.12)–(1.1.5.14), p. 8, with x = e₁,
  // y = −e₃, z = e₂, as tests/cell_frame_reference.rs checks it: a along x, b in the xy plane,
  // c towards +z; the hexagonal cell exactly.
  assert.deepEqual(hexagonal.latticeBasis().basis(), [[1, -0.5, 0], [0, Math.sqrt(3) / 2, 0], [0, 0, 1]]);
  // A monoclinic cell, unique axis b: c = c (cos β, 0, sin β).
  const beta = (100 * Math.PI) / 180;
  const monoclinic = new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 });
  near(monoclinic.latticeBasis().basis(), [[3, 0, 5 * Math.cos(beta)], [0, 4, 0], [0, 0, 5 * Math.sin(beta)]], 1e-14);
  // A cell of the plane is the section z = 0 of the frame of a cell of space.
  for (const gamma of [55, 60, 90, 104.5, 120]) {
    const plane = new PlaneCellParameters({ a: 3.2, b: 4.7, gamma }).latticeBasis().basis();
    const space = new CellParameters({ a: 3.2, b: 4.7, c: 1, alpha: 90, beta: 90, gamma }).latticeBasis().basis();
    near(plane, space.slice(0, 2).map((row) => row.slice(0, 2)), 4.7 * 4 * Number.EPSILON);
  }
});

test('the metric, the reciprocal basis and the parameters are those of the crate', () => {
  assert.deepEqual(new LatticeBasis([[2, 1, 0], [0, 3, 1], [0, 0, 4]]).metric(), [[4, 2, 0], [2, 10, 3], [0, 3, 17]]);
  assert.equal(hexagonal.latticeBasis().metric()[0]?.[1], -0.5);
  assert.deepEqual(new LatticeBasis([[2, 0], [0, 4]]).reciprocal(), [[0.5, 0], [0, 0.25]]);
  const p = hexagonal.latticeBasis().parameters();
  assert.ok(p instanceof CellParameters);
  assert.deepEqual([p.a, p.b, p.c, p.alpha, p.beta], [1, 1, 1, 90, 90]);
  assert.ok(Math.abs(p.gamma - 120) < 1e-12);
  const plane = new PlaneCellParameters({ a: 1, b: 1, gamma: 120 }).latticeBasis().parameters();
  assert.ok(plane instanceof PlaneCellParameters);
  assert.ok(Math.abs(plane.gamma - 120) < 1e-12);
  assert.deepEqual(hexagonal.angles().toJSON(), { alpha: 90, beta: 90, gamma: 120 });
  throwsError(
    () => new LatticeBasis([[2]]).parameters(),
    RangeError,
    'LatticeBasis.parameters: symcrys has this for lattices of dimension 2 and 3 only, not of dimension 1',
  );
  throwsKind(() => new LatticeBasis([[1e200, 0], [0, 1e200]]).metric(), 'OutOfRange', { operation: 'LatticeBasis.metric' });
});

test('the angles of a cell of hexagonal axes and real edges are exact', () => {
  // a and b at γ = 120°, their faces at 60°, a + b and b − a at a right angle, each exactly, as
  // the angle in floating point lies within a bound on its rounding error from the multiple of 30°.
  const basis = new CellParameters({ a: 4.76, b: 4.76, c: 12.99, alpha: 90, beta: 90, gamma: 120 }).latticeBasis();
  assert.equal(basis.angleBetweenDirections(new Uvw(1, 0, 0), new Uvw(0, 1, 0)), 120);
  assert.equal(basis.angleBetweenFaces(new Hkl(1, 0, 0), new Hkl(0, 1, 0)), 60);
  assert.equal(basis.angleBetweenDirections(new Uvw(1, 1, 0), new Uvw(-1, 1, 0)), 90);
  assert.equal(basis.parameters().gamma, 120);
});

test('directions, faces and their angles are those of the crate, for every kind of argument', () => {
  const h = hexagonal.latticeBasis();
  assert.equal(h.angleBetweenDirections(new Uvw(1, 0, 0), new Uvw(1, 0, 0)), 0);
  assert.equal(h.angleBetweenDirections(new Uvw(1, 0, 0), new Uvw(0, 0, 1)), 90);
  assert.equal(h.angleBetweenDirections(new Uvw(1, 0, 0), new Uvw(0, 1, 0)), 120);
  assert.equal(h.angleBetweenFaces(new Hkl(1, 0, 0), new Hkl(0, 1, 0)), 60);
  // A·[210] = 2a + b, the direction of [1, 1/2, 0] and of (1, 0.5, 0).
  const direction = h.direction(new Uvw(2, 1, 0));
  near(direction, [Math.sqrt(3) / 2, 0.5, 0], 2 * Number.EPSILON);
  const half = new Rational(1, 2);
  assert.deepEqual(h.direction([Rational.ONE, half, Rational.ZERO]), direction);
  assert.deepEqual(h.direction([1, 0.5, 0]), direction);
  const normal = h.faceNormal(new Hkl(1, 0, 0));
  assert.deepEqual(h.faceNormal([new Rational(1, 4), Rational.ZERO, Rational.ZERO]), normal);
  assert.deepEqual(h.faceNormal([0.25, 0, 0]), normal);
  assert.equal(h.angleBetweenDirections(new Uvw(1, 0, 0), [0.5, 0, 0]), 0);
  assert.equal(h.angleBetweenFaces(new Hkl(0, 0, 1), [half, half, Rational.ZERO]), 90);
  const cubic = new LatticeBasis([[2, 0, 0], [0, 2, 0], [0, 0, 2]]);
  assert.equal(cubic.angleBetweenDirections(new Uvw(1, 1, 0), new Uvw(1, 0, 0)), 45);
  throwsKind(() => cubic.direction([NaN, 0, 0]), 'NotFinite', { operation: 'LatticeBasis.direction' });
  throwsKind(() => cubic.faceNormal(new Hkl(0, 0, 0)), 'ZeroVector', { operation: 'LatticeBasis.faceNormal' });
  throwsError(() => cubic.direction(new Hkl(1, 0, 0)), TypeError,
    'LatticeBasis.direction: uvw must be an instance of Uvw or an array of numbers or Rationals, not an instance of Hkl');
  throwsError(() => cubic.faceNormal(new Uvw(1, 0, 0)), TypeError);
  throwsError(() => cubic.direction([1, 0]), RangeError,
    'LatticeBasis.direction: there are 2 entries in the direction, and the dimension is 3: pass 3 entries');
  throwsError(() => cubic.direction([Rational.ONE, 0, 0]), TypeError,
    'LatticeBasis.direction: uvw is exact where every entry is a Rational and in floating point where every entry is a number, not a mix of both');
  throwsError(() => cubic.angleBetweenFaces(new Hkl(1, 0, 0), 'x'), TypeError);
});

test('the volume is that of the crate in each dimension', () => {
  assert.equal(new LatticeBasis([[2, 1, 0], [0, 3, 1], [0, 0, 4]]).volume(), 24);
  assert.equal(new LatticeBasis([[1, 2], [3, 0]]).volume(), 6);
  assert.equal(new LatticeBasis([[-2.5]]).volume(), 2.5);
  throwsKind(() => new LatticeBasis([[1e200, 0], [0, 1e200]]).volume(), 'OutOfRange', { operation: 'LatticeBasis.volume' });
});

test('the coefficients of a Cartesian vector give it again', () => {
  const l = new LatticeBasis([[2, 1, 0], [0, 4, 0], [0, 0, 5]]);
  assert.deepEqual(l.directCoefficients([4, 4, 10]), [1.5, 1, 2]);
  assert.deepEqual(l.reciprocalCoefficients([0.5, 0.25, 0]), [1, 1.5, 0]);
  const h = hexagonal.latticeBasis();
  const direction = h.direction(new Uvw(2, 1, 3));
  near(h.direction(h.directCoefficients(direction)), direction, 4 * Number.EPSILON);
  const normal = h.faceNormal(new Hkl(2, 1, 3));
  near(h.faceNormal(h.reciprocalCoefficients(normal)), normal, 4 * Number.EPSILON);
  throwsKind(() => l.directCoefficients([0, NaN, 0]), 'NotFinite', { operation: 'LatticeBasis.directCoefficients' });
  throwsKind(() => new LatticeBasis([[1e200]]).reciprocalCoefficients([1e200]), 'OutOfRange', {
    operation: 'LatticeBasis.reciprocalCoefficients',
  });
  throwsError(() => l.directCoefficients([1, 0]), RangeError,
    'LatticeBasis.directCoefficients: there are 2 entries in the vector, and the dimension is 3: pass 3 entries');
  throwsError(() => l.reciprocalCoefficients(new Hkl(1, 0, 0)), TypeError);
});

test('a lattice is refused where its basis is no basis', () => {
  throwsKind(() => new LatticeBasis([[1, 0], [0, 0]]), 'Singular', { operation: 'LatticeBasis' });
  throwsKind(() => new LatticeBasis([[NaN, 0], [0, 1]]), 'NotFinite', { operation: 'LatticeBasis' });
  throwsError(() => new LatticeBasis([[1, 0], [0]]), RangeError,
    'LatticeBasis: there is 1 entry in row 1 of basis, and the dimension is 2: pass 2 entries');
  throwsError(() => new LatticeBasis([]), RangeError);
  throwsError(() => new LatticeBasis('x'), TypeError, 'LatticeBasis: basis must be an array, not string');
  throwsError(() => new LatticeBasis([[1, '0'], [0, 1]]), TypeError);
});

test('the parameters of a cell give a lattice where they give a cell', () => {
  assert.equal(new CellAngles({ alpha: 90, beta: 90, gamma: 120 }).isCell(), true);
  assert.equal(new CellAngles({ alpha: 120, beta: 120, gamma: 120 }).isCell(), false);
  assert.equal(new CellAngles({ alpha: 90, beta: 90, gamma: 180 }).isCell(), false);
  throwsKind(() => new CellParameters({ a: 1, b: 1, c: 1, alpha: 120, beta: 120, gamma: 120 }).latticeBasis(), 'InvalidInput');
  throwsKind(() => new CellParameters({ a: -1, b: 1, c: 1, alpha: 90, beta: 90, gamma: 90 }).latticeBasis(), 'InvalidInput', {
    operation: 'CellParameters.latticeBasis',
    reason: 'an edge length is not above 0: pass positive edge lengths',
  });
  throwsKind(() => new PlaneCellParameters({ a: 1, b: 1, gamma: 180 }).latticeBasis(), 'InvalidInput');
  throwsError(() => new CellParameters({ a: '1' }), TypeError, 'CellParameters: a must be a number, not string');
  throwsError(() => new CellParameters({ a: 1, b: 1, c: 1, alpha: 90, beta: 90 }), TypeError,
    'CellParameters: gamma must be a number, not undefined');
  throwsError(() => new CellAngles(5), TypeError, 'CellAngles: the angles must be an object, not number');
  throwsError(() => new PlaneCellParameters([1, 1, 90]), TypeError,
    'PlaneCellParameters: the parameters must be an object, not an array');
});

test('a cell whose basis, rounded, is degenerate is refused as new LatticeBasis refuses its basis', () => {
  // sin γ = 1.1e-6, a tenth inside the bound 1e-6, and an edge b whose entry b sin γ is 1.2 of
  // the smallest subnormal number: it rounds to 1 of them, and the basis is degenerate.
  const gamma = (Math.asin(1.1e-6) * 180) / Math.PI;
  const b = (1.2 / 1.1e-6) * Number.MIN_VALUE;
  assert.equal(new CellAngles({ alpha: 90, beta: 90, gamma }).isCell(), true);
  assert.equal(new PlaneCellParameters({ a: 1, b: 1, gamma }).latticeBasis().basis().length, 2);
  throwsKind(() => new PlaneCellParameters({ a: 1, b, gamma }).latticeBasis(), 'Singular', {
    operation: 'PlaneCellParameters.latticeBasis',
  });
  throwsKind(() => new CellParameters({ a: 1, b, c: 1, alpha: 90, beta: 90, gamma }).latticeBasis(), 'Singular', {
    operation: 'CellParameters.latticeBasis',
  });
});

test('a parameter that is not finite is refused where a value is made, as JSON cannot hold it', () => {
  // A value has a JSON form that reads back as the value (GUIDE.md §5, "Bindings").
  const space = { a: 1, b: 1, c: 1, alpha: 90, beta: 90, gamma: 90 };
  throwsError(() => new CellParameters({ ...space, a: Infinity }), RangeError,
    'CellParameters: a is Infinity, and a value has a JSON form, which holds finite numbers only: pass a finite number');
  throwsError(() => new CellParameters({ ...space, gamma: NaN }), RangeError);
  throwsError(() => CellParameters.fromJSON({ ...space, beta: -Infinity }), RangeError,
    'CellParameters.fromJSON: beta is -Infinity, and a value has a JSON form, which holds finite numbers only: pass a finite number');
  throwsError(() => new PlaneCellParameters({ a: 1, b: NaN, gamma: 90 }), RangeError,
    'PlaneCellParameters: b is NaN, and a value has a JSON form, which holds finite numbers only: pass a finite number');
  throwsError(() => PlaneCellParameters.fromJSON({ a: 1, b: 1, gamma: Infinity }), RangeError);
  throwsError(() => new CellAngles({ alpha: NaN, beta: 90, gamma: 90 }), RangeError,
    'CellAngles: alpha is NaN, and a value has a JSON form, which holds finite numbers only: pass a finite number');
  throwsError(() => CellAngles.fromJSON({ alpha: 90, beta: Infinity, gamma: 90 }), RangeError);
  // What JSON writes of a value is read back as the value.
  const cell = new CellParameters({ ...space, gamma: 120 });
  assert.ok(CellParameters.fromJSON(JSON.parse(JSON.stringify(cell))).equals(cell));
});

test('the JSON forms are the fields and read back as the values', () => {
  const lattice = new LatticeBasis([[1, 0], [0, 2]]);
  assert.equal(JSON.stringify(lattice), '{"basis":[[1,0],[0,2]]}');
  assert.ok(LatticeBasis.fromJSON(JSON.parse(JSON.stringify(lattice))).equals(lattice));
  assert.ok(!lattice.equals(new LatticeBasis([[1, 0, 0], [0, 2, 0], [0, 0, 1]])));
  for (const value of [hexagonal, new PlaneCellParameters({ a: 2, b: 3, gamma: 100 }), new CellAngles({ alpha: 80, beta: 90, gamma: 100 })]) {
    const type = value.constructor;
    assert.ok(type.fromJSON(JSON.parse(JSON.stringify(value))).equals(value));
  }
  throwsKind(() => LatticeBasis.fromJSON({ basis: [[0]] }), 'Singular', { operation: 'LatticeBasis.fromJSON' });
  throwsError(() => CellParameters.fromJSON([1, 2]), TypeError);
  throwsError(() => CellAngles.fromJSON({ alpha: 1, beta: 2 }), TypeError, 'CellAngles.fromJSON: gamma must be a number, not undefined');
  throwsError(() => lattice.equals(hexagonal), TypeError, 'LatticeBasis.equals: other must be an instance of LatticeBasis, not an instance of CellParameters');
});

test('lattices and cells are immutable', () => {
  const lattice = hexagonal.latticeBasis();
  assert.ok(Object.isFrozen(lattice) && Object.isFrozen(lattice.basis()) && Object.isFrozen(lattice.basis()[0]));
  assert.ok(Object.isFrozen(lattice.metric()) && Object.isFrozen(lattice.direction(new Uvw(1, 0, 0))));
  assert.ok(Object.isFrozen(hexagonal));
  assert.throws(() => {
    hexagonal.a = 2;
  }, TypeError);
});
