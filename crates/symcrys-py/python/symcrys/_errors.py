"""The exceptions of the package and the defects they carry.

Each variant of the crate's error is a subclass ``<Variant>Error`` of `SymcrysError`, itself a
subclass of `ValueError`; its message is the crate's, and its fields are attributes, the first of
them the function that the caller called. The native
module makes them; a caller catches them and reads their fields. The package re-exports every
class of this module.
"""

from __future__ import annotations

import builtins
from dataclasses import dataclass
from fractions import Fraction
from typing import ClassVar, TypeAlias, final

from symcrys import _native
from symcrys._variants import _nest, _Variant


# The rule of these classes: `crates/MAPPING.md`, rule D.
class _Defect(_Variant):
    """A defect of an error: a variant of the crate's enumeration as a class with its fields. Two
    defects are equal where they are of one variant with equal fields, as in the crate, and
    ``str()`` is the crate's text."""

    __slots__ = ()

    def __str__(self) -> str:
        return _native.defect_text(self)


class GroupDefect(_Defect):
    """Why a list of operations is no group: one class per reason, nested in this one, each
    with the indices of the operations, 0-based positions in the list. ``str()`` is the crate's
    text.

    The crate's ``GroupDefect``: <https://docs.rs/symcrys/latest/symcrys/enum.GroupDefect.html>.

    >>> defect = GroupDefect.Duplicate(0, 2)
    >>> defect
    GroupDefect.Duplicate(first=0, second=2)
    >>> match defect:
    ...     case GroupDefect.Duplicate(first, second):
    ...         print(first, second)
    0 2
    >>> isinstance(GroupDefect.IdentityMissing(), GroupDefect)
    True
    """

    __slots__ = ()

    IdentityMissing: TypeAlias = "_GroupDefectIdentityMissing"
    Duplicate: TypeAlias = "_GroupDefectDuplicate"
    ProductMissing: TypeAlias = "_GroupDefectProductMissing"


@final
@dataclass(frozen=True, eq=False)
class _GroupDefectIdentityMissing(GroupDefect):
    """The identity is not in the list.

    >>> GroupDefect.IdentityMissing() == GroupDefect.IdentityMissing()
    True
    """



@final
@dataclass(frozen=True, eq=False)
class _GroupDefectDuplicate(GroupDefect):
    """The operations `first` and `second` of the list are one operation.

    >>> GroupDefect.Duplicate(0, 2).second
    2
    """

    first: int
    second: int


@final
@dataclass(frozen=True, eq=False)
class _GroupDefectProductMissing(GroupDefect):
    """The product of the operations `left` and `right`, `right` applied first, is not in the
    list.

    >>> GroupDefect.ProductMissing(1, 2).left
    1
    """

    left: int
    right: int


_nest(GroupDefect, _GroupDefectIdentityMissing, "IdentityMissing")
_nest(GroupDefect, _GroupDefectDuplicate, "Duplicate")
_nest(GroupDefect, _GroupDefectProductMissing, "ProductMissing")


class ToleranceDefect(_Defect):
    """Why Cartesian operations do not settle into a group within a tolerance: one class per
    reason, nested in this one. Indices are 0-based, of the elements of the closure or of the
    caller's list. ``str()`` is the crate's text.

    The crate's ``ToleranceDefect``: <https://docs.rs/symcrys/latest/symcrys/enum.ToleranceDefect.html>.

    >>> defect = ToleranceDefect.FarFrom(1, 0.25)
    >>> match defect:
    ...     case ToleranceDefect.FarFrom(index, deviation):
    ...         print(index, deviation)
    1 0.25
    """

    __slots__ = ()

    NearCopies: TypeAlias = "_ToleranceDefectNearCopies"
    Unsettled: TypeAlias = "_ToleranceDefectUnsettled"
    Residual: TypeAlias = "_ToleranceDefectResidual"
    FarFrom: TypeAlias = "_ToleranceDefectFarFrom"


@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectNearCopies(ToleranceDefect):
    """Two elements of the closure, `first` and `second`, are one operation with different
    rounding errors.

    >>> ToleranceDefect.NearCopies(0, 3).first
    0
    """

    first: int
    second: int


@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectUnsettled(ToleranceDefect):
    """The closure does not settle within the passes of the crate.

    >>> ToleranceDefect.Unsettled() == ToleranceDefect.Unsettled()
    True
    """



@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectResidual(ToleranceDefect):
    """The group made exact leaves the residuals `orthogonality` and `closure`, too large for
    the tolerance.

    >>> ToleranceDefect.Residual(1e-3, 2e-3).closure
    0.002
    """

    orthogonality: float
    closure: float


@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectFarFrom(ToleranceDefect):
    """The caller's operation `index` lies `deviation` from its counterpart in the group made
    exact, beyond the tolerance.

    >>> ToleranceDefect.FarFrom(1, 0.25).deviation
    0.25
    """

    index: int
    deviation: float


_nest(ToleranceDefect, _ToleranceDefectNearCopies, "NearCopies")
_nest(ToleranceDefect, _ToleranceDefectUnsettled, "Unsettled")
_nest(ToleranceDefect, _ToleranceDefectResidual, "Residual")
_nest(ToleranceDefect, _ToleranceDefectFarFrom, "FarFrom")


class ConventionalDefect(_Defect):
    """Why the operations of a group are reached from no conventional cell: one class per
    reason, nested in this one. ``str()`` is the crate's text.

    The crate's ``ConventionalDefect``: <https://docs.rs/symcrys/latest/symcrys/enum.ConventionalDefect.html>.

    >>> ConventionalDefect.Translation(2)
    ConventionalDefect.Translation(index=2)
    """

    __slots__ = ()

    Translation: TypeAlias = "_ConventionalDefectTranslation"
    LinearParts: TypeAlias = "_ConventionalDefectLinearParts"


@final
@dataclass(frozen=True, eq=False)
class _ConventionalDefectTranslation(ConventionalDefect):
    """The translation part of the operation `index`, a 0-based position in the list, is reached
    from no conventional cell.

    >>> ConventionalDefect.Translation(2).index
    2
    """

    index: int


@final
@dataclass(frozen=True, eq=False)
class _ConventionalDefectLinearParts(ConventionalDefect):
    """The linear parts of the operations are those of no conventional setting.

    >>> ConventionalDefect.LinearParts() == ConventionalDefect.LinearParts()
    True
    """



_nest(ConventionalDefect, _ConventionalDefectTranslation, "Translation")
_nest(ConventionalDefect, _ConventionalDefectLinearParts, "LinearParts")


class SymcrysError(ValueError):
    """A value that the crate refuses: the base of the exception of each kind of refusal, whose
    fields it holds as attributes, the first of them `operation`, the function as the caller
    called it. Its message is the crate's, and begins with that function; a caller reacts to its
    class, not to its message.

    The crate's error: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html>.

    >>> from symcrys.crystal_classes import CrystalClass
    >>> try:
    ...     CrystalClass("4/mmmm")
    ... except SymcrysError as error:
    ...     print(type(error).__name__, error.operation, error.input)
    ParseError CrystalClass 4/mmmm
    """

    _fields: ClassVar[tuple[str, ...]] = ("operation",)
    operation: str

    def __init__(self, message: str, operation: str) -> None:
        super().__init__(message)
        self.operation = operation

    def __reduce__(self) -> tuple[type[SymcrysError], tuple[object, ...]]:
        return (type(self), (str(self), *(getattr(self, f) for f in self._fields)))


class OverflowError(SymcrysError, builtins.OverflowError):
    """An exact result, or a value on the way to it, that does not fit the integers of the crate
    (magnitude below 2⁶³); also an integer beyond −2⁶³ to 2⁶³ − 1, or a `Fraction` with a part
    of magnitude 2⁶³ or more, or, where floating point is taken, an `int` that no `float` holds
    (``2**53 + 1``), that the package refuses as input. Also a subclass of Python's own
    `OverflowError`; ``from symcrys import *`` does not import it, so that Python's own is not
    hidden.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.Overflow>.

    >>> import symcrys
    >>> try:
    ...     symcrys.CoordinateChange([[2**63]], [0])
    ... except symcrys.OverflowError as error:
    ...     print(error.operation)
    CoordinateChange
    """

    operation: str


class SingularError(SymcrysError):
    """A matrix without inverse where one is needed; a degenerate basis.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.Singular>.

    >>> try:
    ...     CoordinateChange([[1, 2], [2, 4]], [0, 0])
    ... except SingularError as error:
    ...     print(error.operation)
    CoordinateChange
    """

    operation: str


class NotFiniteError(SymcrysError):
    """A number that is not finite (``inf`` or ``nan``) where a finite one is needed.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotFinite>.

    >>> try:
    ...     CoordinateChange.read([[float("nan")]], [0.0])
    ... except NotFiniteError as error:
    ...     print(error.operation)
    CoordinateChange.read
    """

    operation: str


class OutOfRangeError(SymcrysError):
    """A floating-point result beyond the range of floating point: above the largest `float` in
    magnitude, or a non-zero value that would underflow to zero.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.OutOfRange>.

    >>> from fractions import Fraction
    >>> try:
    ...     CoordinateChange([[Fraction(1, 2)]], [0]).point([1.5e308])
    ... except OutOfRangeError as error:
    ...     print(error.operation)
    CoordinateChange.point
    """

    operation: str


class ZeroVectorError(SymcrysError):
    """The zero vector where a direction is needed.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.ZeroVector>.

    >>> issubclass(ZeroVectorError, SymcrysError)
    True
    """

    operation: str


class InvalidInputError(SymcrysError):
    """Input outside the domain of a function, for the reason `reason`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.InvalidInput>.

    >>> issubclass(InvalidInputError, SymcrysError)
    True
    """

    _fields = ("operation", "reason")
    operation: str
    reason: str

    def __init__(self, message: str, operation: str, reason: str) -> None:
        super().__init__(message, operation)
        self.reason = reason


class NotUnimodularError(SymcrysError):
    """A linear part of an operation in the lattice basis whose determinant is not 1 or −1, so
    that the operation maps no lattice onto itself; `determinant` in decimal digits.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotUnimodular>.

    >>> issubclass(NotUnimodularError, SymcrysError)
    True
    """

    _fields = ("operation", "determinant")
    operation: str
    determinant: str

    def __init__(self, message: str, operation: str, determinant: str) -> None:
        super().__init__(message, operation)
        self.determinant = determinant


class NotRationalError(SymcrysError):
    """An entry of a change of basis P that is no fraction with a denominator of at most
    `largest_denominator` within the tolerance, or that is a third or a sixth rounded to two or
    three decimals (0.333) and farther from it than the tolerance.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotRational>.

    >>> try:
    ...     CoordinateChange.read([[0.123456]], [0.0])
    ... except NotRationalError as error:
    ...     print(error.entry, error.largest_denominator)
    0.123456 46
    """

    _fields = ("operation", "entry", "tolerance", "largest_denominator")
    operation: str
    entry: float
    tolerance: float
    largest_denominator: int

    def __init__(
        self,
        message: str,
        operation: str,
        entry: float,
        tolerance: float,
        largest_denominator: int,
    ) -> None:
        super().__init__(message, operation)
        self.entry = entry
        self.tolerance = tolerance
        self.largest_denominator = largest_denominator


class NotIntegerError(SymcrysError):
    """An entry of a rational matrix, at `row` and `column` (0-based), that is not an integer
    where an integer matrix is asked for.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotInteger>.

    >>> issubclass(NotIntegerError, SymcrysError)
    True
    """

    _fields = ("operation", "row", "column", "entry")
    operation: str
    row: int
    column: int
    entry: Fraction

    def __init__(
        self, message: str, operation: str, row: int, column: int, entry: Fraction
    ) -> None:
        super().__init__(message, operation)
        self.row = row
        self.column = column
        self.entry = entry


class NotChangeOfBasisError(SymcrysError):
    """A change of coordinates with a shift of origin applied to a point operation, which a
    change of basis alone changes.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotChangeOfBasis>.

    >>> issubclass(NotChangeOfBasisError, SymcrysError)
    True
    """

    operation: str


class NotWrittenFractionError(SymcrysError):
    """A component `component` (0-based) of the origin shift of a change of coordinates given in
    floating point that is no fraction written to rounding, or that is a third or a sixth rounded
    to two or three decimals (0.333), which may be that fraction or the decimal.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotWrittenFraction>.

    >>> try:
    ...     CoordinateChange.read([[1.0]], [0.123456])
    ... except NotWrittenFractionError as error:
    ...     print(error.component, error.value)
    0 0.123456
    """

    _fields = ("operation", "component", "value")
    operation: str
    component: int
    value: float

    def __init__(self, message: str, operation: str, component: int, value: float) -> None:
        super().__init__(message, operation)
        self.component = component
        self.value = value


class NotWrittenTranslationError(SymcrysError):
    """A component `component` (0-based) of the translation part of an operation given in floating
    point that is no multiple of 1/24, neither exactly nor rounded to three decimals or more.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotWrittenTranslation>.

    >>> try:
    ...     SymOp.read([[1, 0], [0, 1]], [0.5, 0.1])
    ... except NotWrittenTranslationError as error:
    ...     print(error.component, error.value)
    1 0.1
    """

    _fields = ("operation", "component", "value")
    operation: str
    component: int
    value: float

    def __init__(self, message: str, operation: str, component: int, value: float) -> None:
        super().__init__(message, operation)
        self.component = component
        self.value = value


class InvalidToleranceError(SymcrysError):
    """A tolerance that is not finite, not above 0 or not below the bound of its kind; `kind` is
    the crate's text of the kind of tolerance.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.InvalidTolerance>.

    >>> try:
    ...     CoordinateChange.read([[1.0]], [0.0], tolerance=-1.0)
    ... except InvalidToleranceError as error:
    ...     print(error.value, error.kind)
    -1.0 operations
    """

    _fields = ("operation", "value", "kind", "bound")
    operation: str
    value: float
    kind: str
    bound: float

    def __init__(
        self, message: str, operation: str, value: float, kind: str, bound: float
    ) -> None:
        super().__init__(message, operation)
        self.value = value
        self.kind = kind
        self.bound = bound


class DivisionByZeroError(SymcrysError):
    """A fraction with the denominator 0: in a text that is read (`SymOp.parse`,
    `Coordinates.parse`, `CoordinateChange.parse`, `SymbolicIndex`, `SymbolicIndices`), or an
    instance of a subclass of `Fraction` whose denominator reads 0. Python's own `Fraction` raises
    `ZeroDivisionError`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.DivisionByZero>.

    >>> try:
    ...     SymOp.parse("x+1/0,-y", affine=True)
    ... except DivisionByZeroError as error:
    ...     print(error.operation)
    SymOp.parse
    """

    operation: str


class ParseError(SymcrysError):
    """A text `input` that does not have the form `expected`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.Parse>.

    >>> from symcrys.crystal_classes import CrystalClass
    >>> try:
    ...     CrystalClass("4/mmmm")
    ... except ParseError as error:
    ...     print(error.input)
    4/mmmm
    """

    _fields = ("operation", "input", "expected")
    operation: str
    input: str
    expected: str

    def __init__(self, message: str, operation: str, input: str, expected: str) -> None:
        super().__init__(message, operation)
        self.input = input
        self.expected = expected


class NotGroupError(SymcrysError):
    """A list of operations that is not a group, for the reason `group_defect`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotGroup>.

    >>> issubclass(NotGroupError, SymcrysError)
    True
    """

    _fields = ("operation", "group_defect")
    operation: str
    group_defect: GroupDefect

    def __init__(self, message: str, operation: str, group_defect: GroupDefect) -> None:
        super().__init__(message, operation)
        self.group_defect = group_defect


class OrderExceededError(SymcrysError):
    """A group with more elements than the bound `bound` of its kind.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.OrderExceeded>.

    >>> issubclass(OrderExceededError, SymcrysError)
    True
    """

    _fields = ("operation", "bound")
    operation: str
    bound: int

    def __init__(self, message: str, operation: str, bound: int) -> None:
        super().__init__(message, operation)
        self.bound = bound


class MetricNotKeptError(SymcrysError):
    """A basis whose metric the operation `index` (0-based) of a group does not keep within the
    tolerance, by `deviation`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.MetricNotKept>.

    >>> issubclass(MetricNotKeptError, SymcrysError)
    True
    """

    _fields = ("operation", "index", "deviation")
    operation: str
    index: int
    deviation: float

    def __init__(self, message: str, operation: str, index: int, deviation: float) -> None:
        super().__init__(message, operation)
        self.index = index
        self.deviation = deviation


class SymmetryElementsExceededError(SymcrysError):
    """A box that meets more symmetry elements than the bound `bound`: at least `count`, which
    the crate gives up to 2⁵³ − 1.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.SymmetryElementsExceeded>.

    >>> issubclass(SymmetryElementsExceededError, SymcrysError)
    True
    """

    _fields = ("operation", "count", "bound")
    operation: str
    count: int
    bound: int

    def __init__(self, message: str, operation: str, count: int, bound: int) -> None:
        super().__init__(message, operation)
        self.count = count
        self.bound = bound


class AmbiguousError(SymcrysError):
    """A symbol `input` that names more than one group or setting, the `candidates`, where one is
    needed.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.Ambiguous>.

    >>> issubclass(AmbiguousError, SymcrysError)
    True
    """

    _fields = ("operation", "input", "candidates")
    operation: str
    input: str
    candidates: list[str]

    def __init__(self, message: str, operation: str, input: str, candidates: list[str]) -> None:
        super().__init__(message, operation)
        self.input = input
        self.candidates = candidates


class UnknownSettingError(SymcrysError):
    """A setting number `number` that the group does not have; it has `count`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.UnknownSetting>.

    >>> issubclass(UnknownSettingError, SymcrysError)
    True
    """

    _fields = ("operation", "number", "count")
    operation: str
    number: int
    count: int

    def __init__(self, message: str, operation: str, number: int, count: int) -> None:
        super().__init__(message, operation)
        self.number = number
        self.count = count


class NotOrthogonalError(SymcrysError):
    """A Cartesian matrix, the `index`-th (0-based), that is not orthogonal within the
    tolerance, by `deviation`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotOrthogonal>.

    >>> issubclass(NotOrthogonalError, SymcrysError)
    True
    """

    _fields = ("operation", "index", "deviation")
    operation: str
    index: int
    deviation: float

    def __init__(self, message: str, operation: str, index: int, deviation: float) -> None:
        super().__init__(message, operation)
        self.index = index
        self.deviation = deviation


class NotCrystallographicError(SymcrysError):
    """A Cartesian matrix, the `index`-th (0-based), that is no crystallographic point operation
    within the tolerance, by `deviation`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotCrystallographic>.

    >>> issubclass(NotCrystallographicError, SymcrysError)
    True
    """

    _fields = ("operation", "index", "deviation")
    operation: str
    index: int
    deviation: float

    def __init__(self, message: str, operation: str, index: int, deviation: float) -> None:
        super().__init__(message, operation)
        self.index = index
        self.deviation = deviation


class NotCrystallographicOrderError(SymcrysError):
    """A Cartesian operation of a caller, the `index`-th (0-based), or an element that the
    operations generate (`index` ``None``), whose rotation part has an order other than 1 to 6,
    by `deviation`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotCrystallographicOrder>.

    >>> issubclass(NotCrystallographicOrderError, SymcrysError)
    True
    """

    _fields = ("operation", "index", "deviation")
    operation: str
    index: int | None
    deviation: float

    def __init__(self, message: str, operation: str, index: int | None, deviation: float) -> None:
        super().__init__(message, operation)
        self.index = index
        self.deviation = deviation


class NoGroupWithinError(SymcrysError):
    """Cartesian operations that do not settle into a group within the tolerance, for the reason
    `tolerance_defect`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NoGroupWithin>.

    >>> issubclass(NoGroupWithinError, SymcrysError)
    True
    """

    _fields = ("operation", "tolerance_defect")
    operation: str
    tolerance_defect: ToleranceDefect

    def __init__(self, message: str, operation: str, tolerance_defect: ToleranceDefect) -> None:
        super().__init__(message, operation)
        self.tolerance_defect = tolerance_defect


class ToleranceBelowDeviationError(SymcrysError):
    """A tolerance for directions, `tolerance`, below the deviation `operator_deviation` of the
    caller's operations from the group made exact.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.ToleranceBelowDeviation>.

    >>> issubclass(ToleranceBelowDeviationError, SymcrysError)
    True
    """

    _fields = ("operation", "tolerance", "operator_deviation")
    operation: str
    tolerance: float
    operator_deviation: float

    def __init__(
        self, message: str, operation: str, tolerance: float, operator_deviation: float
    ) -> None:
        super().__init__(message, operation)
        self.tolerance = tolerance
        self.operator_deviation = operator_deviation


class NotConventionalError(SymcrysError):
    """Operations of a group that no conventional cell reaches, for the reason
    `conventional_defect`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotConventional>.

    >>> issubclass(NotConventionalError, SymcrysError)
    True
    """

    _fields = ("operation", "conventional_defect")
    operation: str
    conventional_defect: ConventionalDefect

    def __init__(
        self, message: str, operation: str, conventional_defect: ConventionalDefect
    ) -> None:
        super().__init__(message, operation)
        self.conventional_defect = conventional_defect


class NotClosedError(SymcrysError):
    """Operations that a tolerance keeps but that form no group: the product `product` of the
    kept ones `left` and `right` (`right` applied first) distorts the cell beyond the tolerance;
    0-based positions in the list.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotClosed>.

    >>> issubclass(NotClosedError, SymcrysError)
    True
    """

    _fields = ("operation", "left", "right", "product")
    operation: str
    left: int
    right: int
    product: int

    def __init__(self, message: str, operation: str, left: int, right: int, product: int) -> None:
        super().__init__(message, operation)
        self.left = left
        self.right = right
        self.product = product


class FormUnresolvedError(SymcrysError):
    """A tensor form with `pivots` components above the threshold of their remainders, where the
    invariant tensors have `dimension` dimensions.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.FormUnresolved>.

    >>> issubclass(FormUnresolvedError, SymcrysError)
    True
    """

    _fields = ("operation", "dimension", "pivots")
    operation: str
    dimension: int
    pivots: int

    def __init__(self, message: str, operation: str, dimension: int, pivots: int) -> None:
        super().__init__(message, operation)
        self.dimension = dimension
        self.pivots = pivots


class NotIntrinsicallySymmetricError(SymcrysError):
    """A tensor that lacks the intrinsic symmetry of its specification: the components
    `component` and `partner` (flat 0-based indices) differ by `deviation`.

    The crate's variant: <https://docs.rs/symcrys/latest/symcrys/enum.Error.html#variant.NotIntrinsicallySymmetric>.

    >>> issubclass(NotIntrinsicallySymmetricError, SymcrysError)
    True
    """

    _fields = ("operation", "component", "partner", "deviation")
    operation: str
    component: int
    partner: int
    deviation: float

    def __init__(
        self, message: str, operation: str, component: int, partner: int, deviation: float
    ) -> None:
        super().__init__(message, operation)
        self.component = component
        self.partner = partner
        self.deviation = deviation
