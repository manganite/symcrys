"""The numeric bounds of the crate that a caller meets in a result or an error, read from the crate
when the package is imported: the largest orders of the groups of each family, the bounds of the
fractions written to rounding and of the translations of operations written as decimals, of the
group made exact of a caller's Cartesian operations and of degenerate cells, and the bound of each
kind of tolerance, below which a tolerance of that kind says something. The default of every
tolerance is `symcrys.EPSILON`.

The crate's module ``tolerances``: <https://docs.rs/symcrys/latest/symcrys/tolerances/index.html>.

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
