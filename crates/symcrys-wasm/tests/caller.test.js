// The groups of a caller (`crates/MAPPING.md`, "Groups of a caller and their identification"):
// Cartesian operations and groups, orthogonal matrices, groups with translations and the maps onto
// their point groups, and the groups they are identified as, against ITA 2016 Table 3.2.3.2 (the
// face forms of 4mm and m-3m, pp. 750 and 769), Table 1.5.1.1 (row 8, F → P, p. 77), Chapter 2.2
// (the plane groups, pp. 176–192) and Litvin 2007 (Table 3-1D), which `print.js` holds; the values
// held in the module (rule Q), the JSON forms, equality, and the refusals of the boundary and of
// the crate.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  AffineGroup,
  AffineIdentified,
  CartesianGroup,
  CartesianIdentified,
  CartesianOp,
  CoordinateChange,
  CrystalClass,
  EPSILON,
  FriezeGroup,
  Hkl,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  OrbitEntry,
  OrthogonalMatrix,
  PlaneGroup,
  PlanePointGroup,
  PointGroupMap,
  Rational,
  SiteSymmetry,
  SymcrysError,
  SymOp,
  Uvw,
} from 'symcrys';
import { CLASS_FACES, LINE_GROUPS, PLANE_GROUPS, groups, kindOf, siteSymmetryGroup } from './print.js';

/** Asserts that `f` throws a `SymcrysError` of the kind, with the data given. */
function throwsKind(f, kind, data) {
  assert.throws(f, (e) => {
    assert.ok(e instanceof SymcrysError, String(e));
    assert.equal(e.kind, kind, e.message);
    if (data !== undefined) assert.deepEqual({ ...e.data }, data);
    return true;
  });
}

/** Asserts that `f` throws an error of the language of the class whose message names
 * `operation`. */
function throwsError(f, type, operation) {
  assert.throws(f, (e) => {
    assert.equal(e.constructor, type, String(e));
    if (operation !== undefined) assert.ok(e.message.startsWith(`${operation}: `), e.message);
    return true;
  });
}

/** The Cartesian operations of a setting, each entry written to six decimals, as a caller gives
 * them. */
function rounded(setting) {
  return setting
    .cartesianOperations()
    .map((op) => new CartesianOp(op.matrix().map((row) => row.map((x) => Math.round(x * 1e6) / 1e6))));
}

/** The face forms of a crystal class (ITA 2016 Table 3.2.3.2), each with a face of its form. */
function faces(symbol) {
  return CLASS_FACES.trim()
    .split('\n')
    .filter((line) => line.startsWith(`${symbol}|`))
    .map((line) => {
      const [multiplicity, letter, site, indices] = line.split('|')[1].split(' ');
      // A face of the form: h, k, l replaced by 1, 2, 3 (or l by 2 in h,h,l).
      const values = { h: 1, k: 2, l: indices === 'h,h,l' ? 2 : 3 };
      const face = indices.split(',').map((x) => values[x] ?? Number(x));
      return { multiplicity: Number(multiplicity), letter, site, face };
    });
}

/** The product of two matrices. */
function product(a, b) {
  return a.map((row) => b[0].map((_, j) => row.reduce((sum, x, k) => sum + x * b[k][j], 0)));
}

/** The transpose of a matrix. */
function transpose(a) {
  return a[0].map((_, j) => a.map((row) => row[j]));
}

/** The largest difference of two matrices. */
function distance(a, b) {
  return Math.max(...a.flatMap((row, i) => row.map((x, j) => Math.abs(x - b[i][j]))));
}

/** The identity of a dimension. */
function identity(n) {
  return Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? 1 : 0)));
}

/** The exact point of a text of fractions, `1/2,0`. */
const point = (text) => text.split(',').map((x) => Rational.parse(x));

/** A point as text, its coordinates written as the crate writes rationals. */
const written = (p) => p.map(String).join(',');

test('the operations of m-3m written to six decimals are m-3m, with the face forms of print', () => {
  const setting = CrystalClass.of('m-3m').standardSetting();
  const ops = rounded(setting);
  const group = new CartesianGroup(ops);
  assert.ok(Object.isFrozen(group));
  // The values held in the module show no `free`: the garbage collector releases them.
  assert.equal('free' in group, false);
  assert.equal(group.exactOperations().length, 48);
  assert.ok(group.operations().every((op, i) => op instanceof CartesianOp && op.equals(ops[i])));
  assert.ok(group.maxDeviation() < 1e-6 && group.operatorDeviation() < 1e-6);
  const found = group.pointGroup();
  assert.ok(found instanceof CartesianIdentified);
  assert.equal(found.key(), CrystalClass.of('m-3m'));
  assert.ok(found.setting().equals(setting));
  assert.deepEqual([...found.correspondence()].sort((a, b) => a - b), [...Array(48).keys()]);
  // The orientation is a rotation: RRᵀ = 1, det R = 1, and each operation is R·C·Rᵀ.
  const r = found.orientation();
  assert.ok(distance(product(r, transpose(r)), identity(3)) < 1e-12);
  const cartesian = setting.cartesianOperations();
  for (const [i, j] of found.correspondence().entries()) {
    const turned = product(product(r, cartesian[j].matrix()), transpose(r));
    assert.ok(distance(turned, group.exactOperations()[i].matrix()) < 1e-12);
  }
  assert.deepEqual([group.isCentrosymmetric(), group.isPolar(), group.isEnantiomorphic()], [true, false, false]);
  for (const form of faces('m-3m')) {
    const site = group.siteSymmetry(form.face);
    const label = `m-3m ${form.letter} (${form.face})`;
    assert.ok(site instanceof SiteSymmetry && Object.isFrozen(site));
    assert.equal(site.multiplicity, form.multiplicity, label);
    assert.equal(site.operations.length * site.multiplicity, 48, label);
    assert.ok(site.group.every((op) => op instanceof CartesianOp));
    assert.ok(site.translations.every((t) => t.every((x) => x === 0)));
    assert.equal(site.isGeneral, form.site === '1', label);
    assert.equal(site.pointGroup().key(), CrystalClass.of(siteSymmetryGroup(form.site)), label);
    // The site is the unit vector of the direction.
    const norm = Math.hypot(...form.face);
    assert.ok(distance([site.site], [form.face.map((x) => x / norm)]) < 1e-15, label);
    const orbit = group.orbit(form.face);
    assert.equal(orbit.length, form.multiplicity, label);
    assert.ok(orbit.every((e) => e instanceof OrbitEntry && Math.abs(Math.hypot(...e.image) - 1) < 1e-15));
    assert.ok(orbit[0].operations.includes(0));
    assert.equal(orbit.flatMap((e) => e.operations).length, 48);
  }
});

test('the Cartesian group of 4mm gives the face forms of print', () => {
  const group = CrystalClass.of('4mm').standardSetting().cartesianGroup();
  for (const form of faces('4mm')) {
    const site = group.siteSymmetry(form.face);
    assert.equal(site.multiplicity, form.multiplicity, form.letter);
    assert.equal(site.pointGroup().key(), CrystalClass.of(siteSymmetryGroup(form.site)), form.letter);
    assert.equal(group.orbit(form.face).length, form.multiplicity, form.letter);
  }
  assert.deepEqual([group.isCentrosymmetric(), group.isPolar(), group.isEnantiomorphic()], [false, true, false]);
});

test('the Cartesian group of every setting of the point groups is identified as its key', () => {
  for (const type of [CrystalClass, PlanePointGroup, LinePointGroup]) {
    for (const key of type.ALL) {
      for (const setting of key.settings()) {
        const ops = setting.cartesianOperations();
        assert.equal(ops.length, setting.operations().length);
        const group = setting.cartesianGroup();
        assert.equal(group.operatorDeviation(), 0);
        const found = group.pointGroup();
        assert.equal(found.key(), key, String(setting));
        assert.equal(found.setting().key(), key);
        // The descriptions of the Cartesian operations name the kinds and orders of the setting's.
        const described = group.describeOperations().map((d) => [d.kind, d.n, d.hasTimeReversal]);
        const printed = setting.describeOperations().map((d) => [d.kind, d.n, d.hasTimeReversal]);
        assert.deepEqual(described, printed, String(setting));
        if (type === CrystalClass) {
          assert.deepEqual(
            [group.isCentrosymmetric(), group.isPolar(), group.isEnantiomorphic()],
            [key.isCentrosymmetric(), key.isPolar(), key.isEnantiomorphic()],
            String(setting),
          );
        }
        // A caller's list of the same operations is the same group.
        assert.equal(new CartesianGroup(ops).pointGroup().key(), key);
      }
    }
  }
});

test('the Cartesian generators of every setting are its Cartesian operations at the indices of its generators', () => {
  for (const type of [CrystalClass, MagneticPointGroup, PlanePointGroup, LinePointGroup]) {
    for (const key of type.ALL) {
      for (const setting of key.settings()) {
        const operations = setting.operations();
        const cartesian = setting.cartesianOperations();
        const generators = setting.cartesianGenerators();
        const expected = setting.generators().map((g) => cartesian[operations.findIndex((op) => op.equals(g))]);
        assert.deepEqual(
          generators.map((op) => [op.matrix(), op.timeReversal()]),
          expected.map((op) => [op.matrix(), op.timeReversal()]),
          String(setting),
        );
        // They generate the group of the Cartesian operations; none generate the group 1, of
        // which a group of a caller needs the identity.
        const generated = generators.length === 0 ? 1 : new CartesianGroup(generators).exactOperations().length;
        assert.equal(generated, cartesian.length, String(setting));
      }
    }
  }
  // P4/mmm: (2) −x,−y,z; (3) −y,x,z; (5) −x,y,−z; (9) −x,−y,−z, in the orthonormal frame the
  // matrices W themselves.
  assert.deepEqual(
    CrystalClass.of('4/mmm').standardSetting().cartesianGenerators().map((op) => op.matrix()),
    [
      [[-1, 0, 0], [0, -1, 0], [0, 0, 1]],
      [[0, -1, 0], [1, 0, 0], [0, 0, 1]],
      [[-1, 0, 0], [0, 1, 0], [0, 0, -1]],
      [[-1, 0, 0], [0, -1, 0], [0, 0, -1]],
    ],
  );
  // A grey group: the generators of its class, then time reversal 1′.
  const grey = MagneticPointGroup.of("4/mmm1'").standardSetting().cartesianGenerators();
  assert.deepEqual(grey.map((op) => op.timeReversal()), [false, false, false, false, true]);
  assert.deepEqual(grey[4].matrix(), [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
  throwsError(() => PlaneGroup.of('p2').standardSetting().cartesianGenerators(), TypeError, 'Setting.cartesianGenerators');
});

test('the groups of a caller in any orientation are identified, without a setting', () => {
  // A fourfold rotation and a reflection across the line at 30° from x generate 4mm.
  const c = Math.cos(Math.PI / 3);
  const s = Math.sin(Math.PI / 3);
  const plane = new CartesianGroup([new CartesianOp([[0, -1], [1, 0]]), new CartesianOp([[c, s], [s, -c]])]);
  assert.equal(plane.exactOperations().length, 8);
  const found = plane.pointGroup();
  assert.equal(found.key(), PlanePointGroup.of('4mm'));
  assert.equal(found.setting(), undefined);
  assert.equal(found.correspondence().length, 2);
  // The orientation R turns the standard setting onto the caller's frame: each operation of the
  // caller is R·C·Rᵀ of the operation C of the standard setting that the correspondence names, and
  // each operation of the group made exact is R·C·Rᵀ of one of them.
  const r = found.orientation();
  assert.ok(distance(product(r, transpose(r)), identity(2)) < 1e-12);
  assert.ok(Math.abs(r[0][0] * r[1][1] - r[0][1] * r[1][0] - 1) < 1e-12);
  const standard = PlanePointGroup.of('4mm').standardSetting().cartesianOperations();
  const turned = standard.map((c) => product(product(r, c.matrix()), transpose(r)));
  for (const [i, j] of found.correspondence().entries()) {
    assert.ok(distance(turned[j], plane.operations()[i].matrix()) < 1e-12, `operation ${i}`);
  }
  for (const op of plane.exactOperations()) {
    assert.ok(turned.some((m) => distance(m, op.matrix()) < 1e-12));
  }
  // The line: the reflection, m, in the one orientation of the line.
  const line = new CartesianGroup([new CartesianOp([[-1]])]).pointGroup();
  assert.equal(line.key(), LinePointGroup.of('m'));
  assert.ok(line.setting().isStandard());
  // 6/mmm written to six decimals: √3/2 carries an error, which the default tolerance takes.
  const hexagonal = new CartesianGroup(rounded(CrystalClass.of('6/mmm').standardSetting()));
  assert.ok(hexagonal.maxDeviation() > 0 && hexagonal.maxDeviation() < 1e-6);
  assert.ok(hexagonal.operatorDeviation() > 0);
  assert.equal(hexagonal.pointGroup().key(), CrystalClass.of('6/mmm'));
  throwsKind(() => hexagonal.siteSymmetry([0, 0, 1], { tolerance: 1e-9 }), 'ToleranceBelowDeviation');
  // A fivefold rotation generates a finite group that is no crystallographic point group.
  const t = (2 * Math.PI) / 5;
  const five = new CartesianGroup([new CartesianOp([[Math.cos(t), -Math.sin(t), 0], [Math.sin(t), Math.cos(t), 0], [0, 0, 1]])]);
  assert.equal(five.exactOperations().length, 5);
  assert.equal(five.pointGroup(), undefined);
  throwsKind(() => five.describeOperations(), 'NotCrystallographic');
});

test('a Cartesian operation is described as ITA names it', () => {
  // The threefold rotation 3+ about [111] of m-3m (ITA 2016 Table 3.2.3.2, p. 769: x,y,z → z,x,y).
  const three = new CartesianOp([[0, 0, 1], [1, 0, 0], [0, 1, 0]]);
  const d = three.describe();
  assert.deepEqual([d.kind, d.n, d.sense, d.hasTimeReversal], ['Rotation', 3, 'Plus', false]);
  assert.ok(distance([d.axis], [[1, 1, 1].map((x) => x / Math.sqrt(3))]) < 1e-15);
  assert.ok(Object.isFrozen(d) && Object.isFrozen(d.axis));
  const mirror = new CartesianOp([[1, 0], [0, -1]], { timeReversal: true }).describe();
  assert.deepEqual(mirror, { kind: 'Reflection', n: 2, axis: [0, 1], sense: undefined, hasTimeReversal: true });
  assert.deepEqual(new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, -1]]).describe().kind, 'Inversion');
  // A matrix off by 10⁻⁵ is described within a tolerance above it, and refused below.
  const off = new CartesianOp([[0, -1 + 1e-5], [1, 0]]);
  assert.equal(off.describe({ tolerance: 1e-4 }).n, 4);
  throwsKind(() => off.describe(), 'NotOrthogonal');
});

test('the time reversal of a Cartesian operation is its own', () => {
  const op = new CartesianOp([[-1]], { timeReversal: true });
  assert.equal(op.timeReversal(), true);
  assert.equal(op.hasTimeReversal(), true);
  assert.equal(new CartesianOp([[-1]], { timeReversal: false }).hasTimeReversal(), false);
  assert.equal(new CartesianOp([[-1]]).timeReversal(), undefined);
  assert.equal(new CartesianOp([[-1]]).equals(new CartesianOp([[-1]])), true);
  assert.equal(new CartesianOp([[-1]]).equals(op), false);
  assert.equal(new CartesianOp([[-1]]).equals(new CartesianOp([[-1, 0], [0, 1]])), false);
  // A magnetic group: closed with the time reversal of its operations.
  const group = new CartesianGroup([new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]], { timeReversal: true })]);
  assert.deepEqual(group.exactOperations().map((o) => o.timeReversal()), [false, true]);
  assert.deepEqual(group.describeOperations().map((d) => d.hasTimeReversal), [true]);
  // Time reversal does not move a direction: the twofold axis keeps both operations.
  assert.deepEqual(group.siteSymmetry([0, 0, 1]).operations, [0, 1]);
  // A group with time reversal in space is a magnetic point group: 2' = C2(C1), its axis along z
  // the setting 1 1 2' (ITC Vol. D Table 1.5.2.3, p. 111), and so is the site symmetry of its
  // axis. On the line and in the plane, of which the crate has no magnetic family, it is a
  // RangeError.
  const found = group.pointGroup();
  assert.equal(found?.key(), MagneticPointGroup.of("2'"));
  assert.equal(found?.setting()?.toString(), "1 1 2'");
  assert.equal(found?.key().schoenfliesSymbol(), 'C2(C1)');
  const axis = group.siteSymmetry([0, 0, 1]).pointGroup();
  assert.equal(axis?.key(), MagneticPointGroup.of("2'"));
  assert.ok(CartesianIdentified.fromJSON(MagneticPointGroup, JSON.parse(JSON.stringify(axis))).equals(axis));
  throwsError(() => new CartesianGroup([new CartesianOp([[-1]], { timeReversal: true })]).pointGroup(), RangeError, 'CartesianGroup.pointGroup');
  const plane = new CartesianGroup([new CartesianOp([[-1, 0], [0, -1]], { timeReversal: true })]);
  throwsError(() => plane.siteSymmetry([1, 0]).pointGroup(), RangeError, 'SiteSymmetry.pointGroup');
});

test('an orthogonal matrix is checked once, within the tolerance', () => {
  const turn = new OrthogonalMatrix([[0, -1, 0], [1, 0, 0], [0, 0, 1]]);
  assert.equal(turn.isProper(), true);
  assert.deepEqual(turn.matrix(), [[0, -1, 0], [1, 0, 0], [0, 0, 1]]);
  assert.ok(Object.isFrozen(turn) && !('free' in turn));
  assert.equal(new OrthogonalMatrix([[0, 1], [1, 0]]).isProper(), false);
  assert.equal(new OrthogonalMatrix([[-1]]).equals(new OrthogonalMatrix([[-1]])), true);
  assert.equal(new OrthogonalMatrix([[1]]).equals(new OrthogonalMatrix([[1, 0], [0, 1]])), false);
  const sixty = [[0.5, -0.866025, 0], [0.866025, 0.5, 0], [0, 0, 1]];
  assert.equal(new OrthogonalMatrix(sixty, { tolerance: 1e-5 }).isProper(), true);
  // Its entries are 4·10⁻⁷ from those of the rotation: within EPSILON, not within 10⁻⁸.
  assert.equal(new OrthogonalMatrix(sixty).isProper(), true);
  throwsKind(() => new OrthogonalMatrix(sixty, { tolerance: 1e-8 }), 'NotOrthogonal');
  throwsKind(() => new OrthogonalMatrix([[NaN]]), 'NotFinite', { operation: 'OrthogonalMatrix' });
  throwsKind(() => new OrthogonalMatrix([[1]], { tolerance: -1 }), 'InvalidTolerance');
  throwsError(() => new OrthogonalMatrix([[1, 0]]), RangeError, 'OrthogonalMatrix');
  throwsError(() => new OrthogonalMatrix([[1, 0], [0, 1], [0, 0], [0, 0]]), RangeError, 'OrthogonalMatrix');
  throwsError(() => new OrthogonalMatrix([['1']]), TypeError, 'OrthogonalMatrix');
  throwsError(() => new OrthogonalMatrix([[1]], { tolerance: '1' }), TypeError, 'OrthogonalMatrix');
  throwsError(() => turn.equals([[1]]), TypeError, 'OrthogonalMatrix.equals');
  const json = JSON.parse(JSON.stringify(new OrthogonalMatrix(sixty, { tolerance: 1e-5 })));
  assert.deepEqual(json, { matrix: sixty, tolerance: 1e-5 });
  assert.ok(OrthogonalMatrix.fromJSON(json).equals(new OrthogonalMatrix(sixty, { tolerance: 1e-5 })));
  throwsKind(() => OrthogonalMatrix.fromJSON({ matrix: sixty, tolerance: 1e-8 }), 'NotOrthogonal');
  throwsError(() => OrthogonalMatrix.fromJSON([]), TypeError, 'OrthogonalMatrix.fromJSON');
  throwsError(() => OrthogonalMatrix.fromJSON({ matrix: [[1, 0]] }), RangeError, 'OrthogonalMatrix.fromJSON');
});

test('the refusals of Cartesian operations and groups name the operation called', () => {
  throwsKind(() => new CartesianOp([[Infinity]]), 'NotFinite', { operation: 'CartesianOp' });
  throwsError(() => new CartesianOp([[1, 0]]), RangeError, 'CartesianOp');
  throwsError(() => new CartesianOp([]), RangeError, 'CartesianOp');
  throwsError(() => new CartesianOp([['1']]), TypeError, 'CartesianOp');
  throwsError(() => new CartesianOp([[1]], { timeReversal: 1 }), TypeError, 'CartesianOp');
  throwsError(() => new CartesianOp([[1]], 1), TypeError, 'CartesianOp');
  throwsError(() => new CartesianOp([[1]]).equals(SymOp.identity(1)), TypeError, 'CartesianOp.equals');
  throwsKind(() => new CartesianOp([[1, 0.1], [0, 1]]).describe(), 'NotOrthogonal');
  throwsKind(() => new CartesianOp([[1]]).describe({ tolerance: 0 }), 'InvalidTolerance');
  throwsError(() => new CartesianOp([[1]]).describe({ tolerance: '1' }), TypeError, 'CartesianOp.describe');
  // A rotation by 72° is no crystallographic operation.
  const t = (2 * Math.PI) / 5;
  throwsKind(() => new CartesianOp([[Math.cos(t), -Math.sin(t)], [Math.sin(t), Math.cos(t)]]).describe(), 'NotCrystallographic');

  throwsError(() => new CartesianGroup([]), RangeError, 'CartesianGroup');
  throwsError(() => new CartesianGroup([new CartesianOp([[1]]), new CartesianOp([[1, 0], [0, 1]])]), RangeError, 'CartesianGroup');
  throwsError(() => new CartesianGroup([new CartesianOp([[1]]), new CartesianOp([[-1]], { timeReversal: true })]), TypeError, 'CartesianGroup');
  throwsError(() => new CartesianGroup([[[1]]]), TypeError, 'CartesianGroup');
  throwsError(() => new CartesianGroup(new CartesianOp([[1]])), TypeError, 'CartesianGroup');
  throwsError(() => new CartesianGroup([new CartesianOp([[1]])], { tolerance: '1' }), TypeError, 'CartesianGroup');
  throwsKind(() => new CartesianGroup([new CartesianOp([[1]])], { tolerance: -1 }), 'InvalidTolerance');
  throwsKind(() => new CartesianGroup([new CartesianOp([[1, 0.1], [0, 1]])]), 'NotOrthogonal', { operation: 'CartesianGroup', index: 0, deviation: 0.1 });
  const s = (2 * Math.PI) / 7;
  throwsKind(() => new CartesianGroup([new CartesianOp([[Math.cos(s), -Math.sin(s)], [Math.sin(s), Math.cos(s)]])]), 'NotCrystallographicOrder');
  const group = CrystalClass.of('mmm').standardSetting().cartesianGroup();
  throwsKind(() => group.siteSymmetry([0, 0, 0]), 'ZeroVector', { operation: 'CartesianGroup.siteSymmetry' });
  throwsKind(() => group.orbit([NaN, 0, 1]), 'NotFinite', { operation: 'CartesianGroup.orbit' });
  throwsKind(() => group.orbit([0, 0, 1], { tolerance: 2 }), 'InvalidTolerance');
  throwsError(() => group.siteSymmetry([0, 1]), RangeError, 'CartesianGroup.siteSymmetry');
  throwsError(() => group.siteSymmetry([new Rational(1, 2), 0, 0]), TypeError, 'CartesianGroup.siteSymmetry');
  throwsError(() => group.orbit('001'), TypeError, 'CartesianGroup.orbit');
  throwsError(() => PlaneGroup.of('p2').standardSetting().cartesianGroup(), TypeError, 'Setting.cartesianGroup');
  throwsError(() => PlaneGroup.of('p2').standardSetting().cartesianOperations(), TypeError, 'Setting.cartesianOperations');
});

test('a group keeps the tolerance it was made within', () => {
  // The printed general position of 6/mmm written to three decimals: not orthogonal within the
  // default tolerance, a group within 10⁻³ whose operations made exact are those of the setting.
  const setting = CrystalClass.of('6/mmm').standardSetting();
  const threeDecimals = setting
    .cartesianOperations()
    .map((op) => new CartesianOp(op.matrix().map((row) => row.map((x) => Math.round(x * 1e3) / 1e3))));
  throwsKind(() => new CartesianGroup(threeDecimals), 'NotOrthogonal');
  const group = new CartesianGroup(threeDecimals, { tolerance: 1e-3 });
  assert.equal(group.tolerance(), 1e-3);
  assert.ok(group.exactOperations().every((o, i) => o.equals(setting.cartesianOperations()[i])));
  // Made again within it by its JSON form.
  const json = JSON.parse(JSON.stringify(group));
  assert.equal(json.tolerance, 1e-3);
  const back = CartesianGroup.fromJSON(json);
  assert.equal(back.tolerance(), 1e-3);
  assert.ok(back.operations().every((o, i) => o.equals(group.operations()[i])));
  assert.ok(back.exactOperations().every((o, i) => o.equals(group.exactOperations()[i])));
  // The default where none is given, in the constructor and in the JSON form, and for the group of
  // a setting, whose operations are exact.
  assert.equal(new CartesianGroup(setting.cartesianOperations()).tolerance(), EPSILON);
  assert.equal(CartesianGroup.fromJSON({ operations: json.operations.slice(0, 1) }).tolerance(), EPSILON);
  assert.equal(setting.cartesianGroup().tolerance(), EPSILON);
});

test('the JSON forms of the Cartesian values read back as the values', () => {
  const op = new CartesianOp([[0, -1], [1, 0]], { timeReversal: false });
  assert.deepEqual(JSON.parse(JSON.stringify(op)), { matrix: [[0, -1], [1, 0]], timeReversal: false });
  assert.ok(CartesianOp.fromJSON(JSON.parse(JSON.stringify(op))).equals(op));
  throwsError(() => CartesianOp.fromJSON('x'), TypeError, 'CartesianOp.fromJSON');
  throwsError(() => CartesianOp.fromJSON({ linear: [[1]] }), TypeError, 'CartesianOp.fromJSON');
  throwsError(() => CartesianOp.fromJSON({ matrix: [[1, 0]] }), RangeError, 'CartesianOp.fromJSON');

  // A group writes the operations it was made from and its tolerance, and is made again of them.
  const ops = rounded(CrystalClass.of('6/mmm').standardSetting());
  const group = new CartesianGroup(ops, { tolerance: 1e-5 });
  const json = JSON.parse(JSON.stringify(group));
  assert.equal(json.tolerance, 1e-5);
  const back = CartesianGroup.fromJSON(json);
  assert.ok(back.operations().every((o, i) => o.equals(ops[i])));
  assert.ok(back.exactOperations().every((o, i) => o.equals(group.exactOperations()[i])));
  assert.equal(back.maxDeviation(), group.maxDeviation());
  assert.equal(back.tolerance(), 1e-5);
  // The group of a setting writes its operations and the tolerance the crate holds for it.
  const setting = PlanePointGroup.of('3m').standardSetting().cartesianGroup();
  assert.equal(JSON.parse(JSON.stringify(setting)).tolerance, EPSILON);
  assert.equal(CartesianGroup.fromJSON(JSON.parse(JSON.stringify(setting))).pointGroup().key(), PlanePointGroup.of('3m'));
  throwsError(() => CartesianGroup.fromJSON({ operations: 1 }), TypeError, 'CartesianGroup.fromJSON');
  throwsError(() => CartesianGroup.fromJSON({ operations: [{ matrix: 1 }] }), TypeError, 'CartesianGroup.fromJSON');
  throwsError(() => CartesianGroup.fromJSON({ operations: [] }), RangeError, 'CartesianGroup.fromJSON');
  throwsKind(() => CartesianGroup.fromJSON({ operations: [{ matrix: [[2]] }] }), 'NotOrthogonal');

  // The point group identified, in the family of its key.
  const found = group.pointGroup();
  const identified = JSON.parse(JSON.stringify(found));
  assert.equal(identified.key, '6/mmm');
  assert.ok(CartesianIdentified.fromJSON(CrystalClass, identified).equals(found));
  const read = (change) => () => CartesianIdentified.fromJSON(CrystalClass, { ...identified, ...change });
  // The operations of a caller are any that generate the group.
  const reversed = [...identified.correspondence].reverse();
  for (const change of [{ correspondence: reversed }, { correspondence: [4, 6, 12] }, { orientation: identity(3) }, { setting: undefined }]) {
    assert.equal(read(change)().equals(found), false, JSON.stringify(change));
  }
  throwsError(() => CartesianIdentified.fromJSON(PlaneGroup, identified), TypeError, 'CartesianIdentified.fromJSON');
  throwsError(() => CartesianIdentified.fromJSON(Object, identified), TypeError, 'CartesianIdentified.fromJSON');
  throwsError(read({ orientation: identity(2) }), RangeError, 'CartesianIdentified.fromJSON');
  throwsError(read({ orientation: [[1, 0, 0], [0, 1, 0], [0, 0, Infinity]] }), RangeError, 'CartesianIdentified.fromJSON');
  throwsError(read({ orientation: 'R' }), TypeError, 'CartesianIdentified.fromJSON');
  throwsError(read({ correspondence: [24] }), RangeError, 'CartesianIdentified.fromJSON');
  throwsError(read({ correspondence: [] }), RangeError, 'CartesianIdentified.fromJSON');
  throwsError(read({ correspondence: [-1] }), RangeError, 'CartesianIdentified.fromJSON');
  throwsKind(read({ correspondence: [2 ** 53] }), 'Overflow', { operation: 'CartesianIdentified.fromJSON' });
  throwsError(read({ setting: '6mm' }), RangeError, 'CartesianIdentified.fromJSON');
  throwsKind(read({ key: '7' }), 'Parse');
  throwsError(read({ key: 6 }), TypeError, 'CartesianIdentified.fromJSON');
  throwsError(() => found.equals(CrystalClass.of('6/mmm').standardSetting().siteSymmetry(new Hkl(0, 0, 1)).pointGroup()), TypeError, 'CartesianIdentified.equals');

  // The site symmetry of a Cartesian direction reads back with its Cartesian operations.
  const site = CrystalClass.of('m-3m').standardSetting().cartesianGroup().siteSymmetry([1, 1, 0]);
  const siteJSON = JSON.parse(JSON.stringify(site));
  const siteBack = SiteSymmetry.fromJSON(siteJSON);
  assert.ok(siteBack.equals(site));
  assert.ok(siteBack.group.every((o) => o instanceof CartesianOp));
  assert.equal(siteBack.pointGroup().key(), CrystalClass.of('mm2'));
  const exactSite = CrystalClass.of('m-3m').standardSetting().siteSymmetry(new Hkl(1, 1, 0));
  assert.equal(site.equals(exactSite), false);
  const readSite = (change) => () => SiteSymmetry.fromJSON({ ...siteJSON, ...change });
  throwsError(readSite({ group: [siteJSON.group[0], { linear: identity(3) }, ...siteJSON.group.slice(2)] }), TypeError, 'SiteSymmetry.fromJSON');
  throwsError(readSite({ site: { indices: [1, 1, 0] }, siteType: 'Uvw' }), RangeError, 'SiteSymmetry.fromJSON');
  throwsError(readSite({ site: [{ numerator: 1, denominator: 1 }, { numerator: 1, denominator: 1 }, { numerator: 0, denominator: 1 }] }), RangeError, 'SiteSymmetry.fromJSON');
  throwsError(readSite({ translations: [[1, 0, 0], ...siteJSON.translations.slice(1)] }), RangeError, 'SiteSymmetry.fromJSON');
  throwsError(readSite({ group: siteJSON.group.map(() => ({ matrix: [[1, 0], [0, 1]] })) }), RangeError, 'SiteSymmetry.fromJSON');
  throwsError(readSite({ group: [{ matrix: identity(3), timeReversal: false }, ...siteJSON.group.slice(1)] }), TypeError, 'SiteSymmetry.fromJSON');
  // A Cartesian direction is no zero vector, as a lattice direction or a face is not.
  assert.throws(readSite({ site: [0, 0, 0] }), new RangeError('SiteSymmetry.fromJSON: site is the zero vector, which is no direction'));
  assert.throws(
    () => SiteSymmetry.fromJSON({ ...JSON.parse(JSON.stringify(exactSite)), site: { indices: [0, 0, 0] } }),
    new RangeError('SiteSymmetry.fromJSON: site is the zero vector, which is no direction'),
  );
  // Cartesian operations that are no group are refused when the point group is asked.
  const notAGroup = SiteSymmetry.fromJSON({ ...siteJSON, group: [{ matrix: [[2, 0, 0], [0, 1, 0], [0, 0, 1]] }, ...siteJSON.group.slice(1)] });
  throwsKind(() => notAGroup.pointGroup(), 'NotOrthogonal');
});

test('a caller group of the operations of a plane or line group is that group, its positions printed', () => {
  for (const [type, printed, pointType] of [
    [PlaneGroup, groups(PLANE_GROUPS), PlanePointGroup],
    [LineGroup, groups(LINE_GROUPS), LinePointGroup],
  ]) {
    for (const g of printed) {
      const key = type.of(g.symbol);
      const setting = key.standardSetting();
      const ops = setting.operations();
      const group = new AffineGroup(ops);
      assert.ok(Object.isFrozen(group) && !('free' in group));
      assert.equal(group.isComplete(), true, g.symbol);
      assert.ok(group.operations().every((op, i) => op.equals(ops[i])));
      assert.ok(group.reducedOperations().every((op, i) => op.equals(ops[i])));
      assert.equal(group.pointGroup().key(), pointType.of(g.pointGroup), g.symbol);
      const found = group.spaceGroup();
      assert.ok(found instanceof AffineIdentified);
      assert.equal(found.key(), key, g.symbol);
      assert.ok(found.setting().equals(setting), g.symbol);
      assert.deepEqual(found.correspondence(), [...ops.keys()], g.symbol);
      // The generators ITA selects generate the group; those of p1 are none, the identity.
      const generators = setting.generators();
      const generated = new AffineGroup(generators.length === 0 ? [ops[0]] : generators);
      assert.equal(generated.reducedOperations().length, ops.length, g.symbol);
      assert.equal(generated.spaceGroup().key(), key, g.symbol);
      if (!setting.operations().some((op) => op.linearPart().every((row, i) => row.every((x, j) => x === (i === j ? 1 : 0))) && op.translationPart().some((x) => !x.isZero()))) {
        // The operations of a group without centring are described as print lists them.
        assert.deepEqual(group.describeOperations().map((d) => d.kind), g.operations.map((o) => kindOf(o.symbol)), g.symbol);
      }
      for (const position of g.positions) {
        const [first] = position.coordinates;
        if (/[xyz]/.test(first)) continue;
        const site = group.siteSymmetry(point(first));
        const label = `${g.symbol} ${position.letter}`;
        assert.equal(site.multiplicity, position.multiplicity, label);
        assert.equal(site.pointGroup().key(), pointType.of(siteSymmetryGroup(position.site)), label);
        for (const op of site.group) assert.equal(written(op.point(site.site)), first, label);
        assert.equal(group.orbit(point(first)).length, position.multiplicity, label);
        assert.deepEqual(site, setting.siteSymmetry(point(first)), label);
      }
    }
  }
});

test('a group in another origin or basis is identified with its change', () => {
  // p2mg with its origin moved to 3/4,0: the least origin is 1/4,0, as the translation (1/2, 0)
  // maps p2mg onto itself.
  const zero = Rational.ZERO;
  const shift = new CoordinateChange([[Rational.ONE, zero], [zero, Rational.ONE]], [new Rational(3, 4), zero]);
  const moved = PlaneGroup.of('p2mg').standardSetting().operations().map((op) => op.transformed(shift));
  const found = new AffineGroup(moved).spaceGroup();
  assert.equal(found.key(), PlaneGroup.of('p2mg'));
  assert.equal(found.setting(), undefined);
  assert.deepEqual(found.changeFromStandard().originShift().map(String), ['1/4', '0']);
  // m-3m in the primitive basis of the lattice F (ITA 2016 Table 1.5.1.1, row 8, F → P, p. 77):
  // the change of the standard setting has det P = 1/4, four lattice points in the cubic cell.
  const half = new Rational(1, 2);
  const primitive = CoordinateChange.fromLinear([[zero, half, half], [half, zero, half], [half, half, zero]]);
  const ops = CrystalClass.of('m-3m')
    .standardSetting()
    .operations()
    .map((op) => new SymOp(op.transformed(primitive).linearPart(), [zero, zero, zero]));
  const space = new AffineGroup(ops);
  const point = space.pointGroup();
  assert.equal(point.key(), CrystalClass.of('m-3m'));
  assert.equal(point.setting(), undefined);
  const p = point.changeFromStandard().linearPart().map((row) => row.map((x) => x.toNumber()));
  const det = p[0][0] * (p[1][1] * p[2][2] - p[1][2] * p[2][1]) - p[0][1] * (p[1][0] * p[2][2] - p[1][2] * p[2][0]) + p[0][2] * (p[1][0] * p[2][1] - p[1][1] * p[2][0]);
  assert.equal(Math.abs(det), 0.25);
  throwsError(() => space.spaceGroup(), RangeError, 'AffineGroup.spaceGroup');
  assert.throws(
    () => space.spaceGroup(),
    new RangeError('AffineGroup.spaceGroup: the crate has this for groups of dimension 1 and 2 only, not of dimension 3'),
  );
  // A list that is not the whole group is closed: the glide reflection x+1/2,-y of pg.
  const pg = new AffineGroup([new SymOp([[1, 0], [0, -1]], [half, zero])]);
  assert.equal(pg.isComplete(), false);
  assert.deepEqual(pg.reducedOperations().map(String), ['x,y', 'x+1/2,-y']);
  assert.equal(pg.spaceGroup().key(), PlaneGroup.of('pg'));
  assert.deepEqual(pg.describeOperations().map((d) => d.kind), ['Identity', 'GlideReflection']);
  // A point in floating point is set onto its element within the tolerance.
  const pm = new AffineGroup(PlaneGroup.of('pm').standardSetting().operations());
  assert.deepEqual(pm.siteSymmetry([1e-9, 0.3]).site, [0, 0.3]);
  assert.equal(pm.siteSymmetry([1e-9, 0.3], { tolerance: 1e-12 }).isGeneral, true);
  assert.deepEqual(pm.orbit([1e-9, 0.3]).map((e) => e.image), [[0, 0.3]]);
});

test('the refusals of a group with translations name the operation called', () => {
  const zero = Rational.ZERO;
  throwsError(() => new AffineGroup([]), RangeError, 'AffineGroup');
  throwsError(() => new AffineGroup([SymOp.identity(1, { affine: true }), SymOp.identity(2, { affine: true })]), RangeError, 'AffineGroup');
  throwsError(() => new AffineGroup([SymOp.identity(2)]), TypeError, 'AffineGroup');
  throwsError(() => new AffineGroup([SymOp.identity(2, { affine: true, magnetic: true })]), TypeError, 'AffineGroup');
  throwsError(() => new AffineGroup([new CartesianOp([[1]])]), TypeError, 'AffineGroup');
  throwsError(() => new AffineGroup('p2'), TypeError, 'AffineGroup');
  // A shear generates an infinite group, a translation of a large denominator too many.
  throwsKind(() => new AffineGroup([new SymOp([[1, 1], [0, 1]], [zero, zero])]), 'OrderExceeded');
  throwsKind(() => new AffineGroup([new SymOp([[1]], [new Rational(1, 1000)])]), 'OrderExceeded');
  const group = new AffineGroup(PlaneGroup.of('p4mm').standardSetting().operations());
  throwsError(() => group.siteSymmetry([new Rational(1, 2), zero], { tolerance: 1e-3 }), TypeError, 'AffineGroup.siteSymmetry');
  throwsError(() => group.siteSymmetry([new Rational(1, 2), 0]), TypeError, 'AffineGroup.siteSymmetry');
  throwsError(() => group.siteSymmetry([0.5]), RangeError, 'AffineGroup.siteSymmetry');
  throwsError(() => group.orbit(new Uvw(1, 0)), TypeError, 'AffineGroup.orbit');
  throwsKind(() => group.siteSymmetry([NaN, 0]), 'NotFinite', { operation: 'AffineGroup.siteSymmetry' });
  throwsKind(() => group.orbit([0.5, 0], { tolerance: -1 }), 'InvalidTolerance');
  throwsError(() => group.equals(PlaneGroup.of('p4mm').standardSetting()), TypeError, 'AffineGroup.equals');
  // An integer beyond ±(2⁵³ − 1) in a JSON form is an overflow of the reader.
  throwsKind(() => AffineGroup.fromJSON({ operations: [{ linear: [[2 ** 53]], translation: [{ numerator: 0, denominator: 1 }] }] }), 'Overflow', { operation: 'AffineGroup.fromJSON' });
  throwsError(() => AffineGroup.fromJSON({ operations: 'x' }), TypeError, 'AffineGroup.fromJSON');
  throwsError(() => AffineGroup.fromJSON(null), TypeError, 'AffineGroup.fromJSON');
  throwsError(() => CrystalClass.of('mmm').standardSetting().pointGroupMap(), TypeError, 'Setting.pointGroupMap');
});

test('the JSON forms of a group with translations and its identification read back', () => {
  const group = new AffineGroup(PlaneGroup.of('c2mm').standardSetting().generators());
  const json = JSON.parse(JSON.stringify(group));
  assert.equal(json.operations.length, 3);
  const back = AffineGroup.fromJSON(json);
  assert.ok(back.equals(group));
  assert.equal(back.equals(new AffineGroup(PlaneGroup.of('c2mm').standardSetting().operations())), false);
  assert.equal(new AffineGroup([SymOp.identity(1, { affine: true })]).equals(new AffineGroup([SymOp.identity(2, { affine: true })])), false);
  const found = group.spaceGroup();
  const identified = JSON.parse(JSON.stringify(found));
  assert.ok(AffineIdentified.fromJSON(PlaneGroup, identified).equals(found));
  const read = (change) => () => AffineIdentified.fromJSON(PlaneGroup, { ...identified, ...change });
  assert.equal(read({ correspondence: [...identified.correspondence].reverse() })().equals(found), false);
  throwsError(() => AffineIdentified.fromJSON(CrystalClass, identified), TypeError, 'AffineIdentified.fromJSON');
  throwsError(read({ changeFromStandard: JSON.parse(JSON.stringify(CoordinateChange.identity(1))) }), RangeError, 'AffineIdentified.fromJSON');
  throwsError(read({ correspondence: [8] }), RangeError, 'AffineIdentified.fromJSON');
  throwsError(read({ correspondence: [] }), RangeError, 'AffineIdentified.fromJSON');
  throwsError(read({ setting: 'p 2 m m' }), RangeError, 'AffineIdentified.fromJSON');
  throwsKind(read({ correspondence: [2 ** 53] }), 'Overflow', { operation: 'AffineIdentified.fromJSON' });
  throwsKind(read({ changeFromStandard: { linear: [[{ numerator: 2 ** 53, denominator: 1 }, { numerator: 0, denominator: 1 }], [{ numerator: 0, denominator: 1 }, { numerator: 1, denominator: 1 }]], shift: identified.changeFromStandard.shift } }), 'Overflow', { operation: 'AffineIdentified.fromJSON' });
  throwsError(() => found.equals(group.pointGroup()), TypeError, 'AffineIdentified.equals');
});

test('the map of a group onto its point group answers the questions of directions', () => {
  for (const type of [PlaneGroup, FriezeGroup, LineGroup]) {
    for (const key of type.ALL) {
      const setting = key.standardSetting();
      const map = setting.pointGroupMap();
      assert.ok(map instanceof PointGroupMap && Object.isFrozen(map) && !('free' in map));
      const caller = new AffineGroup(setting.operations()).pointGroupMap();
      assert.ok(map.equals(caller), String(key));
      // The operations of the map are those of the setting of the point group, in their order.
      const point = setting.pointGroup();
      assert.ok(map.operations().every((op, i) => op.equals(point.operations()[i])), String(key));
      const correspondence = map.correspondence();
      assert.equal(correspondence.length, setting.operations().length);
      for (const i of map.operations().keys()) {
        assert.deepEqual(map.coset(i), [...correspondence.keys()].filter((g) => correspondence[g] === i));
      }
      assert.deepEqual(map.coset(map.operations().length), []);
      const n = setting.operations()[0].linearPart().length;
      for (const direction of [new Uvw(...Array(n).fill(1)), new Hkl(1, ...Array(n - 1).fill(0))]) {
        assert.ok(map.siteSymmetry(direction).equals(point.siteSymmetry(direction)), `${key} ${direction}`);
        assert.deepEqual(map.orbit(direction), point.orbit(direction), `${key} ${direction}`);
      }
      // The JSON form writes the group whose map it is, and reads back as the map.
      assert.ok(PointGroupMap.fromJSON(JSON.parse(JSON.stringify(map))).equals(map), String(key));
      assert.ok(PointGroupMap.fromJSON(JSON.parse(JSON.stringify(caller))).equals(caller), String(key));
    }
  }
  const map = PlaneGroup.of('p4mm').standardSetting().pointGroupMap();
  assert.equal(map.equals(LineGroup.of('pm').standardSetting().pointGroupMap()), false);
  // The edge (10) of p4mm: on the mirror line, two operations of eight.
  const edge = map.siteSymmetry(new Hkl(1, 0));
  assert.deepEqual([edge.operations.length, edge.multiplicity], [2, 4]);
  throwsKind(() => map.siteSymmetry(new Uvw(0, 0)), 'ZeroVector', { operation: 'PointGroupMap.siteSymmetry' });
  throwsError(() => map.orbit(new Hkl(1, 0, 0)), RangeError, 'PointGroupMap.orbit');
  throwsError(() => map.orbit([1, 0]), TypeError, 'PointGroupMap.orbit');
  throwsError(() => map.coset(-1), RangeError, 'PointGroupMap.coset');
  throwsError(() => map.coset(0.5), TypeError, 'PointGroupMap.coset');
  throwsKind(() => map.coset(2 ** 53), 'Overflow', { operation: 'PointGroupMap.coset' });
  throwsError(() => map.equals(map.operations()), TypeError, 'PointGroupMap.equals');
  throwsError(() => PointGroupMap.fromJSON({ group: 1 }), TypeError, 'PointGroupMap.fromJSON');
  throwsError(() => PointGroupMap.fromJSON({ group: [] }), RangeError, 'PointGroupMap.fromJSON');
  throwsError(() => PointGroupMap.fromJSON({ group: [{ linear: [[1]] }] }), TypeError, 'PointGroupMap.fromJSON');
});
