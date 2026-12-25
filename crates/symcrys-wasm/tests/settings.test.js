// The settings of the point groups (`crates/MAPPING.md`, "Keys and settings"): the four functions
// of the settings of a key, `Setting` with its symbols, operations, generators, cell
// restrictions, lattice basis, axes and unique axis, with the values that the crate's tests anchor
// in print (ITA 2016 Tables 2.1.1.1, 3.2.3.1 and 3.2.3.2; ITA 2006 Part 7), its text form, which
// reads back as the same setting, its JSON form, and the refusals of the boundary and of the crate.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  AffineGroup,
  CoordinateChange,
  CrystalClass,
  LatticeBasis,
  LineGroup,
  LinePointGroup,
  PlaneGroup,
  PlanePointGroup,
  Rational,
  Setting,
  SymOp,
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

// ITA 2016 Table 3.2.3.2 (pp. 745–769): the general positions of some entries, in printed order,
// by the symbol of the setting; the trigonal entries of rhombohedral axes on pp. 753 and 759.
const GENERAL_POSITIONS = [
  ['2', 1, 'x,y,z -x,y,-z'],
  ['2', 2, 'x,y,z -x,-y,z'],
  ['4/mmm', 1, 'x,y,z -x,-y,z -y,x,z y,-x,z -x,y,-z x,-y,-z y,x,-z -y,-x,-z -x,-y,-z x,y,-z y,-x,-z -y,x,-z x,-y,z -x,y,z -y,-x,z y,x,z'],
  ['-42m', 1, 'x,y,z -x,-y,z y,-x,-z -y,x,-z -x,y,-z x,-y,-z -y,-x,z y,x,z'],
  ['-42m', 2, 'x,y,z -x,-y,z y,-x,-z -y,x,-z x,-y,z -x,y,z y,x,-z -y,-x,-z'],
  ['3', 1, 'x,y,z -y,x-y,z -x+y,-x,z'],
  ['3', 2, 'x,y,z z,x,y y,z,x'],
  ['-3m', 3, 'x,y,z z,x,y y,z,x -z,-y,-x -y,-x,-z -x,-z,-y -x,-y,-z -z,-x,-y -y,-z,-x z,y,x y,x,z x,z,y'],
];

test('the operations of a setting are the general position ITA prints', () => {
  for (const [symbol, number, printed] of GENERAL_POSITIONS) {
    const setting = CrystalClass.of(symbol).setting(number);
    assert.deepEqual(setting.operations().map(String), printed.split(' '), `${setting}`);
  }
  assert.equal(CrystalClass.of('m-3m').standardSetting().operations().length, 48);
  // ITA 2016 Table 3.2.3.1 (pp. 743–744): the plane point groups 4mm, 3m1 and 31m.
  const plane = [
    ['4mm', 1, 'x,y -x,-y -y,x y,-x -x,y x,-y y,x -y,-x'],
    ['3m', 1, 'x,y -y,x-y -x+y,-x -y,-x -x+y,y x,x-y'],
    ['3m', 2, 'x,y -y,x-y -x+y,-x y,x x-y,-y -x,-x+y'],
  ];
  for (const [symbol, number, printed] of plane) {
    assert.deepEqual(PlanePointGroup.of(symbol).setting(number).operations().map(String), printed.split(' '));
  }
  // Litvin, Magnetic Space Groups (2007), Table 3-1D: the point group m of the line pm.
  assert.deepEqual(LinePointGroup.of('m').standardSetting().operations().map(String), ['x', '-x']);
});

test('the generators of a crystal class are those ITA selects', () => {
  // ITA 2006 Part 7: the generators selected of P4mm (p. 383), (2); (3); (5), of P4/mmm (p. 431),
  // (2); (3); (5); (9), and of Pm-3m (p. 673), (2); (3); (5); (13); (25), the operations of the
  // general position of those numbers.
  const cases = [
    ['4mm', [2, 3, 5]],
    ['4/mmm', [2, 3, 5, 9]],
    ['m-3m', [2, 3, 5, 13, 25]],
  ];
  for (const [symbol, numbers] of cases) {
    const setting = CrystalClass.of(symbol).standardSetting();
    const operations = setting.operations().map(String);
    assert.deepEqual(setting.generators().map(String), numbers.map((n) => operations[n - 1]));
  }
});

test('the settings and their symbols are those of the headlines of ITA', () => {
  // ITA 2016 Table 3.2.3.2: 32 with hexagonal axes in the orientations 321 and 312, and with
  // rhombohedral axes; -42m and -4m2; the monoclinic groups with unique axis b and c.
  assert.deepEqual(CrystalClass.of('32').settings().map((s) => s.symbol()), ['321', '312', '32']);
  assert.deepEqual(CrystalClass.of('32').settings().map((s) => s.axes()), ['Hexagonal', 'Hexagonal', 'Rhombohedral']);
  assert.deepEqual(CrystalClass.of('-42m').settings().slice(0, 2).map((s) => s.symbol()), ['-42m', '-4m2']);
  const two = CrystalClass.of('2/m');
  assert.deepEqual(two.settings().slice(0, 2).map((s) => s.uniqueAxis()), ['B', 'C']);
  assert.equal(two.standardSetting().axes(), undefined);
  assert.equal(CrystalClass.of('mmm').standardSetting().uniqueAxis(), undefined);
  // The full symbols printed below the short ones.
  const full = [['4/mmm', '4/m 2/m 2/m'], ['m-3m', '4/m -3 2/m'], ['-3m', '-3 2/m 1'], ['mmm', '2/m 2/m 2/m']];
  for (const [symbol, printed] of full) {
    assert.equal(CrystalClass.of(symbol).standardSetting().fullSymbol(), printed);
  }
  assert.equal(CrystalClass.of('-3m').setting(3).fullSymbol(), '-3 2/m');
  assert.deepEqual(PlanePointGroup.of('3m').settings().map((s) => s.symbol()), ['3m1', '31m']);
});

test('the text of every setting reads back as the same setting', () => {
  for (const type of [CrystalClass, PlanePointGroup, LinePointGroup]) {
    for (const key of type.ALL) {
      for (const [i, setting] of key.settings().entries()) {
        assert.equal(setting.key(), key);
        assert.equal(setting.number(), i + 1);
        assert.equal(setting.isStandard(), i === 0);
        assert.ok(Object.isFrozen(setting));
        const text = String(setting);
        assert.ok(Setting.parse(type, text).equals(setting), text);
        assert.ok(Setting.fromJSON(type, JSON.parse(JSON.stringify(setting))).equals(setting), text);
        assert.ok(key.setting(i + 1).equals(setting));
      }
      assert.ok(key.standardSetting().equals(key.setting(1)));
      assert.ok(key.settingWith().equals(key.standardSetting()));
    }
  }
});

test('a query selects a setting by its symbol and the choices of the family', () => {
  const m = CrystalClass.of('m');
  assert.equal(m.settingWith({ uniqueAxis: 'C' }).fullSymbol(), '1 1 m');
  assert.equal(m.settingWith({ symbol: 'm11' }).number(), 3);
  const trigonal = CrystalClass.of('-3m');
  assert.equal(trigonal.settingWith({ axes: 'Rhombohedral' }).number(), 3);
  assert.equal(trigonal.settingWith({ symbol: '-31m' }).number(), 2);
  assert.equal(trigonal.settingWith({ symbol: '-3m', axes: 'Hexagonal' }).number(), 1);
  assert.equal(PlanePointGroup.of('3m').settingWith({ symbol: '31m' }).number(), 2);
  assert.equal(LinePointGroup.of('m').settingWith({ symbol: 'm' }).number(), 1);
  // A choice that does not apply to the group is refused with the crate's reason.
  throwsKind(() => CrystalClass.of('m-3m').settingWith({ axes: 'Hexagonal' }), 'InvalidInput');
  throwsKind(() => CrystalClass.of('mmm').settingWith({ uniqueAxis: 'A' }), 'InvalidInput');
  throwsKind(() => CrystalClass.of('mm2').settingWith({ symbol: '4mm' }), 'Parse');
  // An option the family does not take, or of the wrong type, is refused by the boundary, as the
  // options of every function are (`options()` of the layer).
  throwsError(
    () => PlanePointGroup.of('m').settingWith({ axes: 'Hexagonal' }),
    TypeError,
    'PlanePointGroup.settingWith: the options have no option axes: the options are symbol',
  );
  throwsError(
    () => CrystalClass.of('m').settingWith({ unique: 'C' }),
    TypeError,
    'CrystalClass.settingWith: the options have no option unique: the options are symbol, axes, uniqueAxis',
  );
  throwsError(() => CrystalClass.of('m').settingWith({ uniqueAxis: 'D' }), TypeError);
  throwsError(
    () => CrystalClass.of('m').settingWith({ symbol: 2 }),
    TypeError,
    'CrystalClass.settingWith: the option symbol must be a string, not number',
  );
  throwsError(() => LineGroup.of('pm').settingWith({ symbol: 2 }), TypeError, 'LineGroup.settingWith: the option symbol must be a string, not number');
  throwsError(() => CrystalClass.of('m').settingWith('m11'), TypeError, 'CrystalClass.settingWith: the options must be an object, not string');
  throwsError(() => CrystalClass.of('m').settingWith(new Map([['symbol', 'm11']])), TypeError, 'CrystalClass.settingWith: the options must be a plain object of their own properties, not an instance of Map');
  // An option given as undefined is the default.
  assert.equal(CrystalClass.of('m').settingWith({ symbol: undefined, uniqueAxis: undefined }).isStandard(), true);
});

test('a number of no setting is refused', () => {
  const m = CrystalClass.of('m');
  throwsKind(() => m.setting(4), 'UnknownSetting', { operation: 'CrystalClass.setting', number: 4, count: 3 });
  throwsKind(() => m.setting(0), 'UnknownSetting', { operation: 'CrystalClass.setting', number: 0, count: 3 });
  throwsError(() => m.setting(-1), RangeError);
  throwsError(() => m.setting(1.5), TypeError, 'CrystalClass.setting: the number of the setting must be an integer, not 1.5');
  throwsError(
    () => PlaneGroup.of('p2').setting(0.5),
    TypeError,
    'PlaneGroup.setting: the number of the setting must be an integer, not 0.5',
  );
  throwsError(() => m.setting('1'), TypeError);
  throwsKind(() => m.setting(2 ** 53), 'Overflow');
  // A number beyond the counts of the module, in the text of every count or index, which names no
  // bound of the platform.
  for (const type of [CrystalClass, PlanePointGroup, LinePointGroup, PlaneGroup, LineGroup]) {
    throwsError(() => type.ALL[0].setting(2 ** 32), RangeError,
      `${type.name}.setting: the number of the setting is 4294967296, more than the entries of any list in the memory of the module`);
    throwsError(() => type.ALL[0].setting(-1), RangeError,
      `${type.name}.setting: the number of the setting is -1, below every count and index`);
  }
});

test('a text of no setting is refused by the crate', () => {
  throwsKind(() => Setting.parse(CrystalClass, '4/m 2/m 2/m 2/m'), 'Parse');
  throwsKind(() => Setting.parse(PlanePointGroup, '4/mmm'), 'Parse');
  throwsError(() => Setting.parse(Setting, 'm'), TypeError, 'Setting.parse: the class of keys must be a class of keys, such as CrystalClass, not function');
  throwsError(() => Setting.parse(CrystalClass, 3), TypeError);
  throwsError(() => Setting.fromJSON(CrystalClass, { text: 'm' }), TypeError);
  throwsError(() => Reflect.construct(Setting, [CrystalClass.of('m'), 1]), TypeError);
});

test('settings compare by key and number; those of other families never are equal', () => {
  const a = CrystalClass.of('m').standardSetting();
  assert.ok(a.equals(CrystalClass.of('m').setting(1)));
  assert.equal(a.equals(CrystalClass.of('m').setting(2)), false);
  assert.equal(a.equals(PlanePointGroup.of('m').standardSetting()), false);
  throwsError(() => a.equals('1 m 1'), TypeError, 'Setting.equals: other must be an instance of Setting, not string');
});

test('the cell restrictions are those of ITA', () => {
  // ITA 2016 Table 2.1.1.1 (p. 143).
  assert.deepEqual(CrystalClass.of('4/mmm').standardSetting().cellRestrictions(), {
    parameters: ['A', 'C'],
    equalParameters: [['A', 'B']],
    fixedAngles: [['Alpha', 90], ['Beta', 90], ['Gamma', 90]],
    nonAcuteAngles: [],
  });
  assert.deepEqual(CrystalClass.of('-3m').setting(3).cellRestrictions(), {
    parameters: ['A', 'Alpha'],
    equalParameters: [['A', 'B', 'C'], ['Alpha', 'Beta', 'Gamma']],
    fixedAngles: [],
    nonAcuteAngles: [],
  });
  const monoclinic = CrystalClass.of('2').setting(2).cellRestrictions();
  assert.deepEqual(monoclinic.parameters, ['A', 'B', 'C', 'Gamma']);
  assert.deepEqual(monoclinic.nonAcuteAngles, ['Gamma']);
  assert.deepEqual(PlanePointGroup.of('6mm').standardSetting().cellRestrictions().fixedAngles, [['Gamma', 120]]);
  assert.ok(Object.isFrozen(monoclinic.parameters));
});

test('a setting has the printed change of coordinates from the standard setting', () => {
  // ITA 2016 Table 1.5.1.1 (references/itc/vol-a-2016-table-1.5.1.1.md), P of row 4, unique axis
  // b → unique axis c, 0 1 0; 0 0 1; 1 0 0 (p. 77); of row 25, the hexagonal cell P → the triple
  // hexagonal cell H₁, 1 1 0; -1 2 0; 0 0 1 (p. 79); Q of row 16, the primitive rhombohedral cell
  // of the triple hexagonal cell R₁, 2/3 -1/3 -1/3; 1/3 1/3 -2/3; 1/3 1/3 1/3 (p. 78).
  const written = (change) => change.linearPart().map((row) => row.map(String));
  const cases = [
    [CrystalClass.of('2/m').settingWith({ uniqueAxis: 'C' }), [['0', '1', '0'], ['0', '0', '1'], ['1', '0', '0']]],
    [CrystalClass.of('32').settingWith({ symbol: '312' }), [['1', '1', '0'], ['-1', '2', '0'], ['0', '0', '1']]],
    [
      CrystalClass.of('-3m').settingWith({ axes: 'Rhombohedral' }),
      [['2/3', '-1/3', '-1/3'], ['1/3', '1/3', '-2/3'], ['1/3', '1/3', '1/3']],
    ],
    [PlanePointGroup.of('3m').settingWith({ symbol: '31m' }), [['1', '1'], ['-1', '2']]],
  ];
  const sorted = (ops) => ops.map(String).sort();
  for (const [setting, printed] of cases) {
    const change = setting.changeFromStandard();
    assert.ok(change instanceof CoordinateChange);
    assert.deepEqual(written(change), printed, setting.toString());
    const standard = setting.key().standardSetting().operations();
    assert.deepEqual(sorted(standard.map((op) => op.transformed(change))), sorted(setting.operations()));
  }
  // The point group of the operations of a setting has its change.
  for (const setting of CrystalClass.of('-3m').settings()) {
    const found = setting.siteSymmetry([Rational.ZERO, Rational.ZERO, Rational.ZERO]).pointGroup();
    assert.ok(found.changeFromStandard().equals(setting.changeFromStandard()), setting.toString());
  }
  const p31m = PlanePointGroup.of('3m').settingWith({ symbol: '31m' });
  const ops = p31m.operations().map((op) => SymOp.parse(op.toString(), { affine: true }));
  assert.ok(new AffineGroup(ops).pointGroup().changeFromStandard().equals(p31m.changeFromStandard()));
  // The identity for a standard setting, of a point group and of a group with translations.
  assert.ok(CrystalClass.of('mmm').standardSetting().changeFromStandard().equals(CoordinateChange.identity(3)));
  assert.ok(PlaneGroup.of('p2mg').standardSetting().changeFromStandard().equals(CoordinateChange.identity(2)));
  assert.ok(LineGroup.of('pm').standardSetting().changeFromStandard().equals(CoordinateChange.identity(1)));
});

test('the lattice basis is that of the Cartesian frame of the crate', () => {
  // docs/process/conventions.md, "Cartesian frame": the identity, but the hexagonal basis of edges
  // 1.
  assert.deepEqual(CrystalClass.of('mmm').standardSetting().latticeBasis().basis(), [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
  const hexagonal = CrystalClass.of('6/mmm').standardSetting().latticeBasis();
  assert.ok(hexagonal instanceof LatticeBasis);
  assert.deepEqual(hexagonal.basis()[0], [1, -0.5, 0]);
  assert.equal(hexagonal.basis()[1]?.[1], Math.sqrt(3) / 2);
  // The basis of the setting answers the questions of a lattice basis: its cell, a = b = 1, γ =
  // 120°.
  assert.equal(hexagonal.parameters().gamma, 120);
  assert.deepEqual(LinePointGroup.of('m').standardSetting().latticeBasis().basis(), [[1]]);
});

test('a method of some families only is refused for another', () => {
  const plane = PlanePointGroup.of('m').standardSetting();
  throwsError(() => plane.axes(), TypeError, 'Setting.axes: is asked of the settings of a point group of space; this is a setting of the family PlanePointGroup');
  throwsError(() => LinePointGroup.of('m').standardSetting().uniqueAxis(), TypeError);
});
