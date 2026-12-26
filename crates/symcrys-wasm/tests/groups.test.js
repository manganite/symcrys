// The groups with translations (`crates/MAPPING.md`, the modules `plane_groups`, `frieze_groups`
// and `line_groups`, "Keys and settings", "Descriptions of operations"): their keys and settings,
// operations, generators, point groups and the descriptions of their operations, against the
// tables of ITA 2016 Chapter 2.2 (pp. 176–192), ITC Vol. E Part 2 (pp. 32–38) and Litvin 2007
// (Table 3-1D) that `print.js` holds; the JSON forms, equality and the refusals.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  AffineOperationDescription,
  CrystalClass,
  FriezeGroup,
  LineGroup,
  LinePointGroup,
  PlaneGroup,
  PlanePointGroup,
  Rational,
  Setting,
  SymcrysError,
  SymOp,
  Uvw,
} from 'symcrys';
import { CENTRED_SETS, FRIEZE_GROUPS, LINE_GROUPS, PLANE_GROUPS, groups, kindOf, operationsOf } from './print.js';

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

// The full symbols of the plane groups that differ from the short ones (ITA 2016, pp. 178–180).
const FULL = { pm: 'p1m1', pg: 'p1g1', cm: 'c1m1' };

const FAMILIES = [
  [PlaneGroup, groups(PLANE_GROUPS), PlanePointGroup],
  [FriezeGroup, groups(FRIEZE_GROUPS), PlanePointGroup],
  [LineGroup, groups(LINE_GROUPS), LinePointGroup],
];

test('the keys are the groups of print, in the order of their numbers', () => {
  for (const [type, printed] of FAMILIES) {
    assert.deepEqual(type.ALL.map(String), printed.map((g) => g.symbol), type.name);
    for (const [i, g] of printed.entries()) {
      const key = type.of(g.symbol);
      assert.equal(key, type.ALL[i]);
      assert.equal(key.number(), g.number);
      assert.equal(key.ordinal(), i);
      // Litvin prints no Patterson symmetry: that of the line groups is pm, the symmorphic group
      // of the Laue class m (ITA 2016 § 2.1.3.5, p. 152).
      const patterson = type === LineGroup ? 'pm' : g.patterson;
      assert.equal(key.pattersonSymmetry(), type.of(patterson), g.symbol);
      if (type !== LineGroup) assert.equal(key.crystalSystem(), g.system, g.symbol);
      assert.ok(Object.isFrozen(key));
    }
  }
});

test('the Patterson symmetry of p1 of the frieze is p211, which Vol. E prints as p2 in the headline', () => {
  // ITC Vol. E Table 1.2.5.1(c) (p. 8): the oblique Laue class 2 has the Patterson symmetry p211.
  assert.equal(FriezeGroup.of('p1').pattersonSymmetry().toString(), 'p211');
});

test('the plane groups have the Bravais lattices and centrings of ITA', () => {
  const lattices = PlaneGroup.ALL.map((k) => k.bravaisLattice());
  assert.deepEqual(lattices, ['Mp', 'Mp', 'Op', 'Op', 'Oc', 'Op', 'Op', 'Op', 'Oc', 'Tp', 'Tp', 'Tp', 'Hp', 'Hp', 'Hp', 'Hp', 'Hp']);
  for (const k of PlaneGroup.ALL) {
    const centred = ['cm', 'c2mm'].includes(String(k));
    assert.deepEqual(
      k.centringTranslations().map((t) => t.map(String)),
      centred ? [['1/2', '1/2']] : [],
    );
    assert.ok(Object.isFrozen(k.centringTranslations()));
  }
});

test('a key is read from its symbols as the crate reads them, in its family only', () => {
  // Names in common use (the short symbols of 1952, p2 of the frieze group) and full symbols.
  assert.equal(PlaneGroup.of('pmg'), PlaneGroup.of('p2mg'));
  assert.equal(PlaneGroup.of('p 1 m 1'), PlaneGroup.of('pm'));
  assert.equal(FriezeGroup.of('p 2 m g'), FriezeGroup.of('p2mg'));
  assert.equal(FriezeGroup.of('p2'), FriezeGroup.of('p211'));
  // The rod and frieze groups share p1, p211, p11m; the families tell them apart.
  assert.notEqual(FriezeGroup.of('p1'), PlaneGroup.of('p1'));
  assert.notEqual(LineGroup.of('p1'), FriezeGroup.of('p1'));
  throwsKind(() => PlaneGroup.of('p211'), 'Parse');
  throwsKind(() => LineGroup.of('p2'), 'Parse');
  throwsKind(() => FriezeGroup.of('p4'), 'Parse');
  throwsError(() => PlaneGroup.of(17), TypeError, 'PlaneGroup.of: the symbol must be a string, not number');
  throwsError(() => new PlaneGroup(), TypeError);
});

test('keys compare by ===, by the crate order, and read back from their JSON form', () => {
  assert.equal(PlaneGroup.compare(PlaneGroup.of('p1'), PlaneGroup.of('p6mm')), -1);
  assert.equal(FriezeGroup.compare(FriezeGroup.of('p2mg'), FriezeGroup.of('p2mg')), 0);
  assert.equal(LineGroup.compare(LineGroup.of('pm'), LineGroup.of('p1')), 1);
  throwsError(() => PlaneGroup.compare(PlaneGroup.of('p1'), FriezeGroup.of('p1')), TypeError);
  throwsError(() => FriezeGroup.of('p1').equals(LineGroup.of('p1')), TypeError);
  for (const type of [PlaneGroup, FriezeGroup, LineGroup]) {
    for (const k of type.ALL) {
      assert.equal(type.fromJSON(JSON.parse(JSON.stringify(k))), k);
      assert.ok(k.equals(k));
    }
  }
  throwsError(() => PlaneGroup.fromJSON(3), TypeError);
});

test('every setting has the symbols of the headline and reads back from its text', () => {
  for (const [type, printed] of FAMILIES) {
    for (const g of printed) {
      const key = type.of(g.symbol);
      const settings = key.settings();
      assert.equal(settings.length, 1);
      const [s] = settings;
      assert.ok(s.isStandard() && s.equals(key.standardSetting()) && s.equals(key.setting(1)));
      assert.equal(s.symbol(), g.symbol);
      assert.equal(s.fullSymbol().replaceAll(' ', ''), (type === PlaneGroup && FULL[g.symbol]) || g.symbol, g.symbol);
      assert.ok(Setting.parse(type, String(s)).equals(s));
      assert.ok(Setting.fromJSON(type, JSON.parse(JSON.stringify(s))).equals(s));
      assert.ok(key.settingWith({ symbol: g.symbol }).equals(s));
      assert.ok(key.settingWith().equals(s));
    }
  }
  throwsKind(() => PlaneGroup.of('p2').setting(2), 'UnknownSetting', { operation: 'PlaneGroup.setting', number: 2, count: 1 });
  throwsError(() => PlaneGroup.of('p2').settingWith({ axes: 'Hexagonal' }), TypeError);
  throwsKind(() => FriezeGroup.of('p2mm').settingWith({ symbol: 'p2mg' }), 'Parse');
  assert.equal(Setting.parse(PlaneGroup, 'p 2 m g').equals(Setting.parse(FriezeGroup, 'p 2 m g')), false);
});

test('the operations are the general positions of print, the generators those it selects', () => {
  for (const [type, printed] of FAMILIES) {
    for (const g of printed) {
      const s = type.of(g.symbol).standardSetting();
      const ops = s.operations();
      const general = g.positions[0];
      // The general position, with the operations of the centring for a centred group.
      assert.deepEqual(ops.slice(0, general.coordinates.length).map(String), general.coordinates, g.symbol);
      for (const op of ops) {
        assert.equal(op.translationPart().length, op.linearPart().length);
        assert.ok(op.translationPart().every((t) => t.toNumber() >= 0 && t.toNumber() < 1));
      }
      const expected = g.generators.map((k) =>
        k.startsWith('t(') ? `x+${k.slice(2, -1).replace(',', ',y+')}` : String(ops[Number(k.slice(1, -1)) - 1]),
      );
      assert.deepEqual(s.generators().map(String), expected, g.symbol);
    }
  }
  // c2mm with the (1/2,1/2)+ set (ITA 2016, p. 184).
  assert.equal(PlaneGroup.of('c2mm').standardSetting().operations().length, 8);
  assert.equal(String(PlaneGroup.of('c2mm').standardSetting().operations()[4]), 'x+1/2,y+1/2');
});

test('the descriptions of the operations are the symmetry operations of print', () => {
  for (const [type, printed] of FAMILIES) {
    for (const g of printed) {
      const s = type.of(g.symbol).standardSetting();
      const described = s.describeOperations();
      const ops = [...g.operations, ...(CENTRED_SETS[g.symbol] ? operationsOf(CENTRED_SETS[g.symbol]) : [])];
      assert.equal(described.length, ops.length, g.symbol);
      for (const [i, { symbol, location }] of ops.entries()) {
        const d = described[i];
        assert.ok(d instanceof AffineOperationDescription);
        assert.equal(d.kind, kindOf(symbol), `${g.symbol} (${i + 1}) ${symbol}`);
        assert.equal(d.location?.toString(), location, `${g.symbol} (${i + 1}) ${symbol}`);
        // The rotations of the plane by their n and sense, 4+ and 6-, as the linear part writes them.
        if (/^[2346][+-]?$/.test(symbol)) assert.equal(String(d.linear), symbol);
        // A glide g(1/2,1/2) prints its glide vector.
        const glide = /^g\((.*)\)$/.exec(symbol);
        if (glide !== null) assert.equal(d.intrinsicTranslation.map(String).join(','), glide[1]);
        if (d.kind === 'Translation') assert.equal(`t(${d.translation.map(String).join(',')})`, symbol);
        // The symbol is the printed one, but for the glide by a/2 of a frieze group, `g` in print.
        const written = symbol === 'g' ? 'a' : symbol;
        assert.equal(d.symbol(), location === undefined ? written : `${written} ${location}`, `${g.symbol} (${i + 1})`);
        // Each description is that of the operation itself, without the setting.
        assert.ok(s.operations()[i].describe().location?.equals(d.location) ?? d.location === undefined);
      }
    }
  }
});

test('the glide vectors and the line directions are those of the operations', () => {
  const [, , m, g] = FriezeGroup.of('p2mg').standardSetting().describeOperations();
  assert.equal(m.intrinsicTranslation, undefined);
  assert.deepEqual(g.intrinsicTranslation.map(String), ['1/2', '0']);
  assert.equal(String(m.lineDirection()), '[01]');
  assert.equal(String(g.lineDirection()), '[10]');
  // The rotation and the identity have no line.
  const [one, two] = PlaneGroup.of('p2').standardSetting().describeOperations();
  assert.equal(one.lineDirection(), undefined);
  assert.equal(two.lineDirection(), undefined);
  // A rotoinversion of space and its inversion point, -4 with the translation 1/2 along c.
  const half = new Rational(1, 2);
  const d = new SymOp([[0, 1, 0], [-1, 0, 0], [0, 0, -1]], [Rational.ZERO, Rational.ZERO, half]).describe();
  assert.equal(d.kind, 'Rotoinversion');
  // An operation of space has no symbol yet.
  throwsError(() => d.symbol(), RangeError, 'AffineOperationDescription.symbol: symcrys has this for operations of dimension 1 and 2 only, not of dimension 3');
  assert.deepEqual(d.inversionPoint.map(String), ['0', '0', '1/4']);
  assert.equal(String(d.location), '0,0,z');
  // A screw rotation 2₁ along c: its intrinsic translation (ITA 2016 § 1.2.2.4).
  const screw = SymOp.parse('-x,-y,z+1/2', { affine: true });
  const s = new SymOp(screw.linearPart(), screw.translationPart()).describe();
  assert.equal(s.kind, 'ScrewRotation');
  assert.deepEqual(s.intrinsicTranslation.map(String), ['0', '0', '1/2']);
});

test('a description compares field by field and reads back from its JSON form', () => {
  for (const type of [PlaneGroup, FriezeGroup, LineGroup]) {
    for (const k of type.ALL) {
      for (const d of k.standardSetting().describeOperations()) {
        const back = AffineOperationDescription.fromJSON(JSON.parse(JSON.stringify(d)));
        assert.ok(back.equals(d) && d.equals(back), String(k));
        assert.ok(Object.isFrozen(d));
      }
    }
  }
  const [, two, m, glide] = PlaneGroup.of('p2mg').standardSetting().describeOperations();
  const json = JSON.parse(JSON.stringify(glide));
  // Each field differs alone: the location, the glide vector, the linear part.
  const changes = [
    { location: JSON.parse(JSON.stringify(m.location)) },
    { intrinsicTranslation: [{ numerator: 0, denominator: 1 }, { numerator: 1, denominator: 2 }] },
    { linear: JSON.parse(JSON.stringify({ ...json.linear, axis: { indices: [1, 0] } })) },
  ];
  for (const change of changes) {
    assert.equal(AffineOperationDescription.fromJSON({ ...json, ...change }).equals(glide), false, JSON.stringify(change));
  }
  assert.equal(two.equals(m), false);
  // A description of another dimension is never equal.
  const line = LineGroup.of('pm').standardSetting().describeOperations()[1];
  const plane = PlaneGroup.of('pm').standardSetting().describeOperations()[1];
  assert.equal(line.equals(plane), false);
  throwsError(() => glide.equals(json), TypeError);
});

test('a JSON form of parts the crate never gives together is refused', () => {
  const [, two, m, glide] = PlaneGroup.of('p2mg').standardSetting().describeOperations();
  const json = (d) => JSON.parse(JSON.stringify(d));
  const read = (value) => () => AffineOperationDescription.fromJSON(value);
  // A rotation with a glide vector, a reflection without a location, a glide without its vector.
  throwsError(read({ ...json(two), intrinsicTranslation: json(glide).intrinsicTranslation }), RangeError);
  throwsError(read({ ...json(m), location: undefined }), RangeError);
  throwsError(read({ ...json(glide), intrinsicTranslation: undefined }), RangeError);
  throwsError(read({ ...json(m), inversionPoint: [{ numerator: 0, denominator: 1 }, { numerator: 0, denominator: 1 }] }), RangeError);
  throwsError(read({ ...json(two), translation: [{ numerator: 1, denominator: 2 }, { numerator: 0, denominator: 1 }] }), RangeError);
  // Parts of different dimensions.
  throwsError(read({ ...json(glide), intrinsicTranslation: [{ numerator: 1, denominator: 2 }] }), RangeError);
  throwsError(read({ ...json(m), location: { linear: [[0]], constant: [{ numerator: 1, denominator: 4 }] } }), RangeError);
  throwsError(read({ ...json(m), kind: 'Mirror' }), TypeError);
  throwsError(read('m 1/4,y'), TypeError);
  // An error of the reader of a field names the outer reader.
  throwsError(read({ ...json(m), linear: { ...json(m).linear, kind: 'Glide' } }), TypeError);
  assert.throws(read({ ...json(m), linear: { ...json(m).linear, kind: 'Glide' } }), /^TypeError: AffineOperationDescription\.fromJSON: /);
});

test('describe is asked of an affine operation without time reversal', () => {
  throwsError(() => SymOp.parse('-x,y').describe(), TypeError, 'SymOp.describe: is asked of an affine operation without time reversal; this one is a point operation');
  throwsError(
    () => SymOp.parse('-x,y [u,-v]', { affine: true, magnetic: true }).describe(),
    TypeError,
    'SymOp.describe: is asked of an affine operation without time reversal; this one has a time reversal',
  );
  // A part of the description that does not fit: the location x = w/2 of a reflection whose
  // translation is (2⁵³ − 1)/(2⁵³ − 2), of a denominator beyond 2⁵³ − 1.
  const w = new Rational(2 ** 53 - 1, 2 ** 53 - 2);
  throwsKind(() => new SymOp([[-1, 0], [0, 1]], [w, Rational.ZERO]).describe(), 'Overflow', { operation: 'SymOp.describe' });
  // A matrix of no crystallographic point group.
  throwsKind(() => new SymOp([[1, 1], [0, 1]], [Rational.ZERO, Rational.ZERO]).describe(), 'InvalidInput');
  assert.throws(() => new SymOp([[1, 1], [0, 1]], [Rational.ZERO, Rational.ZERO]).describe(), (e) => e.data.operation === 'SymOp.describe');
});

test('the point group of a group with translations is the setting of its linear parts', () => {
  for (const [type, printed, pointType] of FAMILIES) {
    for (const g of printed) {
      const s = type.of(g.symbol).standardSetting();
      const p = s.pointGroup();
      assert.equal(p.key(), pointType.of(g.pointGroup), g.symbol);
      assert.deepEqual(p.operations().map((op) => op.linearPart()), s.operations().slice(0, p.operations().length).map((op) => op.linearPart()));
    }
  }
  // The settings of the point groups of the frieze groups (ITC Vol. E Table 1.2.1.3, p. 6).
  assert.equal(FriezeGroup.of('p1m1').standardSetting().pointGroup().symbol(), 'm');
  assert.equal(FriezeGroup.of('p11m').standardSetting().pointGroup().symbol(), '11m');
  assert.equal(PlaneGroup.of('p31m').standardSetting().pointGroup().symbol(), '31m');
  assert.equal(PlaneGroup.of('p3m1').standardSetting().pointGroup().symbol(), '3m1');
});

test('a method of the point groups is refused for a group with translations, and conversely', () => {
  const p2mm = PlaneGroup.of('p2mm').standardSetting();
  const operation = (name) => `Setting.${name}: is asked of the settings of a point group; this is a setting of the family PlaneGroup`;
  for (const name of ['latticeBasis', 'cellRestrictions', 'symbolPositions']) {
    throwsError(() => p2mm[name](), TypeError, operation(name));
  }
  throwsError(
    () => p2mm.crystalForms(),
    TypeError,
    'Setting.crystalForms: is asked of the settings of a point group without time reversal; this is a setting of the family PlaneGroup',
  );
  // Both methods answer for a point here, so that the refusal names the direction.
  const direction = (name) => `Setting.${name}: a lattice direction or a face is asked of the settings of a point group; this is a setting of the family PlaneGroup: ask its pointGroupMap()`;
  throwsError(() => p2mm.siteSymmetry(new Uvw(1, 0)), TypeError, direction('siteSymmetry'));
  throwsError(() => p2mm.orbit(new Uvw(1, 0)), TypeError, direction('orbit'));
  throwsError(() => CrystalClass.of('m').standardSetting().pointGroup(), TypeError);
  const mm2 = PlanePointGroup.of('2mm').standardSetting();
  for (const name of ['asymmetricUnit', 'pointGroup', 'symmetryElementsIn']) {
    throwsError(() => mm2[name]([Rational.ZERO, Rational.ZERO], [Rational.ONE, Rational.ONE]), TypeError);
  }
  throwsError(() => mm2.axes(), TypeError);
  throwsError(() => p2mm.axes(), TypeError);
});
