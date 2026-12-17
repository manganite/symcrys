// The results that the crate makes only itself (`crates/MAPPING.md`, decision 22):
// `SymmetryPosition`, `DirectionElements`, `SiteSymmetry`, `OrbitEntry`, `Identified`,
// `CrystalForm`, and `OperationDescription`, whose JSON form holds its dimension. Each `equals`
// compares every field (two values equal but for one field are unequal); each `fromJSON` checks
// the shape and the types of its form, and names itself in every error that leaves it, those of
// the readers of the values it holds included (GUIDE.md §5, "Errors").

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  CrystalClass,
  CrystalForm,
  DirectionElements,
  Hkl,
  Identified,
  LinePointGroup,
  OperationDescription,
  OrbitEntry,
  PlanePointGroup,
  SiteSymmetry,
  SymcrysError,
  SymmetryPosition,
  Uvw,
} from 'symcrys';

/** A copy of the JSON form of a value, to change. */
const form = (value) => JSON.parse(JSON.stringify(value));

/** Asserts that `f` throws an error of the class whose message names `operation`, and, for a
 * `SymcrysError`, of the kind with `operation` in its data where its variant has one. */
function refused(f, type, operation, kind) {
  assert.throws(f, (e) => {
    assert.ok(e instanceof type, String(e));
    if (e instanceof SymcrysError) {
      if (kind !== undefined) assert.equal(e.kind, kind, e.message);
      // A variant without an operation (`Parse`, `NotUnimodular`) names none.
      if ('operation' in e.data) {
        assert.equal(e.data.operation, operation);
        assert.ok(e.message.startsWith(`${operation}: `), e.message);
      }
    } else {
      assert.ok(e.message.startsWith(`${operation}: `), e.message);
    }
    return true;
  });
}

const cubic = CrystalClass.of('m-3m').defaultSetting();

test('a description is unequal to one that differs in one field, the dimension included', () => {
  const d = OperationDescription.parse('3+_111', 3);
  const json = form(d);
  assert.ok(OperationDescription.fromJSON(json).equals(d));
  const changes = [
    { kind: 'Rotoinversion' }, { n: 6 }, { axis: { indices: [1, 1, -1] } }, { sense: 'Minus' },
    { hasTimeReversal: true },
  ];
  for (const change of changes) {
    assert.equal(OperationDescription.fromJSON({ ...json, ...change }).equals(d), false, JSON.stringify(change));
  }
  const one = OperationDescription.parse('1', 3);
  assert.equal(OperationDescription.fromJSON({ ...form(one), dimension: 2 }).equals(one), false);
});

test('elements along a direction are unequal to those that differ in one field', () => {
  const e = cubic.symmetryDirections()[0].directions[0];
  const json = form(e);
  assert.deepEqual(json, { direction: { indices: [1, 0, 0] }, hasMirror: true, rotation: 4, rotoinversion: 4 });
  assert.ok(DirectionElements.fromJSON(json).equals(e));
  for (const change of [{ direction: { indices: [0, 1, 0] } }, { hasMirror: false }, { rotation: 2 }, { rotoinversion: 3 }]) {
    assert.equal(DirectionElements.fromJSON({ ...json, ...change }).equals(e), false, JSON.stringify(change));
  }
  const { rotation, ...without } = json;
  assert.equal(DirectionElements.fromJSON(without).equals(e), false);
  assert.equal(rotation, 4);
});

test('a position is unequal to one that differs in one field', () => {
  const p = cubic.symmetryDirections()[1];
  const json = form(p);
  assert.ok(SymmetryPosition.fromJSON(json).equals(p));
  const changes = [
    { position: 3 }, { symbol: 'm' }, { directions: json.directions.slice(1) },
    { directions: [{ ...json.directions[0], hasMirror: !json.directions[0].hasMirror }, ...json.directions.slice(1)] },
  ];
  for (const change of changes) {
    assert.equal(SymmetryPosition.fromJSON({ ...json, ...change }).equals(p), false, JSON.stringify(change));
  }
  const { symbol, ...without } = json;
  assert.equal(SymmetryPosition.fromJSON(without).equals(p), false);
  assert.equal(symbol, '-3');
});

test('a site symmetry is unequal to one that differs in one field', () => {
  const s = cubic.siteSymmetry(new Hkl(0, 0, 1));
  const json = form(s);
  assert.ok(SiteSymmetry.fromJSON(json).equals(s));
  const x = { linear: [[1, 0, 0], [0, 1, 0], [0, 0, 1]] };
  const changes = [
    { site: { indices: [0, 0, 2] } }, { siteType: 'Uvw' }, { operations: [0, ...json.operations.slice(1, -1), 47] },
    { group: [x, ...json.group.slice(1, -1), x] }, { multiplicity: 3 }, { isGeneral: true },
  ];
  for (const change of changes) {
    assert.equal(SiteSymmetry.fromJSON({ ...json, ...change }).equals(s), false, JSON.stringify(change));
  }
});

test('an entry of an orbit is unequal to one that differs in one field', () => {
  const e = cubic.orbit(new Uvw(0, 0, 1))[0];
  const json = form(e);
  assert.ok(OrbitEntry.fromJSON(json).equals(e));
  for (const change of [{ image: { indices: [0, 0, -1] } }, { imageType: 'Hkl' }, { operations: [0] }]) {
    assert.equal(OrbitEntry.fromJSON({ ...json, ...change }).equals(e), false, JSON.stringify(change));
  }
});

test('an identified group is unequal to one that differs in one field', () => {
  // The face (001) of m-3m has the site symmetry 4mm, in its default setting.
  const g = cubic.siteSymmetry(new Hkl(0, 0, 1)).pointGroup();
  const json = form(g);
  assert.ok(Identified.fromJSON(CrystalClass, json).equals(g));
  const swap = { linear: [[{ numerator: 0, denominator: 1 }, { numerator: 1, denominator: 1 }, { numerator: 0, denominator: 1 }], [{ numerator: 1, denominator: 1 }, { numerator: 0, denominator: 1 }, { numerator: 0, denominator: 1 }], [{ numerator: 0, denominator: 1 }, { numerator: 0, denominator: 1 }, { numerator: 1, denominator: 1 }]], shift: json.change.shift };
  const changes = [{ change: swap }, { correspondence: [...json.correspondence].reverse() }];
  for (const change of changes) {
    assert.equal(Identified.fromJSON(CrystalClass, { ...json, ...change }).equals(g), false, JSON.stringify(change));
  }
  const { setting, ...without } = json;
  assert.equal(Identified.fromJSON(CrystalClass, without).equals(g), false);
  assert.equal(setting, '4 m m');
  // Another key is another group: -42m, of the same order.
  assert.equal(Identified.fromJSON(CrystalClass, { ...without, key: '-42m' }).equals(g), false);
});

test('a crystal form is unequal to one that differs in one field', () => {
  const f = CrystalClass.of('4/mmm').defaultSetting().crystalForms()[1];
  const json = form(f);
  assert.ok(CrystalForm.fromJSON(json).equals(f));
  const changes = [
    { letter: 'e' }, { multiplicity: 16 }, { siteSymmetrySymbol: 'm..' }, { isBasic: false },
    { formType: 'TetragonalPrism' }, { millerIndices: { text: 'h,h,l', dimension: 3 } },
  ];
  for (const change of changes) {
    assert.equal(CrystalForm.fromJSON({ ...json, ...change }).equals(f), false, JSON.stringify(change));
  }
});

test('the readers refuse forms of different dimensions and values the crate never gives', () => {
  // A rotation of an order no rotation has, a zero direction.
  const e = form(cubic.symmetryDirections()[0].directions[0]);
  refused(() => DirectionElements.fromJSON({ ...e, rotation: 5 }), RangeError, 'DirectionElements.fromJSON');
  refused(() => DirectionElements.fromJSON({ ...e, rotation: 256 }), RangeError, 'DirectionElements.fromJSON');
  refused(() => DirectionElements.fromJSON({ ...e, rotoinversion: 2 }), RangeError, 'DirectionElements.fromJSON');
  refused(() => DirectionElements.fromJSON({ ...e, direction: { indices: [0, 0, 0] } }), RangeError, 'DirectionElements.fromJSON');
  // A position of directions of two dimensions.
  const p = form(cubic.symmetryDirections()[0]);
  const plane = form(PlanePointGroup.of('4mm').defaultSetting().symmetryDirections()[0].directions[0]);
  refused(() => SymmetryPosition.fromJSON({ ...p, directions: [...p.directions, plane] }), RangeError, 'SymmetryPosition.fromJSON');
  // A site symmetry whose parts are of different dimensions or counts, or whose group is of
  // operations of other kinds.
  const s = form(cubic.siteSymmetry(new Hkl(0, 0, 1)));
  refused(() => SiteSymmetry.fromJSON({ ...s, site: { indices: [0, 1] } }), RangeError, 'SiteSymmetry.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...s, translations: [[0, 0], ...s.translations.slice(1)] }), RangeError, 'SiteSymmetry.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...s, operations: s.operations.slice(1) }), RangeError, 'SiteSymmetry.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...s, site: { indices: [0, 0, 0] } }), RangeError, 'SiteSymmetry.fromJSON');
  // A group without operations, with lists of one length: a site-symmetry group holds the
  // identity at least.
  refused(() => SiteSymmetry.fromJSON({ ...s, operations: [], group: [], translations: [] }), RangeError, 'SiteSymmetry.fromJSON');
  const affine = { linear: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], translation: [{ numerator: 0, denominator: 1 }, { numerator: 0, denominator: 1 }, { numerator: 0, denominator: 1 }] };
  refused(() => SiteSymmetry.fromJSON({ ...s, group: [affine, ...s.group.slice(1)] }), TypeError, 'SiteSymmetry.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...s, group: [{ ...s.group[0], timeReversal: false }, ...s.group.slice(1)] }), TypeError, 'SiteSymmetry.fromJSON');
  // An entry of an orbit without operations, or of the zero direction.
  const o = form(cubic.orbit(new Uvw(0, 0, 1))[0]);
  refused(() => OrbitEntry.fromJSON({ ...o, operations: [] }), RangeError, 'OrbitEntry.fromJSON');
  refused(() => OrbitEntry.fromJSON({ ...o, image: { indices: [0, 0, 0] } }), RangeError, 'OrbitEntry.fromJSON');
  // An identified group whose setting is of another group, whose change is of another
  // dimension, or whose correspondence is no list of the operations of the group.
  const g = form(cubic.siteSymmetry(new Hkl(0, 0, 1)).pointGroup());
  refused(() => Identified.fromJSON(CrystalClass, { ...g, setting: '1 m 1' }), RangeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, change: { linear: [[{ numerator: 1, denominator: 1 }]], shift: [{ numerator: 0, denominator: 1 }] } }), RangeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, correspondence: [0, 1] }), RangeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, correspondence: g.correspondence.map(() => 8) }), RangeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(LinePointGroup, g), SymcrysError, 'Identified.fromJSON', 'Parse');
});

test('every reader names itself in the errors of the values it holds', () => {
  // The reader of a value held, its key, its setting, its change, its indices or its operation
  // refuses it; the error names the reader the caller called.
  const g = form(cubic.siteSymmetry(new Hkl(0, 0, 1)).pointGroup());
  refused(() => Identified.fromJSON(CrystalClass, { ...g, key: 3 }), TypeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, change: 'P' }), TypeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, change: { linear: [[{ numerator: 1, denominator: 0 }]], shift: [] } }), SymcrysError, 'Identified.fromJSON', 'DivisionByZero');
  const s = form(cubic.siteSymmetry(new Hkl(0, 0, 1)));
  refused(() => SiteSymmetry.fromJSON({ ...s, site: { indices: [0, 0, 2 ** 53] } }), SymcrysError, 'SiteSymmetry.fromJSON', 'Overflow');
  refused(() => SiteSymmetry.fromJSON({ ...s, site: 'x' }), TypeError, 'SiteSymmetry.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...s, group: [{ linear: [[2, 0, 0], [0, 1, 0], [0, 0, 1]] }, ...s.group.slice(1)] }), SymcrysError, 'SiteSymmetry.fromJSON', 'NotUnimodular');
  refused(() => SiteSymmetry.fromJSON({ ...s, group: [{ linear: 'W' }, ...s.group.slice(1)] }), TypeError, 'SiteSymmetry.fromJSON');
  const o = form(cubic.orbit(new Uvw(0, 0, 1))[0]);
  refused(() => OrbitEntry.fromJSON({ ...o, image: { indices: [0.5, 0, 1] } }), TypeError, 'OrbitEntry.fromJSON');
  refused(() => OrbitEntry.fromJSON({ ...o, image: { indices: [0, 0, 1, 0] } }), RangeError, 'OrbitEntry.fromJSON');
  const f = form(cubic.crystalForms()[0]);
  refused(() => CrystalForm.fromJSON({ ...f, millerIndices: { text: 'h,k,l', dimension: 4 } }), RangeError, 'CrystalForm.fromJSON');
  refused(() => CrystalForm.fromJSON({ ...f, millerIndices: 'h,k,l' }), TypeError, 'CrystalForm.fromJSON');
  const e = form(cubic.symmetryDirections()[0].directions[0]);
  refused(() => DirectionElements.fromJSON({ ...e, direction: { indices: [2 ** 53, 0, 0] } }), SymcrysError, 'DirectionElements.fromJSON', 'Overflow');
  refused(() => DirectionElements.fromJSON({ ...e, direction: [1, 0, 0] }), TypeError, 'DirectionElements.fromJSON');
  const p = form(cubic.symmetryDirections()[0]);
  refused(() => SymmetryPosition.fromJSON({ ...p, directions: [{ ...e, hasMirror: 1 }] }), TypeError, 'SymmetryPosition.fromJSON');
  const d = form(OperationDescription.parse('4+_001', 3));
  refused(() => OperationDescription.fromJSON({ ...d, axis: [0, 0, 1] }), TypeError, 'OperationDescription.fromJSON');
  refused(() => OperationDescription.fromJSON({ ...d, axis: { indices: [0, 0, 2 ** 53] } }), SymcrysError, 'OperationDescription.fromJSON', 'Overflow');
});

test('an integer of a JSON form beyond ±(2⁵³ − 1) is an overflow, a negative index out of range', () => {
  const big = 2 ** 53;
  const site = form(cubic.siteSymmetry(new Hkl(0, 0, 1)));
  const entry = form(cubic.orbit(new Uvw(0, 0, 1))[0]);
  const identified = form(cubic.siteSymmetry(new Hkl(0, 0, 1)).pointGroup());
  const crystal = form(cubic.crystalForms()[0]);
  const position = form(cubic.symmetryDirections()[0]);
  const elements = form(cubic.symmetryDirections()[0].directions[0]);
  const overflows = [
    [() => SiteSymmetry.fromJSON({ ...site, multiplicity: big }), 'SiteSymmetry.fromJSON'],
    [() => SiteSymmetry.fromJSON({ ...site, operations: [big, ...site.operations.slice(1)] }), 'SiteSymmetry.fromJSON'],
    [() => SiteSymmetry.fromJSON({ ...site, translations: [[big, 0, 0], ...site.translations.slice(1)] }), 'SiteSymmetry.fromJSON'],
    [() => OrbitEntry.fromJSON({ ...entry, operations: [-big] }), 'OrbitEntry.fromJSON'],
    [() => Identified.fromJSON(CrystalClass, { ...identified, correspondence: [big, ...identified.correspondence.slice(1)] }), 'Identified.fromJSON'],
    [() => CrystalForm.fromJSON({ ...crystal, multiplicity: big }), 'CrystalForm.fromJSON'],
    [() => SymmetryPosition.fromJSON({ ...position, position: big }), 'SymmetryPosition.fromJSON'],
    [() => DirectionElements.fromJSON({ ...elements, rotation: big }), 'DirectionElements.fromJSON'],
  ];
  for (const [f, operation] of overflows) refused(f, SymcrysError, operation, 'Overflow');
  // A negative index or a count below 1 is out of range; a number that is no integer of no type.
  refused(() => OrbitEntry.fromJSON({ ...entry, operations: [-1] }), RangeError, 'OrbitEntry.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...site, multiplicity: 0 }), RangeError, 'SiteSymmetry.fromJSON');
  refused(() => SymmetryPosition.fromJSON({ ...position, position: 0 }), RangeError, 'SymmetryPosition.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...site, multiplicity: 1.5 }), TypeError, 'SiteSymmetry.fromJSON');
  assert.throws(() => CrystalForm.fromJSON({ ...crystal, letter: 'ab' }), {
    name: 'RangeError',
    message: "CrystalForm.fromJSON: letter is 'ab', of 2 characters: it is one",
  });
});
