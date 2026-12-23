"""The types that the annotations of the package name, exported at its root for those of a caller.

Attributes
----------
Site : type
    A lattice direction, a face or a point, as `Setting.site_symmetry` takes it.
Direction : type
    A lattice direction, a `Uvw`, or a face, an `Hkl`.
Point : type
    A point by its coordinates, exact or in floating point.
DirectVector : type
    A direction, by its indices, a `Uvw`, or by its coefficients in the basis of the lattice.
ReciprocalVector : type
    A face, by its indices, an `Hkl`, or by its coefficients in the reciprocal basis.
PointOp : type
    A `SymOp` without a translation. Its parameter says whether it has a time reversal, `bool`, or
    none, `None`, the default.
AffineOp : type
    A `SymOp` with a translation, its parameter as that of `PointOp`.
CatalogueKey : type
    A key of any family, a `BlackWhitePointGroup` included.
PointGroupKey : type
    A key of a point group, a `CrystalClass`, `MagneticPointGroup`, `PlanePointGroup` or
    `LinePointGroup`.
AffineGroupKey : type
    A key of a group with translations, a `PlaneGroup`, `FriezeGroup` or `LineGroup`.
MagneticGroupKey : type
    A key of a magnetic group, a `MagneticPointGroup`.
"""

# The rules of these names: `crates/MAPPING.md`, rules G, S and T. The unions of the keys are
# those that the sealed traits of the crate bound; the default of the parameter is for type checkers
# (PEP 696, of `typing_extensions`).

from __future__ import annotations

import typing
from typing import TYPE_CHECKING, TypeAlias

from symcrys._arrays import FloatArrayLike, FractionArray, FractionArrayLike
from symcrys._native import Hkl, SymOp, Uvw
from symcrys.crystal_classes import CrystalClass
from symcrys.frieze_groups import FriezeGroup
from symcrys.line_groups import LineGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.magnetic_point_groups import BlackWhitePointGroup, MagneticPointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlanePointGroup

__all__ = [
    "AffineGroupKey",
    "AffineOp",
    "CatalogueKey",
    "Direction",
    "DirectVector",
    "MagneticGroupKey",
    "Point",
    "PointGroupKey",
    "PointOp",
    "ReciprocalVector",
    "Site",
]

# The default of the time reversal is for type checkers, which read the type variable of
# `typing_extensions` (PEP 696); at run time the alias takes any parameter, as `typing.TypeVar`
# without a default, so that the package needs no `typing_extensions`.
if TYPE_CHECKING:
    from typing_extensions import TypeVar

    _T = TypeVar("_T", default=None)
else:
    _T = typing.TypeVar("_T")

CatalogueKey: TypeAlias = (
    CrystalClass
    | MagneticPointGroup
    | BlackWhitePointGroup
    | PlanePointGroup
    | PlaneGroup
    | FriezeGroup
    | LinePointGroup
    | LineGroup
)
PointGroupKey: TypeAlias = CrystalClass | MagneticPointGroup | PlanePointGroup | LinePointGroup
AffineGroupKey: TypeAlias = PlaneGroup | FriezeGroup | LineGroup
MagneticGroupKey: TypeAlias = MagneticPointGroup
Direction: TypeAlias = Uvw | Hkl
Point: TypeAlias = FractionArrayLike | FloatArrayLike
Site: TypeAlias = Uvw | Hkl | Point
DirectVector: TypeAlias = Uvw | FractionArrayLike | FloatArrayLike
ReciprocalVector: TypeAlias = Hkl | FractionArrayLike | FloatArrayLike
PointOp: TypeAlias = SymOp[_T, None]
AffineOp: TypeAlias = SymOp[_T, FractionArray]
