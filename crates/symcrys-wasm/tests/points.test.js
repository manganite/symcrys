// The questions of points of a setting (`crates/MAPPING.md`, "Site symmetry, orbits and Wyckoff
// positions"): the Wyckoff positions, the site symmetry and the orbit of exact points and of
// points in floating point, with the point group of the site, the Wyckoff position of a point and
// the Wyckoff distances, under the groups with translations against the "Positions" of ITA 2016
// Chapter 2.2 (pp. 176–192), ITC Vol. E Part 2 (pp. 32–38) and Litvin 2007 (Table 3-1D), which
// `print.js` holds, and under the point groups against ITA 2016 Tables 3.2.3.1 and 3.2.3.2; the
// JSON forms, equality, and the refusals of the boundary and of the crate.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  Coordinates,
  CrystalClass,
  FriezeGroup,
  Hkl,
  LatticeBasis,
  LineGroup,
  LinePointGroup,
  OrbitEntry,
  PlaneGroup,
  PlanePointGroup,
  Rational,
  SiteSymmetry,
  SymcrysError,
  SymOp,
  Uvw,
  WyckoffDistance,
  WyckoffPosition,
} from 'symcrys';
import {
  CLASS_POSITIONS,
  FRIEZE_GROUPS,
  LINE_GROUPS,
  PLANE_GROUPS,
  PLANE_POINT_POSITIONS,
  groups,
  pointPositions,
  siteSymmetryGroup,
} from './print.js';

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

/** The exact point of a text of fractions, `1/2,0`. */
const point = (text) => text.split(',').map((x) => Rational.parse(x));

/** A point as text, its coordinates written as the crate writes rationals. */
const written = (p) => p.map(String).join(',');

const FAMILIES = [
  [PlaneGroup, groups(PLANE_GROUPS), PlanePointGroup],
  [FriezeGroup, groups(FRIEZE_GROUPS), PlanePointGroup],
  [LineGroup, groups(LINE_GROUPS), LinePointGroup],
];

/** The centring translations of a group, (0, …, 0) first. */
function centrings(key) {
  const zero = key.standardSetting().operations()[0].translationPart().map(() => Rational.ZERO);
  return [zero, ...(key instanceof PlaneGroup ? key.centringTranslations() : [])];
}

/** The text of a point, of exact coordinates `p` and a translation `t`, modulo the periodic
 * coordinates: all of them for a plane or line group, x for a frieze group; to 10⁻⁹ (the
 * coordinates are small fractions). */
function reduced(p, key, t = p.map(() => Rational.ZERO)) {
  const periodic = key instanceof FriezeGroup ? 1 : p.length;
  return p
    .map((x, i) => {
      const v = x.toNumber() + t[i].toNumber();
      const r = i < periodic ? v - Math.floor(v) : v;
      return (Math.round(r * 1e9) / 1e9).toString();
    })
    .join(',');
}

test('the Wyckoff positions are those printed', () => {
  for (const [type, printed] of FAMILIES) {
    for (const g of printed) {
      const positions = type.of(g.symbol).standardSetting().wyckoffPositions();
      const found = positions.map((p) => ({
        multiplicity: p.multiplicity(),
        letter: p.letter(),
        site: p.siteSymmetrySymbol(),
        coordinates: p.coordinates().map(String),
      }));
      assert.deepEqual(found, g.positions, g.symbol);
      for (const p of positions) {
        assert.ok(p instanceof WyckoffPosition && Object.isFrozen(p) && Object.isFrozen(p.coordinates()));
        assert.ok(p.coordinates().every((c) => c instanceof Coordinates));
        assert.ok(p.siteSymmetryOperations().includes(0));
      }
    }
  }
});

test('the site symmetry of a special position is printed, with its point group', () => {
  for (const [type, printed, pointType] of FAMILIES) {
    for (const g of printed) {
      const s = type.of(g.symbol).standardSetting();
      const order = s.operations().length;
      for (const position of g.positions) {
        const [first] = position.coordinates;
        // The positions without a parameter: their first point, exact.
        if (/[xyz]/.test(first)) continue;
        const site = s.siteSymmetry(point(first));
        assert.ok(site instanceof SiteSymmetry);
        assert.equal(written(site.site), first);
        // The multiplicity in the cell, the centring included.
        assert.equal(site.multiplicity, position.multiplicity, `${g.symbol} ${position.letter}`);
        assert.equal(site.operations.length * site.multiplicity, order);
        assert.equal(site.isGeneral, false);
        assert.equal(site.group.length, site.operations.length);
        // Each operation of the site-symmetry group fixes the point: (W, w + t) x = x.
        for (const op of site.group) assert.equal(written(op.point(site.site)), first);
        assert.equal(s.wyckoffPosition(point(first)).letter(), position.letter);
        assert.equal(site.pointGroup().key(), pointType.of(siteSymmetryGroup(position.site)), `${g.symbol} ${position.letter}`);
      }
    }
  }
});

test('the Wyckoff position of a Cartesian direction is that of the points on it', () => {
  // The first coordinates of every position but the origin, with values that leave them general, as
  // a direction of the basis of the setting, for the printed positions of the point groups.
  const values = [0.3, 0.17, 0.71];
  let compared = 0;
  for (const setting of [...CrystalClass.ALL, ...PlanePointGroup.ALL, ...LinePointGroup.ALL].flatMap((k) => k.settings())) {
    const basis = setting.latticeBasis();
    for (const position of setting.wyckoffPositions()) {
      const { linear } = position.coordinates()[0];
      const x = linear.map((row) => row.reduce((s, c, i) => s + c * values[i], 0));
      if (x.every((v) => v === 0)) continue;
      const found = setting.cartesianWyckoffPosition(basis.direction(x));
      assert.ok(found.equals(position), `${setting} ${position.letter()}`);
      compared += 1;
    }
  }
  assert.ok(compared > 150, String(compared));
  // Near the tolerance the distance of the unit vector decides, not the coordinates.
  const cubic = CrystalClass.of('m-3m').standardSetting();
  const pole = [0.390524, 0.650873, 0.651042];
  const options = { tolerance: 1e-4 };
  assert.equal(cubic.cartesianGroup().siteSymmetry(pole, options).operations.length, 1);
  assert.equal(cubic.cartesianWyckoffPosition(pole, options).siteSymmetrySymbol(), '1');
  assert.equal(cubic.wyckoffPosition(pole, options).siteSymmetrySymbol(), '..m');
  const operation = 'Setting.cartesianWyckoffPosition';
  throwsKind(() => cubic.cartesianWyckoffPosition([0, 0, 0]), 'ZeroVector', { operation });
  throwsKind(() => cubic.cartesianWyckoffPosition([0, NaN, 0]), 'NotFinite', { operation });
  throwsKind(() => cubic.cartesianWyckoffPosition([0, 0, 1], { tolerance: 1 }), 'InvalidTolerance');
  assert.throws(() => cubic.cartesianWyckoffPosition([0, 1]), RangeError);
  assert.throws(() => cubic.cartesianWyckoffPosition(new Uvw(0, 0, 1)), TypeError);
  assert.throws(() => PlaneGroup.of('p2').standardSetting().cartesianWyckoffPosition([0, 1]), TypeError);
});

test('the orbit of a special position is its coordinates, with the centring', () => {
  for (const [type, printed] of FAMILIES) {
    for (const g of printed) {
      const key = type.of(g.symbol);
      const s = key.standardSetting();
      for (const position of g.positions) {
        const [first] = position.coordinates;
        if (/[xyz]/.test(first)) continue;
        const orbit = s.orbit(point(first));
        const images = new Set(orbit.map((e) => reduced(e.image, key)));
        const expected = new Set(position.coordinates.flatMap((c) => centrings(key).map((t) => reduced(point(c), key, t))));
        assert.deepEqual(images, expected, `${g.symbol} ${position.letter}`);
        assert.equal(orbit.length, s.siteSymmetry(point(first)).multiplicity);
        assert.deepEqual(orbit[0].operations.includes(0), true);
        assert.ok(orbit.every((e) => e instanceof OrbitEntry && Object.isFrozen(e)));
      }
    }
  }
});

test('the site symmetry of a point of the general position is the identity', () => {
  const s = PlaneGroup.of('p4mm').standardSetting();
  const general = s.siteSymmetry([new Rational(1, 10), new Rational(1, 5)]);
  assert.equal(general.isGeneral, true);
  assert.deepEqual(general.operations, [0]);
  assert.equal(general.multiplicity, 8);
  assert.equal(s.wyckoffPosition([new Rational(1, 10), new Rational(1, 5)]).letter(), 'g');
  // -y,-x maps 1/3,2/3 onto -2/3,-1/3, which the lattice translation (1, 1) brings back: the
  // position f, x,x (ITA 2016, p. 186), whose point group is m.
  const f = s.siteSymmetry([new Rational(1, 3), new Rational(2, 3)]);
  assert.deepEqual(f.operations, [0, 7]);
  assert.deepEqual(f.translations, [[0, 0], [1, 1]]);
  assert.deepEqual(f.group.map(String), ['x,y', '-y+1,-x+1']);
  assert.equal(f.pointGroup().key(), PlanePointGroup.of('m'));
  assert.equal(s.wyckoffPosition([new Rational(1, 3), new Rational(2, 3)]).letter(), 'f');
});

test('a frieze has translations along a only: y is kept', () => {
  // p11m: on the mirror line y = 0, but not at y = 1/2 (ITC Vol. E, p. 35).
  const s = FriezeGroup.of('p11m').standardSetting();
  const half = new Rational(1, 2);
  assert.deepEqual(s.siteSymmetry([half, Rational.ZERO]).operations, [0, 1]);
  assert.equal(s.siteSymmetry([Rational.ZERO, half]).isGeneral, true);
  assert.deepEqual(s.orbit([new Rational(5, 4), new Rational(7, 3)]).map((e) => written(e.image)), ['1/4,7/3', '1/4,-7/3']);
});

test('a point in floating point is set onto its position within the tolerance', () => {
  const s = FriezeGroup.of('p11m').standardSetting();
  const near = s.siteSymmetry([0.3, 1e-9]);
  assert.deepEqual(near.site, [0.3, 0]);
  assert.deepEqual(near.operations, [0, 1]);
  assert.equal(near.pointGroup().key(), PlanePointGroup.of('m'));
  // Below the distance the point is general; the default tolerance is EPSILON.
  assert.equal(s.siteSymmetry([0.3, 1e-9], { tolerance: 1e-12 }).isGeneral, true);
  assert.equal(s.wyckoffPosition([0.3, 1e-9]).letter(), 'a');
  assert.equal(s.wyckoffPosition([0.3, 1e-9], { tolerance: 1e-12 }).letter(), 'b');
  assert.deepEqual(s.orbit([0.3, 1e-9]).map((e) => e.image), [[0.3, 0]]);
  assert.deepEqual(s.orbit([0.3, 1e-9], { tolerance: 1e-12 }).map((e) => e.image), [[0.3, 1e-9], [0.3, -1e-9]]);
  // The points of a point group: 10⁻⁶ from the twofold axis of mmm, the line 0,0,z.
  const mmm = CrystalClass.of('mmm').standardSetting();
  const axis = mmm.siteSymmetry([1e-6, 0, 0.5]);
  assert.deepEqual([axis.operations.length, axis.multiplicity, axis.site], [4, 2, [0, 0, 0.5]]);
  // m-3m: 1,1,0 lies on the line x,x,0, the position c of site symmetry m.m2 (ITA 2016, p. 769).
  const c = CrystalClass.of('m-3m').standardSetting().wyckoffPosition([1, 1, 1e-6]);
  assert.deepEqual([c.letter(), c.siteSymmetrySymbol()], ['c', 'm.m2']);
});

test('the points of a point group: site symmetry, orbit and positions as printed', () => {
  // ITA 2016 Table 3.2.3.1 (p. 743): 4mm, the position b x,x of site symmetry ..m.
  const s = PlanePointGroup.of('4mm').standardSetting();
  const b = s.wyckoffPositions()[1];
  assert.deepEqual([b.letter(), b.multiplicity(), b.siteSymmetrySymbol(), String(b.coordinates()[0])], ['b', 4, '..m', 'x,x']);
  const half = new Rational(1, 2);
  const site = s.siteSymmetry([half, half]);
  assert.equal(site.multiplicity, 4);
  assert.deepEqual(site.translations, [[0, 0], [0, 0]]);
  assert.equal(site.group[0].translationPart(), undefined);
  assert.equal(site.pointGroup().key(), PlanePointGroup.of('m'));
  assert.deepEqual(s.orbit([half, half]).map((e) => written(e.image)), ['1/2,1/2', '-1/2,-1/2', '-1/2,1/2', '1/2,-1/2']);
  // The origin is the position o, of multiplicity 1.
  assert.equal(s.siteSymmetry([Rational.ZERO, Rational.ZERO]).multiplicity, 1);
  assert.equal(s.wyckoffPosition([Rational.ZERO, Rational.ZERO]).letter(), 'o');
  // The line: m has the general position and the origin, by the rule of the tables of ITA.
  const m = LinePointGroup.of('m').standardSetting();
  assert.deepEqual(m.wyckoffPositions().map((p) => p.letter()), ['a', 'o']);
  assert.deepEqual(m.orbit([0.5]).map((e) => e.image), [[0.5], [-0.5]]);
});

test('the Wyckoff positions of the point groups are those of ITA 2016 Tables 3.2.3.1 and 3.2.3.2', () => {
  for (const [symbol, printed] of pointPositions(PLANE_POINT_POSITIONS)) {
    const s = PlanePointGroup.of(symbol).settingWith({ symbol });
    const found = s.wyckoffPositions().map((p) => ({
      multiplicity: p.multiplicity(),
      letter: p.letter(),
      site: p.siteSymmetrySymbol(),
      coordinates: p.coordinates().map(String),
    }));
    assert.deepEqual(found, printed, symbol);
  }
  for (const [symbol, printed] of pointPositions(CLASS_POSITIONS)) {
    const found = CrystalClass.of(symbol)
      .standardSetting()
      .wyckoffPositions()
      .map((p) => ({ multiplicity: p.multiplicity(), letter: p.letter(), site: p.siteSymmetrySymbol(), coordinates: p.coordinates().map(String) }));
    assert.deepEqual(found.slice(-printed.length), printed, symbol);
    // The origin, where it is a position of its own, is its point o, of site symmetry the class.
    if (printed.at(-1).letter === 'o') {
      const origin = CrystalClass.of(symbol).standardSetting().siteSymmetry([Rational.ZERO, Rational.ZERO, Rational.ZERO]);
      assert.equal(origin.pointGroup().key(), CrystalClass.of(symbol));
    }
  }
});

test('the Wyckoff distances are measured as the positions lie', () => {
  // pm: the point 1/10,1/3 lies 2/5 from the mirror line 1/2,y (b) and 1/10 from 0,y (a).
  const pm = PlaneGroup.of('pm').standardSetting();
  const exact = pm.wyckoffDistances([new Rational(1, 10), new Rational(1, 3)]);
  assert.deepEqual(exact.map((d) => [d.position.letter(), String(d.distance), written(d.point)]), [
    ['c', '0', '1/10,1/3'],
    ['b', '2/5', '1/2,1/3'],
    ['a', '1/10', '0,1/3'],
  ]);
  assert.ok(exact.every((d) => d instanceof WyckoffDistance && d.distance instanceof Rational && Object.isFrozen(d)));
  assert.ok(exact.every((d, i) => d.position.equals(pm.wyckoffPositions()[i])));
  // p2mg of the frieze: the twofold points on y = 0 lie 7/3 from a point at y = 7/3.
  const p2mg = FriezeGroup.of('p2mg').standardSetting();
  const far = p2mg.wyckoffDistances([new Rational(1, 10), new Rational(7, 3)]);
  assert.deepEqual(far.map((d) => String(d.distance)), ['0', '3/20', '7/3']);
  assert.equal(written(far[1].point), '1/4,7/3');
  // p2mm with a = 2 and b = 3: Euclidean in the metric of the basis.
  const latticeBasis = new LatticeBasis([[2, 0], [0, 3]]);
  const metric = FriezeGroup.of('p2mm').standardSetting().wyckoffDistances([0.2, 0.5], { latticeBasis });
  const by = (letter) => metric.find((d) => d.position.letter() === letter);
  assert.equal(by('d').distance, 0.4);
  assert.deepEqual(by('d').point, [0, 0.5]);
  assert.equal(by('c').distance, 1.5);
  // Per coordinate without a basis; a point group measures as it is.
  assert.deepEqual(LineGroup.of('pm').standardSetting().wyckoffDistances([0.375]).map((d) => d.distance), [0, 0.125, 0.375]);
  assert.deepEqual(PlanePointGroup.of('m').standardSetting().wyckoffDistances([0.25, 3]).map((d) => d.distance), [0, 0.25]);
});

test('a basis whose metric the group does not keep is refused', () => {
  const oblique = new LatticeBasis([[1, 0.5], [0, 1]]);
  throwsKind(() => FriezeGroup.of('p2mm').standardSetting().wyckoffDistances([0.2, 0.5], { latticeBasis: oblique }), 'MetricNotKept');
  assert.throws(
    () => FriezeGroup.of('p2mm').standardSetting().wyckoffDistances([0.2, 0.5], { latticeBasis: oblique }),
    /or, for a measured cell, a tolerance of six times, in the plane four times, its largest deviation from them/,
  );
  // Within a tolerance as wide, the metric is kept.
  assert.equal(FriezeGroup.of('p211').standardSetting().wyckoffDistances([0.2, 0.5], { latticeBasis: oblique }).length, 3);
  throwsError(() => FriezeGroup.of('p2mm').standardSetting().wyckoffDistances([0.2, 0.5], { latticeBasis: [[1, 0], [0, 1]] }), TypeError);
  throwsError(() => FriezeGroup.of('p2mm').standardSetting().wyckoffDistances([0.2, 0.5], { latticeBasis: new LatticeBasis([[1]]) }), RangeError);
  throwsError(
    () => PlaneGroup.of('pm').standardSetting().wyckoffDistances([Rational.ZERO, Rational.ZERO], { latticeBasis: new LatticeBasis([[1, 0], [0, 1]]) }),
    TypeError,
    'Setting.wyckoffDistances: an exact point is measured per coordinate: pass a lattice basis with a point in floating point only',
  );
  throwsKind(() => FriezeGroup.of('p2mm').standardSetting().wyckoffDistances([0.2, 0.5], { tolerance: -1 }), 'InvalidTolerance');
  throwsKind(() => FriezeGroup.of('p2mm').standardSetting().wyckoffDistances([0.2, 0.5], { tolerance: 0.1 }), 'InvalidInput', {
    operation: 'Setting.wyckoffDistances',
    reason:
      'no lattice basis is given, and the tolerance says only how closely the cell of a basis must have the symmetry ' +
      'of the group: pass a lattice basis too, or leave the tolerance out',
  });
});

test('a point is refused where its kind, dimension or numbers are wrong', () => {
  const s = PlaneGroup.of('p2').standardSetting();
  const op = 'Setting.siteSymmetry';
  throwsError(() => s.siteSymmetry([Rational.ZERO, 0.5]), TypeError);
  throwsError(() => s.siteSymmetry('0,0'), TypeError, `${op}: the point must be an array of numbers or Rationals, not string`);
  throwsError(() => s.siteSymmetry([0, 0, 0]), RangeError);
  throwsError(() => s.orbit([1]), RangeError);
  throwsError(() => s.wyckoffPosition([Rational.ZERO]), RangeError);
  throwsError(
    () => s.siteSymmetry([Rational.ZERO, Rational.ZERO], { tolerance: 0.1 }),
    TypeError,
    `${op}: an exact point is decided exactly: pass a tolerance with a point in floating point only`,
  );
  throwsError(() => PlanePointGroup.of('2').standardSetting().siteSymmetry(new Hkl(1, 0), { tolerance: 0.1 }), TypeError);
  throwsError(() => s.siteSymmetry([0, 0], 0.1), TypeError);
  // An option given that does not apply is refused, an option not given is none.
  const p2 = PlanePointGroup.of('2').standardSetting();
  for (const options of [undefined, {}, { tolerance: undefined }]) {
    assert.equal(p2.siteSymmetry(new Hkl(1, 0), options).multiplicity, 2);
    assert.equal(p2.orbit(new Uvw(1, 0), options).length, 2);
    assert.equal(s.siteSymmetry([Rational.ZERO, Rational.ZERO], options).multiplicity, 1);
    assert.equal(s.orbit([Rational.ZERO, Rational.ZERO], options).length, 1);
    assert.equal(s.wyckoffPosition([Rational.ZERO, Rational.ZERO], options).letter(), 'a');
    assert.equal(s.wyckoffDistances([Rational.ZERO, Rational.ZERO], options).length, 5);
  }
  for (const f of [
    () => p2.siteSymmetry(new Hkl(1, 0), { tolerance: 0.1 }),
    () => p2.orbit(new Uvw(1, 0), { tolerance: 0.1 }),
    () => s.orbit([Rational.ZERO, Rational.ZERO], { tolerance: 0.1 }),
    () => s.wyckoffPosition([Rational.ZERO, Rational.ZERO], { tolerance: 0.1 }),
    () => s.wyckoffDistances([Rational.ZERO, Rational.ZERO], { tolerance: 0.1 }),
  ]) {
    throwsError(f, TypeError);
  }
  throwsError(() => p2.orbit(new Uvw(1, 0), 'tight'), TypeError);
  throwsError(() => s.siteSymmetry([0, '0']), TypeError);
  throwsKind(() => s.siteSymmetry([Number.NaN, 0]), 'NotFinite', { operation: op });
  throwsKind(() => s.orbit([Infinity, 0]), 'NotFinite', { operation: 'Setting.orbit' });
  throwsKind(() => s.siteSymmetry([0, 0], { tolerance: 0 }), 'InvalidTolerance');
  throwsKind(() => s.wyckoffPosition([0.1, 0.2], { tolerance: 0.6 }), 'InvalidTolerance');
});

test('an integer of a result beyond ±(2⁵³ − 1) is refused as an overflow', () => {
  // Under a point group the images of an exact point are its images as they are: x - y of 3
  // reaches 2(2⁵³ − 1); under a group with translations they are reduced modulo the lattice.
  const n = Rational.from(2 ** 53 - 1);
  const m = Rational.from(-(2 ** 53 - 1));
  throwsKind(() => PlanePointGroup.of('3').standardSetting().orbit([n, m]), 'Overflow', { operation: 'Setting.orbit' });
  // The point is the origin modulo the lattice, the position a of p3 (ITA 2016, p. 188).
  assert.deepEqual(PlaneGroup.of('p3').standardSetting().orbit([n, m]).map((e) => written(e.image)), ['0,0']);
  // The distance to the origin, the position o of 3, is the largest coordinate, which fits.
  assert.equal(String(PlanePointGroup.of('3').standardSetting().wyckoffDistances([n, m])[1].distance), String(2 ** 53 - 1));
  const half = new Rational(2 ** 52 + 1, 2);
  // A number beyond the range of numbers: an image x − y of 3, a distance in the metric of a
  // basis of edges 10¹⁰ to a point 10³⁰⁰ along the b of a frieze, which has no translation there.
  throwsKind(() => PlanePointGroup.of('3').standardSetting().orbit([1e308, -1e308]), 'OutOfRange', { operation: 'Setting.orbit' });
  const wide = new LatticeBasis([[1e10, 0], [0, 1e10]]);
  throwsKind(() => FriezeGroup.of('p211').standardSetting().wyckoffDistances([0.1, 1e300], { latticeBasis: wide }), 'OutOfRange', {
    operation: 'Setting.wyckoffDistances',
  });
  // A frieze keeps y: the distance to a twofold point of p2mg is |y|, 2⁵² + 1/2.
  assert.equal(String(FriezeGroup.of('p2mg').standardSetting().wyckoffDistances([Rational.ZERO, half])[2].distance), `${2 ** 52 + 1}/2`);
});

test('a site symmetry and an orbit of a point read back from their JSON forms', () => {
  const s = PlaneGroup.of('c2mm').standardSetting();
  const sites = [
    s.siteSymmetry([new Rational(1, 4), new Rational(1, 4)]),
    s.siteSymmetry([0.25, 0.2500001]),
    PlanePointGroup.of('3m').standardSetting().siteSymmetry([new Rational(1, 3), Rational.ZERO]),
    LineGroup.of('pm').standardSetting().siteSymmetry([0.5]),
  ];
  for (const site of sites) {
    const json = JSON.parse(JSON.stringify(site));
    assert.equal(json.siteType, undefined);
    const back = SiteSymmetry.fromJSON(json);
    assert.ok(back.equals(site) && site.equals(back));
    assert.deepEqual(back.pointGroup().toJSON(), site.pointGroup().toJSON());
  }
  // Exact and floating point are told apart by the coordinates: never equal.
  const exact = LineGroup.of('pm').standardSetting().siteSymmetry([new Rational(1, 2)]);
  assert.equal(exact.equals(sites[3]), false);
  for (const entry of s.orbit([new Rational(1, 4), new Rational(1, 4)])) {
    assert.ok(OrbitEntry.fromJSON(JSON.parse(JSON.stringify(entry))).equals(entry));
  }
  assert.ok(OrbitEntry.fromJSON({ image: [0.5, 0.25], operations: [1] }).equals(OrbitEntry.fromJSON({ image: [0.5, 0.25], operations: [1] })));
  assert.equal(
    OrbitEntry.fromJSON({ image: [0.5], operations: [1] }).equals(OrbitEntry.fromJSON({ image: [{ numerator: 1, denominator: 2 }], operations: [1] })),
    false,
  );
});

test('a site symmetry of a point is unequal to one that differs in one field', () => {
  const site = PlaneGroup.of('p4mm').standardSetting().siteSymmetry([new Rational(1, 3), new Rational(2, 3)]);
  const json = JSON.parse(JSON.stringify(site));
  const r = (n, d = 1) => ({ numerator: n, denominator: d });
  const changes = [
    { site: [r(1, 3), r(1, 3)] },
    { operations: [0, 6] },
    { group: [json.group[0], { linear: [[0, 1], [1, 0]], translation: [r(1), r(1)] }] },
    { translations: [[0, 0], [1, 0]] },
    { multiplicity: 8 },
    { isGeneral: true },
  ];
  for (const change of changes) {
    assert.equal(SiteSymmetry.fromJSON({ ...json, ...change }).equals(site), false, JSON.stringify(change));
  }
});

test('a JSON form of a site symmetry of parts the crate never gives together is refused', () => {
  const affine = JSON.parse(JSON.stringify(PlaneGroup.of('p2').standardSetting().siteSymmetry([Rational.ZERO, Rational.ZERO])));
  const linear = JSON.parse(JSON.stringify(PlanePointGroup.of('2').standardSetting().siteSymmetry([Rational.ZERO, Rational.ZERO])));
  const read = (json) => () => SiteSymmetry.fromJSON(json);
  // Affine and point operations in one group; a direction with affine operations.
  throwsError(read({ ...affine, group: [affine.group[0], linear.group[1]] }), TypeError);
  throwsError(read({ ...affine, site: { indices: [1, 0] }, siteType: 'Uvw' }), RangeError);
  // A translation under a point group; a point of another dimension than the operations.
  throwsError(read({ ...linear, translations: [[0, 0], [1, 0]] }), RangeError);
  throwsError(read({ ...affine, site: [0] }), RangeError);
  // An integer beyond ±(2⁵³ − 1) is an overflow, a negative index out of range.
  throwsKind(read({ ...affine, translations: [[2 ** 53, 0], [0, 0]] }), 'Overflow', { operation: 'SiteSymmetry.fromJSON' });
  throwsError(read({ ...affine, operations: [0, -1] }), RangeError);
  // Coordinates that mix the kinds, or a type of a point.
  throwsError(read({ ...affine, site: [0, { numerator: 0, denominator: 1 }] }), TypeError);
  throwsError(read({ ...affine, siteType: 'Point' }), TypeError);
  throwsError(
    read({ ...affine, site: [0, 1, 2, 3] }),
    RangeError,
    'SiteSymmetry.fromJSON: there are 4 entries in site, and symcrys computes in 1, 2 and 3 dimensions: pass 1, 2 or 3 entries, one per axis',
  );
  // The error of a reader of a field names the outer reader.
  assert.throws(read({ ...affine, site: [{ numerator: 1, denominator: 0 }, { numerator: 0, denominator: 1 }] }), (e) => {
    assert.ok(e instanceof SymcrysError && e.kind === 'DivisionByZero', String(e));
    assert.equal(e.data.operation, 'SiteSymmetry.fromJSON');
    return true;
  });
});

test('a Wyckoff position and a distance read back from their JSON forms, compared field by field', () => {
  for (const type of [PlaneGroup, FriezeGroup, LineGroup]) {
    for (const k of type.ALL) {
      for (const p of k.standardSetting().wyckoffPositions()) {
        assert.ok(WyckoffPosition.fromJSON(JSON.parse(JSON.stringify(p))).equals(p), `${k} ${p.letter()}`);
      }
    }
  }
  const [d, c] = PlaneGroup.of('p2mm').standardSetting().wyckoffPositions().slice(-2);
  const json = JSON.parse(JSON.stringify(c));
  const changes = [
    { letter: 'd' },
    { multiplicity: 2 },
    { siteSymmetrySymbol: '..m' },
    { coordinates: [JSON.parse(JSON.stringify(Coordinates.parse('1/2,1/2')))] },
    { siteSymmetryOperations: [0, 1, 2] },
  ];
  for (const change of changes) {
    assert.equal(WyckoffPosition.fromJSON({ ...json, ...change }).equals(c), false, JSON.stringify(change));
  }
  assert.equal(c.equals(d), false);
  for (const point of [[new Rational(1, 10), new Rational(1, 3)], [0.1, 0.3]]) {
    for (const distance of PlaneGroup.of('pm').standardSetting().wyckoffDistances(point)) {
      const back = WyckoffDistance.fromJSON(JSON.parse(JSON.stringify(distance)));
      assert.ok(back.equals(distance) && distance.equals(back));
    }
  }
  const [first] = PlaneGroup.of('pm').standardSetting().wyckoffDistances([0.1, 0.3]);
  const form = JSON.parse(JSON.stringify(first));
  for (const change of [{ point: [0.1, 0.4] }, { distance: 0.5 }, { position: json }]) {
    assert.equal(WyckoffDistance.fromJSON({ ...form, ...change }).equals(first), false, JSON.stringify(change));
  }
});

test('a JSON form of a position or a distance that the crate never gives is refused', () => {
  const p = JSON.parse(JSON.stringify(PlaneGroup.of('p2').standardSetting().wyckoffPositions()[0]));
  const read = (json) => () => WyckoffPosition.fromJSON(json);
  throwsError(read({ ...p, letter: 'ab' }), RangeError);
  throwsError(read({ ...p, multiplicity: 0 }), RangeError);
  throwsError(read({ ...p, coordinates: [] }), RangeError);
  throwsError(read({ ...p, coordinates: [p.coordinates[0], JSON.parse(JSON.stringify(Coordinates.parse('x')))] }), RangeError);
  throwsError(read({ ...p, siteSymmetryOperations: [1, 0] }), RangeError);
  throwsError(read({ ...p, siteSymmetryOperations: [] }), RangeError);
  throwsError(read({ ...p, coordinates: [{ linear: [[1, 0], [0, 1]], constant: [0, 0] }] }), TypeError);
  assert.throws(read({ ...p, coordinates: [{ linear: [[1, 0], [0, 1]], constant: [0, 0] }] }), /^TypeError: WyckoffPosition\.fromJSON: /);
  throwsKind(read({ ...p, multiplicity: 2 ** 53 }), 'Overflow', { operation: 'WyckoffPosition.fromJSON' });
  throwsKind(read({ ...p, siteSymmetryOperations: [0, 2 ** 53] }), 'Overflow', { operation: 'WyckoffPosition.fromJSON' });
  throwsError(read({ ...p, siteSymmetryOperations: [-1] }), RangeError);
  throwsError(read({ ...p, letter: 'xx' }), RangeError, "WyckoffPosition.fromJSON: letter must be one character, not 'xx' of 2");
  throwsError(read({ ...p, letter: 1 }), TypeError, 'WyckoffPosition.fromJSON: letter must be a string, not number');
  const d = JSON.parse(JSON.stringify(PlaneGroup.of('pm').standardSetting().wyckoffDistances([0.1, 0.3])[1]));
  const distance = (json) => () => WyckoffDistance.fromJSON(json);
  throwsError(distance({ ...d, point: [0.5] }), RangeError);
  throwsError(distance({ ...d, point: 0.5 }), TypeError);
  throwsError(distance({ ...d, distance: Infinity }), RangeError);
  throwsError(distance({ ...d, point: [Infinity, 0.3] }), RangeError);
  throwsError(distance({ ...d, distance: { numerator: 1, denominator: 2 } }), TypeError);
  // A value of the domain is not checked (decision 22): a negative distance reads as it is.
  assert.equal(distance({ ...d, distance: -0.1 })().distance, -0.1);
  const exact = distance({ ...d, point: [{ numerator: 1, denominator: 2 }, { numerator: 3, denominator: 10 }], distance: { numerator: -1, denominator: 2 } })();
  assert.equal(String(exact.distance), '-1/2');
});

test('no position, distance, site symmetry or entry is made by a caller', () => {
  for (const type of [WyckoffPosition, WyckoffDistance, SiteSymmetry, OrbitEntry]) {
    throwsError(() => new type(), TypeError);
  }
  throwsError(() => SymOp.identity(2).describe(), TypeError);
});
