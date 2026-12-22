// The magnetic point groups (`crates/MAPPING.md`, the module `magnetic_point_groups`, "Keys and
// settings", "Site symmetry, orbits and Wyckoff positions"): the keys `MagneticPointGroup` and
// `BlackWhitePointGroup` against ITC Vol. D Table 1.2.6.12 (the 122 groups, p. 66) and Table 1.5.2.3
// (their symbols and operations, pp. 111–112); their settings, operations, site symmetries and
// Wyckoff positions with the magnetic moments of Litvin 2007 (P6'm'm, No. 183.3.1417); the maps onto
// the family group and the unitary subgroup (ITA 2016 § 3.6.2.1, p. 852); the properties against
// Tables 1.5.2.4 (ferromagnetism, p. 113) and 1.5.8.1 (the magnetoelectric effect, p. 139), which
// `print.js` holds; the magnetic groups identified from Cartesian operations and site symmetries;
// the JSON forms, equality, and the refusals of the boundary and of the crate.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  BlackWhitePointGroup,
  CartesianGroup,
  CartesianIdentified,
  CartesianOp,
  CrystalClass,
  FamilyGroupMap,
  Hkl,
  Identified,
  MagneticPointGroup,
  MagneticTensorProperty,
  MagneticTensorSpec,
  MagneticWyckoffPosition,
  PlanePointGroup,
  Rational,
  Setting,
  SiteSymmetry,
  SymcrysError,
  SymOp,
  TensorProperty,
  Uvw,
} from 'symcrys';
import {
  FERROMAGNETIC_GROUPS,
  LITVIN_6PMPM,
  MAGNETIC_GROUPS,
  MAGNETOELECTRIC_GROUPS,
  MAGNETOELECTRIC_MATRICES,
  lines,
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

/** Asserts that `f` throws an error of the language of the class whose message names
 * `operation`. */
function throwsError(f, type, operation) {
  assert.throws(f, (e) => {
    assert.equal(e.constructor, type, String(e));
    if (operation !== undefined) assert.ok(e.message.startsWith(`${operation}: `), e.message);
    return true;
  });
}

/** A Shubnikov symbol of the transcription as print shows it: an underlined element (`_2`) with
 * the combining low line after its character, an overbar (`-6`) with the combining overline, the
 * low line first where both mark one, `.` the centred dot. */
function shubnikov(printed) {
  let out = '';
  for (let i = 0; i < printed.length; i++) {
    const underlined = printed[i] === '_';
    if (underlined) i += 1;
    const barred = printed[i] === '-';
    if (barred) i += 1;
    const c = printed[i] === '.' ? '·' : printed[i];
    out += c + (underlined ? '̲' : '') + (barred ? '̅' : '');
  }
  return out;
}

/** The number of the operations a printed list names: `n(op)` n, `±op` two. */
function count(operators) {
  return operators.split(', ').reduce((n, op) => {
    const m = /^(\d+)\((.*)\)$/.exec(op);
    const each = (m?.[2] ?? op).startsWith('±') ? 2 : 1;
    return n + (m === null ? 1 : Number(m[1])) * each;
  }, 0);
}

/** The integer matrix of a printed moment (`[u,2u,0]`): its rows the components, its columns the
 * coefficients of u, v and w. */
function moment(printed) {
  return printed
    .slice(1, -1)
    .split(',')
    .map((component) => {
      const row = [0, 0, 0];
      for (const [, sign, digits, parameter] of component.matchAll(/([+-]?)(\d*)([uvw])/g)) {
        row['uvw'.indexOf(parameter)] += (sign === '-' ? -1 : 1) * (digits === '' ? 1 : Number(digits));
      }
      return row;
    });
}

test('the magnetic point groups are the 122 of ITC Vol. D, white, grey and black-and-white', () => {
  // ITC Vol. D Table 1.2.6.12 (p. 66): 32 white, 32 grey and 58 black-and-white groups.
  assert.equal(MagneticPointGroup.ALL.length, 122);
  const kinds = MagneticPointGroup.ALL.map((g) => g.kind);
  assert.deepEqual(
    ['White', 'Grey', 'BlackWhite'].map((k) => kinds.filter((x) => x === k).length),
    [32, 32, 58],
  );
  assert.equal(BlackWhitePointGroup.ALL.length, 58);
  // The variants are the constructors: the white and the grey group of each class, the
  // black-and-white groups of their key, and each group has its class.
  for (const [i, c] of CrystalClass.ALL.entries()) {
    assert.equal(MagneticPointGroup.white(c), MagneticPointGroup.ALL[i]);
    assert.equal(MagneticPointGroup.grey(c), MagneticPointGroup.ALL[32 + i]);
    assert.equal(MagneticPointGroup.white(c).crystalClass(), c);
    assert.equal(MagneticPointGroup.grey(c).crystalClass(), c);
    assert.equal(MagneticPointGroup.grey(c).order(), 2 * c.order());
  }
  for (const [i, g] of BlackWhitePointGroup.ALL.entries()) {
    const magnetic = MagneticPointGroup.blackWhite(g);
    assert.equal(magnetic, MagneticPointGroup.ALL[64 + i]);
    assert.equal(magnetic.toString(), g.toString());
    assert.equal(magnetic.crystalClass(), g.crystalClass());
    assert.equal(g.ordinal(), i);
    assert.equal(BlackWhitePointGroup.of(g.toString()), g);
    assert.equal(BlackWhitePointGroup.fromJSON(JSON.parse(JSON.stringify(g))), g);
  }
  // ITC Vol. D Table 1.5.2.1 (p. 110): the grey group of 422 is 4221', D4R.
  const grey = MagneticPointGroup.grey(CrystalClass.of('422'));
  assert.equal(String(grey), "4221'");
  assert.equal(grey.schoenfliesSymbol(), 'D4R');
  assert.equal(MagneticPointGroup.of("4221'"), grey);
});

test('a black-and-white group gives back its key, a white or a grey group none', () => {
  // ITC Vol. D Table 1.5.2.3 (pp. 111–112): the 58 groups with primed operations are the
  // black-and-white groups, the others of the table white; Table 1.5.2.1 (p. 110): 4/mmm1' is
  // the grey group of 4/mmm.
  let blackWhite = 0;
  for (const [, , short, full, operators] of lines(MAGNETIC_GROUPS)) {
    const group = MagneticPointGroup.of(full);
    const primed = operators.split(', ').some((op) => op.includes("'"));
    if (primed) {
      blackWhite += 1;
      assert.equal(group.blackWhitePointGroup(), BlackWhitePointGroup.of(short), short);
      assert.equal(MagneticPointGroup.blackWhite(BlackWhitePointGroup.of(short)), group, short);
    } else {
      assert.equal(group.blackWhitePointGroup(), undefined, short);
      assert.equal(MagneticPointGroup.grey(group.crystalClass()).blackWhitePointGroup(), undefined, short);
    }
  }
  assert.equal(blackWhite, 58);
  assert.equal(MagneticPointGroup.of("4'/mmm'").blackWhitePointGroup()?.toString(), "4'/mmm'");
  assert.equal(MagneticPointGroup.of("4/mmm1'").blackWhitePointGroup(), undefined);
});

test('the groups of types 2 and 3 have the printed symbols and operations', () => {
  // ITC Vol. D Table 1.5.2.3 (pp. 111–112): the Schoenflies, Shubnikov, short and full symbols of
  // the 90 groups, the full one that of the standard setting, and the operations.
  let blackWhite = 0;
  for (const [schoenflies, printedShubnikov, short, full, operators] of lines(MAGNETIC_GROUPS)) {
    const group = MagneticPointGroup.of(full);
    assert.equal(group.toString(), short, full);
    assert.equal(MagneticPointGroup.of(short), group, short);
    assert.equal(group.standardSetting().fullSymbol(), full, short);
    assert.equal(group.schoenfliesSymbol(), schoenflies, short);
    assert.equal(group.shubnikovSymbol(), shubnikov(printedShubnikov), short);
    assert.equal(group.order(), count(operators), short);
    assert.equal(group.standardSetting().operations().length, count(operators), short);
    // The primed operations of print are those with time reversal.
    const primed = operators.split(', ').filter((op) => op.includes("'")).length > 0;
    assert.equal(group.kind, primed ? 'BlackWhite' : 'White', short);
    // D of G(H) is H, of a white group G itself.
    const unitary = /\((\w+)\)$/.exec(schoenflies)?.[1] ?? schoenflies;
    const d = group.standardSetting().unitarySubgroup();
    assert.equal(d.key(), CrystalClass.of(unitary), short);
    if (primed) {
      blackWhite += 1;
      assert.equal(BlackWhitePointGroup.of(full).toString(), short);
      assert.equal(d.correspondence().length, group.order() / 2, short);
    }
  }
  assert.equal(blackWhite, 58);
});

test('the keys read and write their symbols and compare by the crate order', () => {
  const g = MagneticPointGroup.of("4'/m 2/m 2'/m'");
  assert.equal(g, MagneticPointGroup.of("4'/mmm'"));
  assert.equal(MagneticPointGroup.fromJSON(JSON.parse(JSON.stringify(g))), g);
  assert.ok(g.equals(MagneticPointGroup.of("4'/mmm'")));
  assert.equal(MagneticPointGroup.of('m').ordinal(), 3);
  assert.equal(MagneticPointGroup.compare(MagneticPointGroup.of('1'), g), -1);
  assert.equal(BlackWhitePointGroup.compare(BlackWhitePointGroup.of("m'"), BlackWhitePointGroup.of("2'")), 1);
  assert.ok(Object.isFrozen(g) && Object.isFrozen(MagneticPointGroup.ALL));
  throwsKind(() => MagneticPointGroup.of('q'), 'Parse', {
    operation: 'MagneticPointGroup.of',
    input: 'q',
    expected: 'the symbol of a magnetic point group',
  });
  throwsKind(() => BlackWhitePointGroup.of('mmm'), 'Parse');
  throwsError(() => MagneticPointGroup.of(4), TypeError, 'MagneticPointGroup.of');
  throwsError(() => MagneticPointGroup.white('m'), TypeError, 'MagneticPointGroup.white');
  throwsError(() => MagneticPointGroup.grey(g), TypeError, 'MagneticPointGroup.grey');
  throwsError(() => MagneticPointGroup.blackWhite(g), TypeError, 'MagneticPointGroup.blackWhite');
  throwsError(() => MagneticPointGroup.compare(g, CrystalClass.of('m')), TypeError, 'MagneticPointGroup.compare');
  throwsError(() => g.equals(BlackWhitePointGroup.of("4'/mmm'")), TypeError, 'MagneticPointGroup.equals');
  throwsError(() => BlackWhitePointGroup.fromJSON(2), TypeError, 'BlackWhitePointGroup.fromJSON');
  throwsError(() => new (MagneticPointGroup)('1'), TypeError);
});

test('the properties of a group are those of its class, time reversal aside', () => {
  const g = MagneticPointGroup.of("-3'm");
  assert.equal(g.crystalSystem(), 'Trigonal');
  assert.deepEqual(g.latticeSystems(), ['Hexagonal', 'Rhombohedral']);
  assert.equal(g.laueClass(), CrystalClass.of('-3m'));
  for (const group of MagneticPointGroup.ALL) {
    const c = group.crystalClass();
    assert.equal(group.crystalSystem(), c.crystalSystem());
    assert.equal(group.isPolar(), c.isPolar(), String(group));
    assert.equal(group.isEnantiomorphic(), c.isEnantiomorphic(), String(group));
  }
  // The inversion without time reversal: m'm'm (= mm'm') has it, m'm'm' only with time reversal.
  assert.equal(MagneticPointGroup.of("mm'm'").isCentrosymmetric(), true);
  assert.equal(MagneticPointGroup.of("m'm'm'").isCentrosymmetric(), false);
  assert.equal(MagneticPointGroup.of('mmm1\'').isCentrosymmetric(), true);
});

test('the groups that admit ferromagnetism and the magnetoelectric effect are those printed', () => {
  // ITC Vol. D Table 1.5.2.4 (p. 113): "Only 31 magnetic point groups allow ferromagnetism."
  const ferromagnetic = new Set(lines(FERROMAGNETIC_GROUPS).map(([symbol]) => MagneticPointGroup.of(symbol)));
  assert.equal(ferromagnetic.size, 31);
  for (const g of MagneticPointGroup.ALL) {
    assert.equal(g.allowsProperty('Ferromagnetic'), ferromagnetic.has(g), String(g));
    assert.equal(g.allowedProperties().includes('Ferromagnetic'), ferromagnetic.has(g), String(g));
  }
  // ITC Vol. D Table 1.5.8.1 (p. 139): the 58 groups and the form of α_ij of each block, in the
  // orientation the symbol names.
  const matrices = new Map(lines(MAGNETOELECTRIC_MATRICES).map(([block, ...rows]) => [block, rows]));
  const alpha = MagneticTensorProperty.spec('Magnetoelectric');
  let checked = 0;
  for (const [block, printed] of lines(MAGNETOELECTRIC_GROUPS)) {
    const symbol = printed.split(' ')[0];
    const group = MagneticPointGroup.of(symbol);
    assert.ok(group.allowsProperty('Magnetoelectric'), printed);
    const rows = matrices.get(block);
    const independent = new Set(rows.join(' ').split(' ').filter((x) => x !== '0').map((x) => x.replace('-', '')));
    const form = group.settingWith({ symbol }).tensorForm(alpha);
    assert.equal(form.parameters().length, independent.size, printed);
    // The printed zeros vanish: a relation with a single 1 at the component.
    const zeros = rows.flatMap((row, i) => row.split(' ').flatMap((x, j) => (x === '0' ? [3 * i + j] : [])));
    const vanishing = form.relations().filter((r) => r.filter((x) => x !== 0).length === 1).map((r) => r.findIndex((x) => x !== 0));
    assert.deepEqual(vanishing, zeros, printed);
    checked += 1;
  }
  assert.equal(checked, 58);
  assert.equal(MagneticPointGroup.ALL.filter((g) => g.allowsProperty('Magnetoelectric')).length, 58);
  throwsError(() => MagneticPointGroup.of('1').allowsProperty('Elastic'), TypeError, 'MagneticPointGroup.allowsProperty');
});

test('the tensor forms of a magnetic point group take a magnetic specification', () => {
  const setting = MagneticPointGroup.of("4/mm'm'").standardSetting();
  // A time-even tensor has the form of the class.
  const even = MagneticTensorSpec.from(TensorProperty.spec('Piezoelectric'));
  assert.ok(setting.tensorForm(even).equals(CrystalClass.of('4/mmm').standardSetting().tensorForm(TensorProperty.spec('Piezoelectric'))));
  // The magnetization along the fourfold axis (ITC Vol. D Table 1.5.2.4, p. 113).
  assert.deepEqual(setting.tensorForm(MagneticTensorProperty.spec('Ferromagnetic')).parameters(), [[2]]);
  throwsError(() => setting.tensorForm(TensorProperty.spec('Piezoelectric')), TypeError, 'Setting.tensorForm');
  throwsError(() => CrystalClass.of('m').standardSetting().tensorForm(even), TypeError, 'Setting.tensorForm');
  // One refusal of a specification of the other kind, of a setting and of a Cartesian group.
  const after = (f) => {
    try {
      f();
    } catch (e) {
      return e.message.slice(e.message.indexOf(': ') + 2);
    }
    assert.fail('no refusal');
  };
  const piezo = TensorProperty.spec('Piezoelectric');
  assert.equal(after(() => setting.tensorForm(piezo)), after(() => setting.cartesianGroup().tensorForm(piezo)));
  assert.equal(
    after(() => setting.tensorForm(piezo)),
    'a group with time reversal takes a MagneticTensorSpec, with a time parity: pass MagneticTensorSpec.from(spec) for a time-even tensor',
  );
  const plain = CrystalClass.of('m').standardSetting();
  assert.equal(after(() => plain.tensorForm(even)), after(() => plain.cartesianGroup().tensorForm(even)));
  // The tensor forms of the Cartesian group of a setting are those of the setting.
  assert.ok(setting.cartesianGroup().tensorForm(even).equals(setting.tensorForm(even)));
  assert.deepEqual(setting.cartesianGroup().allowedProperties(), setting.key().allowedProperties());
});

test('the settings of a group are those of its class with its time reversal', () => {
  const g = MagneticPointGroup.of("m'm2'");
  assert.equal(g.settings().length, 6);
  assert.deepEqual(MagneticPointGroup.of("2'2'2").settings().map((x) => x.symbol()), ["2'2'2", "22'2'", "2'22'"]);
  for (const group of MagneticPointGroup.ALL) {
    const settings = group.settings();
    // At least those of its class; a black-and-white group in each orientation of its primes
    // (2'2'2 with the unprimed axis along a, b or c).
    assert.ok(settings.length >= group.crystalClass().settings().length, String(group));
    for (const s of settings) {
      assert.ok(Setting.parse(MagneticPointGroup, String(s)).equals(s), String(s));
      assert.ok(Setting.fromJSON(MagneticPointGroup, JSON.parse(JSON.stringify(s))).equals(s));
      assert.equal(s.familyGroupMap().setting().key(), group.crystalClass());
    }
  }
  assert.equal(MagneticPointGroup.of("2'/m").settingWith({ uniqueAxis: 'C' }).uniqueAxis(), 'C');
  assert.equal(MagneticPointGroup.of("32'").settingWith({ axes: 'Rhombohedral' }).axes(), 'Rhombohedral');
  assert.equal(MagneticPointGroup.of("32'").settingWith({ symbol: "3 1 2'" }).symbol(), "312'");
  throwsKind(() => MagneticPointGroup.of("4'").settingWith({ uniqueAxis: 'C' }), 'InvalidInput');
  throwsKind(() => MagneticPointGroup.of("4'").settingWith({ symbol: 'q' }), 'Parse');
  throwsKind(() => MagneticPointGroup.of("4'").setting(9), 'UnknownSetting', { operation: 'MagneticPointGroup.setting', number: 9, count: 1 });
  throwsError(() => MagneticPointGroup.of("4'").settingWith({ order: 4 }), TypeError, 'MagneticPointGroup.settingWith');
  throwsError(() => MagneticPointGroup.of("4'").settingWith({ axes: 'Cubic' }), TypeError, 'MagneticPointGroup.settingWith');
});

test('the operations carry their time reversal and the image of a moment', () => {
  const setting = MagneticPointGroup.of("4'/mmm'").standardSetting();
  // 4'/mmm' = D4h(D2h): 1, -1, 2_x, 2_y, 2_z, m_x, m_y, m_z and the eight others primed (ITC
  // Vol. D Table 1.5.2.3, p. 111).
  const ops = setting.operations();
  assert.equal(ops.filter((op) => op.timeReversal()).length, 8);
  assert.ok(ops.every((op) => typeof op.timeReversal() === 'boolean'));
  assert.deepEqual(setting.describeOperations().map((d) => d.hasTimeReversal), ops.map((op) => op.timeReversal()));
  assert.ok(setting.generators().every((op) => ops.some((o) => o.equals(op))));
  assert.equal(String(SymOp.parse(String(ops[2]), { magnetic: true })), String(ops[2]));
  assert.deepEqual(setting.cartesianOperations().map((op) => op.timeReversal()), ops.map((op) => op.timeReversal()));
  assert.deepEqual(setting.latticeBasis().basis(), [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
  assert.equal(setting.cellRestrictions().equalParameters.length, 1);
  assert.ok(setting.symmetryElements().some((e) => e.hasTimeReversal));
  assert.ok(setting.symbolPositions().length > 0);
  // The Cartesian group of each setting is identified as its group, in its setting.
  for (const group of MagneticPointGroup.ALL) {
    const found = group.standardSetting().cartesianGroup().pointGroup();
    assert.equal(found?.key(), group, String(group));
    assert.ok(found?.setting()?.isStandard(), String(group));
  }
});

test('the family group and the unitary subgroup are the maps of ITA', () => {
  // ITA 2016 § 3.6.2.1 (p. 852): F1' = F + F·1', each operation of F twice.
  const grey = MagneticPointGroup.of("41'").standardSetting().familyGroupMap();
  assert.equal(String(grey.setting()), '4');
  assert.deepEqual(grey.correspondence(), [0, 1, 2, 3, 0, 1, 2, 3]);
  const bw = MagneticPointGroup.of("4'").standardSetting().familyGroupMap();
  assert.deepEqual(bw.correspondence(), [0, 1, 2, 3]);
  assert.ok(!bw.equals(grey));
  assert.ok(FamilyGroupMap.fromJSON(CrystalClass, JSON.parse(JSON.stringify(grey))).equals(grey));
  // Every map of every setting reads back; a map the crate never gives is refused: an index of no
  // operation, a correspondence that does not map onto each operation of F, a family of no family
  // group. The crate documents no order of the correspondence, which is not checked.
  for (const g of MagneticPointGroup.ALL) {
    for (const st of g.settings()) {
      const map = st.familyGroupMap();
      assert.ok(FamilyGroupMap.fromJSON(CrystalClass, JSON.parse(JSON.stringify(map))).equals(map), String(st));
    }
  }
  assert.throws(
    () => FamilyGroupMap.fromJSON(CrystalClass, { setting: '4', correspondence: [0, 1, 2, 4] }),
    (e) => e instanceof RangeError && e.message === 'FamilyGroupMap.fromJSON: entry 3 of correspondence must be below 4, the number of the entries it indexes, not 4',
  );
  for (const correspondence of [[0, 1, 2, 2], [0, 1, 2], [], [3, 3, 3, 3, 3, 3, 3, 3], [-1, 1, 2, 3], [-1, 0, 1, 2]]) {
    throwsError(() => FamilyGroupMap.fromJSON(CrystalClass, { setting: '4', correspondence }), RangeError, 'FamilyGroupMap.fromJSON');
  }
  assert.throws(
    () => FamilyGroupMap.fromJSON(CrystalClass, { setting: '4', correspondence: [0, 1, 2, 2] }),
    new RangeError('FamilyGroupMap.fromJSON: correspondence must map onto each of the 4 operations of the setting 4, and maps none onto operation 3'),
  );
  for (const correspondence of [[1, 0, 2, 3], [0, 1, 2, 3, 0, 1, 2], [0, 1, 2, 3, 0, 1, 3, 2]]) {
    assert.deepEqual(FamilyGroupMap.fromJSON(CrystalClass, { setting: '4', correspondence }).correspondence(), correspondence);
  }
  throwsError(() => FamilyGroupMap.fromJSON(PlanePointGroup, { setting: '4', correspondence: [0, 1, 2, 3] }), TypeError, 'FamilyGroupMap.fromJSON');
  throwsError(() => FamilyGroupMap.fromJSON(MagneticPointGroup, { setting: "4'", correspondence: [0, 1, 2, 3] }), TypeError, 'FamilyGroupMap.fromJSON');
  throwsError(() => FamilyGroupMap.fromJSON(CrystalClass, { setting: 4, correspondence: [0] }), TypeError, 'FamilyGroupMap.fromJSON');
  throwsKind(() => FamilyGroupMap.fromJSON(CrystalClass, { setting: '4', correspondence: [0, 2 ** 53] }), 'Overflow');
  throwsError(() => grey.equals({}), TypeError, 'FamilyGroupMap.equals');
  // D of the grey group is its class, of the black-and-white 4'/mmm' the class mmm in the
  // orientation of its operations.
  const d = MagneticPointGroup.of("4'/mmm'").standardSetting().unitarySubgroup();
  assert.equal(String(d.key()), 'mmm');
  assert.ok(Identified.fromJSON(CrystalClass, JSON.parse(JSON.stringify(d))).equals(d));
  assert.equal(MagneticPointGroup.of("41'").standardSetting().unitarySubgroup().key(), CrystalClass.of('4'));
  // Of a family without magnetic groups, the maps are refused.
  throwsError(() => CrystalClass.of('4').standardSetting().familyGroupMap(), TypeError, 'Setting.familyGroupMap');
  throwsError(() => CrystalClass.of('4').standardSetting().unitarySubgroup(), TypeError, 'Setting.unitarySubgroup');
});

test('the Wyckoff positions carry the printed moments', () => {
  // Litvin 2007, P6'm'm (No. 183.3.1417): the positions through the origin are those of 6'm'm,
  // with the same coordinates, site symmetry and moments.
  const setting = Setting.parse(MagneticPointGroup, "6'm'm");
  const positions = setting.wyckoffPositions();
  let checked = 0;
  for (const [position, site, coordinates, printed] of lines(LITVIN_6PMPM)) {
    const found = positions.find((p) => p.coordinates().some((c) => String(c) === coordinates));
    assert.ok(found !== undefined, coordinates);
    assert.equal(`${found.multiplicity()} ${found.siteSymmetrySymbol()}`, `${position.split(' ')[0]} ${site}`, coordinates);
    const k = found.coordinates().findIndex((c) => String(c) === coordinates);
    assert.deepEqual(found.moments()[k], moment(printed), coordinates);
    checked += 1;
  }
  assert.equal(checked, 25);
  // The position of a point, exact or within a tolerance, and its JSON form.
  const e = setting.wyckoffPosition([Rational.ONE, new Rational(-1, 1), Rational.ZERO]);
  assert.equal(e.siteSymmetrySymbol(), ".m'.");
  assert.ok(setting.wyckoffPosition([1, -1 + 1e-7, 0]).equals(e));
  assert.equal(setting.wyckoffPosition([1, -1 + 1e-7, 0], { tolerance: 1e-9 }).siteSymmetrySymbol(), '1');
  assert.ok(MagneticWyckoffPosition.fromJSON(JSON.parse(JSON.stringify(e))).equals(e));
  assert.ok(!e.equals(positions[0]));
  const json = JSON.parse(JSON.stringify(e));
  throwsError(() => MagneticWyckoffPosition.fromJSON({ ...json, moments: json.moments.slice(1) }), RangeError, 'MagneticWyckoffPosition.fromJSON');
  throwsError(() => MagneticWyckoffPosition.fromJSON({ ...json, moments: [[[1, 0]], ...json.moments.slice(1)] }), RangeError, 'MagneticWyckoffPosition.fromJSON');
  throwsError(() => MagneticWyckoffPosition.fromJSON({ ...json, moments: 1 }), TypeError, 'MagneticWyckoffPosition.fromJSON');
  throwsError(() => MagneticWyckoffPosition.fromJSON({ ...json, siteSymmetryOperations: [] }), RangeError, 'MagneticWyckoffPosition.fromJSON');
  throwsKind(() => MagneticWyckoffPosition.fromJSON({ ...json, moments: [[[2 ** 53, 0, 0], [0, 0, 0], [0, 0, 0]], ...json.moments.slice(1)] }), 'Overflow');
  throwsError(() => e.equals(json), TypeError, 'MagneticWyckoffPosition.equals');
  throwsError(() => setting.wyckoffPosition([Rational.ZERO, Rational.ZERO, Rational.ZERO], { tolerance: 1e-3 }), TypeError, 'Setting.wyckoffPosition');
  throwsError(() => setting.wyckoffPosition([0, 0]), RangeError, 'Setting.wyckoffPosition');
  // A grey group admits no moment.
  assert.ok(MagneticPointGroup.of("6mm1'").standardSetting().wyckoffPositions().every((p) => p.moments().every((m) => m.every((row) => row.every((x) => x === 0)))));
});

test('the site symmetry of a magnetic point group is magnetic, and so is its point group', () => {
  // The surface (001) of m'm'm keeps 2 along z and the primed mirrors: m'm'2, which allows
  // piezoelectricity and ferromagnetism along z.
  const s = Setting.parse(MagneticPointGroup, "m'm'm");
  const surface = s.siteSymmetry(new Hkl(0, 0, 1));
  assert.ok(surface.group.every((op) => typeof op.timeReversal() === 'boolean'));
  const found = surface.pointGroup();
  assert.equal(found.key(), MagneticPointGroup.of("m'm'2"));
  assert.ok(found.setting()?.isStandard());
  assert.ok(found.key().allowsProperty('Piezoelectric') && found.key().allowsProperty('Ferromagnetic'));
  assert.ok(Identified.fromJSON(MagneticPointGroup, JSON.parse(JSON.stringify(found))).equals(found));
  // Read back from its JSON form, the site symmetry is that of the crate, and so is its group.
  const read = SiteSymmetry.fromJSON(JSON.parse(JSON.stringify(surface)));
  assert.ok(read.equals(surface));
  assert.ok(read.pointGroup().equals(found));
  // A lattice direction, a point exact and in floating point, and orbits.
  assert.equal(s.siteSymmetry(new Uvw(0, 0, 1)).multiplicity, 2);
  const half = new Rational(1, 2);
  assert.equal(MagneticPointGroup.of("4'/m").standardSetting().siteSymmetry([Rational.ZERO, Rational.ZERO, half]).multiplicity, 2);
  assert.equal(s.siteSymmetry([0, 0, 0.3]).pointGroup().key(), MagneticPointGroup.of("m'm'2"));
  assert.equal(s.orbit(new Hkl(1, 0, 0)).length, 2);
  assert.equal(s.orbit([0.1, 0.2, 0.3]).length, 8);
  // In the plane, of which the crate has no magnetic family, operations with time reversal have no
  // point group.
  const plane = { ...JSON.parse(JSON.stringify(PlanePointGroup.of('2').standardSetting().siteSymmetry([Rational.ZERO, Rational.ZERO]))) };
  plane.group = plane.group.map((op) => ({ ...op, timeReversal: false }));
  throwsError(() => SiteSymmetry.fromJSON(plane).pointGroup(), RangeError, 'SiteSymmetry.pointGroup');
  // In the text of the Cartesian groups with time reversal, the one of the methods of one
  // dimension.
  const text = (operation) => `${operation}: the crate has this for groups with time reversal of dimension 3 only, not of dimension 2`;
  assert.throws(() => SiteSymmetry.fromJSON(plane).pointGroup(), new RangeError(text('SiteSymmetry.pointGroup')));
  const cartesian = new CartesianGroup([new CartesianOp([[-1, 0], [0, -1]], { timeReversal: true })]);
  assert.throws(() => cartesian.pointGroup(), new RangeError(text('CartesianGroup.pointGroup')));
});

test('a method of the groups without time reversal is refused for a magnetic one', () => {
  const s = MagneticPointGroup.of("4'").standardSetting();
  throwsError(() => s.crystalForms(), TypeError, 'Setting.crystalForms');
  throwsError(() => s.wyckoffDistances([0, 0, 0]), TypeError, 'Setting.wyckoffDistances');
  throwsError(() => s.pointGroup(), TypeError, 'Setting.pointGroup');
  throwsError(() => s.pointGroupMap(), TypeError, 'Setting.pointGroupMap');
  throwsError(() => Setting.parse(BlackWhitePointGroup, "4'"), TypeError, 'Setting.parse');
  throwsError(() => Setting.fromJSON(BlackWhitePointGroup, "4'"), TypeError, 'Setting.fromJSON');
  // The Cartesian group of a magnetic setting identifies its magnetic group, a caller's group too.
  const caller = new CartesianGroup(s.cartesianOperations());
  assert.equal(caller.pointGroup()?.key(), MagneticPointGroup.of("4'"));
  assert.ok(CartesianIdentified.fromJSON(MagneticPointGroup, JSON.parse(JSON.stringify(caller.pointGroup()))).equals(caller.pointGroup()));
});
