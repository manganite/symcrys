// The operations (`crates/MAPPING.md`, "Operations", decision 4): `SymOp` of every dimension and
// kind, point and affine, with and without time reversal, its text form, which reads back as the
// same operation (ITA 2016 Table 3.6.3.2 for the image of the moment), its questions, the JSON
// form, and the refusals of the boundary and of the crate, the overflow of results included; and
// `LatticeBasis.operationsInBravaisGroup`.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  CoordinateChange,
  Coordinates,
  CrystalClass,
  Hkl,
  LatticeBasis,
  PlanePointGroup,
  Rational,
  SymOp,
  SymbolicIndex,
  SymbolicIndices,
  SymcrysError,
  Uvw,
} from 'symcrys';
import { CENTRINGS, GENERAL_POSITION_194, PLANE_GROUPS } from './print.js';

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
  const primed = SymOp.parse('x̄, y, z̄ [u, v̄, w]', { magnetic: true });
  assert.equal(primed.timeReversal(), true);
  assert.equal(String(primed), '-x,y,-z [u,-v,w]');
  assert.ok(SymOp.parse('-x,y,-z,-1', { magnetic: true }).equals(primed));
  const mirror = SymOp.parse('x,y,-z [-u,-v,w]', { magnetic: true });
  assert.deepEqual([mirror.timeReversal(), mirror.hasTimeReversal()], [false, false]);
  assert.ok(new SymOp([[1, 0, 0], [0, 1, 0], [0, 0, -1]], undefined, { timeReversal: false }).equals(mirror));
  // A moment that is no image of [u,v,w] under ±det(W)·W is refused.
  throwsKind(() => SymOp.parse('x,y,-z [u,v,w]', { magnetic: true }), 'Parse');
  assert.equal(String(SymOp.identity(3, { magnetic: true })), 'x,y,z [u,v,w]');
});

test('the parts of an operation are those given; an affine one keeps its translation', () => {
  const op = new SymOp([[-1, 0], [0, 1]], [r(1, 2), r(0)]);
  assert.deepEqual(op.linearPart(), [[-1, 0], [0, 1]]);
  assert.deepEqual(op.translationPart().map(String), ['1/2', '0']);
  assert.equal(String(op), '-x+1/2,y');
  assert.equal(op.timeReversal(), undefined);
  assert.ok(SymOp.parse('-x+1/2,y', { affine: true }).equals(op));
  assert.ok(SymOp.fromJSON(JSON.parse(JSON.stringify(op))).equals(op));
  assert.equal(op.equals(SymOp.parse('-x,y')), false);
  // A point operation has no constant terms.
  throwsKind(() => SymOp.parse('-x+1/2,y'), 'Parse');
  // The identity of each kind.
  assert.equal(String(SymOp.identity(1)), 'x');
  assert.deepEqual(SymOp.identity(2, { affine: true }).translationPart().map(String), ['0', '0']);
  assert.equal(SymOp.identity(3, { affine: true, magnetic: true }).timeReversal(), false);
});

test('an operation is read from decimals as print gives it in fractions', () => {
  const plane = PLANE_GROUPS.trim().split('\n').flatMap((line) => {
    const [general] = line.split('|')[8].split(' / ');
    return general.split(' ')[3].split(';');
  });
  assert.equal(plane.length, 78);
  const centrings = CENTRINGS.map((point) => {
    const [a, b, c] = point.split(', ');
    return ['x', 'y', 'z'].map((x, i) => ([a, b, c][i] === '0' ? x : `${x}+${[a, b, c][i]}`)).join();
  });
  for (const printed of [...plane, ...GENERAL_POSITION_194, ...centrings]) {
    const op = SymOp.parse(printed, { affine: true });
    const exact = op.translationPart().map((x) => x.numerator / x.denominator);
    const magnetic = new SymOp(op.linearPart(), op.translationPart(), { timeReversal: true });
    for (let places = 3; places <= 17; places++) {
      const w = exact.map((x) => Number(x.toFixed(places)));
      assert.ok(SymOp.read(op.linearPart(), w).equals(op), `${printed}: ${w}`);
      assert.ok(SymOp.read(op.linearPart(), w, { timeReversal: true }).equals(magnetic), `${printed}: ${w}`);
      const text = printed.replace(/(\d)\/(\d)/g, (_, n, d) => (n / d).toFixed(places));
      assert.ok(SymOp.parse(text, { affine: true }).equals(op), text);
    }
  }
});

test('a denominator of 0 is a division by zero in every text', () => {
  for (const [operation, call] of [
    ['SymOp.parse', () => SymOp.parse('x+1/0,-y', { affine: true })],
    ['SymOp.parse', () => SymOp.parse('x+1/0,-y')],
    ['SymOp.parse', () => SymOp.parse('x,-y [u+1/0,-v]', { magnetic: true })],
    ['Coordinates.parse', () => Coordinates.parse('x,1/0,z')],
    ['CoordinateChange.parse', () => CoordinateChange.parse('(a+b)/0,b')],
    ['CoordinateChange.parse', () => CoordinateChange.parse('1/0(a+b),b')],
    ['CoordinateChange.parse', () => CoordinateChange.parse('a,b;1/0,0')],
    ['SymbolicIndex.parse', () => SymbolicIndex.parse('h+1/0', 2)],
    ['SymbolicIndices.parse', () => SymbolicIndices.parse('h,k+1/0', 2)],
    ['Rational.parse', () => Rational.parse('1/0')],
  ]) {
    throwsKind(call, 'DivisionByZero', { operation });
  }
});

test('a constant of zero drops out of every text', () => {
  assert.equal(String(SymOp.parse('x+0.5,y+0.000,z+0', { affine: true })), 'x+1/2,y,z');
  assert.equal(String(SymOp.parse('x+0,-y-0/1')), 'x,-y');
  assert.equal(String(Coordinates.parse('x+0,0.000-y')), 'x,-y');
  assert.equal(String(SymbolicIndices.parse('h+0,k-0,l', 3)), 'h,k,l');
  assert.equal(String(CoordinateChange.parse('a,b;0.000,-0')), 'a,b;0,0');
  assert.throws(() => SymOp.parse('x+0y,y'), /0y has a coefficient that is zero/);
});

test('the decimals of an operation that are no translation are refused', () => {
  const one = [[1, 0], [0, 1]];
  for (const value of [0.337, 0.1, 0.33, 0.666]) {
    throwsKind(() => SymOp.read(one, [0.5, value]), 'NotWrittenTranslation', {
      operation: 'SymOp.read',
      component: 1,
      value,
    });
    throwsKind(() => SymOp.parse(`x,y+${value}`, { affine: true }), 'Parse');
  }
  throwsKind(() => SymOp.read(one, [0, NaN]), 'NotFinite', { operation: 'SymOp.read' });
  throwsKind(() => SymOp.read(one, [0, 1e19]), 'Overflow', { operation: 'SymOp.read' });
  throwsKind(() => SymOp.read([[2]], [0.5]), 'NotUnimodular', { operation: 'SymOp.read', determinant: '2' });
  throwsError(() => SymOp.read(one, [0.5]), RangeError);
  throwsError(() => SymOp.read([[1, 0]], [0.5]), RangeError);
  throwsError(() => SymOp.read(one, [r(1, 2), r(0)]), TypeError);
  throwsError(() => SymOp.read([[0.5]], [0]), TypeError);
  throwsError(() => SymOp.read(one), TypeError);
  throwsError(() => SymOp.read(one, [0.5, 0], { timeReversal: 1 }), TypeError,
    'SymOp.read: the time reversal of the operation must be a boolean, not number');
  throwsError(() => SymOp.read(one, [0.5, 0], { magnetic: true }), TypeError);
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
  const screw = SymOp.parse('-x,-y,z+1/2', { affine: true });
  assert.equal(String(screw.compose(screw)), 'x,y,z+1');
  assert.equal(String(screw.inverse()), '-x,-y,z-1/2');
  // The time reversals compose.
  const primed = SymOp.parse('-x,-y,z,-1', { magnetic: true });
  assert.equal(primed.compose(primed).timeReversal(), false);
});

test('an operation changes with the coordinate system', () => {
  // ITA 2016 § 1.5.2.3 (p. 84): W′ = P⁻¹WP, w′ = P⁻¹(w + (W − I)p).
  const [zero, one, half] = [r(0), r(1), r(1, 2)];
  const swap = CoordinateChange.fromLinear([[zero, one], [one, zero]]);
  assert.equal(String(SymOp.parse('-x,y').transformed(swap)), 'x,-y');
  const shifted = new CoordinateChange([[one, zero], [zero, one]], [half, zero]);
  // The reflection -x,y in the line x = 0 is, about the origin shifted by 1/2, -x-1,y.
  assert.equal(String(SymOp.parse('-x,y', { affine: true }).transformed(shifted)), '-x-1,y');
  // A point operation changes under a change of basis only.
  throwsKind(() => SymOp.parse('-x,y').transformed(shifted), 'NotChangeOfBasis');
  // A change under which W′ is no integer matrix is no change between bases of the lattice.
  const stretch = CoordinateChange.fromLinear([[r(2), zero], [zero, one]]);
  throwsKind(() => SymOp.parse('y,x').transformed(stretch), 'InvalidInput');
  throwsError(() => SymOp.parse('-x,y,z').transformed(swap), RangeError);
  throwsError(() => SymOp.parse('-x,y').transformed([[1, 0], [0, 1]]), TypeError);
});

test('an operation of no determinant ±1 or of entries beyond the safe integers is refused', () => {
  throwsKind(() => new SymOp([[2, 0], [0, 1]]), 'NotUnimodular', { operation: 'SymOp', determinant: '2' });
  throwsKind(() => new SymOp([[1, 2 ** 53], [0, 1]]), 'Overflow', { operation: 'SymOp' });
  throwsError(() => new SymOp([[1, 0.5], [0, 1]]), TypeError);
  throwsError(() => new SymOp([[1, 0], [0, 1], [0, 0]]), RangeError);
  throwsError(() => new SymOp([[1, 0], [0, 1]], [r(0)]), RangeError);
  throwsError(() => new SymOp([[1, 0], [0, 1]], [0, 0]), TypeError);
  throwsError(() => new SymOp([[1]], undefined, { timeReversal: 1 }), TypeError);
  throwsError(() => new SymOp([[1]], undefined, 'magnetic'), TypeError);
  throwsError(() => new SymOp([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]]), RangeError);
  throwsError(() => SymOp.identity(4), RangeError);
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

test('a text is read as the kind of operation the options state, and a text of another kind is refused', () => {
  // GUIDE.md § 5, "Kinds of a generic type": `affine` and `magnetic` state the kind, absent
  // the plain one; the kind is never read from the text. The moments are the images of [u,v,w]
  // under θ·det(W)·W (ITA 2016 Table 3.6.3.2, p. 862).
  const texts = [
    // [text, dimension, with time reversal, its text written by the crate]
    ['-x', 1, false, '-x'],
    ['-x [-u]', 1, true, '-x [-u]'],
    ['-x,-1', 1, true, '-x [-u]'],
    ['-x,y', 2, false, '-x,y'],
    ['-x,y [-u,v]', 2, true, '-x,y [-u,v]'],
    ['-x,y,-1', 2, true, '-x,y [-u,v]'],
    ['-x,y,-z', 3, false, '-x,y,-z'],
    ['-x,y,-z [u,-v,w]', 3, true, '-x,y,-z [u,-v,w]'],
    ['-x,y,-z,-1', 3, true, '-x,y,-z [u,-v,w]'],
  ];
  // The example of the crate's refusal: the reflection of the dimension and kind read.
  const example = { 1: '-x', 2: '-x,y', 3: '-x,y,-z' };
  for (const [text, n, reverses, written] of texts) {
    for (const affine of [undefined, false, true]) {
      for (const magnetic of [undefined, false, true]) {
        const options = { affine, magnetic };
        const label = `${text} ${JSON.stringify(options)}`;
        if ((magnetic === true) === reverses) {
          const op = SymOp.parse(text, options);
          assert.equal(op.linearPart().length, n, label);
          assert.equal(op.timeReversal(), reverses ? true : undefined, label);
          assert.deepEqual(op.translationPart()?.map(String), affine ? Array(n).fill('0') : undefined, label);
          assert.equal(String(op), written, label);
          continue;
        }
        assert.throws(() => SymOp.parse(text, options), (e) => {
          assert.ok(e instanceof SymcrysError && e.kind === 'Parse', `${label}: ${e}`);
          const plain = affine ? `${example[n]}+1/2` : example[n];
          if (reverses) {
            // A text of an operation of a magnetic group without the option: the crate's refusal of
            // a moment or a last entry ±1 in an operation without time reversal, of its dimension.
            assert.ok(e.data.expected.startsWith('an operation of a group without time reversal'), `${label}: ${e}`);
            assert.ok(e.data.expected.endsWith(`such as ${plain}`), `${label}: ${e}`);
          } else {
            // A text without time reversal with the option: the crate asks for the moment or the
            // last entry, of its dimension.
            assert.ok(e.data.expected.startsWith('an operation of a magnetic group'), `${label}: ${e}`);
            assert.ok(e.data.expected.includes(`such as ${plain} [`), `${label}: ${e}`);
          }
          assert.equal(e.data.input, text);
          return true;
        });
      }
    }
  }
  // A constant term is refused without `affine`, in every kind.
  for (const magnetic of [undefined, false, true]) {
    const text = magnetic ? '-x+1/2,y,-1' : '-x+1/2,y';
    throwsKind(() => SymOp.parse(text, { magnetic }), 'Parse');
    assert.equal(String(SymOp.parse(text, { affine: true, magnetic })), magnetic ? '-x+1/2,y [-u,v]' : '-x+1/2,y');
  }
  // The options are booleans.
  throwsError(() => SymOp.parse('-x', { magnetic: 1 }), TypeError, 'SymOp.parse: the option magnetic must be a boolean, not number');
  throwsError(() => SymOp.parse('-x', { affine: 'yes' }), TypeError, 'SymOp.parse: the option affine must be a boolean, not string');
  throwsError(() => SymOp.parse('-x', 'magnetic'), TypeError, 'SymOp.parse: the options must be an object, not string');
});

test('the identity is of the kind the options state', () => {
  for (const n of [1, 2, 3]) {
    for (const affine of [undefined, false, true]) {
      for (const magnetic of [undefined, false, true]) {
        const label = `${n} ${JSON.stringify({ affine, magnetic })}`;
        const op = SymOp.identity(n, { affine, magnetic });
        assert.deepEqual(op.linearPart(), [[1, 0, 0], [0, 1, 0], [0, 0, 1]].slice(0, n).map((row) => row.slice(0, n)), label);
        assert.deepEqual(op.translationPart()?.map(String), affine ? Array(n).fill('0') : undefined, label);
        // The identity of a magnetic group does not reverse time.
        assert.equal(op.timeReversal(), magnetic ? false : undefined, label);
        assert.ok(SymOp.parse(String(op), { affine, magnetic }).equals(op), label);
      }
    }
  }
  throwsError(() => SymOp.identity(4), RangeError);
  throwsError(() => SymOp.identity(3, { magnetic: 'yes' }), TypeError, 'SymOp.identity: the option magnetic must be a boolean, not string');
  throwsError(() => SymOp.identity(3, { affine: 1 }), TypeError, 'SymOp.identity: the option affine must be a boolean, not number');
});

test('a text of no operation is refused as the crate reads it in the dimension of its coordinates', () => {
  // crates/MAPPING.md, decision 4: the dimension of the refusal is the number of the entries
  // before a `[`, without a last entry ±1, which the crate reads as a time reversal, 1 to 3; any
  // other number is three dimensions.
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
    ['q', undefined, point('x')],
    ['x,q', undefined, point('x, y')],
    ['x,y,q', undefined, point('x, y, z')],
    ['x,y,z,w,v', undefined, point('x, y, z')],
    // A last entry ±1 is a time reversal, which an operation without the option has not.
    ['x,q,-1', undefined, 'an operation of a group without time reversal'],
    ['x,y,z,-1', false, 'an operation of a group without time reversal'],
    ['q [u]', true, magnetic('x')],
    ['x,q [u,v]', true, magnetic('x, y')],
    ['x,y,q [u,v,w]', true, magnetic('x, y, z')],
    ['q,-1', true, magnetic('x')],
    ['x,q,+1', true, magnetic('x, y')],
    ['x,q, −1', true, magnetic('x, y')],
    ['x,y,q,-1', true, magnetic('x, y, z')],
    ['x,y,z,q', true, magnetic('x, y, z')],
    // Without a moment or a last entry ±1, the entries are coordinates.
    ['x,y,z', true, magnetic('x, y, z')],
  ];
  for (const [text, m, start] of cases) {
    const found = expected(text, { magnetic: m });
    assert.ok(found.startsWith(start), `${text}: ${found}`);
  }
  // With the option affine, the affine operation of the same dimension and kind.
  assert.ok(expected('x,q', { affine: true }).startsWith('an operation: the coordinates of the image of the point x, y,'));
  assert.ok(expected('x,q [u,v]', { affine: true, magnetic: true }).startsWith('an operation of a magnetic group: the coordinates of the image of the point x, y,'));
  // A linear part of no determinant ±1 is refused in the dimension of its coordinates.
  throwsKind(() => SymOp.parse('2x,-1', { magnetic: true }), 'NotUnimodular', { operation: 'SymOp.parse', determinant: '2' });
});

test('operations of different kinds or dimensions are told apart', () => {
  const point = SymOp.parse('-x,y');
  const affine = SymOp.parse('-x,y', { affine: true });
  const magnetic = SymOp.parse('-x,y,+1', { magnetic: true });
  assert.equal(point.equals(affine), false);
  assert.equal(point.equals(magnetic), false);
  assert.equal(point.equals(SymOp.parse('-x,y,z')), false);
  throwsError(() => point.compose(affine), TypeError);
  throwsError(() => point.compose(magnetic), TypeError);
  throwsError(() => point.compose(SymOp.parse('-x,y,z')), RangeError);
  throwsError(() => point.compose('x,y'), TypeError, 'SymOp.compose: other must be an instance of SymOp, not string');
  throwsError(() => point.point([r(1), 0]), TypeError);
  throwsError(() => point.point([0, 0, 0]), RangeError);
  throwsError(() => point.direction(new Hkl(1, 0)), TypeError);
  throwsError(() => point.face(new Hkl(1, 0, 0)), RangeError);
  throwsError(() => Reflect.construct(SymOp, [Symbol('given'), {}]), TypeError);
});

test('the Bravais group of a lattice keeps the operations of its holohedry', () => {
  // ITA 2016 Table 1.3.4.1 (p. 39): the holohedry of the tetragonal lattices is 4/mmm, of order
  // 16, that of the hexagonal ones 6/mmm.
  const cubic = CrystalClass.of('m-3m').standardSetting().operations();
  const tetragonal = new LatticeBasis([[1, 0, 0], [0, 1, 0], [0, 0, 2]]);
  const kept = tetragonal.operationsInBravaisGroup(cubic);
  assert.equal(kept.length, 16);
  const holohedry = CrystalClass.of('4/mmm').standardSetting().operations();
  assert.ok(kept.every((i) => holohedry.some((op) => op.equals(cubic[i]))));
  const hexagonal = CrystalClass.of('6/mmm').standardSetting();
  assert.equal(hexagonal.latticeBasis().operationsInBravaisGroup(hexagonal.operations()).length, 24);
  // A cell near the tetragonal one keeps its symmetry within a tolerance, and not without.
  const near = new LatticeBasis([[1, 0, 0], [0, 1 + 1e-9, 0], [0, 0, 2]]);
  assert.equal(near.operationsInBravaisGroup(cubic, { tolerance: 1e-6 }).length, 16);
  assert.equal(near.operationsInBravaisGroup(cubic, { tolerance: 1e-12 }).length, 8);
  assert.deepEqual(tetragonal.operationsInBravaisGroup([]), []);
  // Operations of a magnetic group are asked by their linear parts.
  assert.deepEqual(tetragonal.operationsInBravaisGroup([SymOp.parse('-y,x,z,-1', { magnetic: true }), SymOp.parse('z,x,y,+1', { magnetic: true })]), [0]);
  throwsError(() => tetragonal.operationsInBravaisGroup([SymOp.parse('x,y,z'), SymOp.parse('x,y,z,+1', { magnetic: true })]), TypeError);
  throwsError(() => tetragonal.operationsInBravaisGroup([SymOp.parse('x,y,z', { affine: true })]), TypeError);
  throwsError(() => tetragonal.operationsInBravaisGroup([SymOp.parse('x,y')]), RangeError);
  throwsError(() => tetragonal.operationsInBravaisGroup(['x,y,z']), TypeError);
  throwsError(() => tetragonal.operationsInBravaisGroup(cubic, { tolerance: '1' }), TypeError);
  throwsKind(() => tetragonal.operationsInBravaisGroup(cubic, { tolerance: -1 }), 'InvalidTolerance');
});
