// The vocabulary of the point groups (`crates/MAPPING.md`, the modules `crystal_classes`,
// `plane_point_groups` and `line_point_groups`): the crystal systems and crystal families of space
// and of the plane, the types of crystal form with their eigensymmetries, the condition on (hhl),
// the tensor properties and the holohedries of the lattice systems of space and of the plane, with
// the values that the crate's tests anchor in print (ITA 2016 Tables 1.3.4.1, 2.1.1.1, 3.1.1.1,
// 3.2.1.3 and 3.2.3.1), and the refusals of the boundary and of the crate.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  CrystalClass,
  CrystalFamily,
  CrystalFormType,
  CrystalSystem,
  Eigensymmetry,
  HhlCondition,
  LatticeSystem,
  LineCrystalFormType,
  LinePointGroup,
  PlaneCrystalFamily,
  PlaneCrystalFormType,
  PlaneCrystalSystem,
  PlaneLatticeSystem,
  PlanePointGroup,
  SymcrysError,
  TensorProperty,
} from 'symcrys';

/** Asserts that `f` throws a `SymcrysError` of the kind. */
function throwsKind(f, kind) {
  assert.throws(f, (e) => {
    assert.ok(e instanceof SymcrysError, String(e));
    assert.equal(e.kind, kind, e.message);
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

test('the crystal systems and families are those of ITA', () => {
  // ITA 2016 Table 2.1.1.1 (p. 143): the trigonal and the hexagonal system form the hexagonal
  // family, whose lattices are hP and hR.
  assert.deepEqual(
    ['Triclinic', 'Monoclinic', 'Orthorhombic', 'Tetragonal', 'Trigonal', 'Hexagonal', 'Cubic'].map(CrystalSystem.crystalFamily),
    ['Triclinic', 'Monoclinic', 'Orthorhombic', 'Tetragonal', 'Hexagonal', 'Hexagonal', 'Cubic'],
  );
  assert.deepEqual(CrystalSystem.latticeSystems('Trigonal'), ['Hexagonal', 'Rhombohedral']);
  assert.deepEqual(CrystalSystem.latticeSystems('Hexagonal'), ['Hexagonal']);
  assert.equal(CrystalSystem.compare('Triclinic', 'Cubic'), -1);
  assert.equal(CrystalFamily.compare('Cubic', 'Hexagonal'), 1);
  assert.equal(PlaneCrystalSystem.compare('Hexagonal', 'Hexagonal'), 0);
  throwsError(() => CrystalSystem.crystalFamily('Rhombohedral'), TypeError);
  throwsError(() => CrystalFamily.compare('Trigonal', 'Cubic'), TypeError);
  throwsError(() => PlaneCrystalSystem.compare('Cubic', 'Square'), TypeError);
  assert.ok(Object.isFrozen(CrystalSystem) && Object.isFrozen(CrystalFamily) && Object.isFrozen(PlaneCrystalSystem));
  // The symbols of the crystal families, the column "Symbol" of the table.
  assert.deepEqual(CrystalFamily.ALL.map(CrystalFamily.symbol), ['a', 'm', 'o', 't', 'h', 'c']);
  throwsError(() => CrystalFamily.symbol('Trigonal'), TypeError);
});

test('the crystal families of the plane are those of ITA', () => {
  // ITA 2016 Table 2.1.1.1 (p. 143), block "Two dimensions": in the plane each crystal system forms
  // the family of its name (§ 1.3.4.4.4, p. 40).
  assert.deepEqual(
    ['Oblique', 'Rectangular', 'Square', 'Hexagonal'].map(PlaneCrystalSystem.crystalFamily),
    ['Oblique', 'Rectangular', 'Square', 'Hexagonal'],
  );
  assert.equal(PlaneCrystalFamily.compare('Oblique', 'Hexagonal'), -1);
  assert.equal(PlaneCrystalFamily.compare('Square', 'Rectangular'), 1);
  throwsError(() => PlaneCrystalSystem.crystalFamily('Trigonal'), TypeError);
  throwsError(() => PlaneCrystalFamily.compare('Monoclinic', 'Square'), TypeError);
  assert.ok(Object.isFrozen(PlaneCrystalFamily));
  assert.deepEqual(PlaneCrystalFamily.ALL.map(PlaneCrystalFamily.symbol), ['m', 'o', 't', 'h']);
  throwsError(() => PlaneCrystalFamily.symbol('Monoclinic'), TypeError);
});

test('the holohedries of the lattice systems are those of ITA', () => {
  // ITA 2016 Table 1.3.4.1 (p. 39).
  assert.deepEqual(LatticeSystem.ALL.map((s) => String(LatticeSystem.holohedry(s))), ['-1', '2/m', 'mmm', '4/mmm', '6/mmm', '-3m', 'm-3m']);
  assert.equal(LatticeSystem.holohedry('Cubic'), CrystalClass.of('m-3m'));
  throwsError(() => LatticeSystem.holohedry('Trigonal'), TypeError);
});

test('the holohedries of the lattice systems of the plane are those of ITA', () => {
  // ITA 2016 Table 3.1.1.1 (a) (p. 699), the groups in full boxes of Table 2.1.1.1 (p. 143).
  assert.deepEqual(PlaneLatticeSystem.ALL.map((s) => String(PlaneLatticeSystem.holohedry(s))), ['2', '2mm', '4mm', '6mm']);
  assert.equal(PlaneLatticeSystem.holohedry('Square'), PlanePointGroup.of('4mm'));
  throwsError(() => PlaneLatticeSystem.holohedry('Cubic'), TypeError);
  throwsError(() => PlaneLatticeSystem.holohedry(4), TypeError);
  // Each crystal system of the plane belongs to the lattice system of its name, and so its groups.
  for (const system of PlaneLatticeSystem.ALL) {
    assert.deepEqual(PlaneCrystalSystem.latticeSystems(system), [system]);
  }
  assert.ok(Object.isFrozen(PlaneCrystalSystem.latticeSystems('Oblique')));
  assert.deepEqual(PlanePointGroup.of('3').latticeSystems(), ['Hexagonal']);
  assert.deepEqual(PlanePointGroup.of('m').latticeSystems(), ['Rectangular']);
  assert.ok(Object.isFrozen(PlanePointGroup.of('m').latticeSystems()));
  throwsError(() => PlaneCrystalSystem.latticeSystems('Trigonal'), TypeError);
});

// ITA 2016 Table 3.2.1.3 (pp. 724–726): the faces and the eigensymmetries of the 47 kinds, in
// printed order.
const FORMS = `1:∞m 2:∞/mm 2:mm2 4:222 4:mm2 4:mmm 8:mmm 4:4mm 4:-42m 4:4/mmm 8:422 8:4mm 8:-42m 8:4/mmm
8:4/mmm 16:4/mmm 3:3m 3:-62m 6:32 6:3m 6:-3m 6:-62m 6:6mm 6:-62m 6:6/mmm 12:-3m 12:622 12:6mm
12:-62m 12:6/mmm 12:6/mmm 24:6/mmm 4:-43m 6:m-3m 8:m-3m 12:23 12:m-3 12:-43m 12:-43m 12:m-3m 24:m-3
24:m-3m 24:m-3m 24:432 24:-43m 24:m-3m 48:m-3m`.split(/\s+/).map((e) => e.split(':'));

test('the types of crystal form are the 47 of ITA with their faces and eigensymmetries', () => {
  assert.equal(CrystalFormType.ALL.length, 47);
  for (const [i, kind] of CrystalFormType.ALL.entries()) {
    const [faces, eigensymmetry] = FORMS[i];
    assert.equal(CrystalFormType.faces(kind), Number(faces), kind);
    assert.deepEqual(CrystalFormType.eigensymmetry(kind), Eigensymmetry.parse(eigensymmetry), kind);
    assert.equal(CrystalFormType.format(kind), CrystalFormType.names(kind)[0]);
    for (const name of CrystalFormType.names(kind)) assert.equal(CrystalFormType.parse(name), kind);
    assert.ok(Object.isFrozen(CrystalFormType.names(kind)));
  }
  // The names, the first the one the kind is named after (Table 3.2.1.3, No. 34 and 42).
  assert.deepEqual(CrystalFormType.names('Cube'), ['cube', 'hexahedron']);
  assert.deepEqual(CrystalFormType.names('TrigonTrioctahedron'), ['trigon-trioctahedron', 'trisoctahedron']);
  // ITA 2016 Table 3.2.3.2 (p. 769): (hhl) with |h| > |l| is a trigon-trioctahedron, |h| < |l| a
  // tetragon-trioctahedron.
  assert.equal(CrystalFormType.hhlCondition('TrigonTrioctahedron'), 'HLarger');
  assert.equal(CrystalFormType.hhlCondition('TetragonTrioctahedron'), 'HSmaller');
  assert.equal(CrystalFormType.hhlCondition('Octahedron'), undefined);
  assert.equal(CrystalFormType.compare('Pedion', 'Hexaoctahedron'), -1);
  assert.equal(CrystalFormType.format('TetragonalPrism'), 'tetragonal prism');
  assert.equal(CrystalFormType.parse('tetragonal-prism'), 'TetragonalPrism');
  // The third name of ITA 2016 Table 3.2.3.2 (p. 767), which Table 3.2.1.3 does not print.
  assert.equal(CrystalFormType.parse('Pentagon-icositetrahedron'), 'PentagonTrioctahedron');
  throwsKind(() => CrystalFormType.parse('prism'), 'Parse');
  throwsError(() => CrystalFormType.faces('Hexahedron'), TypeError);
});

test('the types of edge form of the plane and of form of the line', () => {
  // ITA 2016 Table 3.2.3.1 (pp. 742–744): the edges of each form; the eigensymmetry of the
  // square is 4mm, of the dihexagon 6mm.
  assert.deepEqual(PlaneCrystalFormType.ALL.map(PlaneCrystalFormType.edges), [1, 2, 2, 4, 4, 8, 3, 6, 6, 12]);
  assert.equal(PlaneCrystalFormType.eigensymmetry('Square'), PlanePointGroup.of('4mm'));
  assert.equal(PlaneCrystalFormType.eigensymmetry('Dihexagon'), PlanePointGroup.of('6mm'));
  assert.deepEqual(PlaneCrystalFormType.names('PairOfEdges'), ['pair of edges']);
  for (const kind of PlaneCrystalFormType.ALL) {
    assert.equal(PlaneCrystalFormType.parse(PlaneCrystalFormType.format(kind)), kind);
  }
  assert.equal(PlaneCrystalFormType.compare('Rhomb', 'Rhomb'), 0);
  assert.deepEqual(LineCrystalFormType.ALL.map(LineCrystalFormType.faces), [1, 2]);
  assert.equal(LineCrystalFormType.eigensymmetry('Pinacoid'), LinePointGroup.of('m'));
  assert.equal(LineCrystalFormType.eigensymmetry('Pedion'), LinePointGroup.of('1'));
  assert.deepEqual(LineCrystalFormType.names('Pinacoid'), ['pinacoid']);
  assert.equal(LineCrystalFormType.parse(' PEDION '), 'Pedion');
  assert.equal(LineCrystalFormType.format('Pinacoid'), 'pinacoid');
  assert.equal(LineCrystalFormType.compare('Pinacoid', 'Pedion'), 1);
  throwsKind(() => PlaneCrystalFormType.parse('square-prism'), 'Parse');
  throwsKind(() => LineCrystalFormType.parse('cube'), 'Parse');
  throwsError(() => LineCrystalFormType.faces('Cube'), TypeError);
});

test('an eigensymmetry is written, read and read back from JSON by the crate', () => {
  const classes = Eigensymmetry.parse('-62m');
  assert.deepEqual(classes, { kind: 'Class', crystalClass: CrystalClass.of('-6m2') });
  assert.equal(Eigensymmetry.format(classes), '-6m2');
  assert.deepEqual(Eigensymmetry.parse('∞/mm'), { kind: 'Cylinder' });
  assert.equal(Eigensymmetry.format({ kind: 'Cone' }), '∞m');
  assert.ok(Object.isFrozen(classes));
  for (const kind of CrystalFormType.ALL) {
    const e = CrystalFormType.eigensymmetry(kind);
    assert.deepEqual(Eigensymmetry.fromJSON(JSON.parse(JSON.stringify(e))), e);
  }
  throwsKind(() => Eigensymmetry.parse('∞'), 'Parse');
  throwsError(() => Eigensymmetry.format({ kind: 'Sphere' }), TypeError);
  throwsError(() => Eigensymmetry.format({ kind: 'Class', crystalClass: 'x' }), TypeError);
  throwsError(
    () => Eigensymmetry.format({ kind: 'Class' }),
    TypeError,
    'Eigensymmetry.format: crystalClass of x must be an instance of CrystalClass, not undefined',
  );
  throwsError(() => Eigensymmetry.fromJSON('∞m'), TypeError);
  throwsError(() => Eigensymmetry.fromJSON({ kind: 'Class' }), TypeError);
});

test('the crystal systems and families are written and read by their printed names', () => {
  // ITA 2016 Table 2.1.1.1: the first name in lower case, read in any case, and the second name.
  const named = { CrystalSystem, CrystalFamily, PlaneCrystalSystem, PlaneCrystalFamily };
  for (const [type, functions] of Object.entries(named)) {
    for (const x of functions.ALL) {
      assert.equal(functions.format(x), x.toLowerCase(), `${type} ${x}`);
      assert.equal(functions.parse(x.toUpperCase()), x, `${type} ${x}`);
    }
    throwsError(() => functions.format('Rhombic'), TypeError);
    throwsError(() => functions.parse(3), TypeError);
  }
  assert.equal(CrystalFamily.parse('anorthic'), 'Triclinic');
  assert.equal(PlaneCrystalFamily.parse(' Orthorhombic '), 'Rectangular');
  assert.equal(CrystalSystem.parse('Anorthic'), 'Triclinic');
  throwsKind(() => CrystalSystem.parse('rhombohedral'), 'Parse');
  throwsKind(() => PlaneCrystalSystem.parse('monoclinic'), 'Parse');
  assert.throws(() => CrystalFamily.parse('trigonal'), (e) => {
    assert.ok(e instanceof SymcrysError, String(e));
    assert.deepEqual({ ...e.data }, {
      operation: 'CrystalFamily.parse',
      input: 'trigonal',
      expected: 'a crystal family: triclinic, monoclinic, orthorhombic, tetragonal, hexagonal or cubic',
    });
    return true;
  });
});

test('the condition on (hhl) and the tensor properties are written and read by the crate', () => {
  assert.equal(HhlCondition.format('HLarger'), '|h|>|l|');
  assert.equal(HhlCondition.parse(' |h| < |l| '), 'HSmaller');
  throwsKind(() => HhlCondition.parse('h<l'), 'Parse');
  assert.deepEqual(TensorProperty.ALL, ['Pyroelectric', 'Ferroaxial', 'Gyrotropic', 'Piezoelectric']);
  for (const p of TensorProperty.ALL) assert.equal(TensorProperty.parse(TensorProperty.format(p)), p);
  throwsKind(() => TensorProperty.parse('ferromagnetic'), 'Parse');
  throwsError(() => TensorProperty.format('Ferromagnetic'), TypeError);
  assert.ok(Object.isFrozen(TensorProperty.ALL) && Object.isFrozen(HhlCondition));
});
