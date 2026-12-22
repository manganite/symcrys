"""The type aliases of the package: the unions of the key types that the sealed traits of the crate
bound, the unions of the kinds of a direction, a point, a site and a vector of direct or of
reciprocal space (``DirectVector``, ``ReciprocalVector``), and the kinds of a symmetry operation,
``PointOp`` and ``AffineOp``, whose time reversal is ``None`` where it is not given (PEP 696, for
type checkers, of ``typing_extensions``). The package exports them at its root, for the annotations
of a caller.
"""

# The rules of these names: `crates/MAPPING.md`, rules G, S and T.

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
