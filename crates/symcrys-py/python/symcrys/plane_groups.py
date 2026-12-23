"""The 17 plane groups, the space groups of the plane.

Guide: <https://manganite.github.io/symcrys/groups-with-translations.html>.

>>> from symcrys.plane_groups import PlaneGroup
>>> PlaneGroup("pmg")
<PlaneGroup.P2mg: 'p2mg'>
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._keys import _AffineGroupKey
from symcrys._methods import _own_methods

if TYPE_CHECKING:
    from symcrys._arrays import FractionArray
    from symcrys.lattices import PlaneBravaisLattice
    from symcrys.plane_point_groups import PlaneCrystalSystem

__all__ = ["PlaneGroup", "PlaneGroupSymbol"]

#: The symbols of the members of `PlaneGroup`, for the annotations of a caller.
PlaneGroupSymbol: TypeAlias = (
    Literal["p1"] | Literal["p2"] | Literal["pm"] | Literal["pg"] | Literal["cm"] | Literal["p2mm"]
    | Literal["p2mg"] | Literal["p2gg"] | Literal["c2mm"] | Literal["p4"] | Literal["p4mm"]
    | Literal["p4gm"] | Literal["p3"] | Literal["p3m1"] | Literal["p31m"] | Literal["p6"]
    | Literal["p6mm"]
)


@_own_methods
class PlaneGroup(_AffineGroupKey):
    """One of the 17 plane groups, the space groups of the plane.

    Operations, Wyckoff positions, symmetry elements and the asymmetric unit are asked of its one
    setting (`standard_setting`).

    Made from its symbol, ``PlaneGroup("p2mg")``. Read as well are the full symbol (``p1m1`` for
    ``pm``) and the older short symbols ``pmm``, ``pmg``, ``pgg``, ``cmm``, ``p4m``, ``p4g`` and
    ``p6m``; white space anywhere; letters in lower case. A member is named after the symbol, its
    lattice letter in upper case (``P2mg``); ``<`` orders the groups by their number.

    Raises `ParseError` for a text that is no symbol of a plane group and `TypeError` for a value
    that is no `str`.

    Printed source: ITA 2016 Chapter 2.2 (pp. 176–192), the tables of the 17 groups.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.

    >>> PlaneGroup("p4mm") is PlaneGroup.P4mm
    True
    >>> str(PlaneGroup.P6mm)
    'p6mm'
    """

    _value_: PlaneGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    P1 = "p1"
    P2 = "p2"
    Pm = "pm"
    Pg = "pg"
    Cm = "cm"
    P2mm = "p2mm"
    P2mg = "p2mg"
    P2gg = "p2gg"
    C2mm = "c2mm"
    P4 = "p4"
    P4mm = "p4mm"
    P4gm = "p4gm"
    P3 = "p3"
    P3m1 = "p3m1"
    P31m = "p31m"
    P6 = "p6"
    P6mm = "p6mm"

    def crystal_system(self) -> PlaneCrystalSystem:
        """The crystal system: hexagonal with a threefold or sixfold rotation, square with a
        fourfold one, rectangular with a reflection or glide reflection, oblique otherwise.

        >>> PlaneGroup.P2mg.crystal_system()
        <PlaneCrystalSystem.Rectangular: 'rectangular'>
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )

    def bravais_lattice(self) -> PlaneBravaisLattice:
        """The Bravais lattice of the group: ``oc`` for ``cm`` and ``c2mm``, the primitive one of
        its crystal system for the others.

        >>> PlaneGroup.C2mm.bravais_lattice()
        <PlaneBravaisLattice.Oc: 'oc'>
        """
        return cast(
            "PlaneBravaisLattice",
            _native.plane_group_bravais_lattice(self._position()),
        )

    def centring_translations(self) -> list[FractionArray]:
        """The centring translations of the conventional cell besides (0, 0), as exact fractions:
        (1/2, 1/2) for ``cm`` and ``c2mm``, none for the others.

        >>> PlaneGroup.Cm.centring_translations()
        [array([Fraction(1, 2), Fraction(1, 2)], dtype=object)]
        """
        return cast(
            "list[FractionArray]",
            _native.plane_group_centring_translations(self._position()),
        )
