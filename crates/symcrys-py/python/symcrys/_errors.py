"""The exceptions of the package and the defects they carry.

A value that symcrys refuses raises a subclass of `SymcrysError`, one per kind of refusal, with the
data of the case as attributes. `SymcrysError` is a subclass of `ValueError`. The package exports
every class of this module.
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
    """Why a list of operations is not a group. An index is a position in the list, counted from 0.

    One class per reason, nested in this one, to be told apart with ``match``; ``str()`` writes the
    reason in words. It is the attribute `group_defect` of a `NotGroupError`.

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
    """Two entries, `first` and `second`, are the same operation, for a group with translations up
    to a translation of its lattice.

    >>> GroupDefect.Duplicate(0, 2).second
    2
    """

    first: int
    second: int


@final
@dataclass(frozen=True, eq=False)
class _GroupDefectProductMissing(GroupDefect):
    """The product of two entries, `right` applied first and `left` second, is not in the list.

    >>> GroupDefect.ProductMissing(1, 2).left
    1
    """

    left: int
    right: int


_nest(GroupDefect, _GroupDefectIdentityMissing, "IdentityMissing")
_nest(GroupDefect, _GroupDefectDuplicate, "Duplicate")
_nest(GroupDefect, _GroupDefectProductMissing, "ProductMissing")


class ToleranceDefect(_Defect):
    """Why Cartesian operations form no group within a tolerance: the errors of the matrices are too
    large for it, or the tolerance is so large that distinct operations count as one.

    One class per reason, nested in this one, to be told apart with ``match``; ``str()`` writes the
    reason in words. An element is numbered from 0, in the list given where this is the whole
    group, otherwise in the group that the operations generate. It is the attribute
    `tolerance_defect` of a `NoGroupWithinError`.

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
    """Two elements, `first` and `second`, lie so near each other that they are taken for one
    operation with two errors.

    >>> ToleranceDefect.NearCopies(0, 3).first
    0
    """

    first: int
    second: int


@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectUnsettled(ToleranceDefect):
    """No exact group is found near the operations: the averaging that leads to it does not settle,
    or a product of two operations lies near none of them.

    >>> ToleranceDefect.Unsettled() == ToleranceDefect.Unsettled()
    True
    """



@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectResidual(ToleranceDefect):
    """The group found near the operations is not exact: its matrices are not orthogonal, or not
    closed under products, to 10⁻⁹ per entry (`symcrys.tolerances.EXACT_GROUP_RESIDUAL`).

    `orthogonality` is the largest entry of ``|MᵀM − 1|`` for a matrix M, `closure` the largest
    difference of an entry of a product from that of its element.

    >>> ToleranceDefect.Residual(1e-3, 2e-3).closure
    0.002
    """

    orthogonality: float
    closure: float


@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectFarFrom(ToleranceDefect):
    """An operation given, at the position `index` of the list, counted from 0, lies the tolerance
    or farther from every element of the exact group; `deviation` is the largest difference of an
    entry from the nearest one.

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
    """Why the operations of a group do not fit a conventional cell of its lattice.

    One class per reason, nested in this one, to be told apart with ``match``; ``str()`` writes the
    reason in words. It is the attribute `conventional_defect` of a `NotConventionalError`.

    >>> ConventionalDefect.Translation(2)
    ConventionalDefect.Translation(index=2)
    """

    __slots__ = ()

    Translation: TypeAlias = "_ConventionalDefectTranslation"
    LinearParts: TypeAlias = "_ConventionalDefectLinearParts"


@final
@dataclass(frozen=True, eq=False)
class _ConventionalDefectTranslation(ConventionalDefect):
    """A translation besides the integer ones that is no centring translation of a group with this
    point group; `index` is its place in `AffineGroup.reduced_operations`, counted from 0.

    >>> ConventionalDefect.Translation(2).index
    2
    """

    index: int


@final
@dataclass(frozen=True, eq=False)
class _ConventionalDefectLinearParts(ConventionalDefect):
    """The matrices of the operations: they are those of no conventional setting, as a reflection of
    the plane that exchanges a and b.

    >>> ConventionalDefect.LinearParts() == ConventionalDefect.LinearParts()
    True
    """



_nest(ConventionalDefect, _ConventionalDefectTranslation, "Translation")
_nest(ConventionalDefect, _ConventionalDefectLinearParts, "LinearParts")


class SymcrysError(ValueError):
    """A value that symcrys refuses: the base of the exceptions of each kind of refusal.

    A program reacts to the class and reads its attributes; the message is a sentence for people,
    which says what to pass instead. It begins with the function that was called, which every
    exception holds in `operation`: ``CrystalClass.setting``, or the class for a constructor. A
    value of a wrong type raises a `TypeError` of Python instead, and one of a wrong shape a plain
    `ValueError`.

    Guide: <https://manganite.github.io/symcrys/numbers.html#errors>.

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
    """An exact result, or a value on the way to it, does not fit: an integer, or the numerator or
    denominator of a fraction, of 2⁶³ or more in magnitude.

    Also raised for the input: an `int` below −2⁶³ or above 2⁶³ − 1, a `Fraction` with a numerator
    or denominator of 2⁶³ or more in magnitude, and, where floating point is taken, an `int` that no
    `float` holds exactly, such as ``2**53 + 1``. It is a subclass of Python's own `OverflowError`
    as well; ``from symcrys import *`` does not import it, so that it does not hide Python's.

    >>> import symcrys
    >>> try:
    ...     symcrys.CoordinateChange([[2**63]], [0])
    ... except symcrys.OverflowError as error:
    ...     print(error.operation)
    CoordinateChange
    """

    operation: str


class SingularError(SymcrysError):
    """A matrix has no inverse where one is needed, its determinant being zero, or the basis of a
    cell is degenerate: its edge vectors lie on one line or in one plane, or so nearly that V/(abc)
    is at most 10⁻⁶ (`symcrys.tolerances.FLAT_CELL_RATIO`).

    >>> try:
    ...     CoordinateChange([[1, 2], [2, 4]], [0, 0])
    ... except SingularError as error:
    ...     print(error.operation)
    CoordinateChange
    """

    operation: str


class NotFiniteError(SymcrysError):
    """A number of the input is not finite, ``inf`` or ``nan``.

    >>> try:
    ...     CoordinateChange.read([[float("nan")]], [0.0])
    ... except NotFiniteError as error:
    ...     print(error.operation)
    CoordinateChange.read
    """

    operation: str


class OutOfRangeError(SymcrysError):
    """A result in floating point lies beyond the range of a `float`: above the largest one in
    magnitude, or not zero but so small that it is rounded to zero.

    >>> from fractions import Fraction
    >>> try:
    ...     CoordinateChange([[Fraction(1, 2)]], [0]).point([1.5e308])
    ... except OutOfRangeError as error:
    ...     print(error.operation)
    CoordinateChange.point
    """

    operation: str


class ZeroVectorError(SymcrysError):
    """The zero vector is given where a direction is needed.

    >>> issubclass(ZeroVectorError, SymcrysError)
    True
    """

    operation: str


class InvalidInputError(SymcrysError):
    """The input lies outside what the function takes; `reason` says what is wrong and what to pass.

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
    """The matrix of an operation in the basis of a lattice has a determinant other than 1 and −1,
    so that the operation does not map the lattice onto itself; `determinant` holds it in decimal
    digits.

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
    """An entry of the matrix P of a change of coordinates, given in floating point, cannot be read
    as a fraction: none with a denominator of at most `largest_denominator` lies within the
    tolerance.

    Or it is a third or a sixth rounded to two or three decimals (0.333), which may be that fraction
    or the decimal, and lies farther from the fraction than the tolerance. `entry` is the entry as
    given, `tolerance` the tolerance.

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
    """An entry of a matrix of fractions is not an integer, where a matrix of integers is asked for:
    `entry`, in the row `row` and the column `column`, counted from 0.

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
    """A point operation is transformed by a change of coordinates that moves the origin. A point
    operation acts about the origin, so that only a change of basis applies to it.

    >>> issubclass(NotChangeOfBasisError, SymcrysError)
    True
    """

    operation: str


class NotWrittenFractionError(SymcrysError):
    """A component of the origin shift of a change of coordinates, given in floating point, cannot
    be read as a fraction: it is not within 10⁻⁹ of one with a denominator of at most 1000.

    Or it is a third or a sixth rounded to two or three decimals (0.333), which may be that fraction
    or the decimal. A shift that is no fraction, such as one computed from a structure, is
    subtracted from the points instead. `component` is the index of the component, counted from 0,
    `value` the component as given.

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
    """A component of the translation part of an operation, given in floating point, is no multiple
    of 1/24, neither exactly nor rounded to three decimals or more (0.333 for 1/3).

    Any other translation is given as a `Fraction`. `component` is the index of the component,
    counted from 0, `value` the component as given.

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
    """A tolerance is not finite, not above 0 or not below the bound of its kind.

    `value` is the tolerance as given, `kind` what it compares, ``operations``, ``directions``,
    ``points``, ``metric tensors`` or ``components of tensors``, and `bound` the bound of this kind.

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
    """A fraction has the denominator 0, in a text that is read, such as ``x+1/0,y``.

    Python's own `Fraction` raises `ZeroDivisionError`.

    >>> try:
    ...     SymOp.parse("x+1/0,-y", affine=True)
    ... except DivisionByZeroError as error:
    ...     print(error.operation)
    SymOp.parse
    """

    operation: str


class ParseError(SymcrysError):
    """A text does not have the expected form: `input` is the text, `expected` what it should have
    been.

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
    """A list of operations is not a group, for the reason `group_defect`.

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
    """A group has more elements than are accepted, such as the infinite one that a shear generates,
    or one whose operations count several times because their errors are larger than the tolerance.

    `bound` is the largest order accepted, 240 for a group given by its operations.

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
    """A cell does not fit the group it is given with: an operation of the group changes its lengths
    or angles by more than the tolerance.

    `index` is the first such operation of the group, counted from 0, `deviation` how much it
    changes the cell: the largest entry of ``|RᵀR − 1|`` for the operation R in Cartesian
    coordinates.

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
    """A box meets more symmetry elements than one call lists, one million; ask for a smaller box.

    `count` is the number that the box meets, or 2⁵³ − 1 where there are that many or more, `bound`
    the largest number that one call lists.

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
    """A symbol names more than one group or setting, where one is needed: `input` is the symbol,
    `candidates` what it names; pass one of these.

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
    """The group has no setting of the number given, `number`; its settings are numbered from 1 to
    `count`.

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
    """A Cartesian matrix is not orthogonal within the tolerance.

    `index` is the position of the operation in the list, counted from 0, and 0 for a single matrix,
    `deviation` the largest entry of ``|MᵀM − 1|`` for the matrix M.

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
    """A Cartesian matrix is no crystallographic point operation within three times the tolerance in
    space and twice in the plane: no rotation by 360°/n with n = 1, 2, 3, 4 or 6, nor such a
    rotation combined with an inversion or a reflection.

    An operation of a `CartesianGroup` is examined in the exact group, so that a fivefold rotation
    is refused at every tolerance. `index` is the position of the operation in the list, counted
    from 0, and 0 for a single matrix, `deviation` how far the matrix lies from such an operation:
    its trace from an integer, or the largest difference of an entry.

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
    """A Cartesian operation, or one that the operations generate, is a rotation of an order other
    than 1 to 6, alone or combined with an inversion. A group of Cartesian operations is a
    crystallographic point group, or a group with fivefold axes whose operations all have a rotation
    part of order 1 to 6: C5 and the icosahedral groups are such groups, C5h and D5h are not.

    `index` is the position of the operation in the list, counted from 0, or `None` for one that the
    operations generate, `deviation` how far the trace of the rotation lies from that of the nearest
    rotation of an order from 1 to 6.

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
    """Cartesian operations form no group within the tolerance, for the reason `tolerance_defect`.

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
    """A tolerance for a direction is smaller than the errors of the matrices of the group: these do
    not decide whether the direction lies on a symmetry element. Pass a tolerance of
    `operator_deviation` or more, or the matrices to more digits.

    `tolerance` is the tolerance passed, `operator_deviation` the largest distance by which a matrix
    as given moves a unit vector from where the exact operation moves it.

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
    """The operations of a group are given in a basis that no change of basis tried connects with a
    conventional cell, so that the group is not identified (`AffineGroup.space_group`). Give them in
    the basis of a conventional cell.

    `conventional_defect` says what fits no conventional cell.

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
    """Two operations of a list are symmetries of a lattice within the tolerance, but their product,
    also in the list, is not: with this tolerance the answer is no group.

    `right` is the operation applied first, `left` the one applied second and `product` their
    product, each a position in the list, counted from 0.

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
    """The errors of the matrices of a group leave open which components of a tensor are
    independent. Give the matrices to more digits.

    `dimension` is the number of independent components that the group allows, `pivots` the number
    found with the errors of the matrices, which differs from it.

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
    """The components of a tensor lack the intrinsic symmetry of its specification: two that it
    makes equal, up to the sign, differ by the tolerance or more, or one that it forbids is half the
    tolerance or more.

    `component` and `partner` are their places in the list of components, counted from 0,
    `deviation` their difference, relative to the largest component. A component that the symmetry
    forbids is its own `partner`, and `deviation` twice its value.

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
