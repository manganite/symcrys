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


class Unit:
    """A unit of measurement with a scale and powers, as those of Astropy, pint and unyt."""

    def __init__(self, name: str, scale: float = 1.0) -> None:
        self.name, self.scale = name, scale

    def __pow__(self, n: int) -> Unit:
        return Unit("" if n == 0 else f"{self.name}{n}", self.scale**n)

    def __eq__(self, other: object) -> bool:
        # The radian of pint equals the number 1, though it has a name.
        name = "" if self.name == "rad" else self.name
        return isinstance(other, Unit) and (name, self.scale) == (other.name, other.scale)

    def __str__(self) -> str:
        return self.name


class Unknown(Unit):
    """A unit that a package does not know, which has no powers."""

    def __pow__(self, n: int) -> Unit:
        raise ValueError(f"{self.name} is unknown")


class Quantity(np.ndarray[Any, Any]):
    """An array with a unit, a subclass of the array of NumPy, as that of Astropy."""

    unit: Any


class Length(float):
    """A single number with a unit, a subclass of `float`, as that of pymatgen."""

    unit: Any


def quantity(entries: object, unit: object) -> Any:
    array = np.array(entries).view(Quantity)
    array.unit = unit
    return array


def held(entries: object, unit: object) -> Any:
    """An array with a unit in an object that is none itself, as that of pint."""
    holder: Any = Holder(np.array(entries))
    holder.units = unit
    return holder


def length(number: float, unit: object) -> Length:
    result = Length(number)
    result.unit = unit
    return result


ADVICE = "pass plain numbers in the unit asked for, for coordinates the ratios to the cell " \
         "edges, both in the same unit"
NM = Unit("nm")


def refused_unit(place: str, unit: str, call: Callable[[], object]) -> None:
    """That `call` raises the `TypeError` of a value with a unit."""
    with pytest.raises(TypeError, match="^" + re.escape(f"{place} has a unit ({unit}): {ADVICE}")):
        call()


@pytest.mark.parametrize("make", [quantity, held])
def test_an_array_with_a_unit_is_refused_by_every_reader(make: Callable[..., Any]) -> None:
    for name, read in VECTORS:
        refused_unit(name, "nm", lambda: read(make([0.1, 0, 0.2], NM)))
        refused_unit(place(name, 0), "nm", lambda: read([make(0.1, NM), 0, 1]))
        objects = np.empty(3, dtype=object)
        objects[:] = [0, length(0.1, NM), 1]
        refused_unit(place(name, 1), "nm", lambda: read(objects))
    for name, read in MATRICES:
        operation, argument = name.split(": ")
        refused_unit(name, "nm", lambda: read(make(ONE, NM)))
        refused_unit(f"{operation}: row 0 of {argument}", "nm",
                     lambda: read([make(row, NM) for row in ONE]))
    for name, read in NUMBERS:
        refused_unit(name, "deg", lambda: read(make(1, Unit("deg"))))
        refused_unit(name, "deg", lambda: read(length(1, Unit("deg"))))
    voigt: Any = Tensor.read_voigt
    two = [VoigtFactor.Two]
    refused_unit("Tensor.read_voigt: voigt", "nm",
                 lambda: voigt(SYMMETRIC, make(range(6), NM), two))
    refused_unit("Tensor.read_voigt: row 0 of voigt", "nm",
                 lambda: voigt(SYMMETRIC, [make(range(6), NM)] * 3, two))
    refused_unit("Setting.symmetry_elements_in: lower", "nm",
                 lambda: PLANE.symmetry_elements_in(make([0, 0], NM), [1, 1]))


def test_a_unit_is_refused_but_for_the_dimensionless_one_without_a_scale() -> None:
    point = [0.17, 0, 1]
    for make in (quantity, held):
        assert len(CLASS.orbit(make(point, Unit("")))) == 4
        for unit in (Unit("rad"), Unit("%", 0.01), Unit("nm/Å", 10.0), Unit("", 10.0),
                     Unknown("foo")):
            refused_unit("Setting.orbit: x", str(unit), lambda: CLASS.orbit(make(point, unit)))
    assert len(CLASS.orbit([length(0.17, Unit("")), 0, 1])) == 4
    # The unit of an array that another object holds (xarray), or gives as an array.
    holder: Any = Holder(np.array(point))
    holder.data = quantity(point, NM)
    refused_unit("Setting.orbit: x", "nm", lambda: CLASS.orbit(holder))
    refused_unit("Setting.orbit: x", "nm", lambda: CLASS.orbit(Holder(quantity(point, NM))))
    # An array of 0 dimensions that holds one, as an entry.
    single: Any = Holder(np.array(0.17))
    single.data = quantity(0.17, NM)
    refused_unit("Setting.orbit: entry 0 of x", "nm", lambda: CLASS.orbit([single, 0, 1]))
    # A unit that is a single value of the class of the array.
    two = quantity(2.0, None)
    refused_unit("Setting.orbit: x", "2.0", lambda: CLASS.orbit(quantity(point, two)))


def test_the_mask_that_an_object_with_a_unit_passes_on_is_read() -> None:
    # The dimensionless quantity of pint, which gives NumPy the values that its mask hides.
    message = f"Setting.orbit: x {ENTRIES}"
    one = Unit("")
    for hidden in (0.17, 0.0):
        array = masked([hidden, 0, 1], [1, 0, 0])
        ratio = held([hidden, 0, 1], one)
        ratio.mask = array.mask
        refused(message, lambda: CLASS.orbit(ratio))
        # Its numbers as the attribute `magnitude`, and the object in another that holds it.
        ratio = held([hidden, 0, 1], one)
        ratio.magnitude = array
        refused(message, lambda: CLASS.orbit(ratio))
        ratio.mask = array.mask
        holder: Any = Holder(np.array([hidden, 0, 1]))
        holder.data = ratio
        refused(message, lambda: CLASS.orbit(holder))
    # No entry masked, and an attribute `mask` of an object without a unit, a coordinate.
    ratio = held([0.17, 0, 1], one)
    ratio.mask = np.array([False] * 3)
    ratio.magnitude = masked([0.17, 0, 1], False)
    assert len(CLASS.orbit(ratio)) == 4
    holder = Holder(np.array([0.17, 0, 1]))
    holder.mask = holder.data = np.array([True, False, False])
    assert len(CLASS.orbit(holder)) == 4


def test_the_numbers_of_an_object_with_a_unit_are_read_without_its_warning() -> None:
    class Warns(Holder):
        """A quantity whose conversion warns that it drops the unit, as that of pint."""

        units = Unit("")

        def __array__(self, dtype: object = None, copy: object = None) -> Any:
            warnings.warn("the unit is stripped", stacklevel=2)
            return self.array

        @property
        def magnitude(self) -> Any:
            return self.array

    with warnings.catch_warnings():
        warnings.simplefilter("error")
        assert len(CLASS.orbit(Warns(np.array([0.17, 0, 1])))) == 4


@pytest.mark.parametrize("error", [RuntimeError, KeyboardInterrupt])
def test_an_error_in_a_look_that_the_caller_has_not_asked_for(error: type[BaseException]) -> None:
    class Unprintable(Unit):
        def __str__(self) -> str:
            raise error

    class Holding(Holder):
        @property
        def data(self) -> Any:
            raise error

    point = np.array([0.17, 0, 1])
    if error is KeyboardInterrupt:
        with pytest.raises(KeyboardInterrupt):
            CLASS.orbit(held(point, Unprintable("nm")))
        with pytest.raises(KeyboardInterrupt):
            CLASS.orbit(Holding(point))
    else:
        with pytest.raises(TypeError, match="^Setting.orbit: x has a unit: pass plain numbers"):
            CLASS.orbit(held(point, Unprintable("nm")))
        assert len(CLASS.orbit(Holding(point))) == 4


def test_another_attribute_unit_is_no_unit() -> None:
    # A text, a number, a function, and a column or a coordinate of this name.
    point = [0.17, 0, 1]
    others: list[Any] = [None, "nm", 7, 0.5, Fraction(1, 2), np.float64(2), np.True_, len, [1, 2],
                         {"a": 1}, np.ones(3), np.array(5), Holder(np.ones(3)), Quantity, NM.name]
    for other in others:
        for make in (quantity, held):
            assert len(CLASS.orbit(make(point, other))) == 4, other
    nested: Any = Holder(np.array(point))
    nested.units = held(5, None)
    assert len(CLASS.orbit(nested)) == 4
    column: Any = np.rec.array([(0.17, 1.0)], dtype=[("x", float), ("unit", float)])
    refused("Setting.orbit: entry 0 of x is a sequence or an array, where a number is asked",
            lambda: CLASS.orbit(column))


class Table:
    """A table of columns, each of a type of its own, as that of pandas."""

    def __init__(self, *columns: list[Any]) -> None:
        self.columns = [np.array(c) for c in columns]

    def __array__(self, dtype: Any = None, copy: object = None) -> Any:
        columns = [c.astype(object) for c in self.columns] if dtype == object else self.columns
        return np.column_stack(columns)


def test_what_the_error_of_a_large_number_advises_is_taken() -> None:
    change: Any = CoordinateChange.identity(2)
    mixed = Table([1, 2**53 + 1], [0.5, 1.0])
    with pytest.raises(symcrys.OverflowError, match="pass numpy.asarray of it"):
        change.metric(mixed)
    # Its numbers as they are, rounded; the exact integer beside a float is refused.
    assert change.metric(np.asarray(mixed)).tolist() == [[1.0, 0.5], [float(2**53), 1.0]]
    with pytest.raises(symcrys.OverflowError, match="an integer beyond 2\\*\\*53 that no float"):
        change.metric(np.asarray(mixed, dtype=object))
    # Integers alone, of which NumPy makes floats as well where their types differ.
    integers = Table([2**53 + 1, 0], [0, 1])
    integers.columns[1] = integers.columns[1].astype(np.uint64)
    with pytest.raises(symcrys.OverflowError, match="pass numpy.asarray of it"):
        CoordinateChange.from_linear(integers)  # type: ignore[arg-type]
    exact = CoordinateChange.from_linear(np.asarray(integers, dtype=object))
    assert exact.linear_part().tolist() == [[2**53 + 1, 0], [0, 1]]


def test_a_large_float_in_an_object_that_is_no_array_is_refused() -> None:
    bound = 2**53
    message = ("in the array that NumPy makes of the test_arrays.Holder, where an integer beyond "
               "2**53 is rounded and not told from a float: pass numpy.asarray of it to take the "
               "numbers as they are, or, where all are integers or fractions, an array of the "
               "type object")
    # A table of integers beside floating-point numbers, as pandas gives it to NumPy.
    table = np.array([[1, 0.5], [bound + 1, 1.0]])
    assert table[1, 0] == bound  # NumPy has rounded it.
    change: Any = CoordinateChange.identity(2)
    for argument, entry in ((Holder(table), "entry 0 of row 1 of g"),
                            ([[1.0, 0.5], Holder(table[1])], "entry 0 of row 1 of g")):
        with pytest.raises(symcrys.OverflowError) as raised:
            change.metric(argument)
        assert str(raised.value) == (
            f"CoordinateChange.metric: {entry} is 9007199254740992.0 {message}")
        assert raised.value.operation == "CoordinateChange.metric"
    for x in (float(bound), -float(bound), 1e300, np.float32(2.0**60)):
        with pytest.raises(symcrys.OverflowError, match="entry 1 of x is .* is rounded and"):
            change.point(Holder(np.array([0.5, x])))
        # An array of NumPy is as its caller made it, and so is a list.
        assert change.point(np.array([0.5, x])).tolist() == [0.5, float(x)]
        assert change.point([0.5, float(x)]).tolist() == [0.5, float(x)]
    # Below the bound, and in integers or an array of objects, nothing is rounded.
    for exact in (np.array([0.5, bound - 1]), np.array([1, bound + 1]),
                  np.array([Fraction(1, 2), bound + 1], dtype=object)):
        assert change.point(Holder(exact)).tolist() == exact.tolist()
    with pytest.raises(symcrys.NotFiniteError):
        change.point(Holder(np.array([0.5, np.inf])))
