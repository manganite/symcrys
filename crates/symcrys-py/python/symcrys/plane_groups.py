"""The 17 plane groups, the space groups of the plane.

Notes
-----
Guide: <https://manganite.github.io/symcrys/groups-with-translations.html>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#the-plane-and-the-line>.

Examples
--------
The plane group of a honeycomb, the arrangement of the atoms of graphene. They lie on the position
2b, with the site symmetry ``3m.``:

>>> from symcrys.plane_groups import PlaneGroup
>>> graphene = PlaneGroup("p6mm").standard_setting()
>>> b = next(p for p in graphene.wyckoff_positions() if p.letter() == "b")
>>> b.multiplicity(), b.site_symmetry_symbol()
(2, '3m.')
>>> [str(point) for point in b.coordinates()]
['1/3,2/3', '2/3,1/3']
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

    Parameters
    ----------
    value : str
        A symbol of the group: the short symbol, ``p2mg``, the full one, ``p1m1`` for ``pm``, or one
        of the older short symbols ``pmm``, ``pmg``, ``pgg``, ``cmm``, ``p4m``, ``p4g`` and ``p6m``;
        white space anywhere, letters in lower case. A member of the class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is no symbol of a plane group, such as ``p11m``, that of a frieze group.
        A symbol that both families have, such as ``p2mg``, is read as that of the plane group.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.plane_point_groups.PlanePointGroup : The point groups of the plane.
    symcrys.frieze_groups.FriezeGroup : The groups of patterns that repeat along one direction only.

    Notes
    -----
    A member is named after the symbol, its lattice letter in upper case (``P2mg``). ``<`` orders
    the groups by their number.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-and-symbols>.

    Examples
    --------
    A group from its symbol:

    >>> from symcrys.plane_groups import PlaneGroup
    >>> PlaneGroup("p4mm")
    <PlaneGroup.P4mm: 'p4mm'>

    The older symbol ``pmg`` names the group that is written ``p2mg``:

    >>> str(PlaneGroup("pmg"))
    'p2mg'

    The operations of the group ``pg``, the identity and a glide reflection along b:

    >>> [str(op) for op in PlaneGroup("pg").standard_setting().operations()]
    ['x,y', '-x,y+1/2']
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

        Returns
        -------
        PlaneCrystalSystem
            The crystal system, that of the point group.

        Examples
        --------
        A group with glide reflections, one with twofold rotations only and one with threefold
        rotations:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> for symbol in ("pg", "p2", "p3"):
        ...     print(symbol, "is", PlaneGroup(symbol).crystal_system())
        pg is rectangular
        p2 is oblique
        p3 is hexagonal
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )

    def bravais_lattice(self) -> PlaneBravaisLattice:
        """The Bravais lattice of the group: ``oc`` for ``cm`` and ``c2mm``, the primitive one of
        its crystal system for the others.

        Returns
        -------
        PlaneBravaisLattice
            The Bravais lattice, one of the five of the plane.

        Examples
        --------
        The rectangular groups ``p2mm`` and ``c2mm`` have the same point group, but the lattice of
        the second is centred:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> str(PlaneGroup("p2mm").bravais_lattice())
        'op'
        >>> str(PlaneGroup("c2mm").bravais_lattice())
        'oc'
        """
        return cast(
            "PlaneBravaisLattice",
            _native.plane_group_bravais_lattice(self._position()),
        )

    def centring_translations(self) -> list[FractionArray]:
        """The centring translations of the conventional cell besides (0, 0), as exact fractions:
        (1/2, 1/2) for ``cm`` and ``c2mm``, none for the others.

        Returns
        -------
        list of ndarray
            Arrays of two `Fraction`, not writeable; an empty list for a group with a primitive
            cell.

        Examples
        --------
        The centred group ``cm`` has one:

        >>> from symcrys.plane_groups import PlaneGroup
        >>> for t in PlaneGroup("cm").centring_translations():
        ...     print(*t)
        1/2 1/2

        The cell of ``pm`` is primitive:

        >>> PlaneGroup("pm").centring_translations()
        []
        """
        return cast(
            "list[FractionArray]",
            _native.plane_group_centring_translations(self._position()),
        )
