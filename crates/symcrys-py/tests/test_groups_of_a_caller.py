"""The groups of a caller and their identification (`crates/MAPPING.md`, "Groups of a caller and
their identification"): Cartesian operations and groups, the Cartesian operations, generators and
groups of the settings, groups with translations and the maps onto their point groups, and the
groups they are identified as, with the results and the refusals of the boundary and of the crate,
each with its class. The expected values are read from the transcriptions of print in
`references/` (`printed.py`), which the crate's tests hold to print, or derived from them: ITA 2016
Tables 1.4.2.1, 1.5.1.1, 3.2.2.1, 3.2.3.1 and 3.2.3.2, ITA 2006 Part 7, ITA 2016 Chapter 2.2 and
Litvin's Table 3-1D; the Cartesian frame of a setting is that of `docs/process/conventions.md`,
"Cartesian frame", R = B·W·B⁻¹ with b at 120° from a for hexagonal axes.
"""

from __future__ import annotations

import copy
import math
import pickle
import re
from fractions import Fraction
from typing import Any

import numpy as np
import pytest

import symcrys
from printed import (
    FRIEZE_GROUPS,
    PLANE_GROUPS,
    Group,
    groups,
    indices,
    line_groups,
    table,
    text,
    value,
)
from symcrys import (
    AffineGroup,
    AffineIdentified,
    AffineOperationKind,
    CartesianGroup,
    CartesianIdentified,
    CartesianOp,
    CartesianOperationDescription,
    CoordinateChange,
    Hkl,
    Identified,
    OperationKind,
    OrbitEntry,
    PointGroupMap,
    Sense,
    Setting,
    SiteSymmetry,
    SymOp,
    Uvw,
)
from symcrys.crystal_classes import CrystalClass
from symcrys.frieze_groups import FriezeGroup
from symcrys.lattices import AxialSystem, UniqueAxis
from symcrys.line_groups import LineGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.magnetic_point_groups import MagneticPointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlanePointGroup

HEADLINES = "itc/vol-a-table-3.2.3.2-headlines.md"
GENERAL_POSITIONS = "itc/vol-a-table-3.2.3.2-general-positions.md"
WYCKOFF_POSITIONS = "itc/vol-a-table-3.2.3.2-wyckoff-positions.md"
PROPERTIES = "itc/vol-a-table-3.2.2.1.md"
PLANE_POINT_GROUPS = "itc/vol-a-table-3.2.3.1.md"
OPERATIONS_2006 = "itc/vol-a-2006-symmetry-operations.md"
SEITZ = "itc/vol-a-2016-tables-1.4.2-seitz.md"
TRANSFORMATIONS = "itc/vol-a-2016-table-1.5.1.1.md"

POSITIONS_HEAD = [
    "Short", "Axes", "Page", "Multiplicity", "Letter", "Site symmetry", "Coordinates",
    "Miller indices",
]


def setting(short: str, axes: str) -> Setting[CrystalClass]:
    """The setting of an entry of ITA 2016 Table 3.2.3.2, by its short symbol and its axes."""
    key = CrystalClass(short)
    if "rhombohedral" in axes:
        return key.setting_with(axes=AxialSystem.Rhombohedral)
    if axes.startswith("unique axis"):
        return key.setting_with(unique_axis=UniqueAxis(axes[-1]))
    return Setting(CrystalClass, short)


def linear_part(triplet: str) -> list[list[int]]:
    """The matrix W of a printed coordinate triplet (``-y,x-y,z``, ``x,-y``): row i holds the
    signed coefficients of the coordinates that component i names."""
    rows = []
    components = triplet.split(",")
    for component in components:
        row = [0] * len(components)
        for sign, letter in re.findall(r"([+-]?)([xyz])", component):
            row["xyz".index(letter)] += -1 if sign == "-" else 1
        rows.append(row)
    return rows


def hexagonal(short: str) -> bool:
    """Whether the class of a short symbol is trigonal or hexagonal, of hexagonal axes where they
    are not rhombohedral."""
    return short.lstrip("-")[0] in "36"


def frame(n: int, hexagonal: bool) -> np.ndarray[Any, Any]:
    """The basis B of a setting in the Cartesian frame (`docs/process/conventions.md`, "Cartesian
    frame"): the identity, but for hexagonal axes b at 120° from a, of length 1."""
    b = np.identity(n)
    if hexagonal:
        b[0, 1], b[1, 1] = -0.5, math.sqrt(3) / 2
    return b


def cartesian(w: list[list[int]], hexagonal: bool) -> np.ndarray[Any, Any]:
    """The Cartesian matrix R = B·W·B⁻¹ of a matrix W in the frame of its setting."""
    b = frame(len(w), hexagonal)
    r: np.ndarray[Any, Any] = b @ np.array(w, dtype=float) @ np.linalg.inv(b)
    return r


def properties() -> dict[CrystalClass, tuple[bool, bool, bool]]:
    """Whether each crystal class is centrosymmetric, polar and enantiomorphic, as ITA 2016 Table
    3.2.2.1 lists the 21 classes without a centre: polar where it allows pyroelectricity."""
    head = [
        "System", "Laue class", "Group", "Rank-1 (pyroelectricity)", "Rank-3 (piezo/SHG)",
        "Enantiomorphism", "Axial rank-2 (optical activity)",
    ]
    found = {key: (True, False, False) for key in CrystalClass}
    for system, _, group, pyro, _, enantiomorphic, _ in table(PROPERTIES, head):
        if system not in ("Icosahedral", "Spherical"):
            found[CrystalClass(group)] = (False, pyro.startswith("+"), enantiomorphic == "+")
    return found


def described(group: CartesianGroup[Any]) -> tuple[bool, bool, bool]:
    """Whether a Cartesian group is centrosymmetric, polar and enantiomorphic."""
    return group.is_centrosymmetric(), group.is_polar(), group.is_enantiomorphic()


def rounded(s: Setting[Any]) -> list[CartesianOp[None]]:
    """The Cartesian operations of a setting, each entry written to six decimals, as a caller gives
    them."""
    return [CartesianOp(np.round(op.matrix(), 6)) for op in s.cartesian_operations()]


def listed(array: Any) -> Any:
    """The entries of an array as nested lists of Python's numbers."""
    return array.tolist()


def is_rotation(r: np.ndarray[Any, Any]) -> bool:
    """Whether a matrix is a rotation: R·Rᵀ = 1 and det R = 1."""
    n = len(r)
    return bool(np.allclose(r @ r.T, np.identity(n), atol=1e-12)) and abs(
        np.linalg.det(r) - 1
    ) < 1e-12


# The Cartesian operations, generators and groups of the settings.


def test_the_cartesian_operations_of_a_setting_are_its_printed_general_position() -> None:
    rows = table(GENERAL_POSITIONS, ["Short", "Axes", "Page", "Multiplicity", "General position"])
    entries = 0
    for short, axes, _, multiplicity, triplets in rows:
        if "rhombohedral" in axes:
            continue  # the obverse axes share the Cartesian operations of the hexagonal ones
        s = setting(short, axes)
        expected = [cartesian(linear_part(t), hexagonal(short)) for t in triplets.split()]
        found = s.cartesian_operations()
        assert len(found) == int(multiplicity), short
        for op, r in zip(found, expected):
            assert isinstance(op, CartesianOp) and op.time_reversal() is None
            assert np.allclose(op.matrix(), r, atol=1e-15), (short, axes)
        entries += 1
    assert entries == 40
    # The plane point groups, the hexagonal ones with b at 120° from a.
    rows = table(
        PLANE_POINT_GROUPS, ["Group", "Page", "Multiplicity", "Letter", "Site symmetry", "Coordinates"]
    )
    for group, _, _, _, site, coordinates in rows:
        if site != "1":
            continue
        expected = [cartesian(linear_part(t), group[0] in "36") for t in coordinates.split("; ")]
        found = Setting(PlanePointGroup, group).cartesian_operations()
        assert len(found) == len(expected)
        assert all(np.allclose(op.matrix(), r, atol=1e-15) for op, r in zip(found, expected))
    # The line: 1 and m, x and -x (ITA 2016 § 2.1.3.16, p. 172).
    line = LinePointGroup.M.standard_setting().cartesian_operations()
    assert [listed(op.matrix()) for op in line] == [[[1.0]], [[-1.0]]]


def test_the_cartesian_generators_are_the_printed_selected_generators() -> None:
    # ITA 2006 Part 7: "Generators selected" of the symmorphic group of each setting, numbered in
    # the order of its general position.
    entries = re.findall(
        r"^## (.+?) — No\. .*?\n(.*?)(?=^## |\Z)", text(OPERATIONS_2006), re.M | re.S
    )
    selected = {}
    for heading, body in entries:
        found = re.search(r"Generators selected \(p\. \d+\): (.+)", body)
        assert found is not None, heading
        selected[heading] = found.group(1)
    positions = {
        (short, axes): triplets.split()
        for short, axes, _, _, triplets in table(
            GENERAL_POSITIONS, ["Short", "Axes", "Page", "Multiplicity", "General position"]
        )
    }
    checked = 0
    for heading, numbers in selected.items():
        short, _, axes = heading.partition(", ")
        if "rhombohedral" in axes:
            continue
        # The 2006 headings name no axes of the trigonal classes with hexagonal axes.
        triplets = positions.get((short, axes)) or positions[(short, "hexagonal axes")]
        expected = [
            cartesian(linear_part(triplets[int(n) - 1]), hexagonal(short))
            for n in re.findall(r"\((\d+)\)", numbers)
        ]
        generators = setting(short, axes).cartesian_generators()
        assert len(generators) == len(expected), heading
        assert all(np.allclose(op.matrix(), r, atol=1e-15) for op, r in zip(generators, expected))
        # They generate the group; those of 1 are none, of which a group needs the identity.
        if generators:
            assert len(CartesianGroup(generators).exact_operations()) == len(triplets), heading
        checked += 1
    assert checked == 40
    with pytest.raises(TypeError, match="Setting.cartesian_generators: symcrys answers it"):
        PlaneGroup.P2.standard_setting().cartesian_generators()  # type: ignore[misc]


def test_the_wyckoff_position_of_a_cartesian_direction_is_that_of_its_site_symmetry() -> None:
    # Poles at 0 to 2 times the tolerance from the elements of some classes: the position has the
    # multiplicity and the number of operations that the Cartesian group finds.
    tolerance = 1e-4
    for symbol in ["m-3m", "6/mmm", "4/mmm", "mmm", "2/m", "-1", "3m", "-43m"]:
        setting = CrystalClass(symbol).standard_setting()
        group = setting.cartesian_group()
        for uvw in [(0, 0, 1), (1, 0, 0), (1, 1, 0), (1, 1, 1), (1, 2, 0), (1, 1, 2), (1, 2, 3)]:
            for factor in [0.0, 0.8, 1.3, 2.0]:
                v = setting.lattice_basis().direction(Uvw(*uvw))
                pole = v + factor * tolerance * np.array([0.123, -0.456, 0.789])
                site = group.site_symmetry(pole, tolerance=tolerance)
                position = setting.cartesian_wyckoff_position(pole, tolerance=tolerance)
                assert position.multiplicity() == site.multiplicity
                assert len(position.site_symmetry_operations()) == len(site.operations)
    magnetic = MagneticPointGroup("4/mm'm'").standard_setting()
    assert magnetic.cartesian_wyckoff_position([0, 0, 1]).site_symmetry_symbol() == "4m'm'"
    cubic = CrystalClass("m-3m").standard_setting()
    with pytest.raises(symcrys.ZeroVectorError, match=r"^Setting\.cartesian_wyckoff_position: "):
        cubic.cartesian_wyckoff_position([0, 0, 0])
    with pytest.raises(symcrys.InvalidToleranceError):
        cubic.cartesian_wyckoff_position([0, 0, 1], tolerance=1.0)
    with pytest.raises(ValueError, match=r"^Setting\.cartesian_wyckoff_position: direction "):
        cubic.cartesian_wyckoff_position([0, 1])


def test_the_cartesian_group_of_a_setting_has_the_printed_site_symmetries_of_the_faces() -> None:
    # A setting of axes other than hexagonal or rhombohedral has B = 1, so that the normal of the
    # face (hkl) is the Cartesian vector (h, k, l).
    printed = properties()
    by_entry: dict[tuple[str, str], list[list[str]]] = {}
    for row in table(WYCKOFF_POSITIONS, POSITIONS_HEAD):
        by_entry.setdefault((row[0], row[1]), []).append(row)
    checked = 0
    for (short, axes), rows in by_entry.items():
        if hexagonal(short):
            continue
        s = setting(short, axes)
        group = s.cartesian_group()
        assert isinstance(group, CartesianGroup) and group.operator_deviation() == 0.0
        assert len(group.exact_operations()) == int(rows[0][3])
        found = group.point_group()
        assert isinstance(found, CartesianIdentified) and found.key() is CrystalClass(short)
        assert found.setting() == s
        assert described(group) == printed[CrystalClass(short)], short
        for row in rows:
            multiplicity, letter, site, miller = int(row[3]), row[4], row[5], row[7]
            if not miller:
                continue  # the point in the origin has no face
            face = [float(i) for i in indices(miller, 3)]
            sites = group.site_symmetry(face)
            assert sites.multiplicity == multiplicity, (short, axes, letter)
            assert sites.is_general == (site == "1")
            assert all(isinstance(op, CartesianOp) for op in sites.group)
            assert all(listed(t) == [0, 0, 0] for t in sites.translations)
            identified = sites.point_group()
            assert identified is not None and identified.key() is CrystalClass(site.replace(".", ""))
            # The site is the unit vector of the face normal.
            assert np.allclose(sites.site, np.array(face) / np.linalg.norm(face), atol=1e-15)
            orbit = group.orbit(face)
            assert len(orbit) == multiplicity
            assert sorted(i for e in orbit for i in e.operations) == list(range(len(s.operations())))
        checked += 1
    headlines = table(HEADLINES, ["System", "Short", "Full", "Schoenflies", "Axes", "Page"])
    assert checked == len([row for row in headlines if not hexagonal(row[1])])


# The groups of a caller.


def test_the_operations_of_m3m_written_to_six_decimals_are_m3m_with_its_printed_faces() -> None:
    s = CrystalClass.MBar3M.standard_setting()
    ops = rounded(s)
    group = CartesianGroup(ops)
    rows = [r for r in table(WYCKOFF_POSITIONS, POSITIONS_HEAD) if r[0] == "m-3m"]
    order = int(rows[0][3])
    assert len(group.exact_operations()) == order
    assert group.operations() == ops
    assert group.max_deviation() < 1e-6 and group.operator_deviation() < 1e-6
    found = group.point_group()
    assert found is not None and found.key() is CrystalClass.MBar3M and found.setting() == s
    assert sorted(found.correspondence()) == list(range(order))
    # The orientation is a rotation R, and each operation made exact is R·C·Rᵀ of the Cartesian
    # operation C of the standard setting that the correspondence names.
    r = found.orientation()
    assert is_rotation(r)
    standard = s.cartesian_operations()
    for i, j in enumerate(found.correspondence()):
        turned = r @ standard[j].matrix() @ r.T
        assert np.allclose(turned, group.exact_operations()[i].matrix(), atol=1e-12)
    assert described(group) == properties()[CrystalClass.MBar3M]
    for _, _, _, multiplicity, letter, site, _, miller in rows:
        if not miller:
            continue
        face = list(indices(miller, 3))
        sites = group.site_symmetry(face)
        assert sites.multiplicity == int(multiplicity), letter
        identified = sites.point_group()
        assert identified is not None and identified.key() is CrystalClass(site.replace(".", ""))
        assert len(group.orbit(face)) == int(multiplicity)
    # The descriptions of the operations made exact are their printed Seitz symbols (ITA 2016
    # Table 1.4.2.1, in the order of the printed general position of m-3m).
    printed = seitz()
    general = table(GENERAL_POSITIONS, ["Short", "Axes", "Page", "Multiplicity", "General position"])
    [triplets] = [row[4].split() for row in general if row[0] == "m-3m"]
    assert [triplet for triplet, _, _ in printed] == triplets
    descriptions = group.describe_operations()
    assert len(descriptions) == len(printed)
    for d, (_, kind, symbol) in zip(descriptions, printed):
        assert same_description(d, kind, symbol), symbol


def test_a_group_in_another_orientation_is_identified_without_a_setting() -> None:
    # A fourfold rotation and a reflection across the line at 30° from x generate 4mm (ITA 2016
    # Table 3.2.3.1: its general position has 8 points).
    c, s = math.cos(math.pi / 3), math.sin(math.pi / 3)
    plane = CartesianGroup([CartesianOp([[0, -1], [1, 0]]), CartesianOp([[c, s], [s, -c]])])
    order = [r for r in table(
        PLANE_POINT_GROUPS, ["Group", "Page", "Multiplicity", "Letter", "Site symmetry", "Coordinates"]
    ) if r[0] == "4mm" and r[4] == "1"][0][2]
    assert len(plane.exact_operations()) == int(order)
    found = plane.point_group()
    assert found is not None and found.key() is PlanePointGroup.FourMm and found.setting() is None
    r = found.orientation()
    assert is_rotation(r)
    standard = PlanePointGroup.FourMm.standard_setting().cartesian_operations()
    for i, j in enumerate(found.correspondence()):
        turned = r @ standard[j].matrix() @ r.T
        assert np.allclose(turned, plane.operations()[i].matrix(), atol=1e-12)
    # The line: the reflection, m, in the one orientation of the line.
    line = CartesianGroup([CartesianOp([[-1]])]).point_group()
    assert line is not None and line.key() is LinePointGroup.M
    assert line.setting() == LinePointGroup.M.standard_setting()
    # 6/mmm written to six decimals: √3/2 carries an error, which the default tolerance takes.
    hexagonal = CartesianGroup(rounded(CrystalClass.SixOverMmm.standard_setting()))
    assert 0 < hexagonal.max_deviation() < 1e-6 and hexagonal.operator_deviation() > 0
    identified = hexagonal.point_group()
    assert identified is not None and identified.key() is CrystalClass.SixOverMmm
    with pytest.raises(symcrys.ToleranceBelowDeviationError):
        hexagonal.site_symmetry([0, 0, 1], tolerance=1e-9)
    # A tolerance below the deviation also refuses the group: √3/2 written to six decimals is no
    # orthogonal matrix within 10⁻⁹.
    with pytest.raises(symcrys.NotOrthogonalError):
        CartesianGroup(rounded(CrystalClass.SixOverMmm.standard_setting()), tolerance=1e-9)
    # A fivefold rotation generates a finite group that is no crystallographic point group.
    t = 2 * math.pi / 5
    five = CartesianGroup(
        [CartesianOp([[math.cos(t), -math.sin(t), 0], [math.sin(t), math.cos(t), 0], [0, 0, 1]])]
    )
    assert len(five.exact_operations()) == 5 and five.point_group() is None
    assert five.site_symmetry([0, 0, 1]).point_group() is None
    with pytest.raises(symcrys.NotCrystallographicError):
        five.describe_operations()
    # Two twofold rotations about axes at 36° generate it: those given are described.
    c, s = math.cos(t), math.sin(t)
    twofold = [
        CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]]),
        CartesianOp([[c, s, 0], [s, -c, 0], [0, 0, -1]]),
    ]
    generated = CartesianGroup(twofold)
    assert len(generated.exact_operations()) == 10 and generated.point_group() is None
    assert [d.n for d in generated.describe_operations()] == [2, 2]


def seitz() -> list[tuple[str, str, str]]:
    """The coordinate triplets, types and Seitz symbols of ITA 2016 Table 1.4.2.1, the operations
    of the cubic, tetragonal, orthorhombic, monoclinic and triclinic systems."""
    rows = table(SEITZ, ["No.", "Coordinate triplet", "Type", "Orientation", "Seitz symbol"])
    return [(triplet, kind, symbol) for _, triplet, kind, _, symbol in rows[:48]]


def printed_description(
    kind: str, symbol: str
) -> tuple[OperationKind, int, Sense | None, np.ndarray[Any, Any] | None]:
    """The kind, n, sense and Cartesian axis of an operation of Table 1.4.2.1 by its printed type
    (``-3^+``, ``m``) and Seitz symbol, in its orthonormal frame: the axis of a rotation or a
    rotoinversion and the normal of a reflection are the direction of the subscript, which a
    description gives as the unit vector whose first non-zero component is positive, the sense
    turned with it. The type tells a rotoinversion, as the erratum of No. 32 reads it (the head of
    the transcription)."""
    m = re.fullmatch(r"(-?)(\d|m)(?:\^([+-]))?", kind)
    assert m is not None, kind
    bar, n, sense = m.groups()
    if n == "1":
        return (OperationKind.Inversion if bar else OperationKind.Identity), 1, None, None
    subscript = re.search(r"_\{([-\d]+)\}", symbol)
    assert subscript is not None, symbol
    axis = [int(i) for i in re.findall(r"-?\d", subscript.group(1))]
    flip = next(i for i in axis if i != 0) < 0
    unit = np.array([-i if flip else i for i in axis], dtype=float)
    expected_kind = (
        OperationKind.Reflection if n == "m"
        else OperationKind.Rotoinversion if bar else OperationKind.Rotation
    )
    expected_sense = None if sense is None else (
        Sense.Plus if (sense == "+") != flip else Sense.Minus
    )
    return expected_kind, 2 if n == "m" else int(n), expected_sense, unit / np.linalg.norm(unit)


def same_description(d: CartesianOperationDescription, kind: str, symbol: str) -> bool:
    """Whether a description is that of the printed type and Seitz symbol (`printed_description`)."""
    expected_kind, n, sense, axis = printed_description(kind, symbol)
    if (d.kind, d.n, d.sense) != (expected_kind, n, sense):
        return False
    if axis is None or d.axis is None:
        return axis is None and d.axis is None
    return bool(np.allclose(d.axis, axis, atol=1e-12))


def test_a_cartesian_operation_is_described_as_its_printed_seitz_symbol() -> None:
    for triplet, kind, symbol in seitz():
        d = CartesianOp(linear_part(triplet), time_reversal=True).describe()
        assert isinstance(d, CartesianOperationDescription) and d.has_time_reversal
        assert same_description(d, kind, symbol), symbol
        # The axis is exact to the last bit.
        _, _, _, axis = printed_description(kind, symbol)
        if axis is not None:
            assert d.axis is not None and np.allclose(d.axis, axis, atol=1e-15)
    # A matrix off by 10⁻⁵ is described within a tolerance above it, and refused below.
    off = CartesianOp([[0, -1 + 1e-5], [1, 0]])
    assert off.describe(tolerance=1e-4).n == 4
    with pytest.raises(symcrys.NotOrthogonalError):
        off.describe()
    with pytest.raises(symcrys.InvalidToleranceError):
        off.describe(tolerance=0.0)
    with pytest.raises(TypeError, match="CartesianOp.describe: tolerance must be a float"):
        off.describe(tolerance="1")  # type: ignore[arg-type]
    t = 2 * math.pi / 5
    with pytest.raises(symcrys.NotCrystallographicError):
        CartesianOp([[math.cos(t), -math.sin(t)], [math.sin(t), math.cos(t)]]).describe()


def test_the_time_reversal_of_a_cartesian_operation_is_its_own() -> None:
    op = CartesianOp([[-1]], time_reversal=True)
    assert op.time_reversal() is True and op.has_time_reversal()
    # NumPy's bool is a bool (rule N), which the stubs do not name.
    numpy_false = CartesianOp([[-1]], time_reversal=np.bool_(False))  # type: ignore[call-overload]
    assert numpy_false.time_reversal() is False
    assert CartesianOp([[-1]]).time_reversal() is None
    assert CartesianOp([[-1]]) == CartesianOp([[-1.0]]) != op
    assert CartesianOp([[-1]]) != CartesianOp([[-1, 0], [0, 1]])
    # A magnetic group: 2' squared is 1 without time reversal.
    twofold = CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]], time_reversal=True)
    group = CartesianGroup([twofold])
    assert [o.time_reversal() for o in group.exact_operations()] == [False, True]
    assert [d.has_time_reversal for d in group.describe_operations()] == [True]
    # Time reversal does not move a direction: the twofold axis keeps both operations.
    site = group.site_symmetry([0, 0, 1])
    assert site.operations == [0, 1] and site.group == group.exact_operations()
    # The magnetic point groups are of space only: on the line and in the plane the crate has
    # none.
    plane = CartesianGroup([CartesianOp([[-1, 0], [0, -1]], time_reversal=True)])
    with pytest.raises(ValueError, match="CartesianGroup.point_group: a question of the groups"):
        plane.point_group()
    with pytest.raises(ValueError, match="^SiteSymmetry.point_group: a question of the groups with "
                                         "time reversal of space, of dimension 3, where this one is "
                                         "of dimension 2$"):
        plane.site_symmetry([1, 0]).point_group()


def test_the_refusals_of_cartesian_operations_and_groups() -> None:
    with pytest.raises(symcrys.NotFiniteError) as raised:
        CartesianOp([[math.inf]])
    assert raised.value.operation == "CartesianOp"
    with pytest.raises(ValueError, match="CartesianOp: row 0 of matrix has 2 entries"):
        CartesianOp([[1, 0]])
    with pytest.raises(ValueError, match="CartesianOp: matrix has 0 rows"):
        CartesianOp([])
    with pytest.raises(TypeError, match="CartesianOp: entry 0 of row 0 of matrix must be"):
        CartesianOp([["1"]])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="CartesianOp: entry 0 of row 0 of matrix must be"):
        CartesianOp([[Fraction(1)]])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="CartesianOp: time_reversal must be a bool"):
        CartesianOp([[1]], time_reversal=1)  # type: ignore[call-overload]
    with pytest.raises(TypeError):
        CartesianOp([[1]], True)  # type: ignore[call-overload]
    with pytest.raises(symcrys.NotOrthogonalError):
        CartesianOp([[1, 0.1], [0, 1]]).describe()

    one = CartesianOp([[1]])
    with pytest.raises(ValueError, match="CartesianGroup: operations is empty"):
        CartesianGroup([])
    with pytest.raises(ValueError, match="CartesianGroup: entry 1 of operations is of another "
                                         "dimension than entry 0 of operations"):
        CartesianGroup([one, CartesianOp([[1, 0], [0, 1]])])
    with pytest.raises(TypeError, match="CartesianGroup: entry 1 of operations is a Cartesian "
                                        "operation of a magnetic group"):
        CartesianGroup([one, CartesianOp([[-1]], time_reversal=True)])
    with pytest.raises(TypeError, match="CartesianGroup: entry 0 of operations must be a "
                                        "CartesianOp, not list"):
        CartesianGroup([[[1]]])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="CartesianGroup: operations must be a sequence of "
                                        "CartesianOp, not symcrys.CartesianOp"):
        CartesianGroup(one)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="CartesianGroup: tolerance must be a float"):
        CartesianGroup([one], tolerance="1")  # type: ignore[arg-type]
    with pytest.raises(symcrys.InvalidToleranceError):
        CartesianGroup([one], tolerance=-1.0)
    with pytest.raises(symcrys.NotOrthogonalError) as orthogonal:
        CartesianGroup([CartesianOp([[1, 0.1], [0, 1]])])
    assert orthogonal.value.index == 0 and orthogonal.value.deviation == pytest.approx(0.1)
    # A rotation by 60.2°, within 0.02 of a sixfold one, does not settle into the exact group 6.
    sixty = math.radians(60.2)
    with pytest.raises(symcrys.NoGroupWithinError):
        CartesianGroup(
            [CartesianOp([[math.cos(sixty), -math.sin(sixty)], [math.sin(sixty), math.cos(sixty)]])],
            tolerance=0.02,
        )
    # A rotation by 3·10⁻⁵ rad, three times the default tolerance, whose powers keep traces near
    # that of the identity up to the largest order of a group of a caller, 240.
    tiny = 3e-5
    with pytest.raises(symcrys.OrderExceededError):
        CartesianGroup([CartesianOp([[math.cos(tiny), -math.sin(tiny)], [math.sin(tiny), math.cos(tiny)]])])
    s = 2 * math.pi / 7
    with pytest.raises(symcrys.NotCrystallographicOrderError):
        CartesianGroup([CartesianOp([[math.cos(s), -math.sin(s)], [math.sin(s), math.cos(s)]])])
    group = CrystalClass.Mmm.standard_setting().cartesian_group()
    with pytest.raises(symcrys.ZeroVectorError) as zero:
        group.site_symmetry([0, 0, 0])
    assert zero.value.operation == "CartesianGroup.site_symmetry"
    with pytest.raises(symcrys.NotFiniteError) as finite:
        group.orbit([math.nan, 0, 1])
    assert finite.value.operation == "CartesianGroup.orbit"
    with pytest.raises(symcrys.InvalidToleranceError):
        group.orbit([0, 0, 1], tolerance=2.0)
    with pytest.raises(ValueError, match="CartesianGroup.site_symmetry: direction has 2 entries, "
                                         "where the group is of dimension 3"):
        group.site_symmetry([0, 1])
    with pytest.raises(TypeError, match="CartesianGroup.site_symmetry: entry 0 of direction"):
        group.site_symmetry([Fraction(1, 2), 0, 0])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="CartesianGroup.orbit: direction must be a vector"):
        group.orbit("001")  # type: ignore[arg-type]
    for name in ("cartesian_group", "cartesian_operations", "cartesian_generators"):
        with pytest.raises(TypeError, match=f"Setting.{name}: symcrys answers it for the "
                                            "settings of CrystalClass, MagneticPointGroup, "
                                            "PlanePointGroup and LinePointGroup, not of "
                                            "PlaneGroup"):
            getattr(PlaneGroup.P2.standard_setting(), name)()


# The groups with translations of a caller.


def point(coordinates: str) -> list[Fraction]:
    """The point of printed coordinates (``x,x+1/2``) at general values of their parameters."""
    parameters = {"x": Fraction(1, 7), "y": Fraction(2, 9), "z": Fraction(3, 11)}
    return [value(c, parameters) for c in coordinates.split(",")]


def kind_of(symbol: str) -> AffineOperationKind:
    """The kind of an operation that a printed symbol names (``1``, ``2``, ``4+``, ``m``, ``g``)."""
    if symbol == "1":
        return AffineOperationKind.Identity
    if symbol == "m":
        return AffineOperationKind.Reflection
    if symbol[0] in "abg":
        return AffineOperationKind.GlideReflection
    return AffineOperationKind.Rotation


def test_a_group_of_the_printed_operations_of_a_plane_or_line_group_is_that_group() -> None:
    families: list[tuple[Any, list[Group], Any]] = [
        (PlaneGroup, groups(PLANE_GROUPS), PlanePointGroup),
        (LineGroup, line_groups(), LinePointGroup),
    ]
    for key_type, printed, point_groups in families:
        for g in printed:
            key = key_type(g.symbol)
            s = key.standard_setting()
            ops = s.operations()
            group = AffineGroup(ops)
            assert group.is_complete(), g.symbol
            assert group.operations() == ops and group.reduced_operations() == ops
            assert group.point_group().key() is point_groups(g.fields["Point group"]), g.symbol
            found = group.space_group()
            assert isinstance(found, AffineIdentified) and found.key() is key, g.symbol
            assert found.setting() == s and found.correspondence() == list(range(len(ops)))
            assert found.change_from_standard() == CoordinateChange.identity(len(ops[0].linear_part()))
            # The generators ITA selects generate the group; those of p1 are none, the identity.
            generators = s.generators() or [ops[0]]
            generated = AffineGroup(generators)
            assert len(generated.reduced_operations()) == len(ops), g.symbol
            assert generated.space_group().key() is key
            if "Centring" not in g.fields:
                kinds = [d.kind for d in group.describe_operations()]
                assert kinds == [kind_of(symbol) for symbol, _ in g.operations[0]], g.symbol
            for p in g.positions:
                x = point(p.coordinates[0])
                site = group.site_symmetry(x)
                assert site.multiplicity == p.multiplicity, (g.symbol, p.letter)
                assert site.point_group().key() is point_groups(p.site.replace(".", ""))
                assert len(group.orbit(x)) == p.multiplicity
                assert site == s.site_symmetry(x)
                # The point in floating point, 10⁻⁹ off, is set onto the same position.
                near = group.site_symmetry([float(c) + 1e-9 for c in x])
                assert near.multiplicity == p.multiplicity, (g.symbol, p.letter)
                assert len(group.orbit([float(c) for c in x], tolerance=1e-6)) == p.multiplicity


def transformation(number: int) -> list[list[Fraction]]:
    """The matrix P of a row of ITA 2016 Table 1.5.1.1, by its number."""
    rows = table(TRANSFORMATIONS, ["No.", "Page", "Transformation", "P", "Q", "Crystal system"])
    [cell] = [r[3] for r in rows if r[0] == str(number)]
    return [[Fraction(e) for e in row.split()] for row in cell.split(";")]


def determinant(m: list[list[Fraction]]) -> Fraction:
    """The determinant of a matrix of three rows."""
    return (
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    )


def test_a_group_in_another_origin_or_basis_is_identified_with_its_change() -> None:
    # p2mg with its origin moved to 3/4,0: the change carries the standard setting onto the
    # elements of the group modulo the lattice, its origin in [0, 1).
    shift = CoordinateChange([[1, 0], [0, 1]], [Fraction(3, 4), 0])
    s = PlaneGroup.P2mg.standard_setting()
    moved = AffineGroup([op.transformed(shift) for op in s.operations()])
    found = moved.space_group()
    assert found.key() is PlaneGroup.P2mg and found.setting() is None
    change = found.change_from_standard()
    assert all(0 <= p < 1 for p in change.origin_shift())
    standard = s.operations()
    for element, j in zip(moved.reduced_operations(), found.correspondence()):
        carried = standard[j].transformed(change)
        assert carried.linear_part().tolist() == element.linear_part().tolist()
        difference = carried.translation_part() - element.translation_part()
        assert all(d.denominator == 1 for d in difference)
    # m-3m in the primitive basis of the lattice F (ITA 2016 Table 1.5.1.1, row 8, F → P): its
    # point group is m-3m without a setting, and the change carries the standard setting onto the
    # linear parts, P⁻¹·W·P for the operation W of the standard setting that the correspondence
    # names; its determinant is ±1/4, as the cubic cell holds four lattice points.
    primitive = CoordinateChange.from_linear(transformation(8))
    zero = [Fraction(0)] * 3
    m3m = CrystalClass.MBar3M.standard_setting().operations()
    ops = [SymOp(op.transformed(primitive).linear_part(), zero) for op in m3m]
    space = AffineGroup(ops)
    point_group = space.point_group()
    assert isinstance(point_group, Identified) and point_group.key() is CrystalClass.MBar3M
    assert point_group.setting() is None
    # The list is the whole group, each linear part once: the operations of the map are its
    # linear parts, in its order.
    assert space.is_complete()
    assert [listed(op.linear_part()) for op in space.point_group_map().operations()] == [
        listed(op.linear_part()) for op in ops
    ]
    assert sorted(point_group.correspondence()) == list(range(len(m3m)))
    for op, j in zip(ops, point_group.correspondence()):
        turned = m3m[j].transformed(point_group.change_from_standard())
        assert listed(turned.linear_part()) == listed(op.linear_part())
    p = [[Fraction(e) for e in row] for row in point_group.change_from_standard().linear_part()]
    assert abs(determinant(p)) == abs(determinant(transformation(8)))
    with pytest.raises(ValueError, match="AffineGroup.space_group: a question of the groups of "
                                         "the line and of the plane, of dimension 1 and 2, where "
                                         "this one is of dimension 3"):
        space.space_group()
    # A list that is not the whole group is closed: the glide reflection x+1/2,-y of pg, whose
    # square is the lattice translation (1, 0).
    pg = AffineGroup([SymOp([[1, 0], [0, -1]], [Fraction(1, 2), 0])])
    assert not pg.is_complete()
    assert [str(op) for op in pg.reduced_operations()] == ["x,y", "x+1/2,-y"]
    assert pg.space_group().key() is PlaneGroup.Pg
    assert [d.kind for d in pg.describe_operations()] == [
        AffineOperationKind.Identity, AffineOperationKind.GlideReflection
    ]
    # A point in floating point is set onto its element within the tolerance.
    pm = AffineGroup(PlaneGroup.Pm.standard_setting().operations())
    assert listed(pm.site_symmetry([1e-9, 0.3]).site) == [0.0, 0.3]
    assert pm.site_symmetry([1e-9, 0.3], tolerance=1e-12).is_general
    assert [listed(e.image) for e in pm.orbit([1e-9, 0.3])] == [[0.0, 0.3]]


def test_the_refusals_of_a_group_with_translations() -> None:
    affine = SymOp.identity(1, affine=True)
    with pytest.raises(ValueError, match="AffineGroup: operations is empty, and the dimension"):
        AffineGroup([])
    with pytest.raises(ValueError, match="AffineGroup: entry 1 of operations is of another"):
        AffineGroup([affine, SymOp.identity(2, affine=True)])
    with pytest.raises(TypeError, match="AffineGroup: entry 0 of operations is a point operation "
                                        "without time reversal, where a group with translations "
                                        "is made of affine operations without time reversal"):
        AffineGroup([SymOp.identity(2)])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="is an affine operation of a magnetic group"):
        AffineGroup([SymOp.identity(2, affine=True, magnetic=True)])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="entry 0 of operations must be a SymOp, not symcrys.CartesianOp"):
        AffineGroup([CartesianOp([[1]])])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="AffineGroup: operations must be a sequence of SymOp"):
        AffineGroup("p2")  # type: ignore[arg-type]
    # A shear generates an infinite group, a translation of a large denominator too many.
    with pytest.raises(symcrys.OrderExceededError):
        AffineGroup([SymOp([[1, 1], [0, 1]], [0, 0])])
    with pytest.raises(symcrys.OrderExceededError):
        AffineGroup([SymOp([[1]], [Fraction(1, 1000)])])
    # A reflection of a basis in which no change of determinant 1 with entries −1, 0 and 1 carries
    # a group of the catalogue onto it.
    with pytest.raises(symcrys.NotConventionalError):
        AffineGroup([SymOp([[-1, 3], [0, 1]], [0, 0])]).space_group()
    # An origin of the change that no fraction the crate holds writes.
    with pytest.raises(symcrys.OverflowError) as overflow:
        AffineGroup([SymOp([[-1]], [Fraction(2**62 + 1, 2**62)])]).space_group()
    assert overflow.value.operation == "AffineGroup.space_group"
    group = AffineGroup(PlaneGroup.P4mm.standard_setting().operations())
    with pytest.raises(TypeError, match="AffineGroup.site_symmetry: an exact point is decided "
                                        "exactly: pass a tolerance with a point in floating point "
                                        "only"):
        group.site_symmetry([Fraction(1, 2), 0], tolerance=1e-3)  # type: ignore[list-item]
    with pytest.raises(TypeError, match="AffineGroup.site_symmetry: point holds Fraction and float"):
        group.site_symmetry([Fraction(1, 2), 0.0])  # type: ignore[list-item]
    with pytest.raises(ValueError, match="AffineGroup.site_symmetry: point has 1 entry, where the "
                                         "group is of dimension 2"):
        group.site_symmetry([0.5])
    with pytest.raises(TypeError, match="AffineGroup.orbit: point must be a vector"):
        group.orbit(Uvw(1, 0))  # type: ignore[call-overload]
    with pytest.raises(symcrys.NotFiniteError) as finite:
        group.site_symmetry([math.nan, 0.0])
    assert finite.value.operation == "AffineGroup.site_symmetry"
    with pytest.raises(symcrys.InvalidToleranceError):
        group.orbit([0.5, 0.0], tolerance=-1.0)
    with pytest.raises(TypeError, match="Setting.point_group_map: symcrys answers it for the "
                                        "settings of PlaneGroup, FriezeGroup and LineGroup, not of "
                                        "CrystalClass"):
        CrystalClass.Mmm.standard_setting().point_group_map()  # type: ignore[misc]


def linear_parts(coordinates: list[str]) -> list[list[list[int]]]:
    """The distinct linear parts of printed coordinates (``-x+1/2,y``), in their order."""
    found: list[list[list[int]]] = []
    for c in coordinates:
        w = linear_part(c)
        if w not in found:
            found.append(w)
    return found


def test_the_map_onto_the_point_group_is_that_of_the_printed_general_position() -> None:
    forms = table(
        PLANE_POINT_GROUPS,
        ["Group", "Letter", "Form", "Edge form", "Point form", "Miller indices", "Or"],
    )
    families: list[tuple[Any, list[Group], Any]] = [
        (PlaneGroup, groups(PLANE_GROUPS), PlanePointGroup),
        (FriezeGroup, groups(FRIEZE_GROUPS), PlanePointGroup),
        (LineGroup, line_groups(), LinePointGroup),
    ]
    for key_type, printed, point_groups in families:
        for g in printed:
            s = key_type(g.symbol).standard_setting()
            m = s.point_group_map()
            assert isinstance(m, PointGroupMap)
            # The operations of the map are the distinct linear parts of the printed general
            # position, in its order; each operation of the group, the (0,…,0)+ set first and then
            # each further centring set, has the linear part of its coordinate.
            general = [p for p in g.positions if p.site == "1"][0].coordinates
            expected = linear_parts(general)
            assert [listed(op.linear_part()) for op in m.operations()] == expected, g.symbol
            centrings = len(re.findall(r"\)\+", g.fields.get("Centring", ""))) or 1
            correspondence = m.correspondence()
            assert correspondence == [expected.index(linear_part(c)) for c in general] * centrings
            for i in range(len(expected)):
                assert m.coset(i) == [k for k, c in enumerate(correspondence) if c == i]
            assert m.coset(len(expected)) == []
            # Its operations are those of the printed point group, and the map of a setting is
            # that of a group of a caller of the setting's operations.
            caller = AffineGroup(s.operations())
            assert caller.point_group().key() is point_groups(g.fields["Point group"]), g.symbol
            assert caller.point_group_map() == m
    for g in groups(PLANE_GROUPS):
        m = PlaneGroup(g.symbol).standard_setting().point_group_map()
        # The edge forms of its point group (ITA 2016 Table 3.2.3.1), where print gives them.
        for group, _, form, edge, _, miller, _ in forms:
            if group != g.fields["Point group"] or not edge or form != "basic":
                continue
            faces = miller.split("; ")
            face = Hkl(*indices(faces[0], 2))
            assert m.site_symmetry(face).multiplicity == len(faces), (g.symbol, edge)
            assert {e.image for e in m.orbit(face)} == {Hkl(*indices(f, 2)) for f in faces}
    # The point group of pm, the line group: m, of which [1] has the orbit [1], [-1].
    line = LineGroup.Pm.standard_setting().point_group_map()
    assert [e.image for e in line.orbit(Uvw(1))] == [Uvw(1), Uvw(-1)]
    assert line.site_symmetry(Hkl(1)).multiplicity == 2
    assert line != PlaneGroup.P4mm.standard_setting().point_group_map()


def test_the_refusals_of_the_map_onto_the_point_group() -> None:
    m = PlaneGroup.P4mm.standard_setting().point_group_map()
    with pytest.raises(symcrys.ZeroVectorError) as zero:
        m.site_symmetry(Uvw(0, 0))
    assert zero.value.operation == "PointGroupMap.site_symmetry"
    with pytest.raises(ValueError, match="PointGroupMap.orbit: direction is of dimension 3, where "
                                         "the group is of dimension 2"):
        m.orbit(Hkl(1, 0, 0))
    with pytest.raises(TypeError, match="PointGroupMap.orbit: direction must be a Uvw or an Hkl, "
                                        "not list"):
        m.orbit([1, 0])  # type: ignore[call-overload]
    with pytest.raises(ValueError, match="PointGroupMap.coset: index is -1, below every count"):
        m.coset(-1)
    with pytest.raises(TypeError, match="PointGroupMap.coset: index must be an int, not float"):
        m.coset(0.5)  # type: ignore[arg-type]
    with pytest.raises(symcrys.OverflowError):
        m.coset(2**63)


def test_a_group_keeps_the_tolerance_it_was_made_within() -> None:
    # The printed general position of 6/mmm written to three decimals: not orthogonal within the
    # default tolerance, a group within 10⁻³ whose operations made exact are those of the setting.
    setting = CrystalClass.SixOverMmm.standard_setting()
    three_decimals = [CartesianOp(np.round(op.matrix(), 3)) for op in setting.cartesian_operations()]
    with pytest.raises(symcrys.NotOrthogonalError):
        CartesianGroup(three_decimals)
    group = CartesianGroup(three_decimals, tolerance=1e-3)
    assert group.tolerance() == 1e-3
    assert group.exact_operations() == setting.cartesian_operations()
    # Made again within it by `pickle`, and copied as itself.
    again = pickle.loads(pickle.dumps(group))
    assert again.tolerance() == 1e-3
    assert again.operations() == group.operations()
    assert again.exact_operations() == group.exact_operations()
    assert copy.copy(group) is group and copy.deepcopy(group) is group
    # The default where none is given, and for the group of a setting, whose operations are exact.
    assert CartesianGroup(setting.cartesian_operations()).tolerance() == symcrys.EPSILON
    assert setting.cartesian_group().tolerance() == symcrys.EPSILON
    assert pickle.loads(pickle.dumps(setting.cartesian_group())).tolerance() == symcrys.EPSILON


def test_the_groups_and_results_are_values() -> None:
    ops = PlaneGroup.C2mm.standard_setting().generators()
    affine = AffineGroup(ops)
    cartesian_ops = rounded(CrystalClass.FourMm.standard_setting())
    caller = CartesianGroup(cartesian_ops, tolerance=1e-4)
    of_setting = CrystalClass.FourMm.standard_setting().cartesian_group()
    magnetic = CartesianOp([[-1, 0], [0, 1]], time_reversal=True)
    # Made again by their constructors: the operations, the tolerance and the time reversal the
    # caller gave; the group of a setting of the operations of the setting, within its tolerance.
    assert pickle.loads(pickle.dumps(affine)) == affine
    assert pickle.loads(pickle.dumps(magnetic)) == magnetic
    for group in (caller, of_setting):
        again = pickle.loads(pickle.dumps(group))
        assert isinstance(again, CartesianGroup) and again.operations() == group.operations()
        assert again.exact_operations() == group.exact_operations()
    assert repr(caller).endswith("], tolerance=0.0001)")
    assert repr(of_setting).startswith("CartesianGroup([") and repr(of_setting).endswith(
        "], tolerance=1e-05)"
    )
    assert repr(magnetic) == "CartesianOp([[-1.0, 0.0], [0.0, 1.0]], time_reversal=True)"
    assert repr(affine).startswith("AffineGroup([SymOp(")
    # Equal where the crate's values are: a group of a caller by the operations given; no equality
    # of Cartesian groups, which the crate does not give.
    assert affine == AffineGroup(list(ops)) != AffineGroup(PlaneGroup.C2mm.standard_setting().operations())
    assert AffineGroup([SymOp.identity(1, affine=True)]) != AffineGroup([SymOp.identity(2, affine=True)])
    assert caller != CartesianGroup(cartesian_ops, tolerance=1e-4)
    for value_ in (affine, caller, of_setting):
        assert copy.copy(value_) is value_ and copy.deepcopy(value_) is value_
    # An operation is copied as its constructor makes it again, an equal value.
    assert copy.copy(magnetic) == magnetic and copy.deepcopy(magnetic) == magnetic
    for unhashable in (affine, magnetic):
        with pytest.raises(TypeError):
            hash(unhashable)
    # The results that only the crate makes: copied as themselves, not pickled.
    results: list[Any] = [
        affine.point_group_map(),
        affine.space_group(),
        caller.point_group(),
        caller.describe_operations()[1],
        caller.site_symmetry([0, 0, 1]),
        caller.orbit([1, 0, 0])[0],
    ]
    for value_ in results:
        assert type(value_).__name__ in repr(value_)
        assert copy.copy(value_) is value_ and copy.deepcopy(value_) is value_
        with pytest.raises(TypeError):
            pickle.dumps(value_)
        with pytest.raises(TypeError):
            hash(value_)
    assert isinstance(results[0], PointGroupMap) and isinstance(results[1], AffineIdentified)
    assert isinstance(results[2], CartesianIdentified)
    assert isinstance(results[3], CartesianOperationDescription)
    assert isinstance(results[4], SiteSymmetry) and isinstance(results[5], OrbitEntry)
    assert results[1] == affine.space_group() and results[2] == caller.point_group()
    assert results[3] == caller.describe_operations()[1] != caller.describe_operations()[2]
    assert results[1] != affine.point_group()
    # The arrays of the results are not writeable.
    assert not magnetic.matrix().flags.writeable and magnetic.matrix().dtype == np.float64
    assert not results[2].orientation().flags.writeable
    # A consistency check beside the identification of the Cartesian group of each setting, which
    # `test_the_cartesian_group_of_a_setting_has_the_printed_site_symmetries_of_the_faces` holds
    # to print: a group of a caller of a setting's Cartesian operations is identified as it is.
    assert CartesianGroup(of_setting.operations()).point_group() == of_setting.point_group()
