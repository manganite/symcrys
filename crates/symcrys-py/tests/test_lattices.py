"""The lattices and the indices of hexagonal axes (`crates/MAPPING.md`, the module `lattices`,
"Crystal forms and indices" and "Changes of coordinates"): the lattice bases and the parameters of
cells against the Cartesian frame of ITC Vol. B, the cells of the Bravais lattices and the changes
between them against ITA 2016 Table 1.5.1.1, the lattice systems against Tables 1.3.4.1 and
2.1.1.1, the restrictions of the cells of the settings against Table 2.1.1.1, the four indices of
hexagonal axes against Frank (1965), the directions and faces of a change of coordinates against
the examples of ITA 2016 Chapter 1.5, and the distances of a point to the Wyckoff positions in the
metric of a lattice basis against the printed positions of the frieze groups; each read from its
transcription in `references/`, or derived from it independently of the crate. Beside them, the
kinds of input of rules N and S, the values as immutable objects, and the refusals of the boundary
and of the crate.
"""

from __future__ import annotations

import copy
import itertools
import math
import pickle
import re
import unicodedata
from fractions import Fraction
from collections.abc import Callable
from typing import Any

import numpy as np
import pytest

import symcrys
from printed import FRIEZE_GROUPS, groups, indices, linear, section, table, text
from symcrys import CoordinateChange, Hkil, Hkl, SymOp, Uvtw, Uvw
from symcrys.crystal_classes import CrystalClass
from symcrys.frieze_groups import FriezeGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.lattices import (
    AxialSystem,
    BodyCentredTetragonalCell,
    BravaisLattice,
    CellAngle,
    CellAngles,
    CellChoice,
    CellParameter,
    CellParameters,
    CellRestrictions,
    CentredCubicCell,
    CentredOrthorhombicCell,
    HexagonalCell,
    LatticeBasis,
    LatticeCell,
    LatticeSystem,
    MonoclinicCell,
    OrthorhombicSetting,
    PlaneBravaisLattice,
    PlaneCellParameters,
    PlaneLatticeSystem,
    PrimitiveTetragonalCell,
    RhombohedralCell,
    RhombohedralSetting,
    TripleHexagonalCell,
    UniqueAxis,
)
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlanePointGroup

FRANK = "frank/eqs-18-22.md"
TABLE_1_3_4_1 = "itc/vol-a-table-1.3.4.1.md"
TABLE_1_5_1_1 = "itc/vol-a-2016-table-1.5.1.1.md"
TABLE_2_1_1_1 = "itc/vol-a-table-2.1.1.1.md"
TABLE_2_1_1_1_HEAD = [
    "Crystal family", "Symbol", "Crystal system", "Crystallographic point groups",
    "No. of space groups", "Restrictions on cell parameters", "Parameters to be determined",
    "Bravais lattices",
]
FRAME = "itc/vol-b-2008-1.1.5.2-cartesian-frame.md"
TRANSFORMATIONS = "itc/vol-a-2016-1.5-transformations.md"
GENERAL_FACES = "itc/vol-a-table-3.2.3.2-general-faces.md"


def fractions(printed: str) -> list[Fraction]:
    """A vector as a transcription writes it, its entries separated by spaces."""
    return [Fraction(x) for x in printed.split()]


def matrix(printed: str) -> list[list[Fraction]]:
    """A matrix as a transcription writes it, by rows separated by `;`."""
    return [fractions(row) for row in printed.split(";")]


def entries(array: Any) -> Any:
    """The entries of an array as nested lists, as `tolist` gives them."""
    return array.tolist()


def field(source: str, name: str) -> str:
    """The value of the line `name: value` of a section of a transcription."""
    found = re.search(rf"^{re.escape(name)}: (.+?)\s*$", source, re.M)
    assert found is not None, f"the field {name}"
    return found.group(1)


# The four indices of hexagonal axes: Frank, Acta Cryst. 18, 862 (1965), Eqs. (19)–(22), p. 864.


def frank(equation: int) -> tuple[list[str], list[str]]:
    """The letters of the symbol on the left of an equation of Frank and the expressions of the
    components on the right."""
    for eq, _, given, components in table(FRANK, ["Eq.", "Kind", "From", "To"]):
        if int(eq) == equation:
            return given.split(), [c.strip() for c in components.split(";")]
    raise AssertionError(f"no equation {equation}")


def evaluated(expression: str, values: dict[str, int]) -> int:
    """A linear expression of Frank (``2s-t``, ``-s-t``, ``3u``) at the values of its letters."""
    total = 0
    for sign, factor, letter in re.findall(r"([+-]?)(\d*)([a-z])", expression):
        n = int(factor or 1) * values[letter]
        total += -n if sign == "-" else n
    return total


def reduced(values: list[int]) -> list[int]:
    """The integers divided by their greatest common divisor."""
    divisor = math.gcd(*values)
    return [v // divisor for v in values]


SAMPLES = [(1, 0, 0), (2, -1, 3), (0, 1, 1), (4, 2, -6), (-3, 5, 2)]


def test_the_four_indices_are_those_of_frank() -> None:
    # Eqs. (21) and (22), planes: index to index, exactly.
    letters, components = frank(22)
    for sample in SAMPLES:
        values = dict(zip(letters, sample))
        expected = [evaluated(c, values) for c in components]
        assert Hkl(*sample).to_hkil() == Hkil(*expected), sample
        assert list(Hkl(*sample).to_hkil().indices()) == expected
    letters, components = frank(21)
    for sample in SAMPLES:
        h, k, l = sample
        given = dict(zip(letters, (h, k, -(h + k), l)))
        assert Hkil(h, k, -(h + k), l).to_hkl() == Hkl(*(evaluated(c, given) for c in components))
    # Eqs. (19) and (20), directions: up to a constant factor (p. 864), so as reduced symbols.
    letters, components = frank(20)
    for sample in SAMPLES:
        expected = reduced([evaluated(c, dict(zip(letters, sample))) for c in components])
        assert list(Uvw(*sample).to_uvtw().indices()) == expected, sample
    letters, components = frank(19)
    for sample in SAMPLES:
        uvtw = Uvw(*sample).to_uvtw()
        expected = reduced(
            [evaluated(c, dict(zip(letters, entries(uvtw.indices())))) for c in components]
        )
        assert entries(uvtw.to_uvw().indices) == expected, sample
        assert uvtw.to_uvw() == Uvw(*reduced(list(sample)))


def test_the_printed_four_indices_of_faces_are_those_of_the_three() -> None:
    # The faces of the trigonal and hexagonal classes in hexagonal axes, which ITA 2016 Table
    # 3.2.3.2 (pp. 752–762) prints with four indices (h,k,i,l): read with the general values of
    # h, k, l and i = −(h + k), the three indices give the printed four.
    checked = 0
    for _, axes, _, faces in table(GENERAL_FACES, ["Short", "Axes", "Page", "Faces"]):
        if axes != "hexagonal axes":
            continue
        for face in faces.split():
            three = indices(face, 3)
            four = [indices(c, 1)[0] for c in face.split(",")]
            assert Hkl(*three).to_hkil() == Hkil(*four), face
            assert Hkil(*four).to_hkl() == Hkl(*three)
            checked += 1
    assert checked > 50


def test_zone_axes_and_reduced_indices_keep_the_zone_law() -> None:
    # The zone axis [uvw] of two faces solves hu + kv + lw = 0 for both (the zone law), its indices
    # without a common divisor; parallel faces have none. Over the printed faces of -3m in
    # rhombohedral axes (ITA 2016 Table 3.2.3.2, p. 756).
    faces = next(
        f for s, a, _, f in table(GENERAL_FACES, ["Short", "Axes", "Page", "Faces"])
        if (s, a) == ("-3m", "rhombohedral axes")
    )
    printed = [Hkl(*indices(face, 3)) for face in faces.split()]
    for h1, h2 in itertools.combinations(printed, 2):
        axis = h1.zone_axis(h2)
        a: list[int] = entries(h1.indices)
        b: list[int] = entries(h2.indices)
        if all(x == -y for x, y in zip(a, b)):
            assert axis is None
            continue
        assert axis is not None
        u: list[int] = entries(axis.indices)
        assert sum(x * y for x, y in zip(a, u)) == 0 == sum(x * y for x, y in zip(b, u))
        assert math.gcd(*u) == 1
        # The sign follows the order of the faces: the reversed order reverses it.
        assert h2.zone_axis(h1) == Uvw(*(-x for x in u))
    for sample in SAMPLES:
        scaled: list[Any] = [Uvw(*(3 * x for x in sample)), Hkl(*(3 * x for x in sample))]
        for value in scaled:
            assert entries(value.reduced().indices) == reduced(list(sample))
            assert type(value.reduced()) is type(value)
    assert Uvw(-6, 4).reduced() == Uvw(-3, 2) and Hkl(5).reduced() == Hkl(1)


def test_the_four_indices_are_values() -> None:
    values: list[tuple[Any, str, Any]] = [
        (Hkil(1, -1, 0, 0), "(1-100)", Hkil("(1 -1 0 0)")),
        (Hkil(10, -10, 0, 1), "(10,-10,0,1)", Hkil("(10,-10,0,1)")),
        (Uvtw(2, -1, -1, 0), "[2-1-10]", Uvtw("[2 -1 -1 0]")),
    ]
    for value, written, made in values:
        assert str(value) == written and made == value and hash(made) == hash(value)
        assert type(value)(str(value)) == value
        assert eval(repr(value), vars(symcrys)) == value
        assert pickle.loads(pickle.dumps(value)) == value
        assert copy.copy(value) == value and copy.deepcopy(value) == value
        assert not value.indices().flags.writeable and value.indices().dtype == np.int64
    assert Hkil(0, 0, 0, 1) < Hkil(1, -1, 0, 0) and Uvtw(1, 0, -1, 0) > Uvtw(0, 1, -1, 0)
    assert sorted([Hkil(1, 0, -1, 0), Hkil(0, 1, -1, 0)]) == [Hkil(0, 1, -1, 0), Hkil(1, 0, -1, 0)]
    assert Hkil(1, 0, -1, 0) != Hkl(1, 0, 0)
    with pytest.raises(TypeError):
        _ = Hkil(1, 0, -1, 0) < Hkl(1, 0, 0)  # type: ignore[operator]


def test_the_indices_are_refused_where_the_crate_refuses_them() -> None:
    with pytest.raises(symcrys.InvalidInputError, match=r"^Hkil: .*i = −\(h \+ k\)") as refused:
        Hkil(1, 0, 0, 0)
    assert refused.value.operation == "Hkil"
    with pytest.raises(symcrys.InvalidInputError, match=r"^Uvtw: .*t = −\(u \+ v\)"):
        Uvtw("[1000]")
    with pytest.raises(symcrys.ParseError) as unread:
        Hkil("(100)")
    assert unread.value.input == "(100)"
    with pytest.raises(symcrys.ParseError) as unread:
        Uvtw("(2-1-10)")
    assert unread.value.input == "(2-1-10)"
    with pytest.raises(ValueError, match="^Hkil: 3 indices given, where symcrys takes 4$"):
        Hkil(1, 0, 0)  # type: ignore[call-overload]
    with pytest.raises(ValueError, match="^Uvtw: 5 indices given, where symcrys takes 4$"):
        Uvtw(1, 0, -1, 0, 0)  # type: ignore[call-overload]
    # A lone argument that is neither a text nor a number is refused as an index, as an entry of
    # `Uvw` is: a sequence where a number is asked a `ValueError`, another type a `TypeError`.
    with pytest.raises(ValueError, match="^Hkil: index 0 is a sequence or an array, where a "
                                         "number is asked$"):
        Hkil([1, -1, 0, 0])  # type: ignore[call-overload]
    with pytest.raises(ValueError, match="^Uvw: index 0 is a sequence or an array, where a "
                                         "number is asked$"):
        Uvw([1, 0, 0])  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="^Hkil: index 0 must be an int, not bytes$"):
        Hkil(b"(1-100)")  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="^Uvtw: index 0 must be an int, not NoneType$"):
        Uvtw(None)  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="^Uvtw: index 1 must be an int, not float$"):
        Uvtw(1, 0.0, -1, 0)  # type: ignore[call-overload]
    with pytest.raises(symcrys.OverflowError, match="^Hkil: index 0 is 9223372036854775808"):
        Hkil(2**63, 0, 0, 0)
    with pytest.raises(symcrys.OverflowError, match="^Hkil: "):
        Hkil(-(2**63), 0, 2**63 - 1, 0)
    # Of space only.
    with pytest.raises(ValueError, match=r"^Hkl\.to_hkil: a question of the faces of space, of "
                                         "dimension 3, where this one is of dimension 2$"):
        Hkl(1, 0).to_hkil()
    with pytest.raises(ValueError, match=r"^Uvw\.to_uvtw: a question of the directions of space"):
        Uvw(1).to_uvtw()
    with pytest.raises(ValueError, match=r"^Hkl\.zone_axis: a question of the faces of space"):
        Hkl(1, 0).zone_axis(Hkl(0, 1))
    with pytest.raises(ValueError, match="other is of dimension 2, where the face is of "
                                         "dimension 3"):
        Hkl(1, 0, 0).zone_axis(Hkl(0, 1))
    with pytest.raises(TypeError, match=r"^Hkl\.zone_axis: other must be an Hkl, not symcrys.Uvw"):
        Hkl(1, 0, 0).zone_axis(Uvw(0, 1, 0))  # type: ignore[arg-type]
    # The zero vector and the indices that do not fit.
    refusals: list[tuple[Callable[[], object], str]] = [
        (lambda: Hkl(0, 0, 0).zone_axis(Hkl(1, 0, 0)), "Hkl.zone_axis"),
        (lambda: Uvw(0, 0).reduced(), "Uvw.reduced"),
        (lambda: Hkl(0).reduced(), "Hkl.reduced"),
        (lambda: Uvw(0, 0, 0).to_uvtw(), "Uvw.to_uvtw"),
        (lambda: Uvtw(0, 0, 0, 0).to_uvw(), "Uvtw.to_uvw"),
    ]
    for refusal, operation in refusals:
        with pytest.raises(symcrys.ZeroVectorError) as zero:
            refusal()
        assert zero.value.operation == operation
    overflows: list[tuple[Callable[[], object], str]] = [
        (lambda: Uvw(-(2**63), 1).reduced(), "Uvw.reduced"),
        (lambda: Hkl(-(2**63), 0, 0).to_hkil(), "Hkl.to_hkil"),
        (lambda: Hkl(2**63 - 1, 2**63 - 1, 0).to_hkil(), "Hkl.to_hkil"),
        (lambda: Uvw(2**63 - 1, 0, 1).to_uvtw(), "Uvw.to_uvtw"),
        (lambda: Uvtw(2**62 - 1, 2**62 - 1, -(2**63 - 2), 1).to_uvw(), "Uvtw.to_uvw"),
    ]
    for refusal, operation in overflows:
        with pytest.raises(symcrys.OverflowError) as overflow:
            refusal()
        assert overflow.value.operation == operation


# Changes of coordinates: the examples of ITA 2016 Chapter 1.5 (pp. 75–90).


def example(number: str) -> str:
    """The section of an example of the transcription of ITA 2016 Chapter 1.5."""
    return section(TRANSFORMATIONS, f"{number} — ")


def test_directions_and_faces_change_as_printed() -> None:
    # The coefficients of a vector change as those of a point without the origin shift (eq.
    # (1.5.2.3), p. 83): Examples 1 (F → P, p. 83) and 4 (p. 89), whose p is 0, print the points.
    for number in ("1", "4"):
        source = example(number)
        assert fractions(field(source, "p")) == [0, 0, 0]
        change = CoordinateChange.from_linear(matrix(field(source, "P")))
        for old, new in table(source, ["Old", "New"]):
            expected = fractions(new)
            assert entries(change.direction(fractions(old))) == expected, (number, old)
            if all(x.denominator == 1 for x in fractions(old)):
                uvw = Uvw(*(int(x) for x in fractions(old)))
                assert entries(change.direction(uvw)) == expected
            found = change.direction([float(x) for x in fractions(old)])
            assert found.dtype == np.float64 and entries(found) == [float(x) for x in expected]
    # Example 4: "(h_b k_b l_b) becomes (l_b h_b k_b)", (hkl)′ = (hkl)P (eq. (1.5.2.2), p. 83).
    source = example("4")
    planes = re.fullmatch(r"\((.*)\) becomes \((.*)\)\.", field(source, "Planes"))
    assert planes is not None
    old, new = planes.groups()
    letters = [x.split("_")[0] for x in old.split()]
    order = [letters.index(x.split("_")[0]) for x in new.split()]
    change = CoordinateChange.from_linear(matrix(field(source, "P")))
    for sample in SAMPLES:
        expected = [Fraction(sample[i]) for i in order]
        assert entries(change.face(Hkl(*sample))) == expected
        assert entries(change.face([Fraction(x) for x in sample])) == expected
        assert entries(change.face([float(x) for x in sample])) == [float(x) for x in expected]
    # In general fractions: Q of Example 1 has entries 1/2.
    f_to_p = CoordinateChange.from_linear(matrix(field(example("1"), "P")))
    back = f_to_p.inverse()
    first_column = [row[0] for row in matrix(field(example("1"), "P"))]
    assert entries(back.direction(Uvw(1, 0, 0))) == first_column


def test_directions_and_faces_are_refused_where_they_are_no_vectors() -> None:
    change = CoordinateChange.identity(2)
    with pytest.raises(TypeError, match=r"^CoordinateChange\.direction: uvw must be a Uvw or a "
                                        "vector, a sequence or an array, not symcrys.Hkl$"):
        change.direction(Hkl(1, 0))  # type: ignore[call-overload]
    with pytest.raises(TypeError, match=r"^CoordinateChange\.face: hkl must be an Hkl or a vector"):
        change.face(Uvw(1, 0))  # type: ignore[call-overload]
    with pytest.raises(ValueError, match=r"^CoordinateChange\.face: hkl is of dimension 3, where "
                                         "the change of coordinates is of dimension 2$"):
        change.face(Hkl(1, 0, 0))
    with pytest.raises(ValueError, match="uvw has 3 entries, where the change of coordinates is "
                                         "of dimension 2"):
        change.direction([1, 0, 0])
    with pytest.raises(ValueError, match="uvw is a number, where a vector is asked"):
        change.direction(1.0)  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="uvw holds Fraction and float entries"):
        change.direction([Fraction(1, 2), 0.5])  # type: ignore[list-item]
    with pytest.raises(symcrys.NotFiniteError, match=r"CoordinateChange\.face"):
        change.face([math.nan, 0.0])
    with pytest.raises(symcrys.OverflowError, match=r"CoordinateChange\.direction"):
        CoordinateChange.from_linear([[Fraction(1, 2**62), 0], [0, 1]]).direction(Uvw(2**62, 0))


# Lattice bases and cells: the Cartesian frame of ITC Vol. B, 3rd ed. (2008), § 1.1.5.2, p. 8.


def frame(cell: tuple[float, ...]) -> np.ndarray[Any, Any]:
    """The basis of a cell in the frame that ITC Vol. B, Eqs. (1.1.5.12)–(1.1.5.14), constructs
    from the metric alone, with r_L = a (u = 100) and r* = c* (h = 001), its axes named as the
    crate names them (`docs/process/conventions.md`, "Cartesian frame"): x = e₁, y = −e₃, z = e₂."""
    a, b, c, alpha, beta, gamma = cell
    if a != 1.0:
        # In the unit of a, so that the metric of a cell of small or large edges does not leave
        # the range of floating point here.
        scaled: np.ndarray[Any, Any] = a * frame((1.0, b / a, c / a, alpha, beta, gamma))
        return scaled
    lengths = [a, b, c]
    angles = {(0, 1): gamma, (0, 2): beta, (1, 2): alpha}
    g = np.array([
        [lengths[i] * lengths[j] * (1.0 if i == j else math.cos(math.radians(
            angles[(min(i, j), max(i, j))]))) for j in range(3)]
        for i in range(3)
    ])
    g_inverse = np.linalg.inv(g)
    volume = math.sqrt(np.linalg.det(g))
    u, h = np.array([1.0, 0.0, 0.0]), np.array([0.0, 0.0, 1.0])
    r_l, r_star = math.sqrt(u @ g @ u), math.sqrt(h @ g_inverse @ h)
    # The permutation symbol e_kip.
    e = np.zeros((3, 3, 3))
    for (i, j, k), sign in [((0, 1, 2), 1), ((1, 2, 0), 1), ((2, 0, 1), 1),
                            ((0, 2, 1), -1), ((2, 1, 0), -1), ((1, 0, 2), -1)]:
        e[i, j, k] = sign
    t1 = (g @ u) / r_l
    t2 = h / r_star
    t3 = volume / (r_l * r_star) * np.einsum("kip,i,pl,l->k", e, u, g_inverse, h)
    return np.array([t1, -t3, t2])


def test_the_basis_of_a_cell_is_the_frame_of_itc_vol_b() -> None:
    # The formulas that `frame` computes are those the transcription holds, its rows read with
    # `\|` as `|`.
    formulas = [
        [c.strip().replace("\\|", "|") for c in re.split(r"(?<!\\)\|", line.strip())[1:-1]]
        for line in text(FRAME).splitlines()
        if line.startswith("| 1.1.5.")
    ]
    for row in [
        ["1.1.5.14", "T^1_k", "(1/|r_L|) g_ki u^i"],
        ["1.1.5.14", "T^2_k", "(1/|r*|) h_k"],
        ["1.1.5.14", "T^3_k", "(V/(|r_L| |r*|)) e_kip u^i g^pl h_l"],
    ]:
        assert row in formulas, row
    # Cells of the restrictions of Table 2.1.1.1 (p. 143) and an oblique one.
    for cell in [
        (1.0, 1.0, 1.0, 90.0, 90.0, 120.0),
        (3.0, 4.0, 5.0, 90.0, 100.0, 90.0),
        (4.2, 4.2, 4.2, 70.0, 70.0, 70.0),
        (2.5, 3.7, 6.1, 81.0, 97.5, 104.0),
        (1e-150, 2e-150, 3e-150, 60.0, 70.0, 80.0),
    ]:
        basis = CellParameters(*cell).lattice_basis().basis()
        expected = frame(cell)
        assert basis.dtype == np.float64 and not basis.flags.writeable
        assert np.allclose(basis, expected, rtol=1e-13, atol=1e-13 * cell[0]), cell
        # The parameters of the basis are those of the cell.
        parameters = CellParameters(*cell).lattice_basis().parameters()
        assert isinstance(parameters, CellParameters)
        of_basis = [parameters.a, parameters.b, parameters.c,
                    parameters.alpha, parameters.beta, parameters.gamma]
        assert np.allclose(of_basis, cell, rtol=1e-12), cell
    # A cell of the plane is the section z = 0 of the frame of a cell of space with α = β = 90°.
    for gamma in (55.0, 90.0, 104.5, 120.0):
        plane = PlaneCellParameters(3.2, 4.7, gamma).lattice_basis()
        assert np.allclose(plane.basis(), frame((3.2, 4.7, 1.0, 90.0, 90.0, gamma))[:2, :2],
                           atol=1e-14)
        found = plane.parameters()
        assert isinstance(found, PlaneCellParameters)
        assert np.allclose([found.a, found.b, found.gamma], [3.2, 4.7, gamma], rtol=1e-13)


def test_the_metric_directions_faces_and_angles_are_those_of_the_basis() -> None:
    # G = AᵀA, the reciprocal basis A* with aᵢ · a*ⱼ = δᵢⱼ (ITC Vol. B, the reciprocal basis a^k),
    # the direction A·[uvw] and the face normal A*·(hkl), normalised, and their angles; derived
    # here with NumPy from the matrix given.
    for rows in ([[2.0, 1.0, 0.3], [0.0, 3.0, 1.0], [0.0, 0.0, 4.0]], [[1.5, -0.4], [0.2, 2.5]],
                 [[3.0]]):
        a = np.array(rows)
        basis = LatticeBasis(rows)
        assert entries(basis.basis()) == rows
        assert np.allclose(basis.metric(), a.T @ a, rtol=1e-15)
        assert np.allclose(basis.reciprocal().T @ a, np.eye(len(rows)), atol=1e-15)
        assert math.isclose(basis.volume(), abs(np.linalg.det(a)), rel_tol=1e-14)
        n = len(rows)
        samples = [s[:n] for s in SAMPLES if any(s[:n])]
        for s in samples:
            d = a @ np.array(s, dtype=float)
            assert np.allclose(basis.direction(Uvw(*s)), d / np.linalg.norm(d), atol=1e-15)
            f = np.linalg.inv(a).T @ np.array(s, dtype=float)
            assert np.allclose(basis.face_normal(Hkl(*s)), f / np.linalg.norm(f), atol=1e-15)
            # The ways back: A⁻¹v and Aᵀv.
            assert np.allclose(basis.direct_coefficients(d), s, atol=1e-14)
            assert np.allclose(basis.reciprocal_coefficients(f), s, atol=1e-14)
        for s, t in itertools.combinations(samples, 2):
            u, v = a @ np.array(s, float), a @ np.array(t, float)
            angle = math.degrees(math.acos(np.clip(u @ v / np.linalg.norm(u) / np.linalg.norm(v),
                                                   -1, 1)))
            assert math.isclose(basis.angle_between_directions(Uvw(*s), Uvw(*t)), angle,
                                abs_tol=1e-9)
    # Every kind of argument (rule S): a Uvw, an exact vector and one in floating point.
    hexagonal = CellParameters(1, 1, 1.6, 90, 90, 120).lattice_basis()
    half = Fraction(1, 2)
    direction = hexagonal.direction(Uvw(2, 1, 0))
    assert direction.dtype == np.float64 and not direction.flags.writeable
    exact: list[int | Fraction] = [1, half, 0]
    assert np.array_equal(hexagonal.direction(exact), direction)
    assert np.array_equal(hexagonal.direction([1.0, 0.5, 0.0]), direction)
    normal = hexagonal.face_normal(Hkl(1, 0, 0))
    quarter: list[int | Fraction] = [Fraction(1, 4), 0, 0]
    assert np.array_equal(hexagonal.face_normal(quarter), normal)
    assert np.array_equal(hexagonal.face_normal([0.25, 0.0, 0.0]), normal)
    assert hexagonal.angle_between_directions(Uvw(1, 0, 0), [0.5, 0.0, 0.0]) == 0.0
    halves: list[int | Fraction] = [half, half, 0]
    assert hexagonal.angle_between_faces(Hkl(0, 0, 1), halves) == 90.0
    # The angle γ between a and b of hexagonal axes, as Table 2.1.1.1 prints it.
    gamma = float(re.search(r"gamma = (\d+) deg", next(
        r[5] for r in rows_of_space() if r[7] == "hP")).group(1))  # type: ignore[union-attr]
    assert hexagonal.angle_between_directions(Uvw(1, 0, 0), Uvw(0, 1, 0)) == gamma
    assert hexagonal.angle_between_faces(Hkl(1, 0, 0), Hkl(0, 1, 0)) == 180 - gamma


def test_the_angles_of_a_cell_of_hexagonal_axes_are_exact() -> None:
    # A cell of hexagonal axes and real edges (a = b, γ as Table 2.1.1.1 prints it): a and b at
    # γ, their faces at 180° − γ, a + b and b − a at a right angle, each exactly, as the angle in
    # floating point lies within a bound on its rounding error from the multiple of 30°.
    gamma = float(re.search(r"gamma = (\d+) deg", next(
        r[5] for r in rows_of_space() if r[7] == "hP")).group(1))  # type: ignore[union-attr]
    basis = CellParameters(4.76, 4.76, 12.99, 90, 90, gamma).lattice_basis()
    assert basis.angle_between_directions(Uvw(1, 0, 0), Uvw(0, 1, 0)) == gamma
    assert basis.angle_between_faces(Hkl(1, 0, 0), Hkl(0, 1, 0)) == 180 - gamma
    assert basis.angle_between_directions(Uvw(1, 1, 0), Uvw(-1, 1, 0)) == 90.0
    assert basis.parameters().gamma == gamma


def bravais_expected(operations: list[SymOp[Any, None]], g: np.ndarray[Any, Any]) -> list[int]:
    """The operations of a list in the Bravais group of the metric g, {W | WᵀGW = G} (ITA 2016
    § 1.3.3.1, p. 29), derived here with NumPy."""
    return [
        i for i, op in enumerate(operations)
        if np.allclose(op.linear_part().T @ g @ op.linear_part(), g, rtol=0,
                       atol=1e-12 * float(np.abs(g).max()))
    ]


def test_the_operations_in_the_bravais_group_keep_the_metric() -> None:
    cubic = CrystalClass.MBar3M.standard_setting().operations()
    hexagonal_ops = CrystalClass.SixOverMmm.standard_setting().operations()
    for operations, cell in [
        (cubic, (1.0, 1.0, 1.7, 90.0, 90.0, 90.0)),
        (cubic, (1.0, 1.3, 1.7, 90.0, 90.0, 90.0)),
        (cubic, (2.0, 2.0, 2.0, 90.0, 90.0, 90.0)),
        (cubic, (1.0, 1.3, 1.7, 90.0, 104.0, 90.0)),
        (hexagonal_ops, (1.0, 1.0, 1.7, 90.0, 90.0, 120.0)),
        (hexagonal_ops, (1.0, 1.0, 1.7, 90.0, 90.0, 100.0)),
    ]:
        basis = CellParameters(*cell).lattice_basis()
        found = basis.operations_in_bravais_group(operations)
        # G = AᵀA of the basis that ITC Vol. B gives the cell, computed here (`frame`).
        g = frame(cell).T @ frame(cell)
        assert found == bravais_expected(operations, g), cell
        assert found == basis.operations_in_bravais_group(operations, tolerance=1e-9)
    # With time reversal, each operation by its linear part.
    magnetic = [SymOp(op.linear_part(), time_reversal=i % 2 == 1) for i, op in enumerate(cubic)]
    square_prism = CellParameters(1, 1, 1.7, 90, 90, 90).lattice_basis()
    assert square_prism.operations_in_bravais_group(magnetic) == \
        square_prism.operations_in_bravais_group(cubic)
    assert square_prism.operations_in_bravais_group([]) == []
    # The plane and the line.
    plane = PlanePointGroup.FourMm.standard_setting().operations()
    edges = np.array([[1.0, 0.0], [0.0, 2.0]])
    rectangle = LatticeBasis(edges)
    assert rectangle.operations_in_bravais_group(plane) == bravais_expected(plane, edges.T @ edges)
    line = LinePointGroup.M.standard_setting().operations()
    assert LatticeBasis([[5.0]]).operations_in_bravais_group(line) == [0, 1]


def test_a_list_of_operations_is_refused_where_it_holds_no_point_operations_of_one_kind() -> None:
    basis = LatticeBasis([[1.0, 0.0], [0.0, 1.0]])
    question = "LatticeBasis.operations_in_bravais_group"
    with pytest.raises(TypeError, match=f"^{question}: operations must be a sequence of SymOp, "
                                        "not int$"):
        basis.operations_in_bravais_group(5)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match=f"^{question}: entry 1 of operations must be a SymOp, "
                                        "not str$"):
        basis.operations_in_bravais_group([SymOp.identity(2), "x"])  # type: ignore[arg-type]
    with pytest.raises(TypeError, match=f"^{question}: entry 0 of operations is an affine "
                                        "operation without time reversal, where symcrys takes "
                                        "point operations: pass its linear part$"):
        basis.operations_in_bravais_group([SymOp.identity(2, affine=True)])  # type: ignore[arg-type]
    with pytest.raises(TypeError, match=f"^{question}: entry 1 of operations is a point operation "
                                        "of a magnetic group, where entry 0 of operations is a "
                                        "point operation without time reversal: pass point "
                                        "operations all without or all with time reversal$"):
        basis.operations_in_bravais_group(
            [SymOp.identity(2), SymOp.identity(2, magnetic=True)]  # type: ignore[arg-type]
        )
    with pytest.raises(ValueError, match=f"^{question}: entry 0 of operations is of dimension 3, "
                                         "where the basis is of dimension 2$"):
        basis.operations_in_bravais_group([SymOp.identity(3)])
    with pytest.raises(symcrys.InvalidToleranceError):
        basis.operations_in_bravais_group([SymOp.identity(2)], tolerance=-1.0)
    with pytest.raises(TypeError, match=f"^{question}: tolerance must be a float or an int, "
                                        "not str$"):
        basis.operations_in_bravais_group([], tolerance="1")  # type: ignore[arg-type]


def test_a_basis_or_a_cell_is_refused_where_it_is_none() -> None:
    with pytest.raises(symcrys.SingularError, match="^LatticeBasis: "):
        LatticeBasis([[1.0, 0.0], [2.0, 0.0]])
    with pytest.raises(symcrys.NotFiniteError, match="^LatticeBasis: "):
        LatticeBasis([[math.inf, 0.0], [0.0, 1.0]])
    with pytest.raises(ValueError, match="^LatticeBasis: row 1 of basis has 1 entry, where basis "
                                         "has 2 rows: pass a square matrix$"):
        LatticeBasis([[1.0, 0.0], [1.0]])
    with pytest.raises(ValueError, match="^LatticeBasis: basis has 4 rows, where symcrys takes "
                                         "the dimensions 1, 2 and 3$"):
        LatticeBasis(np.eye(4))
    with pytest.raises(TypeError, match="^LatticeBasis: basis must be a matrix, a sequence or an "
                                        "array, not str$"):
        LatticeBasis("1")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match=r"^LatticeBasis: entry 0 of row 0 of basis must be a float "
                                        r"or an int, not fractions\.Fraction$"):
        LatticeBasis([[Fraction(1), 0], [0, 1]])  # type: ignore[list-item]
    with pytest.raises(symcrys.OutOfRangeError, match=r"^LatticeBasis\.metric: "):
        LatticeBasis([[1e200, 0.0], [0.0, 1e200]]).metric()
    with pytest.raises(ValueError, match=r"^LatticeBasis\.parameters: a question of the bases of "
                                         "the plane and of space, of dimension 2 and 3, where this "
                                         "one is of dimension 1$"):
        LatticeBasis([[2.0]]).parameters()
    cubic = LatticeBasis(np.eye(3) * 2)
    with pytest.raises(symcrys.OutOfRangeError, match=r"^LatticeBasis\.volume: "):
        LatticeBasis([[1e200, 0.0], [0.0, 1e200]]).volume()
    with pytest.raises(symcrys.NotFiniteError, match=r"^LatticeBasis\.direct_coefficients: "):
        cubic.direct_coefficients([0.0, math.inf, 0.0])
    with pytest.raises(ValueError, match=r"^LatticeBasis\.reciprocal_coefficients: "):
        cubic.reciprocal_coefficients([0.0, 1.0])
    with pytest.raises(symcrys.ZeroVectorError, match=r"^LatticeBasis\.face_normal: "):
        cubic.face_normal(Hkl(0, 0, 0))
    with pytest.raises(symcrys.NotFiniteError, match=r"^LatticeBasis\.direction: "):
        cubic.direction([math.nan, 0.0, 0.0])
    with pytest.raises(TypeError, match=r"^LatticeBasis\.direction: uvw must be a Uvw or a vector, "
                                        "a sequence or an array, not symcrys.Hkl$"):
        cubic.direction(Hkl(1, 0, 0))  # type: ignore[arg-type]
    with pytest.raises(TypeError, match=r"^LatticeBasis\.angle_between_faces: h2 must be an Hkl "
                                        "or a vector"):
        cubic.angle_between_faces(Hkl(1, 0, 0), "x")  # type: ignore[arg-type]
    with pytest.raises(ValueError, match=r"^LatticeBasis\.angle_between_directions: v is of "
                                         "dimension 2, where the basis is of dimension 3$"):
        cubic.angle_between_directions(Uvw(1, 0, 0), Uvw(1, 0))
    # The parameters of no cell.
    with pytest.raises(symcrys.InvalidInputError, match=r"^CellParameters\.lattice_basis: "):
        CellParameters(1, 1, 1, 120, 120, 120).lattice_basis()
    with pytest.raises(symcrys.InvalidInputError, match=r"^CellParameters\.lattice_basis: an edge "
                                                        "length is not above 0"):
        CellParameters(-1, 1, 1, 90, 90, 90).lattice_basis()
    with pytest.raises(symcrys.NotFiniteError, match=r"^PlaneCellParameters\.lattice_basis: "):
        PlaneCellParameters(1, math.nan, 90).lattice_basis()
    with pytest.raises(symcrys.InvalidInputError, match=r"^PlaneCellParameters\.lattice_basis: "):
        PlaneCellParameters(1, 1, 180).lattice_basis()
    with pytest.raises(symcrys.NotFiniteError, match=r"^CellAngles\.is_cell: "):
        CellAngles(90, math.inf, 90).is_cell()
    with pytest.raises(TypeError, match="^CellParameters: gamma must be a float or an int, not "
                                        "str$"):
        CellParameters(1, 1, 1, 90, 90, "90")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^CellAngles: alpha must be a float or an int, not bool$"):
        CellAngles(True, 90, 90)
    with pytest.raises(ValueError, match="^PlaneCellParameters: b is a sequence or an array, "
                                         "where a number is asked$"):
        PlaneCellParameters(1, [1], 90)  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="^CellParameters: c is a sequence or an array, where a "
                                         "number is asked$"):
        CellParameters(1, 1, np.ones(1), 90, 90, 90)  # type: ignore[arg-type]
    with pytest.raises(symcrys.OverflowError, match="^CellParameters: a is 18446744073709551616, "):
        CellParameters(2**64, 1, 1, 90, 90, 90)
    with pytest.raises(symcrys.OverflowError, match="^PlaneCellParameters: gamma is "):
        PlaneCellParameters(1, 1, -(2**63) - 1)
    with pytest.raises(symcrys.OverflowError, match="^CellAngles: beta is "):
        CellAngles(90, 2**63, 90)
    with pytest.raises(symcrys.OverflowError, match=r"^LatticeBasis\.direction: entry 0 of uvw is "
                                                    "9223372036854775808, "):
        cubic.direction([2**63, 0, 0])
    with pytest.raises(
        symcrys.OverflowError, match=r"^LatticeBasis\.face_normal: the denominator of entry 1 of hkl"
    ):
        too_fine: list[int | Fraction] = [0, Fraction(1, 2**63), 0]
        cubic.face_normal(too_fine)
    with pytest.raises(symcrys.OverflowError, match=r"^LatticeBasis\.angle_between_faces: "):
        cubic.angle_between_faces(Hkl(1, 0, 0), [2**64, 0, 0])


def test_the_angles_of_the_parameters_are_those_given() -> None:
    # The angles of a cell are its fields α, β, γ, of every cell of the restrictions of Table
    # 2.1.1.1 and of an oblique one, as given.
    for cell in [(1.0, 1.0, 1.0, 90.0, 90.0, 120.0), (2.5, 3.7, 6.1, 81.0, 97.5, 104.0)]:
        angles = CellParameters(*cell).angles()
        assert isinstance(angles, CellAngles)
        assert (angles.alpha, angles.beta, angles.gamma) == cell[3:]
        assert angles == CellAngles(*cell[3:])
        assert angles.is_cell()


def test_the_angles_tell_a_cell_from_axes_in_one_plane() -> None:
    # Three axes at 120° to each other lie in one plane; at right angles or at 60° they span
    # space; an angle of 0° or 180° is no angle of a cell.
    assert CellAngles(90, 90, 90).is_cell() and CellAngles(60, 60, 60).is_cell()
    assert not CellAngles(120, 120, 120).is_cell()
    assert not CellAngles(90, 90, 180).is_cell() and not CellAngles(0, 90, 90).is_cell()


def test_lattices_and_cells_are_values() -> None:
    values: list[Any] = [
        LatticeBasis([[1.0, 0.5], [0.0, 2.0]]),
        CellParameters(1, 2, 3, 80, 90, 100.5),
        PlaneCellParameters(1.5, 2, 120),
        CellAngles(80, 90, 100),
        MonoclinicCell(UniqueAxis.C, CellChoice.Three),
    ]
    for value in values:
        again = pickle.loads(pickle.dumps(value))
        assert again == value and type(again) is type(value)
        assert copy.copy(value) == value and copy.deepcopy(value) == value
        with pytest.raises(AttributeError):
            value.a = 2
    # The `repr` writes the constructor and its fields, an enumeration's member as its own.
    for value in values[:4]:
        assert eval(repr(value), vars(symcrys.lattices)) == value, repr(value)
    assert repr(values[4]) == (
        "MonoclinicCell(unique_axis=<UniqueAxis.C: 'c'>, cell_choice=<CellChoice.Three: '3'>)"
    )
    assert repr(CellParameters(1, 2, 3, 80, 90, 1e-300)).endswith("gamma=1e-300)")
    assert CellParameters(1, 2, 3, 80, 90, 100) != CellParameters(1, 2, 3, 80, 90, 101)
    assert CellParameters(1, 1, 1, 90, 90, 90) != CellAngles(90, 90, 90)
    assert LatticeBasis([[1.0, 0.0], [0.0, 1.0]]) != LatticeBasis(np.eye(3))
    for unhashable in values[:4]:
        with pytest.raises(TypeError):
            hash(unhashable)
    assert hash(MonoclinicCell.default()) == hash(MonoclinicCell(UniqueAxis.B, CellChoice.One))
    assert MonoclinicCell.default() == MonoclinicCell(UniqueAxis.default(), CellChoice.default())
    with pytest.raises(TypeError, match="^MonoclinicCell: cell_choice must be a member of "
                                        "CellChoice, not int$"):
        MonoclinicCell(UniqueAxis.B, 1)  # type: ignore[arg-type]
    # A restriction is a result that only the crate makes: copied it is itself, never pickled.
    restrictions = CrystalClass.Mmm.standard_setting().cell_restrictions()
    assert copy.copy(restrictions) is restrictions and copy.deepcopy(restrictions) is restrictions
    with pytest.raises(TypeError):
        pickle.dumps(restrictions)
    assert restrictions == CrystalClass.Two22.standard_setting().cell_restrictions()
    assert repr(restrictions).startswith("CellRestrictions(parameters=[<CellParameter.A: 'a'>")


# The settings: the restrictions of ITA 2016 Table 2.1.1.1 (p. 143) and their lattice bases.


def rows_of_space() -> list[list[str]]:
    """The rows of the three-dimensional block of Table 2.1.1.1, the first table of the file."""
    return table(text(TABLE_2_1_1_1).split("## Two dimensions")[0], TABLE_2_1_1_1_HEAD)


def parameter(name: str) -> CellParameter:
    """A parameter of a cell as Table 2.1.1.1 names it (``a``, ``alpha``)."""
    return CellParameter[name.capitalize()]


def angle(name: str) -> CellAngle:
    """An angle of a cell as Table 2.1.1.1 names it (``alpha``)."""
    return CellAngle[name.capitalize()]


def printed_restrictions(
    restrictions: str, parameters: str
) -> tuple[list[CellParameter], list[list[CellParameter]], list[tuple[CellAngle, float]],
           list[CellAngle]]:
    """The printed restrictions and parameters to be determined: each chain of ``=`` that ends in
    a value fixes the angles it names, any other is a set of equal parameters; a parameter marked
    (c), the footnote §, is an angle conventionally taken non-acute."""
    equal: list[list[CellParameter]] = []
    fixed: list[tuple[CellAngle, float]] = []
    if restrictions != "None":
        for chain in re.split(r"; |, ", restrictions):
            names = chain.split(" = ")
            if names[-1].endswith(" deg"):
                fixed += [(angle(n), float(names[-1].removesuffix(" deg"))) for n in names[:-1]]
            else:
                equal.append([parameter(n) for n in names])
    determined = [parameter(n.removesuffix(" (c)")) for n in parameters.split(", ")]
    non_acute = [angle(n.removesuffix(" (c)")) for n in parameters.split(", ") if n.endswith("(c)")]
    return determined, equal, fixed, non_acute


def restrictions_of(r: CellRestrictions) -> tuple[Any, ...]:
    return r.parameters, r.equal_parameters, r.fixed_angles, r.non_acute_angles


def point_groups(printed: str) -> list[str]:
    """The point groups of a printed list, ``4, -4, 4/m (L), 422``: the box markers dropped."""
    return [s.removesuffix(" (L)").removesuffix(" (H)") for s in printed.split(", ")]


def test_the_restrictions_of_the_settings_are_those_of_table_2_1_1_1() -> None:
    checked = 0
    classes: list[CrystalClass] = []
    for row in rows_of_space():
        groups_printed, restrictions, parameters, lattices = row[3], row[5], row[6], row[7]
        if groups_printed:
            classes = [CrystalClass(s) for s in point_groups(groups_printed)]
        restrictions = restrictions.split(" -- OR -- ")[0]
        unique, axes = None, None
        if m := re.match(r"(b|c)-unique setting: (.*)", restrictions):
            unique, restrictions = UniqueAxis(m.group(1)), m.group(2)
        restrictions = restrictions.split(" (")[0]
        if lattices == "hR":
            axes = AxialSystem.Rhombohedral
        elif lattices == "hP":
            axes = AxialSystem.Hexagonal
        expected = printed_restrictions(restrictions, parameters)
        for c in classes:
            for s in c.settings():
                if s.unique_axis() == unique and s.axes() == axes:
                    assert restrictions_of(s.cell_restrictions()) == expected, str(s)
                    checked += 1
    assert checked > 40
    # The plane and the line, the blocks "Two dimensions" and "One dimension".
    for heading, family in (("Two dimensions", PlanePointGroup), ("One dimension", LinePointGroup)):
        for row in table(section(TABLE_2_1_1_1, heading), TABLE_2_1_1_1_HEAD):
            expected = printed_restrictions(row[5], row[6])
            for symbol in point_groups(row[3]):
                for setting in family(symbol).settings():
                    assert restrictions_of(setting.cell_restrictions()) == expected, str(setting)
                    checked += 1
    assert checked > 60


def test_the_lattice_basis_of_a_setting_keeps_its_operations() -> None:
    # The basis B of a setting gives the Cartesian operations R = B·W·B⁻¹, orthogonal for every
    # operation: WᵀGW = G for its metric G = BᵀB (ITA 2016 § 1.3.3.1, p. 29); the restrictions of
    # Table 2.1.1.1 hold for it.
    for family in (CrystalClass, PlanePointGroup, LinePointGroup):
        for key in family:
            for s in key.settings():
                basis = s.lattice_basis()
                g = basis.metric()
                assert np.allclose(g, basis.basis().T @ basis.basis(), atol=1e-15)
                for op in s.operations():
                    w = op.linear_part()
                    assert np.allclose(w.T @ g @ w, g, atol=1e-15), (str(s), str(op))
    hexagonal = CrystalClass.Six.standard_setting().lattice_basis()
    gamma = float(re.search(r"gamma = (\d+) deg", next(
        r[5] for r in rows_of_space() if r[7] == "hP")).group(1))  # type: ignore[union-attr]
    assert math.isclose(hexagonal.angle_between_directions(Uvw(1, 0, 0), Uvw(0, 1, 0)), gamma,
                        abs_tol=1e-12)
    # Rhombohedral axes: the primitive cell of the obverse triple hexagonal cell R₁, whose basis
    # in the hexagonal one is Q of row 16 of Table 1.5.1.1 (p. 78), the change "Primitive
    # rhombohedral cell → triple hexagonal cell R₁, obverse setting" read back. The reverse cell,
    # row 19, is another basis.
    rows = {int(r[0]): r for r in table(TABLE_1_5_1_1, ["No.", "Page", "Transformation", "P",
                                                         "Q", "Crystal system"])}
    assert "obverse" in rows[16][2] and "reverse" in rows[19][2]
    obverse = np.array(matrix(rows[16][4]), dtype=float)
    reverse = np.array(matrix(rows[19][4]), dtype=float)
    for key in (CrystalClass.Three, CrystalClass.Bar3, CrystalClass.Three2, CrystalClass.ThreeM,
                CrystalClass.Bar3M):
        hexagonal_axes = key.setting_with(axes=AxialSystem.Hexagonal).lattice_basis().basis()
        rhombohedral = key.setting_with(axes=AxialSystem.Rhombohedral).lattice_basis().basis()
        assert np.allclose(rhombohedral, hexagonal_axes @ obverse, atol=1e-15), str(key)
        assert not np.allclose(rhombohedral, hexagonal_axes @ reverse, atol=1e-3)
    for name in ("lattice_basis", "cell_restrictions"):
        with pytest.raises(TypeError, match=f"^Setting.{name}: symcrys answers it for the "
                                            "settings of CrystalClass, MagneticPointGroup, "
                                            "PlanePointGroup and LinePointGroup, not of "
                                            "PlaneGroup$"):
            getattr(PlaneGroup.P4mm.standard_setting(), name)()


# The Wyckoff distances in the metric of a lattice basis: the printed positions of the frieze
# groups (ITC Vol. E, 2nd ed. (2010), Part 2, pp. 32–38).


def euclidean_distance(coordinates: list[str], x: list[float], a: float, b: float) -> float:
    """The Euclidean distance of the point `x` to the point set of printed coordinates of a frieze
    group in the basis of edges a along x and b along y at right angles, derived here: a
    coordinate with a parameter takes every value, a fixed one its value plus n·a along x (the
    translations of a frieze group), as it is along y."""
    distances = []
    for printed in coordinates:
        fixed = [None if set(linear(c)) - {""} else linear(c).get("", Fraction(0))
                 for c in printed.split(",")]
        along_x = [float(fixed[0]) + n for n in range(-3, 4)] if fixed[0] is not None else [x[0]]
        along_y = float(fixed[1]) if fixed[1] is not None else x[1]
        distances.append(min(math.hypot(a * (x[0] - c), b * (x[1] - along_y)) for c in along_x))
    return min(distances)


def test_the_distances_in_a_basis_are_those_to_the_printed_positions() -> None:
    # Bases at right angles, which every frieze group takes (ITC Vol. E Table 1.2.1.3, p. 6).
    x = [0.2, 0.37]
    checked = 0
    for g in groups(FRIEZE_GROUPS):
        s = FriezeGroup(g.symbol).standard_setting()
        for a, b in ((2.0, 3.0), (1.0, 0.25)):
            basis = LatticeBasis([[a, 0.0], [0.0, b]])
            distances = s.wyckoff_distances(x, lattice_basis=basis)
            assert [d.position for d in distances] == s.wyckoff_positions()
            by_letter = {d.position.letter(): d for d in distances}
            for p in g.positions:
                d = by_letter[p.letter]
                assert isinstance(d.distance, float)
                assert math.isclose(d.distance, euclidean_distance(p.coordinates, x, a, b),
                                    abs_tol=1e-12), (g.symbol, p.letter, a)
                assert d.point.dtype == np.float64 and not d.point.flags.writeable
                checked += 1
            within = s.wyckoff_distances(x, lattice_basis=basis, tolerance=1e-9)
            assert [d.distance for d in within] == [d.distance for d in distances]
    assert checked > 20


def per_coordinate_distance(coordinates: list[str], x: list[float]) -> float:
    """The distance per coordinate of the point `x` to the point set of printed coordinates of a
    frieze group (`docs/process/conventions.md`, "Points in floating point"), derived here: of each set,
    with the translations n·a along x, the largest difference of a fixed coordinate (a
    coordinate with its parameter takes every value), the least over them."""
    distances = []
    for printed in coordinates:
        fixed = [None if set(linear(c)) - {""} else float(linear(c).get("", Fraction(0)))
                 for c in printed.split(",")]
        for n in range(-3, 4):
            worst = 0.0
            if fixed[0] is not None:
                worst = max(worst, abs(x[0] - fixed[0] - n))
            if fixed[1] is not None:
                worst = max(worst, abs(x[1] - fixed[1]))
            distances.append(worst)
    return min(distances)


def test_the_distances_per_coordinate_are_those_to_the_printed_positions() -> None:
    # A point in floating point without a basis: per coordinate, against the printed positions of
    # the frieze groups (ITC Vol. E Part 2, pp. 32–38), whose coordinates each have their own
    # parameters.
    x = [0.2, 0.37]
    checked = 0
    for g in groups(FRIEZE_GROUPS):
        s = FriezeGroup(g.symbol).standard_setting()
        by_letter = {d.position.letter(): d for d in s.wyckoff_distances(x)}
        for p in g.positions:
            d = by_letter[p.letter]
            assert isinstance(d.distance, float)
            assert math.isclose(d.distance, per_coordinate_distance(p.coordinates, x),
                                abs_tol=1e-15), (g.symbol, p.letter)
            checked += 1
    assert checked > 10
    # A consistency check besides: a point in floating point has the distances of the exact point
    # it is, which `test_groups_with_translations.py` holds to print.
    p2mg = FriezeGroup.P2mg.standard_setting()
    q = [Fraction(1, 8), Fraction(3, 8)]
    exact = p2mg.wyckoff_distances(q)
    floating = p2mg.wyckoff_distances([float(c) for c in q])
    assert [d.distance for d in floating] == [float(d.distance) for d in exact]
    assert all(np.array_equal(f.point, e.point.astype(float)) for f, e in zip(floating, exact))
    assert p2mg.wyckoff_distances([0.125, 0.375], lattice_basis=None) == floating


def test_the_options_of_the_distances_are_refused_where_they_do_not_apply() -> None:
    p2mm = FriezeGroup.P2mm.standard_setting()
    question = "Setting.wyckoff_distances"
    with pytest.raises(TypeError, match=f"^{question}: the distances of an exact point are "
                                        "measured per coordinate: pass a lattice basis with a "
                                        "point in floating point only$"):
        p2mm.wyckoff_distances(
            [Fraction(1, 5), 0], lattice_basis=LatticeBasis(np.eye(2))  # type: ignore[list-item]
        )
    with pytest.raises(TypeError, match=f"^{question}: an exact point is decided exactly: pass a "
                                        "tolerance with a point in floating point only$"):
        p2mm.wyckoff_distances([Fraction(0), 0], tolerance=1e-3)  # type: ignore[list-item]
    with pytest.raises(TypeError, match=f"^{question}: lattice_basis must be a LatticeBasis, not "
                                        "list$"):
        p2mm.wyckoff_distances([0.5, 0.5], lattice_basis=[[1.0, 0.0], [0.0, 1.0]])  # type: ignore[call-overload]
    with pytest.raises(ValueError, match=f"^{question}: lattice_basis is of dimension 3, where "
                                         "the setting is of dimension 2$"):
        p2mm.wyckoff_distances([0.5, 0.5], lattice_basis=LatticeBasis(np.eye(3)))
    # A basis that the mirrors of p2mm do not keep: a not at right angles to b.
    with pytest.raises(symcrys.MetricNotKeptError, match="or, for a measured cell, a tolerance of "
                                                         "six times, in the plane four times, its "
                                                         "largest deviation from them"):
        p2mm.wyckoff_distances([0.5, 0.5], lattice_basis=LatticeBasis([[1.0, 0.5], [0.0, 1.0]]))
    with pytest.raises(symcrys.InvalidToleranceError):
        p2mm.wyckoff_distances([0.5, 0.5], tolerance=math.nan)
    with pytest.raises(symcrys.InvalidInputError, match=f"^{question}: no lattice basis is given"):
        p2mm.wyckoff_distances([0.5, 0.5], tolerance=0.1)
    with pytest.raises(TypeError, match=f"^{question}: tolerance must be a float or an int, not "
                                        "str$"):
        p2mm.wyckoff_distances([0.5, 0.5], tolerance="0.1")  # type: ignore[call-overload]


# The cells of the Bravais lattices: ITA 2016 Table 1.5.1.1 (pp. 77–80).


def mono(axis: str, choice: int) -> MonoclinicCell:
    return MonoclinicCell(UniqueAxis(axis), CellChoice(choice))


R1_OBVERSE = RhombohedralCell.Hexagonal(TripleHexagonalCell.R1, RhombohedralSetting.Obverse)

# What rows of the table state, as the cells each joins (from its printed statements).
MEANING: dict[int, list[tuple[LatticeCell, LatticeCell]]] = {
    1: [(LatticeCell.MP(mono("b", 1)), LatticeCell.MP(mono("b", 2))),
        (LatticeCell.MS(mono("b", 3)), LatticeCell.MS(mono("b", 1)))],
    2: [(LatticeCell.MS(mono("c", 2)), LatticeCell.MS(mono("c", 3)))],
    3: [(LatticeCell.MP(mono("a", 1)), LatticeCell.MP(mono("a", 2)))],
    4: [(LatticeCell.MS(mono("b", 2)), LatticeCell.MS(mono("c", 2)))],
    5: [(LatticeCell.MP(mono("b", 3)), LatticeCell.MP(mono("a", 3)))],
    6: [(LatticeCell.MS(mono("c", 1)), LatticeCell.MS(mono("a", 1)))],
    7: [(LatticeCell.CI(CentredCubicCell.Conventional), LatticeCell.CI(CentredCubicCell.Primitive)),
        (LatticeCell.TI(BodyCentredTetragonalCell.Conventional),
         LatticeCell.TI(BodyCentredTetragonalCell.Primitive)),
        (LatticeCell.OI(CentredOrthorhombicCell.default()),
         LatticeCell.OI(CentredOrthorhombicCell.Primitive()))],
    8: [(LatticeCell.CF(CentredCubicCell.Conventional), LatticeCell.CF(CentredCubicCell.Primitive)),
        (LatticeCell.OF(CentredOrthorhombicCell.default()),
         LatticeCell.OF(CentredOrthorhombicCell.Primitive()))],
    14: [(LatticeCell.TP(PrimitiveTetragonalCell.Conventional),
          LatticeCell.TP(PrimitiveTetragonalCell.C1)),
         (LatticeCell.TI(BodyCentredTetragonalCell.Conventional),
          LatticeCell.TI(BodyCentredTetragonalCell.F1))],
    15: [(LatticeCell.TP(PrimitiveTetragonalCell.Conventional),
          LatticeCell.TP(PrimitiveTetragonalCell.C2))],
    16: [(LatticeCell.HR(RhombohedralCell.Rhombohedral()), LatticeCell.HR(R1_OBVERSE))],
    19: [(LatticeCell.HR(RhombohedralCell.Rhombohedral()),
          LatticeCell.HR(RhombohedralCell.Hexagonal(TripleHexagonalCell.R1,
                                                    RhombohedralSetting.Reverse)))],
    22: [(LatticeCell.HP(HexagonalCell.Conventional), LatticeCell.HP(HexagonalCell.C1))],
    25: [(LatticeCell.HP(HexagonalCell.Conventional), LatticeCell.HP(HexagonalCell.H1))],
    28: [(LatticeCell.HP(HexagonalCell.Conventional), LatticeCell.HP(HexagonalCell.D1))],
    30: [(LatticeCell.HR(R1_OBVERSE), LatticeCell.HR(RhombohedralCell.C1()))],
    34: [(LatticeCell.HR(R1_OBVERSE), LatticeCell.HR(RhombohedralCell.A2()))],
}


def test_the_changes_of_cell_are_those_of_table_1_5_1_1() -> None:
    rows = {int(r[0]): r for r in table(TABLE_1_5_1_1, ["No.", "Page", "Transformation", "P", "Q",
                                                         "Crystal system"])}
    for number, cells in MEANING.items():
        p, q = matrix(rows[number][3]), matrix(rows[number][4])
        for start, end in cells:
            forward = start.change_to(end)
            assert entries(forward.linear_part()) == p, number
            assert entries(forward.origin_shift()) == [0, 0, 0]
            assert entries(end.change_to(start).linear_part()) == q, number
    # Rows 9–13: an orthorhombic setting, "(b, a, -c) → (a, b, c)", whose basis in the standard
    # one is Q, the change from it to the standard one P; its symbol is the printed one.
    standard = OrthorhombicSetting.default()
    for number in range(9, 14):
        printed = re.fullmatch(r"\((.*)\) → \(a, b, c\)", rows[number][2])
        assert printed is not None
        symbol = printed.group(1).replace(", ", "")
        setting = OrthorhombicSetting(symbol)
        assert setting.symbol() == symbol == str(setting)
        assert entries(setting.basis()) == matrix(rows[number][4])
        for kind in (LatticeCell.OP, LatticeCell.OS):
            change = kind(setting).change_to(kind(standard))
            assert entries(change.linear_part()) == matrix(rows[number][3])
    # The bases in the conventional cell of the standard setting, of the primitive cells of the
    # centred cubic lattices those of the rows 7 and 8, P from the conventional cell.
    assert entries(LatticeCell.CI(CentredCubicCell.Primitive).basis()) == matrix(rows[7][3])
    assert entries(LatticeCell.CF(CentredCubicCell.Primitive).basis()) == matrix(rows[8][3])
    with pytest.raises(symcrys.InvalidInputError, match=r"^LatticeCell\.change_to: the two cells "
                                                        "are cells of different Bravais lattices"):
        LatticeCell.CF(CentredCubicCell.Primitive).change_to(LatticeCell.CP())
    with pytest.raises(TypeError, match=r"^LatticeCell\.change_to: to must be a variant of "
                                        "LatticeCell, not symcrys.lattices.BravaisLattice$"):
        LatticeCell.CP().change_to(BravaisLattice.CP)  # type: ignore[arg-type]


def test_the_cells_are_values_of_their_variants() -> None:
    made: list[Callable[[], Any]] = [
        lambda: LatticeCell.AP(),
        lambda: LatticeCell.MS(mono("c", 2)),
        lambda: LatticeCell.OI(CentredOrthorhombicCell.Primitive()),
        lambda: LatticeCell.HR(R1_OBVERSE),
        lambda: LatticeCell.TP(PrimitiveTetragonalCell.C2),
        lambda: CentredOrthorhombicCell.Conventional(OrthorhombicSetting.Bca),
        lambda: RhombohedralCell.Hexagonal(TripleHexagonalCell.R1, RhombohedralSetting.Obverse),
        lambda: RhombohedralCell.A3(),
    ]
    for make in made:
        cell = make()
        assert make() == cell and hash(make()) == hash(cell) and make() is not cell
        assert pickle.loads(pickle.dumps(cell)) == cell
        assert copy.deepcopy(cell) == cell
    # The `repr` writes the variant and its fields, an enumeration's member as its own.
    assert repr(LatticeCell.OI(CentredOrthorhombicCell.Primitive())) == (
        "LatticeCell.OI(centred_orthorhombic_cell=CentredOrthorhombicCell.Primitive())"
    )
    assert eval(repr(LatticeCell.CP()), vars(symcrys.lattices)) == LatticeCell.CP()
    assert repr(LatticeCell.TP(PrimitiveTetragonalCell.C2)) == (
        "LatticeCell.TP(primitive_tetragonal_cell=<PrimitiveTetragonalCell.C2: 'C2'>)"
    )
    assert LatticeCell.MS(mono("c", 2)) != LatticeCell.MP(mono("c", 2))
    assert LatticeCell.OI(CentredOrthorhombicCell.default()) != \
        LatticeCell.OF(CentredOrthorhombicCell.default())
    assert len({LatticeCell.CP(), LatticeCell.CP(), LatticeCell.AP()}) == 2
    match LatticeCell.HR(R1_OBVERSE):
        case LatticeCell.HR(RhombohedralCell.Hexagonal(triple, setting)):
            assert (triple, setting) == (TripleHexagonalCell.R1, RhombohedralSetting.Obverse)
        case _:
            raise AssertionError("no match")
    # A field of another type is refused where the value is made; no value of the class itself.
    with pytest.raises(TypeError, match="^LatticeCell: monoclinic_cell must be a MonoclinicCell, "
                                        "not symcrys.lattices.UniqueAxis$"):
        LatticeCell.MP(UniqueAxis.B)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^LatticeCell: centred_orthorhombic_cell must be a "
                                        "variant of CentredOrthorhombicCell, not "
                                        "symcrys.lattices.OrthorhombicSetting$"):
        LatticeCell.OI(OrthorhombicSetting.Abc)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^RhombohedralCell: rhombohedral_setting must be a member "
                                        "of RhombohedralSetting, not str$"):
        RhombohedralCell.Hexagonal(TripleHexagonalCell.R1, "obverse")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^LatticeCell is made as one of its variants"):
        LatticeCell()


# The lattice systems and the enumerations of the lattices.


def test_the_lattice_systems_hold_the_printed_bravais_lattices() -> None:
    # ITA 2016 Table 1.3.4.1 (p. 39): the lattices of each system, in the order of the members.
    order = list(BravaisLattice)
    printed = table(TABLE_1_3_4_1, ["Lattice system", "Bravais types of lattices", "Holohedry"])
    for system, lattices, _ in printed:
        expected = sorted((BravaisLattice(s) for s in lattices.split(", ")), key=order.index)
        found = LatticeSystem[system.split()[0]].bravais_lattices()
        assert found == expected, system
        assert [b.symbol() for b in found] == [str(b) for b in expected]
    assert sorted(b.symbol() for b in BravaisLattice) == sorted(
        s for _, lattices, _ in printed for s in lattices.split(", "))
    # Table 2.1.1.1, two dimensions (p. 143).
    for row in table(section(TABLE_2_1_1_1, "Two dimensions"), TABLE_2_1_1_1_HEAD):
        expected_plane = [PlaneBravaisLattice(s) for s in row[7].split(", ")]
        assert PlaneLatticeSystem[row[2]].bravais_lattices() == expected_plane, row[2]
    # The conventional cell of each lattice is of that lattice, with the default cells.
    for lattice in BravaisLattice:
        assert lattice.conventional_cell().lattice() is lattice
    assert BravaisLattice.HR.conventional_cell() == LatticeCell.HR(RhombohedralCell.default())
    assert BravaisLattice.MP.conventional_cell() == LatticeCell.MP(MonoclinicCell.default())
    assert BravaisLattice.OF.conventional_cell() == LatticeCell.OF(CentredOrthorhombicCell.default())
    assert BravaisLattice.TI.conventional_cell() == \
        LatticeCell.TI(BodyCentredTetragonalCell.default())
    for kind, default in [(LatticeCell.TP, PrimitiveTetragonalCell.default()),
                          (LatticeCell.HP, HexagonalCell.default()),
                          (LatticeCell.CI, CentredCubicCell.default())]:
        assert kind(default).lattice().conventional_cell() == kind(default)
    assert RhombohedralCell.default() == RhombohedralCell.Hexagonal(
        TripleHexagonalCell.default(), RhombohedralSetting.default())
    assert CentredOrthorhombicCell.default() == \
        CentredOrthorhombicCell.Conventional(OrthorhombicSetting.default())


def test_the_parameters_of_a_cell_are_written_as_ita_writes_them() -> None:
    # Table 2.1.1.1 (p. 143) names the parameters a, b, c, alpha, beta, gamma, which its
    # transcription writes in Latin letters for the Greek α, β, γ of print.
    names = rows_of_space()[0][6].split(", ")
    symbols = [unicodedata.lookup(f"GREEK SMALL LETTER {n.upper()}") if len(n) > 1 else n
               for n in names]
    assert [p.symbol() for p in CellParameter] == symbols == [str(p) for p in CellParameter]
    assert [CellParameter(n) for n in names] == list(CellParameter)
    assert [a.symbol() for a in CellAngle] == symbols[3:]
    assert [CellParameter(a) for a in CellAngle] == list(CellParameter)[3:]
    assert CellAngle("gamma") is CellAngle.Gamma and CellAngle.Alpha < CellAngle.Gamma
    assert CellParameter.C < CellParameter.Alpha
    with pytest.raises(TypeError, match="^CellParameter: value must be a str or a member of "
                                        "CellAngle, not symcrys.lattices.UniqueAxis$"):
        CellParameter(UniqueAxis.A)
    with pytest.raises(symcrys.ParseError) as unread:
        CellParameter("delta")
    assert unread.value.input == "delta"


def test_the_cell_choices_are_read_from_their_numbers() -> None:
    # The monoclinic cell choices 1, 2 and 3 of Table 1.5.1.1, rows 1–3 (p. 77).
    statements = table(TABLE_1_5_1_1, ["No.", "Page", "Transformation", "P", "Q",
                                       "Crystal system"])[0][2]
    numbers = sorted({int(n) for n in re.findall(r"[Cc]ell choice (\d)", statements)})
    assert [CellChoice(n).number() for n in numbers] == numbers
    assert [str(CellChoice(n)) for n in numbers] == [str(n) for n in numbers]
    assert [CellChoice(str(n)) for n in numbers] == list(CellChoice)
    assert CellChoice(np.int64(2)) is CellChoice.Two
    with pytest.raises(symcrys.InvalidInputError, match="^CellChoice: ") as refused:
        CellChoice(4)
    assert refused.value.operation == "CellChoice"
    with pytest.raises(ValueError, match="^CellChoice: number is 256, where the cell choices are "
                                         "numbered 1, 2 and 3$"):
        CellChoice(256)
    with pytest.raises(ValueError, match="^CellChoice: number is -1, where"):
        CellChoice(-1)
    with pytest.raises(symcrys.OverflowError, match="^CellChoice: number is 18446744073709551616"):
        CellChoice(2**64)
    with pytest.raises(TypeError, match="^CellChoice: number must be an int, not float$"):
        CellChoice(1.0)
    with pytest.raises(TypeError, match="^CellChoice: number must be an int, not bool$"):
        CellChoice(True)
    with pytest.raises(TypeError, match="^CellChoice: value must be a str or an int, not list$"):
        CellChoice([1])
    with pytest.raises(symcrys.ParseError) as unread:
        CellChoice("4")
    assert unread.value.input == "4"


def test_every_enumeration_with_a_default_gives_one_of_its_members() -> None:
    for cls in (UniqueAxis, CellChoice, OrthorhombicSetting, RhombohedralSetting,
                TripleHexagonalCell, PrimitiveTetragonalCell, BodyCentredTetragonalCell,
                HexagonalCell, CentredCubicCell):
        assert isinstance(cls.default(), cls)
    assert MonoclinicCell.default().unique_axis is UniqueAxis.default()
    assert MonoclinicCell.default().cell_choice is CellChoice.default()


CENTRINGS = "itc/vol-a-2016-table-2.1.1.2.md"
CENTRINGS_HEAD = ["Symbol", "Centring type of cell", "Number of lattice points per cell",
                  "Coordinates of lattice points within cell"]
SYSTEMS = "itc/vol-a-table-2.1.1.1.md"


def centring_points(heading: str) -> list[tuple[str, str, int]]:
    """The centring types of a block of Table 2.1.1.2: symbol, centring type with its description
    and the number of lattice points per cell."""
    rows = table(section(CENTRINGS, heading), CENTRINGS_HEAD)
    return [(r[0], r[1], int(r[2])) for r in rows]


def test_a_bravais_lattice_is_centred_where_table_2_1_1_2_gives_more_than_one_point() -> None:
    # The conventional cell of hR is the triple obverse cell of hexagonal axes, the description of
    # R to which Table 2.1.1.2 gives three lattice points.
    assert BravaisLattice.HR.conventional_cell() == LatticeCell.HR(
        RhombohedralCell.Hexagonal(TripleHexagonalCell.R1, RhombohedralSetting.Obverse)
    )
    space = centring_points("Three dimensions")

    def points(letter: str) -> int:
        found = [n for s, c, n in space
                 if s == letter and (letter != "R" or "'hexagonal axes'" in c)]
        assert len(found) == 1, letter
        return found[0]

    printed = text(SYSTEMS).split("## Two dimensions")[0]
    for lattice in BravaisLattice:
        letter = lattice.symbol()[1:]
        if letter == "S":
            # The centrings S stands for, in brackets after it in Table 2.1.1.1: (mC, mA, mI).
            match = re.search(rf"{lattice.symbol()} \(d\) \(([^)]*)\)", printed)
            assert match is not None, lattice
            counts = {points(c[1:]) for c in match.group(1).split(", ")}
        else:
            counts = {points(letter)}
        assert len(counts) == 1, lattice
        assert lattice.is_centred() == (counts.pop() > 1), lattice
    plane = centring_points("Two dimensions")
    for plane_lattice in PlaneBravaisLattice:
        [n] = [n for s, _, n in plane if s == plane_lattice.symbol()[1:]]
        assert plane_lattice.is_centred() == (n > 1), plane_lattice
