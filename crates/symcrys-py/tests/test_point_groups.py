"""The point groups of every family (`crates/MAPPING.md`, "Keys and settings", the modules of the
families): the keys of the crystal classes, the plane point groups and the point groups of the
line with their settings, operations, symbols, properties, descriptions of operations, positions
of the symbols, site symmetries and orbits of directions and faces, and crystal forms. The
expected values are read from the transcriptions of print in `references/` (`printed.py`), which
the crate's tests hold to print: ITA 2016 Tables 1.3.4.1, 1.4.2.1–1.4.2.3, 2.1.1.1, 2.1.3.1,
3.2.1.3, 3.2.2.1, 3.2.3.1 and 3.2.3.2, ITA 2006 Part 7 and Litvin's tables of one dimension.
"""

from __future__ import annotations

import re
from fractions import Fraction

import pytest
import symcrys
from printed import indices, section, table, text
from symcrys import (
    AffineGroup,
    CoordinateChange,
    CrystalForm,
    Hkl,
    OperationDescription,
    Setting,
    SymbolicIndices,
    SymOp,
    TensorProperty,
    Uvw,
)
from symcrys.crystal_classes import (
    CrystalClass,
    CrystalFamily,
    CrystalFormType,
    CrystalSystem,
    Eigensymmetry,
    HhlCondition,
)
from symcrys.lattices import AxialSystem, LatticeSystem, PlaneLatticeSystem, UniqueAxis
from symcrys.line_point_groups import LineCrystalFormType, LinePointGroup
from symcrys.magnetic_point_groups import MagneticPointGroup
from symcrys.plane_point_groups import (
    PlaneCrystalFamily,
    PlaneCrystalFormType,
    PlaneCrystalSystem,
    PlanePointGroup,
)

HEADLINES = "itc/vol-a-table-3.2.3.2-headlines.md"
GENERAL_POSITIONS = "itc/vol-a-table-3.2.3.2-general-positions.md"
WYCKOFF_POSITIONS = "itc/vol-a-table-3.2.3.2-wyckoff-positions.md"
FACE_FORMS = "itc/vol-a-table-3.2.3.2-face-forms.md"
GENERAL_FACES = "itc/vol-a-table-3.2.3.2-general-faces.md"
FORM_TYPES = "itc/vol-a-table-3.2.1.3-crystal-forms.md"
PROPERTIES = "itc/vol-a-table-3.2.2.1.md"
PLANE_POINT_GROUPS = "itc/vol-a-table-3.2.3.1.md"
SYSTEMS = "itc/vol-a-table-2.1.1.1.md"
LATTICE_SYSTEMS = "itc/vol-a-table-1.3.4.1.md"
DIRECTIONS = "itc/vol-a-table-2.1.3.1.md"
PLANE_DIRECTIONS = "itc/vol-a-table-2.1.3.1-plane.md"
SEITZ = "itc/vol-a-2016-tables-1.4.2-seitz.md"
OPERATIONS_2006 = "itc/vol-a-2006-symmetry-operations.md"
LINE = "litvin/magnetic-space-groups-2007-line-groups.md"
MAGNETIC = "itc/vol-d-table-1.5.2.3.md"

SYSTEMS_HEAD = [
    "Crystal family",
    "Symbol",
    "Crystal system",
    "Crystallographic point groups",
    "No. of space groups",
    "Restrictions on cell parameters",
    "Parameters to be determined",
    "Bravais lattices",
]
DIRECTIONS_HEAD = ["Lattice", "Primary", "Secondary", "Tertiary"]


def setting(short: str, axes: str) -> Setting[CrystalClass]:
    """The setting of an entry of ITA 2016 Table 3.2.3.2, by its short symbol and its axes."""
    key = CrystalClass(short)
    if "rhombohedral" in axes:
        return key.setting_with(axes=AxialSystem.Rhombohedral)
    if axes.startswith("unique axis"):
        return key.setting_with(unique_axis=UniqueAxis(axes[-1]))
    return Setting(CrystalClass, short)


def entries(path: str, head: list[str]) -> dict[tuple[str, str], list[list[str]]]:
    """The rows of a transcription of Table 3.2.3.2 by the entry they belong to, its short symbol
    and its axes, in printed order."""
    found: dict[tuple[str, str], list[list[str]]] = {}
    for row in table(path, head):
        found.setdefault((row[0], row[1]), []).append(row)
    return found


def names(printed: str) -> list[str]:
    """The names of a printed name of a form: ``Sphenoid, dome, or dihedron`` gives sphenoid,
    dome, dihedron."""
    parts = re.split(r", or | or |, ", printed.lower())
    return [p for p in parts if p]


def groups(cell: str) -> list[tuple[str, str]]:
    """The point groups of a cell of Table 2.1.1.1 with their box markers (``4/m (L)`` gives
    (``4/m``, ``L``))."""
    found = []
    for item in cell.split(", "):
        symbol, _, marker = item.partition(" (")
        found.append((symbol, marker.rstrip(")")))
    return found


def directions(cell: str) -> list[str]:
    """The directions of a cell of Table 2.1.3.1 in printed order (``{[100], [010]}``)."""
    return re.findall(r"\[[-0-9]+\]", cell)


# Keys and settings.


def test_every_printed_entry_is_a_setting_with_its_symbols_system_and_axes() -> None:
    rows = table(HEADLINES, ["System", "Short", "Full", "Schoenflies", "Axes", "Page"])
    assert len(rows) == 45
    printed = set()
    for system, short, full, schoenflies, axes, _ in rows:
        s = setting(short, axes)
        assert s.symbol() == short
        if full:
            assert s.full_symbol() == full
        assert s.key().schoenflies_symbol() == schoenflies
        assert s.key().crystal_system() is CrystalSystem[system]
        if axes.endswith(" axes"):
            assert s.axes() is AxialSystem[axes.split()[0].capitalize()]
        if axes.startswith("unique axis"):
            assert s.unique_axis() is UniqueAxis(axes[-1])
        # The text form reads back as the setting, with the class of its family.
        assert Setting(CrystalClass, str(s)) == s
        assert s in s.key().settings()
        assert s.key().setting(s.number()) == s
        printed.add(s)
    # Every printed entry is a setting of its own; the standard setting of each class is printed.
    assert len(printed) == 45
    assert {c.standard_setting() for c in CrystalClass} <= printed


def test_the_settings_of_a_key_are_numbered_from_one_the_first_the_standard_setting() -> None:
    for key in [*CrystalClass, *PlanePointGroup, *LinePointGroup]:
        settings = key.settings()
        assert [s.number() for s in settings] == list(range(1, len(settings) + 1))
        assert settings[0] == key.standard_setting() and settings[0].is_standard()
        assert all(s.key() is key and Setting(type(key), str(s)) == s for s in settings)
        assert key.setting_with() == key.standard_setting()
        assert key.symbol() == str(key)
    for family in (CrystalClass, PlanePointGroup, LinePointGroup):
        assert [k.ordinal() for k in family] == list(range(len(family)))


def test_a_setting_is_selected_by_its_symbol_and_the_criteria_of_its_family() -> None:
    # 312 and 321 (ITA 2016 p. 754), the symbol shared by both axes of -3m (pp. 758–759), and the
    # two orientations of 3m in the plane (ITA 2016 p. 744).
    assert CrystalClass.Three2.setting_with(symbol="312").symbol() == "312"
    m = CrystalClass.Bar3M
    assert m.setting_with(symbol="-3m").is_standard()
    rhombohedral = m.setting_with(symbol="-3m", axes=AxialSystem.Rhombohedral)
    assert rhombohedral.axes() is AxialSystem.Rhombohedral
    assert CrystalClass.TwoOverM.setting_with(unique_axis=UniqueAxis.C).unique_axis() is (
        UniqueAxis.C
    )
    assert PlanePointGroup.ThreeM.setting_with(symbol="31m").symbol() == "31m"
    assert LinePointGroup.M.setting_with(symbol="-1").key() is LinePointGroup.M


def printed_change(number: str, along: bool = True, dimension: int = 3) -> CoordinateChange:
    """The change of row `number` of ITA 2016 Table 1.5.1.1 (pp. 77–80), its P along the arrow and
    its Q against it, of its first `dimension` rows and columns."""
    head = ["No.", "Page", "Transformation", "P", "Q", "Crystal system"]
    [row] = [r for r in table("itc/vol-a-2016-table-1.5.1.1.md", head) if r[0] == number]
    cell = row[3] if along else row[4]
    rows = [[Fraction(e) for e in r.split()] for r in cell.split(";")]
    return CoordinateChange.from_linear([r[:dimension] for r in rows[:dimension]])


def test_a_setting_has_the_printed_change_from_the_standard_setting() -> None:
    # The settings of the crystal classes in the bases of Table 1.5.1.1: unique axis b → c and
    # b → a (rows 4 and 5), `cab` against row 10, the cell C₁ (row 14), the cell H₁ (row 25), and
    # rhombohedral axes against row 16; `31m` of the plane in the block of a and b of row 25.
    cases = [
        (CrystalClass.TwoOverM.setting_with(unique_axis=UniqueAxis.C), printed_change("4")),
        (CrystalClass.TwoOverM.setting_with(unique_axis=UniqueAxis.A), printed_change("5")),
        (CrystalClass.Mm2.setting_with(symbol="2mm"), printed_change("10", along=False)),
        (CrystalClass.Bar42M.setting_with(symbol="-4m2"), printed_change("14")),
        (CrystalClass.Three2.setting_with(symbol="312"), printed_change("25")),
        (
            CrystalClass.Bar3M.setting_with(axes=AxialSystem.Rhombohedral),
            printed_change("16", along=False),
        ),
    ]
    for setting, change in cases:
        assert setting.change_from_standard() == change, str(setting)
        standard = setting.key().standard_setting().operations()
        assert sorted(str(op.transformed(change)) for op in standard) == sorted(
            map(str, setting.operations())
        )
    p31m = PlanePointGroup.ThreeM.setting_with(symbol="31m")
    assert p31m.change_from_standard() == printed_change("25", dimension=2)
    # The identity for a standard setting.
    for family, dimension in [(CrystalClass, 3), (PlanePointGroup, 2), (LinePointGroup, 1)]:
        for key in family:
            change = key.standard_setting().change_from_standard()
            assert change == CoordinateChange.identity(dimension)


def test_the_point_group_of_the_operations_of_a_setting_has_its_change() -> None:
    for setting in CrystalClass.Bar3M.settings():
        found = setting.site_symmetry([0, 0, 0]).point_group()
        assert found.setting() == setting
        assert found.change_from_standard() == setting.change_from_standard()
    p31m = PlanePointGroup.ThreeM.setting_with(symbol="31m")
    ops = [SymOp.parse(str(op), affine=True) for op in p31m.operations()]
    found = AffineGroup(ops).point_group()
    assert found.setting() == p31m
    assert found.change_from_standard() == p31m.change_from_standard()


def shubnikov(symbol: str) -> str:
    """A Shubnikov symbol as the transcription of ITC Vol. D Table 1.5.2.3 writes it: an
    underlined character with a leading ``_``, an overlined one with a leading ``-``, and the
    centred dot as ``.``."""
    out: list[str] = []
    for c in symbol:
        if c == "̲":
            out[-1] = "_" + out[-1]
        elif c == "̅":
            out[-1] = "-" + out[-1]
        else:
            out.append("." if c == "·" else c)
    return "".join(out)


def test_a_crystal_class_has_its_printed_shubnikov_symbol() -> None:
    # ITC Vol. D Table 1.5.2.3 (pp. 111–112): the rows of the crystal classes, without primes.
    head = ["System", "Schoenflies", "Shubnikov", "Short", "Full", "Symmetry operators"]
    rows = [r for r in table(MAGNETIC, head) if "'" not in r[3]]
    assert len(rows) == 32
    for _, schoenflies, symbol, short, _, _ in rows:
        key = CrystalClass(short)
        assert shubnikov(key.shubnikov_symbol()) == symbol, short
        assert key.schoenflies_symbol() == schoenflies.replace("S6", "C3i")


# Operations.


def test_the_operations_of_each_setting_are_its_printed_general_position() -> None:
    rows = table(GENERAL_POSITIONS, ["Short", "Axes", "Page", "Multiplicity", "General position"])
    assert len(rows) == 45
    for short, axes, _, multiplicity, triplets in rows:
        s = setting(short, axes)
        operations = s.operations()
        assert [str(op) for op in operations] == triplets.split(), short
        assert s.key().order() == int(multiplicity) == len(operations)
        # The text of each operation reads back as the operation.
        assert all(SymOp.parse(str(op)) == op for op in operations)


def test_the_point_groups_of_the_plane_and_the_line_have_their_printed_operations() -> None:
    rows = table(
        PLANE_POINT_GROUPS,
        ["Group", "Page", "Multiplicity", "Letter", "Site symmetry", "Coordinates"],
    )
    general = [r for r in rows if r[4] == "1"]
    assert len(general) == 11
    for group, _, multiplicity, _, _, coordinates in general:
        s = Setting(PlanePointGroup, group)
        assert s.symbol() == group
        assert [str(op) for op in s.operations()] == coordinates.split("; ")
        assert s.key().order() == int(multiplicity)
    # The line: 1 and m ≡ -1, the point groups of the line groups p1 and pm (ITA 2016
    # § 2.1.3.16, p. 172).
    line = section(LINE, "ITA 2016 § 2.1.3.16")
    for key, pattern in [
        (LinePointGroup.One, r"`p1`: one general position, (.+?)\. "),
        (LinePointGroup.M, r"`pm`: general position (.+?);"),
    ]:
        printed = re.search(pattern, line)
        assert printed is not None
        positions = printed.group(1).split(", ")
        assert [str(op) for op in key.standard_setting().operations()] == positions
        assert key.order() == len(positions)


def test_the_generators_are_the_printed_selected_generators() -> None:
    # ITA 2006 Part 7: "Generators selected" of the symmorphic group of each setting, numbered in
    # the order of its general position, which is that of the class.
    entries = re.findall(
        r"^## (.+?) — No\. .*?\n(.*?)(?=^## |\Z)", text(OPERATIONS_2006), re.M | re.S
    )
    assert len(entries) == 45
    for heading, body in entries:
        short, _, axes = heading.partition(", ")
        selected = re.search(r"Generators selected \(p\. \d+\): (.+)", body)
        assert selected is not None, heading
        numbers = re.findall(r"\((\d+)\)", selected.group(1))
        s = setting(short, axes)
        operations = s.operations()
        assert s.generators() == [operations[int(n) - 1] for n in numbers], heading


# Properties and classifications.


def test_the_properties_of_the_classes_are_those_of_table_3_2_2_1() -> None:
    head = [
        "System",
        "Laue class",
        "Group",
        "Rank-1 (pyroelectricity)",
        "Rank-3 (piezo/SHG)",
        "Enantiomorphism",
        "Axial rank-2 (optical activity)",
    ]
    laue = ""
    noncentrosymmetric = set()
    for system, laue_class, group, pyro, piezo, enantiomorphic, optical in table(PROPERTIES, head):
        if system in ("Icosahedral", "Spherical"):
            continue
        laue = laue_class or laue
        key = CrystalClass(group)
        noncentrosymmetric.add(key)
        assert key.laue_class() is CrystalClass(laue)
        assert key.is_polar() == pyro.startswith("+")
        assert key.allows_property(TensorProperty.Pyroelectric) == pyro.startswith("+")
        assert key.allows_property(TensorProperty.Piezoelectric) == piezo.startswith("+")
        assert key.allows_property(TensorProperty.Gyrotropic) == optical.startswith("+")
        assert key.is_enantiomorphic() == (enantiomorphic == "+")
    assert len(noncentrosymmetric) == 21
    for key in CrystalClass:
        assert key.is_centrosymmetric() == (key not in noncentrosymmetric)
        assert key.allowed_properties() == [p for p in TensorProperty if key.allows_property(p)]


def test_the_systems_families_and_laue_classes_are_those_of_table_2_1_1_1() -> None:
    space, rest = text(SYSTEMS).split("## Two dimensions")
    plane, line = rest.split("## One dimension")
    family = ""
    for row in table(space, SYSTEMS_HEAD):
        family = row[0].split()[0] if row[0] else family
        if not row[3]:
            continue
        system = CrystalSystem[row[2]]
        assert system.crystal_family() is CrystalFamily[family]
        if row[0]:
            assert CrystalFamily[family].symbol() == row[1]
        for symbol, marker in groups(row[3]):
            key = CrystalClass(symbol)
            assert key.crystal_system() is system
            assert (key.laue_class() is key) == (marker in ("L", "H")), symbol
    for row in table(plane, SYSTEMS_HEAD):
        plane_system = PlaneCrystalSystem[row[2]]
        assert plane_system.crystal_family() is PlaneCrystalFamily[row[0].split()[0]]
        assert plane_system.crystal_family().symbol() == row[1]
        assert plane_system.lattice_systems() == [PlaneLatticeSystem[row[2]]]
        for symbol, marker in groups(row[3]):
            plane_key = PlanePointGroup(symbol)
            assert plane_key.crystal_system() is plane_system
            assert plane_key.lattice_systems() == plane_system.lattice_systems()
            assert (plane_key.laue_class() is plane_key) == (marker in ("L", "H")), symbol
            if marker == "H":
                assert PlaneLatticeSystem[row[2]].holohedry() is plane_key
    [row] = table(line, SYSTEMS_HEAD)
    for symbol, marker in groups(row[3]):
        line_key = LinePointGroup(symbol)
        assert (line_key.laue_class() is line_key) == (marker == "H")
        assert line_key.is_centrosymmetric() == (marker == "H")
        assert line_key.is_polar() == line_key.is_enantiomorphic() == (marker != "H")


def test_the_lattice_systems_are_those_of_table_1_3_4_1() -> None:
    rows = table(LATTICE_SYSTEMS, ["Lattice system", "Bravais types of lattices", "Holohedry"])
    assert [r[0].split()[0] for r in rows] == [s.name for s in LatticeSystem]
    lattice_of: dict[str, LatticeSystem] = {}
    for name, bravais, holohedry in rows:
        lattice_system = LatticeSystem[name.split()[0]]
        assert lattice_system.holohedry() is CrystalClass(holohedry)
        lattice_of.update({b: lattice_system for b in bravais.split(", ")})
    # The lattice systems of a crystal system, those of its Bravais lattices (Table 2.1.1.1).
    space = text(SYSTEMS).split("## Two dimensions")[0]
    found: dict[CrystalSystem, list[LatticeSystem]] = {}
    system_name = ""
    for row in table(space, SYSTEMS_HEAD):
        system_name = row[2] or system_name
        lattices_of_row = re.findall(r"\b([a-z][A-Z])\b", re.sub(r"\(.*?\)", "", row[7]))
        lattices = [lattice_of[b] for b in lattices_of_row]
        found.setdefault(CrystalSystem[system_name], []).extend(lattices)
    for crystal_system, lattices in found.items():
        assert crystal_system.lattice_systems() == sorted(set(lattices))
    for key in CrystalClass:
        assert key.lattice_systems() == key.crystal_system().lattice_systems()


# Descriptions of operations and positions of the symbols.


def test_the_descriptions_are_the_printed_seitz_symbols() -> None:
    # Tables 1.4.2.1–1.4.2.3 (p. 52): the operations of m-3m, 6/mmm and -3m with rhombohedral
    # axes; No. 32 of Table 1.4.2.1 read with its overbar (erratum in the transcription).
    head = ["No.", "Coordinate triplet", "Type", "Orientation", "Seitz symbol"]
    for name, s in [
        ("Table 1.4.2.1", CrystalClass.MBar3M.standard_setting()),
        ("Table 1.4.2.2", CrystalClass.SixOverMmm.standard_setting()),
        ("Table 1.4.2.3", setting("-3m", "rhombohedral axes")),
    ]:
        rows = table(section(SEITZ, name), head)
        descriptions = s.describe_operations()
        assert len(rows) == len(descriptions) == len(s.operations())
        for row, op, d in zip(rows, s.operations(), descriptions):
            assert str(op) == row[1]
            printed = f"-{row[4]}" if (name, row[0]) == ("Table 1.4.2.1", "32") else row[4]
            plain = re.sub(r"[\^{}]", "", printed)
            assert str(d) == plain, (name, row[0])
            assert OperationDescription(plain, dimension=3) == d


def test_the_symbol_positions_are_along_the_printed_symmetry_directions() -> None:
    rows = {r[0]: r[1:] for r in table(DIRECTIONS, DIRECTIONS_HEAD)}
    holohedries = {
        "Orthorhombic": CrystalClass.Mmm.standard_setting(),
        "Tetragonal": CrystalClass.FourOverMmm.standard_setting(),
        "Hexagonal": CrystalClass.SixOverMmm.standard_setting(),
        "Rhombohedral (rhombohedral axes)": setting("-3m", "rhombohedral axes"),
        "Cubic": CrystalClass.MBar3M.standard_setting(),
    }
    for lattice, s in holohedries.items():
        printed = [directions(cell) for cell in rows[lattice] if directions(cell)]
        positions = s.symbol_positions()
        assert [p.position for p in positions] == list(range(1, len(printed) + 1))
        assert [[str(d.direction()) for d in p.directions] for p in positions] == printed
    # A triclinic class has no symmetry direction; a monoclinic setting has its element along
    # the printed direction of its unique axis.
    assert rows["Triclinic"][0] == "None"
    assert CrystalClass.Bar1.standard_setting().symbol_positions() == []
    monoclinic = re.findall(r"(\[\d+\]) \(unique axis (\w)\)", rows["Monoclinic (a)"][0])
    assert len(monoclinic) == 2
    for direction, axis in monoclinic:
        s = CrystalClass.TwoOverM.setting_with(unique_axis=UniqueAxis(axis))
        [position] = [p for p in s.symbol_positions() if p.symbol == "2/m"]
        assert [str(d.direction()) for d in position.directions] == [direction]
        assert position.directions[0].rotation() == 2 and position.directions[0].has_mirror()
        assert position.directions[0].rotoinversion() is None
    # The plane: the positions after the rotation point.
    plane = {r[0]: r[1:] for r in table(PLANE_DIRECTIONS, DIRECTIONS_HEAD)}
    for lattice, key in [
        ("Rectangular", PlanePointGroup.TwoMm),
        ("Square", PlanePointGroup.FourMm),
        ("Hexagonal", PlanePointGroup.SixMm),
    ]:
        printed = [directions(cell) for cell in plane[lattice][1:] if directions(cell)]
        positions = key.standard_setting().symbol_positions()
        assert [[str(d.direction()) for d in p.directions] for p in positions] == printed
        assert all(d.has_mirror() for p in positions for d in p.directions)


# Site symmetries and orbits of faces and directions.


def test_the_faces_and_directions_of_each_wyckoff_position_have_its_multiplicity() -> None:
    head = [
        "Short",
        "Axes",
        "Page",
        "Multiplicity",
        "Letter",
        "Site symmetry",
        "Coordinates",
        "Miller indices",
    ]
    for (short, axes), rows in entries(WYCKOFF_POSITIONS, head).items():
        s = setting(short, axes)
        order = s.key().order()
        for row in rows:
            multiplicity, site, coordinates, miller = int(row[3]), row[5], row[6], row[7]
            if not miller:
                continue  # the point in the origin has no face
            face = Hkl(*indices(miller, 3))
            sites = s.site_symmetry(face)
            assert sites.multiplicity == multiplicity, (short, axes, row[4])
            assert sites.site == face and len(sites.group) == order // multiplicity
            assert sites.is_general == (site == "1")
            assert sites.operations == [s.operations().index(op) for op in sites.group]
            orbit = s.orbit(face)
            assert len(orbit) == multiplicity and orbit[0].image == face
            assert sorted(i for e in orbit for i in e.operations) == list(range(order))
            identified = sites.point_group()
            assert identified.key() is CrystalClass(site.replace(".", ""))
            # The change carries the standard setting onto the group, operation by operation.
            standard = identified.key().standard_setting().operations()
            change = identified.change_from_standard()
            assert [standard[j].transformed(change) for j in identified.correspondence()] == (
                sites.group
            )
            found = identified.setting()
            if found is not None:
                assert set(found.operations()) == set(sites.group)
            # A point on a line through the origin, of one coordinate x, y or z, has the site
            # symmetry of the direction of the line.
            first = coordinates.split()[0]
            if len(set(re.findall("[xyz]", first))) == 1:
                uvw = Uvw(*[coefficient(c) for c in first.split(",")])
                assert s.site_symmetry(uvw).multiplicity == multiplicity, (short, row[4])
                assert len(s.orbit(uvw)) == multiplicity


def coefficient(component: str) -> int:
    """A coordinate of a point of a line through the origin as the coefficient of its parameter
    (``-2x`` is -2, ``0`` is 0)."""
    match = re.fullmatch(r"(-?)(\d*)[xyz]", component)
    if match is None:
        assert component == "0", component
        return 0
    return int(f"{match.group(1)}{match.group(2) or 1}")


def test_the_orbit_of_a_general_face_is_the_printed_general_form() -> None:
    # The 21 entries with hexagonal or rhombohedral axes, in which a face transforms otherwise
    # than a lattice direction; print orders some rows otherwise than its general position (the
    # head note of the transcription), so that the faces are compared as a set.
    rows = table(GENERAL_FACES, ["Short", "Axes", "Page", "Faces"])
    assert len(rows) == 21
    for short, axes, _, faces in rows:
        s = setting(short, axes)
        general = Hkl(*indices("h,k,l", 3))
        orbit = s.orbit(general)
        printed = {Hkl(*indices(f, 3)) for f in faces.split()}
        assert {e.image for e in orbit} == printed and len(orbit) == len(printed)
        # Each operation maps the face as the orbit does.
        for entry in orbit:
            assert all(s.operations()[i].face(general) == entry.image for i in entry.operations)


def test_the_site_symmetry_of_an_edge_of_a_plane_point_group() -> None:
    rows = table(
        PLANE_POINT_GROUPS,
        ["Group", "Letter", "Form", "Edge form", "Point form", "Miller indices", "Or"],
    )
    for group, _, form, edge, _, miller, _ in rows:
        if not edge or form != "basic":
            continue
        s = Setting(PlanePointGroup, group)
        faces = miller.split("; ")
        edge_face = Hkl(*indices(faces[0], 2))
        assert s.site_symmetry(edge_face).multiplicity == len(faces), (group, edge)
        assert {e.image for e in s.orbit(edge_face)} == {Hkl(*indices(f, 2)) for f in faces}


# Crystal forms.


def test_the_form_types_have_their_printed_names_faces_and_eigensymmetries() -> None:
    rows = table(FORM_TYPES, ["No.", "Crystal form", "Faces", "Eigensymmetry"])
    assert len(rows) == 47
    for row, t in zip(rows, CrystalFormType):
        assert t.names() == names(row[1]), row[0]
        assert str(t) == t.names()[0]
        assert all(CrystalFormType(name) is t for name in names(row[1]))
        assert t.faces() == int(row[2])
        assert t.eigensymmetry() == Eigensymmetry.parse(row[3])
        assert CrystalFormType(str(t)) is t
    # The forms of the line: one face or two, as ITA defines the pedion and the pinacoid.
    assert [t.faces() for t in LineCrystalFormType] == [int(rows[0][2]), int(rows[1][2])]
    assert [t.names()[0] for t in LineCrystalFormType] == [names(r[1])[0] for r in rows[:2]]
    assert [t.eigensymmetry() for t in LineCrystalFormType] == list(LinePointGroup)


def test_every_printed_setting_has_the_printed_face_forms() -> None:
    head = ["Short", "Axes", "Page", "Letter", "Form", "Name", "Miller indices", "Condition"]
    printed = entries(FACE_FORMS, head)
    assert len(printed) == 45
    positions_head = ["Short", "Axes", "Page", "Multiplicity", "Letter", "Site symmetry",
                      "Coordinates", "Miller indices"]
    sites_of = {
        entry: {row[4]: row[5] for row in rows}
        for entry, rows in entries(WYCKOFF_POSITIONS, positions_head).items()
    }
    multiplicities_of = {
        entry: {row[4]: int(row[3]) for row in rows}
        for entry, rows in entries(WYCKOFF_POSITIONS, positions_head).items()
    }
    for (short, axes), rows in printed.items():
        s = setting(short, axes)
        forms: list[CrystalForm[CrystalFormType]] = s.crystal_forms()
        linear_parts = [op.linear_part() for op in s.operations()]
        assert len(forms) == len(rows), short
        for f, row in zip(forms, rows):
            assert f.letter() == row[3]
            assert f.is_basic() == (row[4] == "basic")
            assert names(row[5])[0] in f.form_type().names()
            assert all(CrystalFormType(name) is f.form_type() for name in names(row[5]))
            assert str(f.miller_indices()) == row[6]
            assert f.multiplicity() == f.form_type().faces()
            # The face symmetry: the operations W with h·W = h for the printed first face at
            # general values of its letters, as many as the order over the printed multiplicity.
            h = indices(row[6], 3)
            fixing = [i for i, w in enumerate(linear_parts) if tuple(h @ w) == h]
            assert f.face_symmetry_operations() == fixing, (short, row[3], row[6])
            # The printed first face, its letters in the opposite order for |h| < |l|, and every
            # face equivalent to it make the printed form.
            values = Hkl(2, 3, 7) if row[7] == "abs(h)<abs(l)" else Hkl(7, 3, 2)
            for entry in s.orbit(SymbolicIndices(row[6], dimension=3).substitute(values)):
                form: CrystalForm[CrystalFormType] = s.crystal_form(entry.image)
                assert form == f, (short, row[3], row[6], str(entry.image))
            multiplicity = multiplicities_of[(short, axes)][f.letter()]
            assert len(fixing) * multiplicity == len(linear_parts), (short, row[3])
            # The symmetry of the faces is the printed site symmetry of the position, oriented
            # where print orients it.
            printed_site = sites_of[(short, axes)][f.letter()]
            computed = f.face_symmetry_symbol()
            assert printed_site == computed or (
                "." not in printed_site and computed.replace(".", "") == printed_site
            ), (short, f.letter())
            condition = f.form_type().hhl_condition()
            printed_condition = row[7].replace("abs(h)", "|h|").replace("abs(l)", "|l|")
            assert (str(condition) if condition else "") == printed_condition
            if condition is not None:
                assert HhlCondition(printed_condition) is condition


def test_the_form_of_a_face_is_asked_of_a_face_of_the_dimension() -> None:
    s = CrystalClass("4mm").standard_setting()
    with pytest.raises(TypeError, match=r"^Setting\.crystal_form: face "):
        s.crystal_form((2, 1, 0))  # type: ignore[call-overload]
    with pytest.raises(TypeError, match=r"^Setting\.crystal_form: face "):
        s.crystal_form(Uvw(2, 1, 0))  # type: ignore[call-overload]
    with pytest.raises(ValueError, match=r"^Setting\.crystal_form: face "):
        s.crystal_form(Hkl(2, 1))
    with pytest.raises(symcrys.ZeroVectorError, match=r"^Setting\.crystal_form: "):
        s.crystal_form(Hkl(0, 0, 0))
    with pytest.raises(symcrys.OverflowError, match=r"^Setting\.crystal_form: "):
        s.crystal_form(Hkl(-(2**63), 0, 1))
    with pytest.raises(TypeError, match=r"^Setting\.crystal_form: symcrys answers it for the "):
        MagneticPointGroup("4mm").standard_setting().crystal_form(  # type: ignore[misc]
            Hkl(2, 1, 0)
        )


def test_every_plane_point_group_has_the_printed_edge_forms() -> None:
    rows = table(
        PLANE_POINT_GROUPS,
        ["Group", "Letter", "Form", "Edge form", "Point form", "Miller indices", "Or"],
    )
    by_group: dict[str, list[list[str]]] = {}
    for row in rows:
        if row[3]:
            by_group.setdefault(row[0], []).append(row)
    assert len(by_group) == 11
    for group, printed in by_group.items():
        forms = Setting(PlanePointGroup, group).crystal_forms()
        assert len(forms) == len(printed), group
        for f, row in zip(forms, printed):
            form_type = PlaneCrystalFormType(row[3].lower())
            assert (f.letter(), f.is_basic(), f.form_type()) == (
                row[1],
                row[2] == "basic",
                form_type,
            )
            assert form_type.names() == [row[3].lower()]
            # The general form of a group with mirror lines has the group as its eigensymmetry.
            general = f.letter() == printed[0][1] and f.is_basic()
            if general and group not in ("1", "2", "4", "3", "6"):
                assert form_type.eigensymmetry() is PlanePointGroup(group)
            assert str(f.miller_indices()) == row[5].split("; ")[0]
            assert f.multiplicity() == len(row[5].split("; ")) == form_type.edges()
            # The printed first edge at general values of its letters makes the form.
            edge = f.miller_indices().substitute(Hkl(7, 3))
            assert Setting(PlanePointGroup, group).crystal_form(edge) == f, (group, row[5])
    # The forms of the line: a pedion of 1, a pinacoid of m, of the numbers of faces that ITA
    # 2016 Table 3.2.1.3 (p. 724) prints for them.
    faces = [int(r[2]) for r in table(FORM_TYPES, ["No.", "Crystal form", "Faces",
                                                   "Eigensymmetry"])[:2]]
    [pedion] = LinePointGroup.One.standard_setting().crystal_forms()
    [pinacoid] = LinePointGroup.M.standard_setting().crystal_forms()
    assert (pedion.form_type(), pinacoid.form_type()) == tuple(LineCrystalFormType)
    assert [pedion.multiplicity(), pinacoid.multiplicity()] == faces
    assert LinePointGroup.M.standard_setting().crystal_form(Hkl(-5)) == pinacoid
