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

    See Also
    --------
    NotGroupError : The error that carries the reason.

    Examples
    --------
    The reasons told apart, with the positions that belong to them:

    >>> from symcrys import GroupDefect
    >>> def advice(defect):
    ...     match defect:
    ...         case GroupDefect.IdentityMissing():
    ...             return "add the identity"
    ...         case GroupDefect.Duplicate(first, second):
    ...             return f"drop {second}, the same as {first}"
    ...         case GroupDefect.ProductMissing(left, right):
    ...             return f"add the product of {left} and {right}"
    >>> advice(GroupDefect.Duplicate(0, 2))
    'drop 2, the same as 0'

    The reason in words:

    >>> print(GroupDefect.IdentityMissing())
    the identity is not in the list
    """

    __slots__ = ()

    IdentityMissing: TypeAlias = "_GroupDefectIdentityMissing"
    Duplicate: TypeAlias = "_GroupDefectDuplicate"
    ProductMissing: TypeAlias = "_GroupDefectProductMissing"


@final
@dataclass(frozen=True, eq=False)
class _GroupDefectIdentityMissing(GroupDefect):
    """The identity is not in the list.

    Examples
    --------
    The reason in words:

    >>> from symcrys import GroupDefect
    >>> print(GroupDefect.IdentityMissing())
    the identity is not in the list
    """



@final
@dataclass(frozen=True, eq=False)
class _GroupDefectDuplicate(GroupDefect):
    """Two entries, `first` and `second`, are the same operation, for a group with translations up
    to a translation of its lattice.

    Parameters
    ----------
    first, second : int
        The positions of the two entries in the list, counted from 0.

    Examples
    --------
    The positions are read from the reason:

    >>> from symcrys import GroupDefect
    >>> defect = GroupDefect.Duplicate(0, 2)
    >>> defect.first, defect.second
    (0, 2)
    """

    first: int
    second: int


@final
@dataclass(frozen=True, eq=False)
class _GroupDefectProductMissing(GroupDefect):
    """The product of two entries, `right` applied first and `left` second, is not in the list.

    Parameters
    ----------
    left : int
        The position of the operation applied second, counted from 0.
    right : int
        The position of the operation applied first.

    Examples
    --------
    The product that is missing, of a twofold rotation about z, the entry 1, and a reflection normal
    to x, the entry 2:

    >>> from symcrys import GroupDefect, SymOp
    >>> texts = ["x,y,z", "-x,-y,z", "-x,y,z"]
    >>> operations = [SymOp.parse(t) for t in texts]
    >>> defect = GroupDefect.ProductMissing(1, 2)
    >>> left, right = operations[defect.left], operations[defect.right]
    >>> str(left.compose(right))
    'x,-y,z'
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
    reason in words. It is the attribute `tolerance_defect` of a `NoGroupWithinError`. An element is
    numbered from 0, in the list given where this is the whole group, otherwise in the group that
    the operations generate.

    See Also
    --------
    NoGroupWithinError : The error that carries the reason.

    Examples
    --------
    Two mirror planes through z, measured at 44.5° for 45° to each other. Within 0.02 products of
    the two reflections come near the identity without reaching it:

    >>> from math import cos, radians, sin
    >>> from symcrys import CartesianGroup, CartesianOp
    >>> from symcrys import NoGroupWithinError, ToleranceDefect
    >>> def reflection(angle):
    ...     c, s = cos(radians(2 * angle)), sin(radians(2 * angle))
    ...     return CartesianOp([[c, s, 0], [s, -c, 0], [0, 0, 1]])
    >>> planes = [reflection(0), reflection(44.5)]
    >>> try:
    ...     CartesianGroup(planes, tolerance=0.02)
    ... except NoGroupWithinError as error:
    ...     match error.tolerance_defect:
    ...         case ToleranceDefect.NearCopies():
    ...             print("the errors exceed the tolerance")
    ...         case other:
    ...             print(other)
    the errors exceed the tolerance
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

    Parameters
    ----------
    first, second : int
        The numbers of the two elements, counted from 0.

    Examples
    --------
    A rotation by 89°, a fourfold one with a large error. Its fourth power, a rotation by 356°, lies
    near the identity, the element 0:

    >>> from math import cos, radians, sin
    >>> from symcrys import CartesianGroup, CartesianOp
    >>> from symcrys import NoGroupWithinError
    >>> c, s = cos(radians(89)), sin(radians(89))
    >>> rotation = CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, 1]])
    >>> try:
    ...     CartesianGroup([rotation], tolerance=0.03)
    ... except NoGroupWithinError as error:
    ...     error.tolerance_defect
    ToleranceDefect.NearCopies(first=0, second=4)
    """

    first: int
    second: int


@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectUnsettled(ToleranceDefect):
    """No exact group is found near the operations: the averaging that leads to it does not settle,
    or a product of two operations lies near none of them.

    Examples
    --------
    Two mirror planes at 43°, taken for 45° within a tolerance just below its bound. The matrices
    are too far from those of ``4mm``:

    >>> from math import cos, radians, sin
    >>> from symcrys import CartesianGroup, CartesianOp
    >>> from symcrys import NoGroupWithinError
    >>> def reflection(angle):
    ...     c, s = cos(radians(2 * angle)), sin(radians(2 * angle))
    ...     return CartesianOp([[c, s, 0], [s, -c, 0], [0, 0, 1]])
    >>> planes = [reflection(0), reflection(43)]
    >>> try:
    ...     CartesianGroup(planes, tolerance=0.235)
    ... except NoGroupWithinError as error:
    ...     error.tolerance_defect
    ToleranceDefect.Unsettled()
    """



@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectResidual(ToleranceDefect):
    """The group found near the operations is not exact: its matrices are not orthogonal, or not
    closed under products, to 10⁻⁹ per entry (`symcrys.tolerances.EXACT_GROUP_RESIDUAL`).

    Parameters
    ----------
    orthogonality : float
        The largest entry of ``|MᵀM − 1|`` for a matrix M of the group.
    closure : float
        The largest difference of an entry of a product from that of its element.

    Examples
    --------
    Matrices that are closed under products, but not orthogonal:

    >>> from symcrys import ToleranceDefect
    >>> from symcrys.tolerances import EXACT_GROUP_RESIDUAL
    >>> defect = ToleranceDefect.Residual(2e-4, 1e-15)
    >>> defect.closure < EXACT_GROUP_RESIDUAL
    True
    >>> defect.orthogonality < EXACT_GROUP_RESIDUAL
    False
    """

    orthogonality: float
    closure: float


@final
@dataclass(frozen=True, eq=False)
class _ToleranceDefectFarFrom(ToleranceDefect):
    """An operation given, at the position `index` of the list, counted from 0, lies the tolerance
    or farther from every element of the exact group; `deviation` is the largest difference of an
    entry from the nearest one.

    Parameters
    ----------
    index : int
        The position of the operation in the list, counted from 0.
    deviation : float
        The largest difference of an entry of the operation from the nearest element.

    Examples
    --------
    The operation to look at, and how far it is off:

    >>> from symcrys import ToleranceDefect
    >>> match ToleranceDefect.FarFrom(1, 0.085):
    ...     case ToleranceDefect.FarFrom(index, deviation):
    ...         print(f"operation {index} is off by {deviation}")
    operation 1 is off by 0.085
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

    See Also
    --------
    NotConventionalError : The error that carries the reason.

    Examples
    --------
    A reflection that exchanges a and b, that of the plane group ``cm`` in a primitive cell. No
    translation is in the way, but the matrix:

    >>> from symcrys import AffineGroup, ConventionalDefect
    >>> from symcrys import NotConventionalError, SymOp
    >>> group = AffineGroup([SymOp.parse("y,x", affine=True)])
    >>> try:
    ...     group.space_group()
    ... except NotConventionalError as error:
    ...     match error.conventional_defect:
    ...         case ConventionalDefect.LinearParts():
    ...             print("take the centred cell")
    ...         case ConventionalDefect.Translation(index):
    ...             print(group.reduced_operations()[index])
    take the centred cell
    """

    __slots__ = ()

    Translation: TypeAlias = "_ConventionalDefectTranslation"
    LinearParts: TypeAlias = "_ConventionalDefectLinearParts"


@final
@dataclass(frozen=True, eq=False)
class _ConventionalDefectTranslation(ConventionalDefect):
    """A translation besides the integer ones that is no centring translation of a group with this
    point group; `index` is its place in `AffineGroup.reduced_operations`, counted from 0.

    Parameters
    ----------
    index : int
        The place of the translation in `AffineGroup.reduced_operations`, counted from 0.

    Examples
    --------
    A pattern with a mirror line, described in a cell with three times the period along a. The
    reason leads to the translation, by which the cell can be made smaller:

    >>> from symcrys import AffineGroup, NotConventionalError, SymOp
    >>> texts = ["-x,y", "x+1/3,y"]
    >>> group = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    >>> try:
    ...     group.space_group()
    ... except NotConventionalError as error:
    ...     index = error.conventional_defect.index
    ...     print(group.reduced_operations()[index])
    x+1/3,y
    """

    index: int


@final
@dataclass(frozen=True, eq=False)
class _ConventionalDefectLinearParts(ConventionalDefect):
    """The matrices of the operations: they are those of no conventional setting, as a reflection of
    the plane that exchanges a and b.

    Examples
    --------
    The mirror line of ``cm`` along a + b, in a primitive cell whose axes a and b it exchanges:

    >>> from symcrys import AffineGroup, ConventionalDefect
    >>> from symcrys import NotConventionalError, SymOp
    >>> group = AffineGroup([SymOp.parse("y,x", affine=True)])
    >>> try:
    ...     group.space_group()
    ... except NotConventionalError as error:
    ...     error.conventional_defect == ConventionalDefect.LinearParts()
    True
    """



_nest(ConventionalDefect, _ConventionalDefectTranslation, "Translation")
_nest(ConventionalDefect, _ConventionalDefectLinearParts, "LinearParts")


class SymcrysError(ValueError):
    """A value that symcrys refuses: the base of the exceptions of each kind of refusal.

    A program reacts to the class and reads its attributes; the message is a sentence for people,
    which says what to pass instead. ``except SymcrysError`` catches every kind.

    Attributes
    ----------
    operation : str
        The function that was called, with which the message begins: ``CrystalClass.setting``, or
        the class for a constructor.

    Notes
    -----
    A value of a wrong type raises a `TypeError` of Python instead, and an array of a wrong shape or
    with masked entries a plain `ValueError`. `SymcrysError` is a subclass of `ValueError`, so that
    ``except ValueError`` catches these arrays as well.

    Guide: <https://manganite.github.io/symcrys/numbers.html#errors>.

    Examples
    --------
    Symbols from a list, one of them with a letter too many. The program goes on after it:

    >>> from symcrys import SymcrysError
    >>> from symcrys.crystal_classes import CrystalClass
    >>> for symbol in ["4/mmm", "4/mmmm", "m-3m"]:
    ...     try:
    ...         print(symbol, CrystalClass(symbol).order())
    ...     except SymcrysError as error:
    ...         print("refused by", error.operation)
    4/mmm 16
    refused by CrystalClass
    m-3m 48

    The message for people, and the class for the program:

    >>> try:
    ...     CrystalClass("4/mmmm")
    ... except SymcrysError as error:
    ...     print(error)
    ...     print(type(error).__name__)
    CrystalClass: "4/mmmm" is not the symbol of a crystal class
    ParseError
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
    `float` holds exactly, such as ``2**53 + 1``. A fraction with a large denominator can come from
    a `float` made into a `Fraction`: write the fraction that is meant.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``SymOp``.

    Notes
    -----
    It is a subclass of Python's own `OverflowError` as well; ``from symcrys import *`` does not
    import it, so that it does not hide Python's.

    Examples
    --------
    The `float` 0.0001 is not exactly 1/10000, and the fraction equal to it has the denominator 2⁶⁶.
    A fraction made from the text is the one meant:

    >>> from fractions import Fraction
    >>> import symcrys
    >>> identity = [[1, 0], [0, 1]]
    >>> try:
    ...     symcrys.SymOp(identity, [Fraction(0.0001), 0])
    ... except symcrys.OverflowError as error:
    ...     print("refused by", error.operation)
    refused by SymOp
    >>> str(symcrys.SymOp(identity, [Fraction("0.0001"), 0]))
    'x+1/10000,y'
    """

    operation: str


class SingularError(SymcrysError):
    """A matrix has no inverse where one is needed, its determinant being zero, or the basis of a
    cell is degenerate: its edge vectors lie on one line or in one plane, or so nearly that V/(abc)
    is at most 10⁻⁶ (`symcrys.tolerances.FLAT_CELL_RATIO`).

    The vectors given span no cell: look for one that follows from the others. A cell given by
    angles that are impossible, or that make it flat, raises an `InvalidInputError` instead.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``CoordinateChange.parse``.

    Examples
    --------
    New axes that lie in one plane, since the third, a − c, is the first minus the second:

    >>> from symcrys import CoordinateChange, SingularError
    >>> try:
    ...     CoordinateChange.parse("a+b,b+c,a-c")
    ... except SingularError:
    ...     print("the new axes span no cell")
    the new axes span no cell
    """

    operation: str


class NotFiniteError(SymcrysError):
    """A number of the input is not finite, ``inf`` or ``nan``.

    It can be a missing value of a table, or the result of an earlier division by zero.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``CellParameters.lattice_basis``.

    Examples
    --------
    A cell whose edge c is missing in the data:

    >>> from symcrys import NotFiniteError
    >>> from symcrys.lattices import CellParameters
    >>> cell = CellParameters(4.594, 4.594, float("nan"), 90, 90, 90)
    >>> try:
    ...     cell.lattice_basis()
    ... except NotFiniteError:
    ...     print("the cell is not complete")
    the cell is not complete
    """

    operation: str


class OutOfRangeError(SymcrysError):
    """A result in floating point lies beyond the range of a `float`: above the largest one in
    magnitude, or not zero but so small that it is rounded to zero.

    The largest `float` is about 1.8·10³⁰⁸. No quantity of a crystal comes near it in a usual unit,
    so that most likely the input is wrong.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``LatticeBasis.metric``.

    Examples
    --------
    A misprinted exponent in the edge of a cubic cell. The length fits a `float`, its square in the
    metric tensor does not:

    >>> from symcrys import OutOfRangeError
    >>> from symcrys.lattices import CellParameters
    >>> a = 5.431e200
    >>> basis = CellParameters(a, a, a, 90, 90, 90).lattice_basis()
    >>> try:
    ...     basis.metric()
    ... except OutOfRangeError as error:
    ...     print("refused by", error.operation)
    refused by LatticeBasis.metric
    """

    operation: str


class ZeroVectorError(SymcrysError):
    """The zero vector is given where a direction is needed.

    It has no direction, and (000) is no face; pass over it, or look for the mistake that gave it.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``Setting.orbit``.

    Examples
    --------
    A list of faces that begins with 0,0,0. The other two have 6 and 8 equivalent faces in the class
    of the cube:

    >>> from symcrys import Hkl, ZeroVectorError
    >>> from symcrys.crystal_classes import CrystalClass
    >>> setting = CrystalClass("m-3m").standard_setting()
    >>> for face in [Hkl(0, 0, 0), Hkl(1, 0, 0), Hkl(1, 1, 1)]:
    ...     try:
    ...         print(face, len(setting.orbit(face)))
    ...     except ZeroVectorError:
    ...         print(face, "is no face")
    (000) is no face
    (100) 6
    (111) 8
    """

    operation: str


class InvalidInputError(SymcrysError):
    """The input lies outside what the function takes; `reason` says what is wrong and what to pass.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``Hkil``.
    reason : str
        What is wrong with the input and what to pass instead, a sentence for people.

    Examples
    --------
    A face of a hexagonal crystal by its four indices, the third with the wrong sign: h + k + i must
    be 0:

    >>> from symcrys import Hkil, InvalidInputError
    >>> try:
    ...     Hkil(1, 0, 1, 0)
    ... except InvalidInputError as error:
    ...     print(error.reason)
    the third index i is not −(h + k): pass i = −(h + k)
    >>> str(Hkil(1, 0, -1, 0))
    '(10-10)'

    A choice of axes that the group does not have:

    >>> from symcrys.crystal_classes import CrystalClass
    >>> from symcrys.lattices import UniqueAxis
    >>> try:
    ...     CrystalClass("m-3m").setting_with(unique_axis=UniqueAxis.C)
    ... except InvalidInputError as error:
    ...     print(error.reason.partition(":")[0])
    the choice of a unique axis exists for the monoclinic groups only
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

    A matrix that leads to a larger or a smaller cell is no operation but a change of coordinates, a
    `CoordinateChange`.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``SymOp.parse``.
    determinant : str
        The determinant, a text, since it can be larger than an integer that symcrys holds.

    See Also
    --------
    CoordinateChange : A change of the axes and the origin, of any determinant but 0.

    Examples
    --------
    The axes a − b and a + b of a centred cell of the plane, twice as large as the primitive one,
    taken for an operation:

    >>> from symcrys import CoordinateChange, NotUnimodularError, SymOp
    >>> matrix = [[1, 1], [-1, 1]]
    >>> try:
    ...     SymOp(matrix)
    ... except NotUnimodularError as error:
    ...     print("determinant", error.determinant)
    determinant 2
    >>> str(CoordinateChange(matrix, [0, 0]))
    'a-b,a+b;0,0'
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
    or the decimal, and lies farther from the fraction than the tolerance. P describes new axes by
    the old ones and has fractions as entries; a rotation of a Cartesian frame has none in general
    and belongs to an `OrthogonalMatrix`.

    Attributes
    ----------
    operation : str
        The function that was called, ``CoordinateChange.read``.
    entry : float
        The entry as given.
    tolerance : float
        The tolerance, 10⁻⁵ where none was given.
    largest_denominator : int
        The largest denominator with which a fraction is looked for at this tolerance.

    See Also
    --------
    CoordinateChange.read : The rule by which an entry is read.

    Examples
    --------
    A third written to three decimals, which needs a tolerance above its rounding:

    >>> from symcrys import CoordinateChange, NotRationalError
    >>> matrix = [[0.333, 0], [0, 1]]
    >>> try:
    ...     CoordinateChange.read(matrix, [0, 0])
    ... except NotRationalError as error:
    ...     print(error.entry, "is no fraction within", error.tolerance)
    0.333 is no fraction within 1e-05
    >>> change = CoordinateChange.read(matrix, [0, 0], tolerance=1e-3)
    >>> str(change)
    '1/3a,b;0,0'

    A rotation by 30°, whose cosine is no fraction:

    >>> matrix = [[0.8660254, -0.5], [0.5, 0.8660254]]
    >>> try:
    ...     CoordinateChange.read(matrix, [0, 0])
    ... except NotRationalError as error:
    ...     print(error.entry, error.largest_denominator)
    0.8660254 46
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

    It is one of the kinds of errors of symcrys, but no function of the package raises it: a
    function that takes a matrix of integers refuses a fraction by its type, with a `TypeError`.

    Attributes
    ----------
    operation : str
        The function that was called.
    row : int
        The row of the entry, counted from 0.
    column : int
        The column of the entry, counted from 0.
    entry : Fraction
        The entry.

    Examples
    --------
    A matrix with halves, given as the matrix of an operation, is refused by its type:

    >>> from fractions import Fraction
    >>> from symcrys import SymOp
    >>> half = Fraction(1, 2)
    >>> try:
    ...     SymOp([[half, half], [-half, half]])
    ... except TypeError:
    ...     print("an operation has integers in its matrix")
    an operation has integers in its matrix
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

    Pass the change of the axes alone, or, where the origin matters, an operation with a translation
    part.

    Attributes
    ----------
    operation : str
        The function that was called, ``SymOp.transformed``.

    See Also
    --------
    SymOp.transformed : An operation in other coordinates.

    Examples
    --------
    A twofold rotation about c and an origin moved by 1/4 along a. As a point operation it cannot be
    transformed; with a translation part it can, and its axis passes through −1/4,0:

    >>> from symcrys import CoordinateChange
    >>> from symcrys import NotChangeOfBasisError, SymOp
    >>> change = CoordinateChange.parse("a,b,c;1/4,0,0")
    >>> try:
    ...     SymOp.parse("-x,-y,z").transformed(change)
    ... except NotChangeOfBasisError:
    ...     print("the change moves the origin")
    the change moves the origin
    >>> twofold = SymOp.parse("-x,-y,z", affine=True)
    >>> str(twofold.transformed(change))
    '-x-1/2,-y,z'
    """

    operation: str


class NotWrittenFractionError(SymcrysError):
    """A component of the origin shift of a change of coordinates, given in floating point, cannot
    be read as a fraction: it is not within 10⁻⁹ of one with a denominator of at most 1000.

    Or it is a third or a sixth rounded to two or three decimals (0.333), which may be that fraction
    or the decimal. A shift that is no fraction, such as one computed from a structure, is
    subtracted from the points instead.

    Attributes
    ----------
    operation : str
        The function that was called, ``CoordinateChange.read``.
    component : int
        The index of the component, counted from 0.
    value : float
        The component as given.

    See Also
    --------
    CoordinateChange.read : The rule by which a component is read.

    Examples
    --------
    An origin moved onto an atom at 0.4697 along a. The shift is subtracted from the points before
    the axes are changed:

    >>> from symcrys import CoordinateChange, NotWrittenFractionError
    >>> atom = [0.4697, 0, 0]
    >>> exchange = [[0, 1, 0], [1, 0, 0], [0, 0, -1]]
    >>> try:
    ...     CoordinateChange.read(exchange, atom)
    ... except NotWrittenFractionError as error:
    ...     print("component", error.component, "is", error.value)
    component 0 is 0.4697
    >>> change = CoordinateChange.read(exchange, [0, 0, 0])
    >>> point = [0.4697, 0.25, 0.5]
    >>> change.point([x - s for x, s in zip(point, atom)])
    array([ 0.25,  0.  , -0.5 ])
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

    Any other translation is given as a `Fraction`.

    Attributes
    ----------
    operation : str
        The function that was called, ``SymOp.read``.
    component : int
        The index of the component, counted from 0.
    value : float
        The component as given.

    See Also
    --------
    SymOp.read : The rule by which a component is read.

    Examples
    --------
    The threefold screw rotation of quartz with its translation 1/3 written to two decimals, too few
    to be read. As a fraction it is taken:

    >>> from fractions import Fraction
    >>> from symcrys import NotWrittenTranslationError, SymOp
    >>> threefold = [[0, -1, 0], [1, -1, 0], [0, 0, 1]]
    >>> try:
    ...     SymOp.read(threefold, [0, 0, 0.33])
    ... except NotWrittenTranslationError as error:
    ...     print("component", error.component, "is", error.value)
    component 2 is 0.33
    >>> str(SymOp(threefold, [0, 0, Fraction(1, 3)]))
    '-y,x-y,z+1/3'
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

    A tolerance of 0 does not ask for an exact comparison: for that a point is given in fractions,
    which are compared exactly.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``Setting.wyckoff_position``.
    value : float
        The tolerance as given.
    kind : str
        What it compares: ``operations``, ``directions``, ``points``, ``metric tensors`` or
        ``components of tensors``.
    bound : float
        The bound of this kind, below which a tolerance lies.

    See Also
    --------
    symcrys.tolerances : The bounds, and what each kind of tolerance measures.

    Examples
    --------
    A tolerance of 0 for the point 1/4,1/4 of the plane group ``p4mm``, meant as an exact
    comparison. In fractions the point is found exactly:

    >>> from fractions import Fraction
    >>> from symcrys import InvalidToleranceError
    >>> from symcrys.plane_groups import PlaneGroup
    >>> setting = PlaneGroup("p4mm").standard_setting()
    >>> try:
    ...     setting.wyckoff_position([0.25, 0.25], tolerance=0)
    ... except InvalidToleranceError as error:
    ...     print(f"for {error.kind} above 0 and below {error.bound}")
    for points above 0 and below 0.5
    >>> quarter = Fraction(1, 4)
    >>> setting.wyckoff_position([quarter, quarter]).letter()
    'f'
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

    Attributes
    ----------
    operation : str
        The function that was called, such as ``SymOp.parse``.

    Notes
    -----
    Python's own `Fraction` raises `ZeroDivisionError`.

    Examples
    --------
    A misprint in the translation of a screw rotation:

    >>> from symcrys import DivisionByZeroError, SymOp
    >>> try:
    ...     SymOp.parse("-x,y+1/0,-z", affine=True)
    ... except DivisionByZeroError as error:
    ...     print("refused by", error.operation)
    refused by SymOp.parse
    """

    operation: str


class ParseError(SymcrysError):
    """A text does not have the expected form: `input` is the text, `expected` what it should have
    been.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``CrystalClass``.
    input : str
        The text as given.
    expected : str
        What the text should have been, in words.

    Examples
    --------
    The symbol of a space group, given where that of a crystal class is asked for:

    >>> from symcrys import ParseError
    >>> from symcrys.crystal_classes import CrystalClass
    >>> try:
    ...     CrystalClass("P4/mmm")
    ... except ParseError as error:
    ...     print(f"{error.input} is not {error.expected}")
    P4/mmm is not the symbol of a crystal class
    >>> CrystalClass("4/mmm")
    <CrystalClass.FourOverMmm: '4/mmm'>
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

    It is one of the kinds of errors of symcrys, but no function of the package raises it: a list of
    operations that is not a whole group is completed, not refused (`AffineGroup`,
    `CartesianGroup`).

    Attributes
    ----------
    operation : str
        The function that was called.
    group_defect : GroupDefect
        The reason: a missing identity, an operation listed twice or a missing product.

    See Also
    --------
    AffineGroup.is_complete : Whether a list with translations was the whole group.

    Examples
    --------
    A twofold rotation alone, without the identity, is no group. It is completed, and the group
    tells that the list was not whole:

    >>> from symcrys import AffineGroup, SymOp
    >>> group = AffineGroup([SymOp.parse("-x,-y", affine=True)])
    >>> group.is_complete()
    False
    >>> print(*group.reduced_operations())
    x,y -x,-y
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

    Look for a misprinted operation in the list; give a space group in the basis of its conventional
    cell, not of a supercell; for Cartesian matrices, a larger tolerance can help
    (`NoGroupWithinError`).

    Attributes
    ----------
    operation : str
        The function that was called, such as ``AffineGroup``.
    bound : int
        The largest order accepted, 240 for a group given by its operations.

    See Also
    --------
    symcrys.tolerances : `CALLER_GROUP_ORDER`, the bound, with its reason.

    Examples
    --------
    A reflection of the hexagonal lattice, ``x-y,-y``, with a sign lost. What is left is a shear,
    whose powers never come back to the identity:

    >>> from symcrys import AffineGroup, OrderExceededError, SymOp
    >>> try:
    ...     AffineGroup([SymOp.parse("x-y,y", affine=True)])
    ... except OrderExceededError as error:
    ...     print("more than", error.bound, "operations")
    more than 240 operations
    >>> group = AffineGroup([SymOp.parse("x-y,-y", affine=True)])
    >>> len(group.reduced_operations())
    2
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

    The cell is that of another group or setting, or it is measured, and meets the restrictions of
    the group within its errors only. Then the tolerance follows from the largest of its errors, the
    relative difference of two edges that the group makes equal or the deviation, in radians, of an
    angle that it fixes. In the plane four times that error is enough, 0.007 for a tenth of a
    degree; in space six times, on hexagonal axes for a rhombohedral lattice and with a monoclinic
    angle of at most 135°.

    Attributes
    ----------
    operation : str
        The function that was called, ``Setting.wyckoff_distances``.
    index : int
        The first such operation of the group, counted from 0.
    deviation : float
        How much it changes the cell: the largest entry of ``|RᵀR − 1|`` for the operation R in
        Cartesian coordinates.

    See Also
    --------
    Setting.cell_restrictions : What the group fixes of its cell.

    Examples
    --------
    A square cell whose edges are measured as 4.000 and 4.002 Å. The deviation is twice their
    relative difference, and a tolerance above it takes the cell:

    >>> from symcrys import MetricNotKeptError
    >>> from symcrys.lattices import PlaneCellParameters
    >>> from symcrys.plane_groups import PlaneGroup
    >>> setting = PlaneGroup("p4gm").standard_setting()
    >>> basis = PlaneCellParameters(4.0, 4.002, 90).lattice_basis()
    >>> x = [0.1, 0.3]
    >>> try:
    ...     setting.wyckoff_distances(x, lattice_basis=basis)
    ... except MetricNotKeptError as error:
    ...     operation = setting.operations()[error.index]
    ...     print(operation, round(error.deviation, 5))
    -y,x 0.001
    >>> found = setting.wyckoff_distances(
    ...     x, lattice_basis=basis, tolerance=2e-3
    ... )
    >>> [d.position.letter() for d in found]
    ['d', 'c', 'b', 'a']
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

    Attributes
    ----------
    operation : str
        The function that was called, ``Setting.symmetry_elements_in``.
    count : int
        The number that the box meets, or 2⁵³ − 1 where there are that many or more.
    bound : int
        The largest number that one call lists, 10⁶.

    See Also
    --------
    Setting.symmetry_elements : The elements of one cell, by which those of the pattern repeat.

    Examples
    --------
    A box of a thousand cells along each edge, where a few cells were meant:

    >>> from symcrys import SymmetryElementsExceededError
    >>> from symcrys.plane_groups import PlaneGroup
    >>> setting = PlaneGroup("p4mm").standard_setting()
    >>> try:
    ...     setting.symmetry_elements_in([0, 0], [1000, 1000])
    ... except SymmetryElementsExceededError as error:
    ...     print(error.count, "elements, at most", error.bound)
    4016005 elements, at most 1000000
    >>> len(setting.symmetry_elements_in([0, 0], [2, 2]))
    53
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

    It is one of the kinds of errors of symcrys, but no function of the package raises it: each
    symbol names one group of its family, and one that several settings share is read as the
    standard setting.

    Attributes
    ----------
    operation : str
        The function that was called.
    input : str
        The symbol as given.
    candidates : list of str
        The groups or settings that it names.

    See Also
    --------
    Setting : The texts that tell one setting from another.

    Examples
    --------
    The symbol ``2`` is that of three settings, with unique axis b, c or a. It is read as the
    standard one, and the axis is added for another:

    >>> from symcrys import Setting
    >>> from symcrys.crystal_classes import CrystalClass
    >>> Setting(CrystalClass, "2").unique_axis()
    <UniqueAxis.B: 'b'>
    >>> Setting(CrystalClass, "2, unique axis c").unique_axis()
    <UniqueAxis.C: 'c'>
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

    Attributes
    ----------
    operation : str
        The function that was called, such as ``CrystalClass.setting``.
    number : int
        The number as given.
    count : int
        The number of settings of the group.

    See Also
    --------
    symcrys.crystal_classes.CrystalClass.settings : All settings of a group.
    symcrys.crystal_classes.CrystalClass.setting_with : The setting on given axes.

    Examples
    --------
    The number 0, for a count that begins at 0. The first setting has the number 1 and is the
    standard one:

    >>> from symcrys import UnknownSettingError
    >>> from symcrys.crystal_classes import CrystalClass
    >>> monoclinic = CrystalClass("2/m")
    >>> try:
    ...     monoclinic.setting(0)
    ... except UnknownSettingError as error:
    ...     print(f"no {error.number}, but 1 to {error.count}")
    no 0, but 1 to 3
    >>> monoclinic.setting(1).unique_axis()
    <UniqueAxis.B: 'b'>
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

    There are three cases:

    - A matrix in the basis of a lattice belongs to a `SymOp`.
    - For matrices written to few digits the tolerance lies well above `deviation`, since the errors
      add up in the products of the operations: ten units of the last decimal leave room for them.
    - For the operations of a distorted crystal it lies above the largest deviation of all matrices
      given; `deviation` is that of the first one refused.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``CartesianGroup``.
    index : int
        The position of the operation in the list, counted from 0, and 0 for a single matrix.
    deviation : float
        The largest entry of ``|MᵀM − 1|`` for the matrix M.

    See Also
    --------
    Setting.cartesian_operations : The operations of a setting as Cartesian matrices.

    Examples
    --------
    A threefold rotation in the basis of a hexagonal lattice, passed as a Cartesian matrix. The
    deviation of 1 is far above any rounding:

    >>> from symcrys import CartesianGroup, CartesianOp
    >>> from symcrys import NotOrthogonalError
    >>> hexagonal = CartesianOp([[0, -1, 0], [1, -1, 0], [0, 0, 1]])
    >>> try:
    ...     CartesianGroup([hexagonal])
    ... except NotOrthogonalError as error:
    ...     print(error.deviation)
    1.0

    The same rotation in a Cartesian frame, written to three decimals. Its deviation is that of the
    rounding, and a tolerance of ten units of the last decimal takes the matrix:

    >>> rounded = CartesianOp([[-0.5, -0.866, 0],
    ...                        [0.866, -0.5, 0],
    ...                        [0, 0, 1]])
    >>> try:
    ...     CartesianGroup([rounded])
    ... except NotOrthogonalError as error:
    ...     print(round(error.deviation, 6))
    4.4e-05
    >>> group = CartesianGroup([rounded], tolerance=1e-2)
    >>> str(group.point_group().key())
    '3'

    The operations of a cube distorted along [111], its angles 89.5° in place of 90°. The largest
    deviation of all matrices gives the tolerance:

    >>> import numpy as np
    >>> from symcrys.crystal_classes import CrystalClass
    >>> from symcrys.lattices import CellParameters
    >>> cell = CellParameters(1, 1, 1, 89.5, 89.5, 89.5)
    >>> basis = cell.lattice_basis().basis()
    >>> inverse = np.linalg.inv(basis)
    >>> cube = CrystalClass("m-3m").standard_setting().operations()
    >>> matrices = [basis @ w.linear_part() @ inverse for w in cube]
    >>> largest = max(abs(m.T @ m - np.eye(3)).max() for m in matrices)
    >>> round(float(largest), 4)
    0.0175
    >>> operations = [CartesianOp(m) for m in matrices]
    >>> group = CartesianGroup(operations, tolerance=1.01 * largest)
    >>> str(group.point_group().key())
    'm-3m'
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
    is refused at every tolerance.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``CartesianOp.describe``.
    index : int
        The position of the operation in the list, counted from 0, and 0 for a single matrix.
    deviation : float
        How far the matrix lies from such an operation: its trace from an integer, or the largest
        difference of an entry.

    Examples
    --------
    A fivefold rotation, as an icosahedral cluster has it, but no crystal:

    >>> from math import cos, pi, sin
    >>> from symcrys import CartesianOp, NotCrystallographicError
    >>> c, s = cos(2 * pi / 5), sin(2 * pi / 5)
    >>> fivefold = CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, 1]])
    >>> try:
    ...     fivefold.describe()
    ... except NotCrystallographicError as error:
    ...     print("off by", round(error.deviation, 3))
    off by 0.382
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

    The point group is that of a molecule that no crystal class describes, or the matrices have
    errors above the tolerance.

    Attributes
    ----------
    operation : str
        The function that was called, ``CartesianGroup``.
    index : int or None
        The position of the operation in the list, counted from 0, or `None` for one that the
        operations generate.
    deviation : float
        How far the trace of the rotation lies from that of the nearest rotation of an order from 1
        to 6.

    Examples
    --------
    The ring of eight atoms of the molecule S₈ has an eightfold rotation combined with a reflection:

    >>> from math import cos, pi, sin
    >>> from symcrys import CartesianGroup, CartesianOp
    >>> from symcrys import NotCrystallographicOrderError
    >>> c, s = cos(pi / 4), sin(pi / 4)
    >>> ring = CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, -1]])
    >>> try:
    ...     CartesianGroup([ring])
    ... except NotCrystallographicOrderError as error:
    ...     print("no crystal has the operation", error.index)
    no crystal has the operation 0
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

    The errors of the matrices add up in the products by which the group is checked. For an n-fold
    rotation whose angle is wrong by ε, in radians, the tolerance lies above n·ε, since its n-th
    power counts as the identity. A tolerance near its bound can fail as well, where distinct
    operations count as one.

    Attributes
    ----------
    operation : str
        The function that was called, ``CartesianGroup``.
    tolerance_defect : ToleranceDefect
        The reason, such as two operations that are nearly the same.

    See Also
    --------
    CartesianGroup.max_deviation : How far the matrices given lie from the exact group.

    Examples
    --------
    A rotation measured as 89°, for a fourfold one. The error is 1° or 0.0175, and four times this
    is 0.0698: a tolerance of 0.03 is too low, one of 0.075 takes the rotation:

    >>> from math import cos, radians, sin
    >>> from symcrys import CartesianGroup, CartesianOp
    >>> from symcrys import NoGroupWithinError
    >>> c, s = cos(radians(89)), sin(radians(89))
    >>> rotation = CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, 1]])
    >>> for tolerance in [0.03, 0.075]:
    ...     try:
    ...         group = CartesianGroup([rotation], tolerance=tolerance)
    ...     except NoGroupWithinError as error:
    ...         defect = error.tolerance_defect
    ...         print(tolerance, type(defect).__name__)
    ...     else:
    ...         print(tolerance, group.point_group().key())
    0.03 NearCopies
    0.075 4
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

    It is raised as well where no tolerance is given and the default, 10⁻⁵, is too small.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``CartesianGroup.site_symmetry``.
    tolerance : float
        The tolerance passed, or the default.
    operator_deviation : float
        The largest distance by which a matrix as given moves a unit vector from where the exact
        operation moves it.

    See Also
    --------
    CartesianGroup.operator_deviation : The same number, asked of the group.

    Examples
    --------
    A threefold rotation written to three decimals. The group is made within 10⁻², and a direction
    is asked for within the default, then within a tolerance that the matrix allows:

    >>> from symcrys import CartesianGroup, CartesianOp
    >>> from symcrys import ToleranceBelowDeviationError
    >>> threefold = CartesianOp([[-0.5, -0.866, 0],
    ...                          [0.866, -0.5, 0],
    ...                          [0, 0, 1]])
    >>> group = CartesianGroup([threefold], tolerance=1e-2)
    >>> try:
    ...     group.site_symmetry([0, 0, 1])
    ... except ToleranceBelowDeviationError as error:
    ...     print(error.tolerance, round(error.operator_deviation, 7))
    1e-05 2.54e-05
    >>> site = group.site_symmetry([0, 0, 1], tolerance=1e-3)
    >>> site.multiplicity
    1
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

    Attributes
    ----------
    operation : str
        The function that was called, ``AffineGroup.space_group``.
    conventional_defect : ConventionalDefect
        What fits no conventional cell: a translation, or the matrices.

    See Also
    --------
    AffineGroup.space_group : Which bases are tried.
    AffineGroup.point_group : The point group, which is found in every basis.

    Examples
    --------
    A pattern whose mirror line exchanges the axes a and b of the cell. The plane group is not
    found, the point group is; in the centred cell, with the centring translation in the list, both
    are:

    >>> from symcrys import AffineGroup, NotConventionalError, SymOp
    >>> primitive = AffineGroup([SymOp.parse("y,x", affine=True)])
    >>> try:
    ...     primitive.space_group()
    ... except NotConventionalError:
    ...     print("point group", primitive.point_group().key())
    point group m
    >>> texts = ["-x,y", "x+1/2,y+1/2"]
    >>> centred = AffineGroup([SymOp.parse(t, affine=True) for t in texts])
    >>> str(centred.space_group().key())
    'cm'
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

    The distortion of the lattice is about as large as the tolerance. Pass a smaller one, for the
    symmetry of the distorted lattice, or a larger one, for that of the ideal one.

    Attributes
    ----------
    operation : str
        The function that was called, ``LatticeBasis.operations_in_bravais_group``.
    left : int
        The position in the list of the operation applied second, counted from 0.
    right : int
        The position of the operation applied first.
    product : int
        The position of their product.
    deviation : float
        How much the product distorts the cell, the largest entry of ``|RᵀR − 1|`` for the operation
        R in Cartesian coordinates. A tolerance above it keeps the product as well, though another
        can then be missing. A tolerance is below 1: at a deviation of 1 or more none keeps it.

    Examples
    --------
    An orthorhombic cell that is nearly cubic, with edges of 4.00, 4.01 and 4.02 Å. The relative
    differences are 0.0025 and 0.005, and the tolerance 0.007 lies between twice the one and twice
    the other. A smaller tolerance finds the 8 operations of the orthorhombic lattice, a larger one
    the 48 of the cubic one:

    >>> from symcrys import NotClosedError
    >>> from symcrys.crystal_classes import CrystalClass
    >>> from symcrys.lattices import CellParameters
    >>> cell = CellParameters(4.00, 4.01, 4.02, 90, 90, 90)
    >>> basis = cell.lattice_basis()
    >>> cube = CrystalClass("m-3m").standard_setting().operations()
    >>> for tolerance in [0.001, 0.007, 0.02]:
    ...     try:
    ...         kept = basis.operations_in_bravais_group(
    ...             cube, tolerance=tolerance
    ...         )
    ...     except NotClosedError as error:
    ...         missing = cube[error.product]
    ...         print(tolerance, f"{missing}: {error.deviation:.4f}")
    ...     else:
    ...         print(tolerance, len(kept))
    0.001 8
    0.007 z,x,y: 0.0099
    0.02 48
    """

    _fields = ("operation", "left", "right", "product", "deviation")
    operation: str
    left: int
    right: int
    product: int
    deviation: float

    def __init__(
        self,
        message: str,
        operation: str,
        left: int,
        right: int,
        product: int,
        deviation: float,
    ) -> None:
        super().__init__(message, operation)
        self.left = left
        self.right = right
        self.product = product
        self.deviation = deviation


class FormUnresolvedError(SymcrysError):
    """The errors of the matrices of a group leave open which components of a tensor are
    independent. Give the matrices to more digits.

    It is raised for matrices with large errors, taken with a large tolerance. Matrices exact to
    rounding can be refused as well, at some small tilts against a setting: which ones depends on
    the class, the tensor and the axis of the tilt, from about 10⁻⁸ rad to some degrees. Where the
    group is recognized all the same, ask a setting of its crystal class for the form, which then
    refers to the axes of that setting; `Tensor.rotated` turns its tensors into the frame of the
    matrices.

    Attributes
    ----------
    operation : str
        The function that was called, ``CartesianGroup.tensor_form``.
    dimension : int
        The number of independent components that the group allows.
    pivots : int
        The number found with the errors of the matrices, which differs from it.

    See Also
    --------
    CartesianGroup.max_deviation : How far the matrices given lie from the exact group.
    Setting.tensor_form : The form for a setting, whose operations are exact.
    Tensor.rotated : A tensor of that form in the frame of the matrices.

    Examples
    --------
    A rotation measured as 88°, taken for a fourfold one within 0.15. The errors hide the 4
    independent components of the piezoelectric tensor, which the setting of the class ``4`` gives:

    >>> from math import cos, radians, sin
    >>> from symcrys import CartesianGroup, CartesianOp
    >>> from symcrys import FormUnresolvedError, TensorProperty
    >>> c, s = cos(radians(88)), sin(radians(88))
    >>> rotation = CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, 1]])
    >>> group = CartesianGroup([rotation], tolerance=0.15)
    >>> spec = TensorProperty.Piezoelectric.spec()
    >>> try:
    ...     group.tensor_form(spec)
    ... except FormUnresolvedError as error:
    ...     print(error.pivots, "found of", error.dimension)
    0 found of 4
    >>> setting = group.point_group().key().standard_setting()
    >>> len(setting.tensor_form(spec).parameters())
    4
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

    A component was mistyped, or the values are measured and differ within their errors; then the
    tolerance lies above the difference, divided by the largest component.

    Attributes
    ----------
    operation : str
        The function that was called, such as ``Tensor``.
    component : int
        The place of the component in the list of all, counted from 0.
    partner : int
        The place of the component that it should equal, up to the sign; of a component that the
        symmetry forbids its own.
    deviation : float
        Their difference, relative to the largest component; of a component that the symmetry
        forbids twice its value, relative likewise.

    See Also
    --------
    Tensor : The order of the components in the list.

    Examples
    --------
    A symmetric tensor of rank 2 with the component xy measured as 5.1 and yx as 5.3. The places of
    the two are 1 and 3, and a tolerance above their relative difference takes them:

    >>> from symcrys import IntrinsicSymmetry, TensorKind
    >>> from symcrys import NotIntrinsicallySymmetricError
    >>> from symcrys import Tensor, TensorRank, TensorSpec
    >>> symmetric = IntrinsicSymmetry.SymmetricFirstPair
    >>> spec = TensorSpec(TensorRank.Two, TensorKind.Polar, symmetric)
    >>> measured = [52, 5.1, 0, 5.3, 52, 0, 0, 0, 48]
    >>> try:
    ...     Tensor(spec, measured)
    ... except NotIntrinsicallySymmetricError as error:
    ...     print(error.component, error.partner)
    ...     print(round(error.deviation, 4))
    1 3
    0.0038
    >>> tensor = Tensor(spec, measured, tolerance=0.004)
    >>> tensor.components()[:4]
    [52.0, 5.1, 0.0, 5.3]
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
