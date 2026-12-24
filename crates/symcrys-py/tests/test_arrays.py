"""The arrays that the package takes (`crates/MAPPING.md`, rule N): one with a masked entry is
refused by every function that reads an array, whatever value the mask hides, and one without is
read as any array; the times and durations of NumPy are no numbers, in any unit.
"""

from __future__ import annotations

import re
import warnings
from collections.abc import Callable, Sequence
from fractions import Fraction
from typing import Any

import numpy as np
import numpy.ma.mrecords
import pytest

import symcrys.lattices
from symcrys import (
    AffineGroup,
    CartesianGroup,
    CartesianOp,
    CoordinateChange,
    IntrinsicSymmetry,
    SymOp,
    Tensor,
    TensorKind,
    TensorRank,
    TensorSpec,
    VoigtFactor,
)
from symcrys.crystal_classes import CrystalClass
from symcrys.lattices import LatticeBasis
from symcrys.magnetic_point_groups import MagneticPointGroup
from symcrys.plane_groups import PlaneGroup

# Untyped: the stubs of the package name no masked array, and NumPy 2.2 has no types for its own.
Reader = Callable[[Any], Any]
MA: Any = np.ma

ONE = np.eye(3, dtype=np.int64)
CHANGE: Any = CoordinateChange.identity(3)
OPERATION: Any = SymOp.identity(3, affine=True)
CUBE: Any = LatticeBasis(np.eye(3))
CLASS: Any = CrystalClass("4mm").standard_setting()
MAGNETIC: Any = MagneticPointGroup("4mm").standard_setting()
PLANE: Any = PlaneGroup("p4mm").standard_setting()
GROUP: Any = AffineGroup([SymOp.identity(3, affine=True)])
CARTESIAN: Any = CartesianGroup([CartesianOp(np.eye(3))])
SYMMETRIC = TensorSpec(TensorRank.Two, TensorKind.Polar, IntrinsicSymmetry.TotallySymmetric)
PLAIN = TensorSpec(TensorRank.One, TensorKind.Polar, IntrinsicSymmetry.General)
untyped: Any = symcrys

#: Every function that reads a vector, by the name of its argument in the message.
VECTORS: list[tuple[str, Reader]] = [
    ("CoordinateChange: shift", lambda v: untyped.CoordinateChange(ONE, v)),
    ("CoordinateChange.read: shift", lambda v: untyped.CoordinateChange.read(ONE, v)),
    ("CoordinateChange.point: x", CHANGE.point),
    ("CoordinateChange.direction: uvw", CHANGE.direction),
    ("CoordinateChange.face: hkl", CHANGE.face),
    ("SymOp: translation", lambda v: untyped.SymOp(ONE, v)),
    ("SymOp.read: translation", lambda v: untyped.SymOp.read(ONE, v)),
    ("SymOp.point: x", OPERATION.point),
    ("Coordinates: constant", lambda v: untyped.Coordinates(ONE, v)),
    ("SymbolicIndex: coefficients", lambda v: untyped.SymbolicIndex(v, 0)),
    ("LatticeBasis.direction: uvw", CUBE.direction),
    ("LatticeBasis.face_normal: hkl", CUBE.face_normal),
    ("LatticeBasis.angle_between_directions: u",
     lambda v: CUBE.angle_between_directions(v, [0, 0, 1])),
    ("LatticeBasis.angle_between_directions: v",
     lambda v: CUBE.angle_between_directions([0, 0, 1], v)),
    ("LatticeBasis.angle_between_faces: h1", lambda v: CUBE.angle_between_faces(v, [0, 0, 1])),
    ("LatticeBasis.angle_between_faces: h2", lambda v: CUBE.angle_between_faces([0, 0, 1], v)),
    ("Setting.site_symmetry: x", CLASS.site_symmetry),
    ("Setting.orbit: x", CLASS.orbit),
    ("Setting.wyckoff_position: x", CLASS.wyckoff_position),
    ("Setting.wyckoff_position: x", MAGNETIC.wyckoff_position),
    ("Setting.wyckoff_distances: point", CLASS.wyckoff_distances),
    ("AffineGroup.site_symmetry: point", GROUP.site_symmetry),
    ("AffineGroup.orbit: point", GROUP.orbit),
    ("CartesianGroup.site_symmetry: direction", CARTESIAN.site_symmetry),
    ("CartesianGroup.orbit: direction", CARTESIAN.orbit),
    ("Tensor: components", lambda v: untyped.Tensor(PLAIN, v)),
]

#: Every function that reads a matrix.
MATRICES: list[tuple[str, Reader]] = [
    ("CoordinateChange: linear", lambda m: untyped.CoordinateChange(m, [0, 0, 0])),
    ("CoordinateChange.from_linear: linear", untyped.CoordinateChange.from_linear),
    ("CoordinateChange.read: linear", lambda m: untyped.CoordinateChange.read(m, [0, 0, 0])),
    ("CoordinateChange.metric: g", CHANGE.metric),
    ("SymOp: linear", untyped.SymOp),
    ("SymOp.read: linear", lambda m: untyped.SymOp.read(m, [0, 0, 0])),
    ("Coordinates: linear", lambda m: untyped.Coordinates(m, [0, 0, 0])),
    ("Coordinates.from_linear: linear", untyped.Coordinates.from_linear),
    ("LatticeBasis: basis", untyped.lattices.LatticeBasis),
    ("CartesianOp: matrix", untyped.CartesianOp),
    ("OrthogonalMatrix: matrix", untyped.OrthogonalMatrix),
]

#: Functions that read a number.
NUMBERS: list[tuple[str, Reader]] = [
    ("Uvw: index 0", lambda n: untyped.Uvw(n, 0, 1)),
    ("CellParameters: a", lambda n: untyped.lattices.CellParameters(n, 4, 4, 90, 90, 90)),
    ("SymbolicIndex: constant", lambda n: untyped.SymbolicIndex([1, 0, 0], n)),
    ("SymOp.identity: dimension", untyped.SymOp.identity),
    ("CoordinateChange.read: tolerance",
     lambda n: untyped.CoordinateChange.read(ONE, [0, 0, 0], tolerance=n)),
    ("Setting.orbit: tolerance", lambda n: CLASS.orbit([0.0, 0.0, 0.0], tolerance=n)),
]


class Holder:
    """An object that NumPy reads as an array, as a series of pandas is."""

    def __init__(self, array: Any) -> None:
        self.array = array

    def __array__(self, dtype: object = None, copy: object = None) -> Any:
        return self.array


class Marked(np.ndarray[Any, Any]):
    """A subclass of the array of NumPy with an attribute `mask` of its own, as that of Astropy."""

    mask: Any


def marked(entries: object, mask: object, cls: type[Marked] = Marked) -> Marked:
    """An array of the subclass with the attribute."""
    array = np.array(entries).view(cls)
    array.mask = mask
    return array


ENTRIES = "has masked entries, which are missing values: pass a value for each"
ENTRY = "is masked, a missing value: pass a value for it"


def masked(entries: object, mask: object, dtype: Any = None) -> Any:
    """A masked array."""
    return MA.array(entries, mask=mask, dtype=dtype)


def place(name: str, entry: int) -> str:
    """The entry of an argument, as a message names it."""
    operation, argument = name.split(": ")
    return f"{operation}: entry {entry} of {argument}"


def refused(message: str, call: Callable[[], object]) -> None:
    """That `call` raises a plain `ValueError` with the message."""
    with pytest.raises(ValueError, match="^" + re.escape(message) + "$") as raised:
        call()
    assert type(raised.value) is ValueError


@pytest.mark.parametrize(("name", "read"), VECTORS)
def test_a_masked_entry_of_a_vector_is_refused_whatever_it_hides(name: str, read: Reader) -> None:
    for hidden in (0, 1, 0.17, float("nan"), Fraction(1, 2), None):
        dtype = object if hidden is None or isinstance(hidden, Fraction) else None
        refused(f"{name} {ENTRIES}", lambda: read(masked([hidden, 0, 1], [1, 0, 0], dtype)))
        # An entry of its own, in a list and in an array of objects.
        refused(f"{place(name, 0)} {ENTRY}", lambda: read([masked(hidden, True, dtype), 0, 1]))
    refused(f"{place(name, 1)} {ENTRY}", lambda: read([0, MA.masked, 1]))
    refused(f"{place(name, 1)} {ENTRY}",
            lambda: read(np.array([0, MA.masked, 1], dtype=object)))
    refused(f"{name} {ENTRY}", lambda: read(MA.masked))
    # The mask is read before the shape and the type.
    refused(f"{name} {ENTRIES}", lambda: read(masked([[0, 1]], [[0, 1]])))
    refused(f"{name} {ENTRIES}", lambda: read(masked(["a", "b"], [0, 1])))


@pytest.mark.parametrize(("name", "read"), MATRICES)
def test_a_masked_entry_of_a_matrix_is_refused_whatever_it_hides(name: str, read: Reader) -> None:
    operation, argument = name.split(": ")
    mask = [[0, 0, 0], [0, 1, 0], [0, 0, 0]]
    for hidden in (1, -1, 0.5):
        m: Any = ONE.tolist()
        m[1][1] = hidden
        refused(f"{name} {ENTRIES}", lambda: read(masked(m, mask)))
        # Rows that are masked arrays, in a list.
        refused(f"{operation}: row 1 of {argument} {ENTRIES}",
                lambda: read([masked(r, k) for r, k in zip(m, mask)]))
    refused(f"{operation}: entry 1 of row 1 of {argument} {ENTRY}",
            lambda: read([[1, 0, 0], [0, MA.masked, 0], [0, 0, 1]]))


@pytest.mark.parametrize(("name", "read"), NUMBERS)
def test_a_masked_number_is_refused(name: str, read: Reader) -> None:
    for number in (MA.masked, masked(0, True), masked(1, True)):
        refused(f"{name} {ENTRY}", lambda: read(number))


def test_the_other_readers_refuse_a_masked_entry() -> None:
    # The corners of a box, in the plane.
    for hidden in (0, 1):
        corner = masked([hidden, 0], [1, 0])
        refused(f"Setting.symmetry_elements_in: lower {ENTRIES}",
                lambda: PLANE.symmetry_elements_in(corner, [1, 1]))
        refused(f"Setting.symmetry_elements_in: upper {ENTRIES}",
                lambda: PLANE.symmetry_elements_in([0, 0], corner))
    # The components of a tensor, as many as its rank asks for.
    components = masked(np.eye(3).ravel(), [1] + 8 * [0])
    refused(f"Tensor: components {ENTRIES}", lambda: Tensor(SYMMETRIC, components))
    # Voigt's notation, of one and of two dimensions.
    read: Any = Tensor.read_voigt
    two = [VoigtFactor.Two]
    name = "Tensor.read_voigt: "
    refused(f"{name}voigt {ENTRIES}", lambda: read(SYMMETRIC, masked(range(6), [1] + 5 * [0]), two))
    refused(f"{name}voigt {ENTRIES}", lambda: read(SYMMETRIC, masked(np.eye(6), np.eye(6)), two))
    refused(f"{name}row 0 of voigt {ENTRIES}",
            lambda: read(SYMMETRIC, [masked(range(6), [1] + 5 * [0])] * 3, two))
    refused(f"{name}entry 0 of voigt {ENTRY}",
            lambda: read(SYMMETRIC, [MA.masked, 1, 1, 0, 0, 0], two))
    # The lists of objects of the package, which are no arrays of numbers.
    factors = masked(two, [1], object)
    refused(f"{name}factors {ENTRIES}", lambda: read(SYMMETRIC, range(6), factors))
    tensor: Any = Tensor(SYMMETRIC, np.eye(3).ravel())
    refused(f"Tensor.to_voigt: factors {ENTRIES}", lambda: tensor.to_voigt(factors))
    refused(f"Tensor.to_voigt: entry 0 of factors {ENTRY}", lambda: tensor.to_voigt([MA.masked]))
    name = "LatticeBasis.operations_in_bravais_group: "
    points = masked([SymOp(ONE)] * 2, [0, 1], object)
    refused(f"{name}operations {ENTRIES}", lambda: CUBE.operations_in_bravais_group(points))
    refused(f"{name}entry 1 of operations {ENTRY}",
            lambda: CUBE.operations_in_bravais_group(list(points)))
    for cls, op in ((untyped.AffineGroup, OPERATION), (untyped.CartesianGroup, CartesianOp(ONE))):
        operations = masked([op, op], [0, 1], object)
        refused(f"{cls.__name__}: operations {ENTRIES}", lambda: cls(operations))
        refused(f"{cls.__name__}: entry 1 of operations {ENTRY}", lambda: cls(list(operations)))
        # An array of them is refused by its type, as one without a mask.
        with pytest.raises(TypeError, match="operations must be a sequence of"):
            cls(masked([op, op], [0, 0], object))


@pytest.mark.filterwarnings("ignore:the matrix subclass:PendingDeprecationWarning")
def test_the_mask_of_an_array_behind_another_type_is_read() -> None:
    class Listed(Marked):
        """The same, registered as a sequence."""

    # `register` takes any class, which its type does not say.
    register: Any = Sequence.register
    register(Listed)
    point = [0.17, 0, 1]
    message = f"Setting.orbit: x {ENTRIES}"
    refused(message, lambda: CLASS.orbit(Holder(masked(point, [1, 0, 0]))))
    masks: list[Any] = [np.array([True, False, False]), [True, False, False], True, np.True_,
                        np.array(True)]
    for cls in (Marked, Listed):
        assert len(CLASS.orbit(np.array(point).view(cls))) == 4  # No attribute `mask`.
        for mask in masks:
            refused(message, lambda: CLASS.orbit(marked(point, mask, cls)))
            refused(f"Setting.orbit: entry 0 of x {ENTRY}",
                    lambda: CLASS.orbit([marked(0.17, True, cls), 0, 1]))
        refused(f"CartesianOp: matrix {ENTRIES}",
                lambda: untyped.CartesianOp(marked(ONE, ONE == 1, cls)))
        refused(f"Tensor.read_voigt: voigt {ENTRIES}",
                lambda: untyped.Tensor.read_voigt(SYMMETRIC, marked(range(6), True, cls),
                                                  [VoigtFactor.Two]))
    # A matrix of NumPy, as an array of two dimensions, with a mask and without one.
    matrix: Any = np.matrix(ONE)
    assert untyped.CartesianOp(matrix) == CartesianOp(ONE)
    assert untyped.CartesianOp(masked(matrix, False)) == CartesianOp(ONE)
    refused(f"CartesianOp: matrix {ENTRIES}", lambda: untyped.CartesianOp(masked(matrix, ONE)))
    # An array of records has a mask of records, and is refused by its shape without one.
    fields = [("x", float), ("y", float), ("z", float)]
    refused(f"Setting.orbit: x {ENTRIES}",
            lambda: CLASS.orbit(masked([(0.17, 0, 1)], [(1, 0, 0)], fields)))
    refused("Setting.orbit: entry 0 of x is a sequence or an array, where a number is asked",
            lambda: CLASS.orbit(masked([(0.17, 0, 1)], [(0, 0, 0)], fields)))
    # One record of it, and the masked array of records, with the same mask.
    refused(f"Setting.orbit: x {ENTRY}",
            lambda: CLASS.orbit(masked([(0.17, 0, 1)], [(1, 0, 0)], fields)[0]))
    records: Any = numpy.ma.mrecords
    for hidden in (1, 0):
        x = records.fromarrays([masked([0.17], [hidden]), [0.0], [1.0]])
        with pytest.raises(ValueError, match=ENTRIES if hidden else "x is a sequence or an array"):
            CLASS.orbit(x)


def test_an_attribute_mask_that_is_no_mask_is_not_read_as_one() -> None:
    # Of another type or shape than that of the booleans of the entries.
    point = [0.17, 0, 1]
    others: list[Any] = [
        np.int64(7), 7, None, "mask", [1, 0, 0], np.ones(3), np.zeros(3, dtype=object),
        np.array([False] * 3, dtype=object), np.ones((7, 7), dtype=bool), [True], [True, [True]],
        lambda: True, np.ones(3, dtype=[("a", bool), ("b", float)]), np.ones(3, dtype="V1"),
        [False, False, False], False,
    ]
    for mask in others:
        assert len(CLASS.orbit(marked(point, mask))) == 4, mask
    # A column of an array of records that has the name, of numbers and of booleans.
    for kind in (float, bool):
        column: Any = np.rec.array([(0.17, 1)], dtype=[("x", float), ("mask", kind)])
        refused("Setting.orbit: entry 0 of x is a sequence or an array, where a number is asked",
                lambda: CLASS.orbit(column))


def test_an_error_in_reading_a_mask_is_passed_on() -> None:
    class Failing:
        def __array__(self, dtype: Any = None, copy: Any = None) -> Any:
            raise RuntimeError("the mask is not there")

    with pytest.raises(RuntimeError, match="the mask is not there"):
        CLASS.orbit(marked([0.17, 0, 1], Failing()))


def test_a_masked_array_without_masked_entries_is_an_array() -> None:
    # The point 0.17,0,1 lies on a mirror plane of 4mm, 0,0,1 on the axis.
    for mask in (False, [0, 0, 0], MA.nomask):
        assert CLASS.site_symmetry(masked([0.17, 0, 1], mask)).multiplicity == 4
        assert CLASS.site_symmetry(masked([0, 0, 1], mask)).multiplicity == 1
        exact = masked([Fraction(1, 2), 0, 1], mask, object)
        assert CHANGE.point(exact).tolist() == [Fraction(1, 2), 0, 1]
    for _, read in MATRICES:
        # The texts compared, as one of the results is an array itself.
        assert repr(read(masked(ONE, False))) == repr(read(ONE))
        assert repr(read([masked(row, False) for row in ONE])) == repr(read(ONE))
    components = np.eye(3).ravel()
    assert Tensor(SYMMETRIC, masked(components, False)) == Tensor(SYMMETRIC, components)


@pytest.mark.parametrize("unit", ["Y", "M", "W", "D", "h", "m", "s", "ms", "us", "ns", "ps",
                                  "fs", "as", None])
@pytest.mark.parametrize("name", ["datetime64", "timedelta64"])
def test_times_and_durations_are_no_numbers_in_any_unit(name: str, unit: str | None) -> None:
    dtype = name if unit is None else f"{name}[{unit}]"
    not_a_number = f"must be an int, a Fraction or a float, not numpy.{name}$"
    with warnings.catch_warnings():
        # The type without a unit is deprecated in NumPy, and one of a time holds no number.
        warnings.simplefilter("ignore", DeprecationWarning)
        times = np.array(3 * ["NaT"] if unit is None else [0, 0, 1], dtype=dtype)
        square = np.array(9 * ["NaT"], dtype=dtype).reshape(3, 3)
    # An array, the scalars of one, and a series of them.
    for x in (times, list(times), Holder(times)):
        with pytest.raises(TypeError, match=f"^CoordinateChange.point: entry 0 of x {not_a_number}"):
            CHANGE.point(x)
    for m in (square, list(square), Holder(square)):
        with pytest.raises(TypeError, match="^CoordinateChange.metric: entry 0 of row 0 of g must "
                                            f"be a float or an int, not numpy.{name}$"):
            CHANGE.metric(m)
    with pytest.raises(TypeError, match=f"^Tensor: entry 0 of components .*, not numpy.{name}$"):
        untyped.Tensor(PLAIN, times)
    with pytest.raises(TypeError, match=f"^Tensor.read_voigt: entry 0 of voigt .* numpy.{name}$"):
        untyped.Tensor.read_voigt(SYMMETRIC, np.repeat(times, 2), [VoigtFactor.Two])
    # One of them is neither a number nor an array, where a number and where a vector is asked.
    with pytest.raises(TypeError, match=f"^Uvw: index 0 must be an int, not numpy.{name}$"):
        untyped.Uvw(times[0], 0, 1)
    with pytest.raises(TypeError, match=f"x must be a vector, .*, not numpy.{name}$"):
        CHANGE.point(times[0])
