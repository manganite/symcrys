"""The property tensors (`crates/MAPPING.md`, "Tensors"): the enumerations and specifications, the
tensor forms of the crystal classes and of Cartesian groups, the tensors with their rotation and
Voigt's notation. The expected values are read from the transcriptions of print in `references/`
(`printed.py`), which the crate's tests hold to print: ITA 2016 Table 3.2.2.1 (p. 738), ITC Vol. D
§ 1.1.4.10 (pp. 24–29) and eq. (1.5.7.4) (p. 134), and Yariv 1975, Table 16.1 (pp. 410–411); the
sign of a vector under a mirror is derived from its law of transformation.
"""

from __future__ import annotations

import copy
import math
import pickle
import re
from typing import Any

import numpy as np
import pytest
from printed import VOIGT_PAIRS, section, table, text

import symcrys
from symcrys import (
    CartesianGroup,
    CartesianOp,
    ComponentClass,
    IntrinsicSymmetry,
    MagneticTensorProperty,
    MagneticTensorSpec,
    OrthogonalMatrix,
    Tensor,
    TensorForm,
    TensorKind,
    TensorProperty,
    TensorRank,
    TensorSpec,
    TimeParity,
    VoigtFactor,
)
from symcrys.crystal_classes import CrystalClass
from symcrys.plane_point_groups import PlanePointGroup

PROPERTIES = "itc/vol-a-table-3.2.2.1.md"
PROPERTIES_HEAD = [
    "System",
    "Laue class",
    "Group",
    "Rank-1 (pyroelectricity)",
    "Rank-3 (piezo/SHG)",
    "Enantiomorphism",
    "Axial rank-2 (optical activity)",
]
RANK_4 = "itc/vol-d-table-1.1.4.10.6-rank-4-counts.md"
VOIGT = "itc/vol-d-1.1.4.10-voigt.md"
YARIV = "yariv/table-16.1.md"

PYROELECTRIC = TensorProperty.Pyroelectric.spec()
PIEZOELECTRIC = TensorProperty.Piezoelectric.spec()
GYROTROPIC = TensorProperty.Gyrotropic.spec()
SYMMETRIC = TensorSpec(TensorRank.Two, TensorKind.Polar, IntrinsicSymmetry.TotallySymmetric)


def count(printed: str) -> int:
    """The number of independent components of a cell of ITA 2016 Table 3.2.2.1: ``+ (3) [uvw]``
    three, ``-`` none."""
    m = re.match(r"\+ \((\d+)\)", printed)
    return int(m.group(1)) if m else 0


def rounded(group: CrystalClass) -> list[CartesianOp]:
    """The Cartesian operations of the standard setting of a class, each entry written to six
    decimals, as a caller gives them."""
    return [
        CartesianOp(np.round(op.matrix(), 6))
        for op in group.standard_setting().cartesian_operations()
    ]


def component(i: int, j: int, k: int) -> int:
    """The flat index of the component ijk of a tensor of rank 3, the first index the slowest."""
    return 9 * i + 3 * j + k


# The forms of the crystal classes.


def test_the_crystal_classes_have_the_printed_numbers_of_components() -> None:
    # ITA 2016 Table 3.2.2.1 (p. 738): the numbers of independent components of the pyroelectric,
    # piezoelectric and optically active tensors of each class, and the direction [uvw] of the
    # pyroelectric vector.
    rows = [r for r in table(PROPERTIES, PROPERTIES_HEAD) if r[0] not in ("Icosahedral",
                                                                          "Spherical")]
    assert len(rows) == 21
    for _, _, group, pyro, piezo, _, gyro in rows:
        key = CrystalClass(group)
        setting = key.standard_setting()
        cartesian = setting.cartesian_group()
        for spec, prop, printed in ((PYROELECTRIC, TensorProperty.Pyroelectric, pyro),
                                    (PIEZOELECTRIC, TensorProperty.Piezoelectric, piezo),
                                    (GYROTROPIC, TensorProperty.Gyrotropic, gyro)):
            form = setting.tensor_form(spec)
            assert isinstance(form, TensorForm)
            assert len(form.parameters()) == count(printed), (group, prop)
            assert form.rank() is spec.rank()
            assert len(form.basis()) == count(printed)
            assert len(form.relations()) == 3 ** spec.rank().number() - count(printed)
            assert key.allows_property(prop) == (count(printed) > 0)
            assert cartesian.allows_property(prop) == (count(printed) > 0), (group, prop)
            assert len(cartesian.tensor_form(spec).parameters()) == count(printed)
        assert cartesian.allowed_properties() == key.allowed_properties()
        # A vector of one component lies along the printed direction.
        if m := re.fullmatch(r"\+ \(1\) \[(\d)(\d)(\d)\].*", pyro):
            basis = setting.tensor_form(PYROELECTRIC).basis()
            assert np.array_equal(basis, [[float(c) for c in m.groups()]]), group
    # The printed numbers of the classes with each property: 10 pyroelectric, 20 piezoelectric,
    # 15 optically active.
    m = re.search(r"There are (\d+) pyroelectric, (\d+) piezoelectric, \d+ enantiomorphic and "
                  r"(\d+) optically active", " ".join(text(PROPERTIES).split()))
    assert m is not None
    allowing = [
        sum(c.allows_property(p) for c in CrystalClass)
        for p in (TensorProperty.Pyroelectric, TensorProperty.Piezoelectric,
                  TensorProperty.Gyrotropic)
    ]
    assert allowing == [int(n) for n in m.groups()]


def test_the_fourth_rank_tensors_have_the_printed_numbers_of_components() -> None:
    # ITC Vol. D § 1.1.4.10.6 (pp. 27–29): p_αβ symmetric in both pairs, c_αβ with the pairs also
    # exchangeable.
    pairs = TensorSpec(TensorRank.Four, TensorKind.Polar, IntrinsicSymmetry.SymmetricPairs)
    elastic = TensorSpec(TensorRank.Four, TensorKind.Polar,
                         IntrinsicSymmetry.SymmetricPairsExchangeable)
    rows = table(RANK_4, ["Section", "Groups (as printed)", "Count p", "Count c", "Note"])
    checked = set()
    for number, groups, p, c, note in rows:
        if groups == "all tensors (spherical system)":
            continue
        for printed in groups.split(", "):
            # The misprint the transcription notes: "3m" of the cubic row is m-3.
            if number.startswith("1.1.4.10.6.7") and printed == "3m":
                assert "misprint for m-3" in note
                printed = "m-3"
            key = CrystalClass({"4/mm": "4/mmm", "6/mm": "6/mmm"}.get(printed, printed))
            # Every setting: the numbers do not depend on the orientation.
            for setting in key.settings():
                assert len(setting.tensor_form(pairs).parameters()) == int(p), printed
                assert len(setting.tensor_form(elastic).parameters()) == int(c), printed
            checked.add(key)
    assert len(checked) == 32


def test_the_piezoelectric_tensor_of_the_cubic_classes_is_yariv_s() -> None:
    # Yariv 1975, Table 16.1 (pp. 410–411): of -43m and 23 one modulus, d14 = d25 = d36 linked,
    # d_iμ the component i(jk) of the pair μ = jk, each heavy dot of the same sign.
    head = ["Id", "Panel", "Groups", "Count", "Links", "Evidence", "Note"]
    [row] = [r for r in table(YARIV, head) if r[2] == "-43m, 23"]
    [link] = row[4].split("; ")
    marks = re.findall(r"(\d)(\d)([fo])", link)
    assert {m[2] for m in marks} == {"f"}
    nonzero = set()
    for i, mu, _ in marks:
        j, k = VOIGT_PAIRS[int(mu) - 1]
        nonzero |= {component(int(i) - 1, j, k), component(int(i) - 1, k, j)}
    for group in (CrystalClass.Bar43M, CrystalClass.Two3):
        form = group.standard_setting().tensor_form(PIEZOELECTRIC)
        assert len(form.parameters()) == int(row[3])
        basis = form.basis()
        assert basis.shape == (1, 27)
        assert set(np.flatnonzero(basis[0]).tolist()) == nonzero
        assert len(set(basis[0, sorted(nonzero)].tolist())) == 1
        assert form.relations().shape == (27 - len(form.parameters()), 27)
        assert not form.basis().flags.writeable and form.basis().dtype == np.float64
    # The same form from the operations of -43m written to six decimals, a caller's group.
    caller = CartesianGroup(rounded(CrystalClass.Bar43M), tolerance=1e-5)
    assert caller.tensor_form(PIEZOELECTRIC) == \
        CrystalClass.Bar43M.standard_setting().tensor_form(PIEZOELECTRIC)
    assert caller.allowed_properties() == [TensorProperty.Piezoelectric]


def test_a_tensor_form_is_a_value() -> None:
    form = CrystalClass.Mm2.standard_setting().tensor_form(PIEZOELECTRIC)
    assert form == CrystalClass.Mm2.standard_setting().tensor_form(PIEZOELECTRIC)
    assert form != CrystalClass.Two22.standard_setting().tensor_form(PIEZOELECTRIC)
    assert form != object()
    assert copy.copy(form) is form and copy.deepcopy(form) is form
    assert repr(form).startswith("TensorForm(rank=<TensorRank.Three: 'Three'>, basis=array(")
    with pytest.raises(TypeError):
        hash(form)
    with pytest.raises(TypeError):
        pickle.dumps(form)


def test_the_tensor_forms_take_the_specification_of_the_group() -> None:
    setting = CrystalClass.SixMm.standard_setting()
    with pytest.raises(TypeError, match="^Setting.tensor_form: a group without time reversal "
                                        "takes a TensorSpec, without a time parity$"):
        setting.tensor_form(MagneticTensorSpec(PYROELECTRIC))  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^Setting.tensor_form: spec must be a TensorSpec, not str$"):
        setting.tensor_form("pyroelectric")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^Setting.tensor_form: symcrys answers it for the "
                                        "settings of CrystalClass and MagneticPointGroup, not of "
                                        "PlanePointGroup$"):
        PlanePointGroup.FourMm.standard_setting().tensor_form(PYROELECTRIC)  # type: ignore[misc]
    group = setting.cartesian_group()
    with pytest.raises(TypeError, match="^CartesianGroup.tensor_form: a group without time "
                                        "reversal takes a TensorSpec"):
        group.tensor_form(MagneticTensorSpec(PYROELECTRIC))  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^CartesianGroup.allows_property: property must be a "
                                        "member of TensorProperty, not "):
        group.allows_property(MagneticTensorProperty.Ferromagnetic)  # type: ignore[arg-type]
    # Property tensors are of space: a group of the plane has none.
    plane = PlanePointGroup.FourMm.standard_setting().cartesian_group()
    for name, args in (("tensor_form", (PYROELECTRIC,)),
                       ("allows_property", (TensorProperty.Pyroelectric,)),
                       ("allowed_properties", ())):
        with pytest.raises(ValueError, match=f"^CartesianGroup.{name}: a question of the groups "
                                             "of space, of dimension 3, where this one is of "
                                             "dimension 2$"):
            getattr(plane, name)(*args)


# The enumerations and the specifications.


def test_the_enumerations_of_the_tensors_are_those_of_the_crate() -> None:
    assert [r.number() for r in TensorRank] == [0, 1, 2, 3, 4]
    assert [TensorRank(n) for n in range(5)] == list(TensorRank)
    assert TensorRank.Four > TensorRank.Zero and sorted(reversed(TensorRank)) == list(TensorRank)
    with pytest.raises(symcrys.InvalidInputError) as raised:
        TensorRank(5)
    assert raised.value.operation == "TensorRank"
    with pytest.raises(ValueError, match="^TensorRank: number is -1, below every count"):
        TensorRank(-1)
    with pytest.raises(symcrys.OverflowError):
        TensorRank(2**64)
    assert TensorRank("Three") is TensorRank.Three
    with pytest.raises(TypeError, match="^TensorRank: number must be an int, not str$"):
        TensorRank("Five")
    with pytest.raises(TypeError, match="^TensorRank: number must be an int, not bool$"):
        TensorRank(True)
    for cls in (TensorKind, TimeParity, IntrinsicSymmetry, MagneticTensorProperty):
        for member in cls:
            assert cls(str(member)) is member
    with pytest.raises(symcrys.ParseError):
        TensorKind("chiral")
    # An intrinsic symmetry applies at the ranks that have the indices it permutes.
    def ranks(s: IntrinsicSymmetry) -> list[int]:
        return [r.number() for r in TensorRank if s.applies_at(r)]
    assert ranks(IntrinsicSymmetry.General) == [0, 1, 2, 3, 4]
    assert ranks(IntrinsicSymmetry.SymmetricFirstPair) == [2, 3, 4]
    assert ranks(IntrinsicSymmetry.Antisymmetric) == [2]
    assert ranks(IntrinsicSymmetry.SymmetricPairsExchangeable) == [4]
    with pytest.raises(TypeError, match="^IntrinsicSymmetry.applies_at: rank must be a member of "
                                        "TensorRank, not int$"):
        IntrinsicSymmetry.General.applies_at(2)  # type: ignore[arg-type]
    assert [f.factor() for f in VoigtFactor] == [1.0, 2.0]
    # The time-even properties are those of the crystal classes, each the same property.
    assert [MagneticTensorProperty(p) for p in TensorProperty] == list(MagneticTensorProperty)[:4]
    assert MagneticTensorProperty("ferromagnetic") is MagneticTensorProperty.Ferromagnetic
    with pytest.raises(TypeError, match="^MagneticTensorProperty: value must be a str or a member "
                                        "of TensorProperty, not int$"):
        MagneticTensorProperty(3)


def test_the_specifications_are_values_checked_by_the_crate() -> None:
    spec = TensorSpec(TensorRank.Three, TensorKind.Polar, IntrinsicSymmetry.SymmetricLastPair)
    assert spec == PIEZOELECTRIC and hash(spec) == hash(PIEZOELECTRIC)
    assert spec != TensorSpec(TensorRank.Three, TensorKind.Axial,
                              IntrinsicSymmetry.SymmetricLastPair)
    assert (spec.rank(), spec.kind(), spec.intrinsic_symmetry()) == \
        (TensorRank.Three, TensorKind.Polar, IntrinsicSymmetry.SymmetricLastPair)
    assert pickle.loads(pickle.dumps(spec)) == spec and copy.deepcopy(spec) == spec
    assert repr(spec) == ("TensorSpec(<TensorRank.Three: 'Three'>, <TensorKind.Polar: 'polar'>, "
                          "<IntrinsicSymmetry.SymmetricLastPair: 'symmetric last pair'>)")
    with pytest.raises(symcrys.InvalidInputError) as raised:
        TensorSpec(TensorRank.Three, TensorKind.Polar, IntrinsicSymmetry.Antisymmetric)
    assert raised.value.operation == "TensorSpec"
    with pytest.raises(TypeError, match="^TensorSpec: rank must be a member of TensorRank, not "
                                        "int$"):
        TensorSpec(3, TensorKind.Polar, IntrinsicSymmetry.General)  # type: ignore[arg-type]
    odd = MagneticTensorSpec(spec, TimeParity.Odd)
    assert odd.spec() == spec and odd.time_parity() is TimeParity.Odd
    assert MagneticTensorSpec(spec).time_parity() is TimeParity.Even
    assert MagneticTensorSpec(spec) == MagneticTensorSpec(spec, TimeParity.Even) != odd
    assert pickle.loads(pickle.dumps(odd)) == odd and hash(odd) == hash(copy.copy(odd))
    assert repr(odd).startswith("MagneticTensorSpec(TensorSpec(") and \
        repr(odd).endswith(", <TimeParity.Odd: 'odd'>)")
    with pytest.raises(TypeError, match="^MagneticTensorSpec: spec must be a TensorSpec, not "):
        MagneticTensorSpec(odd)  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="^MagneticTensorSpec: time_parity must be a member of "
                                        "TimeParity, not str$"):
        MagneticTensorSpec(spec, "odd")  # type: ignore[call-overload]
    # The time-even specification is that of `spec` alone; `None` names no time parity.
    with pytest.raises(TypeError, match="^MagneticTensorSpec: time_parity must be a member of "
                                        "TimeParity, not NoneType$"):
        MagneticTensorSpec(spec, None)  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="^MagneticTensorSpec: time_parity must be a member of "
                                        "TimeParity, not NoneType$"):
        MagneticTensorSpec(spec, time_parity=None)  # type: ignore[call-overload]
    # The time-even properties of a magnetic point group have the specifications of the classes,
    # time-even; the voigt factors of the piezomagnetic tensor are printed below.
    for p in TensorProperty:
        assert MagneticTensorProperty(p).spec() == MagneticTensorSpec(p.spec())
    for m in list(MagneticTensorProperty)[4:]:
        assert m.spec().time_parity() is TimeParity.Odd
    assert MagneticTensorProperty.Magnetoelectric.voigt_factors() is None


# Tensors.


def test_a_tensor_is_checked_within_its_tolerance() -> None:
    assert Tensor(SYMMETRIC, [1, 2, 2, 3]).components() == [1.0, 2.0, 2.0, 3.0]
    with pytest.raises(symcrys.NotIntrinsicallySymmetricError) as raised:
        Tensor(SYMMETRIC, [1, 2, 2.5, 3])
    # Each component relative to the largest, as the crate compares them.
    assert (raised.value.component, raised.value.partner) == (1, 2)
    assert math.isclose(raised.value.deviation, abs(2 / 3 - 2.5 / 3))
    assert Tensor(SYMMETRIC, [1, 2, 2 + 1e-4, 3], tolerance=1e-3).components()[2] == 2 + 1e-4
    with pytest.raises(symcrys.InvalidToleranceError) as invalid:
        Tensor(SYMMETRIC, [1, 2, 2, 3], tolerance=2)
    assert invalid.value.bound == symcrys.tolerances.COMPONENTS_TOLERANCE_BOUND
    with pytest.raises(symcrys.NotFiniteError):
        Tensor(SYMMETRIC, [1, 2, 2, math.nan])
    with pytest.raises(ValueError, match=r"^Tensor: a tensor of rank n = 2 has Nⁿ components in N "
                                         r"dimensions, 1, 2ⁿ or 3ⁿ, not 3"):
        Tensor(SYMMETRIC, [1, 2, 2])
    with pytest.raises(symcrys.InvalidInputError):
        Tensor(SYMMETRIC, [1, 2, 2, 3], dimension=3)
    with pytest.raises(ValueError, match="^Tensor: dimension is 4, where symcrys takes"):
        Tensor(SYMMETRIC, [1, 2, 2, 3], dimension=4)
    with pytest.raises(TypeError, match="^Tensor: entry 3 of components must be a float or an "
                                        "int, not str$"):
        Tensor(SYMMETRIC, [1, 2, 2, "3"])  # type: ignore[list-item]
    with pytest.raises(TypeError, match="^Tensor: spec must be a TensorSpec, not "):
        Tensor(TensorRank.Two, [1])  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        Tensor(SYMMETRIC, [1, 2, 2, 3], size=2)  # type: ignore[call-arg]
    # A tensor of rank 0 has one component in every dimension: the dimension is given.
    scalar = TensorSpec(TensorRank.Zero, TensorKind.Polar, IntrinsicSymmetry.General)
    with pytest.raises(ValueError) as rank_zero:
        Tensor(scalar, [5])
    assert str(rank_zero.value) == ("Tensor: a tensor of rank 0 has one component in every "
                                    "dimension: pass dimension=1, 2 or 3")
    five = Tensor(scalar, [5], dimension=2)
    assert five != Tensor(scalar, [5], dimension=3) and five == Tensor(scalar, [5], dimension=2)
    assert repr(five) == ("Tensor(TensorSpec(<TensorRank.Zero: 'Zero'>, <TensorKind.Polar: "
                          "'polar'>, <IntrinsicSymmetry.General: 'general'>), [5.0], dimension=2)")
    # The components as Python writes them.
    small = Tensor(PYROELECTRIC, [1e-7, 1e16, -0.0])
    assert f", {small.components()!r}, dimension=3)" in repr(small)
    assert "[1e-07, 1e+16, -0.0]" in repr(small)
    # Pickled as it is made, its tolerance with it.
    held = Tensor(SYMMETRIC, [1, 2, 2 + 1e-4, 3], tolerance=1e-3)
    assert pickle.loads(pickle.dumps(held)) == held
    assert pickle.loads(pickle.dumps(five)) == five
    assert copy.copy(held) is held and copy.deepcopy(held) is held
    assert repr(held).endswith("dimension=2, tolerance=0.001)")
    with pytest.raises(TypeError):
        hash(held)


def test_a_tensor_turns_into_another_frame_as_its_kind_says() -> None:
    # A polar vector changes sign under the mirror normal to it, an axial vector does not: the
    # axial one transforms with det R · R, det R = -1 for the mirror.
    mirror = OrthogonalMatrix([[1, 0, 0], [0, 1, 0], [0, 0, -1]])
    assert not mirror.is_proper()
    axial = Tensor(TensorProperty.Ferroaxial.spec(), [0, 0, 1])
    assert axial.rotated(mirror).components() == [0.0, 0.0, 1.0]
    assert Tensor(PYROELECTRIC, [0, 0, 1]).rotated(mirror).components() == [0.0, 0.0, -1.0]
    # The quarter turn about z, its rows the new axes x' = y, y' = -x, takes t_xx to t'_yy.
    turn = OrthogonalMatrix([[0, 1, 0], [-1, 0, 0], [0, 0, 1]])
    assert turn.is_proper()
    xx = Tensor(SYMMETRIC, [1, 0, 0, 0, 0, 0, 0, 0, 0])
    assert xx.rotated(turn).components() == [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]
    assert xx.rotated(turn).spec() == SYMMETRIC
    with pytest.raises(ValueError, match="^Tensor.rotated: matrix is of dimension 2, where this "
                                         "tensor is of dimension 3$"):
        xx.rotated(OrthogonalMatrix([[0, 1], [1, 0]]))
    with pytest.raises(TypeError, match="^Tensor.rotated: matrix must be an OrthogonalMatrix, not "
                                        "list$"):
        xx.rotated([[1, 0, 0], [0, 1, 0], [0, 0, 1]])  # type: ignore[arg-type]
    with pytest.raises(symcrys.OutOfRangeError):
        big = Tensor(PYROELECTRIC, [1.5e308, 1.5e308, 0])
        big.rotated(OrthogonalMatrix([[0.6, 0.8, 0], [-0.8, 0.6, 0], [0, 0, 1]]))
    # A rotated tensor keeps the tolerance of its source, with which it is pickled.
    held = Tensor(SYMMETRIC, [1, 2, 2 + 1e-4, 3], tolerance=1e-3)
    rotated = held.rotated(OrthogonalMatrix([[0, 1], [-1, 0]]))
    assert pickle.loads(pickle.dumps(rotated)) == rotated


def test_a_rotated_tensor_survives_pickle() -> None:
    c = math.sqrt(0.5)
    tensor = Tensor(SYMMETRIC, [2.0, 1.8e-5, 0.0, 0.0])
    rotated = tensor.rotated(OrthogonalMatrix([[c, -c], [c, c]]))
    assert pickle.loads(pickle.dumps(rotated)) == rotated


def test_an_orthogonal_matrix_is_checked_within_its_tolerance() -> None:
    m = OrthogonalMatrix([[0.6, 0.8], [-0.8, 0.6]])
    assert np.array_equal(m.matrix(), [[0.6, 0.8], [-0.8, 0.6]]) and m.is_proper()
    assert not m.matrix().flags.writeable
    assert OrthogonalMatrix([[1.0, 1e-4], [0.0, 1.0]], tolerance=1e-3).is_proper()
    with pytest.raises(symcrys.NotOrthogonalError):
        OrthogonalMatrix([[1.0, 1e-4], [0.0, 1.0]])
    with pytest.raises(symcrys.NotFiniteError):
        OrthogonalMatrix([[math.inf]])
    with pytest.raises(symcrys.InvalidToleranceError):
        OrthogonalMatrix([[1.0]], tolerance=-1.0)
    with pytest.raises(ValueError, match="^OrthogonalMatrix: matrix has 4 rows, where symcrys "
                                         "takes the dimensions 1, 2 and 3$"):
        OrthogonalMatrix(np.eye(4))
    with pytest.raises(ValueError, match="pass a square matrix"):
        OrthogonalMatrix([[1.0, 0.0]])
    with pytest.raises(TypeError, match="^OrthogonalMatrix: matrix must be a matrix"):
        OrthogonalMatrix("1")  # type: ignore[arg-type]
    held = OrthogonalMatrix([[0, 1], [1, 0]], tolerance=1e-3)
    assert pickle.loads(pickle.dumps(held)) == held and copy.deepcopy(held) is held
    assert repr(held) == "OrthogonalMatrix([[0.0, 1.0], [1.0, 0.0]], tolerance=0.001)"
    assert held != OrthogonalMatrix([[0, 1, 0], [1, 0, 0], [0, 0, 1]])


def voigt_relations(quantity: str) -> dict[int, tuple[int, tuple[int, int]]]:
    """The printed relations of a symmetric tensor of rank 2 in Voigt's notation (ITC Vol. D
    § 1.1.4.10.2, p. 24), by the Voigt index α (0-based): the factor and the pair of indices of
    the component of the tensor it is (``S4 = 2S23 = 2S32``: 2 and (1, 2))."""
    rows = table(section(VOIGT, "Voigt indices"), ["Quantity", "Relation"])
    found = {}
    for q, relation in rows:
        if q != quantity:
            continue
        m = re.fullmatch(r"[ST](\d) = (\d?)[ST](\d)(\d)(?: = .*)?", relation)
        if m is not None:
            found[int(m.group(1)) - 1] = (int(m.group(2) or 1),
                                          (int(m.group(3)) - 1, int(m.group(4)) - 1))
    assert len(found) == 6
    return found


def test_voigt_s_notation_is_that_of_print() -> None:
    # The strain carries the factor 2 (S4 = 2S23), the stress the factor 1 (T4 = T23), ITC Vol. D
    # § 1.1.4.10.2 (p. 24).
    components = np.array([[1.0, 6.0, 5.0], [6.0, 2.0, 4.0], [5.0, 4.0, 3.0]])
    tensor = Tensor(SYMMETRIC, components.flatten())
    for quantity, factor in (("strain", VoigtFactor.Two), ("stress", VoigtFactor.One)):
        relations = voigt_relations(quantity)
        expected = [f * components[i][j] for f, (i, j) in (relations[a] for a in range(6))]
        assert np.array_equal(tensor.to_voigt([factor]), expected), quantity
        assert Tensor.read_voigt(SYMMETRIC, expected, [factor]) == tensor
    # The piezoelectric d_iα = d_ijk + d_ikj for α = 4, 5, 6 (§ 1.1.4.10.3, p. 24): d14 = 1 of
    # the factor 2 is d_123 = d_132 = 1/2.
    third = table(section(VOIGT, "Third-rank tensors"), ["Quantity", "Relation", "Note"])
    assert any(r[1] == "d_ijk + d_ikj (j ≠ k) = d_iα (α = 4, 5, 6)" for r in third)
    d14 = [[0, 0, 0, 1, 0, 0], [0] * 6, [0] * 6]
    d = Tensor.read_voigt(PIEZOELECTRIC, d14, [VoigtFactor.Two])
    assert d.components()[component(0, 1, 2)] == d.components()[component(0, 2, 1)] == 0.5
    assert np.array_equal(d.to_voigt([VoigtFactor.Two]), d14)
    assert d.to_voigt([VoigtFactor.One]).shape == (3, 6)
    # Symmetric in the first pair, 6 × 3; rank 4 with symmetric pairs, 6 × 6.
    first = TensorSpec(TensorRank.Three, TensorKind.Polar, IntrinsicSymmetry.SymmetricFirstPair)
    e = Tensor.read_voigt(first, np.eye(6, 3), [VoigtFactor.One])
    assert e.to_voigt([VoigtFactor.One]).shape == (6, 3)
    elastic = TensorSpec(TensorRank.Four, TensorKind.Polar,
                         IntrinsicSymmetry.SymmetricPairsExchangeable)
    c = Tensor.read_voigt(elastic, np.eye(6), [VoigtFactor.One, VoigtFactor.One])
    assert c.to_voigt([VoigtFactor.One, VoigtFactor.One]).tolist() == np.eye(6).tolist()
    # The piezomagnetic Λ_i4 = 2Λ_i23 (eq. (1.5.7.4), p. 134): the factor 2.
    magnetic = table(section(VOIGT, "The piezomagnetic tensor"), ["Quantity", "Relation"])
    [printed] = [re.fullmatch(r"Λ_i4 = (\d)Λ_i23", r[1]) for r in magnetic if "Λ_i4" in r[1]]
    assert printed is not None
    voigt_factors = MagneticTensorProperty.Piezomagnetic.voigt_factors()
    assert voigt_factors is not None
    assert [f.factor() for f in voigt_factors] == [float(printed.group(1))]


def test_the_refusals_of_voigt_s_notation() -> None:
    with pytest.raises(ValueError, match="^Tensor.read_voigt: voigt is no array of Voigt's "
                                         "notation, of 6 numbers or of the rows of a matrix of "
                                         "3 × 6, 6 × 3 or 6 × 6$"):
        Tensor.read_voigt(SYMMETRIC, [1, 2, 3, 4, 5], [VoigtFactor.Two])
    with pytest.raises(ValueError, match="no array of Voigt's notation"):
        Tensor.read_voigt(SYMMETRIC, [[1, 2, 3]], [VoigtFactor.Two])
    with pytest.raises(ValueError, match="^Tensor.read_voigt: voigt is an array of 3 dimensions"):
        Tensor.read_voigt(SYMMETRIC, np.zeros((3, 6, 1)), [VoigtFactor.Two])
    with pytest.raises(TypeError, match="^Tensor.read_voigt: factors must be a sequence of "
                                        "VoigtFactor, not str$"):
        Tensor.read_voigt(SYMMETRIC, [1, 2, 3, 4, 5, 6], "Two")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^Tensor.read_voigt: factors must be a sequence of "
                                        "VoigtFactor, not bytes$"):
        Tensor.read_voigt(SYMMETRIC, [1, 2, 3, 4, 5, 6], b"2")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="^Tensor.read_voigt: entry 0 of factors must be a member "
                                        "of VoigtFactor, not int$"):
        Tensor.read_voigt(SYMMETRIC, [1, 2, 3, 4, 5, 6], [2])  # type: ignore[list-item]
    with pytest.raises(symcrys.InvalidInputError):
        Tensor.read_voigt(SYMMETRIC, [[0] * 6] * 3, [VoigtFactor.Two])
    with pytest.raises(symcrys.InvalidInputError) as raised:
        Tensor.read_voigt(SYMMETRIC, [1, 2, 3, 4, 5, 6], [VoigtFactor.Two, VoigtFactor.Two])
    assert raised.value.operation == "Tensor.read_voigt"
    general = TensorSpec(TensorRank.Two, TensorKind.Polar, IntrinsicSymmetry.General)
    with pytest.raises(symcrys.InvalidInputError):
        Tensor.read_voigt(general, [1, 2, 3, 4, 5, 6], [VoigtFactor.Two])
    with pytest.raises(ValueError, match="^Tensor.to_voigt: a question of the tensors of space, of "
                                         "dimension 3, where this one is of dimension 2$"):
        Tensor(SYMMETRIC, [1, 2, 2, 3]).to_voigt([VoigtFactor.Two])
    strain = Tensor(SYMMETRIC, np.eye(3).flatten())
    with pytest.raises(symcrys.InvalidInputError) as twice:
        strain.to_voigt([VoigtFactor.Two, VoigtFactor.Two])
    assert twice.value.operation == "Tensor.to_voigt"
    # A component beyond the range of floating point, or underflowing to zero.
    with pytest.raises(symcrys.OutOfRangeError, match="^Tensor.to_voigt: "):
        Tensor(SYMMETRIC, [0, 1.5e308, 0, 1.5e308, 0, 0, 0, 0, 0]).to_voigt([VoigtFactor.Two])
    with pytest.raises(symcrys.OutOfRangeError, match="^Tensor.read_voigt: "):
        Tensor.read_voigt(SYMMETRIC, [0, 0, 0, 0, 0, 5e-324], [VoigtFactor.Two])
    loose: Any = VoigtFactor.Two
    with pytest.raises(TypeError, match="^Tensor.to_voigt: factors must be a sequence"):
        strain.to_voigt(loose)


def test_the_component_classes_of_a_form_are_the_relations_of_its_basis() -> None:
    """The classes and their sums give the basis; a component in no class vanishes."""
    elastic = TensorSpec(
        TensorRank.Four, TensorKind.Polar, IntrinsicSymmetry.SymmetricPairsExchangeable
    )

    def flat(component: list[int]) -> int:
        return int(np.ravel_multi_index(component, (3, 3, 3, 3)))

    for name in ("1", "2/m", "3", "32", "4", "6/mmm", "m-3m"):
        form = CrystalClass(name).standard_setting().tensor_form(elastic)
        basis = form.basis()
        rest = basis.copy()
        classes = form.component_classes()
        assert [c.components()[0] for c in classes if c.is_independent()] == form.parameters()
        for one in classes:
            assert isinstance(one, ComponentClass)
            first = basis[:, flat(one.components()[0])]
            for component, factor in zip(one.components(), one.factors(), strict=True):
                np.testing.assert_array_equal(basis[:, flat(component)], factor * first)
                rest[:, flat(component)] = 0
            if not one.is_independent():
                total = np.zeros(len(basis))
                for of, coefficient in one.terms():
                    total += coefficient * basis[:, flat(classes[of].components()[0])]
                np.testing.assert_array_equal(total, first)
        assert not rest.any()


def test_a_component_class_is_a_value() -> None:
    """Equality, copies and the text of a class."""
    spec = TensorProperty.Pyroelectric.spec()
    [a] = CrystalClass("6mm").standard_setting().tensor_form(spec).component_classes()
    [b] = CrystalClass("4mm").standard_setting().tensor_form(spec).component_classes()
    [c] = CrystalClass("m").standard_setting().tensor_form(spec).component_classes()[:1]
    assert a == b and a != c and a != 1
    assert copy.copy(a) is a and copy.deepcopy(a) is a
    assert repr(a) == "ComponentClass(components=[[2]], factors=array([1.]), terms=[])"
    with pytest.raises(TypeError):
        hash(a)
    with pytest.raises(TypeError):
        ComponentClass()
