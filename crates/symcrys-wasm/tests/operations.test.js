// The operations (`crates/MAPPING.md`, "Operations", decision 4): `SymOp` of every dimension and
// kind, point and affine, with and without time reversal, its text form, which reads back as the
// same operation (ITA 2016 Table 3.6.3.2 for the image of the moment), its questions, the JSON
// form, and the refusals of the boundary and of the crate, the overflow of results included; and
// `Lattice.operationsInBravaisGroup`.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  CoordinateChange,
  CrystalClass,
  Hkl,
  Lattice,
  PlanePointGroup,
  Rational,
  SymOp,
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

const r = (n, d = 1) => new Rational(n, d);

test('an operation is written as ITA writes a general position, and read back', () => {
  // ITA 2016 Table 3.2.3.2: the general position of m-3m (p. 769), every operation of every
  // setting of every crystal class and plane point group reads back as itself.
  for (const type of [CrystalClass, PlanePointGroup]) {
    for (const key of type.ALL) {
      for (const setting of key.settings()) {
        for (const op of setting.operations()) {
          assert.ok(SymOp.parse(String(op)).equals(op), String(op));
          assert.ok(SymOp.fromJSON(JSON.parse(JSON.stringify(op))).equals(op));
          assert.equal(op.timeReversal(), undefined);
          assert.equal(op.translationPart(), undefined);
          assert.equal(op.hasTimeReversal(), false);
          assert.ok(Object.isFrozen(op));
        }
      }
    }
  }
});

test('the moment of an operation of a magnetic group is that ITA prints', () => {
  // ITA 2016 Table 3.6.3.2 (p. 862): 2′ along b, x̄, y, z̄ [u, v̄, w]; the moment, an axial
  // vector reversed by time inversion, transforms by θ·det(W)·W.
  const primed = SymOp.parse('x̄, y, z̄ [u, v̄, w]');
  assert.equal(primed.timeReversal(), true);
  assert.equal(String(primed), '-x,y,-z [u,-v,w]');
  assert.ok(SymOp.parse('-x,y,-z,-1').equals(primed));
  const mirror = SymOp.parse('x,y,-z [-u,-v,w]');
  assert.deepEqual([mirror.timeReversal(), mirror.hasTimeReversal()], [false, false]);
  assert.ok(new SymOp([[1, 0, 0], [0, 1, 0], [0, 0, -1]], undefined, { timeReversal: false }).equals(mirror));
  // A moment that is no image of [u,v,w] under ±det(W)·W is refused.
  throwsKind(() => SymOp.parse('x,y,-z [u,v,w]'), 'Parse');
  assert.equal(String(SymOp.identity(3, { timeReversal: false })), 'x,y,z [u,v,w]');
});

test('the parts of an operation are those given; an affine one keeps its translation', () => {
  const op = new SymOp([[-1, 0], [0, 1]], [r(1, 2), r(0)]);
  assert.deepEqual(op.linearPart(), [[-1, 0], [0, 1]]);
  assert.deepEqual(op.translationPart().map(String), ['1/2', '0']);
  assert.equal(String(op), '-x+1/2,y');
  assert.equal(op.timeReversal(), undefined);
  assert.ok(SymOp.parse('-x+1/2,y', { translation: true }).equals(op));
  assert.ok(SymOp.fromJSON(JSON.parse(JSON.stringify(op))).equals(op));
  assert.equal(op.equals(SymOp.parse('-x,y')), false);
  // A point operation has no constant terms.
  throwsKind(() => SymOp.parse('-x+1/2,y'), 'Parse');
  // The identity of each kind.
  assert.equal(String(SymOp.identity(1)), 'x');
  assert.deepEqual(SymOp.identity(2, { translation: true }).translationPart().map(String), ['0', '0']);
  assert.equal(SymOp.identity(3, { translation: true, timeReversal: false }).timeReversal(), false);
});

test('the questions of an operation are answered by the crate', () => {
  const four = SymOp.parse('-y,x,z');
  assert.equal(String(four.compose(four)), '-x,-y,z');
  assert.equal(String(four.inverse()), 'y,-x,z');
  assert.ok(four.compose(four.inverse()).equals(SymOp.identity(3)));
  assert.equal(String(four.direction(new Uvw(1, 0, 0))), '[010]');
  assert.equal(String(four.face(new Hkl(1, 0, 0))), '(010)');
  // The threefold rotation of hexagonal axes, x,y,z ↦ -y,x-y,z: the face (100) goes to (-110),
  // as h' = h·W⁻¹.
  const three = SymOp.parse('-y,x-y,z');
  assert.equal(String(three.face(new Hkl(1, 0, 0))), '(-110)');
  assert.deepEqual(three.point([r(1, 3), r(2, 3), r(0)]).map(String), ['-2/3', '-1/3', '0']);
  assert.deepEqual(three.point([0.5, 0.25, 1]), [-0.25, 0.25, 1]);
  const screw = SymOp.parse('-x,-y,z+1/2', { translation: true });
  assert.equal(String(screw.compose(screw)), 'x,y,z+1');
  assert.equal(String(screw.inverse()), '-x,-y,z-1/2');
  // The time reversals compose.
  const primed = SymOp.parse('-x,-y,z,-1');
  assert.equal(primed.compose(primed).timeReversal(), false);
});

test('an operation changes with the coordinate system', () => {
  // ITA 2016 § 1.5.2.3 (p. 84): W′ = P⁻¹WP, w′ = P⁻¹(w + (W − I)p).
  const [zero, one, half] = [r(0), r(1), r(1, 2)];
  const swap = CoordinateChange.fromLinear([[zero, one], [one, zero]]);
  assert.equal(String(SymOp.parse('-x,y').transformed(swap)), 'x,-y');
  const shifted = new CoordinateChange([[one, zero], [zero, one]], [half, zero]);
  // The reflection -x,y in the line x = 0 is, about the origin shifted by 1/2, -x-1,y.
  assert.equal(String(SymOp.parse('-x,y', { translation: true }).transformed(shifted)), '-x-1,y');
  // A point operation changes under a change of basis only.
  throwsKind(() => SymOp.parse('-x,y').transformed(shifted), 'NotChangeOfBasis');
  // A change under which W′ is no integer matrix is no change between bases of the lattice.
  const stretch = CoordinateChange.fromLinear([[r(2), zero], [zero, one]]);
  throwsKind(() => SymOp.parse('y,x').transformed(stretch), 'InvalidInput');
  throwsError(() => SymOp.parse('-x,y,z').transformed(swap), RangeError);
  throwsError(() => SymOp.parse('-x,y').transformed([[1, 0], [0, 1]]), TypeError);
});

test('an operation of no determinant ±1 or of entries beyond the safe integers is refused', () => {
  throwsKind(() => new SymOp([[2, 0], [0, 1]]), 'NotUnimodular', { determinant: '2' });
  throwsKind(() => new SymOp([[1, 2 ** 53], [0, 1]]), 'Overflow', { operation: 'SymOp' });
  throwsError(() => new SymOp([[1, 0.5], [0, 1]]), TypeError);
  throwsError(() => new SymOp([[1, 0], [0, 1], [0, 0]]), RangeError);
  throwsError(() => new SymOp([[1, 0], [0, 1]], [r(0)]), RangeError);
  throwsError(() => new SymOp([[1, 0], [0, 1]], [0, 0]), TypeError);
  throwsError(() => new SymOp([[1]], undefined, { timeReversal: 1 }), TypeError);
  throwsError(() => new SymOp([[1]], undefined, 'magnetic'), TypeError);
  throwsError(() => new SymOp([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]), RangeError);
  throwsError(() => SymOp.identity(4), RangeError);
  throwsError(() => SymOp.identity(3, { timeReversal: true }), RangeError);
  throwsKind(() => SymOp.parse('x,y,q'), 'Parse');
  throwsKind(() => SymOp.parse('2x,y'), 'NotUnimodular');
  throwsError(() => SymOp.parse(1), TypeError);
  throwsError(() => SymOp.fromJSON('x,y'), TypeError);
  throwsError(() => SymOp.fromJSON({ linear: 'x' }), TypeError);
});

test('a result beyond the safe integers is refused as an overflow', () => {
  // [[1, a], [0, 1]]² = [[1, 2a], [0, 1]]: with a = 2⁵² the entry 2⁵³ is no safe integer.
  const shear = new SymOp([[1, 2 ** 52], [0, 1]]);
  throwsKind(() => shear.compose(shear), 'Overflow', { operation: 'SymOp.compose' });
  throwsKind(() => shear.direction(new Uvw(0, 2)), 'Overflow', { operation: 'SymOp.direction' });
  throwsKind(() => shear.point([r(0), r(2 ** 52)]), 'Overflow', { operation: 'SymOp.point' });
  // In floating point the result is the number the crate computes.
  assert.deepEqual(shear.point([0, 2]), [2 ** 53, 2]);
  throwsKind(() => shear.point([0, Infinity]), 'NotFinite', { operation: 'SymOp.point' });
});

test('a text of no operation is refused as the crate reads it in the dimension of its coordinates', () => {
  // crates/MAPPING.md, decision 4: the dimension is the number of coordinates before a `[`, 1 to
  // 3, with time reversal where the text holds a `[`; four entries are three coordinates and a
  // last entry ±1; any other number is read in three dimensions without time reversal.
  const expected = (text, options) => {
    try {
      SymOp.parse(text, options);
    } catch (e) {
      assert.ok(e instanceof SymcrysError && e.kind === 'Parse', String(e));
      return e.data.expected;
    }
    assert.fail(`${text} is read`);
  };
  const point = (letters) => `an operation: the coordinates, without constant terms, of the image of the point ${letters}, separated by commas where there are several`;
  const magnetic = (letters) => `an operation of a magnetic group: the coordinates, without constant terms, of the image of the point ${letters}, separated by commas where there are several, then in brackets`;
  const cases = [
    ['q', point('x')],
    ['x,q', point('x, y')],
    ['x,y,q', point('x, y, z')],
    ['q [u]', magnetic('x')],
    ['x,q [u,v]', magnetic('x, y')],
    ['x,y,q [u,v,w]', magnetic('x, y, z')],
    ['x,y,z,q', magnetic('x, y, z')],
    ['x,y,z,w,v', point('x, y, z')],
  ];
  for (const [text, start] of cases) assert.ok(expected(text).startsWith(start), `${text}: ${expected(text)}`);
  // With the option translation, the affine operation of the same dimension and kind.
  assert.ok(expected('x,q', { translation: true }).startsWith('an operation: the coordinates of the image of the point x, y,'));
  assert.ok(expected('x,q [u,v]', { translation: true }).startsWith('an operation of a magnetic group: the coordinates of the image of the point x, y,'));
});

test('operations of different kinds or dimensions are told apart', () => {
  const point = SymOp.parse('-x,y');
  const affine = SymOp.parse('-x,y', { translation: true });
  const magnetic = SymOp.parse('-x,y,+1');
  assert.equal(point.equals(affine), false);
  assert.equal(point.equals(magnetic), false);
  assert.equal(point.equals(SymOp.parse('-x,y,z')), false);
  throwsError(() => point.compose(affine), TypeError);
  throwsError(() => point.compose(magnetic), TypeError);
  throwsError(() => point.compose(SymOp.parse('-x,y,z')), RangeError);
  throwsError(() => point.compose('x,y'), TypeError, 'SymOp.compose: other must be a SymOp, not string');
  throwsError(() => point.point([r(1), 0]), TypeError);
  throwsError(() => point.point([0, 0, 0]), RangeError);
  throwsError(() => point.direction(new Hkl(1, 0)), TypeError);
  throwsError(() => point.face(new Hkl(1, 0, 0)), RangeError);
  throwsError(() => Reflect.construct(SymOp, [Symbol('given'), {}]), TypeError);
});

test('the Bravais group of a lattice keeps the operations of its holohedry', () => {
  // ITA 2016 Table 1.3.4.1 (p. 39): the holohedry of the tetragonal lattices is 4/mmm, of order
  // 16, that of the hexagonal ones 6/mmm.
  const cubic = CrystalClass.of('m-3m').defaultSetting().operations();
  const tetragonal = new Lattice([[1, 0, 0], [0, 1, 0], [0, 0, 2]]);
  const kept = tetragonal.operationsInBravaisGroup(cubic);
  assert.equal(kept.length, 16);
  const holohedry = CrystalClass.of('4/mmm').defaultSetting().operations();
  assert.ok(kept.every((i) => holohedry.some((op) => op.equals(cubic[i]))));
  const hexagonal = CrystalClass.of('6/mmm').defaultSetting();
  const basis = hexagonal.latticeBasis();
  assert.equal(new Lattice(basis).operationsInBravaisGroup(hexagonal.operations()).length, 24);
  // A cell near the tetragonal one keeps its symmetry within a tolerance, and not without.
  const near = new Lattice([[1, 0, 0], [0, 1 + 1e-9, 0], [0, 0, 2]]);
  assert.equal(near.operationsInBravaisGroup(cubic, { tolerance: 1e-6 }).length, 16);
  assert.equal(near.operationsInBravaisGroup(cubic, { tolerance: 1e-12 }).length, 8);
  assert.deepEqual(tetragonal.operationsInBravaisGroup([]), []);
  // Operations of a magnetic group are asked by their linear parts.
  assert.deepEqual(tetragonal.operationsInBravaisGroup([SymOp.parse('-y,x,z,-1'), SymOp.parse('z,x,y,+1')]), [0]);
  throwsError(() => tetragonal.operationsInBravaisGroup([SymOp.parse('x,y,z'), SymOp.parse('x,y,z,+1')]), TypeError);
  throwsError(() => tetragonal.operationsInBravaisGroup([SymOp.parse('x,y,z', { translation: true })]), TypeError);
  throwsError(() => tetragonal.operationsInBravaisGroup([SymOp.parse('x,y')]), RangeError);
  throwsError(() => tetragonal.operationsInBravaisGroup(['x,y,z']), TypeError);
  throwsError(() => tetragonal.operationsInBravaisGroup(cubic, { tolerance: '1' }), TypeError);
  throwsKind(() => tetragonal.operationsInBravaisGroup(cubic, { tolerance: -1 }), 'InvalidTolerance');
});
