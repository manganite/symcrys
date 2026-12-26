"""The groups with translations (`crates/MAPPING.md`, the modules `plane_groups`, `frieze_groups`
and `line_groups`, "Keys and settings", "Descriptions of operations", "Site symmetry, orbits and
Wyckoff positions", "Symmetry elements and asymmetric units"): their keys and settings,
operations, generators, point groups and the descriptions of their operations, the Wyckoff
positions, site symmetries, orbits and distances of points, also of the point groups, the symmetry
elements and the asymmetric units, with the results and the refusals of the boundary and of the
crate, each with its class. The expected values are read from the transcriptions of print in
`references/` (`printed.py`), which the crate's tests hold to print: ITA 2016 Chapter 2.2 and
Table 2.1.1.1, ITC Vol. E Part 2 with Table 1.2.5.1(c), Litvin's Table 3-1D, ITA 2016 Tables
3.2.3.1 and 3.2.3.2.
"""

from __future__ import annotations

import copy
import itertools
import pickle
import re
from fractions import Fraction
from typing import Any, cast

import numpy as np
import pytest

import symcrys
from printed import (
    FRIEZE_GROUPS,
    PLANE_GROUPS,
    Group,
    Position,
    groups,
    inequalities,
    line_groups,
    linear,
    section,
    table,
    text,
    value,
)
from symcrys import (
    AffineGroup,
    AffineOperationDescription,
    AffineOperationKind,
    AsymmetricUnit,
    AsymmetricUnitCondition,
    CoordinateChange,
    Coordinates,
    Facet,
    Hkl,
    Inequality,
    Setting,
    SymmetryElement,
    SymmetryElementKind,
    SymOp,
    Uvw,
    WyckoffDistance,
    WyckoffPosition,
)
from symcrys.crystal_classes import CrystalClass
from symcrys.frieze_groups import FriezeGroup
from symcrys.lattices import PlaneBravaisLattice
from symcrys.line_groups import LineGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlaneCrystalSystem, PlanePointGroup

SYSTEMS = "itc/vol-a-table-2.1.1.1.md"
PLANE_POINT_GROUPS = "itc/vol-a-table-3.2.3.1.md"
WYCKOFF_POSITIONS = "itc/vol-a-table-3.2.3.2-wyckoff-positions.md"

# A family of groups with translations: its key, its printed groups, the key of its point groups
# and the coordinates along which its lattice has translations.
Family = tuple[Any, list[Group], Any, int]
FAMILIES: list[Family] = [
    (PlaneGroup, groups(PLANE_GROUPS), PlanePointGroup, 2),
    (FriezeGroup, groups(FRIEZE_GROUPS), PlanePointGroup, 1),
    (LineGroup, line_groups(), LinePointGroup, 1),
]

# General values of the parameters of a position: no point of a position lies on a symmetry
# element that the position does not.
PARAMETERS = {"x": Fraction(1, 7), "y": Fraction(2, 9), "z": Fraction(3, 11)}


def setting_of(key: Any) -> Any:
    """The one setting of a group with translations."""
    return key.standard_setting()


def point(coordinates: str) -> list[Fraction]:
    """The point of printed coordinates (``x,x+1/2``) at the general values of the parameters."""
    return [value(c, PARAMETERS) for c in coordinates.split(",")]


def centring(group: Group) -> list[list[Fraction]]:
    """The centring translations of a printed group, (0,…,0) first: those of its line "Centring"."""
    printed = group.fields.get("Centring", "")
    found = [[Fraction(c) for c in t.split(",")] for t in re.findall(r"\(([^()]*)\)\+", printed)]
    return found or [[Fraction(0)] * len(group.positions[0].coordinates[0].split(","))]


def reduced(p: list[Fraction], periodic: int) -> tuple[Fraction, ...]:
    """A point modulo the lattice: its first `periodic` coordinates in [0, 1), the others as they
    are."""
    return tuple(c % 1 if i < periodic else c for i, c in enumerate(p))


def orbit_of(group: Group, position: Position, periodic: int) -> set[tuple[Fraction, ...]]:
    """The points of a printed position at the general values of its parameters, with every
    centring, modulo the lattice."""
    return {
        reduced([a + b for a, b in zip(point(c), t)], periodic)
        for c in position.coordinates
        for t in centring(group)
    }


def site_group(symbol: str, point_groups: Any) -> Any:
    """The point group of an oriented site-symmetry symbol (``2mm.``, ``.m.``, ``3.m``)."""
    return point_groups(symbol.replace(".", ""))


def kind_of(symbol: str) -> AffineOperationKind:
    """The kind of an operation that a printed symbol names (``1``, ``t(1/2,1/2)``, ``2``,
    ``4+``, ``m``, ``a``, ``g(1/2,1/2)``)."""
    if symbol == "1":
        return AffineOperationKind.Identity
    if symbol.startswith("t("):
        return AffineOperationKind.Translation
    if symbol == "m":
        return AffineOperationKind.Reflection
    if symbol[0] in "abg":
        return AffineOperationKind.GlideReflection
    return AffineOperationKind.Rotation


# Keys and settings.


def test_the_keys_are_the_printed_groups_in_the_order_of_their_numbers() -> None:
    for key_type, printed, point_groups, _ in FAMILIES:
        assert [k.value for k in key_type] == [g.symbol for g in printed]
        for k, g in zip(key_type, printed):
            assert key_type(g.symbol) is k and k.number() == g.number and k.symbol() == g.symbol
            assert k.ordinal() == g.number - 1
            [s] = k.settings()
            assert s == k.standard_setting() == k.setting(1) == k.setting_with()
            assert s.is_standard() and s.symbol() == g.symbol
            assert k.setting_with(symbol=g.symbol) == s
            full = g.fields.get("Full symbol", g.symbol)
            assert s.full_symbol().replace(" ", "") == full
            assert Setting(key_type, str(s)) == s
            assert pickle.loads(pickle.dumps(s)) == s
            # The point group of print, as the setting of the linear parts.
            point_group = s.point_group()
            assert point_group.key() is point_groups(g.fields["Point group"])
            linear = [op.linear_part().tolist() for op in point_group.operations()]
            assert [op.linear_part().tolist() for op in s.operations()[: len(linear)]] == linear
    # The point group of p11m is the setting of m whose operations are the linear parts that
    # ITC Vol. E prints for p11m (p. 35), x,y and x,-y: a setting of a point group that ITC
    # prints as the linear parts of a group of another family counts as printed (GUIDE.md §2).
    [p11m] = [g for g in FAMILIES[1][1] if g.symbol == "p11m"]
    m = FriezeGroup.P11m.standard_setting().point_group()
    assert m.key() is PlanePointGroup(p11m.fields["Point group"])
    assert [str(op) for op in m.operations()] == p11m.positions[0].coordinates


def test_the_crystal_systems_and_patterson_symmetries_are_those_of_print() -> None:
    plane, frieze, line = FAMILIES
    for key_type, printed, _, _ in (plane, frieze):
        for g in printed:
            assert key_type(g.symbol).crystal_system() is PlaneCrystalSystem[g.fields["System"]]
    for g in plane[1]:
        printed_patterson = PlaneGroup(g.fields["Patterson symmetry"])
        assert PlaneGroup(g.symbol).patterson_symmetry() is printed_patterson
    # The frieze groups: the Patterson symmetry of the headline, that of p1 printed p2, is that of
    # ITC Vol. E Table 1.2.5.1(c) (p. 8) for the Laue class of the system, the point group that
    # Table 1.2.1.3 (p. 6) marks (L).
    classes = table(section(FRIEZE_GROUPS, "Table 1.2.1.3"),
                    ["Two-dimensional crystal system", "Crystallographic point groups",
                     "No. of frieze-group types", "Restrictions on conventional coordinate system"])
    laue_of = {
        system: next(p.removesuffix(" (L)") for p in groups_.split(", ") if p.endswith("(L)"))
        for system, groups_, _, _ in classes
    }
    head = ["Laue class", "Lattice type", "Patterson symmetry (with subperiodic group number)"]
    rows = table(section(FRIEZE_GROUPS, "Table 1.2.5.1(c)"), head)
    by_laue = {laue: FriezeGroup(p.split()[0]) for laue, _, p in rows}
    for g in frieze[1]:
        expected = FriezeGroup(g.fields["Patterson symmetry"])
        assert by_laue[laue_of[g.fields["System"]]] is expected, g.symbol
        assert FriezeGroup(g.symbol).patterson_symmetry() is expected, g.symbol
    # The line groups, of which Litvin prints none: the symmorphic group whose point group is
    # the Laue class of the group, its point group with −1 added (ITA 2016 § 2.1.3.5, p. 152): of
    # the printed groups, the one whose general position has no constant terms and the linear
    # parts of that of the group with −1.
    def linear_parts(g: Group) -> set[Fraction]:
        return {linear(c).get("x", Fraction(0)) for c in g.positions[0].coordinates}

    def symmorphic(g: Group) -> bool:
        return all(value(c, {"x": Fraction(0)}) == 0 for c in g.positions[0].coordinates)

    for g in line[1]:
        [expected_line] = [
            h for h in line[1]
            if symmorphic(h) and linear_parts(h) == linear_parts(g) | {Fraction(-1)}
        ]
        assert LineGroup(g.symbol).patterson_symmetry() is LineGroup(expected_line.symbol)


def test_the_bravais_lattices_and_centrings_are_those_of_print() -> None:
    plane = text(SYSTEMS).split("## Two dimensions")[1].split("## One dimension")[0]
    head = ["Crystal family", "Symbol", "Crystal system", "Crystallographic point groups",
            "No. of space groups", "Restrictions on cell parameters",
            "Parameters to be determined", "Bravais lattices"]
    lattices = {r[2]: r[7].split(", ") for r in table(plane, head)}
    printed = [b for row in lattices.values() for b in row]
    assert [b.value for b in PlaneBravaisLattice] == printed
    for b in PlaneBravaisLattice:
        assert PlaneBravaisLattice(b.symbol()) is b and str(b) == b.symbol()
        # The second letter of the symbol is the centring of the lattice (ITA 2016 Table 2.1.1.1).
        assert b.is_centred() == (b.symbol()[1] == "c")
    for g in FAMILIES[0][1]:
        k = PlaneGroup(g.symbol)
        lattice = k.bravais_lattice()
        assert lattice.value in lattices[g.fields["System"]]
        centred = "Centring" in g.fields
        assert lattice.is_centred() == centred == (g.symbol[0] == "c")
        translations = [t.tolist() for t in k.centring_translations()]
        assert translations == [t for t in centring(g) if any(t)]
        assert all(not t.flags.writeable for t in k.centring_translations())
    with pytest.raises(symcrys.ParseError):
        PlaneBravaisLattice("cp")


def test_a_key_is_read_in_its_family_only() -> None:
    assert PlaneGroup("pmg") is PlaneGroup.P2mg and PlaneGroup("p 1 m 1") is PlaneGroup.Pm
    assert FriezeGroup("p 2 m g") is FriezeGroup.P2mg and LineGroup("p-1") is LineGroup.Pm
    assert FriezeGroup("p2") is FriezeGroup.P211 and PlaneGroup("p2") is PlaneGroup.P2
    for key_type, wrong in ((PlaneGroup, "p211"), (FriezeGroup, "p4"), (LineGroup, "p2")):
        with pytest.raises(symcrys.ParseError):
            key_type(wrong)
    assert PlaneGroup.P1 < PlaneGroup.P6mm and not LineGroup.Pm < LineGroup.P1
    assert Setting(PlaneGroup, "p2mg") != Setting(FriezeGroup, "p2mg")
    with pytest.raises(symcrys.ParseError) as raised:
        Setting(PlaneGroup, "p211")
    assert str(raised.value).endswith(
        "; symcrys reads it in the family FriezeGroup: pass FriezeGroup as the family"
    )
    with pytest.raises(symcrys.UnknownSettingError):
        PlaneGroup.P2.setting(2)
    with pytest.raises(symcrys.ParseError):
        FriezeGroup.P2mm.setting_with(symbol="p2mg")
    with pytest.raises(TypeError, match="unexpected keyword argument 'axes'"):
        PlaneGroup.P2.setting_with(axes=None)  # type: ignore[call-arg]


# Operations and their descriptions.


def test_the_operations_are_the_printed_general_positions_and_generators() -> None:
    for _, printed, _, _ in FAMILIES:
        for g in printed:
            s = setting_of(type_of(g)(g.symbol))
            ops = s.operations()
            general = g.positions[0].coordinates
            assert [str(op) for op in ops[: len(general)]] == general
            assert len(ops) == len(general) * len(centring(g))
            for op in ops:
                assert all(0 <= t < 1 for t in op.translation_part())
            expected = []
            if g.fields["Generators selected"] != "none":
                for k in g.fields["Generators selected"].split("; "):
                    if k.startswith("t("):
                        w = [Fraction(c) for c in k[2:-1].split(",")]
                        expected.append(SymOp(np.identity(len(w), dtype=np.int64), w))
                    else:
                        expected.append(ops[int(k[1:-1]) - 1])
            assert s.generators() == expected, g.symbol


def test_the_one_setting_of_a_group_with_translations_has_the_identity_as_its_change() -> None:
    # The change that the identification of its operations gives, where the crate identifies them.
    for family, dimension in [(PlaneGroup, 2), (FriezeGroup, 2), (LineGroup, 1)]:
        for key in family:
            s = key.standard_setting()
            assert s.change_from_standard() == CoordinateChange.identity(dimension)
    for key in [*PlaneGroup, *LineGroup]:
        s = key.standard_setting()
        found = AffineGroup(s.operations()).space_group()
        assert found.change_from_standard() == s.change_from_standard()


def type_of(group: Group) -> Any:
    """The key type of a printed group."""
    return next(k for k, printed, _, _ in FAMILIES if group in printed)


def test_the_descriptions_are_the_printed_symmetry_operations() -> None:
    for _, printed, _, _ in FAMILIES:
        for g in printed:
            s = setting_of(type_of(g)(g.symbol))
            described = s.describe_operations()
            printed_ops = [op for ops in g.operations for op in ops]
            assert len(described) == len(printed_ops) == len(s.operations()), g.symbol
            for (symbol, location), d, op in zip(printed_ops, described, s.operations()):
                assert isinstance(d, AffineOperationDescription)
                assert d.kind is kind_of(symbol), (g.symbol, symbol)
                assert (str(d.location) if d.location is not None else None) == location
                if re.fullmatch(r"[2346][+-]?", symbol):
                    assert str(d.linear) == symbol
                glide = re.fullmatch(r"g\((.*)\)", symbol)
                if glide is not None:
                    assert d.intrinsic_translation is not None
                    assert ",".join(str(c) for c in d.intrinsic_translation) == glide.group(1)
                if d.kind is AffineOperationKind.Translation:
                    assert d.translation is not None
                    assert f"t({','.join(str(c) for c in d.translation)})" == symbol
                # Each operation described alone has the location of print.
                assert op.describe().location == d.location
                # The symbol is the printed one, but for the glide by a/2 of a frieze group, `g` in
                # print.
                written = "a" if symbol == "g" else symbol
                expected = written if location is None else f"{written} {location}"
                assert d.symbol() == op.describe().symbol() == expected, (g.symbol, symbol)
                assert d.inversion_point is None
    # The lines of the reflections and glide reflections.
    [_, _, mirror, glide_reflection] = FriezeGroup.P2mg.standard_setting().describe_operations()
    assert mirror.line_direction() == Uvw(0, 1)
    assert glide_reflection.line_direction() == Uvw(1, 0)
    assert mirror.intrinsic_translation is None
    assert PlaneGroup.P2.standard_setting().describe_operations()[1].line_direction() is None


def test_an_operation_of_space_has_no_symbol() -> None:
    d = SymOp.parse("-x,-y,z+1/2", affine=True).describe()
    with pytest.raises(ValueError, match=r"^AffineOperationDescription\.symbol: a question of the "
                                         "operations of the line and of the plane, of dimension 1 "
                                         "and 2, where this one is of dimension 3$"):
        d.symbol()


def test_describe_is_asked_of_an_affine_operation_without_time_reversal() -> None:
    # A rotoinversion of space and its inversion point: -4 with the translation 1/2 along c; the
    # point fixed by (W, w) is that of the equations (I − W)p = w.
    op = SymOp([[0, 1, 0], [-1, 0, 0], [0, 0, -1]], [0, 0, Fraction(1, 2)])
    d = op.describe()
    assert d.kind is AffineOperationKind.Rotoinversion and str(d.location) == "0,0,z"
    assert d.inversion_point is not None and op.point(d.inversion_point).tolist() == list(
        d.inversion_point
    )
    screw = SymOp.parse("-x,-y,z+1/2", affine=True).describe()
    assert screw.kind is AffineOperationKind.ScrewRotation
    assert screw.intrinsic_translation is not None
    assert list(screw.intrinsic_translation) == [0, 0, Fraction(1, 2)]
    with pytest.raises(TypeError) as point:
        SymOp.parse("-x,y").describe()  # type: ignore[misc]
    assert str(point.value) == (
        "SymOp.describe: symcrys describes an affine operation without time reversal, where "
        "this one is a point operation without time reversal"
    )
    with pytest.raises(TypeError, match="this one is an affine operation of a magnetic group"):
        SymOp.parse("-x,y,-1", affine=True, magnetic=True).describe()  # type: ignore[misc]
    with pytest.raises(symcrys.InvalidInputError, match="SymOp.describe"):
        SymOp([[1, 1], [0, 1]], [0, 0]).describe()
    w = Fraction(2**62 - 1, 2**62)
    with pytest.raises(symcrys.OverflowError, match="SymOp.describe"):
        SymOp([[-1, 0], [0, 1]], [w, 0]).describe()


# Wyckoff positions, site symmetries and orbits of points.


def test_the_wyckoff_positions_are_those_of_print() -> None:
    for key_type, printed, point_groups, periodic in FAMILIES:
        for g in printed:
            s = setting_of(key_type(g.symbol))
            positions = s.wyckoff_positions()
            assert [p.letter() for p in positions] == [p.letter for p in g.positions], g.symbol
            for position, p in zip(positions, g.positions):
                assert position.multiplicity() == p.multiplicity
                assert position.site_symmetry_symbol() == p.site
                assert [str(c) for c in position.coordinates()] == p.coordinates
                # A point of the position at general values of its parameters lies on it, with its
                # site symmetry, multiplicity and orbit.
                x = point(p.coordinates[0])
                assert s.wyckoff_position(x) == position
                site = s.site_symmetry(x)
                assert site.multiplicity == p.multiplicity and site.is_general == (p.site == "1")
                assert site.operations == position.site_symmetry_operations()
                assert site.point_group().key() is site_group(p.site, point_groups)
                # The site modulo the lattice, fixed by each operation (W, w + t) of its group.
                assert tuple(site.site) == reduced(x, periodic)
                ops = s.operations()
                for k, op, t in zip(site.operations, site.group, site.translations):
                    assert op.linear_part().tolist() == ops[k].linear_part().tolist()
                    assert list(op.point(site.site)) == list(site.site)
                    assert list(op.translation_part() - ops[k].translation_part()) == list(t)
                orbit = s.orbit(x)
                assert len(orbit) == p.multiplicity
                assert tuple(orbit[0].image) == reduced(x, periodic)
                assert {reduced(list(e.image), periodic) for e in orbit} == orbit_of(
                    g, p, periodic
                )
                assert sorted(i for e in orbit for i in e.operations) == list(range(len(ops)))


def test_a_point_in_floating_point_is_set_onto_its_position_within_the_tolerance() -> None:
    for key_type, printed, _, _ in FAMILIES:
        for g in printed:
            s = setting_of(key_type(g.symbol))
            positions = s.wyckoff_positions()
            for position, p in zip(positions, g.positions):
                # 1e-9 and 3e-9 off the position, which no line of the plane through it holds.
                near = [float(c) + d for c, d in zip(point(p.coordinates[0]), (1e-9, 3e-9))]
                assert s.wyckoff_position(near) == position
                assert s.site_symmetry(near).multiplicity == p.multiplicity
                assert len(s.orbit(near)) == p.multiplicity
                # Below the distance, the point is general.
                general = g.positions[0].multiplicity
                assert s.wyckoff_position(near, tolerance=1e-12) == positions[0]
                assert s.site_symmetry(near, tolerance=1e-12).multiplicity == general
                assert len(s.orbit(near, tolerance=1e-12)) == general
    # A point of a frieze is not reduced along b: of the printed positions of p11m, the one
    # whose coordinates hold 1/4,1 with its translations along a only, the most special.
    [p11m] = [g for g in FAMILIES[1][1] if g.symbol == "p11m"]
    q = [Fraction(1, 4), Fraction(1)]
    holding = [p for p in p11m.positions if printed_distance(q, p11m, p, 1) == 0]
    expected = min(holding, key=lambda p: p.multiplicity)
    assert FriezeGroup.P11m.standard_setting().wyckoff_position([0.25, 1.0]).letter() == (
        expected.letter
    )


def test_the_wyckoff_positions_of_the_point_groups_are_those_of_print() -> None:
    head = ["Group", "Page", "Multiplicity", "Letter", "Site symmetry", "Coordinates"]
    for group, _, multiplicity, letter, site, coordinates in table(PLANE_POINT_GROUPS, head):
        s = Setting(PlanePointGroup, group)
        found = {p.letter(): p for p in s.wyckoff_positions()}
        position = found[letter]
        assert position.multiplicity() == int(multiplicity)
        assert position.site_symmetry_symbol() == site
        assert [str(c) for c in position.coordinates()] == coordinates.split("; ")
        x = point(coordinates.split("; ")[0])
        assert s.wyckoff_position(x) == position
        assert s.site_symmetry(x).point_group().key() is site_group(site, PlanePointGroup)
    head = ["Short", "Axes", "Page", "Multiplicity", "Letter", "Site symmetry", "Coordinates",
            "Miller indices"]
    for short, axes, _, multiplicity, letter, site, coordinates, _ in table(WYCKOFF_POSITIONS,
                                                                           head):
        if axes:
            continue
        class_setting = Setting(CrystalClass, short)
        x = point(coordinates.split()[0])
        position = class_setting.wyckoff_position(x)
        assert (position.letter(), position.multiplicity()) == (letter, int(multiplicity))
        # The transcription notes that print reads 6mmm for the origin of 6/mmm, without the
        # slash (sic).
        printed_site = "6/mmm" if (short, letter, site) == ("6/mmm", "o", "6mmm") else site
        assert position.site_symmetry_symbol() == printed_site
        assert len(class_setting.orbit(x)) == int(multiplicity)


def own_parameters(coordinates: str) -> bool:
    """Whether each parameter of printed coordinates stands in one coordinate at most, so that
    each coordinate with a parameter takes every value (``1/2,x``, not ``x,x``)."""
    letters = re.findall(r"[xyz]", coordinates)
    return len(letters) == len(set(letters))


def printed_distance(
    x: list[Fraction], group: Group, position: Position, periodic: int
) -> Fraction:
    """The distance per coordinate of the point `x` to a printed position whose coordinates each
    have their own parameters (`docs/process/conventions.md`, "Points in floating point"): of each of
    its coordinates, with each centring and lattice translation, the largest distance of a fixed
    coordinate (a coordinate with its parameter takes every value), the least over them."""
    distances = []
    for coordinates in position.coordinates:
        for shift in centring(group):
            worst = Fraction(0)
            for i, (a, c, t) in enumerate(zip(x, coordinates.split(","), shift)):
                if re.search(r"[xyz]", c):
                    continue
                fixed = value(c, {}) + t
                if i < periodic:
                    worst = max(worst, min(abs(a - fixed - k) for k in range(-2, 3)))
                else:
                    worst = max(worst, abs(a - fixed))
            distances.append(worst)
    return min(distances)


def test_the_distances_to_the_positions_are_those_of_their_printed_coordinates() -> None:
    q = [Fraction(1, 10), Fraction(7, 3)]
    for key_type, printed, _, periodic in FAMILIES:
        for g in printed:
            s = setting_of(key_type(g.symbol))
            x = q[: len(g.positions[0].coordinates[0].split(","))]
            distances = s.wyckoff_distances(x)
            assert [d.position for d in distances] == s.wyckoff_positions()
            for d, p in zip(distances, g.positions):
                assert isinstance(d.distance, Fraction)
                # The nearest point lies on the position.
                assert s.wyckoff_position(d.point) == d.position
                if all(own_parameters(c) for c in p.coordinates):
                    assert d.distance == printed_distance(x, g, p, periodic), (g.symbol, p.letter)
    # The points and distances are exact, the points arrays that are not writeable; of a point in
    # floating point in floating point (`tests/test_lattices.py` holds them to print).
    s = PlaneGroup.P2mm.standard_setting()
    for d in s.wyckoff_distances([Fraction(1, 8), Fraction(3, 8)]):
        assert d.point.dtype == object and not d.point.flags.writeable
    for e in s.wyckoff_distances([0.125, 0.375]):
        assert isinstance(e.distance, float)
        assert e.point.dtype == np.float64 and not e.point.flags.writeable
    with pytest.raises(symcrys.NotFiniteError, match="Setting.wyckoff_distances"):
        s.wyckoff_distances([float("inf"), 0.0])
    with pytest.raises(TypeError, match="point holds Fraction and float entries"):
        s.wyckoff_distances([Fraction(1, 8), 0.375])  # type: ignore[list-item]


# Symmetry elements and asymmetric units.


def test_the_symmetry_elements_hold_the_printed_operations() -> None:
    for key_type, printed, _, _ in FAMILIES:
        for g in printed:
            elements = setting_of(key_type(g.symbol)).symmetry_elements()
            for symbol, location in (op for ops in g.operations for op in ops):
                kind = kind_of(symbol)
                if kind in (AffineOperationKind.Identity, AffineOperationKind.Translation):
                    continue
                at = [e for e in elements if str(e.location) == location]
                assert len(at) == 1, (g.symbol, symbol, location)
                [e] = at
                if kind is AffineOperationKind.Rotation:
                    n = int(symbol.rstrip("+-"))
                    assert e.kind is SymmetryElementKind.Rotation and e.n % n == 0
                    assert e.dimension() == 0 and e.axis is None
                else:
                    expected = (SymmetryElementKind.Mirror if kind is AffineOperationKind.Reflection
                                else SymmetryElementKind.Glide)
                    assert e.kind is expected and e.n == 2 and e.axis is not None
                    is_mirror = e.kind is SymmetryElementKind.Mirror
                    assert (e.intrinsic_translation is None) == is_mirror
                assert not e.has_time_reversal and e.inversion_point is None


def printed_points(
    group: Group, lower: Fraction, upper: Fraction
) -> list[tuple[tuple[Fraction, ...], int]]:
    """The translates within the box from `lower` to `upper` in each coordinate, boundary
    included, of the printed positions of a plane or line group that are points with a site
    symmetry, each with the n of its element: the rotation of its site symmetry in the plane,
    2 of the mirror on the line."""
    n = len(group.positions[0].coordinates[0].split(","))
    found = set()
    for p in group.positions:
        if re.search(r"[xyz]", p.coordinates[0]) or p.site == "1":
            continue
        rotation = int(p.site[0]) if n == 2 else 2
        for c in p.coordinates:
            for t in centring(group):
                for k in itertools.product(range(-2, 3), repeat=n):
                    v = tuple(value(a, {}) + b + j for a, b, j in zip(c.split(","), t, k))
                    if all(lower <= a <= upper for a in v):
                        found.add((v, rotation))
    return sorted(found)


def test_the_rotation_points_in_a_cell_are_the_printed_special_points() -> None:
    # The elements at points within the cell, boundary included, are the translates of the
    # printed positions that are points with a site symmetry, each with the rotation of its site
    # symmetry (in the plane) or the mirror (on the line); so are those in a box of one point.
    for key_type, printed, _, _ in (FAMILIES[0], FAMILIES[2]):
        for g in printed:
            s = setting_of(key_type(g.symbol))
            n = len(g.positions[0].coordinates[0].split(","))
            for lower, upper in ((0, 1), (0, 0)):
                elements = s.symmetry_elements_in([lower] * n, [upper] * n)
                found = sorted(
                    (tuple(Fraction(c) for c in str(e.location).split(",")), e.n)
                    for e in elements
                    if e.dimension() == 0
                )
                assert found == printed_points(g, Fraction(lower), Fraction(upper)), g.symbol
            cell = s.symmetry_elements_in([0] * n, [1] * n)
            assert all(e in cell for e in s.symmetry_elements())
    # A box that meets more elements than the crate lists, and the refusals.
    p4 = PlaneGroup.P4.standard_setting()
    with pytest.raises(symcrys.SymmetryElementsExceededError):
        PlaneGroup.P6mm.standard_setting().symmetry_elements_in([0, 0], [10**6, 10**6])
    with pytest.raises(symcrys.InvalidInputError, match="Setting.symmetry_elements_in"):
        p4.symmetry_elements_in([1, 0], [0, 1])
    with pytest.raises(TypeError, match="lower must be an int or a Fraction, not float"):
        p4.symmetry_elements_in([0.0, 0], [1, 1])  # type: ignore[list-item]
    with pytest.raises(ValueError, match="upper has 3 entries, where the setting is of dimen"):
        p4.symmetry_elements_in([0, 0], [1, 1, 1])
    with pytest.raises(
        symcrys.OverflowError, match="Setting.symmetry_elements_in: the denominator of entry 0 of "
    ):
        p4.symmetry_elements_in([Fraction(1, 2**63), 0], [1, 1])


def test_the_symmetry_elements_of_a_point_group() -> None:
    # The elements of mmm are the special positions of print, the centre, the three twofold axes
    # and the three mirrors (ITA 2016 Table 3.2.3.2, p. 748).
    head = ["Short", "Axes", "Page", "Multiplicity", "Letter", "Site symmetry", "Coordinates",
            "Miller indices"]
    rows = [r for r in table(WYCKOFF_POSITIONS, head) if r[0] == "mmm" and not r[1]]
    elements = CrystalClass.Mmm.standard_setting().symmetry_elements()
    assert {str(e.location) for e in elements} == {r[6].split()[0] for r in rows if r[5] != "1"}
    centre = [e for e in elements if e.kind is SymmetryElementKind.Centre]
    assert [(str(e.location), e.n, e.dimension()) for e in centre] == [("0,0,0", 1, 0)]


def test_the_asymmetric_units_are_those_of_print() -> None:
    for key_type, printed, _, _ in FAMILIES:
        for g in printed:
            unit = setting_of(key_type(g.symbol)).asymmetric_unit()
            n = len(g.positions[0].coordinates[0].split(","))
            found = [(list(i.coefficients), i.bound) for i in unit.inequalities()]
            assert found == inequalities(g.fields["Asymmetric unit"], n), g.symbol
            # The text is the printed one, that of each condition its part; Litvin prints the unit
            # of the line group p1 in the coordinate z.
            text = g.fields["Asymmetric unit"]
            if key_type is LineGroup:
                text = text.split(" (")[0].replace("z", "x")
            assert str(unit).replace("≤", "<=") == text, g.symbol
            conditions = unit.conditions()
            assert [str(c).replace("≤", "<=") for c in conditions] == text.split("; "), g.symbol
            assert [e for c in conditions for e in c.inequalities()] == unit.inequalities()
            for e in unit.inequalities():
                assert Inequality.parse(str(e), dimension=n) == e
            if "Vertices" in g.fields:
                assert [list(v) for v in unit.vertices()] == [
                    [Fraction(c) for c in v.split(",")] for v in g.fields["Vertices"].split("; ")
                ]
            # Each facet lies on its inequality, each vertex within every inequality, each
            # direction within the cone of the inequalities.
            ineqs = unit.inequalities()
            vertices = unit.vertices()
            for f in unit.facets():
                e = ineqs[f.inequality]
                assert all(sum(a * b for a, b in zip(e.coefficients, vertices[v])) == e.bound
                           for v in f.vertices)
            for v in vertices:
                assert all(sum(a * b for a, b in zip(e.coefficients, v)) <= e.bound for e in ineqs)
            # The directions in which the unit is unbounded, of the cone a·d ≤ 0 of the printed
            # inequalities: the units of print are bounded but along b, where a frieze has a strip
            # or a half-strip (ITC Vol. E § 1.2.8.1, p. 15), so that its edges are the axes in the
            # cone, of the directions ±a, ±b.
            axes = [[s if i == j else 0 for j in range(n)] for i in range(n) for s in (1, -1)]
            printed_ineqs = inequalities(g.fields["Asymmetric unit"], n)
            cone = [d for d in axes
                    if all(sum(a * b for a, b in zip(c, d)) <= 0 for c, _ in printed_ineqs)]
            assert sorted(list(d) for d in unit.directions()) == sorted(cone), g.symbol
            if n == 2:
                assert set(unit.edges()) <= {f.inequality for f in unit.facets()}
            else:
                with pytest.raises(ValueError, match="AsymmetricUnit.edges: a question of the "
                                                     "units of the plane"):
                    unit.edges()


# Coordinates.


def test_the_point_of_printed_coordinates_is_their_value_for_the_values_of_the_parameters() -> None:
    # Each printed coordinate evaluated term by term (`value`), beside the point of the crate, exact
    # and in floating point.
    given = [Fraction(1, 7), Fraction(-2, 5), Fraction(3, 11)]
    count = 0
    for _, printed, _, _ in FAMILIES:
        for g in printed:
            for p in g.positions:
                for c in p.coordinates:
                    terms = c.split(",")
                    values = given[: len(terms)]
                    expected = [value(t, dict(zip("xyz", values))) for t in terms]
                    coordinates = Coordinates.parse(c)
                    assert list(coordinates.substitute(values)) == expected, c
                    point = coordinates.substitute([float(x) for x in values])
                    assert np.allclose(point, [float(x) for x in expected], rtol=1e-15), c
                    count += 1
    assert count > 100
    line = Coordinates.parse("x,x+1/2")
    assert line.substitute([0, 0.5]).dtype == np.float64
    with pytest.raises(ValueError, match="^Coordinates.substitute: values has 3 entries, where the "
                                         "space of the coordinates is of dimension 2"):
        line.substitute([1, 2, 3])
    with pytest.raises(symcrys.NotFiniteError, match=r"^Coordinates\.substitute: "):
        line.substitute([0.5, float("nan")])
    with pytest.raises(symcrys.OverflowError, match=r"^Coordinates\.substitute: "):
        line.substitute([2**63 - 1, 0])


def test_coordinates_are_read_and_written_as_print_writes_them() -> None:
    for _, printed, _, _ in FAMILIES:
        for g in printed:
            for p in g.positions:
                for c in p.coordinates:
                    coordinates = Coordinates.parse(c)
                    assert str(coordinates) == c
                    terms = c.split(",")
                    variables = "xyz"[: len(terms)]
                    assert cast(Any, coordinates.linear.tolist()) == [
                        [int(linear(t).get(v, 0)) for v in variables] for t in terms
                    ]
                    zero = dict.fromkeys(variables, Fraction(0))
                    assert list(coordinates.constant) == [value(t, zero) for t in terms]
                    again = Coordinates(coordinates.linear, coordinates.constant)
                    assert again == coordinates and hash(again) == hash(coordinates)
                    assert pickle.loads(pickle.dumps(again)) == again
                    assert copy.deepcopy(again) == again
                    assert eval(repr(again), {"Coordinates": Coordinates, "Fraction": Fraction}) \
                        == again
    assert str(Coordinates.from_linear([[1, 0], [1, 0]])) == "x,x"
    assert Coordinates.parse("x") != Coordinates.parse("x,0")
    with pytest.raises(symcrys.ParseError, match="is not one coordinate for each of the param"):
        Coordinates.parse("x,w")
    # The terms of a coordinate read in any order, each letter and the constant once.
    assert Coordinates.parse("1/2-x,y") == Coordinates.parse("-x+1/2,y")
    assert str(Coordinates.parse("1/2-x,y")) == "-x+1/2,y"
    with pytest.raises(symcrys.ParseError) as raised:
        Coordinates.parse("x+x,y")
    assert str(raised.value) == (
        'Coordinates.parse: "x+x,y" is not one coordinate for each of the parameters x, y, each a '
        "sum of terms in them and a constant, separated by commas where there are several, such as "
        "-x+1/2,y; x stands twice in x+x, where each letter stands once: write it once, with the "
        "sum of its coefficients, or leave it out where the sum is zero"
    )
    with pytest.raises(TypeError, match="text must be a str, not int"):
        Coordinates.parse(1)  # type: ignore[arg-type]
    with pytest.raises(ValueError, match="constant has 1 entry, where linear is of dimension 2"):
        Coordinates([[1, 0], [0, 1]], [0])
    with pytest.raises(TypeError, match="must be an int or a Fraction, not float"):
        Coordinates([[1]], [0.5])  # type: ignore[list-item]
    with pytest.raises(ValueError, match="symcrys takes the dimensions 1, 2 and 3"):
        Coordinates.from_linear(np.identity(4, dtype=np.int64))
    with pytest.raises(symcrys.OverflowError):
        Coordinates([[1]], [Fraction(1, 2**63)])


# The results and the refusals.


def test_an_inequality_is_made_read_written_and_refused() -> None:
    e = Inequality([2, -1], 1)
    assert str(e) == "x ≤ (1 + y)/2" and repr(e) == "Inequality([2, -1], 1)"
    for text in ("x <= (1+y)/2", "2x - y ≤ 1", "4x ≤ 2 + 2y"):
        assert Inequality.parse(text, dimension=2) == e
    assert e != Inequality([4, -2], 2) and e != Inequality([2, -1, 0], 1)
    assert pickle.loads(pickle.dumps(e)) == copy.deepcopy(e) == e and hash(copy.copy(e)) == hash(e)
    refusals: list[tuple[str, type[Exception]]] = [
        ("0 ≤ x ≤ 1/2", symcrys.ParseError),
        ("y ≤ min(1 - x, x)", symcrys.ParseError),
        ("x ≥ 0", symcrys.ParseError),
        ("x ≤ x", symcrys.InvalidInputError),
        ("x ≤ 1/0", symcrys.DivisionByZeroError),
        (f"x ≤ {2**63}", symcrys.OverflowError),
    ]
    for text, error in refusals:
        with pytest.raises(error, match=r"^Inequality\.parse: "):
            Inequality.parse(text, dimension=2)
    # A text of another dimension is refused with the dimension in which it is read.
    with pytest.raises(symcrys.ParseError, match="z is no letter of dimension 2.*3 as the dimension"):
        Inequality.parse("z ≤ 1", dimension=2)
    with pytest.raises(ValueError, match=r"^Inequality\.parse: "):
        Inequality.parse("x ≤ 1", dimension=4)
    with pytest.raises(TypeError):
        Inequality.parse("x ≤ 1")  # type: ignore[call-arg]
    with pytest.raises(ValueError, match=r"^Inequality: "):
        Inequality([], 0)
    with pytest.raises(TypeError, match=r"^Inequality: "):
        Inequality([0.5], 0)  # type: ignore[list-item]
    with pytest.raises(symcrys.OverflowError, match=r"^Inequality: "):
        Inequality([1], 2**63)


def test_the_results_are_values() -> None:
    s = PlaneGroup.P4gm.standard_setting()
    results: list[Any] = [
        s.describe_operations()[7],
        s.wyckoff_positions()[1],
        s.wyckoff_distances([Fraction(1, 3), Fraction(1, 5)])[1],
        s.wyckoff_distances([Fraction(1, 4), Fraction(1, 2)])[1],
        s.symmetry_elements()[0],
        s.asymmetric_unit(),
        s.asymmetric_unit().conditions()[0],
        s.asymmetric_unit().facets()[0],
        s.site_symmetry([Fraction(1, 2), 0]),
        s.orbit([0.5, 0.0])[0],
    ]
    for value_ in results:
        assert type(value_).__name__ in repr(value_)
        assert copy.copy(value_) is value_ and copy.deepcopy(value_) is value_
        with pytest.raises(TypeError):
            pickle.dumps(value_)
    assert isinstance(results[0], AffineOperationDescription)
    assert isinstance(results[1], WyckoffPosition) and isinstance(results[2], WyckoffDistance)
    assert isinstance(results[4], SymmetryElement) and isinstance(results[5], AsymmetricUnit)
    assert isinstance(results[6], AsymmetricUnitCondition) and isinstance(results[7], Facet)
    # Hashable where the crate's type is.
    for hashable in (results[0], results[4], results[6], results[7]):
        assert hash(hashable) == hash(copy.copy(hashable))
    for unhashable in (results[1], results[2], results[5], results[8]):
        with pytest.raises(TypeError):
            hash(unhashable)
    # Equal to the same result, not to another.
    assert results[1] == s.wyckoff_positions()[1] != s.wyckoff_positions()[0]
    assert results[2] == s.wyckoff_distances([Fraction(1, 3), Fraction(1, 5)])[1]
    assert results[2] != results[3]
    assert results[5] == s.asymmetric_unit() != PlaneGroup.P4.standard_setting().asymmetric_unit()
    # The arrays of the results are not writeable.
    assert not results[8].site.flags.writeable and results[8].site.dtype == object
    assert not results[9].image.flags.writeable and results[9].image.dtype == np.float64


def test_the_refusals_of_the_questions_of_points() -> None:
    p4mm = PlaneGroup.P4mm.standard_setting()
    m = Setting(PlanePointGroup, "m")
    with pytest.raises(TypeError) as direction:
        p4mm.site_symmetry(Uvw(1, 0))  # type: ignore[call-overload]
    assert str(direction.value) == (
        "Setting.site_symmetry: symcrys answers it of a Uvw for the settings of "
        "CrystalClass, MagneticPointGroup, PlanePointGroup and LinePointGroup, not of PlaneGroup"
    )
    with pytest.raises(TypeError, match="Setting.orbit: symcrys answers it of an Hkl"):
        p4mm.orbit(Hkl(1, 0))  # type: ignore[call-overload]
    # The questions of points, as a caller of any types calls them.
    questions: list[Any] = [p4mm.site_symmetry, p4mm.orbit, p4mm.wyckoff_position,
                            m.site_symmetry]
    for question in questions:
        with pytest.raises(TypeError, match="an exact point is decided exactly: pass a "
                                             "tolerance with a point in floating point only"):
            question([0, 0], tolerance=1e-3)
        with pytest.raises(ValueError, match="x has 3 entries, where the setting is of dim"):
            question([0, 0, 0])
        with pytest.raises(symcrys.NotFiniteError):
            question([float("nan"), 0.0])
        with pytest.raises(symcrys.InvalidToleranceError):
            question([0.0, 0.0], tolerance=-1.0)
        with pytest.raises(TypeError, match="tolerance must be a float or an int, not str"):
            question([0.0, 0.0], tolerance="1")
        with pytest.raises(symcrys.OverflowError):
            question([Fraction(1, 2**63), 0])
        with pytest.raises(TypeError, match="Fraction and float entries"):
            question([Fraction(1, 2), 0.5])
    with pytest.raises(TypeError, match="a Uvw is decided exactly"):
        m.site_symmetry(Uvw(1, 0), tolerance=1e-3)  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="an Hkl is decided exactly"):
        m.orbit(Hkl(1, 0), tolerance=1e-3)  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="x must be a Uvw, an Hkl or a point"):
        questions[0]({0, 1})
    with pytest.raises(ValueError, match="x is a number, where a vector is asked"):
        questions[1](0.5)
    with pytest.raises(TypeError, match="x must be a vector, a sequence or an array, not str"):
        questions[2]("0,0")
    # The image -y,x-y of 1.7·10³⁰⁸,-1.7·10³⁰⁸ under the threefold rotation exceeds the range of
    # floating point.
    with pytest.raises(symcrys.OutOfRangeError, match="Setting.orbit"):
        PlanePointGroup.Three.standard_setting().orbit([1.7e308, -1.7e308])
    # The distances.
    with pytest.raises(TypeError, match="point must be a vector, a sequence or an array, not "
                                         "symcrys.Uvw"):
        p4mm.wyckoff_distances(Uvw(0, 0))  # type: ignore[call-overload]
    with pytest.raises(symcrys.OverflowError, match="Setting.wyckoff_distances"):
        LineGroup.Pm.standard_setting().wyckoff_distances([Fraction(1, 2**62 + 1)])
    with pytest.raises(ValueError, match="point has 1 entry, where the setting is of dimension 2"):
        p4mm.wyckoff_distances([0])
    # A question of one kind of family asked of another.
    for name in ("asymmetric_unit", "point_group"):
        with pytest.raises(TypeError, match=f"Setting.{name}: symcrys answers it for the "
                                            "settings of PlaneGroup, FriezeGroup and LineGroup, "
                                            "not of PlanePointGroup"):
            getattr(m, name)()
    with pytest.raises(TypeError, match="Setting.symmetry_elements_in: symcrys answers it"):
        m.symmetry_elements_in([0, 0], [1, 1])  # type: ignore[misc]
    with pytest.raises(TypeError, match="Setting.crystal_forms: symcrys answers it for the "
                                        "settings of CrystalClass, PlanePointGroup and "
                                        "LinePointGroup, not of PlaneGroup"):
        p4mm.crystal_forms()  # type: ignore[misc]
    with pytest.raises(TypeError, match="Setting.symbol_positions: symcrys answers it for the "
                                        "settings of CrystalClass, MagneticPointGroup, "
                                        "PlanePointGroup and LinePointGroup, not of PlaneGroup"):
        p4mm.symbol_positions()  # type: ignore[misc]
