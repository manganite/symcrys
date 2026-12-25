"""The values of the point groups (`crates/MAPPING.md`, "Operations", "Descriptions of operations",
"Crystal forms and indices"): `SymOp` of every kind with its text form, the indices `Uvw`, `Hkl`,
`SymbolicIndex` and `SymbolicIndices`, `OperationDescription`, and the results of the settings,
`Setting` itself included: their arithmetic on printed operations, their text forms, equality,
hash, `repr` and `pickle`, and the refusals of the boundary and of the crate, each with its class.
The expected values are read from the transcriptions of print in `references/` (`printed.py`).
"""

from __future__ import annotations

import copy
import pickle
import re
import typing
from fractions import Fraction

import numpy as np
import pytest

import symcrys
from printed import indices, section, table
from symcrys import (
    AffineOp,
    AffineOperationKind,
    CoordinateChange,
    DirectionElements,
    Hkl,
    OperationDescription,
    OperationKind,
    PointOp,
    Sense,
    Setting,
    SymbolicDirection,
    SymbolicIndex,
    SymbolicIndices,
    SymmetryElementKind,
    SymOp,
    Uvw,
)
from symcrys.crystal_classes import (
    CrystalClass,
    CrystalFamily,
    CrystalFormType,
    CrystalSystem,
    Eigensymmetry,
)
from symcrys.lattices import (
    AxialSystem,
    BodyCentredTetragonalCell,
    HexagonalCell,
    LatticeSystem,
    PlaneLatticeSystem,
    TripleHexagonalCell,
    UniqueAxis,
)
from symcrys.magnetic_point_groups import BlackWhitePointGroup, MagneticPointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.plane_point_groups import PlaneCrystalFamily, PlaneCrystalSystem, PlanePointGroup

GENERAL_POSITIONS = "itc/vol-a-table-3.2.3.2-general-positions.md"
GENERAL_FACES = "itc/vol-a-table-3.2.3.2-general-faces.md"
FACE_FORMS = "itc/vol-a-table-3.2.3.2-face-forms.md"
TRANSFORMATIONS = "itc/vol-a-2016-table-1.5.1.1.md"


def general_position(short: str, axes: str = "") -> list[str]:
    """The printed general position of an entry of ITA 2016 Table 3.2.3.2."""
    rows = table(GENERAL_POSITIONS, ["Short", "Axes", "Page", "Multiplicity", "General position"])
    [row] = [r for r in rows if (r[0], r[1]) == (short, axes)]
    return row[4].split()


def evaluated(triplet: str, x: list[Fraction]) -> list[Fraction]:
    """The image of the point `x` under a printed coordinate triplet (``-x+y,-x,z``), each
    component the signed sum of the coordinates it names."""
    image = []
    for component in triplet.split(","):
        total = Fraction(0)
        for sign, letter in re.findall(r"([+-]?)([xyz])", component):
            value = x["xyz".index(letter)]
            total += -value if sign == "-" else value
        image.append(total)
    return image


def matrix(cell: str) -> list[list[Fraction]]:
    """A matrix as Table 1.5.1.1 writes it, by rows separated by `;`."""
    return [[Fraction(e) for e in row.split()] for row in cell.split(";")]


# SymOp.


def test_the_products_and_inverses_of_printed_operations_are_printed_operations() -> None:
    # The class 4 (ITA 2016 p. 749): 4⁺ 4⁺ = 2, (4⁺)⁻¹ = 4⁻.
    one, two, four_plus, four_minus = (SymOp.parse(t) for t in general_position("4"))
    assert four_plus.compose(four_plus) == two
    assert four_plus.inverse() == four_minus
    assert four_plus.compose(four_minus) == one == SymOp.identity(3)
    # The images of a point and a direction are those of the printed triplet.
    for triplet in general_position("-3", "hexagonal axes"):
        op = SymOp.parse(triplet)
        x = [Fraction(1, 3), Fraction(2, 3), Fraction(1, 2)]
        assert list(op.point(x)) == evaluated(triplet, x)
        assert list(op.point([float(c) for c in x])) == pytest.approx(
            [float(c) for c in evaluated(triplet, x)]
        )
        image = op.direction(Uvw(1, 2, 3))
        assert list(image.indices) == evaluated(triplet, [Fraction(1), Fraction(2), Fraction(3)])


def test_the_image_of_a_face_is_the_printed_face_of_the_operation() -> None:
    # The class 3 with hexagonal axes (ITA 2016 p. 752): the face of each operation beside its
    # triplet.
    [row] = [
        r
        for r in table(GENERAL_FACES, ["Short", "Axes", "Page", "Faces"])
        if (r[0], r[1]) == ("3", "hexagonal axes")
    ]
    general = Hkl(*indices("h,k,l", 3))
    for triplet, face in zip(general_position("3", "hexagonal axes"), row[3].split()):
        assert SymOp.parse(triplet).face(general) == Hkl(*indices(face, 3))


def test_a_change_of_basis_carries_the_operations_of_one_setting_into_another() -> None:
    # Table 1.5.1.1, No. 4 (p. 77): unique axis b → unique axis c, which carries the general
    # position of 2/m with unique axis b into that with unique axis c (pp. 746–747).
    [row] = [r for r in table(TRANSFORMATIONS, ["No.", "Page", "Transformation", "P", "Q",
                                                "Crystal system"]) if r[0] == "4"]
    change = CoordinateChange.from_linear(matrix(row[3]))
    b = [SymOp.parse(t) for t in general_position("2/m", "unique axis b")]
    c = [SymOp.parse(t) for t in general_position("2/m", "unique axis c")]
    assert [op.transformed(change) for op in b] == c
    assert [op.transformed(change.inverse()) for op in c] == b


def test_every_kind_of_operation_is_made_of_its_parts() -> None:
    linear = [[-1, 0], [0, 1]]
    w: list[int | Fraction] = [Fraction(1, 2), 0]
    point = SymOp(linear)
    affine = SymOp(linear, w)
    magnetic = SymOp(linear, time_reversal=True)
    both = SymOp(linear, w, time_reversal=False)
    assert point.translation_part() is None and point.time_reversal() is None
    assert list(affine.translation_part()) == w and affine.time_reversal() is None
    assert magnetic.translation_part() is None and magnetic.time_reversal() is True
    assert both.time_reversal() is False and not both.has_time_reversal()
    assert magnetic.has_time_reversal()
    for op in (point, affine, magnetic, both):
        assert np.array_equal(op.linear_part(), linear) and not op.linear_part().flags.writeable
        # The text reads back as the kind the options state.
        affine_kind = op.translation_part() is not None
        magnetic_kind = op.time_reversal() is not None
        assert SymOp.parse(str(op), affine=affine_kind, magnetic=magnetic_kind) == op
        assert pickle.loads(pickle.dumps(op)) == op and copy.copy(op) == op
        assert eval(repr(op), {"SymOp": SymOp, "Fraction": Fraction}) == op
        assert hash(op) == hash(copy.deepcopy(op))
    assert len({point, affine, magnetic, both}) == 4
    assert SymOp.identity(2, affine=True, magnetic=True) == SymOp([[1, 0], [0, 1]], [0, 0],
                                                                  time_reversal=False)
    # The aliases name the kinds and take the time reversal as their parameter.
    assert PointOp[bool] == SymOp[bool, None] and typing.get_origin(AffineOp) is SymOp


def printed_operations() -> list[AffineOp]:
    """The general positions of Pnma, P4₂/mnm, P6₃/mmc and Ia3̄d (ITA 2006 Part 7, pp. 299, 469, 601
    and 717) and the centring translations of a cell in space (ITA 2016 Table 2.1.1.2, p. 144)."""
    triplets = []
    for number in ("62", "136", "194", "230"):
        page = section("itc/vol-a-2006-space-group-operations.md", f"{number} — ")
        general = page.split("General position", 1)[1].split("Special positions", 1)[0]
        triplets += re.findall(r"^\(\d+\) (\S+)$", general, flags=re.M)
    assert len(triplets) == 8 + 16 + 24 + 48
    centrings = section("itc/vol-a-2016-table-2.1.1.2.md", "Three dimensions")
    points = set(re.findall(r"(\d/\d|0), (\d/\d|0), (\d/\d|0)", centrings))
    assert ("2/3", "1/3", "1/3") in points
    operations = [SymOp.parse(t, affine=True) for t in triplets]
    identity = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
    return operations + [SymOp(identity, [Fraction(x) for x in p]) for p in points]


def test_an_operation_is_read_from_decimals_as_print_gives_it_in_fractions() -> None:
    for op in printed_operations():
        # As other programs give an operation: a matrix, of 32-bit integers too, which the stubs do
        # not name, and a translation in floating point, computed or rounded.
        linear: typing.Any = op.linear_part().astype(np.int32)
        exact = op.translation_part().astype(np.float64)
        for w in (exact, *(np.round(exact, places) for places in range(3, 16))):
            assert SymOp.read(linear, w) == op, (str(op), w)
            assert SymOp.read(linear, w.tolist(), time_reversal=True) == SymOp(
                op.linear_part(), op.translation_part(), time_reversal=True
            )
        # In the text, each constant term that print writes as a fraction.
        for places in range(3, 18):
            unit = 10**places
            text = re.sub(
                r"\d+/\d+",
                lambda m: "{}.{:0{}d}".format(*divmod(round(Fraction(m[0]) * unit), unit), places),
                str(op),
            )
            assert SymOp.parse(text, affine=True) == op, text


def test_a_constant_of_zero_drops_out_of_every_text() -> None:
    assert SymOp.parse("x+0.5,y+0.000,z+0", affine=True) == SymOp.parse("x+1/2,y,z", affine=True)
    assert SymOp.parse("x+0,-y-0/1") == SymOp.parse("x,-y")
    assert str(symcrys.Coordinates.parse("x+0,0.000-y")) == "x,-y"
    assert str(SymbolicIndices("h+0,k-0,l", dimension=3)) == "h,k,l"
    assert str(CoordinateChange.parse("a,b;0.000,-0")) == "a,b;0,0"
    with pytest.raises(symcrys.ParseError, match="0y has a coefficient that is zero"):
        SymOp.parse("x+0y,y")


def test_the_decimals_of_an_operation_that_are_refused() -> None:
    one = [[1, 0], [0, 1]]
    for value in (0.337, 0.1, 0.33, 0.666):
        with pytest.raises(symcrys.NotWrittenTranslationError) as raised:
            SymOp.read(one, [0.5, value])
        error = raised.value
        assert (error.operation, error.component, error.value) == ("SymOp.read", 1, value)
        assert "no multiple of 1/24" in str(error) and "pass any other translation" in str(error)
        assert str(pickle.loads(pickle.dumps(error))) == str(error)
        with pytest.raises(symcrys.ParseError, match=f"{value} is no multiple of 1/24"):
            SymOp.parse(f"x,y+{value}", affine=True)
    with pytest.raises(symcrys.NotFiniteError, match="SymOp.read"):
        SymOp.read(one, [0.0, float("nan")])
    with pytest.raises(symcrys.OverflowError, match="SymOp.read"):
        SymOp.read(one, [0.0, 1e19])
    with pytest.raises(symcrys.NotUnimodularError, match="SymOp.read"):
        SymOp.read([[2]], [0.5])
    with pytest.raises(ValueError, match="translation"):
        SymOp.read(one, [0.5])
    with pytest.raises(TypeError, match="SymOp.read: entry 0 of translation must be a float or an int"):
        SymOp.read(one, [Fraction(1, 2), 0])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="SymOp.read: .*linear must be an int"):
        SymOp.read([[1.0]], [0.5])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="SymOp.read: time_reversal must be a bool, not int"):
        SymOp.read(one, [0.5, 0], time_reversal=1)  # type: ignore[call-overload]
    # An integer that no float holds is never rounded, here and in every input in floating point.
    assert SymOp.read([[1]], [2**60]) == SymOp([[1]], [2**60])
    for call in (
        lambda: SymOp.read(one, [2**53 + 1, 0]),
        lambda: CoordinateChange.read(one, [2**53 + 1, 0]),
        lambda: SymOp(one).point([2**53 + 1, 0.5]),
    ):
        with pytest.raises(symcrys.OverflowError, match="an integer beyond 2\\*\\*53 that no float"):
            call()
    # A third in single precision, which the message says how to round: as a double, since an
    # array of single precision rounded stays one.
    single: typing.Any = np.array([1 / 3, 0], dtype=np.float32)
    for w in (single, np.round(single, 6)):
        with pytest.raises(symcrys.NotWrittenTranslationError, match="as a double rounded to six"):
            SymOp.read(one, w)
    assert str(SymOp.read(one, np.round(single.astype(np.float64), 6))) == "x+1/3,y"
    # The constructor takes exact numbers only.
    with pytest.raises(TypeError, match="translation must be an int or a Fraction, not float"):
        SymOp(one, [0.5, 0.0])  # type: ignore[list-item]
    assert (symcrys.tolerances.WRITTEN_TRANSLATION_DENOMINATOR,
            symcrys.tolerances.WRITTEN_TRANSLATION_PLACES) == (24, 3)


def test_numpy_s_bool_is_a_flag_and_no_number() -> None:
    linear = [[-1, 0], [0, 1]]
    yes: typing.Any = np.bool_(True)
    assert SymOp(linear, time_reversal=yes) == SymOp(linear, time_reversal=True)
    assert SymOp.identity(2, affine=yes) == SymOp.identity(2, affine=True)
    assert SymOp.parse("x,-1", magnetic=yes).time_reversal() is True
    with pytest.raises(TypeError, match="must be an int, not numpy.bool"):
        SymOp([[np.bool_(True)]])  # type: ignore[list-item]


def test_a_setting_is_read_in_every_family_with_settings() -> None:
    assert Setting(MagneticPointGroup, "4'/m").key() is MagneticPointGroup.FourPOverM
    assert Setting(PlaneGroup, "p2mg").key() is PlaneGroup.P2mg
    # A family without settings, and a value that is no family.
    with pytest.raises(TypeError, match="^Setting: family must be the class of a family with "
                                        "settings \\(CrystalClass, MagneticPointGroup, "):
        Setting(int, "1")  # type: ignore[type-var]


def test_the_refusals_of_an_operation() -> None:
    with pytest.raises(symcrys.NotUnimodularError):
        SymOp([[2]])
    with pytest.raises(ValueError, match="pass a square matrix"):
        SymOp([[1, 0], [0]])
    with pytest.raises(ValueError, match="symcrys takes the dimensions 1, 2 and 3"):
        SymOp.identity(4)
    with pytest.raises(TypeError, match="time_reversal must be a bool, not int"):
        SymOp([[1]], time_reversal=1)  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="affine must be a bool, not int"):
        SymOp.parse("x", affine=1)  # type: ignore[call-overload]
    with pytest.raises(symcrys.OverflowError):
        SymOp([[2**63]])
    with pytest.raises(TypeError, match="other is a point operation of a magnetic group"):
        SymOp([[1]]).compose(SymOp([[1]], time_reversal=False))  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="other is of dimension 2"):
        SymOp([[1]]).compose(SymOp([[1, 0], [0, 1]]))
    with pytest.raises(TypeError, match="hkl must be an Hkl, not symcrys.Uvw"):
        SymOp([[1]]).face(Uvw(1))  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="uvw is of dimension 3"):
        SymOp([[1]]).direction(Uvw(1, 0, 0))
    with pytest.raises(symcrys.NotChangeOfBasisError):
        SymOp.parse("-x,y").transformed(CoordinateChange([[1, 0], [0, 1]], [Fraction(1, 2), 0]))
    with pytest.raises(symcrys.InvalidInputError, match="SymOp.transformed: in the new basis"):
        SymOp.parse("y,x").transformed(CoordinateChange.from_linear([[2, 0], [0, 1]]))
    with pytest.raises(ValueError, match="change is of dimension 3"):
        SymOp.parse("y,x").transformed(CoordinateChange.identity(3))
    with pytest.raises(symcrys.OverflowError):
        SymOp([[-1]]).point([-(2**63)])


def test_a_text_of_another_kind_is_refused_with_the_options_the_crate_reads_it_with() -> None:
    with pytest.raises(symcrys.ParseError) as raised:
        SymOp.parse("x,y,z+1/2")
    assert str(raised.value).endswith(
        "; symcrys reads it as an affine operation without time reversal: pass affine=True"
    )
    with pytest.raises(symcrys.ParseError) as raised:
        SymOp.parse("x,-y,-1")
    assert str(raised.value).endswith(
        "; symcrys reads it as a point operation of a magnetic group: pass magnetic=True"
    )
    with pytest.raises(symcrys.ParseError) as raised:
        SymOp.parse("x,y", magnetic=True)
    assert str(raised.value).endswith(
        "; symcrys reads it as a point operation without time reversal: pass magnetic=False"
    )
    with pytest.raises(symcrys.ParseError) as raised:
        SymOp.parse("x,y,q")
    assert "; symcrys reads it" not in str(raised.value)


# Indices.


def test_the_indices_are_made_of_their_numbers_or_their_text() -> None:
    assert Uvw("[1-10]", dimension=3) == Uvw(1, -1, 0) and str(Uvw(1, -1, 0)) == "[1-10]"
    assert Hkl("(12)", dimension=2) == Hkl(1, 2) and Hkl("(12)", dimension=1) == Hkl(12)
    assert list(Hkl(1, -1).indices) == [1, -1] and not Hkl(1).indices.flags.writeable
    assert Uvw(0, 0, 1) < Uvw(0, 1, 0) <= Uvw(0, 1, 0) and Hkl(1, 0) > Hkl(0, 1)
    assert Uvw(1, 2) != Uvw(1, 2, 0) and Uvw(1, 2) != Hkl(1, 2)
    assert len({Uvw(1, 2), Uvw(1, 2), Hkl(1, 2)}) == 2
    for value in (Uvw(1, 2), Hkl(3)):
        assert pickle.loads(pickle.dumps(value)) == value
        assert eval(repr(value), {"Uvw": Uvw, "Hkl": Hkl}) == value


def test_the_refusals_of_the_indices() -> None:
    with pytest.raises(ValueError, match="0 indices given"):
        Uvw()
    with pytest.raises(ValueError, match="4 indices given"):
        Hkl(1, 2, 3, 4)
    with pytest.raises(TypeError, match="pass dimension=1, 2 or 3"):
        Uvw("[1]")  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="the dimension is given with a text only"):
        Uvw(1, dimension=1)  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="index 0 must be an int, not float"):
        Uvw(1.0)  # type: ignore[call-overload]
    with pytest.raises(symcrys.OverflowError):
        Hkl(2**63)
    with pytest.raises(ValueError, match="different dimensions, which have no order"):
        assert Uvw(1, 0) < Uvw(1, 0, 0)
    with pytest.raises(symcrys.ParseError) as raised:
        Hkl("(12)", dimension=3)
    assert str(raised.value).endswith(
        "; symcrys reads it in the dimension 1 or 2: pass one of them as the dimension"
    )
    # Digits side by side with a leading zero are indices of one digit each: no single index of
    # a line, which the crate writes without it.
    for refused, read in (
        (lambda: Uvw("[001]", dimension=2), "in the dimension 3: pass 3 as the dimension"),
        (lambda: Hkl("(010)", dimension=1), "in the dimension 3: pass 3 as the dimension"),
        (
            lambda: OperationDescription("m_001", dimension=2),
            "in the dimension 3: pass 3 as the dimension",
        ),
        (
            lambda: Uvw("[100]", dimension=2),
            "in the dimension 1 or 3: pass one of them as the dimension",
        ),
    ):
        with pytest.raises(symcrys.ParseError) as raised:
            refused()
        assert str(raised.value).endswith(f"; symcrys reads it {read}")
    assert Uvw("[100]", dimension=1) == Uvw(100) and Uvw("[001]", dimension=3) == Uvw(0, 0, 1)
    # An index 0 with a sign is read in no dimension, so that no dimension is named.
    for text in ("[-0]", "[1-0]"):
        with pytest.raises(symcrys.ParseError) as raised:
            Uvw(text, dimension=2)
        assert str(raised.value).endswith("; an index 0 has no sign: write 0")


def test_the_symbolic_indices_of_the_printed_forms_read_and_substitute() -> None:
    head = ["Short", "Axes", "Page", "Letter", "Form", "Name", "Miller indices", "Condition"]
    for row in table(FACE_FORMS, head):
        printed = row[6]
        symbolic = SymbolicIndices(printed, dimension=3)
        assert str(symbolic) == printed
        assert symbolic.has_i() == (len(printed.split(",")) == 4)
        face = symbolic.substitute(Hkl(*indices("h,k,l", 3)))
        assert face == Hkl(*indices(printed, 3))
        assert [i.value(Hkl(*indices("h,k,l", 3))) for i in symbolic.indices()] == list(
            face.indices
        )
        if symbolic.has_i():
            # The fourth index of hexagonal axes, i = −(h + k) (the head of the transcription).
            i = symbolic.i()
            assert i is not None
            assert i.value(Hkl(*indices("h,k,l", 3))) == -(face.indices[0] + face.indices[1])
        assert pickle.loads(pickle.dumps(symbolic)) == symbolic
        assert hash(symbolic) == hash(SymbolicIndices(str(symbolic), dimension=3))
    index = SymbolicIndex([-1, 2, 0], 0)
    assert str(index) == "2k-h" and SymbolicIndex("2k-h", dimension=3) == index
    assert list(index.coefficients()) == [-1, 2, 0] and index.constant() == 0
    assert str(SymbolicIndex.default(2)) == "0" and SymbolicIndex.default(2).constant() == 0
    assert pickle.loads(pickle.dumps(index)) == index
    assert eval(repr(index), {"SymbolicIndex": SymbolicIndex}) == index


def test_the_refusals_of_the_symbolic_indices() -> None:
    with pytest.raises(TypeError, match="pass both"):
        SymbolicIndex([1, 0, 0])  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="a text holds the constant"):
        SymbolicIndex("h", 2)  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="values is of dimension 2"):
        SymbolicIndex([1, 0, 0], 0).value(Hkl(1, 0))
    with pytest.raises(ValueError, match="^SymbolicIndices.substitute: values is of dimension 2, "
                                         "where the face is of dimension 3$"):
        SymbolicIndices("h,0,l", dimension=3).substitute(Hkl(1, 0))
    with pytest.raises(symcrys.OverflowError):
        SymbolicIndex([2, 0, 0], 0).value(Hkl(2**62, 0, 0))
    with pytest.raises(symcrys.ParseError) as raised:
        SymbolicIndices("h,k", dimension=3)
    assert str(raised.value).endswith(
        "; symcrys reads it in the dimension 2: pass 2 as the dimension"
    )
    with pytest.raises(TypeError):
        SymbolicIndices("h,k,l")  # type: ignore[call-arg]
    with pytest.raises(symcrys.InvalidInputError, match="^SymbolicIndices: the third index, i of "):
        SymbolicIndices("h,k,l,0", dimension=3)


# Descriptions and their elements.


def test_a_description_has_the_fields_of_its_seitz_symbol() -> None:
    d = OperationDescription("-4-'_001", dimension=3)
    assert (d.kind, d.n, d.axis, d.sense, d.has_time_reversal) == (
        OperationKind.Rotoinversion, 4, Uvw(0, 0, 1), Sense.Minus, True
    )
    assert OperationDescription("m_10", dimension=2).axis == Uvw(1, 0)
    assert OperationDescription("1", dimension=1).axis is None
    assert pickle.loads(pickle.dumps(d)) == d and hash(d) == hash(copy.copy(d))
    with pytest.raises(symcrys.ParseError) as raised:
        OperationDescription("m_10", dimension=3)
    assert str(raised.value).endswith(
        "; symcrys reads it in the dimension 2: pass 2 as the dimension"
    )
    with pytest.raises(ValueError, match="where symcrys takes the dimensions"):
        OperationDescription("1", dimension=4)


def test_values_that_give_no_face_are_refused() -> None:
    with pytest.raises(symcrys.InvalidInputError, match="^SymbolicIndices.substitute: "):
        SymbolicIndices("h,k,l", dimension=3).substitute(Hkl(0, 0, 0))


def test_the_elements_of_a_direction_of_the_plane_have_no_rotation_of_space() -> None:
    elements = PlanePointGroup.FourMm.standard_setting().symbol_positions()[0].directions[0]
    assert isinstance(elements, DirectionElements) and elements.has_mirror()
    with pytest.raises(ValueError, match="^DirectionElements.rotation: a question of the elements "
                                         "of space, of dimension 3, where this one is of dimension "
                                         "2$"):
        elements.rotation()
    with pytest.raises(ValueError, match="a question of the elements of space"):
        elements.rotoinversion()
    again = PlanePointGroup.FourMm.standard_setting().symbol_positions()[0].directions[0]
    assert elements == again and len({elements, again}) == 1


# Settings and the keys of the families.


def test_a_setting_is_a_value_of_its_family_and_its_text() -> None:
    s = CrystalClass.Bar3M.setting_with(axes=AxialSystem.Rhombohedral)
    assert repr(s) == f"Setting(CrystalClass, {str(s)!r})"
    assert pickle.loads(pickle.dumps(s)) == s and hash(s) == hash(copy.copy(s))
    assert s != CrystalClass.Bar3M.standard_setting()
    assert Setting(PlanePointGroup, "m") != Setting(LinePointGroup, "m")
    assert Setting(LinePointGroup, "-1").key() is LinePointGroup.M


def test_the_refusals_of_a_setting_and_of_a_key() -> None:
    with pytest.raises(symcrys.ParseError) as raised:
        Setting(PlanePointGroup, "-3m")
    assert str(raised.value).endswith(
        "; symcrys reads it in the family CrystalClass or MagneticPointGroup: pass one of them "
        "as the family"
    )
    with pytest.raises(TypeError, match="a value of symcrys.crystal_classes.CrystalClass"):
        Setting(CrystalClass.Mmm, "mmm")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="BlackWhitePointGroup has no settings"):
        Setting(BlackWhitePointGroup, "2'")  # type: ignore[type-var]
    with pytest.raises(TypeError, match="not the class int"):
        Setting(int, "1")  # type: ignore[type-var]
    with pytest.raises(TypeError, match="text must be a str, not int"):
        Setting(PlaneGroup, 5)  # type: ignore[arg-type]
    with pytest.raises(symcrys.UnknownSettingError) as unknown:
        CrystalClass.Mmm.setting(2)
    assert (unknown.value.number, unknown.value.count) == (2, 1)
    with pytest.raises(ValueError, match="below every count and index"):
        CrystalClass.Mmm.setting(-1)
    with pytest.raises(symcrys.InvalidInputError, match="CrystalClass.setting_with"):
        CrystalClass.Mmm.setting_with(axes=AxialSystem.Rhombohedral)
    with pytest.raises(symcrys.ParseError):
        CrystalClass.Mmm.setting_with(symbol="4mm")
    with pytest.raises(TypeError, match="axes must be a member of AxialSystem, not str"):
        CrystalClass.Bar3M.setting_with(axes="rhombohedral")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="unique_axis must be a member of UniqueAxis"):
        CrystalClass.Two.setting_with(unique_axis="c")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="symbol must be a str"):
        PlanePointGroup.M.setting_with(symbol=1)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="unexpected keyword argument 'axes'"):
        PlanePointGroup.M.setting_with(axes=AxialSystem.Hexagonal)  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="property must be a member of TensorProperty"):
        CrystalClass.Mmm.allows_property("pyroelectric")  # type: ignore[arg-type]


def test_a_question_for_another_family_is_refused() -> None:
    for question in (
        Setting(PlanePointGroup, "4mm").axes,  # type: ignore[misc]
        Setting(LinePointGroup, "m").unique_axis,  # type: ignore[misc]
    ):
        with pytest.raises(TypeError, match="symcrys answers it for the settings of "
                                             "CrystalClass and MagneticPointGroup, not of"):
            question()
    s = CrystalClass.Mmm.standard_setting()
    with pytest.raises(TypeError, match="x must be a Uvw, an Hkl or a point, a sequence or an "
                                         "array, not str"):
        s.site_symmetry("001")  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="x is of dimension 2, where the setting is of dimen"):
        s.orbit(Uvw(1, 0))
    with pytest.raises(symcrys.ZeroVectorError):
        s.site_symmetry(Uvw(0, 0, 0))
    with pytest.raises(symcrys.OverflowError):
        s.orbit(Hkl(-(2**63), 0, 0))


def test_the_vocabulary_reads_and_writes_the_crate_s_texts() -> None:
    assert CrystalFormType("rhomb dodecahedron") is CrystalFormType.RhombDodecahedron
    assert str(CrystalFormType.RhombDodecahedron) == "rhomb-dodecahedron"
    assert str(CrystalFormType.TetragonalPrism) == "tetragonal prism"
    assert CrystalFormType("tetragonal-prism") is CrystalFormType.TetragonalPrism
    assert UniqueAxis.default() is UniqueAxis.B and UniqueAxis("c").letter() == "c"
    assert str(AxialSystem.Hexagonal) == "hexagonal axes"
    assert AxialSystem(" Rhombohedral  Axes ") is AxialSystem.Rhombohedral
    with pytest.raises(
        symcrys.ParseError,
        match='^AxialSystem: "rhombohedral" is not an axial system: hexagonal axes or rhombohedral '
        "axes$",
    ):
        AxialSystem("rhombohedral")
    assert Eigensymmetry.parse("-62m") == Eigensymmetry.Class(CrystalClass.Bar6M2)
    # The systems and families by the names print gives (ITA 2016 Tables 2.1.1.1, 1.3.4.1, 1.4.1.1
    # and 1.3.3.1): the first in lower case, read in any case, and the second where print gives one.
    assert str(CrystalSystem.Trigonal) == "trigonal" and str(LatticeSystem.Triclinic) == "triclinic"
    assert CrystalFamily(" Anorthic ") is CrystalFamily.Triclinic
    assert LatticeSystem("anorthic") is LatticeSystem.Triclinic
    assert CrystalSystem("Anorthic") is CrystalSystem.Triclinic
    assert PlaneCrystalFamily("Monoclinic") is PlaneCrystalFamily.Oblique
    assert PlaneLatticeSystem("SQUARE") is PlaneLatticeSystem.Square
    with pytest.raises(
        symcrys.ParseError,
        match='^CrystalSystem: "rhombohedral" is not a crystal system: triclinic, monoclinic, '
        "orthorhombic, tetragonal, trigonal, hexagonal or cubic$",
    ):
        CrystalSystem("rhombohedral")
    with pytest.raises(
        symcrys.ParseError,
        match='^PlaneCrystalSystem: "monoclinic" is not a crystal system of the plane: oblique, '
        "rectangular, square or hexagonal$",
    ):
        PlaneCrystalSystem("monoclinic")
    with pytest.raises(symcrys.ParseError, match="^PlaneLatticeSystem: "):
        PlaneLatticeSystem("tetragonal")
    # The kinds of operations and of elements by the names of ITA 2016 § 1.2.1 and Tables 1.2.3.1
    # and 2.1.2.1, and the senses of rotation of § 1.2.1.
    assert str(AffineOperationKind.GlideReflection) == "glide reflection"
    assert AffineOperationKind(" SCREW  rotation ") is AffineOperationKind.ScrewRotation
    assert OperationKind("Rotoinversion") is OperationKind.Rotoinversion
    assert str(SymmetryElementKind.Centre) == "inversion centre"
    assert SymmetryElementKind("Mirror Line") is SymmetryElementKind.Mirror
    assert SymmetryElementKind("centre of symmetry") is SymmetryElementKind.Centre
    assert AffineOperationKind("identity operation") is AffineOperationKind.Identity
    assert OperationKind("Reflection through a plane") is OperationKind.Reflection
    assert str(Sense.Plus) == "positive" and Sense(" NEGATIVE ") is Sense.Minus
    # The cells of ITA 2016 Table 1.5.1.1 by their symbols in ASCII, read with the subscripts.
    assert str(HexagonalCell.Conventional) == "conventional" and str(HexagonalCell.H2) == "H2"
    assert HexagonalCell("H₂") is HexagonalCell.H2
    assert BodyCentredTetragonalCell("f1") is BodyCentredTetragonalCell.F1
    with pytest.raises(symcrys.ParseError, match='^TripleHexagonalCell: "R4" is not a triple '):
        TripleHexagonalCell("R4")
    with pytest.raises(
        symcrys.ParseError,
        match='^AffineOperationKind: "screw_rotation" is not a kind of operation: identity, '
        "translation, rotation, screw rotation, inversion, rotoinversion, reflection or glide "
        "reflection$",
    ):
        AffineOperationKind("screw_rotation")
    assert AffineOperationKind("screw-rotation") is AffineOperationKind.ScrewRotation
    assert hash(Eigensymmetry.Cone()) == hash(Eigensymmetry.Cone())
    assert pickle.loads(pickle.dumps(Eigensymmetry.Cylinder())) == Eigensymmetry.Cylinder()
    with pytest.raises(symcrys.ParseError):
        CrystalFormType("rhombic dodecahedron")
    with pytest.raises(symcrys.ParseError):
        Eigensymmetry.parse("5")
    with pytest.raises(TypeError, match="Eigensymmetry is made as one of its variants"):
        Eigensymmetry()
    # A variant reads its fields as the crate reads them when it is made.
    with pytest.raises(TypeError, match="crystal_class must be a member of CrystalClass"):
        Eigensymmetry.Class("4/mmm")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        symcrys.GroupDefect.Duplicate("0", 2)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        UniqueAxis(3)


def test_the_results_are_values() -> None:
    s = CrystalClass.FourMm.standard_setting()
    site = s.site_symmetry(Hkl(1, 1, 0))
    assert site == s.site_symmetry(Hkl(1, 1, 0)) and site != s.site_symmetry(Hkl(1, 0, 0))
    assert site.point_group() == s.site_symmetry(Hkl(1, 1, 0)).point_group()
    orbit = s.orbit(Uvw(1, 0, 0))
    assert orbit == s.orbit(Uvw(1, 0, 0)) and orbit[0] != orbit[1]
    forms = s.crystal_forms()
    assert forms == s.crystal_forms() and forms[0] != forms[1]
    positions = s.symbol_positions()
    assert positions == s.symbol_positions()
    elements = positions[0].directions[0]
    for value in (site, orbit[0], forms[0], positions[0], site.point_group(), elements):
        assert type(value).__name__ in repr(value)
        # Immutable: a copy is the value itself; no constructor makes a result of the crate again,
        # so that it is not pickled.
        assert copy.copy(value) is value and copy.deepcopy(value) is value
        with pytest.raises(TypeError):
            pickle.dumps(value)
    for value in (site, orbit[0], forms[0], positions[0], site.point_group()):
        with pytest.raises(TypeError):
            hash(value)
    # A value with a constructor of the crate is copied and pickled as it is made again.
    for made in (Uvw(1, 0), OperationDescription("2_001", dimension=3), s):
        assert copy.deepcopy(made) == made and pickle.loads(pickle.dumps(made)) == made
    for translation in site.translations:
        assert not translation.flags.writeable and translation.dtype == np.int64


def test_numbers_beyond_those_the_crate_holds_are_refused() -> None:
    shear = SymOp([[1, 1], [0, 1]])
    with pytest.raises(symcrys.NotFiniteError, match="SymOp.point"):
        SymOp([[1]]).point([float("nan")])
    with pytest.raises(symcrys.OutOfRangeError, match="SymOp.point"):
        shear.point([1.7e308, 1.7e308])
    # The subnormal numbers are numbers of floating point.
    assert list(shear.point([5e-324, 0.0])) == [5e-324, 0.0]
    with pytest.raises(symcrys.OverflowError, match="SymOp.point: the denominator of entry 0 of x"):
        SymOp([[1]]).point([Fraction(1, 2**63)])
    large = SymOp([[1, 1], [0, 1]], [Fraction(2**62), Fraction(2**62)])
    with pytest.raises(symcrys.OverflowError, match="SymOp.compose"):
        large.compose(large)
    with pytest.raises(symcrys.OverflowError, match="SymbolicIndex.value"):
        SymbolicIndex([2, 0, 0], 0).value(Hkl(2**62, 0, 0))


def test_the_enumerations_read_and_order_their_members_as_the_crate() -> None:
    # Every class with a text form reads back each member from the text it writes, and every class
    # with an order orders its members as they are defined, the order of the crate (`members.txt`).
    from symcrys._enumerations import _Ordered, _Read

    modules = [symcrys, symcrys.crystal_classes, symcrys.plane_point_groups,
               symcrys.line_point_groups, symcrys.lattices]
    classes = {
        value
        for module in modules
        for value in vars(module).values()
        if isinstance(value, type)
        and issubclass(value, (_Read, _Ordered))
        and not value.__name__.startswith("_")
    }
    assert len(classes) == 34
    for cls in classes:
        members = list(cls)
        if issubclass(cls, _Read):
            assert all(cls(str(m)) is m for m in members), cls
            with pytest.raises(symcrys.ParseError):
                cls("no member")
        if issubclass(cls, _Ordered):
            assert sorted(reversed(members)) == members, cls  # type: ignore[type-var]


def test_the_polar_axes_and_nonpolar_directions_are_those_of_the_orbits() -> None:
    """A direction is in a set exactly where its orbit holds its opposite; the axes are polar."""
    small = [Uvw(u, v, w) for u in range(-2, 3) for v in range(-2, 3) for w in range(-2, 3)]
    for name in ("1", "m", "2", "-4", "32", "3m", "622", "23", "432", "m-3m"):
        for setting in CrystalClass(name).settings():
            sets = [one for equivalent in setting.nonpolar_directions() for one in equivalent]
            for direction in small[: len(small) // 2]:
                opposite = Uvw(*(-int(x) for x in direction.indices))
                reversed_ = any(e.image == opposite for e in setting.orbit(direction))
                assert any(one.contains(direction) for one in sets) == reversed_
            for axis in setting.polar_axes():
                assert not any(one.contains(axis) for one in sets)
    plane = PlanePointGroup("3m").standard_setting()
    assert plane.polar_axes() == []
    assert [[str(d) for d in same] for same in plane.nonpolar_directions()] == [
        ["[10]", "[01]", "[-1-1]"]
    ]
    magnetic = MagneticPointGroup("32'").standard_setting()
    assert magnetic.polar_axes() == CrystalClass("32").standard_setting().polar_axes()


def test_directions_in_letters_are_values_with_a_text() -> None:
    """What a text reads as, the questions of the directions, and their refusals."""
    plane = SymbolicDirection("[u2uw]", dimension=3)
    assert str(plane) == "[u,2u,w]" and plane.single() is None
    assert repr(plane) == "SymbolicDirection('[u,2u,w]', dimension=3)"
    assert plane == SymbolicDirection("[u,2u,w]", dimension=3)
    assert plane != SymbolicDirection("[u,v]", dimension=2)
    assert hash(plane) == hash(SymbolicDirection("[u, 2u, w]", dimension=3))
    assert pickle.loads(pickle.dumps(plane)) == plane and copy.copy(plane) == plane
    np.testing.assert_array_equal(plane.coefficients(), [[1, 0, 0], [2, 0, 0], [0, 0, 1]])
    assert plane.substitute(Uvw(1, 5, 3)) == Uvw(1, 2, 3)
    single = SymbolicDirection("[-1-10]", dimension=3)
    assert single.single() == Uvw(-1, -1, 0) and single.contains(Uvw(2, 2, 0))
    with pytest.raises(symcrys.ParseError, match="^SymbolicDirection: "):
        SymbolicDirection("[1,v,w]", dimension=3)
    for text in ("[1 u v w]", "[u 2 v w]", "[1uv]"):
        with pytest.raises(symcrys.ParseError, match="^SymbolicDirection: "):
            SymbolicDirection(text, dimension=3)
    with pytest.raises(symcrys.ZeroVectorError, match="^SymbolicDirection.contains: "):
        plane.contains(Uvw(0, 0, 0))
    with pytest.raises(symcrys.InvalidInputError, match="^SymbolicDirection.substitute: "):
        plane.substitute(Uvw(0, 1, 0))
    with pytest.raises(ValueError, match="^SymbolicDirection.contains: direction is of dimension 2"):
        plane.contains(Uvw(1, 0))
    with pytest.raises(TypeError):
        plane.contains((1, 2, 3))  # type: ignore[arg-type]
