// The results that the crate makes only itself (`crates/MAPPING.md`, decision 22):
// `SymbolPosition`, `DirectionElements`, `SiteSymmetry`, `OrbitEntry`, `Identified`,
// `CrystalForm`, and `OperationDescription`, whose JSON form holds its dimension. Each `equals`
// compares every field (two values equal but for one field are unequal); each `fromJSON` checks
// the shape and the types of its form, and names itself in every error that leaves it, those of
// the readers of the values it holds included (GUIDE.md §5, "Errors").

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  AffineGroup,
  AffineIdentified,
  AffineOperationDescription,
  AsymmetricUnit,
  BlackWhitePointGroup,
  CartesianGroup,
  CartesianIdentified,
  CartesianOp,
  CrystalClass,
  CrystalForm,
  DirectionElements,
  FamilyGroupMap,
  Hkl,
  Identified,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  MagneticWyckoffPosition,
  OperationDescription,
  OrbitEntry,
  PlaneGroup,
  PlanePointGroup,
  PointGroupMap,
  Rational,
  Setting,
  SiteSymmetry,
  SymcrysError,
  SymmetryElement,
  SymbolPosition,
  SymOp,
  TensorForm,
  TensorProperty,
  Uvw,
  WyckoffDistance,
  WyckoffPosition,
} from 'symcrys';

/** A copy of the JSON form of a value, to change. */
const form = (value) => JSON.parse(JSON.stringify(value));

/** Asserts that `f` throws an error of the class whose message names `operation`, and, for a
 * `SymcrysError`, of the kind with `operation` in its data. */
function refused(f, type, operation, kind) {
  assert.throws(f, (e) => {
    assert.ok(e instanceof type, String(e));
    if (e instanceof SymcrysError) {
      if (kind !== undefined) assert.equal(e.kind, kind, e.message);
      assert.equal(e.data.operation, operation);
      assert.ok(e.message.startsWith(`${operation}: `), e.message);
    } else {
      assert.ok(e.message.startsWith(`${operation}: `), e.message);
    }
    return true;
  });
}

const cubic = CrystalClass.of('m-3m').standardSetting();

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
  const e = cubic.symbolPositions()[0].directions[0];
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
  const p = cubic.symbolPositions()[1];
  const json = form(p);
  assert.ok(SymbolPosition.fromJSON(json).equals(p));
  const changes = [
    { position: 3 }, { symbol: 'm' }, { directions: json.directions.slice(1) },
    { directions: [{ ...json.directions[0], hasMirror: !json.directions[0].hasMirror }, ...json.directions.slice(1)] },
  ];
  for (const change of changes) {
    assert.equal(SymbolPosition.fromJSON({ ...json, ...change }).equals(p), false, JSON.stringify(change));
  }
  const { symbol, ...without } = json;
  assert.equal(SymbolPosition.fromJSON(without).equals(p), false);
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
  // The face (001) of m-3m has the site symmetry 4mm, in its standard setting.
  const g = cubic.siteSymmetry(new Hkl(0, 0, 1)).pointGroup();
  const json = form(g);
  assert.ok(Identified.fromJSON(CrystalClass, json).equals(g));
  const swap = { linear: [[{ numerator: 0, denominator: 1 }, { numerator: 1, denominator: 1 }, { numerator: 0, denominator: 1 }], [{ numerator: 1, denominator: 1 }, { numerator: 0, denominator: 1 }, { numerator: 0, denominator: 1 }], [{ numerator: 0, denominator: 1 }, { numerator: 0, denominator: 1 }, { numerator: 1, denominator: 1 }]], shift: json.changeFromStandard.shift };
  const changes = [{ changeFromStandard: swap }, { correspondence: [...json.correspondence].reverse() }];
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
  const f = CrystalClass.of('4/mmm').standardSetting().crystalForms()[1];
  const json = form(f);
  assert.ok(CrystalForm.fromJSON(json).equals(f));
  const changes = [
    { letter: 'e' }, { multiplicity: 16 }, { faceSymmetrySymbol: 'm..' },
    { faceSymmetryOperations: [0, 1] }, { isBasic: false },
    { formType: 'TetragonalPrism' }, { millerIndices: { text: 'h,h,l', dimension: 3 } },
  ];
  for (const change of changes) {
    assert.equal(CrystalForm.fromJSON({ ...json, ...change }).equals(f), false, JSON.stringify(change));
  }
});

test('the readers refuse forms of different dimensions and values the crate never gives', () => {
  // An order beyond the crate's type, a zero direction; an order of the type is read, as no value
  // of the domain is checked.
  const e = form(cubic.symbolPositions()[0].directions[0]);
  assert.throws(
    () => DirectionElements.fromJSON({ ...e, rotation: 256 }),
    new RangeError('DirectionElements.fromJSON: rotation must be an integer from 0 to 255, not 256'),
  );
  refused(() => DirectionElements.fromJSON({ ...e, rotoinversion: -1 }), RangeError, 'DirectionElements.fromJSON');
  assert.equal(DirectionElements.fromJSON({ ...e, rotation: 5 }).rotation(), 5);
  refused(() => DirectionElements.fromJSON({ ...e, direction: { indices: [0, 0, 0] } }), RangeError, 'DirectionElements.fromJSON');
  // A position of directions of two dimensions.
  const p = form(cubic.symbolPositions()[0]);
  const plane = form(PlanePointGroup.of('4mm').standardSetting().symbolPositions()[0].directions[0]);
  refused(() => SymbolPosition.fromJSON({ ...p, directions: [...p.directions, plane] }), RangeError, 'SymbolPosition.fromJSON');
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
  refused(() => Identified.fromJSON(CrystalClass, { ...g, changeFromStandard: { linear: [[{ numerator: 1, denominator: 1 }]], shift: [{ numerator: 0, denominator: 1 }] } }), RangeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, correspondence: [0, 1] }), RangeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, correspondence: g.correspondence.map(() => 8) }), RangeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(LinePointGroup, g), SymcrysError, 'Identified.fromJSON', 'Parse');
});

test('every reader refuses parts of different dimensions in one text', () => {
  // `${operation}: ${part} is not of the dimension ${n} of ${other}`, in each reader of a form
  // whose parts are of one dimension.
  const p2mg = PlaneGroup.of('p2mg').standardSetting();
  const plane = PlanePointGroup.of('4mm').standardSetting();
  const site = form(cubic.siteSymmetry(new Hkl(0, 0, 1)));
  const position = form(cubic.symbolPositions()[0]);
  const direction = form(plane.symbolPositions()[0].directions[0]);
  const distance = form(p2mg.wyckoffDistances([0.26, 0.3])[0]);
  const unit = form(p2mg.asymmetricUnit());
  const identified = form(cubic.cartesianGroup().pointGroup());
  const wyckoff = form(p2mg.wyckoffPositions()[2]);
  const magnetic = form(MagneticPointGroup.of("4'").standardSetting().wyckoffPositions()[0]);
  const pointGroup = form(cubic.siteSymmetry(new Hkl(0, 0, 1)).pointGroup());
  const spaceGroup = form(new AffineGroup(p2mg.operations()).spaceGroup());
  const description = form(p2mg.describeOperations().find((d) => d.location !== undefined));
  const one = { numerator: 1, denominator: 1 };
  const zero = { numerator: 0, denominator: 1 };
  const change = (n) => ({
    linear: Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? one : zero))),
    shift: Array.from({ length: n }, () => zero),
  });
  for (const [f, message] of [
    [
      () => SiteSymmetry.fromJSON({ ...site, translations: [[0, 0], ...site.translations.slice(1)] }),
      'SiteSymmetry.fromJSON: translation 0 is not of the dimension 3 of site',
    ],
    [
      () => SiteSymmetry.fromJSON({ ...site, group: [{ linear: [[1, 0], [0, 1]] }, ...site.group.slice(1)] }),
      'SiteSymmetry.fromJSON: entry 0 of group is not of the dimension 3 of site',
    ],
    [
      () => SymbolPosition.fromJSON({ ...position, directions: [...position.directions, direction] }),
      `SymbolPosition.fromJSON: direction ${position.directions.length} is not of the dimension 3 of direction 0`,
    ],
    [
      () => WyckoffDistance.fromJSON({ ...distance, point: [0.5] }),
      'WyckoffDistance.fromJSON: point is not of the dimension 2 of position',
    ],
    [
      () => WyckoffPosition.fromJSON({ ...wyckoff, coordinates: [...wyckoff.coordinates, form(cubic.wyckoffPositions()[0].coordinates()[0])] }),
      `WyckoffPosition.fromJSON: entry ${wyckoff.coordinates.length} of coordinates is not of the dimension 2 of entry 0 of coordinates`,
    ],
    [
      () => AsymmetricUnit.fromJSON({ ...unit, vertices: [[zero], ...unit.vertices.slice(1)] }),
      'AsymmetricUnit.fromJSON: vertex 0 is not of the dimension 2 of the coefficients of inequality 0',
    ],
    [
      () => AsymmetricUnit.fromJSON({ ...unit, inequalities: [...unit.inequalities, { coefficients: [1], bound: 0 }] }),
      `AsymmetricUnit.fromJSON: the coefficients of inequality ${unit.inequalities.length} is not of the dimension 2 of the coefficients of inequality 0`,
    ],
    [
      () => AffineOperationDescription.fromJSON({ ...description, location: { linear: [[1]], constant: [zero] } }),
      'AffineOperationDescription.fromJSON: location is not of the dimension 2 of linear',
    ],
    [
      () => CartesianIdentified.fromJSON(CrystalClass, { ...identified, orientation: [[1, 0], [0, 1]] }),
      'CartesianIdentified.fromJSON: orientation is not of the dimension 3 of the family',
    ],
    [
      () => Identified.fromJSON(CrystalClass, { ...pointGroup, changeFromStandard: change(2) }),
      'Identified.fromJSON: changeFromStandard is not of the dimension 3 of the family',
    ],
    [
      () => AffineIdentified.fromJSON(PlaneGroup, { ...spaceGroup, changeFromStandard: change(3) }),
      'AffineIdentified.fromJSON: changeFromStandard is not of the dimension 2 of the family',
    ],
  ]) {
    assert.throws(f, new RangeError(message));
  }
  // A magnetic Wyckoff position: a moment of another dimension than the coordinates.
  const moments = magnetic.moments.map(() => [[1, 0], [0, 1]]);
  assert.throws(
    () => MagneticWyckoffPosition.fromJSON({ ...magnetic, moments }),
    new RangeError('MagneticWyckoffPosition.fromJSON: moment 0 is not of the dimension 3 of coordinates'),
  );
});

test('the readers refuse lists without entries or of other counts, and parts of no dimension', () => {
  const p2mg = PlaneGroup.of('p2mg').standardSetting();
  const unit = form(p2mg.asymmetricUnit());
  const wyckoff = form(p2mg.wyckoffPositions()[2]);
  const magnetic = form(MagneticPointGroup.of("4'").standardSetting().wyckoffPositions()[0]);
  const n = magnetic.coordinates.length;
  for (const [f, message] of [
    [() => WyckoffPosition.fromJSON({ ...wyckoff, coordinates: [] }), 'WyckoffPosition.fromJSON: coordinates holds at least one entry'],
    [() => AsymmetricUnit.fromJSON({ ...unit, inequalities: [] }), 'AsymmetricUnit.fromJSON: inequalities holds at least one entry'],
    [
      () => AsymmetricUnit.fromJSON({ ...unit, inequalities: [{ coefficients: [1, 0, 0, 0], bound: 0 }, ...unit.inequalities.slice(1)] }),
      'AsymmetricUnit.fromJSON: there are 4 entries in the coefficients of inequality 0, and the crate computes in 1, 2 and 3 dimensions: pass 1, 2 or 3 entries, one per axis',
    ],
    [
      () => MagneticWyckoffPosition.fromJSON({ ...magnetic, moments: [...magnetic.moments, magnetic.moments[0]] }),
      `MagneticWyckoffPosition.fromJSON: moments holds one moment per entry of coordinates, ${n}, not ${n + 1}`,
    ],
  ]) {
    assert.throws(f, new RangeError(message));
  }
});

test('a reader of a family refuses a class of keys of another family in one text', () => {
  const g = form(cubic.siteSymmetry(new Hkl(0, 0, 1)).pointGroup());
  const point = 'CrystalClass, MagneticPointGroup, PlanePointGroup, LinePointGroup';
  const affine = 'PlaneGroup, FriezeGroup, LineGroup';
  for (const [f, message] of [
    [() => Identified.fromJSON(PlaneGroup, g), `Identified.fromJSON: the class of keys is one of ${point}, not PlaneGroup`],
    [
      () => CartesianIdentified.fromJSON(LineGroup, g),
      `CartesianIdentified.fromJSON: the class of keys is one of ${point}, not LineGroup`,
    ],
    [() => AffineIdentified.fromJSON(CrystalClass, g), `AffineIdentified.fromJSON: the class of keys is one of ${affine}, not CrystalClass`],
    [() => FamilyGroupMap.fromJSON(PlaneGroup, {}), 'FamilyGroupMap.fromJSON: the class of keys is one of CrystalClass, not PlaneGroup'],
    [
      () => Setting.parse(BlackWhitePointGroup, "4'"),
      `Setting.parse: the class of keys is one of ${point}, ${affine}, not BlackWhitePointGroup`,
    ],
    [
      () => Setting.fromJSON(BlackWhitePointGroup, "4'"),
      `Setting.fromJSON: the class of keys is one of ${point}, ${affine}, not BlackWhitePointGroup`,
    ],
    [() => Setting.parse(Setting, 'm'), 'Setting.parse: the class of keys must be a class of keys, such as CrystalClass, not function'],
  ]) {
    assert.throws(f, new TypeError(message));
  }
});

test('every reader names itself in the errors of the values it holds', () => {
  // The reader of a value held, its key, its setting, its change, its indices or its operation
  // refuses it; the error names the reader the caller called.
  const g = form(cubic.siteSymmetry(new Hkl(0, 0, 1)).pointGroup());
  refused(() => Identified.fromJSON(CrystalClass, { ...g, key: 3 }), TypeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, changeFromStandard: 'P' }), TypeError, 'Identified.fromJSON');
  refused(() => Identified.fromJSON(CrystalClass, { ...g, changeFromStandard: { linear: [[{ numerator: 1, denominator: 0 }]], shift: [] } }), SymcrysError, 'Identified.fromJSON', 'DivisionByZero');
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
  const e = form(cubic.symbolPositions()[0].directions[0]);
  refused(() => DirectionElements.fromJSON({ ...e, direction: { indices: [2 ** 53, 0, 0] } }), SymcrysError, 'DirectionElements.fromJSON', 'Overflow');
  refused(() => DirectionElements.fromJSON({ ...e, direction: [1, 0, 0] }), TypeError, 'DirectionElements.fromJSON');
  const p = form(cubic.symbolPositions()[0]);
  refused(() => SymbolPosition.fromJSON({ ...p, directions: [{ ...e, hasMirror: 1 }] }), TypeError, 'SymbolPosition.fromJSON');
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
  const position = form(cubic.symbolPositions()[0]);
  const elements = form(cubic.symbolPositions()[0].directions[0]);
  const overflows = [
    [() => SiteSymmetry.fromJSON({ ...site, multiplicity: big }), 'SiteSymmetry.fromJSON'],
    [() => SiteSymmetry.fromJSON({ ...site, operations: [big, ...site.operations.slice(1)] }), 'SiteSymmetry.fromJSON'],
    [() => SiteSymmetry.fromJSON({ ...site, translations: [[big, 0, 0], ...site.translations.slice(1)] }), 'SiteSymmetry.fromJSON'],
    [() => OrbitEntry.fromJSON({ ...entry, operations: [-big] }), 'OrbitEntry.fromJSON'],
    [() => Identified.fromJSON(CrystalClass, { ...identified, correspondence: [big, ...identified.correspondence.slice(1)] }), 'Identified.fromJSON'],
    [() => CrystalForm.fromJSON({ ...crystal, multiplicity: big }), 'CrystalForm.fromJSON'],
    [() => SymbolPosition.fromJSON({ ...position, position: big }), 'SymbolPosition.fromJSON'],
    [() => DirectionElements.fromJSON({ ...elements, rotation: big }), 'DirectionElements.fromJSON'],
  ];
  for (const [f, operation] of overflows) refused(f, SymcrysError, operation, 'Overflow');
  // A negative index or a count below 1 is out of range; a number that is no integer of no type.
  refused(() => OrbitEntry.fromJSON({ ...entry, operations: [-1] }), RangeError, 'OrbitEntry.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...site, multiplicity: 0 }), RangeError, 'SiteSymmetry.fromJSON');
  refused(() => SymbolPosition.fromJSON({ ...position, position: 0 }), RangeError, 'SymbolPosition.fromJSON');
  refused(() => SiteSymmetry.fromJSON({ ...site, multiplicity: 1.5 }), TypeError, 'SiteSymmetry.fromJSON');
  assert.throws(() => CrystalForm.fromJSON({ ...crystal, letter: 'ab' }), {
    name: 'RangeError',
    message: "CrystalForm.fromJSON: letter must be one character, not 'ab' of 2",
  });
});

/** A copy of the JSON form `json` with a hole, an index at which nothing is written, before the
 * entries of the array at `path`. */
function withHole(json, path) {
  const copy = form(json);
  let array = copy;
  for (const key of path) array = array[key];
  array.unshift(undefined);
  delete array[0];
  assert.ok(!(0 in array));
  return copy;
}

test('a hole in a list of a JSON form is refused as undefined, naming the reader', () => {
  // The iterating methods of arrays skip holes: every list is read by index.
  const p2mg = PlaneGroup.of('p2mg').standardSetting();
  const point = [new Rational(1, 4), new Rational(1, 3)];
  const op = SymOp.parse('x,y', { affine: true });
  const cases = [
    [() => AffineGroup.fromJSON({ operations: [, op.toJSON()] }), 'AffineGroup.fromJSON: the JSON form of SymOp is an object { linear, translation?, timeReversal? }, not undefined'],
    [() => PointGroupMap.fromJSON({ group: [, op.toJSON()] }), 'PointGroupMap.fromJSON: the JSON form of SymOp is an object { linear, translation?, timeReversal? }, not undefined'],
    [() => CartesianGroup.fromJSON({ operations: [, { matrix: [[1]] }] }), 'CartesianGroup.fromJSON: the JSON form of CartesianOp is an object { matrix, timeReversal? }, not undefined'],
    [() => SiteSymmetry.fromJSON(withHole(p2mg.siteSymmetry(point), ['group'])), 'SiteSymmetry.fromJSON: the JSON form of SymOp is an object { linear, translation?, timeReversal? }, not undefined'],
    [() => SiteSymmetry.fromJSON(withHole(p2mg.siteSymmetry(point), ['operations'])), 'SiteSymmetry.fromJSON: entry 0 of operations must be a number, not undefined'],
    [() => SiteSymmetry.fromJSON(withHole(p2mg.siteSymmetry(point), ['translations'])), 'SiteSymmetry.fromJSON: translation 0 must be an array of integers, not undefined'],
    [() => SiteSymmetry.fromJSON(withHole(p2mg.siteSymmetry(point), ['site'])), 'SiteSymmetry.fromJSON: the coordinates of site must be all numbers or all JSON forms of Rationals'],
    [() => OrbitEntry.fromJSON(withHole(p2mg.orbit(point)[0], ['operations'])), 'OrbitEntry.fromJSON: entry 0 of operations must be a number, not undefined'],
    [() => OrbitEntry.fromJSON(withHole(p2mg.orbit(point)[0], ['image'])), 'OrbitEntry.fromJSON: the coordinates of image must be all numbers or all JSON forms of Rationals'],
    [() => WyckoffPosition.fromJSON(withHole(p2mg.wyckoffPositions()[2], ['coordinates'])), 'WyckoffPosition.fromJSON: the JSON form of Coordinates is an object { linear, constant }, not undefined'],
    [() => WyckoffPosition.fromJSON(withHole(p2mg.wyckoffPositions()[2], ['siteSymmetryOperations'])), 'WyckoffPosition.fromJSON: entry 0 of siteSymmetryOperations must be a number, not undefined'],
    [() => WyckoffDistance.fromJSON({ ...form(p2mg.wyckoffDistances([0.26, 0.3])[0]), point: [, 0.3] }), 'WyckoffDistance.fromJSON: the coordinates of point must be all numbers or all JSON forms of Rationals'],
    [() => SymmetryElement.fromJSON(withHole(p2mg.symmetryElements()[0], ['location', 'constant'])), 'SymmetryElement.fromJSON: entry 0 of constant must be a Rational, an object of a numerator and a denominator, not undefined'],
    [() => AsymmetricUnit.fromJSON(withHole(p2mg.asymmetricUnit(), ['inequalities'])), 'AsymmetricUnit.fromJSON: the JSON form of Inequality is an object { coefficients, bound }, not undefined'],
    [() => AsymmetricUnit.fromJSON(withHole(p2mg.asymmetricUnit(), ['vertices'])), 'AsymmetricUnit.fromJSON: a vertex must be an array, not undefined'],
    [() => AsymmetricUnit.fromJSON(withHole(p2mg.asymmetricUnit(), ['directions'])), 'AsymmetricUnit.fromJSON: a direction must be an array of integers, not undefined'],
    [() => AsymmetricUnit.fromJSON(withHole(p2mg.asymmetricUnit(), ['facets'])), 'AsymmetricUnit.fromJSON: the JSON form of Facet is an object { inequality, vertices }, not undefined'],
    [() => TensorForm.fromJSON(withHole(cubic.tensorForm(TensorProperty.spec('Piezoelectric')), ['parameters'])), 'TensorForm.fromJSON: parameter 0 must be an array of indices, not undefined'],
    [() => TensorForm.fromJSON(withHole(cubic.tensorForm(TensorProperty.spec('Piezoelectric')), ['basis'])), 'TensorForm.fromJSON: basis must be an array of rows of numbers, not an array'],
    [() => CartesianIdentified.fromJSON(CrystalClass, withHole(cubic.cartesianGroup().pointGroup(), ['orientation'])), 'CartesianIdentified.fromJSON: orientation must be an array of rows of numbers, not an array'],
    [() => CartesianIdentified.fromJSON(CrystalClass, withHole(cubic.cartesianGroup().pointGroup(), ['correspondence'])), 'CartesianIdentified.fromJSON: entry 0 of correspondence must be a number, not undefined'],
  ];
  for (const [f, message] of cases) assert.throws(f, (e) => e instanceof TypeError && e.message === message, message);
  assert.throws(
    () => AffineOperationDescription.fromJSON({ ...form(p2mg.describeOperations()[3]), intrinsicTranslation: [, { numerator: 1, denominator: 2 }] }),
    (e) => e instanceof TypeError && e.message === 'AffineOperationDescription.fromJSON: the JSON form of Rational is an object { numerator, denominator }, not undefined',
  );
});

test('null for an optional field of a JSON form is refused, as the constructors refuse it', () => {
  const cases = [
    [() => SymOp.fromJSON({ linear: [[1]], translation: null }), 'SymOp.fromJSON: the translation part of the JSON form must be an array, not null'],
    [() => SymOp.fromJSON({ linear: [[1]], timeReversal: null }), 'SymOp.fromJSON: the time reversal of the JSON form must be a boolean, not null'],
    [() => new SymOp([[1]], null), 'SymOp: the translation part of the operation must be an array, not null'],
    [() => CartesianOp.fromJSON({ matrix: [[1]], timeReversal: null }), 'CartesianOp.fromJSON: the time reversal of the JSON form must be a boolean, not null'],
    [() => new CartesianOp([[1]], { timeReversal: null }), 'CartesianOp: the time reversal of the operation must be a boolean, not null'],
    [() => OperationDescription.fromJSON({ kind: 'Rotation', n: 2, sense: null, hasTimeReversal: false, dimension: 2 }), 'OperationDescription.fromJSON: sense must be a string, not null'],
    [() => OperationDescription.fromJSON({ kind: 'Rotation', n: 2, axis: null, hasTimeReversal: false, dimension: 3 }), 'OperationDescription.fromJSON: the JSON form of Uvw is an object { indices }, not null'],
  ];
  // Nested: the time reversal of an operation of the group of a site symmetry.
  const site = form(MagneticPointGroup.of("2'").standardSetting().siteSymmetry(new Uvw(0, 0, 1)));
  site.group[0].timeReversal = null;
  cases.push([() => SiteSymmetry.fromJSON(site), 'SiteSymmetry.fromJSON: the time reversal of the JSON form must be a boolean, not null']);
  for (const [f, message] of cases) assert.throws(f, (e) => e instanceof TypeError && e.message === message, message);
});

test('the readers check the range of the type of n, no value of the domain, and indices ascending', () => {
  const p4mm = PlaneGroup.of('p4mm').standardSetting();
  const element = form(p4mm.symmetryElements().find((e) => e.kind === 'Rotation' && e.n === 4));
  assert.ok(SymmetryElement.fromJSON(element).equals(SymmetryElement.fromJSON(element)));
  assert.equal(SymmetryElement.fromJSON({ ...element, n: 5 }).n, 5);
  assert.throws(
    () => SymmetryElement.fromJSON({ ...element, n: 256 }),
    new RangeError('SymmetryElement.fromJSON: n must be an integer from 0 to 255, not 256'),
  );
  assert.throws(
    () => SymmetryElement.fromJSON({ ...element, n: -1 }),
    new RangeError('SymmetryElement.fromJSON: n must be an integer from 0 to 255, not -1'),
  );
  // The one check of an integer of 8 bits, in the native module: its type and its overflow too;
  // the native module reads the n of an element that it checked as the layer wrote it.
  assert.throws(() => SymmetryElement.fromJSON({ ...element, n: 0.5 }), new TypeError('SymmetryElement.fromJSON: n must be an integer, not 0.5'));
  refused(() => SymmetryElement.fromJSON({ ...element, n: 2 ** 60 }), SymcrysError, 'SymmetryElement.fromJSON', 'Overflow');
  assert.equal(SymmetryElement.fromJSON({ ...element, n: 255 }).dimension(), 0);
  assert.equal(SymmetryElement.fromJSON(element).dimension(), 0);
  // The crate gives the indices of the operations of a site symmetry and of an entry of an orbit,
  // and the vertices of a facet, ascending.
  const site = form(CrystalClass.of('mm2').standardSetting().siteSymmetry(new Uvw(0, 0, 1)));
  const reversed = { ...site, operations: [...site.operations].reverse(), group: [...site.group].reverse() };
  assert.throws(
    () => SiteSymmetry.fromJSON(reversed),
    new RangeError('SiteSymmetry.fromJSON: operations must be ascending, each index once'),
  );
  const entry = form(CrystalClass.of('mm2').standardSetting().orbit(new Uvw(1, 0, 0))[0]);
  assert.deepEqual(entry.operations, [0, 2]);
  assert.throws(
    () => OrbitEntry.fromJSON({ ...entry, operations: [2, 0] }),
    new RangeError('OrbitEntry.fromJSON: operations must be ascending, each index once'),
  );
  const unit = form(PlaneGroup.of('p2mm').standardSetting().asymmetricUnit());
  const facets = unit.facets.map((f, i) => (i === 0 ? { ...f, vertices: [...f.vertices].reverse() } : f));
  assert.throws(
    () => AsymmetricUnit.fromJSON({ ...unit, facets }),
    new RangeError('AsymmetricUnit.fromJSON: the vertices of a facet must be ascending, each index once'),
  );
});

test('a field that its kind has or has not is refused as the fault is', () => {
  const rotation = form(PlaneGroup.of('p2mm').standardSetting().describeOperations()[1]);
  assert.equal(rotation.kind, 'Rotation');
  assert.throws(
    () => AffineOperationDescription.fromJSON({ ...rotation, location: undefined }),
    new RangeError('AffineOperationDescription.fromJSON: location is missing: an operation of the kind Rotation has one'),
  );
  const zero = { numerator: 0, denominator: 1 };
  assert.throws(
    () => AffineOperationDescription.fromJSON({ ...rotation, translation: [zero, zero] }),
    new RangeError('AffineOperationDescription.fromJSON: translation is given, but an operation of the kind Rotation has none'),
  );
});

test('the integers, indices and letters of a JSON form are refused in the voice of the language', () => {
  const position = form(PlaneGroup.of('p2mm').standardSetting().wyckoffPositions()[0]);
  assert.throws(
    () => WyckoffPosition.fromJSON({ ...position, multiplicity: 0 }),
    new RangeError('WyckoffPosition.fromJSON: multiplicity is 0, below every number counted from 1'),
  );
  assert.throws(
    () => WyckoffPosition.fromJSON({ ...position, letter: 'ab' }),
    new RangeError("WyckoffPosition.fromJSON: letter must be one character, not 'ab' of 2"),
  );
  assert.throws(
    () => WyckoffPosition.fromJSON({ ...position, letter: '' }),
    new RangeError("WyckoffPosition.fromJSON: letter must be one character, not '' of 0"),
  );
  const unit = form(PlaneGroup.of('p2mm').standardSetting().asymmetricUnit());
  assert.throws(
    () => AsymmetricUnit.fromJSON({ ...unit, facets: [{ inequality: 99, vertices: [0] }] }),
    new RangeError('AsymmetricUnit.fromJSON: the inequality of a facet must be below 4, the number of the entries it indexes, not 99'),
  );
});

test('a point of a JSON form is read by one reader, in every reader of a point', () => {
  const p2mg = PlaneGroup.of('p2mg').standardSetting();
  const site = form(p2mg.siteSymmetry([0.25, 0.3]));
  const distance = form(p2mg.wyckoffDistances([0.26, 0.3])[0]);
  const half = { numerator: 1, denominator: 2 };
  for (const [reader, name, json] of [
    [(p) => SiteSymmetry.fromJSON({ ...site, site: p }), 'site', site],
    [(p) => WyckoffDistance.fromJSON({ ...distance, point: p }), 'point', distance],
  ]) {
    const operation = json === site ? 'SiteSymmetry.fromJSON' : 'WyckoffDistance.fromJSON';
    assert.throws(() => reader(0.5), new TypeError(`${operation}: ${name} must be an array of coordinates, numbers or JSON forms of Rationals, not number`));
    assert.throws(() => reader([0.5, half]), new TypeError(`${operation}: the coordinates of ${name} must be all numbers or all JSON forms of Rationals`));
    assert.throws(() => reader([0.5, Infinity]), new RangeError(`${operation}: a coordinate of ${name} is not finite`));
    assert.throws(() => reader([0, 0, 0, 0]), new RangeError(`${operation}: there are 4 entries in ${name}, and the crate computes in 1, 2 and 3 dimensions: pass 1, 2 or 3 entries, one per axis`));
  }
});

test('the rows of a JSON form are read by one reader', () => {
  const identified = form(new CartesianGroup([new CartesianOp([[1, 0], [0, -1]])]).pointGroup());
  assert.throws(
    () => CartesianIdentified.fromJSON(PlanePointGroup, { ...identified, orientation: [[1, 0], [0, NaN]] }),
    new RangeError('CartesianIdentified.fromJSON: an entry of orientation is not finite'),
  );
  assert.throws(
    () => CartesianIdentified.fromJSON(PlanePointGroup, { ...identified, orientation: [[1, 0], 'x'] }),
    new TypeError('CartesianIdentified.fromJSON: orientation must be an array of rows of numbers, not an array'),
  );
  const tensorForm = form(cubic.tensorForm(TensorProperty.spec('Pyroelectric')));
  assert.throws(
    () => TensorForm.fromJSON({ ...tensorForm, basis: [[Infinity, 0, 0]] }),
    new RangeError('TensorForm.fromJSON: an entry of basis is not finite'),
  );
  assert.throws(
    () => TensorForm.fromJSON({ ...tensorForm, basis: [[1, 0]] }),
    new RangeError('TensorForm.fromJSON: each row of basis has 3 numbers, one per component'),
  );
});

test('a member in a JSON form is read by its name in the native module, in one text', () => {
  const p2mg = PlaneGroup.of('p2mg').standardSetting();
  const element = form(p2mg.symmetryElements()[0]);
  assert.throws(
    () => SymmetryElement.fromJSON({ ...element, kind: 'Axis' }),
    new TypeError(
      "SymmetryElement.fromJSON: kind must be a member of SymmetryElementKind, one of Mirror, Glide, Rotation, Screw, Rotoinversion, Centre, not 'Axis'",
    ),
  );
  assert.throws(() => SymmetryElement.fromJSON({ ...element, kind: 1 }), new TypeError('SymmetryElement.fromJSON: kind must be a string, not number'));
  const description = form(p2mg.describeOperations()[1]);
  assert.throws(
    () => AffineOperationDescription.fromJSON({ ...description, kind: 'Turn' }),
    (e) => e instanceof TypeError && e.message.startsWith("AffineOperationDescription.fromJSON: kind must be a member of AffineOperationKind, one of Identity, ") && e.message.endsWith(", not 'Turn'"),
  );
  // The kind of a crystal form by the type of its dimension.
  const face = form(cubic.crystalForms()[0]);
  assert.throws(
    () => CrystalForm.fromJSON({ ...face, formType: 'Edge' }),
    (e) => e instanceof TypeError && e.message.startsWith('CrystalForm.fromJSON: formType must be a member of CrystalFormType, one of ') && e.message.endsWith(", not 'Edge'"),
  );
  const pedion = form(LinePointGroup.of('m').standardSetting().crystalForms()[0]);
  assert.equal(CrystalForm.fromJSON(pedion).formType(), pedion.formType);
  assert.throws(
    () => CrystalForm.fromJSON({ ...pedion, formType: 'Cube' }),
    new TypeError("CrystalForm.fromJSON: formType must be a member of LineCrystalFormType, one of Pedion, Pinacoid, not 'Cube'"),
  );
  const tensorForm = form(cubic.tensorForm(TensorProperty.spec('Gyrotropic')));
  assert.throws(
    () => TensorForm.fromJSON({ ...tensorForm, rank: 'Five' }),
    new TypeError("TensorForm.fromJSON: rank must be a member of TensorRank, one of Zero, One, Two, Three, Four, not 'Five'"),
  );
  // The class of a direction in a JSON form names a class of the package, no member of the crate.
  const site = form(cubic.siteSymmetry(new Hkl(1, 0, 0)));
  assert.throws(
    () => SiteSymmetry.fromJSON({ ...site, siteType: 'Point' }),
    new TypeError("SiteSymmetry.fromJSON: siteType must be 'Uvw' or 'Hkl', or absent for a point, not 'Point'"),
  );
});
