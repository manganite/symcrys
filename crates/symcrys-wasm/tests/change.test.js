// The changes of coordinates (`crates/MAPPING.md`, "Changes of coordinates"):
// `CoordinateChange` with the worked examples of ITA 2016 Chapter 1.5 (pp. 75–90), transcribed in
// `references/itc/vol-a-2016-1.5-transformations.md` and checked against the crate by
// tests/change_reference.rs: the inverse pairs, points, Miller indices, the metric and P as a
// product; the kinds of argument, the refusals of the boundary and of the crate, the JSON form and
// immutability.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CoordinateChange, Hkl, Rational, SymcrysError, Uvw, tolerances } from 'symcrys';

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

/** A number as the transcription writes it, `n` or `n/d`, as a `Rational`. */
const q = (text) => Rational.parse(text);
/** A vector as the transcription writes it, its entries separated by spaces. */
const vector = (text) => text.split(' ').map(q);
/** A matrix as the transcription writes it, by rows separated by `;`. */
const matrix = (text) => text.split('; ').map(vector);
/** The text of rationals, as the transcription writes them. */
const written = (values) => values.map((x) => (Array.isArray(x) ? written(x) : String(x)));
/** A change (P, p) of the transcription. */
const change = (p, shift = '0 0 0') => new CoordinateChange(matrix(p), vector(shift));

const F_TO_P = '0 1/2 1/2; 1/2 0 1/2; 1/2 1/2 0';
const GE_TE = '-1/2 0 1; 1/2 -1/2 1; 0 1/2 1';
const MONOCLINIC = '0 1 0; 0 0 1; 1 0 0';

test('the inverse pairs are those printed', () => {
  // Examples 1, 4 and 5, and rows of Table 1.5.1.1 (Example 7, pp. 77 and 79): Q = P⁻¹.
  for (const [p, printed] of [
    [F_TO_P, '-1 1 1; 1 -1 1; 1 1 -1'],
    [MONOCLINIC, '0 0 1; 1 0 0; 0 1 0'],
    ['-1 0 0; -1 0 1; 0 1 0', '-1 0 0; 0 0 1; -1 1 0'],
    ['-1/2 1/2 1/2; 1/2 -1/2 1/2; 1/2 1/2 -1/2', '0 1 1; 1 0 1; 1 1 0'],
    ['0 -2 0; 1 -1 0; 0 0 1', '-1/2 1 0; -1/2 0 0; 0 0 1'],
    ['1 1 0; -1 2 0; 0 0 1', '2/3 -1/3 0; 1/3 1/3 0; 0 0 1'],
  ]) {
    const c = CoordinateChange.fromLinear(matrix(p));
    assert.deepEqual(written(c.inverseLinearPart()), written(matrix(printed)), p);
    assert.deepEqual(written(c.inverse().linearPart()), written(matrix(printed)), p);
  }
  // Example 3, GeTe (pp. 86–87): q = (0, 0, 1/4).
  assert.deepEqual(written(change(GE_TE, '-1/4 -1/4 -1/4').inverse().originShift()), ['0', '0', '1/4']);
});

test('points change as printed', () => {
  // Example 1 (p. 83) and Example 4 (p. 89).
  const fToP = change(F_TO_P);
  assert.deepEqual(written(fToP.point(vector('1 0 0'))), ['-1', '1', '1']);
  assert.deepEqual(written(fToP.point(vector('1/2 1/2 0'))), ['0', '0', '1']);
  const monoclinic = change(MONOCLINIC);
  assert.deepEqual(written(monoclinic.point(vector('1/2 0 1/2'))), ['1/2', '1/2', '0']);
  assert.deepEqual(written(monoclinic.point(vector('1/2 1/2 0'))), ['0', '1/2', '1/2']);
  // Example 3, GeTe: Ge 0 0 0 → 0 0 1/4, Te 1/2 1/2 1/2 → 0 0 3/4.
  const geTe = change(GE_TE, '-1/4 -1/4 -1/4');
  assert.deepEqual(written(geTe.point(vector('0 0 0'))), ['0', '0', '1/4']);
  assert.deepEqual(written(geTe.point(vector('1/2 1/2 1/2'))), ['0', '0', '3/4']);
  // Example 2, zircon (p. 76): the oxygen 0 0.2 0.34 → 0 0.45 0.215, in floating point.
  const zircon = change('1 0 0; 0 1 0; 0 0 1', '0 -1/4 1/8');
  const oxygen = zircon.point([0, 0.2, 0.34]);
  [0, 0.45, 0.215].forEach((x, i) => assert.ok(Math.abs(oxygen[i] - x) < 1e-12, `${oxygen}`));
  assert.deepEqual(fToP.point([1, 0, 0]), [-1, 1, 1]);
});

test('Miller indices, directions and the metric change as printed', () => {
  // Example 4 (p. 89): (h k l) becomes (l h k).
  const monoclinic = change(MONOCLINIC);
  for (const [h, k, l] of [[1, 2, 3], [-1, 0, 4], [2, -3, -5]]) {
    assert.deepEqual(written(monoclinic.face(new Hkl(h, k, l))), [l, h, k].map(String));
    assert.deepEqual(written(monoclinic.face([q(`${h}`), q(`${k}`), q(`${l}`)])), [l, h, k].map(String));
    assert.deepEqual(monoclinic.face([h, k, l]), [l, h, k]);
  }
  // Example 1: the edge a_F, [100], is [-111] in the primitive basis; its coefficients are exact,
  // and in general fractions.
  const fToP = change(F_TO_P);
  assert.deepEqual(written(fToP.direction(new Uvw(1, 0, 0))), ['-1', '1', '1']);
  assert.deepEqual(written(fToP.inverse().direction(new Uvw(1, 0, 0))), ['0', '1/2', '1/2']);
  assert.deepEqual(fToP.direction([1, 0, 0]), [-1, 1, 1]);
  // Example 3, GeTe, eq. (1.5.2.21), p. 87: G′ = PᵀGP of the cubic metric, a_c = 1.
  assert.deepEqual(change(GE_TE).metric([[1, 0, 0], [0, 1, 0], [0, 0, 1]]), [[0.5, -0.25, 0], [-0.25, 0.5, 0], [0, 0, 3]]);
});

test('P is the product of the changes as printed', () => {
  // Example 5 (p. 90) and Example 3 (eqs. (1.5.2.18)–(1.5.2.20)): P = P₁P₂.
  for (const [p1, p2, p] of [
    ['0 -1 0; 1 -1 0; 0 0 1', '0 0 1; 1 0 0; 0 1 0', '-1 0 0; -1 0 1; 0 1 0'],
    [F_TO_P, '1 0 1; -1 1 1; 0 -1 1', GE_TE],
  ]) {
    const product = CoordinateChange.fromLinear(matrix(p1)).then(CoordinateChange.fromLinear(matrix(p2)));
    assert.deepEqual(written(product.linearPart()), written(matrix(p)));
  }
  // Example 6 (p. 90): x₂ = (x₁, y₁ + 1/4, z₁ − 1/8).
  const zircon = change('1 0 0; 0 1 0; 0 0 1', '0 -1/4 1/8');
  assert.deepEqual(written(zircon.point(vector('1/3 2/5 3/7'))), ['1/3', '13/20', '17/56']);
  assert.ok(zircon.then(zircon.inverse()).equals(CoordinateChange.identity(3)));
});

test('a change is read from floating point as the crate reads it', () => {
  const fToP = CoordinateChange.read([[0, 0.5, 0.5], [0.5, 0, 0.5], [0.5, 0.5, 0]], [0, 0, 0]);
  assert.ok(fToP.equals(change(F_TO_P)));
  assert.deepEqual(written(CoordinateChange.read([[2 / 3, 0], [0, 1]], [0.25, 1 / 3]).linearPart()[0]), ['2/3', '0']);
  assert.deepEqual(written(CoordinateChange.read([[1, 0], [0, 1]], [0.25, 0.3333333333]).originShift()), ['1/4', '1/3']);
  // 0.3333333 is 1/3 within the default tolerance, and no fraction within a tolerance of 1e-9.
  assert.deepEqual(written(CoordinateChange.read([[0.3333333]], [0]).linearPart()), [['1/3']]);
  throwsKind(() => CoordinateChange.read([[0.3333333]], [0], { tolerance: 1e-9 }), 'NotRational');
  throwsKind(() => CoordinateChange.read([[Math.cos(Math.PI / 6), 0], [0, 1]], [0, 0]), 'NotRational', {
    operation: 'CoordinateChange.read',
    entry: Math.cos(Math.PI / 6),
    tolerance: 1e-5,
    largestDenominator: 46,
  });
  throwsKind(() => CoordinateChange.read([[1, 0], [0, 1]], [0.1234567, 0]), 'NotWrittenFraction', {
    operation: 'CoordinateChange.read',
    component: 0,
    value: 0.1234567,
  });
  // A rounded third is one within the tolerance only, and as a shift it is refused.
  assert.deepEqual(written(CoordinateChange.read([[0.333]], [0], { tolerance: 1e-3 }).linearPart()), [['1/3']]);
  throwsKind(() => CoordinateChange.read([[0.333]], [0]), 'NotRational');
  assert.throws(() => CoordinateChange.read([[1]], [0.333]), /may be 1\/3, rounded, or 333\/1000/);
  // The shift of a text as a decimal, by the same rule.
  assert.equal(String(CoordinateChange.parse('a,b;0.25,0.3333333333')), 'a,b;1/4,1/3');
  throwsKind(() => CoordinateChange.parse('a,b;0,0.667'), 'Parse');
  throwsKind(() => CoordinateChange.read([[NaN]], [0]), 'NotFinite', { operation: 'CoordinateChange.read' });
  throwsKind(() => CoordinateChange.read([[1]], [0], { tolerance: tolerances.OPERATIONS_TOLERANCE_BOUND }), 'InvalidTolerance', {
    operation: 'CoordinateChange.read',
    value: tolerances.OPERATIONS_TOLERANCE_BOUND,
    kind: 'operations',
    bound: tolerances.OPERATIONS_TOLERANCE_BOUND,
  });
  throwsError(() => CoordinateChange.read([[1]], [0], 5), TypeError, 'CoordinateChange.read: the options must be an object, not number');
  throwsError(() => CoordinateChange.read([[1]], [0], { tolerance: '1e-5' }), TypeError,
    'CoordinateChange.read: the tolerance must be a number, not string');
});

test('the changes are refused where they are none', () => {
  throwsKind(() => CoordinateChange.fromLinear([[Rational.ZERO]]), 'Singular', { operation: 'CoordinateChange.fromLinear' });
  throwsKind(() => change('1 0 0; 0 1 0; 0 0 0'), 'Singular', { operation: 'CoordinateChange' });
  throwsError(() => new CoordinateChange([[Rational.ONE]], [0]), TypeError,
    'CoordinateChange: entry 0 of shift must be an instance of Rational, not number');
  throwsError(() => new CoordinateChange([[1]], [Rational.ZERO]), TypeError);
  throwsError(() => new CoordinateChange([[Rational.ONE, Rational.ZERO], [Rational.ZERO, Rational.ONE]], [Rational.ZERO, Rational.ZERO, Rational.ZERO]), RangeError,
    'CoordinateChange: there are 3 entries in shift, and the dimension is 2: pass 2 entries');
  throwsError(() => new CoordinateChange([[Rational.ONE, Rational.ZERO], [Rational.ZERO]], [Rational.ZERO, Rational.ZERO]), RangeError,
    'CoordinateChange: there is 1 entry in row 1 of linear, and the dimension is 2: pass 2 entries');
  throwsError(() => CoordinateChange.identity(4), RangeError,
    'CoordinateChange.identity: the dimension is 4, and the crate computes in 1, 2 and 3 dimensions: pass 1, 2 or 3');
  throwsError(() => CoordinateChange.identity(2).then(CoordinateChange.identity(3)), RangeError,
    'CoordinateChange.then: the next change is of dimension 3, and the dimension is 2: pass one of dimension 2');
  throwsError(() => CoordinateChange.identity(2).point([1, 2, 3]), RangeError);
  throwsError(() => CoordinateChange.identity(2).point(new Uvw(1, 2)), TypeError);
  throwsError(() => CoordinateChange.identity(2).point([Rational.ONE, 2]), TypeError);
  throwsError(() => CoordinateChange.identity(2).face(new Uvw(1, 2)), TypeError);
  throwsError(() => CoordinateChange.identity(2).metric([[1, 0, 0], [0, 1, 0], [0, 0, 1]]), RangeError);
  throwsKind(() => CoordinateChange.identity(1).point([1e308 * 10]), 'NotFinite');
  // An exact point whose image does not fit: Q(x − p) with x = 2⁵³ − 1 and Q = 4.
  const quarter = CoordinateChange.fromLinear([[new Rational(1, 4)]]);
  throwsKind(() => quarter.point([Rational.from(2 ** 53 - 1)]), 'Overflow', { operation: 'CoordinateChange.point' });
  assert.ok(!CoordinateChange.identity(2).equals(CoordinateChange.identity(3)));
});

// The concise notation of (P, p) of ITA 2016 eq. (1.5.1.8), its example on p. 83 (Example 8 of the
// transcription), with the P and p it stands for.
const CONCISE = '(a - b, a + b, 2c; 0, 0, 1/2)';
const CONCISE_P = '1 1 0; -1 1 0; 0 0 2';
const CONCISE_SHIFT = '0 0 1/2';

test('the text form is that of ITA and reads back in the dimension of the text', () => {
  const printed = change(CONCISE_P, CONCISE_SHIFT);
  assert.ok(CoordinateChange.parse(CONCISE).equals(printed));
  assert.ok(CoordinateChange.parse(CONCISE.replace('-', '−')).equals(printed));
  assert.equal(printed.toString(), 'a-b,a+b,2c;0,0,1/2');
  assert.equal(CoordinateChange.identity(1).toString(), 'a;0');
  assert.equal(CoordinateChange.identity(2).toString(), 'a,b;0,0');
  assert.equal(change(F_TO_P).toString(), '1/2(b+c),1/2(a+c),1/2(a+b);0,0,0');
  assert.equal(change(GE_TE, '-1/4 -1/4 -1/4').toString(), '1/2(-a+b),1/2(-b+c),a+b+c;-1/4,-1/4,-1/4');
  for (const c of [printed, change(GE_TE, '-1/4 -1/4 -1/4'), change(F_TO_P).inverse(), CoordinateChange.identity(1)]) {
    assert.ok(CoordinateChange.parse(c.toString()).equals(c), c.toString());
  }
  // The spellings of print: an overbar, a fraction after the vector or on each term, no shift.
  assert.ok(CoordinateChange.parse('(b, a, c̅)').equals(change('0 1 0; 1 0 0; 0 0 -1')));
  assert.ok(CoordinateChange.parse('(b+c)/2,1/2a+1/2c,1/2(a+b)').equals(change(F_TO_P)));
});

test('a text that is no change is refused with the errors of the crate', () => {
  throwsError(() => CoordinateChange.parse(1), TypeError, 'CoordinateChange.parse: the text must be a string, not number');
  assert.throws(
    () => CoordinateChange.parse('a+1/2,b'),
    (e) => {
      assert.ok(e instanceof SymcrysError && e.kind === 'Parse', String(e));
      assert.equal(
        e.message,
        'CoordinateChange.parse: "a+1/2,b" is not a change of coordinates: the new basis vectors, one for each of a, b, '
          + 'each a sum of terms in them with integers or fractions as coefficients, or a fraction before such a sum in '
          + 'parentheses, separated by commas where there are several, then a semicolon and the origin shift, a fraction '
          + 'for each, such as 1/2(a+b),b;0,1/2; a+1/2 has a constant term, which a basis vector does not have: the '
          + 'origin shift follows the semicolon',
      );
      return true;
    },
  );
  // A text read in no dimension is refused in that of its basis vectors, or in three.
  assert.throws(() => CoordinateChange.parse('a,b,c,a'), (e) => e.kind === 'Parse' && e.message.includes('one for each of a, b, c,'));
  throwsKind(() => CoordinateChange.parse('a+b,2a+2b;0,0'), 'Singular', { operation: 'CoordinateChange.parse' });
  throwsKind(() => CoordinateChange.parse('9223372036854775808a'), 'Overflow', { operation: 'CoordinateChange.parse' });
});

test('the JSON form is P and p and reads back as the change', () => {
  const geTe = change(GE_TE, '-1/4 -1/4 -1/4');
  const json = JSON.parse(JSON.stringify(geTe));
  assert.deepEqual(json.shift, [{ numerator: -1, denominator: 4 }, { numerator: -1, denominator: 4 }, { numerator: -1, denominator: 4 }]);
  assert.ok(CoordinateChange.fromJSON(json).equals(geTe));
  throwsKind(() => CoordinateChange.fromJSON({ linear: [[{ numerator: 0, denominator: 1 }]], shift: [{ numerator: 0, denominator: 1 }] }), 'Singular', {
    operation: 'CoordinateChange.fromJSON',
  });
  throwsError(() => CoordinateChange.fromJSON({ linear: [[1]], shift: [] }), TypeError);
  throwsError(() => CoordinateChange.fromJSON(null), TypeError);
});

test('a change is immutable', () => {
  const c = change(F_TO_P);
  assert.ok(Object.isFrozen(c) && Object.isFrozen(c.linearPart()) && Object.isFrozen(c.linearPart()[0]));
  assert.ok(Object.isFrozen(c.originShift()) && Object.isFrozen(c.point([1, 0, 0])));
  assert.ok(Object.isFrozen(c.metric([[1, 0, 0], [0, 1, 0], [0, 0, 1]])));
});

test('an integer of a result beyond ±(2⁵³ − 1) is refused as an overflow, never rounded', () => {
  // Q of P = [[2⁻²⁷, 1/2], [0, 2⁻²⁷]] has the entry −2⁵³.
  const p = [[new Rational(1, 2 ** 27), new Rational(1, 2)], [Rational.ZERO, new Rational(1, 2 ** 27)]];
  const change = CoordinateChange.fromLinear(p);
  throwsKind(() => change.inverseLinearPart(), 'Overflow', { operation: 'CoordinateChange.inverseLinearPart' });
  throwsKind(() => change.inverse(), 'Overflow', { operation: 'CoordinateChange.inverse' });
  // Q·[0, 1] = [−2⁵³, 2²⁷].
  throwsKind(() => change.direction(new Uvw(0, 1)), 'Overflow', { operation: 'CoordinateChange.direction' });
  throwsKind(() => change.direction([Rational.ZERO, Rational.ONE]), 'Overflow', { operation: 'CoordinateChange.direction' });
  // hkl·P with P = [[2⁵²]]: (4)·P = 2⁵⁴.
  const wide = CoordinateChange.fromLinear([[Rational.from(2 ** 52)]]);
  throwsKind(() => wide.face(new Hkl(4)), 'Overflow', { operation: 'CoordinateChange.face' });
  throwsKind(() => wide.then(CoordinateChange.fromLinear([[Rational.from(4)]])), 'Overflow', {
    operation: 'CoordinateChange.then',
  });
  throwsKind(() => CoordinateChange.read([[2 ** 60]], [0]), 'Overflow', { operation: 'CoordinateChange.read' });
  throwsKind(() => CoordinateChange.read([[1]], [2 ** 60]), 'Overflow', { operation: 'CoordinateChange.read' });
});
