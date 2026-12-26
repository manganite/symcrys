// The symmetry elements and the asymmetric units (`crates/MAPPING.md`, "Symmetry elements and
// asymmetric units"): the elements of the settings of every family and those that meet a box,
// against the locations of the symmetry operations of ITA 2016 Chapter 2.2 (pp. 176–192), ITC
// Vol. E Part 2 (pp. 32–38) and Litvin 2007 (Table 3-1D), which `print.js` holds, and ITA 2016
// Table 1.2.3.1 (pp. 20–21); the asymmetric units against the inequalities and vertices printed;
// the JSON forms, equality and the refusals.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  AffineOperationKind,
  AsymmetricUnit,
  AsymmetricUnitCondition,
  CrystalClass,
  FriezeGroup,
  Inequality,
  LineGroup,
  LinePointGroup,
  OperationKind,
  PlaneGroup,
  PlanePointGroup,
  Rational,
  Sense,
  SymcrysError,
  SymmetryElement,
  SymmetryElementKind,
  tolerances,
} from 'symcrys';
import { FRIEZE_GROUPS, LINE_GROUPS, PLANE_GROUPS, VERTICES, groups, kindOf } from './print.js';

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

const FAMILIES = [
  [PlaneGroup, groups(PLANE_GROUPS)],
  [FriezeGroup, groups(FRIEZE_GROUPS)],
  [LineGroup, groups(LINE_GROUPS)],
];

/** The kind of the element of an operation of a kind (ITA 2016 Table 1.2.3.1, pp. 20–21). */
const ELEMENT = { Rotation: 'Rotation', Reflection: 'Mirror', GlideReflection: 'Glide' };

test('every symmetry operation of print lies on an element of its kind and location', () => {
  for (const [type, printed] of FAMILIES) {
    for (const g of printed) {
      const elements = type.of(g.symbol).standardSetting().symmetryElements();
      for (const { symbol, location } of g.operations) {
        const kind = ELEMENT[kindOf(symbol)];
        if (kind === undefined) continue;
        const on = elements.filter((e) => e.kind === kind && String(e.location) === location);
        // A glide line whose glide vector is a lattice vector plus that of a mirror is no element
        // of its own; every other operation lies on one element printed at its location.
        assert.ok(on.length === 1 || (kind === 'Glide' && elements.some((e) => e.kind === 'Mirror' && String(e.location) === location)),
          `${g.symbol}: ${symbol} ${location}`);
      }
      for (const e of elements) {
        assert.ok(e instanceof SymmetryElement && Object.isFrozen(e));
        assert.equal(e.hasTimeReversal, false);
        assert.equal(e.dimension(), e.kind === 'Mirror' || e.kind === 'Glide' ? e.location.linear.length - 1 : 0);
      }
    }
  }
});

test('the elements are those ITA draws, with their n, axes and glide vectors', () => {
  // cm: the mirror line 0,y and the glide line 1/4,y (ITA 2016, p. 180).
  const cm = PlaneGroup.of('cm').standardSetting().symmetryElements();
  assert.deepEqual(cm.map((e) => `${e.kind} ${e.location}`), ['Mirror 0,y', 'Glide 1/4,y']);
  assert.deepEqual(cm[1].intrinsicTranslation.map(String), ['0', '1/2']);
  assert.equal(String(cm[0].axis), '[10]');
  // p4: the fourfold points 0,0 and 1/2,1/2, the twofold points 1/2,0 and 0,1/2 (p. 185).
  assert.deepEqual(PlaneGroup.of('p4').standardSetting().symmetryElements().map((e) => `${e.n} ${e.location}`), ['4 0,0', '4 1/2,1/2', '2 1/2,0', '2 0,1/2']);
  // p6: one sixfold, two threefold and three twofold points (p. 191).
  assert.deepEqual(PlaneGroup.of('p6').standardSetting().symmetryElements().map((e) => e.n), [6, 3, 3, 2, 2, 2]);
  // The line: pm has the reflection points 0 and 1/2.
  assert.deepEqual(LineGroup.of('pm').standardSetting().symmetryElements().map((e) => String(e.location)), ['0', '1/2']);
  assert.deepEqual(LineGroup.of('p1').standardSetting().symmetryElements(), []);
  // The point groups: the elements through the origin; -4 with its inversion point.
  const [axis, two] = CrystalClass.of('-4').standardSetting().symmetryElements();
  assert.deepEqual([axis.kind, axis.n, String(axis.location), String(axis.axis)], ['Rotoinversion', 4, '0,0,z', '[001]']);
  assert.deepEqual(axis.inversionPoint.map(String), ['0', '0', '0']);
  assert.equal(axis.dimension(), 1);
  assert.deepEqual([two.kind, two.n, two.inversionPoint], ['Rotation', 2, undefined]);
  assert.deepEqual(CrystalClass.of('mmm').standardSetting().symmetryElements().map((e) => String(e.location)), ['0,0,0', '0,0,z', '0,y,0', 'x,0,0', '0,y,z', 'x,0,z', 'x,y,0']);
  assert.deepEqual(PlanePointGroup.of('2mm').standardSetting().symmetryElements().map((e) => e.kind), ['Rotation', 'Mirror', 'Mirror']);
  assert.deepEqual(LinePointGroup.of('m').standardSetting().symmetryElements().map((e) => e.kind), ['Mirror']);
});

test('the elements that meet a box are the translates of those of the cell', () => {
  const [zero, one] = [Rational.ZERO, Rational.ONE];
  const cell = PlaneGroup.of('p4').standardSetting().symmetryElementsIn([zero, zero], [one, one]);
  assert.deepEqual([cell.filter((e) => e.n === 4).length, cell.filter((e) => e.n === 2).length], [5, 4]);
  // The mirror points of pm in [0, 1]: 0, 1/2 and 1.
  const line = LineGroup.of('pm').standardSetting().symmetryElementsIn([zero], [one]);
  assert.deepEqual(line.map((e) => String(e.location)), ['0', '1/2', '1']);
  // A frieze has no translates along b: the glide line x,0 of p11g meets a box once.
  const glide = FriezeGroup.of('p11g').standardSetting().symmetryElementsIn([zero, Rational.from(-5)], [Rational.from(3), Rational.from(5)]);
  assert.deepEqual(glide.map((e) => `${e.kind} ${e.location}`), ['Glide x,0']);
  // The box is closed: a point on its boundary meets it.
  const half = new Rational(1, 2);
  assert.equal(LineGroup.of('pm').standardSetting().symmetryElementsIn([half], [half]).length, 1);
});

test('a box that cannot be counted or is upside down is refused', () => {
  const s = PlaneGroup.of('p2').standardSetting();
  const [zero, one] = [Rational.ZERO, Rational.ONE];
  throwsKind(() => s.symmetryElementsIn([one, zero], [zero, one]), 'InvalidInput');
  const big = Rational.from(2 ** 40);
  assert.throws(() => s.symmetryElementsIn([zero, zero], [big, big]), (e) => {
    assert.ok(e instanceof SymcrysError && e.kind === 'SymmetryElementsExceeded', String(e));
    assert.equal(e.data.bound, tolerances.SYMMETRY_ELEMENT_COUNT);
    // The count saturates at 2⁵³ − 1, which a number holds.
    assert.ok(Number.isSafeInteger(e.data.count) && e.data.count > e.data.bound);
    return true;
  });
  throwsError(() => s.symmetryElementsIn([0, 0], [1, 1]), TypeError, 'Setting.symmetryElementsIn: entry 0 of lower must be an instance of Rational, not number');
  throwsError(
    () => PlanePointGroup.of('2').standardSetting().symmetryElementsIn([zero, zero], [one, one]),
    TypeError,
    'Setting.symmetryElementsIn: is asked of the settings of a group with translations; this is a setting of the family PlanePointGroup',
  );
  // A box at 2⁵³ − 2: the twofold points at x = 2⁵³ − 3/2 have a numerator beyond 2⁵³ − 1.
  const far = [Rational.from(2 ** 53 - 2), Rational.from(2 ** 53 - 1)];
  throwsKind(() => s.symmetryElementsIn([far[0], zero], [far[1], one]), 'Overflow', { operation: 'Setting.symmetryElementsIn' });
  throwsKind(() => LineGroup.of('pm').standardSetting().symmetryElementsIn([far[0]], [far[1]]), 'Overflow');
  throwsError(() => s.symmetryElementsIn([zero], [one]), RangeError);
  throwsError(() => s.symmetryElementsIn('0,0', [one, one]), TypeError);
});

test('the kinds of element are ordered as the crate orders them', () => {
  const kinds = ['Mirror', 'Glide', 'Rotation', 'Screw', 'Rotoinversion', 'Centre'];
  for (const [i, a] of kinds.entries()) {
    for (const [j, b] of kinds.entries()) assert.equal(SymmetryElementKind.compare(a, b), Math.sign(i - j));
  }
  throwsError(() => SymmetryElementKind.compare('Mirror', 'Plane'), TypeError);
  assert.ok(Object.isFrozen(SymmetryElementKind));
});

test('the kinds of element and of operation are written and read by their printed names', () => {
  // ITA 2016 Tables 1.2.3.1 and 2.1.2.1: the word of every dimension, and every printed name.
  assert.deepEqual(SymmetryElementKind.ALL.map(SymmetryElementKind.format),
    ['mirror', 'glide', 'rotation', 'screw', 'rotoinversion', 'inversion centre']);
  for (const x of SymmetryElementKind.ALL) {
    assert.equal(SymmetryElementKind.parse(SymmetryElementKind.format(x).toUpperCase()), x);
  }
  assert.equal(SymmetryElementKind.parse('reflection point'), 'Mirror');
  assert.equal(SymmetryElementKind.parse('Centre of symmetry'), 'Centre');
  throwsKind(() => SymmetryElementKind.parse('mirror axis'), 'Parse', {
    operation: 'SymmetryElementKind.parse',
    input: 'mirror axis',
    expected: 'a kind of symmetry element: mirror, glide, rotation, screw, rotoinversion or inversion centre',
  });
  // ITA 2016 § 1.2.1: the types of isometries, their words separated by a space.
  assert.deepEqual(AffineOperationKind.ALL.map(AffineOperationKind.format), [
    'identity', 'translation', 'rotation', 'screw rotation', 'inversion', 'rotoinversion', 'reflection',
    'glide reflection',
  ]);
  for (const x of AffineOperationKind.ALL) {
    assert.equal(AffineOperationKind.parse(` ${AffineOperationKind.format(x).toUpperCase()} `), x);
  }
  for (const x of OperationKind.ALL) assert.equal(OperationKind.parse(OperationKind.format(x)), x);
  assert.equal(AffineOperationKind.parse('identity operation'), 'Identity');
  assert.equal(OperationKind.parse('Reflection through a plane'), 'Reflection');
  throwsKind(() => OperationKind.parse('translation'), 'Parse');
  assert.equal(AffineOperationKind.parse('screw-rotation'), 'ScrewRotation');
  throwsKind(() => AffineOperationKind.parse('screw_rotation'), 'Parse');
  // ITA 2016 § 1.2.1: the senses of rotation.
  assert.deepEqual(Sense.ALL.map(Sense.format), ['positive', 'negative']);
  assert.equal(Sense.parse(' NEGATIVE '), 'Minus');
  throwsKind(() => Sense.parse('+'), 'Parse', {
    operation: 'Sense.parse',
    input: '+',
    expected: 'a sense of rotation: positive or negative',
  });
  for (const functions of [SymmetryElementKind, OperationKind, AffineOperationKind, Sense]) {
    throwsError(() => functions.format('NoMember'), TypeError);
    throwsError(() => functions.parse(1), TypeError);
  }
});

test('an element reads back from its JSON form and compares field by field', () => {
  for (const type of [PlaneGroup, FriezeGroup, LineGroup, CrystalClass, PlanePointGroup, LinePointGroup]) {
    for (const k of type.ALL) {
      for (const e of k.standardSetting().symmetryElements()) {
        const back = SymmetryElement.fromJSON(JSON.parse(JSON.stringify(e)));
        assert.ok(back.equals(e) && e.equals(back), String(k));
        assert.equal(back.dimension(), e.dimension());
      }
    }
  }
  const [mirror, glide] = PlaneGroup.of('cm').standardSetting().symmetryElements();
  const json = JSON.parse(JSON.stringify(glide));
  const r = (n, d = 1) => ({ numerator: n, denominator: d });
  const changes = [
    { location: JSON.parse(JSON.stringify(mirror.location)) },
    { axis: { indices: [0, 1] } },
    { intrinsicTranslation: [r(1, 2), r(0)] },
    { hasTimeReversal: true },
  ];
  for (const change of changes) {
    assert.equal(SymmetryElement.fromJSON({ ...json, ...change }).equals(glide), false, JSON.stringify(change));
  }
  assert.equal(mirror.equals(glide), false);
  // Elements of different dimensions never are equal.
  const line = LineGroup.of('pm').standardSetting().symmetryElements()[0];
  const point = LinePointGroup.of('m').standardSetting().symmetryElements()[0];
  assert.ok(line.equals(point));
  assert.equal(line.equals(PlaneGroup.of('pm').standardSetting().symmetryElements()[0]), false);
});

test('a JSON form of an element that the crate never gives is refused', () => {
  const [mirror, glide] = PlaneGroup.of('cm').standardSetting().symmetryElements();
  const json = (e) => JSON.parse(JSON.stringify(e));
  const read = (value) => () => SymmetryElement.fromJSON(value);
  const r = (n, d = 1) => ({ numerator: n, denominator: d });
  throwsError(read({ ...json(mirror), n: -1 }), RangeError);
  throwsKind(read({ ...json(mirror), n: 2 ** 53 }), 'Overflow');
  throwsError(read({ ...json(mirror), intrinsicTranslation: [r(0), r(1, 2)] }), RangeError);
  throwsError(read({ ...json(glide), intrinsicTranslation: undefined }), RangeError);
  throwsError(read({ ...json(mirror), inversionPoint: [r(0), r(0)] }), RangeError);
  throwsError(read({ ...json(mirror), axis: { indices: [1, 0, 0] } }), RangeError);
  throwsError(read({ kind: 'Centre', n: 1, location: json(mirror).location, axis: { indices: [1, 0] }, hasTimeReversal: false }), RangeError);
  // The axis both ways: a mirror, a glide and a rotation of space have one, a rotation of the
  // plane none; and it is no zero vector.
  const missing = (kind, n) => `SymmetryElement.fromJSON: axis is missing: an element of the kind ${kind} of dimension ${n} has one`;
  throwsError(read({ ...json(mirror), axis: undefined }), RangeError, missing('Mirror', 2));
  throwsError(read({ ...json(glide), axis: undefined }), RangeError, missing('Glide', 2));
  const rotation = (e) => e.kind === 'Rotation';
  const point = PlaneGroup.of('p2').standardSetting().symmetryElements().find(rotation);
  throwsError(read({ ...json(point), axis: { indices: [1, 0] } }), RangeError,
    'SymmetryElement.fromJSON: axis is given, but an element of the kind Rotation of dimension 2 has none');
  const axis = CrystalClass.of('2').standardSetting().symmetryElements().find(rotation);
  throwsError(read({ ...json(axis), axis: undefined }), RangeError, missing('Rotation', 3));
  throwsError(read({ ...json(mirror), axis: { indices: [1, 0, 0] } }), RangeError,
    'SymmetryElement.fromJSON: axis is not of the dimension 2 of location');
  throwsError(read({ ...json(mirror), axis: { indices: [0, 0] } }), RangeError, 'SymmetryElement.fromJSON: axis is the zero vector, which is no direction');
  throwsError(read({ ...json(mirror), kind: 'Plane' }), TypeError);
  throwsError(read({ ...json(mirror), n: '2' }), TypeError);
  throwsError(read({ ...json(mirror), hasTimeReversal: 0 }), TypeError);
  assert.throws(read({ ...json(mirror), location: { linear: [[0, 0], [0, 1]], constant: [0, 0] } }), /^TypeError: SymmetryElement\.fromJSON: /);
});

/** The inequalities of a printed asymmetric unit, `0 <= x <= 1/2; …`, of the forms that the
 * units of the rectangular, square and oblique groups print: a bound of one coordinate, or
 * `x <= y`, `y <= 1/2 - x`. */
function inequalitiesOf(text, dimension) {
  const found = [];
  const variables = dimension === 1 ? [text.includes('z') ? 'z' : 'x'] : ['x', 'y'];
  const vector = (v, c) => variables.map((w) => (w === v ? c : 0));
  for (const part of text.split('; ')) {
    let m;
    if ((m = /^0 <= ([xyz])(?: <= (\d+)(?:\/(\d+))?)?$/.exec(part))) {
      found.push({ coefficients: vector(m[1], -1), bound: 0 });
      if (m[2] !== undefined) {
        const d = Number(m[3] ?? 1);
        found.push({ coefficients: vector(m[1], d), bound: Number(m[2]) });
      }
    } else if (part === 'x <= y') {
      found.push({ coefficients: [1, -1], bound: 0 });
    } else if (part === 'y <= 1/2 - x') {
      found.push({ coefficients: [2, 2], bound: 1 });
    } else {
      return undefined;
    }
  }
  return found;
}

test('the asymmetric units are those printed', () => {
  for (const [type, printed] of FAMILIES) {
    for (const g of printed) {
      const unit = type.of(g.symbol).standardSetting().asymmetricUnit();
      assert.ok(unit instanceof AsymmetricUnit && Object.isFrozen(unit));
      const inequalities = inequalitiesOf(g.unit, type === LineGroup ? 1 : 2);
      if (inequalities !== undefined) {
        assert.deepEqual(unit.inequalities().map((e) => ({ ...e, coefficients: [...e.coefficients] })), inequalities, g.symbol);
      }
      const vertices = VERTICES[g.symbol];
      if (type === PlaneGroup && vertices !== undefined) {
        assert.deepEqual(new Set(unit.vertices().map((v) => v.map(String).join(','))), new Set(vertices.split('; ')), g.symbol);
      }
      // Every facet lies on its inequality, every edge of the plane on one.
      for (const f of unit.facets()) assert.ok(f.inequality < unit.inequalities().length);
      if (type !== LineGroup) assert.ok(unit.edges().every((i) => i < unit.inequalities().length));
    }
  }
  // p4mm: the triangle 0,0; 1/2,1/2; 0,1/2, counter-clockwise (ITA 2016, p. 186).
  const p4mm = PlaneGroup.of('p4mm').standardSetting().asymmetricUnit();
  assert.deepEqual(p4mm.vertices().map((v) => v.map(String).join(',')), ['0,0', '1/2,1/2', '0,1/2']);
  assert.deepEqual(p4mm.edges(), [4, 3, 0]);
  assert.deepEqual(p4mm.directions(), []);
  // The half-strip of p2mm of the frieze, unbounded along b (ITC Vol. E, p. 37).
  assert.deepEqual(FriezeGroup.of('p2mm').standardSetting().asymmetricUnit().directions(), [[0, 1]]);
  assert.deepEqual(LineGroup.of('pm').standardSetting().asymmetricUnit().vertices().map((v) => v.map(String)), [['0'], ['1/2']]);
});

test('the text of a unit is the printed one, and so is that of each condition', () => {
  for (const [type, printed] of FAMILIES) {
    for (const g of printed) {
      const unit = type.of(g.symbol).standardSetting().asymmetricUnit();
      // Litvin prints the unit of p1 of the line in the coordinate z.
      const text = type === LineGroup ? g.unit.replace(/ \(.*\)$/, '').replaceAll('z', 'x') : g.unit;
      assert.equal(unit.toString().replaceAll('≤', '<='), text, g.symbol);
      const conditions = unit.conditions();
      assert.deepEqual(conditions.map((c) => String(c).replaceAll('≤', '<=')), text.split('; '), g.symbol);
      assert.ok(conditions.every((c) => c instanceof AsymmetricUnitCondition && Object.isFrozen(c)));
      const held = conditions.flatMap((c) => c.inequalities());
      assert.ok(held.length === unit.inequalities().length && held.every((e, i) => e.equals(unit.inequalities()[i])), g.symbol);
      for (const e of held) assert.ok(Inequality.parse(String(e), e.coefficients.length).equals(e), String(e));
    }
  }
});

test('an inequality is made, read, written and refused', () => {
  const e = new Inequality({ coefficients: [2, -1], bound: 1 });
  assert.ok(Object.isFrozen(e) && Object.isFrozen(e.coefficients));
  assert.equal(String(e), 'x ≤ (1 + y)/2');
  for (const text of ['x <= (1+y)/2', '2x - y ≤ 1', '4x ≤ 2 + 2y']) assert.ok(Inequality.parse(text, 2).equals(e), text);
  assert.ok(Inequality.fromJSON(JSON.parse(JSON.stringify(e))).equals(e));
  assert.equal(e.equals(new Inequality({ coefficients: [4, -2], bound: 2 })), false);
  assert.equal(e.equals(new Inequality({ coefficients: [2, -1], bound: 0 })), false);
  assert.equal(Inequality.parse('x ≤ 1', 1).equals(Inequality.parse('x ≤ 1', 2)), false);
  const kinds = [
    ['0 ≤ x ≤ 1/2', 'Parse'], ['y ≤ min(1 - x, x)', 'Parse'], ['x ≥ 0', 'Parse'], ['x ≤ x', 'InvalidInput'],
    ['x ≤ 1/0', 'DivisionByZero'], ['x ≤ 9223372036854775808', 'Overflow'], ['x ≤ 9007199254740992', 'Overflow'],
  ];
  for (const [text, kind] of kinds) {
    assert.throws(() => Inequality.parse(text, 2), (error) => {
      assert.ok(error instanceof SymcrysError, String(error));
      assert.equal(error.kind, kind, text);
      assert.equal(error.data.operation, 'Inequality.parse');
      return true;
    });
  }
  // A text of another dimension is refused with the dimension in which it is read.
  assert.throws(() => Inequality.parse('z ≤ 1', 2), /z is no letter of dimension 2.*3 as the dimension/);
  throwsError(() => Inequality.parse('x ≤ 1', 4), RangeError);
  throwsError(() => Inequality.parse('x ≤ 1'), TypeError);
  throwsError(() => new Inequality({ coefficients: [], bound: 0 }), RangeError);
  throwsError(() => new Inequality({ coefficients: [0.5], bound: 0 }), TypeError);
  throwsError(() => new Inequality({ coefficients: [1] }), TypeError);
  throwsError(() => new AsymmetricUnitCondition(), TypeError);
});

test('a condition reads back from its JSON form and compares field by field', () => {
  const [condition] = PlaneGroup.of('p2').standardSetting().asymmetricUnit().conditions();
  const json = JSON.parse(JSON.stringify(condition));
  assert.ok(AsymmetricUnitCondition.fromJSON(json).equals(condition));
  for (const change of [{ text: '0 ≤ x' }, { inequalities: json.inequalities.slice(0, 1) }]) {
    assert.equal(AsymmetricUnitCondition.fromJSON({ ...json, ...change }).equals(condition), false, JSON.stringify(change));
  }
  const mixed = [{ coefficients: [1], bound: 1 }, { coefficients: [1, 2], bound: 1 }];
  throwsError(
    () => AsymmetricUnitCondition.fromJSON({ text: '', inequalities: mixed }),
    RangeError,
    'AsymmetricUnitCondition.fromJSON: entry 1 of inequalities is not of the dimension 1 of entry 0 of inequalities',
  );
});

test('the edges are of the plane only', () => {
  throwsError(() => LineGroup.of('pm').standardSetting().asymmetricUnit().edges(), RangeError, 'AsymmetricUnit.edges: symcrys has this for units of dimension 2 only, not of dimension 1');
});

test('an asymmetric unit reads back from its JSON form and compares field by field', () => {
  for (const type of [PlaneGroup, FriezeGroup, LineGroup]) {
    for (const k of type.ALL) {
      const unit = k.standardSetting().asymmetricUnit();
      assert.ok(AsymmetricUnit.fromJSON(JSON.parse(JSON.stringify(unit))).equals(unit), String(k));
    }
  }
  const unit = PlaneGroup.of('p4mm').standardSetting().asymmetricUnit();
  const json = JSON.parse(JSON.stringify(unit));
  const r = (n, d = 1) => ({ numerator: n, denominator: d });
  const other = [...json.inequalities.slice(0, 4), { coefficients: [-1, 1], bound: 0 }];
  const changes = [
    { inequalities: other, conditions: [...json.conditions.slice(0, 2), { text: 'x ≤ y', inequalities: other.slice(4) }] },
    { conditions: [...json.conditions.slice(0, 2), { ...json.conditions[2], text: 'y ≤ x' }] },
    { text: 'x ≤ y' },
    { vertices: [[r(0), r(0)], [r(1, 2), r(1, 2)], [r(1, 2), r(0)]] },
    { facets: [...json.facets.slice(0, 2), { inequality: 4, vertices: [0, 2] }] },
    { edges: [4, 3, 1] },
  ];
  for (const change of changes) {
    assert.equal(AsymmetricUnit.fromJSON({ ...json, ...change }).equals(unit), false, JSON.stringify(change));
  }
  const strip = FriezeGroup.of('p2mm').standardSetting().asymmetricUnit();
  assert.equal(AsymmetricUnit.fromJSON({ ...JSON.parse(JSON.stringify(strip)), directions: [[0, -1]] }).equals(strip), false);
  assert.equal(unit.equals(strip), false);
});

test('a JSON form of an asymmetric unit that the crate never gives is refused', () => {
  const json = JSON.parse(JSON.stringify(PlaneGroup.of('p4mm').standardSetting().asymmetricUnit()));
  const line = JSON.parse(JSON.stringify(LineGroup.of('pm').standardSetting().asymmetricUnit()));
  const read = (value) => () => AsymmetricUnit.fromJSON(value);
  throwsError(read({ ...json, edges: undefined }), RangeError);
  throwsError(read({ ...line, edges: [0] }), RangeError);
  throwsError(read({ ...json, facets: [{ inequality: 5, vertices: [0] }] }), RangeError);
  throwsError(read({ ...json, facets: [{ inequality: 0, vertices: [3] }] }), RangeError);
  throwsError(read({ ...json, edges: [5] }), RangeError);
  throwsError(read({ ...json, vertices: [[{ numerator: 0, denominator: 1 }]] }), RangeError);
  throwsError(read({ ...json, inequalities: [] }), RangeError);
  // The conditions hold the inequalities of the unit, each once, in their order.
  for (const conditions of [[], json.conditions.slice(1), [...json.conditions].reverse()]) {
    throwsError(read({ ...json, conditions }), RangeError, 'AsymmetricUnit.fromJSON: conditions must hold the inequalities of the unit, each once, in their order');
  }
  throwsError(read({ ...json, conditions: [{ text: '', inequalities: [] }] }), RangeError);
  throwsError(read({ ...json, text: undefined }), TypeError);
  throwsError(read({ ...json, inequalities: [{ coefficients: [1, 0], bound: 0.5 }] }), TypeError);
  throwsError(read({ ...json, directions: [[0.5, 1]] }), TypeError);
  assert.throws(read({ ...json, vertices: [[{ numerator: 1, denominator: 0 }, { numerator: 0, denominator: 1 }]] }), (e) => {
    assert.ok(e instanceof SymcrysError && e.kind === 'DivisionByZero', String(e));
    assert.equal(e.data.operation, 'AsymmetricUnit.fromJSON');
    return true;
  });
});

test('no element or asymmetric unit is made by a caller', () => {
  throwsError(() => new SymmetryElement(), TypeError);
  throwsError(() => new AsymmetricUnit(), TypeError);
});

test('an integer of the JSON form of a unit or an element beyond ±(2⁵³ − 1) is an overflow', () => {
  const big = 2 ** 53;
  const unit = JSON.parse(JSON.stringify(PlaneGroup.of('p4mm').standardSetting().asymmetricUnit()));
  const strip = JSON.parse(JSON.stringify(FriezeGroup.of('p2mm').standardSetting().asymmetricUnit()));
  const changes = [
    [unit, { inequalities: [{ coefficients: [-1, 0], bound: big }, ...unit.inequalities.slice(1)] }],
    [unit, { inequalities: [{ coefficients: [-big, 0], bound: 0 }, ...unit.inequalities.slice(1)] }],
    [unit, { facets: [{ inequality: big, vertices: [0, 2] }, ...unit.facets.slice(1)] }],
    [unit, { facets: [{ inequality: 0, vertices: [0, big] }, ...unit.facets.slice(1)] }],
    [unit, { edges: [big, 3, 0] }],
    [strip, { directions: [[0, big]] }],
  ];
  for (const [json, change] of changes) {
    assert.throws(() => AsymmetricUnit.fromJSON({ ...json, ...change }), (e) => {
      assert.ok(e instanceof SymcrysError && e.kind === 'Overflow', `${JSON.stringify(change)}: ${e}`);
      assert.equal(e.data.operation, 'AsymmetricUnit.fromJSON');
      return true;
    });
  }
  throwsError(() => AsymmetricUnit.fromJSON({ ...unit, edges: [-1, 3, 0] }), RangeError);
  const element = JSON.parse(JSON.stringify(PlaneGroup.of('p4').standardSetting().symmetryElements()[0]));
  throwsKind(() => SymmetryElement.fromJSON({ ...element, n: big }), 'Overflow', { operation: 'SymmetryElement.fromJSON' });
  throwsError(() => SymmetryElement.fromJSON({ ...element, n: 4.5 }), TypeError);
});
