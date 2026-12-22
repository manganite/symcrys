"""Crystallographic symmetry following the International Tables for Crystallography.

The package gives the crate ``symcrys`` to Python: the generic types and analyses at its root,
the families of groups in their modules (`symcrys.crystal_classes`, `symcrys.plane_groups`, …)
and the bounds of the crate in `symcrys.tolerances`. Matrices and vectors are NumPy arrays,
exact rationals `fractions.Fraction`, and a value that the crate refuses raises a `SymcrysError`.
The crate's documentation, with the print sources of its results:
<https://docs.rs/symcrys/latest/symcrys/>.

>>> import symcrys
>>> from fractions import Fraction
>>> change = symcrys.CoordinateChange([[1, 0], [0, 1]], [Fraction(1, 2), 0])
>>> change.point([1, 1])
array([Fraction(1, 2), Fraction(1, 1)], dtype=object)

The version of the package, which is that of the crate ``symcrys``, is ``__version__``:

>>> from importlib.metadata import version
>>> symcrys.__version__ == version("symcrys")
True
"""

from symcrys._arrays import (
    FloatArray,
    FloatArrayLike,
    FractionArray,
    FractionArrayLike,
    IntArray,
    IntArrayLike,
)
from symcrys._errors import (
    AmbiguousError,
    ConventionalDefect,
    DivisionByZeroError,
    FormUnresolvedError,
    GroupDefect,
    InvalidInputError,
    InvalidToleranceError,
    MetricNotKeptError,
    NoGroupWithinError,
    NotChangeOfBasisError,
    NotClosedError,
    NotConventionalError,
    NotCrystallographicError,
    NotCrystallographicOrderError,
    NotFiniteError,
    NotGroupError,
    NotIntegerError,
    NotIntrinsicallySymmetricError,
    NotOrthogonalError,
    NotRationalError,
    NotUnimodularError,
    NotWrittenFractionError,
    NotWrittenTranslationError,
    OrderExceededError,
    OutOfRangeError,
    ParseError,
    SingularError,
    SymcrysError,
    SymmetryElementsExceededError,
    ToleranceBelowDeviationError,
    ToleranceDefect,
    UnknownSettingError,
    ZeroVectorError,
)
from symcrys._errors import OverflowError as OverflowError
from symcrys._native import (
    AffineGroup,
    AffineIdentified,
    AffineOperationDescription,
    AsymmetricUnit,
    CartesianGroup,
    CartesianIdentified,
    CartesianOp,
    CartesianOperationDescription,
    CoordinateChange,
    Coordinates,
    CrystalForm,
    DirectionElements,
    Facet,
    FamilyGroupMap,
    Hkil,
    Hkl,
    Identified,
    Inequality,
    MagneticTensorSpec,
    MagneticWyckoffPosition,
    OperationDescription,
    OrbitEntry,
    OrthogonalMatrix,
    PointGroupMap,
    Setting,
    SiteSymmetry,
    SymbolicIndex,
    SymbolicIndices,
    SymbolPosition,
    SymmetryElement,
    SymOp,
    Tensor,
    TensorForm,
    TensorSpec,
    Uvtw,
    Uvw,
    WyckoffDistance,
    WyckoffPosition,
)
from symcrys._native import EPSILON as EPSILON
from symcrys._native import __version__ as __version__
from symcrys._types import (
    AffineGroupKey,
    AffineOp,
    CatalogueKey,
    Direction,
    DirectVector,
    MagneticGroupKey,
    Point,
    PointGroupKey,
    PointOp,
    ReciprocalVector,
    Site,
)
from symcrys._vocabulary import (
    AffineOperationKind,
    IntrinsicSymmetry,
    MagneticTensorProperty,
    OperationKind,
    Sense,
    SymmetryElementKind,
    TensorKind,
    TensorProperty,
    TensorRank,
    TimeParity,
    VoigtFactor,
)

# The modules of the families, of the lattices and of the bounds, attributes of the package as the
# modules of the crate are paths of it.
from symcrys import (
    crystal_classes,
    frieze_groups,
    lattices,
    line_groups,
    line_point_groups,
    magnetic_point_groups,
    plane_groups,
    plane_point_groups,
    tolerances,
)

# `OverflowError` is an attribute of the package but no name of `__all__`, so that
# `from symcrys import *` does not hide Python's own (crates/MAPPING.md, rule X).
__all__ = [
    "EPSILON",
    "AffineGroup",
    "AffineGroupKey",
    "AffineIdentified",
    "AffineOp",
    "AffineOperationDescription",
    "AffineOperationKind",
    "AmbiguousError",
    "AsymmetricUnit",
    "CartesianGroup",
    "CartesianIdentified",
    "CartesianOp",
    "CartesianOperationDescription",
    "CatalogueKey",
    "ConventionalDefect",
    "CoordinateChange",
    "Coordinates",
    "CrystalForm",
    "DirectVector",
    "Direction",
    "DirectionElements",
    "DivisionByZeroError",
    "Facet",
    "FamilyGroupMap",
    "FloatArray",
    "FloatArrayLike",
    "FormUnresolvedError",
    "FractionArray",
    "FractionArrayLike",
    "GroupDefect",
    "Hkil",
    "Hkl",
    "Identified",
    "Inequality",
    "IntArray",
    "IntArrayLike",
    "IntrinsicSymmetry",
    "InvalidInputError",
    "InvalidToleranceError",
    "MagneticGroupKey",
    "MagneticTensorProperty",
    "MagneticTensorSpec",
    "MagneticWyckoffPosition",
    "MetricNotKeptError",
    "NoGroupWithinError",
    "NotChangeOfBasisError",
    "NotClosedError",
    "NotConventionalError",
    "NotCrystallographicError",
    "NotCrystallographicOrderError",
    "NotFiniteError",
    "NotGroupError",
    "NotIntegerError",
    "NotIntrinsicallySymmetricError",
    "NotOrthogonalError",
    "NotRationalError",
    "NotUnimodularError",
    "NotWrittenFractionError",
    "NotWrittenTranslationError",
    "OperationDescription",
    "OperationKind",
    "OrbitEntry",
    "OrderExceededError",
    "OrthogonalMatrix",
    "OutOfRangeError",
    "ParseError",
    "Point",
    "PointGroupKey",
    "PointGroupMap",
    "PointOp",
    "ReciprocalVector",
    "Sense",
    "Setting",
    "SingularError",
    "Site",
    "SiteSymmetry",
    "SymOp",
    "SymbolPosition",
    "SymbolicIndex",
    "SymbolicIndices",
    "SymcrysError",
    "SymmetryElement",
    "SymmetryElementKind",
    "SymmetryElementsExceededError",
    "Tensor",
    "TensorForm",
    "TensorKind",
    "TensorProperty",
    "TensorRank",
    "TensorSpec",
    "TimeParity",
    "ToleranceBelowDeviationError",
    "ToleranceDefect",
    "UnknownSettingError",
    "Uvtw",
    "Uvw",
    "VoigtFactor",
    "WyckoffDistance",
    "WyckoffPosition",
    "ZeroVectorError",
]


def _exported_here(cls: type) -> None:
    """Names the package as the module of the class `cls` that a private module of the package
    defines and the package exports, and of the variants nested in it, so that its messages, its
    ``repr`` and ``pickle`` name it where a caller imports it (``symcrys.TensorProperty``,
    ``symcrys.GroupDefect.Duplicate``), not where it is defined."""
    cls.__module__ = __name__
    for nested in vars(cls).values():
        if isinstance(nested, type) and nested.__qualname__.startswith(cls.__qualname__ + "."):
            nested.__module__ = __name__


for _value in [*(globals()[_name] for _name in __all__), OverflowError]:
    if isinstance(_value, type) and _value.__module__.startswith(__name__ + "._"):
        _exported_here(_value)
del _value
