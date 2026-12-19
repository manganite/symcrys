"""The type aliases of the package (``crates/MAPPING.md``, rules G, S and T): the unions of the key
types that the sealed traits of the crate bound, the union of the kinds of a direction, and the
kinds of a symmetry operation, ``PointOp`` and ``AffineOp``, whose time reversal is ``None`` where
it is not given (PEP 696, of ``typing_extensions`` before Python 3.13). The package exports them at
its root, for the annotations of a caller.
"""

from __future__ import annotations

import sys
from typing import TypeAlias

from symcrys._arrays import FractionArray
from symcrys._native import Hkl, SymOp, Uvw
from symcrys.crystal_classes import CrystalClass
from symcrys.frieze_groups import FriezeGroup
from symcrys.line_groups import LineGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.magnetic_point_groups import BlackWhitePointGroup, MagneticPointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlanePointGroup

if sys.version_info >= (3, 13):
    from typing import TypeVar
else:
    from typing_extensions import TypeVar

__all__ = ["AffineOp", "CatalogueKey", "Direction", "PointGroupKey", "PointOp"]

_T = TypeVar("_T", default=None)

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
Direction: TypeAlias = Uvw | Hkl
PointOp: TypeAlias = SymOp[_T, None]
AffineOp: TypeAlias = SymOp[_T, FractionArray]
