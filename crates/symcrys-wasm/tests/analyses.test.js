// The analyses of the settings of the point groups (`crates/MAPPING.md`, "Descriptions of
// operations", "Site symmetry, orbits and Wyckoff positions", "Symmetry elements and asymmetric
// units", "Crystal forms and indices"): the descriptions of the operations, the symmetry
// directions, the site symmetry and the orbit of lattice directions and faces with the point group
// of the site, and the crystal forms, with the values that the crate's tests anchor in print (ITA
// 2016 Tables 1.4.2.1–1.4.2.5, 2.1.3.1, 3.2.3.1 and 3.2.3.2), the JSON forms, equality, and the
// refusals of the boundary and of the crate.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  CrystalClass,
  CrystalForm,
  DirectionElements,
  Hkl,
  Identified,
  LinePointGroup,
  MagneticPointGroup,
  OperationDescription,
  OrbitEntry,
  PlaneGroup,
  PlanePointGroup,
  SiteSymmetry,
  SymcrysError,
  SymbolPosition,
  SymbolicDirection,
  Uvw,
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

/** A Seitz symbol as the table writes it, `3^+_{-11-1}`, as symcrys writes it, `3+_-11-1`. */
const seitz = (printed) => printed.replace('^', '').replace(/_\{(.*)\}$/, '_$1');

// ITA 2016 Table 1.4.2.1 (p. 52), in the order of the general position of m-3m: each coordinate
// triplet with its Seitz symbol; No. 32 as its type prints it (the symbol lacks its overbar, an
// erratum of the table).
const CUBIC = `x,y,z=1 -x,-y,z=2_{001} -x,y,-z=2_{010} x,-y,-z=2_{100} z,x,y=3^+_{111} z,-x,-y=3^+_{-11-1}
-z,-x,y=3^+_{1-1-1} -z,x,-y=3^+_{-1-11} y,z,x=3^-_{111} -y,z,-x=3^-_{1-1-1} y,-z,-x=3^-_{-1-11}
-y,-z,x=3^-_{-11-1} y,x,-z=2_{110} -y,-x,-z=2_{1-10} y,-x,z=4^-_{001} -y,x,z=4^+_{001}
x,z,-y=4^-_{100} -x,z,y=2_{011} -x,-z,-y=2_{01-1} x,-z,y=4^+_{100} z,y,-x=4^+_{010} z,-y,x=2_{101}
-z,y,x=4^-_{010} -z,-y,-x=2_{-101} -x,-y,-z=-1 x,y,-z=m_{001} x,-y,z=m_{010} -x,y,z=m_{100}
-z,-x,-y=-3^+_{111} -z,x,y=-3^+_{-11-1} z,x,-y=-3^+_{1-1-1} z,-x,y=-3^+_{-1-11} -y,-z,-x=-3^-_{111}
y,-z,x=-3^-_{1-1-1} -y,z,x=-3^-_{-1-11} y,z,-x=-3^-_{-11-1} -y,-x,z=m_{110} y,x,z=m_{1-10}
-y,x,-z=-4^-_{001} y,-x,-z=-4^+_{001} -x,-z,y=-4^-_{100} x,-z,-y=m_{011} x,z,y=m_{01-1}
-x,z,-y=-4^+_{100} -z,-y,x=-4^+_{010} -z,y,-x=m_{101} z,-y,-x=-4^-_{010} z,y,x=m_{-101}`;

// ITA 2016 Table 1.4.2.2 (p. 52), the hexagonal operations, of the general position of 6/mmm.
const HEXAGONAL = `x,y,z=1 -y,x-y,z=3^+_{001} -x+y,-x,z=3^-_{001} -x,-y,z=2_{001} y,-x+y,z=6^-_{001}
x-y,x,z=6^+_{001} y,x,-z=2_{110} x-y,-y,-z=2_{100} -x,-x+y,-z=2_{010} -y,-x,-z=2_{1-10}
-x+y,y,-z=2_{120} x,x-y,-z=2_{210} -x,-y,-z=-1 y,-x+y,-z=-3^+_{001} x-y,x,-z=-3^-_{001}
x,y,-z=m_{001} -y,x-y,-z=-6^-_{001} -x+y,-x,-z=-6^+_{001} -y,-x,z=m_{110} -x+y,y,z=m_{100}
x,x-y,z=m_{010} y,x,z=m_{1-10} x-y,-y,z=m_{120} -x,-x+y,z=m_{210}`;

// ITA 2016 Table 1.4.2.4 (p. 53), in the order of the general position of p4mm.
const SQUARE = 'x,y=1 -x,-y=2 -y,x=4^+ y,-x=4^- -x,y=m_{10} x,-y=m_{01} y,x=m_{1-1} -y,-x=m_{11}';

/** The pairs of a printed table. */
const pairs = (table) => table.split(/\s+/).map((p) => p.split('='));

test('the descriptions of the operations are the Seitz symbols ITA prints', () => {
  const cases = [
    [CrystalClass.of('m-3m').standardSetting(), CUBIC, 48],
    [CrystalClass.of('6/mmm').standardSetting(), HEXAGONAL, 24],
    [PlanePointGroup.of('4mm').standardSetting(), SQUARE, 8],
  ];
  for (const [setting, table, order] of cases) {
    const operations = setting.operations().map(String);
    const descriptions = setting.describeOperations();
    assert.equal(descriptions.length, order);
    for (const [triplet, symbol] of pairs(table)) {
      const k = operations.indexOf(triplet);
      assert.ok(k >= 0, triplet);
      const expected = triplet === 'z,-x,y' ? '-3+_-1-11' : seitz(symbol);
      assert.equal(String(descriptions[k]), expected, triplet);
    }
  }
  const [, , four] = PlanePointGroup.of('4mm').standardSetting().describeOperations();
  assert.deepEqual([four.kind, four.n, four.axis, four.sense, four.hasTimeReversal], ['Rotation', 4, undefined, 'Plus', false]);
  const m = LinePointGroup.of('m').standardSetting().describeOperations();
  assert.deepEqual(m.map(String), ['1', 'm_1']);
});

test('a description reads back from its Seitz symbol and its JSON form', () => {
  for (const setting of [CrystalClass.of('m-3m').standardSetting(), CrystalClass.of('6/mmm').standardSetting(), PlanePointGroup.of('6mm').standardSetting()]) {
    const dimension = setting.operations()[0].linearPart().length;
    for (const d of setting.describeOperations()) {
      assert.ok(OperationDescription.parse(String(d), dimension).equals(d), String(d));
      assert.ok(OperationDescription.fromJSON(JSON.parse(JSON.stringify(d))).equals(d));
      assert.ok(Object.isFrozen(d));
    }
  }
  const d = OperationDescription.parse('-3+_111', 3);
  assert.deepEqual([d.kind, d.n, d.sense, String(d.axis)], ['Rotoinversion', 3, 'Plus', '[111]']);
  assert.equal(OperationDescription.parse("m'_1-10", 3).hasTimeReversal, true);
  // Descriptions of different dimensions never are equal.
  assert.equal(OperationDescription.parse('1', 1).equals(OperationDescription.parse('1', 2)), false);
});

test('a symbol of no point operation of the dimension is refused', () => {
  // ITA 2016 Tables 1.4.2.1–1.4.2.5: no -1 in the plane, no axis of a rotation in the plane, no
  // rotation without its axis in space.
  throwsKind(() => OperationDescription.parse('-1', 2), 'Parse');
  throwsKind(() => OperationDescription.parse('4+_001', 2), 'Parse');
  throwsKind(() => OperationDescription.parse('4+', 3), 'Parse');
  throwsKind(() => OperationDescription.parse('2_002', 3), 'Parse');
  throwsError(() => OperationDescription.parse('1', 4), RangeError);
  throwsError(() => OperationDescription.parse('1', 1.5), TypeError);
  throwsError(() => OperationDescription.parse(1, 3), TypeError);
  throwsError(() => OperationDescription.fromJSON({ kind: 'Rotation', n: 2, hasTimeReversal: false, dimension: 5 }), RangeError);
  throwsError(() => OperationDescription.fromJSON({ kind: 'Spin', n: 2, hasTimeReversal: false, dimension: 2 }), TypeError);
  throwsError(() => OperationDescription.fromJSON({ kind: 'Rotation', n: 256, hasTimeReversal: false, dimension: 2 }), RangeError);
  throwsError(() => OperationDescription.fromJSON({ kind: 'Rotation', n: 2, axis: { indices: [0, 1] }, hasTimeReversal: false, dimension: 3 }), RangeError);
  throwsError(() => OperationDescription.parse('1', 3).equals('1'), TypeError);
  throwsError(() => Reflect.construct(OperationDescription, [{}]), TypeError);
});

test('the symmetry directions are those of ITA', () => {
  // ITA 2016 Table 2.1.3.1 (p. 151): the tetragonal lattice, [001]; [100], [010]; [1-10], [110];
  // the cubic one, [001], [100], [010]; [111], …; [1-10], …; the plane, Table 2.1.3.1 (two
  // dimensions), the hexagonal lattice [10], [01], [-1-1]; [1-1], [12], [-2-1].
  const tetragonal = CrystalClass.of('4/mmm').standardSetting().symbolPositions();
  assert.deepEqual(tetragonal.map((p) => p.directions.map((e) => String(e.direction()))), [['[001]'], ['[100]', '[010]'], ['[1-10]', '[110]']]);
  assert.deepEqual(tetragonal.map((p) => p.symbol), ['4/m', '2/m', '2/m']);
  assert.deepEqual(tetragonal.map((p) => p.position), [1, 2, 3]);
  assert.deepEqual([tetragonal[0].directions[0].rotation(), tetragonal[0].directions[0].rotoinversion(), tetragonal[0].directions[0].hasMirror()], [4, 4, true]);
  const cubic = CrystalClass.of('m-3m').standardSetting().symbolPositions();
  assert.deepEqual(cubic.map((p) => p.directions.length), [3, 4, 6]);
  assert.equal(String(cubic[1].directions[0].direction()), '[111]');
  const hexagonal = PlanePointGroup.of('6mm').standardSetting().symbolPositions();
  assert.deepEqual(hexagonal.map((p) => p.directions.map((e) => String(e.direction()))), [['[10]', '[01]', '[-1-1]'], ['[1-1]', '[12]', '[-2-1]']]);
  // A triclinic class has none; the class 4 leaves positions 2 and 3 out of its symbol.
  assert.deepEqual(CrystalClass.of('-1').standardSetting().symbolPositions(), []);
  assert.deepEqual(CrystalClass.of('4').standardSetting().symbolPositions().map((p) => p.symbol), ['4', undefined, undefined]);
  // The rotations are of space only.
  throwsError(() => hexagonal[0].directions[0].rotation(), RangeError, 'DirectionElements.rotation: symcrys has this for directions of dimension 3 only, not of dimension 2');
  throwsError(() => hexagonal[0].directions[0].rotoinversion(), RangeError);
});

test('the positions and elements compare field by field and read back from JSON', () => {
  for (const setting of [CrystalClass.of('m-3m').standardSetting(), PlanePointGroup.of('3m').setting(2), LinePointGroup.of('m').standardSetting()]) {
    const positions = setting.symbolPositions();
    for (const p of positions) {
      assert.ok(SymbolPosition.fromJSON(JSON.parse(JSON.stringify(p))).equals(p));
      assert.ok(Object.isFrozen(p) && Object.isFrozen(p.directions));
      for (const e of p.directions) assert.ok(DirectionElements.fromJSON(JSON.parse(JSON.stringify(e))).equals(e));
    }
  }
  const [a, b] = CrystalClass.of('mmm').standardSetting().symbolPositions();
  assert.equal(a.equals(b), false);
  assert.equal(a.directions[0].equals(b.directions[0]), false);
  throwsError(() => DirectionElements.fromJSON({ direction: { indices: [1, 0] }, hasMirror: true, rotation: 2 }), RangeError);
  throwsError(() => DirectionElements.fromJSON({ direction: { indices: [1, 0, 0] }, hasMirror: 'yes' }), TypeError);
  throwsError(() => SymbolPosition.fromJSON({ position: 0, directions: [] }), RangeError);
  throwsError(() => SymbolPosition.fromJSON({ position: 1, directions: 'none' }), TypeError);
  throwsError(() => a.equals({}), TypeError);
});

test('the site symmetry of a face is that of its face form in ITA', () => {
  // ITA 2016 Table 3.2.3.2: the face forms of m-3m (p. 769), the cube {100} of 6 faces, site
  // symmetry 4m.m; the octahedron {111}, 8, .3m; the rhomb-dodecahedron {011}, 12, ..m; of 4/mmm
  // (p. 752) the pinacoid {001}, 2, 4mm; of -42m (p. 751) the prism {110}, 4, ..m.
  const cases = [
    ['m-3m', [1, 0, 0], 6, 8], ['m-3m', [1, 1, 1], 8, 6], ['m-3m', [0, 1, 1], 12, 4],
    ['4/mmm', [0, 0, 1], 2, 8], ['-42m', [1, 1, 0], 4, 2], ['m-3m', [1, 2, 3], 48, 1],
  ];
  for (const [symbol, indices, multiplicity, order] of cases) {
    const setting = CrystalClass.of(symbol).standardSetting();
    const site = setting.siteSymmetry(new Hkl(...indices));
    assert.equal(site.multiplicity, multiplicity);
    assert.equal(site.operations.length, order);
    assert.equal(site.isGeneral, order === 1);
    assert.ok(site.site.equals(new Hkl(...indices)));
    const operations = setting.operations();
    site.group.forEach((op, i) => assert.ok(op.equals(operations[site.operations[i]])));
    assert.deepEqual(site.translations, site.operations.map(() => [0, 0, 0]));
    assert.equal(setting.orbit(new Hkl(...indices)).length, multiplicity);
  }
  // ITA 2016 Table 3.2.3.1 (p. 743): the edge forms of 4mm, the squares (10) and (11) of 4 edges.
  const square = PlanePointGroup.of('4mm').standardSetting();
  assert.deepEqual([square.siteSymmetry(new Hkl(1, 0)).multiplicity, square.siteSymmetry(new Hkl(1, 1)).multiplicity], [4, 4]);
  // The pinacoid of the line m.
  assert.equal(LinePointGroup.of('m').standardSetting().siteSymmetry(new Hkl(1)).multiplicity, 2);
});

test('the orbit of a face is its form, the images in the order of the operations', () => {
  // ITA 2016 Table 3.2.3.2 (p. 752), 4/mmm: the tetragonal prism (100), (-100), (010), (0-10).
  const prism = CrystalClass.of('4/mmm').standardSetting().orbit(new Hkl(1, 0, 0));
  assert.deepEqual(prism.map((e) => String(e.image)), ['(100)', '(-100)', '(010)', '(0-10)']);
  assert.ok(prism.every((e) => e.operations.length === 4));
  // ITA 2016 Table 3.2.3.1 (p. 744), 3m1: the trigon of the edge (10), the edges (1,0), (-1,1),
  // (0,-1) of the indices (hki) without i.
  const trigon = PlanePointGroup.of('3m').standardSetting().orbit(new Hkl(1, 0));
  assert.deepEqual(trigon.map((e) => String(e.image)), ['(10)', '(-11)', '(0-1)']);
  // A lattice direction: [001] of mmm.
  const axis = CrystalClass.of('mmm').standardSetting().orbit(new Uvw(0, 0, 1));
  assert.deepEqual(axis.map((e) => [String(e.image), e.operations]), [['[001]', [0, 1, 6, 7]], ['[00-1]', [2, 3, 4, 5]]]);
  for (const entry of [...prism, ...trigon, ...axis]) {
    assert.ok(OrbitEntry.fromJSON(JSON.parse(JSON.stringify(entry))).equals(entry));
    assert.ok(Object.isFrozen(entry) && Object.isFrozen(entry.operations));
  }
  assert.equal(prism[0].equals(prism[1]), false);
  assert.equal(axis[0].equals(OrbitEntry.fromJSON({ image: { indices: [0, 0, 1] }, imageType: 'Hkl', operations: [0, 1, 6, 7] })), false);
  throwsError(() => OrbitEntry.fromJSON({ image: { indices: [1] }, imageType: 'Point', operations: [] }), TypeError);
  throwsError(() => OrbitEntry.fromJSON({ image: { indices: [1] }, imageType: 'Uvw', operations: [-1] }), RangeError);
});

test('the point group of the site symmetry of a face is identified', () => {
  // The site symmetries of the faces of m-3m (ITA 2016 Table 3.2.3.2, p. 769): 4m.m of {100},
  // .3m of {111}, ..m of {011}, as point groups 4mm, 3m and mm2.
  const setting = CrystalClass.of('m-3m').standardSetting();
  const groups = [[0, 0, 1], [1, 1, 1], [0, 1, 1]].map((h) => setting.siteSymmetry(new Hkl(...h)).pointGroup());
  assert.deepEqual(groups.map((g) => String(g.key())), ['4mm', '3m', 'mm2']);
  assert.ok(groups[0].setting().isStandard());
  assert.deepEqual(groups[0].correspondence().length, 8);
  // The edge (10) of the plane group 4mm keeps one reflection: m of the line.
  const edge = PlanePointGroup.of('4mm').standardSetting().siteSymmetry(new Hkl(1, 0)).pointGroup();
  assert.equal(edge.key(), PlanePointGroup.of('m'));
  // The reflection of the line reverses its direction [1], which keeps the identity only.
  assert.equal(LinePointGroup.of('m').standardSetting().siteSymmetry(new Uvw(1)).pointGroup().key(), LinePointGroup.of('1'));
  for (const g of groups) {
    assert.ok(Identified.fromJSON(CrystalClass, JSON.parse(JSON.stringify(g))).equals(g));
    assert.ok(Object.isFrozen(g));
  }
  assert.equal(groups[0].equals(groups[1]), false);
  throwsError(() => Identified.fromJSON(Uvw, {}), TypeError);
  throwsKind(() => Identified.fromJSON(CrystalClass, { key: 'x', changeFromStandard: {}, correspondence: [] }), 'Parse');
  throwsError(() => groups[0].equals('4mm'), TypeError);
});

test('a site symmetry reads back from its JSON form and compares field by field', () => {
  const s = CrystalClass.of('-42m').standardSetting();
  const face = s.siteSymmetry(new Hkl(1, 1, 0));
  const back = SiteSymmetry.fromJSON(JSON.parse(JSON.stringify(face)));
  assert.ok(back.equals(face));
  assert.equal(String(back.pointGroup().key()), 'm');
  assert.equal(face.equals(s.siteSymmetry(new Uvw(1, 1, 0))), false);
  assert.ok(Object.isFrozen(face) && Object.isFrozen(face.group) && Object.isFrozen(face.translations));
  // A site symmetry read from JSON whose linear parts are no group is refused by the crate.
  const json = JSON.parse(JSON.stringify(face));
  json.group = [{ linear: [[0, 1, 0], [1, 0, 0], [0, 0, 1]] }];
  json.operations = [7];
  json.translations = [[0, 0, 0]];
  throwsKind(() => SiteSymmetry.fromJSON(json).pointGroup(), 'NotGroup');
  throwsError(() => SiteSymmetry.fromJSON({ ...json, siteType: 'Point' }), TypeError);
  throwsError(() => SiteSymmetry.fromJSON({ ...json, multiplicity: 0 }), RangeError);
  throwsError(() => SiteSymmetry.fromJSON({ ...json, isGeneral: 1 }), TypeError);
  throwsError(() => SiteSymmetry.fromJSON({ ...json, translations: [[0.5, 0, 0]] }), TypeError);
  throwsError(() => face.equals([]), TypeError);
});

test('a site that is no direction or face, or of another dimension, is refused', () => {
  const s = CrystalClass.of('4mm').standardSetting();
  throwsKind(() => s.siteSymmetry(new Uvw(0, 0, 0)), 'ZeroVector', { operation: 'Setting.siteSymmetry' });
  throwsKind(() => s.orbit(new Hkl(0, 0, 0)), 'ZeroVector', { operation: 'Setting.orbit' });
  throwsError(() => s.siteSymmetry(new Uvw(1, 0)), RangeError);
  throwsError(() => s.orbit('[100]'), TypeError, 'Setting.orbit: the point must be an array of numbers or Rationals, not string');
  // An image beyond the safe integers is refused as an overflow.
  throwsKind(() => CrystalClass.of('6mm').standardSetting().orbit(new Uvw(2 ** 53 - 1, -1, 0)), 'Overflow', { operation: 'Setting.orbit' });
});

test('the crystal forms are the face forms of ITA', () => {
  // ITA 2016 Table 3.2.3.2: 4/mmm (p. 752) and -42m (p. 751), the forms of each position in
  // printed order, the basic before the limiting ones; the multiplicities of the positions.
  const tetragonal = CrystalClass.of('4/mmm').standardSetting().crystalForms();
  assert.deepEqual(tetragonal.map((f) => [f.letter(), f.multiplicity(), f.formType(), String(f.millerIndices())]), [
    ['g', 16, 'DitetragonalDipyramid', 'h,k,l'], ['f', 8, 'TetragonalDipyramid', 'h,0,l'],
    ['e', 8, 'TetragonalDipyramid', 'h,h,l'], ['d', 8, 'DitetragonalPrism', 'h,k,0'],
    ['c', 4, 'TetragonalPrism', '1,0,0'], ['b', 4, 'TetragonalPrism', '1,1,0'], ['a', 2, 'Pinacoid', '0,0,1'],
  ]);
  assert.equal(tetragonal.at(-1).faceSymmetrySymbol(), '4mm');
  // The face symmetry of each form: the operations that fix its printed first face at general
  // values of its letters, as many as the order of the group over the multiplicity.
  const operations = CrystalClass.of('4/mmm').standardSetting().operations();
  const values = { h: 7, k: 3, l: 1 };
  for (const f of tetragonal) {
    const face = String(f.millerIndices()).split(',').map((x) => values[x] ?? Number(x));
    const fixing = operations
      .map((op, i) => [op.linearPart(), i])
      .filter(([w]) => [0, 1, 2].every((j) => face.reduce((sum, h, i) => sum + h * w[i][j], 0) === face[j]))
      .map(([, i]) => i);
    assert.deepEqual(f.faceSymmetryOperations(), fixing, f.letter());
    assert.equal(fixing.length * f.multiplicity(), 16, f.letter());
  }
  const scalenohedral = CrystalClass.of('-42m').standardSetting().crystalForms();
  assert.deepEqual(scalenohedral.map((f) => [f.letter(), f.isBasic(), f.formType()]), [
    ['d', true, 'TetragonalScalenohedron'], ['d', false, 'DitetragonalPrism'], ['d', false, 'TetragonalDipyramid'],
    ['c', true, 'TetragonalDisphenoid'], ['c', false, 'TetragonalPrism'], ['b', true, 'TetragonalPrism'], ['a', true, 'Pinacoid'],
  ]);
  // The cubic forms of (hhl), told apart by |h| < |l| and |h| > |l| (p. 769).
  assert.deepEqual(CrystalClass.of('m-3m').standardSetting().crystalForms().map((f) => f.formType()), [
    'Hexaoctahedron', 'TetragonTrioctahedron', 'TrigonTrioctahedron', 'Tetrahexahedron', 'RhombDodecahedron', 'Octahedron', 'Cube',
  ]);
  // ITA 2016 Table 3.2.3.1 (p. 743): the edge forms of 2mm, a rhomb and two pairs of parallel
  // edges; on the line, the pinacoid of m.
  assert.deepEqual(PlanePointGroup.of('2mm').standardSetting().crystalForms().map((f) => f.formType()), ['Rhomb', 'PairOfParallelEdges', 'PairOfParallelEdges']);
  assert.deepEqual(LinePointGroup.of('m').standardSetting().crystalForms().map((f) => f.formType()), ['Pinacoid']);
});

test('the crystal form of a face is the listed one, limiting forms included', () => {
  // ITA 2016 Table 3.2.3.2: each form of 4mm (p. 750) and m-3m (p. 769) from a face equivalent to
  // its printed first face, not that face itself; the condition on (hhl) decides 122 and 221.
  const cases = [
    ['4mm', [[-2, 3, 1], [-1, 2, 0], [0, 3, -1], [0, -2, 0], [-1, 1, 2], [1, -1, 0], [0, 0, 3]]],
    ['m-3m', [[3, -1, 2], [2, 1, -1], [2, -1, 2], [1, 0, 2], [0, -1, 1], [2, -2, 2], [0, -3, 0]]],
  ];
  for (const [group, faces] of cases) {
    const setting = CrystalClass.of(group).standardSetting();
    const forms = setting.crystalForms();
    assert.equal(forms.length, faces.length);
    faces.forEach((face, i) => {
      const form = setting.crystalForm(new Hkl(...face));
      assert.ok(form.equals(forms[i]), `${group} ${face}: ${form.formType()}`);
      assert.ok(Object.isFrozen(form));
    });
  }
  assert.equal(PlanePointGroup.of('4mm').standardSetting().crystalForm(new Hkl(2, 1)).formType(), 'Ditetragon');
  assert.equal(LinePointGroup.of('m').standardSetting().crystalForm(new Hkl(-5)).formType(), 'Pinacoid');
  const tetragonal = CrystalClass.of('4mm').standardSetting();
  throwsError(() => tetragonal.crystalForm([2, 1, 0]), TypeError, 'Setting.crystalForm: face must be an instance of Hkl, not an array');
  throwsError(() => tetragonal.crystalForm(new Uvw(2, 1, 0)), TypeError, 'Setting.crystalForm: face must be an instance of Hkl, not an instance of Uvw');
  throwsError(() => tetragonal.crystalForm(new Hkl(2, 1)), RangeError, 'Setting.crystalForm: the face is of dimension 2, and the dimension is 3: pass one of dimension 3');
  throwsKind(() => tetragonal.crystalForm(new Hkl(0, 0, 0)), 'ZeroVector', { operation: 'Setting.crystalForm' });
  throwsError(() => MagneticPointGroup.of('4mm').standardSetting().crystalForm(new Hkl(2, 1, 0)), TypeError, 'Setting.crystalForm: is asked of the settings of a point group without time reversal; this is a setting of the family MagneticPointGroup');
});

test('a crystal form reads back from its JSON form and compares field by field', () => {
  for (const setting of [CrystalClass.of('-43m').standardSetting(), PlanePointGroup.of('6mm').standardSetting(), LinePointGroup.of('1').standardSetting()]) {
    for (const form of setting.crystalForms()) {
      assert.ok(CrystalForm.fromJSON(JSON.parse(JSON.stringify(form))).equals(form));
      assert.ok(Object.isFrozen(form));
    }
  }
  const [a, b] = CrystalClass.of('mmm').standardSetting().crystalForms();
  assert.equal(a.equals(b), false);
  const json = JSON.parse(JSON.stringify(a));
  throwsError(() => CrystalForm.fromJSON({ ...json, formType: 'Square' }), TypeError);
  throwsError(() => CrystalForm.fromJSON({ ...json, letter: 'ab' }), RangeError);
  throwsError(() => CrystalForm.fromJSON({ ...json, multiplicity: 0 }), RangeError);
  throwsError(() => CrystalForm.fromJSON({ ...json, isBasic: 'yes' }), TypeError);
  throwsError(() => CrystalForm.fromJSON({ ...json, faceSymmetryOperations: [] }), RangeError);
  throwsError(() => CrystalForm.fromJSON({ ...json, faceSymmetryOperations: [1, 0] }), RangeError);
  throwsError(() => CrystalForm.fromJSON({ ...json, faceSymmetryOperations: 'all' }), TypeError);
  throwsKind(() => CrystalForm.fromJSON({ ...json, faceSymmetryOperations: [0, 2 ** 53] }), 'Overflow');
  throwsKind(() => CrystalForm.fromJSON({ ...json, millerIndices: { text: 'q', dimension: 3 } }), 'Parse');
  throwsError(() => a.equals(null), TypeError);
});

test('the polar axes and nonpolar directions are those of the orbits', () => {
  const small = [];
  for (let u = 0; u <= 2; u++) for (let v = -2; v <= 2; v++) for (let w = -2; w <= 2; w++) small.push(new Uvw(u, v, w));
  for (const name of ['1', 'm', '2', '-4', '32', '3m', '622', '23', '432', 'm-3m']) {
    for (const setting of CrystalClass.of(name).settings()) {
      const sets = setting.nonpolarDirections().flat();
      for (const d of small.filter((x) => x.indices.some((i) => i !== 0))) {
        const opposite = new Uvw(...d.indices.map((x) => 0 - x));
        const reversed = setting.orbit(d).some((e) => e.image.equals(opposite));
        assert.equal(sets.some((one) => one.contains(d)), reversed, `${setting} ${d}`);
      }
      for (const axis of setting.polarAxes()) assert.ok(!sets.some((one) => one.contains(axis)));
    }
  }
  const plane = PlanePointGroup.of('3m').standardSetting();
  assert.deepEqual(plane.polarAxes(), []);
  assert.deepEqual(plane.nonpolarDirections().map((x) => x.map(String)), [['[10]', '[01]', '[-1-1]']]);
  assert.throws(() => PlaneGroup.of('p2').standardSetting().polarAxes(), (e) => e.constructor === TypeError && e.message.startsWith('Setting.polarAxes: '));
  assert.throws(() => PlaneGroup.of('p2').standardSetting().nonpolarDirections(), (e) => e.constructor === TypeError && e.message.startsWith('Setting.nonpolarDirections: '));
});

test('directions in letters are read, asked and refused', () => {
  const plane = SymbolicDirection.parse('[u2uw]', 3);
  assert.equal(String(plane), '[u,2u,w]');
  assert.ok(plane.equals(SymbolicDirection.parse('[u, 2u, w]', 3)));
  assert.ok(!plane.equals(SymbolicDirection.parse('[u,v]', 2)));
  assert.ok(SymbolicDirection.fromJSON(JSON.parse(JSON.stringify(plane))).equals(plane));
  assert.ok(Object.isFrozen(plane) && Object.isFrozen(plane.coefficients()[0]));
  assert.ok(plane.substitute(new Uvw(1, 5, 3)).equals(new Uvw(1, 2, 3)));
  assert.equal(plane.single(), undefined);
  assert.ok(SymbolicDirection.parse('[-1-10]', 3).contains(new Uvw(2, 2, 0)));
  const kind = (name) => (e) => e instanceof SymcrysError && e.kind === name;
  for (const text of ['[1,v,w]', '[1 u v w]', '[u 2 v w]', '[1uv]']) {
    assert.throws(() => SymbolicDirection.parse(text, 3), kind('Parse'));
  }
  assert.throws(() => SymbolicDirection.parse('[000]', 3), kind('ZeroVector'));
  assert.throws(() => plane.contains(new Uvw(0, 0, 0)), kind('ZeroVector'));
  assert.throws(() => plane.substitute(new Uvw(0, 1, 0)), kind('InvalidInput'));
  assert.throws(() => plane.contains(new Uvw(1, 0)), (e) => e.constructor === RangeError && e.message.startsWith('SymbolicDirection.contains: '));
  assert.throws(() => plane.contains([1, 2, 3]), (e) => e.constructor === TypeError && e.message.startsWith('SymbolicDirection.contains: '));
  assert.throws(() => new SymbolicDirection(), (e) => e.constructor === TypeError && e.message.startsWith('SymbolicDirection: '));
  assert.throws(() => plane.equals('[u,2u,w]'), (e) => e.constructor === TypeError && e.message.startsWith('SymbolicDirection.equals: '));
});
