"""The numeric bounds behind the results and errors of the package.

Numbers in floating point are compared within the tolerance that is passed to a call, or within
`symcrys.EPSILON`, 10⁻⁵, where none is passed. The bounds of this module are fixed. They bound the
tolerances that a call accepts, one bound for each kind of tolerance, say how a decimal is read as a
fraction and which cell is degenerate, limit the size of a group and of a result, and hold for the
exact group that replaces the matrices of a `CartesianGroup`.

Attributes
----------
OPERATIONS_TOLERANCE_BOUND : float
    The bound, √2/6 ≈ 0.236, of a tolerance of Cartesian operations, of an orthogonal matrix, and of
    the matrix of a change of coordinates read from decimals, which measures the difference of an
    entry.
DIRECTIONS_TOLERANCE_BOUND : float
    The bound, 1, of a tolerance of a Cartesian direction, which measures the distance of the unit
    vector from a symmetry axis or a mirror plane, the sine of the angle between them.
POINTS_TOLERANCE_BOUND : float
    The bound, 1/2, of a tolerance of a point in floating point, which measures the difference of a
    coordinate in the basis of the lattice, in units of the cell edge.
METRIC_TENSORS_TOLERANCE_BOUND : float
    The bound, 1, of a tolerance of a cell under operations that must keep it, which measures the
    change of its metric: the largest entry of ``|RᵀR − 1|`` for an operation R in Cartesian
    coordinates.
COMPONENTS_TOLERANCE_BOUND : float
    The bound, 1, of a tolerance of the intrinsic symmetry of a tensor, which measures the
    difference of two components that it makes equal, up to the sign, relative to the largest
    component, and twice the value of one that it forbids.
WRITTEN_FRACTION_EPSILON : float
    How near, 10⁻⁹, a number in floating point lies to a fraction with a denominator of at most
    `WRITTEN_FRACTION_DENOMINATOR` where it is read as this fraction, whatever the tolerance:
    0.333333333 is 1/3, a fraction written to rounding.
WRITTEN_FRACTION_DENOMINATOR : int
    The largest denominator, 1000, of a fraction written to rounding: 0.375 is 3/8.
WRITTEN_TRANSLATION_DENOMINATOR : int
    The denominator, 24, with which the translation part of an operation is read from decimals
    (`SymOp.read`, `SymOp.parse`): each component is a multiple of 1/24.
WRITTEN_TRANSLATION_PLACES : int
    The least number of decimals, 3, with which a number in the translation part of an operation is
    read as the multiple of 1/24 whose rounding it is: 0.333 is 1/3, 0.33 is refused.
FLAT_CELL_RATIO : float
    A cell is degenerate, and refused, where V/(abc), the volume over the product of the edge
    lengths, is at most this, 10⁻⁶; in the plane the area over ab, sin γ.
CALLER_GROUP_ORDER : int
    The largest order, 240, of a group given by its operations, Cartesian or modulo the translations
    of its lattice: that of the icosahedral group with time reversal.
CRYSTAL_CLASS_ORDER : int
    The largest order of a crystal class: ``m-3m`` has 48 operations.
MAGNETIC_POINT_GROUP_ORDER : int
    The largest order of a magnetic point group: the grey group ``m-3m1'`` has 96 operations.
PLANE_POINT_GROUP_ORDER : int
    The largest order of a plane point group: ``6mm`` has 12 operations.
LINE_POINT_GROUP_ORDER : int
    The largest order of a point group of one dimension: ``m`` has 2 operations.
SYMMETRY_ELEMENT_COUNT : int
    The most symmetry elements, one million, of every kind together, that one call lists for a box;
    a box that meets more is refused.
LARGEST_EXACT_COUNT : int
    The largest count that an error gives, 2⁵³ − 1; it stands for a larger one as well.
HALF_LEAST_DISTANCE : float
    The same number as `OPERATIONS_TOLERANCE_BOUND`, √2/6: a matrix lies within a smaller tolerance
    of at most one operation of a group, of those with and of those without time reversal.
EXACT_GROUP_RESIDUAL : float
    How exact the group is that replaces the matrices of a `CartesianGroup`: orthogonal and closed
    under products to this, 10⁻⁹, per entry.
EXACT_GROUP_PASSES : int
    The largest number of passes, 50, of the averaging that leads from the matrices of a
    `CartesianGroup` to the exact group; a group that needs more is refused.
EXACT_GROUP_MATCH : float
    Two matrices computed from the exact group of a `CartesianGroup` stand for the same element
    where they differ by less than this, 1.44·10⁻⁶, per entry; an element of such a group is
    described within it.
NEAR_COPIES_FACTOR : float
    Two elements that Cartesian operations generate are taken for one operation with two errors, and
    the operations refused, where they are closer than this many times, 10 times, the tolerance, at
    most `HALF_LEAST_DISTANCE`.

See Also
--------
symcrys.InvalidToleranceError : A tolerance that does not lie above 0 and below its bound.

Notes
-----
A tolerance is used as it is given, and a difference counts as none where it is below the tolerance.

Guide: <https://manganite.github.io/symcrys/numbers.html#tolerances>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#tolerances>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#bounds>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#fractions-written-to-rounding>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#translations-written-as-decimals>.

Examples
--------
A tolerance is compared with its bound before a long calculation. For a point it lies below half a
cell edge:

>>> from symcrys import tolerances
>>> given = 0.6
>>> given < tolerances.POINTS_TOLERANCE_BOUND
False

The bound of a Cartesian matrix, for which the tolerance measures the difference of an entry:

>>> round(tolerances.OPERATIONS_TOLERANCE_BOUND, 4)
0.2357

No group given by its operations has more elements than the icosahedral group, of order 120, has
with time reversal:

>>> tolerances.CALLER_GROUP_ORDER
240
"""

from __future__ import annotations

from symcrys._native import (
    CALLER_GROUP_ORDER,
    COMPONENTS_TOLERANCE_BOUND,
    CRYSTAL_CLASS_ORDER,
    DIRECTIONS_TOLERANCE_BOUND,
    EXACT_GROUP_MATCH,
    EXACT_GROUP_PASSES,
    EXACT_GROUP_RESIDUAL,
    FLAT_CELL_RATIO,
    HALF_LEAST_DISTANCE,
    LARGEST_EXACT_COUNT,
    LINE_POINT_GROUP_ORDER,
    MAGNETIC_POINT_GROUP_ORDER,
    METRIC_TENSORS_TOLERANCE_BOUND,
    NEAR_COPIES_FACTOR,
    OPERATIONS_TOLERANCE_BOUND,
    PLANE_POINT_GROUP_ORDER,
    POINTS_TOLERANCE_BOUND,
    SYMMETRY_ELEMENT_COUNT,
    WRITTEN_FRACTION_DENOMINATOR,
    WRITTEN_FRACTION_EPSILON,
    WRITTEN_TRANSLATION_DENOMINATOR,
    WRITTEN_TRANSLATION_PLACES,
)

__all__ = [
    "CALLER_GROUP_ORDER",
    "COMPONENTS_TOLERANCE_BOUND",
    "CRYSTAL_CLASS_ORDER",
    "DIRECTIONS_TOLERANCE_BOUND",
    "EXACT_GROUP_MATCH",
    "EXACT_GROUP_PASSES",
    "EXACT_GROUP_RESIDUAL",
    "FLAT_CELL_RATIO",
    "HALF_LEAST_DISTANCE",
    "LARGEST_EXACT_COUNT",
    "LINE_POINT_GROUP_ORDER",
    "MAGNETIC_POINT_GROUP_ORDER",
    "METRIC_TENSORS_TOLERANCE_BOUND",
    "NEAR_COPIES_FACTOR",
    "OPERATIONS_TOLERANCE_BOUND",
    "PLANE_POINT_GROUP_ORDER",
    "POINTS_TOLERANCE_BOUND",
    "SYMMETRY_ELEMENT_COUNT",
    "WRITTEN_FRACTION_DENOMINATOR",
    "WRITTEN_FRACTION_EPSILON",
    "WRITTEN_TRANSLATION_DENOMINATOR",
    "WRITTEN_TRANSLATION_PLACES",
]
