"""The native module of the package, built with PyO3."""

from fractions import Fraction
from typing import ClassVar, final, overload

from symcrys._arrays import FloatArray, FloatArrayLike, FractionArray, FractionArrayLike

__all__ = [
    "CALLER_GROUP_ORDER",
    "COMPONENTS_TOLERANCE_BOUND",
    "CRYSTAL_CLASS_ORDER",
    "DIRECTIONS_TOLERANCE_BOUND",
    "EPSILON",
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
    "CoordinateChange",
    "__version__",
    "defect_text",
    "key_compare",
    "read_key",
]

__version__: str

EPSILON: float
CALLER_GROUP_ORDER: int
CRYSTAL_CLASS_ORDER: int
WRITTEN_FRACTION_DENOMINATOR: int
WRITTEN_FRACTION_EPSILON: float
EXACT_GROUP_MATCH: float
FLAT_CELL_RATIO: float
HALF_LEAST_DISTANCE: float
EXACT_GROUP_PASSES: int
EXACT_GROUP_RESIDUAL: float
LARGEST_EXACT_COUNT: int
LINE_POINT_GROUP_ORDER: int
MAGNETIC_POINT_GROUP_ORDER: int
NEAR_COPIES_FACTOR: float
PLANE_POINT_GROUP_ORDER: int
SYMMETRY_ELEMENT_COUNT: int
OPERATIONS_TOLERANCE_BOUND: float
DIRECTIONS_TOLERANCE_BOUND: float
POINTS_TOLERANCE_BOUND: float
METRIC_TENSORS_TOLERANCE_BOUND: float
COMPONENTS_TOLERANCE_BOUND: float

def read_key(family: str, text: object) -> int: ...
def key_compare(family: str, a: int, b: int) -> int: ...
def defect_text(value: object) -> str: ...
@final
class CoordinateChange:
    def __new__(cls, linear: FractionArrayLike, shift: FractionArrayLike) -> CoordinateChange: ...
    @staticmethod
    def from_linear(linear: FractionArrayLike) -> CoordinateChange: ...
    @staticmethod
    def read(
        linear: FloatArrayLike, shift: FloatArrayLike, *, tolerance: float = ...
    ) -> CoordinateChange: ...
    @staticmethod
    def identity(dimension: int) -> CoordinateChange: ...
    def linear_part(self) -> FractionArray: ...
    def inverse_linear_part(self) -> FractionArray: ...
    def origin_shift(self) -> FractionArray: ...
    def inverse(self) -> CoordinateChange: ...
    def then(self, next: CoordinateChange) -> CoordinateChange: ...
    @overload
    def point(self, x: FractionArrayLike) -> FractionArray: ...  # type: ignore[overload-overlap]
    @overload
    def point(self, x: FloatArrayLike) -> FloatArray: ...
    def metric(self, g: FloatArrayLike) -> FloatArray: ...
    def __eq__(self, value: object, /) -> bool: ...
    __hash__: ClassVar[None]  # type: ignore[assignment]
    def __reduce__(
        self,
    ) -> tuple[type[CoordinateChange], tuple[list[list[Fraction]], list[Fraction]]]: ...
