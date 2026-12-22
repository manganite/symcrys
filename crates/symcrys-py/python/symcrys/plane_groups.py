"""The 17 plane groups (ITA 2016 Chapter 2.2, pp. 176–192).

The crate's module ``plane_groups``: <https://docs.rs/symcrys/latest/symcrys/plane_groups/index.html>.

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

PlaneGroupSymbol: TypeAlias = (
    Literal["p1"] | Literal["p2"] | Literal["pm"] | Literal["pg"] | Literal["cm"] | Literal["p2mm"]
    | Literal["p2mg"] | Literal["p2gg"] | Literal["c2mm"] | Literal["p4"] | Literal["p4mm"]
    | Literal["p4gm"] | Literal["p3"] | Literal["p3m1"] | Literal["p31m"] | Literal["p6"]
    | Literal["p6mm"]
)


@_own_methods
class PlaneGroup(_AffineGroupKey):
    """A plane group: one of the 17 two-dimensional space groups, in ITA's order (ITA 2016
    Chapter 2.2, pp. 176–192). A member is named after the short Hermann–Mauguin symbol of the
    group, its lattice letter upper case, and its value is that symbol; the class makes the member
    from any text that the crate reads as a plane group, and ``str()`` writes its symbol.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``PlaneGroup``: <https://docs.rs/symcrys/latest/symcrys/plane_groups/enum.PlaneGroup.html>.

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
        """The crystal system, that of its point group (ITA 2016 Table 2.1.1.1, p. 143):
        hexagonal with a threefold or sixfold rotation, square with a fourfold one, rectangular
        with a reflection or glide reflection, oblique otherwise.

        >>> PlaneGroup.P2mg.crystal_system()
        <PlaneCrystalSystem.Rectangular: 'rectangular'>
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )

    def bravais_lattice(self) -> PlaneBravaisLattice:
        """The Bravais lattice: of the Bravais lattices of the lattice system of its crystal
        system, the centred one where the group has a centring translation, the primitive one
        otherwise (ITA 2016 Table 2.1.1.1, p. 143).

        >>> PlaneGroup.C2mm.bravais_lattice()
        <PlaneBravaisLattice.Oc: 'oc'>
        """
        return cast(
            "PlaneBravaisLattice",
            _native.plane_group_bravais_lattice(self._position()),
        )

    def centring_translations(self) -> list[FractionArray]:
        """The centring translations besides (0, 0), exact fractions: (1/2, 1/2) for ``cm`` and
        ``c2mm``, none for the others.

        >>> PlaneGroup.Cm.centring_translations()
        [array([Fraction(1, 2), Fraction(1, 2)], dtype=object)]
        """
        return cast(
            "list[FractionArray]",
            _native.plane_group_centring_translations(self._position()),
        )
