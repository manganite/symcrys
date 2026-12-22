// The vocabulary of lattices and cells (`crates/MAPPING.md`, the module `lattices`): the cells of
// the Bravais lattices and the changes between them as ITA 2016 Table 1.5.1.1 prints them, the
// lattice systems of Table 1.3.4.1, the functions and text forms of the enumerations for every
// member of the crate (`crates/members.txt`), and the refusals.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import {
  AxialSystem,
  BodyCentredTetragonalCell,
  BravaisLattice,
  CellAngle,
  CellChoice,
  CellParameter,
  CentredCubicCell,
  CentredOrthorhombicCell,
  HexagonalCell,
  LatticeCell,
  LatticeSystem,
  MonoclinicCell,
  OrthorhombicSetting,
  PlaneBravaisLattice,
  PlaneLatticeSystem,
  PrimitiveTetragonalCell,
  RhombohedralCell,
  RhombohedralSetting,
  SymcrysError,
  TripleHexagonalCell,
  UniqueAxis,
} from 'symcrys';
import * as symcrys from 'symcrys';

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

/** The members of the enumerations of the crate, by the last segment of their paths: the names
 * of the variants and the texts of `Display`. */
async function members() {
  const found = new Map();
  for (const line of (await readFile(new URL('../../members.txt', import.meta.url), 'utf8')).split('\n')) {
    if (line === '' || line.startsWith('#')) continue;
    const [path, name, value] = line.split('\t');
    const type = path.split('::').at(-1);
    if (!found.has(type)) found.set(type, []);
    found.get(type).push({ name, value });
  }
  return found;
}

/** A matrix as the transcription writes it, by rows separated by `;`, as texts of rationals. */
const matrix = (text) => text.split('; ').map((row) => row.split(' '));
/** The text of rationals. */
const written = (values) => values.map((x) => (Array.isArray(x) ? written(x) : String(x)));

const mono = (uniqueAxis, cellChoice) => ({ uniqueAxis, cellChoice });
const hr = (rhombohedralCell) => ({ kind: 'HR', rhombohedralCell });
const R1_OBVERSE = { kind: 'Hexagonal', tripleHexagonalCell: 'R1', rhombohedralSetting: 'Obverse' };

test('the changes of cell are those of ITA 2016 Table 1.5.1.1', () => {
  // ITA 2016 Table 1.5.1.1, pp. 77–80, transcribed in references/itc/vol-a-2016-table-1.5.1.1.md:
  // the row, P from the first cell to the second, Q back, and the cells each row joins, as
  // tests/cells_reference.rs reads the printed statements.
  const rows = [
    [1, '-1 0 1; 0 1 0; -1 0 0', '0 0 -1; 0 1 0; 1 0 -1', [
      [{ kind: 'MP', monoclinicCell: mono('B', 'One') }, { kind: 'MP', monoclinicCell: mono('B', 'Two') }],
      [{ kind: 'MS', monoclinicCell: mono('B', 'Three') }, { kind: 'MS', monoclinicCell: mono('B', 'One') }],
    ]],
    [4, '0 1 0; 0 0 1; 1 0 0', '0 0 1; 1 0 0; 0 1 0', [
      [{ kind: 'MS', monoclinicCell: mono('B', 'Two') }, { kind: 'MS', monoclinicCell: mono('C', 'Two') }],
    ]],
    [7, '-1/2 1/2 1/2; 1/2 -1/2 1/2; 1/2 1/2 -1/2', '0 1 1; 1 0 1; 1 1 0', [
      [{ kind: 'CI', centredCubicCell: 'Conventional' }, { kind: 'CI', centredCubicCell: 'Primitive' }],
      [{ kind: 'TI', bodyCentredTetragonalCell: 'Conventional' }, { kind: 'TI', bodyCentredTetragonalCell: 'Primitive' }],
      [{ kind: 'OI', centredOrthorhombicCell: { kind: 'Conventional', orthorhombicSetting: 'Abc' } },
        { kind: 'OI', centredOrthorhombicCell: { kind: 'Primitive' } }],
    ]],
    [8, '0 1/2 1/2; 1/2 0 1/2; 1/2 1/2 0', '-1 1 1; 1 -1 1; 1 1 -1', [
      [{ kind: 'CF', centredCubicCell: 'Conventional' }, { kind: 'CF', centredCubicCell: 'Primitive' }],
    ]],
    [9, '0 1 0; 1 0 0; 0 0 -1', '0 1 0; 1 0 0; 0 0 -1', [
      [{ kind: 'OP', orthorhombicSetting: 'BaMinusC' }, { kind: 'OP', orthorhombicSetting: 'Abc' }],
    ]],
    [14, '1 1 0; -1 1 0; 0 0 1', '1/2 -1/2 0; 1/2 1/2 0; 0 0 1', [
      [{ kind: 'TP', primitiveTetragonalCell: 'Conventional' }, { kind: 'TP', primitiveTetragonalCell: 'C1' }],
      [{ kind: 'TI', bodyCentredTetragonalCell: 'Conventional' }, { kind: 'TI', bodyCentredTetragonalCell: 'F1' }],
    ]],
    [16, '1 0 1; -1 1 1; 0 -1 1', '2/3 -1/3 -1/3; 1/3 1/3 -2/3; 1/3 1/3 1/3', [
      [hr({ kind: 'Rhombohedral' }), hr(R1_OBVERSE)],
    ]],
    [22, '1 1 0; 0 2 0; 0 0 1', '1 -1/2 0; 0 1/2 0; 0 0 1', [
      [{ kind: 'HP', hexagonalCell: 'Conventional' }, { kind: 'HP', hexagonalCell: 'C1' }],
    ]],
    [25, '1 1 0; -1 2 0; 0 0 1', '2/3 -1/3 0; 1/3 1/3 0; 0 0 1', [
      [{ kind: 'HP', hexagonalCell: 'Conventional' }, { kind: 'HP', hexagonalCell: 'H1' }],
    ]],
    [28, '1 0 -1; 0 1 -1; 1 1 1', '2/3 -1/3 1/3; -1/3 2/3 1/3; -1/3 -1/3 1/3', [
      [{ kind: 'HP', hexagonalCell: 'Conventional' }, { kind: 'HP', hexagonalCell: 'D1' }],
    ]],
    [31, '-1/3 -1 0; 1/3 -1 0; -2/3 0 1', '-3/2 3/2 0; -1/2 -1/2 0; -1 1 1', [
      [hr(R1_OBVERSE), hr({ kind: 'C2' })],
    ]],
    [34, '0 -1/3 -1; 0 1/3 -1; 1 -2/3 0', '-1 1 1; -3/2 3/2 0; -1/2 -1/2 0', [
      [hr(R1_OBVERSE), hr({ kind: 'A2' })],
    ]],
  ];
  for (const [row, p, q, cells] of rows) {
    for (const [from, to] of cells) {
      const forward = LatticeCell.changeTo(from, to);
      assert.deepEqual(written(forward.linearPart()), matrix(p), `row ${row}`);
      assert.deepEqual(written(forward.originShift()), ['0', '0', '0'], `row ${row}`);
      assert.deepEqual(written(LatticeCell.changeTo(to, from).linearPart()), matrix(q), `row ${row}`);
    }
  }
  // The bases in the conventional cell of the standard setting: the primitive cell of cF its
  // three centring vectors (b + c)/2, (a + c)/2, (a + b)/2.
  assert.deepEqual(written(LatticeCell.basis({ kind: 'CF', centredCubicCell: 'Primitive' })), matrix('0 1/2 1/2; 1/2 0 1/2; 1/2 1/2 0'));
  assert.deepEqual(written(LatticeCell.basis({ kind: 'AP' })), matrix('1 0 0; 0 1 0; 0 0 1'));
  throwsKind(() => LatticeCell.changeTo({ kind: 'CF', centredCubicCell: 'Primitive' }, { kind: 'CP' }), 'InvalidInput', {
    operation: 'LatticeCell.changeTo',
    reason: 'the two cells are cells of different Bravais lattices, and a change between cells is defined only for cells of one lattice: pass two cells of one Bravais lattice',
  });
});

test('the lattice systems of the plane hold the Bravais lattices of ITA 2016 Table 2.1.1.1', () => {
  // ITA 2016 Table 2.1.1.1, p. 143, two dimensions, as tests/lattice_systems_reference.rs compares
  // it: the lattices of each crystal system, those of the lattice system of its name.
  const printed = { Oblique: ['mp'], Rectangular: ['op', 'oc'], Square: ['tp'], Hexagonal: ['hp'] };
  assert.deepEqual(PlaneLatticeSystem.ALL, Object.keys(printed));
  for (const system of PlaneLatticeSystem.ALL) {
    assert.deepEqual(PlaneLatticeSystem.bravaisLattices(system).map(PlaneBravaisLattice.symbol), printed[system], system);
  }
  assert.ok(Object.isFrozen(PlaneLatticeSystem.bravaisLattices('Rectangular')));
  assert.deepEqual([...PlaneLatticeSystem.ALL].reverse().sort(PlaneLatticeSystem.compare), PlaneLatticeSystem.ALL);
  throwsError(() => PlaneLatticeSystem.bravaisLattices('Cubic'), TypeError);
  throwsError(() => PlaneLatticeSystem.compare('Oblique', 'Rhombohedral'), TypeError);
});

test('the lattice systems hold the Bravais lattices of ITA 2016 Table 1.3.4.1', () => {
  // ITA 2016 Table 1.3.4.1, p. 39, transcribed in references/itc/vol-a-table-1.3.4.1.md, as
  // tests/lattice_systems_reference.rs compares it: each system's lattices, in the order of ALL.
  const printed = {
    Triclinic: ['aP'],
    Monoclinic: ['mP', 'mS'],
    Orthorhombic: ['oP', 'oS', 'oF', 'oI'],
    Tetragonal: ['tP', 'tI'],
    Hexagonal: ['hP'],
    Rhombohedral: ['hR'],
    Cubic: ['cP', 'cF', 'cI'],
  };
  const order = BravaisLattice.ALL.map(BravaisLattice.symbol);
  assert.deepEqual(order, ['aP', 'mP', 'mS', 'oP', 'oS', 'oI', 'oF', 'tP', 'tI', 'hP', 'hR', 'cP', 'cI', 'cF']);
  assert.deepEqual(LatticeSystem.ALL, Object.keys(printed));
  for (const system of LatticeSystem.ALL) {
    const ours = LatticeSystem.bravaisLattices(system).map(BravaisLattice.symbol);
    const expected = [...printed[system]].sort((a, b) => order.indexOf(a) - order.indexOf(b));
    assert.deepEqual(ours, expected, system);
  }
  assert.deepEqual([...LatticeSystem.ALL].reverse().sort(LatticeSystem.compare), LatticeSystem.ALL);
  // The conventional cell of each lattice is of that lattice.
  for (const lattice of BravaisLattice.ALL) {
    assert.equal(LatticeCell.lattice(BravaisLattice.conventionalCell(lattice)), lattice);
  }
  assert.deepEqual(BravaisLattice.conventionalCell('HR'), { kind: 'HR', rhombohedralCell: R1_OBVERSE });
});

test('the text forms are those of the crate, for every member', async () => {
  const found = await members();
  const withText = { CellAngle, CellParameter, BravaisLattice, PlaneBravaisLattice, CellChoice, UniqueAxis, AxialSystem, OrthorhombicSetting, RhombohedralSetting, LatticeSystem, PlaneLatticeSystem, TripleHexagonalCell, PrimitiveTetragonalCell, BodyCentredTetragonalCell, HexagonalCell, CentredCubicCell };
  for (const [type, functions] of Object.entries(withText)) {
    for (const { name, value } of found.get(type)) {
      assert.equal(functions.format(name), value, `${type} ${name}`);
      assert.equal(functions.parse(value), name, `${type} ${value}`);
    }
    throwsError(() => functions.format('NoMember'), TypeError);
    throwsError(() => functions.parse(1), TypeError);
  }
  assert.equal(CellAngle.parse(' gamma '), 'Gamma');
  assert.equal(CellParameter.parse('alpha'), 'Alpha');
  // ITA's symbols.
  assert.deepEqual(found.get('CellParameter').map(({ name }) => CellParameter.symbol(name)), ['a', 'b', 'c', 'α', 'β', 'γ']);
  assert.deepEqual(found.get('CellAngle').map(({ name }) => CellAngle.symbol(name)), ['α', 'β', 'γ']);
  assert.deepEqual(PlaneBravaisLattice.ALL.map(PlaneBravaisLattice.symbol), ['mp', 'op', 'oc', 'tp', 'hp']);
  assert.deepEqual(PlaneBravaisLattice.ALL.filter(PlaneBravaisLattice.isCentred), ['Oc']);
  assert.deepEqual(OrthorhombicSetting.ALL.map(OrthorhombicSetting.symbol), ['abc', 'ba-c', 'cab', '-cba', 'bca', 'a-cb']);
  assert.deepEqual(['A', 'B', 'C'].map(UniqueAxis.letter), ['a', 'b', 'c']);
  assert.deepEqual(['One', 'Two', 'Three'].map(CellChoice.number), [1, 2, 3]);
  assert.deepEqual([1, 2, 3].map(CellChoice.from), ['One', 'Two', 'Three']);
  // The settings of an orthorhombic cell: `ba-c` is a′ = b, b′ = a, c′ = −c, by columns.
  assert.deepEqual(OrthorhombicSetting.basis('BaMinusC'), [[0, 1, 0], [1, 0, 0], [0, 0, -1]]);
  assert.deepEqual(OrthorhombicSetting.basis('Abc'), [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
  assert.deepEqual(['Gamma', 'Alpha', 'Beta'].sort(CellAngle.compare), ['Alpha', 'Beta', 'Gamma']);
  assert.equal(CellParameter.compare('C', 'Alpha'), -1);
  throwsKind(() => BravaisLattice.parse('hX'), 'Parse', {
    operation: 'BravaisLattice.parse',
    input: 'hX',
    expected: 'a Bravais lattice: aP, mP, mS, oP, oS, oI, oF, tP, tI, hP, hR, cP, cI or cF',
  });
  throwsKind(() => CellChoice.parse('4'), 'Parse');
  assert.equal(AxialSystem.parse(' Rhombohedral  Axes '), 'Rhombohedral');
  throwsKind(() => AxialSystem.parse('rhombohedral'), 'Parse', {
    operation: 'AxialSystem.parse',
    input: 'rhombohedral',
    expected: 'an axial system: hexagonal axes or rhombohedral axes',
  });
  // The lattice systems by the names of ITA 2016 Tables 1.3.4.1 and 1.3.3.1, the second name too.
  assert.equal(LatticeSystem.parse(' Anorthic '), 'Triclinic');
  assert.equal(PlaneLatticeSystem.parse('SQUARE'), 'Square');
  // The cells of ITA 2016 Table 1.5.1.1 by their symbols in ASCII, read with the subscripts.
  assert.equal(HexagonalCell.parse('H₂'), 'H2');
  assert.equal(PrimitiveTetragonalCell.parse('c1'), 'C1');
  assert.equal(TripleHexagonalCell.parse(' R₃ '), 'R3');
  throwsKind(() => BodyCentredTetragonalCell.parse('C1'), 'Parse', {
    operation: 'BodyCentredTetragonalCell.parse',
    input: 'C1',
    expected: 'a cell of a tI lattice: conventional, F1, F2 or primitive',
  });
  throwsKind(() => PlaneLatticeSystem.parse('tetragonal'), 'Parse', {
    operation: 'PlaneLatticeSystem.parse',
    input: 'tetragonal',
    expected: 'a lattice system of the plane: oblique, rectangular, square or hexagonal',
  });
});

test('the defaults are the standard cells and settings of the crate', () => {
  assert.equal(CellChoice.default(), 'One');
  assert.equal(UniqueAxis.default(), 'B');
  assert.equal(OrthorhombicSetting.default(), 'Abc');
  assert.equal(RhombohedralSetting.default(), 'Obverse');
  assert.equal(TripleHexagonalCell.default(), 'R1');
  assert.equal(PrimitiveTetragonalCell.default(), 'Conventional');
  assert.equal(BodyCentredTetragonalCell.default(), 'Conventional');
  assert.equal(HexagonalCell.default(), 'Conventional');
  assert.equal(CentredCubicCell.default(), 'Conventional');
  assert.deepEqual(MonoclinicCell.default(), { uniqueAxis: 'B', cellChoice: 'One' });
  assert.deepEqual(CentredOrthorhombicCell.default(), { kind: 'Conventional', orthorhombicSetting: 'Abc' });
  assert.deepEqual(RhombohedralCell.default(), R1_OBVERSE);
  assert.ok(Object.isFrozen(MonoclinicCell.default()) && Object.isFrozen(BravaisLattice.conventionalCell('MS').monoclinicCell));
  assert.ok(Object.isFrozen(BravaisLattice) && Object.isFrozen(BravaisLattice.ALL));
});

test('a member or a cell of no type of the crate is refused', () => {
  throwsError(() => BravaisLattice.symbol('XX'), TypeError,
    'BravaisLattice.symbol: x must be a member of BravaisLattice, one of AP, MP, MS, OP, OS, OI, OF, TP, TI, HP, HR, CP, CI, CF, not \'XX\'');
  throwsError(() => UniqueAxis.letter(1), TypeError, 'UniqueAxis.letter: x must be a string, not number');
  throwsError(() => CellAngle.compare('Alpha', 'A'), TypeError);
  // An object told apart by `kind` is refused by its property, as every value of a caller is.
  for (const [x, message] of [
    [3, 'x must be an object, not number'],
    [['CP'], 'x must be an object, not an array'],
    [{}, 'kind of x must be a string, not undefined'],
    [{ kind: 'XX' }, "kind of x must be one of AP, MP, MS, OP, OS, OI, OF, TP, TI, HP, HR, CP, CI, CF, not 'XX'"],
    [{ kind: 'MP' }, 'monoclinicCell of x must be an object, not undefined'],
    [{ kind: 'CI', centredCubicCell: 1 }, 'centredCubicCell of x must be a string, not number'],
    [
      { kind: 'MP', monoclinicCell: { uniqueAxis: 'X', cellChoice: 'One' } },
      "uniqueAxis of monoclinicCell of x must be a member of UniqueAxis, one of A, B, C, not 'X'",
    ],
    [
      { kind: 'HR', rhombohedralCell: { kind: 'D1' } },
      "kind of rhombohedralCell of x must be one of Rhombohedral, Hexagonal, C1, C2, C3, A1, A2, A3, not 'D1'",
    ],
  ]) {
    throwsError(() => LatticeCell.lattice(x), TypeError, `LatticeCell.lattice: ${message}`);
  }
  throwsError(() => LatticeCell.changeTo({ kind: 'CP' }, 'CP'), TypeError, 'LatticeCell.changeTo: to must be an object, not string');
  throwsKind(() => CellChoice.from(4), 'InvalidInput', {
    operation: 'CellChoice.from',
    reason: 'the number is no cell choice: pass 1, 2 or 3',
  });
  throwsError(() => CellChoice.from(256), RangeError, 'CellChoice.from: n must be 1, 2 or 3, the numbers of the cell choices, not 256');
  throwsError(() => CellChoice.from(1.5), TypeError, 'CellChoice.from: n must be an integer, not 1.5');
  throwsKind(() => CellChoice.from(2 ** 53), 'Overflow', { operation: 'CellChoice.from' });
});

test('every enumeration has ALL, its members in the order of the crate', async () => {
  const found = await members();
  let checked = 0;
  for (const [type, list] of found) {
    const namespace = symcrys[type];
    // A key is a class of singletons, whose ALL the test of the keys holds.
    if (typeof namespace !== 'object') continue;
    assert.deepEqual(namespace.ALL, list.map(({ name }) => name), type);
    assert.ok(Object.isFrozen(namespace.ALL), type);
    checked += 1;
  }
  assert.equal(checked, 35);
});

test('the centred Bravais lattices are those of the centring types of ITA', () => {
  // ITA 2016 Table 2.1.1.2 (p. 144): the centring types S (C, A, B or I), I and F hold two or four
  // lattice points per cell, R three in its description with hexagonal axes, the conventional cell
  // of hR; P one.
  assert.deepEqual(BravaisLattice.ALL.filter(BravaisLattice.isCentred), ['MS', 'OS', 'OI', 'OF', 'TI', 'HR', 'CI', 'CF']);
  throwsError(() => BravaisLattice.isCentred('Oc'), TypeError);
  throwsError(() => BravaisLattice.isCentred(3), TypeError);
});
