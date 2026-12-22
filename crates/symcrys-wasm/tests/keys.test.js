// The keys of the point groups (`crates/MAPPING.md`, rule K): `CrystalClass`, `PlanePointGroup`
// and `LinePointGroup`, with the values that the crate's tests anchor in print (ITA 2016 Tables
// 3.2.2.1, 3.2.3.1 and 3.2.3.2; D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D), the
// singletons, the refusals of the boundary and of the crate, and the JSON forms.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  BlackWhitePointGroup,
  CrystalClass,
  Eigensymmetry,
  FriezeGroup,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  PlaneGroup,
  PlanePointGroup,
  SymcrysError,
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

// ITA 2016 Table 3.2.3.2 (pp. 745–769): the headlines in printed order, with the Schoenflies
// symbol and the multiplicity of the general position, the order.
const PRINTED = [
  ['1', 'C1', 1], ['-1', 'Ci', 2], ['2', 'C2', 2], ['m', 'Cs', 2], ['2/m', 'C2h', 4],
  ['222', 'D2', 4], ['mm2', 'C2v', 4], ['mmm', 'D2h', 8], ['4', 'C4', 4], ['-4', 'S4', 4],
  ['4/m', 'C4h', 8], ['422', 'D4', 8], ['4mm', 'C4v', 8], ['-42m', 'D2d', 8], ['4/mmm', 'D4h', 16],
  ['3', 'C3', 3], ['-3', 'C3i', 6], ['32', 'D3', 6], ['3m', 'C3v', 6], ['-3m', 'D3d', 12],
  ['6', 'C6', 6], ['-6', 'C3h', 6], ['6/m', 'C6h', 12], ['622', 'D6', 12], ['6mm', 'C6v', 12],
  ['-6m2', 'D3h', 12], ['6/mmm', 'D6h', 24], ['23', 'T', 12], ['m-3', 'Th', 24], ['432', 'O', 24],
  ['-43m', 'Td', 24], ['m-3m', 'Oh', 48],
];

test('the crystal classes are the 32 of ITA in its order, with its symbols and orders', () => {
  assert.deepEqual(CrystalClass.ALL.map(String), PRINTED.map(([s]) => s));
  for (const [i, [symbol, schoenflies, order]] of PRINTED.entries()) {
    const key = CrystalClass.of(symbol);
    assert.equal(key, CrystalClass.ALL[i]);
    assert.equal(key.ordinal(), i);
    assert.equal(key.schoenfliesSymbol(), schoenflies);
    assert.equal(key.order(), order);
    // The Schoenflies symbol names the class too.
    assert.equal(CrystalClass.of(schoenflies), key);
  }
});

test('a key is read from its full symbol, in any orientation and spelling', () => {
  // ITA 2016 Table 3.2.3.2: the full symbols of the headlines and the second orientations.
  assert.equal(String(CrystalClass.of('4/m 2/m 2/m')), '4/mmm');
  assert.equal(String(CrystalClass.of('4/m -3 2/m')), 'm-3m');
  assert.equal(String(CrystalClass.of('-62m')), '-6m2');
  assert.equal(String(CrystalClass.of('-4m2')), '-42m');
  assert.equal(String(CrystalClass.of('31m')), '3m');
  assert.equal(String(CrystalClass.of('  2 / m ')), '2/m');
  assert.equal(String(CrystalClass.of('m3̄m')), 'm-3m');
});

test('the properties are those of the table of Laue classes', () => {
  // ITA 2016 Table 3.2.2.1 (p. 738): 11 Laue classes; 10 pyroelectric (polar), 20 piezoelectric,
  // 11 enantiomorphic and 15 optically active classes; the centrosymmetric classes are the Laue
  // classes.
  const laue = ['-1', '2/m', 'mmm', '4/m', '4/mmm', '-3', '-3m', '6/m', '6/mmm', 'm-3', 'm-3m'];
  assert.deepEqual(CrystalClass.ALL.filter((c) => c.isCentrosymmetric()).map(String), laue);
  assert.deepEqual([...new Set(CrystalClass.ALL.map((c) => String(c.laueClass())))], laue);
  assert.equal(String(CrystalClass.of('-42m').laueClass()), '4/mmm');
  assert.equal(String(CrystalClass.of('32').laueClass()), '-3m');
  assert.deepEqual(
    CrystalClass.ALL.filter((c) => c.isPolar()).map(String),
    ['1', '2', 'm', 'mm2', '4', '4mm', '3', '3m', '6', '6mm'],
  );
  assert.deepEqual(
    CrystalClass.ALL.filter((c) => c.isEnantiomorphic()).map(String),
    ['1', '2', '222', '4', '422', '3', '32', '6', '622', '23', '432'],
  );
  const allowing = (p) => CrystalClass.ALL.filter((c) => c.allowsProperty(p)).length;
  assert.equal(allowing('Pyroelectric'), 10);
  assert.equal(allowing('Piezoelectric'), 20);
  assert.equal(allowing('Gyrotropic'), 15);
  // 432 is the one noncentrosymmetric class without piezoelectricity (Table 3.2.2.1).
  assert.equal(CrystalClass.of('432').allowsProperty('Piezoelectric'), false);
  for (const c of CrystalClass.ALL) {
    assert.deepEqual(
      c.allowedProperties(),
      ['Pyroelectric', 'Ferroaxial', 'Gyrotropic', 'Piezoelectric'].filter((p) => c.allowsProperty(p)),
    );
  }
});

test('the crystal systems and lattice systems are those of ITA', () => {
  // ITA 2016 Table 3.2.2.1 (p. 738) and § 1.3.4.4.2: a trigonal class belongs to the hexagonal or
  // the rhombohedral lattice system.
  const systems = CrystalClass.ALL.map((c) => c.crystalSystem());
  assert.deepEqual(
    [...new Set(systems)],
    ['Triclinic', 'Monoclinic', 'Orthorhombic', 'Tetragonal', 'Trigonal', 'Hexagonal', 'Cubic'],
  );
  assert.equal(CrystalClass.of('-3m').crystalSystem(), 'Trigonal');
  assert.deepEqual(CrystalClass.of('-3m').latticeSystems(), ['Hexagonal', 'Rhombohedral']);
  assert.deepEqual(CrystalClass.of('6/m').latticeSystems(), ['Hexagonal']);
  assert.deepEqual(CrystalClass.of('m-3').latticeSystems(), ['Cubic']);
  assert.ok(Object.isFrozen(CrystalClass.of('3').latticeSystems()));
});

test('the Shubnikov symbols are those of ITC Vol. D', () => {
  // ITC Vol. D, 2nd ed. (2013), Table 1.5.2.3 (pp. 111–112), as the crate's tests read it: the
  // overbar of a rotoreflection a combining overline, the centred dot a middle dot.
  assert.equal(CrystalClass.of('mmm').shubnikovSymbol(), 'm·2:m');
  assert.equal(CrystalClass.of('m-3m').shubnikovSymbol(), '6̅/4');
});

test('the plane point groups are the 10 of ITA in its order', () => {
  // ITA 2016 Table 3.2.3.1 (pp. 742–744): the groups in printed order, the multiplicities of the
  // general positions, their crystal systems (Table 2.1.1.1, p. 143); a group is centrosymmetric
  // where its general position holds -x,-y, and enantiomorphic where every doublet keeps the
  // orientation, as the printed doublets show.
  const printed = [
    ['1', 1, 'Oblique', false, true], ['2', 2, 'Oblique', true, true],
    ['m', 2, 'Rectangular', false, false], ['2mm', 4, 'Rectangular', true, false],
    ['4', 4, 'Square', true, true], ['4mm', 8, 'Square', true, false],
    ['3', 3, 'Hexagonal', false, true], ['3m', 6, 'Hexagonal', false, false],
    ['6', 6, 'Hexagonal', true, true], ['6mm', 12, 'Hexagonal', true, false],
  ];
  assert.deepEqual(PlanePointGroup.ALL.map(String), printed.map(([s]) => s));
  for (const [i, [symbol, order, system, centric, enantiomorphic]] of printed.entries()) {
    const key = PlanePointGroup.of(symbol);
    assert.equal(key, PlanePointGroup.ALL[i]);
    assert.equal(key.ordinal(), i);
    assert.equal(key.order(), order);
    assert.equal(key.crystalSystem(), system);
    assert.equal(key.isCentrosymmetric(), centric);
    assert.equal(key.isEnantiomorphic(), enantiomorphic);
  }
  // Both orientations of 3m that ITA prints name the group.
  assert.equal(PlanePointGroup.of('3m1'), PlanePointGroup.of('31m'));
  assert.equal(String(PlanePointGroup.of('3m').laueClass()), '6mm');
  assert.equal(String(PlanePointGroup.of('m').laueClass()), '2mm');
  assert.deepEqual(PlanePointGroup.ALL.filter((k) => k.isPolar()).map(String), ['1', 'm']);
});

test('the point groups of the line are 1 and m', () => {
  // Litvin, Magnetic Space Groups (2007), Table 3-1D: the line groups p1 and pm, whose point
  // groups are 1 and m, the reflection of the line, of order 2.
  assert.deepEqual(LinePointGroup.ALL.map(String), ['1', 'm']);
  const [one, m] = LinePointGroup.ALL;
  assert.deepEqual([one.order(), m.order()], [1, 2]);
  assert.deepEqual([one.isCentrosymmetric(), m.isCentrosymmetric()], [false, true]);
  assert.deepEqual([one.isPolar(), m.isPolar()], [true, false]);
  assert.deepEqual([one.isEnantiomorphic(), m.isEnantiomorphic()], [true, false]);
  assert.equal(one.laueClass(), m);
  assert.equal(m.laueClass(), m);
  assert.deepEqual([one.ordinal(), m.ordinal()], [0, 1]);
});

test('keys are frozen singletons, compared by ===, ordered as the crate orders them', () => {
  for (const type of [CrystalClass, PlanePointGroup, LinePointGroup]) {
    assert.ok(Object.isFrozen(type.ALL));
    for (const key of type.ALL) {
      assert.ok(Object.isFrozen(key));
      assert.equal(type.of(String(key)), key);
      assert.ok(key.equals(key));
      assert.equal(type.compare(key, key), 0);
    }
    const sorted = [...type.ALL].reverse().sort(type.compare);
    assert.deepEqual(sorted, [...type.ALL]);
  }
  assert.equal(CrystalClass.of('m').equals(CrystalClass.of('mm2')), false);
  // The same symbol names different keys of different families.
  assert.notEqual(CrystalClass.of('m'), PlanePointGroup.of('m'));
});

test('the JSON form of a key is its symbol, read back as the singleton', () => {
  for (const type of [CrystalClass, PlanePointGroup, LinePointGroup]) {
    for (const key of type.ALL) {
      const json = JSON.stringify({ key });
      assert.equal(type.fromJSON(JSON.parse(json).key), key);
      assert.equal(key.toJSON(), String(key));
    }
  }
  throwsError(() => CrystalClass.fromJSON(3), TypeError, 'CrystalClass.fromJSON: the JSON form, the symbol, must be a string, not number');
  throwsKind(() => PlanePointGroup.fromJSON('432'), 'Parse');
});

test('a text of no key is refused by the crate, any other value by the boundary', () => {
  throwsKind(() => CrystalClass.of('7'), 'Parse', { operation: 'CrystalClass.of', input: '7', expected: 'the symbol of a crystal class' });
  throwsKind(() => PlanePointGroup.of('m-3m'), 'Parse');
  throwsKind(() => LinePointGroup.of('2'), 'Parse');
  throwsError(() => CrystalClass.of(4), TypeError, 'CrystalClass.of: the symbol must be a string, not number');
  throwsError(() => CrystalClass.of(undefined), TypeError);
  throwsError(() => CrystalClass.compare(CrystalClass.of('1'), PlanePointGroup.of('1')), TypeError, 'CrystalClass.compare: b must be an instance of CrystalClass, not an instance of PlanePointGroup');
  throwsError(() => PlanePointGroup.of('1').equals('1'), TypeError);
  throwsError(() => CrystalClass.of('1').allowsProperty('Ferromagnetic'), TypeError);
});

test('no key is made but the singletons', () => {
  throwsError(() => Reflect.construct(CrystalClass, ['1']), TypeError);
  throwsError(() => Reflect.construct(PlanePointGroup, ['1']), TypeError);
  throwsError(() => Reflect.construct(LinePointGroup, ['1']), TypeError);
});

test('every key writes its symbol, the text that toString() writes and of() reads back', () => {
  // The keys as ITC writes them: the class -3 2/m 1 as -3m (ITA 2016 Table 3.2.3.2), p2mg (ITA
  // 2016 Chapter 2.2), 4'/mmm' (ITC Vol. D Table 1.5.2.3).
  assert.equal(CrystalClass.of('-3 2/m 1').symbol(), '-3m');
  assert.equal(PlaneGroup.of('p 2 m g').symbol(), 'p2mg');
  assert.equal(BlackWhitePointGroup.of("4'/m 2/m 2'/m'").symbol(), "4'/mmm'");
  for (const type of [
    CrystalClass,
    MagneticPointGroup,
    BlackWhitePointGroup,
    PlanePointGroup,
    LinePointGroup,
    PlaneGroup,
    FriezeGroup,
    LineGroup,
  ]) {
    for (const key of type.ALL) {
      assert.equal(key.symbol(), key.toString());
      assert.equal(type.of(key.symbol()), key);
    }
  }
});

test('a forged key is a value of the wrong type wherever it is passed', () => {
  // An instance of a class of keys that is none of its singletons, which a caller makes only by
  // forging one, is refused as a value of the wrong type (rule X): as an argument with the
  // package's text, as a receiver with the language's, as for every class of the package.
  const forged = Object.create(CrystalClass.prototype);
  const text = (operation, name) =>
    `${operation}: ${name} must be a key of CrystalClass, one of its singletons, not another instance of CrystalClass`;
  throwsError(() => CrystalClass.compare(forged, CrystalClass.of('1')), TypeError, text('CrystalClass.compare', 'a'));
  throwsError(() => CrystalClass.of('1').equals(forged), TypeError, text('CrystalClass.equals', 'other'));
  throwsError(() => MagneticPointGroup.white(forged), TypeError, text('MagneticPointGroup.white', 'the crystal class'));
  throwsError(() => MagneticPointGroup.grey(forged), TypeError, text('MagneticPointGroup.grey', 'the crystal class'));
  throwsError(() => Eigensymmetry.format({ kind: 'Class', crystalClass: forged }), TypeError,
    text('Eigensymmetry.format', 'crystalClass of x'));
  const forgedGroup = Object.create(BlackWhitePointGroup.prototype);
  throwsError(() => MagneticPointGroup.blackWhite(forgedGroup), TypeError,
    'MagneticPointGroup.blackWhite: the black-and-white group must be a key of BlackWhitePointGroup, one of ' +
      'its singletons, not another instance of BlackWhitePointGroup');
  assert.throws(() => forged.order(), TypeError);
  assert.throws(() => forged.standardSetting(), TypeError);
});
