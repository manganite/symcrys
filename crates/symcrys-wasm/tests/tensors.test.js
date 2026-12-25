// The property tensors (`crates/MAPPING.md`, "Tensors"): the enumerations, the specifications,
// the forms of the crystal classes and of Cartesian groups against ITA 2016 Table 3.2.2.1 (p. 738)
// and ITC Vol. D § 1.1.4.10.6 (pp. 27–29), which `print.js` holds, the piezoelectric tensor of -43m
// against Yariv 1975 Table 16.1 (pp. 410–411), the ferromagnetic form of 2' against ITC Vol. D
// Table 1.5.2.4 (p. 113), Voigt's notation against ITC Vol. D § 1.1.4.10 (pp. 24–27) and
// eq. (1.5.7.4) (p. 134), the sign of an axial tensor against § 1.1.4.5.3.3 (p. 14); the tensors
// held in the module (rule Q), the JSON forms, equality, and the refusals of the boundary and of
// the crate.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  CartesianGroup,
  CartesianOp,
  CrystalClass,
  IntrinsicSymmetry,
  MagneticTensorProperty,
  MagneticTensorSpec,
  OrthogonalMatrix,
  PlanePointGroup,
  SymcrysError,
  Tensor,
  ComponentClass,
  TensorForm,
  TensorKind,
  TensorProperty,
  TensorRank,
  TensorSpec,
  TimeParity,
  VoigtFactor,
  tolerances,
} from 'symcrys';
import { ACENTRIC_CLASSES, RANK_4_COUNTS, lines } from './print.js';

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

const PIEZOELECTRIC = TensorProperty.spec('Piezoelectric');
const PYROELECTRIC = TensorProperty.spec('Pyroelectric');
const GYROTROPIC = TensorProperty.spec('Gyrotropic');

test('the crystal classes have the printed tensor properties and numbers of components', () => {
  // ITA 2016 Table 3.2.2.1 (p. 738): the numbers of independent components of the pyroelectric,
  // piezoelectric and optically active tensors of the 21 noncentrosymmetric classes.
  for (const [symbol, pyro, piezo, gyro] of lines(ACENTRIC_CLASSES)) {
    const key = CrystalClass.of(symbol);
    const setting = key.settingWith({ symbol });
    for (const [spec, property, printed] of [
      [PYROELECTRIC, 'Pyroelectric', pyro],
      [PIEZOELECTRIC, 'Piezoelectric', piezo],
      [GYROTROPIC, 'Gyrotropic', gyro],
    ]) {
      const count = printed === '-' ? 0 : Number(printed);
      assert.equal(setting.tensorForm(spec).parameters().length, count, `${symbol} ${property}`);
      assert.equal(key.allowsProperty(property), count > 0, `${symbol} ${property}`);
      assert.equal(setting.cartesianGroup().allowsProperty(property), count > 0, `${symbol} ${property}`);
    }
    assert.deepEqual(setting.cartesianGroup().allowedProperties(), key.allowedProperties(), symbol);
  }
  // The printed totals over the 32 classes: 10 pyroelectric, 20 piezoelectric, 15 optically active.
  const count = (property) => CrystalClass.ALL.filter((c) => c.allowsProperty(property)).length;
  assert.deepEqual([count('Pyroelectric'), count('Piezoelectric'), count('Gyrotropic')], [10, 20, 15]);
});

test('the fourth-rank tensors of the crystal classes have the printed numbers of components', () => {
  // ITC Vol. D § 1.1.4.10.6 (pp. 27–29): p of both index pairs symmetric, c of pairs also
  // exchangeable.
  const pairs = new TensorSpec('Four', 'Polar', 'SymmetricPairs');
  const elastic = new TensorSpec('Four', 'Polar', 'SymmetricPairsExchangeable');
  let checked = 0;
  for (const [classes, p, c] of lines(RANK_4_COUNTS)) {
    for (const printed of classes.split(' ')) {
      const symbol = { '4/mm': '4/mmm', '6/mm': '6/mmm' }[printed] ?? printed;
      const setting = CrystalClass.of(symbol).settingWith({ symbol });
      assert.equal(setting.tensorForm(pairs).parameters().length, Number(p), `${symbol} p`);
      assert.equal(setting.tensorForm(elastic).parameters().length, Number(c), `${symbol} c`);
      checked += 1;
    }
  }
  assert.equal(checked, 32);
});

test('the piezoelectric tensor of -43m has d14 = d25 = d36 alone', () => {
  // Yariv 1975, Table 16.1 (pp. 410–411): d_xyz = d_xzy = d_yzx = d_yxz = d_zxy = d_zyx, the
  // components 5, 7, 11, 15, 19 and 21 in base 3.
  const form = CrystalClass.of('-43m').standardSetting().tensorForm(PIEZOELECTRIC);
  assert.equal(form.rank(), 'Three');
  assert.deepEqual(form.parameters(), [[0, 1, 2]]);
  const nonZero = form.basis()[0].flatMap((x, i) => (x === 0 ? [] : [[i, x]]));
  assert.deepEqual(nonZero, [[5, 1], [7, 1], [11, 1], [15, 1], [19, 1], [21, 1]]);
  // One relation per other component: each of the five partners equals d_xyz, the others vanish.
  assert.equal(form.relations().length, 26);
  for (const row of form.relations()) assert.equal(row.length, 27);
  // The same form from the operations of the class written to six decimals.
  const group = new CartesianGroup(rounded(CrystalClass.of('-43m').standardSetting()), { tolerance: 1e-5 });
  assert.ok(group.tensorForm(PIEZOELECTRIC).equals(form));
});

test('a magnetic Cartesian group has the printed time-odd form', () => {
  // 2' along z allows a spontaneous magnetization normal to the axis (ITC Vol. D Table 1.5.2.4,
  // p. 113): the ferromagnetic form has the parameters x and y.
  const twoPrime = new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]], { timeReversal: true });
  const group = new CartesianGroup([twoPrime]);
  const ferromagnetic = MagneticTensorProperty.spec('Ferromagnetic');
  assert.deepEqual(group.tensorForm(ferromagnetic).parameters(), [[0], [1]]);
  assert.equal(group.allowsProperty('Ferromagnetic'), true);
  assert.ok(group.allowedProperties().includes('Magnetoelectric'));
  // The time-even pyroelectric vector stays along the axis.
  assert.deepEqual(group.tensorForm(MagneticTensorSpec.from(PYROELECTRIC)).parameters(), [[2]]);
  // A specification of the other kind, a property of the other kind, a group of the plane.
  throwsError(() => group.tensorForm(PYROELECTRIC), TypeError, 'CartesianGroup.tensorForm');
  throwsError(() => group.tensorForm('Pyroelectric'), TypeError, 'CartesianGroup.tensorForm');
  const plain = CrystalClass.of('2').standardSetting().cartesianGroup();
  throwsError(() => plain.tensorForm(ferromagnetic), TypeError, 'CartesianGroup.tensorForm');
  throwsError(() => plain.allowsProperty('Ferromagnetic'), TypeError, 'CartesianGroup.allowsProperty');
  throwsError(() => plain.allowsProperty(7), TypeError, 'CartesianGroup.allowsProperty');
  const plane = PlanePointGroup.of('4mm').standardSetting().cartesianGroup();
  throwsError(() => plane.tensorForm(PYROELECTRIC), RangeError, 'CartesianGroup.tensorForm');
  assert.throws(
    () => plane.tensorForm(PYROELECTRIC),
    new RangeError('CartesianGroup.tensorForm: symcrys has this for groups of dimension 3 only, not of dimension 2'),
  );
  throwsError(() => plane.allowsProperty('Pyroelectric'), RangeError, 'CartesianGroup.allowsProperty');
  throwsError(() => plane.allowedProperties(), RangeError, 'CartesianGroup.allowedProperties');
});

test('the tensor forms of a setting take the specification of the family', () => {
  const setting = CrystalClass.of('6mm').standardSetting();
  const form = setting.tensorForm(PYROELECTRIC);
  // 6mm: a pyroelectric vector along [001] (ITA 2016 Table 3.2.2.1, p. 738).
  assert.deepEqual(form.basis(), [[0, 0, 1]]);
  assert.deepEqual(form.relations(), [[1, 0, 0], [0, 1, 0]]);
  throwsError(() => setting.tensorForm(MagneticTensorSpec.from(PYROELECTRIC)), TypeError, 'Setting.tensorForm');
  throwsError(() => setting.tensorForm({ rank: 'One' }), TypeError, 'Setting.tensorForm');
  throwsError(
    () => PlanePointGroup.of('4mm').standardSetting().tensorForm(PYROELECTRIC),
    TypeError,
    'Setting.tensorForm',
  );
});

test('the enumerations of the tensors are those of the crate, with their text forms', () => {
  assert.deepEqual(TensorRank.ALL, ['Zero', 'One', 'Two', 'Three', 'Four']);
  assert.deepEqual(TensorRank.ALL.map(TensorRank.number), [0, 1, 2, 3, 4]);
  assert.deepEqual([0, 1, 2, 3, 4].map(TensorRank.from), TensorRank.ALL);
  assert.equal(TensorRank.compare('Four', 'Zero'), 1);
  throwsKind(() => TensorRank.from(5), 'InvalidInput');
  throwsError(() => TensorRank.from(-1), RangeError, 'TensorRank.from');
  throwsError(() => TensorRank.from(1.5), TypeError, 'TensorRank.from');
  throwsKind(() => TensorRank.from(2 ** 53), 'Overflow', { operation: 'TensorRank.from' });
  throwsError(() => TensorRank.number('Five'), TypeError, 'TensorRank.number');
  for (const kind of ['Polar', 'Axial']) assert.equal(TensorKind.parse(TensorKind.format(kind)), kind);
  throwsKind(() => TensorKind.parse('chiral'), 'Parse');
  for (const parity of ['Even', 'Odd']) assert.equal(TimeParity.parse(TimeParity.format(parity)), parity);
  assert.equal(IntrinsicSymmetry.ALL.length, 7);
  for (const s of IntrinsicSymmetry.ALL) assert.equal(IntrinsicSymmetry.parse(IntrinsicSymmetry.format(s)), s);
  // An intrinsic symmetry applies at the ranks of its permutations.
  const applies = (s) => TensorRank.ALL.filter((r) => IntrinsicSymmetry.appliesAt(s, r));
  assert.deepEqual(applies('General'), TensorRank.ALL);
  assert.deepEqual(applies('SymmetricFirstPair'), ['Two', 'Three', 'Four']);
  assert.deepEqual(applies('Antisymmetric'), ['Two']);
  assert.deepEqual(applies('SymmetricPairsExchangeable'), ['Four']);
  throwsError(() => IntrinsicSymmetry.appliesAt('General', 'Five'), TypeError, 'IntrinsicSymmetry.appliesAt');
  assert.deepEqual(TensorProperty.ALL.map((p) => MagneticTensorProperty.parse(TensorProperty.format(p))), TensorProperty.ALL);
  for (const p of MagneticTensorProperty.ALL) {
    assert.equal(MagneticTensorProperty.parse(MagneticTensorProperty.format(p)), p);
  }
  assert.deepEqual([VoigtFactor.factor('One'), VoigtFactor.factor('Two')], [1, 2]);
  throwsError(() => VoigtFactor.factor('Three'), TypeError, 'VoigtFactor.factor');
});

test('the properties have the specifications of their tensors', () => {
  // ITC Vol. D: the pyroelectric vector polar (§ 1.1.4.10, p. 24), the gyration tensor axial and
  // symmetric, the piezoelectric d_ijk symmetric in jk (§ 1.1.4.10.3, p. 24); the magnetization
  // axial and time-odd, the magnetoelectric α_ij axial, of rank 2, time-odd (§ 1.5.8.1, p. 140),
  // the piezomagnetic Λ_ijk axial, symmetric in jk, time-odd (§ 1.5.7, p. 134).
  const fields = (s) => [s.rank(), s.kind(), s.intrinsicSymmetry()];
  assert.deepEqual(TensorProperty.ALL.map((p) => fields(TensorProperty.spec(p))), [
    ['One', 'Polar', 'General'],
    ['One', 'Axial', 'General'],
    ['Two', 'Axial', 'SymmetricFirstPair'],
    ['Three', 'Polar', 'SymmetricLastPair'],
  ]);
  const magnetic = (p) => {
    const s = MagneticTensorProperty.spec(p);
    return [...fields(s.spec()), s.timeParity()];
  };
  assert.deepEqual(magnetic('Ferromagnetic'), ['One', 'Axial', 'General', 'Odd']);
  assert.deepEqual(magnetic('Magnetoelectric'), ['Two', 'Axial', 'General', 'Odd']);
  assert.deepEqual(magnetic('Piezomagnetic'), ['Three', 'Axial', 'SymmetricLastPair', 'Odd']);
  for (const p of TensorProperty.ALL) {
    assert.ok(MagneticTensorProperty.spec(p).equals(MagneticTensorSpec.from(TensorProperty.spec(p))), p);
  }
  // Λ_i4 = 2Λ_i23 (eq. (1.5.7.4), p. 134); the others name no factors.
  assert.deepEqual(MagneticTensorProperty.voigtFactors('Piezomagnetic'), ['Two']);
  assert.equal(MagneticTensorProperty.voigtFactors('Magnetoelectric'), undefined);
  throwsError(() => TensorProperty.spec('Ferromagnetic'), TypeError, 'TensorProperty.spec');
  throwsError(() => MagneticTensorProperty.spec('Elastic'), TypeError, 'MagneticTensorProperty.spec');
});

test('a specification is checked by the crate, compared and read back from JSON', () => {
  const spec = new TensorSpec('Three', 'Polar', 'SymmetricLastPair');
  assert.ok(spec.equals(PIEZOELECTRIC));
  assert.ok(!spec.equals(new TensorSpec('Three', 'Axial', 'SymmetricLastPair')));
  assert.ok(Object.isFrozen(spec));
  assert.ok(TensorSpec.fromJSON(JSON.parse(JSON.stringify(spec))).equals(spec));
  throwsKind(() => new TensorSpec('Three', 'Polar', 'Antisymmetric'), 'InvalidInput');
  throwsError(() => new TensorSpec('Six', 'Polar', 'General'), TypeError, 'TensorSpec');
  throwsError(() => TensorSpec.fromJSON('Three'), TypeError, 'TensorSpec.fromJSON');
  assert.throws(
    () => TensorSpec.fromJSON({ rank: 'One', kind: 'Polar', intrinsicSymmetry: 'Antisymmetric' }),
    (e) => e instanceof SymcrysError && e.kind === 'InvalidInput' && e.data.operation === 'TensorSpec.fromJSON',
  );
  throwsError(() => spec.equals({}), TypeError, 'TensorSpec.equals');
  const odd = new MagneticTensorSpec(spec, 'Odd');
  assert.ok(odd.spec().equals(spec));
  assert.equal(odd.timeParity(), 'Odd');
  assert.ok(!odd.equals(MagneticTensorSpec.from(spec)));
  assert.ok(MagneticTensorSpec.fromJSON(JSON.parse(JSON.stringify(odd))).equals(odd));
  throwsError(() => new MagneticTensorSpec(spec, 'Sideways'), TypeError, 'MagneticTensorSpec');
  throwsError(() => new MagneticTensorSpec('Three', 'Odd'), TypeError, 'MagneticTensorSpec');
  throwsError(() => MagneticTensorSpec.from(odd), TypeError, 'MagneticTensorSpec.from');
  throwsError(() => MagneticTensorSpec.fromJSON({ spec: 1, timeParity: 'Odd' }), TypeError, 'MagneticTensorSpec.fromJSON');
  throwsError(() => odd.equals(spec), TypeError, 'MagneticTensorSpec.equals');
});

test('the component classes of a form are the relations of its basis', () => {
  const elastic = new TensorSpec('Four', 'Polar', 'SymmetricPairsExchangeable');
  for (const name of ['1', '2/m', '3', '32', '4', '6/mmm', 'm-3m']) {
    const form = CrystalClass.of(name).standardSetting().tensorForm(elastic);
    const flat = (c) => c.reduce((n, i) => 3 * n + i, 0);
    const column = (c) => form.basis().map((row) => row[flat(c)]);
    const classes = form.componentClasses();
    const zero = form.basis()[0].map((_, c) => form.basis().every((row) => row[c] === 0));
    assert.equal(classes.flatMap((c) => c.components()).length, zero.filter((z) => !z).length, name);
    assert.deepEqual(classes.filter((c) => c.isIndependent()).map((c) => c.components()[0]), form.parameters(), name);
    for (const one of classes) {
      const first = column(one.components()[0]);
      one.components().forEach((c, k) => {
        assert.deepEqual(column(c), first.map((x) => one.factors()[k] * x + 0), name);
      });
      if (one.isIndependent()) continue;
      const sum = first.map((_, k) =>
        one.terms().reduce((s, [of, x]) => s + x * column(classes[of].components()[0])[k], 0),
      );
      assert.deepEqual(sum, first, name);
    }
  }
});

test('a component class reads back from JSON and refuses parts that do not fit', () => {
  const elastic = new TensorSpec('Four', 'Polar', 'SymmetricPairsExchangeable');
  const form = CrystalClass.of('6/mmm').standardSetting().tensorForm(elastic);
  const json = JSON.parse(JSON.stringify(form));
  for (const one of form.componentClasses()) {
    assert.ok(ComponentClass.fromJSON(JSON.parse(JSON.stringify(one))).equals(one));
  }
  const [a, b] = form.componentClasses();
  assert.ok(!a.equals(b));
  assert.ok(Object.isFrozen(a) && Object.isFrozen(form.componentClasses()[3].terms()[0]));
  throwsError(() => a.equals({}), TypeError, 'ComponentClass.equals');
  throwsError(() => new ComponentClass(), TypeError, 'ComponentClass');
  const one = json.componentClasses[3];
  const refused = (change, error = RangeError) =>
    throwsError(() => ComponentClass.fromJSON({ ...one, ...change }), error, 'ComponentClass.fromJSON');
  refused({ components: [] });
  refused({ components: [[0, 3, 0, 1], ...one.components.slice(1)] });
  refused({ components: [[0, 1], ...one.components.slice(1)] });
  refused({ components: [one.components[0], one.components[2], one.components[1], ...one.components.slice(3)] });
  refused({ components: one.components.map(() => one.components[0]) });
  refused({ components: [[0, 0, 0, 0, 0]], factors: [1] });
  refused({ factors: one.factors.slice(1) });
  refused({ factors: [2, ...one.factors.slice(1)] });
  refused({ terms: [[0, 1]] });
  refused({ terms: [[1, 1], [0, 1]] });
  refused({ terms: [[0, 1], [0, 1]] });
  refused({ factors: ['1', ...one.factors.slice(1)] }, TypeError);
  refused({ terms: [[0]] });
  refused({ terms: [[-1, 1]] });
  refused({ terms: [[0, Infinity]] });
  refused({ terms: [0] }, TypeError);
  refused({ terms: undefined }, TypeError);
  // A class with terms begins with its lowest component.
  const two = { components: [[1, 1], [2, 2]], factors: [1, 1], terms: [[0, 1], [1, 1]] };
  assert.equal(ComponentClass.fromJSON(two).components().length, 2);
  throwsError(() => ComponentClass.fromJSON({ ...two, components: [[2, 2], [1, 1]] }), RangeError, 'ComponentClass.fromJSON');
  const without = { ...json, componentClasses: undefined };
  throwsError(() => TensorForm.fromJSON(without), TypeError, 'TensorForm.fromJSON');
  for (const componentClasses of [
    [],
    json.componentClasses.slice(1),
    // Two classes exchanged.
    [json.componentClasses[1], json.componentClasses[0], ...json.componentClasses.slice(2)],
    // A term that names the dependent class.
    json.componentClasses.with(3, { ...one, terms: [[0, 0.5], [3, -0.5]] }),
    // A component of the first class in the second one too.
    json.componentClasses.with(1, {
      ...json.componentClasses[1],
      components: [...json.componentClasses[1].components, json.componentClasses[0].components.at(-1)],
      factors: [...json.componentClasses[1].factors, 1],
    }),
    // The dependent class as an independent one.
    json.componentClasses.with(3, { ...one, terms: [] }),
  ]) {
    throwsError(() => TensorForm.fromJSON({ ...json, componentClasses }), RangeError, 'TensorForm.fromJSON');
  }
  const wrong = (changed) => ({ ...json, componentClasses: [changed, ...json.componentClasses.slice(1)] });
  throwsError(() => TensorForm.fromJSON(wrong({ components: [[2]], factors: [1], terms: [] })), RangeError, 'TensorForm.fromJSON');
  throwsError(() => TensorForm.fromJSON(wrong({ ...one, terms: [[1, 1], [99, 1]] })), RangeError, 'TensorForm.fromJSON');
});

test('a form reads back from JSON and refuses parts the crate never gives together', () => {
  const form = CrystalClass.of('mm2').standardSetting().tensorForm(PIEZOELECTRIC);
  const json = JSON.parse(JSON.stringify(form));
  assert.ok(TensorForm.fromJSON(json).equals(form));
  assert.ok(!form.equals(CrystalClass.of('222').standardSetting().tensorForm(PIEZOELECTRIC)));
  throwsError(() => form.equals(json), TypeError, 'TensorForm.equals');
  throwsError(() => TensorForm.fromJSON([]), TypeError, 'TensorForm.fromJSON');
  throwsError(() => TensorForm.fromJSON({ ...json, rank: 'Five' }), TypeError, 'TensorForm.fromJSON');
  throwsError(() => TensorForm.fromJSON({ ...json, basis: [[1, 2]] }), RangeError, 'TensorForm.fromJSON');
  throwsError(() => TensorForm.fromJSON({ ...json, basis: json.basis.slice(1) }), RangeError, 'TensorForm.fromJSON');
  throwsError(() => TensorForm.fromJSON({ ...json, parameters: [[0, 1, 3], ...json.parameters.slice(1)] }), RangeError, 'TensorForm.fromJSON');
  throwsError(() => TensorForm.fromJSON({ ...json, parameters: [[0, 1], ...json.parameters.slice(1)] }), RangeError, 'TensorForm.fromJSON');
  throwsError(() => TensorForm.fromJSON({ ...json, relations: json.relations.slice(1) }), RangeError, 'TensorForm.fromJSON');
  throwsError(() => TensorForm.fromJSON({ ...json, relations: [[Infinity, ...json.relations[0].slice(1)], ...json.relations.slice(1)] }), RangeError, 'TensorForm.fromJSON');
  throwsKind(
    () => TensorForm.fromJSON({ ...json, parameters: [[0, 1, 2 ** 53], ...json.parameters.slice(1)] }),
    'Overflow',
  );
});

test('a tensor is checked within the tolerance and turned into another frame', () => {
  // A symmetric tensor of rank 2 in the plane, its dimension that of its components.
  const symmetric = new TensorSpec('Two', 'Polar', 'TotallySymmetric');
  assert.deepEqual(new Tensor(symmetric, [1, 2, 2, 3]).components(), [1, 2, 2, 3]);
  throwsKind(() => new Tensor(symmetric, [1, 2, 2.5, 3]), 'NotIntrinsicallySymmetric', {
    operation: 'Tensor',
    component: 1,
    partner: 2,
    // Each component relative to the largest, as the crate compares them.
    deviation: Math.abs(2 / 3 - 2.5 / 3),
  });
  assert.deepEqual(new Tensor(symmetric, [1, 2, 2 + 1e-4, 3], { tolerance: 1e-3 }).components(), [1, 2, 2 + 1e-4, 3]);
  throwsKind(() => new Tensor(symmetric, [1, 2, 2, 3], { tolerance: 2 }), 'InvalidTolerance');
  // The kind of the tolerance names what it compares: the components of a tensor.
  assert.throws(() => new Tensor(symmetric, [1, 2, 2, 3], { tolerance: 2 }), (e) => {
    assert.equal(e.data.kind, 'components of tensors', e.message);
    assert.equal(e.data.bound, tolerances.COMPONENTS_TOLERANCE_BOUND);
    return true;
  });
  throwsKind(() => new Tensor(symmetric, [1, 2, 2, NaN]), 'NotFinite');
  throwsError(() => new Tensor(symmetric, [1, 2, 2]), RangeError, 'Tensor');
  throwsKind(() => new Tensor(symmetric, [1, 2, 2, 3], { dimension: 3 }), 'InvalidInput');
  throwsError(() => new Tensor(symmetric, [1, 2, 2, 3], { dimension: 4 }), RangeError, 'Tensor');
  throwsError(() => new Tensor(symmetric, [1, 2, 2, '3']), TypeError, 'Tensor');
  throwsError(() => new Tensor(symmetric, [1, 2, 2, 3], { size: 2 }), TypeError, 'Tensor');
  throwsError(() => new Tensor('Two', [1]), TypeError, 'Tensor');
  // A tensor of rank 0 has one component in every dimension: the dimension is given.
  const scalar = new TensorSpec('Zero', 'Polar', 'General');
  assert.throws(() => new Tensor(scalar, [5]), (e) => {
    assert.equal(e.constructor, RangeError, String(e));
    assert.equal(e.message, 'Tensor: a tensor of rank 0 has one component in every dimension: pass { dimension: 1, 2 or 3 }');
    return true;
  });
  const five = new Tensor(scalar, [5], { dimension: 2 });
  assert.equal(JSON.parse(JSON.stringify(five)).dimension, 2);
  assert.ok(!five.equals(new Tensor(scalar, [5], { dimension: 3 })));
  // An axial vector keeps its direction under the mirror normal to it, a polar one does not (ITC
  // Vol. D § 1.1.4.5.3.3, p. 14).
  const mirror = new OrthogonalMatrix([[1, 0, 0], [0, 1, 0], [0, 0, -1]]);
  assert.deepEqual(new Tensor(TensorProperty.spec('Ferroaxial'), [0, 0, 1]).rotated(mirror).components(), [0, 0, 1]);
  assert.deepEqual(new Tensor(PYROELECTRIC, [0, 0, 1]).rotated(mirror).components(), [0, 0, -1]);
  // The quarter turn about z takes t_xx = 1 of a symmetric tensor to t'_yy = 1.
  const turn = new OrthogonalMatrix([[0, 1, 0], [-1, 0, 0], [0, 0, 1]]);
  const xx = new Tensor(symmetric, [1, 0, 0, 0, 0, 0, 0, 0, 0]);
  assert.deepEqual(xx.rotated(turn).components(), [0, 0, 0, 0, 1, 0, 0, 0, 0]);
  assert.ok(xx.rotated(turn).spec().equals(symmetric));
  throwsError(() => xx.rotated(new OrthogonalMatrix([[0, 1], [1, 0]])), RangeError, 'Tensor.rotated');
  assert.throws(
    () => xx.rotated(new OrthogonalMatrix([[0, 1], [1, 0]])),
    new RangeError('Tensor.rotated: the matrix is of dimension 2, and the dimension is 3: pass one of dimension 3'),
  );
  throwsError(() => xx.rotated([[1, 0, 0], [0, 1, 0], [0, 0, 1]]), TypeError, 'Tensor.rotated');
  throwsKind(() => new Tensor(PYROELECTRIC, [1.5e308, 1.5e308, 0]).rotated(new OrthogonalMatrix([[0.6, 0.8, 0], [-0.8, 0.6, 0], [0, 0, 1]])), 'OutOfRange');
  // The JSON form writes the data it was made from.
  const held = new Tensor(symmetric, [1, 2, 2 + 1e-4, 3], { tolerance: 1e-3 });
  const json = JSON.parse(JSON.stringify(held));
  assert.deepEqual(json, {
    spec: { rank: 'Two', kind: 'Polar', intrinsicSymmetry: 'TotallySymmetric' },
    components: [1, 2, 2 + 1e-4, 3],
    dimension: 2,
    tolerance: 1e-3,
  });
  assert.ok(Tensor.fromJSON(json).equals(held));
  // A rotated tensor keeps the tolerance of its source, within which its JSON form reads back.
  const quarter = new OrthogonalMatrix([[0, 1], [-1, 0]]);
  const rotated = held.rotated(quarter);
  assert.equal(JSON.parse(JSON.stringify(rotated)).tolerance, 1e-3);
  assert.ok(Tensor.fromJSON(JSON.parse(JSON.stringify(rotated))).equals(rotated));
  throwsKind(() => Tensor.fromJSON({ ...json, tolerance: undefined }), 'NotIntrinsicallySymmetric', {
    operation: 'Tensor.fromJSON',
    component: 1,
    partner: 2,
    deviation: Math.abs(2 / 3 - (2 + 1e-4) / 3),
  });
  throwsError(() => Tensor.fromJSON(null), TypeError, 'Tensor.fromJSON');
  throwsError(() => held.equals(json), TypeError, 'Tensor.equals');
});

test('a rotated tensor reads back from its JSON form', () => {
  // t₀₁ = 1.8·10⁻⁵ against t₁₀ = 0, within the default tolerance of the largest component 2;
  // turned by 45°, the result has the intrinsic symmetry exactly.
  const c = Math.sqrt(0.5);
  const tensor = new Tensor(new TensorSpec('Two', 'Polar', 'TotallySymmetric'), [2, 1.8e-5, 0, 0]);
  const rotated = tensor.rotated(new OrthogonalMatrix([[c, -c], [c, c]]));
  const [, xy, yx] = rotated.components();
  assert.equal(xy, yx);
  assert.ok(Tensor.fromJSON(JSON.parse(JSON.stringify(rotated))).equals(rotated));
});

test("Voigt's notation is that of print", () => {
  // The strain with the factor 2: S4 = 2S23, S5 = 2S31, S6 = 2S12 (ITC Vol. D § 1.1.4.10.2,
  // p. 24), the stress with the factor 1.
  const symmetric = new TensorSpec('Two', 'Polar', 'TotallySymmetric');
  const strain = new Tensor(symmetric, [1, 6, 5, 6, 2, 4, 5, 4, 3]);
  assert.deepEqual(strain.toVoigt(['Two']), [1, 2, 3, 8, 10, 12]);
  assert.deepEqual(strain.toVoigt(['One']), [1, 2, 3, 4, 5, 6]);
  assert.ok(Tensor.readVoigt(symmetric, [1, 2, 3, 8, 10, 12], ['Two']).equals(strain));
  // The piezoelectric d_iα = d_ijk + d_ikj for α = 4, 5, 6, and e_iα = e_ijk (§ 1.1.4.10.3, p. 24).
  const d14 = [[0, 0, 0, 1, 0, 0], [0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0]];
  const d = Tensor.readVoigt(PIEZOELECTRIC, d14, ['Two']);
  assert.equal(d.components()[5], 0.5);
  assert.deepEqual(d.toVoigt(['Two']), d14);
  assert.deepEqual(d.toVoigt(['One']), [[0, 0, 0, 0.5, 0, 0], [0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0]]);
  // Symmetric in the first pair, 6 × 3; rank 4 with symmetric pairs, 6 × 6.
  const first = new TensorSpec('Three', 'Polar', 'SymmetricFirstPair');
  const sixByThree = Tensor.readVoigt(first, [[1, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]], ['One']);
  assert.equal(sixByThree.toVoigt(['One']).length, 6);
  const elastic = new TensorSpec('Four', 'Polar', 'SymmetricPairsExchangeable');
  const identity = Array.from({ length: 6 }, (_, i) => Array.from({ length: 6 }, (_, j) => (i === j ? 1 : 0)));
  assert.deepEqual(Tensor.readVoigt(elastic, identity, ['One', 'One']).toVoigt(['One', 'One']), identity);
  // The refusals.
  throwsError(() => Tensor.readVoigt(symmetric, [1, 2, 3, 4, 5], ['Two']), RangeError, 'Tensor.readVoigt');
  throwsError(() => Tensor.readVoigt(symmetric, [[1, 2, 3]], ['Two']), RangeError, 'Tensor.readVoigt');
  throwsError(() => Tensor.readVoigt(symmetric, [1, 2, 3, 4, 5, 6], ['Three']), TypeError, 'Tensor.readVoigt');
  throwsKind(() => Tensor.readVoigt(symmetric, d14, ['Two']), 'InvalidInput');
  throwsKind(() => Tensor.readVoigt(symmetric, [1, 2, 3, 4, 5, 6], ['Two', 'Two']), 'InvalidInput');
  throwsKind(() => Tensor.readVoigt(new TensorSpec('Two', 'Polar', 'General'), [1, 2, 3, 4, 5, 6], ['Two']), 'InvalidInput');
  throwsKind(() => strain.toVoigt(['Two', 'Two']), 'InvalidInput', {
    operation: 'Tensor.toVoigt',
    reason:
      'the number of factors is not the number of pairs of indices that Voigt\'s notation contracts, one at rank 2 and 3 and two at rank 4: pass one factor for rank 2 and 3, two for rank 4',
  });
  throwsError(() => new Tensor(symmetric, [1, 2, 2, 3]).toVoigt(['Two']), RangeError, 'Tensor.toVoigt');
  assert.throws(
    () => new Tensor(symmetric, [1, 2, 2, 3]).toVoigt(['Two']),
    new RangeError('Tensor.toVoigt: symcrys has this for tensors of dimension 3 only, not of dimension 2'),
  );
  throwsError(() => strain.toVoigt('Two'), TypeError, 'Tensor.toVoigt');
});

test('the specification of a magnetic one is read by its own reader, named as the outer', () => {
  assert.throws(
    () => MagneticTensorSpec.fromJSON({ spec: 3, timeParity: 'Odd' }),
    new TypeError('MagneticTensorSpec.fromJSON: the JSON form of TensorSpec is an object { rank, kind, intrinsicSymmetry }, not number; in spec'),
  );
  assert.throws(
    () => MagneticTensorSpec.fromJSON({ spec: { rank: 'One', kind: 'Polar', intrinsicSymmetry: 'Antisymmetric' }, timeParity: 'Odd' }),
    (e) => e instanceof SymcrysError && e.kind === 'InvalidInput' && e.data.operation === 'MagneticTensorSpec.fromJSON',
  );
});
