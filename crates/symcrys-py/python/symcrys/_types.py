"""The types that the annotations of the package name, exported at its root for those of a caller.

`CatalogueKey` is a key of any family, `PointGroupKey` one of a point group, `AffineGroupKey` one of
a group with translations and `MagneticGroupKey` one of a magnetic group. `Direction` is a lattice
direction or a face, `Point` a point by its coordinates and `Site` any of them; `DirectVector` is a
direction, `ReciprocalVector` a face, each by its indices or by its coefficients. `PointOp` is a
`SymOp` without and `AffineOp` one with a translation; their parameter says whether the operations
have a time reversal, `bool`, or none, the default.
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
