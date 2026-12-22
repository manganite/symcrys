"""The numeric bounds behind the results and errors of the package.

Numbers in floating point are compared within the tolerance that is passed to a call, or within
`symcrys.EPSILON`, 10⁻⁵, where none is passed. The bounds of this module are fixed:

- ``<KIND>_TOLERANCE_BOUND``: a tolerance of this kind lies above 0 and below its bound: √2/6 ≈
  0.236 for the entries of the matrices of operations, 1 for the distance of the unit vector along a
  direction from a symmetry element, 1/2 for the coordinates of points, 1 for the metric of a cell
  and 1 for the components of a tensor, relative to the largest.
- `WRITTEN_FRACTION_EPSILON`, 10⁻⁹, and `WRITTEN_FRACTION_DENOMINATOR`, 1000: a number that lies so
  near a fraction with a denominator up to this one is read as the fraction, whatever the tolerance;
  0.333333333 is 1/3.
- `WRITTEN_TRANSLATION_DENOMINATOR`, 24, and `WRITTEN_TRANSLATION_PLACES`, 3: a component of the
  translation part of an operation, read from decimals, is a multiple of 1/24, also rounded to this
  many decimals or more; 0.333 is 1/3, 0.33 is refused.
- `FLAT_CELL_RATIO`, 10⁻⁶: a cell is degenerate, and refused, where V/(abc), the volume over the
  product of the edge lengths, is at most this; in the plane the area over ab, sin γ.
- `CALLER_GROUP_ORDER`, 240: the largest order of a group given by its operations, that of an
  icosahedral group with time reversal. `CRYSTAL_CLASS_ORDER`, `MAGNETIC_POINT_GROUP_ORDER`,
  `PLANE_POINT_GROUP_ORDER` and `LINE_POINT_GROUP_ORDER` are the largest orders of the point groups
  of these families: 48 of ``m-3m``, 96 of ``m-3m1'``, 12 of ``6mm`` and 2 of ``m``.
- `SYMMETRY_ELEMENT_COUNT`, one million: the most symmetry elements that one call lists for a box.
  `LARGEST_EXACT_COUNT`, 2⁵³ − 1, is the largest count that an error gives; it stands for a larger
  one as well.
- `HALF_LEAST_DISTANCE`, √2/6: a matrix lies within a smaller tolerance of at most one operation of
  a group, of those with and of those without time reversal; the bound of a tolerance of operations.
- `EXACT_GROUP_RESIDUAL`, `EXACT_GROUP_PASSES`, `NEAR_COPIES_FACTOR` and `EXACT_GROUP_MATCH` belong
  to the exact group that replaces the matrices of a `CartesianGroup`: it is orthogonal and closed
  under products to 10⁻⁹ per entry; the averaging that leads to it takes at most 50 passes; two
  elements closer than 10 times the tolerance are taken for one operation with two errors; and two
  matrices computed from the exact group stand for one element where they differ by less than the
  last.

The reasons of the bounds are stated in
<https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md>, "Tolerances", "Bounds",
"Fractions written to rounding" and "Translations written as decimals".

>>> from symcrys import tolerances
>>> tolerances.CRYSTAL_CLASS_ORDER
48
>>> tolerances.WRITTEN_FRACTION_DENOMINATOR
1000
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
