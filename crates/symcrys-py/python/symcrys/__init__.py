"""Crystallographic symmetry in one, two and three dimensions, following the International Tables
for Crystallography.

A group is named by its Hermann–Mauguin symbol, read as a key of its family,
``CrystalClass("m-3m")``; a setting of it (`Setting`) has its operations and answers what follows
from them: Wyckoff positions, site symmetry and orbits, symmetry elements, crystal forms and the
forms of property tensors. Operations in the basis of a lattice are exact, integer matrices with
fractions as translations.

Each family of groups has a module with its key and with what classifies its groups:

- `symcrys.crystal_classes`: the 32 crystal classes, the point groups of space;
- `symcrys.magnetic_point_groups`: the 122 magnetic point groups;
- `symcrys.plane_point_groups`: the 10 point groups of the plane;
- `symcrys.plane_groups`: the 17 plane groups;
- `symcrys.frieze_groups`: the 7 frieze groups;
- `symcrys.line_point_groups`: the 2 point groups of one dimension;
- `symcrys.line_groups`: the 2 space groups of one dimension.

The module `symcrys.lattices` holds cells and their parameters, the basis of a lattice and the
Bravais lattices; the module `symcrys.tolerances` the fixed bounds behind results and errors. What
all families share stands here: settings and their answers (`Setting`, `SiteSymmetry`,
`WyckoffPosition`, `CrystalForm`), operations and changes of coordinates (`SymOp`, `CartesianOp`,
`CoordinateChange`), directions and faces (`Uvw`, `Hkl`), groups given by their operations
(`AffineGroup`, `CartesianGroup`), property tensors (`TensorProperty`, `TensorForm`, `Tensor`) and
the errors (`SymcrysError`).

Attributes
----------
EPSILON : float
    The default of every tolerance, 10⁻⁵. Operations written to 6 decimals form a group within it in
    any orientation.

Notes
-----
Matrices and vectors are NumPy arrays, fractions `fractions.Fraction`. Where a function compares
numbers in floating point, its keyword `tolerance` is `EPSILON`, 10⁻⁵, unless it is given. A value
that symcrys refuses raises a `SymcrysError`, one subclass per reason.

Types such as `Site`, `Direction`, `Point`, `FloatArray` and `FloatArrayLike` are for the
annotations of a caller; the page of this module in the reference describes each, under "Constants
and type aliases".

The space, rod and layer groups have no symbols and settings here; a space group can be given by its
operations. The version of the package is ``symcrys.__version__``.

Guide: <https://manganite.github.io/symcrys/>.
Conventions: <https://manganite.github.io/symcrys/conventions.html>.

Examples
--------
From the symbol of a group to its setting, and from there to an answer: under the 48 operations of
the class of the cube the direction [110] is one of 12 equivalent ones:

>>> from symcrys import Uvw
>>> from symcrys.crystal_classes import CrystalClass
>>> setting = CrystalClass("m-3m").standard_setting()
>>> len(setting.operations())
48
>>> setting.site_symmetry(Uvw(1, 1, 0)).multiplicity
12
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
    AsymmetricUnitCondition,
    CartesianGroup,
    CartesianIdentified,
    CartesianOp,
    CartesianOperationDescription,
    ComponentClass,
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
    SymbolicDirection,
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
    "AsymmetricUnitCondition",
    "CartesianGroup",
    "CartesianIdentified",
    "CartesianOp",
    "CartesianOperationDescription",
    "CatalogueKey",
    "ComponentClass",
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
    "SymbolicDirection",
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
