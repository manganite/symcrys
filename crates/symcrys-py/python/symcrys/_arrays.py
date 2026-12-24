"""The types of the arrays of the package, for the annotations of a caller.

Attributes
----------
IntArray : type
    A matrix or vector of integers in a result, an array of ``int64`` that is not writeable.
FloatArray : type
    A matrix or vector in floating point in a result, an array of ``float64`` that is not writeable.
FractionArray : type
    A matrix or vector of exact fractions in a result, an array of ``object`` with
    `fractions.Fraction` entries that is not writeable.
IntArrayLike : type
    A matrix or vector of `int` as an input, an array or nested sequences. As for the other
    inputs, a masked array of NumPy is taken where none of its entries is masked, and an array with
    a unit, as of Astropy or pint, where it is the dimensionless one of a ratio.
FloatArrayLike : type
    A matrix or vector of `float` as an input, an array or nested sequences; `int` entries are
    allowed.
FractionArrayLike : type
    A matrix or vector of `int` and `Fraction` as an input, an array or nested sequences. Where a
    function takes exact input or input in floating point, `int` and `Fraction` are exact; `float`,
    also with `int` beside it, is floating point, and `Fraction` beside `float` is refused.
"""

# The rule of these types: `crates/MAPPING.md`, rule N.
#
# Each array type is `numpy.typing.NDArray` of its type of entries, written as the array type it
# stands for, `numpy.ndarray` of any shape, so that it is a type at run time as well. The nested
# sequences of an input are one `Sequence` of entries or rows, so that a type checker reads a
# literal list of an `int` and a `Fraction` as the input it is (a union of a vector and a matrix
# would not tell it which).

from __future__ import annotations

from collections.abc import Sequence
from fractions import Fraction
from typing import Any, TypeAlias

import numpy as np

IntArray: TypeAlias = np.ndarray[tuple[Any, ...], np.dtype[np.int64]]
FloatArray: TypeAlias = np.ndarray[tuple[Any, ...], np.dtype[np.float64]]
FractionArray: TypeAlias = np.ndarray[tuple[Any, ...], np.dtype[np.object_]]
IntArrayLike: TypeAlias = IntArray | Sequence[int | Sequence[int]]
FloatArrayLike: TypeAlias = FloatArray | IntArray | Sequence[float | Sequence[float]]
FractionArrayLike: TypeAlias = (
    IntArray | FractionArray | Sequence[int | Fraction | Sequence[int | Fraction]]
)
