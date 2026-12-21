"""The magnetic point groups (`crates/MAPPING.md`, the module `magnetic_point_groups`, "Keys and
settings", "Site symmetry, orbits and Wyckoff positions"): the keys `MagneticPointGroup` and
`BlackWhitePointGroup`, their settings, operations, site symmetries and Wyckoff positions with
their magnetic moments, the maps onto the family group and the unitary subgroup, their tensor
properties, and the magnetic groups identified from Cartesian operations. The expected values are
read from the transcriptions of print in `references/` (`printed.py`), which the crate's tests hold
to print: ITC Vol. D Tables 1.2.6.12 (p. 66), 1.5.2.1 (p. 110), 1.5.2.3 (pp. 111–112), 1.5.2.4
(p. 113), 1.5.7.1 (p. 135) and 1.5.8.1 (p. 139), and Litvin 2007 (P6′m′m, No. 183.3.1417); the
map onto the family group is checked against its definition (ITA 2016 § 3.6.2.1, p. 852).
"""

from __future__ import annotations

import copy
import pickle
import re
from fractions import Fraction

import numpy as np
import pytest
from printed import (
    MAGNETIC_GROUPS,
    MAGNETIC_HEAD,
    VOIGT_PAIRS,
    lattice_systems_of_crystal_systems,
    moment,
    noncentrosymmetric_classes,
    operator_count,
    section,
    shubnikov,
    table,
    text,
)

import symcrys
from symcrys import (
    CartesianGroup,
    CartesianOp,
    FamilyGroupMap,
    Hkl,
    Identified,
    IntrinsicSymmetry,
    MagneticTensorProperty,
    MagneticTensorSpec,
    MagneticWyckoffPosition,
    Setting,
    TensorKind,
    TensorProperty,
    TensorRank,
    TimeParity,
    Uvw,
)
from symcrys.crystal_classes import CrystalClass, CrystalSystem
from symcrys.lattices import AxialSystem, UniqueAxis
from symcrys.magnetic_point_groups import BlackWhitePointGroup, MagneticPointGroup

CATALOGUE = "itc/vol-d-table-1.2.6.12.md"
SYMBOLS = "itc/vol-d-table-1.5.2.1.md"
FERROMAGNETIC = "itc/vol-d-table-1.5.2.4.md"
PIEZOMAGNETIC = "itc/vol-d-table-1.5.7.1.md"
MAGNETOELECTRIC = "itc/vol-d-table-1.5.8.1.md"
LITVIN = "litvin/magnetic-space-groups-2007-positions.md"
VOIGT = "itc/vol-d-1.1.4.10-voigt.md"


def magnetic_groups() -> list[list[str]]:
    """The 90 rows of ITC Vol. D Table 1.5.2.3 (pp. 111–112)."""
    rows = table(MAGNETIC_GROUPS, MAGNETIC_HEAD)
    assert len(rows) == 90
    return rows


def printed_symbol(cell: str) -> str:
    """The symbol of a cell of the groups of Tables 1.5.7.1 and 1.5.8.1, without the full symbol
    and the other orientations that follow it (``2 (= 121)``, ``mm2 [2mm, m2m]``)."""
    return re.split(r"[ (\[]", cell)[0]


# The keys.


def test_the_magnetic_point_groups_are_the_122_of_itc() -> None:
    # ITC Vol. D Table 1.2.6.12 (p. 66): of each class its white group (type I), its grey group
    # (type II) and its black-and-white groups (type III); 32, 32 and 58.
    rows = table(CATALOGUE, ["Type I", "Type II", "Type III"])
    assert len(rows) == 32
    kinds = {"White": 0, "Grey": 0, "BlackWhite": 0}
    for white, grey, black_white in rows:
        crystal_class = CrystalClass(white)
        assert MagneticPointGroup.white(crystal_class) is MagneticPointGroup(white)
        assert MagneticPointGroup.grey(crystal_class) is MagneticPointGroup(grey)
        assert MagneticPointGroup(white).kind == "White"
        assert MagneticPointGroup(grey).kind == "Grey"
        assert MagneticPointGroup(grey).crystal_class() is crystal_class
        assert MagneticPointGroup(grey).black_white_point_group() is None
        kinds["White"] += 1
        kinds["Grey"] += 1
        for printed in filter(None, black_white.split(", ")):
            # The erratum the transcription notes: `2'2'` of the row of 222 is 2'2'2.
            symbol = "2'2'2" if printed == "2'2'" else printed
            group = MagneticPointGroup(symbol)
            assert group.kind == "BlackWhite" and group.crystal_class() is crystal_class
            key = BlackWhitePointGroup(symbol)
            assert MagneticPointGroup.black_white(key) is group
            assert group.black_white_point_group() is key
            assert key.crystal_class() is crystal_class and key.symbol() == str(key)
            kinds["BlackWhite"] += 1
    assert kinds == {"White": 32, "Grey": 32, "BlackWhite": 58}
    assert len(list(MagneticPointGroup)) == 122 and len(list(BlackWhitePointGroup)) == 58


def test_the_groups_of_types_2_and_3_have_the_printed_symbols_and_operations() -> None:
    # ITC Vol. D Table 1.5.2.3 (pp. 111–112): the Schoenflies, Shubnikov, short and full symbols of
    # the 90 groups, the full one that of the standard setting, and the operators, the primed ones
    # with time reversal.
    for _, schoenflies, printed_shubnikov, short, full, operators in magnetic_groups():
        group = MagneticPointGroup(full)
        assert group is MagneticPointGroup(short) and group.symbol() == short == str(group)
        setting = group.standard_setting()
        assert setting.full_symbol() == full, short
        assert group.schoenflies_symbol() == schoenflies, short
        assert group.shubnikov_symbol() == shubnikov(printed_shubnikov), short
        assert group.order() == operator_count(operators) == len(setting.operations()), short
        primed = [op for op in operators.split(", ") if "'" in op]
        assert group.kind == ("BlackWhite" if primed else "White"), short
        # The operations with time reversal, as many as the primed operators print.
        reversing = [op.time_reversal() for op in setting.operations()]
        assert sum(reversing) == operator_count(", ".join(primed)) if primed else not any(reversing)
        assert [d.has_time_reversal for d in setting.describe_operations()] == reversing
        assert [op.time_reversal() for op in setting.cartesian_operations()] == reversing
        assert all(op in setting.operations() for op in setting.generators())
        # The inversion without time reversal: an unprimed -1 among the operators.
        assert group.is_centrosymmetric() == ("-1" in operators.split(", ")), short
        # The class G of G(H) and the unitary subgroup H, of the operations without time
        # reversal; of a group without primes both the class itself.
        outer, inner = re.fullmatch(r"([^(]+)(?:\((.+)\))?", schoenflies).groups()  # type: ignore[union-attr]
        assert group.crystal_class() is CrystalClass(outer), short
        unitary = setting.unitary_subgroup()
        assert isinstance(unitary, Identified)
        assert unitary.key() is CrystalClass(inner or outer), short
        assert len(unitary.correspondence()) == group.order() // (2 if primed else 1)
        if primed:
            assert group.black_white_point_group() is BlackWhitePointGroup(short)


def test_a_grey_group_has_its_printed_symbols() -> None:
    # ITC Vol. D Table 1.5.2.1 (p. 110): the grey group of 422 is 4221', D4R; a grey group holds
    # every operation of its class with and without time reversal (eq. (1.5.2.1)).
    head = ["Schoenflies", "Hermann–Mauguin", "Shubnikov (prime)", "Shubnikov (underline)"]
    [row] = [r for r in table(SYMBOLS, head) if r[1].endswith("1'")]
    grey = MagneticPointGroup.grey(CrystalClass("422"))
    assert str(grey) == row[1] and grey.schoenflies_symbol() == row[0]
    assert grey.order() == 2 * CrystalClass("422").order()
    assert grey.standard_setting().unitary_subgroup().key() is CrystalClass("422")


def test_the_systems_and_properties_of_a_group_are_those_printed() -> None:
    # The crystal system of each of the 90 groups of types 2 and 3 (ITC Vol. D Table 1.5.2.3,
    # pp. 111–112), and of the grey group of a class that of its class, in one row of Table
    # 1.2.6.12 (p. 66); the lattice systems of each crystal system those of its Bravais lattices
    # (ITA 2016 Tables 2.1.1.1, p. 143, and 1.3.4.1, p. 33).
    system = {MagneticPointGroup(r[3]): r[0] for r in magnetic_groups()}
    for white, grey, _ in table(CATALOGUE, ["Type I", "Type II", "Type III"]):
        system[MagneticPointGroup(grey)] = system[MagneticPointGroup(white)]
    assert len(system) == 122
    lattices = lattice_systems_of_crystal_systems()
    # The Laue class, polarity and enantiomorphism of a crystal class as ITA 2016 Table 3.2.2.1
    # (p. 738) prints them for the 21 noncentrosymmetric classes; a centrosymmetric class, which
    # holds −I, is its own Laue class, and −I reverses every vector and is improper.
    printed = {CrystalClass(k): v for k, v in noncentrosymmetric_classes().items()}
    for group, name in system.items():
        assert group.crystal_system() is CrystalSystem[name], str(group)
        assert {s.name for s in group.lattice_systems()} == lattices[name], str(group)
        c = group.crystal_class()
        properties = printed.get(c)
        if properties is None:
            assert (group.laue_class(), group.is_polar(), group.is_enantiomorphic()) == \
                (c, False, False), str(group)
        else:
            assert group.laue_class() is CrystalClass(properties.laue_class), str(group)
            assert group.is_polar() == properties.polar, str(group)
            assert group.is_enantiomorphic() == properties.enantiomorphic, str(group)
    assert MagneticPointGroup("mmm1'").is_centrosymmetric()


def test_the_properties_of_a_group_are_those_of_its_class_time_reversal_aside() -> None:
    # A consistency check beside the printed values above: the questions that time reversal
    # does not change are those of the crystal class.
    for group in MagneticPointGroup:
        c = group.crystal_class()
        assert group.crystal_system() is c.crystal_system()
        assert group.lattice_systems() == c.lattice_systems()
        assert group.laue_class() is c.laue_class()
        assert group.is_polar() == c.is_polar()
        assert group.is_enantiomorphic() == c.is_enantiomorphic()


def test_the_keys_are_refused_as_the_crate_refuses_them() -> None:
    with pytest.raises(symcrys.ParseError):
        MagneticPointGroup("q")
    with pytest.raises(symcrys.ParseError):
        BlackWhitePointGroup("mmm")
    with pytest.raises(TypeError, match="^MagneticPointGroup.white: crystal_class must be a member "
                                        "of CrystalClass, not str$"):
        MagneticPointGroup.white("m")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^MagneticPointGroup.grey: crystal_class must be a member "
                                        "of CrystalClass, not "):
        MagneticPointGroup.grey(MagneticPointGroup.M)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^MagneticPointGroup.black_white: group must be a member "
                                        "of BlackWhitePointGroup, not "):
        MagneticPointGroup.black_white(MagneticPointGroup.MP)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^MagneticPointGroup.allows_property: property must be a "
                                        "member of MagneticTensorProperty, not "):
        MagneticPointGroup.One.allows_property(TensorProperty.Pyroelectric)  # type: ignore[arg-type]
    assert BlackWhitePointGroup.MP > BlackWhitePointGroup.TwoP
    assert MagneticPointGroup.One < MagneticPointGroup.MPBar3PM


# The tensor properties.


def test_the_groups_that_admit_ferromagnetism_are_those_printed() -> None:
    # ITC Vol. D Table 1.5.2.4 (p. 113): the 31 groups that admit ferromagnetism, and the allowed
    # direction of the magnetization: any (three components), along an axis or normal to a mirror
    # (one), normal to an axis or within a mirror (two).
    rows = table(FERROMAGNETIC, ["System", "Schoenflies", "Hermann–Mauguin",
                                 "Allowed direction of M_s"])
    assert len(rows) == 31
    allowing = {MagneticPointGroup(r[2]) for r in rows}
    ferromagnetic = MagneticTensorProperty.Ferromagnetic
    for group in MagneticPointGroup:
        assert group.allows_property(ferromagnetic) == (group in allowing), str(group)
        assert (ferromagnetic in group.allowed_properties()) == (group in allowing)
        cartesian = group.standard_setting().cartesian_group()
        assert cartesian.allows_property(ferromagnetic) == (group in allowing), str(group)
    components = {"Any": 3, "∥ m'": 2, "∥": 1, "⊥ m": 1, "⊥ 2'": 2}
    for _, _, symbol, direction in rows:
        setting = MagneticPointGroup(symbol).setting_with(symbol=symbol)
        form = setting.tensor_form(ferromagnetic.spec())
        expected = next(n for k, n in components.items() if direction.startswith(k))
        assert len(form.parameters()) == expected, symbol


def test_the_groups_with_the_magnetoelectric_effect_have_the_printed_forms() -> None:
    # ITC Vol. D Table 1.5.8.1 (p. 139): the 58 groups and the form of α_ij of each block, in the
    # orientation the symbol names: as many parameters as independent printed coefficients, and
    # the printed zeros the components that vanish.
    groups = table(section(MAGNETOELECTRIC, "Groups\n"),
                   ["Block", "Schoenflies", "Hermann–Mauguin"])
    matrices = {
        r[0]: r[1:]
        for r in table(section(MAGNETOELECTRIC, "Matrices"), ["Block", "Row 1", "Row 2", "Row 3"])
    }
    alpha = MagneticTensorProperty.Magnetoelectric
    for block, _, printed in groups:
        symbol = printed_symbol(printed)
        group = MagneticPointGroup(symbol)
        assert group.allows_property(alpha), printed
        form = group.setting_with(symbol=symbol).tensor_form(alpha.spec())
        entries = " ".join(matrices[block]).split()
        names = {e.lstrip("-") for e in entries if e != "0"}
        assert len(form.parameters()) == len(names), printed
        zeros = [i for i, e in enumerate(entries) if e == "0"]
        vanishing = [int(np.flatnonzero(r)[0]) for r in form.relations()
                     if np.count_nonzero(r) == 1]
        assert vanishing == zeros, printed
    assert len(groups) == 58
    allowing = {MagneticPointGroup(printed_symbol(r[2])) for r in groups}
    for g in MagneticPointGroup:
        assert g.allows_property(alpha) == (g in allowing), str(g)
        assert g.standard_setting().cartesian_group().allows_property(alpha) == (g in allowing)


def test_the_groups_with_the_piezomagnetic_effect_are_those_printed() -> None:
    # ITC Vol. D Table 1.5.7.1 (p. 135): the 66 groups and the number of independent coefficients
    # of Λ_iα of each block.
    groups = table(section(PIEZOMAGNETIC, "Groups"), ["Block", "Schoenflies", "Hermann–Mauguin"])
    matrices = {
        r[0]: r[1:]
        for r in table(section(PIEZOMAGNETIC, "Matrices"), ["Block", "Row 1", "Row 2", "Row 3"])
    }
    piezomagnetic = MagneticTensorProperty.Piezomagnetic
    allowing = set()
    for block, _, printed in groups:
        symbol = printed_symbol(printed)
        group = MagneticPointGroup(symbol)
        form = group.setting_with(symbol=symbol).tensor_form(piezomagnetic.spec())
        names = {re.sub(r"^-?\d*", "", e) for e in " ".join(matrices[block]).split() if e != "0"}
        assert len(form.parameters()) == len(names), printed
        allowing.add(group)
    assert len(groups) == 66
    assert {g for g in MagneticPointGroup if g.allows_property(piezomagnetic)} == allowing
    assert {
        g for g in MagneticPointGroup
        if g.standard_setting().cartesian_group().allows_property(piezomagnetic)
    } == allowing


def test_the_tensor_forms_of_a_magnetic_group_take_a_magnetic_specification() -> None:
    # Time reversal does not act on a time-even tensor: under 4'mm' the piezoelectric tensor has
    # the printed number of components of its class 4mm (ITA 2016 Table 3.2.2.1, p. 738).
    even = MagneticTensorSpec(TensorProperty.Piezoelectric.spec())
    four_mm = noncentrosymmetric_classes()["4mm"]
    count = re.match(r"\+ \((\d+)\)", four_mm.piezoelectric)
    assert count is not None
    piezoelectric_form = MagneticPointGroup("4'mm'").standard_setting().tensor_form(even)
    assert len(piezoelectric_form.parameters()) == int(count.group(1))
    # A consistency check beside it: the form of the class.
    assert len(piezoelectric_form.parameters()) == len(
        CrystalClass("4mm").standard_setting().tensor_form(TensorProperty.Piezoelectric.spec())
        .parameters()
    )
    # The magnetization of 4/mm'm' along the fourfold axis, z (ITC Vol. D Table 1.5.2.4, p. 113).
    setting = MagneticPointGroup("4/mm'm'").standard_setting()
    [row] = [r for r in table(FERROMAGNETIC, ["System", "Schoenflies", "Hermann–Mauguin",
                                              "Allowed direction of M_s"]) if r[2] == "4/mm'm'"]
    assert row[3] == "∥ 4"
    ferromagnetic = MagneticTensorProperty.Ferromagnetic.spec()
    assert setting.tensor_form(ferromagnetic).parameters() == [[2]]
    message = ("a group with time reversal takes a MagneticTensorSpec, with a time parity: pass "
               "MagneticTensorSpec(spec) for a time-even tensor")
    with pytest.raises(TypeError, match=f"^Setting.tensor_form: {re.escape(message)}$"):
        setting.tensor_form(TensorProperty.Piezoelectric.spec())  # type: ignore[arg-type]
    with pytest.raises(TypeError, match=f"^CartesianGroup.tensor_form: {re.escape(message)}$"):
        piezoelectric = TensorProperty.Piezoelectric.spec()
        setting.cartesian_group().tensor_form(piezoelectric)  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^Setting.tensor_form: spec must be a MagneticTensorSpec"):
        setting.tensor_form(MagneticTensorProperty.Ferromagnetic)  # type: ignore[arg-type]
    # A consistency check beside the printed groups of each property (above): the properties of
    # the Cartesian group of a setting are those of its key.
    for group in MagneticPointGroup:
        assert group.standard_setting().cartesian_group().allowed_properties() == \
            group.allowed_properties(), str(group)


def test_the_time_odd_properties_have_the_printed_tensors() -> None:
    # The magnetoelectric α_ij: an axial tensor of rank 2, time-odd (ITC Vol. D § 1.5.8.1,
    # p. 140), its nine components free under 1 (block 1 of Table 1.5.8.1, p. 139).
    words = " ".join(text(MAGNETOELECTRIC).split())
    assert "α_ij is an axial tensor of second rank whose components all change sign under time " \
        "inversion" in words
    alpha = MagneticTensorProperty.Magnetoelectric.spec()
    assert (alpha.spec().rank(), alpha.spec().kind(), alpha.time_parity()) == \
        (TensorRank.Two, TensorKind.Axial, TimeParity.Odd)
    block_1 = table(section(MAGNETOELECTRIC, "Matrices"), ["Block", "Row 1", "Row 2", "Row 3"])[0]
    assert len(set(" ".join(block_1[1:]).split()) - {"0"}) == 9
    assert alpha.spec().intrinsic_symmetry() is IntrinsicSymmetry.General
    # The piezomagnetic Λ_ijk of three indices, its last pair contracted in Voigt's notation,
    # Λ_i4 = 2Λ_i23 (eq. (1.5.7.4), p. 134); its kind and time parity are anchored by its 66
    # groups (Table 1.5.7.1, above).
    rows = table(section(VOIGT, "The piezomagnetic tensor"), ["Quantity", "Relation"])
    assert any("Λ_ijk T_jk" in q for q, _ in rows)
    assert any(r == "Λ_i4 = 2Λ_i23" for _, r in rows)
    assert VOIGT_PAIRS[3] == (1, 2)
    lam = MagneticTensorProperty.Piezomagnetic.spec()
    assert (lam.spec().rank(), lam.spec().intrinsic_symmetry(), lam.time_parity()) == \
        (TensorRank.Three, IntrinsicSymmetry.SymmetricLastPair, TimeParity.Odd)
    # The magnetization M_s, a direction (Table 1.5.2.4, p. 113): a vector; its kind and time
    # parity are anchored by its 31 groups (above).
    assert MagneticTensorProperty.Ferromagnetic.spec().spec().rank() is TensorRank.One
    # The toroidal moment: footnote 3 of § 1.5.8.1 (p. 140), the groups whose printed α_ij need
    # not be symmetric, 31 of the 58, admit it.
    m = re.search(r"does not need to be symmetric for (\d+) of the 58", words)
    assert m is not None
    matrices = {
        r[0]: [row.split() for row in r[1:]]
        for r in table(section(MAGNETOELECTRIC, "Matrices"), ["Block", "Row 1", "Row 2", "Row 3"])
    }
    asymmetric = {
        block for block, a in matrices.items()
        if any(a[i][j] != a[j][i] for i in range(3) for j in range(3))
    }
    groups = table(section(MAGNETOELECTRIC, "Groups\n"),
                   ["Block", "Schoenflies", "Hermann–Mauguin"])
    toroidal = {MagneticPointGroup(printed_symbol(r[2])) for r in groups if r[0] in asymmetric}
    assert len(toroidal) == int(m.group(1))
    ferrotoroidic = MagneticTensorProperty.Ferrotoroidic
    assert {g for g in MagneticPointGroup if g.allows_property(ferrotoroidic)} == toroidal


# The settings and their questions.


def test_the_settings_of_a_group_read_back_and_map_onto_its_class() -> None:
    # The map onto the family group F is (W, θ) ↦ W (ITA 2016 § 3.6.2.1, p. 852): the operation
    # of F of each operation, time reversal dropped.
    for group in MagneticPointGroup:
        settings = group.settings()
        assert len(settings) >= len(group.crystal_class().settings()), str(group)
        for s in settings:
            assert Setting(MagneticPointGroup, str(s)) == s
            assert pickle.loads(pickle.dumps(s)) == s and s.key() is group
            family = s.family_group_map()
            assert isinstance(family, FamilyGroupMap)
            assert family.setting().key() is group.crystal_class()
            own = family.setting().operations()
            for op, k in zip(s.operations(), family.correspondence(), strict=True):
                assert np.array_equal(op.linear_part(), own[k].linear_part()), str(s)
    grey = MagneticPointGroup("41'").standard_setting().family_group_map()
    assert grey == MagneticPointGroup("41'").standard_setting().family_group_map()
    assert grey != MagneticPointGroup("4'").standard_setting().family_group_map() != object()
    assert copy.copy(grey) is grey and copy.deepcopy(grey) is grey
    assert repr(grey) == ("FamilyGroupMap(setting=Setting(CrystalClass, '4'), "
                          "correspondence=[0, 1, 2, 3, 0, 1, 2, 3])")


def test_a_setting_is_selected_by_its_symbol_axes_and_unique_axis() -> None:
    assert MagneticPointGroup("2'/m").setting_with(unique_axis=UniqueAxis.C).unique_axis() is \
        UniqueAxis.C
    assert MagneticPointGroup("32'").setting_with(axes=AxialSystem.Rhombohedral).axes() is \
        AxialSystem.Rhombohedral
    assert MagneticPointGroup("32'").setting_with(symbol="3 1 2'").symbol() == "312'"
    assert MagneticPointGroup("4'").standard_setting().unique_axis() is None
    with pytest.raises(symcrys.InvalidInputError) as raised:
        MagneticPointGroup("4'").setting_with(unique_axis=UniqueAxis.C)
    assert raised.value.operation == "MagneticPointGroup.setting_with"
    with pytest.raises(symcrys.ParseError):
        MagneticPointGroup("4'").setting_with(symbol="q")
    with pytest.raises(symcrys.UnknownSettingError) as unknown:
        MagneticPointGroup("4'").setting(9)
    assert (unknown.value.number, unknown.value.count) == (9, 1)
    with pytest.raises(TypeError, match="^MagneticPointGroup.setting_with: axes must be a member "
                                        "of AxialSystem, not str$"):
        MagneticPointGroup("4'").setting_with(axes="Cubic")  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        MagneticPointGroup("4'").setting_with(order=4)  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="BlackWhitePointGroup has no settings"):
        Setting(BlackWhitePointGroup, "4'")  # type: ignore[type-var]


def test_the_operations_of_a_setting_have_their_time_reversal_in_every_frame() -> None:
    setting = MagneticPointGroup("4'/mmm'").standard_setting()
    assert setting.lattice_basis().basis().tolist() == np.eye(3).tolist()
    assert len(setting.cell_restrictions().equal_parameters) == 1
    assert any(e.has_time_reversal for e in setting.symmetry_elements())
    assert setting.symbol_positions()[0].symbol == "4'/m"
    assert [op.time_reversal() for op in setting.cartesian_generators()] == \
        [op.time_reversal() for op in setting.generators()]
    # The Cartesian group of each setting is identified as its group, in its setting.
    for group in MagneticPointGroup:
        found = group.standard_setting().cartesian_group().point_group()
        assert found is not None and found.key() is group, str(group)
        found_setting = found.setting()
        assert found_setting is not None and found_setting.is_standard()
    # A method of the groups without time reversal is refused for a magnetic one.
    for name, args in (("crystal_forms", ()), ("wyckoff_distances", ([0, 0, 0],)),
                       ("point_group", ()), ("point_group_map", ()), ("asymmetric_unit", ())):
        with pytest.raises(TypeError, match=f"^Setting.{name}: the package answers it for the "
                                            "settings of .*, not of MagneticPointGroup$"):
            getattr(setting, name)(*args)
    for name in ("family_group_map", "unitary_subgroup"):
        with pytest.raises(TypeError, match=f"^Setting.{name}: the package answers it for the "
                                            "settings of MagneticPointGroup, not of "
                                            "CrystalClass$"):
            getattr(CrystalClass.Four.standard_setting(), name)()


def test_the_site_symmetry_of_a_magnetic_group_is_magnetic_and_so_is_its_point_group() -> None:
    # In mm'm' (ITC Vol. D Table 1.5.2.3, p. 111: 1, -1, 2_x, m_x, 2'_y, 2'_z, m'_y, m'_z) the
    # face (100) and the points of the x axis are fixed by the identity, the axis 2_x and the
    # mirrors normal to y and z: the operators 1, 2, m', m', of the group that prints them,
    # m'm'2.
    rows = magnetic_groups()
    [mmm] = [r for r in rows if r[3] == "mm'm'"]
    fixing = [op for op in mmm[5].split(", ") if op in ("1", "2_x") or op.endswith(("_y", "_z"))
              and op.startswith(("m", "m'"))]
    kinds = sorted(op.split("_")[0] for op in fixing)
    [site_row] = [r for r in rows
                  if sorted(op.split("_")[0] for op in r[5].split(", ")) == kinds]
    expected = MagneticPointGroup(site_row[3])
    setting = Setting(MagneticPointGroup, "mm'm'")
    for x in (Hkl(1, 0, 0), Uvw(1, 0, 0), [Fraction(3, 10), 0, 0], [0.3, 0.0, 0.0]):
        site = setting.site_symmetry(x)  # type: ignore[arg-type]
        assert all(isinstance(op.time_reversal(), bool) for op in site.group)
        assert site.multiplicity == group_order(setting) // len(fixing)
        found = site.point_group()
        assert isinstance(found, Identified) and found.key() is expected, x
    assert len(setting.orbit(Hkl(1, 0, 0))) == group_order(setting) // len(fixing)
    assert len(setting.orbit([0.1, 0.2, 0.3])) == group_order(setting)
    assert setting.site_symmetry([0.3, 1e-7, 0.0]).point_group().key() is expected


def group_order(setting: Setting[MagneticPointGroup]) -> int:
    """The order of the group of a setting."""
    return setting.key().order()


def test_the_wyckoff_positions_carry_the_printed_moments() -> None:
    # Litvin 2007, P6'm'm (No. 183.3.1417): the positions through the origin are those of 6'm'm,
    # with the same coordinates, multiplicity, site symmetry and moments.
    head = ["Position", "Site symmetry", "Coordinates", "Moment"]
    rows = table(section(LITVIN, "183.3.1417"), head)
    setting = Setting(MagneticPointGroup, "6'm'm")
    positions = setting.wyckoff_positions()
    checked = 0
    for position, site, coordinates, printed in rows:
        if "/" in coordinates:
            continue  # a position off the origin, of the group with translations only
        [found] = [p for p in positions if any(str(c) == coordinates for c in p.coordinates())]
        assert isinstance(found, MagneticWyckoffPosition)
        assert (found.multiplicity(), found.site_symmetry_symbol()) == \
            (int(position.split()[0]), site), coordinates
        k = [str(c) for c in found.coordinates()].index(coordinates)
        assert np.array_equal(found.moments()[k], moment(printed)), coordinates
        assert found.site_symmetry_operations() == sorted(found.site_symmetry_operations())
        checked += 1
    assert checked == 25
    # The position of a point, exact or within a tolerance.
    e = setting.wyckoff_position([1, -1, 0])
    assert e.site_symmetry_symbol() == ".m'." and e.letter() in [p.letter() for p in positions]
    assert setting.wyckoff_position([1.0, -1.0 + 1e-7, 0.0]) == e
    assert setting.wyckoff_position([1.0, -1.0 + 1e-7, 0.0], tolerance=1e-9) == positions[0]
    assert e != positions[0] and copy.copy(e) is e and copy.deepcopy(e) is e
    assert repr(e).startswith("MagneticWyckoffPosition(letter=")
    assert not e.moments()[0].flags.writeable and e.moments()[0].dtype == np.int64
    with pytest.raises(TypeError, match="^Setting.wyckoff_position: an exact point is decided "
                                        "exactly"):
        setting.wyckoff_position([0, 0, 0], tolerance=1e-3)
    with pytest.raises(ValueError, match="^Setting.wyckoff_position: x has 2 entries"):
        setting.wyckoff_position([0, 0])
    # A grey group holds time reversal itself, which reverses every moment: none is allowed.
    grey = MagneticPointGroup("6mm1'").standard_setting()
    assert all(not m.any() for p in grey.wyckoff_positions() for m in p.moments())


def test_a_caller_s_magnetic_group_is_identified_with_its_tensors() -> None:
    # 2' along z, the operators 1 and 2'_z of the group 2' (ITC Vol. D Table 1.5.2.3, p. 111),
    # which admits a magnetization normal to the axis (Table 1.5.2.4, p. 113): in the plane of x
    # and y.
    two = CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]], time_reversal=True)
    group = CartesianGroup([two])
    found = group.point_group()
    assert found is not None and found.key() is MagneticPointGroup("2'")
    ferromagnetic = MagneticTensorProperty.Ferromagnetic
    assert group.tensor_form(ferromagnetic.spec()).parameters() == [[0], [1]]
    assert group.allows_property(ferromagnetic)
    assert ferromagnetic in group.allowed_properties()
    # The site symmetry of the axis keeps both operations; its group is 2' again.
    site_group = group.site_symmetry([0.0, 0.0, 1.0]).point_group()
    assert site_group is not None and site_group.key() is MagneticPointGroup("2'")
    # The operations of a magnetic setting as a caller's group, identified as their group.
    caller = CartesianGroup(MagneticPointGroup("4'").standard_setting().cartesian_operations())
    identified = caller.point_group()
    assert identified is not None and identified.key() is MagneticPointGroup("4'")
    with pytest.raises(TypeError, match="^CartesianGroup.allows_property: property must be a "
                                        "member of MagneticTensorProperty, not "):
        group.allows_property(TensorProperty.Pyroelectric)  # type: ignore[arg-type]
