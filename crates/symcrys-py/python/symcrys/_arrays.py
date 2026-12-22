"""The types of the arrays of the package, which the package re-exports for the annotations of a
caller.

A matrix or a vector of a result is a NumPy array that is not writeable: of ``int64`` for
integers (`IntArray`), of ``float64`` for floating point (`FloatArray`) and of ``object`` holding
`fractions.Fraction` for exact rationals (`FractionArray`), with one dimension for a vector and
two for a matrix. An input is an array or nested sequences of the right shape: of `int`
(`IntArrayLike`); of `float`, `int` entries allowed (`FloatArrayLike`); of `int` and `Fraction`
(`FractionArrayLike`). Where a function takes exact or floating-point input, the types of the
entries decide: `int` and `Fraction` are exact, and an input with a `float` is floating point.

Each array type is ``numpy.typing.NDArray`` of its type of entries, written as the array type it
stands for, ``numpy.ndarray`` of any shape, so that it is a type at run time as well. The nested
sequences of an input are one `Sequence` of entries or rows, so that a type checker reads a
literal list of an `int` and a `Fraction` as the input it is (a union of a vector and a matrix
would not tell it which).
"""

# The rule of these types: `crates/MAPPING.md`, rule N.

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
