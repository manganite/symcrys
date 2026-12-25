// The errors of the package (`crates/MAPPING.md`, "Errors", rule X): the class `SymcrysError`, a
// `RangeError` with the crate's variant as `kind` and its fields as frozen `data`, the message of
// the crate with the operation named as the caller called it, followed by the package's sentence
// on a remedy in its own API; the refusal of an option of no name a function takes; and the text
// forms of the defects, with the texts of the crate's tests of `Error`.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  AffineGroup,
  AffineIdentified,
  CartesianIdentified,
  Identified,
  PlanePointGroup,
  CartesianGroup,
  CartesianOp,
  ConventionalDefect,
  CoordinateChange,
  CrystalClass,
  GroupDefect,
  Hkil,
  Hkl,
  SymbolicIndex,
  LatticeBasis,
  LineGroup,
  OperationDescription,
  OrthogonalMatrix,
  Rational,
  Setting,
  SymbolicIndices,
  SymcrysError,
  SymOp,
  TensorProperty,
  ToleranceDefect,
  Uvtw,
  Uvw,
} from 'symcrys';

/** The error that `f` throws. */
function caught(f) {
  try {
    f();
  } catch (e) {
    return e;
  }
  assert.fail('no error was thrown');
}

test('an error of the crate is a SymcrysError, a RangeError, with kind and frozen data', () => {
  const e = caught(() => new Rational(1, 0));
  assert.ok(e instanceof SymcrysError);
  assert.ok(e instanceof RangeError);
  assert.ok(e instanceof Error);
  assert.equal(e.name, 'SymcrysError');
  assert.equal(e.constructor.name, 'SymcrysError');
  assert.equal(e.kind, 'DivisionByZero');
  assert.deepEqual({ ...e.data }, { operation: 'Rational' });
  assert.ok(Object.isFrozen(e.data));
  assert.equal(e.message, 'Rational: a divisor or a denominator is zero: pass one that is not zero');
  assert.equal(String(e), `SymcrysError: ${e.message}`);
  assert.ok(typeof e.stack === 'string' && e.stack.startsWith('SymcrysError: Rational:'));
  assert.deepEqual(Object.keys(e).sort(), ['data', 'kind']);
  assert.throws(() => {
    e.kind = 'Overflow';
  }, TypeError);
  assert.throws(() => {
    e.data = {};
  }, TypeError);
  assert.equal(e.kind, 'DivisionByZero');
});

test('the data of an error holds the fields of its variant, named in camelCase', () => {
  const parse = caught(() => Rational.parse('one half'));
  assert.equal(parse.kind, 'Parse');
  assert.deepEqual({ ...parse.data }, {
    operation: 'Rational.parse',
    input: 'one half',
    expected: 'an integer n or a fraction n/d of integers',
  });
  assert.equal(
    parse.message,
    'Rational.parse: "one half" is not an integer n or a fraction n/d of integers',
  );
  const notFinite = caught(() => Rational.fromNumber(NaN));
  assert.equal(notFinite.kind, 'NotFinite');
  assert.deepEqual({ ...notFinite.data }, { operation: 'Rational.fromNumber' });
  assert.equal(
    notFinite.message,
    'Rational.fromNumber: a number of the input is not finite (infinite or NaN): pass finite numbers',
  );
});

test('an error names the operation as the caller called it', () => {
  // The crate's operations `Rational::new`, `Rational::from_str`, `Rational::try_from`.
  assert.equal(caught(() => new Rational(1, 0)).data.operation, 'Rational');
  assert.equal(caught(() => Rational.parse('1/0')).data.operation, 'Rational.parse');
  assert.equal(caught(() => Rational.from(2 ** 53)).data.operation, 'Rational.from');
  assert.equal(caught(() => Rational.fromJSON({ numerator: 1, denominator: 0 })).data.operation, 'Rational.fromJSON');
  assert.ok(caught(() => Rational.parse('1/0')).message.startsWith('Rational.parse: '));
  // Every kind names it, those whose data hold other fields as well.
  const unknown = caught(() => CrystalClass.of('2').setting(4));
  assert.equal(unknown.kind, 'UnknownSetting');
  assert.equal(unknown.data.operation, 'CrystalClass.setting');
  assert.ok(unknown.message.startsWith('CrystalClass.setting: setting 4 does not exist'), unknown.message);
});

test('a refusal of the boundary is an error of the language, not of the crate', () => {
  const type = caught(() => Rational.from(0.5));
  assert.equal(Object.getPrototypeOf(type), TypeError.prototype);
  const range = caught(() => GroupDefect.format({ kind: 'Duplicate', first: -1, second: 0 }));
  assert.equal(Object.getPrototypeOf(range), RangeError.prototype);
  assert.ok(!(range instanceof SymcrysError));
  assert.equal(range.message, 'GroupDefect.format: first of the defect is -1, below every count and index');
  // A count or an index beyond the counts of the module names no bound of the platform.
  const beyond = caught(() => GroupDefect.format({ kind: 'Duplicate', first: 2 ** 32, second: 0 }));
  assert.equal(Object.getPrototypeOf(beyond), RangeError.prototype);
  assert.equal(beyond.message, 'GroupDefect.format: first of the defect is 4294967296, more than the entries of any list in the memory of the module');
});

test('the layer and the native module name a value of a caller alike', () => {
  // The layer refuses a value that is no Rational, the native module a symbol that is no string:
  // an instance of a class by its class, a plain object and one without a prototype as objects.
  const bare = Object.create(null);
  for (const [value, what] of [
    [new Map(), 'an instance of Map'],
    [new Date(0), 'an instance of Date'],
    [new Hkl(1, 0, 0), 'an instance of Hkl'],
    [{}, 'an object'],
    [bare, 'an object'],
    [[], 'an array'],
    [null, 'null'],
    [1, 'number'],
  ]) {
    assert.equal(caught(() => Rational.compare(value, Rational.ONE)).message, `Rational.compare: a must be an instance of Rational, not ${what}`);
    assert.equal(caught(() => CrystalClass.of(value)).message, `CrystalClass.of: the symbol must be a string, not ${what}`);
  }
});

test('the class of the errors is a subclass of RangeError', () => {
  // Declared without a constructor that a caller may call (tests/usage.ts): the package makes its
  // instances.
  assert.equal(typeof SymcrysError, 'function');
  assert.equal(Object.getPrototypeOf(SymcrysError.prototype), RangeError.prototype);
});

test('the defects are written by the crate', () => {
  assert.equal(GroupDefect.format({ kind: 'IdentityMissing' }), 'the identity is not in the list');
  assert.equal(
    GroupDefect.format({ kind: 'Duplicate', first: 1, second: 3 }),
    'entries 1 and 3 (counted from 0) are one operation (modulo the translations of the lattice)',
  );
  assert.equal(
    GroupDefect.format({ kind: 'ProductMissing', left: 2, right: 5 }),
    'the product of entries 2 and 5 (counted from 0), entry 5 applied first, is not in the list',
  );
  assert.equal(
    ToleranceDefect.format({ kind: 'Residual', orthogonality: 3e-8, closure: 5e-9 }),
    'the group made exact misses orthogonality by 3.00e-8 and closure under products by 5.00e-9 per ' +
      'entry, where both must lie below 1e-9 (which every group of the catalogue made exact meets by ' +
      'three orders of magnitude): the matrices lie too far from one group, or the tolerance takes ' +
      'distinct operations for one; give the matrices to more digits, or a tolerance under which ' +
      'distinct operations stay apart',
  );
  assert.equal(
    ToleranceDefect.format({ kind: 'FarFrom', index: 1, deviation: 0.001 }),
    'operation 1 (counted from 0) is 1.00e-3 per entry away from the nearest element of its time ' +
      'reversal in the group made exact, the tolerance or more; the errors of the matrices exceed the ' +
      'tolerance: pass a tolerance above them, or give the matrices to more digits',
  );
  assert.ok(ToleranceDefect.format({ kind: 'NearCopies', first: 4, second: 9 }).startsWith(
    'elements 4 and 9 (counted from 0) are one operation with two errors',
  ));
  assert.ok(ToleranceDefect.format({ kind: 'Unsettled' }).startsWith(
    'the averaging that makes the group exact does not settle within 50 passes',
  ));
  assert.equal(
    ConventionalDefect.format({ kind: 'Translation', index: 2 }),
    'each change of basis tried that carries the linear parts misses a translation beyond the ' +
      'lattice, one that it carries onto no centring translation of a group of the point group; the ' +
      'latest of these first misses is that of element 2 (counted from 0)',
  );
  assert.equal(
    ConventionalDefect.format({ kind: 'LinearParts' }),
    'no change of basis tried carries the linear parts of a group of the point group onto them (as ' +
      'in the plane a reflection that interchanges the two basis vectors)',
  );
});

test('a value that is no defect is refused', () => {
  for (const [value, message] of [
    [null, 'the defect must be an object, not null'],
    ['IdentityMissing', 'the defect must be an object, not string'],
    [{}, 'kind of the defect must be a string, not undefined'],
    [{ kind: 'Unknown' }, "kind of the defect must be one of IdentityMissing, Duplicate, ProductMissing, not 'Unknown'"],
    [{ kind: 'Duplicate', first: 1 }, 'second of the defect must be a number, not undefined'],
  ]) {
    assert.throws(() => GroupDefect.format(value), new TypeError(`GroupDefect.format: ${message}`));
  }
  assert.ok(caught(() => ToleranceDefect.format({ kind: 'Residual', orthogonality: '1', closure: 0 })) instanceof TypeError);
  assert.ok(caught(() => ConventionalDefect.format({ kind: 'Translation' })) instanceof TypeError);
  assert.equal(
    caught(() => GroupDefect.format({ kind: 'Duplicate', first: 1.5, second: 0 })).message,
    'GroupDefect.format: first of the defect must be an integer, not 1.5',
  );
  const overflow = caught(() => ConventionalDefect.format({ kind: 'Translation', index: 2 ** 53 }));
  assert.equal(overflow.kind, 'Overflow');
  assert.equal(overflow.data.operation, 'ConventionalDefect.format');
  assert.ok(caught(() => ToleranceDefect.format({ kind: 'FarFrom', index: -2, deviation: 0 })) instanceof RangeError);
});

test('a refusal of the crate whose remedy lies in an option or an argument of the package ends with the sentence on it', () => {
  // crates/MAPPING.md, rule X: the crate's text unchanged, then `; symcrys reads it …: pass …`,
  // only where the package has asked the crate that it reads the input so; kind and data the
  // crate's.
  const cases = [
    [() => SymOp.parse('-x,y [u,-v]'), 'symcrys reads it as a point operation of a magnetic group: pass { magnetic: true }'],
    [() => SymOp.parse('-x,y,-z,-1'), 'symcrys reads it as a point operation of a magnetic group: pass { magnetic: true }'],
    [() => SymOp.parse('-x,y', { magnetic: true }), 'symcrys reads it as a point operation without time reversal: pass { magnetic: false }'],
    [() => SymOp.parse('-x+1/2,y'), 'symcrys reads it as an affine operation without time reversal: pass { affine: true }'],
    [() => SymOp.parse('-x+1/2,y,-1'), 'symcrys reads it as an affine operation of a magnetic group: pass { affine: true, magnetic: true }'],
    [() => SymOp.parse('-x+1/2,y [u,-v]', { magnetic: true }), 'symcrys reads it as an affine operation of a magnetic group: pass { affine: true }'],
    [() => SymOp.parse('-x+1/2,y', { affine: true, magnetic: true }), 'symcrys reads it as an affine operation without time reversal: pass { magnetic: false }'],
    [() => Hkl.parse('(1-10)', 2), 'symcrys reads it in the dimension 3: pass 3 as the dimension'],
    [() => Hkl.parse('(12)', 3), 'symcrys reads it in the dimension 1 or 2: pass one of them as the dimension'],
    [() => Uvw.parse('[1,0]', 3), 'symcrys reads it in the dimension 2: pass 2 as the dimension'],
    [() => SymbolicIndices.parse('h,k,l', 2), 'symcrys reads it in the dimension 3: pass 3 as the dimension'],
    [() => SymbolicIndex.parse('l', 2), 'symcrys reads it in the dimension 3: pass 3 as the dimension'],
    [() => SymbolicIndex.parse('k', 1), 'symcrys reads it in the dimension 2 or 3: pass one of them as the dimension'],
    [() => OperationDescription.parse('3+_111', 2), 'symcrys reads it in the dimension 3: pass 3 as the dimension'],
    // Digits side by side with a leading zero are indices of one digit each: no single index of a
    // line, which the crate writes without it.
    [() => Uvw.parse('[001]', 2), 'symcrys reads it in the dimension 3: pass 3 as the dimension'],
    [() => Hkl.parse('(010)', 1), 'symcrys reads it in the dimension 3: pass 3 as the dimension'],
    [() => OperationDescription.parse('m_001', 2), 'symcrys reads it in the dimension 3: pass 3 as the dimension'],
    [() => Uvw.parse('[100]', 2), 'symcrys reads it in the dimension 1 or 3: pass one of them as the dimension'],
    [() => Setting.parse(CrystalClass, 'p2mm'), 'symcrys reads it in the family PlaneGroup or FriezeGroup: pass one of them as the family'],
    [() => Setting.parse(LineGroup, 'm'), 'symcrys reads it in the family CrystalClass, MagneticPointGroup, PlanePointGroup or LinePointGroup: pass one of them as the family'],
    // The readers of the JSON form of a setting and of an identified group take the family as
    // `Setting.parse` does: the key or the setting read in another family.
    [() => Setting.fromJSON(CrystalClass, 'p2mm'), 'symcrys reads it in the family PlaneGroup or FriezeGroup: pass one of them as the family'],
    // The key and the setting of an identified group, with the field they stand in after it.
    [() => Identified.fromJSON(CrystalClass, { key: 'p2mm' }), 'symcrys reads it in the family PlaneGroup or FriezeGroup: pass one of them as the family; in key'],
    [() => Identified.fromJSON(CrystalClass, { key: '2', setting: 'p2mm' }), 'symcrys reads it in the family PlaneGroup or FriezeGroup: pass one of them as the family; in setting'],
    [() => AffineIdentified.fromJSON(LineGroup, { key: 'p2mm' }), 'symcrys reads it in the family PlaneGroup or FriezeGroup: pass one of them as the family; in key'],
    [() => CartesianIdentified.fromJSON(PlanePointGroup, { key: 'm-3m' }), 'symcrys reads it in the family CrystalClass or MagneticPointGroup: pass one of them as the family; in key'],
    [() => Setting.parse(CrystalClass, "4'/m 2/m 2'/m'"), 'symcrys reads it in the family MagneticPointGroup: pass MagneticPointGroup as the family'],
    // A hint states how the crate reads the input, also against an option the caller gave.
    [() => SymOp.parse('x,y,z', { magnetic: true }), 'symcrys reads it as a point operation without time reversal: pass { magnetic: false }'],
  ];
  for (const [f, sentence] of cases) {
    const e = caught(f);
    assert.ok(e instanceof SymcrysError, String(e));
    assert.equal(e.kind, 'Parse', e.message);
    // The crate's text of the variant, written of its data, then the sentence.
    assert.equal(
      e.message,
      `${e.data.operation}: ${JSON.stringify(e.data.input)} is not ${e.data.expected}; ${sentence}`,
    );
  }
  // No sentence where the crate reads the input in no other kind, dimension or family.
  for (const f of [
    () => SymOp.parse('-x,y,q'),
    () => SymOp.parse('2x,y [u,v]', { magnetic: true }),
    () => Hkl.parse('(1q)', 2),
    () => Setting.parse(CrystalClass, 'q'),
    () => Identified.fromJSON(CrystalClass, { key: 'q' }),
    // A key read by its own class has no family argument: its class is the family.
    () => CrystalClass.fromJSON('p2mm'),
  ]) {
    const e = caught(f);
    assert.ok(e instanceof SymcrysError, String(e));
    assert.ok(!e.message.includes('; symcrys reads it'), e.message);
  }
});

test('an option of a name the function does not take is refused, with the options it takes', () => {
  const m = CrystalClass.of('m').standardSetting();
  const cartesian = new CartesianGroup([new CartesianOp([[-1]])]);
  const affine = new AffineGroup([SymOp.identity(1, { affine: true })]);
  const cases = [
    [() => SymOp.parse('x', { magnetc: true }), 'SymOp.parse', 'magnetc', 'affine, magnetic'],
    [() => SymOp.identity(1, { timeReversal: false }), 'SymOp.identity', 'timeReversal', 'affine, magnetic'],
    // The translation is a value of the constructor; the kind is stated by `affine`.
    [() => SymOp.parse('x+1/2', { translation: true }), 'SymOp.parse', 'translation', 'affine, magnetic'],
    [() => new SymOp([[1]], undefined, { magnetic: true }), 'SymOp', 'magnetic', 'timeReversal'],
    [() => new CartesianOp([[1]], { magnetic: true }), 'CartesianOp', 'magnetic', 'timeReversal'],
    [() => new CartesianOp([[1]]).describe({ tol: 1 }), 'CartesianOp.describe', 'tol', 'tolerance'],
    [() => new OrthogonalMatrix([[1]], { tol: 1 }), 'OrthogonalMatrix', 'tol', 'tolerance'],
    [() => new CartesianGroup([new CartesianOp([[1]])], { tol: 1 }), 'CartesianGroup', 'tol', 'tolerance'],
    [() => cartesian.siteSymmetry([1], { tol: 1 }), 'CartesianGroup.siteSymmetry', 'tol', 'tolerance'],
    [() => cartesian.orbit([1], { tol: 1 }), 'CartesianGroup.orbit', 'tol', 'tolerance'],
    [() => CoordinateChange.read([[1]], [0], { tol: 1 }), 'CoordinateChange.read', 'tol', 'tolerance'],
    [() => new LatticeBasis([[1]]).operationsInBravaisGroup([SymOp.identity(1)], { tol: 1 }), 'LatticeBasis.operationsInBravaisGroup', 'tol', 'tolerance'],
    [() => affine.siteSymmetry([0.5], { tol: 1 }), 'AffineGroup.siteSymmetry', 'tol', 'tolerance'],
    [() => affine.orbit([0.5], { tol: 1 }), 'AffineGroup.orbit', 'tol', 'tolerance'],
    [() => m.siteSymmetry([0.5, 0, 0], { tol: 1 }), 'Setting.siteSymmetry', 'tol', 'tolerance'],
    [() => m.orbit([0.5, 0, 0], { tol: 1 }), 'Setting.orbit', 'tol', 'tolerance'],
    [() => m.wyckoffPosition([0.5, 0, 0], { tol: 1 }), 'Setting.wyckoffPosition', 'tol', 'tolerance'],
    [() => m.wyckoffDistances([0.5, 0, 0], { metric: 1 }), 'Setting.wyckoffDistances', 'metric', 'latticeBasis, tolerance'],
  ];
  for (const [f, operation, name, names] of cases) {
    const e = caught(f);
    assert.equal(e.constructor, TypeError, String(e));
    assert.equal(e.message, `${operation}: the options have no option ${name}: the options are ${names}`);
  }
  // An option named, given as undefined, is the default.
  assert.equal(String(SymOp.parse('-x', { affine: undefined, magnetic: undefined })), '-x');
  // The options are a plain object of their own properties: no Map, no instance of a class, no
  // object that would give its options through its prototype; an object without a prototype is
  // plain.
  const orbit = (options) => m.orbit([0.5, 0, 0], options);
  class Options {
    constructor() {
      this.tolerance = -1;
    }
  }
  for (const [options, what] of [
    [new Map([['tolerance', -1]]), 'an instance of Map'],
    [new Options(), 'an instance of Options'],
    [Object.create({ tolerance: -1 }), 'an object with a prototype of its own'],
  ]) {
    const e = caught(() => orbit(options));
    assert.equal(e.constructor, TypeError, String(e));
    assert.equal(e.message, `Setting.orbit: the options must be a plain object of their own properties, not ${what}`);
  }
  const bare = Object.create(null);
  bare.tolerance = 1e-6;
  assert.equal(orbit(bare).length, orbit({ tolerance: 1e-6 }).length);
  assert.equal(caught(() => orbit(Object.assign(Object.create(null), { tolerance: -1 }))).kind, 'InvalidTolerance');
});

test('a hole in a list of a caller is refused as undefined, naming the operation', () => {
  // The iterating methods of arrays skip holes: every list is read by index.
  const op = SymOp.parse('x,y', { affine: true });
  const p1m = LineGroup.of('pm').standardSetting();
  const cases = [
    [() => new AffineGroup([, op]), 'AffineGroup: operation 0 of the operations must be an instance of SymOp, not undefined'],
    [() => new CartesianGroup([, new CartesianOp([[1]])]), 'CartesianGroup: operation 0 of the operations must be an instance of CartesianOp, not undefined'],
    [() => new LatticeBasis([[1]]).operationsInBravaisGroup([, SymOp.parse('x')]), 'LatticeBasis.operationsInBravaisGroup: operation 0 of the operations must be an instance of SymOp, not undefined'],
    [() => p1m.siteSymmetry([,]), 'Setting.siteSymmetry: entry 0 of the point must be a number, not undefined'],
    [() => new SymOp([[1, 0], [0, 1]]).point([, new Rational(1, 2)]), 'SymOp.point: entry 0 of the point must be an instance of Rational, not undefined'],
    [() => new SymOp([[1, 0], [0, 1]]).point([, 0.5]), 'SymOp.point: entry 0 of the point must be a number, not undefined'],
    [() => new SymOp([, [0, 1]]), 'SymOp: row 0 of the linear part of the operation must be an array, not undefined'],
    [() => new CoordinateChange([[Rational.ONE]], [,]), 'CoordinateChange: entry 0 of shift must be an instance of Rational, not undefined'],
    [() => new OrthogonalMatrix([[1, 0], [0, , ]]), 'OrthogonalMatrix: entry 1 of row 1 of the matrix must be a number, not undefined'],
    [() => new Hkl(1, undefined, 0), 'Hkl: entry 1 of the indices must be a number, not undefined'],
  ];
  for (const [f, message] of cases) {
    const e = caught(f);
    assert.ok(e instanceof TypeError || e instanceof RangeError, String(e));
    assert.equal(e.message, message);
  }
});

test('the kinds of error that only groups and tensors far from the crate give are raised', () => {
  // NoGroupWithin: m-3m turned and rounded to three decimals, near copies at a tolerance of 0.002,
  // the class at 0.01.
  const turn = (axis, angle) => {
    const n = Math.hypot(...axis);
    const [x, y, z] = axis.map((v) => v / n);
    const [c, s] = [Math.cos(angle), Math.sin(angle)];
    const k = 1 - c;
    return [
      [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
      [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
      [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
    ];
  };
  const product = (a, b) => a.map((row) => b[0].map((_, j) => row.reduce((sum, x, k) => sum + x * b[k][j], 0)));
  const r = turn([1, 2, 3], 0.7);
  const rt = r[0].map((_, j) => r.map((row) => row[j]));
  const rough = CrystalClass.of('m-3m')
    .standardSetting()
    .cartesianOperations()
    .map((op) => new CartesianOp(product(product(r, op.matrix()), rt).map((row) => row.map((x) => Math.round(x * 1000) / 1000))));
  const near = caught(() => new CartesianGroup(rough, { tolerance: 0.002 }));
  assert.ok(near instanceof SymcrysError);
  assert.equal(near.kind, 'NoGroupWithin');
  assert.equal(near.data.toleranceDefect.kind, 'NearCopies');
  assert.ok(Object.isFrozen(near.data.toleranceDefect));
  assert.equal(new CartesianGroup(rough, { tolerance: 0.01 }).pointGroup()?.key(), CrystalClass.of('m-3m'));
  // NotConventional: p2 with the translation (1/2, 0), a supercell, its element 2 at fault; a
  // reflection that interchanges the basis vectors, whose linear parts no change tried carries.
  const half = new Rational(1, 2);
  const supercell = new AffineGroup([
    new SymOp([[-1, 0], [0, -1]], [Rational.ZERO, Rational.ZERO]),
    new SymOp([[1, 0], [0, 1]], [half, Rational.ZERO]),
  ]);
  const translation = caught(() => supercell.spaceGroup());
  assert.equal(translation.kind, 'NotConventional');
  assert.deepEqual({ ...translation.data.conventionalDefect }, { kind: 'Translation', index: 2 });
  assert.equal(String(supercell.reducedOperations()[2]), 'x+1/2,y');
  const swap = new AffineGroup([new SymOp([[0, 1], [1, 0]], [Rational.ZERO, Rational.ZERO])]);
  assert.deepEqual({ ...caught(() => swap.spaceGroup()).data.conventionalDefect }, { kind: 'LinearParts' });
  // NotClosed: a, b, c in the ratio 1 : 1 + 3·10⁻⁶ : 1 + 6·10⁻⁶, between two distortions of m-3m.
  const ops = CrystalClass.of('m-3m').standardSetting().operations();
  const cell = new LatticeBasis([[1, 0, 0], [0, 1.000003, 0], [0, 0, 1.000006]]);
  const open = caught(() => cell.operationsInBravaisGroup(ops, { tolerance: 1e-5 }));
  assert.equal(open.kind, 'NotClosed');
  const { left, right, product: p, deviation } = open.data;
  assert.ok(ops[left].compose(ops[right]).equals(ops[p]));
  assert.ok(open.message.includes('which distorts the cell by 1.20e-5, beyond the tolerance, while they do not'));
  assert.ok(Math.abs(deviation - (1 - 1.000006 ** -2)) < 1e-15);
  assert.equal(cell.operationsInBravaisGroup(ops, { tolerance: 1.001 * deviation }).length, 48);
  // FormUnresolved: the identity turned by 0.2 rad about z, within the tolerance 0.23: the group 1
  // made exact, its deviation of about 0.2 per entry above the remainders of the components.
  const [c, s] = [Math.cos(0.2), Math.sin(0.2)];
  const turned = new CartesianGroup([new CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, 1]])], { tolerance: 0.23 });
  assert.equal(turned.pointGroup()?.key(), CrystalClass.of('1'));
  const unresolved = caught(() => turned.tensorForm(TensorProperty.spec('Gyrotropic')));
  assert.equal(unresolved.kind, 'FormUnresolved');
  assert.deepEqual({ ...unresolved.data }, { operation: 'CartesianGroup.tensorForm', dimension: 6, pivots: 0 });
  // `NotInteger` is the refusal of `Matrix::to_integer` alone, a method of the crate's matrices,
  // which are arrays in the package (rule N); `Ambiguous` that of a symbol of several groups or
  // of several settings without the standard setting, which no symbol of the crate is (the crate's
  // test of its readings): no function of the package raises either.
});

test('a refusal of one kind of argument has one text in every function that takes it', () => {
  // A point that is no array.
  const p1m = LineGroup.of('pm').standardSetting();
  for (const [f, operation] of [
    [(x) => SymOp.parse('-x').point(x), 'SymOp.point'],
    [(x) => CoordinateChange.identity(1).point(x), 'CoordinateChange.point'],
    [(x) => new AffineGroup([SymOp.parse('-x', { affine: true })]).siteSymmetry(x), 'AffineGroup.siteSymmetry'],
    [(x) => new AffineGroup([SymOp.parse('-x', { affine: true })]).orbit(x), 'AffineGroup.orbit'],
    [(x) => p1m.wyckoffPosition(x), 'Setting.wyckoffPosition'],
  ]) {
    assert.equal(caught(() => f(0.5)).message, `${operation}: the point must be an array of numbers or Rationals, not number`);
  }
  // A list of operations that is no array.
  for (const [f, operation] of [
    [(ops) => new AffineGroup(ops), 'AffineGroup'],
    [(ops) => new LatticeBasis([[1]]).operationsInBravaisGroup(ops), 'LatticeBasis.operationsInBravaisGroup'],
  ]) {
    const e = caught(() => f(SymOp.parse('x')));
    assert.equal(Object.getPrototypeOf(e), TypeError.prototype);
    assert.equal(e.message, `${operation}: the operations must be an array, not an instance of SymOp`);
  }
  // A dimension that is no 1, 2 or 3, negative ones included.
  for (const [f, operation] of [
    [(n) => SymOp.identity(n), 'SymOp.identity'],
    [(n) => CoordinateChange.identity(n), 'CoordinateChange.identity'],
    [(n) => Hkl.parse('(1)', n), 'Hkl.parse'],
    [(n) => OperationDescription.parse('1', n), 'OperationDescription.parse'],
  ]) {
    for (const n of [-1, 0, 4]) {
      const e = caught(() => f(n));
      assert.equal(Object.getPrototypeOf(e), RangeError.prototype);
      assert.equal(e.message, `${operation}: the dimension is ${n}, and symcrys computes in 1, 2 and 3 dimensions: pass 1, 2 or 3`);
    }
  }
  // Each argument of a call by one name: the second of two directions.
  const mix = caught(() => new LatticeBasis([[1, 0], [0, 1]]).angleBetweenDirections([1, 0], [Rational.ONE, 0]));
  assert.equal(
    mix.message,
    'LatticeBasis.angleBetweenDirections: v is exact where every entry is a Rational and in floating point where every entry is a number, not a mix of both',
  );
  // The parts of the four indices by their letters.
  assert.equal(caught(() => new Hkil(1, 0.5, -1, 0)).message, 'Hkil: k must be an integer, not 0.5');
  assert.equal(caught(() => new Uvtw(1, 1, -2, '0')).message, 'Uvtw: w must be a number, not string');
});

test('a value that the crate makes only itself says where it comes from', () => {
  const message = (type) => caught(() => Reflect.construct(type, [])).message;
  assert.equal(
    message(SymbolicIndices),
    'SymbolicIndices: the indices are read by SymbolicIndices.parse(text, dimension) or given by millerIndices() of a crystal form',
  );
  assert.equal(
    message(CartesianIdentified),
    'CartesianIdentified: a group is identified by symcrys, as pointGroup() of a CartesianGroup or of the site symmetry of a Cartesian direction',
  );
});

test('the functions of the defects are frozen constant objects, as those of every union', () => {
  for (const type of [GroupDefect, ToleranceDefect, ConventionalDefect]) {
    assert.ok(Object.isFrozen(type));
    assert.deepEqual(Object.keys(type), ['format']);
  }
  assert.equal(GroupDefect.format({ kind: 'IdentityMissing' }), 'the identity is not in the list');
});

test('a value of the package of another dimension is refused in one text, of every kind', () => {
  // A value of the package (indices, an operation, a change, an orthogonal matrix, a lattice
  // basis) of another dimension than the one it is passed with; a plain array a caller writes is
  // refused in the text of its entries.
  const text = (operation, name, n, expected) =>
    `${operation}: ${name} is of dimension ${n}, and the dimension is ${expected}: pass one of dimension ${expected}`;
  const plane = SymOp.parse('-x,y');
  for (const [f, message] of [
    [() => plane.face(new Hkl(1, 0, 0)), text('SymOp.face', 'the face', 3, 2)],
    [() => plane.direction(new Uvw(1, 0, 0)), text('SymOp.direction', 'the direction', 3, 2)],
    [() => CrystalClass.of('m').standardSetting().siteSymmetry(new Hkl(1, 0)), text('Setting.siteSymmetry', 'the site', 2, 3)],
    [() => CrystalClass.of('m').standardSetting().orbit(new Uvw(1, 0)), text('Setting.orbit', 'the site', 2, 3)],
    [() => SymbolicIndices.parse('h,k,l', 3).substitute(new Hkl(1, 0)), text('SymbolicIndices.substitute', 'the face of the values', 2, 3)],
    [() => Hkl.compare(new Hkl(1, 0, 0), new Hkl(1, 0)), text('Hkl.compare', 'b', 2, 3)],
    [() => plane.compose(SymOp.parse('x,y,z')), text('SymOp.compose', 'the other operation', 3, 2)],
    [() => new LatticeBasis([[1, 0], [0, 1]]).operationsInBravaisGroup([SymOp.parse('x,y,z')]),
      text('LatticeBasis.operationsInBravaisGroup', 'operation 0', 3, 2)],
    [() => CoordinateChange.identity(2).then(CoordinateChange.identity(3)), text('CoordinateChange.then', 'the next change', 3, 2)],
    [() => plane.transformed(CoordinateChange.identity(3)), text('SymOp.transformed', 'the change', 3, 2)],
    [() => CoordinateChange.identity(2).face(new Hkl(1, 0, 0)), text('CoordinateChange.face', 'the face', 3, 2)],
    [() => LineGroup.of('pm').standardSetting().wyckoffDistances([0.2], { latticeBasis: new LatticeBasis([[1, 0], [0, 1]]) }),
      text('Setting.wyckoffDistances', 'the lattice basis', 2, 1)],
  ]) {
    assert.throws(f, new RangeError(message));
  }
  assert.throws(
    () => CoordinateChange.identity(2).point([1, 2, 3]),
    new RangeError('CoordinateChange.point: there are 3 entries in the point, and the dimension is 2: pass 2 entries'),
  );
  assert.throws(
    () => CoordinateChange.identity(1).point([1, 2]),
    new RangeError('CoordinateChange.point: there are 2 entries in the point, and the dimension is 1: pass 1 entry'),
  );
});

test('the change and the correspondence of an identification read from JSON are refused in one text each', () => {
  const identified = CrystalClass.of('mmm').standardSetting().siteSymmetry(new Hkl(1, 1, 0)).pointGroup();
  const key = identified.key();
  const order = key.order();
  const json = JSON.parse(JSON.stringify(identified));
  assert.throws(
    () => Identified.fromJSON(CrystalClass, { ...json, correspondence: json.correspondence.slice(1) }),
    new RangeError(
      `Identified.fromJSON: correspondence holds one index per operation of ${key}, ${order}, not ${order - 1}`,
    ),
  );
  assert.throws(
    () => Identified.fromJSON(CrystalClass, { ...json, changeFromStandard: JSON.parse(JSON.stringify(CoordinateChange.identity(2))) }),
    new RangeError('Identified.fromJSON: changeFromStandard is not of the dimension 3 of the family'),
  );
  const cartesian = CrystalClass.of('2').standardSetting().cartesianGroup().pointGroup();
  assert.throws(
    () => CartesianIdentified.fromJSON(CrystalClass, { ...JSON.parse(JSON.stringify(cartesian)), correspondence: [] }),
    new RangeError('CartesianIdentified.fromJSON: correspondence holds at least one entry'),
  );
});
