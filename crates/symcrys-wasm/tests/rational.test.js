// The class `Rational` (`crates/MAPPING.md`, "Numbers", decision 7): exact values as the crate's
// tests of `Rational` state them, the refusals of the boundary (rule N) and of the crate, the
// JSON form, and immutability.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Rational, SymcrysError } from 'symcrys';

/** Asserts that `f` throws a `SymcrysError` of the kind whose `data` and message are given. */
function throwsKind(f, kind, data, message) {
  assert.throws(f, (e) => {
    assert.ok(e instanceof SymcrysError);
    assert.ok(e instanceof RangeError);
    assert.equal(e.name, 'SymcrysError');
    assert.equal(e.kind, kind);
    if (data !== undefined) assert.deepEqual({ ...e.data }, data);
    if (message !== undefined) assert.equal(e.message, message);
    return true;
  });
}

/** Asserts that `f` throws a `TypeError` with the message given, no error of the crate. */
function throwsType(f, message) {
  assert.throws(f, (e) => {
    assert.ok(e instanceof TypeError);
    assert.ok(!(e instanceof SymcrysError));
    if (message !== undefined) assert.equal(e.message, message);
    return true;
  });
}

const parts = (r) => [r.numerator, r.denominator];

test('construction reduces and puts the sign on the numerator', () => {
  assert.deepEqual(parts(new Rational(6, -4)), [-3, 2]);
  assert.deepEqual(parts(new Rational(0, -7)), [0, 1]);
  assert.ok(new Rational(0, -7).equals(Rational.ZERO));
  assert.deepEqual(parts(new Rational(-(2 ** 53 - 1), 2 ** 53 - 1)), [-1, 1]);
  assert.deepEqual(parts(Rational.from(-5)), [-5, 1]);
  assert.deepEqual(parts(Rational.ZERO), [0, 1]);
  assert.deepEqual(parts(Rational.ONE), [1, 1]);
});

test('text reads and writes the lowest terms', () => {
  assert.equal(Rational.parse('2/-4').toString(), '-1/2');
  assert.ok(Rational.parse(' +3 / 6 ').equals(new Rational(1, 2)));
  assert.deepEqual(parts(Rational.parse('-5')), [-5, 1]);
  assert.equal(new Rational(-1, 2).toString(), '-1/2');
  assert.equal(new Rational(4, 2).toString(), '2');
  assert.equal(String(new Rational(1, 3)), '1/3');
  assert.ok(Rational.parse(`${'0'.repeat(40)}1/${'0'.repeat(40)}2`).equals(new Rational(1, 2)));
  for (const r of [new Rational(-7, 2), Rational.ZERO, new Rational(2 ** 53 - 1, 3)]) {
    assert.ok(Rational.parse(r.toString()).equals(r));
  }
});

test('a text of another form is refused as the crate refuses it', () => {
  for (const text of ['1/x', '1/', '--1', '\u{3000}1/2', '']) {
    throwsKind(() => Rational.parse(text), 'Parse', {
      operation: 'Rational.parse',
      input: text,
      expected: 'an integer n or a fraction n/d of integers',
    });
  }
  throwsKind(() => Rational.parse('1/0'), 'DivisionByZero', { operation: 'Rational.parse' },
    'Rational.parse: a divisor or a denominator is zero: pass one that is not zero');
  throwsKind(() => Rational.parse('9223372036854775808'), 'Overflow', { operation: 'Rational.parse' });
});

test('floor, ceil and the nearest number are those of the crate', () => {
  assert.deepEqual([new Rational(-7, 2).floor(), new Rational(-7, 2).ceil()], [-4, -3]);
  assert.deepEqual([new Rational(7, 2).floor(), new Rational(7, 2).ceil()], [3, 4]);
  assert.equal(new Rational(1, 3).toNumber(), 1 / 3);
  assert.equal(new Rational(-3, 8).toNumber(), -0.375);
  assert.equal(new Rational(2 ** 53 - 1, 2 ** 52).toNumber(), (2 ** 53 - 1) / 2 ** 52);
  assert.equal(new Rational(4, 2).isInteger(), true);
  assert.equal(new Rational(1, 2).isInteger(), false);
  assert.equal(new Rational(0, 5).isZero(), true);
  assert.equal(new Rational(1, 5).isZero(), false);
});

test('equality and order are those of the values', () => {
  assert.ok(new Rational(2, 4).equals(new Rational(1, 2)));
  assert.ok(!new Rational(1, 2).equals(new Rational(-1, 2)));
  assert.equal(Rational.compare(new Rational(1, 3), new Rational(1, 2)), -1);
  assert.equal(Rational.compare(new Rational(2, 4), new Rational(1, 2)), 0);
  assert.equal(Rational.compare(new Rational(-1, 2), new Rational(-2, 3)), 1);
  // Products of the parts beyond 2⁵³: compared exactly by the crate.
  const a = new Rational(2 ** 53 - 1, 2 ** 53 - 2);
  const b = new Rational(2 ** 53 - 2, 2 ** 53 - 3);
  assert.equal(Rational.compare(a, b), -1);
  assert.deepEqual(
    [new Rational(1, 2), new Rational(-3, 1), Rational.ZERO].sort(Rational.compare).map(String),
    ['-3', '0', '1/2'],
  );
});

test('a floating-point number is read exactly or refused', () => {
  assert.equal(Rational.fromNumber(0.375).toString(), '3/8');
  assert.equal(Rational.fromNumber(-0).toString(), '0');
  assert.equal(Rational.fromNumber(2 ** 53 - 1).toString(), String(2 ** 53 - 1));
  // 0.1 is 3602879701896397/2⁵⁵, whose denominator a `number` does not hold exactly.
  throwsKind(() => Rational.fromNumber(0.1), 'Overflow', { operation: 'Rational.fromNumber' });
  throwsKind(() => Rational.fromNumber(2 ** 53), 'Overflow', { operation: 'Rational.fromNumber' });
  for (const x of [NaN, Infinity, -Infinity]) {
    throwsKind(() => Rational.fromNumber(x), 'NotFinite', { operation: 'Rational.fromNumber' });
  }
  throwsType(() => Rational.fromNumber('0.5'), 'Rational.fromNumber: x must be a number, not string');
});

test('an integer beyond 2⁵³ − 1 is refused as an overflow, in the input and in a result', () => {
  // The text of the binding: the integers of JavaScript, not those of the crate.
  throwsKind(() => new Rational(2 ** 53, 1), 'Overflow', { operation: 'Rational' },
    'Rational: the numerator is 9007199254740992, beyond ±(2⁵³ − 1) = ±9007199254740991, the ' +
      'integers that a number of JavaScript holds exactly: pass an integer within them');
  throwsKind(() => new Rational(1, -(2 ** 53)), 'Overflow', { operation: 'Rational' },
    'Rational: the denominator is -9007199254740992, beyond ±(2⁵³ − 1) = ±9007199254740991, the ' +
      'integers that a number of JavaScript holds exactly: pass an integer within them');
  throwsKind(() => Rational.from(2 ** 60), 'Overflow', { operation: 'Rational.from' });
  // A result beyond: the crate reads the text, the boundary refuses the numerator.
  const result =
    'Rational.parse: an integer of the result lies beyond ±(2⁵³ − 1) = ±9007199254740991, the ' +
    'integers that a number of JavaScript holds exactly, and is not rounded: pass input whose ' +
    'result lies within them';
  throwsKind(() => Rational.parse('9007199254740993'), 'Overflow', { operation: 'Rational.parse' }, result);
  throwsKind(() => Rational.parse('1/9007199254740992'), 'Overflow', { operation: 'Rational.parse' }, result);
  assert.equal(Rational.parse('9007199254740991').numerator, 2 ** 53 - 1);
  // Beyond the integers of the crate, the crate's own refusal and text.
  throwsKind(() => Rational.parse('9223372036854775808'), 'Overflow', { operation: 'Rational.parse' },
    'Rational.parse: an exact value, the result or one on the way to it, has an integer, numerator ' +
      'or denominator of magnitude 2⁶³ or more, beyond the numbers of the crate: pass input whose ' +
      'exact result fits');
});

test('a number that is no integer, or no number, is a TypeError', () => {
  throwsType(() => new Rational(1.5, 2), 'Rational: the numerator must be an integer, not 1.5');
  throwsType(() => new Rational(1, NaN), 'Rational: the denominator must be an integer, not NaN');
  throwsType(() => new Rational(1, Infinity), 'Rational: the denominator must be an integer, not Infinity');
  throwsType(() => new Rational('1', 2), 'Rational: the numerator must be a number, not string');
  throwsType(() => new Rational(1n, 2), 'Rational: the numerator must be a number, not bigint');
  throwsType(() => new Rational(1), 'Rational: the denominator must be a number, not undefined');
  throwsType(() => Rational.from(null), 'Rational.from: n must be a number, not null');
  throwsType(() => Rational.from(0.5), 'Rational.from: n must be an integer, not 0.5');
  throwsType(() => Rational.parse(12), 'Rational.parse: the text must be a string, not number');
});

test('the denominator 0 is refused as the crate refuses it', () => {
  throwsKind(() => new Rational(1, 0), 'DivisionByZero', { operation: 'Rational' },
    'Rational: a divisor or a denominator is zero: pass one that is not zero');
});

test('an argument that is no Rational is a TypeError', () => {
  throwsType(() => new Rational(1, 2).equals(0.5), 'Rational.equals: other must be an instance of Rational, not number');
  throwsType(() => new Rational(1, 2).equals({ numerator: 1, denominator: 2 }),
    'Rational.equals: other must be an instance of Rational, not an object');
  throwsType(() => Rational.compare(Rational.ONE, null), 'Rational.compare: b must be an instance of Rational, not null');
  throwsType(() => Rational.compare(new Date(0), Rational.ONE), 'Rational.compare: a must be an instance of Rational, not an instance of Date');
});

test('an instance not made by the package is read again by the crate', () => {
  const forged = Object.create(Rational.prototype);
  throwsType(() => forged.toString(), 'Rational.toString: the numerator must be a number, not undefined');
  const unreduced = Object.assign(Object.create(Rational.prototype), { numerator: 2, denominator: 4 });
  assert.equal(unreduced.toString(), '1/2');
  assert.ok(unreduced.equals(new Rational(1, 2)));
});

test('every method names itself in its errors', () => {
  // An instance not made by the package, whose parts the crate refuses, reaches every method.
  const zero = Object.assign(Object.create(Rational.prototype), { numerator: 1, denominator: 0 });
  const methods = {
    'Rational.toString': () => zero.toString(),
    'Rational.toNumber': () => zero.toNumber(),
    'Rational.isInteger': () => zero.isInteger(),
    'Rational.isZero': () => zero.isZero(),
    'Rational.floor': () => zero.floor(),
    'Rational.ceil': () => zero.ceil(),
    'Rational.equals': () => Rational.ONE.equals(zero),
    'Rational.compare': () => Rational.compare(Rational.ONE, zero),
  };
  for (const [operation, call] of Object.entries(methods)) {
    throwsKind(call, 'DivisionByZero', { operation }, `${operation}: a divisor or a denominator is zero: pass one that is not zero`);
  }
  const big = Object.assign(Object.create(Rational.prototype), { numerator: 2 ** 53, denominator: 1 });
  for (const [operation, call] of Object.entries({
    'Rational.toString': () => big.toString(),
    'Rational.floor': () => big.floor(),
    'Rational.equals': () => big.equals(Rational.ONE),
  })) {
    throwsKind(call, 'Overflow', { operation });
  }
  const statics = {
    Rational: () => new Rational(1, 0),
    'Rational.fromJSON': () => Rational.fromJSON({ numerator: 1, denominator: 0 }),
    'Rational.parse': () => Rational.parse('1/0'),
  };
  for (const [operation, call] of Object.entries(statics)) {
    throwsKind(call, 'DivisionByZero', { operation });
  }
  throwsKind(() => Rational.from(2 ** 53), 'Overflow', { operation: 'Rational.from' });
  throwsKind(() => Rational.fromNumber(NaN), 'NotFinite', { operation: 'Rational.fromNumber' });
});

test('a rational is immutable', () => {
  const r = new Rational(1, 2);
  assert.ok(Object.isFrozen(r));
  assert.throws(() => {
    r.numerator = 3;
  }, TypeError);
  assert.ok(Object.isFrozen(Rational.parse('1/3')));
  assert.notEqual(Rational.ZERO, Rational.ZERO);
  assert.ok(Rational.ZERO.equals(Rational.ZERO));
});

test('the JSON form is the fields and reads back as the value', () => {
  for (const r of [new Rational(-1, 2), Rational.ZERO, new Rational(2 ** 53 - 1, 7)]) {
    const json = JSON.stringify(r);
    assert.deepEqual(JSON.parse(json), { numerator: r.numerator, denominator: r.denominator });
    const back = Rational.fromJSON(JSON.parse(json));
    assert.ok(back instanceof Rational);
    assert.ok(back.equals(r));
    assert.deepEqual(back, r);
  }
  assert.equal(JSON.stringify({ x: [new Rational(1, 2)] }), '{"x":[{"numerator":1,"denominator":2}]}');
  // Read through the constructor of the crate, which reduces.
  assert.equal(Rational.fromJSON({ numerator: 2, denominator: -4 }).toString(), '-1/2');
});

test('a JSON form of another shape is refused', () => {
  throwsType(() => Rational.fromJSON(null),
    'Rational.fromJSON: the JSON form of Rational is an object { numerator, denominator }, not null');
  throwsType(() => Rational.fromJSON('1/2'),
    'Rational.fromJSON: the JSON form of Rational is an object { numerator, denominator }, not string');
  throwsType(() => Rational.fromJSON({ numerator: 1 }),
    'Rational.fromJSON: the denominator must be a number, not undefined');
  throwsType(() => Rational.fromJSON({ numerator: '1', denominator: 2 }),
    'Rational.fromJSON: the numerator must be a number, not string');
  throwsKind(() => Rational.fromJSON({ numerator: 1, denominator: 0 }), 'DivisionByZero', {
    operation: 'Rational.fromJSON',
  });
  throwsKind(() => Rational.fromJSON({ numerator: 2 ** 60, denominator: 1 }), 'Overflow', {
    operation: 'Rational.fromJSON',
  });
});

test('the JSON form of a rational is an object, as that of every class', () => {
  throwsType(
    () => Rational.fromJSON([1, 2]),
    'Rational.fromJSON: the JSON form of Rational is an object { numerator, denominator }, not an array',
  );
  throwsType(
    () => Rational.compare([1, 2], Rational.ONE),
    'Rational.compare: a must be an instance of Rational, not an array',
  );
});
